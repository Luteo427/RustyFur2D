# Записи 1412001–1413000

[По модулям](README.md) · [Предыдущий том](symbols-1412.md) · [Следующий том](symbols-1414.md)

<a id="sym-1412001"></a>

## Chaos::ISimCallbackObject::OnParticlesRegistered_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 407 · function

```
void Chaos::ISimCallbackObject::OnParticlesRegistered_Internal(TArray<FSingleParticlePhysicsProxy * > & RegisteredProxies)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает check(false)
```

<a id="sym-1412002"></a>

## Chaos::ISimCallbackObject::OnParticleUnregistered_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 416 · function

```
void Chaos::ISimCallbackObject::OnParticleUnregistered_Internal(TArray<TTuple<Chaos::FUniqueIdx,FSingleParticlePhysicsProxy * >> & UnregisteredProxies)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 416–419

```
418 Вызывает check(false)
```

<a id="sym-1412003"></a>

## Chaos::ISimCallbackObject::OnPhysicsObjectUnregistered_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 422 · function

```
void Chaos::ISimCallbackObject::OnPhysicsObjectUnregistered_Internal(FConstPhysicsObjectHandle PhysicsObject)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает check(false)
```

<a id="sym-1412004"></a>

## Chaos::ISimCallbackObject::OnFinalizeOutputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 428 · function

```
void Chaos::ISimCallbackObject::OnFinalizeOutputData_Internal(FSimCallbackOutput * CurOutput)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 428–431

```
430 Вызывает check(false)
```

<a id="sym-1412005"></a>

## Chaos::ISimCallbackObject::SetSolver_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 445 · function

```
void Chaos::ISimCallbackObject::SetSolver_External(FPhysicsSolverBase * InSolver)
```

Выполняет присваивание Solver из InSolver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 445–448

```
447 Записывает в Solver значение InSolver
```

<a id="sym-1412006"></a>

## Chaos::ISimCallbackObject::SetContactModification

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 451 · function

```
void Chaos::ISimCallbackObject::SetContactModification(bool InContactModification)
```

AST · строки 451–454

```
453 Записывает в Options значение Options | ESimCallbackOptions::ContactModification
```

<a id="sym-1412007"></a>

## Chaos::ISimCallbackObject::GetCurrentInput_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 459 · function

```
const FSimCallbackInput * Chaos::ISimCallbackObject::GetCurrentInput_Internal() const
```

AST · строки 459–462

```
461 Возвращает CurrentInput_Internal
```

<a id="sym-1412008"></a>

## Chaos::FSimCallbackCommandObject::FSimCallbackCommandObject

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 481 · function

```
Chaos::FSimCallbackCommandObject::FSimCallbackCommandObject(TUniqueFunction<void ()> && InFunc,int32 Step=INDEX_NONE)
```

AST · строки 481–488

```
482 Инициализирует — : Func(MoveTemp(InFunc)) , Func2(nullptr) , bFuncHasTimeParameters(false) , ExecuteOnStep(Step)
487 Вызывает ensureMsgf(Func, TEXT("Created a sim callback object with an unbound function. This command will not be executed."))
```

<a id="sym-1412009"></a>

## Chaos::FSimCallbackCommandObject::FSimCallbackCommandObject

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 490 · function

```
Chaos::FSimCallbackCommandObject::FSimCallbackCommandObject(TUniqueFunction<void (FReal DeltaTime,FReal SimTime)> && InFunc,int32 Step=INDEX_NONE)
```

AST · строки 490–497

```
491 Инициализирует — : Func(nullptr) , Func2(MoveTemp(InFunc)) , bFuncHasTimeParameters(true) , ExecuteOnStep(Step)
496 Вызывает ensureMsgf(Func2, TEXT("Created a sim callback object with an unbound function. This command will not be executed."))
```

<a id="sym-1412010"></a>

## Chaos::FSimCallbackCommandObject::FreeOutputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 499 · function

```
void Chaos::FSimCallbackCommandObject::FreeOutputData_External(FSimCallbackOutput * Output)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 499–503

```
502 Вызывает check(false)
```

<a id="sym-1412011"></a>

## Chaos::FSimCallbackCommandObject::GetFNameForStatId

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 505 · function

```
FName Chaos::FSimCallbackCommandObject::GetFNameForStatId() const
```

AST · строки 505–509

```
507 Объявляет — const static FLazyName StaticName("FSimCallbackCommandObject");
508 Возвращает StaticName
```

<a id="sym-1412012"></a>

## Chaos::FSimCallbackCommandObject::ShouldExecute

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 511 · function

```
const bool Chaos::FSimCallbackCommandObject::ShouldExecute(const int32 Step,const bool bIsResim) const
```

AST · строки 511–514

```
513 Возвращает bIsResim ? ExecuteOnStep == Step : ExecuteOnStep <= Step
```

<a id="sym-1412013"></a>

## Chaos::FSimCallbackCommandObject::ShouldDelay

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 516 · function

```
const bool Chaos::FSimCallbackCommandObject::ShouldDelay(const int32 Step,const bool bIsResim) const
```

AST · строки 516–519

```
518 Возвращает !bIsResim && ExecuteOnStep > Step
```

<a id="sym-1412014"></a>

## Chaos::FSimCallbackCommandObject::GetExecuteOnStep

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 521 · function

```
const int32 Chaos::FSimCallbackCommandObject::GetExecuteOnStep() const
```

AST · строки 521–524

```
523 Возвращает ExecuteOnStep
```

<a id="sym-1412015"></a>

## Chaos::FSimCallbackCommandObject::AllocateInputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 528 · function

```
FSimCallbackInput * Chaos::FSimCallbackCommandObject::AllocateInputData_External()
```

AST · строки 528–533

```
531 Вызывает check(false)
532 Возвращает nullptr
```

<a id="sym-1412016"></a>

## Chaos::FSimCallbackCommandObject::FreeInputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 535 · function

```
void Chaos::FSimCallbackCommandObject::FreeInputData_Internal(FSimCallbackInput * Input)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 535–539

```
538 Вызывает check(false)
```

<a id="sym-1412017"></a>

## Chaos::FSimCallbackCommandObject::OnPreSimulate_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 541 · function

```
void Chaos::FSimCallbackCommandObject::OnPreSimulate_Internal()
```

AST · строки 541–558

```
543 Если (!bFuncHasTimeParameters)
545   Если (ensureMsgf(Func, TEXT("The function of this sim callback object became unbound. This should not happen. This command will not be executed.")))
547     Вызывает Func()
550 Иначе
552   Если (ensureMsgf(Func2, TEXT("The function of this sim callback object became unbound. This should not happen. This command will not be executed.")))
554     Вызывает Func2(GetDeltaTime_Internal(), GetSimTime_Internal())
```

<a id="sym-1412018"></a>

## Chaos::TSimCallbackObject::TSimCallbackObject

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 576 · function

```
Chaos::TSimCallbackObject::TSimCallbackObject()
```

AST · строки 576–579

```
577 Инициализирует — : ISimCallbackObject(TOptions) , CurrentOutput_External(nullptr)
579 Пустое тело функции.
```

<a id="sym-1412019"></a>

## Chaos::TSimCallbackObject::TSimCallbackObject

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 582 · function

```
Chaos::TSimCallbackObject::TSimCallbackObject(bool InRunOnFrozenGameThread)
```

AST · строки 582–585

```
583 Инициализирует — : ISimCallbackObject(InRunOnFrozenGameThread ? (TOptions | ESimCallbackOptions::RunOnFrozenGameThread) : TOptions) , CurrentOutput_External(nullptr)
585 Пустое тело функции.
```

<a id="sym-1412020"></a>

## Chaos::TSimCallbackObject::FreeOutputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 587 · function

```
void Chaos::TSimCallbackObject::FreeOutputData_External(FSimCallbackOutput * Output)
```

AST · строки 587–592

```
589 Объявляет — auto Concrete = static_cast<TOutputType*>(Output);
590 Вызывает Concrete->Reset()
591 Вызывает OutputPool.Enqueue(Concrete)
```

<a id="sym-1412021"></a>

## Chaos::TSimCallbackObject::GetProducerInputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 597 · function

```
TInputType * Chaos::TSimCallbackObject::GetProducerInputData_External()
```

AST · строки 597–600

```
599 Возвращает static_cast<TInputType*>(ISimCallbackObject::GetProducerInputData_External())
```

<a id="sym-1412022"></a>

## Chaos::TSimCallbackObject::GetConsumerInput_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 605 · function

```
const TInputType * Chaos::TSimCallbackObject::GetConsumerInput_Internal() const
```

AST · строки 605–608

```
607 Возвращает static_cast<const TInputType*>(GetCurrentInput_Internal())
```

<a id="sym-1412023"></a>

## Chaos::TSimCallbackObject::PopOutputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 614 · function

```
TSimCallbackOutputHandle<TOutputType> Chaos::TSimCallbackObject::PopOutputData_External()
```

AST · строки 614–632

```
616 Объявляет — const FReal ResultsTime = Utilities::GetSolverPhysicsResultsTime(GetSolver());
617 Если (!CurrentOutput_External)
619   Вызывает OutputQueue.Dequeue(CurrentOutput_External)
622 Если (CurrentOutput_External && CurrentOutput_External->InternalTime <= ResultsTime)
624   Объявляет — TOutputType* Output = CurrentOutput_External;
625   Записывает в CurrentOutput_External значение nullptr
626   Возвращает TSimCallbackOutputHandle<TOutputType>(Output, this)
628 Иначе
630   Возвращает TSimCallbackOutputHandle<TOutputType>()
```

<a id="sym-1412024"></a>

## Chaos::TSimCallbackObject::PopFutureOutputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 643 · function

```
TSimCallbackOutputHandle<TOutputType> Chaos::TSimCallbackObject::PopFutureOutputData_External()
```

AST · строки 643–653

```
645 Если (!CurrentOutput_External)
647   Вызывает OutputQueue.Dequeue(CurrentOutput_External)
650 Объявляет — TOutputType* Output = CurrentOutput_External;
651 Записывает в CurrentOutput_External значение nullptr
652 Возвращает TSimCallbackOutputHandle<TOutputType>(Output, this)
```

<a id="sym-1412025"></a>

## Chaos::TSimCallbackObject::IsOutputQueueEmpty_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 659 · function

```
bool Chaos::TSimCallbackObject::IsOutputQueueEmpty_External() const
```

Возвращает результат OutputQueue.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает OutputQueue.IsEmpty()
```

<a id="sym-1412026"></a>

## Chaos::TSimCallbackObject::GetProducerOutputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 668 · function

```
TOutputType & Chaos::TSimCallbackObject::GetProducerOutputData_Internal()
```

Границы Ctags · строки 668–676

```
670 Если (!CurrentOutput_Internal)
672   Записывает в CurrentOutput_Internal значение NewOutputData_Internal(GetSimTime_Internal())
675 Возвращает static_cast<TOutputType&>(*CurrentOutput_Internal)
```

<a id="sym-1412027"></a>

## Chaos::TSimCallbackObject::NewOutputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 680 · function

```
TOutputType * Chaos::TSimCallbackObject::NewOutputData_Internal(const FReal InternalTime)
```

AST · строки 680–685

```
682 Объявляет — auto NewOutput = NewDataHelper(OutputBacking, OutputPool);
683 Записывает в NewOutput->InternalTime значение InternalTime
684 Возвращает NewOutput
```

<a id="sym-1412028"></a>

## Chaos::TSimCallbackObject::NewDataHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 688 · function

```
T * Chaos::TSimCallbackObject::NewDataHelper(TArray<TUniquePtr<T>> & Backing,TTransactionallySafeSpscQueue<T * > & Queue)
```

AST · строки 688–698

```
690 Объявляет — T* Result;
691 Если (!Queue.Dequeue(Result))
693   Вызывает Backing.Emplace(new T())
694   Записывает в Result значение Backing.Last().Get()
697 Возвращает Result
```

<a id="sym-1412029"></a>

## Chaos::TSimCallbackObject::FreeInputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 700 · function

```
void Chaos::TSimCallbackObject::FreeInputData_Internal(FSimCallbackInput * Input)
```

AST · строки 700–705

```
702 Объявляет — auto Concrete = static_cast<TInputType*>(Input);
703 Вызывает Concrete->Reset()
704 Вызывает InputPool.Enqueue(Concrete)
```

<a id="sym-1412030"></a>

## Chaos::TSimCallbackObject::NewInputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 707 · function

```
TInputType * Chaos::TSimCallbackObject::NewInputData_External()
```

Возвращает результат NewDataHelper с аргументами InputBacking, InputPool. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–710

```
709 Возвращает NewDataHelper(InputBacking, InputPool)
```

<a id="sym-1412031"></a>

## Chaos::TSimCallbackObject::AllocateInputData_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 712 · function

```
FSimCallbackInput * Chaos::TSimCallbackObject::AllocateInputData_External()
```

Возвращает результат NewInputData_External без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает NewInputData_External()
```

<a id="sym-1412032"></a>

## Chaos::TSimCallbackObject::OnFinalizeOutputData_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 717 · function

```
void Chaos::TSimCallbackObject::OnFinalizeOutputData_Internal(FSimCallbackOutput * BaseOutput)
```

AST · строки 717–720

```
719 Вызывает OutputQueue.Enqueue(static_cast<TOutputType*>(BaseOutput))
```

<a id="sym-1412033"></a>

## Chaos::FSimCallbackInput::Release_Internal

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 738 · function

```
void Chaos::FSimCallbackInput::Release_Internal(ISimCallbackObject & CallbackObj)
```

AST · строки 738–746

```
741 Вызывает ensure(NumSteps)
742 Если (--NumSteps == 0)
744   Вызывает CallbackObj.FreeInputData_Internal(this)
```

<a id="sym-1412034"></a>

## Chaos::FSimCallbackOutputHandle::Free_External

Source/Runtime/Experimental/Chaos/Public/Chaos/SimCallbackObject.h, строка 748 · function

```
void Chaos::FSimCallbackOutputHandle::Free_External()
```

AST · строки 748–754

```
750 Если (SimCallbackOutput)
752   Вызывает SimCallbackObject->FreeOutputData_External(SimCallbackOutput)
```

<a id="sym-1412035"></a>

## Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 22 · function

```
Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles()
```

AST · строки 22–27

```
23 Инициализирует — : TParticles<T, d>()
25 Вызывает TArrayCollection::AddArray(&MR)
26 Вызывает TArrayCollection::AddArray(&MGeometry)
```

<a id="sym-1412036"></a>

## Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 28 · prototype

```
Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles(const TSimpleGeometryParticles<T,d> & Other)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412037"></a>

## Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 29 · function

```
Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles(TSimpleGeometryParticles<T,d> && Other)
```

AST · строки 29–36

```
30 Инициализирует — : TParticles<T, d>(MoveTemp(Other)) , MR(MoveTemp(Other.MR)) , MGeometry(MoveTemp(Other.MGeometry))
34 Вызывает TArrayCollection::AddArray(&MR)
35 Вызывает TArrayCollection::AddArray(&MGeometry)
```

<a id="sym-1412038"></a>

## Chaos::TSimpleGeometryParticles::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 37 · prototype

```
TSimpleGeometryParticles & Chaos::TSimpleGeometryParticles::operator =(const TSimpleGeometryParticles<T,d> & Other)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412039"></a>

## Chaos::TSimpleGeometryParticles::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 38 · prototype

```
TSimpleGeometryParticles & Chaos::TSimpleGeometryParticles::operator =(TSimpleGeometryParticles<T,d> && Other)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412040"></a>

## Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 40 · function

```
Chaos::TSimpleGeometryParticles::TSimpleGeometryParticles(TParticles<T,d> && Other)
```

AST · строки 40–45

```
41 Инициализирует — : TParticles<T, d>(MoveTemp(Other))
43 Вызывает TArrayCollection::AddArray(&MR)
44 Вызывает TArrayCollection::AddArray(&MGeometry)
```

<a id="sym-1412041"></a>

## Chaos::TSimpleGeometryParticles::~TSimpleGeometryParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 47 · function

```
Chaos::TSimpleGeometryParticles::~TSimpleGeometryParticles()
```

AST · строки 47–48

```
48 Пустое тело функции.
```

<a id="sym-1412042"></a>

## Chaos::TSimpleGeometryParticles::R

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 51 · function

```
const TRotation<T,d> Chaos::TSimpleGeometryParticles::R(const int32 Index) const
```

AST · строки 51–51

```
51 Возвращает TRotation<T, d>(MR[Index])
```

<a id="sym-1412043"></a>

## Chaos::TSimpleGeometryParticles::R

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 53 · function

```
TRotation<T,d> Chaos::TSimpleGeometryParticles::R(const int32 Index)
```

Возвращает результат индексирования MR значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MR.

AST · строки 53–53

```
53 Возвращает MR[Index]
```

<a id="sym-1412044"></a>

## Chaos::TSimpleGeometryParticles::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 54 · function

```
const TRotation<T,d> Chaos::TSimpleGeometryParticles::GetR(const int32 Index) const
```

AST · строки 54–54

```
54 Возвращает TRotation<T, d>(MR[Index])
```

<a id="sym-1412045"></a>

## Chaos::TSimpleGeometryParticles::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 55 · function

```
void Chaos::TSimpleGeometryParticles::SetR(const int32 Index,const TRotation<T,d> & InR)
```

AST · строки 55–55

```
55 Записывает в MR[Index] значение TRotation<FRealSingle, d>(InR)
```

<a id="sym-1412046"></a>

## Chaos::TSimpleGeometryParticles::GetRf

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 56 · function

```
const TRotation<FRealSingle,d> Chaos::TSimpleGeometryParticles::GetRf(const int32 Index) const
```

Возвращает результат индексирования MR значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MR.

AST · строки 56–56

```
56 Возвращает MR[Index]
```

<a id="sym-1412047"></a>

## Chaos::TSimpleGeometryParticles::SetRf

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 57 · function

```
void Chaos::TSimpleGeometryParticles::SetRf(const int32 Index,const TRotation<FRealSingle,d> & InR)
```

AST · строки 57–57

```
57 Записывает в MR[Index] значение InR
```

<a id="sym-1412048"></a>

## Chaos::TSimpleGeometryParticles::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 58 · function

```
const TArrayCollectionArray<TRotation<FRealSingle,d>> & Chaos::TSimpleGeometryParticles::GetR() const
```

Границы Ctags · строки 58–58

```
58 Возвращает MR
```

<a id="sym-1412049"></a>

## Chaos::TSimpleGeometryParticles::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 59 · function

```
TArrayCollectionArray<TRotation<FRealSingle,d>> & Chaos::TSimpleGeometryParticles::GetR()
```

Границы Ctags · строки 59–59

```
59 Возвращает MR
```

<a id="sym-1412050"></a>

## Chaos::TSimpleGeometryParticles::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 61 · function

```
const FImplicitObjectPtr & Chaos::TSimpleGeometryParticles::GetGeometry(const int32 Index) const
```

Возвращает результат индексирования MGeometry значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MGeometry.

Границы Ctags · строки 61–61

```
61 Возвращает MGeometry[Index]
```

<a id="sym-1412051"></a>

## Chaos::TSimpleGeometryParticles::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 62 · function

```
void Chaos::TSimpleGeometryParticles::SetGeometry(const int32 Index,const FImplicitObjectPtr & InGeometry)
```

Передаёт управление SetGeometryImpl с аргументами Index, InGeometry. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает SetGeometryImpl(Index, InGeometry)
```

<a id="sym-1412052"></a>

## Chaos::TSimpleGeometryParticles::GetAllGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 67 · function

```
const TArray<FImplicitObjectPtr> & Chaos::TSimpleGeometryParticles::GetAllGeometry() const
```

Границы Ctags · строки 67–67

```
67 Возвращает MGeometry
```

<a id="sym-1412053"></a>

## Chaos::TSimpleGeometryParticles::AllR

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 68 · function

```
TArray<TRotation<FRealSingle,d>> & Chaos::TSimpleGeometryParticles::AllR()
```

Границы Ctags · строки 68–68

```
68 Возвращает MR
```

<a id="sym-1412054"></a>

## Chaos::TSimpleGeometryParticles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 70 · function

```
void Chaos::TSimpleGeometryParticles::Serialize(FChaosArchive & Ar)
```

AST · строки 70–118

```
72 Вызывает TParticles<T, d>::Serialize(Ar)
74 Вызывает Ar.UsingCustomVersion(FFortniteValkyrieBranchObjectVersion::GUID)
75 Если (Ar.CustomVer(FFortniteValkyrieBranchObjectVersion::GUID) < FFortniteValkyrieBranchObjectVersion::RefCountedOImplicitObjects)
77   Объявляет — TArrayCollectionArray<TSerializablePtr<FImplicitObject>> LGeometry;
78   Объявляет — TArrayCollectionArray<TUniquePtr<Chaos::FImplicitObject>> LDynamicGeometry;
79   Операция — Ar << LGeometry << LDynamicGeometry
81   Если (Ar.IsLoading())
83     Вызывает MGeometry.SetNumUninitialized(LGeometry.Num())
84     Объявляет — uint32 ImplicitIndex = 0;
85     Перебор — for(const TSerializablePtr<FImplicitObject>& ImplicitObjectPtr : LGeometry)
87       Записывает в MGeometry[ImplicitIndex++] значение ImplicitObjectPtr->CopyGeometry()
91 Иначе
93   Операция — Ar << MGeometry
96 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
97 Если (Ar.CustomVer(FUE5ReleaseStreamObjectVersion::GUID) >= FUE5ReleaseStreamObjectVersion::SinglePrecisonParticleDataPT)
99   Операция — Ar << MR
101 Иначе
103   Объявляет — TArrayCollectionArray<TRotation<FReal, d>> RDouble;
104   Вызывает RDouble.Resize(MR.Num())
105   Цикл — for (int32 Index = 0; Index < MR.Num(); ++Index)
107     Записывает в RDouble[Index] значение TRotation<FReal, d >(MR[Index])
110   Операция — Ar << RDouble
112   Вызывает MR.Resize(RDouble.Num())
113   Цикл — for (int32 Index = 0; Index < RDouble.Num(); ++Index)
115     Записывает в MR[Index] значение TRotation<FRealSingle, d >(RDouble[Index])
```

<a id="sym-1412055"></a>

## Chaos::TSimpleGeometryParticles::SetGeometryImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 121 · function

```
void Chaos::TSimpleGeometryParticles::SetGeometryImpl(const int32 Index,const FImplicitObjectPtr & InGeometry)
```

AST · строки 121–124

```
123 Записывает в MGeometry[Index] значение InGeometry
```

<a id="sym-1412056"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/SimpleGeometryParticles.h, строка 134 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TSimpleGeometryParticles<T,d> & Particles)
```

Границы Ctags · строки 134–138

```
136 Вызывает Particles.Serialize(Ar)
137 Возвращает Ar
```

<a id="sym-1412057"></a>

## Chaos::LineSimplexFindOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 9 · function

```
TVector<T,d> Chaos::LineSimplexFindOrigin(const TVector<T,d> * Simplex,int32 * Idxs,int32 & NumVerts,T * OutBarycentric)
```

AST · строки 9–42

```
11 Объявляет — const TVector<T, d>& X0 = Simplex[Idxs[0]];
12 Объявляет — const TVector<T, d>& X1 = Simplex[Idxs[1]];
13 Объявляет — const TVector<T, d> X0ToX1 = X1 - X0;
17 Объявляет — const TVector<T, d> X0ToOrigin = -X0;
18 Объявляет — const T Dot = TVector<T, d>::DotProduct(X0ToOrigin, X0ToX1);
20 Если (Dot <= 0)
22   Записывает в NumVerts значение 1
23   Записывает в OutBarycentric[Idxs[0]] значение 1
24   Возвращает X0
27 Объявляет — const T X0ToX1Squared = X0ToX1.SizeSquared();
29 Если (X0ToX1Squared <= Dot || X0ToX1Squared <= std::numeric_limits<T>::min())
31   Записывает в NumVerts значение 1
32   Записывает в Idxs[0] значение Idxs[1]
33   Записывает в OutBarycentric[Idxs[1]] значение 1
34   Возвращает X1
37 Объявляет — const T Ratio = FMath::Clamp(Dot / X0ToX1Squared, T(0), T(1));
38 Объявляет — const TVector<T, d> Closest = Ratio * (X0ToX1)+X0;
39 Записывает в OutBarycentric[Idxs[0]] значение 1 - Ratio
40 Записывает в OutBarycentric[Idxs[1]] значение Ratio
41 Возвращает Closest
```

<a id="sym-1412058"></a>

## Chaos::LineSimplexFindOrigin2

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 45 · function

```
TVec3<T> Chaos::LineSimplexFindOrigin2(TVec3<T> * Simplex,int32 & NumVerts,T * OutBarycentric,TVec3<T> * A,TVec3<T> * B)
```

AST · строки 45–80

```
47 Объявляет — const TVec3<T>& X0 = Simplex[0];
48 Объявляет — const TVec3<T>& X1 = Simplex[1];
49 Объявляет — const TVec3<T> X0ToX1 = X1 - X0;
53 Объявляет — const TVec3<T> X0ToOrigin = -X0;
54 Объявляет — const T Dot = TVec3<T>::DotProduct(X0ToOrigin, X0ToX1);
56 Если (Dot <= 0)
58   Записывает в NumVerts значение 1
59   Записывает в OutBarycentric[0] значение 1
60   Возвращает X0
63 Объявляет — const T X0ToX1Squared = X0ToX1.SizeSquared();
65 Если (X0ToX1Squared <= Dot || X0ToX1Squared <= std::numeric_limits<T>::min())
67   Записывает в NumVerts значение 1
68   Записывает в OutBarycentric[0] значение 1
69   Записывает в Simplex[0] значение Simplex[1]
70   Записывает в A[0] значение A[1]
71   Записывает в B[0] значение B[1]
72   Возвращает X1
75 Объявляет — const T Ratio = FMath::Clamp(Dot / X0ToX1Squared, T(0), T(1));
76 Объявляет — const TVec3<T> Closest = Ratio * (X0ToX1)+X0;
77 Записывает в OutBarycentric[0] значение 1 - Ratio
78 Записывает в OutBarycentric[1] значение Ratio
79 Возвращает Closest
```

<a id="sym-1412059"></a>

## Chaos::FSimplex::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 87 · function

```
int32 Chaos::FSimplex::operator [](int32 Idx) const
```

Возвращает результат индексирования Idxs значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Idxs.

AST · строки 87–87

```
87 Возвращает Idxs[Idx]
```

<a id="sym-1412060"></a>

## Chaos::FSimplex::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 88 · function

```
int32 & Chaos::FSimplex::operator [](int32 Idx)
```

Возвращает результат индексирования Idxs значением Idx. Проверка допустимости индекса внутри оператора [] зависит от типа Idxs.

Границы Ctags · строки 88–88

```
88 Возвращает Idxs[Idx]
```

<a id="sym-1412061"></a>

## Chaos::FSimplex::FSimplex

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 90 · function

```
Chaos::FSimplex::FSimplex(std::initializer_list<int32> InIdxs={})
```

Границы Ctags · строки 90–103

```
93 Вызывает check(NumVerts <= 4)
94 Объявляет — int32 i = 0;
95 Перебор — for (int32 Idx : InIdxs)
97   Записывает в Idxs[i++] значение Idx
99 Цикл с условием — while (i < 4)
101   Записывает в Idxs[i++] значение 0
```

<a id="sym-1412062"></a>

## Chaos::SignMatch

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 107 · function

```
bool Chaos::SignMatch(T A,T B)
```

AST · строки 107–110

```
109 Возвращает (A > 0 && B > 0) || (A < 0 && B < 0)
```

<a id="sym-1412063"></a>

## Chaos::TriangleSimplexFindOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 113 · function

```
TVec3<T> Chaos::TriangleSimplexFindOrigin(const TVec3<T> * Simplex,FSimplex & Idxs,T * OutBarycentric)
```

AST · строки 113–261

```
121 Объявляет — const int32 Idx0 = Idxs[0];
122 Объявляет — const int32 Idx1 = Idxs[1];
123 Объявляет — const int32 Idx2 = Idxs[2];
125 Объявляет — const TVec3<T>& X0 = Simplex[Idx0];
126 Объявляет — const TVec3<T>& X1 = Simplex[Idx1];
127 Объявляет — const TVec3<T>& X2 = Simplex[Idx2];
129 Объявляет — const TVec3<T> X0ToX1 = X1 - X0;
130 Объявляет — const TVec3<T> X0ToX2 = X2 - X0;
131 Объявляет — const TVec3<T> TriNormal = TVec3<T>::CrossProduct(X0ToX1, X0ToX2);
137 Объявляет — const T TriNormal2 = TriNormal.SizeSquared();
138 Объявляет — const T Eps2 = (X0*std::numeric_limits<T>::min()).SizeSquared();
139 Если (Eps2 >= TriNormal2)
142   Записывает в Idxs.NumVerts значение 2
143   Возвращает LineSimplexFindOrigin(Simplex, Idxs.Idxs, Idxs.NumVerts, OutBarycentric)
146 Объявляет — const TVec3<T> TriNormalOverSize2 = TriNormal / TriNormal2;
147 Объявляет — const T SignedDistance = TVec3<T>::DotProduct(X0, TriNormalOverSize2);
148 Объявляет — const TVec3<T> ProjectedOrigin = TriNormal * SignedDistance;
160 Объявляет — T DetM = 0;
161 Объявляет — int32 BestAxisU = INDEX_NONE;
162 Объявляет — int32 BestAxisV = 0;
165 Объявляет — T MaxAbsDetM = 0;
166 Объявляет — int32 AxisU = 1;
167 Объявляет — int32 AxisV = 2;
168 Цикл — for (int32 CurAxis = 0; CurAxis < 3; ++CurAxis)
170   Объявляет — T TmpDetM = X1[AxisU] * X2[AxisV] - X2[AxisU] * X1[AxisV] + X2[AxisU] * X0[AxisV] - X0[AxisU] * X2[AxisV] + X0[AxisU] * X1[AxisV] - X1[AxisU] * X0[AxisV];
173   Объявляет — const T AbsDetM = FMath::Abs(TmpDetM);
174   Если (BestAxisU == INDEX_NONE || AbsDetM > MaxAbsDetM)
176     Записывает в MaxAbsDetM значение AbsDetM
177     Записывает в DetM значение TmpDetM
178     Записывает в BestAxisU значение AxisU
179     Записывает в BestAxisV значение AxisV
181   Записывает в AxisU значение AxisV
182   Записывает в AxisV значение CurAxis
196 Объявляет — const TVec3<T>& P0 = ProjectedOrigin;
197 Объявляет — const TVec3<T> P0ToX0 = X0 - P0;
198 Объявляет — const TVec3<T> P0ToX1 = X1 - P0;
199 Объявляет — const TVec3<T> P0ToX2 = X2 - P0;
201 Объявляет — const T Cofactors[3] = { P0ToX1[BestAxisU] * P0ToX2[BestAxisV] - P0ToX2[BestAxisU] * P0ToX1[BestAxisV], -P0ToX0[BestAxisU] * P0ToX2[BestAxisV] + P0ToX2[BestAxisU] * P0ToX0[BestAxisV], P0ToX0[BestAxisU] * P0ToX1[BestAxisV] - P0ToX1[BestAxisU] * P0ToX0[BestAxisV] };
207 Объявляет — bool bSignMatch[3];
208 Объявляет — FSimplex SubSimplices[3] = { {Idx1,Idx2}, {Idx0,Idx2}, {Idx0,Idx1} };
209 Объявляет — TVec3<T> ClosestPointSub[3];
210 Объявляет — T SubBarycentric[3][4];
211 Объявляет — int32 ClosestSubIdx = INDEX_NONE;
212 Объявляет — T MinSubDist2 = 0;
213 Объявляет — bool bInside = true;
214 Цикл — for (int32 Idx = 0; Idx < 3; ++Idx)
216   Записывает в bSignMatch[Idx] значение SignMatch(DetM, Cofactors[Idx])
217   Если (!bSignMatch[Idx])
219     Записывает в bInside значение false
220     Записывает в ClosestPointSub[Idx] значение LineSimplexFindOrigin(Simplex, SubSimplices[Idx].Idxs, SubSimplices[Idx].NumVerts, SubBarycentric[Idx])
222     Объявляет — const T Dist2 = ClosestPointSub[Idx].SizeSquared();
223     Если (ClosestSubIdx == INDEX_NONE || Dist2 < MinSubDist2)
225       Записывает в MinSubDist2 значение Dist2
226       Записывает в ClosestSubIdx значение Idx
231 Если (bInside)
234   Объявляет — const T InvDetM = 1 / DetM;
235   Объявляет — T Lambda0 = Cofactors[0] * InvDetM;
236   Объявляет — T Lambda1 = Cofactors[1] * InvDetM;
238   Объявляет — T Lambda2 = Cofactors[2] * InvDetM;
239   Записывает в OutBarycentric[Idx0] значение Lambda0
240   Записывает в OutBarycentric[Idx1] значение Lambda1
241   Записывает в OutBarycentric[Idx2] значение Lambda2
248   Возвращает ProjectedOrigin
250 Иначе
252   Вызывает check(Idx0 >= 0 && Idx0 < 4)
253   Вызывает check(Idx1 >= 0 && Idx1 < 4)
254   Вызывает check(Idx2 >= 0 && Idx2 < 4)
255   Записывает в Idxs значение SubSimplices[ClosestSubIdx]
256   Записывает в OutBarycentric[Idx0] значение SubBarycentric[ClosestSubIdx][Idx0]
257   Записывает в OutBarycentric[Idx1] значение SubBarycentric[ClosestSubIdx][Idx1]
258   Записывает в OutBarycentric[Idx2] значение SubBarycentric[ClosestSubIdx][Idx2]
259   Возвращает ClosestPointSub[ClosestSubIdx]
```

<a id="sym-1412064"></a>

## Chaos::TriangleSimplexFindOrigin2

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 264 · function

```
TVec3<T> Chaos::TriangleSimplexFindOrigin2(TVec3<T> * Simplex,int32 & NumVerts,T * OutBarycentric,TVec3<T> * As,TVec3<T> * Bs)
```

AST · строки 264–425

```
266 Объявляет — const TVec3<T>& A = Simplex[0];
267 Объявляет — const TVec3<T>& B = Simplex[1];
268 Объявляет — const TVec3<T>& C = Simplex[2];
271 Объявляет — const TVec3<T> AB = B - A;
272 Объявляет — const TVec3<T> AC = C - A;
273 Объявляет — const TVec3<T> AO = -A;
275 Объявляет — const T d1 = TVec3<T>::DotProduct(AB, AO);
276 Объявляет — const T d2 = TVec3<T>::DotProduct(AC, AO);
278 Объявляет — const bool bIsD1LEZero = (d1 <= T(0));
279 Объявляет — const bool bIsD2LEZero = (d2 <= T(0));
280 Объявляет — const bool bIsA = bIsD1LEZero && bIsD2LEZero;
281 Если (bIsA)
283   Записывает в NumVerts значение 1
284   Записывает в OutBarycentric[0] значение T(1)
285   Возвращает A
289 Объявляет — const TVec3<T> BO = -B;
290 Объявляет — const T d3 = TVec3<T>::DotProduct(AB, BO);
291 Объявляет — const T d4 = TVec3<T>::DotProduct(AC, BO);
293 Объявляет — const bool bIsD3GEZero = (d3 >= T(0));
294 Объявляет — const bool bIsD3GED4 = (d3 >= d4);
295 Объявляет — const bool bIsB = bIsD3GEZero && bIsD3GED4;
296 Если (bIsB)
298   Записывает в NumVerts значение 1
299   Записывает в OutBarycentric[0] значение T(1)
300   Записывает в Simplex[0] значение B
301   Записывает в As[0] значение As[1]
302   Записывает в Bs[0] значение Bs[1]
303   Возвращает B
307 Объявляет — const T d1d4 = d1 * d4;
308 Объявляет — const T vc = d1d4 - d2 * d3;
309 Объявляет — const T NormalizationDenominatorAB = d1 - d3;
311 Объявляет — const bool bIsZeroGEvc = (vc <= T(0));
312 Объявляет — const bool bIsD1GEZero = (d1 >= T(0));
313 Объявляет — const bool bIsZeroGED3 = (d3 <= T(0));
314 Объявляет — const bool bIsNDABGTZero = (NormalizationDenominatorAB > T(0));
315 Объявляет — const bool bIsAB = bIsZeroGEvc && bIsD1GEZero && bIsZeroGED3 && bIsNDABGTZero;
317 Если (bIsAB)
319   Записывает в NumVerts значение 2
320   Объявляет — const T V = d1 / NormalizationDenominatorAB;
321   Объявляет — const T OneMinusV = T(1) - V;
322   Записывает в OutBarycentric[0] значение OneMinusV
323   Записывает в OutBarycentric[1] значение V
324   Возвращает A + V * AB
328 Объявляет — const TVec3<T> CO = -C;
329 Объявляет — const T d5 = TVec3<T>::DotProduct(AB, CO);
330 Объявляет — const T d6 = TVec3<T>::DotProduct(AC, CO);
331 Объявляет — const bool bIsD6GEZero = (d6 >= T(0));
332 Объявляет — const bool bIsD6GED5 = (d6 >= d5);
333 Объявляет — const bool bIsC = bIsD6GEZero && bIsD6GED5;
334 Если (bIsC)
336   Записывает в NumVerts значение 1
337   Записывает в OutBarycentric[0] значение T(1)
338   Записывает в Simplex[0] значение C
339   Записывает в As[0] значение As[2]
340   Записывает в Bs[0] значение Bs[2]
341   Возвращает C
345 Объявляет — const T d5d2 = d5 * d2;
346 Объявляет — const T vb = d5d2 - d1 * d6;
347 Объявляет — const T NormalizationDenominatorAC = d2 - d6;
349 Объявляет — const bool bIsZeroGEvb = (vb <= T(0));
350 Объявляет — const bool bIsD2GEZero = (d2 >= T(0));
351 Объявляет — const bool bIsZeroGED6 = (d6 <= T(0));
352 Объявляет — const bool bIsNDACGTZero = (NormalizationDenominatorAC > T(0));
353 Объявляет — const bool bIsAC = bIsZeroGEvb && bIsD2GEZero && bIsZeroGED6 && bIsNDACGTZero;
354 Если (bIsAC)
356   Объявляет — const T W = d2 / NormalizationDenominatorAC;
357   Объявляет — const T OneMinusW = T(1) - W;
358   Записывает в NumVerts значение 2
359   Записывает в OutBarycentric[0] значение OneMinusW
360   Записывает в OutBarycentric[1] значение W
361   Записывает в Simplex[1] значение C
362   Записывает в As[1] значение As[2]
363   Записывает в Bs[1] значение Bs[2]
364   Возвращает A + W * AC
368 Объявляет — const T d3d6 = d3 * d6;
369 Объявляет — const T va = d3d6 - d5 * d4;
370 Объявляет — const T d4MinusD3 = d4 - d3;
371 Объявляет — const T d5MinusD6 = d5 - d6;
372 Объявляет — const T NormalizationDenominatorBC = d4MinusD3 + d5MinusD6;
374 Объявляет — const bool bIsZeroGEva = (va <= T(0));
375 Объявляет — const bool bIsD4MinusD3GEZero = (d4MinusD3 >= T(0));
376 Объявляет — const bool bIsD5MinusD6GEZero = (d5MinusD6 >= T(0));
377 Объявляет — const bool bIsNDBCGTZero = (NormalizationDenominatorBC > T(0));
378 Объявляет — const bool bIsBC = bIsZeroGEva && bIsD4MinusD3GEZero && bIsD5MinusD6GEZero && bIsNDBCGTZero;
379 Если (bIsBC)
381   Объявляет — const T W = d4MinusD3 / NormalizationDenominatorBC;
382   Объявляет — const T OneMinusW = T(1) - W;
383   Записывает в NumVerts значение 2
384   Записывает в OutBarycentric[0] значение OneMinusW
385   Записывает в OutBarycentric[1] значение W
386   Объявляет — const TVec3<T> CMinusB = C - B;
387   Объявляет — const TVec3<T> Result = B + W * CMinusB;
388   Записывает в Simplex[0] значение B
389   Записывает в Simplex[1] значение C
390   Записывает в As[0] значение As[1]
391   Записывает в Bs[0] значение Bs[1]
392   Записывает в As[1] значение As[2]
393   Записывает в Bs[1] значение Bs[2]
394   Возвращает Result
398 Объявляет — const T denom = T(1) / (va + vb + vc);
399 Объявляет — const T U = va * denom;
400 Объявляет — const T V = vb * denom;
401 Объявляет — const T W = vc * denom;
402 Записывает в NumVerts значение 3
403 Записывает в OutBarycentric[0] значение U
404 Записывает в OutBarycentric[1] значение V
405 Записывает в OutBarycentric[2] значение W
413 Объявляет — const TVec3<T> TriNormal = TVec3<T>::CrossProduct(AB, AC);
414 Объявляет — const T TriNormal2 = TVec3<T>::DotProduct(TriNormal, TriNormal);
415 Если (TriNormal2 > std::numeric_limits<T>::min())
417   Объявляет — const TVec3<T> TriNormalOverSize2 = TriNormal / TriNormal2;
418   Объявляет — const T SignedDistance = TVec3<T>::DotProduct(A, TriNormalOverSize2);
419   Возвращает TriNormal * SignedDistance
424 Возвращает FVec3(0)
```

<a id="sym-1412065"></a>

## Chaos::TetrahedronSimplexFindOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 428 · function

```
TVec3<T> Chaos::TetrahedronSimplexFindOrigin(const TVec3<T> * Simplex,FSimplex & Idxs,T * OutBarycentric)
```

AST · строки 428–498

```
430 Объявляет — const int32 Idx0 = Idxs[0];
431 Объявляет — const int32 Idx1 = Idxs[1];
432 Объявляет — const int32 Idx2 = Idxs[2];
433 Объявляет — const int32 Idx3 = Idxs[3];
435 Объявляет — const TVec3<T>& X0 = Simplex[Idx0];
436 Объявляет — const TVec3<T>& X1 = Simplex[Idx1];
437 Объявляет — const TVec3<T>& X2 = Simplex[Idx2];
438 Объявляет — const TVec3<T>& X3 = Simplex[Idx3];
448 Объявляет — T Cofactors[4];
449 Записывает в Cofactors[0] значение -TVec3<T>::DotProduct(X1, TVec3<T>::CrossProduct(X2, X3))
450 Записывает в Cofactors[1] значение TVec3<T>::DotProduct(X0, TVec3<T>::CrossProduct(X2, X3))
451 Записывает в Cofactors[2] значение -TVec3<T>::DotProduct(X0, TVec3<T>::CrossProduct(X1, X3))
452 Записывает в Cofactors[3] значение TVec3<T>::DotProduct(X0, TVec3<T>::CrossProduct(X1, X2))
453 Объявляет — T DetM = (Cofactors[0] + Cofactors[1]) + (Cofactors[2] + Cofactors[3]);
455 Объявляет — bool bSignMatch[4];
456 Объявляет — FSimplex SubIdxs[4] = { {1,2,3}, {0,2,3}, {0,1,3}, {0,1,2} };
457 Объявляет — TVec3<T> ClosestPointSub[4];
458 Объявляет — T SubBarycentric[4][4];
459 Объявляет — int32 ClosestTriangleIdx = INDEX_NONE;
460 Объявляет — T MinTriangleDist2 = 0;
462 Объявляет — bool bInside = true;
463 Цикл — for (int Idx = 0; Idx < 4; ++Idx)
465   Записывает в bSignMatch[Idx] значение SignMatch(DetM, Cofactors[Idx])
466   Если (!bSignMatch[Idx])
468     Записывает в bInside значение false
469     Записывает в ClosestPointSub[Idx] значение TriangleSimplexFindOrigin(Simplex, SubIdxs[Idx], SubBarycentric[Idx])
471     Объявляет — const T Dist2 = ClosestPointSub[Idx].SizeSquared();
472     Если (ClosestTriangleIdx == INDEX_NONE || Dist2 < MinTriangleDist2)
474       Записывает в MinTriangleDist2 значение Dist2
475       Записывает в ClosestTriangleIdx значение Idx
480 Если (bInside)
482   Записывает в OutBarycentric[Idx0] значение Cofactors[0] / DetM
483   Записывает в OutBarycentric[Idx1] значение Cofactors[1] / DetM
484   Записывает в OutBarycentric[Idx2] значение Cofactors[2] / DetM
485   Записывает в OutBarycentric[Idx3] значение Cofactors[3] / DetM
487   Возвращает TVec3<T>(0)
490 Записывает в Idxs значение SubIdxs[ClosestTriangleIdx]
492 Записывает в OutBarycentric[Idx0] значение SubBarycentric[ClosestTriangleIdx][Idx0]
493 Записывает в OutBarycentric[Idx1] значение SubBarycentric[ClosestTriangleIdx][Idx1]
494 Записывает в OutBarycentric[Idx2] значение SubBarycentric[ClosestTriangleIdx][Idx2]
495 Записывает в OutBarycentric[Idx3] значение SubBarycentric[ClosestTriangleIdx][Idx3]
497 Возвращает ClosestPointSub[ClosestTriangleIdx]
```

<a id="sym-1412066"></a>

## Chaos::TetrahedronSimplexFindOrigin2

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 501 · function

```
TVec3<T> Chaos::TetrahedronSimplexFindOrigin2(TVec3<T> * Simplex,int32 & NumVerts,T * OutBarycentric,TVec3<T> * A,TVec3<T> * B)
```

AST · строки 501–571

```
503 Объявляет — const TVec3<T>& X0 = Simplex[0];
504 Объявляет — const TVec3<T>& X1 = Simplex[1];
505 Объявляет — const TVec3<T>& X2 = Simplex[2];
506 Объявляет — const TVec3<T>& X3 = Simplex[3];
516 Объявляет — T Cofactors[4];
517 Записывает в Cofactors[0] значение -TVec3<T>::DotProduct(X1, TVec3<T>::CrossProduct(X2, X3))
518 Записывает в Cofactors[1] значение TVec3<T>::DotProduct(X0, TVec3<T>::CrossProduct(X2, X3))
519 Записывает в Cofactors[2] значение -TVec3<T>::DotProduct(X0, TVec3<T>::CrossProduct(X1, X3))
520 Записывает в Cofactors[3] значение TVec3<T>::DotProduct(X0, TVec3<T>::CrossProduct(X1, X2))
521 Объявляет — T DetM = (Cofactors[0] + Cofactors[1]) + (Cofactors[2] + Cofactors[3]);
523 Объявляет — bool bSignMatch[4];
524 Объявляет — int32 SubNumVerts[4] = { 3, 3, 3, 3 };
525 Объявляет — TVec3<T> SubSimplices[4][3] = { {Simplex[1], Simplex[2], Simplex[3]}, {Simplex[0], Simplex[2], Simplex[3]}, {Simplex[0], Simplex[1], Simplex[3]}, {Simplex[0], Simplex[1], Simplex[2]} };
526 Объявляет — TVec3<T> SubAs[4][3] = { {A[1], A[2], A[3]}, {A[0], A[2], A[3]}, {A[0], A[1], A[3]}, {A[0], A[1], A[2]} };
527 Объявляет — TVec3<T> SubBs[4][3] = { {B[1], B[2], B[3]}, {B[0], B[2], B[3]}, {B[0], B[1], B[3]}, {B[0], B[1], B[2]} };
528 Объявляет — TVec3<T> ClosestPointSub[4];
529 Объявляет — T SubBarycentric[4][4];
530 Объявляет — int32 ClosestTriangleIdx = INDEX_NONE;
531 Объявляет — T MinTriangleDist2 = 0;
533 Объявляет — bool bInside = true;
534 Цикл — for (int Idx = 0; Idx < 4; ++Idx)
536   Записывает в bSignMatch[Idx] значение SignMatch(DetM, Cofactors[Idx])
537   Если (!bSignMatch[Idx])
539     Записывает в bInside значение false
540     Записывает в ClosestPointSub[Idx] значение TriangleSimplexFindOrigin2(SubSimplices[Idx], SubNumVerts[Idx], SubBarycentric[Idx], SubAs[Idx], SubBs[Idx])
542     Объявляет — const T Dist2 = ClosestPointSub[Idx].SizeSquared();
543     Если (ClosestTriangleIdx == INDEX_NONE || Dist2 < MinTriangleDist2)
545       Записывает в MinTriangleDist2 значение Dist2
546       Записывает в ClosestTriangleIdx значение Idx
551 Если (bInside)
553   Записывает в OutBarycentric[0] значение Cofactors[0] / DetM
554   Записывает в OutBarycentric[1] значение Cofactors[1] / DetM
555   Записывает в OutBarycentric[2] значение Cofactors[2] / DetM
556   Записывает в OutBarycentric[3] значение Cofactors[3] / DetM
558   Возвращает TVec3<T>(0)
561 Записывает в NumVerts значение SubNumVerts[ClosestTriangleIdx]
562 Цикл — for (int i = 0; i < 3; i++)
564   Записывает в OutBarycentric[i] значение SubBarycentric[ClosestTriangleIdx][i]
565   Записывает в Simplex[i] значение SubSimplices[ClosestTriangleIdx][i]
566   Записывает в A[i] значение SubAs[ClosestTriangleIdx][i]
567   Записывает в B[i] значение SubBs[ClosestTriangleIdx][i]
570 Возвращает ClosestPointSub[ClosestTriangleIdx]
```

<a id="sym-1412067"></a>

## Chaos::ReorderGJKArray

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 574 · function

```
void Chaos::ReorderGJKArray(T * Data,FSimplex & Idxs)
```

AST · строки 574–584

```
576 Объявляет — const T D0 = Data[Idxs[0]];
577 Объявляет — const T D1 = Data[Idxs[1]];
578 Объявляет — const T D2 = Data[Idxs[2]];
579 Объявляет — const T D3 = Data[Idxs[3]];
580 Записывает в Data[0] значение D0
581 Записывает в Data[1] значение D1
582 Записывает в Data[2] значение D2
583 Записывает в Data[3] значение D3
```

<a id="sym-1412068"></a>

## Chaos::SimplexFindClosestToOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 587 · function

```
TVec3<T> Chaos::SimplexFindClosestToOrigin(TVec3<T> * Simplex,FSimplex & Idxs,T * OutBarycentric,TVec3<T> * A=nullptr,TVec3<T> * B=nullptr)
```

AST · строки 587–633

```
589 Объявляет — TVec3<T> ClosestPoint;
590 Выбор ветви — switch (Idxs.NumVerts)
592   Ветка 1
593     Записывает в OutBarycentric[Idxs[0]] значение 1
594     Записывает в ClosestPoint значение Simplex[Idxs[0]]
594     Выходит из ближайшего цикла или switch — break;
595   Ветка 2
597     Записывает в ClosestPoint значение LineSimplexFindOrigin(Simplex, Idxs.Idxs, Idxs.NumVerts, OutBarycentric)
598     Выходит из ближайшего цикла или switch — break;
600   Ветка 3
602     Записывает в ClosestPoint значение TriangleSimplexFindOrigin(Simplex, Idxs, OutBarycentric)
603     Выходит из ближайшего цикла или switch — break;
605   Ветка 4
607     Записывает в ClosestPoint значение TetrahedronSimplexFindOrigin(Simplex, Idxs, OutBarycentric)
608     Выходит из ближайшего цикла или switch — break;
610   Ветка default
611     Вызывает ensure(false)
612     Записывает в ClosestPoint значение TVec3<T>(0)
615 Вызывает ReorderGJKArray(Simplex, Idxs)
616 Вызывает ReorderGJKArray(OutBarycentric, Idxs)
617 Если (A)
619   Вызывает ReorderGJKArray(A, Idxs)
622 Если (B)
624   Вызывает ReorderGJKArray(B, Idxs)
627 Записывает в Idxs[0] значение 0
628 Записывает в Idxs[1] значение 1
629 Записывает в Idxs[2] значение 2
630 Записывает в Idxs[3] значение 3
632 Возвращает ClosestPoint
```

<a id="sym-1412069"></a>

## Chaos::SimplexFindClosestToOrigin2

Source/Runtime/Experimental/Chaos/Public/Chaos/Simplex.h, строка 636 · function

```
TVec3<T> Chaos::SimplexFindClosestToOrigin2(TVec3<T> * Simplex,int32 & NumVerts,T * OutBarycentric,TVec3<T> * A,TVec3<T> * B)
```

AST · строки 636–659

```
638 Выбор ветви — switch (NumVerts)
640   Ветка 1
641     Записывает в OutBarycentric[0] значение T(1)
642     Возвращает Simplex[0]
643   Ветка 2
645     Возвращает LineSimplexFindOrigin2(Simplex, NumVerts, OutBarycentric, A, B)
647   Ветка 3
649     Возвращает TriangleSimplexFindOrigin2(Simplex, NumVerts, OutBarycentric, A, B)
651   Ветка 4
653     Возвращает TetrahedronSimplexFindOrigin2(Simplex, NumVerts, OutBarycentric, A, B)
655   Ветка default
656     Вызывает ensure(false)
657     Возвращает TVec3<T>(0)
```

<a id="sym-1412070"></a>

## Chaos::VectorLineSimplexFindOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/SimplexVectorized.h, строка 12 · function

```
T Chaos::VectorLineSimplexFindOrigin(T * RESTRICT Simplex,int32 & RESTRICT NumVerts,T & RESTRICT OutBarycentric,T * RESTRICT A,T * RESTRICT B)
```

Границы Ctags · строки 12–62

```
14 Объявляет — const T& X0 = Simplex[0];
15 Объявляет — const T& X1 = Simplex[1];
16 Объявляет — const T X0ToX1 = VectorSubtract(X1, X0);
20 Объявляет — const T X0ToOrigin = VectorNegate(X0);
21 Объявляет — const T Dot = VectorDot3(X0ToOrigin, X0ToX1);
23 Объявляет — const T IsX0 = VectorCompareGE(TVectorZero<T>(), Dot);
25 Объявляет — constexpr T OutBarycentricIfX0OrX1 = TMakeVectorRegisterConstant<T>(1, 0, 0, 0);
26 Объявляет — const T X0ToX1Squared = VectorDot3(X0ToX1, X0ToX1);
27 Объявляет — const T DotBigger = VectorCompareGE(Dot, X0ToX1Squared);
29 Объявляет — const T MinLimt = TMakeVectorRegisterConstant<T>(std::numeric_limits<FRealSingle>::min() , std::numeric_limits<FRealSingle>::min(), std::numeric_limits<FRealSingle>::min(), std::numeric_limits<FRealSingle>::min());
30 Объявляет — const T X0ToX1SquaredSmall = VectorCompareGE(MinLimt, X0ToX1Squared);
31 Объявляет — const T IsX1 = VectorBitwiseOr(DotBigger, X0ToX1SquaredSmall);
33 Записывает в Simplex[0] значение VectorSelect(IsX1, Simplex[1], Simplex[0])
35 Если (CalculatExtraInformation)
37   Записывает в A[0] значение VectorSelect(IsX1, A[1], A[0])
38   Записывает в B[0] значение VectorSelect(IsX1, B[1], B[0])
41 Объявляет — T Ratio = VectorDivide(Dot, X0ToX1Squared);
43 Записывает в Ratio значение VectorMax(Ratio, TVectorZero<T>())
44 Записывает в Ratio значение VectorMin(Ratio, TMakeVectorRegisterConstant<T>(1, 1, 1, 1))
46 Объявляет — T Closest = VectorMultiplyAdd(Ratio, X0ToX1, X0);
48 Объявляет — const T OneMinusRatio = VectorSubtract(TMakeVectorRegisterConstant<T>(1, 1, 1, 1), Ratio);
49 Объявляет — const T OutBarycentricOtherwise = VectorUnpackLo(OneMinusRatio, Ratio);
51 Записывает в Closest значение VectorSelect(IsX0, X0, VectorSelect(IsX1, X1, Closest))
53 Объявляет — const T IsX0OrX1 = VectorBitwiseOr(IsX0, IsX1);
54 Записывает в NumVerts значение ::VectorMaskBits(IsX0OrX1) ? 1 : NumVerts
56 Если (CalculatExtraInformation)
58   Записывает в OutBarycentric значение VectorSelect(IsX0OrX1, OutBarycentricIfX0OrX1, OutBarycentricOtherwise)
61 Возвращает Closest
```

<a id="sym-1412071"></a>

## Chaos::TriangleSimplexFindOriginFast

Source/Runtime/Experimental/Chaos/Public/Chaos/SimplexVectorized.h, строка 67 · function

```
T Chaos::TriangleSimplexFindOriginFast(T * RESTRICT Simplex,int32 & RESTRICT NumVerts,T & RESTRICT OutBarycentric,T * RESTRICT As,T * RESTRICT Bs)
```

Границы Ctags · строки 67–276

```
69 Объявляет — const T& A = Simplex[0];
70 Объявляет — const T& B = Simplex[1];
71 Объявляет — const T& C = Simplex[2];
73 Объявляет — const T AB = VectorSubtract(B, A);
74 Объявляет — const T AC = VectorSubtract(C, A);
76 Объявляет — const T TriNormal = Private::VectorCrossNoFMA(AB, AC);
77 Объявляет — const T TriNormal2 = VectorDot3(TriNormal, TriNormal);
78 Объявляет — const T MinDouble = TMakeVectorRegisterConstant<T>(std::numeric_limits<float>::min(), std::numeric_limits<float>::min(), std::numeric_limits<float>::min(), std::numeric_limits<float>::min());
79 Объявляет — const T AMin = VectorMultiply(A, MinDouble);
80 Объявляет — const T Eps2 = VectorDot3(AMin, AMin);
81 Объявляет — const T Eps2GENormal2 = VectorCompareGE(Eps2, TriNormal2);
84 Если (::VectorMaskBits(Eps2GENormal2))
86   Записывает в NumVerts значение 2
87   Возвращает VectorLineSimplexFindOrigin<T, CalculatExtraInformation>(Simplex, NumVerts, OutBarycentric, As, Bs)
91 Объявляет — const T AO = VectorNegate(A);
93 Объявляет — const T d1 = VectorDot3(AB, AO);
94 Объявляет — const T d2 = VectorDot3(AC, AO);
96 Объявляет — const T IsD1SEZero = VectorCompareGE(TVectorZero<T>(), d1);
97 Объявляет — const T IsD2SEZero = VectorCompareGE(TVectorZero<T>(), d2);
98 Объявляет — const T IsA = VectorBitwiseAnd(IsD1SEZero, IsD2SEZero);
100 Если (::VectorMaskBits(IsA))
102   Записывает в NumVerts значение 1
103   Если (CalculatExtraInformation)
105     Записывает в OutBarycentric значение TMakeVectorRegisterConstant<T>(1, 0, 0, 0)
107   Возвращает A
111 Объявляет — const T BO = VectorNegate(B);
112 Объявляет — const T d3 = VectorDot3(AB, BO);
113 Объявляет — const T d4 = VectorDot3(AC, BO);
115 Объявляет — const T IsD3GEZero = VectorCompareGE(d3, TVectorZero<T>());
116 Объявляет — const T IsD3GED4 = VectorCompareGE(d3, d4);
117 Объявляет — const T IsB = VectorBitwiseAnd(IsD3GEZero, IsD3GED4);
119 Если (::VectorMaskBits(IsB))
121   Записывает в NumVerts значение 1
122   Если (CalculatExtraInformation)
124     Записывает в OutBarycentric значение TMakeVectorRegisterConstant<T>(1, 0, 0, 0)
126   Записывает в Simplex[0] значение Simplex[1]
127   Если (CalculatExtraInformation)
129     Записывает в As[0] значение As[1]
130     Записывает в Bs[0] значение Bs[1]
132   Возвращает B
136 Объявляет — const T d1d4 = VectorMultiply(d1, d4);
137 Объявляет — const T vc = VectorNegateMultiplyAdd(d3, d2, d1d4);
138 Объявляет — const T NormalizationDenominatorAB = VectorSubtract(d1, d3);
140 Объявляет — const T IsZeroGEvc = VectorCompareGE(TVectorZero<T>(), vc);
141 Объявляет — const T IsD1GEZero = VectorCompareGE(d1, TVectorZero<T>());
142 Объявляет — const T IsZeroGED3= VectorCompareGE(TVectorZero<T>(), d3);
143 Объявляет — const T IsNDABGTZero = VectorCompareGT(NormalizationDenominatorAB, TVectorZero<T>());
144 Объявляет — const T IsAB = VectorBitwiseAnd(VectorBitwiseAnd(IsZeroGEvc, IsD1GEZero), VectorBitwiseAnd(IsZeroGED3, IsNDABGTZero));
146 Если (::VectorMaskBits(IsAB))
148   Записывает в NumVerts значение 2
150   Объявляет — const T v = VectorDivide(d1, NormalizationDenominatorAB);
151   Объявляет — const T OneMinusV = VectorSubtract(TMakeVectorRegisterConstant<T>(1, 1, 1, 1), v);
153   Если (CalculatExtraInformation)
155     Записывает в OutBarycentric значение VectorUnpackLo(OneMinusV, v)
157   Возвращает VectorMultiplyAdd(v, AB, A)
161 Объявляет — const T CO = VectorNegate(C);
162 Объявляет — const T d5 = VectorDot3(AB, CO);
163 Объявляет — const T d6 = VectorDot3(AC, CO);
164 Объявляет — const T IsD6GEZero = VectorCompareGE(d6, TVectorZero<T>());
165 Объявляет — const T IsD6GED5 = VectorCompareGE(d6, d5);
166 Объявляет — const T IsC = VectorBitwiseAnd(IsD6GEZero, IsD6GED5);
168 Если (::VectorMaskBits(IsC))
170   Записывает в NumVerts значение 1
171   Если (CalculatExtraInformation)
173     Записывает в OutBarycentric значение TMakeVectorRegisterConstant<T>(1, 0, 0, 0)
176   Записывает в Simplex[0] значение Simplex[2]
177   Если (CalculatExtraInformation)
179     Записывает в As[0] значение As[2]
180     Записывает в Bs[0] значение Bs[2]
182   Возвращает C
186 Объявляет — const T d5d2 = VectorMultiply(d5, d2);
187 Объявляет — const T vb = VectorNegateMultiplyAdd(d1, d6, d5d2);
188 Объявляет — const T NormalizationDenominatorAC = VectorSubtract(d2, d6);
190 Объявляет — const T IsZeroGEvb = VectorCompareGE(TVectorZero<T>(), vb);
191 Объявляет — const T IsD2GEZero = VectorCompareGE(d2, TVectorZero<T>());
192 Объявляет — const T IsZeroGED6 = VectorCompareGE(TVectorZero<T>(), d6);
193 Объявляет — const T IsNDACGTZero = VectorCompareGT(NormalizationDenominatorAC, TVectorZero<T>());
194 Объявляет — const T IsAC = VectorBitwiseAnd(VectorBitwiseAnd(IsZeroGEvb, IsD2GEZero), VectorBitwiseAnd(IsZeroGED6, IsNDACGTZero));
196 Если (::VectorMaskBits(IsAC))
198   Объявляет — const T w = VectorDivide(d2, NormalizationDenominatorAC);
199   Записывает в NumVerts значение 2
200   Объявляет — const T OneMinusW = VectorSubtract(TMakeVectorRegisterConstant<T>(1, 1, 1, 1), w);
202   Если (CalculatExtraInformation)
204     Записывает в OutBarycentric значение VectorUnpackLo(OneMinusW, w)
206   Записывает в Simplex[1] значение Simplex[2]
207   Если (CalculatExtraInformation)
209     Записывает в As[1] значение As[2]
210     Записывает в Bs[1] значение Bs[2]
212   Возвращает VectorMultiplyAdd(w, AC, A)
216 Объявляет — const T d3d6 = VectorMultiply(d3, d6);
217 Объявляет — const T va = VectorNegateMultiplyAdd(d5, d4, d3d6);
218 Объявляет — const T d4MinusD3 = VectorSubtract(d4, d3);
219 Объявляет — const T d5MinusD6 = VectorSubtract(d5, d6);
220 Объявляет — const T NormalizationDenominatorBC = VectorAdd(d4MinusD3, d5MinusD6);
222 Объявляет — const T IsZeroGEva = VectorCompareGE(TVectorZero<T>(), va);
223 Объявляет — const T IsD4MinusD3GEZero = VectorCompareGE(d4MinusD3, TVectorZero<T>());
224 Объявляет — const T IsD5MinusD6GEZero = VectorCompareGE(d5MinusD6, TVectorZero<T>());
225 Объявляет — const T IsNDBCGTZero = VectorCompareGT(NormalizationDenominatorBC, TVectorZero<T>());
226 Объявляет — const T IsBC = VectorBitwiseAnd(VectorBitwiseAnd(IsZeroGEva, IsD4MinusD3GEZero), VectorBitwiseAnd(IsD5MinusD6GEZero, IsNDBCGTZero));
228 Если (::VectorMaskBits(IsBC))
230   Записывает в NumVerts значение 2
231   Объявляет — const T w = VectorDivide(d4MinusD3, NormalizationDenominatorBC);
232   Если (CalculatExtraInformation)
234     Объявляет — const T OneMinusW = VectorSubtract(TMakeVectorRegisterConstant<T>(1, 1, 1, 1), w);
236     Записывает в OutBarycentric значение VectorUnpackLo(OneMinusW, w)
238   Объявляет — const T CMinusB = VectorSubtract(C, B);
239   Объявляет — const T Result = VectorMultiplyAdd(w, CMinusB, B);
240   Записывает в Simplex[0] значение Simplex[1]
241   Записывает в Simplex[1] значение Simplex[2]
242   Если (CalculatExtraInformation)
244     Записывает в As[0] значение As[1]
245     Записывает в Bs[0] значение Bs[1]
246     Записывает в As[1] значение As[2]
247     Записывает в Bs[1] значение Bs[2]
249   Возвращает Result
253 Объявляет — const T denom = VectorDivide(VectorOne(), VectorAdd(va, VectorAdd(vb, vc)));
254 Объявляет — T v = VectorMultiply(vb, denom);
255 Объявляет — T w = VectorMultiply(vc, denom);
256 Записывает в NumVerts значение 3
258 Если (CalculatExtraInformation)
260   Объявляет — const T OneMinusVMinusW = VectorSubtract(VectorSubtract(TMakeVectorRegisterConstant<T>(1, 1, 1, 1), v), w);
262   Объявляет — const T OneMinusVMinusW_W = VectorUnpackLo(OneMinusVMinusW, w);
264   Записывает в OutBarycentric значение VectorUnpackLo(OneMinusVMinusW_W, v)
273 Объявляет — const T TriNormalOverSize2 = VectorDivide(TriNormal, TriNormal2);
274 Объявляет — const T SignedDistance = VectorDot3(T(A), TriNormalOverSize2);
275 Возвращает VectorMultiply(TriNormal, SignedDistance)
```

<a id="sym-1412072"></a>

## Chaos::VectorSignMatch

Source/Runtime/Experimental/Chaos/Public/Chaos/SimplexVectorized.h, строка 279 · function

```
bool Chaos::VectorSignMatch(T A,T B)
```

AST · строки 279–288

```
281 Объявляет — T OneIsZero = VectorMultiply(A, B);
282 Записывает в OneIsZero значение ::VectorCompareEQ(OneIsZero, TVectorZero<T>())
284 Объявляет — const bool IsZero = static_cast<bool>(::VectorMaskBits(OneIsZero));
285 Объявляет — const int32 MaskA = ::VectorMaskBits(A);
286 Объявляет — const int32 MaskB = ::VectorMaskBits(B);
287 Возвращает (MaskA == MaskB) && !IsZero
```

<a id="sym-1412073"></a>

## Chaos::VectorTetrahedronSimplexFindOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/SimplexVectorized.h, строка 291 · function

```
T Chaos::VectorTetrahedronSimplexFindOrigin(T * RESTRICT Simplex,int32 & RESTRICT NumVerts,T & RESTRICT OutBarycentric,T * RESTRICT A,T * RESTRICT B)
```

Границы Ctags · строки 291–400

```
293 Объявляет — const T& X0 = Simplex[0];
294 Объявляет — const T& X1 = Simplex[1];
295 Объявляет — const T& X2 = Simplex[2];
296 Объявляет — const T& X3 = Simplex[3];
306 Объявляет — T Cofactors[4];
307 Записывает в Cofactors[0] значение VectorNegate(VectorDot3(X1, Private::VectorCrossNoFMA(X2, X3)))
308 Записывает в Cofactors[1] значение VectorDot3(X0, Private::VectorCrossNoFMA(X2, X3))
309 Записывает в Cofactors[2] значение VectorNegate(VectorDot3(X0, Private::VectorCrossNoFMA(X1, X3)))
310 Записывает в Cofactors[3] значение VectorDot3(X0, Private::VectorCrossNoFMA(X1, X2))
311 Объявляет — T DetM = VectorAdd(VectorAdd(Cofactors[0], Cofactors[1]), VectorAdd(Cofactors[2], Cofactors[3]));
313 Объявляет — bool bSignMatch[4];
315 Объявляет — int32 SubNumVerts[4] = { 3, 3, 3, 3};
316 Объявляет — T SubSimplices[4][3] = { {Simplex[1], Simplex[2], Simplex[3]}, {Simplex[0], Simplex[2], Simplex[3]}, {Simplex[0], Simplex[1], Simplex[3]}, {Simplex[0], Simplex[1], Simplex[2]} };
317 Объявляет — T SubAs[4][3];
318 Объявляет — T SubBs[4][3];
319 Если (CalculatExtraInformation)
323   Записывает в SubAs[0][0] значение A[1]
323   Записывает в SubAs[0][1] значение A[2]
323   Записывает в SubAs[0][2] значение A[3]
324   Записывает в SubAs[1][0] значение A[0]
324   Записывает в SubAs[1][1] значение A[2]
324   Записывает в SubAs[1][2] значение A[3]
325   Записывает в SubAs[2][0] значение A[0]
325   Записывает в SubAs[2][1] значение A[1]
325   Записывает в SubAs[2][2] значение A[3]
326   Записывает в SubAs[3][0] значение A[0]
326   Записывает в SubAs[3][1] значение A[1]
326   Записывает в SubAs[3][2] значение A[2]
328   Записывает в SubBs[0][0] значение B[1]
328   Записывает в SubBs[0][1] значение B[2]
328   Записывает в SubBs[0][2] значение B[3]
329   Записывает в SubBs[1][0] значение B[0]
329   Записывает в SubBs[1][1] значение B[2]
329   Записывает в SubBs[1][2] значение B[3]
330   Записывает в SubBs[2][0] значение B[0]
330   Записывает в SubBs[2][1] значение B[1]
330   Записывает в SubBs[2][2] значение B[3]
331   Записывает в SubBs[3][0] значение B[0]
331   Записывает в SubBs[3][1] значение B[1]
331   Записывает в SubBs[3][2] значение B[2]
333 Объявляет — T ClosestPointSub[4];
334 Объявляет — T SubBarycentric[4];
335 Объявляет — int32 ClosestTriangleIdx = INDEX_NONE;
336 Объявляет — T MinTriangleDist2 = TVectorZero<T>();
339 Объявляет — constexpr int32 IdxSimd[4] = { 0, 1, 2, 3 };
341 Объявляет — T Eps = VectorMultiply(GlobalVectorConstants::KindaSmallNumber, VectorDivide(DetM, VectorSet1(4.0f)));
343 Объявляет — bool bInside = true;
344 Цикл — for (int Idx = 0; Idx < 4; ++Idx)
346   Записывает в bSignMatch[Idx] значение VectorSignMatch<T>(DetM, Cofactors[Idx])
347   Если (!bSignMatch[Idx])
349     Записывает в bInside значение false
350     Записывает в ClosestPointSub[Idx] значение TriangleSimplexFindOriginFast<T, CalculatExtraInformation>(SubSimplices[Idx], SubNumVerts[Idx], SubBarycentric[Idx], SubAs[Idx], SubBs[Idx])
352     Объявляет — const T Dist2 = VectorDot3(ClosestPointSub[Idx], ClosestPointSub[Idx]);
354     Объявляет — const T MinGTDist = VectorCompareGT(MinTriangleDist2, Dist2);
356     Объявляет — const bool bFindClosest = static_cast<bool>(::VectorMaskBits(MinGTDist)) || (ClosestTriangleIdx == INDEX_NONE);
358     Записывает в MinTriangleDist2 значение bFindClosest ? Dist2 : MinTriangleDist2
359     Записывает в ClosestTriangleIdx значение bFindClosest ? IdxSimd[Idx] : ClosestTriangleIdx
363 Если (bInside)
365   Если (CalculatExtraInformation)
367     Объявляет — T OutBarycentricVectors[4];
368     Объявляет — const T InvDetM = VectorDivide(TMakeVectorRegisterConstant<T>(1, 1, 1, 1), DetM);
369     Записывает в OutBarycentricVectors[0] значение VectorMultiply(Cofactors[0], InvDetM)
370     Записывает в OutBarycentricVectors[1] значение VectorMultiply(Cofactors[1], InvDetM)
371     Записывает в OutBarycentricVectors[2] значение VectorMultiply(Cofactors[2], InvDetM)
372     Записывает в OutBarycentricVectors[3] значение VectorMultiply(Cofactors[3], InvDetM)
374     Объявляет — const T OutBarycentric0101 = VectorUnpackLo(OutBarycentricVectors[0], OutBarycentricVectors[1]);
375     Объявляет — const T OutBarycentric2323 = VectorUnpackLo(OutBarycentricVectors[2], OutBarycentricVectors[3]);
377     Записывает в OutBarycentric значение VectorCombineLow(OutBarycentric0101, OutBarycentric2323)
380   Возвращает TVectorZero<T>()
383 Записывает в NumVerts значение SubNumVerts[ClosestTriangleIdx]
384 Если (CalculatExtraInformation)
386   Записывает в OutBarycentric значение SubBarycentric[ClosestTriangleIdx]
389 Цикл — for (int i = 0; i < 3; i++)
391   Записывает в Simplex[i] значение SubSimplices[ClosestTriangleIdx][i]
392   Если (CalculatExtraInformation)
394     Записывает в A[i] значение SubAs[ClosestTriangleIdx][i]
395     Записывает в B[i] значение SubBs[ClosestTriangleIdx][i]
399 Возвращает ClosestPointSub[ClosestTriangleIdx]
```

<a id="sym-1412074"></a>

## Chaos::VectorSimplexFindClosestToOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/SimplexVectorized.h, строка 405 · function

```
T Chaos::VectorSimplexFindClosestToOrigin(T * RESTRICT Simplex,int32 & RESTRICT NumVerts,T & RESTRICT OutBarycentric,T * RESTRICT A,T * RESTRICT B)
```

Границы Ctags · строки 405–432

```
407 Выбор ветви — switch (NumVerts)
409   Ветка 1
410     Если (CalculatExtraInformation)
412       Записывает в OutBarycentric значение TMakeVectorRegisterConstant<T>(1, 0, 0 , 0)
414     Возвращает Simplex[0]
415   Ветка 2
417     Возвращает VectorLineSimplexFindOrigin<T, CalculatExtraInformation>(Simplex, NumVerts, OutBarycentric, A, B)
419   Ветка 3
421     Возвращает TriangleSimplexFindOriginFast<T, CalculatExtraInformation>(Simplex, NumVerts, OutBarycentric, A, B)
423   Ветка 4
425     Возвращает VectorTetrahedronSimplexFindOrigin<T, CalculatExtraInformation>(Simplex, NumVerts, OutBarycentric, A, B)
426     Выходит из ближайшего цикла или switch — break;
428   Ветка default
429     Вызывает ensure(false)
430     Возвращает TVectorZero<T>()
```

<a id="sym-1412075"></a>

## Chaos::FWeightedInfluenceData::FWeightedInfluenceData

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 15 · function

```
Chaos::FWeightedInfluenceData::FWeightedInfluenceData()
```

AST · строки 15–20

```
16 Инициализирует — : NumInfluences(0)
18 Вызывает FMemory::Memset(BoneIndices, (uint8)INDEX_NONE, sizeof(BoneIndices))
19 Вызывает FMemory::Memset(BoneWeights, 0, sizeof(BoneWeights))
```

<a id="sym-1412076"></a>

## Chaos::FWeightedInfluenceData::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 22 · function

```
uint32 Chaos::FWeightedInfluenceData::GetTypeHash() const
```

AST · строки 22–31

```
24 Объявляет — uint32 Result = ::GetTypeHash(NumInfluences);
25 Цикл — for (uint8 Index = 0; Index < NumInfluences; ++Index)
27   Записывает в Result значение HashCombine(Result, ::GetTypeHash(BoneIndices[Index]))
28   Записывает в Result значение HashCombine(Result, ::GetTypeHash(BoneWeights[Index]))
30 Возвращает Result
```

<a id="sym-1412077"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 39 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FWeightedInfluenceData & Value)
```

Границы Ctags · строки 39–48

```
41 Операция — Ar << Value.NumInfluences
42 Цикл — for (int32 Index = 0; Index < Value.NumInfluences; ++Index)
44   Операция — Ar << Value.BoneIndices[Index]
45   Операция — Ar << Value.BoneWeights[Index]
47 Возвращает Ar
```

<a id="sym-1412078"></a>

## Chaos::FSkinnedTriangleMesh::FSkinnedTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 59 · prototype

```
Chaos::FSkinnedTriangleMesh::FSkinnedTriangleMesh(FTriangleMesh && TriangleMesh,TArray<FVec3f> && InReferencePositions,TArray<FWeightedInfluenceData> && InBoneData,TArray<FName> && InUsedBones,FTransform && InReferenceRootTransform,TArray<FTransform> && InReferenceRelativeTransforms)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398480)

<a id="sym-1412079"></a>

## Chaos::FSkinnedTriangleMesh::FSkinnedTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 62 · prototype

```
Chaos::FSkinnedTriangleMesh::FSkinnedTriangleMesh(FSkinnedTriangleMesh && Other)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398481)

<a id="sym-1412080"></a>

## Chaos::FSkinnedTriangleMesh::~FSkinnedTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 64 · prototype

```
Chaos::FSkinnedTriangleMesh::~FSkinnedTriangleMesh()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412081"></a>

## Chaos::FSkinnedTriangleMesh::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 66 · function

```
EImplicitObjectType Chaos::FSkinnedTriangleMesh::StaticType()
```

AST · строки 66–69

```
68 Возвращает ImplicitObjectType::SkinnedTriangleMesh
```

<a id="sym-1412082"></a>

## Chaos::FSkinnedTriangleMesh::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 71 · function

```
const FAABB3 Chaos::FSkinnedTriangleMesh::BoundingBox() const
```

AST · строки 71–74

```
73 Возвращает LocalBoundingBox.IsEmpty() ? FAABB3() : FAABB3(LocalBoundingBox)
```

<a id="sym-1412083"></a>

## Chaos::FSkinnedTriangleMesh::GetBoneData

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 75 · function

```
const TArray<FWeightedInfluenceData> & Chaos::FSkinnedTriangleMesh::GetBoneData() const
```

Границы Ctags · строки 75–78

```
77 Возвращает BoneData
```

<a id="sym-1412084"></a>

## Chaos::FSkinnedTriangleMesh::GetUsedBones

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 79 · function

```
const TArray<FName> & Chaos::FSkinnedTriangleMesh::GetUsedBones() const
```

Границы Ctags · строки 79–82

```
81 Возвращает UsedBones
```

<a id="sym-1412085"></a>

## Chaos::FSkinnedTriangleMesh::GetTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 83 · function

```
const FTriangleMesh & Chaos::FSkinnedTriangleMesh::GetTriangleMesh() const
```

Границы Ctags · строки 83–86

```
85 Возвращает TriangleMesh
```

<a id="sym-1412086"></a>

## Chaos::FSkinnedTriangleMesh::GetReferencePositions

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 88 · function

```
const TArray<FVec3f> & Chaos::FSkinnedTriangleMesh::GetReferencePositions() const
```

Границы Ctags · строки 88–91

```
90 Возвращает ReferencePositions
```

<a id="sym-1412087"></a>

## Chaos::FSkinnedTriangleMesh::GetLocalPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 93 · function

```
const TArray<FVec3f> & Chaos::FSkinnedTriangleMesh::GetLocalPositions() const
```

Границы Ctags · строки 93–96

```
95 Возвращает LocalPositions
```

<a id="sym-1412088"></a>

## Chaos::FSkinnedTriangleMesh::GetLocalPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 98 · function

```
TArrayView<FVec3f> Chaos::FSkinnedTriangleMesh::GetLocalPositions()
```

AST · строки 98–101

```
100 Возвращает TArrayView<FVec3f>(LocalPositions)
```

<a id="sym-1412089"></a>

## Chaos::FSkinnedTriangleMesh::GetSpatialHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 102 · function

```
const FTriangleMesh::TSpatialHashType<FRealSingle> & Chaos::FSkinnedTriangleMesh::GetSpatialHierarchy() const
```

Границы Ctags · строки 102–105

```
104 Возвращает SpatialHash
```

<a id="sym-1412090"></a>

## Chaos::FSkinnedTriangleMesh::SkinPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 108 · prototype

```
void Chaos::FSkinnedTriangleMesh::SkinPositions(const TArray<FTransform> & RelativeTransforms,const TArrayView<FVec3f> & Positions) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398487)

Комментарий исходника

```
Skin positions
```

<a id="sym-1412091"></a>

## Chaos::FSkinnedTriangleMesh::SkinPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 109 · function

```
void Chaos::FSkinnedTriangleMesh::SkinPositions(const TArray<FTransform> & RelativeTransforms)
```

AST · строки 109–113

```
111 Вызывает SkinPositions(RelativeTransforms, GetLocalPositions())
112 Вызывает UpdateLocalBoundingBox()
```

<a id="sym-1412092"></a>

## Chaos::FSkinnedTriangleMesh::UpdateLocalBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 114 · function

```
void Chaos::FSkinnedTriangleMesh::UpdateLocalBoundingBox()
```

AST · строки 114–117

```
116 Записывает в LocalBoundingBox значение CalculateBoundingBox(LocalPositions)
```

<a id="sym-1412093"></a>

## Chaos::FSkinnedTriangleMesh::UpdateSpatialHierarchy

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 118 · prototype

```
void Chaos::FSkinnedTriangleMesh::UpdateSpatialHierarchy(const FRealSingle MinLodSize=0.f)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398489)

<a id="sym-1412094"></a>

## Chaos::FSkinnedTriangleMesh::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 120 · function

```
void Chaos::FSkinnedTriangleMesh::Serialize(FChaosArchive & Ar)
```

Передаёт управление SerializeImp с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает SerializeImp(Ar)
```

<a id="sym-1412095"></a>

## Chaos::FSkinnedTriangleMesh::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 125 · function

```
void Chaos::FSkinnedTriangleMesh::SerializeImp(FArchive & Ar)
```

AST · строки 125–139

```
127 Вызывает FImplicitObject::SerializeImp(Ar)
128 Вызывает TriangleMesh.Serialize(Ar)
129 Операция — Ar << BoneData
130 Операция — Ar << UsedBones
131 Операция — Ar << ReferenceRootTransform
132 Операция — Ar << ReferenceRelativeTransforms
133 Операция — Ar << ReferencePositions
134 Вызывает TBox<FRealSingle, 3>::SerializeAsAABB(Ar, ReferenceBoundingBox)
135 Если (Ar.IsLoading())
137   Вызывает FinalizeConstruction()
```

<a id="sym-1412096"></a>

## Chaos::FSkinnedTriangleMesh::CopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 141 · prototype

```
FImplicitObjectPtr Chaos::FSkinnedTriangleMesh::CopyGeometry() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398484)

<a id="sym-1412097"></a>

## Chaos::FSkinnedTriangleMesh::CopyGeometryWithScale

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 142 · prototype

```
FImplicitObjectPtr Chaos::FSkinnedTriangleMesh::CopyGeometryWithScale(const FVec3 & Scale) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398485)

<a id="sym-1412098"></a>

## Chaos::FSkinnedTriangleMesh::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 143 · prototype

```
uint32 Chaos::FSkinnedTriangleMesh::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398486)

<a id="sym-1412099"></a>

## Chaos::FSkinnedTriangleMesh::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 144 · function

```
FReal Chaos::FSkinnedTriangleMesh::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 144–149

```
147 Вызывает ensure(false)
148 Возвращает TNumericLimits<FReal>::Max()
```

<a id="sym-1412100"></a>

## Chaos::FSkinnedTriangleMesh::FSkinnedTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 154 · function

```
Chaos::FSkinnedTriangleMesh::FSkinnedTriangleMesh()
```

AST · строки 154–156

```
155 Инициализирует — :FImplicitObject(EImplicitObject::HasBoundingBox, ImplicitObjectType::SkinnedTriangleMesh)
156 Пустое тело функции.
```

<a id="sym-1412101"></a>

## Chaos::FSkinnedTriangleMesh::CalculateBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 158 · prototype

```
TAABB<FRealSingle,3> Chaos::FSkinnedTriangleMesh::CalculateBoundingBox(const TConstArrayView<FVec3f> & Positions) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398482)

<a id="sym-1412102"></a>

## Chaos::FSkinnedTriangleMesh::FinalizeConstruction

Source/Runtime/Experimental/Chaos/Public/Chaos/SkinnedTriangleMesh.h, строка 159 · prototype

```
void Chaos::FSkinnedTriangleMesh::FinalizeConstruction()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398483)

<a id="sym-1412103"></a>

## Chaos::TSmokeEvolution::TSmokeEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 17 · function

```
Chaos::TSmokeEvolution::TSmokeEvolution(const TUniformGrid<T,d> & Grid,TKinematicGeometryParticles<T,d> && GeometryParticles,TKinematicGeometryParticles<T,d> && SourceParticles)
```

AST · строки 17–22

```
18 Инициализирует — : MGrid(Grid), MVelocity(MGrid), MDensity(MGrid), MDirichlet(MGrid), MNeumann(MGrid), MCollisionParticles(MoveTemp(GeometryParticles)), MSourceParticles(MoveTemp(SourceParticles))
20 Вызывает MVelocity.Fill(0)
21 Вызывает MDensity.Fill(0)
```

<a id="sym-1412104"></a>

## Chaos::TSmokeEvolution::~TSmokeEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 23 · prototype

```
Chaos::TSmokeEvolution::~TSmokeEvolution()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412105"></a>

## Chaos::TSmokeEvolution::AdvanceOneTimeStep

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 25 · prototype

```
void Chaos::TSmokeEvolution::AdvanceOneTimeStep(const T Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398490)

<a id="sym-1412106"></a>

## Chaos::TSmokeEvolution::AddForceFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 27 · function

```
void Chaos::TSmokeEvolution::AddForceFunction(TFunction<void (const TUniformGrid<T,d> &,TArrayFaceND<T,d> &,const T,const Pair<int32,TVector<int32,d>>)> ForceFunction)
```

Передаёт управление MForceRules.Add с аргументами ForceFunction. Сам вызов записан как отдельная инструкция.

AST · строки 27–27

```
27 Вызывает MForceRules.Add(ForceFunction)
```

<a id="sym-1412107"></a>

## Chaos::TSmokeEvolution::SetAdvectionFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 28 · function

```
void Chaos::TSmokeEvolution::SetAdvectionFunction(TFunction<void (const TUniformGrid<T,d> &,TArrayND<T,d> &,const TArrayND<T,d> &,const TArrayFaceND<T,d> &,const T,const TVector<int32,d>)> AdvectionFunction)
```

Выполняет присваивание MAdvectionRule из AdvectionFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в MAdvectionRule значение AdvectionFunction
```

<a id="sym-1412108"></a>

## Chaos::TSmokeEvolution::SetConvectionFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 29 · function

```
void Chaos::TSmokeEvolution::SetConvectionFunction(TFunction<void (const TUniformGrid<T,d> &,TArrayND<T,d> &,const TArrayND<T,d> &,const TArrayFaceND<T,d> &,const T,const TVector<int32,d>)> ConvectionFunction)
```

Выполняет присваивание MConvectionRule из ConvectionFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в MConvectionRule значение ConvectionFunction
```

<a id="sym-1412109"></a>

## Chaos::TSmokeEvolution::SetProjectionFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 30 · function

```
void Chaos::TSmokeEvolution::SetProjectionFunction(TFunction<void (const TUniformGrid<T,d> &,TArrayFaceND<T,d> &,const TArrayND<bool,d> &,const TArrayFaceND<bool,d> &,const T)> ProjectionFunction)
```

Выполняет присваивание MProjectionRule из ProjectionFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–30

```
30 Записывает в MProjectionRule значение ProjectionFunction
```

<a id="sym-1412110"></a>

## Chaos::TSmokeEvolution::Grid

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 32 · function

```
const TUniformGrid<T,d> & Chaos::TSmokeEvolution::Grid() const
```

Границы Ctags · строки 32–32

```
32 Возвращает MGrid
```

<a id="sym-1412111"></a>

## Chaos::TSmokeEvolution::Velocity

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 33 · function

```
const TArrayFaceND<T,d> & Chaos::TSmokeEvolution::Velocity() const
```

Границы Ctags · строки 33–33

```
33 Возвращает MVelocity
```

<a id="sym-1412112"></a>

## Chaos::TSmokeEvolution::Density

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 34 · function

```
const TArrayND<T,d> & Chaos::TSmokeEvolution::Density() const
```

Границы Ctags · строки 34–34

```
34 Возвращает MDensity
```

<a id="sym-1412113"></a>

## Chaos::TSmokeEvolution::Density

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 35 · function

```
TArrayND<T,d> & Chaos::TSmokeEvolution::Density()
```

Границы Ctags · строки 35–35

```
35 Возвращает MDensity
```

<a id="sym-1412114"></a>

## Chaos::TSmokeEvolution::ComputeDivergence

Source/Runtime/Experimental/Chaos/Public/Chaos/SmokeEvolution.h, строка 37 · function

```
const T Chaos::TSmokeEvolution::ComputeDivergence()
```

AST · строки 37–51

```
39 Объявляет — T Divergence = 0;
40 Цикл — for (int32 i = 0; i < MGrid.GetNumCells(); ++i)
42   Объявляет — T LocalDivergence = 0;
43   Цикл — for (int32 j = 0; j < d; ++j)
45     Объявляет — const TVector<int32, d> index = MGrid.GetIndex(i);
46     Обновляет LocalDivergence операцией += с (MVelocity(MakePair(j, MGrid.ClampIndex(index + TVector<int32, d>::AxisVector(j)))) - MVelocity(MakePair(j, index))) / MGrid.Dx()[j]
48   Обновляет Divergence операцией += с FGenericPlatformMath::Abs(LocalDivergence)
50 Возвращает Divergence / (T)MGrid.Counts().Product()
```

<a id="sym-1412115"></a>

## Chaos::SmoothProject

Source/Runtime/Experimental/Chaos/Public/Chaos/SmoothProject.h, строка 10 · function

```
bool Chaos::SmoothProject(const TConstArrayView<FVec3> & Points,const TArray<TVec3<int32>> & Tris,const TArray<FVec3> & PointNormals,const FVec3 & Pos,const int32 TriIdx,FVec3 & Weights,TArray<TArray<FVec3>> & TangentBases,T * B,T * C,TVec3<T> & C0,TVec3<T> & C1,TVec3<T> & C2,TVec3<T> & W0,TVec3<T> & W1,TVec3<T> & W2)
```

AST · строки 10–100

```
28 Цикл — for (int32 i = 0; i < 3; i++)
30   Объявляет — const int32 PtIdx = Tris[TriIdx][i];
31   Объявляет — const FVec3& PointNormal = PointNormals[PtIdx];
32   Записывает в TangentBases[i][0] значение PointNormal.GetOrthogonalVector().GetSafeNormal()
33   Записывает в TangentBases[i][1] значение FVec3::CrossProduct(TangentBases[i][0], PointNormal)
36 Цикл — for (int32 i = 0; i < 3; i++)
38   Цикл — for (int j = 0; j < 3; j++)
40     Объявляет — const int32 PtIdx = Tris[TriIdx][j];
41     Объявляет — const FVec3& Pt = Points[PtIdx];
42     Объявляет — const FVec3& TangentBase0 = TangentBases[i][0];
43     Объявляет — const FVec3& TangentBase1 = TangentBases[i][1];
44     Объявляет — FReal B0j = FVec3::DotProduct(TangentBase0, Pt);
45     Объявляет — FReal B1j = FVec3::DotProduct(TangentBase1, Pt);
46     Вызывает RowMaj3x3Set(B, 0, j, static_cast<T>(B0j))
47     Вызывает RowMaj3x3Set(B, 1, j, static_cast<T>(B1j))
48     Вызывает RowMaj3x3Set(B, 2, j, static_cast<T>(1.0))
50   Вызывает RowMaj3x3Inverse(B, B)
51   Объявляет — FVec3 PV( FVec3::DotProduct(TangentBases[i][0], Pos), FVec3::DotProduct(TangentBases[i][1], Pos), static_cast<T>(1.0));
55   Вызывает RowMaj3x3SetCol(C, i, RowMaj3x3Multiply(B, PV))
58 Обновляет RowMaj3x3Get(C, 0, 0) операцией -= с static_cast<T>(1.0)
59 Обновляет RowMaj3x3Get(C, 1, 1) операцией -= с static_cast<T>(1.0)
60 Обновляет RowMaj3x3Get(C, 2, 2) операцией -= с static_cast<T>(1.0)
62 Вызывает RowMaj3x3GetRow(C, 0, C0)
63 Вызывает RowMaj3x3GetRow(C, 1, C1)
64 Вызывает RowMaj3x3GetRow(C, 2, C2)
66 Записывает в W0 значение FVec3::CrossProduct(C0, C1)
67 Записывает в W1 значение FVec3::CrossProduct(C0, C2)
68 Записывает в W2 значение FVec3::CrossProduct(C1, C2)
70 Если (W0[0] >= 0.0 && W0[1] >= 0.0 && W0[2] >= 0.0)
72   Записывает в Weights значение W0
74 Иначе
74   Если (W1[0] >= 0.0 && W1[1] >= 0.0 && W1[2] >= 0.0)
76     Записывает в Weights значение W1
78   Иначе
78     Если (W2[0] >= 0.0 && W2[1] >= 0.0 && W2[2] >= 0.0)
80       Записывает в Weights значение W2
82     Иначе
86       Возвращает false
89 Объявляет — FReal WeightsSum = Weights[0] + Weights[1] + Weights[2];
90 Если (fabs(WeightsSum) < 1.0e-6)
94   Объявляет — static const T OneThird = static_cast<T>(1.0 / 3);
95   Записывает в Weights значение FVec3(OneThird, OneThird, OneThird)
96   Возвращает true
98 Обновляет Weights операцией /= с WeightsSum
99 Возвращает true
```

<a id="sym-1412116"></a>

## Chaos::SmoothProject

Source/Runtime/Experimental/Chaos/Public/Chaos/SmoothProject.h, строка 103 · function

```
bool Chaos::SmoothProject(const TConstArrayView<FVec3> & Points,const TArray<TVec3<int32>> & Tris,const TArray<FVec3> & PointNormals,const FVec3 & Pos,const int32 TriIdx,FVec3 & Weights)
```

AST · строки 103–128

```
111 Объявляет — TArray<TArray<FVec3>> TangentBases;
112 Вызывает TangentBases.SetNum(3)
113 Цикл — for (int32 i = 0; i < 3; i++)
115   Вызывает TangentBases[i].SetNum(2)
117 Объявляет — T B[9];
118 Объявляет — T C[9];
119 Объявляет — TVec3<T> C0;
120 Объявляет — TVec3<T> C1;
121 Объявляет — TVec3<T> C2;
122 Объявляет — TVec3<T> W0;
123 Объявляет — TVec3<T> W1;
124 Объявляет — TVec3<T> W2;
126 Возвращает SmoothProject(Points, Tris, PointNormals, Pos, TriIdx, Weights, TangentBases, &B[0], &C[0], C0, C1, C2, W0, W1, W2)
```

<a id="sym-1412117"></a>

## Chaos::SmoothProject

Source/Runtime/Experimental/Chaos/Public/Chaos/SmoothProject.h, строка 131 · function

```
TArray<bool> Chaos::SmoothProject(const TConstArrayView<FVec3> & Points,const TArray<TVec3<int32>> & Tris,const TArray<FVec3> & PointNormals,const FVec3 & Pos,const TArray<int32> & TriIdx,TArray<FVec3> & Weights,const bool UseFirstFound=false)
```

AST · строки 131–168

```
140 Объявляет — TArray<TArray<FVec3>> TangentBases;
141 Вызывает TangentBases.SetNum(3)
142 Цикл — for (int32 i = 0; i < 3; i++)
144   Вызывает TangentBases[i].SetNum(2)
146 Объявляет — T B[9];
147 Объявляет — T C[9];
148 Объявляет — TVec3<T> C0;
149 Объявляет — TVec3<T> C1;
150 Объявляет — TVec3<T> C2;
151 Объявляет — TVec3<T> W0;
152 Объявляет — TVec3<T> W1;
153 Объявляет — TVec3<T> W2;
155 Объявляет — TArray<bool> RetVal;
156 Вызывает RetVal.SetNumZeroed(TriIdx.Num())
157 Вызывает Weights.SetNum(TriIdx.Num())
158 Цикл — for (int i = 0; i < TriIdx.Num(); i++)
160   Записывает в RetVal[i] значение SmoothProject(Points, Tris, PointNormals, Pos, TriIdx[i], Weights[i], TangentBases, &B[0], &C[0], C0, C1, C2, W0, W1, W2)
162   Если (UseFirstFound && RetVal[i])
164     Возвращает RetVal
167 Возвращает RetVal
```

<a id="sym-1412118"></a>

## Chaos::Softs::ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 27 · prototype

```
Chaos::Softs::ENUM_CLASS_FLAGS(ESolverMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1412119"></a>

## Chaos::Softs::FEvolutionGroupContext::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 43 · function

```
void Chaos::Softs::FEvolutionGroupContext::Reset()
```

AST · строки 43–53

```
45 Записывает в SolverMode значение ESolverMode::None
46 Записывает в Dt значение (FSolverReal)0.
48 Записывает в NumPBDIterations значение 0
49 Записывает в CurrentPBDIteration значение INDEX_NONE
51 Записывает в NumNewtonIterations значение 0
52 Записывает в CurrentNewtonIteration значение INDEX_NONE
```

<a id="sym-1412120"></a>

## Chaos::Softs::FEvolutionGroupContext::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 55 · function

```
void Chaos::Softs::FEvolutionGroupContext::Init(ESolverMode InSolverMode,FSolverReal InDt,int32 InNumPBDIterations,int32 InNumNewtonIterations)
```

AST · строки 55–63

```
57 Записывает в SolverMode значение InSolverMode
58 Записывает в Dt значение InDt
59 Записывает в NumPBDIterations значение InNumPBDIterations
60 Записывает в CurrentPBDIteration значение INDEX_NONE
61 Записывает в NumNewtonIterations значение InNumNewtonIterations
62 Записывает в CurrentNewtonIteration значение INDEX_NONE
```

<a id="sym-1412121"></a>

## Chaos::Softs::FEvolution::FEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 79 · prototype

```
Chaos::Softs::FEvolution::FEvolution(const FCollectionPropertyConstFacade & Properties)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398504)

<a id="sym-1412122"></a>

## Chaos::Softs::FEvolution::~FEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 80 · prototype

```
Chaos::Softs::FEvolution::~FEvolution()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412123"></a>

## Chaos::Softs::FEvolution::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 84 · prototype

```
void Chaos::Softs::FEvolution::Reset(bool bResetGlobalRules=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398505)

Комментарий исходника

```
Reset/empty everything.
@param bResetGlobalRules whether or not to reset global rules (e.g., KinematicUpdate)
```

<a id="sym-1412124"></a>

## Chaos::Softs::FEvolution::AdvanceOneTimeStep

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 87 · prototype

```
void Chaos::Softs::FEvolution::AdvanceOneTimeStep(const FSolverReal Dt,const FSolverReal TimeDependentIterationMultiplier)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398517)

Комментарий исходника

```
Move forward in time
```

<a id="sym-1412125"></a>

## Chaos::Softs::FEvolution::AddGroupArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 90 · function

```
void Chaos::Softs::FEvolution::AddGroupArray(TArrayCollectionArrayBase * Array)
```

Передаёт управление Groups.AddArray с аргументами Array. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает Groups.AddArray(Array)
```

<a id="sym-1412126"></a>

## Chaos::Softs::FEvolution::AddParticleArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 91 · function

```
void Chaos::Softs::FEvolution::AddParticleArray(TArrayCollectionArrayBase * Array)
```

Передаёт управление Particles.AddArray с аргументами Array. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает Particles.AddArray(Array)
```

<a id="sym-1412127"></a>

## Chaos::Softs::FEvolution::AddCollisionParticleArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 92 · function

```
void Chaos::Softs::FEvolution::AddCollisionParticleArray(TArrayCollectionArrayBase * Array)
```

Передаёт управление CollisionParticles.AddArray с аргументами Array. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает CollisionParticles.AddArray(Array)
```

<a id="sym-1412128"></a>

## Chaos::Softs::FEvolution::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 94 · function

```
const FSolverParticles & Chaos::Softs::FEvolution::GetParticles() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Particles
```

<a id="sym-1412129"></a>

## Chaos::Softs::FEvolution::GetParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 96 · function

```
FSolverParticles & Chaos::Softs::FEvolution::GetParticles()
```

Границы Ctags · строки 96–96

```
96 Возвращает Particles
```

<a id="sym-1412130"></a>

## Chaos::Softs::FEvolution::GetActiveGroups

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 99 · function

```
TSet<uint32> Chaos::Softs::FEvolution::GetActiveGroups() const
```

AST · строки 99–102

```
101 Возвращает TSet<uint32>(GetActiveGroupsArray())
```

<a id="sym-1412131"></a>

## Chaos::Softs::FEvolution::GetActiveGroupsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 103 · prototype

```
TArray<uint32> Chaos::Softs::FEvolution::GetActiveGroupsArray() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398506)

<a id="sym-1412132"></a>

## Chaos::Softs::FEvolution::NumActiveParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 104 · prototype

```
int32 Chaos::Softs::FEvolution::NumActiveParticles() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398507)

<a id="sym-1412133"></a>

## Chaos::Softs::FEvolution::GetGroupContext

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 106 · function

```
const FEvolutionGroupContext & Chaos::Softs::FEvolution::GetGroupContext(uint32 GroupId) const
```

Возвращает результат индексирования Groups.SolverContexts значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа Groups.SolverContexts.

Границы Ctags · строки 106–109

```
108 Возвращает Groups.SolverContexts[GroupId]
```

<a id="sym-1412134"></a>

## Chaos::Softs::FEvolution::GetGroupContextForSoftBody

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 112 · function

```
const FEvolutionGroupContext & Chaos::Softs::FEvolution::GetGroupContextForSoftBody(int32 SoftBodyId) const
```

Границы Ctags · строки 112–115

```
114 Возвращает Groups.SolverContexts[SoftBodies.GroupId[SoftBodyId]]
```

<a id="sym-1412135"></a>

## Chaos::Softs::FEvolution::AddSoftBody

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 122 · prototype

```
int32 Chaos::Softs::FEvolution::AddSoftBody(uint32 GroupId,int32 NumParticles,bool bEnable)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398508)

Комментарий исходника

```
Add a SoftBody to a Group. Adding and removing soft bodies is not threadsafe.

@return SoftBodyId
```

<a id="sym-1412136"></a>

## Chaos::Softs::FEvolution::RemoveSoftBody

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 126 · prototype

```
void Chaos::Softs::FEvolution::RemoveSoftBody(int32 SoftBodyId)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398509)

Комментарий исходника

```
TODO: add garbage collection. Currently soft bodies and their particles are recycled only if another softbody with the exact same number of particles is requested.
This is the common use case with cloth collision ranges, but we will likely need something more sophisticated.
(Or we could have each SoftBody own its own SolverParticles--we don't take advantage of a single Particle list anywhere)
```

<a id="sym-1412137"></a>

## Chaos::Softs::FEvolution::GetSoftBodyParticleNum

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 127 · function

```
int32 Chaos::Softs::FEvolution::GetSoftBodyParticleNum(int32 SoftBodyId) const
```

AST · строки 127–127

```
127 Возвращает SoftBodies.ParticleRanges[SoftBodyId].GetRangeSize()
```

<a id="sym-1412138"></a>

## Chaos::Softs::FEvolution::GetSoftBodyGroupId

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 128 · function

```
int32 Chaos::Softs::FEvolution::GetSoftBodyGroupId(int32 SoftBodyId) const
```

Возвращает результат индексирования SoftBodies.GroupId значением SoftBodyId. Проверка допустимости индекса внутри оператора [] зависит от типа SoftBodies.GroupId.

AST · строки 128–128

```
128 Возвращает SoftBodies.GroupId[SoftBodyId]
```

<a id="sym-1412139"></a>

## Chaos::Softs::FEvolution::SetSoftBodyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 129 · prototype

```
void Chaos::Softs::FEvolution::SetSoftBodyProperties(int32 SoftBodyId,const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FSolverVec3 & ReferenceSpaceLocation,const FSolverVec3 & ReferenceSpaceVelocity,const FSolverVec3 & ReferenceSpaceAngularVelocity)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398510)

<a id="sym-1412140"></a>

## Chaos::Softs::FEvolution::SetSoftBodyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 136 · function

```
void Chaos::Softs::FEvolution::SetSoftBodyProperties(int32 SoftBodyId,const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 136–140

```
139 Вызывает SetSoftBodyProperties(SoftBodyId, PropertyCollection, WeightMaps, FSolverVec3(0.f), FSolverVec3(0.f), FSolverVec3(0.f))
```

<a id="sym-1412141"></a>

## Chaos::Softs::FEvolution::ActivateSoftBody

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 142 · prototype

```
void Chaos::Softs::FEvolution::ActivateSoftBody(int32 SoftBodyId,bool bActivate)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398511)

Комментарий исходника

```
Activating/deactivating Soft Bodies in different groups is threadsafe. Activations within a group is not threadsafe.
```

<a id="sym-1412142"></a>

## Chaos::Softs::FEvolution::IsSoftBodyActive

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 143 · function

```
bool Chaos::Softs::FEvolution::IsSoftBodyActive(int32 SoftBodyId) const
```

AST · строки 143–143

```
143 Возвращает SoftBodies.Status[SoftBodyId] == FSoftBodies::EStatus::Active
```

<a id="sym-1412143"></a>

## Chaos::Softs::FEvolution::GetSoftBodyParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 144 · function

```
FSolverParticlesRange & Chaos::Softs::FEvolution::GetSoftBodyParticles(int32 SoftBodyId)
```

Возвращает результат индексирования SoftBodies.ParticleRanges значением SoftBodyId. Проверка допустимости индекса внутри оператора [] зависит от типа SoftBodies.ParticleRanges.

Границы Ctags · строки 144–144

```
144 Возвращает SoftBodies.ParticleRanges[SoftBodyId]
```

<a id="sym-1412144"></a>

## Chaos::Softs::FEvolution::GetSoftBodyParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 145 · function

```
const FSolverParticlesRange & Chaos::Softs::FEvolution::GetSoftBodyParticles(int32 SoftBodyId) const
```

Возвращает результат индексирования SoftBodies.ParticleRanges значением SoftBodyId. Проверка допустимости индекса внутри оператора [] зависит от типа SoftBodies.ParticleRanges.

Границы Ctags · строки 145–145

```
145 Возвращает SoftBodies.ParticleRanges[SoftBodyId]
```

<a id="sym-1412145"></a>

## Chaos::Softs::FEvolution::GetGroupSoftBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 146 · function

```
const TArray<int32> & Chaos::Softs::FEvolution::GetGroupSoftBodies(uint32 GroupId) const
```

Возвращает результат индексирования Groups.SoftBodies значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа Groups.SoftBodies.

Границы Ctags · строки 146–146

```
146 Возвращает Groups.SoftBodies[GroupId]
```

<a id="sym-1412146"></a>

## Chaos::Softs::FEvolution::GetGroupActiveSoftBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 147 · function

```
const TSet<int32> & Chaos::Softs::FEvolution::GetGroupActiveSoftBodies(uint32 GroupId) const
```

Возвращает результат индексирования Groups.ActiveSoftBodies значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа Groups.ActiveSoftBodies.

Границы Ctags · строки 147–147

```
147 Возвращает Groups.ActiveSoftBodies[GroupId]
```

<a id="sym-1412147"></a>

## Chaos::Softs::FEvolution::GetLastLinearSolveIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 148 · function

```
int32 Chaos::Softs::FEvolution::GetLastLinearSolveIterations(int32 SoftBodyId) const
```

AST · строки 148–148

```
148 Возвращает SoftBodies.LinearSystems[SoftBodyId].GetLastSolveIterations()
```

<a id="sym-1412148"></a>

## Chaos::Softs::FEvolution::GetLastLinearSolveError

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 149 · function

```
FSolverReal Chaos::Softs::FEvolution::GetLastLinearSolveError(int32 SoftBodyId) const
```

AST · строки 149–149

```
149 Возвращает SoftBodies.LinearSystems[SoftBodyId].GetLastSolveError()
```

<a id="sym-1412149"></a>

## Chaos::Softs::FEvolution::AddCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 156 · prototype

```
int32 Chaos::Softs::FEvolution::AddCollisionParticleRange(uint32 GroupId,int32 NumParticles,bool bEnable)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398512)

Комментарий исходника

```
Add Collision particle range to a group. Adding and removing collision particle ranges is not threadsafe.

@return Particle range offset (unique id for this range)
```

<a id="sym-1412150"></a>

## Chaos::Softs::FEvolution::RemoveCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 157 · prototype

```
void Chaos::Softs::FEvolution::RemoveCollisionParticleRange(int32 CollisionRangeId)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398513)

<a id="sym-1412151"></a>

## Chaos::Softs::FEvolution::ActivateCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 159 · prototype

```
void Chaos::Softs::FEvolution::ActivateCollisionParticleRange(int32 CollisionRangeId,bool bEnable)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398514)

Комментарий исходника

```
Activating/deactivating Collision Particle ranges in different groups is threadsafe. Activations within a group is not threadsafe.
```

<a id="sym-1412152"></a>

## Chaos::Softs::FEvolution::GetGroupActiveCollisionParticleRanges

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 160 · function

```
const TSet<int32> & Chaos::Softs::FEvolution::GetGroupActiveCollisionParticleRanges(uint32 GroupId) const
```

Возвращает результат индексирования Groups.ActiveCollisionParticleRanges значением GroupId. Проверка допустимости индекса внутри оператора [] зависит от типа Groups.ActiveCollisionParticleRanges.

Границы Ctags · строки 160–160

```
160 Возвращает Groups.ActiveCollisionParticleRanges[GroupId]
```

<a id="sym-1412153"></a>

## Chaos::Softs::FEvolution::GetActiveCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 161 · prototype

```
TArray<FSolverCollisionParticlesRange> Chaos::Softs::FEvolution::GetActiveCollisionParticles(uint32 GroupId) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398515)

<a id="sym-1412154"></a>

## Chaos::Softs::FEvolution::IsValidCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 163 · function

```
bool Chaos::Softs::FEvolution::IsValidCollisionParticleRange(int32 CollisionRangeId) const
```

Возвращает результат CollisionRanges.ParticleRanges.IsValidIndex с аргументами CollisionRangeId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает CollisionRanges.ParticleRanges.IsValidIndex(CollisionRangeId)
```

<a id="sym-1412155"></a>

## Chaos::Softs::FEvolution::GetCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 164 · function

```
FSolverCollisionParticlesRange & Chaos::Softs::FEvolution::GetCollisionParticleRange(int32 CollisionRangeId)
```

Возвращает результат индексирования CollisionRanges.ParticleRanges значением CollisionRangeId. Проверка допустимости индекса внутри оператора [] зависит от типа CollisionRanges.ParticleRanges.

Границы Ctags · строки 164–164

```
164 Возвращает CollisionRanges.ParticleRanges[CollisionRangeId]
```

<a id="sym-1412156"></a>

## Chaos::Softs::FEvolution::GetCollisionParticleRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 165 · function

```
const FSolverCollisionParticlesRange & Chaos::Softs::FEvolution::GetCollisionParticleRange(int32 CollisionRangeId) const
```

Возвращает результат индексирования CollisionRanges.ParticleRanges значением CollisionRangeId. Проверка допустимости индекса внутри оператора [] зависит от типа CollisionRanges.ParticleRanges.

Границы Ctags · строки 165–165

```
165 Возвращает CollisionRanges.ParticleRanges[CollisionRangeId]
```

<a id="sym-1412157"></a>

## Chaos::Softs::FEvolution::SetKinematicUpdateFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 170 · function

```
void Chaos::Softs::FEvolution::SetKinematicUpdateFunction(KinematicUpdateFunc Func)
```

Выполняет присваивание KinematicUpdate из Func. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–170

```
170 Записывает в KinematicUpdate значение Func
```

<a id="sym-1412158"></a>

## Chaos::Softs::FEvolution::SetCollisionKinematicUpdateFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 171 · function

```
void Chaos::Softs::FEvolution::SetCollisionKinematicUpdateFunction(CollisionKinematicUpdateFunc Func)
```

Выполняет присваивание CollisionKinematicUpdate из Func. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–171

```
171 Записывает в CollisionKinematicUpdate значение Func
```

<a id="sym-1412159"></a>

## Chaos::Softs::FEvolution::AllocatePreSubstepParallelInitRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 184 · function

```
void Chaos::Softs::FEvolution::AllocatePreSubstepParallelInitRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PreSubstepParallelInits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PreSubstepParallelInits)
```

<a id="sym-1412160"></a>

## Chaos::Softs::FEvolution::AllocatePBDExternalForceRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 189 · function

```
void Chaos::Softs::FEvolution::AllocatePBDExternalForceRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PBDExternalForceRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PBDExternalForceRules)
```

<a id="sym-1412161"></a>

## Chaos::Softs::FEvolution::AllocatePostInitialGuessParallelInitRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 194 · function

```
void Chaos::Softs::FEvolution::AllocatePostInitialGuessParallelInitRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PostInitialGuessParallelInits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PostInitialGuessParallelInits)
```

<a id="sym-1412162"></a>

## Chaos::Softs::FEvolution::AllocatePreSubstepConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 199 · function

```
void Chaos::Softs::FEvolution::AllocatePreSubstepConstraintRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PreSubstepConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PreSubstepConstraintRules)
```

<a id="sym-1412163"></a>

## Chaos::Softs::FEvolution::AllocatePerIterationPBDConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 204 · function

```
void Chaos::Softs::FEvolution::AllocatePerIterationPBDConstraintRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PerIterationPBDConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PerIterationPBDConstraintRules)
```

<a id="sym-1412164"></a>

## Chaos::Softs::FEvolution::AllocatePerIterationCollisionPBDConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 209 · function

```
void Chaos::Softs::FEvolution::AllocatePerIterationCollisionPBDConstraintRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PerIterationCollisionPBDConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PerIterationCollisionPBDConstraintRules)
```

<a id="sym-1412165"></a>

## Chaos::Softs::FEvolution::AllocatePerIterationPostCollisionsPBDConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 214 · function

```
void Chaos::Softs::FEvolution::AllocatePerIterationPostCollisionsPBDConstraintRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PerIterationPostCollisionsPBDConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PerIterationPostCollisionsPBDConstraintRules)
```

<a id="sym-1412166"></a>

## Chaos::Softs::FEvolution::AllocateUpdateLinearSystemRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 219 · function

```
void Chaos::Softs::FEvolution::AllocateUpdateLinearSystemRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.UpdateLinearSystemRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.UpdateLinearSystemRules)
```

<a id="sym-1412167"></a>

## Chaos::Softs::FEvolution::AllocateUpdateLinearSystemCollisionsRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 224 · function

```
void Chaos::Softs::FEvolution::AllocateUpdateLinearSystemCollisionsRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.UpdateLinearSystemCollisionsRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.UpdateLinearSystemCollisionsRules)
```

<a id="sym-1412168"></a>

## Chaos::Softs::FEvolution::AllocatePostSubstepConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 229 · function

```
void Chaos::Softs::FEvolution::AllocatePostSubstepConstraintRulesRange(int32 SoftBodyId,int32 NumRules)
```

Возвращает результат AllocateRules с аргументами SoftBodyId, NumRules, SoftBodies.PostSubstepConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает AllocateRules(SoftBodyId, NumRules, SoftBodies.PostSubstepConstraintRules)
```

<a id="sym-1412169"></a>

## Chaos::Softs::FEvolution::GetPreSubstepParallelInitRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 235 · function

```
TArrayView<ParallelInitFunc> Chaos::Softs::FEvolution::GetPreSubstepParallelInitRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PreSubstepParallelInits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает GetRules(SoftBodyId, SoftBodies.PreSubstepParallelInits)
```

<a id="sym-1412170"></a>

## Chaos::Softs::FEvolution::GetPBDExternalForceRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 240 · function

```
TArrayView<PBDConstraintRuleFunc> Chaos::Softs::FEvolution::GetPBDExternalForceRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PBDExternalForceRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает GetRules(SoftBodyId, SoftBodies.PBDExternalForceRules)
```

<a id="sym-1412171"></a>

## Chaos::Softs::FEvolution::GetPostInitialGuessParallelInitRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 245 · function

```
TArrayView<ParallelInitFunc> Chaos::Softs::FEvolution::GetPostInitialGuessParallelInitRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PostInitialGuessParallelInits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает GetRules(SoftBodyId, SoftBodies.PostInitialGuessParallelInits)
```

<a id="sym-1412172"></a>

## Chaos::Softs::FEvolution::GetPreSubstepConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 250 · function

```
TArrayView<ConstraintRuleFunc> Chaos::Softs::FEvolution::GetPreSubstepConstraintRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PreSubstepConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает GetRules(SoftBodyId, SoftBodies.PreSubstepConstraintRules)
```

<a id="sym-1412173"></a>

## Chaos::Softs::FEvolution::GetPerIterationPBDConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 255 · function

```
TArrayView<PBDConstraintRuleFunc> Chaos::Softs::FEvolution::GetPerIterationPBDConstraintRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PerIterationPBDConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает GetRules(SoftBodyId, SoftBodies.PerIterationPBDConstraintRules)
```

<a id="sym-1412174"></a>

## Chaos::Softs::FEvolution::GetPerIterationCollisionPBDConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 260 · function

```
TArrayView<PBDCollisionConstraintRuleFunc> Chaos::Softs::FEvolution::GetPerIterationCollisionPBDConstraintRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PerIterationCollisionPBDConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает GetRules(SoftBodyId, SoftBodies.PerIterationCollisionPBDConstraintRules)
```

<a id="sym-1412175"></a>

## Chaos::Softs::FEvolution::GetPerIterationPostCollisionsPBDConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 265 · function

```
TArrayView<PBDConstraintRuleFunc> Chaos::Softs::FEvolution::GetPerIterationPostCollisionsPBDConstraintRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PerIterationPostCollisionsPBDConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает GetRules(SoftBodyId, SoftBodies.PerIterationPostCollisionsPBDConstraintRules)
```

<a id="sym-1412176"></a>

## Chaos::Softs::FEvolution::GetUpdateLinearSystemRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 270 · function

```
TArrayView<UpdateLinearSystemFunc> Chaos::Softs::FEvolution::GetUpdateLinearSystemRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.UpdateLinearSystemRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает GetRules(SoftBodyId, SoftBodies.UpdateLinearSystemRules)
```

<a id="sym-1412177"></a>

## Chaos::Softs::FEvolution::GetUpdateLinearSystemCollisionsRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 275 · function

```
TArrayView<UpdateLinearSystemCollisionsFunc> Chaos::Softs::FEvolution::GetUpdateLinearSystemCollisionsRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.UpdateLinearSystemCollisionsRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает GetRules(SoftBodyId, SoftBodies.UpdateLinearSystemCollisionsRules)
```

<a id="sym-1412178"></a>

## Chaos::Softs::FEvolution::GetPostSubstepConstraintRulesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 280 · function

```
TArrayView<ConstraintRuleFunc> Chaos::Softs::FEvolution::GetPostSubstepConstraintRulesRange(int32 SoftBodyId)
```

Возвращает результат GetRules с аргументами SoftBodyId, SoftBodies.PostSubstepConstraintRules. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает GetRules(SoftBodyId, SoftBodies.PostSubstepConstraintRules)
```

<a id="sym-1412179"></a>

## Chaos::Softs::FEvolution::GetTime

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 286 · function

```
FSolverReal Chaos::Softs::FEvolution::GetTime() const
```

AST · строки 286–286

```
286 Возвращает Time
```

<a id="sym-1412180"></a>

## Chaos::Softs::FEvolution::GetIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 287 · function

```
int32 Chaos::Softs::FEvolution::GetIterations() const
```

AST · строки 287–287

```
287 Возвращает NumIterations
```

<a id="sym-1412181"></a>

## Chaos::Softs::FEvolution::GetMaxIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 288 · function

```
int32 Chaos::Softs::FEvolution::GetMaxIterations() const
```

AST · строки 288–288

```
288 Возвращает MaxNumIterations
```

<a id="sym-1412182"></a>

## Chaos::Softs::FEvolution::GetNumUsedIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 289 · function

```
int32 Chaos::Softs::FEvolution::GetNumUsedIterations() const
```

AST · строки 289–289

```
289 Возвращает NumUsedIterations
```

<a id="sym-1412183"></a>

## Chaos::Softs::FEvolution::GetDisableTimeDependentNumIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 290 · function

```
bool Chaos::Softs::FEvolution::GetDisableTimeDependentNumIterations() const
```

AST · строки 290–290

```
290 Возвращает bDisableTimeDependentNumIterations
```

<a id="sym-1412184"></a>

## Chaos::Softs::FEvolution::GetDoQuasistatics

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 291 · function

```
bool Chaos::Softs::FEvolution::GetDoQuasistatics() const
```

AST · строки 291–291

```
291 Возвращает bDoQuasistatics
```

<a id="sym-1412185"></a>

## Chaos::Softs::FEvolution::SetDisableTimeDependentNumIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 292 · function

```
void Chaos::Softs::FEvolution::SetDisableTimeDependentNumIterations(bool bDisable)
```

Выполняет присваивание bDisableTimeDependentNumIterations из bDisable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–292

```
292 Записывает в bDisableTimeDependentNumIterations значение bDisable
```

<a id="sym-1412186"></a>

## Chaos::Softs::FEvolution::SetSolverProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 293 · prototype

```
void Chaos::Softs::FEvolution::SetSolverProperties(const FCollectionPropertyConstFacade & PropertyCollection)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398516)

<a id="sym-1412187"></a>

## Chaos::Softs::FEvolution::TArrayRange::AddRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 300 · function

```
TArrayRange Chaos::Softs::FEvolution::TArrayRange::AddRange(TArray<ElementType> & InArray,int32 InRangeSize)
```

AST · строки 300–308

```
302 Объявляет — TArrayRange Range;
303 Записывает в Range.Offset значение InArray.Num()
304 Записывает в Range.Array значение &InArray
305 Вызывает Range.Array->AddDefaulted(InRangeSize)
306 Записывает в Range.RangeSize значение InRangeSize
307 Возвращает Range
```

<a id="sym-1412188"></a>

## Chaos::Softs::FEvolution::TArrayRange::IsValid

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 310 · function

```
bool Chaos::Softs::FEvolution::TArrayRange::IsValid() const
```

AST · строки 310–313

```
312 Возвращает RangeSize == 0 || (Array && Offset >= 0 && Offset + RangeSize <= Array->Num())
```

<a id="sym-1412189"></a>

## Chaos::Softs::FEvolution::TArrayRange::GetConstArrayView

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 315 · function

```
TConstArrayView<ElementType> Chaos::Softs::FEvolution::TArrayRange::GetConstArrayView() const
```

AST · строки 315–319

```
317 Вызывает check(IsValid())
318 Возвращает TConstArrayView<ElementType>(Array->GetData() + Offset, RangeSize)
```

<a id="sym-1412190"></a>

## Chaos::Softs::FEvolution::TArrayRange::GetArrayView

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 321 · function

```
TArrayView<ElementType> Chaos::Softs::FEvolution::TArrayRange::GetArrayView()
```

AST · строки 321–325

```
323 Вызывает check(IsValid())
324 Возвращает TArrayView<ElementType>(Array->GetData() + Offset, RangeSize)
```

<a id="sym-1412191"></a>

## Chaos::Softs::FEvolution::TArrayRange::IsEmpty

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 327 · function

```
bool Chaos::Softs::FEvolution::TArrayRange::IsEmpty() const
```

Результат определяет оператор == для левого операнда RangeSize и правого операнда 0.

AST · строки 327–327

```
327 Возвращает RangeSize == 0
```

<a id="sym-1412192"></a>

## Chaos::Softs::FEvolution::TArrayRange::GetRangeSize

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 328 · function

```
int32 Chaos::Softs::FEvolution::TArrayRange::GetRangeSize() const
```

AST · строки 328–328

```
328 Возвращает RangeSize
```

<a id="sym-1412193"></a>

## Chaos::Softs::FEvolution::FSoftBodies::FSoftBodies

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 338 · function

```
Chaos::Softs::FEvolution::FSoftBodies::FSoftBodies()
```

AST · строки 338–358

```
340 Вызывает TArrayCollection::AddArray(&Status)
341 Вызывает TArrayCollection::AddArray(&GroupId)
342 Вызывает TArrayCollection::AddArray(&ParticleRanges)
343 Вызывает TArrayCollection::AddArray(&GlobalDampings)
344 Вызывает TArrayCollection::AddArray(&LocalDamping)
345 Вызывает TArrayCollection::AddArray(&UsePerParticleDamping)
346 Вызывает TArrayCollection::AddArray(&LinearSystems)
348 Вызывает TArrayCollection::AddArray(&PreSubstepParallelInits)
349 Вызывает TArrayCollection::AddArray(&PBDExternalForceRules)
350 Вызывает TArrayCollection::AddArray(&PostInitialGuessParallelInits)
351 Вызывает TArrayCollection::AddArray(&PreSubstepConstraintRules)
352 Вызывает TArrayCollection::AddArray(&PerIterationPBDConstraintRules)
353 Вызывает TArrayCollection::AddArray(&PerIterationCollisionPBDConstraintRules)
354 Вызывает TArrayCollection::AddArray(&PerIterationPostCollisionsPBDConstraintRules)
355 Вызывает TArrayCollection::AddArray(&UpdateLinearSystemRules)
356 Вызывает TArrayCollection::AddArray(&UpdateLinearSystemCollisionsRules)
357 Вызывает TArrayCollection::AddArray(&PostSubstepConstraintRules)
```

<a id="sym-1412194"></a>

## Chaos::Softs::FEvolution::FSoftBodies::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 360 · function

```
void Chaos::Softs::FEvolution::FSoftBodies::Reset()
```

Передаёт управление ResizeHelper с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает ResizeHelper(0)
```

<a id="sym-1412195"></a>

## Chaos::Softs::FEvolution::FSoftBodies::AddSoftBody

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 365 · function

```
int32 Chaos::Softs::FEvolution::FSoftBodies::AddSoftBody()
```

AST · строки 365–370

```
367 Объявляет — const int32 Offset = Size();
368 Вызывает AddElementsHelper(1)
369 Возвращает Offset
```

<a id="sym-1412196"></a>

## Chaos::Softs::FEvolution::FCollisionBodyRanges::FCollisionBodyRanges

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 402 · function

```
Chaos::Softs::FEvolution::FCollisionBodyRanges::FCollisionBodyRanges()
```

AST · строки 402–407

```
404 Вызывает TArrayCollection::AddArray(&Status)
405 Вызывает TArrayCollection::AddArray(&GroupId)
406 Вызывает TArrayCollection::AddArray(&ParticleRanges)
```

<a id="sym-1412197"></a>

## Chaos::Softs::FEvolution::FCollisionBodyRanges::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 409 · function

```
void Chaos::Softs::FEvolution::FCollisionBodyRanges::Reset()
```

Передаёт управление ResizeHelper с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает ResizeHelper(0)
```

<a id="sym-1412198"></a>

## Chaos::Softs::FEvolution::FCollisionBodyRanges::AddRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 414 · function

```
int32 Chaos::Softs::FEvolution::FCollisionBodyRanges::AddRange()
```

AST · строки 414–419

```
416 Объявляет — const int32 Offset = Size();
417 Вызывает AddElementsHelper(1)
418 Возвращает Offset
```

<a id="sym-1412199"></a>

## Chaos::Softs::FEvolution::FGroups::FGroups

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 435 · function

```
Chaos::Softs::FEvolution::FGroups::FGroups()
```

AST · строки 435–441

```
437 Вызывает TArrayCollection::AddArray(&SoftBodies)
438 Вызывает TArrayCollection::AddArray(&ActiveSoftBodies)
439 Вызывает TArrayCollection::AddArray(&ActiveCollisionParticleRanges)
440 Вызывает TArrayCollection::AddArray(&SolverContexts)
```

<a id="sym-1412200"></a>

## Chaos::Softs::FEvolution::FGroups::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 443 · function

```
void Chaos::Softs::FEvolution::FGroups::Reset()
```

Передаёт управление ResizeHelper с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 443–446

```
445 Вызывает ResizeHelper(0)
```

<a id="sym-1412201"></a>

## Chaos::Softs::FEvolution::FGroups::AddGroupsToSize

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 448 · function

```
void Chaos::Softs::FEvolution::FGroups::AddGroupsToSize(uint32 DesiredSize)
```

AST · строки 448–454

```
450 Если (ensure(DesiredSize >= Size()))
452   Вызывает ResizeHelper((int32)DesiredSize)
```

<a id="sym-1412202"></a>

## Chaos::Softs::FEvolution::FLinearSystemParameters::FLinearSystemParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 467 · function

```
Chaos::Softs::FEvolution::FLinearSystemParameters::FLinearSystemParameters()
```

AST · строки 467–469

```
468 Инициализирует — : Base()
469 Пустое тело функции.
```

<a id="sym-1412203"></a>

## Chaos::Softs::FEvolution::FLinearSystemParameters::FLinearSystemParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 471 · function

```
Chaos::Softs::FEvolution::FLinearSystemParameters::FLinearSystemParameters(const FCollectionPropertyConstFacade & PropertyCollection,bool bInXPBDInitialGuess)
```

AST · строки 471–477

```
472 Инициализирует — : Base(GetDoQuasistatics(PropertyCollection, false) , bInXPBDInitialGuess , GetMaxNumCGIterations(PropertyCollection, DefaultMaxNumCGIterations) , GetCGResidualTolerance(PropertyCollection, DefaultCGTolerance) , GetCheckCGResidual(PropertyCollection, bDefaultCheckCGResidual))
477 Пустое тело функции.
```

<a id="sym-1412204"></a>

## Chaos::Softs::FEvolution::FLinearSystemParameters::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 479 · function

```
void Chaos::Softs::FEvolution::FLinearSystemParameters::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,bool bInXPBDInitialGuess)
```

AST · строки 479–486

```
481 Записывает в bXPBDInitialGuess значение bInXPBDInitialGuess
482 Записывает в bDoQuasistatics значение GetDoQuasistatics(PropertyCollection, false)
483 Записывает в MaxNumCGIterations значение GetMaxNumCGIterations(PropertyCollection, DefaultMaxNumCGIterations)
484 Записывает в CGResidualTolerance значение GetCGResidualTolerance(PropertyCollection, DefaultCGTolerance)
485 Записывает в bCheckCGResidual значение GetCheckCGResidual(PropertyCollection, bDefaultCheckCGResidual)
```

<a id="sym-1412205"></a>

## Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 488 · prototype

```
Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(DoQuasistatics,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412206"></a>

## Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 489 · prototype

```
Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxNumCGIterations,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412207"></a>

## Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 490 · prototype

```
Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(CGResidualTolerance,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412208"></a>

## Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 491 · prototype

```
Chaos::Softs::FEvolution::FLinearSystemParameters::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(CheckCGResidual,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412209"></a>

## Chaos::Softs::FEvolution::AllocateRules

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 495 · function

```
void Chaos::Softs::FEvolution::AllocateRules(int32 SoftBodyId,int32 NumRules,TArrayCollectionArray<TArray<RuleFunc>> & RuleArray)
```

AST · строки 495–499

```
497 Вызывает check(RuleArray[SoftBodyId].IsEmpty())
498 Вызывает RuleArray[SoftBodyId].SetNum(NumRules)
```

<a id="sym-1412210"></a>

## Chaos::Softs::FEvolution::GetRules

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 502 · function

```
TArrayView<RuleFunc> Chaos::Softs::FEvolution::GetRules(int32 SoftBodyId,TArrayCollectionArray<TArray<RuleFunc>> & RuleArray)
```

AST · строки 502–505

```
504 Возвращает TArrayView<RuleFunc>(RuleArray[SoftBodyId])
```

<a id="sym-1412211"></a>

## Chaos::Softs::FEvolution::AdvanceOneTimeStepInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 507 · prototype

```
void Chaos::Softs::FEvolution::AdvanceOneTimeStepInternal(const FSolverReal Dt,const int32 TimeDependentNumIterations,uint32 GroupId)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398519)

<a id="sym-1412212"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 547 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(DampingCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412213"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 548 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(LocalDampingCoefficient,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412214"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 549 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(MaxNumIterations,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412215"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 550 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(NumIterations,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412216"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 551 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(DoQuasistatics,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412217"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 552 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(SolverFrequency,float)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412218"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 553 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(EnableForceBasedSolver,bool)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412219"></a>

## Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolution.h, строка 554 · prototype

```
Chaos::Softs::FEvolution::UE_CHAOS_DECLARE_INDEXLESS_PROPERTYCOLLECTION_NAME(NumNewtonIterations,int32)
```

[Одноимённые определения макроса](macros.md#macro-1908)

<a id="sym-1412220"></a>

## Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 15 · prototype

```
Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412221"></a>

## Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 16 · function

```
Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters(bool bInDoQuasistatics,bool bInXPBDInitialGuess,int32 InMaxNumCGIterations,FSolverReal InCGResidualTolerance,bool bInCheckResidual)
```

AST · строки 16–27

```
22 Инициализирует — : bDoQuasistatics(bInDoQuasistatics) , bXPBDInitialGuess(bInXPBDInitialGuess) , MaxNumCGIterations(InMaxNumCGIterations) , CGResidualTolerance(InCGResidualTolerance) , bCheckCGResidual(bInCheckResidual)
27 Пустое тело функции.
```

<a id="sym-1412222"></a>

## Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 28 · prototype

```
Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters(const FEvolutionLinearSystemSolverParameters &)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412223"></a>

## Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 29 · prototype

```
Chaos::Softs::FEvolutionLinearSystemSolverParameters::FEvolutionLinearSystemSolverParameters(FEvolutionLinearSystemSolverParameters &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412224"></a>

## Chaos::Softs::FEvolutionLinearSystemSolverParameters::~FEvolutionLinearSystemSolverParameters

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 30 · prototype

```
Chaos::Softs::FEvolutionLinearSystemSolverParameters::~FEvolutionLinearSystemSolverParameters()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412225"></a>

## Chaos::Softs::FEvolutionLinearSystemSolverParameters::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 31 · prototype

```
FEvolutionLinearSystemSolverParameters & Chaos::Softs::FEvolutionLinearSystemSolverParameters::operator =(const FEvolutionLinearSystemSolverParameters &)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412226"></a>

## Chaos::Softs::FEvolutionLinearSystemSolverParameters::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 32 · prototype

```
FEvolutionLinearSystemSolverParameters & Chaos::Softs::FEvolutionLinearSystemSolverParameters::operator =(FEvolutionLinearSystemSolverParameters &&)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412227"></a>

## Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 47 · prototype

```
Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398522)

<a id="sym-1412228"></a>

## Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 48 · prototype

```
Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412229"></a>

## Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 49 · prototype

```
Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem(const FEvolutionLinearSystem &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412230"></a>

## Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 50 · function

```
Chaos::Softs::FEvolutionLinearSystem::FEvolutionLinearSystem(FEvolutionLinearSystem && Other)
```

AST · строки 50–57

```
51 Инициализирует — : Parameters(Other.Parameters) , NumCompactIndices(Other.NumCompactIndices) , CompactifiedIndices(MoveTemp(Other.CompactifiedIndices)) , RHS(MoveTemp(Other.RHS)) , Matrix(MoveTemp(Other.Matrix)) , bDfDxTimesVTerm(Other.bDfDxTimesVTerm)
57 Пустое тело функции.
```

<a id="sym-1412231"></a>

## Chaos::Softs::FEvolutionLinearSystem::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 58 · prototype

```
FEvolutionLinearSystem & Chaos::Softs::FEvolutionLinearSystem::operator =(const FEvolutionLinearSystem &)
```

Явное объявление · строки 58–58

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412232"></a>

## Chaos::Softs::FEvolutionLinearSystem::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 59 · function

```
FEvolutionLinearSystem & Chaos::Softs::FEvolutionLinearSystem::operator =(FEvolutionLinearSystem && Other)
```

Границы Ctags · строки 59–68

```
61 Записывает в Parameters значение Other.Parameters
62 Записывает в NumCompactIndices значение Other.NumCompactIndices
63 Записывает в CompactifiedIndices значение MoveTemp(Other.CompactifiedIndices)
64 Записывает в RHS значение MoveTemp(Other.RHS)
65 Записывает в Matrix значение MoveTemp(Other.Matrix)
66 Записывает в bDfDxTimesVTerm значение Other.bDfDxTimesVTerm
67 Возвращает *this
```

<a id="sym-1412233"></a>

## Chaos::Softs::FEvolutionLinearSystem::~FEvolutionLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 70 · prototype

```
Chaos::Softs::FEvolutionLinearSystem::~FEvolutionLinearSystem()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412234"></a>

## Chaos::Softs::FEvolutionLinearSystem::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 72 · prototype

```
void Chaos::Softs::FEvolutionLinearSystem::Init(const FSolverParticlesRange & Particles,const FSolverReal Dt,bool bInFirstNewtonIteration,const FEvolutionLinearSystemSolverParameters & Params)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398524)

<a id="sym-1412235"></a>

## Chaos::Softs::FEvolutionLinearSystem::ReserveForParallelAdd

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 74 · function

```
void Chaos::Softs::FEvolutionLinearSystem::ReserveForParallelAdd(const int32 NumDiagonalEntries,const int32 NumOffDiagonalEntries)
```

Передаёт управление Matrix.ReserveForParallelAdd с аргументами NumDiagonalEntries, NumOffDiagonalEntries. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Matrix.ReserveForParallelAdd(NumDiagonalEntries, NumOffDiagonalEntries)
```

<a id="sym-1412236"></a>

## Chaos::Softs::FEvolutionLinearSystem::AddForce

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 79 · prototype

```
void Chaos::Softs::FEvolutionLinearSystem::AddForce(const FSolverParticlesRange & Particles,const FSolverVec3 & Force,int32 ParticleIndex,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398525)

<a id="sym-1412237"></a>

## Chaos::Softs::FEvolutionLinearSystem::AddSymmetricForceDerivative

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 86 · prototype

```
void Chaos::Softs::FEvolutionLinearSystem::AddSymmetricForceDerivative(const FSolverParticlesRange & Particles,const FSolverMatrix33 * const Df1Dx2,const FSolverMatrix33 * const Df1Dv2,int32 ParticleIndex1,int32 ParticleIndex2,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398526)

Комментарий исходника

```
Df1Dx2 is Derivative of F for ParticleIndex1 with respect to X of Particle2.
Components of Df1Dx2 are Df1Dx2[j][i] = DF1_i / DX2_j
This is consistent with UnrealMath which assumes row-major matrices and treats positions as row vectors (left multiply)

We're assuming all forces are symmetric. This will add Df1Dfx2 and Df2Dfx1 = Df1Dfx2^T (and same for Df2Dv1 = Df1Dv2^T) when ParticleIndex1 != ParticleIndex2
```

<a id="sym-1412238"></a>

## Chaos::Softs::FEvolutionLinearSystem::Solve

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 88 · prototype

```
bool Chaos::Softs::FEvolutionLinearSystem::Solve(FSolverParticlesRange & Particles,const FSolverReal Dt)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398527)

<a id="sym-1412239"></a>

## Chaos::Softs::FEvolutionLinearSystem::GetLastSolveIterations

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 90 · function

```
int32 Chaos::Softs::FEvolutionLinearSystem::GetLastSolveIterations() const
```

AST · строки 90–93

```
92 Возвращает LastSolveIterations
```

<a id="sym-1412240"></a>

## Chaos::Softs::FEvolutionLinearSystem::GetLastSolveError

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 95 · function

```
FSolverReal Chaos::Softs::FEvolutionLinearSystem::GetLastSolveError() const
```

AST · строки 95–98

```
97 Возвращает LastSolveError
```

<a id="sym-1412241"></a>

## Chaos::Softs::FEvolutionLinearSystem::RequiresSPDForceDerivatives

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 100 · function

```
bool Chaos::Softs::FEvolutionLinearSystem::RequiresSPDForceDerivatives() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–104

```
103 Возвращает true
```

<a id="sym-1412242"></a>

## Chaos::Softs::FEvolutionLinearSystem::CalculateCompactIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsEvolutionLinearSystem.h, строка 106 · prototype

```
void Chaos::Softs::FEvolutionLinearSystem::CalculateCompactIndices(const FSolverParticlesRange & Particles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398523)

<a id="sym-1412243"></a>

## Chaos::Softs::FExternalForcesBase::FExternalForcesBase

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 16 · function

```
Chaos::Softs::FExternalForcesBase::FExternalForcesBase(const FSolverParticlesRange & Particles,const FSolverVec3 & InGravity,const FSolverVec2 & InGravityScale,const TConstArrayView<FRealSingle> & InGravityScaleMultipliers,const TArray<FSolverVec3> & InNormals)
```

AST · строки 16–32

```
21 Инициализирует — : Gravity(InGravity) , bApplyGravityScale(true) , GravityScale(InGravityScale, InGravityScaleMultipliers, Particles.GetRangeSize()) , FictitiousAngularVelocity(0.f) , ReferenceSpaceLocation(0.f) , bUsePointBasedWindModel(false) , PointBasedWind(0.f) , LegacyWindAdaptation(0.f) , Normals(InNormals)
32 Пустое тело функции.
```

<a id="sym-1412244"></a>

## Chaos::Softs::FExternalForcesBase::~FExternalForcesBase

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 34 · prototype

```
Chaos::Softs::FExternalForcesBase::~FExternalForcesBase()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412245"></a>

## Chaos::Softs::FExternalForcesBase::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 36 · function

```
void Chaos::Softs::FExternalForcesBase::Apply(FSolverParticlesRange & Particles,const FSolverReal Dt) const
```

AST · строки 36–80

```
38 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FExternalForcesBase_Apply)
39 Объявляет — FSolverVec3* const Acceleration = Particles.GetAcceleration().GetData();
40 Объявляет — const FSolverReal* const InvM = Particles.GetInvM().GetData();
41 Объявляет — const FSolverVec3* const X = Particles.XArray().GetData();
42 Объявляет — const FSolverVec3* const V = Particles.GetV().GetData();
43 Объявляет — const FSolverVec3* const N = Particles.GetConstArrayView(Normals).GetData();
45 Объявляет — const bool bHasFictitiousForces = !FictitiousAngularVelocity.IsNearlyZero();
47 Объявляет — const bool bHasPerParticleGravity = HasPerParticleGravity();
48 Объявляет — const FSolverReal GravityScaleConstant = bApplyGravityScale ? (FSolverReal)GravityScale : (FSolverReal)1.f;
49 Объявляет — const FSolverVec2& GravityScaleOffsetRange = GravityScale.GetOffsetRange();
50 Объявляет — const FSolverReal* const GravityScaleMultipliers = GravityScale.GetMapValues().GetData();
51 Вызывает check(!bHasPerParticleGravity || (GravityScale.GetMapValues().Num() == Particles.GetRangeSize()))
53 Цикл — for (int32 Index = 0; Index < Particles.GetRangeSize(); ++Index)
55   Если (InvM[Index] != (FSolverReal)0.)
57     Объявляет — const FSolverReal PerParticleGravityScale = bHasPerParticleGravity ? GravityScaleOffsetRange[0] + GravityScaleOffsetRange[1] * GravityScaleMultipliers[Index] : GravityScaleConstant;
59     Записывает в Acceleration[Index] значение PerParticleGravityScale * Gravity
61     Если (bHasFictitiousForces)
64       Обновляет Acceleration[Index] операцией -= с FSolverVec3::CrossProduct(FictitiousAngularVelocity, FSolverVec3::CrossProduct(FictitiousAngularVelocity, X[Index] - ReferenceSpaceLocation))
66     Если (bUsePointBasedWindModel)
68       Объявляет — const FSolverVec3 VelocityDelta = PointBasedWind - V[Index];
69       Объявляет — FSolverVec3 Direction = VelocityDelta;
70       Если (Direction.Normalize())
73         Объявляет — const FSolverReal DirectionDot = FSolverVec3::DotProduct(Direction, N[Index]);
74         Объявляет — const FSolverReal ScaleFactor = FMath::Min(1.f, FMath::Abs(DirectionDot) * LegacyWindAdaptation);
75         Обновляет Acceleration[Index] операцией += с VelocityDelta * ScaleFactor
```

<a id="sym-1412246"></a>

## Chaos::Softs::FExternalForcesBase::UpdateLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 82 · function

```
void Chaos::Softs::FExternalForcesBase::UpdateLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,FEvolutionLinearSystem & LinearSystem) const
```

AST · строки 82–126

```
84 Объявляет — const FSolverReal* const InvM = Particles.GetInvM().GetData();
85 Объявляет — const FSolverReal* const M = Particles.GetM().GetData();
86 Объявляет — const FSolverVec3* const X = Particles.XArray().GetData();
87 Объявляет — const FSolverVec3* const V = Particles.GetV().GetData();
88 Объявляет — const FSolverVec3* const N = Particles.GetConstArrayView(Normals).GetData();
90 Объявляет — const bool bHasFictitiousForces = !FictitiousAngularVelocity.IsNearlyZero();
92 Объявляет — const bool bHasPerParticleGravity = HasPerParticleGravity();
93 Объявляет — const FSolverReal GravityScaleConstant = bApplyGravityScale ? (FSolverReal)GravityScale : (FSolverReal)1.f;
94 Объявляет — const FSolverVec2& GravityScaleOffsetRange = GravityScale.GetOffsetRange();
95 Объявляет — const FSolverReal* const GravityScaleMultipliers = GravityScale.GetMapValues().GetData();
96 Вызывает check(!bHasPerParticleGravity || (GravityScale.GetMapValues().Num() == Particles.GetRangeSize()))
98 Цикл — for (int32 Index = 0; Index < Particles.GetRangeSize(); ++Index)
100   Если (InvM[Index] != (FSolverReal)0.)
102     Объявляет — const FSolverReal PerParticleGravityScale = bHasPerParticleGravity ? GravityScaleOffsetRange[0] + GravityScaleOffsetRange[1] * GravityScaleMultipliers[Index] : GravityScaleConstant;
104     Объявляет — FSolverVec3 Force = Gravity * M[Index] * PerParticleGravityScale;
106     Если (bHasFictitiousForces)
109       Обновляет Force операцией -= с FSolverVec3::CrossProduct(FictitiousAngularVelocity, FSolverVec3::CrossProduct(FictitiousAngularVelocity, X[Index] - ReferenceSpaceLocation)) * M[Index]
111     Если (bUsePointBasedWindModel)
113       Объявляет — const FSolverVec3 VelocityDelta = PointBasedWind - V[Index];
114       Объявляет — FSolverVec3 Direction = VelocityDelta;
115       Если (Direction.Normalize())
118         Объявляет — const FSolverReal DirectionDot = FSolverVec3::DotProduct(Direction, N[Index]);
119         Объявляет — const FSolverReal ScaleFactor = FMath::Min(1.f, FMath::Abs(DirectionDot) * LegacyWindAdaptation);
120         Обновляет Force операцией += с VelocityDelta * ScaleFactor * M[Index]
123     Вызывает LinearSystem.AddForce(Particles, Force, Index, Dt)
```

<a id="sym-1412247"></a>

## Chaos::Softs::FExternalForcesBase::UsePointBasedWindModel

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 128 · function

```
bool Chaos::Softs::FExternalForcesBase::UsePointBasedWindModel() const
```

AST · строки 128–128

```
128 Возвращает bUsePointBasedWindModel
```

<a id="sym-1412248"></a>

## Chaos::Softs::FExternalForcesBase::GetGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 129 · function

```
const FSolverVec3 & Chaos::Softs::FExternalForcesBase::GetGravity() const
```

Границы Ctags · строки 129–129

```
129 Возвращает Gravity
```

<a id="sym-1412249"></a>

## Chaos::Softs::FExternalForcesBase::HasPerParticleGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 130 · function

```
bool Chaos::Softs::FExternalForcesBase::HasPerParticleGravity() const
```

AST · строки 130–130

```
130 Возвращает bApplyGravityScale && GravityScale.HasWeightMap()
```

<a id="sym-1412250"></a>

## Chaos::Softs::FExternalForcesBase::GetScaledGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 131 · function

```
FSolverVec3 Chaos::Softs::FExternalForcesBase::GetScaledGravity(int32 ParticleIndex) const
```

AST · строки 131–135

```
133 Объявляет — const FSolverReal ParticleGravityScale = bApplyGravityScale ? (GravityScale.HasWeightMap() ? GravityScale[ParticleIndex] : GravityScale.GetLow()) : (FSolverReal)1.f;
134 Возвращает Gravity * ParticleGravityScale
```

<a id="sym-1412251"></a>

## Chaos::Softs::FExternalForcesBase::GetFictitiousAngularVelocity

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 136 · function

```
const FSolverVec3 & Chaos::Softs::FExternalForcesBase::GetFictitiousAngularVelocity() const
```

Границы Ctags · строки 136–136

```
136 Возвращает FictitiousAngularVelocity
```

<a id="sym-1412252"></a>

## Chaos::Softs::FExternalForcesBase::GetReferenceSpaceLocation

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 137 · function

```
const FSolverVec3 & Chaos::Softs::FExternalForcesBase::GetReferenceSpaceLocation() const
```

Границы Ctags · строки 137–137

```
137 Возвращает ReferenceSpaceLocation
```

<a id="sym-1412253"></a>

## Chaos::Softs::FExternalForces::FExternalForces

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 162 · function

```
Chaos::Softs::FExternalForces::FExternalForces(const FSolverParticlesRange & Particles,const TArray<FSolverVec3> & InNormals,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 162–182

```
166 Инициализирует — : Base(Particles, FSolverVec3((FSolverReal)0.f, (FSolverReal)0.f, DefaultGravityZOverride), FSolverVec2(GetWeightedFloatGravityScale(PropertyCollection, DefaultGravityScale)), WeightMaps.FindRef(GetGravityScaleString(PropertyCollection, GravityScaleName.ToString())), InNormals ) , ParticleCount(Particles.GetRangeSize()) , WorldGravityMultiplier((FSolverReal)1.f) , SolverGravity((FSolverReal)0.f, (FSolverReal)0.f, DefaultGravityZOverride) , bPerSoftBodyGravityOverrideEnabled(true) , FictitiousAngularVelocityNoScale(0.f) , UseGravityOverrideIndex(PropertyCollection) , GravityOverrideIndex(PropertyCollection) , GravityScaleIndex(PropertyCollection) , FictitiousAngularScaleIndex(PropertyCollection) , UsePointBasedWindModelIndex(PropertyCollection)
182 Пустое тело функции.
```

<a id="sym-1412254"></a>

## Chaos::Softs::FExternalForces::SetWorldGravityMultiplier

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 184 · function

```
void Chaos::Softs::FExternalForces::SetWorldGravityMultiplier(FSolverReal InWorldGravityMultiplier)
```

Выполняет присваивание WorldGravityMultiplier из InWorldGravityMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в WorldGravityMultiplier значение InWorldGravityMultiplier
```

<a id="sym-1412255"></a>

## Chaos::Softs::FExternalForces::SetSolverGravityProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 185 · function

```
void Chaos::Softs::FExternalForces::SetSolverGravityProperties(const FSolverVec3 & InSolverGravity,bool bInPerSoftBodyGravityOverrideEnabled)
```

AST · строки 185–189

```
187 Записывает в SolverGravity значение InSolverGravity
188 Записывает в bPerSoftBodyGravityOverrideEnabled значение bInPerSoftBodyGravityOverrideEnabled
```

<a id="sym-1412256"></a>

## Chaos::Softs::FExternalForces::SetFictitiousForcesData

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 190 · function

```
void Chaos::Softs::FExternalForces::SetFictitiousForcesData(const FSolverVec3 & InFictitiousAngularVelocityNoScale,const FSolverVec3 & InReferenceSpaceLocation)
```

AST · строки 190–194

```
192 Записывает в FictitiousAngularVelocityNoScale значение InFictitiousAngularVelocityNoScale
193 Записывает в ReferenceSpaceLocation значение InReferenceSpaceLocation
```

<a id="sym-1412257"></a>

## Chaos::Softs::FExternalForces::SetSolverWind

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 195 · function

```
void Chaos::Softs::FExternalForces::SetSolverWind(const FSolverVec3 & SolverWind,const FSolverReal InLegacyWindAdaptation)
```

AST · строки 195–199

```
197 Записывает в PointBasedWind значение SolverWind
198 Записывает в LegacyWindAdaptation значение InLegacyWindAdaptation
```

<a id="sym-1412258"></a>

## Chaos::Softs::FExternalForces::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 202 · function

```
void Chaos::Softs::FExternalForces::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

AST · строки 202–229

```
205 Объявляет — const bool bUseGravityOverride = UseGravityOverrideIndex != INDEX_NONE ? GetUseGravityOverride(PropertyCollection) : bDefaultUseGravityOverride;
206 Объявляет — const FSolverVec3 GravityOverride = GravityOverrideIndex != INDEX_NONE ? FSolverVec3(GetGravityOverride(PropertyCollection)) : FSolverVec3(0.f, 0.f, DefaultGravityZOverride);
208 Вызывает CalculateGravity(bUseGravityOverride, GravityOverride)
210 Если (IsGravityScaleMutable(PropertyCollection))
212   Объявляет — const FSolverVec2 WeightedValue(GetWeightedFloatGravityScale(PropertyCollection));
213   Если (IsGravityScaleStringDirty(PropertyCollection))
215     Объявляет — const FString& WeightMapName = GetGravityScaleString(PropertyCollection);
216     Записывает в GravityScale значение FPBDFlatWeightMap(WeightedValue, WeightMaps.FindRef(WeightMapName), ParticleCount)
218   Иначе
220     Вызывает GravityScale.SetWeightedValue(WeightedValue)
224 Объявляет — const FSolverReal FictitiousAngularScale = FMath::Min((FSolverReal)2., FictitiousAngularScaleIndex != INDEX_NONE ? GetFictitiousAngularScale(PropertyCollection) : DefaultFictitiousAngularScale);
226 Записывает в FictitiousAngularVelocity значение FictitiousAngularVelocityNoScale * FictitiousAngularScale
228 Записывает в bUsePointBasedWindModel значение UsePointBasedWindModelIndex != INDEX_NONE ? GetUsePointBasedWindModel(PropertyCollection) : bDefaultUsePointBasedWindModel
```

<a id="sym-1412259"></a>

## Chaos::Softs::FExternalForces::CalculateGravity

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 231 · function

```
void Chaos::Softs::FExternalForces::CalculateGravity(bool bUseGravityOverride,const FSolverVec3 & GravityOverride)
```

AST · строки 231–235

```
233 Записывает в bApplyGravityScale значение !(bPerSoftBodyGravityOverrideEnabled && bUseGravityOverride)
234 Записывает в Gravity значение (bApplyGravityScale ? SolverGravity : GravityOverride) * WorldGravityMultiplier
```

<a id="sym-1412260"></a>

## Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 249 · prototype

```
Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UseGravityOverride,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412261"></a>

## Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 250 · prototype

```
Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(GravityOverride,FVector3f)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412262"></a>

## Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 251 · prototype

```
Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(GravityScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412263"></a>

## Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 252 · prototype

```
Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(FictitiousAngularScale,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412264"></a>

## Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsExternalForces.h, строка 253 · prototype

```
Chaos::Softs::FExternalForces::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(UsePointBasedWindModel,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412265"></a>

## Chaos::Softs::FMultiResConstraints::IsEnabled

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 16 · function

```
bool Chaos::Softs::FMultiResConstraints::IsEnabled(const FCollectionPropertyConstFacade & PropertyCollection)
```

Возвращает результат IsMultiResStiffnessEnabled с аргументами PropertyCollection, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает IsMultiResStiffnessEnabled(PropertyCollection, false)
```

<a id="sym-1412266"></a>

## Chaos::Softs::FMultiResConstraints::FMultiResConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 24 · function

```
Chaos::Softs::FMultiResConstraints::FMultiResConstraints(const FSolverParticlesRange & FineParticles,const int32 InCoarseSoftBodyId,const FTriangleMesh & InCoarseMesh,TArray<TVec4<FSolverReal>> && InCoarseToFinePositionBaryCoordsAndDist,TArray<TVec3<int32>> && InCoarseToFineSourceMeshVertIndices,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps,const FCollectionPropertyConstFacade & PropertyCollection)
```

AST · строки 24–58

```
32 Инициализирует — : NumParticles(FineParticles.Size()) , CoarseSoftBodyId(InCoarseSoftBodyId) , CoarseMesh(InCoarseMesh) , CoarseToFinePositionBaryCoordsAndDist(MoveTemp(InCoarseToFinePositionBaryCoordsAndDist)) , CoarseToFineSourceMeshVertIndices(MoveTemp(InCoarseToFineSourceMeshVertIndices)) , bUseXPBD(GetMultiResUseXPBD(PropertyCollection, false)) , Stiffness( FSolverVec2(GetWeightedFloatMultiResStiffness(PropertyCollection, 1.f)), WeightMaps.FindRef(GetMultiResStiffnessString(PropertyCollection, MultiResStiffnessName.ToString())), NumParticles, FPBDStiffness::DefaultTableSize, FPBDStiffness::DefaultParameterFitBase, bUseXPBD ? MaxStiffness : (FSolverReal)1.f) , VelocityTargetStiffness( FSolverVec2(GetWeightedFloatMultiResVelocityTargetStiffness(PropertyCollection, 1.f)), WeightMaps.FindRef(GetMultiResVelocityTargetStiffnessString(PropertyCollection, MultiResVelocityTargetStiffnessName.ToString())), NumParticles, FPBDStiffness::DefaultTableSize, FPBDStiffness::DefaultParameterFitBase, bUseXPBD ? MaxStiffness : (FSolverReal)1.f) , MultiResUseXPBDIndex(PropertyCollection) , MultiResStiffnessIndex(PropertyCollection) , MultiResVelocityTargetStiffnessIndex(PropertyCollection)
56 Вызывает check(NumParticles == CoarseToFinePositionBaryCoordsAndDist.Num())
57 Вызывает check(NumParticles == CoarseToFineSourceMeshVertIndices.Num())
```

<a id="sym-1412267"></a>

## Chaos::Softs::FMultiResConstraints::~FMultiResConstraints

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 60 · prototype

```
Chaos::Softs::FMultiResConstraints::~FMultiResConstraints()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412268"></a>

## Chaos::Softs::FMultiResConstraints::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 62 · function

```
void Chaos::Softs::FMultiResConstraints::Init() const
```

AST · строки 62–69

```
64 Если (bUseXPBD)
66   Вызывает Lambdas.Reset()
67   Вызывает Lambdas.SetNumZeroed(NumParticles)
```

<a id="sym-1412269"></a>

## Chaos::Softs::FMultiResConstraints::ApplyProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 71 · function

```
void Chaos::Softs::FMultiResConstraints::ApplyProperties(const FSolverReal Dt,const int32 NumIterations)
```

AST · строки 71–83

```
73 Если (bUseXPBD)
75   Вызывает Stiffness.ApplyXPBDValues(MaxStiffness)
76   Вызывает VelocityTargetStiffness.ApplyXPBDValues(MaxStiffness)
78 Иначе
80   Вызывает Stiffness.ApplyPBDValues(Dt, NumIterations)
81   Вызывает VelocityTargetStiffness.ApplyPBDValues(Dt, NumIterations)
```

<a id="sym-1412270"></a>

## Chaos::Softs::FMultiResConstraints::UpdateFineTargets

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 85 · prototype

```
void Chaos::Softs::FMultiResConstraints::UpdateFineTargets(const FSolverParticlesRange & CoarseParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398531)

<a id="sym-1412271"></a>

## Chaos::Softs::FMultiResConstraints::SetProperties

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 88 · prototype

```
void Chaos::Softs::FMultiResConstraints::SetProperties(const FCollectionPropertyConstFacade & PropertyCollection,const TMap<FString,TConstArrayView<FRealSingle>> & WeightMaps)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398528)

Комментарий исходника

```
Update stiffness values
```

<a id="sym-1412272"></a>

## Chaos::Softs::FMultiResConstraints::Apply

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 91 · prototype

```
void Chaos::Softs::FMultiResConstraints::Apply(FSolverParticlesRange & FineParticles,const FSolverReal Dt) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398530)

<a id="sym-1412273"></a>

## Chaos::Softs::FMultiResConstraints::GetFineTargetPositions

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 93 · function

```
const TArray<FSolverVec3> & Chaos::Softs::FMultiResConstraints::GetFineTargetPositions() const
```

Границы Ctags · строки 93–93

```
93 Возвращает FineTargetPositions
```

<a id="sym-1412274"></a>

## Chaos::Softs::FMultiResConstraints::GetCoarseSoftBodyId

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 94 · function

```
int32 Chaos::Softs::FMultiResConstraints::GetCoarseSoftBodyId() const
```

AST · строки 94–94

```
94 Возвращает CoarseSoftBodyId
```

<a id="sym-1412275"></a>

## Chaos::Softs::FMultiResConstraints::GetCoarseMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 95 · function

```
const FTriangleMesh & Chaos::Softs::FMultiResConstraints::GetCoarseMesh() const
```

Границы Ctags · строки 95–95

```
95 Возвращает CoarseMesh
```

<a id="sym-1412276"></a>

## Chaos::Softs::FMultiResConstraints::IsConstraintActive

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 96 · function

```
bool Chaos::Softs::FMultiResConstraints::IsConstraintActive(const int32 ParticleIndex) const
```

AST · строки 96–101

```
98 Объявляет — const FSolverReal StiffnessValue = Stiffness.HasWeightMap() ? Stiffness[ParticleIndex] : (FSolverReal)Stiffness;
99 Объявляет — const FSolverReal VelocityStiffnessValue = VelocityTargetStiffness.HasWeightMap() ? VelocityTargetStiffness[ParticleIndex] : (FSolverReal)VelocityTargetStiffness;
100 Возвращает StiffnessValue > 0.f || VelocityStiffnessValue > 0.f
```

<a id="sym-1412277"></a>

## Chaos::Softs::FMultiResConstraints::ApplyHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 104 · prototype

```
void Chaos::Softs::FMultiResConstraints::ApplyHelper(FSolverParticlesRange & Particles,const FSolverReal Dt,const int32 ConstraintIndex,const FSolverReal ExpStiffnessValue,const FSolverReal ExpVelocityTargetStiffnessValue) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398529)

<a id="sym-1412278"></a>

## Chaos::Softs::FMultiResConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 125 · prototype

```
Chaos::Softs::FMultiResConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(MultiResUseXPBD,bool)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412279"></a>

## Chaos::Softs::FMultiResConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 126 · prototype

```
Chaos::Softs::FMultiResConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(MultiResStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412280"></a>

## Chaos::Softs::FMultiResConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsMultiResConstraints.h, строка 127 · prototype

```
Chaos::Softs::FMultiResConstraints::UE_CHAOS_DECLARE_PROPERTYCOLLECTION_NAME(MultiResVelocityTargetStiffness,float)
```

[Одноимённые определения макроса](macros.md#macro-1909)

<a id="sym-1412281"></a>

## Chaos::Softs::FSolverCollisionParticles::FSolverCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 14 · function

```
Chaos::Softs::FSolverCollisionParticles::FSolverCollisionParticles()
```

AST · строки 14–19

```
15 Инициализирует — : TSimpleGeometryParticles<FSolverReal, 3>()
17 Вызывает TArrayCollection::AddArray(&MV)
18 Вызывает TArrayCollection::AddArray(&MW)
```

<a id="sym-1412282"></a>

## Chaos::Softs::FSolverCollisionParticles::FSolverCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 20 · prototype

```
Chaos::Softs::FSolverCollisionParticles::FSolverCollisionParticles(const FSolverCollisionParticles & Other)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412283"></a>

## Chaos::Softs::FSolverCollisionParticles::FSolverCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 21 · function

```
Chaos::Softs::FSolverCollisionParticles::FSolverCollisionParticles(FSolverCollisionParticles && Other)
```

AST · строки 21–26

```
22 Инициализирует — : TSimpleGeometryParticles<FSolverReal, 3>(MoveTemp(Other)), MV(MoveTemp(Other.MV)), MW(MoveTemp(Other.MW))
24 Вызывает TArrayCollection::AddArray(&MV)
25 Вызывает TArrayCollection::AddArray(&MW)
```

<a id="sym-1412284"></a>

## Chaos::Softs::FSolverCollisionParticles::~FSolverCollisionParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 27 · prototype

```
Chaos::Softs::FSolverCollisionParticles::~FSolverCollisionParticles()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412285"></a>

## Chaos::Softs::FSolverCollisionParticles::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 28 · prototype

```
FSolverCollisionParticles & Chaos::Softs::FSolverCollisionParticles::operator =(const FSolverCollisionParticles & Other)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412286"></a>

## Chaos::Softs::FSolverCollisionParticles::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 29 · prototype

```
FSolverCollisionParticles & Chaos::Softs::FSolverCollisionParticles::operator =(FSolverCollisionParticles && Other)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412287"></a>

## Chaos::Softs::FSolverCollisionParticles::X

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 31 · function

```
const TVector<FSolverReal,3> & Chaos::Softs::FSolverCollisionParticles::X(const int32 Index) const
```

Границы Ctags с фрагментами · строки 31–35

```
32 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Base::X(Index);
34 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1412288"></a>

## Chaos::Softs::FSolverCollisionParticles::X

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 36 · function

```
TVector<FSolverReal,3> & Chaos::Softs::FSolverCollisionParticles::X(const int32 Index)
```

Границы Ctags с фрагментами · строки 36–40

```
37 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Base::X(Index);
39 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1412289"></a>

## Chaos::Softs::FSolverCollisionParticles::V

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 42 · function

```
const FSolverVec3 & Chaos::Softs::FSolverCollisionParticles::V(const int32 Index) const
```

Возвращает результат индексирования MV значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MV.

Границы Ctags · строки 42–42

```
42 Возвращает MV[Index]
```

<a id="sym-1412290"></a>

## Chaos::Softs::FSolverCollisionParticles::V

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 43 · function

```
FSolverVec3 & Chaos::Softs::FSolverCollisionParticles::V(const int32 Index)
```

Возвращает результат индексирования MV значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MV.

Границы Ctags · строки 43–43

```
43 Возвращает MV[Index]
```

<a id="sym-1412291"></a>

## Chaos::Softs::FSolverCollisionParticles::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 44 · function

```
const TArrayCollectionArray<FSolverVec3> & Chaos::Softs::FSolverCollisionParticles::GetV() const
```

Границы Ctags · строки 44–44

```
44 Возвращает MV
```

<a id="sym-1412292"></a>

## Chaos::Softs::FSolverCollisionParticles::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 45 · function

```
TArrayCollectionArray<FSolverVec3> & Chaos::Softs::FSolverCollisionParticles::GetV()
```

Границы Ctags · строки 45–45

```
45 Возвращает MV
```

<a id="sym-1412293"></a>

## Chaos::Softs::FSolverCollisionParticles::W

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 47 · function

```
const FSolverVec3 & Chaos::Softs::FSolverCollisionParticles::W(const int32 Index) const
```

Возвращает результат индексирования MW значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MW.

Границы Ctags · строки 47–47

```
47 Возвращает MW[Index]
```

<a id="sym-1412294"></a>

## Chaos::Softs::FSolverCollisionParticles::W

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 48 · function

```
FSolverVec3 & Chaos::Softs::FSolverCollisionParticles::W(const int32 Index)
```

Возвращает результат индексирования MW значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа MW.

Границы Ctags · строки 48–48

```
48 Возвращает MW[Index]
```

<a id="sym-1412295"></a>

## Chaos::Softs::FSolverCollisionParticles::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 49 · function

```
const TArrayCollectionArray<FSolverVec3> & Chaos::Softs::FSolverCollisionParticles::GetW() const
```

Границы Ctags · строки 49–49

```
49 Возвращает MW
```

<a id="sym-1412296"></a>

## Chaos::Softs::FSolverCollisionParticles::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 50 · function

```
TArrayCollectionArray<FSolverVec3> & Chaos::Softs::FSolverCollisionParticles::GetW()
```

Границы Ctags · строки 50–50

```
50 Возвращает MW
```

<a id="sym-1412297"></a>

## Chaos::Softs::FSolverCollisionParticles::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 52 · function

```
void Chaos::Softs::FSolverCollisionParticles::Serialize(FChaosArchive & Ar)
```

AST · строки 52–56

```
54 Вызывает TSimpleGeometryParticles<FSolverReal, 3>::Serialize(Ar)
55 Операция — Ar << MV << MW
```

<a id="sym-1412298"></a>

## Chaos::Softs::FSolverCollisionParticles::AllV

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 58 · function

```
TArray<FSolverVec3> & Chaos::Softs::FSolverCollisionParticles::AllV()
```

Границы Ctags · строки 58–58

```
58 Возвращает MV
```

<a id="sym-1412299"></a>

## Chaos::Softs::FSolverCollisionParticles::AllW

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticles.h, строка 59 · function

```
TArray<FSolverVec3> & Chaos::Softs::FSolverCollisionParticles::AllW()
```

Границы Ctags · строки 59–59

```
59 Возвращает MW
```

<a id="sym-1412300"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 13 · prototype

```
Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412301"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::~FSolverCollisionParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 14 · prototype

```
Chaos::Softs::FSolverCollisionParticlesRange::~FSolverCollisionParticlesRange()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412302"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 15 · prototype

```
Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange(const FSolverCollisionParticlesRange &)
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412303"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 16 · prototype

```
Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange(FSolverCollisionParticlesRange &&)
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412304"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 17 · prototype

```
FSolverCollisionParticlesRange & Chaos::Softs::FSolverCollisionParticlesRange::operator =(const FSolverCollisionParticlesRange &)
```

Явное объявление · строки 17–17

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412305"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 18 · prototype

```
FSolverCollisionParticlesRange & Chaos::Softs::FSolverCollisionParticlesRange::operator =(FSolverCollisionParticlesRange &&)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412306"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 20 · function

```
Chaos::Softs::FSolverCollisionParticlesRange::FSolverCollisionParticlesRange(TParticlesRange<FSolverCollisionParticles> && Other)
```

AST · строки 20–22

```
21 Инициализирует — :TParticlesRange<FSolverCollisionParticles>(MoveTemp(Other))
22 Пустое тело функции.
```

<a id="sym-1412307"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::V

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 25 · function

```
const FSolverVec3 & Chaos::Softs::FSolverCollisionParticlesRange::V(const int32 Index) const
```

Границы Ctags · строки 25–25

```
25 Возвращает GetParticles().V(Index + Offset)
```

<a id="sym-1412308"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::V

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 26 · function

```
FSolverVec3 & Chaos::Softs::FSolverCollisionParticlesRange::V(const int32 Index)
```

Границы Ctags · строки 26–26

```
26 Возвращает GetParticles().V(Index + Offset)
```

<a id="sym-1412309"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 27 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FSolverCollisionParticlesRange::GetV() const
```

AST · строки 27–27

```
27 Возвращает GetConstArrayView(GetParticles().GetV())
```

<a id="sym-1412310"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 28 · function

```
TArrayView<FSolverVec3> Chaos::Softs::FSolverCollisionParticlesRange::GetV()
```

AST · строки 28–28

```
28 Возвращает GetArrayView(GetParticles().GetV())
```

<a id="sym-1412311"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::W

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 29 · function

```
const FSolverVec3 & Chaos::Softs::FSolverCollisionParticlesRange::W(const int32 Index) const
```

Границы Ctags · строки 29–29

```
29 Возвращает GetParticles().W(Index + Offset)
```

<a id="sym-1412312"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::W

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 30 · function

```
FSolverVec3 & Chaos::Softs::FSolverCollisionParticlesRange::W(const int32 Index)
```

Границы Ctags · строки 30–30

```
30 Возвращает GetParticles().W(Index + Offset)
```

<a id="sym-1412313"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 31 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FSolverCollisionParticlesRange::GetW() const
```

AST · строки 31–31

```
31 Возвращает GetConstArrayView(GetParticles().GetW())
```

<a id="sym-1412314"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetW

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 32 · function

```
TArrayView<FSolverVec3> Chaos::Softs::FSolverCollisionParticlesRange::GetW()
```

AST · строки 32–32

```
32 Возвращает GetArrayView(GetParticles().GetW())
```

<a id="sym-1412315"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::R

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 35 · function

```
const FSolverRotation3 Chaos::Softs::FSolverCollisionParticlesRange::R(const int32 Index) const
```

AST · строки 35–35

```
35 Возвращает GetParticles().GetR(Index + Offset)
```

<a id="sym-1412316"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::SetR

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 36 · function

```
void Chaos::Softs::FSolverCollisionParticlesRange::SetR(const int32 Index,const FSolverRotation3 & InR)
```

AST · строки 36–36

```
36 Вызывает GetParticles().SetR(Index + Offset, InR)
```

<a id="sym-1412317"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::R

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 38 · function

```
FSolverRotation3 Chaos::Softs::FSolverCollisionParticlesRange::R(const int32 Index)
```

AST · строки 38–38

```
38 Возвращает GetParticles().GetR(Index + Offset)
```

<a id="sym-1412318"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 39 · function

```
TConstArrayView<FSolverRotation3> Chaos::Softs::FSolverCollisionParticlesRange::GetR() const
```

AST · строки 39–39

```
39 Возвращает GetConstArrayView(GetParticles().GetR())
```

<a id="sym-1412319"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetR

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 40 · function

```
TArrayView<FSolverRotation3> Chaos::Softs::FSolverCollisionParticlesRange::GetR()
```

AST · строки 40–40

```
40 Возвращает GetArrayView(GetParticles().GetR())
```

<a id="sym-1412320"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 42 · function

```
const FImplicitObjectPtr & Chaos::Softs::FSolverCollisionParticlesRange::GetGeometry(const int32 Index) const
```

Границы Ctags · строки 42–42

```
42 Возвращает GetParticles().GetGeometry(Index + Offset)
```

<a id="sym-1412321"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::SetGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 43 · function

```
void Chaos::Softs::FSolverCollisionParticlesRange::SetGeometry(const int32 Index,const FImplicitObjectPtr & InGeometry)
```

AST · строки 43–43

```
43 Возвращает GetParticles().SetGeometry(Index + Offset, InGeometry)
```

<a id="sym-1412322"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetAllGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 44 · function

```
TConstArrayView<FImplicitObjectPtr> Chaos::Softs::FSolverCollisionParticlesRange::GetAllGeometry() const
```

AST · строки 44–44

```
44 Возвращает GetConstArrayView(GetParticles().GetAllGeometry())
```

<a id="sym-1412323"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::X

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 47 · function

```
const FSolverVec3 & Chaos::Softs::FSolverCollisionParticlesRange::X(const int32 Index) const
```

Границы Ctags · строки 47–47

```
47 Возвращает GetParticles().GetX(Index + Offset)
```

<a id="sym-1412324"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::X

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 48 · function

```
FSolverVec3 & Chaos::Softs::FSolverCollisionParticlesRange::X(const int32 Index)
```

Границы Ctags с фрагментами · строки 48–52

```
49 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetParticles().X(Index + Offset);
51 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1412325"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 53 · function

```
const FSolverVec3 & Chaos::Softs::FSolverCollisionParticlesRange::GetX(const int32 Index) const
```

Границы Ctags · строки 53–53

```
53 Возвращает GetParticles().GetX(Index + Offset)
```

<a id="sym-1412326"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 54 · function

```
void Chaos::Softs::FSolverCollisionParticlesRange::SetX(const int32 Index,const FSolverVec3 & InX)
```

AST · строки 54–54

```
54 Вызывает GetParticles().SetX(Index + Offset, InX)
```

<a id="sym-1412327"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::XArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 55 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FSolverCollisionParticlesRange::XArray() const
```

AST · строки 55–55

```
55 Возвращает GetConstArrayView(GetParticles().XArray())
```

<a id="sym-1412328"></a>

## Chaos::Softs::FSolverCollisionParticlesRange::XArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverCollisionParticlesRange.h, строка 56 · function

```
TArrayView<FSolverVec3> Chaos::Softs::FSolverCollisionParticlesRange::XArray()
```

AST · строки 56–56

```
56 Возвращает GetArrayView(GetParticles().XArray())
```

<a id="sym-1412329"></a>

## Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 14 · prototype

```
Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412330"></a>

## Chaos::Softs::FSolverParticlesRange::~FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 15 · prototype

```
Chaos::Softs::FSolverParticlesRange::~FSolverParticlesRange()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412331"></a>

## Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 16 · prototype

```
Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange(const FSolverParticlesRange &)
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412332"></a>

## Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 17 · prototype

```
Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange(FSolverParticlesRange &&)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412333"></a>

## Chaos::Softs::FSolverParticlesRange::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 18 · prototype

```
FSolverParticlesRange & Chaos::Softs::FSolverParticlesRange::operator =(const FSolverParticlesRange &)
```

Явное объявление · строки 18–18

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412334"></a>

## Chaos::Softs::FSolverParticlesRange::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 19 · prototype

```
FSolverParticlesRange & Chaos::Softs::FSolverParticlesRange::operator =(FSolverParticlesRange &&)
```

Явное объявление · строки 19–19

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412335"></a>

## Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 21 · function

```
Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange(FSolverParticles * InParticles,const int32 InOffset,const int32 InRange)
```

AST · строки 21–23

```
22 Инициализирует — : TParticlesRange<FSolverParticles>(InParticles, InOffset, InRange)
23 Пустое тело функции.
```

<a id="sym-1412336"></a>

## Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 25 · function

```
Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange(FSolverParticles & InParticles)
```

AST · строки 25–27

```
26 Инициализирует — : TParticlesRange<FSolverParticles>(&InParticles, 0, InParticles.Size())
27 Пустое тело функции.
```

<a id="sym-1412337"></a>

## Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 29 · function

```
Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange(const FSolverParticles & InParticles)
```

AST · строки 29–31

```
30 Инициализирует — : TParticlesRange<FSolverParticles>(const_cast<FSolverParticles*>(&InParticles), 0, InParticles.Size())
31 Пустое тело функции.
```

<a id="sym-1412338"></a>

## Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 33 · function

```
Chaos::Softs::FSolverParticlesRange::FSolverParticlesRange(TParticlesRange<FSolverParticles> && Other)
```

AST · строки 33–35

```
34 Инициализирует — : TParticlesRange<FSolverParticles>(MoveTemp(Other))
35 Пустое тело функции.
```

<a id="sym-1412339"></a>

## Chaos::Softs::FSolverParticlesRange::P

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 38 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticlesRange::P(const int32 Index) const
```

Границы Ctags · строки 38–38

```
38 Возвращает GetParticles().P(Index + Offset)
```

<a id="sym-1412340"></a>

## Chaos::Softs::FSolverParticlesRange::P

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 39 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticlesRange::P(const int32 Index)
```

Границы Ctags · строки 39–39

```
39 Возвращает GetParticles().P(Index + Offset)
```

<a id="sym-1412341"></a>

## Chaos::Softs::FSolverParticlesRange::GetP

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 40 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticlesRange::GetP(const int32 Index) const
```

Границы Ctags · строки 40–40

```
40 Возвращает GetParticles().P(Index + Offset)
```

<a id="sym-1412342"></a>

## Chaos::Softs::FSolverParticlesRange::SetP

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 41 · function

```
void Chaos::Softs::FSolverParticlesRange::SetP(const int32 Index,const FSolverVec3 & InP)
```

AST · строки 41–41

```
41 Записывает в GetParticles().P(Index + Offset) значение InP
```

<a id="sym-1412343"></a>

## Chaos::Softs::FSolverParticlesRange::PAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 42 · function

```
const FPAndInvM & Chaos::Softs::FSolverParticlesRange::PAndInvM(const int32 Index) const
```

Границы Ctags · строки 42–42

```
42 Возвращает GetParticles().PAndInvM(Index + Offset)
```

<a id="sym-1412344"></a>

## Chaos::Softs::FSolverParticlesRange::PAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 43 · function

```
FPAndInvM & Chaos::Softs::FSolverParticlesRange::PAndInvM(const int32 Index)
```

Границы Ctags · строки 43–43

```
43 Возвращает GetParticles().PAndInvM(Index + Offset)
```

<a id="sym-1412345"></a>

## Chaos::Softs::FSolverParticlesRange::GetPAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 44 · function

```
TConstArrayView<FPAndInvM> Chaos::Softs::FSolverParticlesRange::GetPAndInvM() const
```

AST · строки 44–44

```
44 Возвращает GetConstArrayView(GetParticles().GetPAndInvM())
```

<a id="sym-1412346"></a>

## Chaos::Softs::FSolverParticlesRange::GetPAndInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 45 · function

```
TArrayView<FPAndInvM> Chaos::Softs::FSolverParticlesRange::GetPAndInvM()
```

AST · строки 45–45

```
45 Возвращает GetArrayView(GetParticles().GetPAndInvM())
```

<a id="sym-1412347"></a>

## Chaos::Softs::FSolverParticlesRange::VPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 46 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticlesRange::VPrev(const int32 Index) const
```

Границы Ctags · строки 46–46

```
46 Возвращает GetParticles().VPrev(Index + Offset)
```

<a id="sym-1412348"></a>

## Chaos::Softs::FSolverParticlesRange::VPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 47 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticlesRange::VPrev(const int32 Index)
```

Границы Ctags · строки 47–47

```
47 Возвращает GetParticles().VPrev(Index + Offset)
```

<a id="sym-1412349"></a>

## Chaos::Softs::FSolverParticlesRange::GetVPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 48 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::GetVPrev() const
```

AST · строки 48–48

```
48 Возвращает GetConstArrayView(GetParticles().GetVPrev())
```

<a id="sym-1412350"></a>

## Chaos::Softs::FSolverParticlesRange::GetVPrev

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 49 · function

```
TArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::GetVPrev()
```

AST · строки 49–49

```
49 Возвращает GetArrayView(GetParticles().GetVPrev())
```

<a id="sym-1412351"></a>

## Chaos::Softs::FSolverParticlesRange::V

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 52 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticlesRange::V(const int32 Index) const
```

Границы Ctags · строки 52–52

```
52 Возвращает GetParticles().V(Index + Offset)
```

<a id="sym-1412352"></a>

## Chaos::Softs::FSolverParticlesRange::V

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 53 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticlesRange::V(const int32 Index)
```

Границы Ctags · строки 53–53

```
53 Возвращает GetParticles().V(Index + Offset)
```

<a id="sym-1412353"></a>

## Chaos::Softs::FSolverParticlesRange::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 54 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::GetV() const
```

AST · строки 54–54

```
54 Возвращает GetConstArrayView(GetParticles().GetV())
```

<a id="sym-1412354"></a>

## Chaos::Softs::FSolverParticlesRange::GetV

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 55 · function

```
TArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::GetV()
```

AST · строки 55–55

```
55 Возвращает GetArrayView(GetParticles().GetV())
```

<a id="sym-1412355"></a>

## Chaos::Softs::FSolverParticlesRange::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 56 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticlesRange::Acceleration(const int32 Index) const
```

Границы Ctags · строки 56–56

```
56 Возвращает GetParticles().Acceleration(Index + Offset)
```

<a id="sym-1412356"></a>

## Chaos::Softs::FSolverParticlesRange::Acceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 57 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticlesRange::Acceleration(const int32 Index)
```

Границы Ctags · строки 57–57

```
57 Возвращает GetParticles().Acceleration(Index + Offset)
```

<a id="sym-1412357"></a>

## Chaos::Softs::FSolverParticlesRange::GetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 58 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::GetAcceleration() const
```

AST · строки 58–58

```
58 Возвращает GetConstArrayView(GetParticles().GetAcceleration())
```

<a id="sym-1412358"></a>

## Chaos::Softs::FSolverParticlesRange::GetAcceleration

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 59 · function

```
TArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::GetAcceleration()
```

AST · строки 59–59

```
59 Возвращает GetArrayView(GetParticles().GetAcceleration())
```

<a id="sym-1412359"></a>

## Chaos::Softs::FSolverParticlesRange::M

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 60 · function

```
FSolverReal Chaos::Softs::FSolverParticlesRange::M(const int32 Index) const
```

AST · строки 60–60

```
60 Возвращает GetParticles().M(Index + Offset)
```

<a id="sym-1412360"></a>

## Chaos::Softs::FSolverParticlesRange::M

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 61 · function

```
FSolverReal & Chaos::Softs::FSolverParticlesRange::M(const int32 Index)
```

Границы Ctags · строки 61–61

```
61 Возвращает GetParticles().M(Index + Offset)
```

<a id="sym-1412361"></a>

## Chaos::Softs::FSolverParticlesRange::GetM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 62 · function

```
TConstArrayView<FSolverReal> Chaos::Softs::FSolverParticlesRange::GetM() const
```

AST · строки 62–62

```
62 Возвращает GetConstArrayView(GetParticles().GetM())
```

<a id="sym-1412362"></a>

## Chaos::Softs::FSolverParticlesRange::GetM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 63 · function

```
TArrayView<FSolverReal> Chaos::Softs::FSolverParticlesRange::GetM()
```

AST · строки 63–63

```
63 Возвращает GetArrayView(GetParticles().GetM())
```

<a id="sym-1412363"></a>

## Chaos::Softs::FSolverParticlesRange::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 64 · function

```
FSolverReal Chaos::Softs::FSolverParticlesRange::InvM(const int32 Index) const
```

AST · строки 64–64

```
64 Возвращает GetParticles().InvM(Index + Offset)
```

<a id="sym-1412364"></a>

## Chaos::Softs::FSolverParticlesRange::InvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 65 · function

```
FSolverReal & Chaos::Softs::FSolverParticlesRange::InvM(const int32 Index)
```

Границы Ctags · строки 65–65

```
65 Возвращает GetParticles().InvM(Index + Offset)
```

<a id="sym-1412365"></a>

## Chaos::Softs::FSolverParticlesRange::GetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 66 · function

```
TConstArrayView<FSolverReal> Chaos::Softs::FSolverParticlesRange::GetInvM() const
```

AST · строки 66–66

```
66 Возвращает GetConstArrayView(GetParticles().GetInvM())
```

<a id="sym-1412366"></a>

## Chaos::Softs::FSolverParticlesRange::GetInvM

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 67 · function

```
TArrayView<FSolverReal> Chaos::Softs::FSolverParticlesRange::GetInvM()
```

AST · строки 67–67

```
67 Возвращает GetArrayView(GetParticles().GetInvM())
```

<a id="sym-1412367"></a>

## Chaos::Softs::FSolverParticlesRange::X

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 70 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticlesRange::X(const int32 Index) const
```

Границы Ctags · строки 70–70

```
70 Возвращает GetParticles().GetX(Index + Offset)
```

<a id="sym-1412368"></a>

## Chaos::Softs::FSolverParticlesRange::X

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 71 · function

```
FSolverVec3 & Chaos::Softs::FSolverParticlesRange::X(const int32 Index)
```

Границы Ctags с фрагментами · строки 71–75

```
72 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetParticles().X(Index + Offset);
74 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1412369"></a>

## Chaos::Softs::FSolverParticlesRange::GetX

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 76 · function

```
const FSolverVec3 & Chaos::Softs::FSolverParticlesRange::GetX(const int32 Index) const
```

Границы Ctags · строки 76–76

```
76 Возвращает GetParticles().GetX(Index + Offset)
```

<a id="sym-1412370"></a>

## Chaos::Softs::FSolverParticlesRange::SetX

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 77 · function

```
void Chaos::Softs::FSolverParticlesRange::SetX(const int32 Index,const FSolverVec3 & InX)
```

AST · строки 77–77

```
77 Вызывает GetParticles().SetX(Index + Offset, InX)
```

<a id="sym-1412371"></a>

## Chaos::Softs::FSolverParticlesRange::XArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 79 · function

```
TConstArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::XArray() const
```

AST · строки 79–79

```
79 Возвращает GetConstArrayView(GetParticles().XArray())
```

<a id="sym-1412372"></a>

## Chaos::Softs::FSolverParticlesRange::XArray

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSolverParticlesRange.h, строка 80 · function

```
TArrayView<FSolverVec3> Chaos::Softs::FSolverParticlesRange::XArray()
```

AST · строки 80–80

```
80 Возвращает GetArrayView(GetParticles().XArray())
```

<a id="sym-1412373"></a>

## Chaos::Softs::Spring::GetXPBDSpringDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 15 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDSpringDelta(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVec2<int32> & Constraint,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal StiffnessValue)
```

AST · строки 15–37

```
19 Объявляет — const int32 Index1 = Constraint[0];
20 Объявляет — const int32 Index2 = Constraint[1];
22 Объявляет — const FSolverReal CombinedInvMass = Particles.InvM(Index2) + Particles.InvM(Index1);
24 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
25 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
26 Объявляет — FSolverVec3 Direction = P1 - P2;
27 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
28 Объявляет — const FSolverReal Offset = Distance - RestLength;
30 Объявляет — const FSolverReal AlphaInv = StiffnessValue * Dt * Dt;
32 Объявляет — const FSolverReal DLambda = (-AlphaInv * Offset - Lambda) / (AlphaInv * CombinedInvMass + (FSolverReal)1.);
33 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
34 Обновляет Lambda операцией += с DLambda
36 Возвращает Delta
```

<a id="sym-1412374"></a>

## Chaos::Softs::Spring::GetXPBDSpringDeltaWithDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 41 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDSpringDeltaWithDamping(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVec2<int32> & Constraint,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal StiffnessValue,const FSolverReal DampingRatioValue)
```

AST · строки 41–72

```
45 Объявляет — const int32 Index1 = Constraint[0];
46 Объявляет — const int32 Index2 = Constraint[1];
48 Объявляет — const FSolverReal CombinedInvMass = Particles.InvM(Index2) + Particles.InvM(Index1);
49 Вызывает check(CombinedInvMass > (FSolverReal)0)
51 Объявляет — const FSolverReal Damping = DampingRatioValue * 2.f * FMath::Sqrt(StiffnessValue / CombinedInvMass) * (RestLength > UE_SMALL_NUMBER ? (FSolverReal)1. / RestLength : (FSolverReal)1.);
53 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
54 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
55 Объявляет — FSolverVec3 Direction = P1 - P2;
56 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
57 Объявляет — const FSolverReal Offset = Distance - RestLength;
59 Объявляет — const FSolverVec3& X1 = Particles.GetX(Index1);
60 Объявляет — const FSolverVec3& X2 = Particles.GetX(Index2);
62 Объявляет — const FSolverVec3 RelativeVelocityTimesDt = P1 - X1 - P2 + X2;
64 Объявляет — const FSolverReal AlphaInv = StiffnessValue * Dt * Dt;
65 Объявляет — const FSolverReal BetaDt = Damping * Dt;
67 Объявляет — const FSolverReal DLambda = (-AlphaInv * Offset - Lambda - BetaDt * FSolverVec3::DotProduct(Direction, RelativeVelocityTimesDt)) / ((AlphaInv + BetaDt) * CombinedInvMass + (FSolverReal)1.);
68 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
69 Обновляет Lambda операцией += с DLambda
71 Возвращает Delta
```

<a id="sym-1412375"></a>

## Chaos::Softs::Spring::GetXPBDSpringDampingDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 76 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDSpringDampingDelta(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVec2<int32> & Constraint,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal StiffnessValue,const FSolverReal DampingRatioValue)
```

AST · строки 76–100

```
80 Объявляет — const int32 Index1 = Constraint[0];
81 Объявляет — const int32 Index2 = Constraint[1];
82 Объявляет — const FSolverReal CombinedInvMass = Particles.InvM(Index2) + Particles.InvM(Index1);
83 Вызывает check(CombinedInvMass > (FSolverReal)0)
85 Объявляет — const FSolverReal Damping = DampingRatioValue * 2.f * FMath::Sqrt(StiffnessValue / CombinedInvMass) * (RestLength > UE_SMALL_NUMBER ? (FSolverReal)1. / RestLength : (FSolverReal)1.);
87 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
88 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
89 Объявляет — FSolverVec3 Direction = (P1 - P2);
90 Вызывает Direction.SafeNormalize()
92 Объявляет — const FSolverVec3& X1 = Particles.GetX(Index1);
93 Объявляет — const FSolverVec3& X2 = Particles.GetX(Index2);
94 Объявляет — const FSolverVec3 RelativeVelocityTimesDt = P1 - X1 - P2 + X2;
95 Объявляет — const FSolverReal BetaDt = Damping * Dt;
96 Объявляет — const FSolverReal DLambda = (-BetaDt * FSolverVec3::DotProduct(Direction, RelativeVelocityTimesDt) - Lambda) / (BetaDt * CombinedInvMass + (FSolverReal)1.);
97 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
98 Обновляет Lambda операцией += с DLambda
99 Возвращает Delta
```

<a id="sym-1412376"></a>

## Chaos::Softs::Spring::GetXPBDAxialSpringDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 104 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDAxialSpringDelta(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVec3<int32> & Constraint,const FSolverReal Bary,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal StiffnessValue)
```

AST · строки 104–131

```
108 Объявляет — const int32 Index1 = Constraint[0];
109 Объявляет — const int32 Index2 = Constraint[1];
110 Объявляет — const int32 Index3 = Constraint[2];
112 Объявляет — const FSolverReal PInvMass = Particles.InvM(Index3) * ((FSolverReal)1. - Bary) + Particles.InvM(Index2) * Bary;
113 Объявляет — const FSolverReal CombinedInvMass = PInvMass + Particles.InvM(Index1);
114 Вызывает check(CombinedInvMass > (FSolverReal)0)
116 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
117 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
118 Объявляет — const FSolverVec3& P3 = Particles.P(Index3);
119 Объявляет — const FSolverVec3 P = (P2 - P3) * Bary + P3;
120 Объявляет — FSolverVec3 Direction = P1 - P;
121 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
122 Объявляет — const FSolverReal Offset = Distance - RestLength;
124 Объявляет — const FSolverReal AlphaInv = StiffnessValue * Dt * Dt;
126 Объявляет — const FSolverReal DLambda = (-AlphaInv * Offset - Lambda) / (AlphaInv * CombinedInvMass + (FSolverReal)1.);
127 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
128 Обновляет Lambda операцией += с DLambda
130 Возвращает Delta
```

<a id="sym-1412377"></a>

## Chaos::Softs::Spring::GetXPBDAxialSpringDeltaWithDamping

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 135 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDAxialSpringDeltaWithDamping(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVec3<int32> & Constraint,const FSolverReal Bary,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal StiffnessValue,const FSolverReal DampingRatioValue)
```

AST · строки 135–172

```
139 Объявляет — const int32 Index1 = Constraint[0];
140 Объявляет — const int32 Index2 = Constraint[1];
141 Объявляет — const int32 Index3 = Constraint[2];
143 Объявляет — const FSolverReal PInvMass = Particles.InvM(Index3) * ((FSolverReal)1. - Bary) + Particles.InvM(Index2) * Bary;
144 Объявляет — const FSolverReal CombinedInvMass = PInvMass + Particles.InvM(Index1);
145 Вызывает check(CombinedInvMass > (FSolverReal)0)
147 Объявляет — const FSolverReal Damping = DampingRatioValue * 2.f * FMath::Sqrt(StiffnessValue / CombinedInvMass) * (RestLength > UE_SMALL_NUMBER ? (FSolverReal)1. / RestLength : (FSolverReal)1.);
149 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
150 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
151 Объявляет — const FSolverVec3& P3 = Particles.P(Index3);
152 Объявляет — const FSolverVec3 P = (P2 - P3) * Bary + P3;
153 Объявляет — FSolverVec3 Direction = P1 - P;
154 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
155 Объявляет — const FSolverReal Offset = Distance - RestLength;
157 Объявляет — const FSolverVec3& X1 = Particles.GetX(Index1);
158 Объявляет — const FSolverVec3& X2 = Particles.GetX(Index2);
159 Объявляет — const FSolverVec3& X3 = Particles.GetX(Index3);
160 Объявляет — const FSolverVec3 X = (X2 - X3) * Bary + X3;
162 Объявляет — const FSolverVec3 RelativeVelocityTimesDt = P1 - X1 - P + X;
164 Объявляет — const FSolverReal AlphaInv = StiffnessValue * Dt * Dt;
165 Объявляет — const FSolverReal BetaDt = Damping * Dt;
167 Объявляет — const FSolverReal DLambda = (-AlphaInv * Offset - Lambda - BetaDt * FSolverVec3::DotProduct(Direction, RelativeVelocityTimesDt)) / ((AlphaInv + BetaDt) * CombinedInvMass + (FSolverReal)1.);
168 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
169 Обновляет Lambda операцией += с DLambda
171 Возвращает Delta
```

<a id="sym-1412378"></a>

## Chaos::Softs::Spring::GetXPBDAxialSpringDampingDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 176 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDAxialSpringDampingDelta(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVec3<int32> & Constraint,const FSolverReal Bary,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal StiffnessValue,const FSolverReal DampingRatioValue)
```

AST · строки 176–209

```
180 Объявляет — const int32 Index1 = Constraint[0];
181 Объявляет — const int32 Index2 = Constraint[1];
182 Объявляет — const int32 Index3 = Constraint[2];
184 Объявляет — const FSolverReal PInvMass = Particles.InvM(Index3) * ((FSolverReal)1. - Bary) + Particles.InvM(Index2) * Bary;
185 Объявляет — const FSolverReal CombinedInvMass = PInvMass + Particles.InvM(Index1);
186 Вызывает check(CombinedInvMass > (FSolverReal)0)
188 Объявляет — const FSolverReal Damping = DampingRatioValue * 2.f * FMath::Sqrt(StiffnessValue / CombinedInvMass) * (RestLength > UE_SMALL_NUMBER ? (FSolverReal)1. / RestLength : (FSolverReal)1.);
190 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
191 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
192 Объявляет — const FSolverVec3& P3 = Particles.P(Index3);
193 Объявляет — const FSolverVec3 P = (P2 - P3) * Bary + P3;
194 Объявляет — FSolverVec3 Direction = P1 - P;
195 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
196 Объявляет — const FSolverReal Offset = Distance - RestLength;
198 Объявляет — const FSolverVec3& X1 = Particles.GetX(Index1);
199 Объявляет — const FSolverVec3& X2 = Particles.GetX(Index2);
200 Объявляет — const FSolverVec3& X3 = Particles.GetX(Index3);
201 Объявляет — const FSolverVec3 X = (X2 - X3) * Bary + X3;
202 Объявляет — const FSolverVec3 RelativeVelocityTimesDt = P1 - X1 - P + X;
203 Объявляет — const FSolverReal BetaDt = Damping * Dt;
204 Объявляет — const FSolverReal DLambda = (-BetaDt * FSolverVec3::DotProduct(Direction, RelativeVelocityTimesDt) - Lambda) / (BetaDt * CombinedInvMass + (FSolverReal)1.);
205 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
206 Обновляет Lambda операцией += с DLambda
208 Возвращает Delta
```

<a id="sym-1412379"></a>

## Chaos::Softs::Spring::GetXPBDEmbeddedSpringDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 213 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDEmbeddedSpringDelta(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVector<int32,N> & Constraint,const TVector<FSolverReal,N> & Weights,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal ExtensionStiffnessValue,const FSolverReal CompressionStiffnessValue)
```

AST · строки 213–238

```
217 Объявляет — FSolverReal CombinedInvMass = 0.f;
218 Объявляет — FSolverVec3 Direction(0.f);
219 Цикл — for (int32 NIdx = 0; NIdx < N; ++NIdx)
221   Объявляет — const int32 Index = Constraint[NIdx];
222   Обновляет CombinedInvMass операцией += с Particles.InvM(Index) * FMath::Abs(Weights[NIdx])
223   Обновляет Direction операцией += с Particles.P(Index) * Weights[NIdx]
226 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
227 Объявляет — const FSolverReal Offset = Distance - RestLength;
230 Объявляет — const FSolverReal StiffnessValue = Offset >= 0 ? ExtensionStiffnessValue : CompressionStiffnessValue;
231 Объявляет — const FSolverReal AlphaInv = StiffnessValue * Dt * Dt;
233 Объявляет — const FSolverReal DLambda = (-AlphaInv * Offset - Lambda) / (AlphaInv * CombinedInvMass + (FSolverReal)1.);
234 Объявляет — const FSolverVec3 Delta = DLambda * Direction;
235 Обновляет Lambda операцией += с DLambda
237 Возвращает Delta
```

<a id="sym-1412380"></a>

## Chaos::Softs::Spring::GetXPBDEmbeddedSpringDampingDelta

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 242 · function

```
FSolverVec3 Chaos::Softs::Spring::GetXPBDEmbeddedSpringDampingDelta(const SolverParticlesOrRange & Particles,const FSolverReal Dt,const TVector<int32,N> & Constraint,const TVector<FSolverReal,N> & Weights,const FSolverReal RestLength,FSolverReal & Lambda,const FSolverReal ExtensionStiffnessValue,const FSolverReal CompressionStiffnessValue,const FSolverReal DampingRatioValue)
```

AST · строки 242–271

```
246 Объявляет — FSolverReal CombinedInvMass = 0.f;
247 Объявляет — FSolverVec3 DeltaPDirection(0.f);
248 Объявляет — FSolverVec3 DeltaX(0.f);
249 Цикл — for (int32 NIdx = 0; NIdx < N; ++NIdx)
251   Объявляет — const int32 Index = Constraint[NIdx];
252   Обновляет CombinedInvMass операцией += с Particles.InvM(Index) * FMath::Abs(Weights[NIdx])
253   Обновляет DeltaPDirection операцией += с Particles.P(Index) * Weights[NIdx]
254   Обновляет DeltaX операцией += с Particles.X(Index) * Weights[NIdx]
256 Вызывает check(CombinedInvMass > (FSolverReal)0)
258 Объявляет — const FSolverVec3 RelativeVelocityTimesDt = DeltaPDirection - DeltaX;
260 Объявляет — const FSolverReal Distance = DeltaPDirection.SafeNormalize();
261 Объявляет — const FSolverReal Offset = Distance - RestLength;
262 Объявляет — const FSolverReal StiffnessValue = Offset >= 0 ? ExtensionStiffnessValue : CompressionStiffnessValue;
263 Объявляет — const FSolverReal Damping = DampingRatioValue * 2.f * FMath::Sqrt(StiffnessValue / CombinedInvMass) * (RestLength > UE_SMALL_NUMBER ? (FSolverReal)1. / RestLength : (FSolverReal)1.);
265 Объявляет — const FSolverReal BetaDt = Damping * Dt;
266 Объявляет — const FSolverReal DLambda = (-BetaDt * FSolverVec3::DotProduct(DeltaPDirection, RelativeVelocityTimesDt) - Lambda) / (BetaDt * CombinedInvMass + (FSolverReal)1.);
267 Объявляет — const FSolverVec3 Delta = DLambda * DeltaPDirection;
268 Обновляет Lambda операцией += с DLambda
270 Возвращает Delta
```

<a id="sym-1412381"></a>

## Chaos::Softs::Spring::UpdateSpringLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 273 · function

```
void Chaos::Softs::Spring::UpdateSpringLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,const TVec2<int32> & Constraint,const FSolverReal RestLength,const FSolverReal StiffnessValue,const FSolverReal MinStiffness,const FSolverReal DampingRatioValue,FEvolutionLinearSystem & LinearSystem)
```

AST · строки 273–339

```
278 Объявляет — const int32 Index1 = Constraint[0];
279 Объявляет — const int32 Index2 = Constraint[1];
281 Если (StiffnessValue <= MinStiffness || (Particles.InvM(Index2) == (FSolverReal)0. && Particles.InvM(Index1) == (FSolverReal)0.))
283   Завершает вызов без значения
286 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
287 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
288 Объявляет — FSolverVec3 Direction = P1 - P2;
289 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
290 Если (Distance < UE_SMALL_NUMBER)
293   Завершает вызов без значения
295 Объявляет — const FSolverReal CombinedInvMass = Particles.InvM(Index2) + Particles.InvM(Index1);
297 Объявляет — const FSolverReal Damping = DampingRatioValue * 2.f * FMath::Sqrt(StiffnessValue / CombinedInvMass) * (RestLength > UE_SMALL_NUMBER ? (FSolverReal)1. / RestLength : (FSolverReal)1.);
298 Объявляет — const FSolverVec3 RelVel = Particles.V(Index1) - Particles.V(Index2);
299 Объявляет — const FSolverReal CDot = FSolverVec3::DotProduct(Direction, RelVel);
301 Объявляет — const FSolverReal Offset = Distance - RestLength;
304 Объявляет — const FSolverReal Scalar = -(StiffnessValue * Offset + Damping * CDot);
305 Объявляет — const FSolverVec3 Force1 = Scalar * Direction;
308 Объявляет — const FSolverMatrix33 DirDirT = FSolverMatrix33::OuterProduct(Direction, Direction);
309 Объявляет — const FSolverMatrix33 Hess11 = (FSolverReal)1. / Distance * (FSolverMatrix33::Identity - DirDirT);
313 Объявляет — const FSolverReal ScalarModified = LinearSystem.RequiresSPDForceDerivatives() ? FMath::Min(Scalar, 0) : Scalar;
314 Объявляет — const FSolverMatrix33 Df1Dx1 = -StiffnessValue * DirDirT + ScalarModified * Hess11;
315 Объявляет — const FSolverMatrix33 Df1Dx2 = -Df1Dx1;
317 Объявляет — const FSolverMatrix33 Df1Dv1 = -Damping * DirDirT;
318 Объявляет — const FSolverMatrix33 Df1Dv2 = -Df1Dv1;
321 Если (Particles.InvM(Index1) != (FSolverReal)0.)
323   Вызывает LinearSystem.AddForce(Particles, Force1, Index1, Dt)
324   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx1, &Df1Dv1, Index1, Index1, Dt)
325   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx2, &Df1Dv2, Index1, Index2, Dt)
326   Если (Particles.InvM(Index2) != (FSolverReal)0.)
328     Вызывает LinearSystem.AddForce(Particles, -Force1, Index2, Dt)
329     Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx1, &Df1Dv1, Index2, Index2, Dt)
332 Иначе
334   Вызывает check(Particles.InvM(Index2) != (FSolverReal)0.)
335   Вызывает LinearSystem.AddForce(Particles, -Force1, Index2, Dt)
336   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx1, &Df1Dv1, Index2, Index2, Dt)
337   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx2, &Df1Dv2, Index2, Index1, Dt)
```

<a id="sym-1412382"></a>

## Chaos::Softs::Spring::UpdateAxialSpringLinearSystem

Source/Runtime/Experimental/Chaos/Public/Chaos/SoftsSpring.h, строка 341 · function

```
void Chaos::Softs::Spring::UpdateAxialSpringLinearSystem(const FSolverParticlesRange & Particles,const FSolverReal Dt,const TVec3<int32> & Constraint,const FSolverReal Bary,const FSolverReal RestLength,const FSolverReal StiffnessValue,const FSolverReal MinStiffness,const FSolverReal DampingRatioValue,FEvolutionLinearSystem & LinearSystem)
```

AST · строки 341–431

```
346 Объявляет — const int32 Index1 = Constraint[0];
347 Объявляет — const int32 Index2 = Constraint[1];
348 Объявляет — const int32 Index3 = Constraint[2];
350 Объявляет — const FSolverReal PInvMass = Particles.InvM(Index3) * ((FSolverReal)1. - Bary) + Particles.InvM(Index2) * Bary;
351 Если (StiffnessValue < MinStiffness || (Particles.InvM(Index2) == (FSolverReal)0. && PInvMass == (FSolverReal)0.))
353   Завершает вызов без значения
356 Объявляет — const FSolverVec3& P1 = Particles.P(Index1);
357 Объявляет — const FSolverVec3& P2 = Particles.P(Index2);
358 Объявляет — const FSolverVec3& P3 = Particles.P(Index3);
359 Объявляет — const FSolverVec3 P = Bary * P2 + ((FSolverReal)1. - Bary) * P3;
360 Объявляет — FSolverVec3 Direction = P1 - P;
361 Объявляет — const FSolverReal Distance = Direction.SafeNormalize();
362 Если (Distance < UE_SMALL_NUMBER)
365   Завершает вызов без значения
367 Объявляет — const FSolverReal CombinedInvMass = PInvMass + Particles.InvM(Index1);
369 Объявляет — const FSolverReal Damping = DampingRatioValue * 2.f * FMath::Sqrt(StiffnessValue / CombinedInvMass) * (RestLength > UE_SMALL_NUMBER ? (FSolverReal)1. / RestLength : (FSolverReal)1.);
371 Объявляет — const FSolverVec3& V1 = Particles.V(Index1);
372 Объявляет — const FSolverVec3& V2 = Particles.V(Index2);
373 Объявляет — const FSolverVec3& V3 = Particles.V(Index3);
374 Объявляет — const FSolverVec3 V = Bary * V2 + ((FSolverReal)1. - Bary) * V3;
376 Объявляет — const FSolverVec3 RelVel = V1 - V;
377 Объявляет — const FSolverReal CDot = FSolverVec3::DotProduct(Direction, RelVel);
379 Объявляет — const FSolverReal Offset = Distance - RestLength;
383 Объявляет — const FSolverReal Scalar = -(StiffnessValue * Offset + Damping * CDot);
384 Объявляет — const FSolverVec3 Force1 = Scalar * Direction;
388 Объявляет — const FSolverMatrix33 DirDirT = FSolverMatrix33::OuterProduct(Direction, Direction);
389 Объявляет — const FSolverMatrix33 Hess11 = (FSolverReal)1. / Distance * (FSolverMatrix33::Identity - DirDirT);
392 Объявляет — const FSolverReal ScalarModified = LinearSystem.RequiresSPDForceDerivatives() ? FMath::Min(Scalar, 0) : Scalar;
393 Объявляет — const FSolverMatrix33 Df1Dx1 = -StiffnessValue * DirDirT + ScalarModified * Hess11;
394 Объявляет — const FSolverMatrix33 Df1Dv1 = -Damping * DirDirT;
398 Объявляет — const FSolverReal B3(Bary - (FSolverReal)1.);
400 Если (Particles.InvM(Index1) != (FSolverReal)0.)
402   Вызывает LinearSystem.AddForce(Particles, Force1, Index1, Dt)
403   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx1, &Df1Dv1, Index1, Index1, Dt)
405 Если (Particles.InvM(Index2) != (FSolverReal)0.)
407   Объявляет — const FSolverMatrix33 Df2Dx2 = (Bary * Bary) * Df1Dx1;
408   Объявляет — const FSolverMatrix33 Df2Dv2 = (Bary * Bary) * Df1Dv1;
409   Вызывает LinearSystem.AddForce(Particles, -Bary * Force1, Index2, Dt)
410   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df2Dx2, &Df2Dv2, Index2, Index2, Dt)
412 Если (Particles.InvM(Index3) != (FSolverReal)0.)
414   Объявляет — const FSolverMatrix33 Df3Dx3 = (B3 * B3) * Df1Dx1;
415   Объявляет — const FSolverMatrix33 Df3Dv3 = (B3 * B3) * Df1Dv1;
416   Вызывает LinearSystem.AddForce(Particles, -B3 * Force1, Index3, Dt)
417   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df3Dx3, &Df3Dv3, Index3, Index3, Dt)
419 Если (Particles.InvM(Index1) != (FSolverReal)0. || Particles.InvM(Index2) != (FSolverReal)0.)
421   Объявляет — const FSolverMatrix33 Df1Dx2 = -Bary * Df1Dx1;
422   Объявляет — const FSolverMatrix33 Df1Dv2 = -Bary * Df1Dv1;
423   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx2, &Df1Dv2, Index1, Index2, Dt)
425 Если (Particles.InvM(Index1) != (FSolverReal)0. || Particles.InvM(Index3) != (FSolverReal)0.)
427   Объявляет — const FSolverMatrix33 Df1Dx3 = -B3 * Df1Dx1;
428   Объявляет — const FSolverMatrix33 Df1Dv3 = -B3 * Df1Dv1;
429   Вызывает LinearSystem.AddSymmetricForceDerivative(Particles, &Df1Dx3, &Df1Dv3, Index1, Index3, Dt)
```

<a id="sym-1412383"></a>

## Chaos::SparseMatrix::SparseMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/SparseMatrix.h, строка 13 · function

```
Chaos::SparseMatrix::SparseMatrix(const int32 size)
```

AST · строки 13–14

```
14 Инициализирует — : MSize(size)
14 Пустое тело функции.
```

<a id="sym-1412384"></a>

## Chaos::SparseMatrix::~SparseMatrix

Source/Runtime/Experimental/Chaos/Public/Chaos/SparseMatrix.h, строка 15 · prototype

```
Chaos::SparseMatrix::~SparseMatrix()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412385"></a>

## Chaos::SparseMatrix::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/SparseMatrix.h, строка 17 · function

```
T Chaos::SparseMatrix::operator ()(const int32 i,const int32 j)
```

AST · строки 17–33

```
19 Объявляет — int32 Key = i * MSize + j;
20 Если (!MValues.Contains(Key))
22   Вызывает MValues.Add(Key, T())
23   Если (!RowToIndicesMap.Contains(i))
25     Вызывает RowToIndicesMap.Add(i, {j})
27   Иначе
29     Вызывает RowToIndicesMap[i].Add(j)
32 Возвращает MValues[Key]
```

<a id="sym-1412386"></a>

## Chaos::SparseMatrix::operator ()

Source/Runtime/Experimental/Chaos/Public/Chaos/SparseMatrix.h, строка 34 · function

```
const T Chaos::SparseMatrix::operator ()(const int32 i,const int32 j) const
```

AST · строки 34–39

```
36 Объявляет — int32 Key = i * MSize + j;
37 Вызывает check(MValues.Contains(Key))
38 Возвращает MValues[Key]
```

<a id="sym-1412387"></a>

## Chaos::SparseMatrix::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/SparseMatrix.h, строка 40 · function

```
VectorND<T> Chaos::SparseMatrix::operator *(const VectorND<T> & vector) const
```

AST · строки 40–55

```
42 Вызывает check(vector.Num() == MSize)
43 Объявляет — VectorND<T> result(MSize);
44 Цикл — for (int32 i = 0; i < MSize; ++i)
46   Записывает в result[i] значение 0
47   Если (!RowToIndicesMap.Contains(i))
48     Переходит к следующей итерации — continue;
49   Перебор — for (auto j : RowToIndicesMap[i])
51     Обновляет result[i] операцией += с (*this)(i, j) * vector[j]
54 Возвращает result
```

<a id="sym-1412388"></a>

## Chaos::FreeObjHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 38 · function

```
void Chaos::FreeObjHelper(T * & RawPtr)
```

Выполняет присваивание RawPtr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–41

```
40 Записывает в RawPtr значение nullptr
```

<a id="sym-1412389"></a>

## Chaos::TSpatialAccelerationBucketEntry::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 49 · function

```
void Chaos::TSpatialAccelerationBucketEntry::CopyFrom(TSpatialAccelerationBucketEntry<TPayloadType,T,d> & Src)
```

AST · строки 49–53

```
51 Записывает в Acceleration значение Src.Acceleration->Copy()
52 Записывает в TypeInnerIdx значение Src.TypeInnerIdx
```

<a id="sym-1412390"></a>

## Chaos::TSpatialAccelerationBucketEntry::TSpatialAccelerationBucketEntry

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 55 · prototype

```
Chaos::TSpatialAccelerationBucketEntry::TSpatialAccelerationBucketEntry()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412391"></a>

## Chaos::TSpatialAccelerationBucketEntry::TSpatialAccelerationBucketEntry

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 56 · prototype

```
Chaos::TSpatialAccelerationBucketEntry::TSpatialAccelerationBucketEntry(const TSpatialAccelerationBucketEntry<TPayloadType,T,d> & Other)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412392"></a>

## Chaos::TSpatialAccelerationBucketEntry::TSpatialAccelerationBucketEntry

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 57 · prototype

```
Chaos::TSpatialAccelerationBucketEntry::TSpatialAccelerationBucketEntry(TSpatialAccelerationBucketEntry<TPayloadType,T,d> && Other)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412393"></a>

## Chaos::TSpatialAccelerationBucketEntry::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 58 · prototype

```
TSpatialAccelerationBucketEntry<TPayloadType,T,d> & Chaos::TSpatialAccelerationBucketEntry::operator =(TSpatialAccelerationBucketEntry<TPayloadType,T,d> && Other)
```

Явное объявление · строки 58–58

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412394"></a>

## Chaos::TSpatialAccelerationBucketEntry::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 59 · prototype

```
TSpatialAccelerationBucketEntry<TPayloadType,T,d> & Chaos::TSpatialAccelerationBucketEntry::operator =(TSpatialAccelerationBucketEntry<TPayloadType,T,d> & Other)
```

Явное объявление · строки 59–59

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412395"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 63 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TSpatialAccelerationBucketEntry<TPayloadType,T,d> & BucketEntry)
```

Границы Ctags · строки 63–68

```
65 Операция — Ar << BucketEntry.Acceleration
66 Операция — Ar << BucketEntry.TypeInnerIdx
67 Возвращает Ar
```

<a id="sym-1412396"></a>

## Chaos::FreeObjHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 72 · function

```
void Chaos::FreeObjHelper(TSpatialAccelerationBucketEntry<TPayloadType,T,d> & BucketEntry)
```

Выполняет присваивание BucketEntry.Acceleration из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в BucketEntry.Acceleration значение nullptr
```

<a id="sym-1412397"></a>

## Chaos::CopyFromHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 78 · function

```
T Chaos::CopyFromHelper(const T & Src)
```

AST · строки 78–81

```
80 Возвращает Src
```

<a id="sym-1412398"></a>

## Chaos::CopyFromHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 84 · function

```
TSpatialAccelerationBucketEntry<TPayloadType,T,d> Chaos::CopyFromHelper(const TSpatialAccelerationBucketEntry<TPayloadType,T,d> & Src)
```

AST · строки 84–90

```
86 Объявляет — TSpatialAccelerationBucketEntry<TPayloadType, T, d> Copy;
87 Записывает в Copy.Acceleration значение Src.Acceleration ? Src.Acceleration->Copy() : nullptr
88 Записывает в Copy.TypeInnerIdx значение Src.TypeInnerIdx
89 Возвращает Copy
```

<a id="sym-1412399"></a>

## Chaos::TSpatialCollectionBucket::TSpatialCollectionBucket

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 96 · prototype

```
Chaos::TSpatialCollectionBucket::TSpatialCollectionBucket()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412400"></a>

## Chaos::TSpatialCollectionBucket::TSpatialCollectionBucket

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 97 · prototype

```
Chaos::TSpatialCollectionBucket::TSpatialCollectionBucket(const TSpatialCollectionBucket<TObj> & Other)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412401"></a>

## Chaos::TSpatialCollectionBucket::TSpatialCollectionBucket

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 98 · prototype

```
Chaos::TSpatialCollectionBucket::TSpatialCollectionBucket(TSpatialCollectionBucket<TObj> && Other)
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412402"></a>

## Chaos::TSpatialCollectionBucket::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 99 · prototype

```
TSpatialCollectionBucket<TObj> & Chaos::TSpatialCollectionBucket::operator =(const TSpatialCollectionBucket<TObj> & Other)
```

Явное объявление · строки 99–99

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412403"></a>

## Chaos::TSpatialCollectionBucket::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 100 · prototype

```
TSpatialCollectionBucket<TObj> & Chaos::TSpatialCollectionBucket::operator =(TSpatialCollectionBucket<TObj> && Other)
```

Явное объявление · строки 100–100

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1412404"></a>

## Chaos::TSpatialCollectionBucket::Add

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 105 · function

```
int32 Chaos::TSpatialCollectionBucket::Add(TObj && Obj)
```

AST · строки 105–119

```
107 Объявляет — uint16 Idx;
108 Если (FreeIndices.Num())
110   Записывает в Idx значение FreeIndices.Pop()
111   Записывает в Objects[Idx] значение MoveTemp(Obj)
113 Иначе
115   Записывает в Idx значение static_cast<uint16>(Objects.Add(MoveTemp(Obj)))
118 Возвращает Idx
```

<a id="sym-1412405"></a>

## Chaos::TSpatialCollectionBucket::UpdateOrAddAt

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 121 · function

```
void Chaos::TSpatialCollectionBucket::UpdateOrAddAt(uint16 Idx,TObj && Obj)
```

AST · строки 121–138

```
123 Объявляет — uint16 ObjectNum = static_cast<uint16>(Objects.Num());
124 Если (ObjectNum <= Idx)
126   Вызывает Objects.SetNum(Idx + 1)
127   Цикл — for (uint16 FreeIndex = ObjectNum; FreeIndex < Idx - 1; FreeIndex++)
129     Вызывает FreeIndices.Add(FreeIndex)
132 Иначе
134   Вызывает FreeIndices.Remove(Idx)
137 Записывает в Objects[Idx] значение MoveTemp(Obj)
```

<a id="sym-1412406"></a>

## Chaos::TSpatialCollectionBucket::Remove

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 140 · function

```
void Chaos::TSpatialCollectionBucket::Remove(uint16 Idx)
```

AST · строки 140–151

```
142 Если (Objects.Num() == Idx + 1)
144   Вызывает Objects.Pop(EAllowShrinking::No)
146 Иначе
148   Вызывает FreeObjHelper(Objects[Idx])
149   Вызывает FreeIndices.Add(Idx)
```

<a id="sym-1412407"></a>

## Chaos::TSpatialCollectionBucket::CopyFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 153 · function

```
void Chaos::TSpatialCollectionBucket::CopyFrom(const TSpatialCollectionBucket & Src)
```

AST · строки 153–161

```
155 Вызывает Objects.SetNum(Src.Objects.Num())
156 Цикл — for (int32 ObjIdx = 0; ObjIdx < Objects.Num(); ++ObjIdx)
158   Записывает в Objects[ObjIdx] значение CopyFromHelper(Src.Objects[ObjIdx])
160 Записывает в FreeIndices значение Src.FreeIndices
```

<a id="sym-1412408"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 166 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TSpatialCollectionBucket<TObj> & Bucket)
```

Границы Ctags · строки 166–171

```
168 Операция — Ar << Bucket.Objects
169 Операция — Ar << Bucket.FreeIndices
170 Возвращает Ar
```

<a id="sym-1412409"></a>

## Chaos::TSpatialTypeTuple::TSpatialTypeTuple

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 185 · prototype

```
Chaos::TSpatialTypeTuple::TSpatialTypeTuple()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412410"></a>

## Chaos::TSpatialTypeTuple::TSpatialTypeTuple

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 187 · prototype

```
Chaos::TSpatialTypeTuple::TSpatialTypeTuple(const TSpatialTypeTuple<TAcceleration,TRemaining...> & Other)
```

Явное объявление · строки 187–187

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412411"></a>

## Chaos::TSpatialTypeTupleGetter::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 199 · function

```
auto & Chaos::TSpatialTypeTupleGetter::Get(TSpatialTypeTuple<First,Rest...> & Types)
```

Границы Ctags · строки 199–199

```
199 Возвращает TSpatialTypeTupleGetter<Idx - 1, Rest...>::Get(Types.Remaining)
```

<a id="sym-1412412"></a>

## Chaos::TSpatialTypeTupleGetter::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 200 · function

```
const auto & Chaos::TSpatialTypeTupleGetter::Get(const TSpatialTypeTuple<First,Rest...> & Types)
```

Границы Ctags · строки 200–200

```
200 Возвращает TSpatialTypeTupleGetter<Idx - 1, Rest...>::Get(Types.Remaining)
```

<a id="sym-1412413"></a>

## Chaos::TSpatialTypeTupleGetter::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 206 · function

```
auto & Chaos::TSpatialTypeTupleGetter::Get(TSpatialTypeTuple<First,Rest...> & Types)
```

Границы Ctags · строки 206–206

```
206 Возвращает Types.First
```

<a id="sym-1412414"></a>

## Chaos::TSpatialTypeTupleGetter::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 207 · function

```
const auto & Chaos::TSpatialTypeTupleGetter::Get(const TSpatialTypeTuple<First,Rest...> & Types)
```

Границы Ctags · строки 207–207

```
207 Возвращает Types.First
```

<a id="sym-1412415"></a>

## Chaos::GetAccelerationsPerType

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 213 · function

```
auto & Chaos::GetAccelerationsPerType(TSpatialTypeTuple<First,Rest...> & Types)
```

Границы Ctags · строки 213–216

```
215 Возвращает TSpatialTypeTupleGetter<Idx, First, Rest...>::Get(Types)
```

<a id="sym-1412416"></a>

## Chaos::GetAccelerationsPerType

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 219 · function

```
const auto & Chaos::GetAccelerationsPerType(const TSpatialTypeTuple<First,Rest...> & Types)
```

Границы Ctags · строки 219–222

```
221 Возвращает TSpatialTypeTupleGetter<Idx, First, Rest...>::Get(Types)
```

<a id="sym-1412417"></a>

## Chaos::TSpatialAccelerationCollectionHelper::RaycastFast

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 228 · function

```
bool Chaos::TSpatialAccelerationCollectionHelper::RaycastFast(const Tuple & Types,const TVector<T,d> & Start,FQueryFastData & CurData,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3])
```

AST · строки 228–246

```
230 Объявляет — const auto& Accelerations = GetAccelerationsPerType<TypeIdx>(Types).Objects;
231 Перебор — for (const auto& Accelerator : Accelerations)
233   Если (Accelerator && !Accelerator->RaycastFast(Start, CurData, Visitor, Dir, InvDir, bParallel))
235     Возвращает false
239 Объявляет — constexpr int NextType = TypeIdx + 1;
240 Если (NextType < NumTypes)
242   Возвращает TSpatialAccelerationCollectionHelper<NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::RaycastFast(Types, Start, CurData, Visitor, Dir, InvDir, bParallel)
245 Возвращает true
```

<a id="sym-1412418"></a>

## Chaos::TSpatialAccelerationCollectionHelper::SweepFast

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 249 · function

```
bool Chaos::TSpatialAccelerationCollectionHelper::SweepFast(const Tuple & Types,const TVector<T,d> & Start,FQueryFastData & CurData,const TVector<T,d> QueryHalfExtents,SQVisitor & Visitor,const FVec3 & Dir,const FVec3 InvDir,const bool bParallel[3])
```

AST · строки 249–267

```
251 Объявляет — const auto& Accelerations = GetAccelerationsPerType<TypeIdx>(Types).Objects;
252 Перебор — for (const auto& Accelerator : Accelerations)
254   Если (Accelerator && !Accelerator->SweepFast(Start, CurData, QueryHalfExtents, Visitor, Dir, InvDir, bParallel))
256     Возвращает false
260 Объявляет — constexpr int NextType = TypeIdx + 1;
261 Если (NextType < NumTypes)
263   Возвращает TSpatialAccelerationCollectionHelper < NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::SweepFast(Types, Start, CurData, QueryHalfExtents, Visitor, Dir, InvDir, bParallel)
266 Возвращает true
```

<a id="sym-1412419"></a>

## Chaos::TSpatialAccelerationCollectionHelper::OverlapFast

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 270 · function

```
bool Chaos::TSpatialAccelerationCollectionHelper::OverlapFast(const Tuple & Types,const TAABB<T,d> QueryBounds,SQVisitor & Visitor)
```

AST · строки 270–288

```
272 Объявляет — const auto& Accelerations = GetAccelerationsPerType<TypeIdx>(Types).Objects;
273 Перебор — for (const auto& Accelerator : Accelerations)
275   Если (Accelerator && !Accelerator->OverlapFast(QueryBounds, Visitor))
277     Возвращает false
281 Объявляет — constexpr int NextType = TypeIdx + 1;
282 Если (NextType < NumTypes)
284   Возвращает TSpatialAccelerationCollectionHelper < NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::OverlapFast(Types, QueryBounds, Visitor)
287 Возвращает true
```

<a id="sym-1412420"></a>

## Chaos::TSpatialAccelerationCollectionHelper::GlobalObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 290 · function

```
void Chaos::TSpatialAccelerationCollectionHelper::GlobalObjects(const Tuple & Types,TArray<TPayloadBoundsElement<TPayloadType,T>> & ObjList)
```

AST · строки 290–307

```
292 Объявляет — const auto& Accelerations = GetAccelerationsPerType<TypeIdx>(Types).Objects;
293 Перебор — for (const auto& Accelerator : Accelerations)
295   Если (Accelerator)
298     Вызывает ObjList.Append(Accelerator->GlobalObjects())
302 Объявляет — constexpr int NextType = TypeIdx + 1;
303 Если (NextType < NumTypes)
305   Вызывает TSpatialAccelerationCollectionHelper < NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::GlobalObjects(Types, ObjList)
```

<a id="sym-1412421"></a>

## Chaos::TSpatialAccelerationCollectionHelper::SetNumFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 309 · function

```
void Chaos::TSpatialAccelerationCollectionHelper::SetNumFrom(const Tuple & TypesSrc,Tuple & TypesDest)
```

AST · строки 309–320

```
311 Объявляет — const auto& SrcAccelerations = GetAccelerationsPerType<TypeIdx>(TypesSrc).Objects;
312 Объявляет — auto& DestAccelerations = GetAccelerationsPerType<TypeIdx>(TypesDest).Objects;
313 Вызывает DestAccelerations.SetNum(SrcAccelerations.Num())
315 Объявляет — constexpr int NextType = TypeIdx + 1;
316 Если (NextType < NumTypes)
318   Вызывает TSpatialAccelerationCollectionHelper < NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::SetNumFrom(TypesSrc, TypesDest)
```

<a id="sym-1412422"></a>

## Chaos::TSpatialAccelerationCollectionHelper::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 322 · function

```
void Chaos::TSpatialAccelerationCollectionHelper::Reset(const Tuple & Types)
```

AST · строки 322–338

```
324 Объявляет — auto& Accelerations = GetAccelerationsPerType<TypeIdx>(Types).Objects;
325 Перебор — for (auto& Accelerator : Accelerations)
327   Если (Accelerator)
329     Вызывает Accelerator->Reset()
333 Объявляет — constexpr int NextType = TypeIdx + 1;
334 Если (NextType < NumTypes)
336   Вызывает TSpatialAccelerationCollectionHelper < NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::Reset(Types)
```

<a id="sym-1412423"></a>

## Chaos::TSpatialAccelerationCollectionHelper::CacheOverlappingLeaves

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 341 · function

```
void Chaos::TSpatialAccelerationCollectionHelper::CacheOverlappingLeaves(const Tuple & Types)
```

AST · строки 341–356

```
343 Объявляет — auto& Accelerations = GetAccelerationsPerType<TypeIdx>(Types).Objects;
344 Перебор — for (auto& Accelerator : Accelerations)
346   Если (Accelerator)
348     Вызывает Accelerator->CacheOverlappingLeaves()
351 Объявляет — constexpr int NextType = TypeIdx + 1;
352 Если (NextType < NumTypes)
354   Вызывает TSpatialAccelerationCollectionHelper < NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::CacheOverlappingLeaves(Types)
```

<a id="sym-1412424"></a>

## Chaos::TSpatialAccelerationCollectionHelper::FindTypeIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 358 · function

```
uint16 Chaos::TSpatialAccelerationCollectionHelper::FindTypeIdx(const Tuple & Types,SpatialAccelerationType Type)
```

AST · строки 358–375

```
360 Операция — using AccelType = typename std::remove_pointer<typename decltype(GetAccelerationsPerType<TypeIdx>(Types).Objects)::ElementType>::type;
361 Если (AccelType::StaticType == Type)
363   Возвращает TypeIdx
366 Объявляет — constexpr int NextType = TypeIdx + 1;
367 Если (NextType < NumTypes)
369   Возвращает TSpatialAccelerationCollectionHelper < NextType < NumTypes ? NextType : 0, NumTypes, Tuple, TPayloadType, T, d>::FindTypeIdx(Types, Type)
371 Иначе
373   Возвращает NumTypes
```

<a id="sym-1412425"></a>

## Chaos::PBDComputeConstraintsLowLevel_Helper

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 379 · function

```
std::enable_if_t<std::is_same_v<typename SpatialAccelerationCollection::TPayloadType,FAccelerationStructureHandle>,void> Chaos::PBDComputeConstraintsLowLevel_Helper(FReal Dt,const SpatialAccelerationCollection & Accel,FSpatialAccelerationBroadPhase & BroadPhase,Private::FCollisionConstraintAllocator * Allocator,const FCollisionDetectorSettings & Settings,IResimCacheBase * ResimCache)
```

Передаёт управление BroadPhase.ProduceOverlaps с аргументами Dt, Accel, Allocator, Settings, ResimCache. Сам вызов записан как отдельная инструкция.

AST · строки 379–382

```
381 Вызывает BroadPhase.ProduceOverlaps(Dt, Accel, Allocator, Settings, ResimCache)
```

<a id="sym-1412426"></a>

## Chaos::PBDComputeConstraintsLowLevel_Helper

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 385 · function

```
std::enable_if_t<!std::is_same_v<typename SpatialAccelerationCollection::TPayloadType,FAccelerationStructureHandle>,void> Chaos::PBDComputeConstraintsLowLevel_Helper(FReal Dt,const SpatialAccelerationCollection & Accel,FSpatialAccelerationBroadPhase & BroadPhase,Private::FCollisionConstraintAllocator * Allocator,const FCollisionDetectorSettings & Settings,IResimCacheBase * ResimCache)
```

AST · строки 385–387

```
386 Пустое тело функции.
```

<a id="sym-1412427"></a>

## Chaos::TSpatialAccelerationCollection::TSpatialAccelerationCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 403 · function

```
Chaos::TSpatialAccelerationCollection::TSpatialAccelerationCollection()
```

AST · строки 403–405

```
404 Пустое тело функции.
```

<a id="sym-1412428"></a>

## Chaos::TSpatialAccelerationCollection::AddSubstructure

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 407 · function

```
FSpatialAccelerationIdx Chaos::TSpatialAccelerationCollection::AddSubstructure(TUniquePtr<ISpatialAcceleration<TPayloadType,T,d>> && Substructure,uint16 BucketIdx,uint16 BucketInnerIdx)
```

AST · строки 407–436

```
409 Вызывает check(BucketIdx < MaxBuckets)
410 Объявляет — FSpatialAccelerationIdx Result;
411 Записывает в Result.Bucket значение BucketIdx
413 Объявляет — ISpatialAcceleration<TPayloadType, T, d>* AccelPtr = Substructure.Get();
414 Объявляет — BucketEntryType BucketEntry;
415 Записывает в BucketEntry.Acceleration значение MoveTemp(Substructure)
417 Объявляет — const int32 TypeIdx = GetTypeIdx(AccelPtr);
418 Выбор ветви — switch (TypeIdx)
420   Ветка 0
420     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<0>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<0, std::tuple<TSpatialAccelerationTypes...>>::type>()))
420     Выходит из ближайшего цикла или switch — break;
421   Ветка 1
421     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<ClampedIdx(1)>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<ClampedIdx(1), std::tuple<TSpatialAccelerationTypes...>>::type>()))
421     Выходит из ближайшего цикла или switch — break;
422   Ветка 2
422     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<ClampedIdx(2)>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<ClampedIdx(2), std::tuple<TSpatialAccelerationTypes...>>::type>()))
422     Выходит из ближайшего цикла или switch — break;
423   Ветка 3
423     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<ClampedIdx(3)>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<ClampedIdx(3), std::tuple<TSpatialAccelerationTypes...>>::type>()))
423     Выходит из ближайшего цикла или switch — break;
424   Ветка 4
424     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<ClampedIdx(4)>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<ClampedIdx(4), std::tuple<TSpatialAccelerationTypes...>>::type>()))
424     Выходит из ближайшего цикла или switch — break;
425   Ветка 5
425     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<ClampedIdx(5)>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<ClampedIdx(5), std::tuple<TSpatialAccelerationTypes...>>::type>()))
425     Выходит из ближайшего цикла или switch — break;
426   Ветка 6
426     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<ClampedIdx(6)>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<ClampedIdx(6), std::tuple<TSpatialAccelerationTypes...>>::type>()))
426     Выходит из ближайшего цикла или switch — break;
427   Ветка 7
427     Записывает в BucketEntry.TypeInnerIdx значение static_cast<uint16>(GetAccelerationsPerType<ClampedIdx(7)>(Types).Add(&AccelPtr->template AsChecked<typename std::tuple_element<ClampedIdx(7), std::tuple<TSpatialAccelerationTypes...>>::type>()))
427     Выходит из ближайшего цикла или switch — break;
430 Обновляет this->ActiveBucketsMask операцией |= с (1 << BucketIdx)
432 Записывает в Result.InnerIdx значение BucketInnerIdx
433 Вызывает Buckets[BucketIdx].UpdateOrAddAt(BucketInnerIdx, MoveTemp(BucketEntry))
435 Возвращает Result
```

<a id="sym-1412429"></a>

## Chaos::TSpatialAccelerationCollection::CacheOverlappingLeaves

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 439 · function

```
void Chaos::TSpatialAccelerationCollection::CacheOverlappingLeaves()
```

AST · строки 439–442

```
441 Вызывает TSpatialAccelerationCollectionHelper<0, NumTypes, decltype(Types), TPayloadType, T, d>::CacheOverlappingLeaves(Types)
```

<a id="sym-1412430"></a>

## Chaos::TSpatialAccelerationCollection::RemoveSubstructure

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 444 · function

```
TUniquePtr<ISpatialAcceleration<TPayloadType,T,d>> Chaos::TSpatialAccelerationCollection::RemoveSubstructure(FSpatialAccelerationIdx Idx)
```

AST · строки 444–469

```
446 Объявляет — TUniquePtr <ISpatialAcceleration<TPayloadType, T, d>> Removed;
448 Объявляет — BucketEntryType& BucketEntry = Buckets[Idx.Bucket].Objects[Idx.InnerIdx];
449 Объявляет — const int32 TypeIdx = GetTypeIdx(BucketEntry.Acceleration.Get());
450 Выбор ветви — switch (TypeIdx)
452   Ветка 0
452     Вызывает GetAccelerationsPerType<0>(Types).Remove(BucketEntry.TypeInnerIdx)
452     Выходит из ближайшего цикла или switch — break;
453   Ветка 1
453     Вызывает GetAccelerationsPerType<ClampedIdx(1)>(Types).Remove(BucketEntry.TypeInnerIdx)
453     Выходит из ближайшего цикла или switch — break;
454   Ветка 2
454     Вызывает GetAccelerationsPerType<ClampedIdx(2)>(Types).Remove(BucketEntry.TypeInnerIdx)
454     Выходит из ближайшего цикла или switch — break;
455   Ветка 3
455     Вызывает GetAccelerationsPerType<ClampedIdx(3)>(Types).Remove(BucketEntry.TypeInnerIdx)
455     Выходит из ближайшего цикла или switch — break;
456   Ветка 4
456     Вызывает GetAccelerationsPerType<ClampedIdx(4)>(Types).Remove(BucketEntry.TypeInnerIdx)
456     Выходит из ближайшего цикла или switch — break;
457   Ветка 5
457     Вызывает GetAccelerationsPerType<ClampedIdx(5)>(Types).Remove(BucketEntry.TypeInnerIdx)
457     Выходит из ближайшего цикла или switch — break;
458   Ветка 6
458     Вызывает GetAccelerationsPerType<ClampedIdx(6)>(Types).Remove(BucketEntry.TypeInnerIdx)
458     Выходит из ближайшего цикла или switch — break;
459   Ветка 7
459     Вызывает GetAccelerationsPerType<ClampedIdx(7)>(Types).Remove(BucketEntry.TypeInnerIdx)
459     Выходит из ближайшего цикла или switch — break;
461 Записывает в Removed значение MoveTemp(BucketEntry.Acceleration)
463 Вызывает Buckets[Idx.Bucket].Remove(Idx.InnerIdx)
464 Если (Buckets[Idx.Bucket].Objects.Num() == 0)
466   Обновляет this->ActiveBucketsMask операцией &= с ~(1 << Idx.Bucket)
468 Возвращает Removed
```

<a id="sym-1412431"></a>

## Chaos::TSpatialAccelerationCollection::GetSubstructure

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 471 · function

```
ISpatialAcceleration<TPayloadType,T,d> * Chaos::TSpatialAccelerationCollection::GetSubstructure(FSpatialAccelerationIdx Idx)
```

AST · строки 471–480

```
473 Вызывает check(Idx.Bucket < MaxBuckets)
474 Если (Buckets[Idx.Bucket].Objects.Num() > 0)
476   Возвращает Buckets[Idx.Bucket].Objects[Idx.InnerIdx].Acceleration.Get()
479 Возвращает nullptr
```

<a id="sym-1412432"></a>

## Chaos::TSpatialAccelerationCollection::SwapSubstructure

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 482 · function

```
void Chaos::TSpatialAccelerationCollection::SwapSubstructure(ISpatialAccelerationCollection<TPayloadType,T,d> & InOther,FSpatialAccelerationIdx Idx)
```

AST · строки 482–497

```
484 Операция — using ThisType = decltype(this);
485 Объявляет — ThisType Other = static_cast<ThisType>(&InOther);
487 Вызывает check(Idx.Bucket < MaxBuckets)
488 Вызывает check(Idx.Bucket < Other->MaxBuckets)
489 Вызывает check(Buckets[Idx.Bucket].Objects.Num() > Idx.InnerIdx)
490 Вызывает check(Other->Buckets[Idx.Bucket].Objects.Num() > Idx.InnerIdx)
492 Объявляет — TUniquePtr<ISpatialAcceleration<TPayloadType, T, d>> OtherSubStructure = Other->RemoveSubstructure(Idx);
493 Объявляет — TUniquePtr<ISpatialAcceleration<TPayloadType, T, d>> ThisSubStructure = RemoveSubstructure(Idx);
495 Вызывает Other->AddSubstructure(MoveTemp(ThisSubStructure), Idx.Bucket, Idx.InnerIdx)
496 Вызывает AddSubstructure(MoveTemp(OtherSubStructure), Idx.Bucket, Idx.InnerIdx)
```

<a id="sym-1412433"></a>

## Chaos::TSpatialAccelerationCollection::Reset

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 499 · function

```
void Chaos::TSpatialAccelerationCollection::Reset()
```

AST · строки 499–503

```
501 Вызывает SCOPE_CYCLE_COUNTER(STAT_AccelerationStructureReset)
502 Вызывает TSpatialAccelerationCollectionHelper<0, NumTypes, decltype(Types), TPayloadType, T, d>::Reset(Types)
```

<a id="sym-1412434"></a>

## Chaos::TSpatialAccelerationCollection::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 505 · function

```
void Chaos::TSpatialAccelerationCollection::Raycast(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,ISpatialVisitor<TPayloadType,T> & Visitor) const
```

AST · строки 505–509

```
507 Объявляет — TSpatialVisitor<TPayloadType, T> ProxyVisitor(Visitor);
508 Вызывает Raycast(Start, Dir, Length, ProxyVisitor)
```

<a id="sym-1412435"></a>

## Chaos::TSpatialAccelerationCollection::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 512 · function

```
void Chaos::TSpatialAccelerationCollection::Raycast(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,SQVisitor & Visitor) const
```

AST · строки 512–516

```
514 Объявляет — FQueryFastData QueryFastData(Dir, Length);
515 Вызывает TSpatialAccelerationCollectionHelper<0, NumTypes, decltype(Types), TPayloadType, T, d>::RaycastFast(Types, Start, QueryFastData, Visitor, QueryFastData.Dir, QueryFastData.InvDir, QueryFastData.bParallel)
```

<a id="sym-1412436"></a>

## Chaos::TSpatialAccelerationCollection::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 518 · function

```
void Chaos::TSpatialAccelerationCollection::Sweep(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,const TVector<T,d> QueryHalfExtents,ISpatialVisitor<TPayloadType,T> & Visitor) const
```

AST · строки 518–522

```
520 Объявляет — TSpatialVisitor<TPayloadType, T> ProxyVisitor(Visitor);
521 Вызывает Sweep(Start, Dir, Length, QueryHalfExtents, ProxyVisitor)
```

<a id="sym-1412437"></a>

## Chaos::TSpatialAccelerationCollection::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 525 · function

```
void Chaos::TSpatialAccelerationCollection::Sweep(const TVector<T,d> & Start,const TVector<T,d> & Dir,const T Length,const TVector<T,d> QueryHalfExtents,SQVisitor & Visitor) const
```

AST · строки 525–529

```
527 Объявляет — FQueryFastData QueryFastData(Dir, Length);
528 Вызывает TSpatialAccelerationCollectionHelper<0, NumTypes, decltype(Types), TPayloadType, T, d>::SweepFast(Types, Start, QueryFastData, QueryHalfExtents, Visitor, QueryFastData.Dir, QueryFastData.InvDir, QueryFastData.bParallel)
```

<a id="sym-1412438"></a>

## Chaos::TSpatialAccelerationCollection::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 531 · function

```
void Chaos::TSpatialAccelerationCollection::Overlap(const TAABB<T,d> & QueryBounds,ISpatialVisitor<TPayloadType,T> & Visitor) const
```

AST · строки 531–535

```
533 Объявляет — TSpatialVisitor<TPayloadType, T> ProxyVisitor(Visitor);
534 Вызывает Overlap(QueryBounds, ProxyVisitor)
```

<a id="sym-1412439"></a>

## Chaos::TSpatialAccelerationCollection::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 538 · function

```
std::enable_if_t<!std::is_same_v<SQVisitor,typename Private::FSimOverlapVisitor>,void> Chaos::TSpatialAccelerationCollection::Overlap(const TAABB<T,3> & QueryBounds,SQVisitor & Visitor) const
```

AST · строки 538–541

```
540 Вызывает TSpatialAccelerationCollectionHelper<0, NumTypes, decltype(Types), TPayloadType, T, d>::OverlapFast(Types, QueryBounds, Visitor)
```

<a id="sym-1412440"></a>

## Chaos::TSpatialAccelerationCollection::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 544 · function

```
std::enable_if_t<std::is_same_v<SQVisitor,typename Private::FSimOverlapVisitor>,void> Chaos::TSpatialAccelerationCollection::Overlap(const TAABB<T,3> & QueryBounds,SQVisitor & Visitor) const
```

AST · строки 544–562

```
546 Объявляет — const BucketType& Bucket = Buckets[0];
548 Объявляет — int BucketInnerIdx = 0;
549 Перебор — for (const BucketEntryType& BucketEntry : Bucket.Objects)
551   Объявляет — constexpr uint16 DefaultQueryOnlyAsUInt16 = static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::DefaultQueryOnly);
552   Объявляет — constexpr uint16 DynamicQueryOnlyAsUInt16 = static_cast<std::underlying_type_t<ESpatialAccelerationCollectionBucketInnerIndex>>(ESpatialAccelerationCollectionBucketInnerIndex::DynamicQueryOnly);
554   Если (BucketInnerIdx != DefaultQueryOnlyAsUInt16 && BucketInnerIdx != DynamicQueryOnlyAsUInt16)
556     Объявляет — auto AccelStructure = static_cast<Chaos::TAABBTree<TPayloadType, Chaos::TAABBTreeLeafArray<Chaos::FAccelerationStructureHandle, true, T>, true, T>*>(BucketEntry.Acceleration.Get());
557     Вызывает AccelStructure->OverlapFast(QueryBounds, Visitor)
559   Операция — BucketInnerIdx++
```

<a id="sym-1412441"></a>

## Chaos::TSpatialAccelerationCollection::GlobalObjects

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 564 · function

```
TArray<TPayloadBoundsElement<TPayloadType,T>> Chaos::TSpatialAccelerationCollection::GlobalObjects() const
```

AST · строки 564–569

```
566 Объявляет — TArray<TPayloadBoundsElement<TPayloadType, T>> ObjList;
567 Вызывает TSpatialAccelerationCollectionHelper<0, NumTypes, decltype(Types), TPayloadType, T, d>::GlobalObjects(Types, ObjList)
568 Возвращает ObjList
```

<a id="sym-1412442"></a>

## Chaos::TSpatialAccelerationCollection::VisitAllSpatialIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 573 · function

```
void Chaos::TSpatialAccelerationCollection::VisitAllSpatialIndices(TVisitor Visitor) const
```

AST · строки 573–589

```
575 Объявляет — uint16 BucketIdx = 0;
576 Перебор — for (const BucketType& Bucket : Buckets)
578   Объявляет — uint16 InnerIdx = 0;
579   Перебор — for (const BucketEntryType& Entry : Bucket.Objects)
581     Если (Entry.Acceleration)
583       Вызывает Visitor(FSpatialAccelerationIdx{ BucketIdx, InnerIdx })
585     Операция — ++InnerIdx
587   Операция — ++BucketIdx
```

<a id="sym-1412443"></a>

## Chaos::TSpatialAccelerationCollection::GetAllSpatialIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 591 · function

```
TArray<FSpatialAccelerationIdx> Chaos::TSpatialAccelerationCollection::GetAllSpatialIndices() const
```

AST · строки 591–602

```
593 Объявляет — uint16 BucketIdx = 0;
594 Объявляет — TArray<FSpatialAccelerationIdx> Indices;
595 Вызывает VisitAllSpatialIndices( [&Indices](FSpatialAccelerationIdx Idx) { Indices.Add(Idx); } )
601 Возвращает Indices
```

<a id="sym-1412444"></a>

## Chaos::TSpatialAccelerationCollection::GetAllSpatialIndices::__anondeac27970102

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 597 · function

```
Chaos::TSpatialAccelerationCollection::GetAllSpatialIndices::__anondeac27970102(FSpatialAccelerationIdx Idx)
```

Лямбда AST · строки 597–599

```
596 Захват лямбды — [&Indices]
598 Вызывает Indices.Add(Idx)
```

<a id="sym-1412445"></a>

## Chaos::TSpatialAccelerationCollection::RemoveElementFrom

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 605 · function

```
bool Chaos::TSpatialAccelerationCollection::RemoveElementFrom(const TPayloadType & Payload,FSpatialAccelerationIdx SpatialIdx)
```

AST · строки 605–625

```
607 Объявляет — const uint16 UseBucket = ((1 << SpatialIdx.Bucket) & this->ActiveBucketsMask) ? SpatialIdx.Bucket : 0;
608 Объявляет — bool bSuccess = Buckets[UseBucket].Objects[SpatialIdx.InnerIdx].Acceleration->RemoveElement(Payload);
609 Если (!bSuccess)
612   Вызывает VisitAllSpatialIndices( [this, &Payload, &SpatialIdx, &bSuccess](FSpatialAccelerationIdx Idx) { if (!(Idx == SpatialIdx)) { const uint16 Buckt = ((1 << Idx.Bucket) & this->ActiveBucketsMask) ? Idx.Bucket : 0; const bool bRemoved = Buckets[Buckt].Objects[Idx.InnerIdx].Acceleration->RemoveElement(Payload); bSuccess |= bRemoved; } } )
624 Возвращает bSuccess
```

<a id="sym-1412446"></a>

## Chaos::TSpatialAccelerationCollection::RemoveElementFrom::__anondeac27970202

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 614 · function

```
Chaos::TSpatialAccelerationCollection::RemoveElementFrom::__anondeac27970202(FSpatialAccelerationIdx Idx)
```

Лямбда AST · строки 614–621

```
613 Захват лямбды — [this, &Payload, &SpatialIdx, &bSuccess]
615 Если (!(Idx == SpatialIdx))
617   Объявляет — const uint16 Buckt = ((1 << Idx.Bucket) & this->ActiveBucketsMask) ? Idx.Bucket : 0;
618   Объявляет — const bool bRemoved = Buckets[Buckt].Objects[Idx.InnerIdx].Acceleration->RemoveElement(Payload);
619   Обновляет bSuccess операцией |= с bRemoved
```

<a id="sym-1412447"></a>

## Chaos::TSpatialAccelerationCollection::NeedUpdateElementIn

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 627 · function

```
bool Chaos::TSpatialAccelerationCollection::NeedUpdateElementIn(const TPayloadType & Payload,const TAABB<T,d> & NewBounds,FSpatialAccelerationIdx SpatialIdx)
```

AST · строки 627–631

```
629 Объявляет — const uint16 UseBucket = ((1 << SpatialIdx.Bucket) & this->ActiveBucketsMask) ? SpatialIdx.Bucket : 0;
630 Возвращает Buckets[UseBucket].Objects[SpatialIdx.InnerIdx].Acceleration->NeedUpdateElement(Payload, NewBounds)
```

<a id="sym-1412448"></a>

## Chaos::TSpatialAccelerationCollection::UpdateElementIn

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 634 · function

```
bool Chaos::TSpatialAccelerationCollection::UpdateElementIn(const TPayloadType & Payload,const TAABB<T,d> & NewBounds,bool bHasBounds,FSpatialAccelerationIdx SpatialIdx)
```

AST · строки 634–653

```
636 Объявляет — const uint16 UseBucket = ((1 << SpatialIdx.Bucket) & this->ActiveBucketsMask) ? SpatialIdx.Bucket : 0;
637 Объявляет — bool bElementExisted = Buckets[UseBucket].Objects[SpatialIdx.InnerIdx].Acceleration->UpdateElement(Payload, NewBounds, bHasBounds);
639 Если (!bElementExisted)
641   Вызывает VisitAllSpatialIndices( [this, &Payload, &SpatialIdx, &bElementExisted](FSpatialAccelerationIdx Idx) { if (!(Idx == SpatialIdx)) { const uint16 Buckt = ((1 << Idx.Bucket) & this->ActiveBucketsMask) ? Idx.Bucket : 0; const bool Removed = Buckets[Buckt].Objects[Idx.InnerIdx].Acceleration->RemoveElement(Payload); bElementExisted = bElementExisted || Removed; } })
652 Возвращает bElementExisted
```

<a id="sym-1412449"></a>

## Chaos::TSpatialAccelerationCollection::UpdateElementIn::__anondeac27970302

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 643 · function

```
Chaos::TSpatialAccelerationCollection::UpdateElementIn::__anondeac27970302(FSpatialAccelerationIdx Idx)
```

Лямбда AST · строки 643–650

```
642 Захват лямбды — [this, &Payload, &SpatialIdx, &bElementExisted]
644 Если (!(Idx == SpatialIdx))
646   Объявляет — const uint16 Buckt = ((1 << Idx.Bucket) & this->ActiveBucketsMask) ? Idx.Bucket : 0;
647   Объявляет — const bool Removed = Buckets[Buckt].Objects[Idx.InnerIdx].Acceleration->RemoveElement(Payload);
648   Записывает в bElementExisted значение bElementExisted || Removed
```

<a id="sym-1412450"></a>

## Chaos::TSpatialAccelerationCollection::Copy

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 655 · function

```
TUniquePtr<ISpatialAcceleration<TPayloadType,T,d>> Chaos::TSpatialAccelerationCollection::Copy() const
```

AST · строки 655–658

```
657 Возвращает TUniquePtr<ISpatialAcceleration<TPayloadType, T, d>>(new TSpatialAccelerationCollection<TSpatialAccelerationTypes...>(*this))
```

<a id="sym-1412451"></a>

## Chaos::TSpatialAccelerationCollection::PBDComputeConstraintsLowLevel

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 660 · function

```
void Chaos::TSpatialAccelerationCollection::PBDComputeConstraintsLowLevel(T Dt,FSpatialAccelerationBroadPhase & BroadPhase,Private::FCollisionConstraintAllocator * Allocator,const FCollisionDetectorSettings & Settings,IResimCacheBase * ResimCache) const
```

Передаёт управление PBDComputeConstraintsLowLevel_Helper с аргументами Dt, *this, BroadPhase, Allocator, Settings, ResimCache. Сам вызов записан как отдельная инструкция.

AST · строки 660–663

```
662 Вызывает PBDComputeConstraintsLowLevel_Helper(Dt, *this, BroadPhase, Allocator, Settings, ResimCache)
```

<a id="sym-1412452"></a>

## Chaos::TSpatialAccelerationCollection::DebugDraw

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 666 · function

```
void Chaos::TSpatialAccelerationCollection::DebugDraw(ISpacialDebugDrawInterface<T> * InInterface) const
```

AST · строки 666–678

```
668 Перебор — for (const BucketType& Bucket : Buckets)
670   Перебор — for (const BucketEntryType& Entry : Bucket.Objects)
672     Если (Entry.Acceleration)
674       Вызывает Entry.Acceleration->DebugDraw(InInterface)
```

<a id="sym-1412453"></a>

## Chaos::TSpatialAccelerationCollection::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 681 · function

```
void Chaos::TSpatialAccelerationCollection::Serialize(FChaosArchive & Ar)
```

AST · строки 681–710

```
686 Цикл — for (int BucketIdx = 0; BucketIdx < MaxBuckets; ++BucketIdx)
688   Операция — Ar << Buckets[BucketIdx]
690   Если (Ar.IsLoading())
692     Перебор — for (const BucketEntryType& Entry : Buckets[BucketIdx].Objects)
694       Объявляет — ISpatialAcceleration<TPayloadType, T, d>* RawPtr = Entry.Acceleration.Get();
695       Объявляет — const int32 TypeIdx = GetTypeIdx(RawPtr);
696       Выбор ветви — switch (TypeIdx)
698         Ветка 0
698           Записывает в GetAccelerationsPerType<0>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<0, std::tuple<TSpatialAccelerationTypes...>>::type>()
698           Выходит из ближайшего цикла или switch — break;
699         Ветка 1
699           Записывает в GetAccelerationsPerType<ClampedIdx(1)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(1), std::tuple<TSpatialAccelerationTypes...>>::type>()
699           Выходит из ближайшего цикла или switch — break;
700         Ветка 2
700           Записывает в GetAccelerationsPerType<ClampedIdx(2)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(2), std::tuple<TSpatialAccelerationTypes...>>::type>()
700           Выходит из ближайшего цикла или switch — break;
701         Ветка 3
701           Записывает в GetAccelerationsPerType<ClampedIdx(3)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(3), std::tuple<TSpatialAccelerationTypes...>>::type>()
701           Выходит из ближайшего цикла или switch — break;
702         Ветка 4
702           Записывает в GetAccelerationsPerType<ClampedIdx(4)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(4), std::tuple<TSpatialAccelerationTypes...>>::type>()
702           Выходит из ближайшего цикла или switch — break;
703         Ветка 5
703           Записывает в GetAccelerationsPerType<ClampedIdx(5)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(5), std::tuple<TSpatialAccelerationTypes...>>::type>()
703           Выходит из ближайшего цикла или switch — break;
704         Ветка 6
704           Записывает в GetAccelerationsPerType<ClampedIdx(6)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(6), std::tuple<TSpatialAccelerationTypes...>>::type>()
704           Выходит из ближайшего цикла или switch — break;
705         Ветка 7
705           Записывает в GetAccelerationsPerType<ClampedIdx(7)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(7), std::tuple<TSpatialAccelerationTypes...>>::type>()
705           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1412454"></a>

## Chaos::TSpatialAccelerationCollection::DumpStats

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 713 · function

```
void Chaos::TSpatialAccelerationCollection::DumpStats() const
```

AST · строки 713–719

```
715 Если (GLog)
717   Вызывает DumpStatsTo(*GLog)
```

<a id="sym-1412455"></a>

## Chaos::TSpatialAccelerationCollection::DumpStatsTo

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 721 · function

```
void Chaos::TSpatialAccelerationCollection::DumpStatsTo(FOutputDevice & Ar) const
```

AST · строки 721–735

```
723 Цикл — for(int BucketIdx = 0; BucketIdx < MaxBuckets; ++BucketIdx)
725   Объявляет — const BucketType& Bucket = Buckets[BucketIdx];
726   Вызывает Ar.Logf(TEXT("Bucket %d (%d entries):"), BucketIdx, Bucket.Objects.Num())
728   Цикл — for(int EntryIdx = 0; EntryIdx < Bucket.Objects.Num(); ++EntryIdx)
730     Вызывает Ar.Logf(TEXT("\tEntry %d"), EntryIdx)
731     Вызывает Bucket.Objects[EntryIdx].Acceleration->DumpStatsTo(Ar)
732     Вызывает Ar.Logf(TEXT(""))
```

<a id="sym-1412456"></a>

## Chaos::TSpatialAccelerationCollection::TSpatialAccelerationCollection

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 740 · function

```
Chaos::TSpatialAccelerationCollection::TSpatialAccelerationCollection(const TSpatialAccelerationCollection<TSpatialAccelerationTypes...> & Other)
```

AST · строки 740–767

```
743 Вызывает TSpatialAccelerationCollectionHelper<0, NumTypes, decltype(Types), TPayloadType, T, d>::SetNumFrom(Other.Types, Types)
744 Записывает в this->ActiveBucketsMask значение Other.ActiveBucketsMask
746 Цикл — for (int BucketIdx = 0; BucketIdx < MaxBuckets; ++BucketIdx)
748   Вызывает Buckets[BucketIdx].CopyFrom(Other.Buckets[BucketIdx])
749   Объявляет — bool bFirst = true;
750   Перебор — for (const BucketEntryType& Entry : Buckets[BucketIdx].Objects)
752     Объявляет — ISpatialAcceleration<TPayloadType, T, d>* RawPtr = Entry.Acceleration.Get();
753     Объявляет — const int32 TypeIdx = GetTypeIdx(RawPtr);
754     Выбор ветви — switch (TypeIdx)
756       Ветка 0
756         Записывает в GetAccelerationsPerType<0>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<0, std::tuple<TSpatialAccelerationTypes...>>::type>()
756         Выходит из ближайшего цикла или switch — break;
757       Ветка 1
757         Записывает в GetAccelerationsPerType<ClampedIdx(1)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(1), std::tuple<TSpatialAccelerationTypes...>>::type>()
757         Выходит из ближайшего цикла или switch — break;
758       Ветка 2
758         Записывает в GetAccelerationsPerType<ClampedIdx(2)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(2), std::tuple<TSpatialAccelerationTypes...>>::type>()
758         Выходит из ближайшего цикла или switch — break;
759       Ветка 3
759         Записывает в GetAccelerationsPerType<ClampedIdx(3)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(3), std::tuple<TSpatialAccelerationTypes...>>::type>()
759         Выходит из ближайшего цикла или switch — break;
760       Ветка 4
760         Записывает в GetAccelerationsPerType<ClampedIdx(4)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(4), std::tuple<TSpatialAccelerationTypes...>>::type>()
760         Выходит из ближайшего цикла или switch — break;
761       Ветка 5
761         Записывает в GetAccelerationsPerType<ClampedIdx(5)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(5), std::tuple<TSpatialAccelerationTypes...>>::type>()
761         Выходит из ближайшего цикла или switch — break;
762       Ветка 6
762         Записывает в GetAccelerationsPerType<ClampedIdx(6)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(6), std::tuple<TSpatialAccelerationTypes...>>::type>()
762         Выходит из ближайшего цикла или switch — break;
763       Ветка 7
763         Записывает в GetAccelerationsPerType<ClampedIdx(7)>(Types).Objects[Entry.TypeInnerIdx] значение &RawPtr->template AsChecked<typename std::tuple_element<ClampedIdx(7), std::tuple<TSpatialAccelerationTypes...>>::type>()
763         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1412457"></a>

## Chaos::TSpatialAccelerationCollection::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 769 · prototype

```
TSpatialAccelerationCollection<TSpatialAccelerationTypes...> & Chaos::TSpatialAccelerationCollection::operator =(const TSpatialAccelerationCollection<TSpatialAccelerationTypes...> & Other)
```

Явное объявление · строки 769–769

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412458"></a>

## Chaos::TSpatialAccelerationCollection::DeepAssign

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 770 · function

```
void Chaos::TSpatialAccelerationCollection::DeepAssign(const ISpatialAcceleration<TPayloadType,FReal,3> & Other)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 770–773

```
772 Вызывает check(false)
```

<a id="sym-1412459"></a>

## Chaos::TSpatialAccelerationCollection::ClampedIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 775 · function

```
uint32 Chaos::TSpatialAccelerationCollection::ClampedIdx(uint32 Idx)
```

AST · строки 775–778

```
777 Возвращает Idx < NumTypes ? Idx : 0
```

<a id="sym-1412460"></a>

## Chaos::TSpatialAccelerationCollection::GetTypeIdx

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialAccelerationCollection.h, строка 780 · function

```
uint8 Chaos::TSpatialAccelerationCollection::GetTypeIdx(const ISpatialAcceleration<TPayloadType,T,d> * Accel)
```

AST · строки 780–824

```
782 Если (Accel->template As<typename std::tuple_element<0, std::tuple< TSpatialAccelerationTypes...>>::type> ())
784   Возвращает 0
787 Если (Accel->template As<typename std::tuple_element<ClampedIdx(1), std::tuple< TSpatialAccelerationTypes...>>::type> ())
789   Возвращает 1
792 Если (Accel->template As<typename std::tuple_element<ClampedIdx(2), std::tuple< TSpatialAccelerationTypes...>>::type> ())
794   Возвращает 2
797 Если (Accel->template As<typename std::tuple_element<ClampedIdx(3), std::tuple< TSpatialAccelerationTypes...>>::type> ())
799   Возвращает 3
802 Если (Accel->template As<typename std::tuple_element<ClampedIdx(4), std::tuple< TSpatialAccelerationTypes...>>::type> ())
804   Возвращает 4
807 Если (Accel->template As<typename std::tuple_element<ClampedIdx(5), std::tuple< TSpatialAccelerationTypes...>>::type> ())
809   Возвращает 5
812 Если (Accel->template As<typename std::tuple_element<ClampedIdx(6), std::tuple< TSpatialAccelerationTypes...>>::type> ())
814   Возвращает 6
817 Если (Accel->template As<typename std::tuple_element<ClampedIdx(7), std::tuple< TSpatialAccelerationTypes...>>::type> ())
819   Возвращает 7
822 Вызывает check(false)
823 Возвращает 0
```

<a id="sym-1412461"></a>

## Chaos::TSpatialHash::TSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 13 · function

```
Chaos::TSpatialHash::TSpatialHash(const TArray<TVec3<T>> & Particles,const T Radius)
```

AST · строки 13–17

```
14 Инициализирует — : MParticles(Particles)
16 Вызывает Init(Radius)
```

<a id="sym-1412462"></a>

## Chaos::TSpatialHash::TSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 19 · function

```
Chaos::TSpatialHash::TSpatialHash(const TArray<TVec3<T>> & Particles)
```

AST · строки 19–23

```
20 Инициализирует — : MParticles(Particles)
22 Вызывает Init()
```

<a id="sym-1412463"></a>

## Chaos::TSpatialHash::~TSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 25 · prototype

```
Chaos::TSpatialHash::~TSpatialHash()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412464"></a>

## Chaos::TSpatialHash::Update

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 27 · prototype

```
void Chaos::TSpatialHash::Update(const TArray<TVec3<T>> & Particles,const T Radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1412465"></a>

## Chaos::TSpatialHash::Update

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 28 · prototype

```
void Chaos::TSpatialHash::Update(const TArray<TVec3<T>> & Particles)
```

Реализация для этой записи пока не установлена.

<a id="sym-1412466"></a>

## Chaos::TSpatialHash::Update

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 29 · prototype

```
void Chaos::TSpatialHash::Update(const T Radius)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398541)

<a id="sym-1412467"></a>

## Chaos::TSpatialHash::GetClosestPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 32 · prototype

```
TArray<int32> Chaos::TSpatialHash::GetClosestPoints(const TVec3<T> & Particle,const T MaxRadius)
```

Комментарий исходника

```
Returns all the points in MaxRadius, result not sorted
```

<a id="sym-1412468"></a>

## Chaos::TSpatialHash::GetClosestPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 34 · prototype

```
TArray<int32> Chaos::TSpatialHash::GetClosestPoints(const TVec3<T> & Particle,const T MaxRadius,const int32 MaxPoints)
```

Комментарий исходника

```
Returns all the points in MaxRadius, no more than MaxCount, result always sorted
```

<a id="sym-1412469"></a>

## Chaos::TSpatialHash::GetClosestPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 35 · prototype

```
int32 Chaos::TSpatialHash::GetClosestPoint(const TVec3<T> & Particle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1412470"></a>

## Chaos::TSpatialHash::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 38 · prototype

```
void Chaos::TSpatialHash::Init(const T Radius)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398537)

<a id="sym-1412471"></a>

## Chaos::TSpatialHash::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 39 · prototype

```
void Chaos::TSpatialHash::Init()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398538)

<a id="sym-1412472"></a>

## Chaos::TSpatialHash::SmallestAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 41 · function

```
int32 Chaos::TSpatialHash::SmallestAxis() const
```

AST · строки 41–57

```
43 Объявляет — TVec3<T> Extents = MBoundingBox.Extents();
45 Если (Extents[0] < Extents[1] && Extents[0] < Extents[2])
47   Возвращает 0
49 Иначе
49   Если (Extents[1] < Extents[2])
51     Возвращает 1
53   Иначе
55     Возвращает 2
```

<a id="sym-1412473"></a>

## Chaos::TSpatialHash::ComputeMaxN

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 59 · prototype

```
int32 Chaos::TSpatialHash::ComputeMaxN(const TVec3<T> & Particle,const T Radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1412474"></a>

## Chaos::TSpatialHash::GetNRing

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 60 · prototype

```
TSet<int32> Chaos::TSpatialHash::GetNRing(const TVec3<T> & Particle,const int32 N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1412475"></a>

## Chaos::TSpatialHash::ComputeGridXYZ

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 61 · prototype

```
void Chaos::TSpatialHash::ComputeGridXYZ(const TVec3<T> & Particle,int32 & XIndex,int32 & YIndex,int32 & ZIndex)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 296](symbols-1399.md#sym-1398546) · [строка 332](symbols-1399.md#sym-1398547) · [строка 384](symbols-1399.md#sym-1398549)

<a id="sym-1412476"></a>

## Chaos::TSpatialHash::HashFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 63 · prototype

```
int32 Chaos::TSpatialHash::HashFunction(const TVec3<T> & Particle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1412477"></a>

## Chaos::TSpatialHash::HashFunction

Source/Runtime/Experimental/Chaos/Public/Chaos/SpatialHash.h, строка 64 · prototype

```
int32 Chaos::TSpatialHash::HashFunction(const int32 XIndex,const int32 YIndex,const int32 ZIndex)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398550)

<a id="sym-1412478"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 20 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeSamplePoints(TArray<TVec3<T>> & Points,const class TSphere<T,3> & Sphere,const int32 NumPoints)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает check(false)
```

<a id="sym-1412479"></a>

## Chaos::TSphere::TSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 33 · function

```
Chaos::TSphere::TSphere(const TVector<T,d> & InCenter,const T InRadius)
```

AST · строки 33–38

```
34 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Sphere) , Center(InCenter)
37 Вызывает SetRadius(FRealSingle(InRadius))
```

<a id="sym-1412480"></a>

## Chaos::TSphere::TSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 40 · function

```
Chaos::TSphere::TSphere(const TSphere<T,d> & Other)
```

AST · строки 40–45

```
41 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Sphere) , Center(Other.Center)
44 Вызывает SetRadius(Other.GetRadiusf())
```

<a id="sym-1412481"></a>

## Chaos::TSphere::TSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 47 · function

```
Chaos::TSphere::TSphere(TSphere<T,d> && Other)
```

AST · строки 47–52

```
48 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Sphere) , Center(MoveTemp(Other.Center))
51 Вызывает SetRadius(Other.GetRadiusf())
```

<a id="sym-1412482"></a>

## Chaos::TSphere::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 54 · function

```
TSphere & Chaos::TSphere::operator =(TSphere<T,d> && InSteal)
```

Границы Ctags · строки 54–64

```
56 Записывает в this->Type значение InSteal.Type
57 Записывает в this->bIsConvex значение InSteal.bIsConvex
58 Записывает в this->bDoCollide значение InSteal.bDoCollide
59 Записывает в this->bHasBoundingBox значение InSteal.bHasBoundingBox
60 Записывает в Center значение MoveTemp(InSteal.Center)
61 Вызывает SetRadius(InSteal.GetRadiusf())
63 Возвращает *this
```

<a id="sym-1412483"></a>

## Chaos::TSphere::~TSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 66 · prototype

```
Chaos::TSphere::~TSphere()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412484"></a>

## Chaos::TSphere::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 68 · function

```
EImplicitObjectType Chaos::TSphere::StaticType()
```

AST · строки 68–71

```
70 Возвращает ImplicitObjectType::Sphere
```

<a id="sym-1412485"></a>

## Chaos::TSphere::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 74 · function

```
FReal Chaos::TSphere::GetRadius() const
```

AST · строки 74–77

```
76 Возвращает Margin
```

<a id="sym-1412486"></a>

## Chaos::TSphere::GetRadiusf

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 79 · function

```
FRealSingle Chaos::TSphere::GetRadiusf() const
```

AST · строки 79–82

```
81 Возвращает Margin
```

<a id="sym-1412487"></a>

## Chaos::TSphere::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 84 · function

```
T Chaos::TSphere::PhiWithNormal(const TVector<T,d> & InSamplePoint,TVector<T,d> & OutNormal) const
```

AST · строки 84–88

```
86 Записывает в OutNormal значение InSamplePoint - Center
87 Возвращает OutNormal.SafeNormalize() - GetRadiusf()
```

<a id="sym-1412488"></a>

## Chaos::TSphere::Intersects

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 90 · function

```
bool Chaos::TSphere::Intersects(const TSphere<T,d> & Other) const
```

AST · строки 90–95

```
92 Объявляет — FRealSingle CenterDistanceSquared = FVec3f::DistSquared(Other.GetCenterf(), GetCenterf());
93 Объявляет — FRealSingle RadialSum = Other.GetRadiusf() + GetRadiusf();
94 Возвращает RadialSum * RadialSum >= CenterDistanceSquared
```

<a id="sym-1412489"></a>

## Chaos::TSphere::FindClosestPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 97 · function

```
TVector<T,d> Chaos::TSphere::FindClosestPoint(const TVector<T,d> & StartPoint,const T Thickness=(T)0) const
```

AST · строки 97–101

```
99 Объявляет — TVector<T, d> Result = Center + (StartPoint - Center).GetSafeNormal() * (GetRadiusf() + Thickness);
100 Возвращает Result
```

<a id="sym-1412490"></a>

## Chaos::TSphere::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 103 · function

```
bool Chaos::TSphere::Raycast(const TVector<T,d> & StartPoint,const TVector<T,d> & Dir,const T Length,const T Thickness,T & OutTime,TVector<T,d> & OutPosition,TVector<T,d> & OutNormal,int32 & OutFaceIndex) const
```

AST · строки 103–107

```
105 Записывает в OutFaceIndex значение INDEX_NONE
106 Возвращает Raycasts::RaySphere(StartPoint, Dir, Length, Thickness, Center, GetRadiusf(), OutTime, OutPosition, OutNormal)
```

<a id="sym-1412491"></a>

## Chaos::TSphere::FindClosestIntersectionImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 109 · function

```
Pair<TVector<T,d>,bool> Chaos::TSphere::FindClosestIntersectionImp(const TVector<T,d> & StartPoint,const TVector<T,d> & EndPoint,const T Thickness) const
```

AST · строки 109–149

```
111 Объявляет — TVector<T, d> Direction = EndPoint - StartPoint;
112 Объявляет — T Length = Direction.Size();
113 Записывает в Direction значение Direction.GetSafeNormal()
114 Объявляет — TVector<T, d> SphereToStart = StartPoint - Center;
115 Объявляет — T DistanceProjected = TVector<T, d>::DotProduct(Direction, SphereToStart);
116 Объявляет — T EffectiveRadius = GetRadiusf() + Thickness;
117 Объявляет — T UnderRoot = DistanceProjected * DistanceProjected - SphereToStart.SizeSquared() + EffectiveRadius * EffectiveRadius;
118 Если (UnderRoot < 0)
120   Возвращает MakePair(TVector<T, d>(0), false)
122 Если (UnderRoot == 0)
124   Если (-DistanceProjected < 0 || -DistanceProjected > Length)
126     Возвращает MakePair(TVector<T, d>(0), false)
128   Возвращает MakePair(TVector<T, d>(-DistanceProjected * Direction + StartPoint), true)
130 Объявляет — T Root1 = -DistanceProjected + sqrt(UnderRoot);
131 Объявляет — T Root2 = -DistanceProjected - sqrt(UnderRoot);
132 Если (Root1 < 0 || Root1 > Length)
134   Если (Root2 < 0 || Root2 > Length)
136     Возвращает MakePair(TVector<T, d>(0), false)
138   Возвращает MakePair(TVector<T, d>(Root2 * Direction + StartPoint), true)
140 Если (Root2 < 0 || Root2 > Length)
142   Возвращает MakePair(TVector<T, d>(Root1 * Direction + StartPoint), true)
144 Если (Root1 < Root2)
146   Возвращает MakePair(TVector<T, d>(Root1 * Direction + StartPoint), true)
148 Возвращает MakePair(TVector<T, d>(Root2 * Direction + StartPoint), true)
```

<a id="sym-1412492"></a>

## Chaos::TSphere::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 151 · function

```
TVector<T,d> Chaos::TSphere::Support(const TVector<T,d> & Direction,const T Thickness,int32 & VertexIndex) const
```

AST · строки 151–164

```
155 Объявляет — T SizeSqr = Direction.SizeSquared();
156 Записывает в VertexIndex значение 0
157 Если (SizeSqr <= TNumericLimits<T>::Min())
159   Возвращает Center
161 Объявляет — const TVector<T,d> Normalized = Direction / sqrt(SizeSqr);
163 Возвращает Center + Normalized * (GetRadiusf() + Thickness)
```

<a id="sym-1412493"></a>

## Chaos::TSphere::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 166 · function

```
const TVector<T,d> Chaos::TSphere::SupportCore(const TVector<T,d> & Direction,const FReal InMargin,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 166–171

```
168 Записывает в VertexIndex значение 0
170 Возвращает Center
```

<a id="sym-1412494"></a>

## Chaos::TSphere::SupportCoreSimd

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 173 · function

```
VectorRegister4Float Chaos::TSphere::SupportCoreSimd(const VectorRegister4Float & Direction,const FReal InMargin) const
```

Возвращает результат MakeVectorRegisterFloat с аргументами Center[0], Center[1], Center[2], 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает MakeVectorRegisterFloat(Center[0], Center[1], Center[2], 0.0f)
```

<a id="sym-1412495"></a>

## Chaos::TSphere::SupportCoreScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 177 · function

```
TVector<T,d> Chaos::TSphere::SupportCoreScaled(const TVector<T,d> & Direction,const FReal InMargin,const TVector<T,d> & Scale,FReal * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 177–182

```
179 Записывает в VertexIndex значение 0
181 Возвращает Center * Scale
```

<a id="sym-1412496"></a>

## Chaos::TSphere::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 184 · function

```
const TAABB<T,d> Chaos::TSphere::BoundingBox() const
```

AST · строки 184–187

```
186 Возвращает TAABB<T,d>(Center - FVec3f(GetRadiusf()),Center + FVec3f(GetRadiusf()))
```

<a id="sym-1412497"></a>

## Chaos::TSphere::CalculateTransformedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 189 · function

```
FAABB3 Chaos::TSphere::CalculateTransformedBounds(const FRigidTransform3 & Transform) const
```

AST · строки 189–194

```
191 Объявляет — const FVec3 TransformedCenter = Transform.TransformPosition(FVec3(Center));
192 Объявляет — const FVec3 Extents = FVec3(GetRadiusf());
193 Возвращает FAABB3(TransformedCenter - Extents, TransformedCenter + Extents)
```

<a id="sym-1412498"></a>

## Chaos::TSphere::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 196 · function

```
T Chaos::TSphere::GetArea() const
```

AST · строки 196–199

```
198 Возвращает GetArea(GetRadiusf())
```

<a id="sym-1412499"></a>

## Chaos::TSphere::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 201 · function

```
T Chaos::TSphere::GetArea(const T InRadius)
```

AST · строки 201–206

```
203 Объявляет — static const T FourPI = UE_PI * 4;
204 Объявляет — static const T TwoPI = UE_PI * 2;
205 Возвращает d == 3 ? FourPI * InRadius * InRadius : TwoPI * InRadius
```

<a id="sym-1412500"></a>

## Chaos::TSphere::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 208 · function

```
T Chaos::TSphere::GetVolume() const
```

AST · строки 208–211

```
210 Возвращает GetVolume(GetRadiusf())
```

<a id="sym-1412501"></a>

## Chaos::TSphere::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 213 · function

```
T Chaos::TSphere::GetVolume(const T InRadius)
```

AST · строки 213–218

```
215 Вызывает check(d == 3)
216 Объявляет — static const T FourThirdsPI = 4. / 3 * UE_PI;
217 Возвращает FourThirdsPI * InRadius * InRadius * InRadius
```

<a id="sym-1412502"></a>

## Chaos::TSphere::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 221 · function

```
const TVector<T,d> Chaos::TSphere::GetCenter() const
```

AST · строки 221–224

```
223 Возвращает Center
```

<a id="sym-1412503"></a>

## Chaos::TSphere::GetCenterf

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 226 · function

```
const FVec3f & Chaos::TSphere::GetCenterf() const
```

Границы Ctags · строки 226–229

```
228 Возвращает Center
```

<a id="sym-1412504"></a>

## Chaos::TSphere::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 231 · function

```
const TVector<T,d> Chaos::TSphere::GetCenterOfMass() const
```

AST · строки 231–234

```
233 Возвращает Center
```

<a id="sym-1412505"></a>

## Chaos::TSphere::GetCenterOfMassf

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 236 · function

```
const FVec3f & Chaos::TSphere::GetCenterOfMassf() const
```

Границы Ctags · строки 236–239

```
238 Возвращает Center
```

<a id="sym-1412506"></a>

## Chaos::TSphere::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 241 · function

```
FString Chaos::TSphere::ToString() const
```

AST · строки 241–244

```
243 Возвращает FString::Printf(TEXT("Sphere: Center:%s, Radius:%f"), *Center.ToString(), GetRadiusf())
```

<a id="sym-1412507"></a>

## Chaos::TSphere::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 246 · function

```
void Chaos::TSphere::SerializeImp(FArchive & Ar)
```

AST · строки 246–255

```
248 Вызывает FImplicitObject::SerializeImp(Ar)
249 Операция — Ar << Center
252 Объявляет — FRealSingle ArRadius = GetRadiusf();
253 Операция — Ar << ArRadius
254 Вызывает SetRadius(ArRadius)
```

<a id="sym-1412508"></a>

## Chaos::TSphere::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 257 · function

```
void Chaos::TSphere::Serialize(FChaosArchive & Ar)
```

AST · строки 257–261

```
259 Объявляет — FChaosArchiveScopedMemory ScopedMemory(Ar, GetTypeName());
260 Вызывает SerializeImp(Ar)
```

<a id="sym-1412509"></a>

## Chaos::TSphere::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 263 · function

```
void Chaos::TSphere::Serialize(FArchive & Ar)
```

Передаёт управление SerializeImp с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает SerializeImp(Ar)
```

<a id="sym-1412510"></a>

## Chaos::TSphere::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 271 · function

```
TArray<TVector<T,d>> Chaos::TSphere::ComputeLocalSamplePoints(const int NumPoints) const
```

AST · строки 271–288

```
273 Объявляет — TArray<TVector<T, d>> Points;
275 Если (GetRadiusf() <= UE_KINDA_SMALL_NUMBER)
278   Вызывает Points.Add(TVector<T, d>(0.0))
280 Иначе
282   Вызывает Points.Reserve(NumPoints)
283   Объявляет — TSphere<T, d> LocalSphere(TVector<T, d>(0.0), GetRadiusf());
284   Вызывает TSphereSpecializeSamplingHelper<T, d>::ComputeSamplePoints(Points, LocalSphere, NumPoints)
287 Возвращает Points
```

<a id="sym-1412511"></a>

## Chaos::TSphere::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 290 · function

```
TArray<TVector<T,d>> Chaos::TSphere::ComputeLocalSamplePoints(const T PointsPerUnitArea,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 290–293

```
292 Возвращает ComputeLocalSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea())), MinPoints, MaxPoints))
```

<a id="sym-1412512"></a>

## Chaos::TSphere::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 298 · function

```
TArray<TVector<T,d>> Chaos::TSphere::ComputeSamplePoints(const int NumPoints) const
```

AST · строки 298–303

```
300 Объявляет — TArray<TVector<T, d>> Points;
301 Вызывает TSphereSpecializeSamplingHelper<T, d>::ComputeSamplePoints(Points, *this, NumPoints)
302 Возвращает Points
```

<a id="sym-1412513"></a>

## Chaos::TSphere::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 305 · function

```
TArray<TVector<T,d>> Chaos::TSphere::ComputeSamplePoints(const T PointsPerUnitArea,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 305–308

```
307 Возвращает ComputeSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea())), MinPoints, MaxPoints))
```

<a id="sym-1412514"></a>

## Chaos::TSphere::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 310 · function

```
PMatrix<T,d,d> Chaos::TSphere::GetInertiaTensor(const T InMass,const bool bInThinShell=false) const
```

AST · строки 310–313

```
312 Возвращает GetInertiaTensor(InMass, GetRadiusf(), bInThinShell)
```

<a id="sym-1412515"></a>

## Chaos::TSphere::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 315 · function

```
PMatrix<T,d,d> Chaos::TSphere::GetInertiaTensor(const T InMass,const T InRadius,const bool bInThinShell=false)
```

AST · строки 315–321

```
317 Объявляет — static const T TwoThirds = static_cast<T>(2.0 / 3.0);
318 Объявляет — static const T TwoFifths = static_cast<T>(2.0 / 5.0);
319 Объявляет — const T Diagonal = bInThinShell ? TwoThirds * InMass * InRadius * InRadius : TwoFifths * InMass * InRadius * InRadius;
320 Возвращает PMatrix<T, d, d>(Diagonal, Diagonal, Diagonal)
```

<a id="sym-1412516"></a>

## Chaos::TSphere::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 323 · function

```
TRotation<T,d> Chaos::TSphere::GetRotationOfMass() const
```

AST · строки 323–326

```
325 Возвращает TRotation<T, d>::FromIdentity()
```

<a id="sym-1412517"></a>

## Chaos::TSphere::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 328 · function

```
uint32 Chaos::TSphere::GetTypeHash() const
```

AST · строки 328–333

```
330 Объявляет — const uint32 CenterHash = UE::Math::GetTypeHash(Center);
331 Объявляет — const uint32 RadiusHash = ::GetTypeHash(GetRadiusf());
332 Возвращает HashCombine(CenterHash, RadiusHash)
```

<a id="sym-1412518"></a>

## Chaos::TSphere::CopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 335 · function

```
Chaos::FImplicitObjectPtr Chaos::TSphere::CopyGeometry() const
```

AST · строки 335–338

```
337 Возвращает Chaos::FImplicitObjectPtr(new FSphere(Center, GetRadiusf()))
```

<a id="sym-1412519"></a>

## Chaos::TSphere::CopyGeometryWithScale

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 340 · function

```
Chaos::FImplicitObjectPtr Chaos::TSphere::CopyGeometryWithScale(const FVec3 & Scale) const
```

AST · строки 340–343

```
342 Возвращает Chaos::FImplicitObjectPtr(new FSphere(Center * Scale, GetRadiusf() * Scale.Min()))
```

<a id="sym-1412520"></a>

## Chaos::TSphere::FISPCDataVerifier::OffsetOfCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 351 · function

```
int32 Chaos::TSphere::FISPCDataVerifier::OffsetOfCenter()
```

Возвращает результат offsetof с аргументами TSphere, Center. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает offsetof(TSphere, Center)
```

<a id="sym-1412521"></a>

## Chaos::TSphere::FISPCDataVerifier::SizeOfCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 352 · function

```
int32 Chaos::TSphere::FISPCDataVerifier::SizeOfCenter()
```

Возвращает результат sizeof с аргументами TSphere::Center. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает sizeof(TSphere::Center)
```

<a id="sym-1412522"></a>

## Chaos::TSphere::SetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 358 · function

```
void Chaos::TSphere::SetRadius(FRealSingle InRadius)
```

Передаёт управление SetMargin с аргументами InRadius. Сам вызов записан как отдельная инструкция.

AST · строки 358–358

```
358 Вызывает SetMargin(InRadius)
```

<a id="sym-1412523"></a>

## Chaos::TSphere::TSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 366 · function

```
Chaos::TSphere::TSphere()
```

AST · строки 366–368

```
367 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Sphere)
368 Пустое тело функции.
```

<a id="sym-1412524"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 375 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeSamplePoints(TArray<TVec2<T>> & Points,const TSphere<T,2> & Sphere,const int32 NumPoints)
```

AST · строки 375–384

```
377 Если (NumPoints <= 1 || Sphere.GetRadiusf() < UE_KINDA_SMALL_NUMBER)
379   Объявляет — const int32 Offset = Points.AddUninitialized(1);
380   Записывает в Points[Offset] значение Sphere.Center()
381   Завершает вызов без значения
383 Вызывает ComputeGoldenSpiralPoints(Points, Sphere, NumPoints)
```

<a id="sym-1412525"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 389 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<TVec2<T>> & Points,const TSphere<T,2> & Sphere,const int32 NumPoints)
```

AST · строки 389–392

```
391 Вызывает ComputeGoldenSpiralPoints(Points, Sphere.Center(), Sphere.GetRadius(), NumPoints)
```

<a id="sym-1412526"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 394 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<TVec2<T>> & Points,const TVec2<T> & Center,const T Radius,const int32 NumPoints,const int32 SpiralSeed=0)
```

AST · строки 394–427

```
401 Объявляет — const int32 Offset = Points.AddUninitialized(NumPoints);
410 Объявляет — static const T Increment = static_cast<T>(UE_PI * (1.0 + sqrt(5)));
411 Цикл — for (int32 i = 0; i < NumPoints; i++)
413   Объявляет — const T Z = static_cast<T>(0.5 + i);
416   Объявляет — const T R = FMath::Sqrt(Z / static_cast<T>(NumPoints)) * Radius;
418   Объявляет — const T Theta = Increment * (Z + static_cast<T>(SpiralSeed));
421   Объявляет — const int32 Index = i + Offset;
422   Записывает в Points[Index] значение Center +TVec2<T>(R * FMath::Cos(Theta), R * FMath::Sin(Theta))
425   Вызывает checkSlow((Points[Index] - Center).Size() - Radius < UE_KINDA_SMALL_NUMBER)
```

<a id="sym-1412527"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 433 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeSamplePoints(TArray<TVec3<T>> & Points,const TSphere<T,3> & Sphere,const int32 NumPoints)
```

AST · строки 433–442

```
435 Если (NumPoints <= 1 || Sphere.GetRadiusf() < UE_KINDA_SMALL_NUMBER)
437   Объявляет — const int32 Offset = Points.AddUninitialized(1);
438   Записывает в Points[Offset] значение Sphere.GetCenterf()
439   Завершает вызов без значения
441 Вызывает ComputeGoldenSpiralPoints(Points, Sphere, NumPoints)
```

<a id="sym-1412528"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 447 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<TVec3<T>> & Points,const TSphere<T,3> & Sphere,const int32 NumPoints,const bool FirstHalf=true,const bool SecondHalf=true,const int32 SpiralSeed=0)
```

AST · строки 447–452

```
451 Вызывает ComputeGoldenSpiralPoints(Points, Sphere.GetCenterf(), Sphere.GetRadiusf(), NumPoints, FirstHalf, SecondHalf, SpiralSeed)
```

<a id="sym-1412529"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 476 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<TVec3<T>> & Points,const TVec3<T> & Center,const T Radius,const int32 NumPoints,const bool BottomHalf=true,const bool TopHalf=true,const int32 SpiralSeed=0)
```

AST · строки 476–582

```
485 Если (!TopHalf && !BottomHalf)
487   Завершает вызов без значения
490 Объявляет — const int32 Offset = Points.AddUninitialized(NumPoints);
498 Объявляет — static const T GRIncrement = static_cast<FReal>(UE_PI * (1.0 + sqrt(5)));
506 Объявляет — int32 Index = Offset;
507 Если (BottomHalf && !TopHalf)
509   Цикл — for (int32 i = 0; i < NumPoints; i++)
511     Объявляет — const T Sample = static_cast<T>(0.5 + i);
515     Объявляет — const T V = static_cast<T>((2.0 * (0.5 + i) / (2.0 * NumPoints)) - 1.0);
516     Объявляет — const T Phi = FMath::Acos(V);
517     Вызывает checkSlow(Phi > UE_PI / 2 - UE_KINDA_SMALL_NUMBER)
518     Объявляет — const T Theta = GRIncrement * (Sample + static_cast<T>(SpiralSeed));
521     Объявляет — const T SinPhi = FMath::Sin(Phi);
522     Объявляет — TVec3<T>& Pt = Points[Index++];
523     Записывает в Pt значение Center + TVec3<T>( Radius * FMath::Cos(Theta) * SinPhi, Radius * FMath::Sin(Theta) * SinPhi, Radius * FMath::Cos(Phi))
529     Вызывает checkSlow(FMath::Abs(TSphere<T, 3>(Center, Radius).SignedDistance(Pt)) < UE_KINDA_SMALL_NUMBER)
530     Вызывает checkSlow(Pt[2] < Center[2] + UE_KINDA_SMALL_NUMBER)
533 Иначе
533   Если (!BottomHalf && TopHalf)
535     Цикл — for (int32 i = 0; i < NumPoints; i++)
537       Объявляет — const T Sample = static_cast<T>(0.5 + i);
538       Объявляет — const T V = static_cast<T>((2.0 * (0.5 + i) / (2.0 * NumPoints)));
539       Объявляет — const T Phi = FMath::Acos(V);
540       Вызывает checkSlow(Phi < UE_PI / 2 + UE_KINDA_SMALL_NUMBER)
541       Объявляет — const T Theta = GRIncrement * (Sample + static_cast<T>(SpiralSeed));
544       Объявляет — const T SinPhi = FMath::Sin(Phi);
545       Объявляет — TVec3<T>& Pt = Points[Index++];
546       Записывает в Pt значение Center + TVec3<T>( Radius * FMath::Cos(Theta) * SinPhi, Radius * FMath::Sin(Theta) * SinPhi, Radius * FMath::Cos(Phi))
552       Вызывает checkSlow(FMath::Abs(TSphere<T, 3>(Center, Radius).SignedDistance(Pt)) < UE_KINDA_SMALL_NUMBER)
553       Вызывает checkSlow(Pt[2] > Center[2] - UE_KINDA_SMALL_NUMBER)
556   Иначе
558     Цикл — for (int32 i = 0; i < NumPoints; i++)
560       Объявляет — const T Sample = static_cast<T>(0.5 + i);
566       Объявляет — const T Phi = static_cast<T>(FMath::Acos(1.0 - 2.0 * Sample / NumPoints));
568       Объявляет — const T Theta = GRIncrement * (Sample + static_cast<T>(SpiralSeed));
571       Объявляет — const T SinPhi = FMath::Sin(Phi);
572       Объявляет — TVec3<T>& Pt = Points[Index++];
573       Записывает в Pt значение Center + TVec3<T>( Radius * FMath::Cos(Theta) * SinPhi, Radius * FMath::Sin(Theta) * SinPhi, Radius * FMath::Cos(Phi))
579       Вызывает checkSlow(FMath::Abs(TSphere<T, 3>(Center, Radius).SignedDistance(Pt)) < UE_KINDA_SMALL_NUMBER)
```

<a id="sym-1412530"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeBottomHalfSemiSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 584 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeBottomHalfSemiSphere(TArray<TVec3<T>> & Points,const TSphere<T,3> & Sphere,const int32 NumPoints,const int32 SpiralSeed=0)
```

Передаёт управление ComputeGoldenSpiralPoints с аргументами Points, Sphere, NumPoints, true, false, SpiralSeed. Сам вызов записан как отдельная инструкция.

AST · строки 584–588

```
587 Вызывает ComputeGoldenSpiralPoints(Points, Sphere, NumPoints, true, false, SpiralSeed)
```

<a id="sym-1412531"></a>

## Chaos::TSphereSpecializeSamplingHelper::ComputeTopHalfSemiSphere

Source/Runtime/Experimental/Chaos/Public/Chaos/Sphere.h, строка 590 · function

```
void Chaos::TSphereSpecializeSamplingHelper::ComputeTopHalfSemiSphere(TArray<TVec3<T>> & Points,const TSphere<T,3> & Sphere,const int32 NumPoints,const int32 SpiralSeed=0)
```

Передаёт управление ComputeGoldenSpiralPoints с аргументами Points, Sphere, NumPoints, false, true, SpiralSeed. Сам вызов записан как отдельная инструкция.

AST · строки 590–594

```
593 Вызывает ComputeGoldenSpiralPoints(Points, Sphere, NumPoints, false, true, SpiralSeed)
```

<a id="sym-1412532"></a>

## Chaos::FStrainedProxyAndRoot::CastToGeometryCollectionProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 38 · prototype

```
FGeometryCollectionPhysicsProxy * Chaos::FStrainedProxyAndRoot::CastToGeometryCollectionProxy() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398552)

<a id="sym-1412533"></a>

## Chaos::FStrainedProxyAndRoot::IsPartialDestruction

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 40 · prototype

```
bool Chaos::FStrainedProxyAndRoot::IsPartialDestruction() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398553)

<a id="sym-1412534"></a>

## Chaos::FStrainedProxyAndRoot::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 42 · prototype

```
bool Chaos::FStrainedProxyAndRoot::operator ==(const Chaos::FStrainedProxyAndRoot & Other) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398554)

<a id="sym-1412535"></a>

## Chaos::FStrainedProxyModifier::FStrainedProxyModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 52 · function

```
Chaos::FStrainedProxyModifier::FStrainedProxyModifier(FRigidClustering & InRigidClustering,FStrainedProxyAndRoot InProxyAndRoot)
```

AST · строки 52–56

```
53 Инициализирует — : RigidClustering(InRigidClustering) , ProxyAndRoot(InProxyAndRoot) , RestChildren(InitRestChildren(InProxyAndRoot.CastToGeometryCollectionProxy()))
56 Пустое тело функции.
```

<a id="sym-1412536"></a>

## Chaos::FStrainedProxyModifier::FStrainedProxyModifier

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 58 · function

```
Chaos::FStrainedProxyModifier::FStrainedProxyModifier(const FStrainedProxyModifier & Other)
```

AST · строки 58–62

```
59 Инициализирует — : RigidClustering(Other.RigidClustering) , ProxyAndRoot(Other.ProxyAndRoot) , RestChildren(Other.RestChildren)
62 Пустое тело функции.
```

<a id="sym-1412537"></a>

## Chaos::FStrainedProxyModifier::GetProxy

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 65 · prototype

```
const IPhysicsProxyBase * Chaos::FStrainedProxyModifier::GetProxy() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398555)

Комментарий исходника

```
Get the proxy that owns the strained cluster or clusters
```

<a id="sym-1412538"></a>

## Chaos::FStrainedProxyModifier::GetOriginalRootHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 68 · prototype

```
const Chaos::FPBDRigidParticleHandle * Chaos::FStrainedProxyModifier::GetOriginalRootHandle() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398556)

Комментарий исходника

```
Get the original root handle from the geometry collection proxy
```

<a id="sym-1412539"></a>

## Chaos::FStrainedProxyModifier::GetParticleHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 71 · prototype

```
const Chaos::FPBDRigidParticleHandle * Chaos::FStrainedProxyModifier::GetParticleHandle() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398557)

Комментарий исходника

```
Get the physics handle for the strained parent cluster or the strained particle directly if it's part of partial destruction
```

<a id="sym-1412540"></a>

## Chaos::FStrainedProxyModifier::GetRootHandle

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 75 · function

```
const Chaos::FPBDRigidParticleHandle * Chaos::FStrainedProxyModifier::GetRootHandle() const
```

Возвращает результат GetParticleHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–75

```
75 Возвращает GetParticleHandle()
```

<a id="sym-1412541"></a>

## Chaos::FStrainedProxyModifier::GetNumRestBreakables

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 79 · prototype

```
int32 Chaos::FStrainedProxyModifier::GetNumRestBreakables() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398559)

Комментарий исходника

```
Get the number of level-1 strainable entities (number of rest-children in the per-particle
strain model, or number of rest-connections in the edge/area model).
```

<a id="sym-1412542"></a>

## Chaos::FStrainedProxyModifier::GetNumBreakingStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 84 · prototype

```
int32 Chaos::FStrainedProxyModifier::GetNumBreakingStrains(bool bDoubleCount=true,const uint8 StrainTypes=EStrainTypes::ExternalStrain|EStrainTypes::CollisionStrain) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398560)

Комментарий исходника

```
Get the number of breaking strains amongst the level-1 strainables
If DoubleCount is true, then add N for each strain which is strong enough to
break a connection N times.
```

<a id="sym-1412543"></a>

## Chaos::FStrainedProxyModifier::GetMaxBreakStrainRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 89 · prototype

```
float Chaos::FStrainedProxyModifier::GetMaxBreakStrainRatio(const float FatigueThresholdPercent,const float FatigueThresholdMinimum,bool bRelative,const uint8 StrainTypes) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398562)

Комментарий исходника

```
Go through the children and find the one with the largest ratio of applied strain vs internal strain and return this ratio
@param FatigueThreshold if the applied strains are below the fatgue threshold, they will be ignored and the returned ratio will be 0
@param StrainTypes type strain to account for ( collision and/or external )
```

<a id="sym-1412544"></a>

## Chaos::FStrainedProxyModifier::GetStrainUsedForBreakRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 92 · prototype

```
float Chaos::FStrainedProxyModifier::GetStrainUsedForBreakRatio(const float FatigueThresholdPercent,const float FatigueThresholdMinimum,bool bRelative,const uint8 StrainTypes)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398564)

Комментарий исходника

```
A helper debug method to pair w/ GetMaxBreakStrainRatio, where it will return the Max Applied Strain used for the Max Break Strain.
```

<a id="sym-1412545"></a>

## Chaos::FStrainedProxyModifier::ClearStrains

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 95 · prototype

```
void Chaos::FStrainedProxyModifier::ClearStrains()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398568)

Комментарий исходника

```
Clear strains for all strained cluster children
```

<a id="sym-1412546"></a>

## Chaos::FStrainedProxyModifier::AdjustStrainForBreak

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 100 · prototype

```
void Chaos::FStrainedProxyModifier::AdjustStrainForBreak(const float FatigueThresholdPercent,const float FatigueThresholdMinimum,const uint8 StrainTypes)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398566)

Комментарий исходника

```
Adjust strain for all the strained children above the fatigue threshold so that their strain is large enough to break
@param FatigueThreshold if the applied strains are below the fatgue threshold, they will be ignored
@param StrainTypes type strain to account for ( collision and/or external )
```

<a id="sym-1412547"></a>

## Chaos::FStrainedProxyModifier::InitRestChildren

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 104 · prototype

```
const TSet<int32> * Chaos::FStrainedProxyModifier::InitRestChildren(FGeometryCollectionPhysicsProxy * Proxy)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398570)

<a id="sym-1412548"></a>

## Chaos::FStrainedProxyIterator::FStrainedProxyIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 118 · function

```
Chaos::FStrainedProxyIterator::FStrainedProxyIterator(FRigidClustering & InRigidClustering,TArray<FStrainedProxyAndRoot> & InProxyAndRoots,int32 InIndex)
```

AST · строки 118–122

```
119 Инициализирует — : RigidClustering(InRigidClustering) , ProxyAndRoots(InProxyAndRoots) , Index(InIndex)
122 Пустое тело функции.
```

<a id="sym-1412549"></a>

## Chaos::FStrainedProxyIterator::FStrainedProxyIterator

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 124 · function

```
Chaos::FStrainedProxyIterator::FStrainedProxyIterator(const FStrainedProxyIterator & Other)
```

AST · строки 124–128

```
125 Инициализирует — : RigidClustering(Other.RigidClustering) , ProxyAndRoots(Other.ProxyAndRoots) , Index(Other.Index)
128 Пустое тело функции.
```

<a id="sym-1412550"></a>

## Chaos::FStrainedProxyIterator::operator *

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 130 · prototype

```
FStrainedProxyModifier Chaos::FStrainedProxyIterator::operator *()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398571)

<a id="sym-1412551"></a>

## Chaos::FStrainedProxyIterator::operator ++

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 131 · prototype

```
FStrainedProxyIterator & Chaos::FStrainedProxyIterator::operator ++()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398572)

<a id="sym-1412552"></a>

## Chaos::FStrainedProxyIterator::operator ==

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 132 · prototype

```
bool Chaos::FStrainedProxyIterator::operator ==(const FStrainedProxyIterator & Other) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398573)

<a id="sym-1412553"></a>

## Chaos::FStrainedProxyIterator::operator !=

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 133 · function

```
bool Chaos::FStrainedProxyIterator::operator !=(const FStrainedProxyIterator & Other) const
```

AST · строки 133–136

```
135 Возвращает !operator==(Other)
```

<a id="sym-1412554"></a>

## Chaos::FStrainedProxyRange::FStrainedProxyRange

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 153 · prototype

```
Chaos::FStrainedProxyRange::FStrainedProxyRange(Chaos::FRigidClustering & InRigidClustering,bool bRootLevelOnly,const TArray<FPBDRigidClusteredParticleHandle * > * InStrainedParticles)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398574)

<a id="sym-1412555"></a>

## Chaos::FStrainedProxyRange::FStrainedProxyRange

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 155 · function

```
Chaos::FStrainedProxyRange::FStrainedProxyRange(const FStrainedProxyRange & Other)
```

AST · строки 155–158

```
156 Инициализирует — : RigidClustering(Other.RigidClustering) , ProxyAndRoots(Other.ProxyAndRoots)
158 Пустое тело функции.
```

<a id="sym-1412556"></a>

## Chaos::FStrainedProxyRange::begin

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 160 · function

```
FStrainedProxyIterator Chaos::FStrainedProxyRange::begin()
```

Возвращает результат FStrainedProxyIterator с аргументами RigidClustering, ProxyAndRoots, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FStrainedProxyIterator(RigidClustering, ProxyAndRoots, 0)
```

<a id="sym-1412557"></a>

## Chaos::FStrainedProxyRange::end

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 165 · function

```
FStrainedProxyIterator Chaos::FStrainedProxyRange::end()
```

AST · строки 165–168

```
167 Возвращает FStrainedProxyIterator(RigidClustering, ProxyAndRoots, ProxyAndRoots.Num())
```

<a id="sym-1412558"></a>

## Chaos::FStrainModifierAccessor::FStrainModifierAccessor

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 183 · function

```
Chaos::FStrainModifierAccessor::FStrainModifierAccessor(FRigidClustering & InRigidClustering,const TArray<FPBDRigidClusteredParticleHandle * > * InStrainedParticles=nullptr)
```

AST · строки 183–186

```
184 Инициализирует — : RigidClustering(InRigidClustering) , StrainedParticles(InStrainedParticles)
186 Пустое тело функции.
```

<a id="sym-1412559"></a>

## Chaos::FStrainModifierAccessor::GetStrainedProxies

Source/Runtime/Experimental/Chaos/Public/Chaos/StrainModification.h, строка 191 · prototype

```
FStrainedProxyRange Chaos::FStrainModifierAccessor::GetStrainedProxies(bool bRootLevelOnly=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398575)

Комментарий исходника

```
Get an iterable range of unique geometry collection proxies which
correspond to all strained clusters. Optionally, only include proxies
for whom the strained parent is still the original root (ie, unbroken).
```

<a id="sym-1412560"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 5 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,Enabled,bool)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412561"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 6 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,Target,FVec3)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412562"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 7 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,HardstopStiffness,FReal)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412563"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 8 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,HardstopVelocityCompensation,FReal)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412564"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 9 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,SpringPreload,FReal)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412565"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 10 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,SpringStiffness,FReal)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412566"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 11 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,SpringDamping,FReal)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412567"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 12 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,MinLength,FReal)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412568"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 13 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,MaxLength,FReal)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412569"></a>

## CHAOS_INNER_SUSP_PROPERTY

Source/Runtime/Experimental/Chaos/Public/Chaos/SuspensionProperties.inl, строка 14 · prototype

```
CHAOS_INNER_SUSP_PROPERTY(SuspensionSettings,Axis,FVec3)
```

[Одноимённые определения макроса](macros.md#macro-173)

<a id="sym-1412570"></a>

## Chaos::FTaperedCapsule::FTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 15 · function

```
Chaos::FTaperedCapsule::FTaperedCapsule()
```

AST · строки 15–19

```
16 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCapsule)
18 Записывает в this->bIsConvex значение true
```

<a id="sym-1412571"></a>

## Chaos::FTaperedCapsule::FTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 20 · function

```
Chaos::FTaperedCapsule::FTaperedCapsule(const FVec3 & X1,const FVec3 & X2,const FReal InRadius1,const FReal InRadius2,const FVec3 & SplitXAxis=FVec3::ZeroVector)
```

AST · строки 20–35

```
21 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCapsule) , Origin(X1) , Axis((X2 - X1).GetSafeNormal()) , OneSidedPlaneNormal((FVec3f(SplitXAxis) - FVec3f(SplitXAxis).Dot(Axis)*Axis).GetSafeNormal()) , Height((FRealSingle)((X2 - X1).Size())) , Radius1((FRealSingle)InRadius1) , Radius2((FRealSingle)InRadius2) , bIsOneSided(!OneSidedPlaneNormal.IsNearlyZero()) , LocalBoundingBox(X1, X1)
31 Записывает в this->bIsConvex значение true
32 Вызывает LocalBoundingBox.GrowToInclude(X2)
33 Объявляет — const FRealSingle MaxRadius = FMath::Max(Radius1, Radius2);
34 Записывает в LocalBoundingBox значение FAABB3(LocalBoundingBox.Min() - FVec3(MaxRadius), LocalBoundingBox.Max() + FVec3(MaxRadius))
```

<a id="sym-1412572"></a>

## Chaos::FTaperedCapsule::FTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 36 · function

```
Chaos::FTaperedCapsule::FTaperedCapsule(const FTaperedCapsule & Other)
```

AST · строки 36–48

```
37 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCapsule) , Origin(Other.Origin) , Axis(Other.Axis) , OneSidedPlaneNormal(Other.OneSidedPlaneNormal) , Height(Other.Height) , Radius1(Other.Radius1) , Radius2(Other.Radius2) , bIsOneSided(Other.bIsOneSided) , LocalBoundingBox(Other.LocalBoundingBox)
47 Записывает в this->bIsConvex значение true
```

<a id="sym-1412573"></a>

## Chaos::FTaperedCapsule::FTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 49 · function

```
Chaos::FTaperedCapsule::FTaperedCapsule(FTaperedCapsule && Other)
```

AST · строки 49–61

```
50 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCapsule) , Origin(MoveTemp(Other.Origin)) , Axis(MoveTemp(Other.Axis)) , OneSidedPlaneNormal(MoveTemp(Other.OneSidedPlaneNormal)) , Height(Other.Height) , Radius1(Other.Radius1) , Radius2(Other.Radius2) , bIsOneSided(Other.bIsOneSided) , LocalBoundingBox(MoveTemp(Other.LocalBoundingBox))
60 Записывает в this->bIsConvex значение true
```

<a id="sym-1412574"></a>

## Chaos::FTaperedCapsule::~FTaperedCapsule

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 62 · prototype

```
Chaos::FTaperedCapsule::~FTaperedCapsule()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412575"></a>

## Chaos::FTaperedCapsule::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 64 · function

```
EImplicitObjectType Chaos::FTaperedCapsule::StaticType()
```

AST · строки 64–64

```
64 Возвращает ImplicitObjectType::TaperedCapsule
```

<a id="sym-1412576"></a>

## Chaos::FTaperedCapsule::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 73 · prototype

```
TArray<FVec3> Chaos::FTaperedCapsule::ComputeLocalSamplePoints(const int32 NumPoints) const
```

[Разбор связанной реализации](symbols-1413.md#sym-1412627)

Комментарий исходника

```
Returns sample points centered about the origin.

\p NumPoints specifies how many points to generate.
\p IncludeEndCaps determines whether or not points are generated on the 
   end caps of the capsule.
```

<a id="sym-1412577"></a>

## Chaos::FTaperedCapsule::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 83 · function

```
TArray<FVec3> Chaos::FTaperedCapsule::ComputeLocalSamplePoints(const FReal PointsPerUnitArea,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 83–86

```
85 Возвращает ComputeLocalSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea(true))), MinPoints, MaxPoints))
```

<a id="sym-1412578"></a>

## Chaos::FTaperedCapsule::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 95 · prototype

```
TArray<FVec3> Chaos::FTaperedCapsule::ComputeSamplePoints(const int32 NumPoints) const
```

[Разбор связанной реализации](symbols-1413.md#sym-1412628)

Комментарий исходника

```
Returns sample points at the current location of the capsule.

\p NumPoints specifies how many points to generate.
\p IncludeEndCaps determines whether or not points are generated on the 
   end caps of the capsule.
```

<a id="sym-1412579"></a>

## Chaos::FTaperedCapsule::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 105 · function

```
TArray<FVec3> Chaos::FTaperedCapsule::ComputeSamplePoints(const FReal PointsPerUnitArea,const int32 MinPoints,const int32 MaxPoints) const
```

AST · строки 105–109

```
107 Объявляет — const int32 NumPoints = FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea(true))), MinPoints, MaxPoints);
108 Возвращает ComputeSamplePoints(NumPoints)
```

<a id="sym-1412580"></a>

## Chaos::FTaperedCapsule::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 111 · function

```
const FAABB3 Chaos::FTaperedCapsule::BoundingBox() const
```

AST · строки 111–111

```
111 Возвращает LocalBoundingBox
```

<a id="sym-1412581"></a>

## Chaos::FTaperedCapsule::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 113 · function

```
FReal Chaos::FTaperedCapsule::PhiWithNormal(const FVec3 & x,FVec3 & OutNormal) const
```

AST · строки 113–121

```
115 Объявляет — const FVec3f OriginToX = x - Origin;
116 Объявляет — const FRealSingle DistanceAlongAxis = FMath::Clamp(FVec3f::DotProduct(OriginToX, Axis), (FRealSingle)0.0, Height);
117 Объявляет — const FVec3f ClosestPoint = Origin + Axis * DistanceAlongAxis;
118 Объявляет — const FRealSingle Radius = (Height > UE_SMALL_NUMBER) ? FMath::Lerp(Radius1, Radius2, DistanceAlongAxis / Height) : FMath::Max(Radius1, Radius2);
119 Записывает в OutNormal значение (x - ClosestPoint)
120 Возвращает OutNormal.SafeNormalize() - Radius
```

<a id="sym-1412582"></a>

## Chaos::FTaperedCapsule::GetRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 123 · function

```
FReal Chaos::FTaperedCapsule::GetRadius1() const
```

AST · строки 123–123

```
123 Возвращает Radius1
```

<a id="sym-1412583"></a>

## Chaos::FTaperedCapsule::GetRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 124 · function

```
FReal Chaos::FTaperedCapsule::GetRadius2() const
```

AST · строки 124–124

```
124 Возвращает Radius2
```

<a id="sym-1412584"></a>

## Chaos::FTaperedCapsule::GetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 125 · function

```
FReal Chaos::FTaperedCapsule::GetHeight() const
```

AST · строки 125–125

```
125 Возвращает Height
```

<a id="sym-1412585"></a>

## Chaos::FTaperedCapsule::GetSlantHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 126 · function

```
FReal Chaos::FTaperedCapsule::GetSlantHeight() const
```

AST · строки 126–126

```
126 Объявляет — const FReal R1mR2 = Radius1-Radius2;
126 Возвращает FMath::Sqrt(R1mR2*R1mR2 + Height*Height)
```

<a id="sym-1412586"></a>

## Chaos::FTaperedCapsule::GetX1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 127 · function

```
FVec3 Chaos::FTaperedCapsule::GetX1() const
```

AST · строки 127–127

```
127 Возвращает Origin
```

<a id="sym-1412587"></a>

## Chaos::FTaperedCapsule::GetX2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 128 · function

```
FVec3 Chaos::FTaperedCapsule::GetX2() const
```

AST · строки 128–128

```
128 Возвращает Origin + Axis * Height
```

<a id="sym-1412588"></a>

## Chaos::FTaperedCapsule::GetOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 130 · function

```
FVec3 Chaos::FTaperedCapsule::GetOrigin() const
```

Возвращает результат GetX1 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает GetX1()
```

<a id="sym-1412589"></a>

## Chaos::FTaperedCapsule::GetOriginf

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 131 · function

```
const FVec3f & Chaos::FTaperedCapsule::GetOriginf() const
```

Границы Ctags · строки 131–131

```
131 Возвращает Origin
```

<a id="sym-1412590"></a>

## Chaos::FTaperedCapsule::GetInsertion

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 133 · function

```
FVec3 Chaos::FTaperedCapsule::GetInsertion() const
```

Возвращает результат GetX2 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает GetX2()
```

<a id="sym-1412591"></a>

## Chaos::FTaperedCapsule::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 134 · function

```
FVec3 Chaos::FTaperedCapsule::GetCenter() const
```

AST · строки 134–134

```
134 Возвращает Origin + Axis * (Height * (FRealSingle)0.5)
```

<a id="sym-1412592"></a>

## Chaos::FTaperedCapsule::IsOneSided

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 135 · function

```
bool Chaos::FTaperedCapsule::IsOneSided() const
```

AST · строки 135–135

```
135 Возвращает bIsOneSided
```

<a id="sym-1412593"></a>

## Chaos::FTaperedCapsule::GetOneSidedPlaneNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 136 · function

```
FVec3 Chaos::FTaperedCapsule::GetOneSidedPlaneNormal() const
```

AST · строки 136–136

```
136 Возвращает OneSidedPlaneNormal
```

<a id="sym-1412594"></a>

## Chaos::FTaperedCapsule::GetOneSidedPlaneNormalf

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 137 · function

```
const FVec3f & Chaos::FTaperedCapsule::GetOneSidedPlaneNormalf() const
```

Границы Ctags · строки 137–137

```
137 Возвращает OneSidedPlaneNormal
```

<a id="sym-1412595"></a>

## Chaos::FTaperedCapsule::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 139 · function

```
FVec3 Chaos::FTaperedCapsule::GetCenterOfMass() const
```

AST · строки 139–157

```
141 Объявляет — const FReal R1R1 = Radius1 * Radius1;
142 Объявляет — const FReal R2R2 = Radius2 * Radius2;
143 Объявляет — const FReal R1R2 = Radius1 * Radius2;
145 Объявляет — FReal TaperedSectionCenterOfMass = (Height * (R1R1 + (FReal)2.0 * R1R2 + (FReal)3.0 * R2R2) / (FReal)4.0 * (R1R1 + R1R2 + R2R2));
146 Объявляет — FReal Hemisphere1CenterOfMass = -((FReal)3.0 * Radius1 / (FReal)8.0);
147 Объявляет — FReal Hemisphere2CenterOfMass = (Height + ((FReal)3.0 * Radius2 / (FReal)8.0));
150 Объявляет — const FReal TaperedSectionVolume = GetTaperedSectionVolume(Height, Radius1, Radius2);
151 Объявляет — const FReal Hemisphere1Volume = GetHemisphereVolume(Radius1);
152 Объявляет — const FReal Hemisphere2Volume = GetHemisphereVolume(Radius2);
153 Объявляет — const FReal TotalVolume = TaperedSectionVolume + Hemisphere1Volume + Hemisphere2Volume;
155 Объявляет — const FReal TotalCenterOfMassAlongAxis = ((TaperedSectionCenterOfMass * TaperedSectionVolume) + (Hemisphere1CenterOfMass * Hemisphere1Volume) + (Hemisphere2CenterOfMass * Hemisphere2Volume)) / TotalVolume;
156 Возвращает FVec3(0,0,1) * TotalCenterOfMassAlongAxis
```

<a id="sym-1412596"></a>

## Chaos::FTaperedCapsule::GetAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 158 · function

```
FVec3 Chaos::FTaperedCapsule::GetAxis() const
```

AST · строки 158–158

```
158 Возвращает Axis
```

<a id="sym-1412597"></a>

## Chaos::FTaperedCapsule::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 160 · function

```
FReal Chaos::FTaperedCapsule::GetArea(const bool IncludeEndCaps=true) const
```

Возвращает результат GetArea с аргументами Height, Radius1, Radius2, IncludeEndCaps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает GetArea(Height, Radius1, Radius2, IncludeEndCaps)
```

<a id="sym-1412598"></a>

## Chaos::FTaperedCapsule::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 161 · function

```
FReal Chaos::FTaperedCapsule::GetArea(const FReal Height,const FReal Radius1,const FReal Radius2,const bool IncludeEndCaps)
```

AST · строки 161–181

```
163 Объявляет — static const FReal TwoPI = UE_PI * 2;
164 Объявляет — FReal AreaNoCaps = (FReal)0.0;
165 Если (Radius1 == Radius2)
167   Записывает в AreaNoCaps значение TwoPI * Radius1 * Height
169 Иначе
171   Объявляет — const FReal R1_R2 = Radius1 - Radius2;
172   Записывает в AreaNoCaps значение UE_PI * (Radius1 + Radius2) * FMath::Sqrt((R1_R2 * R1_R2) + (Height * Height))
174 Если (IncludeEndCaps)
176   Объявляет — const FReal Hemisphere1Area = TSphere<FReal, 3>::GetArea(Radius1) / (FReal)2.;
177   Объявляет — const FReal Hemisphere2Area = TSphere<FReal, 3>::GetArea(Radius2) / (FReal)2.;
178   Возвращает AreaNoCaps + Hemisphere1Area + Hemisphere2Area
180 Возвращает AreaNoCaps
```

<a id="sym-1412599"></a>

## Chaos::FTaperedCapsule::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 183 · function

```
FReal Chaos::FTaperedCapsule::GetVolume() const
```

Возвращает результат GetVolume с аргументами Height, Radius1, Radius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает GetVolume(Height, Radius1, Radius2)
```

<a id="sym-1412600"></a>

## Chaos::FTaperedCapsule::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 184 · function

```
FReal Chaos::FTaperedCapsule::GetVolume(const FReal Height,const FReal Radius1,const FReal Radius2)
```

AST · строки 184–190

```
186 Объявляет — const FReal TaperedSectionVolume = GetTaperedSectionVolume(Height, Radius1, Radius2);
187 Объявляет — const FReal Hemisphere1Volume = GetHemisphereVolume(Radius1);
188 Объявляет — const FReal Hemisphere2Volume = GetHemisphereVolume(Radius2);
189 Возвращает TaperedSectionVolume + Hemisphere1Volume + Hemisphere2Volume
```

<a id="sym-1412601"></a>

## Chaos::FTaperedCapsule::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 192 · function

```
FMatrix33 Chaos::FTaperedCapsule::GetInertiaTensor(const FReal Mass) const
```

Возвращает результат GetInertiaTensor с аргументами Mass, Height, Radius1, Radius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает GetInertiaTensor(Mass, Height, Radius1, Radius2)
```

<a id="sym-1412602"></a>

## Chaos::FTaperedCapsule::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 193 · function

```
FMatrix33 Chaos::FTaperedCapsule::GetInertiaTensor(const FReal Mass,const FReal Height,const FReal Radius1,const FReal Radius2)
```

AST · строки 193–212

```
197 Объявляет — const FReal R1 = FMath::Min(Radius1, Radius2);
198 Объявляет — const FReal R2 = FMath::Max(Radius1, Radius2);
199 Объявляет — const FReal HH = Height * Height;
200 Объявляет — const FReal R1R1 = R1 * R1;
201 Объявляет — const FReal R1R2 = R1 * R2;
202 Объявляет — const FReal R2R2 = R2 * R2;
204 Объявляет — const FReal Num1 = (FReal)2.0 * HH * (R1R1 + (FReal)3.0 * R1R2 + (FReal)6.0 * R2R2);
205 Объявляет — const FReal Num2 = (FReal)3.0 * (R1R1 * R1R1 + R1R1 * R1R2 + R1R2 * R1R2 + R1R2 * R2R2 + R2R2 * R2R2);
206 Объявляет — const FReal Den1 = UE_PI * (R1R1 + R1R2 + R2R2);
208 Объявляет — const FReal Diag12 = Mass * (Num1 + Num2) / ((FReal)20.0 * Den1);
209 Объявляет — const FReal Diag3 = Mass * Num2 / ((FReal)10.0 * Den1);
211 Возвращает FMatrix33(Diag12, Diag12, Diag3)
```

<a id="sym-1412603"></a>

## Chaos::FTaperedCapsule::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 214 · function

```
FRotation3 Chaos::FTaperedCapsule::GetRotationOfMass() const
```

AST · строки 214–214

```
214 Возвращает GetRotationOfMass(GetAxis())
```

<a id="sym-1412604"></a>

## Chaos::FTaperedCapsule::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 215 · function

```
FRotation3 Chaos::FTaperedCapsule::GetRotationOfMass(const FVec3 & Axis)
```

AST · строки 215–220

```
219 Возвращает FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis)
```

<a id="sym-1412605"></a>

## Chaos::FTaperedCapsule::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 222 · function

```
uint32 Chaos::FTaperedCapsule::GetTypeHash() const
```

AST · строки 222–228

```
224 Объявляет — const uint32 OriginAxisHash = HashCombine(UE::Math::GetTypeHash(Origin), UE::Math::GetTypeHash(Axis));
225 Объявляет — const uint32 PropertyHash = HashCombine(::GetTypeHash(Height), HashCombine(::GetTypeHash(Radius1), ::GetTypeHash(Radius2)));
227 Возвращает HashCombine(OriginAxisHash, PropertyHash)
```

<a id="sym-1412606"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 236 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfOrigin()
```

Возвращает результат offsetof с аргументами FTaperedCapsule, Origin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–236

```
236 Возвращает offsetof(FTaperedCapsule, Origin)
```

<a id="sym-1412607"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 237 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfOrigin()
```

Возвращает результат sizeof с аргументами FTaperedCapsule::Origin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает sizeof(FTaperedCapsule::Origin)
```

<a id="sym-1412608"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 238 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfAxis()
```

Возвращает результат offsetof с аргументами FTaperedCapsule, Axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–238

```
238 Возвращает offsetof(FTaperedCapsule, Axis)
```

<a id="sym-1412609"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 239 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfAxis()
```

Возвращает результат sizeof с аргументами FTaperedCapsule::Axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает sizeof(FTaperedCapsule::Axis)
```

<a id="sym-1412610"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfOneSidedPlaneNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 240 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfOneSidedPlaneNormal()
```

Возвращает результат offsetof с аргументами FTaperedCapsule, OneSidedPlaneNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает offsetof(FTaperedCapsule, OneSidedPlaneNormal)
```

<a id="sym-1412611"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfOneSidedPlaneNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 241 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfOneSidedPlaneNormal()
```

Возвращает результат sizeof с аргументами FTaperedCapsule::OneSidedPlaneNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–241

```
241 Возвращает sizeof(FTaperedCapsule::OneSidedPlaneNormal)
```

<a id="sym-1412612"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 242 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfHeight()
```

Возвращает результат offsetof с аргументами FTaperedCapsule, Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–242

```
242 Возвращает offsetof(FTaperedCapsule, Height)
```

<a id="sym-1412613"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 243 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfHeight()
```

Возвращает результат sizeof с аргументами FTaperedCapsule::Height. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает sizeof(FTaperedCapsule::Height)
```

<a id="sym-1412614"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 244 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfRadius1()
```

Возвращает результат offsetof с аргументами FTaperedCapsule, Radius1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает offsetof(FTaperedCapsule, Radius1)
```

<a id="sym-1412615"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 245 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfRadius1()
```

Возвращает результат sizeof с аргументами FTaperedCapsule::Radius1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–245

```
245 Возвращает sizeof(FTaperedCapsule::Radius1)
```

<a id="sym-1412616"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 246 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfRadius2()
```

Возвращает результат offsetof с аргументами FTaperedCapsule, Radius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает offsetof(FTaperedCapsule, Radius2)
```

<a id="sym-1412617"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 247 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfRadius2()
```

Возвращает результат sizeof с аргументами FTaperedCapsule::Radius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–247

```
247 Возвращает sizeof(FTaperedCapsule::Radius2)
```

<a id="sym-1412618"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfIsOneSided

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 248 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::OffsetOfIsOneSided()
```

Возвращает результат offsetof с аргументами FTaperedCapsule, bIsOneSided. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–248

```
248 Возвращает offsetof(FTaperedCapsule, bIsOneSided)
```

<a id="sym-1412619"></a>

## Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfIsOneSided

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 249 · function

```
int32 Chaos::FTaperedCapsule::FISPCDataVerifier::SizeOfIsOneSided()
```

Возвращает результат sizeof с аргументами FTaperedCapsule::bIsOneSided. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает sizeof(FTaperedCapsule::bIsOneSided)
```

<a id="sym-1412620"></a>

## Chaos::FTaperedCapsule::GetRadiusAtDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 256 · function

```
FReal Chaos::FTaperedCapsule::GetRadiusAtDistance(const FReal & Phi) const
```

AST · строки 256–260

```
258 Объявляет — const FReal Alpha = Phi / Height;
259 Возвращает FMath::Lerp(Radius1, Radius2, Alpha)
```

<a id="sym-1412621"></a>

## Chaos::FTaperedCapsule::GetHemisphereVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 262 · function

```
FReal Chaos::FTaperedCapsule::GetHemisphereVolume(const FReal Radius)
```

AST · строки 262–265

```
264 Возвращает (FReal)2.0 * UE_PI * (Radius * Radius * Radius) / (FReal)3.0
```

<a id="sym-1412622"></a>

## Chaos::FTaperedCapsule::GetTaperedSectionVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 267 · function

```
FReal Chaos::FTaperedCapsule::GetTaperedSectionVolume(const FReal Height,const FReal Radius1,const FReal Radius2)
```

AST · строки 267–271

```
269 Объявляет — static const FReal PI_OVER_3 = UE_PI / (FReal)3.0;
270 Возвращает PI_OVER_3 * Height * (Radius1 * Radius1 + Radius1 * Radius2 + Radius2 * Radius2)
```

<a id="sym-1412623"></a>

## Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 282 · function

```
void Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeSamplePoints(TArray<FVec3> & Points,const FTaperedCapsule & Capsule,const int32 NumPoints)
```

AST · строки 282–306

```
286 Если (NumPoints <= 1 || (Capsule.GetRadius1() <= UE_KINDA_SMALL_NUMBER && Capsule.GetRadius2() <= UE_KINDA_SMALL_NUMBER))
290   Объявляет — const int32 Offset = Points.Num();
291   Если (Capsule.GetHeight() <= UE_KINDA_SMALL_NUMBER)
293     Вызывает Points.SetNumUninitialized(Offset + 1)
294     Записывает в Points[Offset] значение Capsule.GetCenter()
296   Иначе
298     Вызывает Points.SetNumUninitialized(Offset + 3)
299     Записывает в Points[Offset + 0] значение Capsule.GetOrigin()
300     Записывает в Points[Offset + 1] значение Capsule.GetCenter()
301     Записывает в Points[Offset + 2] значение Capsule.GetInsertion()
303   Завершает вызов без значения
305 Вызывает ComputeGoldenSpiralPoints(Points, Capsule, NumPoints)
```

<a id="sym-1412624"></a>

## Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 308 · function

```
void Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FTaperedCapsule & Capsule,const int32 NumPoints)
```

AST · строки 308–311

```
310 Вызывает ComputeGoldenSpiralPoints(Points, Capsule.GetOrigin(), Capsule.GetAxis(), Capsule.GetRadius1(), Capsule.GetRadius2(), Capsule.GetHeight(), NumPoints)
```

<a id="sym-1412625"></a>

## Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 335 · function

```
void Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FVec3 & Origin,const FVec3 & Axis,const FReal Radius1,const FReal Radius2,const FReal Height,const int32 NumPoints,const int32 SpiralSeed=0)
```

AST · строки 335–363

```
346 Вызывает checkSlow(FMath::Abs(Axis.Size() - 1.0) < UE_KINDA_SMALL_NUMBER)
348 Объявляет — const int32 Offset = Points.Num();
349 Вызывает ComputeGoldenSpiralPointsUnoriented(Points, Radius1, Radius2, Height, NumPoints, SpiralSeed)
353 Объявляет — const FReal HalfHeight = Height / 2;
354 Объявляет — const FRotation3 Rotation = FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis);
355 Вызывает checkSlow(((Origin + Axis * Height) - (Rotation.RotateVector(FVec3(0, 0, Height)) + Origin)).Size() < UE_KINDA_SMALL_NUMBER)
356 Цикл — for (int32 i = Offset; i < Points.Num(); i++)
358   Объявляет — FVec3& Point = Points[i];
359   Объявляет — const FVec3 PointNew = Rotation.RotateVector(Point + FVec3(0, 0, HalfHeight)) + Origin;
361   Записывает в Point значение PointNew
```

<a id="sym-1412626"></a>

## Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 391 · function

```
void Chaos::FTaperedCapsuleSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented(TArray<FVec3> & Points,const FReal Radius1,const FReal Radius2,const FReal Height,const int32 NumPoints,int32 SpiralSeed=0)
```

AST · строки 391–442

```
401 Объявляет — int32 NumPointsEndCap1;
402 Объявляет — int32 NumPointsEndCap2;
403 Объявляет — int32 NumPointsTaperedSection;
405 Объявляет — const FReal Cap1Area = FSphere::GetArea(Radius1) / (FReal)2.;
406 Объявляет — const FReal Cap2Area = FSphere::GetArea(Radius2) / (FReal)2.;
407 Объявляет — const FReal TaperedSectionArea = FTaperedCapsule::GetArea(Height, Radius1, Radius2, /*IncludeEndCaps*/ false);
408 Объявляет — const FReal AllArea = TaperedSectionArea + Cap1Area + Cap2Area;
409 Если (AllArea > UE_KINDA_SMALL_NUMBER)
411   Записывает в NumPointsEndCap1 значение static_cast<int32>(round(Cap1Area / AllArea * static_cast<FReal>(NumPoints)))
412   Записывает в NumPointsEndCap2 значение static_cast<int32>(round(Cap2Area / AllArea * static_cast<FReal>(NumPoints)))
413   Записывает в NumPointsTaperedSection значение NumPoints - NumPointsEndCap1 - NumPointsEndCap2
415 Иначе
417   Записывает в NumPointsTaperedSection значение 0
418   Записывает в NumPointsEndCap1 значение NumPointsEndCap2 = (NumPoints - (NumPoints % 2)) / 2
421 Объявляет — const int32 NumPointsToAdd = NumPointsTaperedSection + NumPointsEndCap1 + NumPointsEndCap2;
422 Вызывает Points.Reserve(Points.Num() + NumPointsToAdd)
424 Объявляет — int32 Offset = Points.Num();
425 Объявляет — const FReal HalfHeight = Height / 2;
428 Вызывает TSphereSpecializeSamplingHelper<FReal, 3>::ComputeBottomHalfSemiSphere( Points, FSphere(FVec3(0, 0, -HalfHeight), Radius1), NumPointsEndCap1, SpiralSeed)
430 Обновляет SpiralSeed операцией += с Points.Num()
433 Вызывает FTaperedCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented( Points, Radius1, Radius2, Height, NumPointsTaperedSection, false, SpiralSeed)
435 Обновляет SpiralSeed операцией += с Points.Num()
438 Вызывает TSphereSpecializeSamplingHelper<FReal, 3>::ComputeTopHalfSemiSphere( Points, FSphere(FVec3(0, 0, HalfHeight), Radius2), NumPointsEndCap2, SpiralSeed)
440 Обновляет SpiralSeed операцией += с Points.Num()
```

<a id="sym-1412627"></a>

## Chaos::FTaperedCapsule::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 445 · function

```
TArray<FVec3> Chaos::FTaperedCapsule::ComputeLocalSamplePoints(const int32 NumPoints) const
```

Границы Ctags · строки 445–453

```
447 Объявляет — TArray<FVec3> Points;
448 Вызывает FTaperedCapsuleSpecializeSamplingHelper::ComputeSamplePoints( Points, FTaperedCapsule(Origin, Origin + Axis * Height, GetRadius1(), GetRadius2()), NumPoints)
452 Возвращает Points
```

<a id="sym-1412628"></a>

## Chaos::FTaperedCapsule::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCapsule.h, строка 455 · function

```
TArray<FVec3> Chaos::FTaperedCapsule::ComputeSamplePoints(const int32 NumPoints) const
```

Границы Ctags · строки 455–460

```
457 Объявляет — TArray<FVec3> Points;
458 Вызывает FTaperedCapsuleSpecializeSamplingHelper::ComputeSamplePoints(Points, *this, NumPoints)
459 Возвращает Points
```

<a id="sym-1412629"></a>

## Chaos::FTaperedCylinder::FTaperedCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 15 · function

```
Chaos::FTaperedCylinder::FTaperedCylinder()
```

AST · строки 15–19

```
16 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCylinder)
18 Записывает в this->bIsConvex значение true
```

<a id="sym-1412630"></a>

## Chaos::FTaperedCylinder::FTaperedCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 20 · function

```
Chaos::FTaperedCylinder::FTaperedCylinder(const FVec3 & x1,const FVec3 & x2,const FReal Radius1,const FReal Radius2)
```

AST · строки 20–35

```
21 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCylinder) , MPlane1(x1, (x2 - x1).GetSafeNormal()) , MPlane2(x2, -MPlane1.Normal()) , MHeight((FRealSingle)((x2 - x1).Size())) , MRadius1((FRealSingle)Radius1) , MRadius2((FRealSingle)Radius2) , MLocalBoundingBox(x1, x1)
29 Записывает в this->bIsConvex значение true
30 Вызывает MLocalBoundingBox.GrowToInclude(x2)
31 Объявляет — FRealSingle MaxRadius = MRadius1;
32 Если (MaxRadius < MRadius2)
33   Записывает в MaxRadius значение MRadius2
34 Записывает в MLocalBoundingBox значение FAABB3(MLocalBoundingBox.Min() - FVec3(MaxRadius), MLocalBoundingBox.Max() + FVec3(MaxRadius))
```

<a id="sym-1412631"></a>

## Chaos::FTaperedCylinder::FTaperedCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 36 · function

```
Chaos::FTaperedCylinder::FTaperedCylinder(const FTaperedCylinder & Other)
```

AST · строки 36–46

```
37 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCylinder) , MPlane1(Other.MPlane1) , MPlane2(Other.MPlane2) , MHeight(Other.MHeight) , MRadius1(Other.MRadius1) , MRadius2(Other.MRadius2) , MLocalBoundingBox(Other.MLocalBoundingBox)
45 Записывает в this->bIsConvex значение true
```

<a id="sym-1412632"></a>

## Chaos::FTaperedCylinder::FTaperedCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 47 · function

```
Chaos::FTaperedCylinder::FTaperedCylinder(FTaperedCylinder && Other)
```

AST · строки 47–57

```
48 Инициализирует — : FImplicitObject(EImplicitObject::FiniteConvex, ImplicitObjectType::TaperedCylinder) , MPlane1(MoveTemp(Other.MPlane1)) , MPlane2(MoveTemp(Other.MPlane2)) , MHeight(Other.MHeight) , MRadius1(Other.MRadius1) , MRadius2(Other.MRadius2) , MLocalBoundingBox(MoveTemp(Other.MLocalBoundingBox))
56 Записывает в this->bIsConvex значение true
```

<a id="sym-1412633"></a>

## Chaos::FTaperedCylinder::~FTaperedCylinder

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 58 · prototype

```
Chaos::FTaperedCylinder::~FTaperedCylinder()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412634"></a>

## Chaos::FTaperedCylinder::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 60 · function

```
EImplicitObjectType Chaos::FTaperedCylinder::StaticType()
```

AST · строки 60–60

```
60 Возвращает ImplicitObjectType::TaperedCylinder
```

<a id="sym-1412635"></a>

## Chaos::FTaperedCylinder::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 69 · prototype

```
TArray<FVec3> Chaos::FTaperedCylinder::ComputeLocalSamplePoints(const int32 NumPoints,const bool IncludeEndCaps=true) const
```

[Разбор связанной реализации](symbols-1413.md#sym-1412682)

Комментарий исходника

```
Returns sample points centered about the origin.

\p NumPoints specifies how many points to generate.
\p IncludeEndCaps determines whether or not points are generated on the 
   end caps of the cylinder.
```

<a id="sym-1412636"></a>

## Chaos::FTaperedCylinder::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 79 · function

```
TArray<FVec3> Chaos::FTaperedCylinder::ComputeLocalSamplePoints(const FReal PointsPerUnitArea,const bool IncludeEndCaps=true,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 79–80

```
80 Возвращает ComputeLocalSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea(IncludeEndCaps))), MinPoints, MaxPoints), IncludeEndCaps)
```

<a id="sym-1412637"></a>

## Chaos::FTaperedCylinder::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 89 · prototype

```
TArray<FVec3> Chaos::FTaperedCylinder::ComputeSamplePoints(const int32 NumPoints,const bool IncludeEndCaps=true) const
```

[Разбор связанной реализации](symbols-1413.md#sym-1412683)

Комментарий исходника

```
Returns sample points at the current location of the cylinder.

\p NumPoints specifies how many points to generate.
\p IncludeEndCaps determines whether or not points are generated on the 
   end caps of the cylinder.
```

<a id="sym-1412638"></a>

## Chaos::FTaperedCylinder::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 99 · function

```
TArray<FVec3> Chaos::FTaperedCylinder::ComputeSamplePoints(const FReal PointsPerUnitArea,const bool IncludeEndCaps=true,const int32 MinPoints=0,const int32 MaxPoints=1000) const
```

AST · строки 99–100

```
100 Возвращает ComputeSamplePoints(FMath::Clamp(static_cast<int32>(ceil(PointsPerUnitArea * GetArea(IncludeEndCaps))), MinPoints, MaxPoints), IncludeEndCaps)
```

<a id="sym-1412639"></a>

## Chaos::FTaperedCylinder::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 102 · function

```
const FAABB3 Chaos::FTaperedCylinder::BoundingBox() const
```

AST · строки 102–102

```
102 Возвращает MLocalBoundingBox
```

<a id="sym-1412640"></a>

## Chaos::FTaperedCylinder::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 104 · function

```
FReal Chaos::FTaperedCylinder::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

AST · строки 104–158

```
106 Объявляет — const FVec3f Xf(x);
107 Объявляет — const FVec3f& Normal1 = MPlane1.Normal();
108 Объявляет — const FRealSingle Distance1 = MPlane1.SignedDistance(Xf);
109 Если (Distance1 < UE_SMALL_NUMBER)
111   Вызывает ensure(MPlane2.SignedDistance(Xf) > (FRealSingle)0.)
112   Объявляет — const FVec3f v = x - FVec3f(Normal1 * Distance1 + MPlane1.X());
113   Если (v.Size() > MRadius1)
115     Объявляет — const FVec3f Corner = FVec3f(v.GetSafeNormal()) * MRadius1 + MPlane1.X();
116     Объявляет — const FVec3f CornerVector = x - Corner;
117     Записывает в Normal значение CornerVector.GetSafeNormal()
118     Возвращает CornerVector.Size()
120   Иначе
122     Записывает в Normal значение -Normal1
123     Возвращает -Distance1
126 Объявляет — const FVec3f& Normal2 = MPlane2.Normal();
127 Объявляет — const FRealSingle Distance2 = MHeight - Distance1;
128 Если (Distance2 < UE_SMALL_NUMBER)
130   Объявляет — const FVec3f v = Xf - FVec3f(Normal2 * Distance2 + MPlane2.X());
131   Если (v.Size() > MRadius2)
133     Объявляет — const FVec3f Corner = FVec3f(v.GetSafeNormal()) * MRadius2 + MPlane2.X();
134     Объявляет — const FVec3f CornerVector = Xf - Corner;
135     Записывает в Normal значение CornerVector.GetSafeNormal()
136     Возвращает CornerVector.Size()
138   Иначе
140     Записывает в Normal значение -Normal2
141     Возвращает -Distance2
144 Вызывает ensure(Distance1 <= MHeight && Distance2 <= MHeight)
145 Объявляет — const FVec3f SideVector = (Xf - FVec3f(Normal1 * Distance1 + MPlane1.X()));
146 Объявляет — const FRealSingle SideDistance = SideVector.Size() - GetRadiusAtDistance(Distance1);
147 Если (SideDistance < 0.)
149   Объявляет — const FRealSingle TopDistance = Distance1 < Distance2 ? Distance1 : Distance2;
150   Если (TopDistance < -SideDistance)
152     Записывает в Normal значение Distance1 < Distance2 ? -Normal1 : -Normal2
153     Возвращает -TopDistance
156 Записывает в Normal значение SideVector.GetSafeNormal()
157 Возвращает SideDistance
```

<a id="sym-1412641"></a>

## Chaos::FTaperedCylinder::FindClosestIntersection

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 160 · function

```
Pair<FVec3,bool> Chaos::FTaperedCylinder::FindClosestIntersection(const FVec3 & StartPoint,const FVec3 & EndPoint,const FReal Thickness)
```

AST · строки 160–246

```
162 Объявляет — TArray<Pair<FReal, FVec3>> Intersections;
163 Объявляет — FReal DeltaRadius = FGenericPlatformMath::Abs(MRadius2 - MRadius1);
164 Если (DeltaRadius == 0)
165   Возвращает FCylinder(MPlane1.X(), MPlane2.X(), MRadius1).FindClosestIntersection(StartPoint, EndPoint, Thickness)
166 Объявляет — FVec3 BaseNormal;
167 Объявляет — FReal BaseRadius;
168 Объявляет — FVec3 BaseCenter;
169 Если (MRadius2 > MRadius1)
171   Записывает в BaseNormal значение MPlane2.Normal()
172   Записывает в BaseRadius значение MRadius2 + Thickness
173   Записывает в BaseCenter значение MPlane2.X()
175 Иначе
177   Записывает в BaseNormal значение MPlane1.Normal()
178   Записывает в BaseRadius значение MRadius1 + Thickness
179   Записывает в BaseCenter значение MPlane1.X()
181 Объявляет — FVec3 Top = BaseRadius / DeltaRadius * MHeight * BaseNormal + BaseCenter;
182 Объявляет — FReal theta = atan2(BaseRadius, (Top - BaseCenter).Size());
183 Объявляет — FReal costheta = cos(theta);
184 Объявляет — FReal cossqtheta = costheta * costheta;
185 Вызывает check(theta > 0 && theta < UE_PI / 2)
186 Объявляет — FVec3 Direction = EndPoint - StartPoint;
187 Объявляет — FReal Length = Direction.Size();
188 Записывает в Direction значение Direction.GetSafeNormal()
189 Объявляет — auto DDotN = FVec3::DotProduct(Direction, -BaseNormal);
190 Объявляет — auto SMT = StartPoint - Top;
191 Объявляет — auto SMTDotN = FVec3::DotProduct(SMT, -BaseNormal);
192 Объявляет — FReal a = DDotN * DDotN - cossqtheta;
193 Объявляет — FReal b = 2 * (DDotN * SMTDotN - FVec3::DotProduct(Direction, SMT) * cossqtheta);
194 Объявляет — FReal c = SMTDotN * SMTDotN - SMT.SizeSquared() * cossqtheta;
195 Объявляет — FReal Determinant = b * b - 4 * a * c;
196 Если (Determinant == 0)
198   Объявляет — FReal Root = -b / (2 * a);
199   Объявляет — FVec3 RootPoint = Root * Direction + StartPoint;
200   Если (Root >= 0 && Root <= Length && FVec3::DotProduct(RootPoint - Top, -BaseNormal) >= 0)
202     Вызывает Intersections.Add(MakePair(Root, RootPoint))
205 Если (Determinant > 0)
207   Объявляет — FReal Root1 = (-b - sqrt(Determinant)) / (2 * a);
208   Объявляет — FReal Root2 = (-b + sqrt(Determinant)) / (2 * a);
209   Объявляет — FVec3 Root1Point = Root1 * Direction + StartPoint;
210   Объявляет — FVec3 Root2Point = Root2 * Direction + StartPoint;
211   Если (Root1 < 0 || Root1 > Length || FVec3::DotProduct(Root1Point - Top, -BaseNormal) < 0)
213     Если (Root2 >= 0 && Root2 <= Length && FVec3::DotProduct(Root2Point - Top, -BaseNormal) >= 0)
215       Вызывает Intersections.Add(MakePair(Root2, Root2Point))
218   Иначе
218     Если (Root2 < 0 || Root2 > Length || FVec3::DotProduct(Root2Point - Top, -BaseNormal) < 0)
220       Вызывает Intersections.Add(MakePair(Root1, Root1Point))
222     Иначе
222       Если (Root1 < Root2 && FVec3::DotProduct(Root1Point - Top, -BaseNormal) >= 0)
224         Вызывает Intersections.Add(MakePair(Root1, Root1Point))
226       Иначе
226         Если (FVec3::DotProduct(Root2Point - Top, -BaseNormal) >= 0)
228           Вызывает Intersections.Add(MakePair(Root2, Root2Point))
231 Объявляет — auto Plane1Intersection = MPlane1.FindClosestIntersection(StartPoint, EndPoint, Thickness);
232 Если (Plane1Intersection.Second)
233   Вызывает Intersections.Add(MakePair((FReal)(Plane1Intersection.First - StartPoint).Size(), Plane1Intersection.First))
234 Объявляет — auto Plane2Intersection = MPlane2.FindClosestIntersection(StartPoint, EndPoint, Thickness);
235 Если (Plane2Intersection.Second)
236   Вызывает Intersections.Add(MakePair((FReal)(Plane2Intersection.First - StartPoint).Size(), Plane2Intersection.First))
237 Вызывает Intersections.Sort([](const Pair<FReal, FVec3>& Elem1, const Pair<FReal, FVec3>& Elem2) { return Elem1.First < Elem2.First; })
238 Перебор — for (const auto& Elem : Intersections)
240   Если (SignedDistance(Elem.Second) <= (Thickness + 1e-4))
242     Возвращает MakePair(Elem.Second, true)
245 Возвращает MakePair(FVec3(0), false)
```

<a id="sym-1412642"></a>

## Chaos::FTaperedCylinder::FindClosestIntersection::__anonab781af20102

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 237 · function

```
Chaos::FTaperedCylinder::FindClosestIntersection::__anonab781af20102(const Pair<FReal, FVec3>& Elem1, const Pair<FReal, FVec3>& Elem2)
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — []
237 Возвращает Elem1.First < Elem2.First
```

<a id="sym-1412643"></a>

## Chaos::FTaperedCylinder::GetRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 248 · function

```
FReal Chaos::FTaperedCylinder::GetRadius1() const
```

AST · строки 248–248

```
248 Возвращает MRadius1
```

<a id="sym-1412644"></a>

## Chaos::FTaperedCylinder::GetRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 249 · function

```
FReal Chaos::FTaperedCylinder::GetRadius2() const
```

AST · строки 249–249

```
249 Возвращает MRadius2
```

<a id="sym-1412645"></a>

## Chaos::FTaperedCylinder::GetHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 250 · function

```
FReal Chaos::FTaperedCylinder::GetHeight() const
```

AST · строки 250–250

```
250 Возвращает MHeight
```

<a id="sym-1412646"></a>

## Chaos::FTaperedCylinder::GetSlantHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 251 · function

```
FReal Chaos::FTaperedCylinder::GetSlantHeight() const
```

AST · строки 251–251

```
251 Объявляет — const FReal R1mR2 = MRadius1-MRadius2;
251 Возвращает FMath::Sqrt(R1mR2*R1mR2 + MHeight*MHeight)
```

<a id="sym-1412647"></a>

## Chaos::FTaperedCylinder::GetX1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 252 · function

```
FVec3 Chaos::FTaperedCylinder::GetX1() const
```

Возвращает результат MPlane1.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–252

```
252 Возвращает MPlane1.X()
```

<a id="sym-1412648"></a>

## Chaos::FTaperedCylinder::GetX1f

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 253 · function

```
const FVec3f & Chaos::FTaperedCylinder::GetX1f() const
```

Возвращает результат MPlane1.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 253–253

```
253 Возвращает MPlane1.X()
```

<a id="sym-1412649"></a>

## Chaos::FTaperedCylinder::GetX2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 254 · function

```
FVec3 Chaos::FTaperedCylinder::GetX2() const
```

Возвращает результат MPlane2.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–254

```
254 Возвращает MPlane2.X()
```

<a id="sym-1412650"></a>

## Chaos::FTaperedCylinder::GetX2f

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 255 · function

```
const FVec3f & Chaos::FTaperedCylinder::GetX2f() const
```

Возвращает результат MPlane2.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 255–255

```
255 Возвращает MPlane2.X()
```

<a id="sym-1412651"></a>

## Chaos::FTaperedCylinder::GetOrigin

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 257 · function

```
FVec3 Chaos::FTaperedCylinder::GetOrigin() const
```

Возвращает результат MPlane1.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает MPlane1.X()
```

<a id="sym-1412652"></a>

## Chaos::FTaperedCylinder::GetOriginf

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 258 · function

```
const FVec3f & Chaos::FTaperedCylinder::GetOriginf() const
```

Возвращает результат MPlane1.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 258–258

```
258 Возвращает MPlane1.X()
```

<a id="sym-1412653"></a>

## Chaos::FTaperedCylinder::GetInsertion

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 260 · function

```
FVec3 Chaos::FTaperedCylinder::GetInsertion() const
```

Возвращает результат MPlane2.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–260

```
260 Возвращает MPlane2.X()
```

<a id="sym-1412654"></a>

## Chaos::FTaperedCylinder::GetInsertionf

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 261 · function

```
const FVec3f & Chaos::FTaperedCylinder::GetInsertionf() const
```

Возвращает результат MPlane2.X без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 261–261

```
261 Возвращает MPlane2.X()
```

<a id="sym-1412655"></a>

## Chaos::FTaperedCylinder::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 262 · function

```
FVec3 Chaos::FTaperedCylinder::GetCenter() const
```

AST · строки 262–262

```
262 Возвращает (MPlane1.X() + MPlane2.X()) * (FReal)0.5
```

<a id="sym-1412656"></a>

## Chaos::FTaperedCylinder::GetCenterOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 264 · function

```
FVec3 Chaos::FTaperedCylinder::GetCenterOfMass() const
```

AST · строки 264–270

```
266 Объявляет — const FReal R1R1 = MRadius1 * MRadius1;
267 Объявляет — const FReal R2R2 = MRadius2 * MRadius2;
268 Объявляет — const FReal R1R2 = MRadius1 * MRadius2;
269 Возвращает FVec3(0, 0, static_cast<FReal>(MHeight*(R1R1 + 2.*R1R2 + 3.*R2R2) / 4.*(R1R1 + R1R2 + R2R2)))
```

<a id="sym-1412657"></a>

## Chaos::FTaperedCylinder::GetAxis

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 271 · function

```
FVec3 Chaos::FTaperedCylinder::GetAxis() const
```

AST · строки 271–271

```
271 Возвращает (MPlane2.X() - MPlane1.X()).GetSafeNormal()
```

<a id="sym-1412658"></a>

## Chaos::FTaperedCylinder::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 273 · function

```
FReal Chaos::FTaperedCylinder::GetArea(const bool IncludeEndCaps=true) const
```

Возвращает результат GetArea с аргументами MHeight, MRadius1, MRadius2, IncludeEndCaps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–273

```
273 Возвращает GetArea(MHeight, MRadius1, MRadius2, IncludeEndCaps)
```

<a id="sym-1412659"></a>

## Chaos::FTaperedCylinder::GetArea

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 274 · function

```
FReal Chaos::FTaperedCylinder::GetArea(const FReal Height,const FReal Radius1,const FReal Radius2,const bool IncludeEndCaps)
```

AST · строки 274–292

```
276 Объявляет — static const FReal TwoPI = UE_PI * 2;
277 Если (Radius1 == Radius2)
279   Объявляет — const FReal TwoPIR1 = TwoPI * Radius1;
280   Возвращает IncludeEndCaps ? TwoPIR1 * Height + TwoPIR1 * Radius1 : TwoPIR1 * Height
284 Иначе
286   Объявляет — const FReal R1_R2 = Radius1 - Radius2;
287   Объявляет — const FReal CylArea = UE_PI * (Radius1 + Radius2) * FMath::Sqrt((R1_R2 * R1_R2) + (Height * Height));
288   Возвращает IncludeEndCaps ? CylArea + UE_PI * Radius1 * Radius1 + UE_PI * Radius2 * Radius2 : CylArea
```

<a id="sym-1412660"></a>

## Chaos::FTaperedCylinder::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 294 · function

```
FReal Chaos::FTaperedCylinder::GetVolume() const
```

Возвращает результат GetVolume с аргументами MHeight, MRadius1, MRadius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает GetVolume(MHeight, MRadius1, MRadius2)
```

<a id="sym-1412661"></a>

## Chaos::FTaperedCylinder::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 295 · function

```
FReal Chaos::FTaperedCylinder::GetVolume(const FReal Height,const FReal Radius1,const FReal Radius2)
```

AST · строки 295–299

```
297 Объявляет — static const FReal PI_3 = UE_PI / 3;
298 Возвращает PI_3 * Height * (Radius1 * Radius1 + Radius1 * Radius2 + Radius2 * Radius2)
```

<a id="sym-1412662"></a>

## Chaos::FTaperedCylinder::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 301 · function

```
FMatrix33 Chaos::FTaperedCylinder::GetInertiaTensor(const FReal Mass) const
```

Возвращает результат GetInertiaTensor с аргументами Mass, MHeight, MRadius1, MRadius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает GetInertiaTensor(Mass, MHeight, MRadius1, MRadius2)
```

<a id="sym-1412663"></a>

## Chaos::FTaperedCylinder::GetInertiaTensor

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 302 · function

```
FMatrix33 Chaos::FTaperedCylinder::GetInertiaTensor(const FReal Mass,const FReal Height,const FReal Radius1,const FReal Radius2)
```

AST · строки 302–320

```
305 Объявляет — const FReal R1 = FMath::Min(Radius1, Radius2);
306 Объявляет — const FReal R2 = FMath::Max(Radius1, Radius2);
307 Объявляет — const FReal HH = Height * Height;
308 Объявляет — const FReal R1R1 = R1 * R1;
309 Объявляет — const FReal R1R2 = R1 * R2;
310 Объявляет — const FReal R2R2 = R2 * R2;
312 Объявляет — const FReal Num1 = static_cast<FReal>(2. * HH * (R1R1 + 3. * R1R2 + 6. * R2R2));
313 Объявляет — const FReal Num2 = static_cast<FReal>(3. * (R1R1 * R1R1 + R1R1 * R1R2 + R1R2 * R1R2 + R1R2 * R2R2 + R2R2 * R2R2));
314 Объявляет — const FReal Den1 = UE_PI * (R1R1 + R1R2 + R2R2);
316 Объявляет — const FReal Diag12 = Mass * (Num1 + Num2) / (static_cast<FReal>(20.) * Den1);
317 Объявляет — const FReal Diag3 = Mass * Num2 / (static_cast<FReal>(10.) * Den1);
319 Возвращает FMatrix33(Diag12, Diag12, Diag3)
```

<a id="sym-1412664"></a>

## Chaos::FTaperedCylinder::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 322 · function

```
FRotation3 Chaos::FTaperedCylinder::GetRotationOfMass() const
```

AST · строки 322–322

```
322 Возвращает GetRotationOfMass(GetAxis())
```

<a id="sym-1412665"></a>

## Chaos::FTaperedCylinder::GetRotationOfMass

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 323 · function

```
FRotation3 Chaos::FTaperedCylinder::GetRotationOfMass(const FVec3 & Axis)
```

AST · строки 323–328

```
327 Возвращает FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis)
```

<a id="sym-1412666"></a>

## Chaos::FTaperedCylinder::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 330 · function

```
uint32 Chaos::FTaperedCylinder::GetTypeHash() const
```

AST · строки 330–336

```
332 Объявляет — const uint32 PlaneHashes = HashCombine(MPlane1.GetTypeHash(), MPlane2.GetTypeHash());
333 Объявляет — const uint32 PropertyHash = HashCombine(::GetTypeHash(MHeight), HashCombine(::GetTypeHash(MRadius1), ::GetTypeHash(MRadius2)));
335 Возвращает HashCombine(PlaneHashes, PropertyHash)
```

<a id="sym-1412667"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMPlane1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 344 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMPlane1()
```

Возвращает результат offsetof с аргументами FTaperedCylinder, MPlane1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–344

```
344 Возвращает offsetof(FTaperedCylinder, MPlane1)
```

<a id="sym-1412668"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMPlane1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 345 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMPlane1()
```

Возвращает результат sizeof с аргументами FTaperedCylinder::MPlane1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает sizeof(FTaperedCylinder::MPlane1)
```

<a id="sym-1412669"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMPlane2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 346 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMPlane2()
```

Возвращает результат offsetof с аргументами FTaperedCylinder, MPlane2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает offsetof(FTaperedCylinder, MPlane2)
```

<a id="sym-1412670"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMPlane2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 347 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMPlane2()
```

Возвращает результат sizeof с аргументами FTaperedCylinder::MPlane2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–347

```
347 Возвращает sizeof(FTaperedCylinder::MPlane2)
```

<a id="sym-1412671"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 348 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMHeight()
```

Возвращает результат offsetof с аргументами FTaperedCylinder, MHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–348

```
348 Возвращает offsetof(FTaperedCylinder, MHeight)
```

<a id="sym-1412672"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMHeight

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 349 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMHeight()
```

Возвращает результат sizeof с аргументами FTaperedCylinder::MHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–349

```
349 Возвращает sizeof(FTaperedCylinder::MHeight)
```

<a id="sym-1412673"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 350 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMRadius1()
```

Возвращает результат offsetof с аргументами FTaperedCylinder, MRadius1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает offsetof(FTaperedCylinder, MRadius1)
```

<a id="sym-1412674"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMRadius1

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 351 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMRadius1()
```

Возвращает результат sizeof с аргументами FTaperedCylinder::MRadius1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–351

```
351 Возвращает sizeof(FTaperedCylinder::MRadius1)
```

<a id="sym-1412675"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 352 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::OffsetOfMRadius2()
```

Возвращает результат offsetof с аргументами FTaperedCylinder, MRadius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–352

```
352 Возвращает offsetof(FTaperedCylinder, MRadius2)
```

<a id="sym-1412676"></a>

## Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMRadius2

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 353 · function

```
int32 Chaos::FTaperedCylinder::FISPCDataVerifier::SizeOfMRadius2()
```

Возвращает результат sizeof с аргументами FTaperedCylinder::MRadius2. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–353

```
353 Возвращает sizeof(FTaperedCylinder::MRadius2)
```

<a id="sym-1412677"></a>

## Chaos::FTaperedCylinder::GetRadiusAtDistance

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 360 · function

```
FRealSingle Chaos::FTaperedCylinder::GetRadiusAtDistance(const FRealSingle & Phi) const
```

AST · строки 360–364

```
362 Объявляет — const FRealSingle Alpha = Phi / MHeight;
363 Возвращает MRadius1 * (static_cast<FRealSingle>(1.) - Alpha) + MRadius2 * Alpha
```

<a id="sym-1412678"></a>

## Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 373 · function

```
void Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeSamplePoints(TArray<FVec3> & Points,const FTaperedCylinder & Cylinder,const int32 NumPoints,const bool IncludeEndCaps=true)
```

AST · строки 373–397

```
377 Если (NumPoints <= 1 || (Cylinder.GetRadius1() <= UE_KINDA_SMALL_NUMBER && Cylinder.GetRadius2() <= UE_KINDA_SMALL_NUMBER))
381   Объявляет — const int32 Offset = Points.Num();
382   Если (Cylinder.GetHeight() <= UE_KINDA_SMALL_NUMBER)
384     Вызывает Points.SetNumUninitialized(Offset + 1)
385     Записывает в Points[Offset] значение Cylinder.GetCenter()
387   Иначе
389     Вызывает Points.SetNumUninitialized(Offset + 3)
390     Записывает в Points[Offset + 0] значение Cylinder.GetOrigin()
391     Записывает в Points[Offset + 1] значение Cylinder.GetCenter()
392     Записывает в Points[Offset + 2] значение Cylinder.GetInsertion()
394   Завершает вызов без значения
396 Вызывает ComputeGoldenSpiralPoints(Points, Cylinder, NumPoints, IncludeEndCaps)
```

<a id="sym-1412679"></a>

## Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 399 · function

```
void Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FTaperedCylinder & Cylinder,const int32 NumPoints,const bool IncludeEndCaps=true)
```

AST · строки 399–402

```
401 Вызывает ComputeGoldenSpiralPoints(Points, Cylinder.GetOrigin(), Cylinder.GetAxis(), Cylinder.GetRadius1(), Cylinder.GetRadius2(), Cylinder.GetHeight(), NumPoints, IncludeEndCaps)
```

<a id="sym-1412680"></a>

## Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 428 · function

```
void Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPoints(TArray<FVec3> & Points,const FVec3 & Origin,const FVec3 & Axis,const FReal Radius1,const FReal Radius2,const FReal Height,const int32 NumPoints,const bool IncludeEndCaps=true,int32 SpiralSeed=0)
```

AST · строки 428–457

```
440 Вызывает checkSlow(FMath::Abs(Axis.Size() - 1.0) < UE_KINDA_SMALL_NUMBER)
442 Объявляет — const int32 Offset = Points.Num();
443 Вызывает ComputeGoldenSpiralPointsUnoriented(Points, Radius1, Radius2, Height, NumPoints, IncludeEndCaps, SpiralSeed)
447 Объявляет — const FReal HalfHeight = Height / 2;
448 Объявляет — const FRotation3 Rotation = FRotation3::FromRotatedVector(FVec3(0, 0, 1), Axis);
449 Вызывает checkSlow(((Origin + Axis * Height) - (Rotation.RotateVector(FVec3(0, 0, Height)) + Origin)).Size() < UE_KINDA_SMALL_NUMBER)
450 Цикл — for (int32 i = Offset; i < Points.Num(); i++)
452   Объявляет — FVec3& Point = Points[i];
453   Объявляет — const FVec3 PointNew = Rotation.RotateVector(Point + FVec3(0, 0, HalfHeight)) + Origin;
455   Записывает в Point значение PointNew
```

<a id="sym-1412681"></a>

## Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 487 · function

```
void Chaos::FTaperedCylinderSpecializeSamplingHelper::ComputeGoldenSpiralPointsUnoriented(TArray<FVec3> & Points,const FReal Radius1,const FReal Radius2,const FReal Height,const int32 NumPoints,const bool IncludeEndCaps=true,int32 SpiralSeed=0)
```

AST · строки 487–592

```
497 Объявляет — int32 NumPointsEndCap1;
498 Объявляет — int32 NumPointsEndCap2;
499 Объявляет — int32 NumPointsCylinder;
500 Если (IncludeEndCaps)
502   Объявляет — const FReal Cap1Area = UE_PI * Radius1 * Radius1;
503   Объявляет — const FReal Cap2Area = UE_PI * Radius2 * Radius2;
504   Объявляет — const FReal CylArea = UE_PI * Radius2 * (Radius2 + FMath::Sqrt(Height * Height + Radius2 * Radius2)) - UE_PI * Radius1 * (Radius1 + FMath::Sqrt(Height * Height + Radius1 * Radius1));
507   Объявляет — const FReal AllArea = CylArea + Cap1Area + Cap2Area;
508   Если (AllArea > UE_KINDA_SMALL_NUMBER)
510     Записывает в NumPointsEndCap1 значение static_cast<int32>(round(Cap1Area / AllArea * static_cast<FReal>(NumPoints)))
511     Записывает в NumPointsEndCap2 значение static_cast<int32>(round(Cap2Area / AllArea * static_cast<FReal>(NumPoints)))
512     Записывает в NumPointsCylinder значение NumPoints - NumPointsEndCap1 - NumPointsEndCap2
514   Иначе
516     Записывает в NumPointsCylinder значение 0
517     Записывает в NumPointsEndCap1 значение NumPointsEndCap2 = (NumPoints - (NumPoints % 2)) / 2
520 Иначе
522   Записывает в NumPointsCylinder значение NumPoints
523   Записывает в NumPointsEndCap1 значение 0
524   Записывает в NumPointsEndCap2 значение 0
526 Объявляет — const int32 NumPointsToAdd = NumPointsCylinder + NumPointsEndCap1 + NumPointsEndCap2;
527 Вызывает Points.Reserve(Points.Num() + NumPointsToAdd)
529 Объявляет — int32 Offset = Points.Num();
530 Объявляет — const FReal HalfHeight = Height / 2;
531 Объявляет — TArray<FVec2> Points2D;
532 Вызывает Points2D.Reserve(NumPointsEndCap1)
533 Если (IncludeEndCaps)
535   Вызывает TSphereSpecializeSamplingHelper<FReal, 2>::ComputeGoldenSpiralPoints( Points2D, FVec2((FReal)0.0), Radius1, NumPointsEndCap1, SpiralSeed)
537   Записывает в Offset значение Points.AddUninitialized(Points2D.Num())
538   Цикл — for (int32 i = 0; i < Points2D.Num(); i++)
540     Объявляет — const FVec2& Pt = Points2D[i];
541     Вызывает checkSlow(Pt.Size() < Radius1 + UE_KINDA_SMALL_NUMBER)
542     Записывает в Points[i + Offset] значение FVec3(Pt[0], Pt[1], -HalfHeight)
545   Обновляет SpiralSeed операцией += с Points2D.Num()
548 Записывает в Offset значение Points.AddUninitialized(NumPointsCylinder)
549 Если (NumPointsCylinder == 1)
551   Записывает в Points[Offset] значение FVec3(0, 0, HalfHeight)
553 Иначе
555   Объявляет — static const FRealSingle Increment = UE_PI * (1.0f + FMath::Sqrt(5.0f));
556   Цикл — for (int32 i = 0; i < NumPointsCylinder; i++)
562     Объявляет — const FReal R = FMath::Lerp(Radius1, Radius2, static_cast<FReal>(i) / static_cast<FReal>(NumPointsCylinder - 1));
563     Объявляет — const FReal Theta = Increment * (0.5f + static_cast<FReal>(i + SpiralSeed));
566     Объявляет — const FReal Z = FMath::LerpStable(-HalfHeight, HalfHeight, static_cast<FReal>(i) / static_cast<FReal>(NumPointsCylinder - 1));
567     Записывает в Points[i + Offset] значение FVec3( R * FMath::Cos(Theta), R * FMath::Sin(Theta), Z)
577 Обновляет SpiralSeed операцией += с NumPointsCylinder
579 Если (IncludeEndCaps)
581   Вызывает Points2D.Reset()
582   Вызывает TSphereSpecializeSamplingHelper<FReal, 2>::ComputeGoldenSpiralPoints( Points2D, FVec2((FReal)0.0), Radius2, NumPointsEndCap2, SpiralSeed)
584   Записывает в Offset значение Points.AddUninitialized(Points2D.Num())
585   Цикл — for (int32 i = 0; i < Points2D.Num(); i++)
587     Объявляет — const FVec2& Pt = Points2D[i];
588     Вызывает checkSlow(Pt.Size() < Radius2 + UE_KINDA_SMALL_NUMBER)
589     Записывает в Points[i + Offset] значение FVec3(Pt[0], Pt[1], HalfHeight)
```

<a id="sym-1412682"></a>

## Chaos::FTaperedCylinder::ComputeLocalSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 595 · function

```
TArray<FVec3> Chaos::FTaperedCylinder::ComputeLocalSamplePoints(const int32 NumPoints,const bool IncludeEndCaps) const
```

Границы Ctags · строки 595–604

```
597 Объявляет — TArray<FVec3> Points;
598 Объявляет — const FVec3 Mid = GetCenter();
599 Вызывает FTaperedCylinderSpecializeSamplingHelper::ComputeSamplePoints( Points, FTaperedCylinder(MPlane1.X() - Mid, MPlane2.X() - Mid, GetRadius1(), GetRadius2()), NumPoints, IncludeEndCaps)
603 Возвращает Points
```

<a id="sym-1412683"></a>

## Chaos::FTaperedCylinder::ComputeSamplePoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TaperedCylinder.h, строка 606 · function

```
TArray<FVec3> Chaos::FTaperedCylinder::ComputeSamplePoints(const int32 NumPoints,const bool IncludeEndCaps) const
```

Границы Ctags · строки 606–611

```
608 Объявляет — TArray<FVec3> Points;
609 Вызывает FTaperedCylinderSpecializeSamplingHelper::ComputeSamplePoints(Points, *this, NumPoints, IncludeEndCaps)
610 Возвращает Points
```

<a id="sym-1412684"></a>

## Chaos::Private::FTaskDispatcherEvolution::FTaskDispatcherEvolution

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 35 · function

```
Chaos::Private::FTaskDispatcherEvolution::FTaskDispatcherEvolution(FPBDRigidsSOAs & ParticlesIn,FPendingSpatialInternalDataQueue & InternalAccelerationQueueIn)
```

AST · строки 35–42

```
36 Инициализирует — : Particles(ParticlesIn) , InternalAccelerationQueue(InternalAccelerationQueueIn) , NumTasks(FMath::Max(FMath::Min(FTaskGraphInterface::Get().GetNumWorkerThreads(), Chaos::MaxNumWorkers), 1)) , NumDynParticles() , NumKinBatches()
41 Пустое тело функции.
```

<a id="sym-1412685"></a>

## Chaos::Private::FTaskDispatcherEvolution::ComputeKinematicBatch

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 44 · function

```
void Chaos::Private::FTaskDispatcherEvolution::ComputeKinematicBatch()
```

AST · строки 44–56

```
47 Объявляет — const TParticleView<FPBDRigidParticles>& KienamticParticles = Particles.GetActiveMovingKinematicParticlesView();
48 Объявляет — const int32 NumView = KienamticParticles.SOAViews.Num();
49 Записывает в NumKinBatches значение 0
50 Цикл — for (int32 ViewIndex = 0; ViewIndex < NumView; ++ViewIndex)
52   Объявляет — const int32 NumKinParticles = KienamticParticles.SOAViews[ViewIndex].Size();
53   Объявляет — const int32 ParticleByTask = FMath::Max(FMath::DivideAndRoundUp(NumKinParticles, FMath::Max(NumTasks, 1)), MinParticlePerTask);
54   Обновляет NumKinBatches операцией += с FMath::DivideAndRoundUp(NumKinParticles, ParticleByTask)
```

<a id="sym-1412686"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchIntegrate

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 59 · function

```
void Chaos::Private::FTaskDispatcherEvolution::DispatchIntegrate(Lambda IntegrateWork)
```

AST · строки 59–85

```
61 Записывает в NumDynParticles значение Particles.GetActiveParticlesArray().Num()
63 Объявляет — int32 NumDynTask = FMath::Max(FMath::Min(NumTasks, NumDynParticles), 1);
65 Объявляет — const int32 ParticleByTask = FMath::Max(FMath::DivideAndRoundUp(NumDynParticles, NumDynTask), MinParticlePerTask);
66 Объявляет — int32 NumDynBatches = FMath::DivideAndRoundUp(NumDynParticles, ParticleByTask);
68 Вызывает IntegrationPendingTasks.Reset(NumDynBatches)
69 Записывает в InternalAccelerationQueue.KinematicBatchStartIndex значение NumDynBatches + 1
70 Вызывает ComputeKinematicBatch()
71 Вызывает InternalAccelerationQueue.PendingDataArrays.SetNum(InternalAccelerationQueue.KinematicBatchStartIndex + NumKinBatches)
72 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumDynBatches; BatchIndex++)
74   Объявляет — const int32 StartIndex = BatchIndex * ParticleByTask;
75   Объявляет — int32 EndIndex = (BatchIndex + 1) * ParticleByTask;
76   Записывает в EndIndex значение FMath::Min(NumDynParticles, EndIndex)
78   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, IntegrateWork, BatchIndex, StartIndex, EndIndex]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_IntegrateTask); IntegrateWork(BatchIndex, StartIndex, EndIndex); }, LowLevelTasks::ETaskPriority::High);
83   Вызывает IntegrationPendingTasks.Add(PendingTask)
```

<a id="sym-1412687"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchIntegrate::__anon4778e4320102

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 79 · function

```
Chaos::Private::FTaskDispatcherEvolution::DispatchIntegrate::__anon4778e4320102()
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — [this, IntegrateWork, BatchIndex, StartIndex, EndIndex]
80 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IntegrateTask)
81 Вызывает IntegrateWork(BatchIndex, StartIndex, EndIndex)
```

<a id="sym-1412688"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchDynAsyncDirty

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 88 · function

```
void Chaos::Private::FTaskDispatcherEvolution::DispatchDynAsyncDirty(Lambda AsyncDirtyWork)
```

AST · строки 88–96

```
91 Записывает в AsyncQueueDynTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [AsyncDirtyWork]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_DirtyAsyncDynamicParticleTask); AsyncDirtyWork(); }, LowLevelTasks::ETaskPriority::High)
```

<a id="sym-1412689"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchDynAsyncDirty::__anon4778e4320202

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 92 · function

```
Chaos::Private::FTaskDispatcherEvolution::DispatchDynAsyncDirty::__anon4778e4320202()
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [AsyncDirtyWork]
93 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DirtyAsyncDynamicParticleTask)
94 Вызывает AsyncDirtyWork()
```

<a id="sym-1412690"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 99 · function

```
void Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic(Lambda AsyncDirty,bool bIsLastStep)
```

AST · строки 99–138

```
103 Записывает в AsyncQueueKinTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [AsyncDirty]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_DirtyMovingKinematicsTask); AsyncDirty(); }, AsyncQueueDynTask, LowLevelTasks::ETaskPriority::High)
109 Объявляет — TArray<UE::Tasks::FTask> PendingTasks;
110 Вызывает PendingTasks.Add(AsyncQueueKinTask)
112 Объявляет — UE::Tasks::FTask MovingKinematicsTask;
114 Если (bIsLastStep)
116   Вызывает PendingTasks.Append(KinematicPendingTasks)
117   Записывает в MovingKinematicsTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateAllMovingKinematicTask); constexpr bool bUpdateView = false; Particles.UpdateAllMovingKinematic(bUpdateView); }, PendingTasks, LowLevelTasks::ETaskPriority::High)
125 Иначе
127   Записывает в MovingKinematicsTask значение AsyncQueueKinTask
131 Записывает в UpdateViewTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateViewTask); // If we changed any particle state, the views need to be refreshed Particles.UpdateDirtyViews(); }, MovingKinematicsTask, LowLevelTasks::ETaskPriority::High)
```

<a id="sym-1412691"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic::__anon4778e4320302

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 104 · function

```
Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic::__anon4778e4320302()
```

Лямбда AST · строки 104–107

```
103 Захват лямбды — [AsyncDirty]
105 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DirtyMovingKinematicsTask)
106 Вызывает AsyncDirty()
```

<a id="sym-1412692"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic::__anon4778e4320402

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 118 · function

```
Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic::__anon4778e4320402()
```

Лямбда AST · строки 118–122

```
117 Захват лямбды — [this]
119 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateAllMovingKinematicTask)
120 Объявляет — constexpr bool bUpdateView = false;
121 Вызывает Particles.UpdateAllMovingKinematic(bUpdateView)
```

<a id="sym-1412693"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic::__anon4778e4320502

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 132 · function

```
Chaos::Private::FTaskDispatcherEvolution::DispatchKinAsyncDirtyAndUpdateKinematic::__anon4778e4320502()
```

Лямбда AST · строки 132–137

```
131 Захват лямбды — [this]
133 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateViewTask)
135 Вызывает Particles.UpdateDirtyViews()
```

<a id="sym-1412694"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchKinematicsTarget

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 141 · function

```
void Chaos::Private::FTaskDispatcherEvolution::DispatchKinematicsTarget(Lambda KinematicTargetsWork,int32 NumParticles,int32 DispatchBatchIndex)
```

AST с фрагментами · строки 141–163

```
143 Объявляет — int32 NumKinTask = FMath::Max(FMath::Min(NumTasks, NumParticles), 1);
144 Объявляет — const int32 ParticleByTask = FMath::Max(FMath::DivideAndRoundUp(NumParticles, NumKinTask), MinParticlePerTask);
145 Объявляет — int32 NumBatches = FMath::DivideAndRoundUp(NumParticles, ParticleByTask);
147 Вызывает check(NumBatches < InternalAccelerationQueue.PendingDataArrays.Num() + 1)
148 Вызывает check(NumBatches > 0)
150 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatches; BatchIndex++)
152   Объявляет — const int32 StartIndex = BatchIndex * ParticleByTask;
153   Объявляет — int32 EndIndex = (BatchIndex + 1) * ParticleByTask;
154   Записывает в EndIndex значение FMath::Min(NumParticles, EndIndex)
156   Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [KinematicTargetsWork, StartIndex, EndIndex, DispatchBatchIndex, BatchIndex]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_KinematicTargetsTask); KinematicTargetsWork(StartIndex, EndIndex, DispatchBatchIndex + BatchIndex); }, LowLevelTasks::ETaskPriority::High);
161   Вызывает KinematicPendingTasks.Add(PendingTask)
```

<a id="sym-1412695"></a>

## Chaos::Private::FTaskDispatcherEvolution::DispatchKinematicsTarget::__anon4778e4320602

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 157 · function

```
Chaos::Private::FTaskDispatcherEvolution::DispatchKinematicsTarget::__anon4778e4320602()
```

Лямбда AST · строки 157–160

```
156 Захват лямбды — [KinematicTargetsWork, StartIndex, EndIndex, DispatchBatchIndex, BatchIndex]
158 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_KinematicTargetsTask)
159 Вызывает KinematicTargetsWork(StartIndex, EndIndex, DispatchBatchIndex + BatchIndex)
```

<a id="sym-1412696"></a>

## Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 166 · function

```
void Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData(Lambda HasToBeUpdated)
```

AST · строки 166–299

```
168 Объявляет — const int32 NumBatchDyn = FMath::Min(InternalAccelerationQueue.KinematicBatchStartIndex, InternalAccelerationQueue.PendingDataArrays.Num()) - 1;
169 Вызывает check(IntegrationPendingTasks.Num() == 0 || NumBatchDyn == IntegrationPendingTasks.Num())
171 Объявляет — TArray<UE::Tasks::FTask> CurrentPendingTasks;
172 Вызывает CurrentPendingTasks.Reserve(InternalAccelerationQueue.PendingDataArrays.Num())
174 Объявляет — TArray<TArray<FPendingSpatialData>> NewDynPendingDataArray;
175 Объявляет — TArray<TArray<FPendingSpatialData>> NewKinPendingDataArray;
177 Объявляет — UE::Tasks::FTask CleanUpTask;
178 Объявляет — int32 NumActiveParticleTask = IntegrationPendingTasks.Num() + KinematicPendingTasks.Num();
179 Если (NumActiveParticleTask > 0)
183   Объявляет — TArray<UE::Tasks::FTask> MovingParticlesTasks;
184   Вызывает MovingParticlesTasks.Reserve(NumActiveParticleTask)
185   Вызывает MovingParticlesTasks.Append(IntegrationPendingTasks)
186   Вызывает MovingParticlesTasks.Append(KinematicPendingTasks)
187   Записывает в CleanUpTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [this]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_CleanUpDuplicated); InternalAccelerationQueue.CleanUpDuplicated(); }, MovingParticlesTasks, LowLevelTasks::ETaskPriority::High)
193   Вызывает CurrentPendingTasks.Add(CleanUpTask)
199 Если (NumBatchDyn > 0 && (IntegrationPendingTasks.Num() == NumBatchDyn || IntegrationPendingTasks.IsEmpty()))
201   Вызывает check(IntegrationPendingTasks.Num() == NumBatchDyn || IntegrationPendingTasks.IsEmpty())
202   Вызывает check(NumBatchDyn <= InternalAccelerationQueue.PendingDataArrays.Num())
204   Объявляет — const bool bLinkIntegrateTask = !IntegrationPendingTasks.IsEmpty();
206   Вызывает NewDynPendingDataArray.SetNum(NumBatchDyn)
207   Объявляет — TArray<UE::Tasks::FTask> DynamicTasks;
208   Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatchDyn; BatchIndex++)
211     Объявляет — TArray<FPendingSpatialData>& OldPendingData = InternalAccelerationQueue.PendingDataArrays[BatchIndex + 1];
212     Объявляет — TArray<FPendingSpatialData>& NewPendingData = NewDynPendingDataArray[BatchIndex];
213     Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [HasToBeUpdated, &OldPendingData, &NewPendingData]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_PruneDynamicsPendingDataTask); for (const FPendingSpatialData& PendingData : OldPendingData) { if (HasToBeUpdated(PendingData)) { NewPendingData.Add(PendingData); } } }, bLinkIntegrateTask ? IntegrationPendingTasks[BatchIndex] : UE::Tasks::FTask{}, LowLevelTasks::ETaskPriority::High);
224     Вызывает DynamicTasks.Add(PendingTask)
227   Вызывает DynamicTasks.Add(CleanUpTask)
228   Объявляет — UE::Tasks::FTask CopyDynamicTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &NewDynPendingDataArray, NumBatchDyn]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_CopyPrunedDynamicPendingDataTask); for (int32 BatchIndex = 0; BatchIndex < NumBatchDyn; BatchIndex++) { // Dynamic particles start at index 1 TArray<FPendingSpatialData>& OldPendingData = InternalAccelerationQueue.PendingDataArrays[BatchIndex + 1]; TArray<FPendingSpatialData>& NewPendingData = NewDynPendingDataArray[BatchIndex]; OldPendingData = MoveTemp(NewPendingData); } }, DynamicTasks, LowLevelTasks::ETaskPriority::High);
239   Вызывает CurrentPendingTasks.Add(CopyDynamicTask)
241 Иначе
241   Если (NumBatchDyn > 0)
243     Вызывает UE_LOGF(LogChaos, Verbose, "No pruning happened in the Spatial Acceleration structure, a slight perfromance hit could occured. IntegrationPendingTasks.Num(): %d !=  NumBatchDyn:  %d", IntegrationPendingTasks.Num(), NumBatchDyn)
244     Вызывает CurrentPendingTasks.Append(IntegrationPendingTasks)
247 Объявляет — int32 NumBatchKin = InternalAccelerationQueue.PendingDataArrays.Num() - InternalAccelerationQueue.KinematicBatchStartIndex;
251 Если (NumBatchKin > 0 && InternalAccelerationQueue.KinematicBatchStartIndex > 0 && (KinematicPendingTasks.Num() == NumBatchKin || KinematicPendingTasks.IsEmpty()))
253   Вызывает check(KinematicPendingTasks.Num() == NumBatchKin || KinematicPendingTasks.Num() == 0)
255   Объявляет — const bool bHasToLinkTask = !KinematicPendingTasks.IsEmpty();
257   Вызывает NewKinPendingDataArray.SetNum(NumBatchKin)
258   Объявляет — TArray<UE::Tasks::FTask> KinematicTasks;
259   Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatchKin; BatchIndex++)
261     Объявляет — TArray<FPendingSpatialData>& OldPendingData = InternalAccelerationQueue.PendingDataArrays[InternalAccelerationQueue.KinematicBatchStartIndex + BatchIndex];
262     Объявляет — TArray<FPendingSpatialData>& NewPendingData = NewKinPendingDataArray[BatchIndex];
263     Объявляет — UE::Tasks::FTask PendingTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &OldPendingData, &NewPendingData, HasToBeUpdated]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_PruneKinematicPendingDataTask); for (const FPendingSpatialData& PendingData : OldPendingData) { if (HasToBeUpdated(PendingData)) { NewPendingData.Add(PendingData); } } }, bHasToLinkTask? KinematicPendingTasks[BatchIndex]: UE::Tasks::FTask{}, LowLevelTasks::ETaskPriority::High);
274     Вызывает KinematicTasks.Add(PendingTask)
277   Вызывает KinematicTasks.Add(CleanUpTask)
278   Объявляет — UE::Tasks::FTask CopyKinematicTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, &NewKinPendingDataArray, NumBatchKin]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_CopyPrunedKinematicPendingDataTask); for (int32 BatchIndex = 0; BatchIndex < NumBatchKin; BatchIndex++) { TArray<FPendingSpatialData>& OldPendingData = InternalAccelerationQueue.PendingDataArrays[InternalAccelerationQueue.KinematicBatchStartIndex + BatchIndex]; TArray<FPendingSpatialData>& NewPendingData = NewKinPendingDataArray[BatchIndex]; OldPendingData = MoveTemp(NewPendingData); } }, KinematicTasks, LowLevelTasks::ETaskPriority::High);
288   Вызывает CurrentPendingTasks.Add(CopyKinematicTask)
290 Иначе
290   Если (NumBatchKin > 0 && InternalAccelerationQueue.KinematicBatchStartIndex > 0)
293     Вызывает UE_LOGF(LogChaos, Verbose, "No pruning happened in the Spatial Acceleration structure, a slight perfromance hit could occured. KinematicPendingTasks.Num(): %d !=  NumBatchKin:  %d", KinematicPendingTasks.Num(), NumBatchKin)
294     Вызывает CurrentPendingTasks.Append(KinematicPendingTasks)
296 Вызывает UE::Tasks::Wait(CurrentPendingTasks)
297 Вызывает IntegrationPendingTasks.Reset()
298 Вызывает KinematicPendingTasks.Reset()
```

<a id="sym-1412697"></a>

## Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320702

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 188 · function

```
Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320702()
```

Лямбда AST · строки 188–191

```
187 Захват лямбды — [this]
189 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CleanUpDuplicated)
190 Вызывает InternalAccelerationQueue.CleanUpDuplicated()
```

<a id="sym-1412698"></a>

## Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320802

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 214 · function

```
Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320802()
```

Лямбда AST · строки 214–223

```
213 Захват лямбды — [HasToBeUpdated, &OldPendingData, &NewPendingData]
215 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PruneDynamicsPendingDataTask)
216 Перебор — for (const FPendingSpatialData& PendingData : OldPendingData)
218   Если (HasToBeUpdated(PendingData))
220     Вызывает NewPendingData.Add(PendingData)
```

<a id="sym-1412699"></a>

## Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320902

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 229 · function

```
Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320902()
```

Лямбда AST · строки 229–238

```
228 Захват лямбды — [this, &NewDynPendingDataArray, NumBatchDyn]
230 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CopyPrunedDynamicPendingDataTask)
231 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatchDyn; BatchIndex++)
234   Объявляет — TArray<FPendingSpatialData>& OldPendingData = InternalAccelerationQueue.PendingDataArrays[BatchIndex + 1];
235   Объявляет — TArray<FPendingSpatialData>& NewPendingData = NewDynPendingDataArray[BatchIndex];
236   Записывает в OldPendingData значение MoveTemp(NewPendingData)
```

<a id="sym-1412700"></a>

## Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320a02

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 264 · function

```
Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320a02()
```

Лямбда AST · строки 264–273

```
263 Захват лямбды — [this, &OldPendingData, &NewPendingData, HasToBeUpdated]
265 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_PruneKinematicPendingDataTask)
266 Перебор — for (const FPendingSpatialData& PendingData : OldPendingData)
268   Если (HasToBeUpdated(PendingData))
270     Вызывает NewPendingData.Add(PendingData)
```

<a id="sym-1412701"></a>

## Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320b02

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 279 · function

```
Chaos::Private::FTaskDispatcherEvolution::PruneInternalPendingData::__anon4778e4320b02()
```

Лямбда AST · строки 279–287

```
278 Захват лямбды — [this, &NewKinPendingDataArray, NumBatchKin]
280 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CopyPrunedKinematicPendingDataTask)
281 Цикл — for (int32 BatchIndex = 0; BatchIndex < NumBatchKin; BatchIndex++)
283   Объявляет — TArray<FPendingSpatialData>& OldPendingData = InternalAccelerationQueue.PendingDataArrays[InternalAccelerationQueue.KinematicBatchStartIndex + BatchIndex];
284   Объявляет — TArray<FPendingSpatialData>& NewPendingData = NewKinPendingDataArray[BatchIndex];
285   Записывает в OldPendingData значение MoveTemp(NewPendingData)
```

<a id="sym-1412702"></a>

## Chaos::Private::FTaskDispatcherEvolution::FlushAccelerationQueue

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 302 · function

```
void Chaos::Private::FTaskDispatcherEvolution::FlushAccelerationQueue(Lambda FlushAccelerationQueueLambda)
```

AST · строки 302–312

```
304 Объявляет — TArray<UE::Tasks::FTask> PendingTasks{AsyncQueueDynTask, AsyncQueueKinTask};
305 Вызывает PendingTasks.Append(KinematicPendingTasks)
306 Вызывает PendingTasks.Append(IntegrationPendingTasks)
307 Записывает в FlushAsyncQueueTask значение UE::Tasks::Launch(UE_SOURCE_LOCATION, [FlushAccelerationQueueLambda]() { QUICK_SCOPE_CYCLE_COUNTER(STAT_FlushAsyncAccelerationQueueTask); FlushAccelerationQueueLambda(); }, PendingTasks, LowLevelTasks::ETaskPriority::High)
```

<a id="sym-1412703"></a>

## Chaos::Private::FTaskDispatcherEvolution::FlushAccelerationQueue::__anon4778e4320c02

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 308 · function

```
Chaos::Private::FTaskDispatcherEvolution::FlushAccelerationQueue::__anon4778e4320c02()
```

Лямбда AST · строки 308–311

```
307 Захват лямбды — [FlushAccelerationQueueLambda]
309 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FlushAsyncAccelerationQueueTask)
310 Вызывает FlushAccelerationQueueLambda()
```

<a id="sym-1412704"></a>

## Chaos::Private::FTaskDispatcherEvolution::WaitIntegrationComplete

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 316 · function

```
void Chaos::Private::FTaskDispatcherEvolution::WaitIntegrationComplete()
```

AST · строки 316–326

```
318 Объявляет — TArray<UE::Tasks::FTask> Tasks = { UpdateViewTask };
319 Вызывает Tasks.Reserve(IntegrationPendingTasks.Num() + KinematicPendingTasks.Num() + 1)
320 Вызывает Tasks.Append(IntegrationPendingTasks)
321 Вызывает Tasks.Append(KinematicPendingTasks)
322 Вызывает UE::Tasks::Wait(Tasks)
323 Записывает в UpdateViewTask значение UE::Tasks::FTask()
324 Вызывает IntegrationPendingTasks.Reset()
325 Вызывает KinematicPendingTasks.Reset()
```

<a id="sym-1412705"></a>

## Chaos::Private::FTaskDispatcherEvolution::WaitAsyncQueueTask

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 328 · function

```
void Chaos::Private::FTaskDispatcherEvolution::WaitAsyncQueueTask()
```

Передаёт управление UE::Tasks::Wait с аргументами FlushAsyncQueueTask. Сам вызов записан как отдельная инструкция.

AST · строки 328–331

```
330 Вызывает UE::Tasks::Wait(FlushAsyncQueueTask)
```

<a id="sym-1412706"></a>

## Chaos::Private::FTaskDispatcherEvolution::WaitTaskEndSpatial

Source/Runtime/Experimental/Chaos/Public/Chaos/TaskDispatcherEvolution.h, строка 333 · function

```
void Chaos::Private::FTaskDispatcherEvolution::WaitTaskEndSpatial()
```

Передаёт управление UE::Tasks::Wait с аргументами UpdateViewTask. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает UE::Tasks::Wait(UpdateViewTask)
```

<a id="sym-1412707"></a>

## Chaos::TTetrahedron::TTetrahedron

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 20 · function

```
Chaos::TTetrahedron::TTetrahedron()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1412708"></a>

## Chaos::TTetrahedron::TTetrahedron

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 24 · function

```
Chaos::TTetrahedron::TTetrahedron(const TVec3<T> & In1,const TVec3<T> & In2,const TVec3<T> & In3,const TVec3<T> & In4)
```

AST · строки 24–27

```
25 Инициализирует — : X{ In1, In2, In3, In4 }
26 Пустое тело функции.
```

<a id="sym-1412709"></a>

## Chaos::TTetrahedron::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 29 · function

```
TVec3<T> & Chaos::TTetrahedron::operator [](uint32 InIndex)
```

Границы Ctags · строки 29–33

```
31 Вызывает checkSlow(InIndex < 4)
32 Возвращает X[InIndex]
```

<a id="sym-1412710"></a>

## Chaos::TTetrahedron::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 35 · function

```
const TVec3<T> & Chaos::TTetrahedron::operator [](uint32 InIndex) const
```

Границы Ctags · строки 35–39

```
37 Вызывает checkSlow(InIndex < 4)
38 Возвращает X[InIndex]
```

<a id="sym-1412711"></a>

## Chaos::TTetrahedron::Invert

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 41 · function

```
void Chaos::TTetrahedron::Invert()
```

Передаёт управление Swap с аргументами X[0], X[1]. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Swap(X[0], X[1])
```

<a id="sym-1412712"></a>

## Chaos::TTetrahedron::GetCenter

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 46 · function

```
TVec3<T> Chaos::TTetrahedron::GetCenter() const
```

AST · строки 46–49

```
48 Возвращает static_cast<T>(.25) * (X[0] + X[1] + X[2] + X[3])
```

<a id="sym-1412713"></a>

## Chaos::TTetrahedron::HasBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 51 · function

```
bool Chaos::TTetrahedron::HasBoundingBox() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1412714"></a>

## Chaos::TTetrahedron::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 52 · function

```
TAABB<T,3> Chaos::TTetrahedron::BoundingBox() const
```

Возвращает результат GetBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает GetBoundingBox()
```

<a id="sym-1412715"></a>

## Chaos::TTetrahedron::GetBoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 53 · function

```
TAABB<T,3> Chaos::TTetrahedron::GetBoundingBox() const
```

AST · строки 53–61

```
55 Объявляет — TAABB<T, 3> Box = TAABB<T, 3>::EmptyAABB();
56 Цикл — for (int32 i = 0; i < 4; i++)
58   Вызывает Box.GrowToInclude(X[i])
60 Возвращает Box
```

<a id="sym-1412716"></a>

## Chaos::TTetrahedron::GetMinEdgeLengthSquared

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 63 · function

```
T Chaos::TTetrahedron::GetMinEdgeLengthSquared() const
```

AST · строки 63–68

```
65 Возвращает FMath::Min( FMath::Min3((X[0] - X[1]).SizeSquared(), (X[1] - X[2]).SizeSquared(), (X[2] - X[0]).SizeSquared()), FMath::Min3((X[0] - X[3]).SizeSquared(), (X[1] - X[3]).SizeSquared(), (X[2] - X[3]).SizeSquared()))
```

<a id="sym-1412717"></a>

## Chaos::TTetrahedron::GetMinEdgeLength

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 70 · function

```
T Chaos::TTetrahedron::GetMinEdgeLength() const
```

AST · строки 70–73

```
72 Возвращает FMath::Sqrt(GetMinEdgeLengthSquared())
```

<a id="sym-1412718"></a>

## Chaos::TTetrahedron::GetMaxEdgeLengthSquared

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 75 · function

```
T Chaos::TTetrahedron::GetMaxEdgeLengthSquared() const
```

AST · строки 75–80

```
77 Возвращает FMath::Max( FMath::Max3((X[0] - X[1]).SizeSquared(), (X[1] - X[2]).SizeSquared(), (X[2] - X[0]).SizeSquared()), FMath::Max3((X[0] - X[3]).SizeSquared(), (X[1] - X[3]).SizeSquared(), (X[2] - X[3]).SizeSquared()))
```

<a id="sym-1412719"></a>

## Chaos::TTetrahedron::GetMaxEdgeLength

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 82 · function

```
T Chaos::TTetrahedron::GetMaxEdgeLength() const
```

AST · строки 82–85

```
84 Возвращает FMath::Sqrt(GetMaxEdgeLengthSquared())
```

<a id="sym-1412720"></a>

## Chaos::TTetrahedron::GetVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 87 · function

```
T Chaos::TTetrahedron::GetVolume() const
```

AST · строки 87–90

```
89 Возвращает fabs(GetSignedVolume())
```

<a id="sym-1412721"></a>

## Chaos::TTetrahedron::GetSignedVolume

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 92 · function

```
T Chaos::TTetrahedron::GetSignedVolume() const
```

AST · строки 92–98

```
94 Объявляет — TVec3<T> U = X[1] - X[0];
95 Объявляет — TVec3<T> V = X[2] - X[0];
96 Объявляет — TVec3<T> W = X[3] - X[0];
97 Возвращает TripleProduct(U, V, W) / 6
```

<a id="sym-1412722"></a>

## Chaos::TTetrahedron::GetMinimumAltitude

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 100 · function

```
T Chaos::TTetrahedron::GetMinimumAltitude(int32 * MinAltitudeVertex=nullptr) const
```

AST · строки 100–131

```
102 Объявляет — TArray<TTriangle<T>> Tris = GetTriangles();
103 Объявляет — TVec4<T> Distance(0, 0, 0, 0);
104 Цикл — for (int32 i = 0; i < 4; i++)
106   Объявляет — const TTriangle<T>& Tri = Tris[i];
107   Объявляет — TVec3<T> Norm;
108   Записывает в Distance[i] значение -Tri.PhiWithNormal(X[3 - i], Norm)
110 Если (MinAltitudeVertex)
112   Записывает в (*MinAltitudeVertex) значение 0
114 Объявляет — T MinAltitude = Distance[0];
115 Цикл — for (int32 i = 0; i < 4; i++)
117   Если (Distance[i] < MinAltitude)
119     Записывает в MinAltitude значение Distance[i]
120     Если (MinAltitudeVertex)
122       Записывает в (*MinAltitudeVertex) значение i
126 Если (MinAltitudeVertex)
128   Записывает в (*MinAltitudeVertex) значение 4 - (*MinAltitudeVertex)
130 Возвращает MinAltitude
```

<a id="sym-1412723"></a>

## Chaos::TTetrahedron::GetAspectRatio

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 133 · function

```
T Chaos::TTetrahedron::GetAspectRatio() const
```

AST · строки 133–136

```
135 Возвращает GetMaxEdgeLength() / GetMinimumAltitude()
```

<a id="sym-1412724"></a>

## Chaos::TTetrahedron::GetFirstThreeBarycentricCoordinates

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 138 · function

```
TVec3<T> Chaos::TTetrahedron::GetFirstThreeBarycentricCoordinates(const TVec3<T> & Location) const
```

AST · строки 138–151

```
140 Объявляет — TVec3<T> L1 = X[0] - X[3];
141 Объявляет — TVec3<T> L2 = X[1] - X[3];
142 Объявляет — TVec3<T> L3 = X[2] - X[3];
143 Объявляет — TVec3<T> RHS = Location - X[3];
144 Объявляет — T Matrix[9] = { L1[0], L2[0], L3[0], L1[1], L2[1], L3[1], L1[2], L2[2], L3[2] };
150 Возвращает RowMaj3x3RobustSolveLinearSystem(&Matrix[0], RHS)
```

<a id="sym-1412725"></a>

## Chaos::TTetrahedron::GetBarycentricCoordinates

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 153 · function

```
TVec4<T> Chaos::TTetrahedron::GetBarycentricCoordinates(const TVec3<T> & Location) const
```

AST · строки 153–157

```
155 Объявляет — TVec3<T> W = GetFirstThreeBarycentricCoordinates(Location);
156 Возвращает TVec4<T>(W[0], W[1], W[2], static_cast<T>(1.0) - W[0] - W[1] - W[2])
```

<a id="sym-1412726"></a>

## Chaos::TTetrahedron::GetPointFromBarycentricCoordinates

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 159 · function

```
TVec3<T> Chaos::TTetrahedron::GetPointFromBarycentricCoordinates(const TVec3<T> & Weights) const
```

AST · строки 159–162

```
161 Возвращает Weights[0] * X[0] + Weights[1] * X[1] + Weights[2] * X[2] + Weights[3] * (static_cast<T>(1.0) - Weights[0] - Weights[1] - Weights[2])
```

<a id="sym-1412727"></a>

## Chaos::TTetrahedron::GetPointFromBarycentricCoordinates

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 164 · function

```
TVec3<T> Chaos::TTetrahedron::GetPointFromBarycentricCoordinates(const TVec4<T> & Weights) const
```

AST · строки 164–167

```
166 Возвращает Weights[0] * X[0] + Weights[1] * X[1] + Weights[2] * X[2] + Weights[3] * X[3]
```

<a id="sym-1412728"></a>

## Chaos::TTetrahedron::BarycentricInside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 169 · function

```
bool Chaos::TTetrahedron::BarycentricInside(const TVec3<T> & Location,const T Tolerance=0) const
```

AST · строки 169–173

```
171 Объявляет — TVec3<T> Weights = GetFirstThreeBarycentricCoordinates(Location);
172 Возвращает Weights[0] >= Tolerance && Weights[1] >= Tolerance && Weights[2] >= Tolerance && Weights[0]+Weights[1]+Weights[2] <= 1+Tolerance
```

<a id="sym-1412729"></a>

## Chaos::TTetrahedron::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 175 · function

```
FString Chaos::TTetrahedron::ToString() const
```

AST · строки 175–181

```
177 Возвращает FString::Printf(TEXT("Tetrahedron: A: [%f, %f, %f], B: [%f, %f, %f], C: [%f, %f, %f], D: [%f, %f, %f]"), X[0][0], X[0][1], X[0][2], X[1][0], X[1][1], X[1][2], X[2][0], X[2][1], X[2][2])
```

<a id="sym-1412730"></a>

## Chaos::TTetrahedron::GetTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 184 · function

```
TArray<TTriangle<T>> Chaos::TTetrahedron::GetTriangles() const
```

AST · строки 184–203

```
186 Объявляет — TArray<TTriangle<T>> Triangles;
187 Вызывает Triangles.SetNumUninitialized(4)
188 Если (GetSignedVolume() <= 0)
190   Записывает в Triangles[0] значение TTriangle<T>(X[0], X[1], X[2])
191   Записывает в Triangles[1] значение TTriangle<T>(X[0], X[3], X[1])
192   Записывает в Triangles[2] значение TTriangle<T>(X[0], X[2], X[3])
193   Записывает в Triangles[3] значение TTriangle<T>(X[1], X[3], X[2])
195 Иначе
197   Записывает в Triangles[0] значение TTriangle<T>(X[0], X[2], X[1])
198   Записывает в Triangles[1] значение TTriangle<T>(X[0], X[1], X[3])
199   Записывает в Triangles[2] значение TTriangle<T>(X[0], X[3], X[2])
200   Записывает в Triangles[3] значение TTriangle<T>(X[1], X[2], X[3])
202 Возвращает Triangles
```

<a id="sym-1412731"></a>

## Chaos::TTetrahedron::Inside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 205 · function

```
bool Chaos::TTetrahedron::Inside(const TVec3<T> & Location,const T HalfThickness=0) const
```

AST · строки 205–209

```
207 Объявляет — TArray<TTriangle<T>> Tris = GetTriangles();
208 Возвращает Inside(Tris, Location, HalfThickness)
```

<a id="sym-1412732"></a>

## Chaos::TTetrahedron::Inside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 211 · function

```
bool Chaos::TTetrahedron::Inside(const TArray<TTriangle<T>> & Tris,const TVec3<T> & Location,const T HalfThickness=0)
```

AST · строки 211–221

```
213 Вызывает checkSlow(Tris.Num() == 4)
215 Цикл — for(int32 i=0; i < Tris.Num(); i++)
216   Если (!Inside(Tris[i].GetPlane(), Location, -HalfThickness))
218     Возвращает false
220 Возвращает true
```

<a id="sym-1412733"></a>

## Chaos::TTetrahedron::Outside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 223 · function

```
bool Chaos::TTetrahedron::Outside(const TVec3<T> & Location,const T HalfThickness=0) const
```

AST · строки 223–227

```
225 Объявляет — TArray<TTriangle<T>> Tris = GetTriangles();
226 Возвращает Outside(Tris, Location, HalfThickness)
```

<a id="sym-1412734"></a>

## Chaos::TTetrahedron::Outside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 229 · function

```
bool Chaos::TTetrahedron::Outside(const TArray<TTriangle<T>> & Tris,const TVec3<T> & Location,const T HalfThickness=0)
```

AST · строки 229–238

```
231 Вызывает checkSlow(Tris.Num() == 4)
232 Цикл — for (int32 i = 0; i < Tris.Num(); i++)
233   Если (Outside(Tris[i].GetPlane(), Location, HalfThickness))
235     Возвращает true
237 Возвращает false
```

<a id="sym-1412735"></a>

## Chaos::TTetrahedron::RobustInside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 241 · function

```
bool Chaos::TTetrahedron::RobustInside(const TVec3<T> & Location,const T Tolerance=0) const
```

AST · строки 241–249

```
243 Объявляет — T V1 = TripleProduct(Location - X[0], X[1] - X[0], X[2] - X[0]);
244 Объявляет — T V2 = TripleProduct(X[3] - X[0], X[1] - X[0], Location - X[0]);
245 Объявляет — T V3 = TripleProduct(X[3] - X[0], Location - X[0], X[2] - X[0]);
246 Объявляет — T V4 = TripleProduct(X[3] - Location, X[1] - Location, X[2] - Location);
247 Возвращает !(fabs(V1) <= Tolerance || fabs(V2) <= Tolerance || fabs(V3) <= Tolerance || fabs(V4) <= Tolerance || (Sign(V1) != Sign(V2) || Sign(V2) != Sign(V3) || Sign(V3) != Sign(V4)))
```

<a id="sym-1412736"></a>

## Chaos::TTetrahedron::ProjectToSurface

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 253 · function

```
TVec3<T> Chaos::TTetrahedron::ProjectToSurface(const TArray<TTriangle<T>> & Tris,const TVec3<T> & Location) const
```

AST · строки 253–292

```
255 Если (Inside(Tris, Location))
257   Объявляет — int32 Idx = 0;
258   Объявляет — T Dist = TVec3<T>::DotProduct(Tris[0][0] - Location, Tris[0].GetNormal());
259   Объявляет — T DistTemp = TVec3<T>::DotProduct(Tris[1][0] - Location, Tris[1].GetNormal());
260   Если (DistTemp < Dist)
262     Записывает в Idx значение 1
263     Записывает в Dist значение DistTemp
265   Записывает в DistTemp значение TVec3<T>::DotProduct(Tris[2][0] - Location, Tris[2].GetNormal())
266   Если (DistTemp < Dist)
268     Записывает в Idx значение 2
269     Записывает в Dist значение DistTemp
271   Записывает в DistTemp значение TVec3<T>::DotProduct(Tris[3][0] - Location, Tris[3].GetNormal())
272   Если (DistTemp < Dist)
274     Записывает в Idx значение 3
275     Записывает в Dist значение DistTemp
277   Возвращает Location + Dist * Tris[Idx].GetNormal()
279 Иначе
281   Объявляет — TVec3<T> SurfacePoint(Location);
282   Цикл — for (int32 i = 0; i < 4; i++)
284     Если (Tris[i].GetPlane().SignedDistance(SurfacePoint) > static_cast<T>(0.0))
286       Объявляет — const TVec3<T> Norm = Tris[i].GetNormal();
287       Обновляет SurfacePoint операцией -= с TVec3<T>::DotProduct(Location - Tris[i][0], Norm) * Norm
290   Возвращает SurfacePoint
```

<a id="sym-1412737"></a>

## Chaos::TTetrahedron::FindClosestPointAndBary

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 295 · function

```
TVec3<T> Chaos::TTetrahedron::FindClosestPointAndBary(const TVec3<T> & Location,TVec4<T> & OutBary,const T Tolerance=0) const
```

AST · строки 295–380

```
297 Объявляет — const TVec3<T> TetWeights = GetFirstThreeBarycentricCoordinates(Location);
298 Если (TetWeights[0] >= Tolerance && TetWeights[1] >= Tolerance && TetWeights[2] >= Tolerance && TetWeights[0] + TetWeights[1] + TetWeights[2] <= 1 + Tolerance)
301   Записывает в OutBary значение TVec4<T>(TetWeights[0], TetWeights[1], TetWeights[2], static_cast<T>(1.0) - TetWeights[0] - TetWeights[1] - TetWeights[2])
302   Вызывает checkSlow(TVec3<T>::DistSquared(Location, GetPointFromBarycentricCoordinates(OutBary)) < static_cast<T>(UE_SMALL_NUMBER))
303   Возвращает Location
307 Объявляет — const bool IsInverted = GetSignedVolume() <= 0;
308 Объявляет — static const TVec3<int32> InvertedTriangleIndices[4] = { TVec3<int32>(0,1,2), TVec3<int32>(0,3,1), TVec3<int32>(0,2,3), TVec3<int32>(1,3,2) };
315 Объявляет — static const TVec3<int32> NonInvertedTriangleIndices[4] = { TVec3<int32>(0,2,1), TVec3<int32>(0,1,3), TVec3<int32>(0,3,2), TVec3<int32>(1,2,3) };
322 Объявляет — const TVec3<int32>* FaceIndices = IsInverted ? InvertedTriangleIndices : NonInvertedTriangleIndices;
323 Цикл — for (int32 FaceId = 0; FaceId < 4; ++FaceId)
325   Объявляет — const TVec3<int32>& TriIndices = FaceIndices[FaceId];
326   Объявляет — const TTriangle<T> Tri(X[TriIndices[0]], X[TriIndices[1]], X[TriIndices[2]]);
327   Объявляет — const TPlaneConcrete<T, 3> Plane = Tri.GetPlane(0);
328   Объявляет — const T Dist = TVec3<T>::DotProduct(Location - Plane.X(), Plane.Normal());
329   Если (Dist >= 0)
332     Объявляет — const TVec3<T> ClosestPointOnPlane = Location - Dist * Plane.Normal();
333     Объявляет — const TVec2<T> TriBary = ComputeBarycentricInPlane(Tri[0], Tri[1], Tri[2], ClosestPointOnPlane);
334     Если (TriBary[0] >= Tolerance && TriBary[1] >= Tolerance && TriBary[0] + TriBary[1] <= 1 + Tolerance)
336       Записывает в OutBary значение TVec4<T>(static_cast<T>(0.))
337       Записывает в OutBary[TriIndices[1]] значение TriBary[0]
338       Записывает в OutBary[TriIndices[2]] значение TriBary[1]
339       Записывает в OutBary[TriIndices[0]] значение static_cast<T>(1.) - TriBary[0] - TriBary[1]
340       Вызывает checkSlow(TVec3<T>::DistSquared(ClosestPointOnPlane, GetPointFromBarycentricCoordinates(OutBary)) < static_cast<T>(UE_SMALL_NUMBER))
341       Возвращает ClosestPointOnPlane
347 Объявляет — static const TVec2<int32> EdgeIndices[6] = { TVec2<int32>(0,1), TVec2<int32>(0,2), TVec2<int32>(0,3), TVec2<int32>(1,2), TVec2<int32>(1,3), TVec2<int32>(2,3) };
356 Объявляет — TVec3<T> ClosestEdgePoint = TVec3<T>::ZeroVector;
357 Объявляет — T ClosestEdgeAlpha(0);
358 Объявляет — int32 ClosestEdgeIndex = INDEX_NONE;
359 Объявляет — T ClosestEdgeDistSq = std::numeric_limits<T>::max();
360 Цикл — for (int32 EdgeIndex = 0; EdgeIndex < 6; ++EdgeIndex)
362   Объявляет — T Alpha;
363   Объявляет — const TVec3<T> ClosestPoint = FindClosestPointAndAlphaOnLineSegment(X[EdgeIndices[EdgeIndex][0]], X[EdgeIndices[EdgeIndex][1]], Location, Alpha);
364   Объявляет — const T DistSq = TVec3<T>::DistSquared(Location, ClosestPoint);
365   Если (DistSq < ClosestEdgeDistSq)
367     Записывает в ClosestEdgeDistSq значение DistSq
368     Записывает в ClosestEdgePoint значение ClosestPoint
369     Записывает в ClosestEdgeAlpha значение Alpha
370     Записывает в ClosestEdgeIndex значение EdgeIndex
373 Вызывает checkSlow(ClosestEdgeIndex != INDEX_NONE)
375 Записывает в OutBary значение TVec4<T>(static_cast<T>(0.))
376 Записывает в OutBary[EdgeIndices[ClosestEdgeIndex][0]] значение static_cast<T>(1.) - ClosestEdgeAlpha
377 Записывает в OutBary[EdgeIndices[ClosestEdgeIndex][1]] значение ClosestEdgeAlpha
378 Вызывает checkSlow(TVec3<T>::DistSquared(ClosestEdgePoint, GetPointFromBarycentricCoordinates(OutBary)) < static_cast<T>(UE_SMALL_NUMBER))
379 Возвращает ClosestEdgePoint
```

<a id="sym-1412738"></a>

## Chaos::TTetrahedron::TripleProduct

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 383 · function

```
T Chaos::TTetrahedron::TripleProduct(const TVec3<T> & U,const TVec3<T> & V,const TVec3<T> & W)
```

AST · строки 383–386

```
385 Возвращает TVec3<T>::DotProduct(U, TVec3<T>::CrossProduct(V, W))
```

<a id="sym-1412739"></a>

## Chaos::TTetrahedron::Sign

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 388 · function

```
int32 Chaos::TTetrahedron::Sign(const T Value)
```

AST · строки 388–391

```
390 Возвращает Value < static_cast<T>(0) ? -1 : 1
```

<a id="sym-1412740"></a>

## Chaos::TTetrahedron::Inside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 393 · function

```
bool Chaos::TTetrahedron::Inside(const TPlane<T,3> & Plane,const TVec3<T> & Location,const T HalfThickness=0)
```

AST · строки 393–396

```
395 Возвращает Plane.SignedDistance(Location) <= -HalfThickness
```

<a id="sym-1412741"></a>

## Chaos::TTetrahedron::Outside

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 398 · function

```
bool Chaos::TTetrahedron::Outside(const TPlane<T,3> & Plane,const TVec3<T> & Location,const T HalfThickness=0)
```

AST · строки 398–401

```
400 Возвращает !Inside(Plane, Location, -HalfThickness)
```

<a id="sym-1412742"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Tetrahedron.h, строка 411 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TTetrahedron<T> & Value)
```

Границы Ctags · строки 411–415

```
413 Операция — Ar << Value.X[0] << Value.X[1] << Value.X[2] << Value.X[3]
414 Возвращает Ar
```

<a id="sym-1412743"></a>

## Chaos::FTrackedGeometryManager::Get

Source/Runtime/Experimental/Chaos/Public/Chaos/TrackedGeometryManager.h, строка 16 · prototype

```
FTrackedGeometryManager & Chaos::FTrackedGeometryManager::Get()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398576)

<a id="sym-1412744"></a>

## Chaos::FTrackedGeometryManager::DumpMemoryUsage

Source/Runtime/Experimental/Chaos/Public/Chaos/TrackedGeometryManager.h, строка 19 · prototype

```
void Chaos::FTrackedGeometryManager::DumpMemoryUsage(FOutputDevice * Ar) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398577)

<a id="sym-1412745"></a>

## Chaos::FTrackedGeometryManager::DumpMemoryUsage

Source/Runtime/Experimental/Chaos/Public/Chaos/TrackedGeometryManager.h, строка 20 · prototype

```
void Chaos::FTrackedGeometryManager::DumpMemoryUsage(const TCHAR * Cmd,FOutputDevice * Ar) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398578)

<a id="sym-1412746"></a>

## Chaos::FTrackedGeometryManager::AddGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/TrackedGeometryManager.h, строка 29 · prototype

```
void Chaos::FTrackedGeometryManager::AddGeometry(TSerializablePtr<FImplicitObject> Geometry,const FString & DebugInfo)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398580)

Комментарий исходника

```
These are private because of various threading considerations. ImplicitObject does the cleanup because it needs extra information
```

<a id="sym-1412747"></a>

## Chaos::FTrackedGeometryManager::RemoveGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/TrackedGeometryManager.h, строка 31 · prototype

```
void Chaos::FTrackedGeometryManager::RemoveGeometry(const FImplicitObject * Geometry)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398581)

<a id="sym-1412748"></a>

## Chaos::ToBarycentric

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 25 · function

```
TVec3<RealType> Chaos::ToBarycentric(const TVec3<RealType> & Point,const TVec3<RealType> & V0,const TVec3<RealType> & V1,const TVec3<RealType> & V2)
```

AST · строки 25–76

```
27 Объявляет — const TVec3<RealType> V02 = V0 - V2;
28 Объявляет — const TVec3<RealType> V12 = V1 - V2;
29 Объявляет — const TVec3<RealType> PV2 = Point - V2;
30 Объявляет — const RealType M00 = V02.Dot(V02);
31 Объявляет — const RealType M01 = V02.Dot(V12);
32 Объявляет — const RealType M11 = V12.Dot(V12);
33 Объявляет — const RealType R0 = V02.Dot(PV2);
34 Объявляет — const RealType R1 = V12.Dot(PV2);
35 Объявляет — const RealType Det = M00 * M11 - M01 * M01;
36 Объявляет — RealType Bary1, Bary2, Bary3;
37 Если (Det > UE_SMALL_NUMBER)
40   Объявляет — const RealType InvDet = RealType(1) / Det;
41   Записывает в Bary1 значение (M11 * R0 - M01 * R1) * InvDet
42   Записывает в Bary2 значение (M00 * R1 - M01 * R0) * InvDet
43   Записывает в Bary3 значение RealType(1) - Bary1 - Bary2
45 Иначе
47   Объявляет — const bool bHaveLine02 = (M00 > UE_SMALL_NUMBER);
48   Объявляет — const bool bHaveLine12 = (M11 > UE_SMALL_NUMBER);
49   Объявляет — const bool bInsideLine02 = ((M00 > UE_SMALL_NUMBER) && (R0 >= 0) && (R0 <= M00));
50   Объявляет — const bool bInsideLine12 = ((M11 > UE_SMALL_NUMBER) && (R1 >= 0) && (R1 <= M11));
51   Если (bInsideLine02 || (bHaveLine02 && !bInsideLine12))
54     Объявляет — const RealType Alpha02 = R0 / M00;
55     Записывает в Bary1 значение Alpha02
56     Записывает в Bary2 значение RealType(0)
57     Записывает в Bary3 значение RealType(1) - Alpha02
59   Иначе
59     Если (bHaveLine12)
62       Объявляет — const RealType Alpha12 = R1 / M11;
63       Записывает в Bary1 значение RealType(0)
64       Записывает в Bary2 значение Alpha12
65       Записывает в Bary3 значение RealType(1) - Alpha12
67     Иначе
70       Записывает в Bary1 значение RealType(1)
71       Записывает в Bary2 значение RealType(0)
72       Записывает в Bary3 значение RealType(0)
75 Возвращает TVec3<RealType>(Bary1, Bary2, Bary3)
```

<a id="sym-1412749"></a>

## Chaos::FromBarycentric

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 83 · function

```
TVec3<RealType> Chaos::FromBarycentric(const TVec3<RealType> & Barycentric,const TVec3<RealType> & V0,const TVec3<RealType> & V1,const TVec3<RealType> & V2)
```

AST · строки 83–86

```
85 Возвращает Barycentric.X * V0 + Barycentric.Y * V1 + Barycentric.Z * V2
```

<a id="sym-1412750"></a>

## Chaos::TTriangle::TTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 93 · function

```
Chaos::TTriangle::TTriangle()
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-1412751"></a>

## Chaos::TTriangle::TTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 97 · function

```
Chaos::TTriangle::TTriangle(const TVec3<T> & InA,const TVec3<T> & InB,const TVec3<T> & InC)
```

AST · строки 97–100

```
98 Инициализирует — : ABC{ InA, InB, InC }
99 Пустое тело функции.
```

<a id="sym-1412752"></a>

## Chaos::TTriangle::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 102 · function

```
TVec3<T> & Chaos::TTriangle::operator [](uint32 InIndex)
```

Границы Ctags · строки 102–106

```
104 Вызывает checkSlow(InIndex < 3)
105 Возвращает ABC[InIndex]
```

<a id="sym-1412753"></a>

## Chaos::TTriangle::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 108 · function

```
const TVec3<T> & Chaos::TTriangle::operator [](uint32 InIndex) const
```

Границы Ctags · строки 108–112

```
110 Вызывает checkSlow(InIndex < 3)
111 Возвращает ABC[InIndex]
```

<a id="sym-1412754"></a>

## Chaos::TTriangle::GetVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 114 · function

```
const TVec3<T> & Chaos::TTriangle::GetVertex(const int32 InIndex) const
```

Границы Ctags · строки 114–118

```
116 Вызывает checkSlow(InIndex < 3)
117 Возвращает ABC[InIndex]
```

<a id="sym-1412755"></a>

## Chaos::TTriangle::GetNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 120 · function

```
TVec3<T> Chaos::TTriangle::GetNormal() const
```

AST · строки 120–123

```
122 Возвращает TVec3<T>::CrossProduct(ABC[1] - ABC[0], ABC[2] - ABC[0]).GetSafeNormal()
```

<a id="sym-1412756"></a>

## Chaos::TTriangle::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 125 · function

```
TPlane<T,3> Chaos::TTriangle::GetPlane() const
```

AST · строки 125–128

```
127 Возвращает TPlane<T, 3>(ABC[0], GetNormal())
```

<a id="sym-1412757"></a>

## Chaos::TTriangle::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 132 · function

```
TPlaneConcrete<T,3> Chaos::TTriangle::GetPlane(int32 FaceIndex) const
```

AST · строки 132–135

```
134 Возвращает TPlaneConcrete <T, 3> (ABC[0], GetNormal())
```

<a id="sym-1412758"></a>

## Chaos::TTriangle::GetPlaneNX

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 137 · function

```
void Chaos::TTriangle::GetPlaneNX(const int32 FaceIndex,TVec3<T> & OutN,TVec3<T> & OutX) const
```

AST · строки 137–141

```
139 Записывает в OutN значение GetNormal()
140 Записывает в OutX значение ABC[0]
```

<a id="sym-1412759"></a>

## Chaos::TTriangle::GetCentroid

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 143 · function

```
TVec3<T> Chaos::TTriangle::GetCentroid() const
```

AST · строки 143–146

```
145 Возвращает (GetVertex(0) + GetVertex(1) + GetVertex(2)) / T(3.0)
```

<a id="sym-1412760"></a>

## Chaos::TTriangle::GetClosestEdge

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 150 · function

```
TVec3<T> Chaos::TTriangle::GetClosestEdge(int32 PlaneIndexHint,const TVec3<T> & Position,TVec3<T> & OutEdgePos0,TVec3<T> & OutEdgePos1) const
```

AST · строки 150–177

```
152 Объявляет — TVec3<T> ClosestEdgePosition = TVec3<T>(0);
153 Объявляет — T ClosestDistanceSq = TNumericLimits<T>::Max();
155 Объявляет — int32 PlaneVerticesNum = 3;
157 Объявляет — TVec3<T> P0 = ABC[2];
158 Цикл — for (int32 PlaneVertexIndex = 0; PlaneVertexIndex < PlaneVerticesNum; ++PlaneVertexIndex)
160   Объявляет — const TVector<T, 3>& P1 = GetVertex(PlaneVertexIndex);
162   Объявляет — const TVec3<T> EdgePosition = FMath::ClosestPointOnLine(P0, P1, Position);
163   Объявляет — const T EdgeDistanceSq = (EdgePosition - Position).SizeSquared();
165   Если (EdgeDistanceSq < ClosestDistanceSq)
167     Записывает в ClosestDistanceSq значение EdgeDistanceSq
168     Записывает в ClosestEdgePosition значение EdgePosition
169     Записывает в OutEdgePos0 значение P0
170     Записывает в OutEdgePos1 значение P1
173   Записывает в P0 значение P1
176 Возвращает ClosestEdgePosition
```

<a id="sym-1412761"></a>

## Chaos::TTriangle::GetClosestEdgePosition

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 181 · function

```
TVec3<T> Chaos::TTriangle::GetClosestEdgePosition(int32 PlaneIndexHint,const TVec3<T> & Position) const
```

AST · строки 181–185

```
183 Объявляет — TVec3<T> Unused0, Unused1;
184 Возвращает GetClosestEdge(PlaneIndexHint, Position, Unused0, Unused1)
```

<a id="sym-1412762"></a>

## Chaos::TTriangle::NumPlaneVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 190 · function

```
int32 Chaos::TTriangle::NumPlaneVertices(int32 PlaneIndex) const
```

AST · строки 190–193

```
192 Возвращает 3
```

<a id="sym-1412763"></a>

## Chaos::TTriangle::ReverseWinding

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 196 · function

```
FTriangle & Chaos::TTriangle::ReverseWinding()
```

Границы Ctags · строки 196–200

```
198 Вызывает Swap(ABC[1], ABC[2])
199 Возвращает *this
```

<a id="sym-1412764"></a>

## Chaos::TTriangle::GetWindingOrder

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 204 · function

```
T Chaos::TTriangle::GetWindingOrder() const
```

AST · строки 204–207

```
206 Возвращает 1.0f
```

<a id="sym-1412765"></a>

## Chaos::TTriangle::FindVertexPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 211 · function

```
int32 Chaos::TTriangle::FindVertexPlanes(int32 VertexIndex,int32 * OutVertexPlanes,int32 MaxVertexPlanes) const
```

AST · строки 211–218

```
213 Если (MaxVertexPlanes > 0)
215   Записывает в OutVertexPlanes[0] значение 0
217 Возвращает 1
```

<a id="sym-1412766"></a>

## Chaos::TTriangle::GetVertexPlanes3

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 222 · function

```
int32 Chaos::TTriangle::GetVertexPlanes3(int32 VertexIndex,int32 & PlaneIndex0,int32 & PlaneIndex1,int32 & PlaneIndex2) const
```

AST · строки 222–226

```
224 Записывает в PlaneIndex0 значение 0
225 Возвращает 1
```

<a id="sym-1412767"></a>

## Chaos::TTriangle::GetMostOpposingPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 229 · function

```
int32 Chaos::TTriangle::GetMostOpposingPlane(const TVec3<T> & Normal) const
```

AST · строки 229–232

```
231 Возвращает 0
```

<a id="sym-1412768"></a>

## Chaos::TTriangle::GetPlaneVertex

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 236 · function

```
int32 Chaos::TTriangle::GetPlaneVertex(int32 PlaneIndex,int32 PlaneVertexIndex) const
```

AST · строки 236–239

```
238 Возвращает PlaneVertexIndex
```

<a id="sym-1412769"></a>

## Chaos::TTriangle::NumPlanes

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 243 · function

```
int32 Chaos::TTriangle::NumPlanes() const
```

AST · строки 243–243

```
243 Возвращает 1
```

<a id="sym-1412770"></a>

## Chaos::TTriangle::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 245 · function

```
T Chaos::TTriangle::PhiWithNormal(const TVec3<T> & InSamplePoint,TVec3<T> & OutNormal) const
```

AST · строки 245–250

```
247 Записывает в OutNormal значение GetNormal()
248 Объявляет — TVec3<T> ClosestPoint = FindClosestPointOnTriangle(GetPlane(), ABC[0], ABC[1], ABC[2], InSamplePoint);
249 Возвращает TVec3<T>::DotProduct((InSamplePoint - ClosestPoint), OutNormal)
```

<a id="sym-1412771"></a>

## Chaos::TTriangle::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 252 · function

```
TVec3<T> Chaos::TTriangle::Support(const TVec3<T> & Direction,const T Thickness,int32 & VertexIndex) const
```

AST · строки 252–282

```
254 Объявляет — const T DotA = TVec3<T>::DotProduct(ABC[0], Direction);
255 Объявляет — const T DotB = TVec3<T>::DotProduct(ABC[1], Direction);
256 Объявляет — const T DotC = TVec3<T>::DotProduct(ABC[2], Direction);
258 Если (DotA >= DotB && DotA >= DotC)
260   Записывает в VertexIndex значение 0
261   Если (Thickness != 0)
263     Возвращает ABC[0] + Direction.GetUnsafeNormal() * Thickness
265   Возвращает ABC[0]
267 Иначе
267   Если (DotB >= DotA && DotB >= DotC)
269     Записывает в VertexIndex значение 1
270     Если (Thickness != 0)
272       Возвращает ABC[1] + Direction.GetUnsafeNormal() * Thickness
274     Возвращает ABC[1]
276 Записывает в VertexIndex значение 2
277 Если (Thickness != 0)
279   Возвращает ABC[2] + Direction.GetUnsafeNormal() * Thickness
281 Возвращает ABC[2]
```

<a id="sym-1412772"></a>

## Chaos::TTriangle::SupportCore

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 284 · function

```
TVec3<T> Chaos::TTriangle::SupportCore(const TVec3<T> & Direction,const T InMargin,T * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 284–303

```
287 Объявляет — const T DotA = TVec3<T>::DotProduct(ABC[0], Direction);
288 Объявляет — const T DotB = TVec3<T>::DotProduct(ABC[1], Direction);
289 Объявляет — const T DotC = TVec3<T>::DotProduct(ABC[2], Direction);
291 Если (DotA >= DotB && DotA >= DotC)
293   Записывает в VertexIndex значение 0
294   Возвращает ABC[0]
296 Иначе
296   Если (DotB >= DotA && DotB >= DotC)
298     Записывает в VertexIndex значение 1
299     Возвращает ABC[1]
301 Записывает в VertexIndex значение 2
302 Возвращает ABC[2]
```

<a id="sym-1412773"></a>

## Chaos::TTriangle::SupportCoreScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 305 · function

```
TVec3<T> Chaos::TTriangle::SupportCoreScaled(const TVec3<T> & Direction,T InMargin,const TVec3<T> & Scale,T * OutSupportDelta,int32 & VertexIndex) const
```

AST · строки 305–309

```
308 Возвращает SupportCore(Direction * Scale, 0.0f, OutSupportDelta, VertexIndex) * Scale
```

<a id="sym-1412774"></a>

## Chaos::TTriangle::GetMargin

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 311 · function

```
T Chaos::TTriangle::GetMargin() const
```

AST · строки 311–311

```
311 Возвращает 0
```

<a id="sym-1412775"></a>

## Chaos::TTriangle::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 312 · function

```
T Chaos::TTriangle::GetRadius() const
```

AST · строки 312–312

```
312 Возвращает 0
```

<a id="sym-1412776"></a>

## Chaos::TTriangle::GetMarginf

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 313 · function

```
FRealSingle Chaos::TTriangle::GetMarginf() const
```

AST · строки 313–313

```
313 Возвращает 0.0f
```

<a id="sym-1412777"></a>

## Chaos::TTriangle::GetRadiusf

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 314 · function

```
FRealSingle Chaos::TTriangle::GetRadiusf() const
```

AST · строки 314–314

```
314 Возвращает 0.0f
```

<a id="sym-1412778"></a>

## Chaos::TTriangle::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 316 · function

```
bool Chaos::TTriangle::Raycast(const TVec3<T> & StartPoint,const TVec3<T> & Dir,const T Length,const T Thickness,T & OutTime,TVec3<T> & OutPosition,TVec3<T> & OutNormal,int32 & OutFaceIndex) const
```

AST · строки 316–325

```
319 Записывает в OutFaceIndex значение INDEX_NONE
322 Объявляет — const FRigidTransform3 StartTM(StartPoint, FRotation3::FromIdentity());
323 Объявляет — const TSphere<T, 3> Sphere(TVec3<T>(0), Thickness);
324 Возвращает GJKRaycast(*this, Sphere, StartTM, Dir, Length, OutTime, OutPosition, OutNormal)
```

<a id="sym-1412779"></a>

## Chaos::TTriangle::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 327 · function

```
bool Chaos::TTriangle::Overlap(const TVec3<T> & Point,const T Thickness) const
```

AST · строки 327–332

```
329 Объявляет — const TVec3<T> ClosestPoint = FindClosestPointOnTriangle(GetPlane(), ABC[0], ABC[1], ABC[2], Point);
330 Объявляет — const T AdjustedThickness = FMath::Max(Thickness, UE_KINDA_SMALL_NUMBER);
331 Возвращает (Point - ClosestPoint).SizeSquared() <= (AdjustedThickness * AdjustedThickness)
```

<a id="sym-1412780"></a>

## Chaos::TTriangle::IsConvex

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 334 · function

```
bool Chaos::TTriangle::IsConvex() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 334–337

```
336 Возвращает true
```

<a id="sym-1412781"></a>

## Chaos::TTriangle::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 339 · function

```
FString Chaos::TTriangle::ToString() const
```

AST · строки 339–342

```
341 Возвращает FString::Printf(TEXT("Triangle: A: [%f, %f, %f], B: [%f, %f, %f], C: [%f, %f, %f]"), GetVertex(0).X, GetVertex(0).Y, GetVertex(0).Z, GetVertex(1).X, GetVertex(1).Y, GetVertex(1).Z, GetVertex(2).X, GetVertex(2).Y, GetVertex(2).Z)
```

<a id="sym-1412782"></a>

## Chaos::TTriangle::LineIntersection

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 349 · prototype

```
bool Chaos::TTriangle::LineIntersection(const TVec3<T> & StartPoint,const TVec3<T> & EndPoint,TVector<T,2> & OutBary,T & OutTime) const
```

[Разбор связанной реализации](symbols-1413.md#sym-1412786)

<a id="sym-1412783"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 361 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,TTriangle<T> & Value)
```

Границы Ctags · строки 361–365

```
363 Операция — Ar << Value.ABC[0] << Value.ABC[1] << Value.ABC[2]
364 Возвращает Ar
```

<a id="sym-1412784"></a>

## Chaos::RayTriangleIntersectionAndBary

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 375 · function

```
bool Chaos::RayTriangleIntersectionAndBary(const TVec3<T> & RayStart,const TVec3<T> & RayDir,T RayLength,const TVec3<T> & A,const TVec3<T> & B,const TVec3<T> & C,T & OutT,TVec2<T> & OutBary,TVec3<T> & OutN)
```

AST · строки 375–419

```
378 Объявляет — const TVec3<T> AB = B - A;
379 Объявляет — const TVec3<T> AC = C - A;
380 Объявляет — const TVec3<T> Normal = TVec3<T>::CrossProduct(AB, AC);
381 Объявляет — const TVec3<T> NegRayDir = -RayDir;
383 Объявляет — const T Den = TVec3<T>::DotProduct(NegRayDir, Normal);
384 Если (FMath::Abs(Den) < ToleranceProvider::ParallelTolerance)
387   Возвращает false
390 Объявляет — const T InvDen = (T)1 / Den;
393 Объявляет — const TVec3<T> RayToA = RayStart - A;
394 Объявляет — const T Time = TVec3<T>::DotProduct(RayToA, Normal) * InvDen;
395 Если (Time < (T)0 || Time > RayLength)
397   Возвращает false
401 Объявляет — const TVec3<T> RayToACrossNegDir = FVec3::CrossProduct(NegRayDir, RayToA);
402 Объявляет — const T UU = TVec3<T>::DotProduct(AC, RayToACrossNegDir) * InvDen;
403 Если (UU < -ToleranceProvider::BaryTolerance || UU >(1 + ToleranceProvider::BaryTolerance))
405   Возвращает false
407 Объявляет — const T VV = -TVec3<T>::DotProduct(AB, RayToACrossNegDir) * InvDen;
408 Если (VV < -ToleranceProvider::BaryTolerance || (VV + UU) >(1 + ToleranceProvider::BaryTolerance))
410   Возвращает false
414 Записывает в OutT значение Time
415 Записывает в OutBary значение { UU, VV }
416 Записывает в OutN значение Normal.GetSafeNormal()
417 Обновляет OutN операцией *= с FMath::Sign(Den)
418 Возвращает true
```

<a id="sym-1412785"></a>

## Chaos::RayTriangleIntersection

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 427 · function

```
bool Chaos::RayTriangleIntersection(const TVec3<T> & RayStart,const TVec3<T> & RayDir,T RayLength,const TVec3<T> & A,const TVec3<T> & B,const TVec3<T> & C,T & OutT,TVec3<T> & OutN)
```

AST · строки 427–435

```
433 Объявляет — TVec2<T> BaryUnused;
434 Возвращает RayTriangleIntersectionAndBary(RayStart, RayDir, RayLength, A, B, C, OutT, BaryUnused, OutN)
```

<a id="sym-1412786"></a>

## Chaos::TTriangle::LineIntersection

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 438 · function

```
bool Chaos::TTriangle::LineIntersection(const TVec3<T> & StartPoint,const TVec3<T> & EndPoint,TVector<T,2> & OutBary,T & OutTime) const
```

AST · строки 438–459

```
440 Объявляет — const TVec3<T> StartToEnd = EndPoint - StartPoint;
441 Объявляет — const T SegmentLenSq = StartToEnd.SizeSquared();
442 Если (SegmentLenSq < UE_SMALL_NUMBER)
444   Возвращает false
446 Объявляет — const T SegmentLen = FMath::Sqrt(SegmentLenSq);
447 Объявляет — const T OneOverSegmentLen = (T)1 / SegmentLen;
448 Объявляет — const TVec3<T> Ray = StartToEnd * OneOverSegmentLen;
450 Объявляет — TVec3<T> NormalUnused;
451 Если (RayTriangleIntersectionAndBary<T, FLineIntersectionToleranceProvider>(StartPoint, Ray, SegmentLen, ABC[0], ABC[1], ABC[2], OutTime, OutBary, NormalUnused))
454   Обновляет OutTime операцией *= с OneOverSegmentLen
455   Возвращает true
458 Возвращает false
```

<a id="sym-1412787"></a>

## Chaos::TImplicitTriangle::TImplicitTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 466 · function

```
Chaos::TImplicitTriangle::TImplicitTriangle()
```

AST · строки 466–468

```
467 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Triangle)
468 Пустое тело функции.
```

<a id="sym-1412788"></a>

## Chaos::TImplicitTriangle::TImplicitTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 470 · prototype

```
Chaos::TImplicitTriangle::TImplicitTriangle(const TImplicitTriangle &)
```

Явное объявление · строки 470–470

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412789"></a>

## Chaos::TImplicitTriangle::TImplicitTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 472 · function

```
Chaos::TImplicitTriangle::TImplicitTriangle(TImplicitTriangle && InToSteal)
```

AST · строки 472–474

```
473 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Triangle)
474 Пустое тело функции.
```

<a id="sym-1412790"></a>

## Chaos::TImplicitTriangle::TImplicitTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 476 · function

```
Chaos::TImplicitTriangle::TImplicitTriangle(const TVec3<T> & InA,const TVec3<T> & InB,const TVec3<T> & InC)
```

AST · строки 476–480

```
477 Инициализирует — : FImplicitObject(EImplicitObject::IsConvex | EImplicitObject::HasBoundingBox, ImplicitObjectType::Triangle) , Tri(InA, InB, InC)
479 Пустое тело функции.
```

<a id="sym-1412791"></a>

## Chaos::TImplicitTriangle::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 482 · function

```
TVec3<T> & Chaos::TImplicitTriangle::operator [](uint32 InIndex)
```

Возвращает результат индексирования Tri значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Tri.

Границы Ctags · строки 482–485

```
484 Возвращает Tri[InIndex]
```

<a id="sym-1412792"></a>

## Chaos::TImplicitTriangle::operator []

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 487 · function

```
const TVec3<T> & Chaos::TImplicitTriangle::operator [](uint32 InIndex) const
```

Возвращает результат индексирования Tri значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Tri.

Границы Ctags · строки 487–490

```
489 Возвращает Tri[InIndex]
```

<a id="sym-1412793"></a>

## Chaos::TImplicitTriangle::GetNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 492 · function

```
TVec3<T> Chaos::TImplicitTriangle::GetNormal() const
```

Возвращает результат Tri.GetNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает Tri.GetNormal()
```

<a id="sym-1412794"></a>

## Chaos::TImplicitTriangle::GetPlane

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 497 · function

```
TPlane<T,3> Chaos::TImplicitTriangle::GetPlane() const
```

Возвращает результат Tri.GetPlane без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает Tri.GetPlane()
```

<a id="sym-1412795"></a>

## Chaos::TImplicitTriangle::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 502 · function

```
EImplicitObjectType Chaos::TImplicitTriangle::StaticType()
```

AST · строки 502–505

```
504 Возвращает ImplicitObjectType::Triangle
```

<a id="sym-1412796"></a>

## Chaos::TImplicitTriangle::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 507 · function

```
T Chaos::TImplicitTriangle::PhiWithNormal(const TVec3<T> & InSamplePoint,TVec3<T> & OutNormal) const
```

Возвращает результат Tri.PhiWithNormal с аргументами InSamplePoint, OutNormal. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает Tri.PhiWithNormal(InSamplePoint, OutNormal)
```

<a id="sym-1412797"></a>

## Chaos::TImplicitTriangle::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 512 · function

```
const class TAABB Chaos::TImplicitTriangle::BoundingBox() const
```

AST · строки 512–519

```
514 Объявляет — TAABB<T, 3> Bounds(Tri[0], Tri[0]);
515 Вызывает Bounds.GrowToInclude(Tri[1])
516 Вызывает Bounds.GrowToInclude(Tri[2])
518 Возвращает Bounds
```

<a id="sym-1412798"></a>

## Chaos::TImplicitTriangle::Support

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 521 · function

```
TVec3<T> Chaos::TImplicitTriangle::Support(const TVec3<T> & Direction,const T Thickness,int32 & VertexIndex) const
```

Возвращает результат Tri.Support с аргументами Direction, Thickness, VertexIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает Tri.Support(Direction, Thickness, VertexIndex)
```

<a id="sym-1412799"></a>

## Chaos::TImplicitTriangle::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 526 · function

```
bool Chaos::TImplicitTriangle::Raycast(const TVec3<T> & StartPoint,const TVec3<T> & Dir,const T Length,const T Thickness,T & OutTime,TVec3<T> & OutPosition,TVec3<T> & OutNormal,int32 & OutFaceIndex) const
```

Возвращает результат Tri.Raycast с аргументами StartPoint, Dir, Length, Thickness, OutTime, OutPosition, OutNormal, OutFaceIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 526–529

```
528 Возвращает Tri.Raycast(StartPoint, Dir, Length, Thickness, OutTime, OutPosition, OutNormal, OutFaceIndex)
```

<a id="sym-1412800"></a>

## Chaos::TImplicitTriangle::FindGeometryOpposingNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 531 · function

```
TVec3<T> Chaos::TImplicitTriangle::FindGeometryOpposingNormal(const TVec3<T> & DenormDir,int32 FaceIndex,const TVec3<T> & OriginalNormal) const
```

Возвращает результат Tri.GetNormal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 531–534

```
533 Возвращает Tri.GetNormal()
```

<a id="sym-1412801"></a>

## Chaos::TImplicitTriangle::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 536 · function

```
bool Chaos::TImplicitTriangle::Overlap(const TVec3<T> & Point,const T Thickness) const
```

Возвращает результат Tri.Overlap с аргументами Point, Thickness. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает Tri.Overlap(Point, Thickness)
```

<a id="sym-1412802"></a>

## Chaos::TImplicitTriangle::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 541 · function

```
FString Chaos::TImplicitTriangle::ToString() const
```

AST · строки 541–544

```
543 Возвращает FString::Printf(TEXT("Triangle: A: [%f, %f, %f], B: [%f, %f, %f], C: [%f, %f, %f]"), Tri[0].X, Tri[0].Y, Tri[0].Z, Tri[1].X, Tri[1].Y, Tri[1].Z, Tri[2].X, Tri[2].Y, Tri[2].Z)
```

<a id="sym-1412803"></a>

## Chaos::TImplicitTriangle::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 546 · function

```
void Chaos::TImplicitTriangle::Serialize(FChaosArchive & Ar)
```

AST · строки 546–549

```
548 Операция — Ar << Tri
```

<a id="sym-1412804"></a>

## Chaos::TImplicitTriangle::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 551 · function

```
uint32 Chaos::TImplicitTriangle::GetTypeHash() const
```

AST · строки 551–554

```
553 Возвращает HashCombine(UE::Math::GetTypeHash(Tri[0]), HashCombine(UE::Math::GetTypeHash(Tri[1]), UE::Math::GetTypeHash(Tri[2])))
```

<a id="sym-1412805"></a>

## Chaos::TImplicitTriangle::GetTypeName

Source/Runtime/Experimental/Chaos/Public/Chaos/Triangle.h, строка 556 · function

```
FName Chaos::TImplicitTriangle::GetTypeName() const
```

Возвращает результат FName с аргументами "Triangle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает FName("Triangle")
```

<a id="sym-1412806"></a>

## Chaos::TTriangleCollisionPoint::TTriangleCollisionPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleCollisionPoint.h, строка 45 · function

```
Chaos::TTriangleCollisionPoint::TTriangleCollisionPoint()
```

AST · строки 45–49

```
46 Инициализирует — : ContactType(EContactType::Invalid) , Phi(TNumericLimits<T>::Max())
48 Пустое тело функции.
```

<a id="sym-1412807"></a>

## Chaos::TTriangleCollisionPoint::IsSet

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleCollisionPoint.h, строка 52 · function

```
bool Chaos::TTriangleCollisionPoint::IsSet() const
```

Результат определяет оператор != для левого операнда ContactType и правого операнда EContactType::Invalid.

AST · строки 52–52

```
52 Возвращает ContactType != EContactType::Invalid
```

<a id="sym-1412808"></a>

## Chaos::FTriangleMesh::FTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 26 · prototype

```
Chaos::FTriangleMesh::FTriangleMesh()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398593)

<a id="sym-1412809"></a>

## Chaos::FTriangleMesh::FTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 27 · prototype

```
Chaos::FTriangleMesh::FTriangleMesh(TArray<TVec3<int32>> && Elements,const int32 StartIdx=0,const int32 EndIdx=-1,const bool CullDegenerateElements=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398594)

<a id="sym-1412810"></a>

## Chaos::FTriangleMesh::FTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 28 · prototype

```
Chaos::FTriangleMesh::FTriangleMesh(const FTriangleMesh & Other)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412811"></a>

## Chaos::FTriangleMesh::FTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 29 · prototype

```
Chaos::FTriangleMesh::FTriangleMesh(FTriangleMesh && Other)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398595)

<a id="sym-1412812"></a>

## Chaos::FTriangleMesh::~FTriangleMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 30 · prototype

```
Chaos::FTriangleMesh::~FTriangleMesh()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398596)

<a id="sym-1412813"></a>

## Chaos::FTriangleMesh::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 38 · prototype

```
void Chaos::FTriangleMesh::Init(TArray<TVec3<int32>> && Elements,const int32 StartIdx=0,const int32 EndIdx=-1,const bool CullDegenerateElements=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398597)

Комментарий исходника

```
Initialize the \c FTriangleMesh.

\p CullDegenerateElements removes faces with degenerate indices, and 
will change the order of \c MElements.
```

<a id="sym-1412814"></a>

## Chaos::FTriangleMesh::Init

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 39 · prototype

```
void Chaos::FTriangleMesh::Init(const TConstArrayView<TVec3<int32>> & Elements,const int32 StartIdx=0,const int32 EndIdx=-1,const bool CullDegenerateElements=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398598)

<a id="sym-1412815"></a>

## Chaos::FTriangleMesh::ResetAuxiliaryStructures

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 41 · prototype

```
void Chaos::FTriangleMesh::ResetAuxiliaryStructures()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398600)

<a id="sym-1412816"></a>

## Chaos::FTriangleMesh::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 43 · prototype

```
void Chaos::FTriangleMesh::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398601)

<a id="sym-1412817"></a>

## Chaos::FTriangleMesh::GetVertexRange

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 51 · prototype

```
TVec2<int32> Chaos::FTriangleMesh::GetVertexRange() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398602)

Комментарий исходника

```
Returns the closed interval of the smallest vertex index used by 
this class, to the largest.

If this mesh is empty, the second index of the range will be negative.
```

<a id="sym-1412818"></a>

## Chaos::FTriangleMesh::GetStartIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 52 · function

```
int32 Chaos::FTriangleMesh::GetStartIndex() const
```

AST · строки 52–55

```
54 Возвращает MStartIdx
```

<a id="sym-1412819"></a>

## Chaos::FTriangleMesh::GetNumIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 56 · function

```
int32 Chaos::FTriangleMesh::GetNumIndices() const
```

AST · строки 56–59

```
58 Возвращает MNumIndices
```

<a id="sym-1412820"></a>

## Chaos::FTriangleMesh::GetVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 62 · prototype

```
TSet<int32> Chaos::FTriangleMesh::GetVertices() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398603)

Комментарий исходника

```
Returns the set of vertices used by triangles.
```

<a id="sym-1412821"></a>

## Chaos::FTriangleMesh::GetVertexSet

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 64 · prototype

```
void Chaos::FTriangleMesh::GetVertexSet(TSet<int32> & VertexSet) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398604)

Комментарий исходника

```
Returns the unique set of vertices used by this triangle mesh.
```

<a id="sym-1412822"></a>

## Chaos::FTriangleMesh::GetVertexSetAsArray

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 67 · prototype

```
void Chaos::FTriangleMesh::GetVertexSetAsArray(TArray<int32> & VertexSet) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398605)

Комментарий исходника

```
Returns the unique set of vertices used by this triangle mesh.
```

<a id="sym-1412823"></a>

## Chaos::FTriangleMesh::ExpandVertexRange

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 75 · function

```
void Chaos::FTriangleMesh::ExpandVertexRange(const int32 StartIdx,const int32 EndIdx)
```

AST · строки 75–83

```
77 Объявляет — const TVec2<int32> CurrRange = GetVertexRange();
78 Если (StartIdx <= CurrRange[0] && EndIdx >= CurrRange[1])
80   Записывает в MStartIdx значение StartIdx
81   Записывает в MNumIndices значение EndIdx - StartIdx + 1
```

<a id="sym-1412824"></a>

## Chaos::FTriangleMesh::GetElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 85 · function

```
const TArray<TVec3<int32>> & Chaos::FTriangleMesh::GetElements() const
```

Границы Ctags · строки 85–85

```
85 Возвращает MElements
```

<a id="sym-1412825"></a>

## Chaos::FTriangleMesh::GetElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 96 · function

```
TArray<TVec3<int32>> Chaos::FTriangleMesh::GetElements()
```

Возвращает результат MoveTemp с аргументами MElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–96

```
96 Возвращает MoveTemp(MElements)
```

<a id="sym-1412826"></a>

## Chaos::FTriangleMesh::GetSurfaceElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 98 · function

```
const TArray<TVec3<int32>> & Chaos::FTriangleMesh::GetSurfaceElements() const
```

Границы Ctags · строки 98–98

```
98 Возвращает MElements
```

<a id="sym-1412827"></a>

## Chaos::FTriangleMesh::GetSurfaceElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 109 · function

```
TArray<TVec3<int32>> Chaos::FTriangleMesh::GetSurfaceElements()
```

Возвращает результат MoveTemp с аргументами MElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–109

```
109 Возвращает MoveTemp(MElements)
```

<a id="sym-1412828"></a>

## Chaos::FTriangleMesh::GetNumElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 111 · function

```
int32 Chaos::FTriangleMesh::GetNumElements() const
```

Возвращает результат MElements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает MElements.Num()
```

<a id="sym-1412829"></a>

## Chaos::FTriangleMesh::GetPointToNeighborsMap

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 113 · prototype

```
const TMap<int32,TSet<int32>> & Chaos::FTriangleMesh::GetPointToNeighborsMap() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398606)

<a id="sym-1412830"></a>

## Chaos::FTriangleMesh::GetNeighbors

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 114 · function

```
const TSet<int32> & Chaos::FTriangleMesh::GetNeighbors(const int32 Element) const
```

Границы Ctags · строки 114–114

```
114 Возвращает GetPointToNeighborsMap()[Element]
```

<a id="sym-1412831"></a>

## Chaos::FTriangleMesh::GetPointToTriangleMap

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 116 · prototype

```
TConstArrayView<TArray<int32>> Chaos::FTriangleMesh::GetPointToTriangleMap() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398607)

<a id="sym-1412832"></a>

## Chaos::FTriangleMesh::GetCoincidentTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 117 · function

```
const TArray<int32> & Chaos::FTriangleMesh::GetCoincidentTriangles(const int32 Element) const
```

Границы Ctags · строки 117–117

```
117 Возвращает GetPointToTriangleMap()[Element]
```

<a id="sym-1412833"></a>

## Chaos::FTriangleMesh::GetNRing

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 119 · function

```
TSet<int32> Chaos::FTriangleMesh::GetNRing(const int32 Element,const int32 N) const
```

AST · строки 119–154

```
121 Объявляет — TSet<int32> Neighbors;
122 Объявляет — TSet<int32> LevelNeighbors, PrevLevelNeighbors;
123 Записывает в PrevLevelNeighbors значение GetNeighbors(Element)
124 Перебор — for (auto SubElement : PrevLevelNeighbors)
126   Вызывает check(SubElement != Element)
127   Вызывает Neighbors.Add(SubElement)
129 Цикл — for (int32 i = 1; i < N; ++i)
131   Перебор — for (auto SubElement : PrevLevelNeighbors)
133     Объявляет — const auto& SubNeighbors = GetNeighbors(SubElement);
134     Перебор — for (auto SubSubElement : SubNeighbors)
136       Если (!Neighbors.Contains(SubSubElement) && SubSubElement != Element)
138         Вызывает LevelNeighbors.Add(SubSubElement)
142   Записывает в PrevLevelNeighbors значение LevelNeighbors
143   Вызывает LevelNeighbors.Reset()
144   Перебор — for (auto SubElement : PrevLevelNeighbors)
146     Если (!Neighbors.Contains(SubElement))
148       Вызывает check(SubElement != Element)
149       Вызывает Neighbors.Add(SubElement)
153 Возвращает Neighbors
```

<a id="sym-1412834"></a>

## Chaos::FTriangleMesh::GetUniqueAdjacentPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 157 · prototype

```
TArray<Chaos::TVec2<int32>> Chaos::FTriangleMesh::GetUniqueAdjacentPoints() const
```

Комментарий исходника

```
Return the array of all cross segment indices for all pairs of adjacent triangles.
```

<a id="sym-1412835"></a>

## Chaos::FTriangleMesh::GetUniqueAdjacentElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 159 · prototype

```
TArray<Chaos::TVec4<int32>> Chaos::FTriangleMesh::GetUniqueAdjacentElements() const
```

Комментарий исходника

```
Return the array of bending element indices {i0, i1, i2, i3}, with {i0, i1} the segment indices and {i2, i3} the cross segment indices.
```

<a id="sym-1412836"></a>

## Chaos::FTriangleMesh::GetFaceNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 165 · prototype

```
TArray<TVec3<T>> Chaos::FTriangleMesh::GetFaceNormals(const TConstArrayView<TVec3<T>> & Points,const bool ReturnEmptyOnError=true) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398615)

Комментарий исходника

```
The GetFaceNormals functions assume Counter Clockwise triangle windings in a Left Handed coordinate system
If this is not the case the returned face normals may be inverted
```

<a id="sym-1412837"></a>

## Chaos::FTriangleMesh::GetFaceNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 167 · prototype

```
void Chaos::FTriangleMesh::GetFaceNormals(TArray<TVec3<T>> & Normals,const TConstArrayView<TVec3<T>> & Points,const bool ReturnEmptyOnError=true) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398612)

<a id="sym-1412838"></a>

## Chaos::FTriangleMesh::GetFaceNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 168 · function

```
TArray<FVec3> Chaos::FTriangleMesh::GetFaceNormals(const FParticles & InParticles,const bool ReturnEmptyOnError=true) const
```

AST · строки 168–169

```
169 Возвращает GetFaceNormals(TConstArrayView<FVec3>(InParticles.X()), ReturnEmptyOnError)
```

<a id="sym-1412839"></a>

## Chaos::FTriangleMesh::GetPointNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 171 · prototype

```
TArray<FVec3> Chaos::FTriangleMesh::GetPointNormals(const TConstArrayView<FVec3> & points,const bool ReturnEmptyOnError=true,const bool bUseGlobalArray=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398618)

<a id="sym-1412840"></a>

## Chaos::FTriangleMesh::GetPointNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 172 · function

```
TArray<FVec3> Chaos::FTriangleMesh::GetPointNormals(const FParticles & InParticles,const bool ReturnEmptyOnError=true)
```

AST · строки 172–173

```
173 Возвращает GetPointNormals(TConstArrayView<FVec3>(InParticles.X()), ReturnEmptyOnError)
```

<a id="sym-1412841"></a>

## Chaos::FTriangleMesh::GetPointNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 175 · prototype

```
void Chaos::FTriangleMesh::GetPointNormals(TArrayView<FVec3> PointNormals,const TConstArrayView<FVec3> & FaceNormals,const bool bUseGlobalArray)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398619)

<a id="sym-1412842"></a>

## Chaos::FTriangleMesh::GetPointNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 182 · prototype

```
void Chaos::FTriangleMesh::GetPointNormals(TArrayView<TVec3<T>> PointNormals,const TConstArrayView<TVec3<T>> & FaceNormals,const bool bUseGlobalArray) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398620)

Комментарий исходника

```
\brief Get per-point normals. 
This const version of this function requires \c GetPointToTriangleMap() 
to be called prior to invoking this function. 
@param bUseGlobalArray When true, fill the array from the StartIdx to StartIdx + NumIndices - 1 positions, otherwise fill the array from the 0 to NumIndices - 1 positions.
```

<a id="sym-1412843"></a>

## Chaos::FTriangleMesh::GetPointNormals

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 184 · prototype

```
void Chaos::FTriangleMesh::GetPointNormals(TArrayView<TVec3<FRealSingle>> PointNormals,const TConstArrayView<TVec3<FRealSingle>> & FaceNormals,const bool bUseGlobalArray) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1399.md#sym-1398622) · [вариант 2](symbols-1399.md#sym-1398623)

<a id="sym-1412844"></a>

## Chaos::FTriangleMesh::GetConvexHullFromParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 186 · prototype

```
FTriangleMesh Chaos::FTriangleMesh::GetConvexHullFromParticles(const TConstArrayView<FVec3> & points)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398625)

<a id="sym-1412845"></a>

## Chaos::FTriangleMesh::GetConvexHullFromParticles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 188 · function

```
FTriangleMesh Chaos::FTriangleMesh::GetConvexHullFromParticles(const FParticles & InParticles)
```

AST · строки 188–189

```
189 Возвращает GetConvexHullFromParticles(InParticles.X())
```

<a id="sym-1412846"></a>

## Chaos::FTriangleMesh::GetSegmentMesh

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 195 · prototype

```
const FSegmentMesh & Chaos::FTriangleMesh::GetSegmentMesh() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398632)

Комментарий исходника

```
@brief Note that the SegmentMesh is lazily calculated (this method is not threadsafe unless it is known that the SegmentMesh is already up to date)
@ret The connectivity of this mesh represented as a collection of unique segments.
```

<a id="sym-1412847"></a>

## Chaos::FTriangleMesh::GetFaceToEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 200 · prototype

```
const TArray<TVec3<int32>> & Chaos::FTriangleMesh::GetFaceToEdges() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398633)

Комментарий исходника

```
@brief Note that this data is lazily calculated with the SegmentMesh (this method is not threadsafe unless it is known that the SegmentMesh is already up to date)
@ret A map from all face indices, to the indices of their associated edges.
```

<a id="sym-1412848"></a>

## Chaos::FTriangleMesh::GetEdgeToFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 205 · prototype

```
const TArray<TVec2<int32>> & Chaos::FTriangleMesh::GetEdgeToFaces() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398634)

Комментарий исходника

```
@brief Note that this data is lazily calculated with the SegmentMesh (this method is not threadsafe unless it is known that the SegmentMesh is already up to date)
@ret A map from all edge indices, to the indices of their containing faces.
```

<a id="sym-1412849"></a>

## Chaos::FTriangleMesh::GetCurvatureOnEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 213 · prototype

```
TArray<FReal> Chaos::FTriangleMesh::GetCurvatureOnEdges(const TArray<FVec3> & faceNormals)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398637)

Комментарий исходника

```
@ret Curvature between adjacent faces, specified on edges in radians.
@param faceNormals - a normal per face.
Curvature between adjacent faces is measured by the angle between face normals,
where a curvature of 0 means they're coplanar.
```

<a id="sym-1412850"></a>

## Chaos::FTriangleMesh::GetCurvatureOnEdges

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 215 · prototype

```
TArray<FReal> Chaos::FTriangleMesh::GetCurvatureOnEdges(const TConstArrayView<FVec3> & points)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398638)

Комментарий исходника

```
@brief Helper that generates face normals on the fly.
```

<a id="sym-1412851"></a>

## Chaos::FTriangleMesh::GetCurvatureOnPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 222 · prototype

```
TArray<FReal> Chaos::FTriangleMesh::GetCurvatureOnPoints(const TArray<FReal> & edgeCurvatures)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398639)

Комментарий исходника

```
@ret The maximum curvature at points from connected edges, specified in radians.
@param edgeCurvatures - a curvature per edge.
The greater the number, the sharper the crease. -FLT_MAX denotes free particles.
```

<a id="sym-1412852"></a>

## Chaos::FTriangleMesh::GetCurvatureOnPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 224 · prototype

```
TArray<FReal> Chaos::FTriangleMesh::GetCurvatureOnPoints(const TConstArrayView<FVec3> & points)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398640)

Комментарий исходника

```
@brief Helper that generates edge curvatures on the fly.
```

<a id="sym-1412853"></a>

## Chaos::FTriangleMesh::GetBoundaryPoints

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 230 · prototype

```
TSet<int32> Chaos::FTriangleMesh::GetBoundaryPoints()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398635)

Комментарий исходника

```
Get the set of point indices that live on the boundary (an edge with only 1 
coincident face).
```

<a id="sym-1412854"></a>

## Chaos::FTriangleMesh::FindCoincidentVertexRemappings

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 237 · prototype

```
TMap<int32,int32> Chaos::FTriangleMesh::FindCoincidentVertexRemappings(const TArray<int32> & TestIndices,const TConstArrayView<FVec3> & Points)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398636)

Комментарий исходника

```
Find vertices that are coincident within the subset @param TestIndices 
of given coordinates @param Points, and return a correspondence mapping
from redundant vertex index to consolidated vertex index.
```

<a id="sym-1412855"></a>

## Chaos::FTriangleMesh::GetVertexImportanceOrdering

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 248 · prototype

```
TArray<int32> Chaos::FTriangleMesh::GetVertexImportanceOrdering(const TConstArrayView<FVec3> & Points,const TArray<FReal> & PointCurvatures,TArray<int32> * CoincidentVertices=nullptr,const bool RestrictToLocalIndexRange=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398645)

Комментарий исходника

```
@ret An array of vertex indices ordered from most important to least.
@param Points - point positions.
@param PointCurvatures - a per-point measure of curvature.
@param CoincidentVertices - indices of points that are coincident to another point.
@param RestrictToLocalIndexRange - ignores points outside of the index range used by this mesh.
```

<a id="sym-1412856"></a>

## Chaos::FTriangleMesh::GetVertexImportanceOrdering

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 254 · prototype

```
TArray<int32> Chaos::FTriangleMesh::GetVertexImportanceOrdering(const TConstArrayView<FVec3> & Points,TArray<int32> * CoincidentVertices=nullptr,const bool RestrictToLocalIndexRange=false)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398651)

Комментарий исходника

```
@brief Helper that generates point curvatures on the fly.
```

<a id="sym-1412857"></a>

## Chaos::FTriangleMesh::RemapVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 260 · prototype

```
void Chaos::FTriangleMesh::RemapVertices(const TArray<int32> & Order)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398652)

Комментарий исходника

```
@brief Reorder vertices according to @param Order.
```

<a id="sym-1412858"></a>

## Chaos::FTriangleMesh::RemapVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 261 · prototype

```
void Chaos::FTriangleMesh::RemapVertices(const TMap<int32,int32> & Remapping)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398653)

<a id="sym-1412859"></a>

## Chaos::FTriangleMesh::RemoveDuplicateElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 263 · prototype

```
void Chaos::FTriangleMesh::RemoveDuplicateElements()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398654)

<a id="sym-1412860"></a>

## Chaos::FTriangleMesh::RemoveDegenerateElements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 264 · prototype

```
void Chaos::FTriangleMesh::RemoveDegenerateElements()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398655)

<a id="sym-1412861"></a>

## Chaos::FTriangleMesh::InitEquilateralTriangleXY

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 267 · function

```
void Chaos::FTriangleMesh::InitEquilateralTriangleXY(FTriangleMesh & TriMesh,TParticles<T,3> & Particles)
```

AST · строки 267–281

```
269 Объявляет — const int32 Idx = Particles.Size();
270 Вызывает Particles.AddParticles(3)
272 Записывает в Particles.X(Idx + 0) значение FVec3((T)0., (T)0.8083, (T)0.)
273 Записывает в Particles.X(Idx + 1) значение FVec3((T)0.7, (T)-0.4041, (T)0.)
274 Записывает в Particles.X(Idx + 2) значение FVec3((T)-0.7, (T)-0.4041, (T)0.)
276 Объявляет — TArray<TVec3<int32>> Elements;
277 Вызывает Elements.SetNum(1)
278 Записывает в Elements[0] значение TVec3<int32>(Idx + 0, Idx + 1, Idx + 2)
280 Вызывает TriMesh.Init(MoveTemp(Elements))
```

<a id="sym-1412862"></a>

## Chaos::FTriangleMesh::InitEquilateralTriangleYZ

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 283 · function

```
void Chaos::FTriangleMesh::InitEquilateralTriangleYZ(FTriangleMesh & TriMesh,TParticles<T,3> & Particles)
```

AST · строки 283–297

```
285 Объявляет — const int32 Idx = Particles.Size();
286 Вызывает Particles.AddParticles(3)
288 Вызывает Particles.SetX(Idx + 0, FVec3((T)0., (T)0., (T)0.8083))
289 Вызывает Particles.SetX(Idx + 1, FVec3((T)0., (T)0.7, (T)-0.4041))
290 Вызывает Particles.SetX(Idx + 2, FVec3((T)0., (T)-0.7, (T)-0.4041))
292 Объявляет — TArray<TVec3<int32>> Elements;
293 Вызывает Elements.SetNum(1)
294 Записывает в Elements[0] значение TVec3<int32>(Idx + 0, Idx + 1, Idx + 2)
296 Вызывает TriMesh.Init(MoveTemp(Elements))
```

<a id="sym-1412863"></a>

## Chaos::FTriangleMesh::BuildBVH

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 304 · prototype

```
void Chaos::FTriangleMesh::BuildBVH(const TConstArrayView<TVec3<T>> & Points,TBVHType<T> & BVH) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398656)

<a id="sym-1412864"></a>

## Chaos::FTriangleMesh::PointProximityQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 308 · prototype

```
bool Chaos::FTriangleMesh::PointProximityQuery(const TBVHType<T> & BVH,const TConstArrayView<TVec3<T>> & Points,const int32 PointIndex,const TVec3<T> & PointPosition,const T PointThickness,const T ThisThickness,TFunctionRef<bool (const int32 PointIndex,const int32 TriangleIndex)> BroadphaseTest,TArray<TTriangleCollisionPoint<T>> & Result) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398659)

Комментарий исходника

```
NOTE: This method assumes the BVH has already been built/fitted to Points.
```

<a id="sym-1412865"></a>

## Chaos::FTriangleMesh::EdgeIntersectionQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 312 · prototype

```
bool Chaos::FTriangleMesh::EdgeIntersectionQuery(const TBVHType<T> & BVH,const TConstArrayView<TVec3<T>> & Points,const int32 EdgeIndex,const TVec3<T> & EdgePosition1,const TVec3<T> & EdgePosition2,TFunctionRef<bool (const int32 EdgeIndex,const int32 TriangleIndex)> BroadphaseTest,TArray<TTriangleCollisionPoint<T>> & Result) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398662)

<a id="sym-1412866"></a>

## Chaos::FTriangleMesh::SmoothProject

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 317 · prototype

```
bool Chaos::FTriangleMesh::SmoothProject(const TBVHType<T> & BVH,const TConstArrayView<FVec3> & Points,const TArray<FVec3> & PointNormals,const FVec3 & Point,int32 & TriangleIndex,FVec3 & Weights,const int32 MaxIters=10) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398665)

Комментарий исходника

```
! Returns \c false if \p Point is outside of the smooth normal cone, where a smooth projection doesn't exist.
```

<a id="sym-1412867"></a>

## Chaos::FTriangleMesh::BuildSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 325 · prototype

```
void Chaos::FTriangleMesh::BuildSpatialHash(const TConstArrayView<TVec3<T>> & Points,TSpatialHashType<T> & SpatialHash,const T MinSpatialLodSize=(T)0.) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398668)

Комментарий исходника

```
Hierarchy will only go down to lods as small as MinSpatialLodSize.
```

<a id="sym-1412868"></a>

## Chaos::FTriangleMesh::BuildSpatialHash

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 326 · prototype

```
void Chaos::FTriangleMesh::BuildSpatialHash(const TConstArrayView<TVec3<FRealSingle>> & Points,TSpatialHashType<FRealSingle> & SpatialHash,const Softs::FPBDFlatWeightMap & PointThicknesses,int32 ThicknessMapIndexOffset,const FRealSingle MinSpatialLodSize=0.f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1412869"></a>

## Chaos::FTriangleMesh::PointProximityQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 329 · prototype

```
bool Chaos::FTriangleMesh::PointProximityQuery(const TSpatialHashType<T> & SpatialHash,const TConstArrayView<TVec3<T>> & Points,const int32 PointIndex,const TVec3<T> & PointPosition,const T PointThickness,const T ThisThickness,TFunctionRef<bool (const int32 PointIndex,const int32 TriangleIndex)> BroadphaseTest,TArray<TTriangleCollisionPoint<T>> & Result) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398672)

<a id="sym-1412870"></a>

## Chaos::FTriangleMesh::PointProximityQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 331 · prototype

```
bool Chaos::FTriangleMesh::PointProximityQuery(const TSpatialHashType<FRealSingle> & SpatialHash,const TConstArrayView<TVec3<FRealSingle>> & Points,const int32 PointIndex,const TVec3<FRealSingle> & PointPosition,const FRealSingle PointThickness,const Softs::FPBDFlatWeightMap & ThisThicknesses,const FRealSingle ThisThicknessExtraMultiplier,int32 ThicknessMapIndexOffset,TFunctionRef<bool (const int32 PointIndex,const int32 TriangleIndex)> BroadphaseTest,TArray<TTriangleCollisionPoint<FRealSingle>> & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1412871"></a>

## Chaos::FTriangleMesh::PointClosestTriangleQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 335 · prototype

```
bool Chaos::FTriangleMesh::PointClosestTriangleQuery(const TSpatialHashType<T> & SpatialHash,const TConstArrayView<TVec3<T>> & Points,const int32 PointIndex,const TVec3<T> & PointPosition,const T PointThickness,const T ThisThickness,TFunctionRef<bool (const int32 PointIndex,const int32 TriangleIndex)> BroadphaseTest,TArray<TTriangleCollisionPoint<T>> & Result) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398678)

<a id="sym-1412872"></a>

## Chaos::FTriangleMesh::PointClosestTriangleQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 340 · prototype

```
bool Chaos::FTriangleMesh::PointClosestTriangleQuery(const TSpatialHashType<T> & SpatialHash,TFunctionRef<const TVec3<T> & (int32 PointIndex)> GetPosition,const int32 PointIndex,const TVec3<T> & PointPosition,const T PointThickness,const T ThisThickness,TFunctionRef<bool (const int32 PointIndex,const int32 TriangleIndex)> BroadphaseTest,TArray<TTriangleCollisionPoint<T>> & Result) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398682)

Комментарий исходника

```
uses GetPosition lambda function to query point position instead of Points array
```

<a id="sym-1412873"></a>

## Chaos::FTriangleMesh::EdgeIntersectionQuery

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 344 · prototype

```
bool Chaos::FTriangleMesh::EdgeIntersectionQuery(const TSpatialHashType<T> & SpatialHash,const TConstArrayView<TVec3<T>> & Points,const int32 EdgeIndex,const TVec3<T> & EdgePosition1,const TVec3<T> & EdgePosition2,TFunctionRef<bool (const int32 EdgeIndex,const int32 TriangleIndex)> BroadphaseTest,TArray<TTriangleCollisionPoint<T>> & Result) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398686)

<a id="sym-1412874"></a>

## Chaos::FTriangleMesh::InitHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 348 · prototype

```
void Chaos::FTriangleMesh::InitHelper(const int32 StartIdx,const int32 EndIdx,const bool CullDegenerateElements=true)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398599)

<a id="sym-1412875"></a>

## Chaos::FTriangleMesh::GlobalToLocal

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 350 · function

```
int32 Chaos::FTriangleMesh::GlobalToLocal(int32 GlobalIdx) const
```

AST · строки 350–355

```
352 Объявляет — const int32 LocalIdx = GlobalIdx - MStartIdx;
353 Вызывает check(LocalIdx >= 0 && LocalIdx < MNumIndices)
354 Возвращает LocalIdx
```

<a id="sym-1412876"></a>

## Chaos::FTriangleMesh::LocalToGlobal

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMesh.h, строка 357 · function

```
int32 Chaos::FTriangleMesh::LocalToGlobal(int32 LocalIdx) const
```

AST · строки 357–362

```
359 Объявляет — const int32 GlobalIdx = LocalIdx + MStartIdx;
360 Вызывает check(GlobalIdx >= MStartIdx && GlobalIdx < MStartIdx + MNumIndices)
361 Возвращает GlobalIdx
```

<a id="sym-1412877"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 42 · prototype

```
FArchive & Chaos::operator <<(FArchive & Ar,FAABBVectorized & Bounds)
```

[Разбор связанной реализации](symbols-1413.md#sym-1412918)

<a id="sym-1412878"></a>

## Chaos::FTrimeshBVH::FChildData::FChildData

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 70 · function

```
Chaos::FTrimeshBVH::FChildData::FChildData()
```

AST · строки 70–74

```
71 Инициализирует — : ChildOrFaceIndex{ INDEX_NONE, INDEX_NONE } , FaceCount{ 0, 0 }
73 Пустое тело функции.
```

<a id="sym-1412879"></a>

## Chaos::FTrimeshBVH::FChildData::GetChildOrFaceIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 76 · function

```
int32 Chaos::FTrimeshBVH::FChildData::GetChildOrFaceIndex(int ChildIndex) const
```

Возвращает результат индексирования ChildOrFaceIndex значением ChildIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ChildOrFaceIndex.

AST · строки 76–79

```
78 Возвращает ChildOrFaceIndex[ChildIndex]
```

<a id="sym-1412880"></a>

## Chaos::FTrimeshBVH::FChildData::GetFaceCount

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 81 · function

```
int32 Chaos::FTrimeshBVH::FChildData::GetFaceCount(int ChildIndex) const
```

Возвращает результат индексирования FaceCount значением ChildIndex. Проверка допустимости индекса внутри оператора [] зависит от типа FaceCount.

AST · строки 81–84

```
83 Возвращает FaceCount[ChildIndex]
```

<a id="sym-1412881"></a>

## Chaos::FTrimeshBVH::FChildData::SetChildOrFaceIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 86 · function

```
void Chaos::FTrimeshBVH::FChildData::SetChildOrFaceIndex(int ChildIndex,int32 InChildOrFaceIndex)
```

AST · строки 86–89

```
88 Записывает в ChildOrFaceIndex[ChildIndex] значение InChildOrFaceIndex
```

<a id="sym-1412882"></a>

## Chaos::FTrimeshBVH::FChildData::SetFaceCount

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 91 · function

```
void Chaos::FTrimeshBVH::FChildData::SetFaceCount(int ChildIndex,int32 InFaceCount)
```

AST · строки 91–94

```
93 Записывает в FaceCount[ChildIndex] значение InFaceCount
```

<a id="sym-1412883"></a>

## Chaos::FTrimeshBVH::FChildData::SetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 96 · function

```
void Chaos::FTrimeshBVH::FChildData::SetBounds(int ChildIndex,const FAABB3 & AABB)
```

AST · строки 96–99

```
98 Записывает в Bounds[ChildIndex] значение FAABBVectorized(AABB)
```

<a id="sym-1412884"></a>

## Chaos::FTrimeshBVH::FChildData::SetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 100 · function

```
void Chaos::FTrimeshBVH::FChildData::SetBounds(int ChildIndex,const TAABB<FRealSingle,3> & AABB)
```

AST · строки 100–103

```
102 Записывает в Bounds[ChildIndex] значение FAABBVectorized(AABB)
```

<a id="sym-1412885"></a>

## Chaos::FTrimeshBVH::FChildData::GetBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 105 · function

```
const FAABBVectorized & Chaos::FTrimeshBVH::FChildData::GetBounds(int ChildIndex) const
```

Возвращает результат индексирования Bounds значением ChildIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Bounds.

Границы Ctags · строки 105–105

```
105 Возвращает Bounds[ChildIndex]
```

<a id="sym-1412886"></a>

## Chaos::FTrimeshBVH::FChildData::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 107 · function

```
void Chaos::FTrimeshBVH::FChildData::Serialize(FArchive & Ar)
```

AST · строки 107–115

```
109 Операция — Ar << Bounds[0]
110 Операция — Ar << ChildOrFaceIndex[0]
111 Операция — Ar << FaceCount[0]
112 Операция — Ar << Bounds[1]
113 Операция — Ar << ChildOrFaceIndex[1]
114 Операция — Ar << FaceCount[1]
```

<a id="sym-1412887"></a>

## Chaos::FTrimeshBVH::FNode::FNode

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 125 · function

```
Chaos::FTrimeshBVH::FNode::FNode()
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1412888"></a>

## Chaos::FTrimeshBVH::FNode::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 127 · function

```
void Chaos::FTrimeshBVH::FNode::Serialize(FArchive & Ar)
```

Передаёт управление Children.Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает Children.Serialize(Ar)
```

<a id="sym-1412889"></a>

## Chaos::FTrimeshBVH::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 135 · function

```
void Chaos::FTrimeshBVH::Raycast(const FVec3 & Start,const FVec3 & Dir,const FReal Length,SQVisitor & Visitor) const
```

AST · строки 135–158

```
137 Объявляет — FRealSingle CurrentLength = static_cast<FRealSingle>(Length);
138 Объявляет — const VectorRegister4Float StartSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegisterDouble(Start.X, Start.Y, Start.Z, 0.0));
139 Объявляет — const VectorRegister4Float DirSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegisterDouble(Dir.X, Dir.Y, Dir.Z, 0.0));
140 Объявляет — const VectorRegister4Float Parallel = VectorCompareGT(GlobalVectorConstants::SmallNumber, VectorAbs(DirSimd));
141 Объявляет — const VectorRegister4Float InvDirSimd = VectorBitwiseNotAnd(Parallel, VectorDivide(VectorOne(), DirSimd));
143 Объявляет — const auto BoundsFilter = [&StartSimd, &InvDirSimd, &Parallel, &CurrentLength](const FAABBVectorized& Bounds) -> EFilterResult { const VectorRegister4Float CurDataLength = VectorLoadFloat1(&CurrentLength); const bool bHit = Bounds.RaycastFast(StartSimd, InvDirSimd, Parallel, CurDataLength); return bHit ? EFilterResult::Keep : EFilterResult::Skip; };
151 Объявляет — const auto FaceVisitor = [&Visitor, &CurrentLength](int32 FaceIndex) { const bool bContinueVisiting = Visitor.VisitRaycast(FaceIndex, CurrentLength); return bContinueVisiting? EVisitorResult::Continue: EVisitorResult::Stop; };
157 Вызывает VisitTree(BoundsFilter, FaceVisitor)
```

<a id="sym-1412890"></a>

## Chaos::FTrimeshBVH::Raycast::__anona20be2080102

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 144 · function

```
EFilterResult Chaos::FTrimeshBVH::Raycast::__anona20be2080102(const FAABBVectorized& Bounds)
```

Лямбда AST · строки 144–149

```
143 Захват лямбды — [&StartSimd, &InvDirSimd, &Parallel, &CurrentLength]
145 Объявляет — const VectorRegister4Float CurDataLength = VectorLoadFloat1(&CurrentLength);
146 Объявляет — const bool bHit = Bounds.RaycastFast(StartSimd, InvDirSimd, Parallel, CurDataLength);
148 Возвращает bHit ? EFilterResult::Keep : EFilterResult::Skip
```

<a id="sym-1412891"></a>

## Chaos::FTrimeshBVH::Raycast::__anona20be2080202

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 152 · function

```
Chaos::FTrimeshBVH::Raycast::__anona20be2080202(int32 FaceIndex)
```

Лямбда AST · строки 152–155

```
151 Захват лямбды — [&Visitor, &CurrentLength]
153 Объявляет — const bool bContinueVisiting = Visitor.VisitRaycast(FaceIndex, CurrentLength);
154 Возвращает bContinueVisiting? EVisitorResult::Continue: EVisitorResult::Stop
```

<a id="sym-1412892"></a>

## Chaos::FTrimeshBVH::Sweep

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 161 · function

```
void Chaos::FTrimeshBVH::Sweep(const FVec3 & Start,const FVec3 & Dir,const FReal Length,const FVec3 & QueryHalfExtents,SQVisitor & Visitor) const
```

AST · строки 161–186

```
163 Объявляет — FRealSingle CurrentLength = static_cast<FRealSingle>(Length);
164 Объявляет — const VectorRegister4Float StartSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegisterDouble(Start.X, Start.Y, Start.Z, 0.0));
165 Объявляет — const VectorRegister4Float DirSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegisterDouble(Dir.X, Dir.Y, Dir.Z, 0.0));
166 Объявляет — const VectorRegister4Float Parallel = VectorCompareGT(GlobalVectorConstants::SmallNumber, VectorAbs(DirSimd));
167 Объявляет — const VectorRegister4Float InvDirSimd = VectorBitwiseNotAnd(Parallel, VectorDivide(VectorOne(), DirSimd));
169 Объявляет — const VectorRegister4Float QueryHalfExtentsSimd = MakeVectorRegisterFloatFromDouble(MakeVectorRegisterDouble(QueryHalfExtents.X, QueryHalfExtents.Y, QueryHalfExtents.Z, 0.0));
170 Объявляет — const auto BoundsFilter = [&StartSimd, &InvDirSimd, &Parallel, &CurrentLength, &QueryHalfExtentsSimd](const FAABBVectorized& Bounds) -> EFilterResult { const VectorRegister4Float CurDataLength = VectorLoadFloat1(&CurrentLength); const FAABBVectorized SweepBounds(VectorSubtract(Bounds.GetMin(), QueryHalfExtentsSimd), VectorAdd(Bounds.GetMax(), QueryHalfExtentsSimd)); const bool bHit = SweepBounds.RaycastFast(StartSimd, InvDirSimd, Parallel, CurDataLength); return bHit ? EFilterResult::Keep : EFilterResult::Skip; };
179 Объявляет — const auto FaceVisitor = [&Visitor, &CurrentLength](int32 FaceIndex) { const bool bContinueVisiting = Visitor.VisitSweep(FaceIndex, CurrentLength); return bContinueVisiting ? EVisitorResult::Continue : EVisitorResult::Stop; };
185 Вызывает VisitTree(BoundsFilter, FaceVisitor)
```

<a id="sym-1412893"></a>

## Chaos::FTrimeshBVH::Sweep::__anona20be2080302

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 171 · function

```
EFilterResult Chaos::FTrimeshBVH::Sweep::__anona20be2080302(const FAABBVectorized& Bounds)
```

Лямбда AST · строки 171–177

```
170 Захват лямбды — [&StartSimd, &InvDirSimd, &Parallel, &CurrentLength, &QueryHalfExtentsSimd]
172 Объявляет — const VectorRegister4Float CurDataLength = VectorLoadFloat1(&CurrentLength);
173 Объявляет — const FAABBVectorized SweepBounds(VectorSubtract(Bounds.GetMin(), QueryHalfExtentsSimd), VectorAdd(Bounds.GetMax(), QueryHalfExtentsSimd));
174 Объявляет — const bool bHit = SweepBounds.RaycastFast(StartSimd, InvDirSimd, Parallel, CurDataLength);
176 Возвращает bHit ? EFilterResult::Keep : EFilterResult::Skip
```

<a id="sym-1412894"></a>

## Chaos::FTrimeshBVH::Sweep::__anona20be2080402

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 180 · function

```
Chaos::FTrimeshBVH::Sweep::__anona20be2080402(int32 FaceIndex)
```

Лямбда AST · строки 180–183

```
179 Захват лямбды — [&Visitor, &CurrentLength]
181 Объявляет — const bool bContinueVisiting = Visitor.VisitSweep(FaceIndex, CurrentLength);
182 Возвращает bContinueVisiting ? EVisitorResult::Continue : EVisitorResult::Stop
```

<a id="sym-1412895"></a>

## Chaos::FTrimeshBVH::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 189 · function

```
void Chaos::FTrimeshBVH::Overlap(const FAABBVectorized & AABB,SQVisitor & Visitor) const
```

AST · строки 189–204

```
191 Объявляет — const auto BoundsFilter = [&AABB](const FAABBVectorized& Bounds) -> EFilterResult { const bool bHit = Bounds.Intersects(AABB); return bHit ? EFilterResult::Keep : EFilterResult::Skip; };
197 Объявляет — const auto FaceVisitor = [&Visitor](int32 FaceIndex) { const bool bContinueVisiting = Visitor.VisitOverlap(FaceIndex); return bContinueVisiting ? EVisitorResult::Continue : EVisitorResult::Stop; };
203 Вызывает VisitTree(BoundsFilter, FaceVisitor)
```

<a id="sym-1412896"></a>

## Chaos::FTrimeshBVH::Overlap::__anona20be2080502

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 192 · function

```
EFilterResult Chaos::FTrimeshBVH::Overlap::__anona20be2080502(const FAABBVectorized& Bounds)
```

Лямбда AST · строки 192–195

```
191 Захват лямбды — [&AABB]
193 Объявляет — const bool bHit = Bounds.Intersects(AABB);
194 Возвращает bHit ? EFilterResult::Keep : EFilterResult::Skip
```

<a id="sym-1412897"></a>

## Chaos::FTrimeshBVH::Overlap::__anona20be2080602

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 198 · function

```
Chaos::FTrimeshBVH::Overlap::__anona20be2080602(int32 FaceIndex)
```

Лямбда AST · строки 198–201

```
197 Захват лямбды — [&Visitor]
199 Объявляет — const bool bContinueVisiting = Visitor.VisitOverlap(FaceIndex);
200 Возвращает bContinueVisiting ? EVisitorResult::Continue : EVisitorResult::Stop
```

<a id="sym-1412898"></a>

## Chaos::FTrimeshBVH::OverlapOBB

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 207 · function

```
void Chaos::FTrimeshBVH::OverlapOBB(const Private::FOBBVectorized & Obb,SQVisitor & Visitor) const
```

AST · строки 207–222

```
209 Объявляет — const auto BoundsFilter = [&Obb](const FAABBVectorized& Bounds) -> EFilterResult { const bool bHit = Obb.IntersectAABB(Bounds); return bHit ? EFilterResult::Keep : EFilterResult::Skip; };
215 Объявляет — const auto FaceVisitor = [&Visitor](int32 FaceIndex) { const bool bContinueVisiting = Visitor.VisitOverlap(FaceIndex); return bContinueVisiting ? EVisitorResult::Continue : EVisitorResult::Stop; };
221 Вызывает VisitTree(BoundsFilter, FaceVisitor)
```

<a id="sym-1412899"></a>

## Chaos::FTrimeshBVH::OverlapOBB::__anona20be2080702

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 210 · function

```
EFilterResult Chaos::FTrimeshBVH::OverlapOBB::__anona20be2080702(const FAABBVectorized& Bounds)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [&Obb]
211 Объявляет — const bool bHit = Obb.IntersectAABB(Bounds);
212 Возвращает bHit ? EFilterResult::Keep : EFilterResult::Skip
```

<a id="sym-1412900"></a>

## Chaos::FTrimeshBVH::OverlapOBB::__anona20be2080802

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 216 · function

```
Chaos::FTrimeshBVH::OverlapOBB::__anona20be2080802(int32 FaceIndex)
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [&Visitor]
217 Объявляет — const bool bContinueVisiting = Visitor.VisitOverlap(FaceIndex);
218 Возвращает bContinueVisiting ? EVisitorResult::Continue : EVisitorResult::Stop
```

<a id="sym-1412901"></a>

## Chaos::FTrimeshBVH::FindAllIntersectionsNoMTD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 225 · prototype

```
bool Chaos::FTrimeshBVH::FindAllIntersectionsNoMTD(const Private::FOBBVectorized & Intersection,const TRigidTransform<FReal,3> & Transform,const QueryGeomType & QueryGeom,FReal Thickness,const FVec3 & TriMeshScale,const FTriangleMeshImplicitObject * TriMesh) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398740)

<a id="sym-1412902"></a>

## Chaos::FTrimeshBVH::FindAllIntersectionsNoMTD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 227 · prototype

```
bool Chaos::FTrimeshBVH::FindAllIntersectionsNoMTD(const FAABB3 & Intersection,const TRigidTransform<FReal,3> & Transform,const QueryGeomType & QueryGeom,FReal Thickness,const FVec3 & TriMeshScale,const FTriangleMeshImplicitObject * TriMesh) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398739)

<a id="sym-1412903"></a>

## Chaos::FTrimeshBVH::FindAllIntersections

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 228 · prototype

```
TArray<int32> Chaos::FTrimeshBVH::FindAllIntersections(const FAABB3 & Intersection) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398741)

<a id="sym-1412904"></a>

## Chaos::FTrimeshBVH::VisitFaces

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 232 · function

```
EVisitorResult Chaos::FTrimeshBVH::VisitFaces(int32 StartIndex,int32 IndexCount,BoundsFilterType & BoundsFilter,FaceVisitorType & FaceVisitor) const
```

AST · строки 232–246

```
234 Объявляет — const int32 EndIndex = (StartIndex + IndexCount);
235 Цикл — for (int32 FaceIndex = StartIndex; FaceIndex < EndIndex; ++FaceIndex)
237   Если (BoundsFilter(FaceBounds[FaceIndex]) == EFilterResult::Keep)
239     Если (FaceVisitor(FaceIndex) == EVisitorResult::Stop)
241       Возвращает EVisitorResult::Stop
245 Возвращает EVisitorResult::Continue
```

<a id="sym-1412905"></a>

## Chaos::FTrimeshBVH::VisitTree

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 249 · function

```
void Chaos::FTrimeshBVH::VisitTree(BoundsFilterType & BoundsFilter,FaceVisitorType & FaceVisitor) const
```

AST · строки 249–263

```
251 Если (Nodes.Num() == 0)
253   Завершает вызов без значения
255 Если (!FaceBounds.IsEmpty())
257   Вызывает VisitTreeImpl<BoundsFilterType, FaceVisitorType, false>(BoundsFilter, FaceVisitor)
259 Иначе
261   Вызывает VisitTreeImpl<BoundsFilterType, FaceVisitorType, true>(BoundsFilter, FaceVisitor)
```

<a id="sym-1412906"></a>

## Chaos::FTrimeshBVH::VisitTreeImpl

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 266 · function

```
void Chaos::FTrimeshBVH::VisitTreeImpl(BoundsFilterType & BoundsFilter,FaceVisitorType & FaceVisitor) const
```

AST · строки 266–310

```
268 Объявляет — TArray<int32, TInlineAllocator<16>> NodeIndexStack;
269 Вызывает NodeIndexStack.Push(0)
270 Цикл с условием — while (NodeIndexStack.Num())
272   Объявляет — const int32 NodeIndex = NodeIndexStack.Pop(EAllowShrinking::No);
273   Вызывает check(Nodes.IsValidIndex(NodeIndex))
274   Объявляет — const FNode& Node = Nodes[NodeIndex];
276   Цикл — for (int32 ChildIndex = 0; ChildIndex < 2; ++ChildIndex)
278     Объявляет — const FChildData& ChildData = Node.Children;
279     Объявляет — const int32 FaceIndex = ChildData.GetChildOrFaceIndex(ChildIndex);
280     Если (FaceIndex != INDEX_NONE)
282       Если (BoundsFilter(ChildData.GetBounds(ChildIndex)) == EFilterResult::Keep)
284         Объявляет — const uint32 FaceCount = ChildData.GetFaceCount(ChildIndex);
285         Если (FaceCount > 0)
287           Если (!bUseQuantizedBounds)
289             Если (EVisitorResult::Stop == VisitFaces(FaceIndex, FaceCount, BoundsFilter, FaceVisitor))
291               Завершает вызов без значения
294           Иначе
296             Если (EVisitorResult::Stop == VisitFacesQuantized(ChildData.GetBounds(ChildIndex), FaceIndex, FaceCount, BoundsFilter, FaceVisitor))
298               Завершает вызов без значения
302         Иначе
304           Вызывает NodeIndexStack.Push(FaceIndex)
```

<a id="sym-1412907"></a>

## Chaos::FTrimeshBVH::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 313 · prototype

```
void Chaos::FTrimeshBVH::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398742)

<a id="sym-1412908"></a>

## Chaos::FTrimeshBVH::NeedsQuantizedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 327 · prototype

```
bool Chaos::FTrimeshBVH::NeedsQuantizedBounds()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398745)

Комментарий исходника

```
@return true if the BVH should use quantized bounds -- i.e., if it is not empty and has no FaceBounds
```

<a id="sym-1412909"></a>

## Chaos::FTrimeshBVH::InitializeQuantizedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 330 · prototype

```
void Chaos::FTrimeshBVH::InitializeQuantizedBounds(const TParticles<FRealSingle,3> & Particles,const FTrimeshIndexBuffer & IndexBuffer)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398743)

Комментарий исходника

```
Set quantized bounds from mesh data
```

<a id="sym-1412910"></a>

## Chaos::FTrimeshBVH::ResetFaceBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 333 · prototype

```
void Chaos::FTrimeshBVH::ResetFaceBounds(int32 NumTris,bool bUseQuantized)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398746)

Комментарий исходника

```
Reset face bounds data
```

<a id="sym-1412911"></a>

## Chaos::FTrimeshBVH::AddQuantizedFaceBound

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 336 · prototype

```
void Chaos::FTrimeshBVH::AddQuantizedFaceBound(const TAABB<FRealSingle,3> & NodeBounds,const TAABB<FRealSingle,3> & TriBounds)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398747)

Комментарий исходника

```
Add a new quantized bound
```

<a id="sym-1412912"></a>

## Chaos::FTrimeshBVH::VisitFacesQuantized

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 340 · function

```
EVisitorResult Chaos::FTrimeshBVH::VisitFacesQuantized(const FAABBVectorized & NodeBounds,int32 StartIndex,int32 IndexCount,BoundsFilterType & BoundsFilter,FaceVisitorType & FaceVisitor) const
```

AST · строки 340–363

```
343 Объявляет — constexpr VectorRegister4Float DeQuantFracScale = MakeVectorRegisterFloatConstant(1.f / 255.f, 1.f / 255.f, 1.f / 255.f, 1.f);
344 Объявляет — const VectorRegister4Float DeQuantScale = VectorMultiply(VectorSubtract(NodeBounds.GetMax(), NodeBounds.GetMin()), DeQuantFracScale);
346 Объявляет — const int32 EndIndex = (StartIndex + IndexCount);
347 Объявляет — int32 FaceIndex = StartIndex;
349 Вызывает checkSlow(IndexCount > 0 && (QuantizedFaceBoundData.IsValidIndex(FaceIndex * 6) && QuantizedFaceBoundData.IsValidIndex(EndIndex * 6)))
350 Цикл — for (const uint8* QBoundPtr = QuantizedFaceBoundData.GetData() + StartIndex * 6; FaceIndex < EndIndex; ++FaceIndex, QBoundPtr += 6)
352   Если (BoundsFilter(FAABBVectorized( VectorMultiplyAdd(DeQuantScale, VectorLoadByte4(&QBoundPtr[0]), NodeBounds.GetMin()), VectorMultiplyAdd(DeQuantScale, VectorLoadByte4(&QBoundPtr[3]), NodeBounds.GetMin()))) == EFilterResult::Keep)
356     Если (FaceVisitor(FaceIndex) == EVisitorResult::Stop)
358       Возвращает EVisitorResult::Stop
362 Возвращает EVisitorResult::Continue
```

<a id="sym-1412913"></a>

## Chaos::FTrimeshBVH::SetQuantizedBounds

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 366 · prototype

```
void Chaos::FTrimeshBVH::SetQuantizedBounds(uint8 * QuantizedData,const TAABB<FRealSingle,3> & NodeBounds,const TAABB<FRealSingle,3> & TriBounds)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398748)

Комментарий исходника

```
Private helper to set quantized bound data
```

<a id="sym-1412914"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 372 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FTrimeshBVH::FChildData & ChildData)
```

Границы Ctags · строки 372–376

```
374 Вызывает ChildData.Serialize(Ar)
375 Возвращает Ar
```

<a id="sym-1412915"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 378 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FTrimeshBVH::FNode & Node)
```

Границы Ctags · строки 378–382

```
380 Вызывает Node.Serialize(Ar)
381 Возвращает Ar
```

<a id="sym-1412916"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 384 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FTrimeshBVH::FAABBType & Bounds)
```

Границы Ctags · строки 384–388

```
386 Вызывает TBox<FRealSingle, 3>::SerializeAsAABB(Ar, Bounds)
387 Возвращает Ar
```

<a id="sym-1412917"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 390 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FAABBVectorized & Bounds)
```

Границы Ctags · строки 390–401

```
392 Объявляет — alignas(16) FRealSingle Floats[4];
393 Вызывает VectorStoreAligned(Bounds.GetMin(), Floats)
394 Объявляет — TVector<FRealSingle, 3> Min(Floats[0], Floats[1], Floats[2]);
395 Вызывает VectorStoreAligned(Bounds.GetMax(), Floats)
396 Объявляет — TVector<FRealSingle, 3> Max(Floats[0], Floats[1], Floats[2]);
397 Объявляет — FTrimeshBVH::FAABBType BoundsToSerialize(Min, Max);
398 Вызывает TBox<FRealSingle, 3>::SerializeAsAABB(Ar, BoundsToSerialize)
399 Записывает в Bounds значение FAABBVectorized(BoundsToSerialize)
400 Возвращает Ar
```

<a id="sym-1412918"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 403 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FAABBVectorized & Bounds)
```

Границы Ctags · строки 403–414

```
405 Объявляет — alignas(16) FRealSingle Floats[4];
406 Вызывает VectorStoreAligned(Bounds.GetMin(), Floats)
407 Объявляет — TVector<FRealSingle, 3> Min(Floats[0], Floats[1], Floats[2]);
408 Вызывает VectorStoreAligned(Bounds.GetMax(), Floats)
409 Объявляет — TVector<FRealSingle, 3> Max(Floats[0], Floats[1], Floats[2]);
410 Объявляет — FTrimeshBVH::FAABBType BoundsToSerialize(Min, Max);
411 Вызывает TBox<FRealSingle, 3>::SerializeAsAABB(Ar, BoundsToSerialize)
412 Записывает в Bounds значение FAABBVectorized(BoundsToSerialize)
413 Возвращает Ar
```

<a id="sym-1412919"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 416 · function

```
FChaosArchive & Chaos::operator <<(FChaosArchive & Ar,FTrimeshBVH & TrimeshBVH)
```

Границы Ctags · строки 416–420

```
418 Вызывает TrimeshBVH.Serialize(Ar)
419 Возвращает Ar
```

<a id="sym-1412920"></a>

## Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 428 · prototype

```
Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer()
```

Явное объявление · строки 428–428

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1412921"></a>

## Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 429 · function

```
Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer(TArray<TVec3<LargeIdxType>> && Elements)
```

AST · строки 429–433

```
430 Инициализирует — : LargeIdxBuffer(MoveTemp(Elements)) , bRequiresLargeIndices(true)
432 Пустое тело функции.
```

<a id="sym-1412922"></a>

## Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 435 · function

```
Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer(TArray<TVec3<SmallIdxType>> && Elements)
```

AST · строки 435–439

```
436 Инициализирует — : SmallIdxBuffer(MoveTemp(Elements)) , bRequiresLargeIndices(false)
438 Пустое тело функции.
```

<a id="sym-1412923"></a>

## Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 441 · prototype

```
Chaos::FTrimeshIndexBuffer::FTrimeshIndexBuffer(const FTrimeshIndexBuffer & Other)
```

Явное объявление · строки 441–441

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412924"></a>

## Chaos::FTrimeshIndexBuffer::operator =

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 442 · prototype

```
FTrimeshIndexBuffer & Chaos::FTrimeshIndexBuffer::operator =(const FTrimeshIndexBuffer & Other)
```

Явное объявление · строки 442–442

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1412925"></a>

## Chaos::FTrimeshIndexBuffer::Reinitialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 445 · function

```
void Chaos::FTrimeshIndexBuffer::Reinitialize(TArray<TVec3<LargeIdxType>> && Elements)
```

AST · строки 445–451

```
447 Вызывает LargeIdxBuffer.Empty()
448 Вызывает SmallIdxBuffer.Empty()
449 Записывает в bRequiresLargeIndices значение true
450 Записывает в LargeIdxBuffer значение MoveTemp(Elements)
```

<a id="sym-1412926"></a>

## Chaos::FTrimeshIndexBuffer::Reinitialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 453 · function

```
void Chaos::FTrimeshIndexBuffer::Reinitialize(TArray<TVec3<SmallIdxType>> && Elements)
```

AST · строки 453–459

```
455 Вызывает LargeIdxBuffer.Empty()
456 Вызывает SmallIdxBuffer.Empty()
457 Записывает в bRequiresLargeIndices значение false
458 Записывает в SmallIdxBuffer значение MoveTemp(Elements)
```

<a id="sym-1412927"></a>

## Chaos::FTrimeshIndexBuffer::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 461 · function

```
void Chaos::FTrimeshIndexBuffer::Serialize(FArchive & Ar)
```

AST · строки 461–482

```
463 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
465 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::TrimeshCanUseSmallIndices)
467   Операция — Ar << LargeIdxBuffer
468   Записывает в bRequiresLargeIndices значение true
470 Иначе
472   Операция — Ar << bRequiresLargeIndices
473   Если (bRequiresLargeIndices)
475     Операция — Ar << LargeIdxBuffer
477   Иначе
479     Операция — Ar << SmallIdxBuffer
```

<a id="sym-1412928"></a>

## Chaos::FTrimeshIndexBuffer::RequiresLargeIndices

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 484 · function

```
bool Chaos::FTrimeshIndexBuffer::RequiresLargeIndices() const
```

AST · строки 484–487

```
486 Возвращает bRequiresLargeIndices
```

<a id="sym-1412929"></a>

## Chaos::FTrimeshIndexBuffer::GetLargeIndexBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 489 · function

```
const TArray<TVec3<LargeIdxType>> & Chaos::FTrimeshIndexBuffer::GetLargeIndexBuffer() const
```

Границы Ctags · строки 489–493

```
491 Вызывает check(bRequiresLargeIndices)
492 Возвращает LargeIdxBuffer
```

<a id="sym-1412930"></a>

## Chaos::FTrimeshIndexBuffer::GetSmallIndexBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 495 · function

```
const TArray<TVec3<SmallIdxType>> & Chaos::FTrimeshIndexBuffer::GetSmallIndexBuffer() const
```

Границы Ctags · строки 495–499

```
497 Вызывает check(!bRequiresLargeIndices)
498 Возвращает SmallIdxBuffer
```

<a id="sym-1412931"></a>

## Chaos::FTrimeshIndexBuffer::GetNumTriangles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 501 · function

```
int32 Chaos::FTrimeshIndexBuffer::GetNumTriangles() const
```

AST · строки 501–509

```
503 Если (bRequiresLargeIndices)
505   Возвращает LargeIdxBuffer.Num()
508 Возвращает SmallIdxBuffer.Num()
```

<a id="sym-1412932"></a>

## Chaos::FTrimeshIndexBuffer::GetIndexBuffer

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 512 · function

```
const TArray<TVec3<ExpectedType>> & Chaos::FTrimeshIndexBuffer::GetIndexBuffer() const
```

Границы Ctags · строки 512–529

```
514 Если (std::is_same_v<ExpectedType, LargeIdxType>)
516   Вызывает check(bRequiresLargeIndices)
517   Возвращает LargeIdxBuffer
519 Иначе
519   Если (std::is_same_v<ExpectedType, SmallIdxType>)
521     Вызывает check(!bRequiresLargeIndices)
522     Возвращает SmallIdxBuffer
524   Иначе
526     Операция — static_assert(sizeof(ExpectedType) == 0, "Unsupported index buffer type");
527     Возвращает SmallIdxBuffer
```

<a id="sym-1412933"></a>

## Chaos::operator <<

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 537 · function

```
FArchive & Chaos::operator <<(FArchive & Ar,FTrimeshIndexBuffer & Buffer)
```

Границы Ctags · строки 537–541

```
539 Вызывает Buffer.Serialize(Ar)
540 Возвращает Ar
```

<a id="sym-1412934"></a>

## Chaos::TriangleMeshTransformVertsHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 544 · function

```
void Chaos::TriangleMeshTransformVertsHelper(const FVec3 & TriMeshScale,int32 TriIdx,const ParticlesType & Particles,const TArray<TVector<IdxType,3>> & Elements,FVec3 & OutA,FVec3 & OutB,FVec3 & OutC)
```

AST · строки 544–550

```
547 Записывает в OutA значение Particles.GetX(Elements[TriIdx][0]) * TriMeshScale
548 Записывает в OutB значение Particles.GetX(Elements[TriIdx][1]) * TriMeshScale
549 Записывает в OutC значение Particles.GetX(Elements[TriIdx][2]) * TriMeshScale
```

<a id="sym-1412935"></a>

## Chaos::TriangleMeshTransformVertsHelper

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 553 · function

```
void Chaos::TriangleMeshTransformVertsHelper(const FRigidTransform3 & Transform,int32 TriIdx,const ParticlesType & Particles,const TArray<TVector<IdxType,3>> & Elements,FVec3 & OutA,FVec3 & OutB,FVec3 & OutC,int32 & OutVertexIndexA,int32 & OutVertexIndexB,int32 & OutVertexIndexC)
```

AST · строки 553–567

```
557 Объявляет — const int32 VertexIndexA = Elements[TriIdx][0];
558 Объявляет — const int32 VertexIndexB = Elements[TriIdx][1];
559 Объявляет — const int32 VertexIndexC = Elements[TriIdx][2];
561 Записывает в OutA значение Transform.TransformPosition(FVector(Particles.GetX(VertexIndexA)))
562 Записывает в OutB значение Transform.TransformPosition(FVector(Particles.GetX(VertexIndexB)))
563 Записывает в OutC значение Transform.TransformPosition(FVector(Particles.GetX(VertexIndexC)))
564 Записывает в OutVertexIndexA значение VertexIndexA
565 Записывает в OutVertexIndexB значение VertexIndexB
566 Записывает в OutVertexIndexC значение VertexIndexC
```

<a id="sym-1412936"></a>

## Chaos::FTriangleMeshImplicitObject::FBuildSettings::FBuildSettings

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 584 · function

```
Chaos::FTriangleMeshImplicitObject::FBuildSettings::FBuildSettings()
```

AST · строки 584–584

```
584 Пустое тело функции.
```

<a id="sym-1412937"></a>

## Chaos::FTriangleMeshImplicitObject::FRIEND_ENUM_CLASS_FLAGS

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 593 · prototype

```
Chaos::FTriangleMeshImplicitObject::FRIEND_ENUM_CLASS_FLAGS(ETriangleMeshSettingsFlags)
```

[Одноимённые определения макроса](macros.md#macro-560)

<a id="sym-1412938"></a>

## Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 596 · function

```
Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject(ParticlesType && Particles,TArray<TVec3<IdxType>> && Elements,TArray<uint16> && InMaterialIndices,TUniquePtr<TArray<int32>> && InExternalFaceIndexMap=nullptr,TUniquePtr<TArray<int32>> && InExternalVertexIndexMap=nullptr,const bool bInCullsBackFaceRaycast=false,const FBuildSettings InBuildSettings=FBuildSettings ())
```

AST · строки 596–631

```
601 Инициализирует — : FImplicitObject(EImplicitObject::HasBoundingBox | EImplicitObject::DisableCollisions, ImplicitObjectType::TriangleMesh) , MParticles(MoveTemp(Particles)) , MElements(MoveTemp(Elements)) , MLocalBoundingBox(FVec3(0), FVec3(0)) , MaterialIndices(MoveTemp(InMaterialIndices)) , ExternalFaceIndexMap(MoveTemp(InExternalFaceIndexMap)) , ExternalVertexIndexMap(MoveTemp(InExternalVertexIndexMap)) , MeshSettingsFlags(PackSettingsFlags(bInCullsBackFaceRaycast, InBuildSettings))
610 Объявляет — const int32 NumTriangles = MElements.GetNumTriangles();
611 Если (NumTriangles > 0)
614   Объявляет — const TArray<TVec3<IdxType>>& Tris = MElements.GetIndexBuffer<IdxType>();
615   Объявляет — const TVec3<IdxType>& FirstTri = Tris[0];
617   Записывает в MLocalBoundingBox значение FAABB3(MParticles.GetX(FirstTri[0]), MParticles.GetX(FirstTri[0]))
618   Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(FirstTri[1]))
619   Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(FirstTri[2]))
621   Цикл — for(int32 TriangleIndex = 1; TriangleIndex < NumTriangles; ++TriangleIndex)
623     Объявляет — const TVec3<IdxType>& Tri = Tris[TriangleIndex];
624     Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(Tri[0]))
625     Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(Tri[1]))
626     Вызывает MLocalBoundingBox.GrowToInclude(MParticles.GetX(Tri[2]))
630 Вызывает RebuildFastBVH()
```

<a id="sym-1412939"></a>

## Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 633 · prototype

```
Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject(const FTriangleMeshImplicitObject & Other)
```

Явное объявление · строки 633–633

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412940"></a>

## Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 634 · prototype

```
Chaos::FTriangleMeshImplicitObject::FTriangleMeshImplicitObject(FTriangleMeshImplicitObject && Other)
```

Явное объявление · строки 634–634

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1412941"></a>

## Chaos::FTriangleMeshImplicitObject::~FTriangleMeshImplicitObject

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 635 · prototype

```
Chaos::FTriangleMeshImplicitObject::~FTriangleMeshImplicitObject()
```

[Разбор связанной реализации](symbols-1399.md#sym-1398832)

<a id="sym-1412942"></a>

## Chaos::FTriangleMeshImplicitObject::GetRadius

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 637 · function

```
FReal Chaos::FTriangleMeshImplicitObject::GetRadius() const
```

AST · строки 637–640

```
639 Возвращает 0.0f
```

<a id="sym-1412943"></a>

## Chaos::FTriangleMeshImplicitObject::PhiWithNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 642 · prototype

```
FReal Chaos::FTriangleMeshImplicitObject::PhiWithNormal(const FVec3 & x,FVec3 & Normal) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398749)

<a id="sym-1412944"></a>

## Chaos::FTriangleMeshImplicitObject::Raycast

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 644 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::Raycast(const FVec3 & StartPoint,const FVec3 & Dir,const FReal Length,const FReal Thickness,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398751)

<a id="sym-1412945"></a>

## Chaos::FTriangleMeshImplicitObject::Overlap

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 645 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::Overlap(const FVec3 & Point,const FReal Thickness) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398769)

<a id="sym-1412946"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 647 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const FSphere & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398772)

<a id="sym-1412947"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 648 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const TBox<FReal,3> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398773)

<a id="sym-1412948"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 649 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const FCapsule & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398774)

<a id="sym-1412949"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 650 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const FConvex & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398775)

<a id="sym-1412950"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 652 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const TImplicitObjectScaled<FSphere> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398776)

<a id="sym-1412951"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 653 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const TImplicitObjectScaled<TBox<FReal,3>> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398777)

<a id="sym-1412952"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 654 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const TImplicitObjectScaled<FCapsule> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398778)

<a id="sym-1412953"></a>

## Chaos::FTriangleMeshImplicitObject::OverlapGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 655 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::OverlapGeom(const TImplicitObjectScaled<FConvex> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FMTDInfo * OutMTD=nullptr,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398779)

<a id="sym-1412954"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 657 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const FSphere & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1412955"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 658 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const TBox<FReal,3> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398799)

<a id="sym-1412956"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 659 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const FCapsule & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398800)

<a id="sym-1412957"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 660 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const FConvex & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398801)

<a id="sym-1412958"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 662 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const TImplicitObjectScaled<FSphere> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398802)

<a id="sym-1412959"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 663 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const TImplicitObjectScaled<TBox<FReal,3>> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398803)

<a id="sym-1412960"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 664 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const TImplicitObjectScaled<FCapsule> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398804)

<a id="sym-1412961"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeom

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 665 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeom(const TImplicitObjectScaled<FConvex> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,FReal & OutTime,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FReal Thickness=0,const bool bComputeMTD=false,FVec3 TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398805)

<a id="sym-1412962"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 668 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const FSphere & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398808)

Комментарий исходника

```
Sweep used for CCD. Ignores triangles we penetrate by less than IgnorePenetration, and calculate the TOI for a depth of TargetPenetration. If both are zero, this is equivalent to SweepGeom
```

<a id="sym-1412963"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 669 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const TBox<FReal,3> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398809)

<a id="sym-1412964"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 670 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const FCapsule & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398810)

<a id="sym-1412965"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 671 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const FConvex & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398811)

<a id="sym-1412966"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 672 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const TImplicitObjectScaled<FSphere> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398812)

<a id="sym-1412967"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 673 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const TImplicitObjectScaled<TBox<FReal,3>> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398813)

<a id="sym-1412968"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 674 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const TImplicitObjectScaled<FCapsule> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398814)

<a id="sym-1412969"></a>

## Chaos::FTriangleMeshImplicitObject::SweepGeomCCD

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 675 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::SweepGeomCCD(const TImplicitObjectScaled<FConvex> & QueryGeom,const FRigidTransform3 & StartTM,const FVec3 & Dir,const FReal Length,const FReal IgnorePenetration,const FReal TargetPenetration,FReal & OutTOI,FReal & OutPhi,FVec3 & OutPosition,FVec3 & OutNormal,int32 & OutFaceIndex,FVec3 & OutFaceNormal,const FVec3 & TriMeshScale=FVec3 (1.0f),bool bOutputIncludesScale=false) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398815)

<a id="sym-1412970"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 677 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const FSphere & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398757)

<a id="sym-1412971"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 678 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const TBox<FReal,3> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398758)

<a id="sym-1412972"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 679 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const FCapsule & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398759)

<a id="sym-1412973"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 680 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const FConvex & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398760)

<a id="sym-1412974"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 682 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const TImplicitObjectScaled<FSphere> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398761)

<a id="sym-1412975"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 683 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const TImplicitObjectScaled<TBox<FReal,3>> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398762)

<a id="sym-1412976"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 684 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const TImplicitObjectScaled<FCapsule> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398763)

<a id="sym-1412977"></a>

## Chaos::FTriangleMeshImplicitObject::GJKContactPoint

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 685 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GJKContactPoint(const TImplicitObjectScaled<FConvex> & QueryGeom,const FRigidTransform3 & QueryTM,const FReal Thickness,FVec3 & Location,FVec3 & Normal,FReal & Penetration,int32 & FaceIndex,FVec3 TriMeshScale=FVec3 (1.0f)) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398764)

<a id="sym-1412978"></a>

## Chaos::FTriangleMeshImplicitObject::GetExternalFaceIndexFromInternal

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 688 · prototype

```
int32 Chaos::FTriangleMeshImplicitObject::GetExternalFaceIndexFromInternal(int32 InternalFaceIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398765)

Комментарий исходника

```
Returns -1 if InternalFaceIndex is not in map, or map is invalid.
```

<a id="sym-1412979"></a>

## Chaos::FTriangleMeshImplicitObject::GetCullsBackFaceRaycast

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 691 · prototype

```
bool Chaos::FTriangleMeshImplicitObject::GetCullsBackFaceRaycast() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398766)

Комментарий исходника

```
Does Trimesh cull backfaces in raycast.
```

<a id="sym-1412980"></a>

## Chaos::FTriangleMeshImplicitObject::SetCullsBackFaceRaycast

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 692 · prototype

```
void Chaos::FTriangleMeshImplicitObject::SetCullsBackFaceRaycast(const bool bInCullsBackFace)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398767)

<a id="sym-1412981"></a>

## Chaos::FTriangleMeshImplicitObject::PackSettingsFlags

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 694 · prototype

```
ETriangleMeshSettingsFlags Chaos::FTriangleMeshImplicitObject::PackSettingsFlags(bool bInCullsBackFaceRaycast,FBuildSettings BuildSettings)
```

Реализация для этой записи пока не установлена.

<a id="sym-1412982"></a>

## Chaos::FTriangleMeshImplicitObject::FindMostOpposingFace

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 696 · prototype

```
int32 Chaos::FTriangleMeshImplicitObject::FindMostOpposingFace(const FVec3 & Position,const FVec3 & UnitDir,int32 HintFaceIndex,FReal SearchDistance) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398817)

<a id="sym-1412983"></a>

## Chaos::FTriangleMeshImplicitObject::FindMostOpposingFaceScaled

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 697 · prototype

```
int32 Chaos::FTriangleMeshImplicitObject::FindMostOpposingFaceScaled(const FVec3 & Position,const FVec3 & UnitDir,int32 HintFaceIndex,FReal SearchDist,const FVec3 & Scale) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398818)

<a id="sym-1412984"></a>

## Chaos::FTriangleMeshImplicitObject::FindGeometryOpposingNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 698 · prototype

```
FVec3 Chaos::FTriangleMeshImplicitObject::FindGeometryOpposingNormal(const FVec3 & DenormDir,int32 FaceIndex,const FVec3 & OriginalNormal) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398819)

<a id="sym-1412985"></a>

## Chaos::FTriangleMeshImplicitObject::BoundingBox

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 700 · function

```
const FAABB3 Chaos::FTriangleMeshImplicitObject::BoundingBox() const
```

AST · строки 700–703

```
702 Возвращает MLocalBoundingBox
```

<a id="sym-1412986"></a>

## Chaos::FTriangleMeshImplicitObject::BoundingBoxf

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 705 · function

```
const FAABB3f Chaos::FTriangleMeshImplicitObject::BoundingBoxf() const
```

Возвращает результат FAABB3f с аргументами MLocalBoundingBox. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–708

```
707 Возвращает FAABB3f(MLocalBoundingBox)
```

<a id="sym-1412987"></a>

## Chaos::FTriangleMeshImplicitObject::StaticType

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 710 · function

```
EImplicitObjectType Chaos::FTriangleMeshImplicitObject::StaticType()
```

AST · строки 710–713

```
712 Возвращает ImplicitObjectType::TriangleMesh
```

<a id="sym-1412988"></a>

## Chaos::FTriangleMeshImplicitObject::CopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 715 · prototype

```
Chaos::FImplicitObjectPtr Chaos::FTriangleMeshImplicitObject::CopyGeometry() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398822)

<a id="sym-1412989"></a>

## Chaos::FTriangleMeshImplicitObject::DeepCopyGeometry

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 716 · prototype

```
Chaos::FImplicitObjectPtr Chaos::FTriangleMeshImplicitObject::DeepCopyGeometry() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398821)

<a id="sym-1412990"></a>

## Chaos::FTriangleMeshImplicitObject::CopySlow

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 719 · prototype

```
TUniquePtr<FTriangleMeshImplicitObject> Chaos::FTriangleMeshImplicitObject::CopySlow() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1412991"></a>

## Chaos::FTriangleMeshImplicitObject::SerializeImp

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 721 · function

```
void Chaos::FTriangleMeshImplicitObject::SerializeImp(FChaosArchive & Ar)
```

AST · строки 721–833

```
723 Вызывает Ar.UsingCustomVersion(FExternalPhysicsCustomObjectVersion::GUID)
724 Вызывает Ar.UsingCustomVersion(FUE5MainStreamObjectVersion::GUID)
726 Вызывает FImplicitObject::SerializeImp(Ar)
727 Операция — Ar << MParticles
728 Операция — Ar << MElements
729 Вызывает TBox<FReal, 3>::SerializeAsAABB(Ar, MLocalBoundingBox)
731 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::RemovedConvexHullsFromTriangleMeshImplicitObject)
733   Объявляет — TUniquePtr<TGeometryParticles<FReal, 3>> ConvexHulls;
734   Операция — Ar << ConvexHulls
737 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::TrimeshSerializesBV)
740   Вызывает RebuildFastBVH()
742 Иначе
742   Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) < FExternalPhysicsCustomObjectVersion::TrimeshSerializesAABBTree)
744     Объявляет — TBoundingVolume<int32> Dummy;
745     Операция — Ar << Dummy
746     Вызывает RebuildFastBVH()
748   Иначе
748     Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::UseTriangleMeshBVH)
751       Объявляет — BVHType BVH;
752       Операция — Ar << BVH
753       Если (BVH.GetNodes().IsEmpty())
755         Вызывает RebuildFastBVH()
757       Иначе
759         Вызывает RebuildFastBVHFromTree(BVH)
762     Иначе
764       Операция — Ar << FastBVH
767 Если (Ar.CustomVer(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::RemoveTriangleMeshBVHFaces)
770   Вызывает RebuildFastBVH()
773 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::AddTrimeshMaterialIndices)
775   Операция — Ar << MaterialIndices
778 Если (Ar.CustomVer(FExternalPhysicsCustomObjectVersion::GUID) >= FExternalPhysicsCustomObjectVersion::TriangleMeshHasFaceIndexMap)
782   Если (Ar.IsLoading())
784     Объявляет — TUniquePtr<TArray<int32>> ExternalFaceIndexMapTemp = MakeUnique<TArray<int32>>(TArray<int32>());
785     Операция — Ar << *ExternalFaceIndexMapTemp
786     Если (!ExternalFaceIndexMapTemp->IsEmpty())
788       Записывает в ExternalFaceIndexMap значение MoveTemp(ExternalFaceIndexMapTemp)
791   Иначе
793     Если (ExternalFaceIndexMap == nullptr)
795       Объявляет — TArray<int32> EmptyArray;
796       Операция — Ar << EmptyArray
798     Иначе
800       Операция — Ar << *ExternalFaceIndexMap
805 Вызывает Ar.UsingCustomVersion(FPhysicsObjectVersion::GUID)
806 Если (Ar.CustomVer(FPhysicsObjectVersion::GUID) >= FPhysicsObjectVersion::TriangleMeshHasVertexIndexMap)
808   Если (Ar.IsLoading())
810     Записывает в ExternalVertexIndexMap значение MakeUnique<TArray<int32>>(TArray<int32>())
811     Операция — Ar << *ExternalVertexIndexMap
813   Иначе
815     Если (ExternalVertexIndexMap == nullptr)
817       Объявляет — TArray<int32> EmptyArray;
818       Операция — Ar << EmptyArray
820     Иначе
822       Операция — Ar << *ExternalVertexIndexMap
828 Если (Ar.IsLoading() && FastBVH.NeedsQuantizedBounds())
830   Обновляет MeshSettingsFlags операцией |= с ETriangleMeshSettingsFlags::QuantizePerFaceBounds
831   Вызывает FastBVH.InitializeQuantizedBounds(MParticles, MElements)
```

<a id="sym-1412992"></a>

## Chaos::FTriangleMeshImplicitObject::Serialize

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 835 · prototype

```
void Chaos::FTriangleMeshImplicitObject::Serialize(FChaosArchive & Ar)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398823)

<a id="sym-1412993"></a>

## Chaos::FTriangleMeshImplicitObject::ToString

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 837 · function

```
FString Chaos::FTriangleMeshImplicitObject::ToString() const
```

AST · строки 837–840

```
839 Возвращает FString::Printf(TEXT("TriangleMesh"))
```

<a id="sym-1412994"></a>

## Chaos::FTriangleMeshImplicitObject::GetTypeHash

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 842 · prototype

```
uint32 Chaos::FTriangleMeshImplicitObject::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398824)

<a id="sym-1412995"></a>

## Chaos::FTriangleMeshImplicitObject::GetFaceNormal

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 844 · prototype

```
FVec3 Chaos::FTriangleMeshImplicitObject::GetFaceNormal(const int32 FaceIdx) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398826)

<a id="sym-1412996"></a>

## Chaos::FTriangleMeshImplicitObject::GetMaterialIndex

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 846 · prototype

```
uint16 Chaos::FTriangleMeshImplicitObject::GetMaterialIndex(uint32 HintIndex) const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398828)

<a id="sym-1412997"></a>

## Chaos::FTriangleMeshImplicitObject::Particles

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 848 · prototype

```
const ParticlesType & Chaos::FTriangleMeshImplicitObject::Particles() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1412998"></a>

## Chaos::FTriangleMeshImplicitObject::Elements

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 849 · prototype

```
const FTrimeshIndexBuffer & Chaos::FTriangleMeshImplicitObject::Elements() const
```

[Разбор связанной реализации](symbols-1399.md#sym-1398830)

<a id="sym-1412999"></a>

## Chaos::FTriangleMeshImplicitObject::UpdateVertices

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 851 · prototype

```
void Chaos::FTriangleMeshImplicitObject::UpdateVertices(const TArray<FVector> & Positions)
```

[Разбор связанной реализации](symbols-1399.md#sym-1398835)

<a id="sym-1413000"></a>

## Chaos::FTriangleMeshImplicitObject::GetTransformedTriangle

Source/Runtime/Experimental/Chaos/Public/Chaos/TriangleMeshImplicitObject.h, строка 857 · function

```
void Chaos::FTriangleMeshImplicitObject::GetTransformedTriangle(const int32 TriangleIndex,const FRigidTransform3 & Transform,FTriangle & OutTriangle,int32 & OutVertexIndex0,int32 & OutVertexIndex1,int32 & OutVertexIndex2) const
```

AST · строки 857–867

```
859 Если (MElements.RequiresLargeIndices())
861   Вызывает TriangleMeshTransformVertsHelper(Transform, TriangleIndex, MParticles, MElements.GetLargeIndexBuffer(), OutTriangle[0], OutTriangle[1], OutTriangle[2], OutVertexIndex0, OutVertexIndex1, OutVertexIndex2)
863 Иначе
865   Вызывает TriangleMeshTransformVertsHelper(Transform, TriangleIndex, MParticles, MElements.GetSmallIndexBuffer(), OutTriangle[0], OutTriangle[1], OutTriangle[2], OutVertexIndex0, OutVertexIndex1, OutVertexIndex2)
```

