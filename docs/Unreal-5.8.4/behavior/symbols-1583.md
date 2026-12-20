# Записи 1582001–1583000

[По модулям](README.md) · [Предыдущий том](symbols-1582.md) · [Следующий том](symbols-1584.md)

<a id="sym-1582001"></a>

## TTypedElementOwner::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 423 · function

```
TTypedElementOwner & TTypedElementOwner::operator =(TTypedElementOwner && InOther)
```

Границы Ctags · строки 423–433

```
425 Если (this != &InOther)
427   Записывает в DataPtr значение InOther.DataPtr
429   Записывает в InOther.DataPtr значение nullptr
430   Вызывает checkSlow(!InOther.IsSet())
432 Возвращает *this
```

<a id="sym-1582002"></a>

## TTypedElementOwner::~TTypedElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 435 · function

```
TTypedElementOwner::~TTypedElementOwner()
```

AST · строки 435–438

```
437 Вызывает checkf(!IsSet(), TEXT("Element owner was still set during destruction! This will leak an element, and you should destroy this element prior to destruction!"))
```

<a id="sym-1582003"></a>

## TTypedElementOwner::operator bool

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 440 · function

```
TTypedElementOwner::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 440–443

```
442 Возвращает IsSet()
```

<a id="sym-1582004"></a>

## TTypedElementOwner::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 448 · function

```
bool TTypedElementOwner::IsSet() const
```

Результат определяет оператор != для левого операнда DataPtr и правого операнда nullptr.

AST · строки 448–451

```
450 Возвращает DataPtr != nullptr
```

<a id="sym-1582005"></a>

## TTypedElementOwner::GetId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 456 · function

```
const FTypedElementId & TTypedElementOwner::GetId() const
```

Границы Ctags · строки 456–461

```
458 Возвращает DataPtr ? DataPtr->GetId() : FTypedElementId::Unset
```

<a id="sym-1582006"></a>

## TTypedElementOwner::GetData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 467 · function

```
U * TTypedElementOwner::GetData() const
```

AST · строки 467–473

```
469 Операция — static_assert(std::is_same<U, ElementDataType>::value, "Don't explicitly specify U!");
470 Возвращает DataPtr ? &DataPtr->GetMutableData() : nullptr
```

<a id="sym-1582007"></a>

## TTypedElementOwner::GetDataChecked

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 479 · function

```
U & TTypedElementOwner::GetDataChecked() const
```

Границы Ctags · строки 479–484

```
481 Операция — static_assert(std::is_same<U, ElementDataType>::value, "Don't explicitly specify U!");
482 Вызывает checkf(DataPtr, TEXT("Handle data is null!"))
483 Возвращает DataPtr->GetMutableData()
```

<a id="sym-1582008"></a>

## TTypedElementOwner::AcquireId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 490 · function

```
FTypedElementId TTypedElementOwner::AcquireId() const
```

AST · строки 490–499

```
492 Объявляет — FTypedElementId ElementId;
493 Если (IsSet())
495   Вызывает DataPtr->AddRef(/*bCanTrackReference*/false)
496   Вызывает ElementId.Private_InitializeNoRef(DataPtr->GetId().GetTypeId(), DataPtr->GetId().GetElementId())
498 Возвращает ElementId
```

<a id="sym-1582009"></a>

## TTypedElementOwner::ReleaseId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 505 · function

```
void TTypedElementOwner::ReleaseId(FTypedElementId & InOutElementId) const
```

AST · строки 505–513

```
507 Вызывает checkf(InOutElementId == GetId(), TEXT("Element ID does not match this owner!"))
508 Если (InOutElementId)
510   Вызывает DataPtr->ReleaseRef(INDEX_NONE)
511   Вызывает InOutElementId.Private_DestroyNoRef()
```

<a id="sym-1582010"></a>

## TTypedElementOwner::AcquireHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 519 · function

```
FTypedElementHandle TTypedElementOwner::AcquireHandle() const
```

AST · строки 519–527

```
521 Объявляет — FTypedElementHandle ElementHandle;
522 Если (IsSet())
524   Вызывает ElementHandle.Private_InitializeAddRef(*DataPtr)
526 Возвращает ElementHandle
```

<a id="sym-1582011"></a>

## TTypedElementOwner::ReleaseHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 533 · function

```
void TTypedElementOwner::ReleaseHandle(FTypedElementHandle & InOutElementHandle) const
```

AST · строки 533–537

```
535 Вызывает checkf(InOutElementHandle.GetId() == GetId(), TEXT("Element handle ID does not match this owner!"))
536 Вызывает InOutElementHandle.Release()
```

<a id="sym-1582012"></a>

## operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 539 · function

```
bool operator ==(const TTypedElementOwner & InLHS,const TTypedElementOwner & InRHS)
```

Результат определяет оператор == для левого операнда InLHS.DataPtr и правого операнда InRHS.DataPtr.

AST · строки 539–542

```
541 Возвращает InLHS.DataPtr == InRHS.DataPtr
```

<a id="sym-1582013"></a>

## operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 544 · function

```
bool operator !=(const TTypedElementOwner & InLHS,const TTypedElementOwner & InRHS)
```

AST · строки 544–547

```
546 Возвращает !(InLHS == InRHS)
```

<a id="sym-1582014"></a>

## GetTypeHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 549 · function

```
uint32 GetTypeHash(const TTypedElementOwner & InElementOwner)
```

AST · строки 549–552

```
551 Возвращает GetTypeHash(InElementOwner.GetId())
```

<a id="sym-1582015"></a>

## TTypedElementOwner::Private_InitializeNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 554 · function

```
void TTypedElementOwner::Private_InitializeNoRef(TTypedElementInternalData<ElementDataType> & InData)
```

AST · строки 554–557

```
556 Записывает в DataPtr значение &InData
```

<a id="sym-1582016"></a>

## TTypedElementOwner::Private_InitializeAddRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 559 · function

```
void TTypedElementOwner::Private_InitializeAddRef(TTypedElementInternalData<ElementDataType> & InData)
```

AST · строки 559–563

```
561 Вызывает Private_InitializeNoRef(InData)
562 Вызывает RegisterRef()
```

<a id="sym-1582017"></a>

## TTypedElementOwner::Private_DestroyNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 565 · function

```
void TTypedElementOwner::Private_DestroyNoRef()
```

AST · строки 565–571

```
567 Записывает в DataPtr значение nullptr
568 Ветка препроцессора — #if UE_TYPED_ELEMENT_HAS_REFTRACKING
569   Записывает в ReferenceId значение INDEX_NONE
```

<a id="sym-1582018"></a>

## TTypedElementOwner::Private_DestroyReleaseRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 573 · function

```
void TTypedElementOwner::Private_DestroyReleaseRef()
```

AST · строки 573–577

```
575 Вызывает UnregisterRef()
576 Вызывает Private_DestroyNoRef()
```

<a id="sym-1582019"></a>

## TTypedElementOwner::Private_GetInternalData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 579 · function

```
const TTypedElementInternalData<ElementDataType> * TTypedElementOwner::Private_GetInternalData() const
```

AST · строки 579–582

```
581 Возвращает DataPtr
```

<a id="sym-1582020"></a>

## TTypedElementOwner::RegisterRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 585 · function

```
void TTypedElementOwner::RegisterRef()
```

AST · строки 585–594

```
587 Если (DataPtr)
589   Ветка препроцессора — #if !UE_TYPED_ELEMENT_HAS_REFTRACKING
590     Объявляет — FTypedElementReferenceId ReferenceId = INDEX_NONE;
592   Записывает в ReferenceId значение DataPtr->AddRef(/*bCanTrackReference*/true)
```

<a id="sym-1582021"></a>

## TTypedElementOwner::UnregisterRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 596 · function

```
void TTypedElementOwner::UnregisterRef()
```

AST · строки 596–605

```
598 Если (DataPtr)
600   Ветка препроцессора — #if !UE_TYPED_ELEMENT_HAS_REFTRACKING
601     Объявляет — FTypedElementReferenceId ReferenceId = INDEX_NONE;
603   Вызывает DataPtr->ReleaseRef(ReferenceId)
```

<a id="sym-1582022"></a>

## FScriptTypedElementHandle::FScriptTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 629 · prototype

```
FScriptTypedElementHandle::FScriptTypedElementHandle()
```

Явное объявление · строки 629–629

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582023"></a>

## FScriptTypedElementHandle::FScriptTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 631 · function

```
FScriptTypedElementHandle::FScriptTypedElementHandle(const FScriptTypedElementHandle & InOther)
```

AST · строки 631–634

```
632 Инициализирует — : InternalData(InOther.InternalData)
633 Пустое тело функции.
```

<a id="sym-1582024"></a>

## FScriptTypedElementHandle::FScriptTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 636 · function

```
FScriptTypedElementHandle::FScriptTypedElementHandle(FScriptTypedElementHandle && InOther)
```

AST · строки 636–639

```
637 Инициализирует — : InternalData(MoveTemp(InOther.InternalData))
638 Пустое тело функции.
```

<a id="sym-1582025"></a>

## FScriptTypedElementHandle::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 641 · function

```
FScriptTypedElementHandle & FScriptTypedElementHandle::operator =(const FScriptTypedElementHandle & InOther)
```

Границы Ctags · строки 641–645

```
643 Записывает в InternalData значение InOther.InternalData
644 Возвращает *this
```

<a id="sym-1582026"></a>

## FScriptTypedElementHandle::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 647 · function

```
FScriptTypedElementHandle & FScriptTypedElementHandle::operator =(FScriptTypedElementHandle && InOther)
```

Границы Ctags · строки 647–651

```
649 Записывает в InternalData значение MoveTemp(InOther.InternalData)
650 Возвращает *this
```

<a id="sym-1582027"></a>

## FScriptTypedElementHandle::operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 653 · function

```
bool FScriptTypedElementHandle::operator ==(const FScriptTypedElementHandle & InOther) const
```

Результат определяет оператор == для левого операнда InternalData и правого операнда InOther.InternalData.

AST · строки 653–656

```
655 Возвращает InternalData == InOther.InternalData
```

<a id="sym-1582028"></a>

## FScriptTypedElementHandle::operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 658 · function

```
bool FScriptTypedElementHandle::operator !=(const FScriptTypedElementHandle & InOther) const
```

AST · строки 658–661

```
660 Возвращает !(*this == InOther)
```

<a id="sym-1582029"></a>

## FScriptTypedElementHandle::operator bool

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 663 · function

```
FScriptTypedElementHandle::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 663–666

```
665 Возвращает IsSet()
```

<a id="sym-1582030"></a>

## FScriptTypedElementHandle::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 668 · function

```
bool FScriptTypedElementHandle::IsSet() const
```

Возвращает результат InternalData.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 668–671

```
670 Возвращает InternalData.IsSet()
```

<a id="sym-1582031"></a>

## FScriptTypedElementHandle::Release

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 673 · function

```
void FScriptTypedElementHandle::Release()
```

Передаёт управление InternalData.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 673–676

```
675 Вызывает InternalData.Release()
```

<a id="sym-1582032"></a>

## FScriptTypedElementHandle::Private_Initialize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 678 · function

```
void FScriptTypedElementHandle::Private_Initialize(FScriptTypedElementInternalDataPtr && InInternalData)
```

Выполняет присваивание InternalData из InInternalData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 678–681

```
680 Записывает в InternalData значение InInternalData
```

<a id="sym-1582033"></a>

## FScriptTypedElementHandle::GetId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 683 · function

```
const FTypedElementId & FScriptTypedElementHandle::GetId() const
```

Возвращает результат InternalData.GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 683–686

```
685 Возвращает InternalData.GetId()
```

<a id="sym-1582034"></a>

## FScriptTypedElementHandle::GetTypedElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 692 · function

```
FTypedElementHandle FScriptTypedElementHandle::GetTypedElementHandle() const
```

AST · строки 692–701

```
694 Объявляет — FTypedElementHandle Handle;
695 Если (FTypedElementInternalData* TypedElementInternalData = InternalData.GetInternalData())
697   Вызывает Handle.Private_InitializeAddRef(*TypedElementInternalData)
700 Возвращает Handle
```

<a id="sym-1582035"></a>

## UTypedElementHandleLibrary::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 718 · function

```
bool UTypedElementHandleLibrary::IsSet(const FScriptTypedElementHandle & ElementHandle)
```

Возвращает результат ElementHandle.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 718–721

```
720 Возвращает ElementHandle.IsSet()
```

<a id="sym-1582036"></a>

## UTypedElementHandleLibrary::Release

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 727 · function

```
void UTypedElementHandleLibrary::Release(FScriptTypedElementHandle & ElementHandle)
```

Передаёт управление ElementHandle.Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 727–730

```
729 Вызывает ElementHandle.Release()
```

<a id="sym-1582037"></a>

## UTypedElementHandleLibrary::Equal

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 736 · function

```
bool UTypedElementHandleLibrary::Equal(const FScriptTypedElementHandle & LHS,const FScriptTypedElementHandle & RHS)
```

Результат определяет оператор == для левого операнда LHS и правого операнда RHS.

AST · строки 736–739

```
738 Возвращает LHS == RHS
```

<a id="sym-1582038"></a>

## UTypedElementHandleLibrary::NotEqual

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementHandle.h, строка 745 · function

```
bool UTypedElementHandleLibrary::NotEqual(const FScriptTypedElementHandle & LHS,const FScriptTypedElementHandle & RHS)
```

Результат определяет оператор != для левого операнда LHS и правого операнда RHS.

AST · строки 745–748

```
747 Возвращает LHS != RHS
```

<a id="sym-1582039"></a>

## FTypedElementId::FTypedElementId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 19 · function

```
FTypedElementId::FTypedElementId()
```

AST · строки 19–22

```
20 Инициализирует — : CombinedId(0)
21 Пустое тело функции.
```

<a id="sym-1582040"></a>

## FTypedElementId::FTypedElementId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 24 · prototype

```
FTypedElementId::FTypedElementId(const FTypedElementId &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582041"></a>

## FTypedElementId::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 25 · prototype

```
FTypedElementId & FTypedElementId::operator =(const FTypedElementId &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582042"></a>

## FTypedElementId::FTypedElementId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 27 · function

```
FTypedElementId::FTypedElementId(FTypedElementId && InOther)
```

AST · строки 27–31

```
28 Инициализирует — : CombinedId(InOther.CombinedId)
30 Вызывает InOther.Private_DestroyNoRef()
```

<a id="sym-1582043"></a>

## FTypedElementId::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 33 · function

```
FTypedElementId & FTypedElementId::operator =(FTypedElementId && InOther)
```

Границы Ctags · строки 33–42

```
35 Если (this != &InOther)
37   Записывает в CombinedId значение InOther.CombinedId
39   Вызывает InOther.Private_DestroyNoRef()
41 Возвращает *this
```

<a id="sym-1582044"></a>

## FTypedElementId::~FTypedElementId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 44 · function

```
FTypedElementId::~FTypedElementId()
```

AST · строки 44–47

```
46 Вызывает checkf(!IsSet(), TEXT("Element ID was still set during destruction! This will leak an element reference, and you should release this ID prior to destruction!"))
```

<a id="sym-1582045"></a>

## FTypedElementId::operator bool

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 49 · function

```
FTypedElementId::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–52

```
51 Возвращает IsSet()
```

<a id="sym-1582046"></a>

## FTypedElementId::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 57 · function

```
bool FTypedElementId::IsSet() const
```

Результат определяет оператор != для левого операнда TypeId и правого операнда 0.

AST · строки 57–60

```
59 Возвращает TypeId != 0
```

<a id="sym-1582047"></a>

## FTypedElementId::GetTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 65 · function

```
FTypedHandleTypeId FTypedElementId::GetTypeId() const
```

AST · строки 65–68

```
67 Возвращает TypeId
```

<a id="sym-1582048"></a>

## FTypedElementId::GetElementId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 73 · function

```
FTypedHandleElementId FTypedElementId::GetElementId() const
```

AST · строки 73–76

```
75 Возвращает ElementId
```

<a id="sym-1582049"></a>

## FTypedElementId::GetCombinedId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 83 · function

```
FTypedHandleCombinedId FTypedElementId::GetCombinedId() const
```

AST · строки 83–86

```
85 Возвращает CombinedId
```

<a id="sym-1582050"></a>

## operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 88 · function

```
bool operator ==(const FTypedElementId & InLHS,const FTypedElementId & InRHS)
```

Результат определяет оператор == для левого операнда InLHS.CombinedId и правого операнда InRHS.CombinedId.

AST · строки 88–91

```
90 Возвращает InLHS.CombinedId == InRHS.CombinedId
```

<a id="sym-1582051"></a>

## operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 93 · function

```
bool operator !=(const FTypedElementId & InLHS,const FTypedElementId & InRHS)
```

AST · строки 93–96

```
95 Возвращает !(InLHS == InRHS)
```

<a id="sym-1582052"></a>

## GetTypeHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 98 · function

```
uint32 GetTypeHash(const FTypedElementId & InElementId)
```

Возвращает результат GetTypeHash с аргументами InElementId.CombinedId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–102

```
100 Возвращает GetTypeHash(InElementId.CombinedId)
```

<a id="sym-1582053"></a>

## FTypedElementId::Private_InitializeNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 104 · function

```
void FTypedElementId::Private_InitializeNoRef(const FTypedHandleTypeId InTypeId,const FTypedHandleElementId InElementId)
```

AST · строки 104–108

```
106 Записывает в TypeId значение InTypeId
107 Записывает в ElementId значение InElementId
```

<a id="sym-1582054"></a>

## FTypedElementId::Private_DestroyNoRef

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementId.h, строка 110 · function

```
void FTypedElementId::Private_DestroyNoRef()
```

Выполняет присваивание CombinedId из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в CombinedId значение 0
```

<a id="sym-1582055"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 18 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const T * Object)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582063)

<a id="sym-1582056"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 22 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const TWeakObjectPtr<T> & Object)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582064)

<a id="sym-1582057"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 25 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const TObjectPtr<T> & Object)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582065)

<a id="sym-1582058"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 28 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const TStrongObjectPtr<T> & Object)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582066)

<a id="sym-1582059"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 31 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const FString & Object)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582067)

Комментарий исходника

```
UE_DEPRECATED(5.6, "Use FMapKey(View) with the new mapping functions.") // Disabled deprecation as it's in use by other deprecated functions.
```

<a id="sym-1582060"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 33 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(FStringView Object)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582068)

<a id="sym-1582061"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 35 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(FName Object)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582069)

Комментарий исходника

```
UE_DEPRECATED(5.6, "Use FMapKey(View) with the new mapping functions.") // Disabled deprecation as it's in use by other deprecated functions.
```

<a id="sym-1582062"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.h, строка 37 · prototype

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const FSoftObjectPath & ObjectPath)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582070)

<a id="sym-1582063"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 11 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const T * Object)
```

AST · строки 11–14

```
13 Возвращает reinterpret_cast<IndexHash>(Object)
```

<a id="sym-1582064"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 17 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const TWeakObjectPtr<T> & Object)
```

AST · строки 17–20

```
19 Возвращает GenerateIndexHash(Object.Get())
```

<a id="sym-1582065"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 23 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const TObjectPtr<T> & Object)
```

AST · строки 23–26

```
25 Возвращает GenerateIndexHash(Object.Get())
```

<a id="sym-1582066"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 29 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const TStrongObjectPtr<T> & Object)
```

AST · строки 29–32

```
31 Возвращает GenerateIndexHash(Object.Get())
```

<a id="sym-1582067"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 34 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const FString & Object)
```

AST · строки 34–37

```
36 Возвращает CityHash64(reinterpret_cast<const char*>(*Object), Object.Len() * sizeof(**Object))
```

<a id="sym-1582068"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 39 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(FStringView Object)
```

AST · строки 39–42

```
41 Возвращает CityHash64(reinterpret_cast<const char*>(Object.GetData()), Object.Len() * sizeof(*Object.GetData()))
```

<a id="sym-1582069"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 44 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(FName Object)
```

AST · строки 44–49

```
46 Объявляет — constexpr static const char SeedName[] = "FName";
47 Объявляет — static uint64 Seed = CityHash64(SeedName, sizeof(SeedName) - 1);
48 Возвращает CityHash128to64({ Seed, Object.ToUnstableInt() })
```

<a id="sym-1582070"></a>

## UE::Editor::DataStorage::GenerateIndexHash

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementIndexHasher.inl, строка 51 · function

```
IndexHash UE::Editor::DataStorage::GenerateIndexHash(const FSoftObjectPath & ObjectPath)
```

AST · строки 51–60

```
53 Объявляет — constexpr static const char SeedName[] = "FSoftObjectPath";
54 Объявляет — static uint64 Seed = CityHash64(SeedName, sizeof(SeedName) - 1);
56 Объявляет — FTopLevelAssetPath TopLevelAssetPath = ObjectPath.GetAssetPath();
57 Объявляет — uint64 Hash = CityHash128to64({ Seed, GenerateIndexHash(TopLevelAssetPath.GetPackageName()) });
58 Записывает в Hash значение CityHash128to64({ Hash, GenerateIndexHash(TopLevelAssetPath.GetAssetName()) })
59 Возвращает CityHash128to64({ Hash, GenerateIndexHash(ObjectPath.GetSubPathString()) })
```

<a id="sym-1582071"></a>

## TypedElementList_Private::GetElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 34 · prototype

```
void TypedElementList_Private::GetElementImpl(const UTypedElementRegistry * InRegistry,const FTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType,FTypedElement & OutElement)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581147)

<a id="sym-1582072"></a>

## TypedElementList_Private::GetElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 36 · prototype

```
void TypedElementList_Private::GetElementImpl(const UTypedElementRegistry * InRegistry,const FScriptTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType,FTypedElement & OutElement)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581148)

<a id="sym-1582073"></a>

## TypedElementList_Private::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 39 · function

```
void TypedElementList_Private::GetElement(const UTypedElementRegistry * InRegistry,const HandleType & InElementHandle,TTypedElement<BaseInterfaceType> & OutElement)
```

AST · строки 39–43

```
41 Операция — static_assert(sizeof(TTypedElement<BaseInterfaceType>) == sizeof(FTypedElement), "All TTypedElement instances must be the same size for this cast implementation to work!");
42 Вызывает GetElementImpl(InRegistry, InElementHandle, BaseInterfaceType::UClassType::StaticClass(), reinterpret_cast<FTypedElement&>(OutElement))
```

<a id="sym-1582074"></a>

## TypedElementList_Private::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 46 · function

```
TTypedElement<BaseInterfaceType> TypedElementList_Private::GetElement(const UTypedElementRegistry * InRegistry,const HandleType & InElementHandle)
```

AST · строки 46–51

```
48 Объявляет — TTypedElement<BaseInterfaceType> Element;
49 Вызывает GetElement(InRegistry, InElementHandle, Element)
50 Возвращает Element
```

<a id="sym-1582075"></a>

## TTypedElementList::~TTypedElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 70 · prototype

```
TTypedElementList::~TTypedElementList()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581163)

<a id="sym-1582076"></a>

## TTypedElementList::Clone

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 76 · prototype

```
TTypedElementListRef TTypedElementList::Clone() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581164)

Комментарий исходника

```
Clone this list instance.
@note Only copies elements; does not copy any bindings!
```

<a id="sym-1582077"></a>

## TTypedElementList::operator []

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 82 · function

```
HandleType TTypedElementList::operator [](const int32 InIndex) const
```

Возвращает результат GetElementHandleAt с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GetElementHandleAt(InIndex)
```

<a id="sym-1582078"></a>

## TTypedElementList::GetElementHandleAt

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 91 · function

```
HandleType TTypedElementList::GetElementHandleAt(const int32 InIndex) const
```

Возвращает результат индексирования ElementHandles значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ElementHandles.

AST · строки 91–94

```
93 Возвращает ElementHandles[InIndex]
```

<a id="sym-1582079"></a>

## TTypedElementList::GetElementAt

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 101 · function

```
TTypedElement<BaseInterfaceType> TTypedElementList::GetElementAt(const int32 InIndex) const
```

AST · строки 101–104

```
103 Возвращает GetElement<BaseInterfaceType>(GetElementHandleAt(InIndex))
```

<a id="sym-1582080"></a>

## TTypedElementList::GetElementAt

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 111 · function

```
void TTypedElementList::GetElementAt(const int32 InIndex,TTypedElement<BaseInterfaceType> & OutElement) const
```

AST · строки 111–114

```
113 Вызывает GetElement(GetElementHandleAt(InIndex), OutElement)
```

<a id="sym-1582081"></a>

## TTypedElementList::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 120 · function

```
TTypedElement<BaseInterfaceType> TTypedElementList::GetElement(const HandleType & InElementHandle) const
```

AST · строки 120–123

```
122 Возвращает TypedElementList_Private::GetElement<BaseInterfaceType>(Registry.Get(), InElementHandle)
```

<a id="sym-1582082"></a>

## TTypedElementList::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 129 · function

```
void TTypedElementList::GetElement(const HandleType & InElementHandle,TTypedElement<BaseInterfaceType> & OutElement) const
```

AST · строки 129–132

```
131 Вызывает TypedElementList_Private::GetElement(Registry.Get(), InElementHandle, OutElement)
```

<a id="sym-1582083"></a>

## TTypedElementList::GetTopElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 138 · function

```
TTypedElement<BaseInterfaceType> TTypedElementList::GetTopElement() const
```

AST · строки 138–150

```
140 Объявляет — TTypedElement<BaseInterfaceType> TempElement;
141 Цикл — for (int32 ElementIndex = 0; ElementIndex < Num(); ++ElementIndex)
143   Вызывает GetElementAt(ElementIndex, TempElement)
144   Если (TempElement)
146     Выходит из ближайшего цикла или switch — break;
149 Возвращает TempElement
```

<a id="sym-1582084"></a>

## TTypedElementList::GetTopElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 157 · function

```
TTypedElement<BaseInterfaceType> TTypedElementList::GetTopElement(TFunctionRef<bool (const TTypedElement<BaseInterfaceType> &)> Predicate) const
```

AST · строки 157–171

```
159 Объявляет — TTypedElement<BaseInterfaceType> TempElement;
160 Объявляет — TTypedElement<BaseInterfaceType> ElementToReturn;
161 Цикл — for (int32 ElementIndex = 0; ElementIndex < Num(); ++ElementIndex)
163   Вызывает GetElementAt(ElementIndex, TempElement)
164   Если (TempElement && Predicate(TempElement))
166     Записывает в ElementToReturn значение MoveTemp(TempElement)
167     Выходит из ближайшего цикла или switch — break;
170 Возвращает ElementToReturn
```

<a id="sym-1582085"></a>

## TTypedElementList::GetBottomElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 178 · function

```
TTypedElement<BaseInterfaceType> TTypedElementList::GetBottomElement() const
```

AST · строки 178–190

```
180 Объявляет — TTypedElement<BaseInterfaceType> TempElement;
181 Цикл — for (int32 ElementIndex = Num() - 1; ElementIndex >= 0; --ElementIndex)
183   Вызывает GetElementAt(ElementIndex, TempElement)
184   Если (TempElement)
186     Выходит из ближайшего цикла или switch — break;
189 Возвращает TempElement
```

<a id="sym-1582086"></a>

## TTypedElementList::GetBottomElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 197 · function

```
TTypedElement<BaseInterfaceType> TTypedElementList::GetBottomElement(TFunctionRef<bool (const TTypedElement<BaseInterfaceType> &)> Predicate) const
```

AST · строки 197–211

```
199 Объявляет — TTypedElement<BaseInterfaceType> TempElement;
200 Объявляет — TTypedElement<BaseInterfaceType> ElementToReturn;
201 Цикл — for (int32 ElementIndex = Num() - 1; ElementIndex >= 0; --ElementIndex)
203   Вызывает GetElementAt(ElementIndex, TempElement)
204   Если (TempElement && Predicate(TempElement))
206     Записывает в ElementToReturn значение MoveTemp(TempElement)
207     Выходит из ближайшего цикла или switch — break;
210 Возвращает ElementToReturn
```

<a id="sym-1582087"></a>

## TTypedElementList::GetElementInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 219 · function

```
BaseInterfaceType * TTypedElementList::GetElementInterface(const FTypedElementHandle & InElementHandle) const
```

AST · строки 219–222

```
221 Возвращает Cast<BaseInterfaceType>(GetElementInterface(InElementHandle, BaseInterfaceType::UClassType::StaticClass()))
```

<a id="sym-1582088"></a>

## TTypedElementList::GetElementInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 227 · prototype

```
UObject * TTypedElementList::GetElementInterface(const HandleType & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581165)

Комментарий исходника

```
Get the element interface from the given handle.
```

<a id="sym-1582089"></a>

## TTypedElementList::HasElements

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 232 · prototype

```
bool TTypedElementList::HasElements(const TSubclassOf<UInterface> & InBaseInterfaceType={}) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581166)

Комментарий исходника

```
Test whether there are elements in this list, optionally filtering to elements that implement the given interface.
```

<a id="sym-1582090"></a>

## TTypedElementList::CountElements

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 237 · prototype

```
int32 TTypedElementList::CountElements(const TSubclassOf<UInterface> & InBaseInterfaceType={}) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581168)

Комментарий исходника

```
Count the number of elements in this list, optionally filtering to elements that implement the given interface.
```

<a id="sym-1582091"></a>

## TTypedElementList::HasElementsOfType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 242 · prototype

```
bool TTypedElementList::HasElementsOfType(const FName InElementTypeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581170)

Комментарий исходника

```
Test whether there are elements in this list of the given type.
```

<a id="sym-1582092"></a>

## TTypedElementList::HasElementsOfType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 243 · prototype

```
bool TTypedElementList::HasElementsOfType(const FTypedHandleTypeId InElementTypeId) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581171)

<a id="sym-1582093"></a>

## TTypedElementList::CountElementsOfType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 248 · prototype

```
int32 TTypedElementList::CountElementsOfType(const FName InElementTypeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581172)

Комментарий исходника

```
Count the number of elements in this list of the given type.
```

<a id="sym-1582094"></a>

## TTypedElementList::CountElementsOfType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 249 · prototype

```
int32 TTypedElementList::CountElementsOfType(const FTypedHandleTypeId InElementTypeId) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581173)

<a id="sym-1582095"></a>

## TTypedElementList::GetElementHandles

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 254 · prototype

```
TArray<HandleType> TTypedElementList::GetElementHandles(const TSubclassOf<UInterface> & InBaseInterfaceType={}) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581174)

Комментарий исходника

```
Get the handle of every element in this list, optionally filtering to elements that implement the given interface.
```

<a id="sym-1582096"></a>

## TTypedElementList::GetElementHandles

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 260 · function

```
void TTypedElementList::GetElementHandles(TArray<HandleType,ArrayAllocator> & OutArray,const TSubclassOf<UInterface> & InBaseInterfaceType={}) const
```

AST · строки 260–269

```
262 Вызывает OutArray.Reset()
263 Вызывает OutArray.Reserve(ElementHandles.Num())
264 Вызывает ForEachElementHandle([&OutArray](const HandleType& InElementHandle) { OutArray.Add(InElementHandle); return true; }, InBaseInterfaceType)
```

<a id="sym-1582097"></a>

## TTypedElementList::GetElementHandles::__anon3a2d053e0102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 265 · function

```
TTypedElementList::GetElementHandles::__anon3a2d053e0102(const HandleType& InElementHandle)
```

Лямбда AST · строки 265–268

```
264 Захват лямбды — [&OutArray]
266 Вызывает OutArray.Add(InElementHandle)
267 Возвращает true
```

<a id="sym-1582098"></a>

## TTypedElementList::ForEachElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 275 · prototype

```
void TTypedElementList::ForEachElementHandle(TFunctionRef<bool (const HandleType &)> InCallback,const TSubclassOf<UInterface> & InBaseInterfaceType={}) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581176)

Комментарий исходника

```
Enumerate the handle of every element in this list, optionally filtering to elements that implement the given interface.
@note Return true from the callback to continue enumeration.
```

<a id="sym-1582099"></a>

## TTypedElementList::ForEachElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 282 · function

```
void TTypedElementList::ForEachElement(TFunctionRef<bool (const TTypedElement<BaseInterfaceType> &)> InCallback) const
```

AST · строки 282–293

```
284 Объявляет — TTypedElement<BaseInterfaceType> TempElement;
285 Перебор — for (const HandleType& ElementHandle : ElementHandles)
287   Вызывает GetElement(ElementHandle, TempElement)
288   Если (TempElement && !InCallback(TempElement))
290     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1582100"></a>

## TTypedElementList::IsValidIndex

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 298 · function

```
bool TTypedElementList::IsValidIndex(const int32 InIndex) const
```

Возвращает результат ElementHandles.IsValidIndex с аргументами InIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает ElementHandles.IsValidIndex(InIndex)
```

<a id="sym-1582101"></a>

## TTypedElementList::Num

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 306 · function

```
int32 TTypedElementList::Num() const
```

Возвращает результат ElementHandles.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает ElementHandles.Num()
```

<a id="sym-1582102"></a>

## TTypedElementList::Shrink

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 314 · function

```
void TTypedElementList::Shrink()
```

AST · строки 314–318

```
316 Вызывает ElementCombinedIds.Shrink()
317 Вызывает ElementHandles.Shrink()
```

<a id="sym-1582103"></a>

## TTypedElementList::Reserve

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 323 · function

```
void TTypedElementList::Reserve(const int32 InSize)
```

AST · строки 323–327

```
325 Вызывает ElementCombinedIds.Reserve(InSize)
326 Вызывает ElementHandles.Reserve(InSize)
```

<a id="sym-1582104"></a>

## TTypedElementList::Empty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 332 · function

```
void TTypedElementList::Empty(const int32 InSlack=0)
```

AST · строки 332–350

```
335 Объявляет — const bool bWasEmpty = ElementHandles.IsEmpty();
336 Если (!bWasEmpty)
338   Вызывает NoteListMayChange()
341 Вызывает ElementCombinedIds.Empty(InSlack)
342 Вызывает ElementHandles.Empty(InSlack)
343 Вызывает ElementCounts.ClearCounters()
345 Если (!bWasEmpty)
347   Вызывает ElementCounts.ClearCounters()
348   Вызывает NoteListChanged(EChangeType::Cleared)
```

<a id="sym-1582105"></a>

## TTypedElementList::Reset

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 355 · function

```
void TTypedElementList::Reset()
```

AST · строки 355–366

```
358 Если (!ElementHandles.IsEmpty())
360   Вызывает NoteListMayChange()
361   Вызывает ElementCombinedIds.Reset()
362   Вызывает ElementHandles.Reset()
363   Вызывает ElementCounts.ClearCounters()
364   Вызывает NoteListChanged(EChangeType::Cleared)
```

<a id="sym-1582106"></a>

## TTypedElementList::Contains

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 371 · function

```
bool TTypedElementList::Contains(const FTypedElementId & InElementId) const
```

Возвращает результат ContainsElementImpl с аргументами InElementId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает ContainsElementImpl(InElementId)
```

<a id="sym-1582107"></a>

## TTypedElementList::Contains

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 379 · function

```
bool TTypedElementList::Contains(const HandleType & InElementHandle) const
```

AST · строки 379–382

```
381 Возвращает ContainsElementImpl(InElementHandle.GetId())
```

<a id="sym-1582108"></a>

## TTypedElementList::Contains

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 388 · function

```
bool TTypedElementList::Contains(const TTypedElementOwner<ElementDataType> & InElementOwner)
```

AST · строки 388–391

```
390 Возвращает ContainsElementImpl(InElementOwner.GetId())
```

<a id="sym-1582109"></a>

## TTypedElementList::Add

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 397 · function

```
bool TTypedElementList::Add(const HandleType & InElementHandle)
```

AST · строки 397–400

```
399 Возвращает AddElementImpl(CopyTemp(InElementHandle))
```

<a id="sym-1582110"></a>

## TTypedElementList::Add

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 406 · function

```
bool TTypedElementList::Add(HandleType && InElementHandle)
```

AST · строки 406–409

```
408 Возвращает AddElementImpl(MoveTemp(InElementHandle))
```

<a id="sym-1582111"></a>

## TTypedElementList::Add

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 416 · function

```
bool TTypedElementList::Add(const TTypedElementOwner<ElementDataType> & InElementOwner)
```

AST · строки 416–419

```
418 Возвращает AddElementImpl(InElementOwner.AcquireHandle())
```

<a id="sym-1582112"></a>

## TTypedElementList::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 424 · function

```
void TTypedElementList::Append(const TTypedElementListConstRef & InElementList)
```

AST · строки 424–437

```
426 Если (this != &InElementList.Get())
428   Объявляет — FLegacySyncScopedBatch LegacySyncBatch(*this);
430   Вызывает Reserve(Num() + InElementList->Num())
431   Вызывает InElementList->ForEachElementHandle([this](const HandleType& ElementHandle) { AddElementImpl(CopyTemp(ElementHandle)); return true; })
```

<a id="sym-1582113"></a>

## TTypedElementList::Append::__anon3a2d053e0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 432 · function

```
TTypedElementList::Append::__anon3a2d053e0202(const HandleType& ElementHandle)
```

Лямбда AST · строки 432–435

```
431 Захват лямбды — [this]
433 Вызывает AddElementImpl(CopyTemp(ElementHandle))
434 Возвращает true
```

<a id="sym-1582114"></a>

## TTypedElementList::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 442 · function

```
void TTypedElementList::Append(TArrayView<const HandleType> InElementHandles)
```

AST · строки 442–451

```
444 Объявляет — FLegacySyncScopedBatch LegacySyncBatch(*this);
446 Вызывает Reserve(Num() + InElementHandles.Num())
447 Перебор — for (const HandleType& ElementHandle : InElementHandles)
449   Вызывает AddElementImpl(CopyTemp(ElementHandle))
```

<a id="sym-1582115"></a>

## TTypedElementList::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 457 · function

```
void TTypedElementList::Append(const TArray<TTypedElementOwner<ElementDataType>> & InElementOwners)
```

AST · строки 457–460

```
459 Вызывает Append(MakeArrayView(InElementOwners))
```

<a id="sym-1582116"></a>

## TTypedElementList::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 466 · function

```
void TTypedElementList::Append(TArrayView<const TTypedElementOwner<ElementDataType>> InElementOwners)
```

AST · строки 466–475

```
468 Объявляет — FLegacySyncScopedBatch LegacySyncBatch(*this);
470 Вызывает Reserve(Num() + InElementOwners.Num())
471 Перебор — for (const TTypedElementOwner<ElementDataType>& ElementOwner : InElementOwners)
473   Вызывает AddElementImpl(ElementOwner.AcquireHandle())
```

<a id="sym-1582117"></a>

## TTypedElementList::Remove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 481 · function

```
bool TTypedElementList::Remove(const FTypedElementId & InElementId)
```

Возвращает результат RemoveElementImpl с аргументами InElementId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 481–484

```
483 Возвращает RemoveElementImpl(InElementId)
```

<a id="sym-1582118"></a>

## TTypedElementList::Remove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 490 · function

```
bool TTypedElementList::Remove(const HandleType & InElementHandle)
```

AST · строки 490–493

```
492 Возвращает RemoveElementImpl(InElementHandle.GetId())
```

<a id="sym-1582119"></a>

## TTypedElementList::Remove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 500 · function

```
bool TTypedElementList::Remove(const TTypedElementOwner<ElementDataType> & InElementOwner)
```

AST · строки 500–503

```
502 Возвращает RemoveElementImpl(InElementOwner.GetId())
```

<a id="sym-1582120"></a>

## TTypedElementList::RemoveAll

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 509 · function

```
int32 TTypedElementList::RemoveAll(TFunctionRef<bool (const HandleType &)> InPredicate)
```

Возвращает результат RemoveAllElementsImpl с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает RemoveAllElementsImpl(InPredicate)
```

<a id="sym-1582121"></a>

## TTypedElementList::RemoveAll

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 519 · function

```
int32 TTypedElementList::RemoveAll(TFunctionRef<bool (const TTypedElement<BaseInterfaceType> &)> InPredicate)
```

AST · строки 519–527

```
521 Объявляет — TTypedElement<BaseInterfaceType> TempElement;
522 Возвращает RemoveAllElementsImpl([this, &TempElement, &InPredicate](const HandleType& InElementHandle) { GetElement(InElementHandle, TempElement); return TempElement && InPredicate(TempElement); })
```

<a id="sym-1582122"></a>

## TTypedElementList::RemoveAll::__anon3a2d053e0302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 523 · function

```
TTypedElementList::RemoveAll::__anon3a2d053e0302(const HandleType& InElementHandle)
```

Лямбда AST · строки 523–526

```
522 Захват лямбды — [this, &TempElement, &InPredicate]
524 Вызывает GetElement(InElementHandle, TempElement)
525 Возвращает TempElement && InPredicate(TempElement)
```

<a id="sym-1582123"></a>

## TTypedElementList::GetCounter

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 532 · function

```
const FTypedElementCounter & TTypedElementList::GetCounter() const
```

Границы Ctags · строки 532–535

```
534 Возвращает ElementCounts
```

<a id="sym-1582124"></a>

## TTypedElementList::DECLARE_EVENT_OneParam

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 541 · prototype

```
TTypedElementList::DECLARE_EVENT_OneParam(TTypedElementList,FOnPreChange,const TTypedElementList &)
```

Явное объявление · строки 541–541

```
Объявляет событие. Аргументы объявления — (TTypedElementList,FOnPreChange,const TTypedElementList &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1582125"></a>

## TTypedElementList::OnPreChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 542 · function

```
FOnPreChange & TTypedElementList::OnPreChange()
```

Границы Ctags · строки 542–545

```
544 Возвращает OnPreChangeDelegate
```

<a id="sym-1582126"></a>

## TTypedElementList::DECLARE_EVENT_OneParam

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 551 · prototype

```
TTypedElementList::DECLARE_EVENT_OneParam(TTypedElementList,FOnChanged,const TTypedElementList &)
```

Явное объявление · строки 551–551

```
Объявляет событие. Аргументы объявления — (TTypedElementList,FOnChanged,const TTypedElementList &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1582127"></a>

## TTypedElementList::OnChanged

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 552 · function

```
FOnChanged & TTypedElementList::OnChanged()
```

Границы Ctags · строки 552–555

```
554 Возвращает OnChangedDelegate
```

<a id="sym-1582128"></a>

## TTypedElementList::NotifyPendingChanges

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 561 · prototype

```
bool TTypedElementList::NotifyPendingChanges()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581185)

Комментарий исходника

```
Invoke the delegate called whenever this element list has been changed.
@return true if a change notification was emitted
```

<a id="sym-1582129"></a>

## TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 569 · prototype

```
TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange()
```

Явное объявление · строки 569–569

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582130"></a>

## TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 570 · prototype

```
TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange(TTypedElementList & InTypeElementList)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581186)

<a id="sym-1582131"></a>

## TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 572 · prototype

```
TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange(const FScopedClearNewPendingChange &)
```

Явное объявление · строки 572–572

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582132"></a>

## TTypedElementList::FScopedClearNewPendingChange::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 573 · prototype

```
FScopedClearNewPendingChange & TTypedElementList::FScopedClearNewPendingChange::operator =(const FScopedClearNewPendingChange &)
```

Явное объявление · строки 573–573

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582133"></a>

## TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 575 · prototype

```
TTypedElementList::FScopedClearNewPendingChange::FScopedClearNewPendingChange(FScopedClearNewPendingChange && Other)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581187)

<a id="sym-1582134"></a>

## TTypedElementList::FScopedClearNewPendingChange::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 576 · prototype

```
FScopedClearNewPendingChange & TTypedElementList::FScopedClearNewPendingChange::operator =(FScopedClearNewPendingChange && Other)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581188)

<a id="sym-1582135"></a>

## TTypedElementList::FScopedClearNewPendingChange::~FScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 578 · prototype

```
TTypedElementList::FScopedClearNewPendingChange::~FScopedClearNewPendingChange()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581189)

<a id="sym-1582136"></a>

## TTypedElementList::FLegacySync::FLegacySync

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 626 · prototype

```
TTypedElementList::FLegacySync::FLegacySync(const TTypedElementList & InElementList)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581149)

<a id="sym-1582137"></a>

## TTypedElementList::FLegacySync::Private_EmitSyncEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 628 · prototype

```
void TTypedElementList::FLegacySync::Private_EmitSyncEvent(const ESyncType InSyncType,const HandleType & InElementHandle=HandleType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581151)

<a id="sym-1582138"></a>

## TTypedElementList::FLegacySync::DECLARE_EVENT_FourParams

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 630 · prototype

```
TTypedElementList::FLegacySync::DECLARE_EVENT_FourParams(FLegacySync,FOnSyncEvent,const TTypedElementList &,ESyncType,const HandleType &,bool)
```

Явное объявление · строки 630–630

```
Объявляет событие. Аргументы объявления — (FLegacySync,FOnSyncEvent,const TTypedElementList &,ESyncType,const HandleType &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:78  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1582139"></a>

## TTypedElementList::FLegacySync::OnSyncEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 631 · prototype

```
FOnSyncEvent & TTypedElementList::FLegacySync::OnSyncEvent()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581150)

<a id="sym-1582140"></a>

## TTypedElementList::FLegacySync::IsRunningBatchOperation

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 633 · prototype

```
bool TTypedElementList::FLegacySync::IsRunningBatchOperation() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581152)

<a id="sym-1582141"></a>

## TTypedElementList::FLegacySync::BeginBatchOperation

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 634 · prototype

```
void TTypedElementList::FLegacySync::BeginBatchOperation()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581153)

<a id="sym-1582142"></a>

## TTypedElementList::FLegacySync::EndBatchOperation

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 635 · prototype

```
void TTypedElementList::FLegacySync::EndBatchOperation(const bool InNotify=true)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581154)

<a id="sym-1582143"></a>

## TTypedElementList::FLegacySync::IsBatchOperationDirty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 636 · prototype

```
bool TTypedElementList::FLegacySync::IsBatchOperationDirty() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581155)

<a id="sym-1582144"></a>

## TTypedElementList::FLegacySync::ForceBatchOperationDirty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 637 · prototype

```
void TTypedElementList::FLegacySync::ForceBatchOperationDirty()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581156)

<a id="sym-1582145"></a>

## TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 655 · prototype

```
TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch(const TTypedElementList & InElementList,const bool InNotify=true)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581157)

<a id="sym-1582146"></a>

## TTypedElementList::FLegacySyncScopedBatch::~FLegacySyncScopedBatch

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 656 · prototype

```
TTypedElementList::FLegacySyncScopedBatch::~FLegacySyncScopedBatch()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581158)

<a id="sym-1582147"></a>

## TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 658 · prototype

```
TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch(const FLegacySyncScopedBatch &)
```

Явное объявление · строки 658–658

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582148"></a>

## TTypedElementList::FLegacySyncScopedBatch::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 659 · prototype

```
FLegacySyncScopedBatch & TTypedElementList::FLegacySyncScopedBatch::operator =(const FLegacySyncScopedBatch &)
```

Явное объявление · строки 659–659

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582149"></a>

## TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 661 · prototype

```
TTypedElementList::FLegacySyncScopedBatch::FLegacySyncScopedBatch(FLegacySyncScopedBatch &&)
```

Явное объявление · строки 661–661

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582150"></a>

## TTypedElementList::FLegacySyncScopedBatch::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 662 · prototype

```
FLegacySyncScopedBatch & TTypedElementList::FLegacySyncScopedBatch::operator =(FLegacySyncScopedBatch &&)
```

Явное объявление · строки 662–662

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582151"></a>

## TTypedElementList::FLegacySyncScopedBatch::IsDirty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 664 · prototype

```
bool TTypedElementList::FLegacySyncScopedBatch::IsDirty() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581159)

<a id="sym-1582152"></a>

## TTypedElementList::FLegacySyncScopedBatch::ForceDirty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 665 · prototype

```
void TTypedElementList::FLegacySyncScopedBatch::ForceDirty()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581160)

<a id="sym-1582153"></a>

## TTypedElementList::GetScopedClearNewPendingChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 675 · prototype

```
FScopedClearNewPendingChange TTypedElementList::GetScopedClearNewPendingChange()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581190)

Комментарий исходника

```
Get a scoped object that when destroyed it clear a pending change notification without emitting the notification if it happened during its lifecycle.
```

<a id="sym-1582154"></a>

## TTypedElementList::Legacy_GetSync

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 681 · prototype

```
FLegacySync & TTypedElementList::Legacy_GetSync()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581183)

Комментарий исходника

```
Access the interface to allow external systems (such as USelection) to receive immediate sync notifications as an element list is changed.
This exists purely as a bridging mechanism and shouldn't be relied on for new code. It is lazily created as needed.
```

<a id="sym-1582155"></a>

## TTypedElementList::Legacy_GetSyncPtr

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 687 · prototype

```
FLegacySync * TTypedElementList::Legacy_GetSyncPtr() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581184)

Комментарий исходника

```
Access the interface to allow external systems (such as USelection) to receive immediate sync notifications as an element list is changed.
This exists purely as a bridging mechanism and shouldn't be relied on for new code. This will return null if no legacy sync has been created for this instance.
```

<a id="sym-1582156"></a>

## TTypedElementList::Private_CreateElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 692 · prototype

```
TTypedElementListRef TTypedElementList::Private_CreateElementList(UTypedElementRegistry * InRegistry)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581161)

Комментарий исходника

```
Internal function used by the element registry to create an element list instance.
```

<a id="sym-1582157"></a>

## TTypedElementList::GetRegistry

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 694 · function

```
UTypedElementRegistry * TTypedElementList::GetRegistry() const
```

Возвращает результат Registry.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 694–697

```
696 Возвращает Registry.Get()
```

<a id="sym-1582158"></a>

## TTypedElementList::TTypedElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 721 · prototype

```
TTypedElementList::TTypedElementList(UTypedElementRegistry * InRegistry)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581162)

<a id="sym-1582159"></a>

## TTypedElementList::AddElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 723 · prototype

```
bool TTypedElementList::AddElementImpl(HandleType && InElementHandle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581177)

<a id="sym-1582160"></a>

## TTypedElementList::RemoveElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 724 · prototype

```
bool TTypedElementList::RemoveElementImpl(const FTypedElementId & InElementId)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581178)

<a id="sym-1582161"></a>

## TTypedElementList::RemoveAllElementsImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 725 · prototype

```
int32 TTypedElementList::RemoveAllElementsImpl(TFunctionRef<bool (const HandleType &)> InPredicate)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581180)

<a id="sym-1582162"></a>

## TTypedElementList::ContainsElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 726 · prototype

```
bool TTypedElementList::ContainsElementImpl(const FTypedElementId & InElementId) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581182)

<a id="sym-1582163"></a>

## TTypedElementList::NoteListMayChange

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 728 · prototype

```
void TTypedElementList::NoteListMayChange()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581191)

<a id="sym-1582164"></a>

## TTypedElementList::NoteListChanged

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 729 · prototype

```
void TTypedElementList::NoteListChanged(const EChangeType InChangeType,const HandleType & InElementHandle=HandleType ())
```

[Разбор связанной реализации](symbols-1582.md#sym-1581192)

<a id="sym-1582165"></a>

## UE::TypedElementFramework::ConvertToNativeTypedElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 782 · prototype

```
FTypedElementListPtr UE::TypedElementFramework::ConvertToNativeTypedElementList(const FScriptTypedElementListConstPtr & ScriptList)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581193)

Комментарий исходника

```
Functions to convert a script list to a native one
@note Only copies elements; does not copy any bindings!
```

<a id="sym-1582166"></a>

## UE::TypedElementFramework::ConvertToScriptTypedElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementList.h, строка 788 · prototype

```
FScriptTypedElementListPtr UE::TypedElementFramework::ConvertToScriptTypedElementList(const FTypedElementListConstPtr & NativeList)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581195)

Комментарий исходника

```
Functions to convert a script list to a native one
@note Only copies elements; does not copy any bindings!
```

<a id="sym-1582167"></a>

## FScriptTypedElementListProxy::FScriptTypedElementListProxy

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementListProxy.h, строка 22 · prototype

```
FScriptTypedElementListProxy::FScriptTypedElementListProxy()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582168"></a>

## FScriptTypedElementListProxy::FScriptTypedElementListProxy

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementListProxy.h, строка 24 · function

```
FScriptTypedElementListProxy::FScriptTypedElementListProxy(FScriptTypedElementListRef InElementList)
```

AST · строки 24–27

```
25 Инициализирует — : ElementList(MoveTemp(InElementList))
26 Пустое тело функции.
```

<a id="sym-1582169"></a>

## FScriptTypedElementListProxy::FScriptTypedElementListProxy

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementListProxy.h, строка 29 · function

```
FScriptTypedElementListProxy::FScriptTypedElementListProxy(FScriptTypedElementListConstRef InElementList)
```

AST · строки 29–32

```
30 Инициализирует — : ElementList(ConstCastSharedRef<FScriptTypedElementList>(InElementList))
31 Пустое тело функции.
```

<a id="sym-1582170"></a>

## FScriptTypedElementListProxy::GetElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementListProxy.h, строка 34 · function

```
FScriptTypedElementListPtr FScriptTypedElementListProxy::GetElementList()
```

AST · строки 34–37

```
36 Возвращает ElementList
```

<a id="sym-1582171"></a>

## FScriptTypedElementListProxy::GetElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementListProxy.h, строка 39 · function

```
FScriptTypedElementListConstPtr FScriptTypedElementListProxy::GetElementList() const
```

AST · строки 39–42

```
41 Возвращает ElementList
```

<a id="sym-1582172"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 32 · prototype

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581225)

<a id="sym-1582173"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 33 · prototype

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView(const MetaDataType & MetaData)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581226)

<a id="sym-1582174"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 34 · prototype

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView(const FString & MetaDataString)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581229)

<a id="sym-1582175"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 37 · prototype

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView(T && MetaDataValue)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582222)

Комментарий исходника

```
Explicit constructor. The provided type must match exactly to one of the available stored types.
```

<a id="sym-1582176"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 40 · prototype

```
bool UE::Editor::DataStorage::FMetaDataEntryView::IsSet() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581230)

Комментарий исходника

```
Returns true if set to a value, otherwise false.
```

<a id="sym-1582177"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::IsType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 43 · prototype

```
bool UE::Editor::DataStorage::FMetaDataEntryView::IsType() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582223)

Комментарий исходника

```
Checks if the stored value matches the requested type.
```

<a id="sym-1582178"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::TryGetExact

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 46 · prototype

```
const T * UE::Editor::DataStorage::FMetaDataEntryView::TryGetExact() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582224)

Комментарий исходника

```
Returns the value if the requested type matches exactly with the stored type, otherwise returns a nullptr.
```

<a id="sym-1582179"></a>

## UE::Editor::DataStorage::FMetaDataBase::AddImmutableData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 59 · prototype

```
bool UE::Editor::DataStorage::FMetaDataBase::AddImmutableData(FName Name,T && Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582180"></a>

## UE::Editor::DataStorage::FMetaDataBase::AddOrSetMutableData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 61 · prototype

```
void UE::Editor::DataStorage::FMetaDataBase::AddOrSetMutableData(FName Name,T && Value)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582221)

<a id="sym-1582181"></a>

## UE::Editor::DataStorage::FMetaDataBase::Find

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 63 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataBase::Find(FName Name) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581218)

<a id="sym-1582182"></a>

## UE::Editor::DataStorage::FMetaDataBase::Shrink

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 65 · prototype

```
void UE::Editor::DataStorage::FMetaDataBase::Shrink()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581219)

<a id="sym-1582183"></a>

## UE::Editor::DataStorage::FMetaDataBase::IsEmpty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 67 · prototype

```
bool UE::Editor::DataStorage::FMetaDataBase::IsEmpty() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581220)

<a id="sym-1582184"></a>

## UE::Editor::DataStorage::FMetaDataBase::FMetaDataBase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 70 · prototype

```
UE::Editor::DataStorage::FMetaDataBase::FMetaDataBase()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582185"></a>

## UE::Editor::DataStorage::FMetaDataBase::~FMetaDataBase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 71 · prototype

```
UE::Editor::DataStorage::FMetaDataBase::~FMetaDataBase()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582186"></a>

## UE::Editor::DataStorage::FColumnMetaData::FColumnMetaData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 94 · prototype

```
UE::Editor::DataStorage::FColumnMetaData::FColumnMetaData()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582187"></a>

## UE::Editor::DataStorage::FColumnMetaData::FColumnMetaData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 95 · prototype

```
UE::Editor::DataStorage::FColumnMetaData::FColumnMetaData(const UScriptStruct * InColumnType,EFlags InFlags)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581221)

<a id="sym-1582188"></a>

## UE::Editor::DataStorage::FColumnMetaData::Find

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 97 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FColumnMetaData::Find(FName Name) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581222)

<a id="sym-1582189"></a>

## UE::Editor::DataStorage::FColumnMetaData::GetColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 99 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::FColumnMetaData::GetColumnType() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581223)

<a id="sym-1582190"></a>

## UE::Editor::DataStorage::FColumnMetaData::IsEmpty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 101 · prototype

```
bool UE::Editor::DataStorage::FColumnMetaData::IsEmpty() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581224)

<a id="sym-1582191"></a>

## UE::Editor::DataStorage::FMetaDataView::~FMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 116 · prototype

```
UE::Editor::DataStorage::FMetaDataView::~FMetaDataView()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582192"></a>

## UE::Editor::DataStorage::FMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 118 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindGeneric(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581231)

<a id="sym-1582193"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 119 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581232)

<a id="sym-1582194"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 122 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumn(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582225)

<a id="sym-1582195"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 125 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581233)

Комментарий исходника

```
First tries FindForColumn and if unsuccessful, calls FindGeneric.
```

<a id="sym-1582196"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 128 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582226)

<a id="sym-1582197"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 130 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric(const TConstArrayView<TWeakObjectPtr<const UScriptStruct>> Columns,FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581234)

Комментарий исходника

```
Tries FindForColumn for each given column in order until successful, otherwise calls FindGeneric.
```

<a id="sym-1582198"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 133 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582227)

<a id="sym-1582199"></a>

## UE::Editor::DataStorage::FQueryMetaDataView::~FQueryMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 142 · prototype

```
UE::Editor::DataStorage::FQueryMetaDataView::~FQueryMetaDataView()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582200"></a>

## UE::Editor::DataStorage::FQueryMetaDataView::FQueryMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 144 · prototype

```
UE::Editor::DataStorage::FQueryMetaDataView::FQueryMetaDataView(const FQueryDescription & InQuery)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581235)

<a id="sym-1582201"></a>

## UE::Editor::DataStorage::FQueryMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 146 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FQueryMetaDataView::FindGeneric(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581236)

<a id="sym-1582202"></a>

## UE::Editor::DataStorage::FQueryMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 147 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FQueryMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581237)

<a id="sym-1582203"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::~FColumnsMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 160 · prototype

```
UE::Editor::DataStorage::FColumnsMetaDataView::~FColumnsMetaDataView()
```

Явное объявление · строки 160–160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582204"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 162 · prototype

```
UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView(TConstArrayView<TWeakObjectPtr<const UScriptStruct>> InColumns)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581238)

<a id="sym-1582205"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 163 · prototype

```
UE::Editor::DataStorage::FColumnsMetaDataView::FColumnsMetaDataView(TConstArrayView<TSharedPtr<FColumnMetaData>> InColumnsMetaData)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581239)

<a id="sym-1582206"></a>

## UE::Editor::DataStorage::FColumnsMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 164 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FColumnsMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581240)

<a id="sym-1582207"></a>

## UE::Editor::DataStorage::FGenericMetaDataView::~FGenericMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 178 · prototype

```
UE::Editor::DataStorage::FGenericMetaDataView::~FGenericMetaDataView()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582208"></a>

## UE::Editor::DataStorage::FGenericMetaDataView::FGenericMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 180 · prototype

```
UE::Editor::DataStorage::FGenericMetaDataView::FGenericMetaDataView(const FMetaData & InMetaData)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581245)

<a id="sym-1582209"></a>

## UE::Editor::DataStorage::FGenericMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 181 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FGenericMetaDataView::FindGeneric(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581246)

<a id="sym-1582210"></a>

## UE::Editor::DataStorage::FForwardingMetaDataView::~FForwardingMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 193 · prototype

```
UE::Editor::DataStorage::FForwardingMetaDataView::~FForwardingMetaDataView()
```

Явное объявление · строки 193–193

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582211"></a>

## UE::Editor::DataStorage::FForwardingMetaDataView::FForwardingMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 195 · prototype

```
UE::Editor::DataStorage::FForwardingMetaDataView::FForwardingMetaDataView(const FMetaDataView & InView)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581242)

<a id="sym-1582212"></a>

## UE::Editor::DataStorage::FForwardingMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 196 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FForwardingMetaDataView::FindGeneric(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581243)

<a id="sym-1582213"></a>

## UE::Editor::DataStorage::FForwardingMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 197 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FForwardingMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581244)

<a id="sym-1582214"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 211 · prototype

```
UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView(const ViewTypes &...InViews)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582228)

<a id="sym-1582215"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 212 · prototype

```
UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView(ViewTypes &&...InViews)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582229)

<a id="sym-1582216"></a>

## UE::Editor::DataStorage::FComboMetaDataView::Next

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 215 · prototype

```
FComboMetaDataView<ViewTypes...,NextViewType> UE::Editor::DataStorage::FComboMetaDataView::Next(NextViewType && NextView)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582230)

<a id="sym-1582217"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 217 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FComboMetaDataView::FindGeneric(FName AttributeName) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582232)

<a id="sym-1582218"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.h, строка 218 · prototype

```
FMetaDataEntryView UE::Editor::DataStorage::FComboMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582235)

<a id="sym-1582219"></a>

## UE::Editor::DataStorage::Private::AddDataToContainer

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 8 · function

```
void UE::Editor::DataStorage::Private::AddDataToContainer(TContainer & Container,FName Name,T Value)
```

AST · строки 8–43

```
10 Операция — using BaseType = std::remove_const_t<std::remove_reference_t<T>>;
12 Если (std::is_arithmetic_v<BaseType>)
14   Если (std::is_same_v<bool, BaseType>)
16     Вызывает Container.Add(Name, MetaDataType(TInPlaceType<bool>(), static_cast<bool>(Value)))
18   Иначе
18     Если (std::is_integral_v<BaseType>)
20       Если (std::is_signed_v<BaseType>)
22         Вызывает Container.Add(Name, MetaDataType(TInPlaceType<int64>(), static_cast<int64>(Value)))
24       Иначе
26         Вызывает Container.Add(Name, MetaDataType(TInPlaceType<uint64>(), static_cast<uint64>(Value)))
29     Иначе
29       Если (std::is_floating_point_v<BaseType>)
31         Вызывает Container.Add(Name, MetaDataType(TInPlaceType<double>(), static_cast<double>(Value)))
34 Иначе
34   Если (std::is_convertible_v<BaseType, FString>)
36     Вызывает Container.Add(Name, MetaDataType(TInPlaceType<FString>(), Forward<T>(Value)))
38   Иначе
41     Операция — static_assert(!std::is_same_v<T, T>, "Provided meta data type can't be stored in the Typed Element Data Storage.");
```

<a id="sym-1582220"></a>

## UE::Editor::DataStorage::ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 46 · function

```
UE::Editor::DataStorage::ENUM_CLASS_FLAGS(FColumnMetaData::EFlags)
```

Границы Ctags · строки 46–60

```
51 Если (!ImmutableData.Contains(Name))
53   Вызывает Private::AddDataToContainer(ImmutableData, Name, Forward<T>(Value))
54   Возвращает true
56 Иначе
58   Возвращает false
```

<a id="sym-1582221"></a>

## UE::Editor::DataStorage::FMetaDataBase::AddOrSetMutableData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 63 · function

```
void UE::Editor::DataStorage::FMetaDataBase::AddOrSetMutableData(FName Name,T && Value)
```

AST · строки 63–66

```
65 Вызывает Private::AddDataToContainer(MutableData, Name, Forward<T>(Value))
```

<a id="sym-1582222"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 75 · function

```
UE::Editor::DataStorage::FMetaDataEntryView::FMetaDataEntryView(T && MetaDataValue)
```

AST · строки 75–77

```
76 Инициализирует — : DataView(TInPlaceType<T>(), Forward<T>(MetaDataValue))
77 Пустое тело функции.
```

<a id="sym-1582223"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::IsType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 80 · function

```
bool UE::Editor::DataStorage::FMetaDataEntryView::IsType() const
```

AST · строки 80–83

```
82 Возвращает DataView.IsType<T>()
```

<a id="sym-1582224"></a>

## UE::Editor::DataStorage::FMetaDataEntryView::TryGetExact

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 86 · function

```
const T * UE::Editor::DataStorage::FMetaDataEntryView::TryGetExact() const
```

AST · строки 86–93

```
88 Если (std::is_same_v<T, const FString&>)
90   Возвращает DataView.TryGet<const FString*>()
92 Возвращает DataView.TryGet<T>()
```

<a id="sym-1582225"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 102 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumn(FName AttributeName) const
```

AST · строки 102–105

```
104 Возвращает FindForColumn(Column::StaticStruct(), AttributeName)
```

<a id="sym-1582226"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 108 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnOrGeneric(FName AttributeName) const
```

AST · строки 108–111

```
110 Возвращает FindForColumnOrGeneric(Column::StaticStruct(), AttributeName)
```

<a id="sym-1582227"></a>

## UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 114 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FMetaDataView::FindForColumnsOrGeneric(FName AttributeName) const
```

AST · строки 114–118

```
116 Объявляет — const TWeakObjectPtr<const UScriptStruct> ColumnStructs[] = { Columns::StaticStruct()... };
117 Возвращает FindForColumnsOrGeneric(ColumnStructs, AttributeName)
```

<a id="sym-1582228"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 127 · function

```
UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView(const ViewTypes &...InViews)
```

AST · строки 127–130

```
128 Инициализирует — : Views(InViews...)
129 Пустое тело функции.
```

<a id="sym-1582229"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 133 · function

```
UE::Editor::DataStorage::FComboMetaDataView::FComboMetaDataView(ViewTypes &&...InViews)
```

AST · строки 133–136

```
134 Инициализирует — : Views(Forward<ViewTypes>(InViews)...)
135 Пустое тело функции.
```

<a id="sym-1582230"></a>

## UE::Editor::DataStorage::FComboMetaDataView::Next

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 140 · function

```
FComboMetaDataView<ViewTypes...,NextViewType> UE::Editor::DataStorage::FComboMetaDataView::Next(NextViewType && NextView)
```

AST · строки 140–146

```
142 Возвращает Views.ApplyBefore([](const ViewTypes&... InViews, const NextViewType& InNextView) { return FComboMetaDataView<ViewTypes..., NextViewType>(InViews..., InNextView); }, Forward<NextViewType>(NextView))
```

<a id="sym-1582231"></a>

## UE::Editor::DataStorage::FComboMetaDataView::Next::__anonb2638cbe0102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 143 · function

```
UE::Editor::DataStorage::FComboMetaDataView::Next::__anonb2638cbe0102(const ViewTypes&... InViews, const NextViewType& InNextView)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — []
144 Возвращает FComboMetaDataView<ViewTypes..., NextViewType>(InViews..., InNextView)
```

<a id="sym-1582232"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindGeneric

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 149 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FComboMetaDataView::FindGeneric(FName AttributeName) const
```

AST · строки 149–162

```
151 Возвращает Views.ApplyAfter([&AttributeName](const ViewTypes&... InViews) { FMetaDataEntryView Result; auto Run = [](FName AttributeName, FMetaDataEntryView& Result, const auto& View) { Result = View.FindGeneric(AttributeName); return Result.IsSet(); }; (Run(AttributeName, Result, InViews) || ...); return Result; })
```

<a id="sym-1582233"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindGeneric::__anonb2638cbe0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 152 · function

```
UE::Editor::DataStorage::FComboMetaDataView::FindGeneric::__anonb2638cbe0202(const ViewTypes&... InViews)
```

Лямбда AST · строки 152–161

```
151 Захват лямбды — [&AttributeName]
153 Объявляет — FMetaDataEntryView Result;
154 Объявляет — auto Run = [](FName AttributeName, FMetaDataEntryView& Result, const auto& View) { Result = View.FindGeneric(AttributeName); return Result.IsSet(); };
159 Операция — (Run(AttributeName, Result, InViews) || ...)
160 Возвращает Result
```

<a id="sym-1582234"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindGeneric::__anonb2638cbe0202::__anonb2638cbe0302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 155 · function

```
UE::Editor::DataStorage::FComboMetaDataView::FindGeneric::__anonb2638cbe0202::__anonb2638cbe0302(FName AttributeName, FMetaDataEntryView& Result, const auto& View)
```

Лямбда AST · строки 155–158

```
154 Захват лямбды — []
156 Записывает в Result значение View.FindGeneric(AttributeName)
157 Возвращает Result.IsSet()
```

<a id="sym-1582235"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindForColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 165 · function

```
FMetaDataEntryView UE::Editor::DataStorage::FComboMetaDataView::FindForColumn(TWeakObjectPtr<const UScriptStruct> Column,FName AttributeName) const
```

AST · строки 165–178

```
167 Возвращает Views.ApplyAfter([&Column, &AttributeName](const ViewTypes&... InViews) { FMetaDataEntryView Result; auto Run = [](TWeakObjectPtr<const UScriptStruct> Column, FName AttributeName, FMetaDataEntryView& Result, const auto& View) { Result = View.FindForColumn(Column, AttributeName); return Result.IsSet(); }; (Run(Column, AttributeName, Result, InViews) || ...); return Result; })
```

<a id="sym-1582236"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindForColumn::__anonb2638cbe0402

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 168 · function

```
UE::Editor::DataStorage::FComboMetaDataView::FindForColumn::__anonb2638cbe0402(const ViewTypes&... InViews)
```

Лямбда AST · строки 168–177

```
167 Захват лямбды — [&Column, &AttributeName]
169 Объявляет — FMetaDataEntryView Result;
170 Объявляет — auto Run = [](TWeakObjectPtr<const UScriptStruct> Column, FName AttributeName, FMetaDataEntryView& Result, const auto& View) { Result = View.FindForColumn(Column, AttributeName); return Result.IsSet(); };
175 Операция — (Run(Column, AttributeName, Result, InViews) || ...)
176 Возвращает Result
```

<a id="sym-1582237"></a>

## UE::Editor::DataStorage::FComboMetaDataView::FindForColumn::__anonb2638cbe0402::__anonb2638cbe0502

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementMetaData.inl, строка 171 · function

```
UE::Editor::DataStorage::FComboMetaDataView::FindForColumn::__anonb2638cbe0402::__anonb2638cbe0502(TWeakObjectPtr<const UScriptStruct> Column, FName AttributeName, FMetaDataEntryView& Result, const auto& View)
```

Лямбда AST · строки 171–174

```
170 Захват лямбды — []
172 Записывает в Result значение View.FindForColumn(Column, AttributeName)
173 Возвращает Result.IsSet()
```

<a id="sym-1582238"></a>

## TTypedElementOwnerScopedAccessImpl::TTypedElementOwnerScopedAccessImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 19 · function

```
TTypedElementOwnerScopedAccessImpl::TTypedElementOwnerScopedAccessImpl(FTransactionallySafeCriticalSection * InSynchObject)
```

AST · строки 19–24

```
20 Инициализирует — : SynchObject(InSynchObject)
22 Вызывает check(SynchObject)
23 Вызывает SynchObject->Lock()
```

<a id="sym-1582239"></a>

## TTypedElementOwnerScopedAccessImpl::~TTypedElementOwnerScopedAccessImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 26 · function

```
TTypedElementOwnerScopedAccessImpl::~TTypedElementOwnerScopedAccessImpl()
```

AST · строки 26–32

```
28 Если (SynchObject)
30   Вызывает SynchObject->Unlock()
```

<a id="sym-1582240"></a>

## TTypedElementOwnerScopedAccessImpl::TTypedElementOwnerScopedAccessImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 34 · prototype

```
TTypedElementOwnerScopedAccessImpl::TTypedElementOwnerScopedAccessImpl(const TTypedElementOwnerScopedAccessImpl &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582241"></a>

## TTypedElementOwnerScopedAccessImpl::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 35 · prototype

```
TTypedElementOwnerScopedAccessImpl & TTypedElementOwnerScopedAccessImpl::operator =(const TTypedElementOwnerScopedAccessImpl &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582242"></a>

## TTypedElementOwnerScopedAccessImpl::TTypedElementOwnerScopedAccessImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 37 · function

```
TTypedElementOwnerScopedAccessImpl::TTypedElementOwnerScopedAccessImpl(TTypedElementOwnerScopedAccessImpl && InOther)
```

AST · строки 37–43

```
38 Инициализирует — : SynchObject(InOther.SynchObject) , ElementOwner(InOther.ElementOwner)
41 Записывает в InOther.SynchObject значение nullptr
42 Записывает в InOther.ElementOwner значение nullptr
```

<a id="sym-1582243"></a>

## TTypedElementOwnerScopedAccessImpl::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 45 · prototype

```
TTypedElementOwnerScopedAccessImpl & TTypedElementOwnerScopedAccessImpl::operator =(TTypedElementOwnerScopedAccessImpl &&)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582244"></a>

## TTypedElementOwnerScopedAccessImpl::operator bool

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 47 · function

```
TTypedElementOwnerScopedAccessImpl::operator bool() const
```

Возвращает результат IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–50

```
49 Возвращает IsSet()
```

<a id="sym-1582245"></a>

## TTypedElementOwnerScopedAccessImpl::IsSet

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 52 · function

```
bool TTypedElementOwnerScopedAccessImpl::IsSet() const
```

Результат определяет оператор != для левого операнда ElementOwner и правого операнда nullptr.

AST · строки 52–55

```
54 Возвращает ElementOwner != nullptr
```

<a id="sym-1582246"></a>

## TTypedElementOwnerScopedAccessImpl::operator *

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 57 · function

```
ElementOwnerType & TTypedElementOwnerScopedAccessImpl::operator *() const
```

Границы Ctags · строки 57–61

```
59 Вызывает check(ElementOwner)
60 Возвращает *ElementOwner
```

<a id="sym-1582247"></a>

## TTypedElementOwnerScopedAccessImpl::operator ->

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 63 · function

```
ElementOwnerType * TTypedElementOwnerScopedAccessImpl::operator ->() const
```

AST · строки 63–67

```
65 Вызывает check(ElementOwner)
66 Возвращает ElementOwner
```

<a id="sym-1582248"></a>

## TTypedElementOwnerScopedAccessImpl::Private_SetElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 69 · function

```
void TTypedElementOwnerScopedAccessImpl::Private_SetElementOwner(ElementOwnerType * InElementOwner)
```

AST · строки 69–82

```
71 Вызывает checkf(!ElementOwner, TEXT("Element owner was already set!"))
72 Записывает в ElementOwner значение InElementOwner
76 Вызывает check(SynchObject)
77 Если (!ElementOwner)
79   Вызывает SynchObject->Unlock()
80   Записывает в SynchObject значение nullptr
```

<a id="sym-1582249"></a>

## GetTypedElementOwnerStoreKeyDebugString

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 96 · function

```
FString GetTypedElementOwnerStoreKeyDebugString(const KeyDataType & InKey)
```

Возвращает результат TEXT с аргументами "<GetTypedElementOwnerStoreKeyDebugString not implemented for key type>". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает TEXT("<GetTypedElementOwnerStoreKeyDebugString not implemented for key type>")
```

<a id="sym-1582250"></a>

## GetTypedElementOwnerStoreKeyDebugString

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 101 · function

```
FString GetTypedElementOwnerStoreKeyDebugString(const UObject * InKey)
```

Возвращает результат InKey->GetPathName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает InKey->GetPathName()
```

<a id="sym-1582251"></a>

## TTypedElementOwnerStore::TTypedElementOwnerStore

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 116 · prototype

```
TTypedElementOwnerStore::TTypedElementOwnerStore()
```

Явное объявление · строки 116–116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582252"></a>

## TTypedElementOwnerStore::~TTypedElementOwnerStore

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 118 · function

```
TTypedElementOwnerStore::~TTypedElementOwnerStore()
```

AST · строки 118–121

```
120 Вызывает checkf(ElementOwnerMap.Num() == 0, TEXT("Element owners were still registered during destruction! This will leak elements, and you should unregister and destroy all elements prior to destruction!"))
```

<a id="sym-1582253"></a>

## TTypedElementOwnerStore::RegisterElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 128 · function

```
TTypedElementOwnerScopedAccess<ElementDataType> TTypedElementOwnerStore::RegisterElementOwner(const KeyDataType & InKey,TTypedElementOwner<ElementDataType> && InElementOwner)
```

AST · строки 128–135

```
130 Объявляет — TTypedElementOwnerScopedAccess<ElementDataType> ScopedAccess(&ElementOwnerMapCS);
131 Вызывает checkf(!ElementOwnerMap.Contains(InKey), TEXT("Element owner has already been registered for this key (%s)! This will leak elements, and you should unregister and destroy the old element owner for this instance before adding a new one!"), *GetTypedElementOwnerStoreKeyDebugString(InKey))
132 Вызывает checkf(InElementOwner, TEXT("Element owner passed to RegisterElementOwner was null for key (%s)! Element owners must be valid!"), *GetTypedElementOwnerStoreKeyDebugString(InKey))
133 Вызывает ScopedAccess.Private_SetElementOwner(&ElementOwnerMap.Add(InKey, MoveTemp(InElementOwner)))
134 Возвращает ScopedAccess
```

<a id="sym-1582254"></a>

## TTypedElementOwnerStore::UnregisterElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 141 · function

```
TTypedElementOwner<ElementDataType> TTypedElementOwnerStore::UnregisterElementOwner(const KeyDataType & InKey)
```

AST · строки 141–149

```
143 Объявляет — TTypedElementOwner<ElementDataType> ElementOwner;
145 Объявляет — UE::TScopeLock Lock(ElementOwnerMapCS);
146 Вызывает ElementOwnerMap.RemoveAndCopyValue(InKey, ElementOwner)
148 Возвращает ElementOwner
```

<a id="sym-1582255"></a>

## TTypedElementOwnerStore::UnregisterElementOwners

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 154 · function

```
void TTypedElementOwnerStore::UnregisterElementOwners(TFunctionRef<bool (const TTypedElementOwner<ElementDataType> &)> InShouldUnregisterElement,TFunctionRef<void (TTypedElementOwner<ElementDataType> &&)> InOnUnregisterElement)
```

AST · строки 154–165

```
156 Объявляет — UE::TScopeLock Lock(ElementOwnerMapCS);
157 Цикл — for (auto It = ElementOwnerMap.CreateIterator(); It; ++It)
159   Если (InShouldUnregisterElement(It->Value))
161     Вызывает InOnUnregisterElement(MoveTemp(It->Value))
162     Вызывает It.RemoveCurrent()
```

<a id="sym-1582256"></a>

## TTypedElementOwnerStore::FindOrRegisterElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 171 · function

```
TTypedElementOwnerScopedAccess<ElementDataType> TTypedElementOwnerStore::FindOrRegisterElementOwner(const KeyDataType & InKey,TFunctionRef<TTypedElementOwner<ElementDataType> ()> InCreateElement)
```

AST · строки 171–183

```
173 Объявляет — TTypedElementOwnerScopedAccess<ElementDataType> ScopedAccess(&ElementOwnerMapCS);
174 Если (const TTypedElementOwner<ElementDataType>* ExistingElement = ElementOwnerMap.Find(InKey))
176   Вызывает ScopedAccess.Private_SetElementOwner(ExistingElement)
178 Иначе
178   Если (TTypedElementOwner<ElementDataType> NewElement = InCreateElement())
180     Вызывает ScopedAccess.Private_SetElementOwner(&ElementOwnerMap.Add(InKey, MoveTemp(NewElement)))
182 Возвращает ScopedAccess
```

<a id="sym-1582257"></a>

## TTypedElementOwnerStore::FindElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 189 · function

```
TTypedElementOwnerScopedAccess<ElementDataType> TTypedElementOwnerStore::FindElementOwner(const KeyDataType & InKey) const
```

AST · строки 189–194

```
191 Объявляет — TTypedElementOwnerScopedAccess<ElementDataType> ScopedAccess(&ElementOwnerMapCS);
192 Вызывает ScopedAccess.Private_SetElementOwner(ElementOwnerMap.Find(InKey))
193 Возвращает ScopedAccess
```

<a id="sym-1582258"></a>

## TTypedElementOwnerStore::FindMutableElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 200 · function

```
TTypedElementOwnerScopedMutableAccess<ElementDataType> TTypedElementOwnerStore::FindMutableElementOwner(const KeyDataType & InKey)
```

AST · строки 200–205

```
202 Объявляет — TTypedElementOwnerScopedMutableAccess<ElementDataType> ScopedAccess(&ElementOwnerMapCS);
203 Вызывает ScopedAccess.Private_SetElementOwner(ElementOwnerMap.Find(InKey))
204 Возвращает ScopedAccess
```

<a id="sym-1582259"></a>

## TTypedElementOwnerStore::ContainsElementOwner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementOwnerStore.h, строка 210 · function

```
bool TTypedElementOwnerStore::ContainsElementOwner(const KeyDataType & InKey) const
```

AST · строки 210–214

```
212 Объявляет — UE::TScopeLock Lock(ElementOwnerMapCS);
213 Возвращает ElementOwnerMap.Contains(InKey)
```

<a id="sym-1582260"></a>

## UE::Editor::DataStorage::Queries::Type

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 109 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::Type(FTopLevelAssetPath Name)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581247)

<a id="sym-1582261"></a>

## UE::Editor::DataStorage::Queries::TypeOptional

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 110 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::TypeOptional(FTopLevelAssetPath Name)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581248)

<a id="sym-1582262"></a>

## UE::Editor::DataStorage::Queries::operator ""_Type

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 111 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::operator ""_Type(const char * Name,std::size_t NameSize)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581249)

<a id="sym-1582263"></a>

## UE::Editor::DataStorage::Queries::operator ""_TypeOptional

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 112 · prototype

```
const UScriptStruct * UE::Editor::DataStorage::Queries::operator ""_TypeOptional(const char * Name,std::size_t NameSize)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581250)

<a id="sym-1582264"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 128 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadOnly()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582409)

<a id="sym-1582265"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 129 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadOnly(const UClass * Target)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581252)

<a id="sym-1582266"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 130 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadOnly(TConstArrayView<const UClass * > Targets)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581253)

<a id="sym-1582267"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 132 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadWrite()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582410)

<a id="sym-1582268"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 133 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadWrite(const UClass * Target)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581254)

<a id="sym-1582269"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 134 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadWrite(TConstArrayView<const UClass * > Targets)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581255)

<a id="sym-1582270"></a>

## UE::Editor::DataStorage::Queries::FDependency::SubQuery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 136 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::SubQuery(QueryHandle Handle)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581256)

<a id="sym-1582271"></a>

## UE::Editor::DataStorage::Queries::FDependency::SubQuery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 137 · prototype

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::SubQuery(TConstArrayView<QueryHandle> Handles)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581257)

<a id="sym-1582272"></a>

## UE::Editor::DataStorage::Queries::FDependency::Compile

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 139 · prototype

```
FQueryDescription && UE::Editor::DataStorage::Queries::FDependency::Compile()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581258)

<a id="sym-1582273"></a>

## UE::Editor::DataStorage::Queries::FDependency::FDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 142 · prototype

```
UE::Editor::DataStorage::Queries::FDependency::FDependency(FQueryDescription * Query)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581251)

<a id="sym-1582274"></a>

## UE::Editor::DataStorage::Queries::IsSubjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 151 · prototype

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsSubjectOf(RelationTypeHandle RelationType)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581279)

<a id="sym-1582275"></a>

## UE::Editor::DataStorage::Queries::IsSubjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 152 · prototype

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsSubjectOf(RelationTypeHandle RelationType,RowHandle Object)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581280)

<a id="sym-1582276"></a>

## UE::Editor::DataStorage::Queries::IsObjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 153 · prototype

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsObjectOf(RelationTypeHandle RelationType)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581281)

<a id="sym-1582277"></a>

## UE::Editor::DataStorage::Queries::IsObjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 154 · prototype

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsObjectOf(RelationTypeHandle RelationType,RowHandle Subject)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581282)

<a id="sym-1582278"></a>

## UE::Editor::DataStorage::Queries::IsDescendantOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 155 · prototype

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsDescendantOf(RelationTypeHandle RelationType,RowHandle Ancestor,bool bIncludeSelf=false)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581283)

<a id="sym-1582279"></a>

## UE::Editor::DataStorage::Queries::IsAncestorOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 156 · prototype

```
FQueryDescription::FRelationPredicate UE::Editor::DataStorage::Queries::IsAncestorOf(RelationTypeHandle RelationType,RowHandle Descendant,bool bIncludeSelf=false)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581284)

<a id="sym-1582280"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 185 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FColumnBase Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581286)

Комментарий исходника

```
---- Produce FQueryExpression: column atom + relation predicate ----
```

<a id="sym-1582281"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 186 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FQueryDescription::FRelationPredicate & Lhs,FColumnBase Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581287)

<a id="sym-1582282"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 188 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FConditions & Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581288)

Комментарий исходника

```
---- Produce FQueryExpression: FConditions + relation predicate ----
```

<a id="sym-1582283"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 189 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FQueryDescription::FRelationPredicate & Lhs,const FConditions & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581289)

<a id="sym-1582284"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 191 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(const FQueryDescription::FRelationPredicate & Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581290)

Комментарий исходника

```
---- Produce FQueryExpression: relation predicate + relation predicate ----
```

<a id="sym-1582285"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 193 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FQueryExpression Lhs,const FQueryDescription::FRelationPredicate & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581291)

Комментарий исходника

```
---- Extend an existing FQueryExpression ----
```

<a id="sym-1582286"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 194 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FQueryExpression Lhs,FColumnBase Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581292)

<a id="sym-1582287"></a>

## UE::Editor::DataStorage::Queries::operator &&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 195 · prototype

```
FQueryExpression UE::Editor::DataStorage::Queries::operator &&(FQueryExpression Lhs,const FConditions & Rhs)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581293)

<a id="sym-1582288"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::DependsOn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 203 · prototype

```
FDependency UE::Editor::DataStorage::Queries::FSimpleQuery::DependsOn()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581294)

<a id="sym-1582289"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Compile

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 204 · prototype

```
FQueryDescription && UE::Editor::DataStorage::Queries::FSimpleQuery::Compile()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581295)

<a id="sym-1582290"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 207 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1583.md#sym-1582507) · [вариант 2](symbols-1583.md#sym-1582515)

<a id="sym-1582291"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 208 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const UScriptStruct * Target)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581260)

<a id="sym-1582292"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 209 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(TConstArrayView<const UScriptStruct * > Targets)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581261)

<a id="sym-1582293"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 212 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582508)

<a id="sym-1582294"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 213 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const UScriptStruct * Target)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581267)

<a id="sym-1582295"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 214 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(TConstArrayView<const UScriptStruct * > Targets)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581268)

<a id="sym-1582296"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 217 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const FDynamicColumnDescription & Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581269)

Комментарий исходника

```
Dynamic Column Support
```

<a id="sym-1582297"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 219 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const FName &)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582509)

<a id="sym-1582298"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 223 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const FName &)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582509)

Комментарий исходника

```
ValueTags not yet supported for Any
```

<a id="sym-1582299"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 225 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const FName &,const FName &)
```

Явное объявление · строки 225–225

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582300"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 228 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582510)

<a id="sym-1582301"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 230 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const UScriptStruct * Target)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581270)

<a id="sym-1582302"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 231 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(TConstArrayView<const UScriptStruct * > Targets)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581271)

<a id="sym-1582303"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 235 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const FName & Tag)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582513)

Комментарий исходника

```
ValueTags not yet supported for None
```

<a id="sym-1582304"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 237 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const FName & Tag,const FName & Value)
```

Явное объявление · строки 237–237

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582305"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 240 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const FDynamicColumnDescription & Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581272)

Комментарий исходника

```
Dynamic Column Support
```

<a id="sym-1582306"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 242 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const FName &)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582513)

<a id="sym-1582307"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 247 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FValueTag & Tag)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581266)

Комментарий исходника

```
Value Tags
============
Adds a filter to the query which must match a given ValueTag.  The value of the ValueTag will not be checked.
```

<a id="sym-1582308"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 250 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FValueTag & Tag,const FName & Value)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581262)

Комментарий исходника

```
Adds a filter to the query which must match a given ValueTag.  The value of the ValueTag must also match.
Note: The query can only match a single value.  Multiple value queries are not supported at this time.
```

<a id="sym-1582309"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 252 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const UEnum & Enum)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581263)

<a id="sym-1582310"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 253 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const UEnum & Enum,int64 Value)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581264)

<a id="sym-1582311"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 256 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FDynamicColumnDescription & Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581265)

Комментарий исходника

```
Dynamic Column support
```

<a id="sym-1582312"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 258 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FName &)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1583.md#sym-1582511) · [вариант 2](symbols-1583.md#sym-1582514)

<a id="sym-1582313"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 262 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FName & Tag)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582511)

Комментарий исходника

```
Adds a filter to the query which must match a given ValueTag.  The value of the DynamicTag will not be checked.
```

<a id="sym-1582314"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 266 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FName & Tag,const FName & Value)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582512)

Комментарий исходника

```
Adds a filter to the query which must match a given ValueTag.  The value of the DynamicTag must also match.
Note: The query can only match a single value.  Multiple value queries are not supported at this time.
```

<a id="sym-1582315"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 269 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1583.md#sym-1582507) · [вариант 2](symbols-1583.md#sym-1582515)

<a id="sym-1582316"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 272 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(EnumT EnumValue)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582516)

<a id="sym-1582317"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 275 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1583.md#sym-1582507) · [вариант 2](symbols-1583.md#sym-1582515)

<a id="sym-1582318"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 285 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf(RelationTypeHandle RelationType)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581273)

Комментарий исходника

```
Filter to rows that are subjects in relations of the given type.
E.g., IsSubjectOf(SubclassOfType) finds all rows that inherit from something.
```

<a id="sym-1582319"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 291 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsSubjectOf(RelationTypeHandle RelationType,RowHandle Object)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581274)

Комментарий исходника

```
Filter to rows that are subjects in relations of the given type where the object
is the specified row. E.g., IsSubjectOf(SubclassOfType, UObject) finds direct subclasses of UObject.
```

<a id="sym-1582320"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 297 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf(RelationTypeHandle RelationType)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581275)

Комментарий исходника

```
Filter to rows that are objects in relations of the given type.
E.g., IsObjectOf(SubclassOfType) finds all rows that have something inheriting from them.
```

<a id="sym-1582321"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 303 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsObjectOf(RelationTypeHandle RelationType,RowHandle Subject)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581276)

Комментарий исходника

```
Filter to rows that are objects in relations of the given type where the subject
is the specified row. E.g., IsObjectOf(SubclassOfType, UDerivedClass) finds UDerivedClass's parent.
```

<a id="sym-1582322"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsDescendantOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 316 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsDescendantOf(RelationTypeHandle RelationType,RowHandle Ancestor,bool bIncludeSelf=false)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581277)

Комментарий исходника

```
Filter to rows that are descendants of the specified ancestor in the given hierarchical relation.
Uses interval encoding for O(1) evaluation per row.
@param RelationType Must be a hierarchical relation type (HierarchyMode != EHierarchyMode::Disabled)
@param Ancestor The ancestor row to test against
@param bIncludeSelf If true, the ancestor itself will also match
```

<a id="sym-1582323"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::IsAncestorOf

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 324 · prototype

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::IsAncestorOf(RelationTypeHandle RelationType,RowHandle Descendant,bool bIncludeSelf=false)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581278)

Комментарий исходника

```
Filter to rows that are ancestors of the specified descendant in the given hierarchical relation.
@param RelationType Must be a hierarchical relation type (HierarchyMode != EHierarchyMode::Disabled)
@param Descendant The descendant row to test against
@param bIncludeSelf If true, the descendant itself will also match
```

<a id="sym-1582324"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::FSimpleQuery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 327 · prototype

```
UE::Editor::DataStorage::Queries::FSimpleQuery::FSimpleQuery(FQueryDescription * Query)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581259)

<a id="sym-1582325"></a>

## UE::Editor::DataStorage::Queries::FProcessor::FProcessor

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 336 · prototype

```
UE::Editor::DataStorage::Queries::FProcessor::FProcessor(EQueryTickPhase Phase,FName Group)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581296)

<a id="sym-1582326"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetPhase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 337 · prototype

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetPhase(EQueryTickPhase NewPhase)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581297)

<a id="sym-1582327"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetGroup

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 338 · prototype

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581298)

<a id="sym-1582328"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetBeforeGroup

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 339 · prototype

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetBeforeGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581299)

<a id="sym-1582329"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetAfterGroup

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 340 · prototype

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetAfterGroup(FName GroupName)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581300)

<a id="sym-1582330"></a>

## UE::Editor::DataStorage::Queries::FProcessor::SetExecutionMode

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 341 · prototype

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::SetExecutionMode(EExecutionMode Mode)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581301)

<a id="sym-1582331"></a>

## UE::Editor::DataStorage::Queries::FProcessor::MakeActivatable

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 342 · prototype

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::MakeActivatable(FName Name)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581302)

<a id="sym-1582332"></a>

## UE::Editor::DataStorage::Queries::FProcessor::BatchModifications

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 343 · prototype

```
FProcessor & UE::Editor::DataStorage::Queries::FProcessor::BatchModifications(bool bBatch)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581303)

<a id="sym-1582333"></a>

## UE::Editor::DataStorage::Queries::FObserver::FObserver

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 362 · prototype

```
UE::Editor::DataStorage::Queries::FObserver::FObserver(EEvent MonitorForEvent,const UScriptStruct * MonitoredColumn)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581304)

<a id="sym-1582334"></a>

## UE::Editor::DataStorage::Queries::FObserver::OnAdd

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 365 · prototype

```
FObserver UE::Editor::DataStorage::Queries::FObserver::OnAdd()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582411)

<a id="sym-1582335"></a>

## UE::Editor::DataStorage::Queries::FObserver::OnRemove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 367 · prototype

```
FObserver UE::Editor::DataStorage::Queries::FObserver::OnRemove()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582412)

<a id="sym-1582336"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetEvent

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 369 · prototype

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetEvent(EEvent MonitorForEvent)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581305)

<a id="sym-1582337"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 370 · prototype

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn(const UScriptStruct * MonitoredColumn)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581306)

<a id="sym-1582338"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 372 · prototype

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582413)

<a id="sym-1582339"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetExecutionMode

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 373 · prototype

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetExecutionMode(EExecutionMode Mode)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581307)

<a id="sym-1582340"></a>

## UE::Editor::DataStorage::Queries::FObserver::MakeActivatable

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 374 · prototype

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::MakeActivatable(FName Name)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581308)

<a id="sym-1582341"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::FPhaseAmble

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 390 · prototype

```
UE::Editor::DataStorage::Queries::FPhaseAmble::FPhaseAmble(ELocation InLocation,EQueryTickPhase InPhase)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581309)

<a id="sym-1582342"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::SetLocation

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 391 · prototype

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::SetLocation(ELocation NewLocation)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581310)

<a id="sym-1582343"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::SetPhase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 392 · prototype

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::SetPhase(EQueryTickPhase NewPhase)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581311)

<a id="sym-1582344"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::SetExecutionMode

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 393 · prototype

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::SetExecutionMode(EExecutionMode Mode)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581312)

<a id="sym-1582345"></a>

## UE::Editor::DataStorage::Queries::FPhaseAmble::MakeActivatable

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 394 · prototype

```
FPhaseAmble & UE::Editor::DataStorage::Queries::FPhaseAmble::MakeActivatable(FName Name)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581313)

<a id="sym-1582346"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::FQueryContextForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 406 · prototype

```
UE::Editor::DataStorage::Queries::FQueryContextForwarder::FQueryContextForwarder(const FQueryDescription & InDescription,IQueryContext & InParentContext)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582414)

<a id="sym-1582347"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::~FQueryContextForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 409 · prototype

```
UE::Editor::DataStorage::Queries::FQueryContextForwarder::~FQueryContextForwarder()
```

Явное объявление · строки 409–409

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582348"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 411 · prototype

```
const void * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumn(const UScriptStruct * ColumnType) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582415)

<a id="sym-1582349"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 412 · prototype

```
void * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableColumn(const UScriptStruct * ColumnType)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582416)

<a id="sym-1582350"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 413 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumns(TArrayView<char * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582417)

<a id="sym-1582351"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumnsUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 415 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumnsUnguarded(int32 TypeCount,char ** RetrievedAddresses,const TWeakObjectPtr<const UScriptStruct> * ColumnTypes,const EQueryAccessType * AccessTypes)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582418)

<a id="sym-1582352"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 418 · prototype

```
bool UE::Editor::DataStorage::Queries::FQueryContextForwarder::HasColumn(const UScriptStruct * ColumnType) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582419)

<a id="sym-1582353"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 420 · prototype

```
UObject * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableDependency(const UClass * DependencyClass)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582420)

<a id="sym-1582354"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 421 · prototype

```
const UObject * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependency(const UClass * DependencyClass)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582421)

<a id="sym-1582355"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependencies

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 422 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependencies(TArrayView<UObject * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UClass>> SubsystemTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582422)

<a id="sym-1582356"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowCount

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 425 · prototype

```
uint32 UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowCount() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582423)

<a id="sym-1582357"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowHandles

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 426 · prototype

```
TConstArrayView<RowHandle> UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowHandles() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582424)

<a id="sym-1582358"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRow

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 427 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRow(RowHandle Row)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582425)

<a id="sym-1582359"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRows

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 428 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRows(TConstArrayView<RowHandle> Rows)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582426)

<a id="sym-1582360"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 430 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582427)

<a id="sym-1582361"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 431 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582428)

<a id="sym-1582362"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 432 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582429)

<a id="sym-1582363"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 433 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582430)

<a id="sym-1582364"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::PushCommand

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 435 · prototype

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::PushCommand(void (* CommandFunction)(void *),void * CommandData)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582435)

<a id="sym-1582365"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 437 · prototype

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunQuery(QueryHandle Query)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582431)

<a id="sym-1582366"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 438 · prototype

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery(int32 SubqueryIndex)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582432)

<a id="sym-1582367"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 439 · prototype

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery(int32 SubqueryIndex,SubqueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582433)

<a id="sym-1582368"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 440 · prototype

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery(int32 SubqueryIndex,RowHandle Row,SubqueryCallbackRef Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582434)

<a id="sym-1582369"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::FCachedQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 450 · prototype

```
UE::Editor::DataStorage::Queries::FCachedQueryContext::FCachedQueryContext(const FQueryDescription & InDescription,IQueryContext & InParentContext)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582436)

<a id="sym-1582370"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::Register

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 454 · prototype

```
void UE::Editor::DataStorage::Queries::FCachedQueryContext::Register(FQueryDescription & Query)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582437)

<a id="sym-1582371"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedMutableDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 457 · prototype

```
Dependency & UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedMutableDependency()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582438)

<a id="sym-1582372"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 459 · prototype

```
const Dependency & UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedDependency() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582439)

<a id="sym-1582373"></a>

## UE::Editor::DataStorage::Queries::FQueryConditionQuery::DependsOn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 468 · prototype

```
FDependency UE::Editor::DataStorage::Queries::FQueryConditionQuery::DependsOn()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581314)

<a id="sym-1582374"></a>

## UE::Editor::DataStorage::Queries::FQueryConditionQuery::Compile

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 469 · prototype

```
FQueryDescription && UE::Editor::DataStorage::Queries::FQueryConditionQuery::Compile()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581315)

<a id="sym-1582375"></a>

## UE::Editor::DataStorage::Queries::FQueryConditionQuery::FQueryConditionQuery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 471 · prototype

```
UE::Editor::DataStorage::Queries::FQueryConditionQuery::FQueryConditionQuery(FQueryDescription * Query)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581316)

<a id="sym-1582376"></a>

## UE::Editor::DataStorage::Queries::Select::Select

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 480 · prototype

```
UE::Editor::DataStorage::Queries::Select::Select()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581317)

<a id="sym-1582377"></a>

## UE::Editor::DataStorage::Queries::Select::Select

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 484 · prototype

```
UE::Editor::DataStorage::Queries::Select::Select(FName Name,const CallbackType & Type,Function && Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582500)

Комментарий исходника

```
Select the columns to operate one, giving read - only or read / write access.
```

<a id="sym-1582378"></a>

## UE::Editor::DataStorage::Queries::Select::Select

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 487 · prototype

```
UE::Editor::DataStorage::Queries::Select::Select(FName Name,const CallbackType & Type,Class * Instance,Function && Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582501)

Комментарий исходника

```
Select the columns to operate one, giving read - only or read / write access.
```

<a id="sym-1582379"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 491 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582502)

Комментарий исходника

```
Request read-only access to the listed columns.
```

<a id="sym-1582380"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 493 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const UScriptStruct * Target)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581318)

Комментарий исходника

```
Request read-only access to the listed columns.
```

<a id="sym-1582381"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 495 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(TConstArrayView<const UScriptStruct * > Targets)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581319)

Комментарий исходника

```
Request read-only access to the listed columns.
```

<a id="sym-1582382"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 496 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const FDynamicColumnDescription & Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581320)

<a id="sym-1582383"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 502 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(EOptional Optional)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582503)

Комментарий исходника

```
Request read-only access to the listed columns. If optional is true read access will be given if the column is in the table but
it will not be used for finding matching tables. Columns bound with optional can not be bound to a query callback argument.
```

<a id="sym-1582384"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 507 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const UScriptStruct * Target,EOptional Optional)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581321)

Комментарий исходника

```
Request read-only access to the listed columns. If optional is true read access will be given if the column is in the table but
it will not be used for finding matching tables. Columns bound with optional can not be bound to a query callback argument.
```

<a id="sym-1582385"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 512 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(TConstArrayView<const UScriptStruct * > Targets,EOptional Optional)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581322)

Комментарий исходника

```
Request read-only access to the listed columns. If optional is true read access will be given if the column is in the table but
it will not be used for finding matching tables. Columns bound with optional can not be bound to a query callback argument.
```

<a id="sym-1582386"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 514 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const FName & Identifier)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582504)

<a id="sym-1582387"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 516 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582502)

<a id="sym-1582388"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 519 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582505)

Комментарий исходника

```
Request read and write access to the listed columns.
```

<a id="sym-1582389"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 521 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(const UScriptStruct * Target)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581323)

Комментарий исходника

```
Request read and write access to the listed columns.
```

<a id="sym-1582390"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 523 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(TConstArrayView<const UScriptStruct * > Targets)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581324)

Комментарий исходника

```
Request read and write access to the listed columns.
```

<a id="sym-1582391"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 524 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(const FDynamicColumnDescription & Description)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581325)

<a id="sym-1582392"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 526 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(const FName & Identifier)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582506)

<a id="sym-1582393"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 528 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582505)

<a id="sym-1582394"></a>

## UE::Editor::DataStorage::Queries::Select::Where

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 531 · prototype

```
FQueryConditionQuery UE::Editor::DataStorage::Queries::Select::Where(Queries::FConditions Condition)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581329)

Комментарий исходника

```
Query Condition API
```

<a id="sym-1582395"></a>

## UE::Editor::DataStorage::Queries::Select::Where

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 532 · prototype

```
FQueryConditionQuery UE::Editor::DataStorage::Queries::Select::Where(Queries::FQueryExpression Expression)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581330)

<a id="sym-1582396"></a>

## UE::Editor::DataStorage::Queries::Select::Compile

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 534 · prototype

```
FQueryDescription && UE::Editor::DataStorage::Queries::Select::Compile()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581331)

<a id="sym-1582397"></a>

## UE::Editor::DataStorage::Queries::Select::Where

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 535 · prototype

```
FSimpleQuery UE::Editor::DataStorage::Queries::Select::Where()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581326)

<a id="sym-1582398"></a>

## UE::Editor::DataStorage::Queries::Select::DependsOn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 536 · prototype

```
FDependency UE::Editor::DataStorage::Queries::Select::DependsOn()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581327)

<a id="sym-1582399"></a>

## UE::Editor::DataStorage::Queries::Select::AccessesHierarchy

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 537 · prototype

```
Select & UE::Editor::DataStorage::Queries::Select::AccessesHierarchy(const FName & HierarchyName)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581328)

<a id="sym-1582400"></a>

## UE::Editor::DataStorage::Queries::Count::Count

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 547 · prototype

```
UE::Editor::DataStorage::Queries::Count::Count()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581332)

<a id="sym-1582401"></a>

## UE::Editor::DataStorage::Queries::Count::Where

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 549 · prototype

```
FSimpleQuery UE::Editor::DataStorage::Queries::Count::Where()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581333)

<a id="sym-1582402"></a>

## UE::Editor::DataStorage::Queries::Count::DependsOn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 550 · prototype

```
FDependency UE::Editor::DataStorage::Queries::Count::DependsOn()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581334)

<a id="sym-1582403"></a>

## UE::Editor::DataStorage::Queries::CreateDirectQueryCallbackBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 557 · prototype

```
AUTORTFM_INFER DirectQueryCallback UE::Editor::DataStorage::Queries::CreateDirectQueryCallbackBinding(Function && Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582404"></a>

## UE::Editor::DataStorage::Queries::CreateSubqueryCallbackBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 559 · prototype

```
AUTORTFM_INFER SubqueryCallback UE::Editor::DataStorage::Queries::CreateSubqueryCallbackBinding(Function && Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582405"></a>

## UE::Editor::DataStorage::Queries::MergeQueries

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.h, строка 563 · prototype

```
bool UE::Editor::DataStorage::Queries::MergeQueries(FQueryDescription & Destination,const FQueryDescription & Source,FText * OutErrorMessage=nullptr)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581354)

Комментарий исходника

```
Merge the two input queries by copying the source query into the destination query. If the merge is not possible the original data will be
preserved and an optional error message can be requested
```

<a id="sym-1582406"></a>

## UE::Editor::DataStorage::Queries::Private::GetVarArgIndex

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 23 · function

```
uint32 UE::Editor::DataStorage::Queries::Private::GetVarArgIndex()
```

AST · строки 23–33

```
25 Если (std::is_same_v<Target, ArgsCurrent>)
27   Возвращает 0
29 Иначе
31   Возвращает 1 + GetVarArgIndex<Target, ArgsRemainder...>()
```

<a id="sym-1582407"></a>

## UE::Editor::DataStorage::Queries::Private::GetAccessType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 36 · function

```
EQueryAccessType UE::Editor::DataStorage::Queries::Private::GetAccessType()
```

AST · строки 36–47

```
38 Операция — using BaseType = typename std::remove_reference_t<Type>;
39 Если (std::is_const_v<BaseType>)
41   Возвращает EQueryAccessType::ReadOnly
43 Иначе
45   Возвращает EQueryAccessType::ReadWrite
```

<a id="sym-1582408"></a>

## UE::Editor::DataStorage::Queries::Private::GetDependencyFlags

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 50 · function

```
EQueryDependencyFlags UE::Editor::DataStorage::Queries::Private::GetDependencyFlags()
```

AST · строки 50–70

```
52 Операция — using BaseType = typename std::remove_reference_t<Type>;
53 Операция — using SubsystemTraits = TTypedElementSubsystemTraits<std::remove_const_t<BaseType>>;
55 Объявляет — EQueryDependencyFlags Result = EQueryDependencyFlags::None;
56 Если (SubsystemTraits::RequiresGameThread())
58   Вызывает EnumAddFlags(Result, EQueryDependencyFlags::GameThreadBound)
60 Если (SubsystemTraits::IsHotReloadable())
62   Вызывает EnumAddFlags(Result, EQueryDependencyFlags::AlwaysRefresh)
64 Если (std::is_const_v<BaseType>)
66   Вызывает EnumAddFlags(Result, EQueryDependencyFlags::ReadOnly)
69 Возвращает Result
```

<a id="sym-1582409"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 78 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadOnly()
```

Границы Ctags · строки 78–82

```
80 Вызывает ReadOnly({ TargetTypes::StaticClass()... })
81 Возвращает *this
```

<a id="sym-1582410"></a>

## UE::Editor::DataStorage::Queries::FDependency::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 85 · function

```
FDependency & UE::Editor::DataStorage::Queries::FDependency::ReadWrite()
```

Границы Ctags · строки 85–89

```
87 Вызывает ReadWrite({ TargetTypes::StaticClass()... })
88 Возвращает *this
```

<a id="sym-1582411"></a>

## UE::Editor::DataStorage::Queries::FObserver::OnAdd

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 97 · function

```
FObserver UE::Editor::DataStorage::Queries::FObserver::OnAdd()
```

AST · строки 97–100

```
99 Возвращает FObserver(FObserver::EEvent::Add, ColumnType::StaticStruct())
```

<a id="sym-1582412"></a>

## UE::Editor::DataStorage::Queries::FObserver::OnRemove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 103 · function

```
FObserver UE::Editor::DataStorage::Queries::FObserver::OnRemove()
```

AST · строки 103–106

```
105 Возвращает FObserver(FObserver::EEvent::Remove, ColumnType::StaticStruct())
```

<a id="sym-1582413"></a>

## UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 109 · function

```
FObserver & UE::Editor::DataStorage::Queries::FObserver::SetMonitoredColumn()
```

Границы Ctags · строки 109–112

```
111 Возвращает SetMonitoredColumn(ColumnType::StaticStruct())
```

<a id="sym-1582414"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::FQueryContextForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 119 · function

```
UE::Editor::DataStorage::Queries::FQueryContextForwarder::FQueryContextForwarder(const FQueryDescription & InDescription,IQueryContext & InParentContext)
```

AST · строки 119–124

```
122 Инициализирует — : ParentContext(InParentContext) , Description(InDescription)
124 Пустое тело функции.
```

<a id="sym-1582415"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 126 · function

```
const void * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат ParentContext.GetColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает ParentContext.GetColumn(ColumnType)
```

<a id="sym-1582416"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 131 · function

```
void * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableColumn(const UScriptStruct * ColumnType)
```

Возвращает результат ParentContext.GetMutableColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает ParentContext.GetMutableColumn(ColumnType)
```

<a id="sym-1582417"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 136 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumns(TArrayView<char * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UScriptStruct>> ColumnTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Передаёт управление ParentContext.GetColumns с аргументами RetrievedAddresses, ColumnTypes, AccessTypes. Сам вызов записан как отдельная инструкция.

AST · строки 136–140

```
139 Вызывает ParentContext.GetColumns(RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-1582418"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumnsUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 142 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetColumnsUnguarded(int32 TypeCount,char ** RetrievedAddresses,const TWeakObjectPtr<const UScriptStruct> * ColumnTypes,const EQueryAccessType * AccessTypes)
```

Передаёт управление ParentContext.GetColumnsUnguarded с аргументами TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes. Сам вызов записан как отдельная инструкция.

AST · строки 142–146

```
145 Вызывает ParentContext.GetColumnsUnguarded(TypeCount, RetrievedAddresses, ColumnTypes, AccessTypes)
```

<a id="sym-1582419"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::HasColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 148 · function

```
bool UE::Editor::DataStorage::Queries::FQueryContextForwarder::HasColumn(const UScriptStruct * ColumnType) const
```

Возвращает результат ParentContext.HasColumn с аргументами ColumnType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает ParentContext.HasColumn(ColumnType)
```

<a id="sym-1582420"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 153 · function

```
UObject * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetMutableDependency(const UClass * DependencyClass)
```

Возвращает результат ParentContext.GetMutableDependency с аргументами DependencyClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает ParentContext.GetMutableDependency(DependencyClass)
```

<a id="sym-1582421"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 158 · function

```
const UObject * UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependency(const UClass * DependencyClass)
```

Возвращает результат ParentContext.GetDependency с аргументами DependencyClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает ParentContext.GetDependency(DependencyClass)
```

<a id="sym-1582422"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependencies

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 163 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetDependencies(TArrayView<UObject * > RetrievedAddresses,TConstArrayView<TWeakObjectPtr<const UClass>> DependencyTypes,TConstArrayView<EQueryAccessType> AccessTypes)
```

Передаёт управление ParentContext.GetDependencies с аргументами RetrievedAddresses, DependencyTypes, AccessTypes. Сам вызов записан как отдельная инструкция.

AST · строки 163–167

```
166 Вызывает ParentContext.GetDependencies(RetrievedAddresses, DependencyTypes, AccessTypes)
```

<a id="sym-1582423"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowCount

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 169 · function

```
uint32 UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowCount() const
```

Возвращает результат ParentContext.GetRowCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает ParentContext.GetRowCount()
```

<a id="sym-1582424"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowHandles

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 174 · function

```
TConstArrayView<RowHandle> UE::Editor::DataStorage::Queries::FQueryContextForwarder::GetRowHandles() const
```

Возвращает результат ParentContext.GetRowHandles без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает ParentContext.GetRowHandles()
```

<a id="sym-1582425"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRow

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 179 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRow(RowHandle Row)
```

Передаёт управление ParentContext.RemoveRow с аргументами Row. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает ParentContext.RemoveRow(Row)
```

<a id="sym-1582426"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRows

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 184 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveRows(TConstArrayView<RowHandle> Rows)
```

Передаёт управление ParentContext.RemoveRows с аргументами Rows. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает ParentContext.RemoveRows(Rows)
```

<a id="sym-1582427"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 189 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление ParentContext.AddColumns с аргументами Row, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает ParentContext.AddColumns(Row, ColumnTypes)
```

<a id="sym-1582428"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 194 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::AddColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление ParentContext.AddColumns с аргументами Rows, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает ParentContext.AddColumns(Rows, ColumnTypes)
```

<a id="sym-1582429"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 199 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns(RowHandle Row,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление ParentContext.RemoveColumns с аргументами Row, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает ParentContext.RemoveColumns(Row, ColumnTypes)
```

<a id="sym-1582430"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 204 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::RemoveColumns(TConstArrayView<RowHandle> Rows,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Передаёт управление ParentContext.RemoveColumns с аргументами Rows, ColumnTypes. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает ParentContext.RemoveColumns(Rows, ColumnTypes)
```

<a id="sym-1582431"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunQuery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 209 · function

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunQuery(QueryHandle Query)
```

Возвращает результат ParentContext.RunQuery с аргументами Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает ParentContext.RunQuery(Query)
```

<a id="sym-1582432"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 214 · function

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery(int32 SubqueryIndex)
```

Возвращает результат ParentContext.RunSubquery с аргументами SubqueryIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает ParentContext.RunSubquery(SubqueryIndex)
```

<a id="sym-1582433"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 219 · function

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery(int32 SubqueryIndex,SubqueryCallbackRef Callback)
```

Возвращает результат ParentContext.RunSubquery с аргументами SubqueryIndex, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–223

```
222 Возвращает ParentContext.RunSubquery(SubqueryIndex, Callback)
```

<a id="sym-1582434"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 225 · function

```
FQueryResult UE::Editor::DataStorage::Queries::FQueryContextForwarder::RunSubquery(int32 SubqueryIndex,RowHandle Row,SubqueryCallbackRef Callback)
```

Возвращает результат ParentContext.RunSubquery с аргументами SubqueryIndex, Row, Callback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–229

```
228 Возвращает ParentContext.RunSubquery(SubqueryIndex, Row, Callback)
```

<a id="sym-1582435"></a>

## UE::Editor::DataStorage::Queries::FQueryContextForwarder::PushCommand

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 231 · function

```
void UE::Editor::DataStorage::Queries::FQueryContextForwarder::PushCommand(void (* CommandFunction)(void *),void * CommandData)
```

Возвращает результат ParentContext.PushCommand с аргументами CommandFunction, CommandData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает ParentContext.PushCommand(CommandFunction, CommandData)
```

<a id="sym-1582436"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::FCachedQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 241 · function

```
UE::Editor::DataStorage::Queries::FCachedQueryContext::FCachedQueryContext(const FQueryDescription & InDescription,IQueryContext & InParentContext)
```

AST · строки 241–245

```
244 Инициализирует — : FQueryContextForwarder(InDescription, InParentContext)
245 Пустое тело функции.
```

<a id="sym-1582437"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::Register

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 248 · function

```
void UE::Editor::DataStorage::Queries::FCachedQueryContext::Register(FQueryDescription & Query)
```

AST · строки 248–257

```
250 Вызывает Query.DependencyTypes.Reserve(sizeof...(Dependencies))
251 Вызывает Query.DependencyFlags.Reserve(sizeof...(Dependencies))
253 Операция — ( Query.DependencyTypes.Emplace(Dependencies::StaticClass()), ... )
254 Операция — ( Query.DependencyFlags.Emplace(Private::GetDependencyFlags<Dependencies>()), ... )
256 Вызывает Query.CachedDependencies.AddDefaulted(sizeof...(Dependencies))
```

<a id="sym-1582438"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedMutableDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 261 · function

```
Dependency & UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedMutableDependency()
```

Границы Ctags · строки 261–267

```
264 Объявляет — constexpr uint32 Index = Private::GetVarArgIndex<std::remove_const_t<Dependency>, Dependencies...>();
265 Операция — static_assert(Index < sizeof...(Dependencies), "Requested dependency isn't part of the query context cache.");
266 Возвращает *static_cast<Dependency*>(Description.CachedDependencies[Index].Get())
```

<a id="sym-1582439"></a>

## UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedDependency

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 271 · function

```
const Dependency & UE::Editor::DataStorage::Queries::FCachedQueryContext::GetCachedDependency() const
```

Границы Ctags · строки 271–285

```
274 Объявляет — constexpr uint32 Index = Private::GetVarArgIndex<Dependency, Dependencies...>();
275 Если (Index < sizeof...(Dependencies))
277   Возвращает *static_cast<Dependency*>(Description.CachedDependencies[Index].Get())
279 Иначе
281   Объявляет — constexpr uint32 ConstIndex = Private::GetVarArgIndex<std::add_const_t<Dependency>, Dependencies...>();
282   Операция — static_assert(ConstIndex < sizeof...(Dependencies), "Requested dependency isn't part of the query context cache.");
283   Возвращает *static_cast<Dependency*>(Description.CachedDependencies[ConstIndex].Get())
```

<a id="sym-1582440"></a>

## UE::Editor::DataStorage::Queries::Private::AreAllColumnsReferences

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 313 · function

```
bool UE::Editor::DataStorage::Queries::Private::AreAllColumnsReferences()
```

AST · строки 313–323

```
315 Если (sizeof...(Columns) > 0)
317   Возвращает (std::is_reference_v<Columns> && ...)
319 Иначе
321   Возвращает true
```

<a id="sym-1582441"></a>

## UE::Editor::DataStorage::Queries::Private::AreAllColumnsPointers

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 326 · function

```
bool UE::Editor::DataStorage::Queries::Private::AreAllColumnsPointers()
```

AST · строки 326–336

```
328 Если (sizeof...(Columns) > 0)
330   Возвращает (std::is_pointer_v<Columns> && ...)
332 Иначе
334   Возвращает true
```

<a id="sym-1582442"></a>

## UE::Editor::DataStorage::Queries::Private::IsValidColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 345 · function

```
bool UE::Editor::DataStorage::Queries::Private::IsValidColumnType()
```

AST · строки 345–362

```
348 Если (std::is_reference_v<Column>)
350   Операция — using BaseType = typename std::remove_const_t<std::remove_reference_t<Column>>;
351   Возвращает HasStaticStructMethod<BaseType>
353 Иначе
353   Если (std::is_pointer_v<Column>)
355     Операция — using BaseType = typename std::remove_const_t<std::remove_pointer_t<Column>>;
356     Возвращает HasStaticStructMethod<BaseType>
358   Иначе
360     Возвращает false
```

<a id="sym-1582443"></a>

## UE::Editor::DataStorage::Queries::Private::GetColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 365 · function

```
const UScriptStruct * UE::Editor::DataStorage::Queries::Private::GetColumnType()
```

AST · строки 365–368

```
367 Возвращает UndecoratedColumnType<Column>::StaticStruct()
```

<a id="sym-1582444"></a>

## UE::Editor::DataStorage::Queries::Private::IsRowTypeCompatibleWithColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 374 · function

```
bool UE::Editor::DataStorage::Queries::Private::IsRowTypeCompatibleWithColumns()
```

AST · строки 374–384

```
376 Если (std::is_pointer_v<RowType> && std::is_const_v<std::remove_pointer_t<RowType>>)
378   Возвращает AreAllColumnsPointers<Columns...>()
380 Иначе
382   Возвращает AreAllColumnsReferences<Columns...>()
```

<a id="sym-1582445"></a>

## UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::CheckValidity

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 395 · function

```
bool UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::CheckValidity(const FQueryDescription & Description)
```

AST · строки 395–431

```
397 Объявляет — const UScriptStruct* ColumnType = Column::StaticStruct();
398 Если (const TWeakObjectPtr<const UScriptStruct>* Match = Description.SelectionTypes.FindByPredicate( [ColumnType](const TWeakObjectPtr<const UScriptStruct>& Entry) { return Entry == ColumnType; }); Match != nullptr)
404   Объявляет — size_t Index = Match - Description.SelectionTypes.GetData();
405   Если (Description.SelectionAccessTypes[Index] == EQueryAccessType::ReadOnly)
407     Если (std::is_const_v<Column>)
409       Возвращает true
411     Иначе
413       Вызывает checkf(false, TEXT("Provided query callback couldn't be bound because target read-only column of type '%s' is bound to a mutable reference."), *ColumnType->GetName())
416       Возвращает false
419   Иначе
421     Возвращает true
424 Иначе
426   Вызывает checkf(false, TEXT("Provided query callback couldn't be bound because target query doesn't contain a column of type '%s'."), *ColumnType->GetName())
429   Возвращает false
```

<a id="sym-1582446"></a>

## UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::CheckValidity::__anon973d769a0102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 400 · function

```
UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::CheckValidity::__anon973d769a0102(const TWeakObjectPtr<const UScriptStruct>& Entry)
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — [ColumnType]
401 Возвращает Entry == ColumnType
```

<a id="sym-1582447"></a>

## UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::FFunctionColumnInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 433 · function

```
UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::FFunctionColumnInfo(const FQueryDescription & Description,SourceContext & Context)
```

AST · строки 433–451

```
435 Если (ValidateColumns)
437   Если (!(CheckValidity<BaseColumnType<ColumnTypes>>(Description) && ...))
439     Завершает вызов без значения
443 Объявляет — char* ColumnAddresses[sizeof...(ColumnTypes)];
444 Вызывает Context.GetColumnsUnguarded(sizeof...(ColumnTypes), ColumnAddresses, Description.SelectionTypes.GetData(), Description.SelectionAccessTypes.GetData())
446 Вызывает std::apply([ColumnAddresses](auto&&... Column) { int Index = 0; ((Column = reinterpret_cast<BaseColumnType<ColumnTypes>*>(ColumnAddresses[Index++])), ...); }, Columns)
```

<a id="sym-1582448"></a>

## UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::FFunctionColumnInfo::__anon973d769a0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 447 · function

```
UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::FFunctionColumnInfo::__anon973d769a0202(auto&&... Column)
```

Лямбда AST · строки 447–450

```
446 Захват лямбды — [ColumnAddresses]
448 Объявляет — int Index = 0;
449 Операция — ((Column = reinterpret_cast<BaseColumnType<ColumnTypes>*>(ColumnAddresses[Index++])), ...)
```

<a id="sym-1582449"></a>

## UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::FFunctionColumnInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 457 · function

```
UE::Editor::DataStorage::Queries::Private::FFunctionColumnInfo::FFunctionColumnInfo(const FQueryDescription &,SourceContext &)
```

AST · строки 457–457

```
457 Пустое тело функции.
```

<a id="sym-1582450"></a>

## UE::Editor::DataStorage::Queries::Private::FContextInfo::FContextInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 468 · function

```
UE::Editor::DataStorage::Queries::Private::FContextInfo::FContextInfo(const FQueryDescription & Description,SourceType & Context)
```

AST · строки 468–470

```
469 Инициализирует — : ContextWrapper(Description, Context)
470 Пустое тело функции.
```

<a id="sym-1582451"></a>

## UE::Editor::DataStorage::Queries::Private::FContextInfo::FContextInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 478 · function

```
UE::Editor::DataStorage::Queries::Private::FContextInfo::FContextInfo(const FQueryDescription & Description,SourceType & Context)
```

AST · строки 478–480

```
479 Инициализирует — : ContextWrapper(Context)
480 Пустое тело функции.
```

<a id="sym-1582452"></a>

## UE::Editor::DataStorage::Queries::Private::FContextInfo::FContextInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 488 · function

```
UE::Editor::DataStorage::Queries::Private::FContextInfo::FContextInfo(const FQueryDescription & Description,SourceType & Context)
```

AST · строки 488–490

```
489 Инициализирует — : ContextWrapper(Context)
490 Пустое тело функции.
```

<a id="sym-1582453"></a>

## UE::Editor::DataStorage::Queries::Private::FContextRowHandleColumnsFunction::FContextRowHandleColumnsFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 502 · function

```
UE::Editor::DataStorage::Queries::Private::FContextRowHandleColumnsFunction::FContextRowHandleColumnsFunction(const FQueryDescription & Description,SourceContext & Context)
```

AST · строки 502–505

```
503 Инициализирует — : SuperColumn(Description, Context) , SuperContext(Description, Context)
505 Пустое тело функции.
```

<a id="sym-1582454"></a>

## UE::Editor::DataStorage::Queries::Private::FContextRowHandleColumnsFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 508 · function

```
AUTORTFM_INFER void UE::Editor::DataStorage::Queries::Private::FContextRowHandleColumnsFunction::Call(SourceContext & Context,const CallerType & Caller)
```

AST с фрагментами · строки 508–551

```
510 Объявляет — TConstArrayView<RowHandle> Rows = Context.GetRowHandles();
511 Если (SuperColumn::bArePointerColumns || std::is_pointer_v<RowHandleType>)
513   Если (sizeof...(Args) > 0)
515     Вызывает std::apply([this, Rows = Rows.GetData(), &Caller] AUTORTFM_ENABLE (auto&&... Column) { if constexpr (AUTORTFM_MODE_OF_CALL(Caller(this->ContextWrapper, Rows, Column...)) == autortfm_mode_disable) //-V501 { AutoRTFM::UnreachableIfClosed(); } Caller(this->ContextWrapper, Rows, Column...); }, this->Columns)
524   Иначе
526     Вызывает Caller(this->ContextWrapper, Rows.GetData())
529 Иначе
531   Перебор — for (RowHandle Row : Rows)
533     Если (sizeof...(Args) > 0)
535       Вызывает std::apply([this, Row, &Caller] AUTORTFM_ENABLE (auto&&... Column) { if constexpr (AUTORTFM_MODE_OF_CALL(Caller(this->ContextWrapper, Row, *Column...)) == autortfm_mode_disable) //-V501 { AutoRTFM::UnreachableIfClosed(); } Caller(this->ContextWrapper, Row, *Column...); ((++Column), ...); }, this->Columns)
545     Иначе
547       Вызывает Caller(this->ContextWrapper, Row)
```

<a id="sym-1582455"></a>

## UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::FContextColumnsFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 563 · function

```
UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::FContextColumnsFunction(const FQueryDescription & Description,SourceContext & Context)
```

AST · строки 563–566

```
564 Инициализирует — : SuperColumn(Description, Context) , SuperContext(Description, Context)
566 Пустое тело функции.
```

<a id="sym-1582456"></a>

## UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 569 · function

```
void UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::Call(SourceContext & Context,const CallerType & Caller)
```

AST · строки 569–599

```
571 Если (sizeof...(Args) > 0)
573   Если (SuperColumn::bArePointerColumns)
575     Вызывает std::apply( [this, &Caller](auto&&... Column) { Caller(this->ContextWrapper, Column...); }, this->Columns)
581   Иначе
583     Объявляет — auto CallForwarder = [this, &Caller](auto&&... Column) { Caller(this->ContextWrapper, *Column...); ((++Column), ...); };
588     Объявляет — const uint32 RowCount = Context.GetRowCount();
589     Цикл — for (uint32 Index = 0; Index < RowCount; ++Index)
591       Вызывает std::apply(CallForwarder, this->Columns)
595 Иначе
597   Вызывает Caller(this->ContextWrapper)
```

<a id="sym-1582457"></a>

## UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::Call::__anon973d769a0302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 577 · function

```
UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::Call::__anon973d769a0302(auto&&... Column)
```

Лямбда AST · строки 577–579

```
576 Захват лямбды — [this, &Caller]
578 Вызывает Caller(this->ContextWrapper, Column...)
```

<a id="sym-1582458"></a>

## UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::Call::__anon973d769a0402

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 584 · function

```
UE::Editor::DataStorage::Queries::Private::FContextColumnsFunction::Call::__anon973d769a0402(auto&&... Column)
```

Лямбда AST · строки 584–587

```
583 Захват лямбды — [this, &Caller]
585 Вызывает Caller(this->ContextWrapper, *Column...)
586 Операция — ((++Column), ...)
```

<a id="sym-1582459"></a>

## UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::FRowHandleColumnsFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 607 · function

```
UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::FRowHandleColumnsFunction(const FQueryDescription & Description,SourceContext & Context)
```

AST · строки 607–609

```
608 Инициализирует — : Super(Description, Context)
609 Пустое тело функции.
```

<a id="sym-1582460"></a>

## UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 612 · function

```
void UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::Call(SourceContext & Context,const CallerType & Caller)
```

AST · строки 612–647

```
614 Объявляет — TConstArrayView<RowHandle> Rows = Context.GetRowHandles();
615 Если (Super::bArePointerColumns || std::is_pointer_v<RowHandleType>)
617   Если (sizeof...(Columns) > 0)
619     Вызывает std::apply([Rows = Rows.GetData(), &Caller](auto&&... Column) { Caller(Rows, Column...); }, this->Columns)
624   Иначе
626     Вызывает Caller(Rows.GetData())
629 Иначе
631   Перебор — for (RowHandle Row : Rows)
633     Если (sizeof...(Columns) > 0)
635       Вызывает std::apply([Row, &Caller](auto&&... Column) { Caller(Row, *Column...); ((++Column), ...); }, this->Columns)
641     Иначе
643       Вызывает Caller(Row)
```

<a id="sym-1582461"></a>

## UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::Call::__anon973d769a0502

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 620 · function

```
UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::Call::__anon973d769a0502(auto&&... Column)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [Rows = Rows.GetData(), &Caller]
621 Вызывает Caller(Rows, Column...)
```

<a id="sym-1582462"></a>

## UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::Call::__anon973d769a0602

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 636 · function

```
UE::Editor::DataStorage::Queries::Private::FRowHandleColumnsFunction::Call::__anon973d769a0602(auto&&... Column)
```

Лямбда AST · строки 636–639

```
635 Захват лямбды — [Row, &Caller]
637 Вызывает Caller(Row, *Column...)
638 Операция — ((++Column), ...)
```

<a id="sym-1582463"></a>

## UE::Editor::DataStorage::Queries::Private::FColumnsFunction::FColumnsFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 655 · function

```
UE::Editor::DataStorage::Queries::Private::FColumnsFunction::FColumnsFunction(const FQueryDescription & Description,SourceContext & Context)
```

AST · строки 655–657

```
656 Инициализирует — : Super(Description, Context)
657 Пустое тело функции.
```

<a id="sym-1582464"></a>

## UE::Editor::DataStorage::Queries::Private::FColumnsFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 660 · function

```
void UE::Editor::DataStorage::Queries::Private::FColumnsFunction::Call(SourceContext & Context,const CallerType & Caller)
```

AST · строки 660–694

```
662 Если (sizeof...(Args) > 0)
664   Если (Super::bArePointerColumns)
666     Вызывает std::apply( [&Caller](auto&&... Column) { Caller(Column...); }, this->Columns)
672   Иначе
674     Объявляет — auto CallForwarder = [&Caller](auto&&... Column) { Caller(*Column...); ((++Column), ...); };
679     Объявляет — const uint32 RowCount = Context.GetRowCount();
680     Цикл — for (uint32 Index = 0; Index < RowCount; ++Index)
682       Вызывает std::apply(CallForwarder, this->Columns)
686 Иначе
688   Объявляет — const uint32 RowCount = Context.GetRowCount();
689   Цикл — for (uint32 Index = 0; Index < RowCount; ++Index)
691     Вызывает Caller()
```

<a id="sym-1582465"></a>

## UE::Editor::DataStorage::Queries::Private::FColumnsFunction::Call::__anon973d769a0702

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 668 · function

```
UE::Editor::DataStorage::Queries::Private::FColumnsFunction::Call::__anon973d769a0702(auto&&... Column)
```

Лямбда AST · строки 668–670

```
667 Захват лямбды — [&Caller]
669 Вызывает Caller(Column...)
```

<a id="sym-1582466"></a>

## UE::Editor::DataStorage::Queries::Private::FColumnsFunction::Call::__anon973d769a0802

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 675 · function

```
UE::Editor::DataStorage::Queries::Private::FColumnsFunction::Call::__anon973d769a0802(auto&&... Column)
```

Лямбда AST · строки 675–678

```
674 Захват лямбды — [&Caller]
676 Вызывает Caller(*Column...)
677 Операция — ((++Column), ...)
```

<a id="sym-1582467"></a>

## UE::Editor::DataStorage::Queries::Private::FFunctionInfo::FFunctionInfo

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 729 · function

```
UE::Editor::DataStorage::Queries::Private::FFunctionInfo::FFunctionInfo(const FQueryDescription & Description,SourceContext & Context)
```

AST · строки 729–731

```
730 Инициализирует — : Super(Description, Context)
731 Пустое тело функции.
```

<a id="sym-1582468"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 735 · function

```
void UE::Editor::DataStorage::Queries::Private::BindQueryFunction(QueryCallback & Function,void (* Callback)(Args...))
```

AST · строки 735–742

```
738 Записывает в Function значение [Callback](const FQueryDescription& Description, SourceContext& Context) { FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, Callback); }
```

<a id="sym-1582469"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction::__anon973d769a0902

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 739 · function

```
UE::Editor::DataStorage::Queries::Private::BindQueryFunction::__anon973d769a0902(const FQueryDescription& Description, SourceContext& Context)
```

Лямбда AST · строки 739–741

```
738 Захват лямбды — [Callback]
740 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, Callback)
```

<a id="sym-1582470"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 745 · function

```
void UE::Editor::DataStorage::Queries::Private::BindQueryFunction(QueryCallback & Function,Class * Target,void (Class::* Callback)(Args...))
```

AST с фрагментами · строки 745–752

```
748 Записывает в Function значение [Target, Callback](const FQueryDescription& Description, SourceContext& Context) { FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, (Target->*Callback)); }
```

<a id="sym-1582471"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction::__anon973d769a0a02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 749 · function

```
UE::Editor::DataStorage::Queries::Private::BindQueryFunction::__anon973d769a0a02(const FQueryDescription& Description, SourceContext& Context)
```

Лямбда AST с фрагментами · строки 749–751

```
748 Захват лямбды — [Target, Callback]
750 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, (Target->*Callback))
```

<a id="sym-1582472"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 755 · function

```
void UE::Editor::DataStorage::Queries::Private::BindQueryFunction(QueryCallback & Function,Class * Target,void (Class::* Callback)(Args...)const)
```

AST с фрагментами · строки 755–762

```
758 Записывает в Function значение [Target, Callback](const FQueryDescription& Description, SourceContext& Context) { FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, (Target->*Callback)); }
```

<a id="sym-1582473"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction::__anon973d769a0b02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 759 · function

```
UE::Editor::DataStorage::Queries::Private::BindQueryFunction::__anon973d769a0b02(const FQueryDescription& Description, SourceContext& Context)
```

Лямбда AST с фрагментами · строки 759–761

```
758 Захват лямбды — [Target, Callback]
760 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, (Target->*Callback))
```

<a id="sym-1582474"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 765 · function

```
void UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand(QueryCallback & Function,Functor && CallbackObject,void (Class::* Callback)(Args...)const)
```

AST · строки 765–772

```
768 Записывает в Function значение [CallbackObject = std::forward<Functor>(CallbackObject)](const FQueryDescription& Description, SourceContext& Context) { FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, CallbackObject); }
```

<a id="sym-1582475"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand::__anon973d769a0c02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 769 · function

```
UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand::__anon973d769a0c02(const FQueryDescription& Description, SourceContext& Context)
```

Лямбда AST · строки 769–771

```
768 Захват лямбды — [CallbackObject = std::forward<Functor>(CallbackObject)]
770 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, CallbackObject)
```

<a id="sym-1582476"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 775 · function

```
void UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand(QueryCallback & Function,Functor && CallbackObject,void (Class::* Callback)(Args...))
```

AST · строки 775–782

```
778 Записывает в Function значение [CallbackObject = std::forward<Functor>(CallbackObject)](const FQueryDescription& Description, SourceContext& Context) { FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, CallbackObject); }
```

<a id="sym-1582477"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand::__anon973d769a0d02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 779 · function

```
UE::Editor::DataStorage::Queries::Private::BindQueryFunction_Expand::__anon973d769a0d02(const FQueryDescription& Description, SourceContext& Context)
```

Лямбда AST · строки 779–781

```
778 Захват лямбды — [CallbackObject = std::forward<Functor>(CallbackObject)]
780 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, CallbackObject)
```

<a id="sym-1582478"></a>

## UE::Editor::DataStorage::Queries::Private::BindQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 785 · function

```
void UE::Editor::DataStorage::Queries::Private::BindQueryFunction(QueryCallback & Function,Functor && Callback)
```

AST · строки 785–791

```
787 Вызывает BindQueryFunction_Expand<SourceContext, ValidateColumns>( Function, std::forward<Functor>(Callback), &std::remove_cv_t<std::remove_reference_t<Functor>>::operator())
```

<a id="sym-1582479"></a>

## UE::Editor::DataStorage::Queries::Private::CallQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 795 · function

```
AUTORTFM_INFER void UE::Editor::DataStorage::Queries::Private::CallQueryFunction(const FQueryDescription & Description,SourceContext & Context,QueryCallback & Function,void (* Callback)(Args...))
```

AST · строки 795–799

```
798 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, Callback)
```

<a id="sym-1582480"></a>

## UE::Editor::DataStorage::Queries::Private::CallQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 802 · function

```
AUTORTFM_INFER void UE::Editor::DataStorage::Queries::Private::CallQueryFunction(const FQueryDescription & Description,SourceContext & Context,Class * Target,void (Class::* Callback)(Args...))
```

AST с фрагментами · строки 802–806

```
805 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, (Target->*Callback))
```

<a id="sym-1582481"></a>

## UE::Editor::DataStorage::Queries::Private::CallQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 809 · function

```
AUTORTFM_INFER void UE::Editor::DataStorage::Queries::Private::CallQueryFunction(const FQueryDescription & Description,SourceContext & Context,Class * Target,void (Class::* Callback)(Args...)const)
```

AST с фрагментами · строки 809–813

```
812 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, (Target->*Callback))
```

<a id="sym-1582482"></a>

## UE::Editor::DataStorage::Queries::Private::CallQueryFunction_Expand

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 816 · function

```
AUTORTFM_INFER void UE::Editor::DataStorage::Queries::Private::CallQueryFunction_Expand(const FQueryDescription & Description,SourceContext & Context,const Functor & CallbackObject,void (Class::* Callback)(Args...)const)
```

AST · строки 816–820

```
819 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, CallbackObject)
```

<a id="sym-1582483"></a>

## UE::Editor::DataStorage::Queries::Private::CallQueryFunction_Expand

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 823 · function

```
AUTORTFM_INFER void UE::Editor::DataStorage::Queries::Private::CallQueryFunction_Expand(const FQueryDescription & Description,SourceContext & Context,const Functor & CallbackObject,void (Class::* Callback)(Args...))
```

AST · строки 823–827

```
826 Вызывает FFunctionInfo<SourceContext, ValidateColumns, Args...>(Description, Context).Call(Context, CallbackObject)
```

<a id="sym-1582484"></a>

## UE::Editor::DataStorage::Queries::Private::CallQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 830 · function

```
AUTORTFM_INFER void UE::Editor::DataStorage::Queries::Private::CallQueryFunction(const FQueryDescription & Description,SourceContext & Context,const Functor & Callback)
```

AST · строки 830–834

```
833 Вызывает CallQueryFunction_Expand<ValidateColumns>(Description, Context, Callback, &Functor::operator())
```

<a id="sym-1582485"></a>

## UE::Editor::DataStorage::Queries::Private::AddColumnToSelect

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 838 · function

```
void UE::Editor::DataStorage::Queries::Private::AddColumnToSelect(Select & Target)
```

AST · строки 838–848

```
840 Если (std::is_const_v<BaseColumnType<Arg>>)
842   Вызывает Target.ReadOnly(UndecoratedColumnType<Arg>::StaticStruct())
844 Иначе
846   Вызывает Target.ReadWrite(UndecoratedColumnType<Arg>::StaticStruct())
```

<a id="sym-1582486"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterDependencies

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 850 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterDependencies(FQueryDescription & Query)
```

AST · строки 850–857

```
852 Операция — using BaseType = typename TRemoveReference<ContextType>::Type;
853 Если (TIsDerivedFrom<BaseType, FQueryContextForwarder>::Value)
855   Вызывает BaseType::Register(Query)
```

<a id="sym-1582487"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 862 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register(FQueryDescription &,Select & Target)
```

AST · строки 862–865

```
864 Операция — (AddColumnToSelect<Args>(Target), ...)
```

<a id="sym-1582488"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 871 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register(FQueryDescription &,Select &)
```

AST · строки 871–871

```
871 Пустое тело функции.
```

<a id="sym-1582489"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 877 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register(FQueryDescription & Query,Select & Target)
```

AST · строки 877–888

```
879 Если (IsCompatibleTargetContextType<SourceContext, Arg0>)
881   Вызывает RegisterDependencies<Arg0>(Query)
883 Иначе
883   Если (IsValidColumnType<Arg0>())
885     Вызывает AddColumnToSelect<Arg0>(Target)
```

<a id="sym-1582490"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 894 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArgumentsHelper::Register(FQueryDescription & Query,Select & Target)
```

AST · строки 894–913

```
896 Если (IsCompatibleTargetContextType<SourceContext, Arg0>)
898   Вызывает RegisterDependencies<Arg0>(Query)
900 Иначе
900   Если (IsValidColumnType<Arg0>())
902     Вызывает AddColumnToSelect<Arg0>(Target)
906 Если (IsValidColumnType<Arg1>())
908   Вызывает AddColumnToSelect<Arg1>(Target)
912 Операция — (AddColumnToSelect<Args>(Target), ...)
```

<a id="sym-1582491"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 917 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments(FQueryDescription & Query,Select & Target,void (*)(Args...))
```

AST · строки 917–920

```
919 Вызывает RegisterFunctionArgumentsHelper<SourceContext, Args...>::Register(Query, Target)
```

<a id="sym-1582492"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 923 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments(FQueryDescription & Query,Select & Target,void (Class::*)(Args...))
```

AST · строки 923–926

```
925 Вызывает RegisterFunctionArgumentsHelper<SourceContext, Args...>::Register(Query, Target)
```

<a id="sym-1582493"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 929 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments(FQueryDescription & Query,Select & Target,void (Class::*)(Args...)const)
```

AST · строки 929–932

```
931 Вызывает RegisterFunctionArgumentsHelper<SourceContext, Args...>::Register(Query, Target)
```

<a id="sym-1582494"></a>

## UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 935 · function

```
void UE::Editor::DataStorage::Queries::Private::RegisterFunctionArguments(FQueryDescription & Query,Select & Target,Functor)
```

AST · строки 935–938

```
937 Вызывает RegisterFunctionArguments<SourceContext>(Query, Target, &Functor::operator())
```

<a id="sym-1582495"></a>

## UE::Editor::DataStorage::Queries::Private::IsValidSelectFunctionSignature

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1029 · function

```
bool UE::Editor::DataStorage::Queries::Private::IsValidSelectFunctionSignature()
```

AST · строки 1029–1039

```
1031 Если (IsFunctor<T>)
1033   Возвращает IsValidSelectFunctionSignatureImpl<SourceContext, decltype(&T::operator())>::Value
1035 Иначе
1037   Возвращает IsValidSelectFunctionSignatureImpl<SourceContext, T>::Value
```

<a id="sym-1582496"></a>

## UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1041 · function

```
void UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding(FQueryDescription & Query,const FProcessor & Processor)
```

AST · строки 1041–1059

```
1043 Записывает в Query.Callback.Type значение EQueryCallbackType::Processor
1044 Записывает в Query.Callback.Phase значение Processor.Phase
1045 Записывает в Query.Callback.Group значение Processor.Group
1046 Записывает в Query.Callback.ActivationName значение Processor.ActivationName
1047 Записывает в Query.Callback.Active значение Processor.ActivationName.IsNone()
1048 Если (!Processor.BeforeGroup.IsNone())
1050   Вызывает Query.Callback.BeforeGroups.Add(Processor.BeforeGroup)
1052 Если (!Processor.AfterGroup.IsNone())
1054   Вызывает Query.Callback.AfterGroups.Add(Processor.AfterGroup)
1056 Записывает в Query.Callback.ExecutionMode значение Processor.ExecutionMode
1058 Записывает в Query.bShouldBatchModifications значение Processor.bBatchModifications
```

<a id="sym-1582497"></a>

## UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1061 · function

```
void UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding(FQueryDescription & Query,const FObserver & Observer)
```

AST · строки 1061–1076

```
1063 Выбор ветви — switch (Observer.Event)
1065   Ветка FObserver::EEvent::Add
1066     Записывает в Query.Callback.Type значение EQueryCallbackType::ObserveAdd
1067     Выходит из ближайшего цикла или switch — break;
1068   Ветка FObserver::EEvent::Remove
1069     Записывает в Query.Callback.Type значение EQueryCallbackType::ObserveRemove
1070     Выходит из ближайшего цикла или switch — break;
1072 Записывает в Query.Callback.ActivationName значение Observer.ActivationName
1073 Записывает в Query.Callback.Active значение Observer.ActivationName.IsNone()
1074 Записывает в Query.Callback.MonitoredType значение Observer.Monitor
1075 Записывает в Query.Callback.ExecutionMode значение Observer.ExecutionMode
```

<a id="sym-1582498"></a>

## UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1078 · function

```
void UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding(FQueryDescription & Query,const FPhaseAmble & PhaseAmble)
```

AST · строки 1078–1093

```
1080 Выбор ветви — switch (PhaseAmble.Location)
1082   Ветка FPhaseAmble::ELocation::Preamble
1083     Записывает в Query.Callback.Type значение EQueryCallbackType::PhasePreparation
1084     Выходит из ближайшего цикла или switch — break;
1085   Ветка FPhaseAmble::ELocation::Postamble
1086     Записывает в Query.Callback.Type значение EQueryCallbackType::PhaseFinalization
1087     Выходит из ближайшего цикла или switch — break;
1089 Записывает в Query.Callback.ActivationName значение PhaseAmble.ActivationName
1090 Записывает в Query.Callback.Active значение PhaseAmble.ActivationName.IsNone()
1091 Записывает в Query.Callback.Phase значение PhaseAmble.Phase
1092 Записывает в Query.Callback.ExecutionMode значение PhaseAmble.ExecutionMode
```

<a id="sym-1582499"></a>

## UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1096 · function

```
void UE::Editor::DataStorage::Queries::Private::PrepareForQueryBinding(Select & Target,FQueryDescription & Query,FName Name,const CallbackType & Type,Function Callback)
```

AST · строки 1096–1116

```
1099 Операция — static_assert(TIsDerivedFrom<CallbackType, FQueryCallbackType>::Value, "The callback type provided isn't one of the available " "classes derived from FQueryCallbackType.");
1101 Операция — static_assert(IsValidSelectFunctionSignature<IQueryContext, Function>(), R"(The function provided to the Query Builder's Select call wasn't invocable or doesn't contain a supported combination of arguments.
The following options are supported:
- void([const]Column&...) 
- void(RowHandle, [const]Column&...) 
- void(<Context>&, [const]Column&...) 
- void(<Context>&, RowHandle, [const]Column&...) 
- void(<Context>&, [const]Column*...) 
- void(<Context>&, const RowHandle*, [const]Column*...) 
Where <Context> is IQueryContext or FCachedQueryContext<...>
e.g. void(FCachedQueryContext<Subsystem1, const Subsystem2>& Context, RowHandle Row, ColumnType0& ColumnA, const ColumnType1& ColumnB) {...}
)");
1113 Вызывает RegisterFunctionArguments<IQueryContext>(Query, Target, Callback)
1114 Вызывает PrepareForQueryBinding(Query, Type)
1115 Записывает в Query.Callback.Name значение Name
```

<a id="sym-1582500"></a>

## UE::Editor::DataStorage::Queries::Select::Select

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1120 · function

```
UE::Editor::DataStorage::Queries::Select::Select(FName Name,const CallbackType & Type,Function && Callback)
```

AST · строки 1120–1126

```
1121 Инициализирует — : Select()
1123 Объявляет — static constexpr bool ValidateColumns = false;
1124 Вызывает Private::PrepareForQueryBinding(*this, Query, Name, Type, Callback)
1125 Вызывает Private::BindQueryFunction<IQueryContext, ValidateColumns>(Query.Callback.Function, std::forward<Function>(Callback))
```

<a id="sym-1582501"></a>

## UE::Editor::DataStorage::Queries::Select::Select

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1129 · function

```
UE::Editor::DataStorage::Queries::Select::Select(FName Name,const CallbackType & Type,Class * Instance,Function && Callback)
```

AST · строки 1129–1135

```
1130 Инициализирует — : Select()
1132 Объявляет — static constexpr bool ValidateColumns = false;
1133 Вызывает Private::PrepareForQueryBinding(*this, Query, Name, Type, Callback)
1134 Вызывает Private::BindQueryFunction<IQueryContext, ValidateColumns>(Query.Callback.Function, Instance, Callback)
```

<a id="sym-1582502"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1138 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly()
```

Границы Ctags · строки 1138–1142

```
1140 Вызывает ReadOnly({ TargetTypes::StaticStruct()... })
1141 Возвращает *this
```

<a id="sym-1582503"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1145 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(EOptional Optional)
```

Границы Ctags · строки 1145–1149

```
1147 Вызывает ReadOnly({ TargetTypes::StaticStruct()... }, Optional)
1148 Возвращает *this
```

<a id="sym-1582504"></a>

## UE::Editor::DataStorage::Queries::Select::ReadOnly

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1152 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadOnly(const FName & Identifier)
```

Границы Ctags · строки 1152–1160

```
1154 Вызывает ReadOnly(FDynamicColumnDescription { .TemplateType = Target::StaticStruct(), .Identifier = Identifier })
1159 Возвращает *this
```

<a id="sym-1582505"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1163 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite()
```

Границы Ctags · строки 1163–1167

```
1165 Вызывает ReadWrite({ TargetTypes::StaticStruct()... })
1166 Возвращает *this
```

<a id="sym-1582506"></a>

## UE::Editor::DataStorage::Queries::Select::ReadWrite

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1170 · function

```
Select & UE::Editor::DataStorage::Queries::Select::ReadWrite(const FName & Identifier)
```

Границы Ctags · строки 1170–1178

```
1172 Вызывает ReadWrite(FDynamicColumnDescription { .TemplateType = Target::StaticStruct(), .Identifier = Identifier })
1177 Возвращает *this
```

<a id="sym-1582507"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1185 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All()
```

Границы Ctags · строки 1185–1189

```
1187 Вызывает All({ TargetTypes::StaticStruct()... })
1188 Возвращает *this
```

<a id="sym-1582508"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1192 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any()
```

Границы Ctags · строки 1192–1196

```
1194 Вызывает Any({ TargetTypes::StaticStruct()... })
1195 Возвращает *this
```

<a id="sym-1582509"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::Any

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1199 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::Any(const FName & Identifier)
```

Границы Ctags · строки 1199–1206

```
1201 Возвращает Any(FDynamicColumnDescription { .TemplateType = DynamicColumnTemplate::StaticStruct(), .Identifier = Identifier })
```

<a id="sym-1582510"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1209 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None()
```

Границы Ctags · строки 1209–1213

```
1211 Вызывает None({ TargetTypes::StaticStruct()... })
1212 Возвращает *this
```

<a id="sym-1582511"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1216 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FName & Tag)
```

Границы Ctags · строки 1216–1219

```
1218 Возвращает All(FValueTag(Tag))
```

<a id="sym-1582512"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1222 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FName & Tag,const FName & Value)
```

Границы Ctags · строки 1222–1225

```
1224 Возвращает All(FValueTag(Tag), Value)
```

<a id="sym-1582513"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::None

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1228 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::None(const FName & Identifier)
```

Границы Ctags · строки 1228–1235

```
1230 Возвращает None(FDynamicColumnDescription { .TemplateType = DynamicColumnTemplate::StaticStruct(), .Identifier = Identifier })
```

<a id="sym-1582514"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1238 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(const FName & Identifier)
```

Границы Ctags · строки 1238–1245

```
1240 Возвращает All(FDynamicColumnDescription { .TemplateType = DynamicColumnTemplate::StaticStruct(), .Identifier = Identifier })
```

<a id="sym-1582515"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1248 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All()
```

Границы Ctags · строки 1248–1251

```
1250 Возвращает All(static_cast<const UEnum&>(*StaticEnum<EnumT>()))
```

<a id="sym-1582516"></a>

## UE::Editor::DataStorage::Queries::FSimpleQuery::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1254 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::FSimpleQuery::All(EnumT EnumValue)
```

Границы Ctags · строки 1254–1257

```
1256 Возвращает All(static_cast<const UEnum&>(*StaticEnum<EnumT>()), static_cast<int64>(EnumValue))
```

<a id="sym-1582517"></a>

## UE::Editor::DataStorage::Queries::All

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1260 · function

```
FSimpleQuery & UE::Editor::DataStorage::Queries::All()
```

Границы Ctags · строки 1260–1263

```
1262 Возвращает All<EnumT>(Value)
```

<a id="sym-1582518"></a>

## UE::Editor::DataStorage::Queries::CreateDirectQueryCallbackBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1269 · function

```
DirectQueryCallback UE::Editor::DataStorage::Queries::CreateDirectQueryCallbackBinding(Function && Callback)
```

AST · строки 1269–1291

```
1271 Операция — static_assert(Private::IsValidSelectFunctionSignature<IDirectQueryContext, Function>(), R"(The function provided to the Query Builder's CreateDirectQueryCallbackBinding call wasn't invocable or doesn't contain a supported combination of arguments.
The following options are supported:
- void([const]Column&...) 
- void(RowHandle, [const]Column&...) 
- void(<Context>&, [const]Column&...) 
- void(<Context>&, RowHandle, [const]Column&...) 
- void(<Context>&, [const]Column*...) 
- void(<Context>&, const RowHandle*, [const]Column*...) 
Where <Context> is IDirectQueryContext
e.g. void(IDirectQueryContext& Context, RowHandle Row, ColumnType0& ColumnA, const ColumnType1& ColumnB) {...}
)");
1284 Возвращает [Callback = Forward<Function>(Callback)]( const FQueryDescription& Description, IDirectQueryContext& Context) { static constexpr bool ValidateColumns = true; Private::CallQueryFunction<ValidateColumns>(Description, Context, Callback); }
```

<a id="sym-1582519"></a>

## UE::Editor::DataStorage::Queries::CreateDirectQueryCallbackBinding::__anon973d769a0e02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1287 · function

```
UE::Editor::DataStorage::Queries::CreateDirectQueryCallbackBinding::__anon973d769a0e02( const FQueryDescription& Description, IDirectQueryContext& Context)
```

Лямбда AST · строки 1287–1290

```
1284 Захват лямбды — [Callback = Forward<Function>(Callback)]
1288 Объявляет — static constexpr bool ValidateColumns = true;
1289 Вызывает Private::CallQueryFunction<ValidateColumns>(Description, Context, Callback)
```

<a id="sym-1582520"></a>

## UE::Editor::DataStorage::Queries::CreateSubqueryCallbackBinding

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1294 · function

```
SubqueryCallback UE::Editor::DataStorage::Queries::CreateSubqueryCallbackBinding(Function && Callback)
```

AST · строки 1294–1316

```
1296 Операция — static_assert(Private::IsValidSelectFunctionSignature<ISubqueryContext, Function>(), R"(The function provided to the Query Builder's CreateSubqueryCallbackBinding call wasn't invocable or doesn't contain a supported combination of arguments.
The following options are supported:
- void([const]Column&...) 
- void(RowHandle, [const]Column&...) 
- void(<Context>&, [const]Column&...) 
- void(<Context>&, RowHandle, [const]Column&...) 
- void(<Context>&, [const]Column*...) 
- void(<Context>&, const RowHandle*, [const]Column*...) 
Where <Context> is ISubqueryContext
e.g. void(ISubqueryContext& Context, RowHandle Row, ColumnType0& ColumnA, const ColumnType1& ColumnB) {...}
)");
1309 Возвращает [Callback = Forward<Function>(Callback)]( const FQueryDescription& Description, ISubqueryContext& Context) { static constexpr bool ValidateColumns = true; Private::CallQueryFunction<ValidateColumns>(Description, Context, Callback); }
```

<a id="sym-1582521"></a>

## UE::Editor::DataStorage::Queries::CreateSubqueryCallbackBinding::__anon973d769a0f02

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryBuilder.inl, строка 1312 · function

```
UE::Editor::DataStorage::Queries::CreateSubqueryCallbackBinding::__anon973d769a0f02( const FQueryDescription& Description, ISubqueryContext& Context)
```

Лямбда AST · строки 1312–1315

```
1309 Захват лямбды — [Callback = Forward<Function>(Callback)]
1313 Объявляет — static constexpr bool ValidateColumns = true;
1314 Вызывает Private::CallQueryFunction<ValidateColumns>(Description, Context, Callback)
```

<a id="sym-1582522"></a>

## UE::Editor::DataStorage::Queries::IContextCapability::~IContextCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.h, строка 38 · prototype

```
UE::Editor::DataStorage::Queries::IContextCapability::~IContextCapability()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582523"></a>

## UE::Editor::DataStorage::Queries::BuildQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.h, строка 60 · prototype

```
TQueryFunction<Return> UE::Editor::DataStorage::Queries::BuildQueryFunction(Function && Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582714)

<a id="sym-1582524"></a>

## UE::Editor::DataStorage::Queries::BuildConstQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.h, строка 63 · prototype

```
TConstQueryFunction<Return> UE::Editor::DataStorage::Queries::BuildConstQueryFunction(Function && Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582716)

<a id="sym-1582525"></a>

## UE::Editor::DataStorage::Queries::VarType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.h, строка 68 · prototype

```
T & UE::Editor::DataStorage::Queries::VarType(T & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582526"></a>

## UE::Editor::DataStorage::Queries::VarType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.h, строка 71 · prototype

```
const T & UE::Editor::DataStorage::Queries::VarType(const T & Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582527"></a>

## UE::Editor::DataStorage::Queries::VarType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.h, строка 74 · prototype

```
T && UE::Editor::DataStorage::Queries::VarType(T && Value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582528"></a>

## TableHasColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 41 · function

```
TableHasColumns(TableHandle Table) const
```

AST · строки 41–44

```
43 Возвращает this->TableHasColumns(Table, TConstArrayView<const UScriptStruct*>({ ColumnTypes::StaticStruct()... }))
```

<a id="sym-1582529"></a>

## ConstFunction0

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 53 · function

```
ConstFunction0(CurrentTableInfo,TableHandle,GetCurrentTable)
```

Границы Ctags · строки 53–65

```
64 Возвращает this->CurrentTableHasColumns(TConstArrayView<const UScriptStruct*>({ ColumnTypes::StaticStruct()... }))
```

<a id="sym-1582530"></a>

## RegisterTable

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 97 · function

```
RegisterTable(const FName & TableName)
```

AST · строки 97–100

```
99 Возвращает this->RegisterTable(TConstArrayView<const UScriptStruct*>({ ColumnTypes::StaticStruct()... }), TableName)
```

<a id="sym-1582531"></a>

## RegisterTable

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 104 · function

```
TableHandle RegisterTable(const FName & TableName,const FTableRegistrationOptions & Options)
```

AST · строки 104–107

```
106 Возвращает this->RegisterTable(TConstArrayView<const UScriptStruct*>({ ColumnTypes::StaticStruct()... }), TableName, Options)
```

<a id="sym-1582532"></a>

## RegisterTableForeignKey

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 114 · function

```
void RegisterTableForeignKey(TableHandle Table,const FName & Domain,Function && Callback)
```

AST · строки 114–117

```
116 Вызывает RegisterTableForeignKey(Table, Domain, BuildConstQueryFunction<FForeignKey>(Forward<Function>(Callback)))
```

<a id="sym-1582533"></a>

## RegisterTable

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 120 · function

```
TableHandle RegisterTable(TableHandle SourceTable,TConstArrayView<const UScriptStruct * > ColumnList,const FName & TableName)
```

Возвращает результат this->RegisterTable с аргументами ColumnList, TableName, FTableRegistrationOptions{ .SourceTable = SourceTable }. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает this->RegisterTable(ColumnList, TableName, FTableRegistrationOptions{ .SourceTable = SourceTable })
```

<a id="sym-1582534"></a>

## RegisterTable

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 127 · function

```
TableHandle RegisterTable(TableHandle SourceTable,const FName & TableName)
```

AST · строки 127–131

```
129 Возвращает this->RegisterTable(TConstArrayView<const UScriptStruct*>({ ColumnTypes::StaticStruct()... }), TableName, FTableRegistrationOptions{ .SourceTable = SourceTable })
```

<a id="sym-1582535"></a>

## CapabilityStart

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 138 · function

```
TableManagement CapabilityStart(SingleRowInfo,EContextCapabilityFlags::SupportsSingle)
```

Границы Ctags с фрагментами · строки 138–160

```
157 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return this->CurrentRowHasColumns(TConstArrayView<const UScriptStruct*>({ ColumnTypes::StaticStruct()... }));
159 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1582536"></a>

## CapabilityStart

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 167 · function

```
SingleRowInfo CapabilityStart(RowBatchInfo,EContextCapabilityFlags::SupportsBatch)
```

Границы Ctags с фрагментами · строки 167–192

```
189 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return this->CurrentBatchTableHasColumns(TConstArrayView<const UScriptStruct*>({ ColumnTypes::StaticStruct()... }));
191 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1582537"></a>

## ForEachRow

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 201 · function

```
void ForEachRow(CallbackType && Callback,TBatch<Args>...Batches) const
```

AST с фрагментами · строки 201–211

```
203 Объявляет — TTuple<Args*...> AddressTuple = MakeTuple(Batches.GetData()...);
204 Перебор — for (RowHandle Row : GetBatchRowHandles())
206   Вызывает AddressTuple.ApplyBefore([&](std::add_const_t<Args>*&... Pointers) { Callback(Row, (*Pointers++)...); })
```

<a id="sym-1582538"></a>

## ForEachRow::__anondf72055d0102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 207 · function

```
ForEachRow::__anondf72055d0102(std::add_const_t<Args>*&... Pointers)
```

Лямбда AST · строки 207–209

```
206 Захват лямбды — [&]
208 Вызывает Callback(Row, (*Pointers++)...)
```

<a id="sym-1582539"></a>

## ForEachRow

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 220 · function

```
void ForEachRow(CallbackType && Callback,TBatch<Args>...Batches)
```

AST с фрагментами · строки 220–230

```
222 Объявляет — TTuple<Args*...> AddressTuple = MakeTuple(Batches.GetData()...);
223 Перебор — for (RowHandle Row : GetBatchRowHandles())
225   Вызывает AddressTuple.ApplyBefore([&](Args*&... Pointers) { Callback(Row, (*Pointers++)...); })
```

<a id="sym-1582540"></a>

## ForEachRow::__anondf72055d0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 226 · function

```
ForEachRow::__anondf72055d0202(Args*&... Pointers)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&]
227 Вызывает Callback(Row, (*Pointers++)...)
```

<a id="sym-1582541"></a>

## FindDynamicColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 257 · function

```
FindDynamicColumnType(const FName & Identifier) const
```

AST · строки 257–260

```
259 Возвращает this->FindDynamicColumnType(*DynamicColumnTemplateType::StaticStruct(), Identifier)
```

<a id="sym-1582542"></a>

## FindDynamicColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 268 · function

```
const UScriptStruct * FindDynamicColumnType() const
```

AST · строки 268–276

```
270 Возвращает this->FindDynamicColumnType(*DynamicColumnTemplateType::StaticStruct(), []() { static FName Name = Identifier.GetName(); return Name; }())
```

<a id="sym-1582543"></a>

## FindDynamicColumnType::__anondf72055d0302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 272 · function

```
FindDynamicColumnType::__anondf72055d0302()
```

Лямбда AST · строки 272–275

```
271 Захват лямбды — []
273 Объявляет — static FName Name = Identifier.GetName();
274 Возвращает Name
```

<a id="sym-1582544"></a>

## FindDynamicColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 284 · function

```
const UScriptStruct * FindDynamicColumnType(const ColumnType & Column) const
```

AST · строки 284–289

```
286 Возвращает Column.TypeInfo ? this->FindDynamicColumnType(*Column.TypeInfo, Column.Identifier) : nullptr
```

<a id="sym-1582545"></a>

## ForEachDynamicColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 296 · function

```
void ForEachDynamicColumnType(TFunctionRef<void (const UScriptStruct & Type)> Callback) const
```

AST · строки 296–299

```
298 Вызывает this->ForEachDynamicColumnType(*DynamicColumnTemplateType::StaticStruct(), Callback)
```

<a id="sym-1582546"></a>

## FindDynamicColumnType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 302 · function

```
const UScriptStruct * FindDynamicColumnType(const FDynamicColumnDescription & Description) const
```

AST · строки 302–305

```
304 Возвращает Description.TemplateType ? this->FindDynamicColumnType(*Description.TemplateType, Description.Identifier) : nullptr
```

<a id="sym-1582547"></a>

## FindDynamicColumn

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilities.inl, строка 308 · function

```
const UScriptStruct * FindDynamicColumn(const FDynamicColumnDescription & Description) const
```

AST · строки 308–311

```
310 Возвращает Description.TemplateType ? this->FindDynamicColumnType(*Description.TemplateType, Description.Identifier) : nullptr
```

<a id="sym-1582548"></a>

## UE::Editor::DataStorage::Queries::Private::TForwarder::TForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilityForwarder.h, строка 32 · prototype

```
UE::Editor::DataStorage::Queries::Private::TForwarder::TForwarder()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582549"></a>

## UE::Editor::DataStorage::Queries::Private::TForwarder::TForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilityForwarder.h, строка 33 · function

```
UE::Editor::DataStorage::Queries::Private::TForwarder::TForwarder(IContextContract & Contract)
```

AST · строки 33–33

```
33 Инициализирует — : Contract(&Contract)
33 Пустое тело функции.
```

<a id="sym-1582550"></a>

## UE::Editor::DataStorage::Queries::Private::TForwarder::TForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryCapabilityForwarder.h, строка 34 · function

```
UE::Editor::DataStorage::Queries::Private::TForwarder::TForwarder(const IContextContract & Contract)
```

AST · строки 34–34

```
34 Инициализирует — : Contract(&Contract)
34 Пустое тело функции.
```

<a id="sym-1582551"></a>

## UE::Editor::DataStorage::Queries::TQueryContext::TQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 41 · prototype

```
UE::Editor::DataStorage::Queries::TQueryContext::TQueryContext()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582552"></a>

## UE::Editor::DataStorage::Queries::TQueryContext::TQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 42 · prototype

```
UE::Editor::DataStorage::Queries::TQueryContext::TQueryContext(IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582565)

<a id="sym-1582553"></a>

## UE::Editor::DataStorage::Queries::TConstQueryContext::TConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 63 · prototype

```
UE::Editor::DataStorage::Queries::TConstQueryContext::TConstQueryContext()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582554"></a>

## UE::Editor::DataStorage::Queries::TConstQueryContext::TConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 64 · prototype

```
UE::Editor::DataStorage::Queries::TConstQueryContext::TConstQueryContext(const IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582566)

<a id="sym-1582555"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 75 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582556"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 76 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext(IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582567)

<a id="sym-1582557"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 79 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext(TQueryContext<InCapabilityTypes...> QueryContext)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582568)

<a id="sym-1582558"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator IContextContract&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 81 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator IContextContract&()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582569)

<a id="sym-1582559"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator const IContextContract&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 82 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator const IContextContract&() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582570)

<a id="sym-1582560"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 93 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582561"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 94 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext(const IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582571)

<a id="sym-1582562"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 97 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext(TQueryContext<InCapabilityTypes...> QueryContext)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582572)

<a id="sym-1582563"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 99 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext(TConstQueryContext<InCapabilityTypes...> QueryContext)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582573)

<a id="sym-1582564"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::operator const IContextContract&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 101 · prototype

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::operator const IContextContract&() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582574)

<a id="sym-1582565"></a>

## UE::Editor::DataStorage::Queries::TQueryContext::TQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 114 · function

```
UE::Editor::DataStorage::Queries::TQueryContext::TQueryContext(IContextContract & Contract)
```

AST · строки 114–117

```
115 Инициализирует — : Private::TForwarder<false, CapabilityTypes...>(Contract)
116 Пустое тело функции.
```

<a id="sym-1582566"></a>

## UE::Editor::DataStorage::Queries::TConstQueryContext::TConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 124 · function

```
UE::Editor::DataStorage::Queries::TConstQueryContext::TConstQueryContext(const IContextContract & Contract)
```

AST · строки 124–127

```
125 Инициализирует — : Private::TForwarder<true, CapabilityTypes...>(Contract)
126 Пустое тело функции.
```

<a id="sym-1582567"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 134 · function

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext(IContextContract & Contract)
```

AST · строки 134–137

```
135 Инициализирует — : Private::TForwarder<false, CapabilityTypes...>(Contract)
136 Пустое тело функции.
```

<a id="sym-1582568"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 141 · function

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::TForwardingQueryContext(TQueryContext<InCapabilityTypes...> QueryContext)
```

AST · строки 141–147

```
142 Инициализирует — : Private::TForwarder<false, CapabilityTypes...>(*QueryContext.Contract)
144 Операция — static_assert( (std::is_base_of_v<CapabilityTypes, TCapabilityStore<InCapabilityTypes...>> && ...), "Forwarding query context requires more or different capabilities than the input query context provides.");
```

<a id="sym-1582569"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator IContextContract&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 150 · function

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator IContextContract&()
```

Границы Ctags · строки 150–153

```
152 Возвращает *this->Contract
```

<a id="sym-1582570"></a>

## UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator const IContextContract&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 156 · function

```
UE::Editor::DataStorage::Queries::TForwardingQueryContext::operator const IContextContract&() const
```

Границы Ctags · строки 156–159

```
158 Возвращает *this->Contract
```

<a id="sym-1582571"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 166 · function

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext(const IContextContract & Contract)
```

AST · строки 166–169

```
167 Инициализирует — : Private::TForwarder<true, CapabilityTypes...>(Contract)
168 Пустое тело функции.
```

<a id="sym-1582572"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 173 · function

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext(TQueryContext<InCapabilityTypes...> QueryContext)
```

AST · строки 173–179

```
174 Инициализирует — : Private::TForwarder<true, CapabilityTypes...>(*QueryContext.Contract)
176 Операция — static_assert( (std::is_base_of_v<CapabilityTypes, TCapabilityStore<InCapabilityTypes...>> && ...), "Forwarding const query context requires more or different capabilities than the input query context provides.");
```

<a id="sym-1582573"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 183 · function

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::TForwardingConstQueryContext(TConstQueryContext<InCapabilityTypes...> QueryContext)
```

AST · строки 183–189

```
184 Инициализирует — : Private::TForwarder<true, CapabilityTypes...>(*QueryContext.Contract)
186 Операция — static_assert( (std::is_base_of_v<CapabilityTypes, TCapabilityStore<InCapabilityTypes...>> && ...), "Forwarding const query context requires more or different capabilities than the input query context provides.");
```

<a id="sym-1582574"></a>

## UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::operator const IContextContract&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContext.h, строка 192 · function

```
UE::Editor::DataStorage::Queries::TForwardingConstQueryContext::operator const IContextContract&() const
```

Границы Ctags · строки 192–195

```
194 Возвращает *this->Contract
```

<a id="sym-1582575"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::TQueryContextImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 47 · prototype

```
UE::Editor::DataStorage::Queries::TQueryContextImpl::TQueryContextImpl(EnvironmentType & Environment)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582587)

<a id="sym-1582576"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::~TQueryContextImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 49 · prototype

```
UE::Editor::DataStorage::Queries::TQueryContextImpl::~TQueryContextImpl()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582577"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::GetCapabilityMask

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 55 · prototype

```
uint64 UE::Editor::DataStorage::Queries::TQueryContextImpl::GetCapabilityMask()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582588)

<a id="sym-1582578"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 57 · prototype

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582589)

<a id="sym-1582579"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 58 · prototype

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability(const FName & Capability)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582590)

<a id="sym-1582580"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 59 · prototype

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability(int32 CapabilityId)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582591)

<a id="sym-1582581"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 60 · prototype

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapabilities(uint64 CapabilityMask)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582592)

<a id="sym-1582582"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticReportCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 62 · prototype

```
void UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticReportCompatibility(uint64 CapabilityMask)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582593)

<a id="sym-1582583"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticGetSupportedCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 63 · prototype

```
TConstArrayView<FName> UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticGetSupportedCapabilities()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582594)

<a id="sym-1582584"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::CheckCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 65 · prototype

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::CheckCompatibility(uint64 CapabilityMask) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582595)

<a id="sym-1582585"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::ReportCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 66 · prototype

```
void UE::Editor::DataStorage::Queries::TQueryContextImpl::ReportCompatibility(uint64 CapabilityMask) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582596)

<a id="sym-1582586"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::GetSupportedCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.h, строка 67 · prototype

```
TConstArrayView<FName> UE::Editor::DataStorage::Queries::TQueryContextImpl::GetSupportedCapabilities() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582597)

<a id="sym-1582587"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::TQueryContextImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 32 · function

```
UE::Editor::DataStorage::Queries::TQueryContextImpl::TQueryContextImpl(EnvironmentType & Environment)
```

AST · строки 32–35

```
33 Инициализирует — : Environment(Environment)
34 Пустое тело функции.
```

<a id="sym-1582588"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::GetCapabilityMask

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 38 · function

```
uint64 UE::Editor::DataStorage::Queries::TQueryContextImpl::GetCapabilityMask()
```

AST · строки 38–41

```
40 Возвращает ((uint64(1) << ImplementationTypes::Id) | ...)
```

<a id="sym-1582589"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 45 · function

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability()
```

AST · строки 45–48

```
47 Возвращает (std::is_base_of_v<ImplementsContextCapability<RequestedCapability>, ImplementationTypes> || ...)
```

<a id="sym-1582590"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 51 · function

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability(const FName & Capability)
```

AST · строки 51–54

```
53 Возвращает ((Capability == ImplementationTypes::Name) || ...)
```

<a id="sym-1582591"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 57 · function

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapability(int32 CapabilityId)
```

AST · строки 57–60

```
59 Возвращает ((CapabilityId == ImplementationTypes::Id) || ...)
```

<a id="sym-1582592"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 63 · function

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::SupportsCapabilities(uint64 CapabilityMask)
```

AST · строки 63–66

```
65 Возвращает (GetCapabilityMask() & CapabilityMask) == CapabilityMask
```

<a id="sym-1582593"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticReportCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 196 · function

```
void UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticReportCompatibility(uint64 CapabilityMask)
```

AST · строки 196–222

```
198 Объявляет — uint64 MissingCapabilitiesMask = CapabilityMask & ~GetCapabilityMask();
199 Если (MissingCapabilitiesMask != 0)
201   Объявляет — TStringBuilder<256> Builder;
203   Цикл с условием — while (MissingCapabilitiesMask)
205     Объявляет — uint64 CapabilityIndex = FMath::CountTrailingZeros64(MissingCapabilitiesMask);
206     Обновляет MissingCapabilitiesMask операцией &= с MissingCapabilitiesMask - 1
208     Вызывает Builder.Append(TEXT("Requested query context '"))
209     Вызывает Builder.Append(IContextContract::GetCapabilityName(static_cast<int32>(CapabilityIndex)).ToString())
210     Вызывает Builder.Append(TEXT("' is not supported by query context implementation.\n"))
213   Вызывает Builder.Append(TEXT("The following types are supported by this query context: \n"))
214   Перебор — for (const FName& CapabilityName : StaticGetSupportedCapabilities())
216     Вызывает Builder.Append(TEXT("    "))
217     Вызывает Builder.Append(CapabilityName.ToString())
218     Вызывает Builder.AppendChar(TEXT('\n'))
220   Вызывает checkf(false, TEXT("%s"), *Builder)
```

<a id="sym-1582594"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticGetSupportedCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 225 · function

```
TConstArrayView<FName> UE::Editor::DataStorage::Queries::TQueryContextImpl::StaticGetSupportedCapabilities()
```

AST · строки 225–232

```
227 Операция — static_assert(sizeof...(ImplementationTypes) > 0, "At least one context capability needs to be implemented to work with a query context contract.");
230 Объявляет — static TArray<FName> Result = { ImplementationTypes::Name... };
231 Возвращает Result
```

<a id="sym-1582595"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::CheckCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 235 · function

```
bool UE::Editor::DataStorage::Queries::TQueryContextImpl::CheckCompatibility(uint64 CapabilityMask) const
```

Возвращает результат SupportsCapabilities с аргументами CapabilityMask. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает SupportsCapabilities(CapabilityMask)
```

<a id="sym-1582596"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::ReportCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 241 · function

```
void UE::Editor::DataStorage::Queries::TQueryContextImpl::ReportCompatibility(uint64 CapabilityMask) const
```

Передаёт управление StaticReportCompatibility с аргументами CapabilityMask. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает StaticReportCompatibility(CapabilityMask)
```

<a id="sym-1582597"></a>

## UE::Editor::DataStorage::Queries::TQueryContextImpl::GetSupportedCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContextImplementation.inl, строка 247 · function

```
TConstArrayView<FName> UE::Editor::DataStorage::Queries::TQueryContextImpl::GetSupportedCapabilities() const
```

Возвращает результат StaticGetSupportedCapabilities без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает StaticGetSupportedCapabilities()
```

<a id="sym-1582598"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombinerImpl::~IContextContractCombinerImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 15 · prototype

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombinerImpl::~IContextContractCombinerImpl()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582599"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombinerImpl::~IContextContractCombinerImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 21 · prototype

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombinerImpl::~IContextContractCombinerImpl()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582600"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::~IContextContractCombiner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 27 · prototype

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::~IContextContractCombiner()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582601"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::ImplementsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 33 · function

```
bool UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::ImplementsCapability(const FName & Capability)
```

AST · строки 33–38

```
35 Возвращает FCapabilityCompatibilityCheck<Implementation, Base<IContextCapability>>::Value && Base<IContextCapability>::Name == Capability
```

<a id="sym-1582602"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::ImplementsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 41 · function

```
bool UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::ImplementsCapability(int32 CapabilityId)
```

AST · строки 41–46

```
43 Возвращает FCapabilityCompatibilityCheck<Implementation, Base<IContextCapability>>::Value && Base<IContextCapability>::Id == CapabilityId
```

<a id="sym-1582603"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetCapabilityName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 49 · function

```
FName UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetCapabilityName(int32 CapabilityId)
```

AST с фрагментами · строки 49–54

```
51 Объявляет — FName Result;
52 Операция — (void)(((Bases<IContextCapability>::Id == CapabilityId && (Result = Bases<IContextCapability>::Name, true)) || ...)
53 Возвращает Result
```

<a id="sym-1582604"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 57 · function

```
bool UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::SupportsCapability()
```

AST · строки 57–60

```
59 Возвращает FCapabilityCompatibilityCheck<Implementation, RequestedCapability>::Value
```

<a id="sym-1582605"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 63 · function

```
bool UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::SupportsCapability(const FName & Capability)
```

AST · строки 63–66

```
65 Возвращает (ImplementsCapability<Implementation, Bases>(Capability) || ...)
```

<a id="sym-1582606"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::SupportsCapability

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 69 · function

```
bool UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::SupportsCapability(int32 CapabilityId)
```

AST · строки 69–72

```
71 Возвращает (ImplementsCapability<Implementation, Bases>(CapabilityId) || ...)
```

<a id="sym-1582607"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::CountSupportedCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 75 · function

```
int32 UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::CountSupportedCapabilities()
```

AST · строки 75–78

```
77 Возвращает 0 + ((SupportsCapability<Implementation, Bases<IContextCapability>>() ? 1 : 0) + ...)
```

<a id="sym-1582608"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityNameList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 81 · function

```
TConstArrayView<FName> UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityNameList()
```

AST · строки 81–102

```
83 Объявляет — static TConstArrayView<FName> Result = []() { constexpr int32 CapabilityCount = CountSupportedCapabilities<Implementation>(); static_assert(CapabilityCount > 0, "At least one context capability needs to be implemented to work with a query context contract."); static FName Capabilities[CapabilityCount] = {}; int32 Index = 0; ( [&] { if constexpr (SupportsCapability<Implementation, Bases<IContextCapability>>()) { Capabilities[Index++] = Bases<IContextCapability>::Name; } }(), ...); return TConstArrayView<FName>(Capabilities, CapabilityCount); }();
101 Возвращает Result
```

<a id="sym-1582609"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityNameList::__anondfc421360102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 84 · function

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityNameList::__anondfc421360102()
```

Лямбда AST · строки 84–100

```
83 Захват лямбды — []
85 Объявляет — constexpr int32 CapabilityCount = CountSupportedCapabilities<Implementation>();
86 Операция — static_assert(CapabilityCount > 0, "At least one context capability needs to be implemented to work with a query context contract.");
87 Объявляет — static FName Capabilities[CapabilityCount] = {};
89 Объявляет — int32 Index = 0;
90 Операция — ( [&] { if constexpr (SupportsCapability<Implementation, Bases<IContextCapability>>()) { Capabilities[Index++] = Bases<IContextCapability>::Name; } }(), ...)
99 Возвращает TConstArrayView<FName>(Capabilities, CapabilityCount)
```

<a id="sym-1582610"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityNameList::__anondfc421360102::__anondfc421360202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 92 · function

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityNameList::__anondfc421360102::__anondfc421360202
```

Лямбда AST · строки 92–97

```
91 Захват лямбды — [&]
93 Если (SupportsCapability<Implementation, Bases<IContextCapability>>())
95   Записывает в Capabilities[Index++] значение Bases<IContextCapability>::Name
```

<a id="sym-1582611"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityIdList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 105 · function

```
TConstArrayView<int32> UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityIdList()
```

AST · строки 105–126

```
107 Объявляет — static TConstArrayView<int32> Result = []() { constexpr int32 CapabilityCount = CountSupportedCapabilities<Implementation>(); static_assert(CapabilityCount > 0, "At least one context capability needs to be implemented to work with a query context contract."); static int32 CapabilityIds[CapabilityCount] = {}; int32 Index = 0; ( [&] { if constexpr (SupportsCapability<Implementation, Bases<IContextCapability>>()) { CapabilityIds[Index++] = Bases<IContextCapability>::Id; } }(), ...); return TConstArrayView<int32>(CapabilityIds, CapabilityCount); }();
125 Возвращает Result
```

<a id="sym-1582612"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityIdList::__anondfc421360302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 108 · function

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityIdList::__anondfc421360302()
```

Лямбда AST · строки 108–124

```
107 Захват лямбды — []
109 Объявляет — constexpr int32 CapabilityCount = CountSupportedCapabilities<Implementation>();
110 Операция — static_assert(CapabilityCount > 0, "At least one context capability needs to be implemented to work with a query context contract.");
111 Объявляет — static int32 CapabilityIds[CapabilityCount] = {};
113 Объявляет — int32 Index = 0;
114 Операция — ( [&] { if constexpr (SupportsCapability<Implementation, Bases<IContextCapability>>()) { CapabilityIds[Index++] = Bases<IContextCapability>::Id; } }(), ...)
123 Возвращает TConstArrayView<int32>(CapabilityIds, CapabilityCount)
```

<a id="sym-1582613"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityIdList::__anondfc421360302::__anondfc421360402

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 116 · function

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityIdList::__anondfc421360302::__anondfc421360402
```

Лямбда AST · строки 116–121

```
115 Захват лямбды — [&]
117 Если (SupportsCapability<Implementation, Bases<IContextCapability>>())
119   Записывает в CapabilityIds[Index++] значение Bases<IContextCapability>::Id
```

<a id="sym-1582614"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityMask

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 129 · function

```
uint64 UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityMask()
```

AST · строки 129–140

```
131 Объявляет — uint64 Result = 0;
132 Операция — ([&] { if constexpr (SupportsCapability<Implementation, Bases<IContextCapability>>()) { Result = Result | (uint64(1) << Bases<IContextCapability>::Id); } }(), ...)
139 Возвращает Result
```

<a id="sym-1582615"></a>

## UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityMask::__anondfc421360502

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 133 · function

```
UE::Editor::DataStorage::Queries::Private::IContextContractCombiner::GetSupportedCapabilityMask::__anondfc421360502
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [&]
134 Если (SupportsCapability<Implementation, Bases<IContextCapability>>())
136   Записывает в Result значение Result | (uint64(1) << Bases<IContextCapability>::Id)
```

<a id="sym-1582616"></a>

## UE::Editor::DataStorage::Queries::Private::IPreContextContractCombiner::~IPreContextContractCombiner

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 147 · prototype

```
UE::Editor::DataStorage::Queries::Private::IPreContextContractCombiner::~IPreContextContractCombiner()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582617"></a>

## UE::Editor::DataStorage::Queries::IContextContract::~IContextContract

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 178 · prototype

```
UE::Editor::DataStorage::Queries::IContextContract::~IContextContract()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582618"></a>

## UE::Editor::DataStorage::Queries::IContextContract::CheckCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 180 · prototype

```
bool  UE::Editor::DataStorage::Queries::IContextContract::CheckCompatibility(uint64 CapabilityMask) const
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582619"></a>

## UE::Editor::DataStorage::Queries::IContextContract::CheckCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 182 · function

```
bool UE::Editor::DataStorage::Queries::IContextContract::CheckCompatibility() const
```

AST · строки 182–186

```
184 Объявляет — constexpr uint64 CapabilityMask = ((uint64(1) << Capabilities::Id) | ...);
185 Возвращает CheckCompatibility(CapabilityMask)
```

<a id="sym-1582620"></a>

## UE::Editor::DataStorage::Queries::IContextContract::ReportCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 188 · prototype

```
void UE::Editor::DataStorage::Queries::IContextContract::ReportCompatibility(uint64 CapabilityMask) const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582621"></a>

## UE::Editor::DataStorage::Queries::IContextContract::ReportCompatibility

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 190 · function

```
void UE::Editor::DataStorage::Queries::IContextContract::ReportCompatibility() const
```

AST · строки 190–194

```
192 Объявляет — constexpr uint64 CapabilityMask = ((uint64(1) << Capabilities::Id) | ...);
193 Вызывает ReportCompatibility(CapabilityMask)
```

<a id="sym-1582622"></a>

## UE::Editor::DataStorage::Queries::IContextContract::GetSupportedCapabilities

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryContract.h, строка 196 · prototype

```
TConstArrayView<FName> UE::Editor::DataStorage::Queries::IContextContract::GetSupportedCapabilities() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582623"></a>

## UE::Editor::DataStorage::Queries::TResult::Add

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArgumentTypes.h, строка 48 · prototype

```
void UE::Editor::DataStorage::Queries::TResult::Add(RowHandle Row,ResultType ResultValue)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582624"></a>

## UE::Editor::DataStorage::Queries::TBatch::TBatch

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArgumentTypes.h, строка 65 · prototype

```
UE::Editor::DataStorage::Queries::TBatch::TBatch()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582625"></a>

## UE::Editor::DataStorage::Queries::TBatch::GetView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArgumentTypes.h, строка 68 · function

```
TArrayView<T> UE::Editor::DataStorage::Queries::TBatch::GetView(int32 BatchSize)
```

AST · строки 68–68

```
68 Возвращает TArrayView<T>(Values, BatchSize)
```

<a id="sym-1582626"></a>

## UE::Editor::DataStorage::Queries::TBatch::GetData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArgumentTypes.h, строка 71 · function

```
T * UE::Editor::DataStorage::Queries::TBatch::GetData()
```

AST · строки 71–71

```
71 Возвращает Values
```

<a id="sym-1582627"></a>

## UE::Editor::DataStorage::Queries::TBatch::GetData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArgumentTypes.h, строка 73 · function

```
const T * UE::Editor::DataStorage::Queries::TBatch::GetData() const
```

AST · строки 73–73

```
73 Возвращает Values
```

<a id="sym-1582628"></a>

## UE::Editor::DataStorage::Queries::TBatch::TBatch

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArgumentTypes.h, строка 76 · function

```
UE::Editor::DataStorage::Queries::TBatch::TBatch(T * Values)
```

AST · строки 76–76

```
76 Инициализирует — : Values(Values)
76 Пустое тело функции.
```

<a id="sym-1582629"></a>

## UE::Editor::DataStorage::Queries::TBatch::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArgumentTypes.h, строка 77 · function

```
TBatch & UE::Editor::DataStorage::Queries::TBatch::operator =(T * InValues)
```

Границы Ctags · строки 77–77

```
77 Записывает в Values значение InValues
77 Возвращает *this
```

<a id="sym-1582630"></a>

## UE::Editor::DataStorage::Queries::Private::TPointerForwarder::TPointerForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 42 · prototype

```
UE::Editor::DataStorage::Queries::Private::TPointerForwarder::TPointerForwarder()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582631"></a>

## UE::Editor::DataStorage::Queries::Private::TPointerForwarder::TPointerForwarder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 43 · function

```
UE::Editor::DataStorage::Queries::Private::TPointerForwarder::TPointerForwarder(T * Value)
```

AST · строки 43–43

```
43 Инициализирует — : Value(Value)
43 Пустое тело функции.
```

<a id="sym-1582632"></a>

## UE::Editor::DataStorage::Queries::Private::TPointerForwarder::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 44 · function

```
TPointerForwarder & UE::Editor::DataStorage::Queries::Private::TPointerForwarder::operator =(T * InValue)
```

Границы Ctags · строки 44–44

```
44 Записывает в Value значение InValue
44 Возвращает *this
```

<a id="sym-1582633"></a>

## UE::Editor::DataStorage::Queries::Private::TPointerForwarder::operator T&

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 46 · function

```
UE::Editor::DataStorage::Queries::Private::TPointerForwarder::operator T&() const
```

Границы Ctags · строки 46–46

```
46 Возвращает *Value
```

<a id="sym-1582634"></a>

## UE::Editor::DataStorage::Queries::Private::TPointerForwarder::Increment

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 47 · function

```
void UE::Editor::DataStorage::Queries::Private::TPointerForwarder::Increment()
```

AST · строки 47–47

```
47 Операция — Value++
```

<a id="sym-1582635"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::FirstIndexOfType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 193 · prototype

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::FirstIndexOfType()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582661)

<a id="sym-1582636"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlags

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 196 · prototype

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlags()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582662)

<a id="sym-1582637"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::HasFlags

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 199 · prototype

```
bool UE::Editor::DataStorage::Queries::Private::TArgumentInfo::HasFlags()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582663)

<a id="sym-1582638"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 202 · prototype

```
TConstArrayView<const UScriptStruct * > UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582674)

<a id="sym-1582639"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResult

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 215 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResult(ArgumentList & Arguments,TResult<T> & Result)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582664)

<a id="sym-1582640"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountResults

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 216 · prototype

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountResults()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582665)

<a id="sym-1582641"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 220 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext(ArgumentList & Arguments,IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582666)

<a id="sym-1582642"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 221 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext(ArgumentList & Arguments,const IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582667)

<a id="sym-1582643"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IsContextConst

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 222 · prototype

```
bool UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IsContextConst()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582668)

<a id="sym-1582644"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountContexts

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 223 · prototype

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountContexts()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582669)

<a id="sym-1582645"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 226 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControl(ArgumentList & Arguments,EFlowControl & FlowControl)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582670)

<a id="sym-1582646"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlowControls

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 227 · prototype

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlowControls()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582671)

<a id="sym-1582647"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountConstColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 229 · prototype

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountConstColumns()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582672)

<a id="sym-1582648"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountMutableColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 230 · prototype

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountMutableColumns()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582673)

<a id="sym-1582649"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListConstColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 231 · prototype

```
TConstArrayView<const UScriptStruct * > UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListConstColumns()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582677)

<a id="sym-1582650"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListMutableColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 232 · prototype

```
TConstArrayView<const UScriptStruct * > UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListMutableColumns()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582678)

<a id="sym-1582651"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetConstColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 233 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetConstColumns(ArgumentList & Arguments,TConstArrayView<const void * > Columns)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582679)

<a id="sym-1582652"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetMutableColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 234 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetMutableColumns(ArgumentList & Arguments,TConstArrayView<void * > Columns)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582681)

<a id="sym-1582653"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 235 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumns(ArgumentList & Arguments)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582683)

<a id="sym-1582654"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResultUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 239 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResultUnguarded(ArgumentList & Arguments,TResult<T> & Result)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582685)

<a id="sym-1582655"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 241 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded(ArgumentList & Arguments,IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582686)

<a id="sym-1582656"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 243 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded(ArgumentList & Arguments,const IContextContract & Contract)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582687)

<a id="sym-1582657"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControlUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 245 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControlUnguarded(ArgumentList & Arguments,EFlowControl & FlowControl)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582688)

<a id="sym-1582658"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumnUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.h, строка 247 · prototype

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumnUnguarded(ArgumentList & Arguments)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582689)

<a id="sym-1582659"></a>

## UE::Editor::DataStorage::Queries::Private::FirstIndexOfTypeImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 9 · function

```
int32 UE::Editor::DataStorage::Queries::Private::FirstIndexOfTypeImpl()
```

AST · строки 9–12

```
11 Возвращает -1
```

<a id="sym-1582660"></a>

## UE::Editor::DataStorage::Queries::Private::FirstIndexOfTypeImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 15 · function

```
int32 UE::Editor::DataStorage::Queries::Private::FirstIndexOfTypeImpl()
```

AST · строки 15–25

```
17 Если (EnumHasAnyFlags(TArgument<Arg>::Flags, TypeFlag))
19   Возвращает Index
21 Иначе
23   Возвращает FirstIndexOfTypeImpl<TypeFlag, Index + 1, Args...>()
```

<a id="sym-1582661"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::FirstIndexOfType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 29 · function

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::FirstIndexOfType()
```

AST · строки 29–39

```
31 Если (sizeof...(Args) > 0)
33   Возвращает FirstIndexOfTypeImpl<TypeFlag, 0, Args...>()
35 Иначе
37   Возвращает INDEX_NONE
```

<a id="sym-1582662"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlags

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 43 · function

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlags()
```

AST · строки 43–46

```
45 Возвращает (0 + ... + (EnumHasAllFlags(TArgument<Args>::Flags, Flags) ? 1 : 0))
```

<a id="sym-1582663"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::HasFlags

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 50 · function

```
bool UE::Editor::DataStorage::Queries::Private::TArgumentInfo::HasFlags()
```

AST · строки 50–54

```
52 Операция — using NthArg = typename TTupleElement<Index, TTuple<Args...>>::Type;
53 Возвращает EnumHasAllFlags(TArgument<NthArg>::Flags, Flags)
```

<a id="sym-1582664"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResult

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 58 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResult(ArgumentList & Arguments,TResult<T> & Result)
```

AST · строки 58–64

```
60 Если (ResultIndex >= 0)
62   Вызывает SetResultUnguarded<ResultIndex>(Arguments, Result)
```

<a id="sym-1582665"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountResults

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 67 · function

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountResults()
```

AST · строки 67–70

```
69 Возвращает CountFlags<EArgumentFlags::Type_Result>()
```

<a id="sym-1582666"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 73 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext(ArgumentList & Arguments,IContextContract & Contract)
```

AST · строки 73–79

```
75 Если (ContextIndex >= 0)
77   Вызывает SetContextUnguarded<ContextIndex>(Arguments, Contract)
```

<a id="sym-1582667"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 82 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContext(ArgumentList & Arguments,const IContextContract & Contract)
```

AST · строки 82–88

```
84 Если (ContextIndex >= 0)
86   Вызывает SetContextUnguarded<ContextIndex>(Arguments, Contract)
```

<a id="sym-1582668"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IsContextConst

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 91 · function

```
bool UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IsContextConst()
```

AST · строки 91–101

```
93 Если (ContextIndex >= 0)
95   Возвращает HasFlags<ContextIndex, EArgumentFlags::IsConst>()
97 Иначе
99   Возвращает false
```

<a id="sym-1582669"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountContexts

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 104 · function

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountContexts()
```

AST · строки 104–107

```
106 Возвращает CountFlags<EArgumentFlags::Type_Context>()
```

<a id="sym-1582670"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 110 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControl(ArgumentList & Arguments,EFlowControl & FlowControl)
```

AST · строки 110–116

```
112 Если (FlowIndex >= 0)
114   Вызывает SetFlowControlUnguarded<FlowIndex>(Arguments, FlowControl)
```

<a id="sym-1582671"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlowControls

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 119 · function

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountFlowControls()
```

AST · строки 119–122

```
121 Возвращает CountFlags<EArgumentFlags::Type_FlowControl>()
```

<a id="sym-1582672"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountConstColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 125 · function

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountConstColumns()
```

AST · строки 125–128

```
127 Возвращает CountFlags<EArgumentFlags::IsConst | EArgumentFlags::Type_Column>()
```

<a id="sym-1582673"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountMutableColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 131 · function

```
int32 UE::Editor::DataStorage::Queries::Private::TArgumentInfo::CountMutableColumns()
```

AST · строки 131–134

```
133 Возвращает CountFlags<EArgumentFlags::IsMutable | EArgumentFlags::Type_Column>()
```

<a id="sym-1582674"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 138 · function

```
TConstArrayView<const UScriptStruct * > UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns()
```

AST · строки 138–166

```
140 Объявляет — constexpr int32 ColumnCount = CountFlags<Flags>();
141 Если (ColumnCount > 0)
143   Объявляет — static TConstArrayView<const UScriptStruct*> Result = [&]() { static const UScriptStruct* ResultColumns[ColumnCount]; int32 Index = 0; ( [&] { if constexpr (EnumHasAllFlags(TArgument<Args>::Flags, Flags)) { ResultColumns[Index++] = TArgument<Args>::ColumnType::StaticStruct(); } }(), ... ); return TConstArrayView<const UScriptStruct*>(ResultColumns, ColumnCount); }();
160   Возвращает Result
162 Иначе
164   Возвращает TConstArrayView<const UScriptStruct*>()
```

<a id="sym-1582675"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns::__anonaf6ff5af0102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 145 · function

```
UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns::__anonaf6ff5af0102()
```

Лямбда AST · строки 145–159

```
144 Захват лямбды — [&]
146 Объявляет — static const UScriptStruct* ResultColumns[ColumnCount];
147 Объявляет — int32 Index = 0;
148 Операция — ( [&] { if constexpr (EnumHasAllFlags(TArgument<Args>::Flags, Flags)) { ResultColumns[Index++] = TArgument<Args>::ColumnType::StaticStruct(); } }(), ... )
158 Возвращает TConstArrayView<const UScriptStruct*>(ResultColumns, ColumnCount)
```

<a id="sym-1582676"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns::__anonaf6ff5af0102::__anonaf6ff5af0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 150 · function

```
UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListColumns::__anonaf6ff5af0102::__anonaf6ff5af0202
```

Лямбда AST · строки 150–155

```
149 Захват лямбды — [&]
151 Если (EnumHasAllFlags(TArgument<Args>::Flags, Flags))
153   Записывает в ResultColumns[Index++] значение TArgument<Args>::ColumnType::StaticStruct()
```

<a id="sym-1582677"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListConstColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 169 · function

```
TConstArrayView<const UScriptStruct * > UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListConstColumns()
```

AST · строки 169–172

```
171 Возвращает ListColumns<EArgumentFlags::IsConst | EArgumentFlags::Type_Column>()
```

<a id="sym-1582678"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListMutableColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 175 · function

```
TConstArrayView<const UScriptStruct * > UE::Editor::DataStorage::Queries::Private::TArgumentInfo::ListMutableColumns()
```

AST · строки 175–178

```
177 Возвращает ListColumns<EArgumentFlags::IsMutable | EArgumentFlags::Type_Column>()
```

<a id="sym-1582679"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetConstColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 181 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetConstColumns(ArgumentList & Arguments,TConstArrayView<const void * > Columns)
```

AST · строки 181–191

```
183 Объявляет — const void* const* ColumnIt = Columns.GetData();
184 Операция — ([&]{ using ArgumentType = TArgument<Args>; if constexpr (EnumHasAllFlags(ArgumentType::Flags, EArgumentFlags::IsConst | EArgumentFlags::Type_Column)) { Arguments.template Get<typename ArgumentType::ArgumentType>() = static_cast<typename ArgumentType::PointerCastType>(*ColumnIt++); } }(), ...)
```

<a id="sym-1582680"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetConstColumns::__anonaf6ff5af0302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 184 · function

```
UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetConstColumns::__anonaf6ff5af0302
```

Лямбда AST · строки 184–190

```
184 Захват лямбды — [&]
185 Операция — using ArgumentType = TArgument<Args>;
186 Если (EnumHasAllFlags(ArgumentType::Flags, EArgumentFlags::IsConst | EArgumentFlags::Type_Column))
188   Записывает в Arguments.template Get<typename ArgumentType::ArgumentType>() значение static_cast<typename ArgumentType::PointerCastType>(*ColumnIt++)
```

<a id="sym-1582681"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetMutableColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 194 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetMutableColumns(ArgumentList & Arguments,TConstArrayView<void * > Columns)
```

AST · строки 194–204

```
196 Объявляет — void* const* ColumnIt = Columns.GetData();
197 Операция — ([&]{ using ArgumentType = TArgument<Args>; if constexpr (EnumHasAllFlags(ArgumentType::Flags, EArgumentFlags::IsMutable | EArgumentFlags::Type_Column)) { Arguments.template Get<typename ArgumentType::ArgumentType>() = static_cast<typename ArgumentType::PointerCastType>(*ColumnIt++); } }(), ...)
```

<a id="sym-1582682"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetMutableColumns::__anonaf6ff5af0402

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 197 · function

```
UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetMutableColumns::__anonaf6ff5af0402
```

Лямбда AST · строки 197–203

```
197 Захват лямбды — [&]
198 Операция — using ArgumentType = TArgument<Args>;
199 Если (EnumHasAllFlags(ArgumentType::Flags, EArgumentFlags::IsMutable | EArgumentFlags::Type_Column))
201   Записывает в Arguments.template Get<typename ArgumentType::ArgumentType>() значение static_cast<typename ArgumentType::PointerCastType>(*ColumnIt++)
```

<a id="sym-1582683"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 207 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumns(ArgumentList & Arguments)
```

AST · строки 207–216

```
209 Операция — ([&] { using ArgumentType = TArgument<Args>; if constexpr (EnumHasAllFlags(ArgumentType::Flags, EArgumentFlags::SingleArgument | EArgumentFlags::Type_Column)) { IncrementColumnUnguarded<typename ArgumentType::ArgumentType>(Arguments); } }(), ...)
```

<a id="sym-1582684"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumns::__anonaf6ff5af0502

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 209 · function

```
UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumns::__anonaf6ff5af0502
```

Лямбда AST · строки 209–215

```
209 Захват лямбды — [&]
210 Операция — using ArgumentType = TArgument<Args>;
211 Если (EnumHasAllFlags(ArgumentType::Flags, EArgumentFlags::SingleArgument | EArgumentFlags::Type_Column))
213   Вызывает IncrementColumnUnguarded<typename ArgumentType::ArgumentType>(Arguments)
```

<a id="sym-1582685"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResultUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 220 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetResultUnguarded(ArgumentList & Arguments,TResult<T> & Result)
```

AST · строки 220–225

```
222 Операция — static_assert(std::is_same_v<T, typename TIndexToArgInfo<Index, Args...>::BaseType>, "Result type used doesn't match the result type in the function's arguments.");
224 Записывает в Arguments.template Get<Index>() значение &Result
```

<a id="sym-1582686"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 229 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded(ArgumentList & Arguments,IContextContract & Contract)
```

AST с фрагментами · строки 229–232

```
231 Обновляет Arguments.template Get<Index>() операцией = typename с TTupleElement<Index, ArgumentList>::Type(Contract)
```

<a id="sym-1582687"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 236 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetContextUnguarded(ArgumentList & Arguments,const IContextContract & Contract)
```

AST с фрагментами · строки 236–239

```
238 Обновляет Arguments.template Get<Index>() операцией = typename с TTupleElement<Index, ArgumentList>::Type(Contract)
```

<a id="sym-1582688"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControlUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 243 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::SetFlowControlUnguarded(ArgumentList & Arguments,EFlowControl & FlowControl)
```

AST · строки 243–246

```
245 Записывает в Arguments.template Get<Index>() значение &FlowControl
```

<a id="sym-1582689"></a>

## UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumnUnguarded

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctionArguments.inl, строка 250 · function

```
void UE::Editor::DataStorage::Queries::Private::TArgumentInfo::IncrementColumnUnguarded(ArgumentList & Arguments)
```

AST · строки 250–253

```
252 Вызывает Arguments.template Get<ArgumentType>().Increment()
```

<a id="sym-1582690"></a>

## UE::Editor::DataStorage::Queries::IQueryFunctionResponse::~IQueryFunctionResponse

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 22 · prototype

```
UE::Editor::DataStorage::Queries::IQueryFunctionResponse::~IQueryFunctionResponse()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582691"></a>

## UE::Editor::DataStorage::Queries::IQueryFunctionResponse::GetBatchRows

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 24 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::Queries::IQueryFunctionResponse::GetBatchRows() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582692"></a>

## UE::Editor::DataStorage::Queries::IQueryFunctionResponse::GetConstColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 25 · prototype

```
void UE::Editor::DataStorage::Queries::IQueryFunctionResponse::GetConstColumns(TArrayView<const void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582693"></a>

## UE::Editor::DataStorage::Queries::IQueryFunctionResponse::GetMutableColumns

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 27 · prototype

```
void UE::Editor::DataStorage::Queries::IQueryFunctionResponse::GetMutableColumns(TArrayView<void * > ColumnsData,TConstArrayView<const UScriptStruct * > ColumnTypes)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582694"></a>

## UE::Editor::DataStorage::Queries::IQueryFunctionResponse::SetCurrentRow

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 29 · prototype

```
void UE::Editor::DataStorage::Queries::IQueryFunctionResponse::SetCurrentRow(RowHandle Row)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582695"></a>

## UE::Editor::DataStorage::Queries::ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 44 · prototype

```
UE::Editor::DataStorage::Queries::ENUM_CLASS_FLAGS(EFunctionCallConfig)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1582696"></a>

## UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 68 · prototype

```
EFlowControl UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal(TResult<ReturnType> & Result,ContractType Contract,FunctionResponseType Response) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582711)

<a id="sym-1582697"></a>

## UE::Editor::DataStorage::Queries::TQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 78 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TQueryFunction::Call(TResult<ReturnType> & Result,IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 78–81

```
80 Возвращает this->template CallInternal<Config>(Result, Contract, Response)
```

<a id="sym-1582698"></a>

## UE::Editor::DataStorage::Queries::TQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 83 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TQueryFunction::Call(TResult<ReturnType> & Result,IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 83–86

```
85 Возвращает this->template CallInternal<EFunctionCallConfig::None>(Result, Contract, Response)
```

<a id="sym-1582699"></a>

## UE::Editor::DataStorage::Queries::TQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 96 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TQueryFunction::Call(IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 96–100

```
98 Объявляет — TResult<void> Dummy;
99 Возвращает this->template CallInternal<Config>(Dummy, Contract, Response)
```

<a id="sym-1582700"></a>

## UE::Editor::DataStorage::Queries::TQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 102 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TQueryFunction::Call(IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 102–105

```
104 Возвращает this->Call<EFunctionCallConfig::None>(Contract, Response)
```

<a id="sym-1582701"></a>

## UE::Editor::DataStorage::Queries::TConstQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 115 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TConstQueryFunction::Call(TResult<ReturnType> & Result,const IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 115–118

```
117 Возвращает this->template CallInternal<Config>(Result, Contract, Response)
```

<a id="sym-1582702"></a>

## UE::Editor::DataStorage::Queries::TConstQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 120 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TConstQueryFunction::Call(TResult<ReturnType> & Result,const IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 120–123

```
122 Возвращает this->template CallInternal<EFunctionCallConfig::None>(Result, Contract, Response)
```

<a id="sym-1582703"></a>

## UE::Editor::DataStorage::Queries::TConstQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 133 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TConstQueryFunction::Call(const IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 133–137

```
135 Объявляет — TResult<void> Dummy;
136 Возвращает this->template CallInternal<Config>(Dummy, Contract, Response)
```

<a id="sym-1582704"></a>

## UE::Editor::DataStorage::Queries::TConstQueryFunction::Call

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 139 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TConstQueryFunction::Call(const IContextContract & Contract,FunctionResponseType Response) const
```

AST · строки 139–142

```
141 Возвращает this->Call<EFunctionCallConfig::None>(Contract, Response)
```

<a id="sym-1582705"></a>

## UE::Editor::DataStorage::Queries::BuildQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 146 · prototype

```
TQueryFunction<Return> UE::Editor::DataStorage::Queries::BuildQueryFunction(Function && Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582714)

<a id="sym-1582706"></a>

## UE::Editor::DataStorage::Queries::BuildConstQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.h, строка 149 · prototype

```
TConstQueryFunction<Return> UE::Editor::DataStorage::Queries::BuildConstQueryFunction(Function && Callback)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582716)

<a id="sym-1582707"></a>

## UE::Editor::DataStorage::Queries::Private::TFunctionInfo::StaticValidation

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 84 · function

```
void UE::Editor::DataStorage::Queries::Private::TFunctionInfo::StaticValidation()
```

AST · строки 84–134

```
86 Операция — static_assert(bIsValidQueryFunction, "The provided function is not compatible with a query callback. " "One or more arguments are possibly incompatible.");
89 Операция — static_assert(ArgumentInfo::CountContexts() <= 1, "Only zero or one context can be added as an argument.");
90 Операция — static_assert(ArgumentInfo::CountFlowControls() <= 1, "Only zero or one flow control arguments can be added.");
92 Если (bIsConst)
94   Операция — static_assert(ArgumentInfo::IsContextConst(), "Const functions require a const query context (TConstQueryContext).");
95   Операция — static_assert(ArgumentInfo::CountMutableColumns() == 0, "Const functions can not bind to mutable columns.");
98 Если (std::is_same_v<RequestedReturnType, void>)
100   Операция — static_assert(ArgumentInfo::ResultIndex == INDEX_NONE, "The query function being build has no return value and can't therefore accept a TResult.");
102   Операция — static_assert(std::is_same_v<ReturnType, void>, "The return type of the provided query is expected to be void.");
105 Иначе
107   Если (bIsSingleRowProcessor)
109     Если (ArgumentInfo::ResultIndex >= 0)
111       Операция — static_assert(ArgumentInfo::CountResults() == 1, "Only one TResult can be present.");
112       Операция — static_assert(std::is_same_v<typename ArgumentInfo::ResultType, RequestedReturnType>, "The type used for TResult is not compatible with the result type expected for the query function.");
114       Операция — static_assert(std::is_same_v<ReturnType, void>, "The return type of the provided query is expected to be void when a TResult is provided.");
117     Иначе
119       Операция — static_assert(std::is_convertible_v<ReturnType, RequestedReturnType>, "The type returned is not compatible with the result type expected for the query function.");
123   Иначе
125     Операция — static_assert(ArgumentInfo::ResultIndex >= 0, "Batch processing a function that expects a result it's required that a TResult is used.");
127     Операция — static_assert(ArgumentInfo::CountResults() == 1, "Only one TResult can be present.");
128     Операция — static_assert(std::is_same_v<typename ArgumentInfo::ResultType, RequestedReturnType>, "The type used for TResult is not compatible with the result type expected for the query function.");
130     Операция — static_assert(std::is_same_v<ReturnType, void>, "The return type of the provided query is expected to be void for batch processing functions.");
```

<a id="sym-1582708"></a>

## UE::Editor::DataStorage::Queries::Private::TFunctionInfo::SetupResult

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 137 · function

```
void UE::Editor::DataStorage::Queries::Private::TFunctionInfo::SetupResult(TQueryFunction<RequestedReturnType> & Result)
```

AST · строки 137–150

```
139 Если (!std::is_same_v<void, ContextType>)
141   Записывает в Result.CapabilityMask значение IContextContract::GetSupportedCapabilityMask<typename ContextType::Capabilities>()
143 Иначе
145   Записывает в Result.CapabilityMask значение 0
147 Записывает в Result.ConstColumnTypes значение ArgumentInfo::ListConstColumns()
148 Записывает в Result.MutableColumnTypes значение ArgumentInfo::ListMutableColumns()
149 Записывает в Result.bIsSingleRowProcessor значение bIsSingleRowProcessor
```

<a id="sym-1582709"></a>

## UE::Editor::DataStorage::Queries::Private::TFunctionInfo::SetupResult

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 153 · function

```
void UE::Editor::DataStorage::Queries::Private::TFunctionInfo::SetupResult(TConstQueryFunction<RequestedReturnType> & Result)
```

AST · строки 153–165

```
155 Если (!std::is_same_v<void, ContextType>)
157   Записывает в Result.CapabilityMask значение IContextContract::GetSupportedCapabilityMask<typename ContextType::Capabilities>()
159 Иначе
161   Записывает в Result.CapabilityMask значение 0
163 Записывает в Result.ConstColumnTypes значение ArgumentInfo::ListConstColumns()
164 Записывает в Result.bIsSingleRowProcessor значение bIsSingleRowProcessor
```

<a id="sym-1582710"></a>

## UE::Editor::DataStorage::Queries::Private::CallBody

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 169 · function

```
EFlowControl UE::Editor::DataStorage::Queries::Private::CallBody(TResult<ReturnType> & QueryResult,typename TQueryFunctionBase<ReturnType,bIsConst>::ContractType Contract,typename TQueryFunctionBase<ReturnType,bIsConst>::FunctionResponseType Response,typename TQueryFunctionBase<ReturnType,bIsConst>::FunctionSpecializationCallback Specialization,FunctionType && Callback,EFlowControl IncompleteRowFlowControl)
```

AST · строки 169–251

```
177 Операция — using ArgumentList = typename ArgumentInfo::ArgumentList;
179 Объявляет — TConstArrayView<const UScriptStruct*> ConstColumnTypes = ArgumentInfo::ListConstColumns();
180 Объявляет — const void** ConstColumnsData = static_cast<const void**>(FMemory_Alloca(sizeof(void*) * ConstColumnTypes.Num()));
181 Объявляет — TArrayView<const void*> ConstColumns(ConstColumnsData, ConstColumnTypes.Num());
183 Объявляет — TConstArrayView<const UScriptStruct*> MutableColumnTypes;
184 Объявляет — TArrayView<void*> MutableColumns;
185 Если (!bIsConst)
187   Записывает в MutableColumnTypes значение ArgumentInfo::ListMutableColumns()
188   Объявляет — void** MutableColumnsData = static_cast<void**>(FMemory_Alloca(sizeof(void*) * MutableColumnTypes.Num()));
189   Записывает в MutableColumns значение TArrayView<void*>(MutableColumnsData, MutableColumnTypes.Num())
192 Объявляет — EFlowControl Flow = EFlowControl::Continue;
194 Объявляет — ArgumentList Arguments;
195 Вызывает ArgumentInfo::SetResult(Arguments, QueryResult)
196 Вызывает ArgumentInfo::SetContext(Arguments, Contract)
197 Вызывает ArgumentInfo::SetFlowControl(Arguments, Flow)
199 Объявляет — FRowHandleArrayView Rows = Response.GetBatchRows();
200 Если (!Rows.IsEmpty())
202   Объявляет — bool bSpecializationResult;
203   Если (bIsConst)
205     Вызывает Response.GetConstColumns(ConstColumns, ConstColumnTypes)
206     Записывает в bSpecializationResult значение Specialization(Response, ConstColumns)
208   Иначе
210     Вызывает Response.GetConstColumns(ConstColumns, ConstColumnTypes)
211     Вызывает Response.GetMutableColumns(MutableColumns, MutableColumnTypes)
212     Записывает в bSpecializationResult значение Specialization(Response, ConstColumns, MutableColumns)
215   Если (bSpecializationResult)
217     Вызывает ArgumentInfo::SetConstColumns(Arguments, ConstColumns)
218     Если (!bIsConst)
220       Вызывает ArgumentInfo::SetMutableColumns(Arguments, MutableColumns)
223     Если (FunctionInfo::bIsSingleRowProcessor)
225       Объявляет — const RowHandle* It = Rows.GetData();
226       Объявляет — const RowHandle* End = Rows.GetData() + Rows.Num();
227       Цикл — for (; It != End && Flow == EFlowControl::Continue; ++It)
229         Вызывает Response.SetCurrentRow(*It)
230         Если (ArgumentInfo::ResultIndex >= 0 || std::is_same_v<ReturnType, void>)
232           Вызывает Arguments.ApplyBefore(Callback)
234         Иначе
236           Вызывает QueryResult.Add(*It, Arguments.ApplyBefore(Callback))
238         Вызывает ArgumentInfo::IncrementColumns(Arguments)
241     Иначе
243       Вызывает Arguments.ApplyBefore(Callback)
245     Возвращает Flow
248   Возвращает IncompleteRowFlowControl
250 Возвращает EFlowControl::Break
```

<a id="sym-1582711"></a>

## UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 262 · function

```
EFlowControl UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal(TResult<ReturnType> & Result,ContractType Contract,FunctionResponseType Response) const
```

AST · строки 262–322

```
264 Если (EnumHasAnyFlags(Config, EFunctionCallConfig::VerifyCapabilityCompatibility))
266   Если (!Contract.CheckCompatibility(CapabilityMask))
268     Если (EnumHasAnyFlags(Config, EFunctionCallConfig::ReportCapabilityCompatibility))
270       Вызывает Contract.ReportCompatibility(CapabilityMask)
272     Возвращает EFlowControl::Break
276 Объявляет — constexpr EFlowControl IncompleteRowFlowControl = EnumHasAnyFlags(Config, EFunctionCallConfig::ContinueOnIncompleteRow) ? EFlowControl::Continue : EFlowControl::Break;
278 Если (bIsConst)
280   Объявляет — auto Specialization = [](FunctionResponseType Response, TArrayView<const void*> ConstColumns) { if constexpr (EnumHasAnyFlags(Config, EFunctionCallConfig::VerifyColumns)) { bool bMissingColumn = false; for (const void* Column : ConstColumns) { bMissingColumn = bMissingColumn || Column == nullptr; } return !bMissingColumn; } else { return true; } };
296   Возвращает Function(Result, Contract, Response, Specialization, IncompleteRowFlowControl)
298 Иначе
300   Объявляет — auto Specialization = [](FunctionResponseType Response, TArrayView<const void*> ConstColumns, TArrayView<void*> MutableColumns) { if constexpr (EnumHasAnyFlags(Config, EFunctionCallConfig::VerifyColumns)) { bool bMissingColumn = false; for (const void* Column : ConstColumns) { bMissingColumn = bMissingColumn || Column == nullptr; } for (void* Column : MutableColumns) { bMissingColumn = bMissingColumn || Column == nullptr; } return !bMissingColumn; } else { return true; } };
320   Возвращает Function(Result, Contract, Response, Specialization, IncompleteRowFlowControl)
```

<a id="sym-1582712"></a>

## UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal::__anonb81dcf6c0102

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 281 · function

```
UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal::__anonb81dcf6c0102(FunctionResponseType Response, TArrayView<const void*> ConstColumns)
```

Лямбда AST · строки 281–295

```
280 Захват лямбды — []
282 Если (EnumHasAnyFlags(Config, EFunctionCallConfig::VerifyColumns))
284   Объявляет — bool bMissingColumn = false;
285   Перебор — for (const void* Column : ConstColumns)
287     Записывает в bMissingColumn значение bMissingColumn || Column == nullptr
289   Возвращает !bMissingColumn
291 Иначе
293   Возвращает true
```

<a id="sym-1582713"></a>

## UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal::__anonb81dcf6c0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 301 · function

```
UE::Editor::DataStorage::Queries::TQueryFunctionBase::CallInternal::__anonb81dcf6c0202(FunctionResponseType Response, TArrayView<const void*> ConstColumns, TArrayView<void*> MutableColumns)
```

Лямбда AST · строки 301–319

```
300 Захват лямбды — []
302 Если (EnumHasAnyFlags(Config, EFunctionCallConfig::VerifyColumns))
304   Объявляет — bool bMissingColumn = false;
305   Перебор — for (const void* Column : ConstColumns)
307     Записывает в bMissingColumn значение bMissingColumn || Column == nullptr
309   Перебор — for (void* Column : MutableColumns)
311     Записывает в bMissingColumn значение bMissingColumn || Column == nullptr
313   Возвращает !bMissingColumn
315 Иначе
317   Возвращает true
```

<a id="sym-1582714"></a>

## UE::Editor::DataStorage::Queries::BuildQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 325 · function

```
TQueryFunction<Return> UE::Editor::DataStorage::Queries::BuildQueryFunction(Function && Callback)
```

AST · строки 325–345

```
327 Операция — using FunctionInfo = Private::TFunctionInfo<Function>;
328 Операция — using ArgumentInfo = typename FunctionInfo::ArgumentInfo;
330 Объявляет — TQueryFunction<Return> Result;
331 Вызывает FunctionInfo::template StaticValidation<Return, false>()
332 Вызывает FunctionInfo::SetupResult(Result)
334 Записывает в Result.Function значение [LocalCallback = Forward<Function>(Callback)]( TResult<Return>& QueryResult, TQueryFunction<Return>::ContractType Contract, TQueryFunction<Return>::FunctionResponseType Response, TQueryFunction<Return>::FunctionSpecializationCallback Specialization, EFlowControl IncompleteRowFlowControl) { return Private::CallBody<false, FunctionInfo, ArgumentInfo, Return>(QueryResult, Contract, Response, Specialization, LocalCallback, IncompleteRowFlowControl); }
344 Возвращает Result
```

<a id="sym-1582715"></a>

## UE::Editor::DataStorage::Queries::BuildQueryFunction::__anonb81dcf6c0302

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 341 · function

```
UE::Editor::DataStorage::Queries::BuildQueryFunction::__anonb81dcf6c0302( TResult<Return>& QueryResult, TQueryFunction<Return>::ContractType Contract, TQueryFunction<Return>::FunctionResponseType Response, TQueryFunction<Return>::FunctionSpecializationCallback Specialization, EFlowControl IncompleteRowFlowControl)
```

Лямбда AST · строки 341–343

```
335 Захват лямбды — [LocalCallback = Forward<Function>(Callback)]
342 Возвращает Private::CallBody<false, FunctionInfo, ArgumentInfo, Return>(QueryResult, Contract, Response, Specialization, LocalCallback, IncompleteRowFlowControl)
```

<a id="sym-1582716"></a>

## UE::Editor::DataStorage::Queries::BuildConstQueryFunction

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 348 · function

```
TConstQueryFunction<Return> UE::Editor::DataStorage::Queries::BuildConstQueryFunction(Function && Callback)
```

AST · строки 348–368

```
350 Операция — using FunctionInfo = Private::TFunctionInfo<Function>;
351 Операция — using ArgumentInfo = typename FunctionInfo::ArgumentInfo;
353 Объявляет — TConstQueryFunction<Return> Result;
354 Вызывает FunctionInfo::template StaticValidation<Return, true>()
355 Вызывает FunctionInfo::SetupResult(Result)
357 Записывает в Result.Function значение [LocalCallback = Forward<Function>(Callback)]( TResult<Return>& QueryResult, TConstQueryFunction<Return>::ContractType Contract, TConstQueryFunction<Return>::FunctionResponseType Response, TConstQueryFunction<Return>::FunctionSpecializationCallback Specialization, EFlowControl IncompleteRowFlowControl) { return Private::CallBody<true, FunctionInfo, ArgumentInfo, Return>(QueryResult, Contract, Response, Specialization, LocalCallback, IncompleteRowFlowControl); }
367 Возвращает Result
```

<a id="sym-1582717"></a>

## UE::Editor::DataStorage::Queries::BuildConstQueryFunction::__anonb81dcf6c0402

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementQueryFunctions.inl, строка 364 · function

```
UE::Editor::DataStorage::Queries::BuildConstQueryFunction::__anonb81dcf6c0402( TResult<Return>& QueryResult, TConstQueryFunction<Return>::ContractType Contract, TConstQueryFunction<Return>::FunctionResponseType Response, TConstQueryFunction<Return>::FunctionSpecializationCallback Specialization, EFlowControl IncompleteRowFlowControl)
```

Лямбда AST · строки 364–366

```
358 Захват лямбды — [LocalCallback = Forward<Function>(Callback)]
365 Возвращает Private::CallBody<true, FunctionInfo, ArgumentInfo, Return>(QueryResult, Contract, Response, Specialization, LocalCallback, IncompleteRowFlowControl)
```

<a id="sym-1582718"></a>

## UTypedElementRegistry::UTypedElementRegistry

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 59 · prototype

```
UTypedElementRegistry::UTypedElementRegistry()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581357)

<a id="sym-1582719"></a>

## UTypedElementRegistry::FinishDestroy

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 62 · prototype

```
void UTypedElementRegistry::FinishDestroy()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581361)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-1582720"></a>

## UTypedElementRegistry::AddReferencedObjects

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 63 · prototype

```
void UTypedElementRegistry::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581362)

<a id="sym-1582721"></a>

## UTypedElementRegistry::Private_InitializeInstance

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 68 · prototype

```
void UTypedElementRegistry::Private_InitializeInstance()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581358)

Комментарий исходника

```
Initialize the singleton instance of the registry used in most cases.
```

<a id="sym-1582722"></a>

## UTypedElementRegistry::Private_ShutdownInstance

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 73 · prototype

```
void UTypedElementRegistry::Private_ShutdownInstance()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581359)

Комментарий исходника

```
Shutdown the singleton instance of the registry used in most cases.
```

<a id="sym-1582723"></a>

## UTypedElementRegistry::GetInstance

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 79 · prototype

```
UTypedElementRegistry * UTypedElementRegistry::GetInstance()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581360)

Комментарий исходника

```
Get the singleton instance of the registry used in most cases.
```

<a id="sym-1582724"></a>

## UTypedElementRegistry::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 85 · prototype

```
UTypedElementRegistry::DECLARE_MULTICAST_DELEGATE_OneParam(FOnElementReplaced,FOnElementReplaced_Payload)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnElementReplaced,FOnElementReplaced_Payload). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1582725"></a>

## UTypedElementRegistry::OnElementReplaced

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 86 · function

```
FOnElementReplaced & UTypedElementRegistry::OnElementReplaced()
```

Границы Ctags · строки 86–89

```
88 Возвращает OnElementReplacedDelegate
```

<a id="sym-1582726"></a>

## UTypedElementRegistry::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 94 · prototype

```
UTypedElementRegistry::DECLARE_MULTICAST_DELEGATE_OneParam(FOnElementUpdated,TArrayView<const FTypedElementHandle>)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnElementUpdated,TArrayView<const FTypedElementHandle>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1582727"></a>

## UTypedElementRegistry::OnElementUpdated

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 95 · function

```
FOnElementUpdated & UTypedElementRegistry::OnElementUpdated()
```

Границы Ctags · строки 95–98

```
97 Возвращает OnElementUpdatedDelegate
```

<a id="sym-1582728"></a>

## UTypedElementRegistry::OnProcessingDeferredElementsToDestroy

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 104 · function

```
FSimpleMulticastDelegate & UTypedElementRegistry::OnProcessingDeferredElementsToDestroy()
```

Границы Ctags · строки 104–107

```
106 Возвращает OnProcessingDeferredElementsToDestroyDelegate
```

<a id="sym-1582729"></a>

## UTypedElementRegistry::GetRegisteredElementTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 113 · function

```
FTypedHandleTypeId UTypedElementRegistry::GetRegisteredElementTypeId(const FName InElementTypeName) const
```

AST · строки 113–117

```
115 Объявляет — const FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromName(InElementTypeName);
116 Возвращает RegisteredElementType ? RegisteredElementType->TypeId : 0
```

<a id="sym-1582730"></a>

## UTypedElementRegistry::GetRegisteredElementTypeName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 123 · function

```
FName UTypedElementRegistry::GetRegisteredElementTypeName(const FTypedHandleTypeId InElementTypeId) const
```

AST · строки 123–127

```
125 Объявляет — const FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InElementTypeId);
126 Возвращает RegisteredElementType ? RegisteredElementType->TypeName : FName()
```

<a id="sym-1582731"></a>

## UTypedElementRegistry::RegisterElementType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 133 · function

```
void UTypedElementRegistry::RegisterElementType(const FName InElementTypeName,bool bSupportScriptHandles)
```

AST · строки 133–143

```
135 Если (bSupportScriptHandles)
137   Вызывает RegisterElementTypeImpl(InElementTypeName, MakeUnique<TRegisteredElementType<void, true>>())
139 Иначе
141   Вызывает RegisterElementTypeImpl(InElementTypeName, MakeUnique<TRegisteredElementType<void, false>>())
```

<a id="sym-1582732"></a>

## UTypedElementRegistry::RegisterElementType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 150 · function

```
void UTypedElementRegistry::RegisterElementType(const FName InElementTypeName)
```

AST · строки 150–153

```
152 Вызывает RegisterElementTypeImpl(InElementTypeName, MakeUnique<TRegisteredElementType<ElementDataType, bSupportScriptHandles>>())
```

<a id="sym-1582733"></a>

## UTypedElementRegistry::RegisterElementInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 159 · function

```
void UTypedElementRegistry::RegisterElementInterface(const FName InElementTypeName,UObject * InElementInterface,const bool InAllowOverride=false)
```

AST · строки 159–163

```
161 Вызывает checkf(InElementInterface->GetClass()->ImplementsInterface(BaseInterfaceType::UClassType::StaticClass()), TEXT("The InElementInterface pass must implement the interface to register."))
162 Вызывает RegisterElementInterfaceImpl(InElementTypeName, InElementInterface, BaseInterfaceType::UClassType::StaticClass(), InAllowOverride)
```

<a id="sym-1582734"></a>

## UTypedElementRegistry::GetElementInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 169 · function

```
BaseInterfaceType * UTypedElementRegistry::GetElementInterface(const FTypedHandleTypeId InElementTypeId) const
```

AST · строки 169–172

```
171 Возвращает Cast<BaseInterfaceType>(GetElementInterfaceImpl(InElementTypeId, BaseInterfaceType::UClassType::StaticClass()))
```

<a id="sym-1582735"></a>

## UTypedElementRegistry::GetElementInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 178 · function

```
BaseInterfaceType * UTypedElementRegistry::GetElementInterface(const FTypedElementHandle & InElementHandle) const
```

AST · строки 178–181

```
180 Возвращает Cast<BaseInterfaceType>(GetElementInterfaceImpl(InElementHandle.GetId().GetTypeId(), BaseInterfaceType::UClassType::StaticClass()))
```

<a id="sym-1582736"></a>

## UTypedElementRegistry::GetElementInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 186 · function

```
UObject * UTypedElementRegistry::GetElementInterface(const FTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> InBaseInterfaceType) const
```

AST · строки 186–189

```
188 Возвращает GetElementInterfaceImpl(InElementHandle.GetId().GetTypeId(), InBaseInterfaceType)
```

<a id="sym-1582737"></a>

## UTypedElementRegistry::GetElementInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 195 · function

```
UObject * UTypedElementRegistry::GetElementInterface(const FScriptTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> InBaseInterfaceType) const
```

AST · строки 195–198

```
197 Возвращает GetElementInterfaceImpl(InElementHandle.GetId().GetTypeId(), InBaseInterfaceType)
```

<a id="sym-1582738"></a>

## UTypedElementRegistry::CreateElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 204 · function

```
FTypedElementOwner UTypedElementRegistry::CreateElement(const FName InElementTypeName,const FTypedHandleElementId InElementId)
```

AST · строки 204–207

```
206 Возвращает CreateElementImpl<void>(InElementTypeName, InElementId)
```

<a id="sym-1582739"></a>

## UTypedElementRegistry::CreateElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 214 · function

```
TTypedElementOwner<ElementDataType> UTypedElementRegistry::CreateElement(const FName InElementTypeName)
```

AST · строки 214–217

```
216 Возвращает CreateElementImpl<ElementDataType>(InElementTypeName, INDEX_NONE)
```

<a id="sym-1582740"></a>

## UTypedElementRegistry::DestroyElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 223 · function

```
void UTypedElementRegistry::DestroyElement(FTypedElementOwner & InOutElementOwner)
```

AST · строки 223–226

```
225 Возвращает DestroyElementImpl<void>(InOutElementOwner)
```

<a id="sym-1582741"></a>

## UTypedElementRegistry::DestroyElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 233 · function

```
void UTypedElementRegistry::DestroyElement(TTypedElementOwner<ElementDataType> & InOutElementOwner)
```

AST · строки 233–236

```
235 Возвращает DestroyElementImpl<ElementDataType>(InOutElementOwner)
```

<a id="sym-1582742"></a>

## UTypedElementRegistry::ProcessDeferredElementsToDestroy

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 243 · prototype

```
void UTypedElementRegistry::ProcessDeferredElementsToDestroy()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581366)

Комментарий исходника

```
Process any elements that were previously marked for deferred destruction.
@note This is automatically called at the end of each frame, but may also be called manually.
@note This is automatically called post-GC, unless auto-GC destruction has been disabled (@see FDisableElementDestructionOnGC).
```

<a id="sym-1582743"></a>

## UTypedElementRegistry::ReleaseElementId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 248 · prototype

```
void UTypedElementRegistry::ReleaseElementId(FTypedElementId & InOutElementId)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581367)

Комментарий исходника

```
Release an element ID that was previously acquired from an existing handle.
```

<a id="sym-1582744"></a>

## UTypedElementRegistry::GetElementHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 253 · prototype

```
FTypedElementHandle UTypedElementRegistry::GetElementHandle(const FTypedElementId & InElementId) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581368)

Комментарий исходника

```
Get an element handle from its minimal ID.
```

<a id="sym-1582745"></a>

## UTypedElementRegistry::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 258 · function

```
FTypedElement UTypedElementRegistry::GetElement(const FTypedElementId & InElementId,const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 258–263

```
260 Объявляет — FTypedElement Element;
261 Вызывает GetElementImpl(InElementId, InBaseInterfaceType, Element)
262 Возвращает Element
```

<a id="sym-1582746"></a>

## UTypedElementRegistry::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 269 · function

```
TTypedElement<BaseInterfaceType> UTypedElementRegistry::GetElement(const FTypedElementId & InElementId) const
```

AST · строки 269–274

```
271 Объявляет — TTypedElement<BaseInterfaceType> Element;
272 Вызывает GetElementImpl(InElementId, BaseInterfaceType::UClassType::StaticClass(), Element)
273 Возвращает Element
```

<a id="sym-1582747"></a>

## UTypedElementRegistry::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 279 · function

```
FTypedElement UTypedElementRegistry::GetElement(const FTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

AST · строки 279–284

```
281 Объявляет — FTypedElement Element;
282 Вызывает GetElementImpl(InElementHandle, InBaseInterfaceType, Element)
283 Возвращает Element
```

<a id="sym-1582748"></a>

## UTypedElementRegistry::GetElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 290 · function

```
TTypedElement<BaseInterfaceType> UTypedElementRegistry::GetElement(const FTypedElementHandle & InElementHandle) const
```

AST · строки 290–295

```
292 Объявляет — TTypedElement<BaseInterfaceType> Element;
293 Вызывает GetElementImpl(InElementHandle, BaseInterfaceType::UClassType::StaticClass(), Element)
294 Возвращает Element
```

<a id="sym-1582749"></a>

## UTypedElementRegistry::CreateElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 300 · function

```
FTypedElementListRef UTypedElementRegistry::CreateElementList()
```

Возвращает результат FTypedElementList::Private_CreateElementList с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает FTypedElementList::Private_CreateElementList(this)
```

<a id="sym-1582750"></a>

## UTypedElementRegistry::CreateScriptElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 308 · function

```
FScriptTypedElementListRef UTypedElementRegistry::CreateScriptElementList()
```

Возвращает результат FScriptTypedElementList::Private_CreateElementList с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает FScriptTypedElementList::Private_CreateElementList(this)
```

<a id="sym-1582751"></a>

## UTypedElementRegistry::CreateElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 316 · prototype

```
FTypedElementListRef UTypedElementRegistry::CreateElementList(TArrayView<const FTypedElementId> InElementIds)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581369)

Комментарий исходника

```
Create an empty list of elements associated with this registry, populated from the given minimal IDs that are valid.
```

<a id="sym-1582752"></a>

## UTypedElementRegistry::CreateElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 321 · prototype

```
FTypedElementListRef UTypedElementRegistry::CreateElementList(TArrayView<const FTypedElementHandle> InElementHandles)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581370)

Комментарий исходника

```
Create an empty list of elements associated with this registry, populated from the given handles that are valid.
```

<a id="sym-1582753"></a>

## UTypedElementRegistry::CreateElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 327 · function

```
FTypedElementListRef UTypedElementRegistry::CreateElementList(const TArray<TTypedElementOwner<ElementDataType>> & InElementOwners)
```

AST · строки 327–330

```
329 Возвращает CreateElementList(MakeArrayView(InElementOwners))
```

<a id="sym-1582754"></a>

## UTypedElementRegistry::CreateElementList

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 336 · function

```
FTypedElementListRef UTypedElementRegistry::CreateElementList(TArrayView<const TTypedElementOwner<ElementDataType>> InElementOwners)
```

AST · строки 336–341

```
338 Объявляет — FTypedElementListRef ElementList = CreateElementList();
339 Вызывает ElementList->Append(InElementOwners)
340 Возвращает ElementList
```

<a id="sym-1582755"></a>

## UTypedElementRegistry::RegistredElementTypesAndInterfacesToString

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 347 · prototype

```
FString UTypedElementRegistry::RegistredElementTypesAndInterfacesToString() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581371)

Комментарий исходника

```
Extract a string that contains name of the type elements registered.
For each type it also says what interface are registered and the path of the class that implement them
```

<a id="sym-1582756"></a>

## UTypedElementRegistry::CreateScriptHandle

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 352 · function

```
FScriptTypedElementHandle UTypedElementRegistry::CreateScriptHandle(const FTypedElementId & InElementId)
```

AST · строки 352–369

```
354 Если (InElementId == FTypedElementId::Unset)
356   Возвращает FScriptTypedElementHandle()
359 Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InElementId.GetTypeId());
360 Если (!RegisteredElementType)
362   Вызывает FFrame::KismetExecutionMessage(TEXT("Element type ID has not been registered to this registry!"), ELogVerbosity::Error)
363   Возвращает FScriptTypedElementHandle()
366 Объявляет — FScriptTypedElementHandle ScriptTypedElementHandle;
367 Вызывает ScriptTypedElementHandle.Private_Initialize(RegisteredElementType->GetDataForScriptElement(InElementId.GetElementId()))
368 Возвращает ScriptTypedElementHandle
```

<a id="sym-1582757"></a>

## UTypedElementRegistry::Private_OnElementListCreated

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 371 · function

```
void UTypedElementRegistry::Private_OnElementListCreated(FTypedElementList * InElementList)
```

AST · строки 371–375

```
373 Объявляет — FScopeLock ActiveElementListsLock(&ActiveElementListsCS);
374 Вызывает ActiveElementLists.Add(InElementList)
```

<a id="sym-1582758"></a>

## UTypedElementRegistry::Private_OnElementListDestroyed

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 377 · function

```
void UTypedElementRegistry::Private_OnElementListDestroyed(FTypedElementList * InElementList)
```

AST · строки 377–381

```
379 Объявляет — FScopeLock ActiveElementListsLock(&ActiveElementListsCS);
380 Вызывает ActiveElementLists.Remove(InElementList)
```

<a id="sym-1582759"></a>

## UTypedElementRegistry::Private_OnElementListCreated

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 384 · function

```
void UTypedElementRegistry::Private_OnElementListCreated(FScriptTypedElementList * InElementList)
```

Передаёт управление ActiveScriptElementLists.Add с аргументами InElementList. Сам вызов записан как отдельная инструкция.

AST · строки 384–388

```
387 Вызывает ActiveScriptElementLists.Add(InElementList)
```

<a id="sym-1582760"></a>

## UTypedElementRegistry::Private_OnElementListDestroyed

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 390 · function

```
void UTypedElementRegistry::Private_OnElementListDestroyed(FScriptTypedElementList * InElementList)
```

Передаёт управление ActiveScriptElementLists.Remove с аргументами InElementList. Сам вызов записан как отдельная инструкция.

AST · строки 390–394

```
393 Вызывает ActiveScriptElementLists.Remove(InElementList)
```

<a id="sym-1582761"></a>

## UTypedElementRegistry::Private_GetElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 397 · function

```
void UTypedElementRegistry::Private_GetElementImpl(const FTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType,FTypedElement & OutElement) const
```

Передаёт управление GetElementImpl с аргументами InElementHandle, InBaseInterfaceType, OutElement. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает GetElementImpl(InElementHandle, InBaseInterfaceType, OutElement)
```

<a id="sym-1582762"></a>

## UTypedElementRegistry::FDisableElementDestructionOnGC::FDisableElementDestructionOnGC

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 406 · function

```
UTypedElementRegistry::FDisableElementDestructionOnGC::FDisableElementDestructionOnGC(UTypedElementRegistry * InRegistry)
```

AST · строки 406–411

```
407 Инициализирует — : Registry(InRegistry)
409 Вызывает checkf(Registry, TEXT("FDisableElementDestructionOnGC must be used with a valid registry!"))
410 Вызывает Registry->IncrementDisableElementDestructionOnGCCount()
```

<a id="sym-1582763"></a>

## UTypedElementRegistry::FDisableElementDestructionOnGC::~FDisableElementDestructionOnGC

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 413 · function

```
UTypedElementRegistry::FDisableElementDestructionOnGC::~FDisableElementDestructionOnGC()
```

Передаёт управление Registry->DecrementDisableElementDestructionOnGCCount без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 413–416

```
415 Вызывает Registry->DecrementDisableElementDestructionOnGCCount()
```

<a id="sym-1582764"></a>

## UTypedElementRegistry::FDisableElementDestructionOnGC::FDisableElementDestructionOnGC

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 418 · prototype

```
UTypedElementRegistry::FDisableElementDestructionOnGC::FDisableElementDestructionOnGC(const FDisableElementDestructionOnGC &)
```

Явное объявление · строки 418–418

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582765"></a>

## UTypedElementRegistry::FDisableElementDestructionOnGC::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 419 · prototype

```
FDisableElementDestructionOnGC & UTypedElementRegistry::FDisableElementDestructionOnGC::operator =(const FDisableElementDestructionOnGC &)
```

Явное объявление · строки 419–419

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582766"></a>

## UTypedElementRegistry::FDisableElementDestructionOnGC::FDisableElementDestructionOnGC

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 421 · prototype

```
UTypedElementRegistry::FDisableElementDestructionOnGC::FDisableElementDestructionOnGC(FDisableElementDestructionOnGC &&)
```

Явное объявление · строки 421–421

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1582767"></a>

## UTypedElementRegistry::FDisableElementDestructionOnGC::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 422 · prototype

```
FDisableElementDestructionOnGC & UTypedElementRegistry::FDisableElementDestructionOnGC::operator =(FDisableElementDestructionOnGC &&)
```

Явное объявление · строки 422–422

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1582768"></a>

## UTypedElementRegistry::FRegisteredElementType::~FRegisteredElementType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 431 · prototype

```
UTypedElementRegistry::FRegisteredElementType::~FRegisteredElementType()
```

Явное объявление · строки 431–431

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582769"></a>

## UTypedElementRegistry::FRegisteredElementType::AddDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 433 · prototype

```
FTypedElementInternalData & UTypedElementRegistry::FRegisteredElementType::AddDataForElement(FTypedHandleElementId & InOutElementId)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582770"></a>

## UTypedElementRegistry::FRegisteredElementType::RemoveDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 434 · prototype

```
void UTypedElementRegistry::FRegisteredElementType::RemoveDataForElement(const FTypedHandleElementId InElementId,const FTypedElementInternalData * InExpectedDataPtr,const bool bDefer)
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582771"></a>

## UTypedElementRegistry::FRegisteredElementType::GetDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 435 · prototype

```
const FTypedElementInternalData & UTypedElementRegistry::FRegisteredElementType::GetDataForElement(const FTypedHandleElementId InElementId) const
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582772"></a>

## UTypedElementRegistry::FRegisteredElementType::GetDataForScriptElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 436 · prototype

```
FScriptTypedElementInternalDataPtr UTypedElementRegistry::FRegisteredElementType::GetDataForScriptElement(const FTypedHandleElementId InElementId)
```

Явное объявление · строки 436–436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582773"></a>

## UTypedElementRegistry::FRegisteredElementType::ProcessDeferredElementsToRemove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 437 · prototype

```
void UTypedElementRegistry::FRegisteredElementType::ProcessDeferredElementsToRemove()
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582774"></a>

## UTypedElementRegistry::FRegisteredElementType::SetDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 438 · prototype

```
void UTypedElementRegistry::FRegisteredElementType::SetDataTypeId(const FTypedHandleTypeId InTypeId)
```

Явное объявление · строки 438–438

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582775"></a>

## UTypedElementRegistry::FRegisteredElementType::GetDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 439 · prototype

```
FTypedHandleTypeId UTypedElementRegistry::FRegisteredElementType::GetDataTypeId() const
```

Явное объявление · строки 439–439

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582776"></a>

## UTypedElementRegistry::FRegisteredElementType::GetDataTypeName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 440 · prototype

```
FName UTypedElementRegistry::FRegisteredElementType::GetDataTypeName() const
```

Явное объявление · строки 440–440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582777"></a>

## UTypedElementRegistry::TRegisteredElementType::~TRegisteredElementType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 451 · prototype

```
UTypedElementRegistry::TRegisteredElementType::~TRegisteredElementType()
```

Явное объявление · строки 451–451

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582778"></a>

## UTypedElementRegistry::TRegisteredElementType::AddDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 453 · function

```
FTypedElementInternalData & UTypedElementRegistry::TRegisteredElementType::AddDataForElement(FTypedHandleElementId & InOutElementId)
```

Возвращает результат HandleDataStore.AddDataForElement с аргументами TypeId, InOutElementId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 453–456

```
455 Возвращает HandleDataStore.AddDataForElement(TypeId, InOutElementId)
```

<a id="sym-1582779"></a>

## UTypedElementRegistry::TRegisteredElementType::RemoveDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 458 · function

```
void UTypedElementRegistry::TRegisteredElementType::RemoveDataForElement(const FTypedHandleElementId InElementId,const FTypedElementInternalData * InExpectedDataPtr,const bool bDefer)
```

AST · строки 458–477

```
460 Если (bSupportScriptHandles)
462   Вызывает checkSlow(IsInGameThread())
463   Вызывает HandleDataStore.DisableScriptHandlesForElement(InElementId)
466 Если (bDefer)
468   Вызывает InExpectedDataPtr->StoreDestructionRequestCallstack()
470   Объявляет — FScopeLock DeferredElementsToRemoveLock(&DeferredElementsToRemoveCS);
471   Вызывает DeferredElementsToRemove.Add(MakeTuple(InElementId, InExpectedDataPtr))
473 Иначе
475   Вызывает HandleDataStore.RemoveDataForElement(InElementId, InExpectedDataPtr)
```

<a id="sym-1582780"></a>

## UTypedElementRegistry::TRegisteredElementType::GetDataForScriptElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 479 · function

```
FScriptTypedElementInternalDataPtr UTypedElementRegistry::TRegisteredElementType::GetDataForScriptElement(const FTypedHandleElementId InElementId)
```

AST · строки 479–489

```
481 Если (bSupportScriptHandles)
483   Возвращает HandleDataStore.GetInternalDataForScriptHandle(InElementId)
485 Иначе
487   Возвращает {}
```

<a id="sym-1582781"></a>

## UTypedElementRegistry::TRegisteredElementType::GetDataForElement

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 491 · function

```
const FTypedElementInternalData & UTypedElementRegistry::TRegisteredElementType::GetDataForElement(const FTypedHandleElementId InElementId) const
```

Возвращает результат HandleDataStore.GetDataForElement с аргументами InElementId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 491–494

```
493 Возвращает HandleDataStore.GetDataForElement(InElementId)
```

<a id="sym-1582782"></a>

## UTypedElementRegistry::TRegisteredElementType::ProcessDeferredElementsToRemove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 496 · function

```
void UTypedElementRegistry::TRegisteredElementType::ProcessDeferredElementsToRemove()
```

AST · строки 496–504

```
498 Объявляет — FScopeLock DeferredElementsToRemoveLock(&DeferredElementsToRemoveCS);
499 Перебор — for (const FDeferredElementToRemove& DeferredElementToRemove : DeferredElementsToRemove)
501   Вызывает HandleDataStore.RemoveDataForElement(DeferredElementToRemove.Get<0>(), DeferredElementToRemove.Get<1>())
503 Вызывает DeferredElementsToRemove.Reset()
```

<a id="sym-1582783"></a>

## UTypedElementRegistry::TRegisteredElementType::SetDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 506 · function

```
void UTypedElementRegistry::TRegisteredElementType::SetDataTypeId(const FTypedHandleTypeId InTypeId)
```

AST · строки 506–509

```
508 Вызывает TTypedElementInternalDataStore<ElementDataType>::SetStaticDataTypeId(InTypeId)
```

<a id="sym-1582784"></a>

## UTypedElementRegistry::TRegisteredElementType::GetDataTypeId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 511 · function

```
FTypedHandleTypeId UTypedElementRegistry::TRegisteredElementType::GetDataTypeId() const
```

AST · строки 511–514

```
513 Возвращает TTypedElementInternalDataStore<ElementDataType>::StaticDataTypeId()
```

<a id="sym-1582785"></a>

## UTypedElementRegistry::TRegisteredElementType::GetDataTypeName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 516 · function

```
FName UTypedElementRegistry::TRegisteredElementType::GetDataTypeName() const
```

AST · строки 516–519

```
518 Возвращает TTypedElementInternalDataStore<ElementDataType>::StaticDataTypeName()
```

<a id="sym-1582786"></a>

## UTypedElementRegistry::RegisterElementTypeImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 528 · prototype

```
void UTypedElementRegistry::RegisterElementTypeImpl(const FName InElementTypeName,TUniquePtr<FRegisteredElementType> && InRegisteredElementType)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581363)

<a id="sym-1582787"></a>

## UTypedElementRegistry::RegisterElementInterfaceImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 529 · prototype

```
void UTypedElementRegistry::RegisterElementInterfaceImpl(const FName InElementTypeName,UObject * InElementInterface,const TSubclassOf<UInterface> & InBaseInterfaceType,const bool InAllowOverride)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581364)

<a id="sym-1582788"></a>

## UTypedElementRegistry::GetElementInterfaceImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 530 · prototype

```
UObject * UTypedElementRegistry::GetElementInterfaceImpl(const FTypedHandleTypeId InElementTypeId,const TSubclassOf<UInterface> & InBaseInterfaceType) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581365)

<a id="sym-1582789"></a>

## UTypedElementRegistry::CreateElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 533 · function

```
TTypedElementOwner<ElementDataType> UTypedElementRegistry::CreateElementImpl(const FName InElementTypeName,const FTypedHandleElementId InElementId)
```

AST · строки 533–547

```
535 Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromName(InElementTypeName);
536 Вызывает checkf(RegisteredElementType, TEXT("Element type '%s' has not been registered!"), *InElementTypeName.ToString())
538 Вызывает checkf(RegisteredElementType->GetDataTypeId() == TTypedElementInternalDataStore<ElementDataType>::StaticDataTypeId(), TEXT("Element type '%s' uses '%s' as its handle data type, but '%s' was requested!"), *InElementTypeName.ToString(), *RegisteredElementType->GetDataTypeName().ToString(), *TTypedElementInternalDataStore<ElementDataType>::StaticDataTypeName().ToString())
540 Объявляет — FTypedHandleElementId NewElementId = InElementId;
541 Объявляет — FTypedElementInternalData& NewElementData = RegisteredElementType->AddDataForElement(NewElementId);
543 Объявляет — TTypedElementOwner<ElementDataType> ElementOwner;
544 Вызывает ElementOwner.Private_InitializeAddRef(static_cast<TTypedElementInternalData<ElementDataType>&>(NewElementData))
546 Возвращает ElementOwner
```

<a id="sym-1582790"></a>

## UTypedElementRegistry::DestroyElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 550 · function

```
void UTypedElementRegistry::DestroyElementImpl(TTypedElementOwner<ElementDataType> & InOutElementOwner)
```

AST · строки 550–557

```
552 Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InOutElementOwner.GetId().GetTypeId());
553 Вызывает checkf(RegisteredElementType, TEXT("Element type ID '%d' has not been registered!"), InOutElementOwner.GetId().GetTypeId())
555 Вызывает RegisteredElementType->RemoveDataForElement(InOutElementOwner.GetId().GetElementId(), InOutElementOwner.Private_GetInternalData(), /*bDefer*/true)
556 Вызывает InOutElementOwner.Private_DestroyNoRef()
```

<a id="sym-1582791"></a>

## UTypedElementRegistry::GetElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 560 · function

```
void UTypedElementRegistry::GetElementImpl(const FTypedElementId & InElementId,const TSubclassOf<UInterface> & InBaseInterfaceType,TTypedElement<BaseInterfaceType> & OutElement) const
```

AST · строки 560–582

```
562 Вызывает OutElement.Private_DestroyReleaseRef()
564 Если (InElementId)
566   Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InElementId.GetTypeId());
567   Вызывает checkf(RegisteredElementType, TEXT("Element type ID '%d' has not been registered!"), InElementId.GetTypeId())
569   Если (UObject* InterfaceObject = RegisteredElementType->Interfaces.FindRef(InBaseInterfaceType->GetFName()))
571     Объявляет — const FTypedElementInternalData& TypedElementInternalData = RegisteredElementType->GetDataForElement(InElementId.GetElementId());
572     Если (std::is_void<BaseInterfaceType>::value)
574       Вызывает OutElement.Private_InitializeAddRef(TypedElementInternalData, InterfaceObject->GetInterfaceAddress(InBaseInterfaceType))
576     Иначе
578       Вызывает OutElement.Private_InitializeAddRef(TypedElementInternalData, Cast<BaseInterfaceType>(InterfaceObject))
```

<a id="sym-1582792"></a>

## UTypedElementRegistry::GetElementImpl

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 585 · function

```
void UTypedElementRegistry::GetElementImpl(const FTypedElementHandle & InElementHandle,const TSubclassOf<UInterface> & InBaseInterfaceType,TTypedElement<BaseInterfaceType> & OutElement) const
```

AST · строки 585–613

```
587 Вызывает OutElement.Private_DestroyReleaseRef()
589 Если (InElementHandle)
591   Объявляет — FRegisteredElementType* RegisteredElementType = GetRegisteredElementTypeFromId(InElementHandle.GetId().GetTypeId());
593   Вызывает ensureMsgf(RegisteredElementType, TEXT("Element type ID '%d' has not been registered!"), InElementHandle.GetId().GetTypeId())
594   Если (!RegisteredElementType)
597     Завершает вызов без значения
600   Если (UObject* InterfaceObject = RegisteredElementType->Interfaces.FindRef(InBaseInterfaceType->GetFName()))
602     Объявляет — const FTypedElementInternalData& TypedElementInternalData = *InElementHandle.Private_GetInternalData();
603     Если (std::is_void<BaseInterfaceType>::value)
605       Вызывает OutElement.Private_InitializeAddRef(TypedElementInternalData, InterfaceObject->GetInterfaceAddress(InBaseInterfaceType))
607     Иначе
609       Вызывает OutElement.Private_InitializeAddRef(TypedElementInternalData, Cast<BaseInterfaceType>(InterfaceObject))
```

<a id="sym-1582793"></a>

## UTypedElementRegistry::AddRegisteredElementType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 615 · function

```
void UTypedElementRegistry::AddRegisteredElementType(TUniquePtr<FRegisteredElementType> && InRegisteredElementType)
```

AST · строки 615–628

```
617 Вызывает checkf(InRegisteredElementType->TypeId > 0, TEXT("Element type ID was unassigned!"))
618 Вызывает checkf(!GetRegisteredElementTypeFromId(InRegisteredElementType->TypeId), TEXT("Element type '%d' has already been registered!"), InRegisteredElementType->TypeId)
619 Вызывает checkf(!GetRegisteredElementTypeFromName(InRegisteredElementType->TypeName), TEXT("Element type '%s' has already been registered!"), *InRegisteredElementType->TypeName.ToString())
622 Объявляет — UE::TWriteScopeLock RegisteredElementTypesLock(RegisteredElementTypesRW);
624 Вызывает LLM_SCOPE(ELLMTag::EngineMisc)
625 Вызывает RegisteredElementTypesNameToId.Add(InRegisteredElementType->TypeName, InRegisteredElementType->TypeId)
626 Записывает в RegisteredElementTypes[InRegisteredElementType->TypeId - 1] значение MoveTemp(InRegisteredElementType)
```

<a id="sym-1582794"></a>

## UTypedElementRegistry::GetRegisteredElementTypeFromId

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 630 · function

```
FRegisteredElementType * UTypedElementRegistry::GetRegisteredElementTypeFromId(const FTypedHandleTypeId InTypeId) const
```

AST · строки 630–637

```
632 Объявляет — UE::TReadScopeLock RegisteredElementTypesLock(RegisteredElementTypesRW);
634 Возвращает InTypeId > 0 ? RegisteredElementTypes[InTypeId - 1].Get() : nullptr
```

<a id="sym-1582795"></a>

## UTypedElementRegistry::GetRegisteredElementTypeFromName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 639 · function

```
FRegisteredElementType * UTypedElementRegistry::GetRegisteredElementTypeFromName(const FName & InTypeName) const
```

AST · строки 639–649

```
641 Объявляет — UE::TReadScopeLock RegisteredElementTypesLock(RegisteredElementTypesRW);
643 Если (const FTypedHandleTypeId* TypeId = RegisteredElementTypesNameToId.Find(InTypeName))
645   Возвращает RegisteredElementTypes[(*TypeId) - 1].Get()
648 Возвращает nullptr
```

<a id="sym-1582796"></a>

## UTypedElementRegistry::NotifyElementListPendingChanges

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 651 · prototype

```
void UTypedElementRegistry::NotifyElementListPendingChanges()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581372)

<a id="sym-1582797"></a>

## UTypedElementRegistry::OnBeginFrame

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 653 · prototype

```
void UTypedElementRegistry::OnBeginFrame()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581373)

<a id="sym-1582798"></a>

## UTypedElementRegistry::OnEndFrame

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 654 · prototype

```
void UTypedElementRegistry::OnEndFrame()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581374)

<a id="sym-1582799"></a>

## UTypedElementRegistry::OnPostGarbageCollect

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 655 · prototype

```
void UTypedElementRegistry::OnPostGarbageCollect()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581375)

<a id="sym-1582800"></a>

## UTypedElementRegistry::IncrementDisableElementDestructionOnGCCount

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 657 · function

```
void UTypedElementRegistry::IncrementDisableElementDestructionOnGCCount()
```

AST · строки 657–661

```
659 Вызывает checkf(DisableElementDestructionOnGCCount != MAX_uint8, TEXT("DisableElementDestructionOnGCCount overflow!"))
660 Операция — ++DisableElementDestructionOnGCCount
```

<a id="sym-1582801"></a>

## UTypedElementRegistry::DecrementDisableElementDestructionOnGCCount

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRegistry.h, строка 663 · function

```
void UTypedElementRegistry::DecrementDisableElementDestructionOnGCCount()
```

AST · строки 663–667

```
665 Вызывает checkf(DisableElementDestructionOnGCCount != 0, TEXT("DisableElementDestructionOnGCCount underflow!"))
666 Операция — --DisableElementDestructionOnGCCount
```

<a id="sym-1582802"></a>

## UE::Editor::DataStorage::FRowHandleArray::FRowHandleArray

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 20 · prototype

```
UE::Editor::DataStorage::FRowHandleArray::FRowHandleArray()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582803"></a>

## UE::Editor::DataStorage::FRowHandleArray::FRowHandleArray

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 21 · prototype

```
UE::Editor::DataStorage::FRowHandleArray::FRowHandleArray(FRowHandleArrayView InRows)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581376)

<a id="sym-1582804"></a>

## UE::Editor::DataStorage::FRowHandleArray::Num

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 24 · prototype

```
int32 UE::Editor::DataStorage::FRowHandleArray::Num() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581377)

Комментарий исходника

```
Returns the number of rows stored.
```

<a id="sym-1582805"></a>

## UE::Editor::DataStorage::FRowHandleArray::Reserve

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 30 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Reserve(int32 Count)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581378)

Комментарий исходника

```
Reserve space for additional row handles. This allocates memory but doesn't add new row handles. If the requested count is less
than the current count then nothing happens.
```

<a id="sym-1582806"></a>

## UE::Editor::DataStorage::FRowHandleArray::Shrink

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 33 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Shrink()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581379)

Комментарий исходника

```
Reduces the amount of memory used by the array to exactly fit the current number or elements.
```

<a id="sym-1582807"></a>

## UE::Editor::DataStorage::FRowHandleArray::Add

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 41 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Add(RowHandle Row,EFlags Guarantee=EFlags::None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581380)

Комментарий исходника

```
Appends the provided row handle at the end of the array. This may result in the array becoming unsorted and/or no longer unique.
If Guarantee is set to IsUnique the user takes responsibility to guaranteed that the new row is not already present. If array
is sorted, the IsUnique hint is ignored and the array will determine if the values are unique. The IsSorted guarantee is always
ignored. If the arrays was already not unique setting the Guarantee flags has no effect.
```

<a id="sym-1582808"></a>

## UE::Editor::DataStorage::FRowHandleArray::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 49 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Append(TConstArrayView<RowHandle> AdditionalRows,EFlags Guarantee=EFlags::None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581381)

Комментарий исходника

```
Append the provided list of rows to the end of the array. If Guarantee is set to IsSorted and/or IsUnique the user guarantees
that the provided row handle array view is sorted by row handle and/or only contains unique values. In this case this function
will try to append the additional rows and maintain the sorted status and if applicable the uniqueness state, otherwise the array 
will be marked as unsorted and no longer unique.
```

<a id="sym-1582809"></a>

## UE::Editor::DataStorage::FRowHandleArray::Append

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 56 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Append(FRowHandleArrayView AdditionalRows)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581382)

Комментарий исходника

```
Append the provided list of rows to the end of the array. If the current array and the additional rows are both sorted then
this function will try to append the additional rows and maintain the sorted status and if applicable the uniqueness state,
otherwise the array will be marked as unsorted and no longer unique.
```

<a id="sym-1582810"></a>

## UE::Editor::DataStorage::FRowHandleArray::Remove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 63 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Remove(RowHandle Row)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581383)

Комментарий исходника

```
Removes the provided row. If the array is sorted, a binary search will be used to find the row, but requires moving all
subsequent rows down. If the array is not sorted a linear search is required but the last row will be moved into the removed
location for quicker removal.
```

<a id="sym-1582811"></a>

## UE::Editor::DataStorage::FRowHandleArray::Remove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 69 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Remove(TConstArrayView<RowHandle> RowsToRemove)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581384)

Комментарий исходника

```
Removes the provided list of rows. If the array is sorted, a binary search will be used to find the row, but requires moving all
subsequent rows down. If the array is not sorted a linear search is required but the last row will be moved into the removed
location for quicker removals.
```

<a id="sym-1582812"></a>

## UE::Editor::DataStorage::FRowHandleArray::Remove

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 76 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Remove(FRowHandleArrayView RowsToRemove)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581385)

Комментарий исходника

```
Removes the provided list of rows. If the array is sorted, a binary search will be used to find the row, but requires moving all
subsequent rows down. If the array is not sorted a linear search is required but the last row will be moved into the removed
location for quicker removals. If both the array and list of rows to remove are sorted than an optimized version can run that
quickly finds the first row to remove and then removes the other rows as it's moving the remainder down.
```

<a id="sym-1582813"></a>

## UE::Editor::DataStorage::FRowHandleArray::Contains

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 82 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArray::Contains(RowHandle Row) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581386)

Комментарий исходника

```
Checks if the provided row is stored in this array. If the array is sorted a faster binary search is used, otherwise a linear
search is required.
```

<a id="sym-1582814"></a>

## UE::Editor::DataStorage::FRowHandleArray::Reset

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 88 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Reset(int32 NewSize=0)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581387)

Комментарий исходника

```
Removes all row handles, but keeps the allocated memory around. If the provided size is larger than the number of rows
that fit in the container then extra memory will be allocated so there's enough space for the new number of rows.
```

<a id="sym-1582815"></a>

## UE::Editor::DataStorage::FRowHandleArray::Empty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 94 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Empty(int32 Slack=0)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581388)

Комментарий исходника

```
Removes all row handles and releases all allocated memory. If the provided slack size is not zero then memory is
reserved for at least the provided number of rows.
```

<a id="sym-1582816"></a>

## UE::Editor::DataStorage::FRowHandleArray::Sort

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 97 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Sort()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581389)

Комментарий исходника

```
Sorts the row handles in numerical order from lowest to highest.
```

<a id="sym-1582817"></a>

## UE::Editor::DataStorage::FRowHandleArray::Sort

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 102 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::Sort(TArrayView<RowHandle> ScratchBuffer)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581390)

Комментарий исходника

```
Sorts the row handles in numerical order from lowest to highest. This version is faster as it doesn't need to allocate
a temporary intermediate array. ScratchBuffer has to be at least as large as the number of rows in the array.
```

<a id="sym-1582818"></a>

## UE::Editor::DataStorage::FRowHandleArray::MakeUnique

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 105 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::MakeUnique()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581391)

Комментарий исходника

```
Goes through the array and removes any duplicate entries. If the array isn't sorted it will be sorted first.
```

<a id="sym-1582819"></a>

## UE::Editor::DataStorage::FRowHandleArray::ReduceToDuplicates

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 110 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::ReduceToDuplicates()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581392)

Комментарий исходника

```
Goes through the array and only keeps a single instance of any value that appears twice or more. If the array 
isn't sorted it will be sorted first. After this function completes the array only contains unique values.
```

<a id="sym-1582820"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMerge

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 113 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMerge(FRowHandleArrayView AddedRows)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581393)

Комментарий исходника

```
Merges the provided array into the array while remaining sorted. The provided array is expected to be sorted.
```

<a id="sym-1582821"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMerge

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 115 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMerge(const FRowHandleArray & AddedRows)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581394)

Комментарий исходника

```
Merges the provided array into the array while remaining sorted. The provided array is expected to be sorted.
```

<a id="sym-1582822"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMerge

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 117 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMerge(FRowHandleArray && AddedRows)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581395)

Комментарий исходника

```
Merges the provided array into the array while remaining sorted.
```

<a id="sym-1582823"></a>

## UE::Editor::DataStorage::FRowHandleArray::InvertOrder

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 124 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::InvertOrder()
```

[Разбор связанной реализации](symbols-1582.md#sym-1581396)

Комментарий исходника

```
Reverses the order in which the rows are stored, making the first element the last and vice versa. If the array
was marked as sorted it will no longer be considered sorted. Another call to InvertOrder will not restore the
sorted state.
```

<a id="sym-1582824"></a>

## UE::Editor::DataStorage::FRowHandleArray::GetRows

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 127 · prototype

```
FRowHandleArrayView UE::Editor::DataStorage::FRowHandleArray::GetRows() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581397)

Комментарий исходника

```
Constructs a view of the array to provide access to its rows.
```

<a id="sym-1582825"></a>

## UE::Editor::DataStorage::FRowHandleArray::GetMutableRows

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 134 · prototype

```
TArrayView<RowHandle> UE::Editor::DataStorage::FRowHandleArray::GetMutableRows(EFlags Guarantee=EFlags::None)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581398)

Комментарий исходника

```
Returns a mutable view of the array of rows. This will invalidate sorted and uniqueness status of the array.
If Guarantee is set to IsSorted and/or IsUnique the user takes responsibility to guaranteed that the rows remain sorted in
numeric order and/or all values remain unique after the new rows are modified. If the arrays was already not sorted and/or not unique
setting the Guarantee flags has no effect.
```

<a id="sym-1582826"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsSorted

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 136 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArray::IsSorted() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581399)

Комментарий исходника

```
Whether or not the contained rows are numerically ordered from smallest to largest.
```

<a id="sym-1582827"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsUnique

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 138 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArray::IsUnique() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581400)

Комментарий исходника

```
Whether or all rows in the view only appear once.
```

<a id="sym-1582828"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsEmpty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 140 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArray::IsEmpty() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581401)

Комментарий исходника

```
Whether or not there are any values in the view.
```

<a id="sym-1582829"></a>

## UE::Editor::DataStorage::FRowHandleArray::IsSame

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 142 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArray::IsSame(const FRowHandleArray & Other) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581402)

Комментарий исходника

```
Whether or not the two arrays contain the same values.
```

<a id="sym-1582830"></a>

## UE::Editor::DataStorage::FRowHandleArray::SortedMergeInternal

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 145 · prototype

```
void UE::Editor::DataStorage::FRowHandleArray::SortedMergeInternal(FRowHandleArrayView AddedRows)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581403)

<a id="sym-1582831"></a>

## UE::Editor::DataStorage::FRowHandleArray::Find

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArray.h, строка 146 · prototype

```
int32 UE::Editor::DataStorage::FRowHandleArray::Find(RowHandle Row) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581404)

<a id="sym-1582832"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 29 · prototype

```
UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582833"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 30 · prototype

```
UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView(const RowHandle * Rows UE_LIFETIMEBOUND,int32 RowCount,EFlags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582834"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 31 · prototype

```
UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView(TConstArrayView<RowHandle> Rows,EFlags Flags)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581406)

<a id="sym-1582835"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 32 · prototype

```
UE::Editor::DataStorage::FRowHandleArrayView::FRowHandleArrayView(std::initializer_list<RowHandle> Rows UE_LIFETIMEBOUND,EFlags Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582836"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::begin

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 38 · prototype

```
const RowHandle * UE::Editor::DataStorage::FRowHandleArrayView::begin() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581408)

Комментарий исходника

```
Returns a pointer to the first row in the view.
This function is primarily used for compatibility to C++ features and libraries.
```

<a id="sym-1582837"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::end

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 43 · prototype

```
const RowHandle * UE::Editor::DataStorage::FRowHandleArrayView::end() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581409)

Комментарий исходника

```
Returns a pointer the address after the last row in the view. 
This function is primarily used for compatibility to C++ features and libraries.
```

<a id="sym-1582838"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::operator []

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 46 · prototype

```
RowHandle UE::Editor::DataStorage::FRowHandleArrayView::operator [](uint32 Index) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581410)

Комментарий исходника

```
Retrieves the row handle at the provided index or asserts if the index is out of bounds.
```

<a id="sym-1582839"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::GetData

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 48 · prototype

```
const RowHandle * UE::Editor::DataStorage::FRowHandleArrayView::GetData() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581411)

Комментарий исходника

```
Returns the address of row handles in memory.
```

<a id="sym-1582840"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::First

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 53 · prototype

```
const RowHandle & UE::Editor::DataStorage::FRowHandleArrayView::First() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581412)

Комментарий исходника

```
If the view is not empty, this return the last row handle in the view. Calling this function on an empty view will cause an
assert.
```

<a id="sym-1582841"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::Last

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 58 · prototype

```
const RowHandle & UE::Editor::DataStorage::FRowHandleArrayView::Last() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581413)

Комментарий исходника

```
If the view is not empty, this return the last row handle in the view. Calling this function on an empty view will cause an
assert.
```

<a id="sym-1582842"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::Num

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 60 · prototype

```
int32 UE::Editor::DataStorage::FRowHandleArrayView::Num() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581414)

Комментарий исходника

```
The number of rows this view shows.
```

<a id="sym-1582843"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::NumBytes

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 65 · prototype

```
int32 UE::Editor::DataStorage::FRowHandleArrayView::NumBytes() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581415)

Комментарий исходника

```
Returns the total number of bytes that are in use by rows. This is may not be the total amount of memory in use by the 
container this view maps to.
```

<a id="sym-1582844"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::operator TConstArrayView<RowHandle>

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 68 · prototype

```
UE::Editor::DataStorage::FRowHandleArrayView::operator TConstArrayView<RowHandle>() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581416)

Комментарий исходника

```
Conversion operator to allow the view to be transparently used in places where a immutable array view of row handles is required.
```

<a id="sym-1582845"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::IsSorted

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 71 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArrayView::IsSorted() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581417)

Комментарий исходника

```
Whether or not the contained rows are numerically ordered from smallest to largest.
```

<a id="sym-1582846"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::IsUnique

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 73 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArrayView::IsUnique() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581418)

Комментарий исходника

```
Whether or all rows in the view only appear once.
```

<a id="sym-1582847"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::IsEmpty

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 75 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArrayView::IsEmpty() const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581419)

Комментарий исходника

```
Whether or not there are any values in the view.
```

<a id="sym-1582848"></a>

## UE::Editor::DataStorage::FRowHandleArrayView::Contains

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 81 · prototype

```
bool UE::Editor::DataStorage::FRowHandleArrayView::Contains(RowHandle Row) const
```

[Разбор связанной реализации](symbols-1582.md#sym-1581420)

Комментарий исходника

```
Whether or not the view contains the provided row. If the view is sorted a much binary search can be used for a much faster 
search otherwise a slower linear search is done.
```

<a id="sym-1582849"></a>

## UE::Editor::DataStorage::ENUM_CLASS_FLAGS

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementRowHandleArrayView.h, строка 90 · prototype

```
UE::Editor::DataStorage::ENUM_CLASS_FLAGS(FRowHandleArrayView::EFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1582850"></a>

## UE::Editor::DataStorage::FColumnSearcherInterface::~FColumnSearcherInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSearcher.h, строка 23 · prototype

```
UE::Editor::DataStorage::FColumnSearcherInterface::~FColumnSearcherInterface()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582851"></a>

## UE::Editor::DataStorage::FColumnSearcherInterface::GetSearchableString

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSearcher.h, строка 25 · prototype

```
void UE::Editor::DataStorage::FColumnSearcherInterface::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582852"></a>

## UE::Editor::DataStorage::TColumnSearcherInterface::~TColumnSearcherInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSearcher.h, строка 32 · prototype

```
UE::Editor::DataStorage::TColumnSearcherInterface::~TColumnSearcherInterface()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582853"></a>

## UE::Editor::DataStorage::TColumnSearcherInterface::GetSearchableString

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSearcher.h, строка 34 · prototype

```
void UE::Editor::DataStorage::TColumnSearcherInterface::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582855)

<a id="sym-1582854"></a>

## UE::Editor::DataStorage::TColumnSearcherInterface::GetSearchableString

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSearcher.h, строка 37 · prototype

```
void UE::Editor::DataStorage::TColumnSearcherInterface::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,const ColumnType & Column) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582855"></a>

## UE::Editor::DataStorage::TColumnSearcherInterface::GetSearchableString

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSearcher.inl, строка 10 · function

```
void UE::Editor::DataStorage::TColumnSearcherInterface::GetSearchableString(FString & SearchableString,const ICoreProvider & Storage,RowHandle Row) const
```

AST · строки 10–17

```
13 Если (const ColumnType* Column = Storage.GetColumn<ColumnType>(Row))
15   Вызывает GetSearchableString(SearchableString, Storage, *Column)
```

<a id="sym-1582856"></a>

## UE::Editor::DataStorage::FColumnSorterInterface::~FColumnSorterInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 32 · prototype

```
UE::Editor::DataStorage::FColumnSorterInterface::~FColumnSorterInterface()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582857"></a>

## UE::Editor::DataStorage::FColumnSorterInterface::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 72 · prototype

```
ESortType UE::Editor::DataStorage::FColumnSorterInterface::GetSortType() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582858"></a>

## UE::Editor::DataStorage::FColumnSorterInterface::GetShortName

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 75 · prototype

```
FText UE::Editor::DataStorage::FColumnSorterInterface::GetShortName() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582859"></a>

## UE::Editor::DataStorage::FColumnSorterInterface::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 81 · prototype

```
int32 UE::Editor::DataStorage::FColumnSorterInterface::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582860"></a>

## UE::Editor::DataStorage::FColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 90 · prototype

```
FPrefixInfo UE::Editor::DataStorage::FColumnSorterInterface::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582861"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 103 · prototype

```
UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582862"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 105 · prototype

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582863"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 106 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582864"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 107 · prototype

```
ESortType UE::Editor::DataStorage::TColumnSorterInterface::GetSortType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582865"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 110 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix(const ColumnType & Column,uint32 ByteIndex) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582866"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 117 · prototype

```
UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582867"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 119 · prototype

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582868"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 120 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582869"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 121 · prototype

```
ESortType UE::Editor::DataStorage::TColumnSorterInterface::GetSortType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582870"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 124 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix(const ColumnType & Column,uint32 ByteIndex) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582871"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 131 · prototype

```
UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582872"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 133 · prototype

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582873"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 134 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582874"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 135 · prototype

```
ESortType UE::Editor::DataStorage::TColumnSorterInterface::GetSortType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582875"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 138 · prototype

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::Compare(const ColumnType & Left,const ColumnType & Right) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582876"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 145 · prototype

```
UE::Editor::DataStorage::TColumnSorterInterface::~TColumnSorterInterface()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582877"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 147 · prototype

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582878"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 148 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582879"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 149 · prototype

```
ESortType UE::Editor::DataStorage::TColumnSorterInterface::GetSortType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1582880"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 152 · prototype

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::Compare(const ColumnType & Left,const ColumnType & Right) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582881"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 153 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::CalculatePrefix(const ColumnType & Column,uint32 ByteIndex) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582882"></a>

## UE::Editor::DataStorage::TSortStringView::TSortStringView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 205 · prototype

```
UE::Editor::DataStorage::TSortStringView::TSortStringView()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582883"></a>

## UE::Editor::DataStorage::TSortStringView::TSortStringView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 208 · function

```
UE::Editor::DataStorage::TSortStringView::TSortStringView(const ViewType & InView)
```

AST · строки 208–208

```
208 Инициализирует — : View(InView)
208 Пустое тело функции.
```

<a id="sym-1582884"></a>

## UE::Editor::DataStorage::TSortStringView::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 210 · function

```
TSortStringView & UE::Editor::DataStorage::TSortStringView::operator =(const ViewType & InView)
```

Границы Ctags · строки 210–210

```
210 Записывает в this->View значение InView
210 Возвращает *this
```

<a id="sym-1582885"></a>

## UE::Editor::DataStorage::TSortStringView::TSortStringView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 212 · function

```
UE::Editor::DataStorage::TSortStringView::TSortStringView(const FText & Text)
```

AST · строки 212–212

```
212 Инициализирует — : View(Text.ToString())
212 Пустое тело функции.
```

<a id="sym-1582886"></a>

## UE::Editor::DataStorage::TSortStringView::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 213 · function

```
TSortStringView & UE::Editor::DataStorage::TSortStringView::operator =(const FText & Text)
```

Границы Ctags · строки 213–213

```
213 Записывает в this->View значение Text.ToString()
213 Возвращает *this
```

<a id="sym-1582887"></a>

## UE::Editor::DataStorage::TSortStringView::TSortStringView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 216 · function

```
UE::Editor::DataStorage::TSortStringView::TSortStringView(TargetCasing,const ViewType & String)
```

AST · строки 216–216

```
216 Инициализирует — : View(String)
216 Операция — static_assert(std::is_same_v<Casing, TargetCasing>);
```

<a id="sym-1582888"></a>

## UE::Editor::DataStorage::TSortStringView::TSortStringView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 218 · function

```
UE::Editor::DataStorage::TSortStringView::TSortStringView(TargetCasing,const FText & Text)
```

AST · строки 218–218

```
218 Инициализирует — : View(Text.ToString())
218 Операция — static_assert(std::is_same_v<Casing, TargetCasing>);
```

<a id="sym-1582889"></a>

## UE::Editor::DataStorage::TSortStringView::operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 220 · function

```
bool UE::Editor::DataStorage::TSortStringView::operator ==(const TSortStringView & Rhs) const
```

AST · строки 220–220

```
220 Возвращает View.Equals(Rhs.View, SearchCase) == true
```

<a id="sym-1582890"></a>

## UE::Editor::DataStorage::TSortStringView::operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 221 · function

```
bool UE::Editor::DataStorage::TSortStringView::operator !=(const TSortStringView & Rhs) const
```

AST · строки 221–221

```
221 Возвращает View.Equals(Rhs.View, SearchCase) == false
```

<a id="sym-1582891"></a>

## UE::Editor::DataStorage::TSortStringView::operator <

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 222 · function

```
bool UE::Editor::DataStorage::TSortStringView::operator <(const TSortStringView & Rhs) const
```

AST · строки 222–222

```
222 Возвращает View.Compare(Rhs.View, SearchCase) < 0
```

<a id="sym-1582892"></a>

## UE::Editor::DataStorage::TSortStringView::operator <=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 223 · function

```
bool UE::Editor::DataStorage::TSortStringView::operator <=(const TSortStringView & Rhs) const
```

AST · строки 223–223

```
223 Возвращает View.Compare(Rhs.View, SearchCase) <= 0
```

<a id="sym-1582893"></a>

## UE::Editor::DataStorage::TSortStringView::operator >

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 224 · function

```
bool UE::Editor::DataStorage::TSortStringView::operator >(const TSortStringView & Rhs) const
```

AST · строки 224–224

```
224 Возвращает View.Compare(Rhs.View, SearchCase) > 0
```

<a id="sym-1582894"></a>

## UE::Editor::DataStorage::TSortStringView::operator >=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 225 · function

```
bool UE::Editor::DataStorage::TSortStringView::operator >=(const TSortStringView & Rhs) const
```

AST · строки 225–225

```
225 Возвращает View.Compare(Rhs.View, SearchCase) >= 0
```

<a id="sym-1582895"></a>

## UE::Editor::DataStorage::TSortStringView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 231 · prototype

```
UE::Editor::DataStorage::TSortStringView(Casing,const View &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582896"></a>

## UE::Editor::DataStorage::TSortStringView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 233 · prototype

```
UE::Editor::DataStorage::TSortStringView(Casing,const FText &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582897"></a>

## UE::Editor::DataStorage::TSortNameView::TSortNameView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 266 · prototype

```
UE::Editor::DataStorage::TSortNameView::TSortNameView()
```

Явное объявление · строки 266–266

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582898"></a>

## UE::Editor::DataStorage::TSortNameView::TSortNameView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 267 · function

```
UE::Editor::DataStorage::TSortNameView::TSortNameView(const FName & Name)
```

AST · строки 267–267

```
267 Инициализирует — : View(&Name)
267 Пустое тело функции.
```

<a id="sym-1582899"></a>

## UE::Editor::DataStorage::TSortNameView::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 268 · prototype

```
TSortNameView & UE::Editor::DataStorage::TSortNameView::operator =(const FName & Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582900"></a>

## UE::Editor::DataStorage::TSortNameView::TSortNameView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 271 · function

```
UE::Editor::DataStorage::TSortNameView::TSortNameView(TargetBy,const FName & Name)
```

AST · строки 271–271

```
271 Инициализирует — : View(&Name)
271 Операция — static_assert(std::is_same_v<By, TargetBy>);
```

<a id="sym-1582901"></a>

## UE::Editor::DataStorage::TSortNameView::GetByteSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 273 · prototype

```
uint32 UE::Editor::DataStorage::TSortNameView::GetByteSize() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582945)

<a id="sym-1582902"></a>

## UE::Editor::DataStorage::TSortNameView::GetElementSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 274 · prototype

```
uint32 UE::Editor::DataStorage::TSortNameView::GetElementSize()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582946)

<a id="sym-1582903"></a>

## UE::Editor::DataStorage::TSortNameView::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 275 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TSortNameView::CalculatePrefix(int32 CurrentIndex,int32 ByteIndex) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582947)

<a id="sym-1582904"></a>

## UE::Editor::DataStorage::TSortNameView::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 277 · prototype

```
int32 UE::Editor::DataStorage::TSortNameView::Compare(const FName & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582950)

<a id="sym-1582905"></a>

## UE::Editor::DataStorage::TSortNameView::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 278 · prototype

```
int32 UE::Editor::DataStorage::TSortNameView::Compare(const TSortNameView & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582951)

<a id="sym-1582906"></a>

## UE::Editor::DataStorage::TSortNameView::operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 279 · prototype

```
bool UE::Editor::DataStorage::TSortNameView::operator ==(const TSortNameView & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582952)

<a id="sym-1582907"></a>

## UE::Editor::DataStorage::TSortNameView::operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 280 · prototype

```
bool UE::Editor::DataStorage::TSortNameView::operator !=(const TSortNameView & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582953)

<a id="sym-1582908"></a>

## UE::Editor::DataStorage::TSortNameView::operator <

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 281 · prototype

```
bool UE::Editor::DataStorage::TSortNameView::operator <(const TSortNameView & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582954)

<a id="sym-1582909"></a>

## UE::Editor::DataStorage::TSortNameView::operator <=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 282 · prototype

```
bool UE::Editor::DataStorage::TSortNameView::operator <=(const TSortNameView & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582955)

<a id="sym-1582910"></a>

## UE::Editor::DataStorage::TSortNameView::operator >

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 283 · prototype

```
bool UE::Editor::DataStorage::TSortNameView::operator >(const TSortNameView & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582956)

<a id="sym-1582911"></a>

## UE::Editor::DataStorage::TSortNameView::operator >=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 284 · prototype

```
bool UE::Editor::DataStorage::TSortNameView::operator >=(const TSortNameView & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582957)

<a id="sym-1582912"></a>

## UE::Editor::DataStorage::TSortNameView::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 291 · prototype

```
int32 UE::Editor::DataStorage::TSortNameView::Compare(const FName & Lhs,const FName & Rhs) const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582948)

<a id="sym-1582913"></a>

## UE::Editor::DataStorage::TSortNameView::CacheCompareType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 292 · prototype

```
void UE::Editor::DataStorage::TSortNameView::CacheCompareType() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582958)

<a id="sym-1582914"></a>

## UE::Editor::DataStorage::TSortNameView

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 296 · prototype

```
UE::Editor::DataStorage::TSortNameView(By,const FName &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1582915"></a>

## UE::Editor::DataStorage::CreateSortPrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 299 · prototype

```
FPrefixInfo UE::Editor::DataStorage::CreateSortPrefix(uint32 ByteIndex,ValueTypes &&...Values)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582962)

<a id="sym-1582916"></a>

## UE::Editor::DataStorage::Private::MoveToLocation

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 311 · prototype

```
uint64 UE::Editor::DataStorage::Private::MoveToLocation(int32 ByteIndex,T Value)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582939)

<a id="sym-1582917"></a>

## UE::Editor::DataStorage::Private::Rebase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 314 · prototype

```
auto UE::Editor::DataStorage::Private::Rebase(Numeric Value)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582940)

<a id="sym-1582918"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetByteSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 333 · function

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetByteSize(NumericType Value)
```

Возвращает результат sizeof с аргументами NumericType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–333

```
333 Возвращает sizeof(NumericType)
```

<a id="sym-1582919"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetElementSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 334 · function

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetElementSize()
```

Возвращает результат sizeof с аргументами NumericType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 334–334

```
334 Возвращает sizeof(NumericType)
```

<a id="sym-1582920"></a>

## UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 335 · function

```
FPrefixInfo UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix(int32 CurrentIndex,int32 ByteIndex,NumericType Value)
```

AST · строки 335–344

```
339 Возвращает FPrefixInfo { .Prefix = Private::MoveToLocation(CurrentIndex - ByteIndex, Private::Rebase(Value)), .bHasRemainingBytes = false }
```

<a id="sym-1582921"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetByteSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 352 · prototype

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetByteSize(TSortStringView<Casing,T> Value)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582959)

<a id="sym-1582922"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetElementSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 353 · prototype

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetElementSize()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1583.md#sym-1582919) · [вариант 2](symbols-1583.md#sym-1582925) · [вариант 3](symbols-1583.md#sym-1582960)

<a id="sym-1582923"></a>

## UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 354 · prototype

```
FPrefixInfo UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix(int32 CurrentIndex,int32 ByteIndex,TSortStringView<Casing,T> Value)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582961)

<a id="sym-1582924"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetByteSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 371 · function

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetByteSize(const TSortNameView<By> & Value)
```

Возвращает результат Value.GetByteSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–371

```
371 Возвращает Value.GetByteSize()
```

<a id="sym-1582925"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetElementSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 372 · function

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetElementSize()
```

AST · строки 372–372

```
372 Возвращает TSortNameView<By>::GetElementSize()
```

<a id="sym-1582926"></a>

## UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.h, строка 373 · function

```
FPrefixInfo UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix(int32 CurrentIndex,int32 ByteIndex,TSortNameView<By> Value)
```

Возвращает результат Value.CalculatePrefix с аргументами CurrentIndex, ByteIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–374

```
374 Возвращает Value.CalculatePrefix(CurrentIndex, ByteIndex)
```

<a id="sym-1582927"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSize64::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 13 · function

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSize64::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 13–17

```
16 Возвращает 0
```

<a id="sym-1582928"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSize64::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 20 · function

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSize64::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 20–25

```
23 Объявляет — const ColumnType* Column = Storage.GetColumn<ColumnType>(Row);
24 Возвращает Column ? CalculatePrefix(*Column, ByteIndex) : FPrefixInfo{}
```

<a id="sym-1582929"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSize64::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 28 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSize64::GetSortType() const
```

AST · строки 28–31

```
30 Возвращает FColumnSorterInterface::ESortType::FixedSize64
```

<a id="sym-1582930"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSizeOnly::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 40 · function

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSizeOnly::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 40–44

```
43 Возвращает 0
```

<a id="sym-1582931"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSizeOnly::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 47 · function

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSizeOnly::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 47–52

```
50 Объявляет — const ColumnType* Column = Storage.GetColumn<ColumnType>(Row);
51 Возвращает Column ? CalculatePrefix(*Column, ByteIndex) : FPrefixInfo{}
```

<a id="sym-1582932"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSizeOnly::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 55 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::TColumnSorterInterface::ESortType::FixedSizeOnly::GetSortType() const
```

AST · строки 55–58

```
57 Возвращает FColumnSorterInterface::ESortType::FixedSizeOnly
```

<a id="sym-1582933"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::ComparativeSort::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 67 · function

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::ESortType::ComparativeSort::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 67–76

```
70 Объявляет — const ColumnType* LeftColumn = Storage.GetColumn<ColumnType>(Left);
71 Объявляет — const ColumnType* RigthColumn = Storage.GetColumn<ColumnType>(Right);
73 Возвращает (LeftColumn && RigthColumn) ? Compare(*LeftColumn, *RigthColumn) : ((LeftColumn == nullptr) - (RigthColumn == nullptr))
```

<a id="sym-1582934"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::ComparativeSort::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 79 · function

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::ESortType::ComparativeSort::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 79–83

```
82 Возвращает FPrefixInfo{}
```

<a id="sym-1582935"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::ComparativeSort::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 86 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::TColumnSorterInterface::ESortType::ComparativeSort::GetSortType() const
```

AST · строки 86–89

```
88 Возвращает FColumnSorterInterface::ESortType::ComparativeSort
```

<a id="sym-1582936"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::HybridSort::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 97 · function

```
int32 UE::Editor::DataStorage::TColumnSorterInterface::ESortType::HybridSort::Compare(const ICoreProvider & Storage,RowHandle Left,RowHandle Right) const
```

AST · строки 97–106

```
100 Объявляет — const ColumnType* LeftColumn = Storage.GetColumn<ColumnType>(Left);
101 Объявляет — const ColumnType* RigthColumn = Storage.GetColumn<ColumnType>(Right);
103 Возвращает (LeftColumn && RigthColumn) ? Compare(*LeftColumn, *RigthColumn) : ((LeftColumn == nullptr) - (RigthColumn == nullptr))
```

<a id="sym-1582937"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::HybridSort::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 109 · function

```
FPrefixInfo UE::Editor::DataStorage::TColumnSorterInterface::ESortType::HybridSort::CalculatePrefix(const ICoreProvider & Storage,RowHandle Row,uint32 ByteIndex) const
```

AST · строки 109–114

```
112 Объявляет — const ColumnType* Column = Storage.GetColumn<ColumnType>(Row);
113 Возвращает Column ? CalculatePrefix(*Column, ByteIndex) : FPrefixInfo{}
```

<a id="sym-1582938"></a>

## UE::Editor::DataStorage::TColumnSorterInterface::ESortType::HybridSort::GetSortType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 117 · function

```
FColumnSorterInterface::ESortType UE::Editor::DataStorage::TColumnSorterInterface::ESortType::HybridSort::GetSortType() const
```

AST · строки 117–120

```
119 Возвращает FColumnSorterInterface::ESortType::HybridSort
```

<a id="sym-1582939"></a>

## UE::Editor::DataStorage::Private::MoveToLocation

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 125 · function

```
uint64 UE::Editor::DataStorage::Private::MoveToLocation(int32 ByteIndex,T Value)
```

AST · строки 125–132

```
127 Объявляет — constexpr int32 ByteSize = sizeof(T);
128 Объявляет — const uint64 Result = static_cast<uint64>(Value);
129 Объявляет — const int32 ByteShift = 8 - ByteIndex - ByteSize;
130 Объявляет — const int32 BitShift = ByteShift * 8;
131 Возвращает (BitShift >= 0) ? (Result << BitShift) : (Result >> -BitShift)
```

<a id="sym-1582940"></a>

## UE::Editor::DataStorage::Private::Rebase

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 135 · function

```
auto UE::Editor::DataStorage::Private::Rebase(Numeric Value)
```

AST · строки 135–162

```
137 Объявляет — constexpr uint64 BitShift = (sizeof(Numeric) * 8) - 1;
139 Если (std::is_floating_point_v<Numeric>)
141   Операция — using SignedInt = std::conditional_t<sizeof(Numeric) == sizeof(double), int64, int32>;
142   Операция — using UnsignedInt = std::make_unsigned_t<SignedInt>;
144   Объявляет — union { Numeric F; UnsignedInt U; } Converter;
145   Записывает в Converter.F значение Value
147   Объявляет — SignedInt mask = -static_cast<SignedInt>(Converter.U >> BitShift) | (UnsignedInt(1) << BitShift);
148   Возвращает Converter.U ^ mask
150 Иначе
150   Если (std::is_signed_v<Numeric>)
152     Операция — using Unsigned = std::make_unsigned_t<Numeric>;
154     Объявляет — Numeric mask = static_cast<Numeric>(-(Value >> BitShift) | (Unsigned(1) << BitShift));
155     Возвращает static_cast<Unsigned>(Value ^ mask)
157   Иначе
159     Операция — static_assert(std::is_unsigned_v<Numeric>, "Input value to rebase for sort indexing must be a numeric value.");
160     Возвращает Value
```

<a id="sym-1582941"></a>

## UE::Editor::DataStorage::Private::ToUpper

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 165 · function

```
CharType UE::Editor::DataStorage::Private::ToUpper(CharType Input)
```

AST · строки 165–175

```
167 Если (bCaseSensitive)
169   Возвращает Input
171 Иначе
173   Возвращает TChar<CharType>::ToUpper(Input)
```

<a id="sym-1582942"></a>

## UE::Editor::DataStorage::Private::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 178 · function

```
void UE::Editor::DataStorage::Private::CalculatePrefix(FPrefixInfo & Result,int32 CurrentIndex,int32 ByteIndex,const ValueType & Value)
```

AST · строки 178–208

```
180 Если (TSortTypeInfo<ValueType>::bIsSupportedType)
182   Объявляет — constexpr int32 ResultSize = sizeof(FPrefixInfo::Prefix);
183   Объявляет — int32 Size = static_cast<int32>(TSortTypeInfo<ValueType>::GetByteSize(Value));
185   Если (TSortTypeInfo<ValueType>::bIsFixedSize)
187     Объявляет — int32 Position = CurrentIndex - ByteIndex;
188     Если (Position < ResultSize)
190       Обновляет Result.Prefix операцией |= с TSortTypeInfo<ValueType>::CalculatePrefix(CurrentIndex, ByteIndex, Value).Prefix
191       Записывает в Result.bHasRemainingBytes значение (Position + Size) > sizeof(FPrefixInfo::Prefix)
194   Иначе
196     Объявляет — constexpr uint32 ElementSize = TSortTypeInfo<ValueType>::GetElementSize();
198     Объявляет — int32 Index = CurrentIndex - ByteIndex;
199     Если (ResultSize - (Index & (ResultSize - 1)) >= static_cast<int32>(ElementSize))
201       Объявляет — FPrefixInfo Intermediate = TSortTypeInfo<ValueType>::CalculatePrefix(CurrentIndex, ByteIndex, Value);
203       Обновляет Result.Prefix операцией |= с Intermediate.Prefix
204       Записывает в Result.bHasRemainingBytes значение Intermediate.bHasRemainingBytes
```

<a id="sym-1582943"></a>

## UE::Editor::DataStorage::Private::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 211 · function

```
void UE::Editor::DataStorage::Private::CalculatePrefix(FPrefixInfo & Result,int32 CurrentIndex,int32 ByteIndex,const ValueType & Value,ValueTypes &&...Values)
```

AST · строки 211–237

```
214 Если (TSortTypeInfo<ValueType>::bIsSupportedType)
216   Объявляет — constexpr int32 ResultSize = sizeof(FPrefixInfo::Prefix);
217   Объявляет — int32 Size = static_cast<int32>(TSortTypeInfo<ValueType>::GetByteSize(Value));
219   Если (CurrentIndex + Size <= ByteIndex)
221     Вызывает CalculatePrefix(Result, CurrentIndex + Size, ByteIndex, Values...)
223   Иначе
225     Операция — static_assert(TSortTypeInfo<ValueType>::bIsFixedSize, "Only the last value type can be of variable size.");
228     Объявляет — int32 Position = CurrentIndex - ByteIndex;
229     Если (Position < ResultSize)
232       Обновляет Result.Prefix операцией |= с TSortTypeInfo<ValueType>::CalculatePrefix(CurrentIndex, ByteIndex, Value).Prefix
233       Вызывает CalculatePrefix(Result, CurrentIndex + Size, ByteIndex, Values...)
```

<a id="sym-1582944"></a>

## UE::Editor::DataStorage::TSortNameView::operator =

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 247 · function

```
TSortNameView<By> & UE::Editor::DataStorage::TSortNameView::operator =(const FName & Name)
```

Границы Ctags · строки 247–252

```
249 Записывает в View значение &Name
250 Записывает в bIsCached значение false
251 Возвращает *this
```

<a id="sym-1582945"></a>

## UE::Editor::DataStorage::TSortNameView::GetByteSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 255 · function

```
uint32 UE::Editor::DataStorage::TSortNameView::GetByteSize() const
```

AST · строки 255–266

```
257 Если (bIsById)
259   Возвращает sizeof(Cache)
261 Иначе
263   Вызывает CacheCompareType()
264   Возвращает static_cast<uint32>(Cache.NumBytesWithoutNull())
```

<a id="sym-1582946"></a>

## UE::Editor::DataStorage::TSortNameView::GetElementSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 269 · function

```
uint32 UE::Editor::DataStorage::TSortNameView::GetElementSize()
```

AST · строки 269–279

```
271 Если (bIsById)
273   Возвращает sizeof(Cache)
275 Иначе
277   Возвращает sizeof(typename CompareType::ElementType)
```

<a id="sym-1582947"></a>

## UE::Editor::DataStorage::TSortNameView::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 282 · function

```
FPrefixInfo UE::Editor::DataStorage::TSortNameView::CalculatePrefix(int32 CurrentIndex,int32 ByteIndex) const
```

AST · строки 282–295

```
284 Вызывает CacheCompareType()
285 Если (bIsById)
287   Возвращает TSortTypeInfo<CompareType>::CalculatePrefix(CurrentIndex, ByteIndex, Cache)
289 Иначе
291   Операция — using StringView = TStringView<typename CompareType::ElementType>;
292   Операция — using SortStringView = TSortStringView<FSortCaseInsensitive, StringView>;
293   Возвращает TSortTypeInfo<SortStringView>::CalculatePrefix(CurrentIndex, ByteIndex, StringView(Cache))
```

<a id="sym-1582948"></a>

## UE::Editor::DataStorage::TSortNameView::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 298 · function

```
int32 UE::Editor::DataStorage::TSortNameView::Compare(const FName & Lhs,const FName & Rhs) const
```

AST · строки 298–335

```
300 Если (bIsById)
302   Возвращает View->CompareIndexes(Rhs)
304 Иначе
306   Объявляет — auto Compare = [this](const FName& To) { if constexpr (EnumHasAllFlags(By::Flags, ESortByNameFlags::RemoveLeadingSlash)) { CacheCompareType(); FString ToString = To.ToString(); ToString.RemoveFromStart(TEXT("/")); return Cache.Compare(ToString, ESearchCase::IgnoreCase); } else { return View->Compare(To); } };
321   Если (EnumHasAllFlags(By::Flags, ESortByNameFlags::WithNone))
323     Возвращает Compare(Rhs)
325   Иначе
327     Объявляет — bool LeftIsAssigned = !View->IsNone();
328     Объявляет — bool RightIsAssigned = !Rhs.IsNone();
329     Возвращает (LeftIsAssigned && RightIsAssigned) ? Compare(Rhs) // Note that this is in reversed order then elsewhere because in this case the empty value should be at the top, not the bottom. : static_cast<int32>(LeftIsAssigned) - static_cast<int32>(RightIsAssigned)
```

<a id="sym-1582949"></a>

## UE::Editor::DataStorage::TSortNameView::Compare::__anon5397f39c0202

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 307 · function

```
UE::Editor::DataStorage::TSortNameView::Compare::__anon5397f39c0202(const FName& To)
```

Лямбда AST · строки 307–319

```
306 Захват лямбды — [this]
308 Если (EnumHasAllFlags(By::Flags, ESortByNameFlags::RemoveLeadingSlash))
310   Вызывает CacheCompareType()
311   Объявляет — FString ToString = To.ToString();
312   Вызывает ToString.RemoveFromStart(TEXT("/"))
313   Возвращает Cache.Compare(ToString, ESearchCase::IgnoreCase)
315 Иначе
317   Возвращает View->Compare(To)
```

<a id="sym-1582950"></a>

## UE::Editor::DataStorage::TSortNameView::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 338 · function

```
int32 UE::Editor::DataStorage::TSortNameView::Compare(const FName & Rhs) const
```

AST · строки 338–341

```
340 Возвращает View ? Compare(*View, Rhs) : 1
```

<a id="sym-1582951"></a>

## UE::Editor::DataStorage::TSortNameView::Compare

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 344 · function

```
int32 UE::Editor::DataStorage::TSortNameView::Compare(const TSortNameView & Rhs) const
```

AST · строки 344–349

```
346 Возвращает (View && Rhs.View) ? Compare(*View, *Rhs.View) : static_cast<int32>(View == nullptr) - static_cast<int32>(Rhs.View == nullptr)
```

<a id="sym-1582952"></a>

## UE::Editor::DataStorage::TSortNameView::operator ==

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 352 · function

```
bool UE::Editor::DataStorage::TSortNameView::operator ==(const TSortNameView & Rhs) const
```

AST · строки 352–355

```
354 Возвращает Compare(Rhs) == 0
```

<a id="sym-1582953"></a>

## UE::Editor::DataStorage::TSortNameView::operator !=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 358 · function

```
bool UE::Editor::DataStorage::TSortNameView::operator !=(const TSortNameView & Rhs) const
```

AST · строки 358–361

```
360 Возвращает Compare(Rhs) != 0
```

<a id="sym-1582954"></a>

## UE::Editor::DataStorage::TSortNameView::operator <

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 364 · function

```
bool UE::Editor::DataStorage::TSortNameView::operator <(const TSortNameView & Rhs) const
```

AST · строки 364–367

```
366 Возвращает Compare(Rhs) < 0
```

<a id="sym-1582955"></a>

## UE::Editor::DataStorage::TSortNameView::operator <=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 370 · function

```
bool UE::Editor::DataStorage::TSortNameView::operator <=(const TSortNameView & Rhs) const
```

AST · строки 370–373

```
372 Возвращает Compare(Rhs) <= 0
```

<a id="sym-1582956"></a>

## UE::Editor::DataStorage::TSortNameView::operator >

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 376 · function

```
bool UE::Editor::DataStorage::TSortNameView::operator >(const TSortNameView & Rhs) const
```

AST · строки 376–379

```
378 Возвращает Compare(Rhs) > 0
```

<a id="sym-1582957"></a>

## UE::Editor::DataStorage::TSortNameView::operator >=

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 382 · function

```
bool UE::Editor::DataStorage::TSortNameView::operator >=(const TSortNameView & Rhs) const
```

AST · строки 382–385

```
384 Возвращает Compare(Rhs) >= 0
```

<a id="sym-1582958"></a>

## UE::Editor::DataStorage::TSortNameView::CacheCompareType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 388 · function

```
void UE::Editor::DataStorage::TSortNameView::CacheCompareType() const
```

AST · строки 388–418

```
390 Если (View && !bIsCached)
392   Если (bIsById)
394     Записывает в Cache значение View->GetComparisonIndex().ToUnstableInt()
396   Иначе
398     Вызывает Cache.Reset()
399     Если (EnumHasAllFlags(By::Flags, ESortByNameFlags::WithNone))
401       Вызывает View->ToString(Cache)
403     Иначе
405       Если (!View->IsNone())
407         Вызывает View->ToString(Cache)
411     Если (EnumHasAllFlags(By::Flags, ESortByNameFlags::RemoveLeadingSlash))
413       Вызывает Cache.RemoveFromStart(TEXT("/"))
416   Записывает в bIsCached значение true
```

<a id="sym-1582959"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetByteSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 425 · function

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetByteSize(TSortStringView<Casing,T> Value)
```

AST · строки 425–428

```
427 Возвращает static_cast<uint32>(Value.View.NumBytes())
```

<a id="sym-1582960"></a>

## UE::Editor::DataStorage::TSortTypeInfo::GetElementSize

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 431 · function

```
uint32 UE::Editor::DataStorage::TSortTypeInfo::GetElementSize()
```

Возвращает результат sizeof с аргументами typename T::ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–434

```
433 Возвращает sizeof(typename T::ElementType)
```

<a id="sym-1582961"></a>

## UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 437 · function

```
FPrefixInfo UE::Editor::DataStorage::TSortTypeInfo::CalculatePrefix(int32 CurrentIndex,int32 ByteIndex,TSortStringView<Casing,T> Value)
```

AST · строки 437–499

```
440 Объявляет — constexpr bool bIsCaseSensitive = TSortStringView<Casing, T>::bIsCaseSensitive;
442 Объявляет — uint64 Result = 0;
443 Объявляет — bool bHasRemainingCharacters = false;
445 Объявляет — uint32 BytesIntoResult = ByteIndex < CurrentIndex ? (CurrentIndex & 7) : 0;
446 Объявляет — uint32 RemainingBytes = 8 - BytesIntoResult;
447 Объявляет — int32 StringIndex = FMath::Clamp<int32>(ByteIndex - CurrentIndex, 0, static_cast<int32>(Value.View.NumBytes()));
449 Если (sizeof(typename T::ElementType) == 1)
451   Объявляет — int32 Min = FMath::Min<int32>(Value.View.Len() - StringIndex, RemainingBytes);
453   Выбор ветви — switch (Min)
455     Ветка 8
456       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 8])) << 56)
457     Ветка 7
458       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 7])) << 48)
459     Ветка 6
460       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 6])) << 40)
461     Ветка 5
462       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 5])) << 32)
463     Ветка 4
464       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 4])) << 24)
465     Ветка 3
466       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 3])) << 16)
467     Ветка 2
468       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 2])) << 8)
469     Ветка 1
470       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 1])))
472   Обновляет Result операцией <<= с 64 - (BytesIntoResult + Min) * 8
473   Записывает в bHasRemainingCharacters значение StringIndex + Min < Value.View.Len()
475 Иначе
477   Обновляет StringIndex операцией >>= с 1
478   Объявляет — int32 Min = FMath::Min<int32>(Value.View.Len() - StringIndex, RemainingBytes >> 1);
479   Выбор ветви — switch (Min)
481     Ветка 4
482       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 4])) << 48)
483     Ветка 3
484       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 3])) << 32)
485     Ветка 2
486       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 2])) << 16)
487     Ветка 1
488       Обновляет Result операцией |= с (static_cast<uint64>(Private::ToUpper<bIsCaseSensitive>(Value.View[StringIndex + Min - 1])))
490   Обновляет Result операцией <<= с 64 - (BytesIntoResult + (Min *2)) * 8
491   Записывает в bHasRemainingCharacters значение StringIndex + Min < Value.View.Len()
494 Возвращает FPrefixInfo { .Prefix = Result, .bHasRemainingBytes = bHasRemainingCharacters }
```

<a id="sym-1582962"></a>

## UE::Editor::DataStorage::CreateSortPrefix

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementSorter.inl, строка 502 · function

```
FPrefixInfo UE::Editor::DataStorage::CreateSortPrefix(uint32 ByteIndex,ValueTypes &&...Values)
```

AST · строки 502–511

```
504 Объявляет — FPrefixInfo Result { .Prefix = 0, .bHasRemainingBytes = true };
509 Вызывает Private::CalculatePrefix(Result, 0, static_cast<int32>(ByteIndex), Values...)
510 Возвращает Result
```

<a id="sym-1582963"></a>

## TypedElementUtil::BatchElementsByType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementUtil.h, строка 22 · prototype

```
void TypedElementUtil::BatchElementsByType(FTypedElementListConstRef InElementsToBatch,TMap<FTypedHandleTypeId,TArray<FTypedElementHandle>> & OutElementsByType)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581421)

Комментарий исходника

```
Batch the given elements by their type.
```

<a id="sym-1582964"></a>

## TypedElementUtil::BatchElementsByType

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementUtil.h, строка 23 · prototype

```
void TypedElementUtil::BatchElementsByType(TArrayView<const FTypedElementHandle> InElementsToBatch,TMap<FTypedHandleTypeId,TArray<FTypedElementHandle>> & OutElementsByType)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581423)

<a id="sym-1582965"></a>

## TypedElementUtil::ConvertToScriptElementArray

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementUtil.h, строка 25 · prototype

```
TArray<FScriptTypedElementHandle> TypedElementUtil::ConvertToScriptElementArray(const TArray<FTypedElementHandle> & InNativeHandles,UTypedElementRegistry * Registry)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581424)

<a id="sym-1582966"></a>

## TypedElementUtil::ConvertToNativeElementArray

Source/Runtime/TypedElementFramework/Public/Elements/Framework/TypedElementUtil.h, строка 26 · prototype

```
TArray<FTypedElementHandle> TypedElementUtil::ConvertToNativeElementArray(const TArray<FScriptTypedElementHandle> & InScriptHandles)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581425)

<a id="sym-1582967"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SLATE_METADATA_TYPE

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiStyleOverrideCapability.h, строка 21 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS::SLATE_METADATA_TYPE(ITypedElementUiStyleOverrideCapability,ITypedElementUiCapability)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1582968"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetForegroundColor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiStyleOverrideCapability.h, строка 26 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetForegroundColor(const TAttribute<FSlateColor> & InColorAndOpacity)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582970)

<a id="sym-1582969"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::TTypedElementUiStyleOverrideCapability

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiStyleOverrideCapability.h, строка 37 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS::TTypedElementUiStyleOverrideCapability(WidgetType & InWidget)
```

AST · строки 37–37

```
37 Инициализирует — : Widget(InWidget)
37 Пустое тело функции.
```

<a id="sym-1582970"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetForegroundColor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiStyleOverrideCapability.h, строка 39 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetForegroundColor(const TAttribute<FSlateColor> & InColorAndOpacity)
```

Передаёт управление Widget.SetForegroundColor с аргументами InColorAndOpacity. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Widget.SetForegroundColor(InColorAndOpacity)
```

<a id="sym-1582971"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SLATE_METADATA_TYPE

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTextCapability.h, строка 20 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS::SLATE_METADATA_TYPE(ITypedElementUiTextCapability,ITypedElementUiCapability)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1582972"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTextCapability.h, строка 25 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetText(const TAttribute<FText> & Text)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582975)

<a id="sym-1582973"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetHighlightText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTextCapability.h, строка 27 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetHighlightText(const TAttribute<FText> & Text)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582976)

<a id="sym-1582974"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::TTypedElementUiTextCapability

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTextCapability.h, строка 38 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS::TTypedElementUiTextCapability(WidgetType & InWidget)
```

AST · строки 38–38

```
38 Инициализирует — : Widget(InWidget)
38 Пустое тело функции.
```

<a id="sym-1582975"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTextCapability.h, строка 40 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetText(const TAttribute<FText> & Text)
```

Передаёт управление Widget.SetText с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Widget.SetText(Text)
```

<a id="sym-1582976"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetHighlightText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTextCapability.h, строка 45 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetHighlightText(const TAttribute<FText> & Text)
```

Передаёт управление Widget.SetHighlightText с аргументами Text. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Widget.SetHighlightText(Text)
```

<a id="sym-1582977"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SLATE_METADATA_TYPE

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 21 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS::SLATE_METADATA_TYPE(ITypedElementUiTooltipCapability,ITypedElementUiCapability)
```

[Одноимённые определения макроса](macros.md#macro-1811)

<a id="sym-1582978"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 26 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText(const TAttribute<FText> & ToolTipText)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582985)

<a id="sym-1582979"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 27 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText(const FText & ToolTipText)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582986)

<a id="sym-1582980"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTip

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 28 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTip(const TAttribute<TSharedPtr<IToolTip>> & ToolTip)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582987)

<a id="sym-1582981"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetToolTip

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 29 · prototype

```
TSharedPtr<IToolTip> PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetToolTip()
```

[Разбор связанной реализации](symbols-1583.md#sym-1582988)

<a id="sym-1582982"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnableToolTipForceField

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 31 · prototype

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnableToolTipForceField(const bool bEnableForceField)
```

[Разбор связанной реализации](symbols-1583.md#sym-1582989)

<a id="sym-1582983"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::HasToolTipForceField

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 32 · prototype

```
bool PRAGMA_DISABLE_DEPRECATION_WARNINGS::HasToolTipForceField() const
```

[Разбор связанной реализации](symbols-1583.md#sym-1582990)

<a id="sym-1582984"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::TTypedElementUiTooltipCapability

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 43 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS::TTypedElementUiTooltipCapability(WidgetType & InWidget)
```

AST · строки 43–43

```
43 Инициализирует — : Widget(InWidget)
43 Пустое тело функции.
```

<a id="sym-1582985"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 45 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText(const TAttribute<FText> & ToolTipText)
```

Передаёт управление Widget.SetToolTipText с аргументами ToolTipText. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает Widget.SetToolTipText(ToolTipText)
```

<a id="sym-1582986"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 50 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTipText(const FText & ToolTipText)
```

Передаёт управление Widget.SetToolTipText с аргументами ToolTipText. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Widget.SetToolTipText(ToolTipText)
```

<a id="sym-1582987"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTip

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 55 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetToolTip(const TAttribute<TSharedPtr<IToolTip>> & ToolTip)
```

Передаёт управление Widget.SetToolTip с аргументами ToolTip. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Widget.SetToolTip(ToolTip)
```

<a id="sym-1582988"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetToolTip

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 60 · function

```
TSharedPtr<IToolTip> PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetToolTip()
```

Возвращает результат Widget.GetToolTip без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Widget.GetToolTip()
```

<a id="sym-1582989"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnableToolTipForceField

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 65 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::EnableToolTipForceField(const bool bEnableForceField)
```

Передаёт управление Widget.EnableToolTipForceField с аргументами bEnableForceField. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Widget.EnableToolTipForceField(bEnableForceField)
```

<a id="sym-1582990"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::HasToolTipForceField

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/Capabilities/TypedElementUiTooltipCapability.h, строка 70 · function

```
bool PRAGMA_DISABLE_DEPRECATION_WARNINGS::HasToolTipForceField() const
```

Возвращает результат Widget.HasToolTipForceField без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает Widget.HasToolTipForceField()
```

<a id="sym-1582991"></a>

## FTedsDecoratorWidgetConstructor::FTedsDecoratorWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/DecoratorWidgetConstructor.h, строка 25 · prototype

```
FTedsDecoratorWidgetConstructor::FTedsDecoratorWidgetConstructor(const UScriptStruct * InTypeInfo)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581430)

<a id="sym-1582992"></a>

## FTedsDecoratorWidgetConstructor::FTedsDecoratorWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/DecoratorWidgetConstructor.h, строка 26 · function

```
FTedsDecoratorWidgetConstructor::FTedsDecoratorWidgetConstructor(EForceInit)
```

AST · строки 26–26

```
26 Инициализирует — : FTedsWidgetConstructorBase(ForceInit)
26 Пустое тело функции.
```

<a id="sym-1582993"></a>

## FTedsDecoratorWidgetConstructor::~FTedsDecoratorWidgetConstructor

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/DecoratorWidgetConstructor.h, строка 28 · prototype

```
FTedsDecoratorWidgetConstructor::~FTedsDecoratorWidgetConstructor()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1582994"></a>

## FTedsDecoratorWidgetConstructor::CreateDecoratorWidget

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/DecoratorWidgetConstructor.h, строка 39 · prototype

```
TSharedPtr<SWidget> FTedsDecoratorWidgetConstructor::CreateDecoratorWidget(TSharedPtr<SWidget> InChildWidget,UE::Editor::DataStorage::ICoreProvider * DataStorage,UE::Editor::DataStorage::IUiProvider * DataStorageUi,UE::Editor::DataStorage::RowHandle DataRow,UE::Editor::DataStorage::RowHandle WidgetRow,const UE::Editor::DataStorage::FMetaDataView & Arguments)
```

[Разбор связанной реализации](symbols-1582.md#sym-1581431)

Комментарий исходника

```
Construct a decorator widget that wraps InChildWidget
@param InChildWidget The actual internal widget, it is expected that the decorator widget you create contains this widget as a child
@param DataStorage Pointer to the TEDS interface
@param DataStorageUi Pointer to the TEDS UI interface
@param DataRow The row containing the actual data InChildWidget was created to observe (e.g Actor row) 
@param WidgetRow The row containing UI specific data about InChildWidget (e.g widget color)
@param Arguments Any metadata arguments specified when requesting this decorator
```

<a id="sym-1582995"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 46 · prototype

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::AddCompatibleObject(ObjectType && Object)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583039)

Комментарий исходника

```
Adds a reference to an existing object to the data storage. The data storage does NOT take ownership of the object and
the caller is responsible for managing the life cycle of the object. The address is only used for associating the object
with a row and to setup the initial row data.
```

<a id="sym-1582996"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 50 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::RemoveCompatibleObject(ObjectType && Object)
```

[Разбор связанной реализации](symbols-1584.md#sym-1583040)

Комментарий исходника

```
Removes a previously registered object from the data storage.
```

<a id="sym-1582997"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObject

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 53 · prototype

```
RowHandle UE::Editor::DataStorage::ICompatibilityProvider::FindRowWithCompatibleObject(ObjectType && Object) const
```

[Разбор связанной реализации](symbols-1584.md#sym-1583041)

<a id="sym-1582998"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::RegisterRegistrationFilter

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 65 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::RegisterRegistrationFilter(ObjectRegistrationFilter Filter)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1582999"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::RegisterDealiaserCallback

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 72 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::RegisterDealiaserCallback(ObjectToRowDealiaser Dealiaser)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1583000"></a>

## UE::Editor::DataStorage::ICompatibilityProvider::RegisterTypeTableAssociation

Source/Runtime/TypedElementFramework/Public/Elements/Interfaces/TypedElementDataStorageCompatibilityInterface.h, строка 78 · prototype

```
void UE::Editor::DataStorage::ICompatibilityProvider::RegisterTypeTableAssociation(TWeakObjectPtr<UStruct> TypeInfo,TableHandle Table)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

