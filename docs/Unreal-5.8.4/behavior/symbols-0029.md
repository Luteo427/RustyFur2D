# Записи 28001–29000

[По модулям](README.md) · [Предыдущий том](symbols-0028.md) · [Следующий том](symbols-0030.md)

<a id="sym-28001"></a>

## THTNWorldStateOperation::IsRHSAbsolute

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 102 · function

```
bool THTNWorldStateOperation::IsRHSAbsolute() const
```

Результат определяет оператор == для левого операнда KeyRightHand и правого операнда FHTNPolicy::InvalidWSKey.

AST · строки 102–102

```
102 Возвращает KeyRightHand == FHTNPolicy::InvalidWSKey
```

<a id="sym-28002"></a>

## THTNWorldStateOperation::IsValid

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 104 · function

```
bool THTNWorldStateOperation::IsValid() const
```

AST · строки 104–104

```
104 Возвращает (Operation != FHTNPolicy::InvalidWSOperation)
```

<a id="sym-28003"></a>

## FHTNWorldStateOperations::RegisterCustomCheckType

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 116 · prototype

```
FHTNPolicy::FWSOperationID FHTNWorldStateOperations::RegisterCustomCheckType(const FConditionFunctionPtr CustomConditionFunctionPtr,const FName & DebugName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27938)

Комментарий исходника

```
@return check ID, use it while building your conditions with the HTN builders
```

<a id="sym-28004"></a>

## FHTNWorldStateOperations::RegisterCustomOperationType

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 118 · prototype

```
FHTNPolicy::FWSOperationID FHTNWorldStateOperations::RegisterCustomOperationType(const FOperationFunctionPtr CustomOperationFunctionPtr,const FName & DebugName)
```

[Разбор связанной реализации](symbols-0028.md#sym-27939)

Комментарий исходника

```
@return check ID, use it while building your world state effects with the HTN builders
```

<a id="sym-28005"></a>

## FHTNExecutableAction::FHTNExecutableAction

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 128 · function

```
FHTNExecutableAction::FHTNExecutableAction()
```

AST · строки 128–131

```
129 Инициализирует — : ActionID(FHTNPolicy::InvalidActionID) , Parameter(0)
131 Пустое тело функции.
```

<a id="sym-28006"></a>

## FHTNExecutableAction::operator ==

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 133 · function

```
bool FHTNExecutableAction::operator ==(const FHTNExecutableAction & Other) const
```

AST · строки 133–136

```
135 Возвращает ActionID == Other.ActionID && Parameter == Other.Parameter
```

<a id="sym-28007"></a>

## FHTNPrimitiveTask::FHTNPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 145 · function

```
FHTNPrimitiveTask::FHTNPrimitiveTask()
```

AST · строки 145–148

```
146 Инициализирует — : Effects(nullptr) , EffectsCount(0)
148 Пустое тело функции.
```

<a id="sym-28008"></a>

## FHTNMethod::FHTNMethod

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 158 · function

```
FHTNMethod::FHTNMethod()
```

AST · строки 158–163

```
159 Инициализирует — : Tasks(nullptr) , Conditions(nullptr) , TasksCount(0) , ConditionsCount(0)
163 Пустое тело функции.
```

<a id="sym-28009"></a>

## FHTNCompositeTask::FHTNCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 171 · function

```
FHTNCompositeTask::FHTNCompositeTask()
```

AST · строки 171–174

```
172 Инициализирует — : Methods(nullptr) , MethodsCount(0)
174 Пустое тело функции.
```

<a id="sym-28010"></a>

## FHTNCompositeTask::FindSatisfiedMethod

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 176 · prototype

```
int32 FHTNCompositeTask::FindSatisfiedMethod(const FHTNWorldState & WorldState,const int32 StartIndex=0) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27946)

<a id="sym-28011"></a>

## FHTNDomain::FHTNDomain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 181 · prototype

```
FHTNDomain::FHTNDomain()
```

[Разбор связанной реализации](symbols-0028.md#sym-27947)

<a id="sym-28012"></a>

## FHTNDomain::~FHTNDomain

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 182 · prototype

```
FHTNDomain::~FHTNDomain()
```

[Разбор связанной реализации](symbols-0028.md#sym-27948)

<a id="sym-28013"></a>

## FHTNDomain::UE_NONCOPYABLE

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 184 · prototype

```
FHTNDomain::UE_NONCOPYABLE(FHTNDomain)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-28014"></a>

## FHTNDomain::FindTaskID

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 186 · prototype

```
FHTNPolicy::FTaskID FHTNDomain::FindTaskID(const FName & TaskName) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27951)

<a id="sym-28015"></a>

## FHTNDomain::IsPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 187 · function

```
bool FHTNDomain::IsPrimitiveTask(const FHTNPolicy::FTaskID TaskID) const
```

Результат определяет оператор < для левого операнда TaskID и правого операнда FirstCompositeTaskID.

AST · строки 187–190

```
189 Возвращает TaskID < FirstCompositeTaskID
```

<a id="sym-28016"></a>

## FHTNDomain::IsCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 191 · function

```
bool FHTNDomain::IsCompositeTask(const FHTNPolicy::FTaskID TaskID) const
```

AST · строки 191–194

```
193 Возвращает !IsPrimitiveTask(TaskID)
```

<a id="sym-28017"></a>

## FHTNDomain::GetPrimitiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 196 · function

```
const FHTNPrimitiveTask & FHTNDomain::GetPrimitiveTask(const FHTNPolicy::FTaskID TaskID) const
```

Границы Ctags · строки 196–199

```
198 Возвращает *((const FHTNPrimitiveTask*)(&RawData[TaskID]))
```

<a id="sym-28018"></a>

## FHTNDomain::GetCompositeTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 201 · function

```
const FHTNCompositeTask & FHTNDomain::GetCompositeTask(const FHTNPolicy::FTaskID TaskID) const
```

Границы Ctags · строки 201–204

```
203 Возвращает *((const FHTNCompositeTask*)(&RawData[TaskID]))
```

<a id="sym-28019"></a>

## FHTNDomain::GetTaskName

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 207 · prototype

```
FName FHTNDomain::GetTaskName(const FHTNPolicy::FTaskID TaskID) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27952)

Комментарий исходника

```
@note this information is available only if WITH_HTN_DEBUG
```

<a id="sym-28020"></a>

## FHTNDomain::GetRootTaskID

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 209 · function

```
FHTNPolicy::FTaskID FHTNDomain::GetRootTaskID() const
```

AST · строки 209–209

```
209 Возвращает RootTaskID
```

<a id="sym-28021"></a>

## FHTNDomain::IsEmpty

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 210 · function

```
bool FHTNDomain::IsEmpty() const
```

AST · строки 210–210

```
210 Возвращает (RawData == nullptr)
```

<a id="sym-28022"></a>

## FHTNDomain::ReleaseRawData

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 214 · prototype

```
void FHTNDomain::ReleaseRawData()
```

[Разбор связанной реализации](symbols-0028.md#sym-27949)

<a id="sym-28023"></a>

## FHTNDomain::Reset

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 227 · prototype

```
void FHTNDomain::Reset()
```

[Разбор связанной реализации](symbols-0028.md#sym-27950)

<a id="sym-28024"></a>

## FHTNWorldState::FHTNWorldState

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 233 · prototype

```
FHTNWorldState::FHTNWorldState(const uint32 WorldStateSize=128)
```

[Разбор связанной реализации](symbols-0028.md#sym-27923)

<a id="sym-28025"></a>

## FHTNWorldState::~FHTNWorldState

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 234 · prototype

```
FHTNWorldState::~FHTNWorldState()
```

[Разбор связанной реализации](symbols-0028.md#sym-27924)

<a id="sym-28026"></a>

## FHTNWorldState::Reinit

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 236 · prototype

```
void FHTNWorldState::Reinit(const uint32 NewWorldStateSize=128)
```

[Разбор связанной реализации](symbols-0028.md#sym-27925)

<a id="sym-28027"></a>

## FHTNWorldState::CheckCondition

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 238 · prototype

```
bool FHTNWorldState::CheckCondition(const FHTNCondition & Condition) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27942)

<a id="sym-28028"></a>

## FHTNWorldState::CheckConditions

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 239 · function

```
bool FHTNWorldState::CheckConditions(const FHTNCondition * Conditions,const int32 ConditionsCount) const
```

AST · строки 239–249

```
241 Цикл — for (int32 ConditionIndex = 0; ConditionIndex < ConditionsCount; ++ConditionIndex)
243   Если (CheckCondition(Conditions[ConditionIndex]) == false)
245     Возвращает false
248 Возвращает true
```

<a id="sym-28029"></a>

## FHTNWorldState::ApplyEffect

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 251 · prototype

```
void FHTNWorldState::ApplyEffect(const FHTNEffect & Effect)
```

[Разбор связанной реализации](symbols-0028.md#sym-27943)

<a id="sym-28030"></a>

## FHTNWorldState::ApplyEffects

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 252 · function

```
void FHTNWorldState::ApplyEffects(const FHTNEffect * Effects,const int32 EffectsCount)
```

AST · строки 252–258

```
254 Цикл — for (int32 EffectIndex = 0; EffectIndex < EffectsCount; ++EffectIndex)
256   Вызывает ApplyEffect(Effects[EffectIndex])
```

<a id="sym-28031"></a>

## FHTNWorldState::GetValue

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 260 · prototype

```
bool FHTNWorldState::GetValue(const FHTNPolicy::FWSKey Key,FHTNPolicy::FWSValue & OutValue) const
```

[Разбор связанной реализации](symbols-0028.md#sym-27944)

<a id="sym-28032"></a>

## FHTNWorldState::GetValueUnsafe

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 261 · function

```
FHTNPolicy::FWSValue FHTNWorldState::GetValueUnsafe(const FHTNPolicy::FWSKey Key) const
```

Возвращает результат индексирования Values значением Key. Проверка допустимости индекса внутри оператора [] зависит от типа Values.

AST · строки 261–264

```
263 Возвращает Values[Key]
```

<a id="sym-28033"></a>

## FHTNWorldState::SetValue

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 266 · prototype

```
bool FHTNWorldState::SetValue(const FHTNPolicy::FWSKey Key,const FHTNPolicy::FWSValue InValue)
```

[Разбор связанной реализации](symbols-0028.md#sym-27945)

<a id="sym-28034"></a>

## FHTNWorldState::SetValueUnsafe

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 267 · function

```
void FHTNWorldState::SetValueUnsafe(const FHTNPolicy::FWSKey Key,const FHTNPolicy::FWSValue InValue)
```

AST · строки 267–270

```
269 Записывает в Values[Key] значение InValue
```

<a id="sym-28035"></a>

## FHTNWorldState::Shrink

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNDomain.h, строка 272 · function

```
void FHTNWorldState::Shrink()
```

Передаёт управление Values.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 272–272

```
272 Вызывает Values.Shrink()
```

<a id="sym-28036"></a>

## FHTNResult::Reset

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 13 · function

```
void FHTNResult::Reset()
```

AST · строки 13–17

```
15 Вызывает TaskIDs.Reset()
16 Вызывает ActionsSequence.Reset()
```

<a id="sym-28037"></a>

## FHTNResult::Set

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 18 · prototype

```
void FHTNResult::Set(const FHTNDomain & Domain,const TArray<FHTNPolicy::FTaskID> & TasksSequence)
```

[Разбор связанной реализации](symbols-0028.md#sym-27955)

<a id="sym-28038"></a>

## FHTNRestorePoint::FHTNRestorePoint

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 33 · function

```
FHTNRestorePoint::FHTNRestorePoint(const FHTNWorldState & InWorldState=FHTNWorldState ())
```

AST · строки 33–37

```
34 Инициализирует — : WorldState(InWorldState), NextMethod(0), ActiveTask(FHTNPolicy::InvalidTaskID)
36 Вызывает Plan.Reserve(InitialPlanSize)
```

<a id="sym-28039"></a>

## FHTNRestorePoint::FHTNRestorePoint

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 39 · function

```
FHTNRestorePoint::FHTNRestorePoint(const FHTNRestorePoint & PreviousPoint,const FHTNPolicy::FTaskID CurrentTask,const int32 InNextMethod)
```

AST · строки 39–41

```
40 Инициализирует — : WorldState(PreviousPoint.WorldState), Plan(PreviousPoint.Plan), NextMethod(InNextMethod), ActiveTask(CurrentTask)
41 Пустое тело функции.
```

<a id="sym-28040"></a>

## FHTNPlanner::FHTNPlanner

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 51 · prototype

```
FHTNPlanner::FHTNPlanner()
```

[Разбор связанной реализации](symbols-0028.md#sym-27953)

<a id="sym-28041"></a>

## FHTNPlanner::GeneratePlan

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 52 · prototype

```
bool FHTNPlanner::GeneratePlan(const FHTNDomain & Domain,const FHTNWorldState & InitialWorldState,FHTNResult & Result,const FName & StartTaskName=NAME_None)
```

[Разбор связанной реализации](symbols-0028.md#sym-27954)

<a id="sym-28042"></a>

## FHTNPlanner::GetWorldState

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 53 · function

```
const FHTNWorldState & FHTNPlanner::GetWorldState() const
```

Границы Ctags · строки 53–53

```
53 Возвращает CurrentState.WorldState
```

<a id="sym-28043"></a>

## FHTNPlanner::CurrentWorldState

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 56 · function

```
FHTNWorldState & FHTNPlanner::CurrentWorldState()
```

Границы Ctags · строки 56–56

```
56 Возвращает CurrentState.WorldState
```

<a id="sym-28044"></a>

## FHTNPlanner::RecordDecomposition

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 57 · function

```
void FHTNPlanner::RecordDecomposition(const FHTNPolicy::FTaskID CurrentTask,const int32 MethodIndex)
```

AST · строки 57–57

```
57 Вызывает RestorePoints.Push(FHTNRestorePoint(CurrentState, CurrentTask, MethodIndex))
```

<a id="sym-28045"></a>

## FHTNPlanner::RestoreDecomposition

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 58 · function

```
void FHTNPlanner::RestoreDecomposition()
```

AST · строки 58–58

```
58 Записывает в CurrentState значение RestorePoints.Pop(EAllowShrinking::No)
```

<a id="sym-28046"></a>

## FHTNPlanner::CanRollBack

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 59 · function

```
bool FHTNPlanner::CanRollBack() const
```

AST · строки 59–59

```
59 Возвращает RestorePoints.Num() > 0
```

<a id="sym-28047"></a>

## FHTNPlanner::GetMethodIndex

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 60 · function

```
int32 FHTNPlanner::GetMethodIndex() const
```

AST · строки 60–60

```
60 Возвращает CurrentState.NextMethod
```

<a id="sym-28048"></a>

## FHTNPlanner::GetActiveTask

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 61 · function

```
FHTNPolicy::FTaskID FHTNPlanner::GetActiveTask() const
```

AST · строки 61–61

```
61 Возвращает CurrentState.ActiveTask
```

<a id="sym-28049"></a>

## FHTNPlanner::GetPlan

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 62 · function

```
const TArray<FHTNPolicy::FTaskID> FHTNPlanner::GetPlan() const
```

AST · строки 62–62

```
62 Возвращает CurrentState.Plan
```

<a id="sym-28050"></a>

## FHTNPlanner::AddToPlan

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 63 · function

```
void FHTNPlanner::AddToPlan(const FHTNPolicy::FTaskID CurrentTask)
```

Передаёт управление CurrentState.Plan.Push с аргументами CurrentTask. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает CurrentState.Plan.Push(CurrentTask)
```

<a id="sym-28051"></a>

## FHTNPlanner::Reset

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlanner.h, строка 65 · function

```
void FHTNPlanner::Reset()
```

AST · строки 65–70

```
68 Вызывает RestorePoints.Reset()
69 Вызывает CurrentState.Plan.Reset()
```

<a id="sym-28052"></a>

## IHTNPlannerModule::Get

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlannerModule.h, строка 22 · function

```
IHTNPlannerModule & IHTNPlannerModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IHTNPlannerModule>("HTNPlannerModule")
```

<a id="sym-28053"></a>

## IHTNPlannerModule::IsAvailable

Plugins/AI/HTNPlanner/Source/HTNPlanner/Public/HTNPlannerModule.h, строка 32 · function

```
bool IHTNPlannerModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("HTNPlannerModule")
```

<a id="sym-28054"></a>

## FHTNTestBase::PopulateWorldState

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 22 · function

```
void FHTNTestBase::PopulateWorldState()
```

AST · строки 22–29

```
24 Цикл — for (int32 WSIndex = 0; WSIndex < int32(EMockHTNWorldState::MAX); ++WSIndex)
27   Вызывает WorldState.SetValueUnsafe(static_cast<FHTNPolicy::FWSKey>(WSIndex), WSIndex)
```

<a id="sym-28055"></a>

## FHTNTestBase::PopulateDomain

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 31 · function

```
void FHTNTestBase::PopulateDomain(const bool bCompile=true)
```

AST · строки 31–106

```
33 Вызывает DomainBuilder.SetRootName(TEXT("Root"))
35 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(TEXT("Root"));
37 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod( TArray<FHTNCondition>({ FHTNCondition(EMockHTNWorldState::EnemyHealth, EHTNWorldStateCheck::Greater).SetRHSAsValue(0) , FHTNCondition(EMockHTNWorldState::EnemyActor, EHTNWorldStateCheck::IsTrue) }));
42 Вызывает MethodsBuilder.AddTask(TEXT("AttackEnemy"))
45 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod();
46 Вызывает MethodsBuilder.AddTask(TEXT("FindPatrolPoint"))
47 Вызывает MethodsBuilder.AddTask(TEXT("NavigateToMoveDestination"))
51 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(TEXT("AttackEnemy"));
53 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod(FHTNCondition(EMockHTNWorldState::HasWeapon, EHTNWorldStateCheck::IsTrue));
54 Вызывает MethodsBuilder.AddTask(TEXT("NavigateToEnemy"))
55 Вызывает MethodsBuilder.AddTask(TEXT("UseWeapon"))
56 Вызывает MethodsBuilder.AddTask(TEXT("Root"))
59 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod();
60 Вызывает MethodsBuilder.AddTask(TEXT("FindWeapon"))
61 Вызывает MethodsBuilder.AddTask(TEXT("NavigateToWeapon"))
62 Вызывает MethodsBuilder.AddTask(TEXT("PickUp"))
63 Вызывает MethodsBuilder.AddTask(TEXT("AttackEnemy"))
67 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(TEXT("FindPatrolPoint"));
68 Вызывает PrimitiveTaskBuilder.SetOperator(EMockHTNTaskOperator::FindPatrolPoint, EMockHTNWorldState::MoveDestination)
71 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(TEXT("FindWeapon"));
72 Вызывает PrimitiveTaskBuilder.SetOperator(EMockHTNTaskOperator::FindWeapon, EMockHTNWorldState::PickupLocation)
75 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(TEXT("NavigateToMoveDestination"));
76 Вызывает PrimitiveTaskBuilder.SetOperator(EMockHTNTaskOperator::NavigateTo, EMockHTNWorldState::MoveDestination)
77 Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EMockHTNWorldState::CurrentLocation, EHTNWorldStateOperation::Set).SetRHSAsWSKey(EMockHTNWorldState::MoveDestination))
80 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(TEXT("NavigateToEnemy"));
81 Вызывает PrimitiveTaskBuilder.SetOperator(EMockHTNTaskOperator::NavigateTo, EMockHTNWorldState::EnemyActor)
82 Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EMockHTNWorldState::CurrentLocation, EHTNWorldStateOperation::Set).SetRHSAsWSKey(EMockHTNWorldState::EnemyActor))
83 Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EMockHTNWorldState::CanSeeEnemy, EHTNWorldStateOperation::Set).SetRHSAsValue(1))
86 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(TEXT("NavigateToWeapon"));
87 Вызывает PrimitiveTaskBuilder.SetOperator(EMockHTNTaskOperator::NavigateTo, EMockHTNWorldState::PickupLocation)
88 Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EMockHTNWorldState::CurrentLocation, EHTNWorldStateOperation::Set).SetRHSAsWSKey(EMockHTNWorldState::PickupLocation))
91 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(TEXT("PickUp"));
92 Вызывает PrimitiveTaskBuilder.SetOperator(EMockHTNTaskOperator::PickUp, EMockHTNWorldState::PickupLocation)
93 Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EMockHTNWorldState::HasWeapon, EHTNWorldStateOperation::Set).SetRHSAsValue(1))
96 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(TEXT("UseWeapon"));
97 Вызывает PrimitiveTaskBuilder.SetOperator(EMockHTNTaskOperator::UseWeapon, EMockHTNWorldState::EnemyActor)
98 Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EMockHTNWorldState::Ammo, EHTNWorldStateOperation::Decrease).SetRHSAsValue(1))
99 Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EMockHTNWorldState::EnemyHealth, EHTNWorldStateOperation::Decrease).SetRHSAsValue(1))
102 Если (bCompile)
104   Вызывает DomainBuilder.Compile()
```

<a id="sym-28056"></a>

## FAITest_HTNDomainBuilderBasics::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 113 · function

```
bool FAITest_HTNDomainBuilderBasics::InstantTest()
```

AST · строки 113–202

```
115 Объявляет — FHTNBuilder_Domain DomainBuilder;
117 Вызывает AITEST_TRUE("Initially DomainBuilder instance should be empty", DomainBuilder.CompositeTasks.Num() == 0 && DomainBuilder.PrimitiveTasks.Num() == 0)
119 Объявляет — const uint32 CompointTasksCount = 5;
120 Цикл — for (int32 CompositeTaskIndex = 0; CompositeTaskIndex < CompointTasksCount; ++CompositeTaskIndex)
122   Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(*FString::Printf(TEXT("c_%d"), CompositeTaskIndex));
123   Цикл — for (int32 MethodIndex = 0; MethodIndex < (CompositeTaskIndex % 3); ++MethodIndex)
125     Объявляет — FHTNBuilder_Method* MethodsBuilder = nullptr;
127     Если ((CompositeTaskIndex + MethodIndex) != 0)
129       Объявляет — TArray<FHTNCondition> Conditions;
130       Цикл — for (int32 ConditionIndex = 0; ConditionIndex < (CompositeTaskIndex % 3); ++ConditionIndex)
132         Вызывает Conditions.Add(FHTNCondition(ConditionIndex, EHTNWorldStateCheck(ConditionIndex)))
135       Записывает в MethodsBuilder значение &CompositeTaskBuilder.AddMethod(Conditions)
137     Иначе
140       Записывает в MethodsBuilder значение &CompositeTaskBuilder.AddMethod(FHTNCondition(0, EHTNWorldStateCheck(0)))
143     Цикл — for (int32 TaskIndex = 0; TaskIndex < (CompositeTaskIndex % 4); ++TaskIndex)
145       Вызывает MethodsBuilder->AddTask(*FString::Printf(TEXT("t_%d"), CompositeTaskIndex))
150 Цикл — for (int32 CompositeTaskIndex = 0; CompositeTaskIndex < DomainBuilder.CompositeTasks.Num(); ++CompositeTaskIndex)
152   Объявляет — FHTNBuilder_CompositeTask* CompositeTaskBuilder = DomainBuilder.CompositeTasks.Find(*FString::Printf(TEXT("c_%d"), CompositeTaskIndex));
153   Вызывает AITEST_TRUE(FString::Printf(TEXT("Failed to find Composite task c_%d that has just been added"), CompositeTaskIndex), CompositeTaskBuilder != nullptr)
155   Если (CompositeTaskBuilder != nullptr)
157     Вызывает AITEST_TRUE(FString::Printf(TEXT("Method count mismatch for c_%d"), CompositeTaskIndex), CompositeTaskBuilder->Methods.Num() == (CompositeTaskIndex % 3))
158     Цикл — for (int32 MethodIndex = 0; MethodIndex < CompositeTaskBuilder->Methods.Num(); ++MethodIndex)
160       Если ((CompositeTaskIndex + MethodIndex) != 0)
162         Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition count mismatch for c_%d[%d] method (array path)"), CompositeTaskIndex, MethodIndex) , CompositeTaskBuilder->Methods[MethodIndex].Conditions.Num() == (CompositeTaskIndex % 3))
165       Иначе
167         Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition count mismatch for c_%d[%d] method (single instance)"), CompositeTaskIndex, MethodIndex) , CompositeTaskBuilder->Methods[MethodIndex].Conditions.Num() == 1)
171       Вызывает AITEST_TRUE(FString::Printf(TEXT("Task count mismatch for c_%d[%d] method"), CompositeTaskIndex, MethodIndex) , CompositeTaskBuilder->Methods[MethodIndex].Tasks.Num() == (CompositeTaskIndex % 4))
177 Объявляет — const uint32 PrimitiveTasksCount = 4;
178 Цикл — for (int32 PrimitiveTaskIndex = 0; PrimitiveTaskIndex < PrimitiveTasksCount; ++PrimitiveTaskIndex)
180   Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTaskBuilder = DomainBuilder.AddPrimitiveTask(*FString::Printf(TEXT("p_%d"), PrimitiveTaskIndex));
181   Вызывает PrimitiveTaskBuilder.SetOperator(PrimitiveTaskIndex, PrimitiveTaskIndex * 2)
182   Цикл — for (int32 EffectIndex = 0; EffectIndex < (PrimitiveTaskIndex % 3); ++EffectIndex)
184     Вызывает PrimitiveTaskBuilder.AddEffect(FHTNEffect(EffectIndex, EHTNWorldStateOperation::Set))
188 Вызывает AITEST_TRUE("Wrong number of primitive tasks added", DomainBuilder.PrimitiveTasks.Num() == PrimitiveTasksCount)
189 Цикл — for (int32 PrimitiveTaskIndex = 0; PrimitiveTaskIndex < PrimitiveTasksCount; ++PrimitiveTaskIndex)
191   Объявляет — FHTNBuilder_PrimitiveTask* PrimitiveTaskBuilder = DomainBuilder.PrimitiveTasks.Find(*FString::Printf(TEXT("p_%d"), PrimitiveTaskIndex));
192   Вызывает AITEST_TRUE(FString::Printf(TEXT("Failed to find primitive task p_%d that has just been added"), PrimitiveTaskIndex), PrimitiveTaskBuilder != nullptr)
194   Если (PrimitiveTaskBuilder)
196     Вызывает AITEST_TRUE(FString::Printf(TEXT("Primitive task p_%d operator is wrong"), PrimitiveTasksCount), PrimitiveTaskBuilder->ActionID == PrimitiveTaskIndex)
197     Вызывает AITEST_TRUE(FString::Printf(TEXT("Primitive task p_%d effects count is wrong"), PrimitiveTasksCount), PrimitiveTaskBuilder->Effects.Num() == (PrimitiveTaskIndex % 3))
201 Возвращает true
```

<a id="sym-28057"></a>

## FAITest_HTNBuildDomain::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 208 · function

```
bool FAITest_HTNBuildDomain::InstantTest()
```

AST · строки 208–228

```
210 Вызывает PopulateDomain()
212 Вызывает AITEST_TRUE("DomainBuilder stores wrong number of primitive tasks", DomainBuilder.PrimitiveTasks.Num() == 7)
213 Вызывает AITEST_TRUE("DomainBuilder stores wrong number of Composite tasks", DomainBuilder.CompositeTasks.Num() == 2)
215 Объявляет — FHTNBuilder_CompositeTask* RootBuilder = DomainBuilder.GetRootAsCompositeTask();
216 Вызывает AITEST_TRUE("Root task should be set", RootBuilder != nullptr)
217 Если (RootBuilder && RootBuilder->Methods.Num() > 0)
219   Вызывает AITEST_TRUE("Root task\'s method [0] should be configured to have two conditions", RootBuilder->Methods[0].Conditions.Num() == 2)
222 Объявляет — TArray<FHTNBuilder_CompositeTask> CompositeTasks;
223 Вызывает DomainBuilder.CompositeTasks.GenerateValueArray(CompositeTasks)
224 Вызывает AITEST_TRUE("DomainBuilder stores wrong number of methods for the first Composite task", CompositeTasks[0].Methods.Num() == 2)
225 Вызывает AITEST_TRUE("DomainBuilder stores wrong number of methods for the second Composite task", CompositeTasks[1].Methods.Num() == 2)
227 Возвращает true
```

<a id="sym-28058"></a>

## FAITest_HTNPlanning::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 234 · function

```
bool FAITest_HTNPlanning::InstantTest()
```

AST · строки 234–265

```
236 Объявляет — FHTNResult Result;
238 Вызывает Planner.GeneratePlan(*(DomainBuilder.DomainInstance), WorldState, Result)
239 Вызывает AITEST_TRUE("Planning with an empty domain should result in an empty plan", Result.TaskIDs.Num() == 0)
241 Вызывает PopulateDomain()
243 Вызывает Planner.GeneratePlan(*(DomainBuilder.DomainInstance), WorldState, Result)
245 Объявляет — TArray<FHTNBuilder_CompositeTask> CompositeTasks;
246 Вызывает DomainBuilder.CompositeTasks.GenerateValueArray(CompositeTasks)
248 Вызывает AITEST_TRUE("Patrol plan should be same length as the last methods of the root Composite task", CompositeTasks[0].Methods.Last().Tasks.Num() == Result.TaskIDs.Num())
249 Цикл — for (int32 TaskIndex = 0; TaskIndex < Result.TaskIDs.Num(); ++TaskIndex)
251   Объявляет — const FHTNPolicy::FTaskID TaskID = Result.TaskIDs[TaskIndex];
252   Вызывает AITEST_TRUE("Patrol plan element mismatch", TaskID == DomainBuilder.DomainInstance->FindTaskID(CompositeTasks[0].Methods.Last().Tasks[TaskIndex]))
255 Объявляет — const FHTNDomain EmptyDomain;
256 Вызывает Planner.GeneratePlan(EmptyDomain, WorldState, Result)
257 Вызывает AITEST_TRUE("Reusing previous planning result with an empty domain should result in an empty plan", Result.TaskIDs.Num() == 0)
259 Вызывает WorldState.ApplyEffect(FHTNEffect(EMockHTNWorldState::EnemyHealth, EHTNWorldStateOperation::Set).SetRHSAsValue(1))
260 Вызывает WorldState.ApplyEffect(FHTNEffect(EMockHTNWorldState::EnemyActor, EHTNWorldStateOperation::Set).SetRHSAsValue(1))
261 Вызывает Planner.GeneratePlan(*(DomainBuilder.DomainInstance), WorldState, Result)
262 Вызывает AITEST_TRUE("", Result.TaskIDs.Num() > 0)
264 Возвращает true
```

<a id="sym-28059"></a>

## FAITest_HTNPlanningRollback::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 271 · function

```
bool FAITest_HTNPlanningRollback::InstantTest()
```

AST · строки 271–315

```
273 Объявляет — FHTNResult Result;
280 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(NAME_None);
282 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod();
283 Вызывает MethodsBuilder.AddTask(TEXT("FailedComposite"))
286 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod();
287 Вызывает MethodsBuilder.AddTask(TEXT("SuccessfulComposite"))
291 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(TEXT("FailedComposite"));
293 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod(FHTNCondition(0, EHTNWorldStateCheck::Greater).SetRHSAsValue(0));
294 Вызывает MethodsBuilder.AddTask(TEXT("DummyPrimitive1"))
298 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(TEXT("SuccessfulComposite"));
300 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod(FHTNCondition(0, EHTNWorldStateCheck::Equal).SetRHSAsValue(0));
301 Вызывает MethodsBuilder.AddTask(TEXT("DummyPrimitive2"))
304 Вызывает DomainBuilder.AddPrimitiveTask(TEXT("DummyPrimitive1"))
305 Объявляет — const FName DummyPrimitiveName2 = TEXT("DummyPrimitive2");
306 Вызывает DomainBuilder.AddPrimitiveTask(DummyPrimitiveName2)
308 Вызывает DomainBuilder.Compile()
310 Вызывает Planner.GeneratePlan(*(DomainBuilder.DomainInstance), WorldState, Result)
311 Вызывает AITEST_TRUE("First Rollback plan should consist of one task, DummyPrimitive2", Result.TaskIDs.Num() == 1 && FHTNDebug::GetTaskName(DomainBuilder, Result.TaskIDs[0]) == DummyPrimitiveName2)
314 Возвращает true
```

<a id="sym-28060"></a>

## FAITest_HTNDecompileDomain::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 321 · function

```
bool FAITest_HTNDecompileDomain::InstantTest()
```

AST · строки 321–334

```
323 Вызывает AITEST_TRUE("Compiling an empty domain is allowed", DomainBuilder.Compile())
325 Вызывает PopulateDomain()
327 Объявляет — FHTNBuilder_Domain DomainBuilder2(DomainBuilder.DomainInstance);
328 Вызывает DomainBuilder2.Decompile()
329 Объявляет — const FString OriginalDescription = DomainBuilder.GetDebugDescription();
330 Объявляет — const FString DecompiledDescription = DomainBuilder2.GetDebugDescription();
332 Вызывает AITEST_TRUE("Decompilation should result in identical DomainBuilder", OriginalDescription.Equals(DecompiledDescription))
333 Возвращает true
```

<a id="sym-28061"></a>

## FAITest_HTNDomainCompilationIssues::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 340 · function

```
bool FAITest_HTNDomainCompilationIssues::InstantTest()
```

AST · строки 340–357

```
342 Объявляет — const FName MissingTaskName = TEXT("MissingTask");
344 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(TEXT("Root"));
346 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod();
347 Вызывает MethodsBuilder.AddTask(MissingTaskName)
350 Вызывает AITEST_FALSE("Domain with missing tasks should not compile", DomainBuilder.Compile())
351 Вызывает AITEST_TRUE("Domain should be empty after a failed compilation", DomainBuilder.DomainInstance->IsEmpty())
353 Вызывает DomainBuilder.AddPrimitiveTask(MissingTaskName)
354 Вызывает AITEST_TRUE("After adding missing task domain should compile just fine", DomainBuilder.Compile())
355 Вызывает AITEST_FALSE("Domain should not be empty after a successful compilation", DomainBuilder.DomainInstance->IsEmpty())
356 Возвращает true
```

<a id="sym-28062"></a>

## FAITest_HTNWorldRepresentation::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 363 · function

```
bool FAITest_HTNWorldRepresentation::InstantTest()
```

AST · строки 363–416

```
365 Цикл — for (int32 WSIndex = 0; WSIndex < int32(EMockHTNWorldState::MAX); ++WSIndex)
367   Объявляет — FHTNPolicy::FWSValue Value;
368   Вызывает AITEST_TRUE("Retrieving known values from the WorldState instance", WorldState.GetValue(static_cast<FHTNPolicy::FWSKey>(WSIndex), Value) && Value == FHTNPolicy::DefaultValue)
371 Вызывает PopulateWorldState()
373 Объявляет — const uint32 ReferenceValue = 3;
374 Цикл — for (int32 WSIndex = 0; WSIndex < int32(EMockHTNWorldState::MAX); ++WSIndex)
376   Объявляет — FHTNPolicy::FWSValue Value;
377   Вызывает AITEST_TRUE("Retrieving known values from the WorldState instance", WorldState.GetValue(static_cast<FHTNPolicy::FWSKey>(WSIndex), Value) && Value == WSIndex)
379   Цикл — for (int32 OpIndex = 0; OpIndex < int32(EHTNWorldStateCheck::MAX); ++OpIndex)
381     Объявляет — const EHTNWorldStateCheck OpCode = EHTNWorldStateCheck(OpIndex);
382     Объявляет — bool bExpectedResult = false;
384     Выбор ветви — switch (OpCode)
386       Ветка EHTNWorldStateCheck::Less
387         Записывает в bExpectedResult значение Value < ReferenceValue
388         Выходит из ближайшего цикла или switch — break;
389       Ветка EHTNWorldStateCheck::LessOrEqual
390         Записывает в bExpectedResult значение Value <= ReferenceValue
391         Выходит из ближайшего цикла или switch — break;
392       Ветка EHTNWorldStateCheck::Equal
393         Записывает в bExpectedResult значение Value == ReferenceValue
394         Выходит из ближайшего цикла или switch — break;
395       Ветка EHTNWorldStateCheck::NotEqual
396         Записывает в bExpectedResult значение Value != ReferenceValue
397         Выходит из ближайшего цикла или switch — break;
398       Ветка EHTNWorldStateCheck::GreaterOrEqual
399         Записывает в bExpectedResult значение Value >= ReferenceValue
400         Выходит из ближайшего цикла или switch — break;
401       Ветка EHTNWorldStateCheck::Greater
402         Записывает в bExpectedResult значение Value > ReferenceValue
403         Выходит из ближайшего цикла или switch — break;
404       Ветка EHTNWorldStateCheck::IsTrue
405         Записывает в bExpectedResult значение (Value != 0)
406         Выходит из ближайшего цикла или switch — break;
407       Ветка default
408         Вызывает AITEST_TRUE("Unhanled operation ID!", true)
411     Объявляет — FString Message = FString::Printf(TEXT("Testing %s on %d"), *FHTNDebug::HTNWorldStateCheckToString(OpCode), Value);
412     Вызывает AITEST_TRUE(Message, WorldState.CheckCondition(FHTNCondition(WSIndex, OpCode).SetRHSAsValue(ReferenceValue)) == bExpectedResult)
415 Возвращает true
```

<a id="sym-28063"></a>

## FAITest_HTNCondition::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 422 · function

```
bool FAITest_HTNCondition::InstantTest()
```

AST · строки 422–463

```
424 Вызывает PopulateWorldState()
426 Объявляет — const uint32 ReferenceValue = 3;
428 Цикл — for (int32 WSIndex = 0; WSIndex < int32(EMockHTNWorldState::MAX); ++WSIndex)
430   Цикл — for (int32 Value = 0; Value < int32(EMockHTNWorldState::MAX); ++Value)
432     Объявляет — const FHTNPolicy::FWSValue AsValue = FHTNPolicy::FWSValue(Value);
433     Объявляет — const FHTNPolicy::FWSKey AsKey = FHTNPolicy::FWSKey(Value);
435     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] < %d"), WSIndex, AsValue) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::Less).SetRHSAsValue(AsValue)) == (WSIndex < AsValue))
437     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] <= %d"), WSIndex, AsValue) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::LessOrEqual).SetRHSAsValue(AsValue)) == (WSIndex <= AsValue))
439     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] == %d"), WSIndex, AsValue) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::Equal).SetRHSAsValue(AsValue)) == (WSIndex == AsValue))
441     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] != %d"), WSIndex, AsValue) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::NotEqual).SetRHSAsValue(AsValue)) == (WSIndex != AsValue))
443     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] >= %d"), WSIndex, AsValue) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::GreaterOrEqual).SetRHSAsValue(AsValue)) == (WSIndex >= AsValue))
445     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] > %d"), WSIndex, AsValue) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::Greater).SetRHSAsValue(AsValue)) == (WSIndex > AsValue))
448     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] < WS[%d]"), WSIndex, AsKey) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::Less).SetRHSAsWSKey(AsKey)) == (WSIndex < AsKey))
450     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] <= WS[%d]"), WSIndex, AsKey) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::LessOrEqual).SetRHSAsWSKey(AsKey)) == (WSIndex <= AsKey))
452     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] == WS[%d]"), WSIndex, AsKey) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::Equal).SetRHSAsWSKey(AsKey)) == (WSIndex == AsKey))
454     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] != WS[%d]"), WSIndex, AsKey) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::NotEqual).SetRHSAsWSKey(AsKey)) == (WSIndex != AsKey))
456     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] >= WS[%d]"), WSIndex, AsKey) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::GreaterOrEqual).SetRHSAsWSKey(AsKey)) == (WSIndex >= AsKey))
458     Вызывает AITEST_TRUE(FString::Printf(TEXT("Condition WS[%d] > WS[%d]"), WSIndex, AsKey) , WorldState.CheckCondition(FHTNCondition(WSIndex, EHTNWorldStateCheck::Greater).SetRHSAsWSKey(AsKey)) == (WSIndex > AsKey))
462 Возвращает true
```

<a id="sym-28064"></a>

## FAITest_HTNMethodSelection::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 469 · function

```
bool FAITest_HTNMethodSelection::InstantTest()
```

AST · строки 469–478

```
471 Объявляет — FHTNDomain Domain;
477 Возвращает true
```

<a id="sym-28065"></a>

## FAITest_HTNTrivialPlanning::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 484 · function

```
bool FAITest_HTNTrivialPlanning::InstantTest()
```

AST · строки 484–495

```
488 Объявляет — TArray<FHTNCondition> Conditions;
494 Возвращает true
```

<a id="sym-28066"></a>

## FAITest_HTNExtendingDomain::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 501 · function

```
bool FAITest_HTNExtendingDomain::InstantTest()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 501–510

```
509 Возвращает true
```

<a id="sym-28067"></a>

## FAITest_HTNCustomWSCheck::CustomCheck

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 517 · function

```
bool FAITest_HTNCustomWSCheck::CustomCheck(const FHTNPolicy::FWSValue * Values,const FHTNCondition & Condition)
```

AST · строки 517–521

```
519 Записывает в bCheckFunctionRun значение true
520 Возвращает true
```

<a id="sym-28068"></a>

## FAITest_HTNCustomWSCheck::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 523 · function

```
bool FAITest_HTNCustomWSCheck::InstantTest()
```

AST · строки 523–543

```
525 Объявляет — const uint32 CustomCheckID = FHTNWorldStateOperations::RegisterCustomCheckType(&FAITest_HTNCustomWSCheck::CustomCheck, TEXT("CustomCheck"));
527 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(NAME_None);
529 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod(FHTNCondition(0, IntCastChecked<FHTNPolicy::FWSOperationID>(CustomCheckID)));
530 Вызывает MethodsBuilder.AddTask(TEXT("Task1"))
532 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTask = DomainBuilder.AddPrimitiveTask(TEXT("Task1"));
534 Вызывает DomainBuilder.Compile()
536 Объявляет — FHTNResult Result;
537 Вызывает Planner.GeneratePlan(*DomainBuilder.DomainInstance, WorldState, Result)
539 Вызывает AITEST_TRUE("Custom check has been exeduted", bCheckFunctionRun)
540 Вызывает AITEST_TRUE("The custom check should allow for construction of the plan", Result.TaskIDs.Num() == 1)
542 Возвращает true
```

<a id="sym-28069"></a>

## FAITest_HTNCustomWSOperation::CustomOperation

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 551 · function

```
void FAITest_HTNCustomWSOperation::CustomOperation(FHTNPolicy::FWSValue * Values,const FHTNEffect & Effect)
```

AST · строки 551–555

```
553 Операция — ++StaticValue
554 Записывает в Values[Effect.KeyLeftHand] значение StaticValue * 1024
```

<a id="sym-28070"></a>

## FAITest_HTNCustomWSOperation::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 557 · function

```
bool FAITest_HTNCustomWSOperation::InstantTest()
```

AST · строки 557–580

```
559 Объявляет — const uint32 CustomOperationID = FHTNWorldStateOperations::RegisterCustomOperationType(&FAITest_HTNCustomWSOperation::CustomOperation, TEXT("CustomOperation"));
561 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(NAME_None);
563 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod();
564 Вызывает MethodsBuilder.AddTask(TEXT("Task1"))
566 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTask = DomainBuilder.AddPrimitiveTask(TEXT("Task1"));
567 Вызывает PrimitiveTask.AddEffect(FHTNEffect(0, IntCastChecked<FHTNPolicy::FWSOperationID>(CustomOperationID)))
568 Вызывает PrimitiveTask.AddEffect(FHTNEffect(2, IntCastChecked<FHTNPolicy::FWSOperationID>(CustomOperationID)))
570 Вызывает DomainBuilder.Compile()
572 Объявляет — FHTNResult Result;
573 Вызывает Planner.GeneratePlan(*DomainBuilder.DomainInstance, WorldState, Result)
575 Вызывает AITEST_TRUE("Custom Operation has been exeduted", StaticValue == 2)
576 Вызывает AITEST_TRUE("Checking custom effect on key 0", Planner.GetWorldState().GetValueUnsafe(0) == 1024)
577 Вызывает AITEST_TRUE("Checking custom effect on key 0", Planner.GetWorldState().GetValueUnsafe(2) == 1024 * 2)
579 Возвращает true
```

<a id="sym-28071"></a>

## FAITest_HTNOperatorsOfGeneratedPlan::InstantTest

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Private/HTNTest.cpp, строка 588 · function

```
bool FAITest_HTNOperatorsOfGeneratedPlan::InstantTest()
```

AST · строки 588–619

```
590 Объявляет — FHTNBuilder_CompositeTask& CompositeTaskBuilder = DomainBuilder.AddCompositeTask(NAME_None);
592 Объявляет — FHTNBuilder_Method& MethodsBuilder = CompositeTaskBuilder.AddMethod();
593 Вызывает MethodsBuilder.AddTask(TEXT("Task2"))
594 Вызывает MethodsBuilder.AddTask(TEXT("Task1"))
596 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTask1 = DomainBuilder.AddPrimitiveTask(TEXT("Task1"));
597 Вызывает PrimitiveTask1.SetOperator(1, 2)
598 Объявляет — FHTNBuilder_PrimitiveTask& PrimitiveTask2 = DomainBuilder.AddPrimitiveTask(TEXT("Task2"));
599 Вызывает PrimitiveTask2.SetOperator(3, 4)
601 Вызывает DomainBuilder.Compile()
603 Объявляет — FHTNResult Result;
604 Вызывает Planner.GeneratePlan(*DomainBuilder.DomainInstance, WorldState, Result)
606 Вызывает AITEST_TRUE("Plan should contain two elements", Result.TaskIDs.Num() == 2)
607 Если (Result.TaskIDs.Num() >= 2)
609   Объявляет — const FHTNPolicy::FTaskID TaskID1 = DomainBuilder.DomainInstance->FindTaskID(TEXT("Task1"));
610   Объявляет — const FHTNPolicy::FTaskID TaskID2 = DomainBuilder.DomainInstance->FindTaskID(TEXT("Task2"));
611   Вызывает AITEST_TRUE("Task2 should be the first one", Result.TaskIDs[0] == TaskID2)
612   Вызывает AITEST_TRUE("Task2 action should be the first one", Result.ActionsSequence[0].ActionID == 3 && Result.ActionsSequence[0].Parameter == 4)
613   Вызывает AITEST_TRUE("Task1 should be the second one", Result.TaskIDs[1] == TaskID1)
614   Вызывает AITEST_TRUE("Task1 action should be the first one", Result.ActionsSequence[1].ActionID == 1 && Result.ActionsSequence[1].Parameter == 2)
618 Возвращает true
```

<a id="sym-28072"></a>

## IHTNTestSuiteModule::Get

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Public/HTNTestSuiteModule.h, строка 22 · function

```
IHTNTestSuiteModule & IHTNTestSuiteModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IHTNTestSuiteModule>("HTNTestSuiteModule")
```

<a id="sym-28073"></a>

## IHTNTestSuiteModule::IsAvailable

Plugins/AI/HTNPlanner/Source/HTNTestSuite/Public/HTNTestSuiteModule.h, строка 32 · function

```
bool IHTNTestSuiteModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("HTNTestSuiteModule")
```

<a id="sym-28074"></a>

## UMLAdapterActuator::UMLAdapterActuator

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator.cpp, строка 13 · function

```
UMLAdapterActuator::UMLAdapterActuator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в ElementID значение FMLAdapter::InvalidActuatorID
```

<a id="sym-28075"></a>

## UMLAdapterActuator::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator.cpp, строка 19 · function

```
void UMLAdapterActuator::PostInitProperties()
```

AST · строки 19–36

```
21 Вызывает Super::PostInitProperties()
23 Если (HasAnyFlags(RF_ClassDefaultObject))
25   Если (GetClass()->HasAnyClassFlags(CLASS_Abstract) == false)
27     Записывает в ElementID значение NextActuatorID++
30 Иначе
32   Объявляет — const UMLAdapterActuator* CDO = GetDefault<UMLAdapterActuator>(GetClass());
34   Записывает в ElementID значение CDO->ElementID
```

<a id="sym-28076"></a>

## UMLAdapterActuator_Camera::UMLAdapterActuator_Camera

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_Camera.cpp, строка 23 · function

```
UMLAdapterActuator_Camera::UMLAdapterActuator_Camera(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–27

```
25 Записывает в bVectorMode значение true
26 Записывает в bConsumeData значение true
```

<a id="sym-28077"></a>

## UMLAdapterActuator_Camera::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_Camera.cpp, строка 29 · function

```
void UMLAdapterActuator_Camera::Configure(const TMap<FName,FString> & Params)
```

AST · строки 29–41

```
31 Вызывает Super::Configure(Params)
33 Объявляет — const FName NAME_Mode = TEXT("mode");
34 Объявляет — const FString* ModeValue = Params.Find(NAME_Mode);
35 Если (ModeValue != nullptr)
37   Записывает в bVectorMode значение (ModeValue->Find(TEXT("vector")) != INDEX_NONE)
40 Вызывает UpdateSpaceDef()
```

<a id="sym-28078"></a>

## UMLAdapterActuator_Camera::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_Camera.cpp, строка 43 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterActuator_Camera::ConstructSpaceDef() const
```

AST · строки 43–50

```
45 Объявляет — static const float MaxFPS = 24.f;
46 Объявляет — FMLAdapter::FSpace* Result = bVectorMode ? new FMLAdapter::FSpace_Box({ 3 }) : new FMLAdapter::FSpace_Box({ 2 }, -360.f * MaxFPS, 360.f * MaxFPS);
49 Возвращает MakeShareable(Result)
```

<a id="sym-28079"></a>

## UMLAdapterActuator_Camera::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_Camera.cpp, строка 52 · function

```
void UMLAdapterActuator_Camera::Act(const float DeltaTime)
```

AST · строки 52–81

```
54 Объявляет — APlayerController* PC = Cast<APlayerController>(GetAgent().GetAvatar());
55 Вызывает ensure(PC != nullptr || GetAgent().GetAvatar() == nullptr)
56 Если (PC == nullptr)
58   Завершает вызов без значения
61 Объявляет — FRotator Rotation = FRotator::ZeroRotator;
63 Объявляет — FScopeLock Lock(&ActionCS);
64 Записывает в Rotation значение HeadingRotator
65 Если (bVectorMode)
67   Записывает в Rotation значение HeadingVector.Rotation()
69 Если (bConsumeData)
71   Записывает в HeadingRotator значение FRotator::ZeroRotator
72   Записывает в HeadingVector значение FVector::ForwardVector
76 Если (!FMLAdapterActuatorCameraTweakables::bSkipActing)
78   Вызывает PC->AddPitchInput(Rotation.Pitch * DeltaTime)
79   Вызывает PC->AddYawInput(Rotation.Yaw * DeltaTime)
```

<a id="sym-28080"></a>

## UMLAdapterActuator_Camera::DigestInputData

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_Camera.cpp, строка 83 · function

```
void UMLAdapterActuator_Camera::DigestInputData(FMLAdapterMemoryReader & ValueStream)
```

AST · строки 83–100

```
85 Объявляет — FScopeLock Lock(&ActionCS);
86 Если (bVectorMode)
88   Объявляет — FVector3f HeadingVector3f;
89   Операция — ValueStream << HeadingVector3f
90   Записывает в HeadingVector значение FVector(HeadingVector3f)
92 Иначе
94   Объявляет — float Pitch;
95   Объявляет — float Yaw;
96   Операция — ValueStream << Pitch << Yaw
97   Записывает в HeadingRotator.Pitch значение Pitch
98   Записывает в HeadingRotator.Yaw значение Yaw
```

<a id="sym-28081"></a>

## UMLAdapterActuator_Camera::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_Camera.cpp, строка 104 · function

```
void UMLAdapterActuator_Camera::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 104–114

```
106 Объявляет — FRotator Rotation = HeadingRotator;
107 Если (bVectorMode)
109   Записывает в Rotation значение HeadingVector.Rotation()
112 Записывает в DebugRuntimeString значение FString::Printf(TEXT("[%.2f, %2.f]"), Rotation.Pitch, Rotation.Yaw)
113 Вызывает Super::DescribeSelfToGameplayDebugger(DebuggerCategory)
```

<a id="sym-28082"></a>

## UMLAdapterActuator_EnhancedInput::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_EnhancedInput.cpp, строка 16 · function

```
void UMLAdapterActuator_EnhancedInput::Configure(const TMap<FName,FString> & Params)
```

AST · строки 16–28

```
18 Вызывает Super::Configure(Params)
20 Объявляет — const FName NAME_bClearActionOnUse = TEXT("bClearActionOnUse");
21 Объявляет — const FString* bClearActionOnUseValue = Params.Find(NAME_bClearActionOnUse);
22 Если (bClearActionOnUseValue != nullptr)
24   Записывает в bClearActionOnUse значение (*bClearActionOnUseValue != "0")
27 Вызывает UpdateSpaceDef()
```

<a id="sym-28083"></a>

## UMLAdapterActuator_EnhancedInput::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_EnhancedInput.cpp, строка 30 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterActuator_EnhancedInput::ConstructSpaceDef() const
```

Возвращает результат FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef с аргументами TrackedActions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef(TrackedActions)
```

<a id="sym-28084"></a>

## UMLAdapterActuator_EnhancedInput::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_EnhancedInput.cpp, строка 35 · function

```
void UMLAdapterActuator_EnhancedInput::Act(const float DeltaTime)
```

AST · строки 35–107

```
37 Объявляет — APlayerController* PC = Cast<APlayerController>(GetControllerAvatar());
38 Если (PC == nullptr)
40   Завершает вызов без значения
43 Объявляет — FScopeLock Lock(&ActionCS);
45 Если (InputData.IsEmpty())
47   Завершает вызов без значения
50 Вызывает checkf(InputData.Num() % SpaceDef->Num() == 0, TEXT("InputData contains an unexpected number of elements"))
52 Если (UEnhancedInputLocalPlayerSubsystem* Subsystem = ULocalPlayer::GetSubsystem<UEnhancedInputLocalPlayerSubsystem>(PC->GetLocalPlayer()))
54   Объявляет — UEnhancedPlayerInput* PlayerInput = Subsystem->GetPlayerInput();
56   Объявляет — int32 InputDataIndex = 0;
57   Цикл с условием — while (InputDataIndex != SpaceDef->Num()) // we might have to loop over all the actions multiple times if digesting is running faster than us
59     Перебор — for (const UInputAction* InputAction : TrackedActions)
61       Выбор ветви — switch (InputAction->ValueType)
63         Ветка EInputActionValueType::Boolean
65           Объявляет — bool Value = InputData[InputDataIndex] == 1.0f ? true : false;
66           Объявляет — FInputActionValue ActionValue(Value);
67           Вызывает PlayerInput->InjectInputForAction(InputAction, ActionValue)
68           Обновляет InputDataIndex операцией += с 1
69           Выходит из ближайшего цикла или switch — break;
71         Ветка EInputActionValueType::Axis1D
73           Объявляет — float Value = InputData[InputDataIndex];
74           Объявляет — FInputActionValue ActionValue(Value);
75           Вызывает PlayerInput->InjectInputForAction(InputAction, ActionValue)
76           Обновляет InputDataIndex операцией += с 1
77           Выходит из ближайшего цикла или switch — break;
79         Ветка EInputActionValueType::Axis2D
81           Объявляет — FVector2D Value(InputData[InputDataIndex], InputData[InputDataIndex + 1]);
82           Объявляет — FInputActionValue ActionValue(Value);
83           Вызывает PlayerInput->InjectInputForAction(InputAction, ActionValue)
84           Обновляет InputDataIndex операцией += с 2
85           Выходит из ближайшего цикла или switch — break;
87         Ветка EInputActionValueType::Axis3D
89           Объявляет — FVector Value(InputData[InputDataIndex], InputData[InputDataIndex + 1], InputData[InputDataIndex + 2]);
90           Объявляет — FInputActionValue ActionValue(Value);
91           Вызывает PlayerInput->InjectInputForAction(InputAction, ActionValue)
92           Обновляет InputDataIndex операцией += с 3
93           Выходит из ближайшего цикла или switch — break;
95         Ветка default
96           Вызывает checkf(false, TEXT("Unsupported value type for input action value!"))
97           Выходит из ближайшего цикла или switch — break;
103 Если (bClearActionOnUse)
105   Вызывает InputData.Empty(InputData.Num())
```

<a id="sym-28085"></a>

## UMLAdapterActuator_EnhancedInput::DigestInputData

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_EnhancedInput.cpp, строка 109 · function

```
void UMLAdapterActuator_EnhancedInput::DigestInputData(FMLAdapterMemoryReader & ValueStream)
```

AST · строки 109–130

```
111 Объявляет — FScopeLock Lock(&ActionCS);
113 Если (bClearActionOnUse)
115   Объявляет — const int32 OldSize = InputData.Num();
116   Вызывает InputData.AddUninitialized(SpaceDef->Num())
118   Вызывает ValueStream.Serialize(InputData.GetData() + OldSize, SpaceDef->Num() * sizeof(float))
120 Иначе
122   Если (InputData.Num() == 0)
124     Вызывает InputData.AddUninitialized(SpaceDef->Num())
128   Вызывает ValueStream.Serialize(InputData.GetData(), SpaceDef->Num() * sizeof(float))
```

<a id="sym-28086"></a>

## UMLAdapterActuator_InputKey::UMLAdapterActuator_InputKey

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_InputKey.cpp, строка 12 · function

```
UMLAdapterActuator_InputKey::UMLAdapterActuator_InputKey(const FObjectInitializer & ObjectInitializer)
```

Выполняет присваивание bIsMultiBinary из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в bIsMultiBinary значение false
```

<a id="sym-28087"></a>

## UMLAdapterActuator_InputKey::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_InputKey.cpp, строка 17 · function

```
void UMLAdapterActuator_InputKey::Configure(const TMap<FName,FString> & Params)
```

AST · строки 17–66

```
19 Вызывает Super::Configure(Params)
21 Объявляет — TArray<FName> IgnoreKeys;
22 Объявляет — const FName NAME_IgnoreKeys = TEXT("ignore_keys");
23 Объявляет — const FString* IgnoreKeysValue = Params.Find(NAME_IgnoreKeys);
24 Если (IgnoreKeysValue != nullptr)
26   Объявляет — TArray<FString> Tokens;
28   Вызывает IgnoreKeysValue->ParseIntoArrayWS(Tokens, TEXT(","))
29   Вызывает IgnoreKeys.Reserve(Tokens.Num())
30   Перебор — for (const FString& Token : Tokens)
32     Вызывает IgnoreKeys.Add(FName(Token))
36 Объявляет — TArray<FName> IgnoreActions;
37 Объявляет — const FName NAME_IgnoreActions = TEXT("ignore_actions");
38 Объявляет — const FString* IgnoreActionsValue = Params.Find(NAME_IgnoreActions);
39 Если (IgnoreActionsValue != nullptr)
41   Объявляет — TArray<FString> Tokens;
43   Вызывает IgnoreActionsValue->ParseIntoArrayWS(Tokens, TEXT(","))
44   Вызывает IgnoreActions.Reserve(Tokens.Num())
45   Перебор — for (const FString& Token : Tokens)
47     Вызывает IgnoreActions.Add(FName(Token))
51 Объявляет — TMap<FKey, int32> TmpKeyMap;
52 Вызывает FMLAdapterInputHelper::CreateInputMap(RegisteredKeys, TmpKeyMap)
54 Вызывает RegisteredKeys.RemoveAllSwap([&IgnoreKeys](const TTuple<FKey, FName>& Element) -> bool { return IgnoreKeys.Find(Element.Key.GetFName()) != INDEX_NONE; })
58 Вызывает RegisteredKeys.RemoveAllSwap([&IgnoreActions](const TTuple<FKey, FName>& Element) -> bool { return IgnoreActions.Find(Element.Value) != INDEX_NONE; })
63 Вызывает PressedKeys.Init(false, RegisteredKeys.Num())
65 Вызывает UpdateSpaceDef()
```

<a id="sym-28088"></a>

## UMLAdapterActuator_InputKey::Configure::__anon72dc50560102

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_InputKey.cpp, строка 55 · function

```
bool UMLAdapterActuator_InputKey::Configure::__anon72dc50560102(const TTuple<FKey, FName>& Element)
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [&IgnoreKeys]
56 Возвращает IgnoreKeys.Find(Element.Key.GetFName()) != INDEX_NONE
```

<a id="sym-28089"></a>

## UMLAdapterActuator_InputKey::Configure::__anon72dc50560202

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_InputKey.cpp, строка 59 · function

```
bool UMLAdapterActuator_InputKey::Configure::__anon72dc50560202(const TTuple<FKey, FName>& Element)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [&IgnoreActions]
60 Возвращает IgnoreActions.Find(Element.Value) != INDEX_NONE
```

<a id="sym-28090"></a>

## UMLAdapterActuator_InputKey::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_InputKey.cpp, строка 68 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterActuator_InputKey::ConstructSpaceDef() const
```

AST · строки 68–83

```
70 Объявляет — FMLAdapter::FSpace* Result = nullptr;
72 Если (bIsMultiBinary)
74   Вызывает NOT_IMPLEMENTED()
75   Записывает в Result значение new FMLAdapter::FSpace_Dummy()
77 Иначе
79   Записывает в Result значение new FMLAdapter::FSpace_Discrete(RegisteredKeys.Num())
82 Возвращает MakeShareable(Result)
```

<a id="sym-28091"></a>

## UMLAdapterActuator_InputKey::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_InputKey.cpp, строка 85 · function

```
void UMLAdapterActuator_InputKey::Act(const float DeltaTime)
```

AST · строки 85–121

```
87 Объявляет — APlayerController* PC = Cast<APlayerController>(GetControllerAvatar());
88 Если (PC == nullptr)
90   Завершает вызов без значения
93 Объявляет — FScopeLock Lock(&ActionCS);
95 Объявляет — TBitArray<> OldPressedKeys = PressedKeys;
96 Вызывает PressedKeys.Init(false, RegisteredKeys.Num())
98 Цикл — for (int Index = 0; Index < InputData.Num(); ++Index)
100   Объявляет — int KeyID = Index % RegisteredKeys.Num();
101   Если (InputData[Index] != 0.f)
103     Записывает в PressedKeys[KeyID] значение true
104     Если (OldPressedKeys[KeyID] == false)
108       Вызывает PC->InputKey(FInputKeyEventArgs::CreateSimulated(RegisteredKeys[KeyID].Get<0>(), IE_Pressed, 1.0f))
112 Вызывает InputData.Empty(InputData.Num())
114 Цикл — for (int Index = 0; Index < RegisteredKeys.Num(); ++Index)
116   Если (OldPressedKeys[Index] && !PressedKeys[Index])
118     Вызывает PC->InputKey(FInputKeyEventArgs::CreateSimulated(RegisteredKeys[Index].Get<0>(), IE_Released, 1.0f))
```

<a id="sym-28092"></a>

## UMLAdapterActuator_InputKey::DigestInputData

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Actuators/MLAdapterActuator_InputKey.cpp, строка 123 · function

```
void UMLAdapterActuator_InputKey::DigestInputData(FMLAdapterMemoryReader & ValueStream)
```

AST · строки 123–131

```
125 Объявляет — FScopeLock Lock(&ActionCS);
127 Объявляет — const int32 OldSize = InputData.Num();
128 Вызывает InputData.AddUninitialized(RegisteredKeys.Num())
130 Вызывает ValueStream.Serialize(InputData.GetData() + OldSize, RegisteredKeys.Num() * sizeof(float))
```

<a id="sym-28093"></a>

## FMLAdapterAgentHelpers::GetAsPawnAndController_Internal

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 24 · function

```
bool FMLAdapterAgentHelpers::GetAsPawnAndController_Internal(AActor * Avatar,ControllerPtrType & OutController,PawnPtrType & OutPawn)
```

AST · строки 24–48

```
26 Если (Avatar == nullptr)
28   Возвращает false
31 Объявляет — APawn* AsPawn = Cast<APawn>(Avatar);
32 Если (AsPawn)
34   Записывает в OutPawn значение AsPawn
35   Записывает в OutController значение AsPawn->GetController()
36   Возвращает true
39 Объявляет — AController* AsController = Cast<AController>(Avatar);
40 Если (AsController)
42   Записывает в OutPawn значение AsController->GetPawn()
43   Записывает в OutController значение AsController
44   Возвращает true
47 Возвращает false
```

<a id="sym-28094"></a>

## FMLAdapterAgentHelpers::GetAsPawnAndController

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 50 · function

```
bool FMLAdapterAgentHelpers::GetAsPawnAndController(AActor * Avatar,AController * & OutController,APawn * & OutPawn)
```

Возвращает результат GetAsPawnAndController_Internal с аргументами Avatar, OutController, OutPawn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает GetAsPawnAndController_Internal(Avatar, OutController, OutPawn)
```

<a id="sym-28095"></a>

## FMLAdapterAgentHelpers::GetAsPawnAndController

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 55 · function

```
bool FMLAdapterAgentHelpers::GetAsPawnAndController(AActor * Avatar,TObjectPtr<AController> & OutController,TObjectPtr<APawn> & OutPawn)
```

Возвращает результат GetAsPawnAndController_Internal с аргументами Avatar, OutController, OutPawn. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает GetAsPawnAndController_Internal(Avatar, OutController, OutPawn)
```

<a id="sym-28096"></a>

## FMLAdapterAgentConfig::AddSensor

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 64 · function

```
FMLAdapterParameterMap & FMLAdapterAgentConfig::AddSensor(const FName SensorName,FMLAdapterParameterMap && Parameters)
```

Границы Ctags · строки 64–68

```
66 Объявляет — FMLAdapterParameterMap& Entry = Sensors.Add(SensorName, Parameters);
67 Возвращает Entry
```

<a id="sym-28097"></a>

## FMLAdapterAgentConfig::AddActuator

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 70 · function

```
FMLAdapterParameterMap & FMLAdapterAgentConfig::AddActuator(const FName ActuatorName,FMLAdapterParameterMap && Parameters)
```

Границы Ctags · строки 70–74

```
72 Объявляет — FMLAdapterParameterMap& Entry = Actuators.Add(ActuatorName, Parameters);
73 Возвращает Entry
```

<a id="sym-28098"></a>

## UMLAdapterAgent::UMLAdapterAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 79 · function

```
UMLAdapterAgent::UMLAdapterAgent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–85

```
80 Инициализирует — : Super(ObjectInitializer)
82 Записывает в AgentID значение FMLAdapter::InvalidAgentID
83 Записывает в bEverHadAvatar значение false
84 Записывает в bRegisteredForPawnControllerChange значение false
```

<a id="sym-28099"></a>

## UMLAdapterAgent::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 87 · function

```
void UMLAdapterAgent::PostInitProperties()
```

AST · строки 87–101

```
89 Вызывает Super::PostInitProperties()
91 Если (!HasAnyFlags(RF_ClassDefaultObject))
93   Вызывает Actuators.Sort(FAgentElementSort())
94   Вызывает Sensors.Sort(FAgentElementSort())
96   Если (AvatarClass != nullptr)
98     Вызывает GetSession().RequestAvatarForAgent(*this)
```

<a id="sym-28100"></a>

## UMLAdapterAgent::BeginDestroy

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 103 · function

```
void UMLAdapterAgent::BeginDestroy()
```

AST · строки 103–120

```
105 Вызывает ShutDownSensorsAndActuators()
107 Вызывает SetAvatar(nullptr)
109 Если (bRegisteredForPawnControllerChange)
111   Объявляет — UGameInstance* GameInstance = GetSession().GetGameInstance();
112   Если (GameInstance)
114     Вызывает GameInstance->GetOnPawnControllerChanged().RemoveAll(this)
115     Записывает в bRegisteredForPawnControllerChange значение false
119 Вызывает Super::BeginDestroy()
```

<a id="sym-28101"></a>

## UMLAdapterAgent::RegisterSensor

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 122 · function

```
bool UMLAdapterAgent::RegisterSensor(UMLAdapterSensor & Sensor)
```

AST · строки 122–127

```
124 Вызывает ensure(Sensor.IsConfiguredForAgent(*this))
125 Вызывает Sensors.Add(&Sensor)
126 Возвращает true
```

<a id="sym-28102"></a>

## UMLAdapterAgent::OnAvatarDestroyed

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 129 · function

```
void UMLAdapterAgent::OnAvatarDestroyed(AActor * DestroyedActor)
```

AST · строки 129–143

```
131 Если (DestroyedActor == Avatar)
133   Вызывает SetAvatar(nullptr)
135   Если (AgentConfig.bAutoRequestNewAvatarUponClearingPrev)
140     Вызывает GetSession().RequestAvatarForAgent(*this)
```

<a id="sym-28103"></a>

## UMLAdapterAgent::OnPawnChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 145 · function

```
void UMLAdapterAgent::OnPawnChanged(APawn * NewPawn,AController * InController)
```

AST · строки 145–166

```
147 Вызывает ensure(Controller == InController)
148 Если (Controller != InController)
151   Завершает вызов без значения
154 Если (Pawn == NewPawn)
156   Завершает вызов без значения
160 Перебор — for (UMLAdapterSensor* Sensor : Sensors)
162   Вызывает Sensor->OnPawnChanged(Pawn, NewPawn)
165 Записывает в Pawn значение NewPawn
```

<a id="sym-28104"></a>

## UMLAdapterAgent::OnPawnControllerChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 168 · function

```
void UMLAdapterAgent::OnPawnControllerChanged(APawn * InPawn,AController * InController)
```

AST · строки 168–182

```
170 Если (InPawn == Pawn)
172   Если (Pawn == Avatar)
174     Записывает в Controller значение InController
177   Иначе
177     Если (Controller && Controller != InController && Controller == Avatar)
179       Вызывает OnPawnChanged(Controller->GetPawn() == InPawn ? nullptr : Controller->GetPawn(), Controller)
```

<a id="sym-28105"></a>

## UMLAdapterAgent::Sense

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 184 · function

```
void UMLAdapterAgent::Sense(const float DeltaTime)
```

AST · строки 184–202

```
186 Обновляет CurrentActionDuration операцией += с DeltaTime
188 Объявляет — bool ShouldDecideNow = !bEnableActionDuration || CurrentActionDuration >= ActionDurationSeconds;
189 Если (ShouldDecideNow)
191   Объявляет — FScopeLock Lock(&ActionDurationCS);
193   Записывает в CurrentActionDuration значение 0.f
194   Записывает в bActionDurationElapsed значение true
196   Перебор — for (UMLAdapterSensor* Sensor : Sensors)
199     Вызывает Sensor->Sense(DeltaTime)
```

<a id="sym-28106"></a>

## UMLAdapterAgent::Think

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 204 · function

```
void UMLAdapterAgent::Think(const float DeltaTime)
```

AST · строки 204–207

```
205 Пустое тело функции.
```

<a id="sym-28107"></a>

## UMLAdapterAgent::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 209 · function

```
void UMLAdapterAgent::Act(const float DeltaTime)
```

AST · строки 209–215

```
211 Перебор — for (UMLAdapterActuator* Actuator : Actuators)
213   Вызывает Actuator->Act(DeltaTime)
```

<a id="sym-28108"></a>

## UMLAdapterAgent::DigestActions

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 217 · function

```
void UMLAdapterAgent::DigestActions(FMLAdapterMemoryReader & ValueStream)
```

AST · строки 217–223

```
219 Перебор — for (UMLAdapterActuator* Actuator : Actuators)
221   Вызывает Actuator->DigestInputData(ValueStream)
```

<a id="sym-28109"></a>

## UMLAdapterAgent::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 225 · function

```
void UMLAdapterAgent::GetObservations(FMLAdapterMemoryWriter & Ar)
```

AST · строки 225–231

```
227 Перебор — for (UMLAdapterSensor* Sensor : Sensors)
229   Вызывает Sensor->GetObservations(Ar)
```

<a id="sym-28110"></a>

## UMLAdapterAgent::ShutDownSensorsAndActuators

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 233 · function

```
void UMLAdapterAgent::ShutDownSensorsAndActuators()
```

AST · строки 233–252

```
235 Перебор — for (UMLAdapterActuator* Actuator : Actuators)
237   Если (Actuator)
239     Вызывает Actuator->Shutdown()
242 Вызывает Actuators.Reset()
244 Перебор — for (UMLAdapterSensor* Sensor : Sensors)
246   Если (Sensor)
248     Вызывает Sensor->Shutdown()
251 Вызывает Sensors.Reset()
```

<a id="sym-28111"></a>

## UMLAdapterAgent::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 254 · function

```
void UMLAdapterAgent::Configure(const FMLAdapterAgentConfig & NewConfig)
```

AST · строки 254–327

```
256 Вызывает ShutDownSensorsAndActuators()
258 Объявляет — TSubclassOf<AActor> PreviousAvatarClass = AvatarClass;
259 Записывает в AgentConfig значение NewConfig
261 Перебор — for (const TTuple<FName, FMLAdapterParameterMap>& KeyValue : AgentConfig.Actuators)
263   Объявляет — UClass* ResultClass = FMLAdapterLibrarian::Get().FindActuatorClass(KeyValue.Key);
264   Если (ResultClass)
266     Объявляет — UMLAdapterActuator* NewActuator = FMLAdapter::NewObject<UMLAdapterActuator>(this, ResultClass);
267     Вызывает check(NewActuator)
268     Вызывает NewActuator->SetNickname(KeyValue.Key.ToString())
269     Вызывает NewActuator->Configure(KeyValue.Value.Params)
270     Вызывает Actuators.Add(NewActuator)
273 Вызывает Actuators.Sort(FAgentElementSort())
275 Перебор — for (const TTuple<FName, FMLAdapterParameterMap>& KeyValue : AgentConfig.Sensors)
277   Объявляет — UClass* ResultClass = FMLAdapterLibrarian::Get().FindSensorClass(KeyValue.Key);
278   Если (ResultClass)
280     Объявляет — UMLAdapterSensor* NewSensor = FMLAdapter::NewObject<UMLAdapterSensor>(this, ResultClass);
281     Вызывает check(NewSensor)
282     Вызывает NewSensor->SetNickname(KeyValue.Key.ToString())
283     Вызывает NewSensor->Configure(KeyValue.Value.Params)
284     Вызывает Sensors.Add(NewSensor)
287 Вызывает Sensors.Sort(FAgentElementSort())
289 Если (NewConfig.AvatarClassName != NAME_None)
291   Записывает в AvatarClass значение UClass::TryFindTypeSlow<UClass>(*NewConfig.AvatarClassName.ToString())
294 Если (!AvatarClass)
296   Записывает в AvatarClass значение AActor::StaticClass()
299 Вызывает ensure(AvatarClass || Avatar)
301 Если (AvatarClass && (Avatar == nullptr || !IsSuitableAvatar(*Avatar)))
303   Вызывает SetAvatar(nullptr)
307   Объявляет — const bool bForceUpdate = (AvatarClass != PreviousAvatarClass);
312   Вызывает GetSession().RequestAvatarForAgent(*this, /*World=*/nullptr, bForceUpdate)
314 Иначе
314   Если (ensure(Avatar))
318     Перебор — for (UMLAdapterSensor* Sensor : Sensors)
320       Вызывает Sensor->OnAvatarSet(Avatar)
322     Перебор — for (UMLAdapterActuator* Actuator : Actuators)
324       Вызывает Actuator->OnAvatarSet(Avatar)
```

<a id="sym-28112"></a>

## UMLAdapterAgent::GetSession

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 329 · function

```
UMLAdapterSession & UMLAdapterAgent::GetSession()
```

Границы Ctags · строки 329–333

```
331 Объявляет — UMLAdapterSession* Session = CastChecked<UMLAdapterSession>(GetOuter());
332 Возвращает *Session
```

<a id="sym-28113"></a>

## UMLAdapterAgent::GetActionSpaceDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 335 · function

```
void UMLAdapterAgent::GetActionSpaceDescription(FMLAdapterSpaceDescription & OutSpaceDesc) const
```

AST · строки 335–348

```
337 Объявляет — FMLAdapterDescription ElementDesc;
339 Перебор — for (UMLAdapterActuator* Actuator : Actuators)
341   Если (Actuator)
343     Вызывает ElementDesc.Reset()
344     Вызывает ElementDesc.Add(Actuator->GetSpaceDef())
345     Вызывает OutSpaceDesc.Add(Actuator->GetNickname(), ElementDesc)
```

<a id="sym-28114"></a>

## UMLAdapterAgent::GetObservationSpaceDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 350 · function

```
void UMLAdapterAgent::GetObservationSpaceDescription(FMLAdapterSpaceDescription & OutSpaceDesc) const
```

AST · строки 350–363

```
352 Объявляет — FMLAdapterDescription ElementDesc;
354 Перебор — for (UMLAdapterSensor* Sensor : Sensors)
356   Если (Sensor)
358     Вызывает ElementDesc.Reset()
359     Вызывает ElementDesc.Add(Sensor->GetSpaceDef())
360     Вызывает OutSpaceDesc.Add(Sensor->GetNickname(), ElementDesc)
```

<a id="sym-28115"></a>

## UMLAdapterAgent::IsSuitableAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 365 · function

```
bool UMLAdapterAgent::IsSuitableAvatar(AActor & InAvatar) const
```

AST · строки 365–370

```
367 Возвращает AgentConfig.bAvatarClassExact ? InAvatar.GetClass() == AvatarClass.Get() : InAvatar.IsA(AvatarClass)
```

<a id="sym-28116"></a>

## UMLAdapterAgent::SetAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 372 · function

```
void UMLAdapterAgent::SetAvatar(AActor * InAvatar)
```

AST · строки 372–450

```
374 Если (InAvatar == Avatar)
377   Завершает вызов без значения
380 Если (InAvatar != nullptr && IsSuitableAvatar(*InAvatar) == false)
382   Вызывает UE_LOGF(LogMLAdapter, Log, "SetAvatar was called for agent %u but %ls is not a valid avatar (required avatar class %ls)", AgentID, *InAvatar->GetName(), *GetNameSafe(AvatarClass))
384   Завершает вызов без значения
387 Объявляет — AActor* PrevAvatar = Avatar;
388 Объявляет — AController* PrevController = Controller;
389 Объявляет — APawn* PrevPawn = Pawn;
390 Если (Avatar)
392   Вызывает Avatar->OnDestroyed.RemoveAll(this)
393   Записывает в Avatar значение nullptr
396 Если (InAvatar == nullptr)
398   Записывает в Controller значение nullptr
399   Записывает в Pawn значение nullptr
401 Иначе
403   Записывает в bEverHadAvatar значение true
404   Записывает в Avatar значение InAvatar
406   Записывает в Pawn значение nullptr
407   Записывает в Controller значение nullptr
408   Вызывает FMLAdapterAgentHelpers::GetAsPawnAndController(Avatar, Controller, Pawn)
410   Если (Avatar)
412     Вызывает Avatar->OnDestroyed.AddDynamic(this, &UMLAdapterAgent::OnAvatarDestroyed)
417 Перебор — for (UMLAdapterSensor* Sensor : Sensors)
419   Вызывает Sensor->OnAvatarSet(Avatar)
421 Перебор — for (UMLAdapterActuator* Actuator : Actuators)
423   Вызывает Actuator->OnAvatarSet(Avatar)
428 Если (Controller != PrevController)
430   Если (PrevController && PrevController == PrevAvatar)
432     Вызывает PrevController->GetOnNewPawnNotifier().RemoveAll(this)
435   Если (Controller != nullptr && (Avatar == Controller))
437     Вызывает Controller->GetOnNewPawnNotifier().AddUObject(this, &UMLAdapterAgent::OnPawnChanged, ToRawPtr(Controller))
441 Если ((Controller != nullptr || Pawn != nullptr) && bRegisteredForPawnControllerChange == false)
443   Объявляет — UGameInstance* GameInstance = GetSession().GetGameInstance();
444   Если (GameInstance)
446     Вызывает GameInstance->GetOnPawnControllerChanged().AddDynamic(this, &UMLAdapterAgent::OnPawnControllerChanged)
447     Записывает в bRegisteredForPawnControllerChange значение true
```

<a id="sym-28117"></a>

## UMLAdapterAgent::GetReward

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 452 · function

```
float UMLAdapterAgent::GetReward() const
```

AST · строки 452–461

```
454 Если (Avatar == nullptr)
456   Возвращает 0.f
458 Объявляет — FGCScopeGuard GCScopeGuard;
459 Объявляет — AController* AsController = FMLAdapter::ActorToController(*Avatar);
460 Возвращает AsController && AsController->PlayerState ? AsController->PlayerState->GetScore() : 0.f
```

<a id="sym-28118"></a>

## UMLAdapterAgent::IsDone

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 463 · function

```
bool UMLAdapterAgent::IsDone() const
```

AST · строки 463–468

```
465 Возвращает AgentConfig.bAutoRequestNewAvatarUponClearingPrev == false && Avatar == nullptr && bEverHadAvatar == true
```

<a id="sym-28119"></a>

## UMLAdapterAgent::EnableActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 470 · function

```
void UMLAdapterAgent::EnableActionDuration(bool bEnable,float DurationSeconds)
```

AST · строки 470–474

```
472 Записывает в bEnableActionDuration значение bEnable
473 Записывает в ActionDurationSeconds значение DurationSeconds
```

<a id="sym-28120"></a>

## UMLAdapterAgent::TryResetActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 476 · function

```
bool UMLAdapterAgent::TryResetActionDuration()
```

AST · строки 476–487

```
478 Объявляет — FScopeLock Lock(&ActionDurationCS);
480 Если (bActionDurationElapsed)
482   Записывает в bActionDurationElapsed значение false
483   Возвращает true
486 Возвращает false
```

<a id="sym-28121"></a>

## UMLAdapterAgent::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent.cpp, строка 492 · function

```
void UMLAdapterAgent::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 492–514

```
494 Вызывает DebuggerCategory.AddTextLine(FString::Printf(TEXT("{green}ID {white}%u\n{green}Avatar {white}%s") , AgentID, *GetNameSafe(Avatar)))
497 Вызывает DebuggerCategory.AddTextLine(TEXT("{green}Sensors:"))
498 Перебор — for (UMLAdapterSensor* Sensor : Sensors)
500   Если (Sensor)
502     Вызывает Sensor->DescribeSelfToGameplayDebugger(DebuggerCategory)
506 Вызывает DebuggerCategory.AddTextLine(TEXT("{green}Actuators:"))
507 Перебор — for (UMLAdapterActuator* Actuator : Actuators)
509   Если (Actuator)
511     Вызывает Actuator->DescribeSelfToGameplayDebugger(DebuggerCategory)
```

<a id="sym-28122"></a>

## UMLAdapterAgentElement::UMLAdapterAgentElement

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 9 · function

```
UMLAdapterAgentElement::UMLAdapterAgentElement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–19

```
10 Инициализирует — : Super(ObjectInitializer) , SpaceDef(MakeShareable(new FMLAdapter::FSpace_Dummy()))
13 Если (HasAnyFlags(RF_ClassDefaultObject))
15   Записывает в Description значение FString::Printf(TEXT("%s, detailed description pending"), *GetClass()->GetName())
18 Записывает в Nickname значение GetName()
```

<a id="sym-28123"></a>

## UMLAdapterAgentElement::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 21 · function

```
void UMLAdapterAgentElement::PostInitProperties()
```

AST · строки 21–32

```
24 Вызывает check(HasAnyFlags(RF_ClassDefaultObject) || Cast<UMLAdapterAgent>(GetOuter()))
26 Вызывает Super::PostInitProperties()
28 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
30   Вызывает UpdateSpaceDef()
```

<a id="sym-28124"></a>

## UMLAdapterAgentElement::GetAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 34 · function

```
const UMLAdapterAgent & UMLAdapterAgentElement::GetAgent() const
```

Границы Ctags · строки 34–38

```
37 Возвращает *CastChecked<UMLAdapterAgent>(GetOuter())
```

<a id="sym-28125"></a>

## UMLAdapterAgentElement::GetAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 40 · function

```
AActor * UMLAdapterAgentElement::GetAvatar() const
```

AST · строки 40–43

```
42 Возвращает GetAgent().GetAvatar()
```

<a id="sym-28126"></a>

## UMLAdapterAgentElement::GetPawnAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 45 · function

```
APawn * UMLAdapterAgentElement::GetPawnAvatar() const
```

AST · строки 45–51

```
47 Объявляет — AActor* Avatar = GetAvatar();
48 Объявляет — APawn* Pawn = Cast<APawn>(Avatar);
49 Объявляет — AController* Controller = Cast<AController>(Avatar);
50 Возвращает Pawn ? Pawn : (Controller ? Controller->GetPawn().Get() : nullptr)
```

<a id="sym-28127"></a>

## UMLAdapterAgentElement::GetControllerAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 53 · function

```
AController * UMLAdapterAgentElement::GetControllerAvatar() const
```

AST · строки 53–59

```
55 Объявляет — AActor* Avatar = GetAvatar();
56 Объявляет — APawn* Pawn = Cast<APawn>(Avatar);
57 Объявляет — AController* Controller = Cast<AController>(Avatar);
58 Возвращает Controller ? Controller : (Pawn ? Pawn->GetController() : nullptr)
```

<a id="sym-28128"></a>

## UMLAdapterAgentElement::GetPawnAndControllerAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 61 · function

```
bool UMLAdapterAgentElement::GetPawnAndControllerAvatar(APawn * & OutPawn,AController * & OutController) const
```

AST · строки 61–78

```
63 Объявляет — AActor* Avatar = GetAvatar();
64 Объявляет — APawn* Pawn = Cast<APawn>(Avatar);
65 Объявляет — AController* Controller = Cast<AController>(Avatar);
66 Если (Pawn)
68   Записывает в Controller значение Pawn->GetController()
70 Иначе
70   Если (Controller)
72     Записывает в Pawn значение Controller->GetPawn()
74 Записывает в OutPawn значение Pawn
75 Записывает в OutController значение Controller
77 Возвращает Pawn || Controller
```

<a id="sym-28129"></a>

## UMLAdapterAgentElement::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 80 · function

```
void UMLAdapterAgentElement::Configure(const TMap<FName,FString> & Params)
```

AST · строки 80–91

```
82 Объявляет — const FName NAME_Nickname = TEXT("nickname");
84 Перебор — for (auto KeyValue : Params)
86   Если (KeyValue.Key == NAME_Nickname)
88     Записывает в Nickname значение KeyValue.Value
```

<a id="sym-28130"></a>

## UMLAdapterAgentElement::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 93 · function

```
void UMLAdapterAgentElement::UpdateSpaceDef()
```

AST · строки 93–96

```
95 Записывает в SpaceDef значение ConstructSpaceDef().ToSharedRef()
```

<a id="sym-28131"></a>

## UMLAdapterAgentElement::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgentElement.cpp, строка 101 · function

```
void UMLAdapterAgentElement::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 101–105

```
103 Вызывает DebuggerCategory.AddTextLine(FString::Printf(TEXT("\t{yellow}[%d] %s {white}%s"), ElementID , *GetName(), *DebugRuntimeString))
```

<a id="sym-28132"></a>

## UMLAdapterAgent_Inference::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent_Inference.cpp, строка 9 · function

```
void UMLAdapterAgent_Inference::PostInitProperties()
```

AST · строки 9–73

```
11 Объявляет — const FString RuntimeName = TEXT("NNERuntimeORTCpu");
13 Вызывает Super::PostInitProperties()
15 Если (ModelData == nullptr)
17   Вызывает UE_LOGF(LogMLAdapter, Warning, "Neural network asset data not set")
18   Завершает вызов без значения
21 Объявляет — TWeakInterfacePtr<INNERuntimeCPU> Runtime = UE::NNE::GetRuntime<INNERuntimeCPU>(RuntimeName);
22 Если (!Runtime.IsValid())
24   Вызывает UE_LOGF(LogMLAdapter, Warning, "Runtime %ls is not valid!", *RuntimeName)
25   Завершает вызов без значения
28 Записывает в Brain значение Runtime->CreateModelCPU(ModelData)->CreateModelInstanceCPU()
30 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> InputTensorDescs = Brain->GetInputTensorDescs();
31 Если (InputTensorDescs.Num() != 1)
33   Вызывает UE_LOGF(LogMLAdapter, Warning, "Brain accepts only single tensor input.")
34   Завершает вызов без значения
36 Если (!InputTensorDescs[0].GetShape().IsConcrete())
38   Вызывает UE_LOGF(LogMLAdapter, Warning, "Brain does not accept dynamic tensor input shapes.")
39   Завершает вызов без значения
42 Объявляет — UE::NNE::FTensorShape InputTensorShape = UE::NNE::FTensorShape::MakeFromSymbolic(InputTensorDescs[0].GetShape());
44 Вызывает Brain->SetInputTensorShapes({ InputTensorShape })
46 Объявляет — TConstArrayView<UE::NNE::FTensorDesc> OutputTensorDescs = Brain->GetOutputTensorDescs();
47 Если (OutputTensorDescs.Num() != 1)
49   Вызывает UE_LOGF(LogMLAdapter, Warning, "Brain accepts only single tensor output.")
50   Завершает вызов без значения
53 Объявляет — TConstArrayView<UE::NNE::FTensorShape> OutputTensorShapes = Brain->GetOutputTensorShapes();
54 Если (OutputTensorShapes.Num() != 1)
56   Вызывает UE_LOGF(LogMLAdapter, Warning, "Brain could not resolve output shapes.")
57   Завершает вызов без значения
60 Записывает в InputTensorSizeInBytes значение InputTensorDescs[0].GetElementByteSize() * InputTensorShape.Volume()
61 Если (InputTensorSizeInBytes == 0)
63   Вызывает UE_LOGF(LogMLAdapter, Warning, "Input tensor should be of non-zero size.")
64   Завершает вызов без значения
67 Записывает в OutputTensorSizeInBytes значение OutputTensorDescs[0].GetElementByteSize() * OutputTensorShapes[0].Volume()
68 Если (OutputTensorSizeInBytes == 0)
70   Вызывает UE_LOGF(LogMLAdapter, Warning, "Output tensor should be of non-zero size.")
71   Завершает вызов без значения
```

<a id="sym-28133"></a>

## UMLAdapterAgent_Inference::Think

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Agents/MLAdapterAgent_Inference.cpp, строка 75 · function

```
void UMLAdapterAgent_Inference::Think(const float DeltaTime)
```

AST · строки 75–116

```
77 Если (Brain == nullptr)
79   Вызывает UE_LOGF(LogMLAdapter, Warning, "Agent beginning to Think but Brain is null, Skipping.")
80   Завершает вызов без значения
83 Если (bEnableActionDuration && !bActionDurationElapsed)
86   Завершает вызов без значения
89 Если (InputTensorSizeInBytes == 0 || OutputTensorSizeInBytes == 0)
91   Завершает вызов без значения
94 Записывает в bActionDurationElapsed значение false
96 Объявляет — TArray<uint8> Buffer;
97 Объявляет — FMLAdapterMemoryWriter Writer(Buffer);
98 Вызывает GetObservations(Writer)
100 Если ((uint32)Buffer.Num() < InputTensorSizeInBytes)
102   Вызывает UE_LOGF(LogMLAdapter, Warning, "Brain received not enough data.")
103   Завершает вызов без значения
106 Объявляет — TArray<uint8> OutputBuffer;
107 Вызывает OutputBuffer.SetNumUninitialized(OutputTensorSizeInBytes)
109 Объявляет — UE::NNE::FTensorBindingCPU InputTensorBinding{Buffer.GetData(), Buffer.Num()};
110 Объявляет — UE::NNE::FTensorBindingCPU OutputTensorBinding{OutputBuffer.GetData(), OutputBuffer.Num()};
112 Вызывает Brain->RunSync({InputTensorBinding}, {OutputTensorBinding})
114 Объявляет — FMLAdapterMemoryReader Reader(OutputBuffer);
115 Вызывает DigestActions(Reader)
```

<a id="sym-28134"></a>

## FGameplayDebuggerCategory_MLAdapter::FGameplayDebuggerCategory_MLAdapter

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 18 · function

```
FGameplayDebuggerCategory_MLAdapter::FGameplayDebuggerCategory_MLAdapter()
```

AST · строки 18–27

```
20 Записывает в CachedAgentID значение FMLAdapter::InvalidAgentID
21 Записывает в CachedDebugActor значение nullptr
22 Записывает в bShowOnlyWithDebugActor значение false
24 Вызывает BindKeyPress(EKeys::RightBracket.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_MLAdapter::OnShowNextAgent, EGameplayDebuggerInputMode::Replicated)
25 Вызывает BindKeyPress(EKeys::LeftBracket.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_MLAdapter::OnRequestAvatarUpdate, EGameplayDebuggerInputMode::Replicated)
26 Вызывает BindKeyPress(EKeys::P.GetFName(), FGameplayDebuggerInputModifier::Shift, this, &FGameplayDebuggerCategory_MLAdapter::OnSetAvatarAsDebugAgent, EGameplayDebuggerInputMode::Replicated)
```

<a id="sym-28135"></a>

## FGameplayDebuggerCategory_MLAdapter::Init

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 29 · function

```
void FGameplayDebuggerCategory_MLAdapter::Init()
```

AST · строки 29–36

```
31 Вызывает UMLAdapterManager::Get().GetOnCurrentSessionChanged().AddSP(this, &FGameplayDebuggerCategory_MLAdapter::OnCurrentSessionChanged)
32 Если (UMLAdapterManager::Get().HasSession())
34   Вызывает OnCurrentSessionChanged()
```

<a id="sym-28136"></a>

## FGameplayDebuggerCategory_MLAdapter::ResetProps

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 38 · function

```
void FGameplayDebuggerCategory_MLAdapter::ResetProps()
```

AST · строки 38–42

```
40 Записывает в CachedAgentID значение FMLAdapter::InvalidAgentID
41 Записывает в CachedDebugActor значение nullptr
```

<a id="sym-28137"></a>

## FGameplayDebuggerCategory_MLAdapter::MakeInstance

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 44 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_MLAdapter::MakeInstance()
```

AST · строки 44–59

```
46 Объявляет — FGameplayDebuggerCategory_MLAdapter* Instance = new FGameplayDebuggerCategory_MLAdapter();
47 Объявляет — TSharedRef<FGameplayDebuggerCategory> SharedInstanceRef = MakeShareable(Instance);
49 Если (UMLAdapterManager::IsReady())
51   Вызывает Instance->Init()
53 Иначе
55   Вызывает UMLAdapterManager::OnPostInit.AddSP(Instance, &FGameplayDebuggerCategory_MLAdapter::Init)
58 Возвращает SharedInstanceRef
```

<a id="sym-28138"></a>

## FGameplayDebuggerCategory_MLAdapter::CollectData

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 61 · function

```
void FGameplayDebuggerCategory_MLAdapter::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 61–103

```
63 Если (UMLAdapterManager::Get().HasSession() == false)
65   Вызывает AddTextLine(TEXT("{red}No session"))
66   Завершает вызов без значения
69 Объявляет — UMLAdapterSession& Session = UMLAdapterManager::Get().GetSession();
71 Объявляет — const UMLAdapterAgent* Agent = nullptr;
72 Если (CachedDebugActor != DebugActor)
74   Записывает в CachedDebugActor значение DebugActor
75   Если (DebugActor)
77     Записывает в Agent значение Session.FindAgentByAvatar(*DebugActor)
80   Записывает в CachedAgentID значение Agent ? Agent->GetAgentID() : FMLAdapter::InvalidAgentID
83 Если (CachedAgentID != FMLAdapter::InvalidAgentID && Agent == nullptr)
85   Записывает в Agent значение Session.GetAgent(CachedAgentID)
86   Вызывает ensureMsgf(Agent, TEXT("Null-agent retrieved while AgentID used was valid"))
89 Вызывает Session.DescribeSelfToGameplayDebugger(*this)
90 Вызывает AddTextLine(FString::Printf(TEXT("{DimGrey}---------------------")))
91 Если (Agent)
93   Вызывает Agent->DescribeSelfToGameplayDebugger(*this)
95 Иначе
95   Если (CachedAgentID != FMLAdapter::InvalidAgentID)
97     Вызывает AddTextLine(FString::Printf(TEXT("{orange}Agent %d has no avatar"), CachedAgentID))
99   Иначе
101     Вызывает AddTextLine(TEXT("{orange}No agent selected"))
```

<a id="sym-28139"></a>

## FGameplayDebuggerCategory_MLAdapter::DrawData

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 105 · function

```
void FGameplayDebuggerCategory_MLAdapter::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 105–112

```
107 Вызывает CanvasContext.Printf(TEXT("\n[{yellow}%s{white}] Next agent"), *GetInputHandlerDescription(0))
108 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Request avatar"), *GetInputHandlerDescription(1))
109 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}] Debug current avatar"), *GetInputHandlerDescription(2))
111 Вызывает FGameplayDebuggerCategory::DrawData(OwnerPC, CanvasContext)
```

<a id="sym-28140"></a>

## FGameplayDebuggerCategory_MLAdapter::OnShowNextAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 114 · function

```
void FGameplayDebuggerCategory_MLAdapter::OnShowNextAgent()
```

AST · строки 114–134

```
116 Записывает в CachedDebugActor значение nullptr
118 Если (UMLAdapterManager::Get().HasSession())
120   Записывает в CachedAgentID значение UMLAdapterManager::Get().GetSession().GetNextAgentID(CachedAgentID)
121   Если (CachedAgentID != FMLAdapter::InvalidAgentID)
123     Объявляет — const UMLAdapterAgent* Agent = UMLAdapterManager::Get().GetSession().GetAgent(CachedAgentID);
124     Если (ensure(Agent) && Agent->GetAvatar())
126       Объявляет — AGameplayDebuggerCategoryReplicator* Replicator = GetReplicator();
127       Если (ensure(Replicator))
129         Вызывает Replicator->SetDebugActor(Agent->GetAvatar())
```

<a id="sym-28141"></a>

## FGameplayDebuggerCategory_MLAdapter::OnRequestAvatarUpdate

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 136 · function

```
void FGameplayDebuggerCategory_MLAdapter::OnRequestAvatarUpdate()
```

AST · строки 136–142

```
138 Если (UMLAdapterManager::Get().HasSession() && CachedAgentID != FMLAdapter::InvalidAgentID)
140   Вызывает UMLAdapterManager::Get().GetSession().RequestAvatarForAgent(CachedAgentID)
```

<a id="sym-28142"></a>

## FGameplayDebuggerCategory_MLAdapter::OnSetAvatarAsDebugAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 144 · function

```
void FGameplayDebuggerCategory_MLAdapter::OnSetAvatarAsDebugAgent()
```

AST · строки 144–158

```
146 Если (CachedAgentID != FMLAdapter::InvalidAgentID && UMLAdapterManager::Get().HasSession())
148   Объявляет — const UMLAdapterAgent* Agent = UMLAdapterManager::Get().GetSession().GetAgent(CachedAgentID);
149   Если (ensure(Agent) && Agent->GetAvatar())
151     Объявляет — AGameplayDebuggerCategoryReplicator* Replicator = GetReplicator();
152     Если (ensure(Replicator))
154       Вызывает Replicator->SetDebugActor(Agent->GetAvatar())
```

<a id="sym-28143"></a>

## FGameplayDebuggerCategory_MLAdapter::OnCurrentSessionChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 160 · function

```
void FGameplayDebuggerCategory_MLAdapter::OnCurrentSessionChanged()
```

AST · строки 160–171

```
162 Если (UMLAdapterManager::Get().HasSession())
164   Вызывает UMLAdapterManager::Get().GetSession().GetOnAgentAvatarChanged().AddSP(this, &FGameplayDebuggerCategory_MLAdapter::OnAgentAvatarChanged)
165   Вызывает UMLAdapterManager::Get().GetSession().GetOnBeginAgentRemove().AddSP(this, &FGameplayDebuggerCategory_MLAdapter::OnBeginAgentRemove)
167 Иначе
169   Вызывает ResetProps()
```

<a id="sym-28144"></a>

## FGameplayDebuggerCategory_MLAdapter::OnAgentAvatarChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 173 · function

```
void FGameplayDebuggerCategory_MLAdapter::OnAgentAvatarChanged(UMLAdapterAgent & Agent,AActor * OldAvatar)
```

AST · строки 173–179

```
175 Если (Agent.GetAgentID() == CachedAgentID)
```

<a id="sym-28145"></a>

## FGameplayDebuggerCategory_MLAdapter::OnBeginAgentRemove

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Debug/GameplayDebuggerCategory_MLAdapter.cpp, строка 181 · function

```
void FGameplayDebuggerCategory_MLAdapter::OnBeginAgentRemove(UMLAdapterAgent & Agent)
```

AST · строки 181–187

```
183 Если (Agent.GetAgentID() == CachedAgentID)
185   Вызывает ResetProps()
```

<a id="sym-28146"></a>

## FMLAdapterInputHelper::CreateInputMap

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterInputHelper.cpp, строка 9 · function

```
void FMLAdapterInputHelper::CreateInputMap(TArray<TTuple<FKey,FName>> & InterfaceKeys,TMap<FKey,int32> & FKeyToInterfaceKeyMap)
```

AST · строки 9–46

```
11 Объявляет — UInputSettings* InputSettings = UInputSettings::GetInputSettings();
12 Если (ensure(InputSettings))
14   Объявляет — TMap<FName, TArray<FKey>> AvailableActions;
16   Перебор — for (const FInputActionKeyMapping& ActionKey : InputSettings->GetActionMappings())
18     Объявляет — TArray<FKey>& Keys = AvailableActions.FindOrAdd(ActionKey.ActionName);
19     Вызывает Keys.Add(ActionKey.Key)
22   Перебор — for (const FInputAxisKeyMapping& AxisAction : InputSettings->GetAxisMappings())
24     Объявляет — const bool bIsKeyboard = AxisAction.Key.IsGamepadKey() == false && AxisAction.Key.IsMouseButton() == false;
25     Объявляет — const FString ActionName = FString::Printf(TEXT("%s%s") , AxisAction.Scale > 0 ? TEXT("+") : TEXT("-") , *AxisAction.AxisName.ToString());
28     Объявляет — const FName ActionFName(*ActionName);
30     Если (bIsKeyboard && AvailableActions.Find(ActionFName) == nullptr)
32       Вызывает AvailableActions.Add(ActionFName, { AxisAction.Key })
36   Перебор — for (auto KeyValue : AvailableActions)
38     Объявляет — const int32 Index = InterfaceKeys.Add(TTuple<FKey, FName>(KeyValue.Value[0], KeyValue.Key));
39     Перебор — for (auto Key : KeyValue.Value)
41       Вызывает ensure(FKeyToInterfaceKeyMap.Find(Key) == nullptr)
42       Вызывает FKeyToInterfaceKeyMap.Add(Key, Index)
```

<a id="sym-28147"></a>

## FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterInputHelper.cpp, строка 48 · function

```
TSharedPtr<FMLAdapter::FSpace> FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef(const TArray<UInputAction * > & TrackedActions)
```

AST · строки 48–97

```
50 Объявляет — uint32 DiscreteActionCount = 0;
51 Объявляет — uint32 AxisActionCount = 0;
53 Перебор — for (const UInputAction* InputAction : TrackedActions)
55   Выбор ветви — switch (InputAction->ValueType)
57     Ветка EInputActionValueType::Boolean
58       Операция — ++DiscreteActionCount
59       Выходит из ближайшего цикла или switch — break;
60     Ветка EInputActionValueType::Axis1D
61       Обновляет AxisActionCount операцией += с 1
62       Выходит из ближайшего цикла или switch — break;
63     Ветка EInputActionValueType::Axis2D
64       Обновляет AxisActionCount операцией += с 2
65       Выходит из ближайшего цикла или switch — break;
66     Ветка EInputActionValueType::Axis3D
67       Обновляет AxisActionCount операцией += с 3
68       Выходит из ближайшего цикла или switch — break;
69     Ветка default
70       Вызывает checkf(false, TEXT("Unsupported value type for input action value!"))
71       Выходит из ближайшего цикла или switch — break;
75 Объявляет — FMLAdapter::FSpace* Result = nullptr;
77 Если (DiscreteActionCount > 0 && AxisActionCount > 0)
79   Записывает в Result значение new FMLAdapter::FSpace_Tuple({ MakeShareable(new FMLAdapter::FSpace_MultiDiscrete(DiscreteActionCount)), MakeShareable(new FMLAdapter::FSpace_Box({AxisActionCount})) })
83 Иначе
83   Если (DiscreteActionCount > 0)
85     Записывает в Result значение new FMLAdapter::FSpace_MultiDiscrete(DiscreteActionCount)
87   Иначе
87     Если (AxisActionCount > 0)
89       Записывает в Result значение new FMLAdapter::FSpace_Box({ AxisActionCount })
91     Иначе
93       Записывает в Result значение new FMLAdapter::FSpace_Dummy()
96 Возвращает MakeShareable(Result)
```

<a id="sym-28148"></a>

## FLibrarianHelper::IsValidClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 14 · function

```
bool FLibrarianHelper::IsValidClass(const UClass * Class)
```

AST · строки 14–33

```
16 Если (!Class)
18   Возвращает false
21 Если (Class->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
23   Вызывает UE_LOGF(LogMLAdapter, Log, "Librarian: skipping class %ls registration due to it being %ls%ls%ls" , *Class->GetName() , Class->HasAnyClassFlags(CLASS_Abstract) ? TEXT("Abstract, ") : TEXT("") , Class->HasAnyClassFlags(CLASS_Deprecated) ? TEXT("Deprecated, ") : TEXT("") , Class->HasAnyClassFlags(CLASS_NewerVersionExists) ? TEXT("NewerVersionExists, ") : TEXT("") )
29   Возвращает false
32 Возвращает true
```

<a id="sym-28149"></a>

## FMLAdapterLibrarian::Get

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 36 · function

```
const FMLAdapterLibrarian & FMLAdapterLibrarian::Get()
```

Границы Ctags · строки 36–39

```
38 Возвращает UMLAdapterManager::Get().GetLibrarian()
```

<a id="sym-28150"></a>

## FMLAdapterLibrarian::GatherClasses

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 41 · function

```
void FMLAdapterLibrarian::GatherClasses()
```

AST · строки 41–69

```
44 Объявляет — TArray<UClass*> Results;
45 Вызывает GetDerivedClasses(UMLAdapterSensor::StaticClass(), Results, /*bRecursive=*/true)
46 Перебор — for (UClass* Class : Results)
48   Вызывает RegisterSensorClass(Class)
52 Объявляет — TArray<UClass*> Results;
53 Вызывает GetDerivedClasses(UMLAdapterActuator::StaticClass(), Results, /*bRecursive=*/true)
54 Перебор — for (UClass* Class : Results)
56   Вызывает RegisterActuatorClass(Class)
60 Вызывает RegisterAgentClass(UMLAdapterAgent::StaticClass())
62 Объявляет — TArray<UClass*> Results;
63 Вызывает GetDerivedClasses(UMLAdapterAgent::StaticClass(), Results, /*bRecursive=*/true)
64 Перебор — for (UClass* Class : Results)
66   Вызывает RegisterAgentClass(Class)
```

<a id="sym-28151"></a>

## FMLAdapterLibrarian::RegisterSensorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 71 · function

```
void FMLAdapterLibrarian::RegisterSensorClass(const TSubclassOf<UMLAdapterSensor> & Class)
```

AST · строки 71–84

```
73 Если (FLibrarianHelper::IsValidClass(Class) == false)
75   Завершает вызов без значения
78 Объявляет — UMLAdapterSensor* CDO = Class->GetDefaultObject<UMLAdapterSensor>();
79 Вызывает check(CDO)
80 Если (KnownSensorClasses.Find(CDO->GetElementID()) == nullptr)
82   Вызывает KnownSensorClasses.Add(CDO->GetElementID(), Class)
```

<a id="sym-28152"></a>

## FMLAdapterLibrarian::RegisterActuatorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 86 · function

```
void FMLAdapterLibrarian::RegisterActuatorClass(const TSubclassOf<UMLAdapterActuator> & Class)
```

AST · строки 86–99

```
88 Если (FLibrarianHelper::IsValidClass(Class) == false)
90   Завершает вызов без значения
93 Объявляет — UMLAdapterActuator* CDO = Class->GetDefaultObject<UMLAdapterActuator>();
94 Вызывает check(CDO)
95 Если (KnownActuatorClasses.Find(CDO->GetElementID()) == nullptr)
97   Вызывает KnownActuatorClasses.Add(CDO->GetElementID(), Class)
```

<a id="sym-28153"></a>

## FMLAdapterLibrarian::RegisterAgentClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 101 · function

```
void FMLAdapterLibrarian::RegisterAgentClass(const TSubclassOf<UMLAdapterAgent> & Class)
```

Передаёт управление KnownAgentClasses.AddUnique с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает KnownAgentClasses.AddUnique(Class)
```

<a id="sym-28154"></a>

## FMLAdapterLibrarian::AddRPCFunctionDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 106 · function

```
void FMLAdapterLibrarian::AddRPCFunctionDescription(const FName FunctionName,FString && Description)
```

AST · строки 106–109

```
108 Записывает в RPCFunctionDescriptions.FindOrAdd(FunctionName) значение Description
```

<a id="sym-28155"></a>

## FMLAdapterLibrarian::GetFunctionDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 111 · function

```
bool FMLAdapterLibrarian::GetFunctionDescription(const FName FunctionName,FString & OutDescription) const
```

AST · строки 111–119

```
113 Объявляет — const FString* FoundDesc = RPCFunctionDescriptions.Find(FunctionName);
114 Если (FoundDesc)
116   Записывает в OutDescription значение *FoundDesc
118 Возвращает FoundDesc != nullptr
```

<a id="sym-28156"></a>

## FMLAdapterLibrarian::GetSensorDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 121 · function

```
bool FMLAdapterLibrarian::GetSensorDescription(const FName SensorName,FString & OutDescription) const
```

AST · строки 121–134

```
123 Объявляет — UClass* ResultClass = FindSensorClass(SensorName);
124 Если (ResultClass)
126   Объявляет — UMLAdapterAgentElement* CDO = ResultClass->GetDefaultObject<UMLAdapterAgentElement>();
127   Если (CDO)
129     Записывает в OutDescription значение CDO->GetDescription()
130     Возвращает true
133 Возвращает false
```

<a id="sym-28157"></a>

## FMLAdapterLibrarian::GetActuatorDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 136 · function

```
bool FMLAdapterLibrarian::GetActuatorDescription(const FName ActuatorName,FString & OutDescription) const
```

AST · строки 136–149

```
138 Объявляет — UClass* ResultClass = FindActuatorClass(ActuatorName);
139 Если (ResultClass)
141   Объявляет — UMLAdapterAgentElement* CDO = ResultClass->GetDefaultObject<UMLAdapterAgentElement>();
142   Если (CDO)
144     Записывает в OutDescription значение CDO->GetDescription()
145     Возвращает true
148 Возвращает false
```

<a id="sym-28158"></a>

## FMLAdapterLibrarian::FindAgentClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 151 · function

```
TSubclassOf<UMLAdapterAgent> FMLAdapterLibrarian::FindAgentClass(const FName ClassName) const
```

AST · строки 151–180

```
153 Объявляет — UClass* AgentClass = nullptr;
154 Если (ClassName != NAME_None)
156   Цикл — for (auto It = GetAgentsClassIterator(); It; ++It)
158     Если (It->Get() && It->Get()->GetFName() == ClassName)
160       Записывает в AgentClass значение *It
161       Выходит из ближайшего цикла или switch — break;
165   Если (AgentClass == nullptr)
167     Объявляет — const FName DecoratedName(FString::Printf(TEXT("MLAdapterAgent_%s"), *ClassName.ToString()));
168     Цикл — for (auto It = GetAgentsClassIterator(); It; ++It)
170       Если (It->Get() && It->Get()->GetFName() == DecoratedName)
172         Записывает в AgentClass значение *It
173         Выходит из ближайшего цикла или switch — break;
179 Возвращает (AgentClass != nullptr) ? AgentClass : UMLAdapterAgent::StaticClass()
```

<a id="sym-28159"></a>

## FMLAdapterLibrarian::FindSensorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 182 · function

```
TSubclassOf<UMLAdapterSensor> FMLAdapterLibrarian::FindSensorClass(const FName ClassName) const
```

AST · строки 182–211

```
184 Объявляет — UClass* ResultClass = nullptr;
185 Если (ClassName != NAME_None)
187   Цикл — for (auto It = GetSensorsClassIterator(); It; ++It)
189     Если (It->Value.Get() && It->Value.Get()->GetFName() == ClassName)
191       Записывает в ResultClass значение It->Value.Get()
192       Выходит из ближайшего цикла или switch — break;
196   Если (ResultClass == nullptr)
198     Объявляет — const FName DecoratedName(FString::Printf(TEXT("MLAdapterSensor_%s"), *ClassName.ToString()));
199     Цикл — for (auto It = GetSensorsClassIterator(); It; ++It)
201       Если (It->Value.Get() && It->Value.Get()->GetFName() == DecoratedName)
203         Записывает в ResultClass значение It->Value.Get()
204         Выходит из ближайшего цикла или switch — break;
210 Возвращает ResultClass
```

<a id="sym-28160"></a>

## FMLAdapterLibrarian::FindActuatorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterLibrarian.cpp, строка 213 · function

```
TSubclassOf<UMLAdapterActuator> FMLAdapterLibrarian::FindActuatorClass(const FName ClassName) const
```

AST · строки 213–242

```
215 Объявляет — UClass* ResultClass = nullptr;
216 Если (ClassName != NAME_None)
218   Цикл — for (auto It = GetActuatorsClassIterator(); It; ++It)
220     Если (It->Value.Get() && It->Value.Get()->GetFName() == ClassName)
222       Записывает в ResultClass значение It->Value.Get()
223       Выходит из ближайшего цикла или switch — break;
227   Если (ResultClass == nullptr)
229     Объявляет — const FName DecoratedName(FString::Printf(TEXT("MLAdapterActuator_%s"), *ClassName.ToString()));
230     Цикл — for (auto It = GetActuatorsClassIterator(); It; ++It)
232       Если (It->Value.Get() && It->Value.Get()->GetFName() == DecoratedName)
234         Записывает в ResultClass значение It->Value.Get()
235         Выходит из ближайшего цикла или switch — break;
241 Возвращает ResultClass
```

<a id="sym-28161"></a>

## FMLAdapterModule::StartupModule

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterModule.cpp, строка 14 · prototype

```
void FMLAdapterModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-28162"></a>

## FMLAdapterModule::ShutdownModule

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterModule.cpp, строка 15 · prototype

```
void FMLAdapterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0029.md#sym-28164)

<a id="sym-28163"></a>

## IMPLEMENT_MODULE

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterModule.cpp, строка 18 · function

```
IMPLEMENT_MODULE(FMLAdapterModule,MLAdapter)
```

Границы Ctags · строки 18–27

```
22 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
23   Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
24   Вызывает GameplayDebuggerModule.RegisterCategory("MLAdapter", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_MLAdapter::MakeInstance), EGameplayDebuggerCategoryState::EnabledInGameAndSimulate)
25   Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-28164"></a>

## FMLAdapterModule::ShutdownModule

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterModule.cpp, строка 29 · function

```
void FMLAdapterModule::ShutdownModule()
```

AST · строки 29–39

```
31 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
32   Если (IGameplayDebugger::IsAvailable())
34     Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
35     Вызывает GameplayDebuggerModule.UnregisterCategory("MLAdapter")
36     Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-28165"></a>

## FMLAdapterScribe::ToStringVector

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterScribe.cpp, строка 11 · function

```
std::vector<std::string> FMLAdapterScribe::ToStringVector(const TArray<FString> & Array)
```

AST · строки 11–20

```
13 Объявляет — std::vector<std::string> Ret;
14 Вызывает Ret.reserve(Array.Num())
15 Перебор — for (auto String : Array)
17   Вызывает Ret.push_back(FSTRING_TO_STD(String))
19 Возвращает Ret
```

<a id="sym-28166"></a>

## FMLAdapterScribe::ToStringVector

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterScribe.cpp, строка 22 · function

```
std::vector<std::string> FMLAdapterScribe::ToStringVector(const TArray<FName> & Array)
```

AST · строки 22–31

```
24 Объявляет — std::vector<std::string> Ret;
25 Вызывает Ret.reserve(Array.Num())
26 Перебор — for (auto Name : Array)
28   Вызывает Ret.push_back(FSTRING_TO_STD(Name.ToString()))
30 Возвращает Ret
```

<a id="sym-28167"></a>

## FMLAdapterScribe::ListFunctions

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterScribe.cpp, строка 33 · function

```
std::vector<std::string> FMLAdapterScribe::ListFunctions()
```

AST · строки 33–42

```
35 Объявляет — std::vector<std::string> Ret;
36 Объявляет — const FMLAdapterLibrarian& Librarian = FMLAdapterLibrarian::Get();
37 Цикл — for (TMap<FName, FString>::TConstIterator It = Librarian.GetFunctionDescriptionsIterator(); It; ++It)
39   Вызывает Ret.push_back(FSTRING_TO_STD(It->Key.ToString().ToLower()))
41 Возвращает Ret
```

<a id="sym-28168"></a>

## FMLAdapterScribe::ListSensorTypes

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterScribe.cpp, строка 44 · function

```
std::map<std::string,uint32> FMLAdapterScribe::ListSensorTypes()
```

AST · строки 44–55

```
46 Объявляет — std::map<std::string, uint32> Ret;
48 Объявляет — const FMLAdapterLibrarian& Librarian = UMLAdapterManager::Get().GetLibrarian();
49 Цикл — for (auto It = Librarian.GetSensorsClassIterator(); It; ++It)
51   Записывает в Ret[FSTRING_TO_STD(It->Value->GetName())] значение It->Key
54 Возвращает Ret
```

<a id="sym-28169"></a>

## FMLAdapterScribe::ListActuatorTypes

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterScribe.cpp, строка 57 · function

```
std::map<std::string,uint32> FMLAdapterScribe::ListActuatorTypes()
```

AST · строки 57–68

```
59 Объявляет — std::map<std::string, uint32> Ret;
61 Объявляет — const FMLAdapterLibrarian& Librarian = UMLAdapterManager::Get().GetLibrarian();
62 Цикл — for (auto It = Librarian.GetActuatorsClassIterator(); It; ++It)
64   Записывает в Ret[FSTRING_TO_STD(It->Value->GetName())] значение It->Key
67 Возвращает Ret
```

<a id="sym-28170"></a>

## FMLAdapterScribe::GetDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterScribe.cpp, строка 70 · function

```
std::string FMLAdapterScribe::GetDescription(std::string const & ElementName)
```

AST · строки 70–84

```
72 Объявляет — const FMLAdapterLibrarian& Librarian = UMLAdapterManager::Get().GetLibrarian();
73 Объявляет — const FName AsFName = FName(FString(ElementName.c_str()));
74 Объявляет — FString Description;
76 Если (Librarian.GetFunctionDescription(AsFName, Description) || Librarian.GetSensorDescription(AsFName, Description) || Librarian.GetActuatorDescription(AsFName, Description))
80   Возвращает FSTRING_TO_STD(Description)
83 Возвращает std::string("Not Found")
```

<a id="sym-28171"></a>

## UMLAdapterSettings::UMLAdapterSettings

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSettings.cpp, строка 7 · function

```
UMLAdapterSettings::UMLAdapterSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–13

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в DefaultAgentClass значение UMLAdapterAgent::StaticClass()
11 Записывает в ManagerClass значение UMLAdapterManager::StaticClass()
12 Записывает в SessionClass значение UMLAdapterSession::StaticClass()
```

<a id="sym-28172"></a>

## UMLAdapterSettings::GetManagerClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSettings.cpp, строка 15 · function

```
TSubclassOf<UMLAdapterManager> UMLAdapterSettings::GetManagerClass()
```

AST · строки 15–20

```
17 Объявляет — const FSoftClassPath LocalClassName = GET_CONFIG_VALUE(ManagerClass);
18 Объявляет — TSubclassOf<UMLAdapterManager> LocalClass = LocalClassName.TryLoadClass<UMLAdapterManager>();
19 Возвращает LocalClass
```

<a id="sym-28173"></a>

## UMLAdapterSettings::GetSessionClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSettings.cpp, строка 22 · function

```
TSubclassOf<UMLAdapterSession> UMLAdapterSettings::GetSessionClass()
```

AST · строки 22–27

```
24 Объявляет — const FSoftClassPath LocalClassName = GET_CONFIG_VALUE(SessionClass);
25 Объявляет — TSubclassOf<UMLAdapterSession> LocalClass = LocalClassName.TryLoadClass<UMLAdapterSession>();
26 Возвращает LocalClass
```

<a id="sym-28174"></a>

## UMLAdapterSettings::GetAgentClass

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSettings.cpp, строка 29 · function

```
TSubclassOf<UMLAdapterAgent> UMLAdapterSettings::GetAgentClass()
```

AST · строки 29–34

```
31 Объявляет — const FSoftClassPath LocalClassName = GET_CONFIG_VALUE(DefaultAgentClass);
32 Объявляет — TSubclassOf<UMLAdapterAgent> LocalClass = LocalClassName.TryLoadClass<UMLAdapterAgent>();
33 Возвращает LocalClass
```

<a id="sym-28175"></a>

## UMLAdapterSettings::PostEditChangeProperty

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSettings.cpp, строка 37 · function

```
void UMLAdapterSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 37–46

```
39 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
41 Объявляет — const FName PropertyName = (PropertyChangedEvent.Property != NULL) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
42 Если (PropertyName == GET_MEMBER_NAME_CHECKED(UMLAdapterSettings, ManagerClass))
44   Вызывает UMLAdapterManager::RecreateManagerInstance()
```

<a id="sym-28176"></a>

## FMLAdapter::FSpace_Discrete::FSpace_Discrete

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 15 · function

```
FMLAdapter::FSpace_Discrete::FSpace_Discrete(uint32 InCount)
```

AST · строки 15–18

```
15 Инициализирует — : Count(InCount)
17 Записывает в Type значение EMLAdapterSpaceType::Discrete
```

<a id="sym-28177"></a>

## FMLAdapter::FSpace_Discrete::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 20 · function

```
FString FMLAdapter::FSpace_Discrete::ToJson() const
```

AST · строки 20–23

```
22 Возвращает FString::Printf(TEXT("{\"%s\":%d}"), *EnumToString(Type), Count)
```

<a id="sym-28178"></a>

## FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 28 · function

```
FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete(uint32 InCount,uint32 InValues)
```

AST · строки 28–36

```
30 Записывает в Type значение EMLAdapterSpaceType::MultiDiscrete
31 Вызывает Options.AddUninitialized(InCount)
32 Цикл — for (uint32 Index = 0; Index < InCount; ++Index)
34   Записывает в Options[Index] значение InValues
```

<a id="sym-28179"></a>

## FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 38 · function

```
FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete(std::initializer_list<uint32> InOptions)
```

AST · строки 38–42

```
39 Инициализирует — : Options(InOptions)
41 Записывает в Type значение EMLAdapterSpaceType::MultiDiscrete
```

<a id="sym-28180"></a>

## FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 44 · function

```
FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete(const TArray<uint32> & InOptions)
```

AST · строки 44–48

```
45 Инициализирует — : Options(InOptions)
47 Записывает в Type значение EMLAdapterSpaceType::MultiDiscrete
```

<a id="sym-28181"></a>

## FMLAdapter::FSpace_MultiDiscrete::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 50 · function

```
FString FMLAdapter::FSpace_MultiDiscrete::ToJson() const
```

AST · строки 50–61

```
52 Объявляет — FString ShapeString;
53 Перебор — for (uint32 Option : Options)
55   Обновляет ShapeString операцией += с FString::Printf(TEXT("%d,"), Option)
58 Вызывает ShapeString.RemoveAt(ShapeString.Len() - 1, EAllowShrinking::No)
60 Возвращает FString::Printf(TEXT("{\"%s\":[%s]}"), *EnumToString(Type), *ShapeString)
```

<a id="sym-28182"></a>

## FMLAdapter::FSpace_Box::FSpace_Box

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 66 · function

```
FMLAdapter::FSpace_Box::FSpace_Box()
```

Выполняет присваивание Type из EMLAdapterSpaceType::Box. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в Type значение EMLAdapterSpaceType::Box
```

<a id="sym-28183"></a>

## FMLAdapter::FSpace_Box::FSpace_Box

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 71 · function

```
FMLAdapter::FSpace_Box::FSpace_Box(std::initializer_list<uint32> InShape,float InLow,float InHigh)
```

AST · строки 71–77

```
72 Инициализирует — : Low(InLow), High(InHigh)
74 Записывает в Shape значение InShape
75 Вызывает ensure(Shape.Num() > 0)
76 Записывает в Type значение EMLAdapterSpaceType::Box
```

<a id="sym-28184"></a>

## FMLAdapter::FSpace_Box::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 79 · function

```
FString FMLAdapter::FSpace_Box::ToJson() const
```

AST · строки 79–98

```
81 Если (!ensure(Shape.Num() > 0))
83   Возвращает TEXT("{\"error\":\"No shape\"}")
85 Если (Shape.Num() == 1)
87   Возвращает FString::Printf(TEXT("{\"%s\":[%f,%f,%d]}"), *EnumToString(Type), Low, High, Shape[0])
90 Объявляет — FString ShapeString;
91 Перебор — for (uint32 Size : Shape)
93   Обновляет ShapeString операцией += с FString::Printf(TEXT("%d,"), Size)
96 Вызывает ShapeString.RemoveAt(ShapeString.Len() - 1, EAllowShrinking::No)
97 Возвращает FString::Printf(TEXT("{\"%s\":[%f,%f,%s]}"), *EnumToString(Type), Low, High, *ShapeString)
```

<a id="sym-28185"></a>

## FMLAdapter::FSpace_Box::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 100 · function

```
int32 FMLAdapter::FSpace_Box::Num() const
```

AST · строки 100–108

```
102 Объявляет — uint32 Result = 1;
103 Перебор — for (uint32 N : Shape)
105   Обновляет Result операцией *= с N
107 Возвращает int32(Result)
```

<a id="sym-28186"></a>

## FMLAdapter::FSpace_Tuple::FSpace_Tuple

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 113 · function

```
FMLAdapter::FSpace_Tuple::FSpace_Tuple()
```

Выполняет присваивание Type из EMLAdapterSpaceType::Tuple. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в Type значение EMLAdapterSpaceType::Tuple
```

<a id="sym-28187"></a>

## FMLAdapter::FSpace_Tuple::FSpace_Tuple

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 118 · function

```
FMLAdapter::FSpace_Tuple::FSpace_Tuple(std::initializer_list<TSharedPtr<FSpace>> InitList)
```

AST · строки 118–122

```
119 Инициализирует — : SubSpaces(InitList)
121 Записывает в Type значение EMLAdapterSpaceType::Tuple
```

<a id="sym-28188"></a>

## FMLAdapter::FSpace_Tuple::FSpace_Tuple

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 124 · function

```
FMLAdapter::FSpace_Tuple::FSpace_Tuple(TArray<TSharedPtr<FSpace>> & InSubSpaces)
```

AST · строки 124–128

```
125 Инициализирует — : SubSpaces(InSubSpaces)
127 Записывает в Type значение EMLAdapterSpaceType::Tuple
```

<a id="sym-28189"></a>

## FMLAdapter::FSpace_Tuple::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 130 · function

```
FString FMLAdapter::FSpace_Tuple::ToJson() const
```

AST · строки 130–140

```
132 Объявляет — FString Contents;
133 Перебор — for (const TSharedPtr<FSpace>& Space : SubSpaces)
135   Обновляет Contents операцией += с Space->ToJson()
136   Обновляет Contents операцией += с TEXT(",")
138 Вызывает Contents.RemoveAt(Contents.Len() - 1, EAllowShrinking::No)
139 Возвращает FString::Printf(TEXT("{\"%s\":[%s]}"), *EnumToString(Type), *Contents)
```

<a id="sym-28190"></a>

## FMLAdapter::FSpace_Tuple::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 142 · function

```
int32 FMLAdapter::FSpace_Tuple::Num() const
```

AST · строки 142–150

```
144 Объявляет — int32 Result = 0;
145 Перебор — for (const TSharedPtr<FSpace>& Space : SubSpaces)
147   Обновляет Result операцией += с Space->Num()
149 Возвращает Result
```

<a id="sym-28191"></a>

## FMLAdapterDescription::FromJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 156 · function

```
bool FMLAdapterDescription::FromJson(const FString & JsonString,FMLAdapterDescription & OutInstance)
```

AST · строки 156–162

```
159 Вызывает ensureMsgf(false, TEXT("FMLAdapterDescription::FromJson not implemented"))
161 Возвращает (OutInstance.IsEmpty() == false)
```

<a id="sym-28192"></a>

## PairArrayToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 164 · function

```
bool PairArrayToJson(const TArray<TPair<FString,FString>> & Array,TSharedRef<FJsonObject> & Out)
```

AST · строки 164–171

```
166 Перебор — for (const auto& Pair : Array)
168   Вызывает Out->SetField(Pair.Get<0>(), MakeShared<FJsonValueString>(Pair.Get<1>()))
170 Возвращает true
```

<a id="sym-28193"></a>

## PairArrayToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 173 · function

```
bool PairArrayToJson(const TArray<TPair<FString,FMLAdapterDescription>> & Array,TSharedRef<FJsonObject> & Out)
```

AST · строки 173–180

```
175 Перебор — for (const auto& Pair : Array)
177   Вызывает Out->SetField(Pair.Get<0>(), MakeShared<FJsonValueString>(Pair.Get<1>().ToJson()))
179 Возвращает true
```

<a id="sym-28194"></a>

## MapToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 182 · function

```
bool MapToJson(const TMap<FString,FString> & Map,TSharedRef<FJsonObject> & Out)
```

AST · строки 182–190

```
184 Перебор — for (const auto& KeyVal : Map)
186   Вызывает Out->SetField(KeyVal.Key, MakeShared<FJsonValueString>(KeyVal.Value))
189 Возвращает true
```

<a id="sym-28195"></a>

## FMLAdapterDescription::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 192 · function

```
FString FMLAdapterDescription::ToJson() const
```

AST · строки 192–232

```
194 Объявляет — FString RetString;
196 Если (PrepData.Num() > 0)
198   Если (PrepData.Num() > 1)
200     Обновляет RetString операцией += с TEXT("[")
202   Перебор — for (auto Str : PrepData)
204     Обновляет RetString операцией += с Str
205     Обновляет RetString операцией += с TEXT(",")
208   Вызывает RetString.RemoveAt(RetString.Len() - 1, EAllowShrinking::No)
209   Если (PrepData.Num() > 1)
211     Обновляет RetString операцией += с TEXT("]")
214 Иначе
216   Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
218   Объявляет — bool bValid = false;
220   Записывает в bValid значение PairArrayToJson(Data, JsonObject)
222   Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&RetString, /*Indent=*/0);
224   Если (FJsonSerializer::Serialize(JsonObject, JsonWriter) == false)
226     Вызывает UE_LOGF(LogJson, Warning, "UStructToFormattedObjectString - Unable to write out json")
228   Вызывает JsonWriter->Close()
231 Возвращает RetString
```

<a id="sym-28196"></a>

## FMLAdapterSpaceDescription::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterSpace.cpp, строка 237 · function

```
FString FMLAdapterSpaceDescription::ToJson() const
```

AST · строки 237–255

```
239 Объявляет — FString RetString;
240 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
242 Объявляет — bool bValid = false;
244 Записывает в bValid значение PairArrayToJson(Data, JsonObject)
246 Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&RetString, /*Indent=*/0);
248 Если (FJsonSerializer::Serialize(JsonObject, JsonWriter) == false)
250   Вызывает UE_LOGF(LogJson, Warning, "UStructToFormattedObjectString - Unable to write out json")
252 Вызывает JsonWriter->Close()
254 Возвращает RetString
```

<a id="sym-28197"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterTypes.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogMLAdapter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-28198"></a>

## FMLAdapter::ActorToController

Plugins/AI/MLAdapter/Source/MLAdapter/Private/MLAdapterTypes.cpp, строка 11 · function

```
AController * FMLAdapter::ActorToController(AActor & Actor)
```

AST · строки 11–20

```
13 Объявляет — AController* AsController = Cast<AController>(&Actor);
14 Если (AsController == nullptr)
16   Объявляет — APawn* AsPawn = Cast<APawn>(&Actor);
17   Записывает в AsController значение AsPawn ? AsPawn->GetController() : nullptr
19 Возвращает AsController
```

<a id="sym-28199"></a>

## __anon2e25a92e0111::GetServerModeForWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 33 · function

```
EMLAdapterServerMode __anon2e25a92e0111::GetServerModeForWorld(UWorld & World)
```

AST · строки 33–51

```
35 Объявляет — EMLAdapterServerMode Mode = EMLAdapterServerMode::Invalid;
36 Выбор ветви — switch (World.GetNetMode())
38   Ветка NM_Standalone
39   Ветка NM_ListenServer
40     Записывает в Mode значение EMLAdapterServerMode::Standalone
41     Выходит из ближайшего цикла или switch — break;
42   Ветка NM_DedicatedServer
43     Записывает в Mode значение EMLAdapterServerMode::Server
44     Выходит из ближайшего цикла или switch — break;
45   Ветка NM_Client
46     Записывает в Mode значение EMLAdapterServerMode::Client
47     Выходит из ближайшего цикла или switch — break;
49 Вызывает ensure(Mode != EMLAdapterServerMode::Invalid)
50 Возвращает Mode
```

<a id="sym-28200"></a>

## UMLAdapterManager::RecreateManagerInstance

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 54 · function

```
void UMLAdapterManager::RecreateManagerInstance()
```

AST · строки 54–76

```
56 Ветка препроцессора — #if WITH_EDITOR
57   Если (UMLAdapterManager::IsReady())
59     Объявляет — UMLAdapterManager& PreviousInstance = UMLAdapterManager::Get();
60     Вызывает PreviousInstance.ConditionalBeginDestroy()
64 Объявляет — TSubclassOf<UMLAdapterManager> SettingsManagerClass = UMLAdapterSettings::GetManagerClass().Get();
65 Объявляет — UClass* Class = SettingsManagerClass ? SettingsManagerClass.Get() : UMLAdapterManager::StaticClass();
69 Вызывает UE_LOGF(LogMLAdapter, Log, "Creating MLAdapter manager of class %ls", *GetNameSafe(Class))
71 Объявляет — UMLAdapterManager* NewInstance = NewObject<UMLAdapterManager>(GEngine, Class);
72 Вызывает check(NewInstance)
73 Вызывает NewInstance->AddToRoot()
75 Вызывает UMLAdapterManager::OnPostInit.Broadcast()
```

<a id="sym-28201"></a>

## FManagerBootloader::FManagerBootloader

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 80 · function

```
FManagerBootloader::FManagerBootloader()
```

AST · строки 80–86

```
82 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { UMLAdapterManager::RecreateManagerInstance(); })
```

<a id="sym-28202"></a>

## FManagerBootloader::FManagerBootloader::__anon2e25a92e0202

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 83 · function

```
FManagerBootloader::FManagerBootloader::__anon2e25a92e0202()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает UMLAdapterManager::RecreateManagerInstance()
```

<a id="sym-28203"></a>

## UMLAdapterManager::UMLAdapterManager

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 100 · function

```
UMLAdapterManager::UMLAdapterManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 100–112

```
101 Инициализирует — : Super(ObjectInitializer)
103 Записывает в bCommonFunctionsAdded значение false
104 Записывает в bTickWorldManually значение false
106 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
108   Вызывает ensure(ManagerInstance == nullptr)
110   Записывает в ManagerInstance значение this
```

<a id="sym-28204"></a>

## UMLAdapterManager::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 114 · function

```
void UMLAdapterManager::PostInitProperties()
```

AST с фрагментами · строки 114–133

```
116 Вызывает Super::PostInitProperties()
118 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
120   Вызывает Librarian.GatherClasses()
122   Вызывает BindToDelegates()
125   Фрагмент с неоднозначным синтаксисом — UWorld* World =
126   Ветка препроцессора — #if WITH_EDITOR
127     Операция — GIsEditor ? GWorld : #endif // WITH_EDITOR (GEngine->GetWorldContexts().Num() > 0 ? GEngine->GetWorldContexts()[0].World() : nullptr)
131     Вызывает OnPostWorldInit(World, UWorld::InitializationValues())
```

<a id="sym-28205"></a>

## UMLAdapterManager::BeginDestroy

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 135 · function

```
void UMLAdapterManager::BeginDestroy()
```

AST · строки 135–146

```
137 Вызывает SetSession(nullptr)
138 Если (ManagerInstance == this)
141   Записывает в ManagerInstance значение nullptr
143 Вызывает StopServer()
144 Вызывает CleanUpDelegates()
145 Вызывает Super::BeginDestroy()
```

<a id="sym-28206"></a>

## UMLAdapterManager::StopServer

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 148 · function

```
void UMLAdapterManager::StopServer()
```

AST · строки 148–158

```
150 Если (RPCServerInstance)
152   Вызывает UE_LOGF(LogMLAdapter, Log, "Stopping RPC server.")
153   Вызывает RPCServerInstance->stop()
154   Операция — delete RPCServerInstance
155   Записывает в RPCServerInstance значение nullptr
157 Записывает в CurrentFunctionMode значение EMLAdapterServerMode::Invalid
```

<a id="sym-28207"></a>

## UMLAdapterManager::StartServer

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 160 · function

```
void UMLAdapterManager::StartServer(uint16 Port,EMLAdapterServerMode InMode,uint16 ServerThreads)
```

AST · строки 160–211

```
162 Вызывает StopServer()
164 Записывает в RequestedFunctionMode значение InMode
165 Записывает в ServerThreads значение FMath::Max< uint16>(1, ServerThreads)
167 Объявляет — EMLAdapterServerMode NewMode = InMode;
168 Если (InMode == EMLAdapterServerMode::Invalid || InMode == EMLAdapterServerMode::AutoDetect)
170   Если (LastActiveWorld)
172     Записывает в NewMode значение GetServerModeForWorld(*LastActiveWorld)
174   Иначе
174     Если (GIsEditor || (GIsClient && GIsServer))
176       Записывает в NewMode значение EMLAdapterServerMode::Standalone
178     Иначе
178       Если (GIsClient)
180         Записывает в NewMode значение EMLAdapterServerMode::Client
182       Иначе
184         Записывает в NewMode значение EMLAdapterServerMode::Server
188 Вызывает UE_LOGF(LogMLAdapter, Log, "Starting RPC server on port %d.", Port)
189 Записывает в RPCServerInstance значение new FRPCServer(Port)
190 Записывает в CurrentPort значение Port
191 Вызывает check(RPCServerInstance)
193 Записывает в bCommonFunctionsAdded значение false
195 Записывает в CurrentFunctionMode значение NewMode
196 Выбор ветви — switch (NewMode)
198   Ветка EMLAdapterServerMode::Client
199     Вызывает ConfigureAsClient(*RPCServerInstance)
200     Выходит из ближайшего цикла или switch — break;
201   Ветка EMLAdapterServerMode::Server
202     Вызывает ConfigureAsServer(*RPCServerInstance)
203     Выходит из ближайшего цикла или switch — break;
204   Ветка default
205     Вызывает ConfigureAsClient(*RPCServerInstance)
206     Вызывает ConfigureAsServer(*RPCServerInstance)
207     Выходит из ближайшего цикла или switch — break;
209 Записывает в CurrentServerThreads значение ServerThreads
210 Вызывает RPCServerInstance->async_run(ServerThreads)
```

<a id="sym-28208"></a>

## UMLAdapterManager::ConfigureAsStandalone

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 213 · function

```
void UMLAdapterManager::ConfigureAsStandalone(FRPCServer & Server)
```

AST · строки 213–217

```
215 Вызывает ConfigureAsServer(Server)
216 Вызывает ConfigureAsClient(Server)
```

<a id="sym-28209"></a>

## UMLAdapterManager::EnsureAISystemPresence

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 219 · function

```
void UMLAdapterManager::EnsureAISystemPresence(UWorld & World)
```

AST · строки 219–229

```
221 Если (World.GetAISystem())
223   Завершает вызов без значения
226 Объявляет — UAISystemBase* AISystem = World.CreateAISystem();
228 Вызывает ensure(AISystem)
```

<a id="sym-28210"></a>

## UMLAdapterManager::EnsureNavigationSystemPresence

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 231 · function

```
void UMLAdapterManager::EnsureNavigationSystemPresence(UWorld & World)
```

AST · строки 231–241

```
233 Если (World.GetNavigationSystem())
235   Завершает вызов без значения
238 Вызывает FNavigationSystem::AddNavigationSystemToWorld(World)
240 Вызывает ensure(World.GetNavigationSystem())
```

<a id="sym-28211"></a>

## UMLAdapterManager::IsRunning

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 243 · function

```
bool UMLAdapterManager::IsRunning() const
```

AST · строки 243–246

```
245 Возвращает (RPCServerInstance != nullptr)
```

<a id="sym-28212"></a>

## UMLAdapterManager::GetStatId

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 248 · function

```
TStatId UMLAdapterManager::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UMLAdapterManager, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UMLAdapterManager, STATGROUP_Tickables)
```

<a id="sym-28213"></a>

## UMLAdapterManager::GetTickableTickType

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 253 · function

```
ETickableTickType UMLAdapterManager::GetTickableTickType() const
```

AST · строки 253–256

```
255 Возвращает HasAnyFlags(RF_ClassDefaultObject) ? ETickableTickType::Never : ETickableTickType::Always
```

<a id="sym-28214"></a>

## UMLAdapterManager::IsTickable

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 258 · function

```
bool UMLAdapterManager::IsTickable() const
```

AST · строки 258–261

```
260 Возвращает (HasAnyFlags(RF_ClassDefaultObject) == false)
```

<a id="sym-28215"></a>

## UMLAdapterManager::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 263 · function

```
void UMLAdapterManager::Tick(float DeltaTime)
```

AST · строки 263–274

```
265 Если (IsWorldRealTime() || StepsRequested > 0)
267   Если (Session)
269     Записывает в DeltaTime значение IsWorldRealTime() ? DeltaTime : (1.f / WorldFPS)
270     Вызывает Session->Tick(DeltaTime)
272   Операция — --StepsRequested
```

<a id="sym-28216"></a>

## UMLAdapterManager::CreateNewSession

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 276 · function

```
UMLAdapterSession * UMLAdapterManager::CreateNewSession()
```

AST · строки 276–289

```
278 Объявляет — UClass* Class = UMLAdapterSettings::GetSessionClass().Get() ? UMLAdapterSettings::GetSessionClass().Get() : UMLAdapterSession::StaticClass();
282 Вызывает UE_LOGF(LogMLAdapter, Log, "Creating MLAdapter session of class %ls", *GetNameSafe(Class))
284 Объявляет — UMLAdapterSession* NewSession = FMLAdapter::NewObject<UMLAdapterSession>(this, Class);
285 Вызывает check(NewSession)
286 Вызывает NewSession->SetWorld(LastActiveWorld)
288 Возвращает NewSession
```

<a id="sym-28217"></a>

## UMLAdapterManager::SetSession

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 291 · function

```
void UMLAdapterManager::SetSession(UMLAdapterSession * NewSession)
```

AST · строки 291–311

```
293 Если (Session != nullptr && (NewSession == nullptr || Session != NewSession))
295   Вызывает Session->Close()
297   Вызывает Session->ClearInternalFlags(EInternalObjectFlags::Async)
298   Записывает в Session значение nullptr
300 Записывает в Session значение NewSession
301 Если (Session)
306   Вызывает Session->SetInternalFlags(EInternalObjectFlags::Async)
307   Вызывает Session->Open()
310 Вызывает OnCurrentSessionChanged.Broadcast()
```

<a id="sym-28218"></a>

## UMLAdapterManager::CloseSession

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 313 · function

```
void UMLAdapterManager::CloseSession(UMLAdapterSession & InSession)
```

AST · строки 313–320

```
316 Если (&InSession == Session)
318   Вызывает SetSession(nullptr)
```

<a id="sym-28219"></a>

## UMLAdapterManager::GetSession

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 322 · function

```
UMLAdapterSession & UMLAdapterManager::GetSession()
```

Границы Ctags · строки 322–330

```
324 Если (Session == nullptr)
326   Вызывает SetSession(CreateNewSession())
328 Вызывает check(Session)
329 Возвращает *Session
```

<a id="sym-28220"></a>

## UMLAdapterManager::BindToDelegates

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 332 · function

```
void UMLAdapterManager::BindToDelegates()
```

AST · строки 332–354

```
340 Записывает в OnPostWorldInitializationHandle значение FWorldDelegates::OnPostWorldInitialization.AddUObject(this, &UMLAdapterManager::OnPostWorldInit)
341 Записывает в OnWorldCleanupHandle значение FWorldDelegates::OnWorldCleanup.AddUObject(this, &UMLAdapterManager::OnWorldCleanup)
344 Записывает в OnGameModeInitializedHandle значение FGameModeEvents::OnGameModeInitializedEvent().AddUObject(this, &UMLAdapterManager::OnGameModeInitialized)
346 Записывает в OnGameModePostLoginHandle значение FGameModeEvents::OnGameModePostLoginEvent().AddUObject(this, &UMLAdapterManager::OnGameModePostLogin)
348 Записывает в OnGameModeMatchStateSetHandle значение FGameModeEvents::OnGameModeMatchStateSetEvent().AddUObject(this, &UMLAdapterManager::OnGameModeMatchStateSet)
350 Ветка препроцессора — #if WITH_EDITORONLY_DATA
351   Записывает в BeginPIEHandle значение FEditorDelegates::BeginPIE.AddUObject(this, &UMLAdapterManager::OnBeginPIE)
352   Записывает в EndPIEHandle значение FEditorDelegates::EndPIE.AddUObject(this, &UMLAdapterManager::OnEndPIE)
```

<a id="sym-28221"></a>

## UMLAdapterManager::CleanUpDelegates

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 356 · function

```
void UMLAdapterManager::CleanUpDelegates()
```

AST · строки 356–368

```
358 Вызывает FWorldDelegates::OnPostWorldInitialization.Remove(OnPostWorldInitializationHandle)
359 Вызывает FWorldDelegates::OnWorldCleanup.Remove(OnWorldCleanupHandle)
360 Вызывает FGameModeEvents::OnGameModeInitializedEvent().Remove(OnGameModeInitializedHandle)
361 Вызывает FGameModeEvents::OnGameModePostLoginEvent().Remove(OnGameModePostLoginHandle)
362 Вызывает FGameModeEvents::OnGameModeMatchStateSetEvent().Remove(OnGameModeMatchStateSetHandle)
364 Ветка препроцессора — #if WITH_EDITORONLY_DATA
365   Вызывает FEditorDelegates::BeginPIE.Remove(BeginPIEHandle)
366   Вызывает FEditorDelegates::EndPIE.Remove(EndPIEHandle)
```

<a id="sym-28222"></a>

## UMLAdapterManager::ShouldInitForWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 370 · function

```
bool UMLAdapterManager::ShouldInitForWorld(const UWorld & World) const
```

AST · строки 370–383

```
372 Если (!World.IsGameWorld())
374   Возвращает false
377 Ветка препроцессора — #if WITH_EDITOR
378   Возвращает World.WorldType == EWorldType::Game || (World.WorldType == EWorldType::PIE && World.HasAnyFlags(RF_WasLoaded))
380   Ветка препроцессора — #else
381     Возвращает true
```

<a id="sym-28223"></a>

## UMLAdapterManager::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 385 · function

```
void UMLAdapterManager::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

AST · строки 385–404

```
387 Если (World && ShouldInitForWorld(*World))
389   Записывает в LastActiveWorld значение World
390   Если ((RequestedFunctionMode == EMLAdapterServerMode::Invalid || RequestedFunctionMode == EMLAdapterServerMode::AutoDetect) && GetServerModeForWorld(*World) != CurrentFunctionMode)
394     Объявляет — uint16 Port = UMLAdapterSettings::GetDefaultRPCServerPort();
395     Вызывает FParse::Value(FCommandLine::Get(), TEXT("MLAdapterPort="), Port)
396     Вызывает StartServer(Port, GetServerModeForWorld(*World), CurrentServerThreads)
399   Если (HasSession())
401     Вызывает GetSession().OnPostWorldInit(*World)
```

<a id="sym-28224"></a>

## UMLAdapterManager::OnWorldCleanup

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 406 · function

```
void UMLAdapterManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 406–421

```
409 Если (World && World->IsGameWorld())
411   Если (World == LastActiveWorld)
413     Записывает в LastActiveWorld значение nullptr
416   Если (HasSession())
418     Вызывает CloseSession(GetSession())
```

<a id="sym-28225"></a>

## UMLAdapterManager::OnBeginPIE

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 423 · function

```
void UMLAdapterManager::OnBeginPIE(const bool bIsSimulating)
```

AST · строки 423–426

```
424 Пустое тело функции.
```

<a id="sym-28226"></a>

## UMLAdapterManager::OnEndPIE

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 428 · function

```
void UMLAdapterManager::OnEndPIE(const bool bIsSimulating)
```

AST · строки 428–431

```
429 Пустое тело функции.
```

<a id="sym-28227"></a>

## UMLAdapterManager::OnGameModeInitialized

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 433 · function

```
void UMLAdapterManager::OnGameModeInitialized(AGameModeBase * GameMode)
```

AST · строки 433–439

```
435 Если (GameMode && HasSession())
437   Вызывает GetSession().OnGameModeInitialized(*GameMode)
```

<a id="sym-28228"></a>

## UMLAdapterManager::OnGameModePostLogin

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 441 · function

```
void UMLAdapterManager::OnGameModePostLogin(AGameModeBase * GameMode,APlayerController * NewPlayer)
```

AST · строки 441–447

```
443 Если (GameMode && NewPlayer && HasSession())
445   Вызывает GetSession().OnGameModePostLogin(GameMode, NewPlayer)
```

<a id="sym-28229"></a>

## UMLAdapterManager::OnGameModeMatchStateSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 449 · function

```
void UMLAdapterManager::OnGameModeMatchStateSet(FName MatchState)
```

AST · строки 449–455

```
451 Если (HasSession())
453   Вызывает GetSession().OnGameModeMatchStateSet(MatchState)
```

<a id="sym-28230"></a>

## UMLAdapterManager::ResetWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 457 · function

```
void UMLAdapterManager::ResetWorld()
```

AST · строки 457–480

```
459 Ветка препроцессора — #if WITH_EDITORONLY_DATA
461   Если (GIntraFrameDebuggingGameThread)
463     Записывает в GIntraFrameDebuggingGameThread значение false
467 Если (LastActiveWorld)
469   Объявляет — AGameModeBase* GameMode = LastActiveWorld->GetAuthGameMode<AGameModeBase>();
470   Если (GameMode)
472     Вызывает GameMode->ResetLevel()
476 Если (HasSession())
478   Вызывает GetSession().ResetWorld()
```

<a id="sym-28231"></a>

## UMLAdapterManager::SetManualWorldTickEnabled

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 482 · function

```
void UMLAdapterManager::SetManualWorldTickEnabled(bool bEnable)
```

AST · строки 482–489

```
484 Записывает в bTickWorldManually значение bEnable
485 Если (Session)
487   Вызывает Session->SetManualWorldTickEnabled(bEnable)
```

<a id="sym-28232"></a>

## UMLAdapterManager::Exec

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 491 · function

```
bool UMLAdapterManager::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 491–505

```
493 Если (HasAnyFlags(RF_ClassDefaultObject))
495   Возвращает false
498 Если (FParse::Command(&Cmd, TEXT("mladapter_session_stop")))
500   Вызывает SetSession(nullptr)
501   Возвращает true
504 Возвращает false
```

<a id="sym-28233"></a>

## FMLAdapterConsoleCommands::FHelper::RestartServer

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 511 · function

```
void FMLAdapterConsoleCommands::FHelper::RestartServer(const TArray<FString> & Args,UWorld *)
```

AST · строки 511–521

```
513 Объявляет — UMLAdapterManager& Manager = UMLAdapterManager::Get();
514 Объявляет — uint16 Port = UMLAdapterSettings::GetDefaultRPCServerPort();
515 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MLAdapterPort="), Port)
516 Если (Args.Num() > 0)
518   Записывает в Port значение uint16(TCString<TCHAR>::Atoi(*Args[0]))
520 Вызывает Manager.StartServer(Port, Manager.CurrentFunctionMode, Manager.CurrentServerThreads)
```

<a id="sym-28234"></a>

## FMLAdapterConsoleCommands::__anon2e25a92e0302

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager.cpp, строка 525 · function

```
FMLAdapterConsoleCommands::__anon2e25a92e0302()
```

Лямбда AST · строки 525–527

```
524 Захват лямбды — []
526 Вызывает UMLAdapterManager::Get().SetSession(nullptr)
```

<a id="sym-28235"></a>

## UMLAdapterManager::AddCommonFunctions

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 28 · function

```
void UMLAdapterManager::AddCommonFunctions(FRPCServer & Server)
```

AST · строки 28–93

```
30 Если (bCommonFunctionsAdded)
32   Завершает вызов без значения
35 Ветка препроцессора — #if WITH_RPCLIB
36   Вызывает Server.bind("list_functions", &FMLAdapterScribe::ListFunctions)
37   Вызывает Librarian.AddRPCFunctionDescription(TEXT("list_functions"), TEXT("(), Lists all functions available through RPC"))
39   Вызывает Server.bind("get_description", [](std::string const& ElementName) { return FMLAdapterScribe::GetDescription(ElementName); })
42   Вызывает Librarian.AddRPCFunctionDescription(TEXT("get_description"), TEXT("(string ElementName), Describes given element"))
44   Вызывает Server.bind("list_sensor_types", &FMLAdapterScribe::ListSensorTypes)
45   Вызывает Librarian.AddRPCFunctionDescription(TEXT("list_sensor_types"), TEXT("(), Lists all sensor types available to agents. Note that some of sensors might not make sense in a given environment (like reading keyboard in an mouse-only game)."))
47   Вызывает Server.bind("list_actuator_types", &FMLAdapterScribe::ListActuatorTypes)
48   Вызывает Librarian.AddRPCFunctionDescription(TEXT("list_actuator_types"), TEXT("(), Lists all actuator types available to agents. Note that some of actuators might not make sense in a given environment (like faking keyboard actions in an mouse-only game)."))
50   Вызывает Server.bind("ping", []() { return true; })
51   Вызывает Librarian.AddRPCFunctionDescription(TEXT("ping"), TEXT("(), Checks if the RPC server is still alive and responding."))
53   Вызывает Server.bind("get_name", []() { return std::string(TCHAR_TO_UTF8(GInternalProjectName)); })
56   Вызывает Librarian.AddRPCFunctionDescription(TEXT("get_name"), TEXT("(), Fetches a human-readable identifier of the environment the external client is connected to."))
58   Вызывает Server.bind("is_finished", [this](FMLAdapter::FAgentID AgentID) { return HasSession() == false || GetSession().IsDone() || GetSession().GetAgent(AgentID) == nullptr || GetSession().GetAgent(AgentID)->IsDone(); })
62   Вызывает Librarian.AddRPCFunctionDescription(TEXT("is_finished"), TEXT("(agent_id), Checks if the game/simulation/episode is done for given agent_id."))
64   Вызывает Server.bind("exit", []() { FPlatformMisc::RequestExit(/*bForce=*/false); })
67   Вызывает Librarian.AddRPCFunctionDescription(TEXT("exit"), TEXT("(), Closes the UnrealEngine instance."))
69   Вызывает Server.bind("batch_is_finished", [this](std::vector<FMLAdapter::FAgentID> AgentIDs) { std::vector<bool> Results; if (HasSession() == false || GetSession().IsDone()) { for (int Index = 0; Index < int(AgentIDs.size()); ++Index) { Results.push_back(true); } } else { UMLAdapterSession& SessionInstance = GetSession(); for (const FMLAdapter::FAgentID& AgentID : AgentIDs) { UMLAdapterAgent* Agent = SessionInstance.GetAgent(AgentID); Results.push_back(Agent == nullptr || Agent->IsDone()); } } return Results; })
89   Вызывает Librarian.AddRPCFunctionDescription(TEXT("batch_is_finished"), TEXT("(), Multi-agent version of is_finished"))
92 Записывает в bCommonFunctionsAdded значение true
```

<a id="sym-28236"></a>

## UMLAdapterManager::AddCommonFunctions::__anon412f35cc0102

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 39 · function

```
UMLAdapterManager::AddCommonFunctions::__anon412f35cc0102(std::string const& ElementName)
```

Лямбда AST · строки 39–41

```
39 Захват лямбды — []
40 Возвращает FMLAdapterScribe::GetDescription(ElementName)
```

<a id="sym-28237"></a>

## UMLAdapterManager::AddCommonFunctions::__anon412f35cc0202

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 50 · function

```
UMLAdapterManager::AddCommonFunctions::__anon412f35cc0202()
```

Лямбда AST · строки 50–50

```
50 Захват лямбды — []
50 Возвращает true
```

<a id="sym-28238"></a>

## UMLAdapterManager::AddCommonFunctions::__anon412f35cc0302

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 53 · function

```
UMLAdapterManager::AddCommonFunctions::__anon412f35cc0302()
```

Лямбда AST · строки 53–55

```
53 Захват лямбды — []
54 Возвращает std::string(TCHAR_TO_UTF8(GInternalProjectName))
```

<a id="sym-28239"></a>

## UMLAdapterManager::AddCommonFunctions::__anon412f35cc0402

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 58 · function

```
UMLAdapterManager::AddCommonFunctions::__anon412f35cc0402(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 58–61

```
58 Захват лямбды — [this]
59 Возвращает HasSession() == false || GetSession().IsDone() || GetSession().GetAgent(AgentID) == nullptr || GetSession().GetAgent(AgentID)->IsDone()
```

<a id="sym-28240"></a>

## UMLAdapterManager::AddCommonFunctions::__anon412f35cc0502

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 64 · function

```
UMLAdapterManager::AddCommonFunctions::__anon412f35cc0502()
```

Лямбда AST · строки 64–66

```
64 Захват лямбды — []
65 Вызывает FPlatformMisc::RequestExit(/*bForce=*/false)
```

<a id="sym-28241"></a>

## UMLAdapterManager::AddCommonFunctions::__anon412f35cc0602

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 69 · function

```
UMLAdapterManager::AddCommonFunctions::__anon412f35cc0602(std::vector<FMLAdapter::FAgentID> AgentIDs)
```

Лямбда AST · строки 69–88

```
69 Захват лямбды — [this]
70 Объявляет — std::vector<bool> Results;
71 Если (HasSession() == false || GetSession().IsDone())
73   Цикл — for (int Index = 0; Index < int(AgentIDs.size()); ++Index)
75     Вызывает Results.push_back(true)
78 Иначе
80   Объявляет — UMLAdapterSession& SessionInstance = GetSession();
81   Перебор — for (const FMLAdapter::FAgentID& AgentID : AgentIDs)
83     Объявляет — UMLAdapterAgent* Agent = SessionInstance.GetAgent(AgentID);
84     Вызывает Results.push_back(Agent == nullptr || Agent->IsDone())
87 Возвращает Results
```

<a id="sym-28242"></a>

## UMLAdapterManager::ConfigureAsClient

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 95 · function

```
void UMLAdapterManager::ConfigureAsClient(FRPCServer & Server)
```

AST · строки 95–312

```
97 Вызывает UE_LOGF(LogMLAdapter, Log, "\tconfiguring as client")
99 Вызывает AddCommonFunctions(Server)
101 Ветка препроцессора — #if WITH_RPCLIB
102   Вызывает Server.bind("add_agent", [this]() { return CallOnGameThread<FMLAdapter::FAgentID>([this]() { return GetSession().AddAgent(); }); })
108   Вызывает Librarian.AddRPCFunctionDescription(TEXT("add_agent"), TEXT("Adds a default agent for current environment. Returns added agent's ID if successful, uint(-1) if failed."))
110   Вызывает Server.bind("get_agent_config", [this](FMLAdapter::FAgentID AgentID) { CHECK_AGENTID(AgentID); const FMLAdapterAgentConfig& Config = GetSession().GetAgent(AgentID)->GetConfig(); return FSTRING_TO_STD(FMLAdapter::StructToJsonString(Config)); })
115   Вызывает Librarian.AddRPCFunctionDescription(TEXT("get_agent_config"), TEXT("(uint AgentID), Retrieves given agent's config in JSON formatted string"))
117   Вызывает Server.bind("act", [this](FMLAdapter::FAgentID AgentID, std::vector<float> ValueStream) { CHECK_AGENTID(AgentID); UMLAdapterAgent* Agent = GetSession().GetAgent(AgentID); check(Agent); const uint8* DataPtr = (const uint8*)ValueStream.data(); TArray<uint8> Buffer; Buffer.Append(DataPtr, ValueStream.size() * sizeof(float)); FMLAdapterMemoryReader Reader(Buffer); Agent->DigestActions(Reader); })
128   Вызывает Librarian.AddRPCFunctionDescription(TEXT("act"), TEXT("(uint agent_id, list actions), Distributes the given values array amongst all the actuators, based on actions_space."))
130   Вызывает Server.bind("batch_act", [this](std::vector<FMLAdapter::FAgentID> AgentIDs, std::vector<std::vector<float>> ValueStreams) { if (HasSession() == false) { rpc::this_handler().respond_error("No active session"); } for (int Index = 0; Index < int(AgentIDs.size()); ++Index) { UMLAdapterAgent* Agent = GetSession().GetAgent(AgentIDs[Index]); if (Agent) { const uint8* DataPtr = (const uint8*)ValueStreams[Index].data(); TArray<uint8> Buffer; Buffer.Append(DataPtr, ValueStreams[Index].size() * sizeof(float)); FMLAdapterMemoryReader Reader(Buffer); Agent->DigestActions(Reader); } } })
149   Вызывает Librarian.AddRPCFunctionDescription(TEXT(""), TEXT("A multi-agent version of \'act\' function"))
151   Вызывает Server.bind("get_observations", [this](FMLAdapter::FAgentID AgentID) { std::vector<float> Values; if (HasSession() && GetSession().GetAgent(AgentID)) { TArray<uint8> Buffer; FMLAdapterMemoryWriter Writer(Buffer); //Observations.TimeStamp = GetSession().GetTimestamp(); GetSession().GetAgent(AgentID)->GetObservations(Writer); const float* DataPtr = (float*)Buffer.GetData(); Values.assign(DataPtr, DataPtr + Buffer.Num() / sizeof(float)); } return Values; })
165   Вызывает Librarian.AddRPCFunctionDescription(TEXT("get_observations"), TEXT("(uint agent_id), fetches all the information gathered by given agent's sensors. Result matches observations_space"))
167   Вызывает Server.bind("batch_get_observations", [this](std::vector<FMLAdapter::FAgentID> AgentIDs) { std::vector<std::vector<float>> Values; if (HasSession()) { Values.resize(AgentIDs.size()); for (int Index = 0; Index < int(AgentIDs.size()); ++Index) { UMLAdapterAgent* Agent = GetSession().GetAgent(AgentIDs[Index]); if (Agent) { TArray<uint8> Buffer; FMLAdapterMemoryWriter Writer(Buffer); Agent->GetObservations(Writer); const float* DataPtr = (float*)Buffer.GetData(); Values[Index].assign(DataPtr, DataPtr + Buffer.Num() / sizeof(float)); } } } return Values; })
188   Вызывает Librarian.AddRPCFunctionDescription(TEXT("batch_get_observations"), TEXT("Multi-agent version of 'get_observations'"))
190   Вызывает Server.bind("get_recent_agent", [this]() { return HasSession() ? FMLAdapter::FAgentID(GetSession().GetAgentsCount() - 1) : FMLAdapter::InvalidAgentID; })
193   Вызывает Librarian.AddRPCFunctionDescription(TEXT("get_recent_agent"), TEXT("(), Fetches ID of the most recently created agent."))
195   Вызывает Server.bind("get_reward", [this](FMLAdapter::FAgentID AgentID) { CHECK_AGENTID(AgentID); return GetSession().GetAgent(AgentID)->GetReward(); })
199   Вызывает Librarian.AddRPCFunctionDescription(TEXT("get_reward"), TEXT("(uint agent_id), Fetch current reward for given Agent."))
201   Вызывает Server.bind("batch_get_rewards", [this](std::vector<FMLAdapter::FAgentID> AgentIDs) { if (HasSession() == false) { rpc::this_handler().respond_error("No active session"); } std::vector<float> Rewards; for (const FMLAdapter::FAgentID& AgentID : AgentIDs) { UMLAdapterAgent* Agent = GetSession().GetAgent(AgentID); Rewards.push_back(Agent ? Agent->GetReward() : 0.f); } return Rewards; })
215   Вызывает Librarian.AddRPCFunctionDescription(TEXT("batch_get_rewards"), TEXT("(), Multi-agent version of 'get_rewards'."))
217   Вызывает Server.bind("desc_action_space", [this](FMLAdapter::FAgentID AgentID) { return CallOnGameThread<std::string>([this, AgentID]() { CHECK_AGENTID(AgentID); FMLAdapterSpaceDescription SpaceDesc; GetSession().GetAgent(AgentID)->GetActionSpaceDescription(SpaceDesc); return FSTRING_TO_STD(SpaceDesc.ToJson()); }); })
226   Вызывает Librarian.AddRPCFunctionDescription(TEXT("desc_action_space"), TEXT("(uint agent_id), Fetches actions space desction for given agent"))
231   Вызывает Server.bind("desc_observation_space", [this](FMLAdapter::FAgentID AgentID) { return CallOnGameThread<std::string>([this, AgentID]() { CHECK_AGENTID(AgentID); FMLAdapterSpaceDescription SpaceDesc; GetSession().GetAgent(AgentID)->GetObservationSpaceDescription(SpaceDesc); return FSTRING_TO_STD(SpaceDesc.ToJson()); }); })
240   Вызывает Librarian.AddRPCFunctionDescription(TEXT("desc_observation_space"), TEXT("(uint agent_id), Fetches observations space desction for given agent"))
242   Вызывает Server.bind("reset", []() { CallOnGameThread<void>([]() { UMLAdapterManager::Get().ResetWorld(); }); })
248   Вызывает Librarian.AddRPCFunctionDescription(TEXT("reset"), TEXT("(), Lets the MLAdapter manager know that the environments should be reset. The details of how this call is handles heavily depends on the environment itself."))
250   Вызывает Server.bind("disconnect", [this](FMLAdapter::FAgentID AgentID) { CHECK_AGENTID(AgentID); GetSession().RemoveAgent(AgentID); })
254   Вызывает Librarian.AddRPCFunctionDescription(TEXT(""), TEXT("(uint agent_id), Lets the MLAdapter session know that given agent will not continue and is to be removed from the session."))
258   Вызывает Server.bind("configure_agent", [this](FMLAdapter::FAgentID AgentID, std::string const& JsonConfigString) { if (HasSession() == false) { rpc::this_handler().respond_error("No active session"); return; } else if (GetSession().GetAgent(AgentID) == nullptr) { rpc::this_handler().respond_error(std::make_tuple("No Agent of ID", AgentID)); return; } FMLAdapterAgentConfig Config; FMLAdapter::JsonStringToStruct(FString(JsonConfigString.c_str()), Config); CallOnGameThread<void>([this, Config, AgentID]() { GetSession().GetAgent(AgentID)->Configure(Config); }); })
279   Вызывает Librarian.AddRPCFunctionDescription(TEXT("configure_agent"), TEXT("(uint agent_id, string json_config), Configures given agent based on json_config. Will throw an exception if given agent doesn't exist."))
282   Вызывает Server.bind("create_agent", [this](std::string const& JsonConfigString) { FMLAdapterAgentConfig Config; FMLAdapter::JsonStringToStruct(FString(JsonConfigString.c_str()), Config); return CallOnGameThread<FMLAdapter::FAgentID>([this, Config]() { return GetSession().AddAgent(Config); }); })
291   Вызывает Librarian.AddRPCFunctionDescription(TEXT("create_agent"), TEXT("(), Creates a new agent and returns its agent_id."))
293   Вызывает Server.bind("is_agent_ready", [this](FMLAdapter::FAgentID AgentID) { return HasSession() && GetSession().IsAgentReady(AgentID); })
296   Вызывает Librarian.AddRPCFunctionDescription(TEXT("is_agent_ready"), TEXT("(uint agent_id), Returns 'true' if given agent is ready to play, including having an avatar"))
298   Вызывает Server.bind("is_ready", [this]() { return CallOnGameThread<bool>([this]() { return HasSession() && GetSession().IsReady(); }); })
304   Вызывает Librarian.AddRPCFunctionDescription(TEXT("is_ready"), TEXT("(), return whether the session is ready to go, i.e. whether the simulation has loaded and started."))
307 Если (Session)
309   Вызывает Session->ConfigureAsClient()
311 Вызывает OnAddClientFunctions.Broadcast(Server)
```

<a id="sym-28243"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0702

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 102 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0702()
```

Лямбда AST · строки 102–107

```
102 Захват лямбды — [this]
103 Возвращает CallOnGameThread<FMLAdapter::FAgentID>([this]() { return GetSession().AddAgent(); })
```

<a id="sym-28244"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0702::__anon412f35cc0802

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 104 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0702::__anon412f35cc0802()
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [this]
105 Возвращает GetSession().AddAgent()
```

<a id="sym-28245"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0902

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 110 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0902(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 110–114

```
110 Захват лямбды — [this]
111 Вызывает CHECK_AGENTID(AgentID)
112 Объявляет — const FMLAdapterAgentConfig& Config = GetSession().GetAgent(AgentID)->GetConfig();
113 Возвращает FSTRING_TO_STD(FMLAdapter::StructToJsonString(Config))
```

<a id="sym-28246"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0a02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 117 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0a02(FMLAdapter::FAgentID AgentID, std::vector<float> ValueStream)
```

Лямбда AST · строки 117–127

```
117 Захват лямбды — [this]
118 Вызывает CHECK_AGENTID(AgentID)
119 Объявляет — UMLAdapterAgent* Agent = GetSession().GetAgent(AgentID);
120 Вызывает check(Agent)
122 Объявляет — const uint8* DataPtr = (const uint8*)ValueStream.data();
123 Объявляет — TArray<uint8> Buffer;
124 Вызывает Buffer.Append(DataPtr, ValueStream.size() * sizeof(float))
125 Объявляет — FMLAdapterMemoryReader Reader(Buffer);
126 Вызывает Agent->DigestActions(Reader)
```

<a id="sym-28247"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0b02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 130 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0b02(std::vector<FMLAdapter::FAgentID> AgentIDs, std::vector<std::vector<float>> ValueStreams)
```

Лямбда AST · строки 130–148

```
130 Захват лямбды — [this]
131 Если (HasSession() == false)
133   Вызывает rpc::this_handler().respond_error("No active session")
136 Цикл — for (int Index = 0; Index < int(AgentIDs.size()); ++Index)
138   Объявляет — UMLAdapterAgent* Agent = GetSession().GetAgent(AgentIDs[Index]);
139   Если (Agent)
141     Объявляет — const uint8* DataPtr = (const uint8*)ValueStreams[Index].data();
142     Объявляет — TArray<uint8> Buffer;
143     Вызывает Buffer.Append(DataPtr, ValueStreams[Index].size() * sizeof(float))
144     Объявляет — FMLAdapterMemoryReader Reader(Buffer);
145     Вызывает Agent->DigestActions(Reader)
```

<a id="sym-28248"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0c02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 151 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0c02(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 151–164

```
151 Захват лямбды — [this]
152 Объявляет — std::vector<float> Values;
153 Если (HasSession() && GetSession().GetAgent(AgentID))
155   Объявляет — TArray<uint8> Buffer;
156   Объявляет — FMLAdapterMemoryWriter Writer(Buffer);
158   Вызывает GetSession().GetAgent(AgentID)->GetObservations(Writer)
160   Объявляет — const float* DataPtr = (float*)Buffer.GetData();
161   Вызывает Values.assign(DataPtr, DataPtr + Buffer.Num() / sizeof(float))
163 Возвращает Values
```

<a id="sym-28249"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0d02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 167 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0d02(std::vector<FMLAdapter::FAgentID> AgentIDs)
```

Лямбда AST · строки 167–187

```
167 Захват лямбды — [this]
168 Объявляет — std::vector<std::vector<float>> Values;
169 Если (HasSession())
171   Вызывает Values.resize(AgentIDs.size())
172   Цикл — for (int Index = 0; Index < int(AgentIDs.size()); ++Index)
174     Объявляет — UMLAdapterAgent* Agent = GetSession().GetAgent(AgentIDs[Index]);
175     Если (Agent)
177       Объявляет — TArray<uint8> Buffer;
178       Объявляет — FMLAdapterMemoryWriter Writer(Buffer);
179       Вызывает Agent->GetObservations(Writer)
181       Объявляет — const float* DataPtr = (float*)Buffer.GetData();
182       Вызывает Values[Index].assign(DataPtr, DataPtr + Buffer.Num() / sizeof(float))
186 Возвращает Values
```

<a id="sym-28250"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0e02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 190 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0e02()
```

Лямбда AST · строки 190–192

```
190 Захват лямбды — [this]
191 Возвращает HasSession() ? FMLAdapter::FAgentID(GetSession().GetAgentsCount() - 1) : FMLAdapter::InvalidAgentID
```

<a id="sym-28251"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc0f02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 195 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc0f02(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 195–198

```
195 Захват лямбды — [this]
196 Вызывает CHECK_AGENTID(AgentID)
197 Возвращает GetSession().GetAgent(AgentID)->GetReward()
```

<a id="sym-28252"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1002

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 201 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1002(std::vector<FMLAdapter::FAgentID> AgentIDs)
```

Лямбда AST · строки 201–214

```
201 Захват лямбды — [this]
202 Если (HasSession() == false)
204   Вызывает rpc::this_handler().respond_error("No active session")
206 Объявляет — std::vector<float> Rewards;
207 Перебор — for (const FMLAdapter::FAgentID& AgentID : AgentIDs)
209   Объявляет — UMLAdapterAgent* Agent = GetSession().GetAgent(AgentID);
210   Вызывает Rewards.push_back(Agent ? Agent->GetReward() : 0.f)
213 Возвращает Rewards
```

<a id="sym-28253"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1102

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 217 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1102(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 217–225

```
217 Захват лямбды — [this]
218 Возвращает CallOnGameThread<std::string>([this, AgentID]() { CHECK_AGENTID(AgentID); FMLAdapterSpaceDescription SpaceDesc; GetSession().GetAgent(AgentID)->GetActionSpaceDescription(SpaceDesc); return FSTRING_TO_STD(SpaceDesc.ToJson()); })
```

<a id="sym-28254"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1102::__anon412f35cc1202

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 219 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1102::__anon412f35cc1202()
```

Лямбда AST · строки 219–224

```
218 Захват лямбды — [this, AgentID]
220 Вызывает CHECK_AGENTID(AgentID)
221 Объявляет — FMLAdapterSpaceDescription SpaceDesc;
222 Вызывает GetSession().GetAgent(AgentID)->GetActionSpaceDescription(SpaceDesc)
223 Возвращает FSTRING_TO_STD(SpaceDesc.ToJson())
```

<a id="sym-28255"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1302

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 231 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1302(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 231–239

```
231 Захват лямбды — [this]
232 Возвращает CallOnGameThread<std::string>([this, AgentID]() { CHECK_AGENTID(AgentID); FMLAdapterSpaceDescription SpaceDesc; GetSession().GetAgent(AgentID)->GetObservationSpaceDescription(SpaceDesc); return FSTRING_TO_STD(SpaceDesc.ToJson()); })
```

<a id="sym-28256"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1302::__anon412f35cc1402

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 233 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1302::__anon412f35cc1402()
```

Лямбда AST · строки 233–238

```
232 Захват лямбды — [this, AgentID]
234 Вызывает CHECK_AGENTID(AgentID)
235 Объявляет — FMLAdapterSpaceDescription SpaceDesc;
236 Вызывает GetSession().GetAgent(AgentID)->GetObservationSpaceDescription(SpaceDesc)
237 Возвращает FSTRING_TO_STD(SpaceDesc.ToJson())
```

<a id="sym-28257"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1502

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 242 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1502()
```

Лямбда AST · строки 242–247

```
242 Захват лямбды — []
243 Вызывает CallOnGameThread<void>([]() { UMLAdapterManager::Get().ResetWorld(); })
```

<a id="sym-28258"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1502::__anon412f35cc1602

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 244 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1502::__anon412f35cc1602()
```

Лямбда AST · строки 244–246

```
243 Захват лямбды — []
245 Вызывает UMLAdapterManager::Get().ResetWorld()
```

<a id="sym-28259"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1702

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 250 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1702(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 250–253

```
250 Захват лямбды — [this]
251 Вызывает CHECK_AGENTID(AgentID)
252 Вызывает GetSession().RemoveAgent(AgentID)
```

<a id="sym-28260"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1802

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 258 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1802(FMLAdapter::FAgentID AgentID, std::string const& JsonConfigString)
```

Лямбда AST · строки 258–278

```
258 Захват лямбды — [this]
260 Если (HasSession() == false)
262   Вызывает rpc::this_handler().respond_error("No active session")
263   Завершает вызов без значения
265 Иначе
265   Если (GetSession().GetAgent(AgentID) == nullptr)
267     Вызывает rpc::this_handler().respond_error(std::make_tuple("No Agent of ID", AgentID))
268     Завершает вызов без значения
271 Объявляет — FMLAdapterAgentConfig Config;
272 Вызывает FMLAdapter::JsonStringToStruct(FString(JsonConfigString.c_str()), Config)
274 Вызывает CallOnGameThread<void>([this, Config, AgentID]() { GetSession().GetAgent(AgentID)->Configure(Config); })
```

<a id="sym-28261"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1802::__anon412f35cc1902

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 275 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1802::__anon412f35cc1902()
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [this, Config, AgentID]
276 Вызывает GetSession().GetAgent(AgentID)->Configure(Config)
```

<a id="sym-28262"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1a02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 282 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1a02(std::string const& JsonConfigString)
```

Лямбда AST · строки 282–290

```
282 Захват лямбды — [this]
283 Объявляет — FMLAdapterAgentConfig Config;
284 Вызывает FMLAdapter::JsonStringToStruct(FString(JsonConfigString.c_str()), Config)
286 Возвращает CallOnGameThread<FMLAdapter::FAgentID>([this, Config]() { return GetSession().AddAgent(Config); })
```

<a id="sym-28263"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1a02::__anon412f35cc1b02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 287 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1a02::__anon412f35cc1b02()
```

Лямбда AST · строки 287–289

```
286 Захват лямбды — [this, Config]
288 Возвращает GetSession().AddAgent(Config)
```

<a id="sym-28264"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1c02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 293 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1c02(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 293–295

```
293 Захват лямбды — [this]
294 Возвращает HasSession() && GetSession().IsAgentReady(AgentID)
```

<a id="sym-28265"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1d02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 298 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1d02()
```

Лямбда AST · строки 298–303

```
298 Захват лямбды — [this]
299 Возвращает CallOnGameThread<bool>([this]() { return HasSession() && GetSession().IsReady(); })
```

<a id="sym-28266"></a>

## UMLAdapterManager::ConfigureAsClient::__anon412f35cc1d02::__anon412f35cc1e02

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Client.cpp, строка 300 · function

```
UMLAdapterManager::ConfigureAsClient::__anon412f35cc1d02::__anon412f35cc1e02()
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — [this]
301 Возвращает HasSession() && GetSession().IsReady()
```

<a id="sym-28267"></a>

## UMLAdapterManager::ConfigureAsServer

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Server.cpp, строка 23 · function

```
void UMLAdapterManager::ConfigureAsServer(FRPCServer & Server)
```

AST · строки 23–76

```
25 Вызывает UE_LOGF(LogMLAdapter, Log, "\tconfiguring as server")
27 Вызывает AddCommonFunctions(Server)
29 Ветка препроцессора — #if WITH_RPCLIB
30   Вызывает Server.bind("enable_manual_world_tick", [this](bool bEnable) { SetManualWorldTickEnabled(bEnable); })
33   Вызывает Librarian.AddRPCFunctionDescription(TEXT("enable_manual_world_tick"), TEXT("(bool bEnable), Controls whether the world is running real time or it\'s being ticked manually with calls to \'step\' or \'request_world_tick\' functions. Default is \'real time\'."))
35   Вызывает Server.bind("request_world_tick", [this](int32 TickCount, bool bWaitForWorldTick) { if (bTickWorldManually == false) { return; } StepsRequested = TickCount; while (bWaitForWorldTick && StepsRequested > 0) { FPlatformProcess::Sleep(0.f); } return; })
47   Вызывает Librarian.AddRPCFunctionDescription(TEXT("request_world_tick"), TEXT("(int TickCount, bool bWaitForWorldTick), Requests a TickCount world ticks. This has meaning only if \'enable_manual_world_tick(true)\' has been called prior to this function. If bWaitForWorldTick is true then the call will not return until the world has been ticked required number of times"))
49   Вызывает Server.bind("enable_action_duration", [this](FMLAdapter::FAgentID AgentID, bool bEnableActionDuration, float DurationSeconds) { if (Session) { Session->EnableActionDuration(AgentID, bEnableActionDuration, DurationSeconds); } })
55   Вызывает Librarian.AddRPCFunctionDescription(TEXT("enable_action_duration"), TEXT("(uint AgentID, bool bEnableActionDuration, float DurationSeconds), Enable/disable the action durations on the agent with the specified time duration in seconds."))
57   Вызывает Server.bind("wait_for_action_duration", [this](FMLAdapter::FAgentID AgentID) { if (Session) { while (!Session->TryResetActionDuration(AgentID)) { } } })
65   Вызывает Librarian.AddRPCFunctionDescription(TEXT("wait_for_action_duration"), TEXT("(uint AgentID), Wait for the action duration to elapse for the agent. Only works if \'enable_action_duration\' has been called previously."))
67   Вызывает Server.bind("close_session", [this]() { UMLAdapterManager::Get().SetSession(nullptr); })
68   Вызывает Librarian.AddRPCFunctionDescription(TEXT("close_session"), TEXT("(), shuts down the current session (along with all the agents)."))
71 Если (Session)
73   Вызывает Session->ConfigureAsServer()
75 Вызывает OnAddServerFunctions.Broadcast(Server)
```

<a id="sym-28268"></a>

## UMLAdapterManager::ConfigureAsServer::__anona83d16e40102

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Server.cpp, строка 30 · function

```
UMLAdapterManager::ConfigureAsServer::__anona83d16e40102(bool bEnable)
```

Лямбда AST · строки 30–32

```
30 Захват лямбды — [this]
31 Вызывает SetManualWorldTickEnabled(bEnable)
```

<a id="sym-28269"></a>

## UMLAdapterManager::ConfigureAsServer::__anona83d16e40202

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Server.cpp, строка 35 · function

```
UMLAdapterManager::ConfigureAsServer::__anona83d16e40202(int32 TickCount, bool bWaitForWorldTick)
```

Лямбда AST · строки 35–46

```
35 Захват лямбды — [this]
36 Если (bTickWorldManually == false)
38   Завершает вызов без значения
40 Записывает в StepsRequested значение TickCount
41 Цикл с условием — while (bWaitForWorldTick && StepsRequested > 0)
43   Вызывает FPlatformProcess::Sleep(0.f)
45 Завершает вызов без значения
```

<a id="sym-28270"></a>

## UMLAdapterManager::ConfigureAsServer::__anona83d16e40302

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Server.cpp, строка 49 · function

```
UMLAdapterManager::ConfigureAsServer::__anona83d16e40302(FMLAdapter::FAgentID AgentID, bool bEnableActionDuration, float DurationSeconds)
```

Лямбда AST · строки 49–54

```
49 Захват лямбды — [this]
50 Если (Session)
52   Вызывает Session->EnableActionDuration(AgentID, bEnableActionDuration, DurationSeconds)
```

<a id="sym-28271"></a>

## UMLAdapterManager::ConfigureAsServer::__anona83d16e40402

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Server.cpp, строка 57 · function

```
UMLAdapterManager::ConfigureAsServer::__anona83d16e40402(FMLAdapter::FAgentID AgentID)
```

Лямбда AST · строки 57–64

```
57 Захват лямбды — [this]
58 Если (Session)
60   Цикл с условием — while (!Session->TryResetActionDuration(AgentID))
```

<a id="sym-28272"></a>

## UMLAdapterManager::ConfigureAsServer::__anona83d16e40502

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterManager_Server.cpp, строка 67 · function

```
UMLAdapterManager::ConfigureAsServer::__anona83d16e40502()
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [this]
67 Вызывает UMLAdapterManager::Get().SetSession(nullptr)
```

<a id="sym-28273"></a>

## UMLAdapterNoRPCManager::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Managers/MLAdapterNoRPCManager.cpp, строка 6 · function

```
void UMLAdapterNoRPCManager::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

AST · строки 6–18

```
8 Если (World && ShouldInitForWorld(*World))
10   Записывает в LastActiveWorld значение World
13   Вызывает GetSession().OnPostWorldInit(*World)
16   Объявляет — FMLAdapter::FAgentID AgentID = GetSession().AddAgent();
```

<a id="sym-28274"></a>

## UMLAdapterSensor::UMLAdapterSensor

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 15 · function

```
UMLAdapterSensor::UMLAdapterSensor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–25

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в AgentID значение FMLAdapter::InvalidAgentID
19 Записывает в bRequiresPawn значение true
20 Записывает в bIsPolling значение true
22 Записывает в TickPolicy значение EMLAdapterTickPolicy::EveryTick
24 Записывает в ElementID значение FMLAdapter::InvalidSensorID
```

<a id="sym-28275"></a>

## UMLAdapterSensor::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 27 · function

```
void UMLAdapterSensor::PostInitProperties()
```

AST · строки 27–44

```
29 Вызывает Super::PostInitProperties()
31 Если (HasAnyFlags(RF_ClassDefaultObject))
33   Если (GetClass()->HasAnyClassFlags(CLASS_Abstract) == false)
35     Записывает в ElementID значение NextSensorID++
38 Иначе
40   Объявляет — const UMLAdapterSensor* CDO = GetDefault<UMLAdapterSensor>(GetClass());
41   Вызывает check(CDO)
42   Записывает в ElementID значение CDO->ElementID
```

<a id="sym-28276"></a>

## UMLAdapterSensor::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 46 · function

```
void UMLAdapterSensor::Configure(const TMap<FName,FString> & Params)
```

AST · строки 46–73

```
48 Вызывает Super::Configure(Params)
50 Объявляет — const FName NAME_EveryTick = TEXT("tick_every_frame");
51 Объявляет — const FName NAME_EveryNTicks = TEXT("tick_every_n_frames");
52 Объявляет — const FName NAME_EveryXFrames = TEXT("tick_every_x_seconds");
54 Перебор — for (auto KeyValue : Params)
56   Если (KeyValue.Key == NAME_EveryTick)
58     Записывает в TickPolicy значение EMLAdapterTickPolicy::EveryTick
60   Иначе
60     Если (KeyValue.Key == NAME_EveryNTicks)
62       Записывает в TickPolicy значение EMLAdapterTickPolicy::EveryNTicks
63       Вызывает ensure(KeyValue.Value.Len() > 0)
64       Записывает в TickEvery.Ticks значение FCString::Atoi(*KeyValue.Value)
66     Иначе
66       Если (KeyValue.Key == NAME_EveryXFrames)
68         Записывает в TickPolicy значение EMLAdapterTickPolicy::EveryXSeconds
69         Вызывает ensure(KeyValue.Value.Len() > 0)
70         Записывает в TickEvery.Ticks значение FCString::Atof(*KeyValue.Value)
```

<a id="sym-28277"></a>

## UMLAdapterSensor::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 75 · function

```
void UMLAdapterSensor::OnAvatarSet(AActor * Avatar)
```

AST · строки 75–81

```
78 Вызывает SenseImpl(0.f)
79 Записывает в AccumulatedTicks значение 0
80 Записывает в AccumulatedSeconds значение 0.f
```

<a id="sym-28278"></a>

## UMLAdapterSensor::Sense

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 83 · function

```
void UMLAdapterSensor::Sense(const float DeltaTime)
```

AST · строки 83–111

```
85 Операция — ++AccumulatedTicks
86 Обновляет AccumulatedSeconds операцией += с DeltaTime
88 Объявляет — bool bTick = false;
89 Выбор ветви — switch (TickPolicy)
91   Ветка EMLAdapterTickPolicy::EveryXSeconds
92     Записывает в bTick значение (AccumulatedSeconds >= TickEvery.Seconds)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EMLAdapterTickPolicy::EveryNTicks
95     Записывает в bTick значение (AccumulatedTicks >= TickEvery.Ticks)
96     Выходит из ближайшего цикла или switch — break;
97   Ветка EMLAdapterTickPolicy::Never
98     Записывает в bTick значение false
99     Выходит из ближайшего цикла или switch — break;
100   Ветка default
101     Записывает в bTick значение true
102     Выходит из ближайшего цикла или switch — break;
105 Если (bTick)
107   Вызывает SenseImpl(AccumulatedSeconds)
108   Записывает в AccumulatedTicks значение 0
109   Записывает в AccumulatedSeconds значение 0.f
```

<a id="sym-28279"></a>

## UMLAdapterSensor::IsConfiguredForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 113 · function

```
bool UMLAdapterSensor::IsConfiguredForAgent(const UMLAdapterAgent & Agent) const
```

AST · строки 113–116

```
115 Возвращает AgentID == Agent.GetAgentID()
```

<a id="sym-28280"></a>

## UMLAdapterSensor::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 118 · function

```
bool UMLAdapterSensor::ConfigureForAgent(UMLAdapterAgent & Agent)
```

AST · строки 118–122

```
120 Записывает в AgentID значение Agent.GetAgentID()
121 Возвращает true
```

<a id="sym-28281"></a>

## UMLAdapterSensor::GetAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 124 · function

```
const UMLAdapterAgent & UMLAdapterSensor::GetAgent() const
```

Границы Ctags · строки 124–127

```
126 Возвращает *CastChecked<UMLAdapterAgent>(GetOuter())
```

<a id="sym-28282"></a>

## UMLAdapterSensor::OnPawnChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 129 · function

```
void UMLAdapterSensor::OnPawnChanged(APawn * OldPawn,APawn * NewPawn)
```

AST · строки 129–139

```
131 Если (OldPawn)
133   Вызывает ClearPawn(*OldPawn)
135 Если (NewPawn)
137   Вызывает OnAvatarSet(NewPawn)
```

<a id="sym-28283"></a>

## UMLAdapterSensor::ClearPawn

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor.cpp, строка 141 · function

```
void UMLAdapterSensor::ClearPawn(APawn & InPawn)
```

AST · строки 141–144

```
142 Пустое тело функции.
```

<a id="sym-28284"></a>

## UMLAdapterSensor_AIPerception::UMLAdapterSensor_AIPerception

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 17 · function

```
UMLAdapterSensor_AIPerception::UMLAdapterSensor_AIPerception(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–24

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в TargetsToSenseCount значение 1
21 Записывает в TargetsSortType значение ESortType::Distance
22 Записывает в PeripheralVisionAngleDegrees значение 60.f
23 Записывает в MaxStimulusAge значение 0.6f
```

<a id="sym-28285"></a>

## UMLAdapterSensor_AIPerception::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 26 · function

```
void UMLAdapterSensor_AIPerception::Configure(const TMap<FName,FString> & Params)
```

AST · строки 26–66

```
28 Вызывает Super::Configure(Params)
30 Объявляет — const FName NAME_Count = TEXT("count");
31 Объявляет — const FString* CountValue = Params.Find(NAME_Count);
32 Если (CountValue != nullptr)
34   Записывает в TargetsToSenseCount значение FMath::Max(FCString::Atoi((TCHAR*)CountValue), 1)
37 Объявляет — const FName NAME_Sort = TEXT("sort");
38 Объявляет — const FString* SortValue = Params.Find(NAME_Sort);
39 Если (SortValue != nullptr)
41   Записывает в TargetsSortType значение (*SortValue == TEXT("in_front")) ? ESortType::InFrontness : ESortType::Distance
44 Объявляет — const FName NAME_Mode = TEXT("mode");
45 Объявляет — const FString* ModeValue = Params.Find(NAME_Mode);
46 Если (ModeValue != nullptr)
48   Записывает в bVectorMode значение (ModeValue->Find(TEXT("vector")) != INDEX_NONE)
51 Объявляет — const FName NAME_PeripheralAngle = TEXT("peripheral_angle");
52 Объявляет — const FString* PeripheralAngleValue = Params.Find(NAME_PeripheralAngle);
53 Если (PeripheralAngleValue != nullptr)
55   Записывает в PeripheralVisionAngleDegrees значение FMath::Max(FCString::Atof((TCHAR*)PeripheralAngleValue), 1.f)
58 Объявляет — const FName NAME_MaxAge = TEXT("max_age");
59 Объявляет — const FString* MaxAgeValue = Params.Find(NAME_MaxAge);
60 Если (MaxAgeValue != nullptr)
62   Записывает в MaxStimulusAge значение FMath::Max(FCString::Atof((TCHAR*)MaxAgeValue), 0.001f)
65 Вызывает UpdateSpaceDef()
```

<a id="sym-28286"></a>

## UMLAdapterSensor_AIPerception::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 68 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_AIPerception::ConstructSpaceDef() const
```

AST · строки 68–85

```
70 Объявляет — FMLAdapter::FSpace* Result = nullptr;
73 Объявляет — const uint32 ValuesPerEntry = bVectorMode ? 5 : 4;
75 Объявляет — TArray<TSharedPtr<FMLAdapter::FSpace> > Spaces;
76 Вызывает Spaces.AddZeroed(TargetsToSenseCount)
77 Цикл — for (int Index = 0; Index < TargetsToSenseCount; ++Index)
80   Записывает в Spaces[Index] значение MakeShareable(new FMLAdapter::FSpace_Box({ ValuesPerEntry }))
82 Записывает в Result значение new FMLAdapter::FSpace_Tuple(Spaces)
84 Возвращает MakeShareable(Result)
```

<a id="sym-28287"></a>

## UMLAdapterSensor_AIPerception::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 87 · function

```
void UMLAdapterSensor_AIPerception::UpdateSpaceDef()
```

AST · строки 87–93

```
89 Вызывает Super::UpdateSpaceDef()
91 Вызывает CachedTargets.Reset(TargetsToSenseCount)
92 Вызывает CachedTargets.AddDefaulted(TargetsToSenseCount)
```

<a id="sym-28288"></a>

## UMLAdapterSensor_AIPerception::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 95 · function

```
void UMLAdapterSensor_AIPerception::OnAvatarSet(AActor * Avatar)
```

AST · строки 95–128

```
97 Вызывает Super::OnAvatarSet(Avatar)
99 Записывает в PerceptionComponent значение nullptr
101 Объявляет — AController* Controller = nullptr;
102 Объявляет — APawn* Pawn = nullptr;
103 Если (FMLAdapterAgentHelpers::GetAsPawnAndController(Avatar, Controller, Pawn))
105   Объявляет — UWorld* World = Avatar->GetWorld();
107   Вызывает check(World)
108   Вызывает UMLAdapterManager::Get().EnsureAISystemPresence(*World)
110   Объявляет — UAISystem* AISystem = UAISystem::GetCurrent(*World);
111   Если (ensure(AISystem) && ensure(AISystem->GetPerceptionSystem()))
113     Объявляет — UObject* Outer = Controller ? (UObject*)Controller : (UObject*)Pawn;
114     Записывает в PerceptionComponent значение NewObject<UAIPerceptionComponent>(Outer)
115     Вызывает check(PerceptionComponent)
117     Объявляет — UAISenseConfig_Sight* SightConfig = NewObject<UAISenseConfig_Sight>(this, UAISenseConfig_Sight::StaticClass(), TEXT("UAISenseConfig_Sight"));
118     Вызывает check(SightConfig)
119     Записывает в SightConfig->SightRadius значение 50000
120     Записывает в SightConfig->LoseSightRadius значение 53000
121     Записывает в SightConfig->PeripheralVisionAngleDegrees значение PeripheralVisionAngleDegrees
122     Записывает в SightConfig->AutoSuccessRangeFromLastSeenLocation значение FAISystem::InvalidRange
123     Вызывает SightConfig->SetMaxAge(MaxStimulusAge)
124     Вызывает PerceptionComponent->ConfigureSense(*SightConfig)
125     Вызывает PerceptionComponent->RegisterComponent()
```

<a id="sym-28289"></a>

## UMLAdapterSensor_AIPerception::GetViewPoint

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 130 · function

```
void UMLAdapterSensor_AIPerception::GetViewPoint(AActor & Avatar,FVector & POVLocation,FRotator & POVRotation) const
```

AST · строки 130–141

```
132 Объявляет — APlayerController* PC = Cast<APlayerController>(&Avatar);
139 Вызывает Avatar.GetActorEyesViewPoint(POVLocation, POVRotation)
```

<a id="sym-28290"></a>

## UMLAdapterSensor_AIPerception::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 143 · function

```
void UMLAdapterSensor_AIPerception::SenseImpl(const float DeltaTime)
```

AST · строки 143–209

```
145 Объявляет — AActor* Avatar = GetAgent().GetAvatar();
146 Объявляет — TArray<FTargetRecord> TmpCachedTargets;
147 Вызывает TmpCachedTargets.Reserve(TargetsToSenseCount)
148 Если (PerceptionComponent && Avatar)
150   Объявляет — TArray<AActor*> KnownActors;
151   Вызывает PerceptionComponent->GetKnownPerceivedActors(UAISense_Sight::StaticClass(), KnownActors)
152   Объявляет — FVector POVLocation;
153   Объявляет — FRotator POVRotation;
154   Вызывает GetViewPoint(*Avatar, POVLocation, POVRotation)
156   Перебор — for (AActor* Actor : KnownActors)
158     Если (Actor)
160       Объявляет — FTargetRecord& TargetRecord = TmpCachedTargets.AddDefaulted_GetRef();
162       Объявляет — const FVector ActorLocation = Actor->GetActorLocation();
163       Объявляет — const FRotator ToTarget = (ActorLocation - POVLocation).ToOrientationRotator();
165       Записывает в TargetRecord.HeadingRotator значение Sanify(ToTarget - POVRotation)
166       Записывает в TargetRecord.HeadingVector значение TargetRecord.HeadingRotator.Vector()
167       Записывает в TargetRecord.Distance значение FVector::Dist(POVLocation, ActorLocation)
168       Записывает в TargetRecord.ID значение Actor->GetUniqueID()
169       Записывает в TargetRecord.HeadingDot значение FVector::DotProduct(TargetRecord.HeadingVector, FVector::ForwardVector)
170       Записывает в TargetRecord.Target значение Actor
174   Если (TmpCachedTargets.Num() > 1)
176     Вызывает TmpCachedTargets.SetNum(TargetsToSenseCount, EAllowShrinking::No)
178     Выбор ветви — switch (TargetsSortType)
180       Ветка ESortType::InFrontness
181         Вызывает TmpCachedTargets.StableSort([](const FTargetRecord& A, const FTargetRecord& B) { return A.HeadingDot > B.HeadingDot || B.HeadingDot <= -1.f; })
184         Выходит из ближайшего цикла или switch — break;
186       Ветка ESortType::Distance
187       Ветка default
188         Вызывает TmpCachedTargets.StableSort([](const FTargetRecord& A, const FTargetRecord& B) { // 0 means uninitialized so we send it of the back return A.Distance < B.Distance || B.Distance == 0.f; })
192         Выходит из ближайшего цикла или switch — break;
197 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
198   Записывает в DebugRuntimeString значение FString::Printf(TEXT("{white}%s"), (TmpCachedTargets.Num() > 0) ? *FString::Printf(TEXT("see %d"), TmpCachedTargets.Num()) : TEXT(""))
202 Цикл — for (int Index = TmpCachedTargets.Num(); Index < TargetsToSenseCount; ++Index)
204   Вызывает TmpCachedTargets.Add(FTargetRecord())
207 Объявляет — FScopeLock Lock(&ObservationCS);
208 Записывает в CachedTargets значение TmpCachedTargets
```

<a id="sym-28291"></a>

## UMLAdapterSensor_AIPerception::SenseImpl::__anon9730c8ee0102

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 181 · function

```
UMLAdapterSensor_AIPerception::SenseImpl::__anon9730c8ee0102(const FTargetRecord& A, const FTargetRecord& B)
```

Лямбда AST · строки 181–183

```
181 Захват лямбды — []
182 Возвращает A.HeadingDot > B.HeadingDot || B.HeadingDot <= -1.f
```

<a id="sym-28292"></a>

## UMLAdapterSensor_AIPerception::SenseImpl::__anon9730c8ee0202

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 188 · function

```
UMLAdapterSensor_AIPerception::SenseImpl::__anon9730c8ee0202(const FTargetRecord& A, const FTargetRecord& B)
```

Лямбда AST · строки 188–191

```
188 Захват лямбды — []
190 Возвращает A.Distance < B.Distance || B.Distance == 0.f
```

<a id="sym-28293"></a>

## UMLAdapterSensor_AIPerception::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 211 · function

```
void UMLAdapterSensor_AIPerception::GetObservations(FMLAdapterMemoryWriter & Ar)
```

AST · строки 211–235

```
213 Объявляет — FScopeLock Lock(&ObservationCS);
215 Объявляет — FMLAdapter::FSpaceSerializeGuard SerializeGuard(SpaceDef, Ar);
216 Вызывает check(CachedTargets.Num() <= TargetsToSenseCount)
218 Цикл — for (int Index = 0; Index < TargetsToSenseCount; ++Index)
220   Объявляет — FTargetRecord& TargetData = CachedTargets[Index];
221   Вызывает Ar.Serialize(&TargetData.ID, sizeof(TargetData.ID))
222   Вызывает Ar.Serialize(&TargetData.Distance, sizeof(float))
223   Если (bVectorMode)
225     Объявляет — FVector3f HeadingVector3f = (FVector3f)TargetData.HeadingVector;
226     Операция — Ar << HeadingVector3f
228   Иначе
230     Объявляет — float Pitch = TargetData.HeadingRotator.Pitch;
231     Объявляет — float Yaw = TargetData.HeadingRotator.Yaw;
232     Операция — Ar << Pitch << Yaw
```

<a id="sym-28294"></a>

## UMLAdapterSensor_AIPerception::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_AIPerception.cpp, строка 239 · function

```
void UMLAdapterSensor_AIPerception::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 239–266

```
241 Объявляет — int ValidTargets = 0;
242 Объявляет — AActor* Avatar = GetAgent().GetAvatar();
243 Если (Avatar)
245   Объявляет — FVector POVLocation;
246   Объявляет — FRotator POVRotation;
247   Вызывает GetViewPoint(*Avatar, POVLocation, POVRotation)
249   Цикл — for (int Index = 0; Index < TargetsToSenseCount; ++Index)
251     Объявляет — const FTargetRecord& TargetData = CachedTargets[Index];
253     Если (TargetData.ID == 0)
255       Выходит из ближайшего цикла или switch — break;
258     Операция — ++ValidTargets
259     Вызывает DebuggerCategory.AddShape(FGameplayDebuggerShape::MakeSegment(POVLocation , POVLocation + (POVRotation + TargetData.HeadingRotator).Vector() * TargetData.Distance , FColor::Purple))
265 Вызывает Super::DescribeSelfToGameplayDebugger(DebuggerCategory)
```

<a id="sym-28295"></a>

## UMLAdapterSensor_Attribute::UMLAdapterSensor_Attribute

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 8 · function

```
UMLAdapterSensor_Attribute::UMLAdapterSensor_Attribute(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в TickPolicy значение EMLAdapterTickPolicy::EveryTick
```

<a id="sym-28296"></a>

## UMLAdapterSensor_Attribute::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 14 · function

```
bool UMLAdapterSensor_Attribute::ConfigureForAgent(UMLAdapterAgent & Agent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 14–17

```
16 Возвращает false
```

<a id="sym-28297"></a>

## UMLAdapterSensor_Attribute::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 19 · function

```
void UMLAdapterSensor_Attribute::Configure(const TMap<FName,FString> & Params)
```

AST · строки 19–31

```
21 Вызывает Super::Configure(Params)
23 Объявляет — const FName NAME_Attributes = TEXT("attributes");
24 Объявляет — const FString* AttributesValue = Params.Find(NAME_Attributes);
25 Если (AttributesValue != nullptr)
27   Объявляет — TArray<FString> Tokens;
28   Вызывает AttributesValue->ParseIntoArrayWS(Tokens, TEXT(","))
29   Вызывает SetAttributes(Tokens)
```

<a id="sym-28298"></a>

## UMLAdapterSensor_Attribute::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 33 · function

```
void UMLAdapterSensor_Attribute::SenseImpl(const float DeltaTime)
```

AST · строки 33–47

```
35 Вызывает Values.Reset(AttributeNames.Num())
36 Если (AttributeSet == nullptr)
38   Вызывает Values.AddZeroed(AttributeNames.Num())
39   Завершает вызов без значения
42 Объявляет — int Index = 0;
43 Перебор — for (const FGameplayAttributeData* Attribute : Attributes)
45   Вызывает Values.Add(Attribute ? Attribute->GetCurrentValue() :0.f)
```

<a id="sym-28299"></a>

## UMLAdapterSensor_Attribute::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 49 · function

```
void UMLAdapterSensor_Attribute::OnAvatarSet(AActor * Avatar)
```

AST · строки 49–62

```
51 Вызывает Super::OnAvatarSet(Avatar)
53 Если (Avatar)
55   Вызывает BindAttributes(*Avatar)
57 Иначе
59   Записывает в AttributeSet значение nullptr
60   Вызывает Attributes.Reset(AttributeNames.Num())
```

<a id="sym-28300"></a>

## UMLAdapterSensor_Attribute::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 64 · function

```
void UMLAdapterSensor_Attribute::GetObservations(FMLAdapterMemoryWriter & Ar)
```

AST · строки 64–70

```
66 Объявляет — FScopeLock Lock(&ObservationCS);
68 Объявляет — FMLAdapter::FSpaceSerializeGuard SerializeGuard(SpaceDef, Ar);
69 Вызывает Ar.Serialize(Values.GetData(), Values.Num() * sizeof(float))
```

<a id="sym-28301"></a>

## UMLAdapterSensor_Attribute::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 72 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Attribute::ConstructSpaceDef() const
```

AST · строки 72–75

```
74 Возвращает MakeShareable(new FMLAdapter::FSpace_Box({ uint32(AttributeNames.Num()) }))
```

<a id="sym-28302"></a>

## UMLAdapterSensor_Attribute::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 77 · function

```
void UMLAdapterSensor_Attribute::UpdateSpaceDef()
```

AST · строки 77–83

```
79 Вызывает Super::UpdateSpaceDef()
81 Вызывает Values.Reset(AttributeNames.Num())
82 Вызывает Values.AddZeroed(AttributeNames.Num())
```

<a id="sym-28303"></a>

## UMLAdapterSensor_Attribute::SetAttributes

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 85 · function

```
void UMLAdapterSensor_Attribute::SetAttributes(TArray<FString> & InAttributeNames)
```

AST · строки 85–100

```
87 Вызывает AttributeNames.Reset(InAttributeNames.Num())
88 Перебор — for (const FString& StringName : InAttributeNames)
90   Вызывает AttributeNames.Add(FName(StringName))
93 Объявляет — AActor* Avatar = GetAvatar();
94 Если (Avatar)
96   Вызывает BindAttributes(*Avatar)
99 Вызывает UpdateSpaceDef()
```

<a id="sym-28304"></a>

## UMLAdapterSensor_Attribute::BindAttributes

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Attribute.cpp, строка 102 · function

```
void UMLAdapterSensor_Attribute::BindAttributes(AActor & Actor)
```

AST · строки 102–142

```
104 Объявляет — TArray<UAttributeSet*> AttributeSetsFound;
108 Цикл — for (TFieldIterator<FObjectProperty> It(Actor.GetClass(), EFieldIteratorFlags::IncludeSuper); It; ++It)
110   Объявляет — const FObjectProperty* Prop = *It;
111   Если (Prop->PropertyClass->IsChildOf(UAttributeSet::StaticClass()))
113     Вызывает AttributeSetsFound.Add(Cast<UAttributeSet>(Prop->GetObjectPropertyValue_InContainer(&Actor)))
117 Вызывает Attributes.Reset(AttributeNames.Num())
118 Если (AttributeSetsFound.Num() > 0)
120   Вызывает ensureMsgf(AttributeSetsFound.Num() == 1, TEXT("Found %d attribute sets, using the first one"), AttributeSetsFound.Num())
121   Записывает в AttributeSet значение AttributeSetsFound[0]
122   Объявляет — UClass* AttributeSetClass = AttributeSet->GetClass();
123   Перебор — for (const FName& Name : AttributeNames)
125     Объявляет — FStructProperty* Prop = FindFProperty<FStructProperty>(AttributeSetClass, Name);
126     Если (Prop)
128       Вызывает Attributes.Add(Prop->ContainerPtrToValuePtr<FGameplayAttributeData>(AttributeSet))
130     Иначе
132       Вызывает Attributes.Add(nullptr)
136 Иначе
140   Записывает в AttributeSet значение nullptr
```

<a id="sym-28305"></a>

## UMLAdapterSensor_Camera::UMLAdapterSensor_Camera

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 24 · function

```
UMLAdapterSensor_Camera::UMLAdapterSensor_Camera(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–32

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в Width значение 160
28 Записывает в Height значение 160
30 Записывает в TickPolicy значение EMLAdapterTickPolicy::EveryXSeconds
31 Записывает в TickEvery.Seconds значение 0.3f
```

<a id="sym-28306"></a>

## UMLAdapterSensor_Camera::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 34 · function

```
bool UMLAdapterSensor_Camera::ConfigureForAgent(UMLAdapterAgent & Agent)
```

AST · строки 34–42

```
36 Если (Agent.GetAvatar())
38   Вызывает OnAvatarSet(Agent.GetAvatar())
41 Возвращает Super::ConfigureForAgent(Agent)
```

<a id="sym-28307"></a>

## UMLAdapterSensor_Camera::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 44 · function

```
void UMLAdapterSensor_Camera::Configure(const TMap<FName,FString> & Params)
```

AST · строки 44–78

```
46 Объявляет — const FName NAME_Width = TEXT("width");
47 Объявляет — const FName NAME_W = TEXT("w");
48 Объявляет — const FName NAME_Height = TEXT("height");
49 Объявляет — const FName NAME_H = TEXT("h");
50 Объявляет — const FName NAME_CameraIndex = TEXT("camera_index");
51 Объявляет — const FName NAME_CaptureSource = TEXT("capture_source");
54 Вызывает Super::Configure(Params)
56 Перебор — for (auto KeyValue : Params)
58   Если (KeyValue.Key == NAME_W || KeyValue.Key == NAME_Width)
60     Вызывает ensure(KeyValue.Value.Len() > 0)
61     Записывает в Width значение uint32(FCString::Atoi(*KeyValue.Value))
63   Иначе
63     Если (KeyValue.Key == NAME_H || KeyValue.Key == NAME_Height)
65       Вызывает ensure(KeyValue.Value.Len() > 0)
66       Записывает в Height значение uint32(FCString::Atoi(*KeyValue.Value))
68     Иначе
68       Если (KeyValue.Key == NAME_UI)
70         Вызывает ensure(false && "Untested")
71         Объявляет — bool bValue = bShowUI;
72         Вызывает LexFromString(bValue, *KeyValue.Value)
73         Записывает в bShowUI значение bValue
77 Вызывает UpdateSpaceDef()
```

<a id="sym-28308"></a>

## UMLAdapterSensor_Camera::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 80 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Camera::ConstructSpaceDef() const
```

AST · строки 80–83

```
82 Возвращает MakeShareable(new FMLAdapter::FSpace_Box({ Width, Height, 4 }, 0, 255))
```

<a id="sym-28309"></a>

## UMLAdapterSensor_Camera::HandleScreenshotData

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 85 · function

```
void UMLAdapterSensor_Camera::HandleScreenshotData(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

AST · строки 85–89

```
87 Объявляет — FScopeLock Lock(&ObservationCS);
88 Вызывает LastTickData.Reset(Width * Height)
```

<a id="sym-28310"></a>

## UMLAdapterSensor_Camera::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 91 · function

```
void UMLAdapterSensor_Camera::SenseImpl(const float DeltaTime)
```

AST · строки 91–118

```
93 Объявляет — static FReadSurfaceDataFlags ReadSurfaceDataFlags;
96 Вызывает ReadSurfaceDataFlags.SetLinearToGamma(false)
99 Если (CaptureComp == nullptr || RenderTarget2D == nullptr)
101   Если (ScreenshotDataCallbackHandle.IsValid())
103     Вызывает FScreenshotRequest::RequestScreenshot(bShowUI)
104     Вызывает ensure(FScreenshotRequest::IsScreenshotRequested())
106   Завершает вызов без значения
109 Вызывает ensure(Width == uint32(RenderTarget2D->SizeX) && Height == uint32(RenderTarget2D->SizeY))
111 Объявляет — FTextureRenderTargetResource* RenderTargetResource = RenderTarget2D->GameThread_GetRenderTargetResource();
114 Объявляет — FScopeLock Lock(&ObservationCS);
115 Вызывает LastTickData.Reset(Width * Height)
116 Вызывает RenderTargetResource->ReadLinearColorPixels(LastTickData, ReadSurfaceDataFlags)
```

<a id="sym-28311"></a>

## UMLAdapterSensor_Camera::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 120 · function

```
void UMLAdapterSensor_Camera::OnAvatarSet(AActor * Avatar)
```

AST · строки 120–196

```
122 Если (Avatar == nullptr)
124   Если (CaptureComp)
126     Вызывает CaptureComp->DetachFromComponent(FDetachmentTransformRules::KeepRelativeTransform)
127     Вызывает CaptureComp->UnregisterComponent()
129   Записывает в CaptureComp значение nullptr
130   Записывает в RenderTarget2D значение nullptr
132   Если (CachedViewportClient && ScreenshotDataCallbackHandle.IsValid())
134     Вызывает CachedViewportClient->OnScreenshotCaptured().Remove(ScreenshotDataCallbackHandle)
136   Записывает в CachedViewportClient значение nullptr
138   Вызывает ensure(false && "Remove old screenhot handle if needed")
140   Завершает вызов без значения
143 Объявляет — AController* AsController = Cast<AController>(Avatar);
144 Записывает в Avatar значение AsController && AsController->GetPawn() ? AsController->GetPawn().Get() : Avatar
146 Объявляет — TArray<UCameraComponent*> CameraComponents;
147 Вызывает Avatar->GetComponents(CameraComponents, /*bIncludeFromChildActors=*/false)
149 Перебор — for (UCameraComponent* CameraComp : CameraComponents)
151   Если (CameraComp)
153     Записывает в CaptureComp значение NewObject<USceneCaptureComponent2D>(CameraComp, USceneCaptureComponent2D::StaticClass())
154     Если (CaptureComp)
156       Записывает в CaptureComp->CaptureSource значение CaptureSource
157       Вызывает CaptureComp->AttachToComponent(CameraComp, FAttachmentTransformRules::KeepRelativeTransform)
159       Записывает в RenderTarget2D значение NewObject<UTextureRenderTarget2D>(CameraComp)
161       Записывает в RenderTarget2D->RenderTargetFormat значение RenderTargetFormat
162       Вызывает RenderTarget2D->InitAutoFormat(Width, Height)
163       Вызывает RenderTarget2D->UpdateResourceImmediate(true)
165       Записывает в CaptureComp->TextureTarget значение RenderTarget2D
166       Вызывает CaptureComp->RegisterComponent()
168     Выходит из ближайшего цикла или switch — break;
172 Объявляет — APlayerController* AsPC = Cast<APlayerController>(AsController);
173 Если (AsPC)
175   Объявляет — ULocalPlayer* LocalPlayer = AsPC->GetLocalPlayer();
176   Если (LocalPlayer && LocalPlayer->ViewportClient)
178     Записывает в ScreenshotDataCallbackHandle значение LocalPlayer->ViewportClient->OnScreenshotCaptured().AddUObject(this, &UMLAdapterSensor_Camera::HandleScreenshotData)
179     Записывает в CachedViewportClient значение LocalPlayer->ViewportClient
181     Объявляет — UGameUserSettings* UserSettings = GEngine->GetGameUserSettings();
182     Если (ensure(UserSettings))
184       Объявляет — const FIntPoint CurrentRes = UserSettings->GetScreenResolution();
186       Если (Width != CurrentRes.X || Height != CurrentRes.Y)
188         Вызывает FSystemResolution::RequestResolutionChange(Width, Height, EWindowMode::Windowed)
195 Вызывает Super::OnAvatarSet(Avatar)
```

<a id="sym-28312"></a>

## UMLAdapterSensor_Camera::ClearPawn

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 198 · function

```
void UMLAdapterSensor_Camera::ClearPawn(APawn & InPawn)
```

Выполняет присваивание CaptureComp из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 198–201

```
200 Записывает в CaptureComp значение nullptr
```

<a id="sym-28313"></a>

## UMLAdapterSensor_Camera::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Camera.cpp, строка 203 · function

```
void UMLAdapterSensor_Camera::GetObservations(FMLAdapterMemoryWriter & Ar)
```

AST · строки 203–215

```
205 Если (LastTickData.Num() == 0)
207   Вызывает LastTickData.AddZeroed(Width*Height)
210 Объявляет — FScopeLock Lock(&ObservationCS);
211 Объявляет — FMLAdapter::FSpaceSerializeGuard SerializeGuard(SpaceDef, Ar);
212 Вызывает Ar.Serialize(LastTickData.GetData(), LastTickData.Num() * sizeof(FLinearColor))
214 Вызывает LastTickData.Reset()
```

<a id="sym-28314"></a>

## UMLAdapterSensor_EnhancedInput::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_EnhancedInput.cpp, строка 16 · function

```
void UMLAdapterSensor_EnhancedInput::Configure(const TMap<FName,FString> & Params)
```

AST · строки 16–21

```
18 Вызывает Super::Configure(Params)
20 Вызывает UpdateSpaceDef()
```

<a id="sym-28315"></a>

## UMLAdapterSensor_EnhancedInput::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_EnhancedInput.cpp, строка 23 · function

```
void UMLAdapterSensor_EnhancedInput::GetObservations(FMLAdapterMemoryWriter & Ar)
```

AST · строки 23–32

```
25 Объявляет — FScopeLock Lock(&ObservationCS);
27 Объявляет — FMLAdapter::FSpaceSerializeGuard SerializeGuard(SpaceDef, Ar);
28 Вызывает Ar.Serialize(InputState.GetData(), InputState.Num() * sizeof(float))
30 Вызывает InputState.Empty()
31 Вызывает InputState.SetNumZeroed(SpaceDef->Num())
```

<a id="sym-28316"></a>

## UMLAdapterSensor_EnhancedInput::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_EnhancedInput.cpp, строка 34 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_EnhancedInput::ConstructSpaceDef() const
```

Возвращает результат FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef с аргументами TrackedActions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef(TrackedActions)
```

<a id="sym-28317"></a>

## UMLAdapterSensor_EnhancedInput::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_EnhancedInput.cpp, строка 39 · function

```
void UMLAdapterSensor_EnhancedInput::UpdateSpaceDef()
```

AST · строки 39–67

```
41 Вызывает Super::UpdateSpaceDef()
43 Объявляет — int32 ActionIndex = 0;
44 Перебор — for (const UInputAction* InputAction : TrackedActions)
46   Вызывает InputStateIndices.Add(InputAction->GetName(), ActionIndex)
48   Выбор ветви — switch (InputAction->ValueType)
50     Ветка EInputActionValueType::Boolean
51     Ветка EInputActionValueType::Axis1D
52       Обновляет ActionIndex операцией += с 1
53       Выходит из ближайшего цикла или switch — break;
54     Ветка EInputActionValueType::Axis2D
55       Обновляет ActionIndex операцией += с 2
56       Выходит из ближайшего цикла или switch — break;
57     Ветка EInputActionValueType::Axis3D
58       Обновляет ActionIndex операцией += с 3
59       Выходит из ближайшего цикла или switch — break;
60     Ветка default
61       Вызывает checkf(false, TEXT("Unsupported value type for input action value!"))
62       Выходит из ближайшего цикла или switch — break;
66 Вызывает InputState.SetNumZeroed(SpaceDef->Num())
```

<a id="sym-28318"></a>

## UMLAdapterSensor_EnhancedInput::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_EnhancedInput.cpp, строка 69 · function

```
void UMLAdapterSensor_EnhancedInput::OnAvatarSet(AActor * Avatar)
```

AST с фрагментами · строки 69–123

```
71 Если (Avatar == nullptr)
73   Если (InputComponent != nullptr)
75     Вызывает InputComponent->DestroyComponent()
78   Завершает вызов без значения
81 Если (InputComponent != nullptr)
83   Вызывает UE_LOGF(LogMLAdapter, Log, "MLAdapterSensor_EnhancedInput: This sensor already bound to another InputComponent. Cleaning up previous InputComponent and rebinding to new avatar.")
84   Вызывает InputComponent->DestroyComponent()
87 Объявляет — APawn* Pawn = Cast<APawn>(Avatar);
88 Если (Pawn == nullptr)
90   Объявляет — APlayerController* PC = Cast<APlayerController>(Avatar);
91   Если (PC != nullptr)
93     Записывает в Pawn значение PC->GetPawn()
97 Если (Pawn != nullptr)
99   Объявляет — UClass* PawnClass = Pawn->GetClass();
100   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
116 Иначе
118   Объявляет — FString AvatarName = Avatar->GetName();
119   Вызывает UE_LOGF(LogMLAdapter, Warning, "MLAdapterSensor_EnhancedInput: Unable to bind - could not cast to APawn or APlayerController with a Pawn. Avatar name was %ls", *AvatarName)
122 Вызывает Super::OnAvatarSet(Avatar)
```

<a id="sym-28319"></a>

## UMLAdapterSensor_EnhancedInput::OnInputAction

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_EnhancedInput.cpp, строка 125 · function

```
void UMLAdapterSensor_EnhancedInput::OnInputAction(const FInputActionInstance & ActionInstance)
```

AST · строки 125–176

```
127 Объявляет — const UInputAction* SourceAction = ActionInstance.GetSourceAction();
129 Объявляет — int32* ActionIndexPtr = InputStateIndices.Find(SourceAction->GetName());
130 Если (ActionIndexPtr != nullptr)
132   Объявляет — FScopeLock Lock(&ObservationCS);
134   Объявляет — int32 ActionIndex = *ActionIndexPtr;
136   Объявляет — FInputActionValue ActionValue = ActionInstance.GetValue();
137   Выбор ветви — switch (ActionValue.GetValueType())
139     Ветка EInputActionValueType::Boolean
141       Объявляет — bool Value = ActionValue.Get<bool>();
142       Записывает в InputState[ActionIndex] значение Value ? 1.0f : 0.0f
143       Выходит из ближайшего цикла или switch — break;
145     Ветка EInputActionValueType::Axis1D
147       Объявляет — float Value = ActionValue.Get<float>();
148       Записывает в InputState[ActionIndex] значение Value
149       Выходит из ближайшего цикла или switch — break;
151     Ветка EInputActionValueType::Axis2D
153       Объявляет — FVector2D Value = ActionValue.Get<FVector2D>();
154       Записывает в InputState[ActionIndex] значение Value.X
155       Записывает в InputState[ActionIndex + 1] значение Value.Y
156       Выходит из ближайшего цикла или switch — break;
158     Ветка EInputActionValueType::Axis3D
160       Объявляет — FVector Value = ActionValue.Get<FVector>();
161       Записывает в InputState[ActionIndex] значение Value.X
162       Записывает в InputState[ActionIndex + 1] значение Value.Y
163       Записывает в InputState[ActionIndex + 2] значение Value.Z
164       Выходит из ближайшего цикла или switch — break;
166     Ветка default
167       Вызывает checkf(false, TEXT("Unsupported value type for input action value!"))
168       Выходит из ближайшего цикла или switch — break;
171 Иначе
173   Объявляет — FString ActionName = SourceAction->GetName();
174   Вызывает checkf(false, TEXT("OnInputAction received an ActionInstance from %s that we couldn't find in TrackedActions.  Was TrackedActions modified after binding?"), *ActionName)
```

<a id="sym-28320"></a>

## UMLAdapterSensor_Input::UMLAdapterSensor_Input

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 14 · function

```
UMLAdapterSensor_Input::UMLAdapterSensor_Input(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–18

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bRecordKeyRelease значение false
```

<a id="sym-28321"></a>

## UMLAdapterSensor_Input::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 20 · function

```
void UMLAdapterSensor_Input::Configure(const TMap<FName,FString> & Params)
```

AST · строки 20–36

```
22 Вызывает Super::Configure(Params)
24 Объявляет — const FName NAME_RecordRelease = TEXT("record_release");
25 Объявляет — const FString* RecordReleaseValue = Params.Find(NAME_RecordRelease);
26 Если (RecordReleaseValue != nullptr)
28   Объявляет — bool bValue = bRecordKeyRelease;
29   Вызывает LexFromString(bValue, (TCHAR*)RecordReleaseValue)
30   Записывает в bRecordKeyRelease значение bValue
33 Вызывает FMLAdapterInputHelper::CreateInputMap(InterfaceKeys, FKeyToInterfaceKeyMap)
35 Вызывает UpdateSpaceDef()
```

<a id="sym-28322"></a>

## UMLAdapterSensor_Input::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 38 · function

```
void UMLAdapterSensor_Input::GetObservations(FMLAdapterMemoryWriter & Ar)
```

AST · строки 38–46

```
40 Объявляет — FScopeLock Lock(&ObservationCS);
42 Объявляет — FMLAdapter::FSpaceSerializeGuard SerializeGuard(SpaceDef, Ar);
43 Вызывает Ar.Serialize(InputState.GetData(), InputState.Num() * sizeof(float))
45 Вызывает InputState.SetNumZeroed(SpaceDef->Num())
```

<a id="sym-28323"></a>

## UMLAdapterSensor_Input::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 48 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Input::ConstructSpaceDef() const
```

AST · строки 48–76

```
50 Объявляет — FMLAdapter::FSpace* Result = nullptr;
52 Объявляет — const bool bHasButtons = (InterfaceKeys.Num() > 0);
54 Объявляет — const bool bHasAxis = false;
55 Если (bHasButtons != bHasAxis)
57   Если (bHasButtons)
59     Записывает в Result значение new FMLAdapter::FSpace_MultiDiscrete(InterfaceKeys.Num())
61   Иначе
63     Вызывает NOT_IMPLEMENTED()
64     Записывает в Result значение new FMLAdapter::FSpace_Dummy()
67 Иначе
69   Записывает в Result значение new FMLAdapter::FSpace_Tuple({ MakeShareable(new FMLAdapter::FSpace_MultiDiscrete(InterfaceKeys.Num())) , MakeShareable(new FMLAdapter::FSpace_Box(/*InterfaceAxis.Num()*/{ 1 })) })
75 Возвращает MakeShareable(Result)
```

<a id="sym-28324"></a>

## UMLAdapterSensor_Input::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 78 · function

```
void UMLAdapterSensor_Input::UpdateSpaceDef()
```

AST · строки 78–82

```
80 Вызывает Super::UpdateSpaceDef()
81 Вызывает InputState.SetNumZeroed(SpaceDef->Num())
```

<a id="sym-28325"></a>

## UMLAdapterSensor_Input::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 84 · function

```
void UMLAdapterSensor_Input::OnAvatarSet(AActor * Avatar)
```

AST · строки 84–117

```
86 Если (Avatar == nullptr)
89   Если (GameViewport)
91     Вызывает GameViewport->OnInputAxis().RemoveAll(this)
92     Вызывает GameViewport->OnInputKey().RemoveAll(this)
93     Записывает в GameViewport значение nullptr
96   Завершает вызов без значения
99 Объявляет — APlayerController* PC = Cast<APlayerController>(Avatar);
100 Если (PC == nullptr)
102   Завершает вызов без значения
105 Объявляет — UWorld* World = Avatar->GetWorld();
106 Если (World)
108   Записывает в GameViewport значение World->GetGameViewport()
109   Если (GameViewport)
111     Вызывает GameViewport->OnInputAxis().AddUObject(this, &UMLAdapterSensor_Input::OnInputAxis)
112     Вызывает GameViewport->OnInputKey().AddUObject(this, &UMLAdapterSensor_Input::OnInputKey)
116 Вызывает Super::OnAvatarSet(Avatar)
```

<a id="sym-28326"></a>

## UMLAdapterSensor_Input::OnInputAxis

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 119 · function

```
void UMLAdapterSensor_Input::OnInputAxis(FViewport * InViewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime,int32 NumSamples,bool bGamepad)
```

AST · строки 119–122

```
120 Пустое тело функции.
```

<a id="sym-28327"></a>

## UMLAdapterSensor_Input::OnInputKey

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Input.cpp, строка 124 · function

```
void UMLAdapterSensor_Input::OnInputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 124–134

```
126 Объявляет — const FName KeyName = EventArgs.Key.GetFName();
127 Объявляет — int32* InterfaceKey = FKeyToInterfaceKeyMap.Find(KeyName);
128 Если (InterfaceKey && ((EventArgs.Event != IE_Released)|| bRecordKeyRelease))
130   Объявляет — FScopeLock Lock(&ObservationCS);
131   Вызывает ensure(false && "save in FSpace format")
132   Записывает в InputState[*InterfaceKey] значение 1
```

<a id="sym-28328"></a>

## UMLAdapterSensor_Movement::UMLAdapterSensor_Movement

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Movement.cpp, строка 9 · function

```
UMLAdapterSensor_Movement::UMLAdapterSensor_Movement(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–16

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в TickPolicy значение EMLAdapterTickPolicy::EveryTick
14 Записывает в bAbsoluteLocation значение true
15 Записывает в bAbsoluteVelocity значение true
```

<a id="sym-28329"></a>

## UMLAdapterSensor_Movement::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Movement.cpp, строка 18 · function

```
bool UMLAdapterSensor_Movement::ConfigureForAgent(UMLAdapterAgent & Agent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–21

```
20 Возвращает false
```

<a id="sym-28330"></a>

## UMLAdapterSensor_Movement::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Movement.cpp, строка 23 · function

```
void UMLAdapterSensor_Movement::Configure(const TMap<FName,FString> & Params)
```

AST · строки 23–42

```
25 Вызывает Super::Configure(Params)
27 Объявляет — const FName LocationKeyName = TEXT("location");
28 Объявляет — const FString* LocationKeyValue = Params.Find(LocationKeyName);
29 Если (LocationKeyValue != nullptr)
31   Записывает в bAbsoluteLocation значение (LocationKeyValue->Find(TEXT("absolute")) != INDEX_NONE)
34 Объявляет — const FName VelocityKeyName = TEXT("velocity");
35 Объявляет — const FString* VelocityKeyValue = Params.Find(VelocityKeyName);
36 Если (VelocityKeyValue != nullptr)
38   Записывает в bAbsoluteVelocity значение (VelocityKeyValue->Find(TEXT("absolute")) != INDEX_NONE)
41 Вызывает UpdateSpaceDef()
```

<a id="sym-28331"></a>

## UMLAdapterSensor_Movement::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Movement.cpp, строка 44 · function

```
void UMLAdapterSensor_Movement::SenseImpl(const float DeltaTime)
```

AST · строки 44–56

```
46 Объявляет — AActor* Avatar = GetAgent().GetAvatar();
48 Если (Avatar == nullptr)
50   Завершает вызов без значения
53 Объявляет — AController* Controller = Cast<AController>(Avatar);
54 Записывает в CurrentLocation значение (Controller && Controller->GetPawn()) ? Controller->GetPawn()->GetActorLocation() : Avatar->GetActorLocation()
55 Записывает в CurrentVelocity значение (Controller && Controller->GetPawn()) ? Controller->GetPawn()->GetVelocity() : Avatar->GetVelocity()
```

<a id="sym-28332"></a>

## UMLAdapterSensor_Movement::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Movement.cpp, строка 58 · function

```
void UMLAdapterSensor_Movement::OnAvatarSet(AActor * Avatar)
```

AST · строки 58–71

```
60 Вызывает Super::OnAvatarSet(Avatar)
62 Если (Avatar)
64   Записывает в CurrentLocation значение Avatar->GetActorLocation()
65   Записывает в CurrentVelocity значение Avatar->GetVelocity()
67 Иначе
69   Записывает в CurrentLocation значение CurrentVelocity = FVector::ZeroVector
```

<a id="sym-28333"></a>

## UMLAdapterSensor_Movement::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Movement.cpp, строка 73 · function

```
void UMLAdapterSensor_Movement::GetObservations(FMLAdapterMemoryWriter & Ar)
```

AST · строки 73–84

```
75 Объявляет — FScopeLock Lock(&ObservationCS);
76 Объявляет — FVector3f Location = FVector3f(bAbsoluteLocation ? CurrentLocation : (CurrentLocation - RefLocation));
77 Объявляет — FVector3f Velocity = FVector3f(bAbsoluteVelocity ? CurrentVelocity : (CurrentVelocity - RefVelocity));
79 Объявляет — FMLAdapter::FSpaceSerializeGuard SerializeGuard(SpaceDef, Ar);
80 Операция — Ar << Location << Velocity
82 Записывает в CurrentLocation значение RefLocation
83 Записывает в CurrentVelocity значение RefVelocity
```

<a id="sym-28334"></a>

## UMLAdapterSensor_Movement::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sensors/MLAdapterSensor_Movement.cpp, строка 86 · function

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Movement::ConstructSpaceDef() const
```

AST · строки 86–90

```
89 Возвращает MakeShareable(new FMLAdapter::FSpace_Box({ 6 }))
```

<a id="sym-28335"></a>

## UMLAdapterLocalDataCollectionSession::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterLocalDataCollectionSession.cpp, строка 10 · function

```
void UMLAdapterLocalDataCollectionSession::PostInitProperties()
```

AST · строки 10–39

```
12 Вызывает Super::PostInitProperties()
14 Если (HasAnyFlags(RF_ClassDefaultObject))
16   Завершает вызов без значения
19 Если (!FilePath.Path.IsEmpty())
21   Обновляет OutputFilePath операцией += с FilePath.Path + FGenericPlatformMisc::GetDefaultPathSeparator()
24 Если (bPrefixOutputFilenameWithTimestamp)
26   Обновляет OutputFilePath операцией += с FDateTime::Now().ToString() + "_"
29 Если (!FileName.IsEmpty())
31   Обновляет OutputFilePath операцией += с FileName
33 Иначе
35   Обновляет OutputFilePath операцией += с "mladapter.data"
38 Вызывает UE_LOGF(LogMLAdapter, Log, "LocalDataCollectionSession: Writing data to %ls", *OutputFilePath)
```

<a id="sym-28336"></a>

## UMLAdapterLocalDataCollectionSession::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterLocalDataCollectionSession.cpp, строка 41 · function

```
void UMLAdapterLocalDataCollectionSession::OnPostWorldInit(UWorld & World)
```

AST · строки 41–51

```
43 Вызывает Super::OnPostWorldInit(World)
45 Объявляет — UGameInstance* GameInstance = GetGameInstance();
46 Если (GameInstance)
49   Вызывает GameInstance->GetOnPawnControllerChanged().AddDynamic(this, &UMLAdapterLocalDataCollectionSession::OnPawnControllerChanged)
```

<a id="sym-28337"></a>

## UMLAdapterLocalDataCollectionSession::OnPawnControllerChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterLocalDataCollectionSession.cpp, строка 53 · function

```
void UMLAdapterLocalDataCollectionSession::OnPawnControllerChanged(APawn * InPawn,AController * InController)
```

AST · строки 53–63

```
55 Перебор — for (UMLAdapterAgent* Agent : Agents)
57   Если (Agent->GetController() == InController)
59     Записывает в PlayerControlledAgent значение Agent
60     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-28338"></a>

## UMLAdapterLocalDataCollectionSession::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterLocalDataCollectionSession.cpp, строка 65 · function

```
void UMLAdapterLocalDataCollectionSession::Tick(float DeltaTime)
```

AST · строки 65–85

```
67 Объявляет — UMLAdapterAgent* Agent = PlayerControlledAgent.Get();
69 Если (Agent == nullptr)
71   Вызывает UE_LOGF(LogMLAdapter, Log, "LocalDataCollectionSession: Player-controlled agent not found yet.")
72   Завершает вызов без значения
75 Вызывает Agent->Sense(DeltaTime)
76 Объявляет — TArray<uint8> Buffer;
77 Объявляет — FMLAdapterMemoryWriter Writer(Buffer);
78 Вызывает Agent->GetObservations(Writer)
80 Объявляет — const bool bSuccess = FFileHelper::SaveArrayToFile(Buffer, *OutputFilePath, &IFileManager::Get(), EFileWrite::FILEWRITE_Append);
81 Если (!bSuccess)
83   Вызывает UE_LOGF(LogMLAdapter, Error, "LocalDataCollectionSession: Failed to write data to output file.")
```

<a id="sym-28339"></a>

## UMLAdapterLocalDataCollectionSession::Close

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterLocalDataCollectionSession.cpp, строка 87 · function

```
void UMLAdapterLocalDataCollectionSession::Close()
```

AST · строки 87–95

```
89 Вызывает Super::Close()
91 Если (CachedWorld && CachedWorld->GetGameInstance())
93   Вызывает CachedWorld->GetGameInstance()->GetOnPawnControllerChanged().RemoveAll(this)
```

<a id="sym-28340"></a>

## UMLAdapterSession::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 14 · function

```
void UMLAdapterSession::PostInitProperties()
```

AST · строки 14–22

```
16 Вызывает Super::PostInitProperties()
18 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
20   Записывает в bTickWorldManually значение (UMLAdapterManager::Get().IsWorldRealTime() == false)
```

<a id="sym-28341"></a>

## UMLAdapterSession::BeginDestroy

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 24 · function

```
void UMLAdapterSession::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает Super::BeginDestroy()
```

<a id="sym-28342"></a>

## UMLAdapterSession::SetManualWorldTickEnabled

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 29 · function

```
void UMLAdapterSession::SetManualWorldTickEnabled(bool bEnable)
```

AST · строки 29–43

```
31 Записывает в bTickWorldManually значение bEnable
32 Если (bEnable)
34   Если (WorldTicker == nullptr && CachedWorld)
36     Записывает в WorldTicker значение MakeShareable(new FWorldTicker(CachedWorld))
39 Иначе
41   Записывает в WorldTicker значение nullptr
```

<a id="sym-28343"></a>

## UMLAdapterSession::EnableActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 45 · function

```
void UMLAdapterSession::EnableActionDuration(FMLAdapter::FAgentID AgentID,bool bEnable,float DurationSeconds)
```

AST · строки 45–52

```
47 Объявляет — UMLAdapterAgent* Agent = GetAgent(AgentID);
48 Если (Agent != nullptr)
50   Вызывает Agent->EnableActionDuration(bEnable, DurationSeconds)
```

<a id="sym-28344"></a>

## UMLAdapterSession::TryResetActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 54 · function

```
bool UMLAdapterSession::TryResetActionDuration(FMLAdapter::FAgentID AgentID)
```

AST · строки 54–63

```
56 Объявляет — UMLAdapterAgent* Agent = GetAgent(AgentID);
57 Если (Agent != nullptr)
59   Возвращает Agent->TryResetActionDuration()
62 Возвращает false
```

<a id="sym-28345"></a>

## UMLAdapterSession::FWorldTicker::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 65 · function

```
void UMLAdapterSession::FWorldTicker::Tick(float DeltaTime)
```

Границы Ctags · строки 65–74

```
67 Ветка препроцессора — #if WITH_EDITORONLY_DATA
68   Если (CachedWorld.IsValid())
71     Записывает в GIntraFrameDebuggingGameThread значение true
```

<a id="sym-28346"></a>

## UMLAdapterSession::FWorldTicker::~FWorldTicker

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 76 · function

```
UMLAdapterSession::FWorldTicker::~FWorldTicker()
```

Границы Ctags · строки 76–81

```
78 Ветка препроцессора — #if WITH_EDITORONLY_DATA
79   Записывает в GIntraFrameDebuggingGameThread значение false
```

<a id="sym-28347"></a>

## UMLAdapterSession::SetWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 83 · function

```
void UMLAdapterSession::SetWorld(UWorld * NewWorld)
```

AST · строки 83–118

```
85 Если (CachedWorld == NewWorld)
87   Завершает вызов без значения
90 Записывает в WorldTicker значение nullptr
92 Если (CachedWorld)
94   Вызывает RemoveAvatars(CachedWorld)
96   Вызывает SetGameMode(nullptr)
97   Вызывает CachedWorld->RemoveOnActorSpawnedHandler(ActorSpawnedDelegateHandle)
98   Вызывает ActorSpawnedDelegateHandle.Reset()
99   Записывает в CachedWorld значение nullptr
101   Записывает в LastTimestamp значение -1.f
104 Если (NewWorld)
106   Записывает в CachedWorld значение NewWorld
107   Записывает в LastTimestamp значение NewWorld->GetTimeSeconds()
108   Вызывает SetGameMode(NewWorld->GetAuthGameMode())
110   Если (bTickWorldManually)
112     Записывает в WorldTicker значение MakeShareable(new FWorldTicker(NewWorld))
115   Вызывает FindAvatars(*CachedWorld)
116   Записывает в ActorSpawnedDelegateHandle значение CachedWorld->AddOnActorSpawnedHandler(FOnActorSpawned::FDelegate::CreateUObject(this, &UMLAdapterSession::OnActorSpawned))
```

<a id="sym-28348"></a>

## UMLAdapterSession::OnActorSpawned

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 120 · function

```
void UMLAdapterSession::OnActorSpawned(AActor * InActor)
```

AST · строки 120–159

```
128 Если (AwaitingAvatar.Num() == 0 || InActor == nullptr)
130   Завершает вызов без значения
133 Вызывает ensure(AvatarToAgent.Find(HashAvatar(*InActor)) == nullptr)
136 Объявляет — TArray<UMLAdapterAgent*> AwaitingAvatarCopy = AwaitingAvatar;
137 Вызывает AwaitingAvatar.Reset()
139 Объявляет — bool bAssigned = false;
140 Перебор — for (UMLAdapterAgent* Agent : AwaitingAvatarCopy)
142   Если (!bAssigned && Agent->IsSuitableAvatar(*InActor))
144     Вызывает BindAvatar(*Agent, *InActor)
145     Если (Agent->GetAvatar() == InActor)
147       Записывает в bAssigned значение true
149     Иначе
151       Вызывает AwaitingAvatar.Add(Agent)
154   Иначе
156     Вызывает AwaitingAvatar.Add(Agent)
```

<a id="sym-28349"></a>

## UMLAdapterSession::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 161 · function

```
void UMLAdapterSession::OnPostWorldInit(UWorld & World)
```

Передаёт управление SetWorld с аргументами &World. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает SetWorld(&World)
```

<a id="sym-28350"></a>

## UMLAdapterSession::OnWorldCleanup

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 166 · function

```
void UMLAdapterSession::OnWorldCleanup(UWorld & World,bool bSessionEnded,bool bCleanupResources)
```

AST · строки 166–172

```
168 Если (CachedWorld == &World)
170   Вызывает SetWorld(nullptr)
```

<a id="sym-28351"></a>

## UMLAdapterSession::OnGameModeInitialized

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 174 · function

```
void UMLAdapterSession::OnGameModeInitialized(AGameModeBase & GameModeBase)
```

Передаёт управление SetGameMode с аргументами &GameModeBase. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает SetGameMode(&GameModeBase)
```

<a id="sym-28352"></a>

## UMLAdapterSession::SetGameMode

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 179 · function

```
void UMLAdapterSession::SetGameMode(AGameModeBase * GameModeBase)
```

AST · строки 179–197

```
181 Записывает в CachedGameMode значение GameModeBase
182 Объявляет — AGameMode* AsGameMode = Cast<AGameMode>(GameModeBase);
183 Если (AsGameMode)
185   Вызывает OnGameModeMatchStateSet(AsGameMode->GetMatchState())
187 Иначе
192   Записывает в SimulationState значение GameModeBase ? EMLAdapterSimState::InProgress : EMLAdapterSimState::Finished
```

<a id="sym-28353"></a>

## UMLAdapterSession::OnGameModePostLogin

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 199 · function

```
void UMLAdapterSession::OnGameModePostLogin(AGameModeBase * GameMode,APlayerController * NewPlayer)
```

AST · строки 199–206

```
201 Если (ActorSpawnedDelegateHandle.IsValid() == false && CachedWorld)
203   Вызывает FindAvatars(*CachedWorld)
204   Записывает в ActorSpawnedDelegateHandle значение CachedWorld->AddOnActorSpawnedHandler(FOnActorSpawned::FDelegate::CreateUObject(this, &UMLAdapterSession::OnActorSpawned))
```

<a id="sym-28354"></a>

## UMLAdapterSession::OnGameModeMatchStateSet

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 208 · function

```
void UMLAdapterSession::OnGameModeMatchStateSet(FName InMatchState)
```

AST · строки 208–238

```
210 Если (InMatchState == MatchState::EnteringMap)
212   Записывает в SimulationState значение EMLAdapterSimState::BootingUp
214 Иначе
214   Если (InMatchState == MatchState::WaitingToStart)
216     Записывает в SimulationState значение EMLAdapterSimState::BootingUp
219     Если (ensure(CachedWorld))
221       Вызывает FindAvatars(*CachedWorld)
222       Если (ActorSpawnedDelegateHandle.IsValid() == false)
224         Записывает в ActorSpawnedDelegateHandle значение CachedWorld->AddOnActorSpawnedHandler(FOnActorSpawned::FDelegate::CreateUObject(this, &UMLAdapterSession::OnActorSpawned))
228   Иначе
228     Если (InMatchState == MatchState::InProgress)
230       Записывает в SimulationState значение EMLAdapterSimState::InProgress
232     Иначе
232       Если (InMatchState == MatchState::WaitingPostMatch || InMatchState == MatchState::LeavingMap || InMatchState == MatchState::Aborted)
236         Записывает в SimulationState значение EMLAdapterSimState::Finished
```

<a id="sym-28355"></a>

## UMLAdapterSession::Open

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 240 · function

```
void UMLAdapterSession::Open()
```

Выполняет присваивание bActive из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 240–243

```
242 Записывает в bActive значение true
```

<a id="sym-28356"></a>

## UMLAdapterSession::Close

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 245 · function

```
void UMLAdapterSession::Close()
```

AST · строки 245–256

```
247 Записывает в bActive значение false
250 Перебор — for (UMLAdapterAgent* Agent : Agents)
252   Вызывает Agent->ClearInternalFlags(EInternalObjectFlags::Async)
255 Вызывает Agents.Reset()
```

<a id="sym-28357"></a>

## UMLAdapterSession::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 258 · function

```
void UMLAdapterSession::Tick(float DeltaTime)
```

AST · строки 258–286

```
260 Записывает в LastTimestamp значение CachedWorld ? CachedWorld->GetTimeSeconds() : -1.f
264 Перебор — for (UMLAdapterAgent* Agent : Agents)
266   Вызывает Agent->Sense(DeltaTime)
269 Перебор — for (UMLAdapterAgent* Agent : Agents)
271   Вызывает Agent->Think(DeltaTime)
274 Перебор — for (UMLAdapterAgent* Agent : Agents)
276   Вызывает Agent->Act(DeltaTime)
279 Ветка препроцессора — #if WITH_EDITORONLY_DATA
280   Если (CachedWorld && GIntraFrameDebuggingGameThread)
282     Записывает в GIntraFrameDebuggingGameThread значение false
```

<a id="sym-28358"></a>

## UMLAdapterSession::ConfigureAsServer

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 288 · function

```
void UMLAdapterSession::ConfigureAsServer()
```

AST · строки 288–291

```
289 Пустое тело функции.
```

<a id="sym-28359"></a>

## UMLAdapterSession::ConfigureAsClient

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 293 · function

```
void UMLAdapterSession::ConfigureAsClient()
```

AST · строки 293–296

```
294 Пустое тело функции.
```

<a id="sym-28360"></a>

## UMLAdapterSession::ResetWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 298 · function

```
void UMLAdapterSession::ResetWorld(FMLAdapter::FAgentID AgentID)
```

AST · строки 298–324

```
300 Если (CachedGameMode == nullptr)
302   Завершает вызов без значения
305 Если (AgentID != FMLAdapter::InvalidAgentID)
307   Если (Agents.IsValidIndex(AgentID) && GetAgent(AgentID)->GetAvatar())
309     Объявляет — AController* AvatarController = FMLAdapter::ActorToController(*GetAgent(AgentID)->GetAvatar());
310     Вызывает CachedGameMode->RestartPlayer(AvatarController)
313 Иначе
315   Перебор — for (UMLAdapterAgent* Agent : Agents)
317     Если (Agent->GetAvatar())
319       Объявляет — AController* AvatarController = FMLAdapter::ActorToController(*Agent->GetAvatar());
320       Вызывает CachedGameMode->RestartPlayer(AvatarController)
```

<a id="sym-28361"></a>

## UMLAdapterSession::IsDone

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 326 · function

```
bool UMLAdapterSession::IsDone() const
```

AST · строки 326–331

```
328 Возвращает (SimulationState == EMLAdapterSimState::Finished) || (CachedGameMode != nullptr && CachedGameMode->HasMatchEnded())
```

<a id="sym-28362"></a>

## UMLAdapterSession::IsReady

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 333 · function

```
bool UMLAdapterSession::IsReady() const
```

AST · строки 333–339

```
335 Возвращает SimulationState == EMLAdapterSimState::InProgress && (CachedGameMode != nullptr) && (CachedGameMode->HasMatchStarted() == true) && (CachedGameMode->HasMatchEnded() == false)
```

<a id="sym-28363"></a>

## UMLAdapterSession::AddAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 342 · function

```
FMLAdapter::FAgentID UMLAdapterSession::AddAgent()
```

AST · строки 342–357

```
344 Объявляет — FScopeLock Lock(&AgentOpCS);
346 Объявляет — UClass* AgentClass = UMLAdapterSettings::GetAgentClass().Get() ? UMLAdapterSettings::GetAgentClass().Get() : UMLAdapterAgent::StaticClass();
350 Вызывает UE_LOGF(LogMLAdapter, Log, "Creating MLAdapter agent of class %ls", *GetNameSafe(AgentClass))
352 Объявляет — UMLAdapterAgent* NewAgent = FMLAdapter::NewObject<UMLAdapterAgent>(this, AgentClass);
354 Вызывает NewAgent->SetAgentID(Agents.Add(NewAgent))
356 Возвращает NewAgent->GetAgentID()
```

<a id="sym-28364"></a>

## UMLAdapterSession::AddAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 359 · function

```
FMLAdapter::FAgentID UMLAdapterSession::AddAgent(const FMLAdapterAgentConfig & InConfig)
```

AST · строки 359–370

```
361 Объявляет — FScopeLock Lock(&AgentOpCS);
363 Объявляет — UClass* AgentClass = FMLAdapterLibrarian::Get().FindAgentClass(InConfig.AgentClassName);
364 Объявляет — UMLAdapterAgent* NewAgent = FMLAdapter::NewObject<UMLAdapterAgent>(this, AgentClass);
365 Вызывает NewAgent->SetAgentID(Agents.Add(NewAgent))
367 Вызывает NewAgent->Configure(InConfig)
369 Возвращает NewAgent->GetAgentID()
```

<a id="sym-28365"></a>

## UMLAdapterSession::GetNextAgentID

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 372 · function

```
FMLAdapter::FAgentID UMLAdapterSession::GetNextAgentID(FMLAdapter::FAgentID ReferenceAgentID) const
```

AST · строки 372–393

```
374 Если (Agents.Num() == 0)
376   Возвращает FMLAdapter::InvalidAgentID
379 Объявляет — int Index = (ReferenceAgentID != FMLAdapter::InvalidAgentID) ? (int(ReferenceAgentID) + 1) % Agents.Num() : 0;
383 Цикл — for (int Iter = 0; Iter < Agents.Num(); ++Iter)
385   Если (Agents[Index])
387     Возвращает FMLAdapter::FAgentID(Index)
389   Записывает в Index значение (Index + 1) % Agents.Num()
392 Возвращает FMLAdapter::InvalidAgentID
```

<a id="sym-28366"></a>

## UMLAdapterSession::GetAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 395 · function

```
UMLAdapterAgent * UMLAdapterSession::GetAgent(FMLAdapter::FAgentID AgentID)
```

AST · строки 395–404

```
397 Если (Agents.IsValidIndex(AgentID) == false)
399   Вызывает UE_LOGF(LogMLAdapter, Warning, "UMLAdapterSession::GetAgent: Invalid AgentID. Failing")
400   Возвращает nullptr
403 Возвращает Agents[AgentID]
```

<a id="sym-28367"></a>

## UMLAdapterSession::RemoveAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 406 · function

```
void UMLAdapterSession::RemoveAgent(FMLAdapter::FAgentID AgentID)
```

AST · строки 406–445

```
408 Если (Agents.IsValidIndex(AgentID) == false)
410   Завершает вызов без значения
417 Объявляет — UMLAdapterAgent* Agent = Agents[AgentID];
418 Если (!ensure(Agent))
420   Завершает вызов без значения
423 Вызывает OnBeginAgentRemove.Broadcast(*Agent)
425 Если (Agents.Num() == AgentID)
427   Вызывает Agents.Pop(EAllowShrinking::No)
429 Иначе
431   Записывает в Agents[AgentID] значение nullptr
433 Цикл — for (auto It = AvatarToAgent.CreateIterator(); It; ++It)
435   Если (It.Value() == Agent)
437     Вызывает It.RemoveCurrent()
440 Вызывает AwaitingAvatar.RemoveSingleSwap(Agent, EAllowShrinking::No)
442 Вызывает ensureMsgf(AwaitingAvatar.Find(Agent) == false, TEXT("there should have been only one agent in AwaitingAvatar"))
444 Вызывает Agent->ClearInternalFlags(EInternalObjectFlags::Async)
```

<a id="sym-28368"></a>

## UMLAdapterSession::IsAgentReady

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 447 · function

```
bool UMLAdapterSession::IsAgentReady(FMLAdapter::FAgentID AgentID) const
```

AST · строки 447–450

```
449 Возвращает Agents.IsValidIndex(AgentID) && Agents[AgentID] && Agents[AgentID]->IsReady()
```

<a id="sym-28369"></a>

## UMLAdapterSession::FindAvatars

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 452 · function

```
void UMLAdapterSession::FindAvatars(UWorld & World)
```

AST · строки 452–466

```
455 Объявляет — TArray<UMLAdapterAgent*> AwaitingAvatarCopy = AwaitingAvatar;
456 Вызывает AwaitingAvatar.Reset()
458 Перебор — for (UMLAdapterAgent* Agent : AwaitingAvatarCopy)
460   Если (ensure(Agent))
462     Вызывает ensure(Agent->GetAvatar() == nullptr)
463     Вызывает RequestAvatarForAgent(*Agent, &World)
```

<a id="sym-28370"></a>

## UMLAdapterSession::RemoveAvatars

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 468 · function

```
void UMLAdapterSession::RemoveAvatars(UWorld * World)
```

AST · строки 468–479

```
470 Перебор — for (UMLAdapterAgent* Agent : Agents)
472   Если (Agent && Agent->GetAvatar() && (World == nullptr || Agent->GetAvatar()->GetWorld() == World))
474     Объявляет — AActor* OldAvatar = Agent->GetAvatar();
475     Вызывает Agent->SetAvatar(nullptr)
476     Вызывает OnAgentAvatarChanged.Broadcast(*Agent, OldAvatar)
```

<a id="sym-28371"></a>

## UMLAdapterSession::RequestAvatarForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 481 · function

```
bool UMLAdapterSession::RequestAvatarForAgent(FMLAdapter::FAgentID & AgentID,UWorld * InWorld)
```

AST · строки 481–485

```
483 Объявляет — UMLAdapterAgent* Agent = GetAgent(AgentID);
484 Возвращает (Agent != nullptr) && RequestAvatarForAgent(*Agent, InWorld)
```

<a id="sym-28372"></a>

## UMLAdapterSession::RequestAvatarForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 487 · function

```
bool UMLAdapterSession::RequestAvatarForAgent(UMLAdapterAgent & Agent,UWorld * InWorld,const bool bForceSearch)
```

AST · строки 487–541

```
489 Если (Agent.GetAvatar() != nullptr)
492   Вызывает UE_LOGF(LogMLAdapter, Verbose, "UMLAdapterSession::RequestAvatarForAgent called for agent [%d] while it still has an avatar [%ls]. Call ClearAvatar first to null-out agent\'s avatar.", Agent.GetAgentID(), *GetNameSafe(Agent.GetAvatar()))
494   Возвращает false
496 Если (bForceSearch == false && AwaitingAvatar.Find(&Agent) != INDEX_NONE)
499   Возвращает false
504 Вызывает AwaitingAvatar.AddUnique(&Agent)
506 Записывает в InWorld значение InWorld ? InWorld : ToRawPtr(CachedWorld)
508 Если (InWorld == nullptr)
510   Вызывает UE_LOGF(LogMLAdapter, Warning, "UMLAdapterSession::RequestAvatarForAgent called with InWorld and CachedWorld both being null. Auto-failure.")
511   Возвращает false
514 Объявляет — AActor* Avatar = nullptr;
515 Если (InWorld != nullptr)
518   Объявляет — UClass* AvatarClass = Agent.AvatarClass;
519   Если (ensure(AvatarClass))
521     Цикл — for (TActorIterator<AActor> It(InWorld, AvatarClass); It; ++It)
523       Если (Agent.IsSuitableAvatar(**It) // AND not already an avatar && AvatarToAgent.Find(HashAvatar(**It)) == nullptr)
527         Записывает в Avatar значение *It
528         Выходит из ближайшего цикла или switch — break;
534 Если (Avatar)
536   Вызывает BindAvatar(Agent, *Avatar)
537   Вызывает ensureMsgf(Agent.GetAvatar() == Avatar, TEXT("If we get here and the avatar setting fails it means the above process, leading to avatar selection was flawed"))
540 Возвращает Agent.GetAvatar() && (Agent.GetAvatar() == Avatar)
```

<a id="sym-28373"></a>

## UMLAdapterSession::BindAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 543 · function

```
void UMLAdapterSession::BindAvatar(UMLAdapterAgent & Agent,AActor & Avatar)
```

AST · строки 543–553

```
545 Объявляет — AActor* OldAvatar = Agent.GetAvatar();
546 Вызывает ClearAvatar(Agent)
548 Вызывает Agent.SetAvatar(&Avatar)
549 Вызывает AwaitingAvatar.RemoveSingleSwap(&Agent, EAllowShrinking::No)
550 Вызывает AvatarToAgent.Add(HashAvatar(Avatar), &Agent)
552 Вызывает OnAgentAvatarChanged.Broadcast(Agent, OldAvatar)
```

<a id="sym-28374"></a>

## UMLAdapterSession::ClearAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 555 · function

```
void UMLAdapterSession::ClearAvatar(UMLAdapterAgent & Agent)
```

AST · строки 555–577

```
557 Объявляет — AActor* OldAvatar = Agent.GetAvatar();
558 Если (OldAvatar == nullptr)
562   Объявляет — const uint32* Key = AvatarToAgent.FindKey(&Agent);
563   Если (Key)
565     Вызывает AvatarToAgent.Remove(*Key)
567   Завершает вызов без значения
570 Объявляет — decltype(AvatarToAgent)::ValueType BoundAgent = nullptr;
571 Вызывает AvatarToAgent.RemoveAndCopyValue(HashAvatar(*OldAvatar), BoundAgent)
572 Вызывает ensure(BoundAgent == &Agent)
575 Вызывает Agent.SetAvatar(nullptr)
576 Вызывает OnAgentAvatarChanged.Broadcast(Agent, OldAvatar)
```

<a id="sym-28375"></a>

## UMLAdapterSession::FindAgentByAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 579 · function

```
const UMLAdapterAgent * UMLAdapterSession::FindAgentByAvatar(AActor & Avatar) const
```

AST · строки 579–590

```
581 Перебор — for (UMLAdapterAgent* Agent : Agents)
583   Если (Agent && Agent->GetAvatar() == &Avatar)
585     Возвращает Agent
589 Возвращает nullptr
```

<a id="sym-28376"></a>

## UMLAdapterSession::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Private/Sessions/MLAdapterSession.cpp, строка 595 · function

```
void UMLAdapterSession::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 595–622

```
597 Если (Agents.Num() > 0)
599   Объявляет — bool bInvalidAgents = false;
600   Объявляет — FString ActiveAgentIDs;
601   Перебор — for (UMLAdapterAgent* Agent : Agents)
603     Если (Agent)
605       Обновляет ActiveAgentIDs операцией += с FString::Printf(TEXT("{%s}%d,") , AwaitingAvatar.Find(Agent) != INDEX_NONE ? TEXT("grey") : TEXT("white") , Agent->GetAgentID())
609     Иначе
611       Записывает в bInvalidAgents значение true
615   Вызывает DebuggerCategory.AddTextLine(FString::Printf(TEXT("{green}Active agents: %s"), *ActiveAgentIDs))
617   Если (bInvalidAgents || AwaitingAvatar.Find(nullptr) != INDEX_NONE)
619     Вызывает DebuggerCategory.AddTextLine(FString::Printf(TEXT("{red} invalid agents found!")))
```

<a id="sym-28377"></a>

## UMLAdapterActuator::UMLAdapterActuator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator.h, строка 23 · prototype

```
UMLAdapterActuator::UMLAdapterActuator(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28074)

<a id="sym-28378"></a>

## UMLAdapterActuator::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator.h, строка 25 · prototype

```
void UMLAdapterActuator::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28075)

<a id="sym-28379"></a>

## UMLAdapterActuator::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator.h, строка 28 · function

```
void UMLAdapterActuator::Act(const float DeltaTime)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-28380"></a>

## UMLAdapterActuator::DigestInputData

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator.h, строка 31 · function

```
void UMLAdapterActuator::DigestInputData(FMLAdapterMemoryReader & ValueStream)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-28381"></a>

## UMLAdapterActuator_Camera::UMLAdapterActuator_Camera

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_Camera.h, строка 18 · prototype

```
UMLAdapterActuator_Camera::UMLAdapterActuator_Camera(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28076)

<a id="sym-28382"></a>

## UMLAdapterActuator_Camera::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_Camera.h, строка 20 · prototype

```
void UMLAdapterActuator_Camera::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28077)

<a id="sym-28383"></a>

## UMLAdapterActuator_Camera::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_Camera.h, строка 22 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterActuator_Camera::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28078)

<a id="sym-28384"></a>

## UMLAdapterActuator_Camera::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_Camera.h, строка 25 · prototype

```
void UMLAdapterActuator_Camera::Act(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28079)

Комментарий исходника

```
Rotates the camera.
```

<a id="sym-28385"></a>

## UMLAdapterActuator_Camera::DigestInputData

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_Camera.h, строка 28 · prototype

```
void UMLAdapterActuator_Camera::DigestInputData(FMLAdapterMemoryReader & ValueStream)
```

[Разбор связанной реализации](symbols-0029.md#sym-28080)

Комментарий исходника

```
Stores data in HeadingVector or HeadingRotator depending on bVectorMode.
```

<a id="sym-28386"></a>

## UMLAdapterActuator_Camera::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_Camera.h, строка 33 · prototype

```
void UMLAdapterActuator_Camera::DescribeSelfToGameplayDebugger(class FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28081)

<a id="sym-28387"></a>

## UMLAdapterActuator_EnhancedInput::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_EnhancedInput.h, строка 19 · prototype

```
void UMLAdapterActuator_EnhancedInput::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28082)

<a id="sym-28388"></a>

## UMLAdapterActuator_EnhancedInput::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_EnhancedInput.h, строка 21 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterActuator_EnhancedInput::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28083)

<a id="sym-28389"></a>

## UMLAdapterActuator_EnhancedInput::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_EnhancedInput.h, строка 24 · prototype

```
void UMLAdapterActuator_EnhancedInput::Act(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28084)

Комментарий исходника

```
Performs one or more actions on the input component.
```

<a id="sym-28390"></a>

## UMLAdapterActuator_EnhancedInput::DigestInputData

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_EnhancedInput.h, строка 27 · prototype

```
void UMLAdapterActuator_EnhancedInput::DigestInputData(FMLAdapterMemoryReader & ValueStream)
```

[Разбор связанной реализации](symbols-0029.md#sym-28085)

Комментарий исходника

```
Stores data in InputData to be later injected into actions.
```

<a id="sym-28391"></a>

## UMLAdapterActuator_InputKey::UMLAdapterActuator_InputKey

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_InputKey.h, строка 17 · prototype

```
UMLAdapterActuator_InputKey::UMLAdapterActuator_InputKey(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28086)

<a id="sym-28392"></a>

## UMLAdapterActuator_InputKey::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_InputKey.h, строка 19 · prototype

```
void UMLAdapterActuator_InputKey::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28087)

<a id="sym-28393"></a>

## UMLAdapterActuator_InputKey::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_InputKey.h, строка 21 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterActuator_InputKey::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28090)

<a id="sym-28394"></a>

## UMLAdapterActuator_InputKey::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_InputKey.h, строка 24 · prototype

```
void UMLAdapterActuator_InputKey::Act(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28091)

Комментарий исходника

```
Presses the keys stored in "KeysToPress"
```

<a id="sym-28395"></a>

## UMLAdapterActuator_InputKey::DigestInputData

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Actuators/MLAdapterActuator_InputKey.h, строка 26 · prototype

```
void UMLAdapterActuator_InputKey::DigestInputData(FMLAdapterMemoryReader & ValueStream)
```

[Разбор связанной реализации](symbols-0029.md#sym-28092)

<a id="sym-28396"></a>

## FMLAdapterAgentConfig::AddSensor

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 56 · prototype

```
FMLAdapterParameterMap & FMLAdapterAgentConfig::AddSensor(const FName SensorName,FMLAdapterParameterMap && Parameters=FMLAdapterParameterMap ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28096)

<a id="sym-28397"></a>

## FMLAdapterAgentConfig::AddActuator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 57 · prototype

```
FMLAdapterParameterMap & FMLAdapterAgentConfig::AddActuator(const FName ActuatorName,FMLAdapterParameterMap && Parameters=FMLAdapterParameterMap ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28097)

<a id="sym-28398"></a>

## FMLAdapterAgentHelpers::GetAsPawnAndController

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 63 · prototype

```
bool FMLAdapterAgentHelpers::GetAsPawnAndController(AActor * Avatar,AController * & OutController,APawn * & OutPawn)
```

[Разбор связанной реализации](symbols-0029.md#sym-28094)

Комментарий исходника

```
Get the Pawn and Controller from the given Avatar if possible.
```

<a id="sym-28399"></a>

## FMLAdapterAgentHelpers::GetAsPawnAndController

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 66 · prototype

```
bool FMLAdapterAgentHelpers::GetAsPawnAndController(AActor * Avatar,TObjectPtr<AController> & OutController,TObjectPtr<APawn> & OutPawn)
```

[Разбор связанной реализации](symbols-0029.md#sym-28095)

Комментарий исходника

```
Get the Pawn and Controller from the given Avatar if possible.
```

<a id="sym-28400"></a>

## UMLAdapterAgent::UMLAdapterAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 79 · prototype

```
UMLAdapterAgent::UMLAdapterAgent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28098)

<a id="sym-28401"></a>

## UMLAdapterAgent::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 82 · prototype

```
void UMLAdapterAgent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28099)

Комментарий исходника

```
Perform initial setup for blueprint spawned agents.
```

<a id="sym-28402"></a>

## UMLAdapterAgent::BeginDestroy

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 85 · prototype

```
void UMLAdapterAgent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0029.md#sym-28100)

Комментарий исходника

```
Shutdown all the sensors and actuators and cleanup references to the avatar.
```

<a id="sym-28403"></a>

## UMLAdapterAgent::RegisterSensor

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 88 · prototype

```
bool UMLAdapterAgent::RegisterSensor(UMLAdapterSensor & Sensor)
```

[Разбор связанной реализации](symbols-0029.md#sym-28101)

Комментарий исходника

```
Add a sensor to this agent. Returns true if the sensor was successfully added.
```

<a id="sym-28404"></a>

## UMLAdapterAgent::Sense

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 91 · prototype

```
void UMLAdapterAgent::Sense(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28105)

Комментарий исходника

```
Updates all the sensors that are configured as 'IsPolling'.
```

<a id="sym-28405"></a>

## UMLAdapterAgent::Think

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 97 · prototype

```
void UMLAdapterAgent::Think(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28106)

Комментарий исходника

```
Decide what action to take based on the current observations.
@see UMLAdapterAgent_Inference for an agent that implements this.
```

<a id="sym-28406"></a>

## UMLAdapterAgent::Act

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 100 · prototype

```
void UMLAdapterAgent::Act(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28107)

Комментарий исходника

```
Tick all of the agent's actuators.
```

<a id="sym-28407"></a>

## UMLAdapterAgent::DigestActions

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 103 · prototype

```
void UMLAdapterAgent::DigestActions(FMLAdapterMemoryReader & ValueStream)
```

[Разбор связанной реализации](symbols-0029.md#sym-28108)

Комментарий исходника

```
Move data into the actuators for the next time Act is called.
```

<a id="sym-28408"></a>

## UMLAdapterAgent::GetAgentID

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 106 · function

```
FMLAdapter::FAgentID UMLAdapterAgent::GetAgentID() const
```

AST · строки 106–106

```
106 Возвращает AgentID
```

<a id="sym-28409"></a>

## UMLAdapterAgent::GetPawn

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 109 · function

```
APawn * UMLAdapterAgent::GetPawn()
```

AST · строки 109–109

```
109 Возвращает Pawn
```

<a id="sym-28410"></a>

## UMLAdapterAgent::GetPawn

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 112 · function

```
const APawn * UMLAdapterAgent::GetPawn() const
```

AST · строки 112–112

```
112 Возвращает Pawn
```

<a id="sym-28411"></a>

## UMLAdapterAgent::GetController

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 115 · function

```
AController * UMLAdapterAgent::GetController()
```

AST · строки 115–115

```
115 Возвращает Controller
```

<a id="sym-28412"></a>

## UMLAdapterAgent::GetController

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 118 · function

```
const AController * UMLAdapterAgent::GetController() const
```

AST · строки 118–118

```
118 Возвращает Controller
```

<a id="sym-28413"></a>

## UMLAdapterAgent::GetSensorsConstIterator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 120 · function

```
TArray<TObjectPtr<UMLAdapterSensor>>::TConstIterator UMLAdapterAgent::GetSensorsConstIterator() const
```

Возвращает результат Sensors.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает Sensors.CreateConstIterator()
```

<a id="sym-28414"></a>

## UMLAdapterAgent::GetActuatorsConstIterator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 121 · function

```
TArray<TObjectPtr<UMLAdapterActuator>>::TConstIterator UMLAdapterAgent::GetActuatorsConstIterator() const
```

Возвращает результат Actuators.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–121

```
121 Возвращает Actuators.CreateConstIterator()
```

<a id="sym-28415"></a>

## UMLAdapterAgent::GetReward

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 124 · prototype

```
float UMLAdapterAgent::GetReward() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28117)

Комментарий исходника

```
If the avatar is a controller, then get the current score from the controller's player state.
```

<a id="sym-28416"></a>

## UMLAdapterAgent::IsDone

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 127 · prototype

```
bool UMLAdapterAgent::IsDone() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28118)

Комментарий исходника

```
The agent is done if its avatar has been destroyed and it can't request a new one.
```

<a id="sym-28417"></a>

## UMLAdapterAgent::GetActuator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 130 · function

```
UMLAdapterActuator * UMLAdapterAgent::GetActuator(const uint32 ActuatorID)
```

AST · строки 130–134

```
132 Объявляет — TObjectPtr<UMLAdapterActuator>* FoundActuator = Actuators.FindByPredicate([ActuatorID](const UMLAdapterActuator* Actuator) { return (Actuator->GetElementID() == ActuatorID); });
133 Возвращает FoundActuator ? *FoundActuator : nullptr
```

<a id="sym-28418"></a>

## UMLAdapterAgent::GetActuator::__anon808d79ff0102

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 132 · function

```
UMLAdapterAgent::GetActuator::__anon808d79ff0102(const UMLAdapterActuator* Actuator)
```

Лямбда AST · строки 132–132

```
132 Захват лямбды — [ActuatorID]
132 Возвращает (Actuator->GetElementID() == ActuatorID)
```

<a id="sym-28419"></a>

## UMLAdapterAgent::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 137 · prototype

```
void UMLAdapterAgent::DescribeSelfToGameplayDebugger(class FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28121)

<a id="sym-28420"></a>

## UMLAdapterAgent::OnAvatarDestroyed

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 144 · prototype

```
void UMLAdapterAgent::OnAvatarDestroyed(AActor * DestroyedActor)
```

[Разбор связанной реализации](symbols-0029.md#sym-28102)

Комментарий исходника

```
When the agent's avatar is destroyed, we need to cleanup callbacks and references to the avatar. Will request a new avatar if AgentConfig.bAutoRequestNewAvatarUponClearingPrev is true.
```

<a id="sym-28421"></a>

## UMLAdapterAgent::OnPawnControllerChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 148 · prototype

```
void UMLAdapterAgent::OnPawnControllerChanged(APawn * InPawn,AController * InController)
```

[Разбор связанной реализации](symbols-0029.md#sym-28104)

Комментарий исходника

```
Will be bound to UGameInstance.OnPawnControllerChanged if current avatar is a pawn or a controller.
```

<a id="sym-28422"></a>

## UMLAdapterAgent::OnPawnChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 151 · prototype

```
void UMLAdapterAgent::OnPawnChanged(APawn * NewPawn,AController * InController)
```

[Разбор связанной реализации](symbols-0029.md#sym-28103)

Комментарий исходника

```
If the Pawn changed, we need to let all the sensors know.
```

<a id="sym-28423"></a>

## UMLAdapterAgent::SetAgentID

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 156 · function

```
void UMLAdapterAgent::SetAgentID(FMLAdapter::FAgentID NewAgentID)
```

Выполняет присваивание AgentID из NewAgentID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 156–156

```
156 Записывает в AgentID значение NewAgentID
```

<a id="sym-28424"></a>

## UMLAdapterAgent::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 161 · prototype

```
void UMLAdapterAgent::GetObservations(FMLAdapterMemoryWriter & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28109)

Комментарий исходника

```
Retrieve all the sensor data from the last time Sense was called.
```

<a id="sym-28425"></a>

## UMLAdapterAgent::GetConfig

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 164 · function

```
const FMLAdapterAgentConfig & UMLAdapterAgent::GetConfig() const
```

Границы Ctags · строки 164–164

```
164 Возвращает AgentConfig
```

<a id="sym-28426"></a>

## UMLAdapterAgent::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 167 · prototype

```
void UMLAdapterAgent::Configure(const FMLAdapterAgentConfig & NewConfig)
```

[Разбор связанной реализации](symbols-0029.md#sym-28111)

Комментарий исходника

```
Setup this agent's avatar, sensors, and actuators. Typically used for agents spawned via RPC.
```

<a id="sym-28427"></a>

## UMLAdapterAgent::GetActionSpaceDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 170 · prototype

```
void UMLAdapterAgent::GetActionSpaceDescription(FMLAdapterSpaceDescription & OutSpaceDesc) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28113)

Комментарий исходника

```
Get the overall action space of this agent based on all its actuators. Used to determine the necessary output shape of the ML model.
```

<a id="sym-28428"></a>

## UMLAdapterAgent::GetObservationSpaceDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 173 · prototype

```
void UMLAdapterAgent::GetObservationSpaceDescription(FMLAdapterSpaceDescription & OutSpaceDesc) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28114)

Комментарий исходника

```
Get the overall observation space of this agent based on all its sensors. Used to determine the necessary input shape of the ML model.
```

<a id="sym-28429"></a>

## UMLAdapterAgent::GetSession

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 176 · prototype

```
UMLAdapterSession & UMLAdapterAgent::GetSession()
```

[Разбор связанной реализации](symbols-0029.md#sym-28112)

Комментарий исходника

```
Get the session that this agent belongs to.
```

<a id="sym-28430"></a>

## UMLAdapterAgent::IsSuitableAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 179 · prototype

```
bool UMLAdapterAgent::IsSuitableAvatar(AActor & InAvatar) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28115)

Комментарий исходника

```
Returns true is the given avatar can be controlled by this agent.
```

<a id="sym-28431"></a>

## UMLAdapterAgent::SetAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 182 · prototype

```
void UMLAdapterAgent::SetAvatar(AActor * InAvatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28116)

Комментарий исходника

```
Sets the avatar for this agent and all of its sensors and actuators. Registers callbacks.
```

<a id="sym-28432"></a>

## UMLAdapterAgent::GetAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 185 · function

```
AActor * UMLAdapterAgent::GetAvatar() const
```

AST · строки 185–185

```
185 Возвращает Avatar
```

<a id="sym-28433"></a>

## UMLAdapterAgent::IsReady

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 188 · function

```
bool UMLAdapterAgent::IsReady() const
```

Результат определяет оператор != для левого операнда Avatar и правого операнда nullptr.

AST · строки 188–188

```
188 Возвращает Avatar != nullptr
```

<a id="sym-28434"></a>

## UMLAdapterAgent::EnableActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 191 · prototype

```
void UMLAdapterAgent::EnableActionDuration(bool bEnable,float DurationSeconds)
```

[Разбор связанной реализации](symbols-0029.md#sym-28119)

Комментарий исходника

```
Enable/disable the action durations with the specified time duration in seconds.
```

<a id="sym-28435"></a>

## UMLAdapterAgent::TryResetActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 194 · prototype

```
bool UMLAdapterAgent::TryResetActionDuration()
```

[Разбор связанной реализации](symbols-0029.md#sym-28120)

Комментарий исходника

```
Resets the action duration flag if it has elapsed. Returns false if not reset yet. Used with HasActionDurationElapsed by Manager.
```

<a id="sym-28436"></a>

## UMLAdapterAgent::ShutDownSensorsAndActuators

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent.h, строка 197 · prototype

```
void UMLAdapterAgent::ShutDownSensorsAndActuators()
```

[Разбор связанной реализации](symbols-0029.md#sym-28110)

<a id="sym-28437"></a>

## UMLAdapterAgentElement::UMLAdapterAgentElement

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 24 · prototype

```
UMLAdapterAgentElement::UMLAdapterAgentElement(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28122)

<a id="sym-28438"></a>

## UMLAdapterAgentElement::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 25 · prototype

```
void UMLAdapterAgentElement::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28123)

<a id="sym-28439"></a>

## UMLAdapterAgentElement::GetAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 28 · prototype

```
const UMLAdapterAgent & UMLAdapterAgentElement::GetAgent() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28124)

Комментарий исходника

```
Get the agent this element is attached to.
```

<a id="sym-28440"></a>

## UMLAdapterAgentElement::GetElementID

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 31 · function

```
uint32 UMLAdapterAgentElement::GetElementID() const
```

AST · строки 31–31

```
31 Возвращает ElementID
```

<a id="sym-28441"></a>

## UMLAdapterAgentElement::GetNickname

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 34 · function

```
const FString & UMLAdapterAgentElement::GetNickname() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Nickname
```

<a id="sym-28442"></a>

## UMLAdapterAgentElement::GetAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 37 · prototype

```
AActor * UMLAdapterAgentElement::GetAvatar() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28125)

Комментарий исходника

```
@return The owning agent's avatar.
```

<a id="sym-28443"></a>

## UMLAdapterAgentElement::GetPawnAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 43 · prototype

```
APawn * UMLAdapterAgentElement::GetPawnAvatar() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28126)

Комментарий исходника

```
@return The pawn associated with the owning agent. If owning agent's avatar is a pawn then that gets retrieved,
if not the function will check if it's a controller and if so retrieve its pawn.
```

<a id="sym-28444"></a>

## UMLAdapterAgentElement::GetControllerAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 49 · prototype

```
AController * UMLAdapterAgentElement::GetControllerAvatar() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28127)

Комментарий исходника

```
@return The controller associated with the owning agent. If owning agent's avatar is a controller then that
gets retrieved, if not the function will check if it's a pawn and if so retrieve its controller.
```

<a id="sym-28445"></a>

## UMLAdapterAgentElement::GetPawnAndControllerAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 56 · prototype

```
bool UMLAdapterAgentElement::GetPawnAndControllerAvatar(APawn * & OutPawn,AController * & OutController) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28128)

Комментарий исходника

```
Fetches both the pawn and the controller associated with the current agent.
It's like both calling @see GetPawnAvatar and @see GetControllerAvatar.
@return true if at least one of the fetched pair is non-null.
```

<a id="sym-28446"></a>

## UMLAdapterAgentElement::GetDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 58 · function

```
FString UMLAdapterAgentElement::GetDescription() const
```

AST · строки 58–58

```
58 Возвращает Description
```

<a id="sym-28447"></a>

## UMLAdapterAgentElement::Shutdown

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 64 · function

```
void UMLAdapterAgentElement::Shutdown()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-28448"></a>

## UMLAdapterAgentElement::SetNickname

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 66 · function

```
void UMLAdapterAgentElement::SetNickname(const FString & NewNickname)
```

Выполняет присваивание Nickname из NewNickname. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в Nickname значение NewNickname
```

<a id="sym-28449"></a>

## UMLAdapterAgentElement::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 67 · prototype

```
void UMLAdapterAgentElement::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28129)

<a id="sym-28450"></a>

## UMLAdapterAgentElement::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 68 · function

```
void UMLAdapterAgentElement::OnAvatarSet(AActor * Avatar)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-28451"></a>

## UMLAdapterAgentElement::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 70 · prototype

```
void UMLAdapterAgentElement::UpdateSpaceDef()
```

[Разбор связанной реализации](symbols-0029.md#sym-28130)

<a id="sym-28452"></a>

## UMLAdapterAgentElement::GetSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 71 · function

```
const FMLAdapter::FSpace & UMLAdapterAgentElement::GetSpaceDef() const
```

Границы Ctags · строки 71–71

```
71 Возвращает *SpaceDef
```

<a id="sym-28453"></a>

## UMLAdapterAgentElement::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 74 · prototype

```
void UMLAdapterAgentElement::DescribeSelfToGameplayDebugger(class FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28131)

<a id="sym-28454"></a>

## UMLAdapterAgentElement::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 78 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterAgentElement::ConstructSpaceDef() const
```

Явное объявление · строки 78–78

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-28455"></a>

## FAgentElementSort::operator ()

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 105 · function

```
bool FAgentElementSort::operator ()(const UMLAdapterAgentElement * A,const UMLAdapterAgentElement * B) const
```

AST · строки 105–108

```
107 Возвращает A && (!B || (A->GetElementID() < B->GetElementID()))
```

<a id="sym-28456"></a>

## FAgentElementSort::operator ()

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgentElement.h, строка 109 · function

```
bool FAgentElementSort::operator ()(const UMLAdapterAgentElement & A,const UMLAdapterAgentElement & B) const
```

AST · строки 109–112

```
111 Возвращает (A.GetElementID() < B.GetElementID())
```

<a id="sym-28457"></a>

## UMLAdapterAgent_Inference::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent_Inference.h, строка 23 · prototype

```
void UMLAdapterAgent_Inference::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28132)

Комментарий исходника

```
Tries to load the neural network from the ModelDataPath.
```

<a id="sym-28458"></a>

## UMLAdapterAgent_Inference::Think

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Agents/MLAdapterAgent_Inference.h, строка 26 · prototype

```
void UMLAdapterAgent_Inference::Think(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28133)

Комментарий исходника

```
Process observations from the sensors with the neural network and populate the actuators with data.
```

<a id="sym-28459"></a>

## FGameplayDebuggerCategory_MLAdapter::FGameplayDebuggerCategory_MLAdapter

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 17 · prototype

```
FGameplayDebuggerCategory_MLAdapter::FGameplayDebuggerCategory_MLAdapter()
```

[Разбор связанной реализации](symbols-0029.md#sym-28134)

<a id="sym-28460"></a>

## FGameplayDebuggerCategory_MLAdapter::CollectData

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 19 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-0029.md#sym-28138)

<a id="sym-28461"></a>

## FGameplayDebuggerCategory_MLAdapter::DrawData

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 20 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-0029.md#sym-28139)

<a id="sym-28462"></a>

## FGameplayDebuggerCategory_MLAdapter::MakeInstance

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 22 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_MLAdapter::MakeInstance()
```

[Разбор связанной реализации](symbols-0029.md#sym-28137)

<a id="sym-28463"></a>

## FGameplayDebuggerCategory_MLAdapter::ResetProps

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 25 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::ResetProps()
```

[Разбор связанной реализации](symbols-0029.md#sym-28136)

<a id="sym-28464"></a>

## FGameplayDebuggerCategory_MLAdapter::OnShowNextAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 27 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::OnShowNextAgent()
```

[Разбор связанной реализации](symbols-0029.md#sym-28140)

<a id="sym-28465"></a>

## FGameplayDebuggerCategory_MLAdapter::OnRequestAvatarUpdate

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 28 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::OnRequestAvatarUpdate()
```

[Разбор связанной реализации](symbols-0029.md#sym-28141)

<a id="sym-28466"></a>

## FGameplayDebuggerCategory_MLAdapter::OnSetAvatarAsDebugAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 29 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::OnSetAvatarAsDebugAgent()
```

[Разбор связанной реализации](symbols-0029.md#sym-28142)

<a id="sym-28467"></a>

## FGameplayDebuggerCategory_MLAdapter::OnCurrentSessionChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 31 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::OnCurrentSessionChanged()
```

[Разбор связанной реализации](symbols-0029.md#sym-28143)

<a id="sym-28468"></a>

## FGameplayDebuggerCategory_MLAdapter::OnAgentAvatarChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 32 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::OnAgentAvatarChanged(UMLAdapterAgent & Agent,AActor * OldAvatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28144)

<a id="sym-28469"></a>

## FGameplayDebuggerCategory_MLAdapter::OnBeginAgentRemove

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 33 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::OnBeginAgentRemove(UMLAdapterAgent & Agent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28145)

<a id="sym-28470"></a>

## FGameplayDebuggerCategory_MLAdapter::Init

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Debug/GameplayDebuggerCategory_MLAdapter.h, строка 35 · prototype

```
void FGameplayDebuggerCategory_MLAdapter::Init()
```

[Разбор связанной реализации](symbols-0029.md#sym-28135)

<a id="sym-28471"></a>

## CallOnGameThread

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterAsync.h, строка 10 · function

```
RetType CallOnGameThread(TFunction<RetType ()> InFunction)
```

AST · строки 10–21

```
12 Объявляет — TOptional<RetType> Result;
13 Объявляет — TAtomic<bool> bCompleted(false);
14 Вызывает AsyncTask(ENamedThreads::GameThread, [&Result, &bCompleted, &InFunction] { Result = InFunction(); bCompleted = true; })
19 Цикл с условием — while (!bCompleted)
19   Операция — ;
20 Возвращает MoveTemp(Result.GetValue())
```

<a id="sym-28472"></a>

## CallOnGameThread::__anon45a7055d0102

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterAsync.h, строка 15 · function

```
CallOnGameThread::__anon45a7055d0102
```

Лямбда AST · строки 15–18

```
14 Захват лямбды — [&Result, &bCompleted, &InFunction]
16 Записывает в Result значение InFunction()
17 Записывает в bCompleted значение true
```

<a id="sym-28473"></a>

## CallOnGameThread

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterAsync.h, строка 25 · function

```
void CallOnGameThread(TFunction<void ()> InFunction)
```

Передаёт управление AsyncTask с аргументами ENamedThreads::GameThread, InFunction. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает AsyncTask(ENamedThreads::GameThread, InFunction)
```

<a id="sym-28474"></a>

## FMLAdapterInputHelper::CreateInputMap

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterInputHelper.h, строка 11 · prototype

```
void FMLAdapterInputHelper::CreateInputMap(TArray<TTuple<FKey,FName>> & InterfaceKeys,TMap<FKey,int32> & FKeyToInterfaceKeyMap)
```

[Разбор связанной реализации](symbols-0029.md#sym-28146)

<a id="sym-28475"></a>

## FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterInputHelper.h, строка 13 · prototype

```
TSharedPtr<FMLAdapter::FSpace> FMLAdapterInputHelper::ConstructEnhancedInputSpaceDef(const TArray<UInputAction * > & TrackedActions)
```

[Разбор связанной реализации](symbols-0029.md#sym-28147)

<a id="sym-28476"></a>

## FMLAdapter::StructArrayToJsonString

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterJson.h, строка 12 · function

```
FString FMLAdapter::StructArrayToJsonString(const TArray<StructType> & InStructArray)
```

AST · строки 12–29

```
14 Объявляет — FString OutJsonString = TEXT("[");
15 Объявляет — FString TempArrayString;
16 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < InStructArray.Num(); ArrayIndex++)
18   Если (FJsonObjectConverter::UStructToFormattedJsonObjectString<TCHAR, TPrettyJsonPrintPolicy>(StructType::StaticStruct(), &InStructArray[ArrayIndex], TempArrayString, 0, 0))
20     Если (ArrayIndex != (InStructArray.Num() - 1))
22       Обновляет OutJsonString операцией += с TempArrayString + TEXT(',')
26 Обновляет OutJsonString операцией += с TempArrayString + TEXT("]")
28 Возвращает OutJsonString
```

<a id="sym-28477"></a>

## FMLAdapter::StructToJsonString

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterJson.h, строка 32 · function

```
FString FMLAdapter::StructToJsonString(const StructType & InStruct)
```

AST · строки 32–38

```
34 Объявляет — FString RetString;
35 Вызывает FJsonObjectConverter::UStructToFormattedJsonObjectString<TCHAR, TCondensedJsonPrintPolicy>( StructType::StaticStruct(), &InStruct, RetString, 0, 0)
37 Возвращает RetString
```

<a id="sym-28478"></a>

## FMLAdapter::JsonStringToStruct

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterJson.h, строка 41 · function

```
bool FMLAdapter::JsonStringToStruct(const FString & JsonString,StructType & OutStruct)
```

Возвращает результат FJsonObjectConverter::JsonObjectStringToUStruct с аргументами JsonString, &OutStruct, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FJsonObjectConverter::JsonObjectStringToUStruct(JsonString, &OutStruct, 0, 0)
```

<a id="sym-28479"></a>

## FMLAdapterLibrarian::GatherClasses

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 27 · prototype

```
void FMLAdapterLibrarian::GatherClasses()
```

[Разбор связанной реализации](symbols-0029.md#sym-28150)

Комментарий исходника

```
Register all the base classes and derived classes that inherit from UMLAdapterAgent, UMLAdapterSensor, or
UMLAdapterActuator.
```

<a id="sym-28480"></a>

## FMLAdapterLibrarian::RegisterSensorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 30 · prototype

```
void FMLAdapterLibrarian::RegisterSensorClass(const TSubclassOf<UMLAdapterSensor> & Class)
```

[Разбор связанной реализации](symbols-0029.md#sym-28151)

Комментарий исходника

```
Add the sensor class to the list of known sensors.
```

<a id="sym-28481"></a>

## FMLAdapterLibrarian::RegisterActuatorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 33 · prototype

```
void FMLAdapterLibrarian::RegisterActuatorClass(const TSubclassOf<UMLAdapterActuator> & Class)
```

[Разбор связанной реализации](symbols-0029.md#sym-28152)

Комментарий исходника

```
Add the actuator class to the list of known actuators.
```

<a id="sym-28482"></a>

## FMLAdapterLibrarian::RegisterAgentClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 36 · prototype

```
void FMLAdapterLibrarian::RegisterAgentClass(const TSubclassOf<UMLAdapterAgent> & Class)
```

[Разбор связанной реализации](symbols-0029.md#sym-28153)

Комментарий исходника

```
Add the agent class to the list of known agents.
```

<a id="sym-28483"></a>

## FMLAdapterLibrarian::AddRPCFunctionDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 39 · prototype

```
void FMLAdapterLibrarian::AddRPCFunctionDescription(const FName FunctionName,FString && Description)
```

[Разбор связанной реализации](symbols-0029.md#sym-28154)

Комментарий исходника

```
Add the given description to the mapped entry for the given function name.
```

<a id="sym-28484"></a>

## FMLAdapterLibrarian::GetSensorsClassIterator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 42 · function

```
TMap<uint32,TSubclassOf<UMLAdapterSensor>>::TConstIterator FMLAdapterLibrarian::GetSensorsClassIterator() const
```

Возвращает результат KnownSensorClasses.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает KnownSensorClasses.CreateConstIterator()
```

<a id="sym-28485"></a>

## FMLAdapterLibrarian::GetActuatorsClassIterator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 45 · function

```
TMap<uint32,TSubclassOf<UMLAdapterActuator>>::TConstIterator FMLAdapterLibrarian::GetActuatorsClassIterator() const
```

Возвращает результат KnownActuatorClasses.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает KnownActuatorClasses.CreateConstIterator()
```

<a id="sym-28486"></a>

## FMLAdapterLibrarian::GetAgentsClassIterator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 48 · function

```
TArray<TSubclassOf<UMLAdapterAgent>>::TConstIterator FMLAdapterLibrarian::GetAgentsClassIterator() const
```

Возвращает результат KnownAgentClasses.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает KnownAgentClasses.CreateConstIterator()
```

<a id="sym-28487"></a>

## FMLAdapterLibrarian::GetFunctionDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 56 · prototype

```
bool FMLAdapterLibrarian::GetFunctionDescription(const FName FunctionName,FString & OutDescription) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28155)

Комментарий исходника

```
Gets the function description for the given function name.
@param FunctionName The name of the function whose description we would like to get.
@param OutDescription The description will be returned here if found.
@return True if the description was found. Otherwise false.
```

<a id="sym-28488"></a>

## FMLAdapterLibrarian::GetFunctionDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 64 · prototype

```
bool FMLAdapterLibrarian::GetFunctionDescription(const FString & FunctionName,FString & OutDescription) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28496)

Комментарий исходника

```
Gets the function description for the given function name.
@param FunctionName The name of the function whose description we would like to get.
@param OutDescription The description will be returned here if found.
@return True if the description was found. Otherwise false.
```

<a id="sym-28489"></a>

## FMLAdapterLibrarian::GetFunctionDescriptionsIterator

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 67 · function

```
TMap<FName,FString>::TConstIterator FMLAdapterLibrarian::GetFunctionDescriptionsIterator() const
```

Возвращает результат RPCFunctionDescriptions.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает RPCFunctionDescriptions.CreateConstIterator()
```

<a id="sym-28490"></a>

## FMLAdapterLibrarian::GetSensorDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 75 · prototype

```
bool FMLAdapterLibrarian::GetSensorDescription(const FName SensorName,FString & OutDescription) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28156)

Комментарий исходника

```
Gets the description for the given sensor name.
@param SensorName The name of the sensor whose description we would like to get.
@param OutDescription The description will be returned here if found.
@return True if the description was found. Otherwise false.
```

<a id="sym-28491"></a>

## FMLAdapterLibrarian::GetActuatorDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 83 · prototype

```
bool FMLAdapterLibrarian::GetActuatorDescription(const FName ActuatorName,FString & OutDescription) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28157)

Комментарий исходника

```
Gets the description for the given actuator name.
@param ActuatorName The name of the actuator whose description we would like to get.
@param OutDescription The description will be returned here if found.
@return True if the description was found. Otherwise false.
```

<a id="sym-28492"></a>

## FMLAdapterLibrarian::FindAgentClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 89 · prototype

```
TSubclassOf<UMLAdapterAgent> FMLAdapterLibrarian::FindAgentClass(const FName ClassName) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28158)

Комментарий исходника

```
Find the agent class with the given class name. Can be the full name or the substring after "UMLAdapterAgent_".
Will return UMLAdapterAgent::StaticClass() if not found.
```

<a id="sym-28493"></a>

## FMLAdapterLibrarian::FindSensorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 95 · prototype

```
TSubclassOf<UMLAdapterSensor> FMLAdapterLibrarian::FindSensorClass(const FName ClassName) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28159)

Комментарий исходника

```
Find the sensor class with the given class name. Can be the full name or the substring after "UMLAdapterSensor_".
Will return UMLAdapterSensor::StaticClass() if not found.
```

<a id="sym-28494"></a>

## FMLAdapterLibrarian::FindActuatorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 101 · prototype

```
TSubclassOf<UMLAdapterActuator> FMLAdapterLibrarian::FindActuatorClass(const FName ClassName) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28160)

Комментарий исходника

```
Find the actuator class with the given class name. Can be the full name or the substring after "UMLAdapterActuator_".
Will return UMLAdapterActuator::StaticClass() if not found.
```

<a id="sym-28495"></a>

## FMLAdapterLibrarian::Get

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 104 · prototype

```
const FMLAdapterLibrarian & FMLAdapterLibrarian::Get()
```

[Разбор связанной реализации](symbols-0029.md#sym-28149)

Комментарий исходника

```
Gets the librarian owned by the singleton UMLAdapterManager instance.
```

<a id="sym-28496"></a>

## FMLAdapterLibrarian::GetFunctionDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterLibrarian.h, строка 122 · function

```
bool FMLAdapterLibrarian::GetFunctionDescription(const FString & FunctionName,FString & OutDescription) const
```

AST · строки 122–125

```
124 Возвращает GetFunctionDescription(FName(*FunctionName), OutDescription)
```

<a id="sym-28497"></a>

## IMLAdapterModule::Get

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterModule.h, строка 25 · function

```
IMLAdapterModule & IMLAdapterModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMLAdapterModule>("MLAdapter")
```

<a id="sym-28498"></a>

## IMLAdapterModule::IsAvailable

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterModule.h, строка 35 · function

```
bool IMLAdapterModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded("MLAdapter")
```

<a id="sym-28499"></a>

## FMLAdapterScribe::ToStringVector

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterScribe.h, строка 16 · prototype

```
std::vector<std::string> FMLAdapterScribe::ToStringVector(const TArray<FString> & Array)
```

[Разбор связанной реализации](symbols-0029.md#sym-28165)

<a id="sym-28500"></a>

## FMLAdapterScribe::ToStringVector

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterScribe.h, строка 17 · prototype

```
std::vector<std::string> FMLAdapterScribe::ToStringVector(const TArray<FName> & Array)
```

[Разбор связанной реализации](symbols-0029.md#sym-28166)

<a id="sym-28501"></a>

## FMLAdapterScribe::ListFunctions

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterScribe.h, строка 18 · prototype

```
std::vector<std::string> FMLAdapterScribe::ListFunctions()
```

[Разбор связанной реализации](symbols-0029.md#sym-28167)

<a id="sym-28502"></a>

## FMLAdapterScribe::ListSensorTypes

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterScribe.h, строка 19 · prototype

```
std::map<std::string,uint32> FMLAdapterScribe::ListSensorTypes()
```

[Разбор связанной реализации](symbols-0029.md#sym-28168)

<a id="sym-28503"></a>

## FMLAdapterScribe::ListActuatorTypes

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterScribe.h, строка 20 · prototype

```
std::map<std::string,uint32> FMLAdapterScribe::ListActuatorTypes()
```

[Разбор связанной реализации](symbols-0029.md#sym-28169)

<a id="sym-28504"></a>

## FMLAdapterScribe::GetDescription

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterScribe.h, строка 29 · prototype

```
std::string FMLAdapterScribe::GetDescription(std::string const & ElementName)
```

[Разбор связанной реализации](symbols-0029.md#sym-28170)

Комментарий исходника

```
Gets the description for the given name. Searches the Librarian for registered names in the following order:
1. Functions
2. Sensors
3. Actuators
@return The description if found. Otherwise, returns string literal "Not Found".
```

<a id="sym-28505"></a>

## UMLAdapterSettings::UMLAdapterSettings

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSettings.h, строка 27 · prototype

```
UMLAdapterSettings::UMLAdapterSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28171)

<a id="sym-28506"></a>

## UMLAdapterSettings::PostEditChangeProperty

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSettings.h, строка 29 · prototype

```
void UMLAdapterSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28175)

<a id="sym-28507"></a>

## UMLAdapterSettings::GetManagerClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSettings.h, строка 32 · prototype

```
TSubclassOf<UMLAdapterManager> UMLAdapterSettings::GetManagerClass()
```

[Разбор связанной реализации](symbols-0029.md#sym-28172)

<a id="sym-28508"></a>

## UMLAdapterSettings::GetSessionClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSettings.h, строка 33 · prototype

```
TSubclassOf<UMLAdapterSession> UMLAdapterSettings::GetSessionClass()
```

[Разбор связанной реализации](symbols-0029.md#sym-28173)

<a id="sym-28509"></a>

## UMLAdapterSettings::GetAgentClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSettings.h, строка 34 · prototype

```
TSubclassOf<UMLAdapterAgent> UMLAdapterSettings::GetAgentClass()
```

[Разбор связанной реализации](symbols-0029.md#sym-28174)

<a id="sym-28510"></a>

## UMLAdapterSettings::GetDefaultRPCServerPort

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSettings.h, строка 35 · function

```
uint16 UMLAdapterSettings::GetDefaultRPCServerPort()
```

Возвращает результат GET_CONFIG_VALUE с аргументами DefaultRPCServerPort. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает GET_CONFIG_VALUE(DefaultRPCServerPort)
```

<a id="sym-28511"></a>

## DECLARE_ENUM_TO_STRING

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 19 · prototype

```
DECLARE_ENUM_TO_STRING(EMLAdapterSpaceType)
```

[Одноимённые определения макроса](macros.md#macro-302)

<a id="sym-28512"></a>

## FMLAdapter::FSpace::~FSpace

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 27 · function

```
FMLAdapter::FSpace::~FSpace()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-28513"></a>

## FMLAdapter::FSpace::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 30 · function

```
FString FMLAdapter::FSpace::ToJson() const
```

Возвращает результат TEXT с аргументами "{\"InvalidFSpaceType\": 0}". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("{\"InvalidFSpaceType\": 0}")
```

<a id="sym-28514"></a>

## FMLAdapter::FSpace::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 31 · function

```
int32 FMLAdapter::FSpace::Num() const
```

AST · строки 31–31

```
31 Возвращает 0
```

<a id="sym-28515"></a>

## FMLAdapter::FSpace_Discrete::FSpace_Discrete

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 38 · prototype

```
FMLAdapter::FSpace_Discrete::FSpace_Discrete(uint32 InCount=2)
```

[Разбор связанной реализации](symbols-0029.md#sym-28176)

<a id="sym-28516"></a>

## FMLAdapter::FSpace_Discrete::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 39 · prototype

```
FString FMLAdapter::FSpace_Discrete::ToJson() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28177)

<a id="sym-28517"></a>

## FMLAdapter::FSpace_Discrete::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 40 · function

```
int32 FMLAdapter::FSpace_Discrete::Num() const
```

AST · строки 40–40

```
40 Возвращает Count
```

<a id="sym-28518"></a>

## FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 48 · prototype

```
FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete(uint32 InCount,uint32 InValues=2)
```

[Разбор связанной реализации](symbols-0029.md#sym-28178)

Комментарий исходника

```
simplified constructor creating InCount number of InValues-count options
```

<a id="sym-28519"></a>

## FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 50 · prototype

```
FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete(std::initializer_list<uint32> InOptions)
```

[Разбор связанной реализации](symbols-0029.md#sym-28179)

Комментарий исходника

```
each element in InOptions defines number of possible values for each n-th option
```

<a id="sym-28520"></a>

## FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 51 · prototype

```
FMLAdapter::FSpace_MultiDiscrete::FSpace_MultiDiscrete(const TArray<uint32> & InOptions)
```

[Разбор связанной реализации](symbols-0029.md#sym-28180)

<a id="sym-28521"></a>

## FMLAdapter::FSpace_MultiDiscrete::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 52 · prototype

```
FString FMLAdapter::FSpace_MultiDiscrete::ToJson() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28181)

<a id="sym-28522"></a>

## FMLAdapter::FSpace_MultiDiscrete::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 53 · function

```
int32 FMLAdapter::FSpace_MultiDiscrete::Num() const
```

Возвращает результат Options.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Options.Num()
```

<a id="sym-28523"></a>

## FMLAdapter::FSpace_Box::FSpace_Box

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 62 · prototype

```
FMLAdapter::FSpace_Box::FSpace_Box()
```

[Разбор связанной реализации](symbols-0029.md#sym-28182)

<a id="sym-28524"></a>

## FMLAdapter::FSpace_Box::FSpace_Box

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 63 · prototype

```
FMLAdapter::FSpace_Box::FSpace_Box(std::initializer_list<uint32> InShape,float InLow=-1.f,float InHigh=1.f)
```

[Разбор связанной реализации](symbols-0029.md#sym-28183)

<a id="sym-28525"></a>

## FMLAdapter::FSpace_Box::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 64 · prototype

```
FString FMLAdapter::FSpace_Box::ToJson() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28184)

<a id="sym-28526"></a>

## FMLAdapter::FSpace_Box::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 65 · prototype

```
int32 FMLAdapter::FSpace_Box::Num() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28185)

<a id="sym-28527"></a>

## FMLAdapter::FSpace_Box::Vector3D

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 67 · function

```
TSharedPtr<FSpace> FMLAdapter::FSpace_Box::Vector3D(float Low=-1.f,float High=1.f)
```

AST · строки 67–67

```
67 Возвращает MakeShareable(new FSpace_Box({ 3 }, Low, High))
```

<a id="sym-28528"></a>

## FMLAdapter::FSpace_Box::Vector2D

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 68 · function

```
TSharedPtr<FSpace> FMLAdapter::FSpace_Box::Vector2D(float Low=-1.f,float High=1.f)
```

AST · строки 68–68

```
68 Возвращает MakeShareable(new FSpace_Box({ 2 }, Low, High))
```

<a id="sym-28529"></a>

## FMLAdapter::FSpace_Dummy::FSpace_Dummy

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 74 · function

```
FMLAdapter::FSpace_Dummy::FSpace_Dummy()
```

AST · строки 74–74

```
74 Инициализирует — : FSpace_Box({ 0 })
74 Пустое тело функции.
```

<a id="sym-28530"></a>

## FMLAdapter::FSpace_Dummy::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 75 · function

```
int32 FMLAdapter::FSpace_Dummy::Num() const
```

AST · строки 75–75

```
75 Возвращает 0
```

<a id="sym-28531"></a>

## FMLAdapter::FSpace_Tuple::FSpace_Tuple

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 82 · prototype

```
FMLAdapter::FSpace_Tuple::FSpace_Tuple()
```

[Разбор связанной реализации](symbols-0029.md#sym-28186)

<a id="sym-28532"></a>

## FMLAdapter::FSpace_Tuple::FSpace_Tuple

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 83 · prototype

```
FMLAdapter::FSpace_Tuple::FSpace_Tuple(std::initializer_list<TSharedPtr<FSpace>> InitList)
```

[Разбор связанной реализации](symbols-0029.md#sym-28187)

<a id="sym-28533"></a>

## FMLAdapter::FSpace_Tuple::FSpace_Tuple

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 84 · prototype

```
FMLAdapter::FSpace_Tuple::FSpace_Tuple(TArray<TSharedPtr<FSpace>> & InSubSpaces)
```

[Разбор связанной реализации](symbols-0029.md#sym-28188)

<a id="sym-28534"></a>

## FMLAdapter::FSpace_Tuple::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 85 · prototype

```
FString FMLAdapter::FSpace_Tuple::ToJson() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28189)

<a id="sym-28535"></a>

## FMLAdapter::FSpace_Tuple::Num

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 86 · prototype

```
int32 FMLAdapter::FSpace_Tuple::Num() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28190)

<a id="sym-28536"></a>

## FMLAdapter::FSpaceSerializeGuard::FSpaceSerializeGuard

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 95 · function

```
FMLAdapter::FSpaceSerializeGuard::FSpaceSerializeGuard(const TSharedRef<FMLAdapter::FSpace> & InSpace,FMLAdapterMemoryWriter & InAr,const int InElementSize=sizeof (float))
```

AST · строки 95–97

```
96 Инициализирует — : Space(InSpace), Ar(InAr), Tell(InAr.Tell()), ElementSize(InElementSize)
97 Пустое тело функции.
```

<a id="sym-28537"></a>

## FMLAdapter::FSpaceSerializeGuard::~FSpaceSerializeGuard

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 98 · function

```
FMLAdapter::FSpaceSerializeGuard::~FSpaceSerializeGuard()
```

AST · строки 98–101

```
100 Вызывает ensure(FMath::Abs(Ar.Tell() - Tell) == Space->Num() * ElementSize)
```

<a id="sym-28538"></a>

## FMLAdapterDescription::FromJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 109 · prototype

```
bool FMLAdapterDescription::FromJson(const FString & JsonString,FMLAdapterDescription & OutInstance)
```

[Разбор связанной реализации](symbols-0029.md#sym-28191)

<a id="sym-28539"></a>

## FMLAdapterDescription::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 110 · prototype

```
FString FMLAdapterDescription::ToJson() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28195)

<a id="sym-28540"></a>

## FMLAdapterDescription::Add

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 112 · function

```
FMLAdapterDescription & FMLAdapterDescription::Add(FString Key,FString Element)
```

Границы Ctags · строки 112–112

```
112 Вызывает Data.Add(TPair<FString, FString>(Key, Element))
112 Возвращает (*this)
```

<a id="sym-28541"></a>

## FMLAdapterDescription::Add

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 113 · function

```
FMLAdapterDescription & FMLAdapterDescription::Add(FString Key,const FMLAdapterDescription & Element)
```

Границы Ctags · строки 113–113

```
113 Вызывает Add(Key, Element.ToJson())
113 Возвращает (*this)
```

<a id="sym-28542"></a>

## FMLAdapterDescription::Add

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 114 · function

```
FMLAdapterDescription & FMLAdapterDescription::Add(FString Key,const int Element)
```

Границы Ctags · строки 114–114

```
114 Вызывает Add(Key, FString::FromInt(Element))
114 Возвращает (*this)
```

<a id="sym-28543"></a>

## FMLAdapterDescription::Add

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 115 · function

```
FMLAdapterDescription & FMLAdapterDescription::Add(FString Key,const float Element)
```

Границы Ctags · строки 115–115

```
115 Вызывает Add(Key, FString::SanitizeFloat(Element))
115 Возвращает (*this)
```

<a id="sym-28544"></a>

## FMLAdapterDescription::Add

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 116 · function

```
FMLAdapterDescription & FMLAdapterDescription::Add(const FMLAdapter::FSpace & Space)
```

Границы Ctags · строки 116–116

```
116 Вызывает PrepData.Add(Space.ToJson())
116 Возвращает (*this)
```

<a id="sym-28545"></a>

## FMLAdapterDescription::Reset

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 119 · function

```
void FMLAdapterDescription::Reset()
```

AST · строки 119–119

```
119 Вызывает Data.Reset()
119 Вызывает PrepData.Reset()
```

<a id="sym-28546"></a>

## FMLAdapterDescription::IsEmpty

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 121 · function

```
bool FMLAdapterDescription::IsEmpty() const
```

AST · строки 121–121

```
121 Возвращает (Data.Num() == 0)
```

<a id="sym-28547"></a>

## FMLAdapterSpaceDescription::ToJson

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 132 · prototype

```
FString FMLAdapterSpaceDescription::ToJson() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28196)

<a id="sym-28548"></a>

## FMLAdapterSpaceDescription::Add

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 134 · function

```
FMLAdapterSpaceDescription & FMLAdapterSpaceDescription::Add(FString Key,FMLAdapterDescription && Element)
```

Границы Ctags · строки 134–134

```
134 Вызывает Data.Add(ValuePair(Key, Element))
134 Возвращает (*this)
```

<a id="sym-28549"></a>

## FMLAdapterSpaceDescription::Add

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterSpace.h, строка 135 · function

```
FMLAdapterSpaceDescription & FMLAdapterSpaceDescription::Add(FString Key,FMLAdapterDescription Element)
```

Границы Ctags · строки 135–135

```
135 Вызывает Data.Add(ValuePair(Key, Element))
135 Возвращает (*this)
```

<a id="sym-28550"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterTypes.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMLAdapter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-28551"></a>

## FMLAdapter::NewObject

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterTypes.h, строка 43 · function

```
T * FMLAdapter::NewObject(UObject * Outer)
```

AST · строки 43–48

```
45 Объявляет — T* Object = ::NewObject<T>(Outer);
46 Вызывает Object->SetInternalFlags(EInternalObjectFlags::Async)
47 Возвращает Object
```

<a id="sym-28552"></a>

## FMLAdapter::NewObject

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterTypes.h, строка 51 · function

```
T * FMLAdapter::NewObject(UObject * Outer,UClass * Class,FName Name=NAME_None,EObjectFlags Flags=RF_NoFlags,UObject * Template=nullptr,bool bCopyTransientsFromClassDefaults=false,FObjectInstancingGraph * InInstanceGraph=nullptr)
```

AST · строки 51–56

```
53 Объявляет — T* Object = ::NewObject<T>(Outer, Class, Name, Flags, Template, bCopyTransientsFromClassDefaults, InInstanceGraph);
54 Вызывает Object->SetInternalFlags(EInternalObjectFlags::Async)
55 Возвращает Object
```

<a id="sym-28553"></a>

## FMLAdapter::ActorToController

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterTypes.h, строка 58 · prototype

```
AController * FMLAdapter::ActorToController(AActor & Actor)
```

[Разбор связанной реализации](symbols-0029.md#sym-28198)

<a id="sym-28554"></a>

## FMLAdapterMemoryWriter::FMLAdapterMemoryWriter

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterTypes.h, строка 79 · function

```
FMLAdapterMemoryWriter::FMLAdapterMemoryWriter(TArray<uint8> & InBytes,bool bIsPersistent=false,bool bSetOffset=false,const FName InArchiveName=NAME_None)
```

AST · строки 79–81

```
80 Инициализирует — : FMemoryWriter(InBytes, bIsPersistent, bSetOffset, InArchiveName)
81 Пустое тело функции.
```

<a id="sym-28555"></a>

## FMLAdapterMemoryWriter::msgpack_object

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterTypes.h, строка 85 · function

```
void FMLAdapterMemoryWriter::msgpack_object(MSGPACK_OBJECT * o,clmdep_msgpack::zone & z) const
```

AST · строки 85–89

```
86 Объявляет — std::vector<uint8> vec(Bytes.Num());
87 Вызывает FMemory::Memcpy(vec.data(), Bytes.GetData(), Bytes.Num() * sizeof(uint8))
88 Вызывает clmdep_msgpack::type::make_define_array(vec).msgpack_object(o, z)
```

<a id="sym-28556"></a>

## FMLAdapterMemoryReader::FMLAdapterMemoryReader

Plugins/AI/MLAdapter/Source/MLAdapter/Public/MLAdapterTypes.h, строка 96 · function

```
FMLAdapterMemoryReader::FMLAdapterMemoryReader(const TArray<uint8> & InBytes,bool bIsPersistent=false)
```

AST · строки 96–98

```
97 Инициализирует — : FMemoryReader(InBytes, bIsPersistent)
98 Пустое тело функции.
```

<a id="sym-28557"></a>

## UMLAdapterManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 46 · prototype

```
UMLAdapterManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGenericRPCServerDelegate,FRPCServer &)
```

Явное объявление · строки 46–46

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGenericRPCServerDelegate,FRPCServer &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-28558"></a>

## UMLAdapterManager::DECLARE_MULTICAST_DELEGATE

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 47 · prototype

```
UMLAdapterManager::DECLARE_MULTICAST_DELEGATE(FOnGenericEvent)
```

Явное объявление · строки 47–47

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGenericEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-28559"></a>

## UMLAdapterManager::UMLAdapterManager

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 49 · prototype

```
UMLAdapterManager::UMLAdapterManager(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28203)

<a id="sym-28560"></a>

## UMLAdapterManager::BeginDestroy

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 50 · prototype

```
void UMLAdapterManager::BeginDestroy()
```

[Разбор связанной реализации](symbols-0029.md#sym-28205)

<a id="sym-28561"></a>

## UMLAdapterManager::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 51 · prototype

```
void UMLAdapterManager::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28204)

<a id="sym-28562"></a>

## UMLAdapterManager::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 54 · prototype

```
void UMLAdapterManager::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28215)

Комментарий исходника

```
FTickableGameObject begin
```

<a id="sym-28563"></a>

## UMLAdapterManager::GetStatId

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 55 · prototype

```
TStatId UMLAdapterManager::GetStatId() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28212)

<a id="sym-28564"></a>

## UMLAdapterManager::IsTickableWhenPaused

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 56 · function

```
bool UMLAdapterManager::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-28565"></a>

## UMLAdapterManager::IsTickableInEditor

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 57 · function

```
bool UMLAdapterManager::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-28566"></a>

## UMLAdapterManager::GetTickableTickType

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 58 · prototype

```
ETickableTickType UMLAdapterManager::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28213)

<a id="sym-28567"></a>

## UMLAdapterManager::IsTickable

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 59 · prototype

```
bool UMLAdapterManager::IsTickable() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28214)

<a id="sym-28568"></a>

## UMLAdapterManager::Exec

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 63 · prototype

```
bool UMLAdapterManager::Exec(class UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28232)

Комментарий исходника

```
FExec begin
```

<a id="sym-28569"></a>

## UMLAdapterManager::BindToDelegates

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 67 · prototype

```
void UMLAdapterManager::BindToDelegates()
```

[Разбор связанной реализации](symbols-0029.md#sym-28220)

Комментарий исходника

```
Binds the manager's world, game mode, and editor delegates - called during PostInitProperties.
```

<a id="sym-28570"></a>

## UMLAdapterManager::CleanUpDelegates

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 70 · prototype

```
void UMLAdapterManager::CleanUpDelegates()
```

[Разбор связанной реализации](symbols-0029.md#sym-28221)

Комментарий исходника

```
Cleans up all the manager's delegates - called during BeginDestroy.
```

<a id="sym-28571"></a>

## UMLAdapterManager::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 73 · prototype

```
void UMLAdapterManager::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

[Разбор связанной реализации](symbols-0029.md#sym-28223)

Комментарий исходника

```
Starts the RPC server if the world is a game world
```

<a id="sym-28572"></a>

## UMLAdapterManager::OnWorldCleanup

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 76 · prototype

```
void UMLAdapterManager::OnWorldCleanup(UWorld * World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0029.md#sym-28224)

Комментарий исходника

```
Closes the current session.
```

<a id="sym-28573"></a>

## UMLAdapterManager::OnBeginPIE

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 78 · prototype

```
void UMLAdapterManager::OnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0029.md#sym-28225)

<a id="sym-28574"></a>

## UMLAdapterManager::OnEndPIE

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 79 · prototype

```
void UMLAdapterManager::OnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-0029.md#sym-28226)

<a id="sym-28575"></a>

## UMLAdapterManager::OnGameModeInitialized

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 82 · prototype

```
void UMLAdapterManager::OnGameModeInitialized(AGameModeBase * GameMode)
```

[Разбор связанной реализации](symbols-0029.md#sym-28227)

Комментарий исходника

```
Notifies the session that the game mode has initialized.
```

<a id="sym-28576"></a>

## UMLAdapterManager::OnGameModePostLogin

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 85 · prototype

```
void UMLAdapterManager::OnGameModePostLogin(AGameModeBase * GameMode,APlayerController * NewPlayer)
```

[Разбор связанной реализации](symbols-0029.md#sym-28228)

Комментарий исходника

```
Notifies the session a player has connected.
```

<a id="sym-28577"></a>

## UMLAdapterManager::OnGameModeMatchStateSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 88 · prototype

```
void UMLAdapterManager::OnGameModeMatchStateSet(FName MatchState)
```

[Разбор связанной реализации](symbols-0029.md#sym-28229)

Комментарий исходника

```
@note This might not get called at all if the project's game mode doesn't extend AGameMode.
```

<a id="sym-28578"></a>

## UMLAdapterManager::StartServer

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 94 · prototype

```
void UMLAdapterManager::StartServer(uint16 Port,EMLAdapterServerMode InMode=EMLAdapterServerMode::AutoDetect,uint16 ServerThreads=1)
```

[Разбор связанной реализации](symbols-0029.md#sym-28207)

Комментарий исходника

```
Starts a new RPC server. If a server is already running, it will be shut down before the new instance gets created.
@param ServerThreads best set at the number of external clients that are going to be connecting
```

<a id="sym-28579"></a>

## UMLAdapterManager::StopServer

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 97 · prototype

```
void UMLAdapterManager::StopServer()
```

[Разбор связанной реализации](symbols-0029.md#sym-28206)

Комментарий исходника

```
Stop the RPC server.
```

<a id="sym-28580"></a>

## UMLAdapterManager::IsRunning

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 100 · prototype

```
bool UMLAdapterManager::IsRunning() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28211)

Комментарий исходника

```
True if there is an RPC server currently running.
```

<a id="sym-28581"></a>

## UMLAdapterManager::ConfigureAsServer

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 103 · prototype

```
void UMLAdapterManager::ConfigureAsServer(FRPCServer & Server)
```

[Разбор связанной реализации](symbols-0029.md#sym-28267)

Комментарий исходника

```
"Server" in this context means UnrealEngine game server, not RPC server.
```

<a id="sym-28582"></a>

## UMLAdapterManager::ConfigureAsClient

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 106 · prototype

```
void UMLAdapterManager::ConfigureAsClient(FRPCServer & Server)
```

[Разбор связанной реализации](symbols-0029.md#sym-28242)

Комментарий исходника

```
"Client" in this context means UnrealEngine game client, not RPC client.
```

<a id="sym-28583"></a>

## UMLAdapterManager::ConfigureAsStandalone

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 109 · prototype

```
void UMLAdapterManager::ConfigureAsStandalone(FRPCServer & Server)
```

[Разбор связанной реализации](symbols-0029.md#sym-28208)

Комментарий исходника

```
Essentially calls both the server and client versions.
```

<a id="sym-28584"></a>

## UMLAdapterManager::EnsureAISystemPresence

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 112 · prototype

```
void UMLAdapterManager::EnsureAISystemPresence(UWorld & World)
```

[Разбор связанной реализации](symbols-0029.md#sym-28209)

Комментарий исходника

```
If given World doesn't have an AI system, this call results in creating one.
```

<a id="sym-28585"></a>

## UMLAdapterManager::EnsureNavigationSystemPresence

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 115 · prototype

```
void UMLAdapterManager::EnsureNavigationSystemPresence(UWorld & World)
```

[Разбор связанной реализации](symbols-0029.md#sym-28210)

Комментарий исходника

```
If given World doesn't have a Navigation system instance, this call results in creating one.
```

<a id="sym-28586"></a>

## UMLAdapterManager::CreateNewSession

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 117 · prototype

```
UMLAdapterSession * UMLAdapterManager::CreateNewSession()
```

[Разбор связанной реализации](symbols-0029.md#sym-28216)

<a id="sym-28587"></a>

## UMLAdapterManager::SetSession

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 118 · prototype

```
void UMLAdapterManager::SetSession(UMLAdapterSession * NewSession)
```

[Разбор связанной реализации](symbols-0029.md#sym-28217)

<a id="sym-28588"></a>

## UMLAdapterManager::CloseSession

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 119 · prototype

```
void UMLAdapterManager::CloseSession(UMLAdapterSession & InSession)
```

[Разбор связанной реализации](symbols-0029.md#sym-28218)

<a id="sym-28589"></a>

## UMLAdapterManager::GetSession

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 122 · prototype

```
UMLAdapterSession & UMLAdapterManager::GetSession()
```

[Разбор связанной реализации](symbols-0029.md#sym-28219)

Комментарий исходника

```
Returns the current session. If one doesn't exist, it gets created.
```

<a id="sym-28590"></a>

## UMLAdapterManager::HasSession

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 123 · function

```
bool UMLAdapterManager::HasSession() const
```

AST · строки 123–123

```
123 Возвращает IsValid(Session) && (Session->IsUnreachable() == false)
```

<a id="sym-28591"></a>

## UMLAdapterManager::RegisterSensorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 126 · function

```
void UMLAdapterManager::RegisterSensorClass(const TSubclassOf<UMLAdapterSensor> & Class)
```

Передаёт управление Librarian.RegisterSensorClass с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 126–126

```
126 Вызывает Librarian.RegisterSensorClass(Class)
```

<a id="sym-28592"></a>

## UMLAdapterManager::RegisterActuatorClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 129 · function

```
void UMLAdapterManager::RegisterActuatorClass(const TSubclassOf<UMLAdapterActuator> & Class)
```

Передаёт управление Librarian.RegisterActuatorClass с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает Librarian.RegisterActuatorClass(Class)
```

<a id="sym-28593"></a>

## UMLAdapterManager::RegisterAgentClass

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 132 · function

```
void UMLAdapterManager::RegisterAgentClass(const TSubclassOf<UMLAdapterAgent> & Class)
```

Передаёт управление Librarian.RegisterAgentClass с аргументами Class. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает Librarian.RegisterAgentClass(Class)
```

<a id="sym-28594"></a>

## UMLAdapterManager::ResetWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 134 · prototype

```
void UMLAdapterManager::ResetWorld()
```

[Разбор связанной реализации](symbols-0029.md#sym-28230)

<a id="sym-28595"></a>

## UMLAdapterManager::SetManualWorldTickEnabled

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 135 · prototype

```
void UMLAdapterManager::SetManualWorldTickEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0029.md#sym-28231)

<a id="sym-28596"></a>

## UMLAdapterManager::GetOnAddClientFunctions

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 137 · function

```
FOnGenericRPCServerDelegate & UMLAdapterManager::GetOnAddClientFunctions()
```

Границы Ctags · строки 137–137

```
137 Возвращает OnAddClientFunctions
```

<a id="sym-28597"></a>

## UMLAdapterManager::GetOnAddServerFunctions

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 138 · function

```
FOnGenericRPCServerDelegate & UMLAdapterManager::GetOnAddServerFunctions()
```

Границы Ctags · строки 138–138

```
138 Возвращает OnAddServerFunctions
```

<a id="sym-28598"></a>

## UMLAdapterManager::Get

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 141 · prototype

```
UMLAdapterManager & UMLAdapterManager::Get()
```

[Разбор связанной реализации](symbols-0029.md#sym-28606)

Комментарий исходника

```
Get the current manager instance.
```

<a id="sym-28599"></a>

## UMLAdapterManager::IsReady

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 144 · prototype

```
bool UMLAdapterManager::IsReady()
```

[Разбор связанной реализации](symbols-0029.md#sym-28607)

Комментарий исходника

```
Returns true if the manager instance exists.
```

<a id="sym-28600"></a>

## UMLAdapterManager::GetLibrarian

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 147 · function

```
const FMLAdapterLibrarian & UMLAdapterManager::GetLibrarian() const
```

Границы Ctags · строки 147–147

```
147 Возвращает Librarian
```

<a id="sym-28601"></a>

## UMLAdapterManager::IsWorldRealTime

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 150 · function

```
bool UMLAdapterManager::IsWorldRealTime() const
```

AST · строки 150–150

```
150 Возвращает (bTickWorldManually == false)
```

<a id="sym-28602"></a>

## UMLAdapterManager::GetOnCurrentSessionChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 152 · function

```
FOnGenericEvent & UMLAdapterManager::GetOnCurrentSessionChanged()
```

Границы Ctags · строки 152–152

```
152 Возвращает OnCurrentSessionChanged
```

<a id="sym-28603"></a>

## UMLAdapterManager::AddCommonFunctions

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 156 · prototype

```
void UMLAdapterManager::AddCommonFunctions(FRPCServer & Server)
```

[Разбор связанной реализации](symbols-0029.md#sym-28235)

<a id="sym-28604"></a>

## UMLAdapterManager::ShouldInitForWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 158 · prototype

```
bool UMLAdapterManager::ShouldInitForWorld(const UWorld & World) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28222)

<a id="sym-28605"></a>

## UMLAdapterManager::RecreateManagerInstance

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 206 · prototype

```
void UMLAdapterManager::RecreateManagerInstance()
```

[Разбор связанной реализации](symbols-0029.md#sym-28200)

<a id="sym-28606"></a>

## UMLAdapterManager::Get

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 214 · function

```
UMLAdapterManager & UMLAdapterManager::Get()
```

Границы Ctags · строки 214–219

```
217 Вызывает check(ManagerInstance)
218 Возвращает *ManagerInstance
```

<a id="sym-28607"></a>

## UMLAdapterManager::IsReady

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterManager.h, строка 221 · function

```
bool UMLAdapterManager::IsReady()
```

AST · строки 221–224

```
223 Возвращает (ManagerInstance != nullptr)
```

<a id="sym-28608"></a>

## UMLAdapterNoRPCManager::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Managers/MLAdapterNoRPCManager.h, строка 18 · prototype

```
void UMLAdapterNoRPCManager::OnPostWorldInit(UWorld * World,const UWorld::InitializationValues)
```

[Разбор связанной реализации](symbols-0029.md#sym-28273)

<a id="sym-28609"></a>

## FMLAdapter::VectorToArray

Plugins/AI/MLAdapter/Source/MLAdapter/Public/RPCWrapper/MsgPack.h, строка 43 · function

```
TArray<T> FMLAdapter::VectorToArray(const std::vector<T> InVector)
```

AST · строки 43–46

```
45 Возвращает TArray<T>(InVector.data(), InVector.size())
```

<a id="sym-28610"></a>

## UMLAdapterSensor::UMLAdapterSensor

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 30 · prototype

```
UMLAdapterSensor::UMLAdapterSensor(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28274)

<a id="sym-28611"></a>

## UMLAdapterSensor::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 31 · prototype

```
void UMLAdapterSensor::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28275)

<a id="sym-28612"></a>

## UMLAdapterSensor::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 37 · prototype

```
void UMLAdapterSensor::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28276)

Комментарий исходника

```
Called before actuator's destruction. Can be called as part of new agent config application when old actuator
get destroyed.
```

<a id="sym-28613"></a>

## UMLAdapterSensor::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 39 · prototype

```
void UMLAdapterSensor::OnAvatarSet(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28277)

<a id="sym-28614"></a>

## UMLAdapterSensor::GetAgentID

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 42 · function

```
FMLAdapter::FAgentID UMLAdapterSensor::GetAgentID() const
```

AST · строки 42–42

```
42 Возвращает AgentID
```

<a id="sym-28615"></a>

## UMLAdapterSensor::GetAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 43 · prototype

```
const UMLAdapterAgent & UMLAdapterSensor::GetAgent() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28281)

<a id="sym-28616"></a>

## UMLAdapterSensor::IsConfiguredForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 44 · prototype

```
bool UMLAdapterSensor::IsConfiguredForAgent(const UMLAdapterAgent & Agent) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28279)

<a id="sym-28617"></a>

## UMLAdapterSensor::IsPolling

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 45 · function

```
bool UMLAdapterSensor::IsPolling() const
```

AST · строки 45–45

```
45 Возвращает bIsPolling
```

<a id="sym-28618"></a>

## UMLAdapterSensor::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 48 · prototype

```
bool UMLAdapterSensor::ConfigureForAgent(UMLAdapterAgent & Agent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28280)

Комментарий исходника

```
True if config was successful. Only then will the sensor instance be added to agent's active sensors.
```

<a id="sym-28619"></a>

## UMLAdapterSensor::OnPawnChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 50 · prototype

```
void UMLAdapterSensor::OnPawnChanged(APawn * OldPawn,APawn * NewPawn)
```

[Разбор связанной реализации](symbols-0029.md#sym-28282)

<a id="sym-28620"></a>

## UMLAdapterSensor::Sense

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 53 · prototype

```
void UMLAdapterSensor::Sense(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28278)

Комментарий исходника

```
Called for every sense, regardless of whether it's a polling-type or not.
```

<a id="sym-28621"></a>

## UMLAdapterSensor::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 59 · prototype

```
void UMLAdapterSensor::GetObservations(FMLAdapterMemoryWriter & Ar)
```

Явное объявление · строки 59–59

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-28622"></a>

## UMLAdapterSensor::ClearPawn

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 64 · prototype

```
void UMLAdapterSensor::ClearPawn(APawn & InPawn)
```

[Разбор связанной реализации](symbols-0029.md#sym-28283)

Комментарий исходника

```
Clean up any references to the Pawn or its components.
```

<a id="sym-28623"></a>

## UMLAdapterSensor::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 67 · function

```
void UMLAdapterSensor::SenseImpl(const float DeltaTime)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-28624"></a>

## UMLAdapterSensor::FTicksOrSeconds::FTicksOrSeconds

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor.h, строка 91 · function

```
UMLAdapterSensor::FTicksOrSeconds::FTicksOrSeconds()
```

AST · строки 91–91

```
91 Инициализирует — : Ticks(0)
91 Пустое тело функции.
```

<a id="sym-28625"></a>

## UMLAdapterSensor_AIPerception::FTargetRecord::FTargetRecord

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 41 · function

```
UMLAdapterSensor_AIPerception::FTargetRecord::FTargetRecord()
```

AST · строки 41–41

```
41 Инициализирует — : HeadingRotator(EForceInit::ForceInitToZero), HeadingVector(EForceInit::ForceInitToZero), Distance(0.f), ID(0), HeadingDot(-1.f)
41 Пустое тело функции.
```

<a id="sym-28626"></a>

## UMLAdapterSensor_AIPerception::UMLAdapterSensor_AIPerception

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 44 · prototype

```
UMLAdapterSensor_AIPerception::UMLAdapterSensor_AIPerception(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28284)

<a id="sym-28627"></a>

## UMLAdapterSensor_AIPerception::GetViewPoint

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 46 · prototype

```
void UMLAdapterSensor_AIPerception::GetViewPoint(AActor & Avatar,FVector & POVLocation,FRotator & POVRotation) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28289)

<a id="sym-28628"></a>

## UMLAdapterSensor_AIPerception::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 49 · prototype

```
void UMLAdapterSensor_AIPerception::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28285)

<a id="sym-28629"></a>

## UMLAdapterSensor_AIPerception::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 50 · prototype

```
void UMLAdapterSensor_AIPerception::GetObservations(FMLAdapterMemoryWriter & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28293)

<a id="sym-28630"></a>

## UMLAdapterSensor_AIPerception::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 51 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_AIPerception::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28286)

<a id="sym-28631"></a>

## UMLAdapterSensor_AIPerception::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 52 · prototype

```
void UMLAdapterSensor_AIPerception::UpdateSpaceDef()
```

[Разбор связанной реализации](symbols-0029.md#sym-28287)

<a id="sym-28632"></a>

## UMLAdapterSensor_AIPerception::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 53 · prototype

```
void UMLAdapterSensor_AIPerception::OnAvatarSet(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28288)

<a id="sym-28633"></a>

## UMLAdapterSensor_AIPerception::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 55 · prototype

```
void UMLAdapterSensor_AIPerception::SenseImpl(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28290)

<a id="sym-28634"></a>

## UMLAdapterSensor_AIPerception::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 58 · prototype

```
void UMLAdapterSensor_AIPerception::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28294)

<a id="sym-28635"></a>

## UMLAdapterSensor_AIPerception::Sanify

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 61 · function

```
float UMLAdapterSensor_AIPerception::Sanify(const float DegreeAngles) const
```

AST · строки 61–68

```
63 Возвращает (DegreeAngles < -180.f) ? (DegreeAngles + 360.f) : (DegreeAngles > 180.f) ? (DegreeAngles - 360.f) : DegreeAngles
```

<a id="sym-28636"></a>

## UMLAdapterSensor_AIPerception::Sanify

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_AIPerception.h, строка 69 · function

```
FRotator UMLAdapterSensor_AIPerception::Sanify(const FRotator Rotator) const
```

AST · строки 69–73

```
71 Вызывает ensureMsgf(Rotator.Roll == 0.f, TEXT("UMLAdapterSensor_AIPerception is expected to deal only with 0-roll rotators"))
72 Возвращает FRotator(Sanify(Rotator.Pitch), Sanify(Rotator.Yaw), 0.f)
```

<a id="sym-28637"></a>

## UMLAdapterSensor_Attribute::UMLAdapterSensor_Attribute

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 19 · prototype

```
UMLAdapterSensor_Attribute::UMLAdapterSensor_Attribute(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28295)

<a id="sym-28638"></a>

## UMLAdapterSensor_Attribute::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 21 · prototype

```
bool UMLAdapterSensor_Attribute::ConfigureForAgent(UMLAdapterAgent & Agent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28296)

<a id="sym-28639"></a>

## UMLAdapterSensor_Attribute::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 22 · prototype

```
void UMLAdapterSensor_Attribute::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28297)

<a id="sym-28640"></a>

## UMLAdapterSensor_Attribute::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 25 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Attribute::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28301)

<a id="sym-28641"></a>

## UMLAdapterSensor_Attribute::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 26 · prototype

```
void UMLAdapterSensor_Attribute::UpdateSpaceDef()
```

[Разбор связанной реализации](symbols-0029.md#sym-28302)

<a id="sym-28642"></a>

## UMLAdapterSensor_Attribute::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 27 · prototype

```
void UMLAdapterSensor_Attribute::OnAvatarSet(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28299)

<a id="sym-28643"></a>

## UMLAdapterSensor_Attribute::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 28 · prototype

```
void UMLAdapterSensor_Attribute::SenseImpl(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28298)

<a id="sym-28644"></a>

## UMLAdapterSensor_Attribute::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 29 · prototype

```
void UMLAdapterSensor_Attribute::GetObservations(FMLAdapterMemoryWriter & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28300)

<a id="sym-28645"></a>

## UMLAdapterSensor_Attribute::SetAttributes

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 31 · prototype

```
void UMLAdapterSensor_Attribute::SetAttributes(TArray<FString> & InAttributeNames)
```

[Разбор связанной реализации](symbols-0029.md#sym-28303)

<a id="sym-28646"></a>

## UMLAdapterSensor_Attribute::BindAttributes

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Attribute.h, строка 32 · prototype

```
void UMLAdapterSensor_Attribute::BindAttributes(AActor & Actor)
```

[Разбор связанной реализации](symbols-0029.md#sym-28304)

<a id="sym-28647"></a>

## UMLAdapterSensor_Camera::UMLAdapterSensor_Camera

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 22 · prototype

```
UMLAdapterSensor_Camera::UMLAdapterSensor_Camera(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28305)

<a id="sym-28648"></a>

## UMLAdapterSensor_Camera::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 24 · prototype

```
bool UMLAdapterSensor_Camera::ConfigureForAgent(UMLAdapterAgent & Agent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28306)

<a id="sym-28649"></a>

## UMLAdapterSensor_Camera::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 25 · prototype

```
void UMLAdapterSensor_Camera::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28307)

<a id="sym-28650"></a>

## UMLAdapterSensor_Camera::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 26 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Camera::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28308)

<a id="sym-28651"></a>

## UMLAdapterSensor_Camera::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 27 · prototype

```
void UMLAdapterSensor_Camera::GetObservations(FMLAdapterMemoryWriter & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28313)

<a id="sym-28652"></a>

## UMLAdapterSensor_Camera::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 30 · prototype

```
void UMLAdapterSensor_Camera::SenseImpl(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28310)

<a id="sym-28653"></a>

## UMLAdapterSensor_Camera::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 32 · prototype

```
void UMLAdapterSensor_Camera::OnAvatarSet(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28311)

<a id="sym-28654"></a>

## UMLAdapterSensor_Camera::ClearPawn

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 33 · prototype

```
void UMLAdapterSensor_Camera::ClearPawn(APawn & InPawn)
```

[Разбор связанной реализации](symbols-0029.md#sym-28312)

<a id="sym-28655"></a>

## UMLAdapterSensor_Camera::HandleScreenshotData

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Camera.h, строка 35 · prototype

```
void UMLAdapterSensor_Camera::HandleScreenshotData(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

[Разбор связанной реализации](symbols-0029.md#sym-28309)

<a id="sym-28656"></a>

## UMLAdapterSensor_EnhancedInput::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_EnhancedInput.h, строка 17 · prototype

```
void UMLAdapterSensor_EnhancedInput::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28314)

<a id="sym-28657"></a>

## UMLAdapterSensor_EnhancedInput::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_EnhancedInput.h, строка 18 · prototype

```
void UMLAdapterSensor_EnhancedInput::GetObservations(FMLAdapterMemoryWriter & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28315)

<a id="sym-28658"></a>

## UMLAdapterSensor_EnhancedInput::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_EnhancedInput.h, строка 19 · prototype

```
void UMLAdapterSensor_EnhancedInput::UpdateSpaceDef()
```

[Разбор связанной реализации](symbols-0029.md#sym-28317)

<a id="sym-28659"></a>

## UMLAdapterSensor_EnhancedInput::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_EnhancedInput.h, строка 20 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_EnhancedInput::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28316)

<a id="sym-28660"></a>

## UMLAdapterSensor_EnhancedInput::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_EnhancedInput.h, строка 23 · prototype

```
void UMLAdapterSensor_EnhancedInput::OnAvatarSet(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28318)

Комментарий исходника

```
The Avatar here is expected to be a player-controlled APawn or an APlayerController
```

<a id="sym-28661"></a>

## UMLAdapterSensor_EnhancedInput::OnInputAction

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_EnhancedInput.h, строка 36 · prototype

```
void UMLAdapterSensor_EnhancedInput::OnInputAction(const FInputActionInstance & ActionInstance)
```

[Разбор связанной реализации](symbols-0029.md#sym-28319)

<a id="sym-28662"></a>

## UMLAdapterSensor_Input::UMLAdapterSensor_Input

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 26 · prototype

```
UMLAdapterSensor_Input::UMLAdapterSensor_Input(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28320)

<a id="sym-28663"></a>

## UMLAdapterSensor_Input::OnInputAxis

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 29 · prototype

```
void UMLAdapterSensor_Input::OnInputAxis(FViewport * InViewport,int32 ControllerId,FKey Key,float Delta,float DeltaTime,int32 NumSamples,bool bGamepad)
```

[Разбор связанной реализации](symbols-0029.md#sym-28326)

<a id="sym-28664"></a>

## UMLAdapterSensor_Input::OnInputKey

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 30 · prototype

```
void UMLAdapterSensor_Input::OnInputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0029.md#sym-28327)

<a id="sym-28665"></a>

## UMLAdapterSensor_Input::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 32 · prototype

```
void UMLAdapterSensor_Input::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28321)

<a id="sym-28666"></a>

## UMLAdapterSensor_Input::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 33 · prototype

```
void UMLAdapterSensor_Input::GetObservations(FMLAdapterMemoryWriter & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28322)

<a id="sym-28667"></a>

## UMLAdapterSensor_Input::UpdateSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 34 · prototype

```
void UMLAdapterSensor_Input::UpdateSpaceDef()
```

[Разбор связанной реализации](symbols-0029.md#sym-28324)

<a id="sym-28668"></a>

## UMLAdapterSensor_Input::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 35 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Input::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28323)

<a id="sym-28669"></a>

## UMLAdapterSensor_Input::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Input.h, строка 36 · prototype

```
void UMLAdapterSensor_Input::OnAvatarSet(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28325)

<a id="sym-28670"></a>

## UMLAdapterSensor_Movement::UMLAdapterSensor_Movement

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Movement.h, строка 15 · prototype

```
UMLAdapterSensor_Movement::UMLAdapterSensor_Movement(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28328)

<a id="sym-28671"></a>

## UMLAdapterSensor_Movement::ConfigureForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Movement.h, строка 17 · prototype

```
bool UMLAdapterSensor_Movement::ConfigureForAgent(UMLAdapterAgent & Agent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28329)

<a id="sym-28672"></a>

## UMLAdapterSensor_Movement::Configure

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Movement.h, строка 18 · prototype

```
void UMLAdapterSensor_Movement::Configure(const TMap<FName,FString> & Params)
```

[Разбор связанной реализации](symbols-0029.md#sym-28330)

<a id="sym-28673"></a>

## UMLAdapterSensor_Movement::ConstructSpaceDef

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Movement.h, строка 19 · prototype

```
TSharedPtr<FMLAdapter::FSpace> UMLAdapterSensor_Movement::ConstructSpaceDef() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28334)

<a id="sym-28674"></a>

## UMLAdapterSensor_Movement::OnAvatarSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Movement.h, строка 22 · prototype

```
void UMLAdapterSensor_Movement::OnAvatarSet(AActor * Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28332)

<a id="sym-28675"></a>

## UMLAdapterSensor_Movement::SenseImpl

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Movement.h, строка 23 · prototype

```
void UMLAdapterSensor_Movement::SenseImpl(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28331)

<a id="sym-28676"></a>

## UMLAdapterSensor_Movement::GetObservations

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sensors/MLAdapterSensor_Movement.h, строка 24 · prototype

```
void UMLAdapterSensor_Movement::GetObservations(FMLAdapterMemoryWriter & Ar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28333)

<a id="sym-28677"></a>

## UMLAdapterLocalDataCollectionSession::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterLocalDataCollectionSession.h, строка 21 · prototype

```
void UMLAdapterLocalDataCollectionSession::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28335)

<a id="sym-28678"></a>

## UMLAdapterLocalDataCollectionSession::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterLocalDataCollectionSession.h, строка 23 · prototype

```
void UMLAdapterLocalDataCollectionSession::OnPostWorldInit(UWorld & World)
```

[Разбор связанной реализации](symbols-0029.md#sym-28336)

<a id="sym-28679"></a>

## UMLAdapterLocalDataCollectionSession::OnPawnControllerChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterLocalDataCollectionSession.h, строка 26 · prototype

```
void UMLAdapterLocalDataCollectionSession::OnPawnControllerChanged(APawn * InPawn,AController * InController)
```

[Разбор связанной реализации](symbols-0029.md#sym-28337)

<a id="sym-28680"></a>

## UMLAdapterLocalDataCollectionSession::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterLocalDataCollectionSession.h, строка 28 · prototype

```
void UMLAdapterLocalDataCollectionSession::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28338)

<a id="sym-28681"></a>

## UMLAdapterLocalDataCollectionSession::Close

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterLocalDataCollectionSession.h, строка 30 · prototype

```
void UMLAdapterLocalDataCollectionSession::Close()
```

[Разбор связанной реализации](symbols-0029.md#sym-28339)

<a id="sym-28682"></a>

## UMLAdapterSession::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 42 · prototype

```
UMLAdapterSession::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnAgentAvatarChangedDelegate,UMLAdapterAgent &,AActor *)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAgentAvatarChangedDelegate,UMLAdapterAgent &,AActor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-28683"></a>

## UMLAdapterSession::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 43 · prototype

```
UMLAdapterSession::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBeginAgentRemove,UMLAdapterAgent &)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBeginAgentRemove,UMLAdapterAgent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-28684"></a>

## UMLAdapterSession::GetWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 46 · function

```
UWorld * UMLAdapterSession::GetWorld() const
```

AST · строки 46–46

```
46 Возвращает CachedWorld
```

<a id="sym-28685"></a>

## UMLAdapterSession::PostInitProperties

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 48 · prototype

```
void UMLAdapterSession::PostInitProperties()
```

[Разбор связанной реализации](symbols-0029.md#sym-28340)

<a id="sym-28686"></a>

## UMLAdapterSession::BeginDestroy

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 50 · prototype

```
void UMLAdapterSession::BeginDestroy()
```

[Разбор связанной реализации](symbols-0029.md#sym-28341)

<a id="sym-28687"></a>

## UMLAdapterSession::GetGameInstance

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 54 · function

```
UGameInstance * UMLAdapterSession::GetGameInstance() const
```

AST · строки 54–54

```
54 Возвращает CachedWorld ? CachedWorld->GetGameInstance() : nullptr
```

<a id="sym-28688"></a>

## UMLAdapterSession::SetWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 57 · prototype

```
void UMLAdapterSession::SetWorld(UWorld * NewWorld)
```

[Разбор связанной реализации](symbols-0029.md#sym-28347)

Комментарий исходника

```
Sets the world that this session will use to find avatars for agents
```

<a id="sym-28689"></a>

## UMLAdapterSession::OnActorSpawned

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 60 · prototype

```
void UMLAdapterSession::OnActorSpawned(AActor * InActor)
```

[Разбор связанной реализации](symbols-0029.md#sym-28348)

Комментарий исходника

```
If there are agents waiting for an avatar, then check if a newly spawned actor fits the agent.
```

<a id="sym-28690"></a>

## UMLAdapterSession::OnPostWorldInit

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 62 · prototype

```
void UMLAdapterSession::OnPostWorldInit(UWorld & World)
```

[Разбор связанной реализации](symbols-0029.md#sym-28349)

<a id="sym-28691"></a>

## UMLAdapterSession::OnWorldCleanup

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 63 · prototype

```
void UMLAdapterSession::OnWorldCleanup(UWorld & World,bool bSessionEnded,bool bCleanupResources)
```

[Разбор связанной реализации](symbols-0029.md#sym-28350)

<a id="sym-28692"></a>

## UMLAdapterSession::OnGameModeInitialized

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 64 · prototype

```
void UMLAdapterSession::OnGameModeInitialized(AGameModeBase & GameModeBase)
```

[Разбор связанной реализации](symbols-0029.md#sym-28351)

<a id="sym-28693"></a>

## UMLAdapterSession::OnGameModeMatchStateSet

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 65 · prototype

```
void UMLAdapterSession::OnGameModeMatchStateSet(FName InMatchState)
```

[Разбор связанной реализации](symbols-0029.md#sym-28354)

<a id="sym-28694"></a>

## UMLAdapterSession::OnGameModePostLogin

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 66 · prototype

```
void UMLAdapterSession::OnGameModePostLogin(AGameModeBase * GameMode,APlayerController * NewPlayer)
```

[Разбор связанной реализации](symbols-0029.md#sym-28353)

<a id="sym-28695"></a>

## UMLAdapterSession::Open

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 69 · prototype

```
void UMLAdapterSession::Open()
```

[Разбор связанной реализации](symbols-0029.md#sym-28355)

Комментарий исходника

```
Mark the session as active.
```

<a id="sym-28696"></a>

## UMLAdapterSession::Close

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 72 · prototype

```
void UMLAdapterSession::Close()
```

[Разбор связанной реализации](symbols-0029.md#sym-28356)

Комментарий исходника

```
Mark the session as inactive and cleanup all agents.
```

<a id="sym-28697"></a>

## UMLAdapterSession::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 75 · prototype

```
void UMLAdapterSession::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28357)

Комментарий исходника

```
Call all agents' Sense(), Think(), and Act() methods.
```

<a id="sym-28698"></a>

## UMLAdapterSession::ConfigureAsServer

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 81 · prototype

```
void UMLAdapterSession::ConfigureAsServer()
```

[Разбор связанной реализации](symbols-0029.md#sym-28358)

Комментарий исходника

```
This is where Session can add Authority-side-specific functions by calling
UMLAdapterManager::Get().AddServerFunctionBind
```

<a id="sym-28699"></a>

## UMLAdapterSession::ConfigureAsClient

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 88 · prototype

```
void UMLAdapterSession::ConfigureAsClient()
```

[Разбор связанной реализации](symbols-0029.md#sym-28359)

Комментарий исходника

```
This is where Session can add Client-side-specific functions by calling 
UMLAdapterManager::Get().AddClientFunctionBind. "Client" in this context means UnrealEngine game client, not
RPC client.
```

<a id="sym-28700"></a>

## UMLAdapterSession::ResetWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 91 · prototype

```
void UMLAdapterSession::ResetWorld(FMLAdapter::FAgentID AgentID=FMLAdapter::InvalidAgentID)
```

[Разбор связанной реализации](symbols-0029.md#sym-28360)

Комментарий исходника

```
Using FMLAdapter::InvalidAgentID for AgentID will reset all agents.
```

<a id="sym-28701"></a>

## UMLAdapterSession::IsDone

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 94 · prototype

```
bool UMLAdapterSession::IsDone() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28361)

Комментарий исходника

```
A session is done if the SimulationState == Finished or the game mode's match has ended.
```

<a id="sym-28702"></a>

## UMLAdapterSession::IsReady

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 97 · prototype

```
bool UMLAdapterSession::IsReady() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28362)

Комментарий исходника

```
A session is ready if the SimulationState == InProgress or the game mode's match has started but not ended.
```

<a id="sym-28703"></a>

## UMLAdapterSession::GetTimestamp

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 100 · function

```
float UMLAdapterSession::GetTimestamp() const
```

AST · строки 100–100

```
100 Возвращает LastTimestamp
```

<a id="sym-28704"></a>

## UMLAdapterSession::SetManualWorldTickEnabled

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 103 · prototype

```
void UMLAdapterSession::SetManualWorldTickEnabled(bool bEnable)
```

[Разбор связанной реализации](symbols-0029.md#sym-28342)

Комментарий исходника

```
If true, the world's ticking will be controlled by the remote client.
```

<a id="sym-28705"></a>

## UMLAdapterSession::EnableActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 106 · prototype

```
void UMLAdapterSession::EnableActionDuration(FMLAdapter::FAgentID AgentID,bool bEnable,float DurationSeconds)
```

[Разбор связанной реализации](symbols-0029.md#sym-28343)

Комментарий исходника

```
Enable/disable the action durations with the specified time duration in seconds.
```

<a id="sym-28706"></a>

## UMLAdapterSession::TryResetActionDuration

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 109 · prototype

```
bool UMLAdapterSession::TryResetActionDuration(FMLAdapter::FAgentID AgentID)
```

[Разбор связанной реализации](symbols-0029.md#sym-28344)

Комментарий исходника

```
Resets the action duration flag if it has elapsed. Returns false if not reset yet or the agent is not found. Used with HasActionDurationElapsed by Manager.
```

<a id="sym-28707"></a>

## UMLAdapterSession::GetOnAgentAvatarChanged

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 111 · function

```
FOnAgentAvatarChangedDelegate UMLAdapterSession::GetOnAgentAvatarChanged()
```

AST · строки 111–111

```
111 Возвращает OnAgentAvatarChanged
```

<a id="sym-28708"></a>

## UMLAdapterSession::GetOnBeginAgentRemove

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 112 · function

```
FOnBeginAgentRemove UMLAdapterSession::GetOnBeginAgentRemove()
```

AST · строки 112–112

```
112 Возвращает OnBeginAgentRemove
```

<a id="sym-28709"></a>

## UMLAdapterSession::AddAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 119 · prototype

```
FMLAdapter::FAgentID UMLAdapterSession::AddAgent()
```

[Разбор связанной реализации](symbols-0029.md#sym-28363)

Комментарий исходника

```
Add a default agent as specified in the UMLAdapterSettings.
```

<a id="sym-28710"></a>

## UMLAdapterSession::AddAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 122 · prototype

```
FMLAdapter::FAgentID UMLAdapterSession::AddAgent(const FMLAdapterAgentConfig & InConfig)
```

[Разбор связанной реализации](symbols-0029.md#sym-28364)

Комментарий исходника

```
Add an agent using the specified config.
```

<a id="sym-28711"></a>

## UMLAdapterSession::GetNextAgentID

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 128 · prototype

```
FMLAdapter::FAgentID UMLAdapterSession::GetNextAgentID(FMLAdapter::FAgentID ReferenceAgentID) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28365)

Комментарий исходника

```
@return Next valid agent ID. Note that the return value might be equal to ReferenceAgentID if there's only one
agent. Will be FMLAdapter::InvalidAgentId if no agents registered.
```

<a id="sym-28712"></a>

## UMLAdapterSession::GetAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 131 · prototype

```
UMLAdapterAgent * UMLAdapterSession::GetAgent(FMLAdapter::FAgentID AgentID)
```

[Разбор связанной реализации](symbols-0029.md#sym-28366)

Комментарий исходника

```
Returns the agent corresponding to the given ID. Returns nullptr if the ID is invalid.
```

<a id="sym-28713"></a>

## UMLAdapterSession::RemoveAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 134 · prototype

```
void UMLAdapterSession::RemoveAgent(FMLAdapter::FAgentID AgentID)
```

[Разбор связанной реализации](symbols-0029.md#sym-28367)

Комментарий исходника

```
Remove the agent with the given ID from this session.
```

<a id="sym-28714"></a>

## UMLAdapterSession::IsAgentReady

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 137 · prototype

```
bool UMLAdapterSession::IsAgentReady(FMLAdapter::FAgentID AgentID) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28368)

Комментарий исходника

```
Returns true if the agent with the given ID has a valid avatar assigned.
```

<a id="sym-28715"></a>

## UMLAdapterSession::FindAvatars

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 140 · prototype

```
void UMLAdapterSession::FindAvatars(UWorld & World)
```

[Разбор связанной реализации](symbols-0029.md#sym-28369)

Комментарий исходника

```
Finds avatar in given World for every avatar-less agent in AwaitingAvatar
```

<a id="sym-28716"></a>

## UMLAdapterSession::RemoveAvatars

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 146 · prototype

```
void UMLAdapterSession::RemoveAvatars(UWorld * World)
```

[Разбор связанной реализации](symbols-0029.md#sym-28370)

Комментарий исходника

```
Processes Agents and removes all agent avatars belonging to World. 
If World is null the function will remove all avatars.
```

<a id="sym-28717"></a>

## UMLAdapterSession::RequestAvatarForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 157 · prototype

```
bool UMLAdapterSession::RequestAvatarForAgent(UMLAdapterAgent & Agent,UWorld * InWorld=nullptr,const bool bForceSearch=false)
```

[Разбор связанной реализации](symbols-0029.md#sym-28372)

Комментарий исходника

```
Finds a suitable avatar in InWorld (or CachedWorld, if InWorld is null) 
for given agent, as specified by FMLAdapterAgentConfig.AvatarClass
and confirmed by Agent->IsSuitableAvatar call. If no suitable avatar is 
found this agent will be added to "waiting list" (AwaitingAvatar)
@param bForceSearch if true will ignore whether the Agent is already waiting in 
	AwaitingAvatar and will perform the search right away. Note that the Agent 
	might still end up in AwaitingAvatar if there's no suitable avatars available 
@return True if an avatar has been assigned. False otherwise.
```

<a id="sym-28718"></a>

## UMLAdapterSession::RequestAvatarForAgent

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 160 · prototype

```
bool UMLAdapterSession::RequestAvatarForAgent(FMLAdapter::FAgentID & AgentID,UWorld * InWorld=nullptr)
```

[Разбор связанной реализации](symbols-0029.md#sym-28371)

Комментарий исходника

```
Calls RequestAvatarForAgent(UMLAdapterAgent& Agent, ...) after looking up the agent by its ID.
```

<a id="sym-28719"></a>

## UMLAdapterSession::BindAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 163 · prototype

```
void UMLAdapterSession::BindAvatar(UMLAdapterAgent & Agent,AActor & Avatar)
```

[Разбор связанной реализации](symbols-0029.md#sym-28373)

Комментарий исходника

```
Sets a new avatar on the agent after clearing any existing avatar.
```

<a id="sym-28720"></a>

## UMLAdapterSession::ClearAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 166 · prototype

```
void UMLAdapterSession::ClearAvatar(UMLAdapterAgent & Agent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28374)

Комментарий исходника

```
Remove the existing avatar from the given agent.
```

<a id="sym-28721"></a>

## UMLAdapterSession::GetAgentsCount

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 169 · function

```
int32 UMLAdapterSession::GetAgentsCount() const
```

Возвращает результат Agents.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает Agents.Num()
```

<a id="sym-28722"></a>

## UMLAdapterSession::FindAgentByAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 172 · prototype

```
const UMLAdapterAgent * UMLAdapterSession::FindAgentByAvatar(AActor & Avatar) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28375)

Комментарий исходника

```
Find an agent that is controlling the given avatar if one exists. Returns nullptr if not.
```

<a id="sym-28723"></a>

## UMLAdapterSession::DescribeSelfToGameplayDebugger

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 178 · prototype

```
void UMLAdapterSession::DescribeSelfToGameplayDebugger(class FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28376)

<a id="sym-28724"></a>

## UMLAdapterSession::SetGameMode

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 182 · prototype

```
void UMLAdapterSession::SetGameMode(AGameModeBase * GameModeBase)
```

[Разбор связанной реализации](symbols-0029.md#sym-28352)

<a id="sym-28725"></a>

## UMLAdapterSession::HashAvatar

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 184 · function

```
uint32 UMLAdapterSession::HashAvatar(const AActor & Avatar)
```

Возвращает результат Avatar.GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Avatar.GetUniqueID()
```

<a id="sym-28726"></a>

## UMLAdapterSession::FWorldTicker::FWorldTicker

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 222 · function

```
UMLAdapterSession::FWorldTicker::FWorldTicker(UWorld * InWorld)
```

AST · строки 222–222

```
222 Инициализирует — : CachedWorld(InWorld)
222 Пустое тело функции.
```

<a id="sym-28727"></a>

## UMLAdapterSession::FWorldTicker::~FWorldTicker

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 223 · prototype

```
UMLAdapterSession::FWorldTicker::~FWorldTicker()
```

[Разбор связанной реализации](symbols-0029.md#sym-28346)

<a id="sym-28728"></a>

## UMLAdapterSession::FWorldTicker::Tick

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 224 · prototype

```
void UMLAdapterSession::FWorldTicker::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28345)

<a id="sym-28729"></a>

## UMLAdapterSession::FWorldTicker::GetTickableGameObjectWorld

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 225 · function

```
UWorld * UMLAdapterSession::FWorldTicker::GetTickableGameObjectWorld() const
```

Возвращает результат CachedWorld.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает CachedWorld.Get()
```

<a id="sym-28730"></a>

## UMLAdapterSession::FWorldTicker::GetStatId

Plugins/AI/MLAdapter/Source/MLAdapter/Public/Sessions/MLAdapterSession.h, строка 226 · function

```
TStatId UMLAdapterSession::FWorldTicker::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–226

```
226 Возвращает TStatId()
```

<a id="sym-28731"></a>

## FMockAgentConfig_Actors::FMockAgentConfig_Actors

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/AgentTest.cpp, строка 13 · function

```
FMockAgentConfig_Actors::FMockAgentConfig_Actors()
```

Выполняет присваивание bAutoRequestNewAvatarUponClearingPrev из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 13–16

```
15 Записывает в bAutoRequestNewAvatarUponClearingPrev значение false
```

<a id="sym-28732"></a>

## FMockAgentConfig_OnlyActor::FMockAgentConfig_OnlyActor

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/AgentTest.cpp, строка 21 · function

```
FMockAgentConfig_OnlyActor::FMockAgentConfig_OnlyActor()
```

AST · строки 21–25

```
23 Записывает в bAvatarClassExact значение true
24 Записывает в bAutoRequestNewAvatarUponClearingPrev значение false
```

<a id="sym-28733"></a>

## FMLAdapterTest_AvatarSettingFixture::SetUp

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/AgentTest.cpp, строка 39 · function

```
bool FMLAdapterTest_AvatarSettingFixture::SetUp()
```

AST · строки 39–52

```
41 Объявляет — UWorld& World = GetWorld();
42 Объявляет — UMLAdapterSession* Session = NewObject<UMLAdapterSession>(&World);
43 Вызывает AITEST_NOT_NULL("Session", Session)
44 Вызывает Session->SetWorld(&World)
45 Объявляет — const FMLAdapter::FAgentID AgentID = Session->AddAgent(FMockAgentConfig_Actors());
46 Записывает в Agent значение Session->GetAgent(AgentID)
47 Записывает в Pawn значение World.SpawnActor<APawn>()
48 Записывает в Controller значение World.SpawnActor<AAIController>()
49 Записывает в Actor значение World.SpawnActor<AActor>()
51 Возвращает Agent && Actor && Pawn && Controller
```

<a id="sym-28734"></a>

## FRPCTestBase::TearDown

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 10 · function

```
void FRPCTestBase::TearDown()
```

AST · строки 10–20

```
12 Вызывает UMLAdapterManager::Get().GetOnAddClientFunctions().Remove(BindClientHandle)
13 Вызывает UMLAdapterManager::Get().GetOnAddServerFunctions().Remove(BindServerHandle)
14 Вызывает UMLAdapterManager::Get().StopServer()
16 Операция — delete RPCClient
17 Записывает в RPCClient значение nullptr
19 Вызывает FAITestBase::TearDown()
```

<a id="sym-28735"></a>

## FRPCTest_StartStop::InstantTest

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 28 · function

```
bool FRPCTest_StartStop::InstantTest()
```

AST · строки 28–35

```
30 Вызывает UMLAdapterManager::Get().StartServer(DefaultServerPort, EMLAdapterServerMode::Client)
31 Вызывает AITEST_TRUE("Is server running", UMLAdapterManager::Get().IsRunning())
32 Вызывает UMLAdapterManager::Get().StopServer()
33 Вызывает AITEST_FALSE("Is server stopped", UMLAdapterManager::Get().IsRunning())
34 Возвращает true
```

<a id="sym-28736"></a>

## FRPCTest_BasicBinds::FRPCTest_BasicBinds

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 46 · function

```
FRPCTest_BasicBinds::FRPCTest_BasicBinds()
```

AST · строки 46–47

```
46 Инициализирует — : bClientFooCalled(false), bServerFooCalled(false)
47 Пустое тело функции.
```

<a id="sym-28737"></a>

## FRPCTest_BasicBinds::SetUp

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 49 · function

```
bool FRPCTest_BasicBinds::SetUp()
```

AST · строки 49–54

```
51 Вызывает UMLAdapterManager::Get().StartServer(DefaultServerPort, ServerMode)
52 Записывает в RPCClient значение new rpc::client("127.0.0.1", DefaultServerPort)
53 Возвращает RPCClient != nullptr
```

<a id="sym-28738"></a>

## FRPCTest_BasicBinds::SetUpClientBinds

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 59 · function

```
void FRPCTest_BasicBinds::SetUpClientBinds(FRPCServer & Server)
```

AST · строки 59–66

```
61 Вызывает Server.bind("client_foo", [this]() { bClientFooCalled = true; ++CallCount; })
```

<a id="sym-28739"></a>

## FRPCTest_BasicBinds::SetUpClientBinds::__anon881b68820102

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 62 · function

```
FRPCTest_BasicBinds::SetUpClientBinds::__anon881b68820102()
```

Лямбда AST · строки 62–65

```
61 Захват лямбды — [this]
63 Записывает в bClientFooCalled значение true
64 Операция — ++CallCount
```

<a id="sym-28740"></a>

## FRPCTest_BasicBinds::SetUpServerBinds

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 67 · function

```
void FRPCTest_BasicBinds::SetUpServerBinds(FRPCServer & Server)
```

AST · строки 67–74

```
69 Вызывает Server.bind("server_foo", [this]() { bServerFooCalled = true; ++CallCount; })
```

<a id="sym-28741"></a>

## FRPCTest_BasicBinds::SetUpServerBinds::__anon881b68820202

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 70 · function

```
FRPCTest_BasicBinds::SetUpServerBinds::__anon881b68820202()
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — [this]
71 Записывает в bServerFooCalled значение true
72 Операция — ++CallCount
```

<a id="sym-28742"></a>

## FRPCTest_ClientBinds::SetUp

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 79 · function

```
bool FRPCTest_ClientBinds::SetUp()
```

AST · строки 79–97

```
81 Объявляет — bool bSuccess = false;
82 Вызывает FRPCTest_BasicBinds::SetUp()
86 Защищённый блок — try
88   Вызывает RPCClient->call("client_foo")
89   Вызывает RPCClient->call("server_foo")
91   Обработчик исключения — catch (...)
94     Записывает в bSuccess значение true
96 Возвращает bSuccess
```

<a id="sym-28743"></a>

## FRPCTest_ClientBinds::InstantTest

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 98 · function

```
bool FRPCTest_ClientBinds::InstantTest()
```

AST · строки 98–104

```
100 Вызывает AITEST_TRUE("Only one function should get called", CallCount == 1)
101 Вызывает AITEST_TRUE("Only the client function should get called", bClientFooCalled)
102 Вызывает AITEST_FALSE("The server function should not get called", bServerFooCalled)
103 Возвращает true
```

<a id="sym-28744"></a>

## FRPCTest_ServerBinds::SetUp

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 110 · function

```
bool FRPCTest_ServerBinds::SetUp()
```

AST · строки 110–129

```
112 Объявляет — bool bSuccess = false;
113 Записывает в ServerMode значение EMLAdapterServerMode::Server
114 Вызывает FRPCTest_BasicBinds::SetUp()
118 Защищённый блок — try
120   Вызывает RPCClient->call("server_foo")
121   Вызывает RPCClient->call("client_foo")
123   Обработчик исключения — catch (...)
126     Записывает в bSuccess значение true
128 Возвращает bSuccess
```

<a id="sym-28745"></a>

## FRPCTest_ServerBinds::InstantTest

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCServerTest.cpp, строка 131 · function

```
bool FRPCTest_ServerBinds::InstantTest()
```

AST · строки 131–137

```
133 Вызывает AITEST_TRUE("Only one function should get called", CallCount == 1)
134 Вызывает AITEST_TRUE("Only the server function should get called", bServerFooCalled)
135 Вызывает AITEST_FALSE("The client function should not get called", bClientFooCalled)
136 Возвращает true
```

<a id="sym-28746"></a>

## FRPCTestBase::FRPCTestBase

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCTestBase.h, строка 29 · function

```
FRPCTestBase::FRPCTestBase()
```

AST · строки 29–39

```
31 Записывает в BindClientHandle значение UMLAdapterManager::Get().GetOnAddClientFunctions().AddLambda([this](FRPCServer& Server) { SetUpClientBinds(Server); })
35 Записывает в BindServerHandle значение UMLAdapterManager::Get().GetOnAddServerFunctions().AddLambda([this](FRPCServer& Server) { SetUpServerBinds(Server); })
```

<a id="sym-28747"></a>

## FRPCTestBase::FRPCTestBase::__anon95144f4b0202

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCTestBase.h, строка 32 · function

```
FRPCTestBase::FRPCTestBase::__anon95144f4b0202(FRPCServer& Server)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [this]
33 Вызывает SetUpClientBinds(Server)
```

<a id="sym-28748"></a>

## FRPCTestBase::FRPCTestBase::__anon95144f4b0302

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCTestBase.h, строка 36 · function

```
FRPCTestBase::FRPCTestBase::__anon95144f4b0302(FRPCServer& Server)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [this]
37 Вызывает SetUpServerBinds(Server)
```

<a id="sym-28749"></a>

## FRPCTestBase::SetUpClientBinds

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCTestBase.h, строка 41 · function

```
void FRPCTestBase::SetUpClientBinds(FRPCServer & Server)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-28750"></a>

## FRPCTestBase::SetUpServerBinds

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCTestBase.h, строка 42 · function

```
void FRPCTestBase::SetUpServerBinds(FRPCServer & Server)
```

AST · строки 42–42

```
42 Пустое тело функции.
```

<a id="sym-28751"></a>

## FRPCTestBase::TearDown

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/RPCTestBase.h, строка 44 · prototype

```
void FRPCTestBase::TearDown()
```

[Разбор связанной реализации](symbols-0029.md#sym-28734)

<a id="sym-28752"></a>

## FMLAdapterTest_WithSession::GetWorld

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/SessionTest.cpp, строка 30 · function

```
UWorld & FMLAdapterTest_WithSession::GetWorld() const
```

Границы Ctags · строки 30–35

```
32 Возвращает GameInstance && GameInstance->GetWorld() ? *GameInstance->GetWorld() : FAITestBase::GetWorld()
```

<a id="sym-28753"></a>

## FMLAdapterTest_WithSession::SetUp

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/SessionTest.cpp, строка 37 · function

```
bool FMLAdapterTest_WithSession::SetUp()
```

AST · строки 37–55

```
39 Записывает в Session значение &UMLAdapterManager::Get().GetSession()
41 Записывает в GameInstance значение NewObject<UGameInstance>(GEngine)
42 Вызывает AITEST_NOT_NULL("GameInstance", GameInstance)
43 Вызывает GameInstance->InitializeStandalone()
45 Объявляет — FMLAdapterAgentConfig EmptyConfig;
46 Записывает в AgentID значение Session->AddAgent(EmptyConfig)
47 Записывает в Agent значение Session->GetAgent(AgentID)
49 Объявляет — UWorld& World = GetWorld();
50 Записывает в Actor значение World.SpawnActor<AActor>()
51 Записывает в Pawn значение World.SpawnActor<APawn>()
52 Записывает в Controller значение World.SpawnActor<AAIController>()
54 Возвращает Agent && Actor && Pawn && Controller
```

<a id="sym-28754"></a>

## FMLAdapterTest_WithSession::TearDown

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Private/SessionTest.cpp, строка 57 · function

```
void FMLAdapterTest_WithSession::TearDown()
```

AST · строки 57–64

```
59 Если (Session)
61   Вызывает UMLAdapterManager::Get().CloseSession(*Session)
63 Вызывает FAITestBase::TearDown()
```

<a id="sym-28755"></a>

## IMLAdapterTestSuiteModule::Get

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Public/MLAdapterTestSuiteModule.h, строка 22 · function

```
IMLAdapterTestSuiteModule & IMLAdapterTestSuiteModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IMLAdapterTestSuiteModule>("MLAdapterTestSuiteModule")
```

<a id="sym-28756"></a>

## IMLAdapterTestSuiteModule::IsAvailable

Plugins/AI/MLAdapter/Source/MLAdapterTestSuite/Public/MLAdapterTestSuiteModule.h, строка 32 · function

```
bool IMLAdapterTestSuiteModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded("MLAdapterTestSuiteModule")
```

<a id="sym-28757"></a>

## UMassBehaviorSettings::UMassBehaviorSettings

Plugins/AI/MassAI/Source/MassAIBehavior/MassBehaviorSettings.cpp, строка 12 · function

```
UMassBehaviorSettings::UMassBehaviorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–22

```
13 Инициализирует — : Super(ObjectInitializer)
16 Записывает в MaxActivationsPerLOD[EMassLOD::High] значение 100
17 Записывает в MaxActivationsPerLOD[EMassLOD::Medium] значение 100
18 Записывает в MaxActivationsPerLOD[EMassLOD::Low] значение 100
19 Записывает в MaxActivationsPerLOD[EMassLOD::Off] значение 100
21 Записывает в DynamicStateTreeProcessorClass значение UMassStateTreeProcessor::StaticClass()
```

<a id="sym-28758"></a>

## UE::MassBehavior::ZoneGraph::GetTagName

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Conditions/ZoneGraphTagConditions.cpp, строка 17 · function

```
FText UE::MassBehavior::ZoneGraph::GetTagName(const FZoneGraphTag Tag)
```

AST · строки 17–31

```
19 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
20 Вызывает check(ZoneGraphSettings)
21 Объявляет — TConstArrayView<FZoneGraphTagInfo> TagInfos = ZoneGraphSettings->GetTagInfos();
23 Перебор — for (const FZoneGraphTagInfo& TagInfo : TagInfos)
25   Если (TagInfo.Tag == Tag)
27     Возвращает FText::FromName(TagInfo.Name)
30 Возвращает FText::GetEmpty()
```

<a id="sym-28759"></a>

## UE::MassBehavior::ZoneGraph::GetTagMaskName

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Conditions/ZoneGraphTagConditions.cpp, строка 33 · function

```
FText UE::MassBehavior::ZoneGraph::GetTagMaskName(const FZoneGraphTagMask TagMask)
```

AST · строки 33–62

```
35 Объявляет — const UZoneGraphSettings* ZoneGraphSettings = GetDefault<UZoneGraphSettings>();
36 Вызывает check(ZoneGraphSettings)
37 Объявляет — TConstArrayView<FZoneGraphTagInfo> TagInfos = ZoneGraphSettings->GetTagInfos();
39 Объявляет — TArray<FText> Names;
40 Перебор — for (const FZoneGraphTagInfo& Info : TagInfos)
42   Если (TagMask.Contains(Info.Tag))
44     Если (Info.IsValid())
46       Вызывает Names.Add(FText::FromName(Info.Name))
50 Если (Names.Num() == 0)
52   Возвращает LOCTEXT("EmptyMask", "(Empty)")
55 Если (Names.Num() > 2)
57   Вызывает Names.SetNum(2)
58   Вызывает Names.Add(FText::FromString(TEXT("...")))
61 Возвращает FText::Join(FText::FromString(TEXT(", ")), Names)
```

<a id="sym-28760"></a>

## UE::MassBehavior::ZoneGraph::GetMaskOperatorText

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Conditions/ZoneGraphTagConditions.cpp, строка 64 · function

```
FText UE::MassBehavior::ZoneGraph::GetMaskOperatorText(const EZoneLaneTagMaskComparison Operator)
```

AST · строки 64–78

```
66 Выбор ветви — switch (Operator)
68   Ветка EZoneLaneTagMaskComparison::Any
69     Возвращает LOCTEXT("ContainsAny", "Any")
70   Ветка EZoneLaneTagMaskComparison::All
71     Возвращает LOCTEXT("ContainsAll", "All")
72   Ветка EZoneLaneTagMaskComparison::Not
73     Возвращает LOCTEXT("ContainsNot", "Not")
74   Ветка default
75     Выходит из ближайшего цикла или switch — break;
77 Возвращает FText::FromString(TEXT("??"))
```

<a id="sym-28761"></a>

## FZoneGraphTagFilterCondition::TestCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Conditions/ZoneGraphTagConditions.cpp, строка 89 · function

```
bool FZoneGraphTagFilterCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

AST · строки 89–93

```
91 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
92 Возвращает Filter.Pass(InstanceData.Tags) ^ bInvert
```

<a id="sym-28762"></a>

## FZoneGraphTagMaskCondition::TestCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Conditions/ZoneGraphTagConditions.cpp, строка 100 · function

```
bool FZoneGraphTagMaskCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

AST · строки 100–104

```
102 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
103 Возвращает InstanceData.Left.CompareMasks(InstanceData.Right, Operator) ^ bInvert
```

<a id="sym-28763"></a>

## FZoneGraphTagCondition::TestCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Conditions/ZoneGraphTagConditions.cpp, строка 111 · function

```
bool FZoneGraphTagCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

AST · строки 111–115

```
113 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
114 Возвращает (InstanceData.Left == InstanceData.Right) ^ bInvert
```

<a id="sym-28764"></a>

## FMassComponentHitEvaluator::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Evaluators/MassComponentHitEvaluator.cpp, строка 13 · function

```
bool FMassComponentHitEvaluator::Link(FStateTreeLinker & Linker)
```

AST · строки 13–18

```
15 Вызывает Linker.LinkExternalData(ComponentHitSubsystemHandle)
17 Возвращает true
```

<a id="sym-28765"></a>

## FMassComponentHitEvaluator::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Evaluators/MassComponentHitEvaluator.cpp, строка 20 · function

```
void FMassComponentHitEvaluator::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

Передаёт управление Builder.AddReadOnly с аргументами ComponentHitSubsystemHandle. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Builder.AddReadOnly(ComponentHitSubsystemHandle)
```

<a id="sym-28766"></a>

## FMassComponentHitEvaluator::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Evaluators/MassComponentHitEvaluator.cpp, строка 25 · function

```
void FMassComponentHitEvaluator::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 25–52

```
28 Объявляет — const UMassComponentHitSubsystem& HitSubsystem = Context.GetExternalData(ComponentHitSubsystemHandle);
29 Объявляет — const FMassHitResult* HitResult = HitSubsystem.GetLastHit(static_cast<FMassStateTreeExecutionContext&>(Context).GetEntity());
31 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
34 Записывает в InstanceData.bGotHit значение false
37 Если (HitResult != nullptr)
40   Объявляет — const UWorld* World = Context.GetWorld();
41   Вызывает check(World)
42   Объявляет — const double CurrentTime = World->GetTimeSeconds();
43   Объявляет — const double TimeSinceHit = CurrentTime - HitResult->HitTime;
44   Объявляет — constexpr double HitEventDuration = 0.1;
45   Если (TimeSinceHit < HitEventDuration)
47     Вызывает MASSBEHAVIOR_LOG(VeryVerbose, TEXT("Got hit"))
48     Записывает в InstanceData.bGotHit значение true
49     Записывает в InstanceData.LastHitEntity значение HitResult->OtherEntity
```

<a id="sym-28767"></a>

## FMassZoneGraphAnnotationEvaluator::FMassZoneGraphAnnotationEvaluator

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Evaluators/MassZoneGraphAnnotationEvaluator.cpp, строка 12 · function

```
FMassZoneGraphAnnotationEvaluator::FMassZoneGraphAnnotationEvaluator()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-28768"></a>

## FMassZoneGraphAnnotationEvaluator::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Evaluators/MassZoneGraphAnnotationEvaluator.cpp, строка 16 · function

```
bool FMassZoneGraphAnnotationEvaluator::Link(FStateTreeLinker & Linker)
```

AST · строки 16–21

```
18 Вызывает Linker.LinkExternalData(AnnotationTagsFragmentHandle)
20 Возвращает true
```

<a id="sym-28769"></a>

## FMassZoneGraphAnnotationEvaluator::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Evaluators/MassZoneGraphAnnotationEvaluator.cpp, строка 23 · function

```
void FMassZoneGraphAnnotationEvaluator::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 23–26

```
25 Вызывает Builder.AddReadOnly<FMassZoneGraphAnnotationFragment>()
```

<a id="sym-28770"></a>

## FMassZoneGraphAnnotationEvaluator::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Evaluators/MassZoneGraphAnnotationEvaluator.cpp, строка 28 · function

```
void FMassZoneGraphAnnotationEvaluator::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 28–33

```
30 Объявляет — const FMassZoneGraphAnnotationFragment& AnnotationTagsFragment = Context.GetExternalData(AnnotationTagsFragmentHandle);
31 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
32 Записывает в InstanceData.AnnotationTags значение AnnotationTagsFragment.Tags
```

<a id="sym-28771"></a>

## FMassAIBehaviorModule::StartupModule

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassAIBehaviorModule.cpp, строка 10 · prototype

```
void FMassAIBehaviorModule::StartupModule()
```

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-28772"></a>

## FMassAIBehaviorModule::ShutdownModule

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassAIBehaviorModule.cpp, строка 11 · prototype

```
void FMassAIBehaviorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0029.md#sym-28774)

<a id="sym-28773"></a>

## IMPLEMENT_MODULE

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassAIBehaviorModule.cpp, строка 14 · function

```
IMPLEMENT_MODULE(FMassAIBehaviorModule,MassAIBehavior)
```

Границы Ctags · строки 14–21

```
19 Пустое тело функции.
```

<a id="sym-28774"></a>

## FMassAIBehaviorModule::ShutdownModule

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassAIBehaviorModule.cpp, строка 24 · function

```
void FMassAIBehaviorModule::ShutdownModule()
```

AST · строки 24–28

```
25 Пустое тело функции.
```

<a id="sym-28775"></a>

## DEFINE_LOG_CATEGORY

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassAIBehaviorTypes.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMassBehavior)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-28776"></a>

## UMassComponentHitSubsystem::Initialize

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 32 · function

```
void UMassComponentHitSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 32–60

```
34 Вызывает Super::Initialize(Collection)
35 Вызывает Collection.InitializeDependency<UMassSimulationSubsystem>()
37 Записывает в SignalSubsystem значение Collection.InitializeDependency<UMassSignalSubsystem>()
38 Вызывает checkfSlow(SignalSubsystem != nullptr, TEXT("MassSignalSubsystem is required"))
40 Записывает в AgentSubsystem значение Collection.InitializeDependency<UMassAgentSubsystem>()
41 Вызывает checkfSlow(AgentSubsystem != nullptr, TEXT("MassAgentSubsystem is required"))
43 Вызывает AgentSubsystem->GetOnMassAgentComponentEntityAssociated().AddLambda([this](const UMassAgentComponent& AgentComponent) { if (UCapsuleComponent* CapsuleComponent = AgentComponent.GetOwner()->FindComponentByClass<UCapsuleComponent>()) { RegisterForComponentHit(AgentComponent.GetEntityHandle(), *CapsuleComponent); } })
51 Вызывает AgentSubsystem->GetOnMassAgentComponentEntityDetaching().AddLambda([this](const UMassAgentComponent& AgentComponent) { if (UCapsuleComponent* CapsuleComponent = AgentComponent.GetOwner()->FindComponentByClass<UCapsuleComponent>()) { UnregisterForComponentHit(AgentComponent.GetEntityHandle(), *CapsuleComponent); } })
59 Вызывает OverrideSubsystemTraits<UMassComponentHitSubsystem>(Collection)
```

<a id="sym-28777"></a>

## UMassComponentHitSubsystem::Initialize::__anon0da4ee4f0102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 44 · function

```
UMassComponentHitSubsystem::Initialize::__anon0da4ee4f0102(const UMassAgentComponent& AgentComponent)
```

Лямбда AST · строки 44–49

```
43 Захват лямбды — [this]
45 Если (UCapsuleComponent* CapsuleComponent = AgentComponent.GetOwner()->FindComponentByClass<UCapsuleComponent>())
47   Вызывает RegisterForComponentHit(AgentComponent.GetEntityHandle(), *CapsuleComponent)
```

<a id="sym-28778"></a>

## UMassComponentHitSubsystem::Initialize::__anon0da4ee4f0202

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 52 · function

```
UMassComponentHitSubsystem::Initialize::__anon0da4ee4f0202(const UMassAgentComponent& AgentComponent)
```

Лямбда AST · строки 52–57

```
51 Захват лямбды — [this]
53 Если (UCapsuleComponent* CapsuleComponent = AgentComponent.GetOwner()->FindComponentByClass<UCapsuleComponent>())
55   Вызывает UnregisterForComponentHit(AgentComponent.GetEntityHandle(), *CapsuleComponent)
```

<a id="sym-28779"></a>

## UMassComponentHitSubsystem::Deinitialize

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 62 · function

```
void UMassComponentHitSubsystem::Deinitialize()
```

AST · строки 62–69

```
64 Вызывает checkfSlow(AgentSubsystem != nullptr, TEXT("MassAgentSubsystem must have be set during initialization"))
65 Вызывает AgentSubsystem->GetOnMassAgentComponentEntityAssociated().RemoveAll(this)
66 Вызывает AgentSubsystem->GetOnMassAgentComponentEntityDetaching().RemoveAll(this)
68 Вызывает Super::Deinitialize()
```

<a id="sym-28780"></a>

## UMassComponentHitSubsystem::RegisterForComponentHit

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 71 · function

```
void UMassComponentHitSubsystem::RegisterForComponentHit(const FMassEntityHandle Entity,UCapsuleComponent & CapsuleComponent)
```

AST · строки 71–76

```
73 Вызывает EntityToComponentMap.Add(Entity, &CapsuleComponent)
74 Вызывает ComponentToEntityMap.Add(&CapsuleComponent, Entity)
75 Вызывает CapsuleComponent.OnComponentHit.AddDynamic(this, &UMassComponentHitSubsystem::OnHitCallback)
```

<a id="sym-28781"></a>

## UMassComponentHitSubsystem::UnregisterForComponentHit

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 78 · function

```
void UMassComponentHitSubsystem::UnregisterForComponentHit(const FMassEntityHandle Entity,UCapsuleComponent & CapsuleComponent)
```

AST · строки 78–83

```
80 Вызывает EntityToComponentMap.Remove(Entity)
81 Вызывает ComponentToEntityMap.Remove(&CapsuleComponent)
82 Вызывает CapsuleComponent.OnComponentHit.RemoveAll(this)
```

<a id="sym-28782"></a>

## UMassComponentHitSubsystem::OnHitCallback

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 85 · function

```
void UMassComponentHitSubsystem::OnHitCallback(UPrimitiveComponent * HitComp,AActor * OtherActor,UPrimitiveComponent * OtherComp,FVector NormalImpulse,const FHitResult & Hit)
```

AST · строки 85–125

```
87 Объявляет — const UWorld* World = GetWorld();
88 Вызывает check(World)
89 Объявляет — const FMassEntityHandle Entity = ComponentToEntityMap.FindChecked(HitComp);
90 Объявляет — FMassEntityHandle* OtherEntity = ComponentToEntityMap.Find(OtherComp);
92 Объявляет — bool bProcessHit = (OtherEntity != nullptr && OtherEntity->IsSet());
93 Если (bProcessHit && UE::MassComponentHit::bOnlyProcessHitsFromPlayers)
95   Объявляет — const APawn* HitActorAsPawn = (HitComp != nullptr) ? Cast<APawn>(HitComp->GetOwner()) : nullptr;
96   Объявляет — const APawn* OtherAsPawn = Cast<APawn>(OtherActor);
97   Записывает в bProcessHit значение (HitActorAsPawn != nullptr && HitActorAsPawn->IsPlayerControlled()) || (OtherAsPawn != nullptr && OtherAsPawn->IsPlayerControlled())
100 Объявляет — const double CurrentTime = World->GetTimeSeconds();
103 Объявляет — constexpr double HitResultMergeDuration = 1.;
104 Если (bProcessHit)
106   Объявляет — FMassHitResult* ExistingHitResult = HitResults.Find(Entity);
107   Если (ExistingHitResult)
109     Объявляет — const double TimeSinceLastHit = CurrentTime - ExistingHitResult->LastFilteredHitTime;
110     Если (TimeSinceLastHit < HitResultMergeDuration)
112       Записывает в ExistingHitResult->LastFilteredHitTime значение CurrentTime
113       Записывает в bProcessHit значение false
118 Если (bProcessHit)
120   Вызывает HitResults.Add(Entity, {*OtherEntity, CurrentTime})
122   Вызывает checkfSlow(SignalSubsystem != nullptr, TEXT("MassSignalSubsystem must have be set during initialization"))
123   Вызывает SignalSubsystem->SignalEntity(UE::Mass::Signals::HitReceived, Entity)
```

<a id="sym-28783"></a>

## UMassComponentHitSubsystem::GetLastHit

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 127 · function

```
const FMassHitResult * UMassComponentHitSubsystem::GetLastHit(const FMassEntityHandle Entity) const
```

Возвращает результат HitResults.Find с аргументами Entity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает HitResults.Find(Entity)
```

<a id="sym-28784"></a>

## UMassComponentHitSubsystem::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 132 · function

```
void UMassComponentHitSubsystem::Tick(float DeltaTime)
```

AST · строки 132–149

```
134 Объявляет — const UWorld* World = GetWorld();
135 Вызывает check(World)
137 Объявляет — const double CurrentTime = World->GetTimeSeconds();
138 Объявляет — constexpr double HitResultDecayDuration = 1.;
140 Цикл — for (auto Iter = HitResults.CreateIterator(); Iter; ++Iter)
142   Объявляет — const FMassHitResult& HitResult = Iter.Value();
143   Объявляет — const double ElapsedTime = CurrentTime - HitResult.LastFilteredHitTime;
144   Если (ElapsedTime > HitResultDecayDuration)
146     Вызывает Iter.RemoveCurrent()
```

<a id="sym-28785"></a>

## UMassComponentHitSubsystem::GetStatId

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassComponentHitSubsystem.cpp, строка 151 · function

```
TStatId UMassComponentHitSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UMassComponentHitSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UMassComponentHitSubsystem, STATGROUP_Tickables)
```

<a id="sym-28786"></a>

## FMassLookAtTrajectoryFragment::GetPointAtDistanceExtrapolated

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtFragments.cpp, строка 10 · function

```
FVector FMassLookAtTrajectoryFragment::GetPointAtDistanceExtrapolated(const float DistanceAlongPath) const
```

AST · строки 10–74

```
12 Если (NumPoints == 0)
14   Возвращает FVector::ZeroVector
17 Если (NumPoints == 1)
19   Объявляет — const float ExtrapolatedDistance = DistanceAlongPath - Points[0].DistanceAlongLane.Get();
20   Объявляет — const FMassLookAtTrajectoryPoint& Point = Points[0];
21   Возвращает Point.Position + FVector(Point.Tangent.Get() * ExtrapolatedDistance, 0.0f)
25 Объявляет — const float StartDistance = Points[0].DistanceAlongLane.Get();
26 Если (DistanceAlongPath < StartDistance)
28   Объявляет — const float ExtrapolatedDistance = DistanceAlongPath - StartDistance;
29   Объявляет — const FMassLookAtTrajectoryPoint& Point = Points[0];
30   Возвращает Point.Position + FVector(Point.Tangent.Get() * ExtrapolatedDistance, 0.0f)
33 Объявляет — const int32 LastPointIndex = NumPoints - 1;
34 Объявляет — const float EndDistance = Points[LastPointIndex].DistanceAlongLane.Get();
35 Если (DistanceAlongPath > EndDistance)
37   Объявляет — const float ExtrapolatedDistance = DistanceAlongPath - EndDistance;
38   Объявляет — const FMassLookAtTrajectoryPoint& Point = Points[LastPointIndex];
39   Возвращает Point.Position + FVector(Point.Tangent.Get() * ExtrapolatedDistance, 0.0f)
42 Вызывает check(NumPoints >= 2)
45 Объявляет — int32 SegmentIndex = 0;
46 Цикл с условием — while (SegmentIndex < ((int32)NumPoints - 2))
48   Объявляет — const float SegmentEndDistance = Points[SegmentIndex + 1].DistanceAlongLane.Get();
49   Если (DistanceAlongPath < SegmentEndDistance)
51     Выходит из ближайшего цикла или switch — break;
53   Операция — SegmentIndex++
56 Вызывает check(SegmentIndex >= 0 && SegmentIndex <= (int32)NumPoints - 2)
59 Объявляет — const FMassLookAtTrajectoryPoint& StartPoint = Points[SegmentIndex];
60 Объявляет — const FMassLookAtTrajectoryPoint& EndPoint = Points[SegmentIndex + 1];
62 Объявляет — const float SegStartDistance = StartPoint.DistanceAlongLane.Get();
63 Объявляет — const float SegEndDistance = EndPoint.DistanceAlongLane.Get();
64 Объявляет — const float SegLength = SegEndDistance - SegStartDistance;
65 Объявляет — const float InvSegLength = SegLength > KINDA_SMALL_NUMBER ? 1.0f / SegLength : 0.0f;
66 Объявляет — const float T = FMath::Clamp((DistanceAlongPath - SegStartDistance) * InvSegLength, 0.0f, 1.0f);
69 Объявляет — const FVector::FReal TangentDistance = FVector::Dist(StartPoint.Position, EndPoint.Position) / 3.;
70 Объявляет — const FVector StartControlPoint = StartPoint.Position + StartPoint.Tangent.GetVector() * TangentDistance;
71 Объявляет — const FVector EndControlPoint = EndPoint.Position - EndPoint.Tangent.GetVector() * TangentDistance;
73 Возвращает UE::CubicBezier::Eval(StartPoint.Position, StartControlPoint, EndControlPoint, EndPoint.Position, T)
```

<a id="sym-28787"></a>

## UE::MassBehavior::ClampDirectionToXAxisCone

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 36 · function

```
FVector UE::MassBehavior::ClampDirectionToXAxisCone(const FVector Direction,const float ConeAngle)
```

AST · строки 36–50

```
38 Объявляет — FVector::FReal ConeSin = 0., ConeCos = 0.;
39 Вызывает FMath::SinCos(&ConeSin, &ConeCos, ConeAngle)
41 Объявляет — const FVector::FReal AngleCos = Direction.X;
42 Если (AngleCos < ConeCos)
44   Объявляет — const FVector::FReal DistToRimSq = FMath::Square(Direction.Y) + FMath::Square(Direction.Z);
45   Объявляет — const FVector::FReal InvDistToRim = DistToRimSq > KINDA_SMALL_NUMBER ? (1. / FMath::Sqrt(DistToRimSq)) : 0.;
46   Возвращает FVector(ConeCos, Direction.Y * InvDistToRim * ConeSin, Direction.Z * InvDistToRim * ConeSin)
49 Возвращает Direction
```

<a id="sym-28788"></a>

## UE::MassBehavior::GazeEnvelope

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 52 · function

```
float UE::MassBehavior::GazeEnvelope(const float GazeTime,const float GazeDuration,const EMassLookAtGazeMode Mode)
```

AST · строки 52–80

```
54 Если (GazeDuration < KINDA_SMALL_NUMBER || Mode == EMassLookAtGazeMode::None)
56   Возвращает 0.0f
59 Если (Mode == EMassLookAtGazeMode::Constant)
61   Возвращает 1.0
65 Объявляет — const float SustainTime = GazeDuration * 0.25f;
66 Объявляет — const float DecayTime = GazeDuration * 0.45f;
68 Если (GazeTime < SustainTime)
70   Возвращает 1.0f
72 Если (GazeTime > DecayTime)
74   Возвращает 0.0f
77 Объявляет — const float Duration = FMath::Max(KINDA_SMALL_NUMBER, DecayTime - SustainTime);
78 Объявляет — const float NormTime = FMath::Clamp((GazeTime - SustainTime) / Duration, 0.0f, 1.0f);
79 Возвращает 1.0f - NormTime
```

<a id="sym-28789"></a>

## UMassLookAtProcessor::UMassLookAtProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 88 · function

```
UMassLookAtProcessor::UMassLookAtProcessor()
```

AST · строки 88–94

```
89 Инициализирует — : EntityQuery_Conditional(*this)
91 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
92 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Tasks
93 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::Representation)
```

<a id="sym-28790"></a>

## UMassLookAtProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 96 · function

```
void UMassLookAtProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 96–112

```
98 Вызывает EntityQuery_Conditional.AddRequirement<FMassLookAtFragment>(EMassFragmentAccess::ReadWrite)
99 Вызывает EntityQuery_Conditional.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
100 Вызывает EntityQuery_Conditional.AddRequirement<FMassMoveTargetFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
101 Вызывает EntityQuery_Conditional.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
102 Вызывает EntityQuery_Conditional.AddRequirement<FMassLookAtTrajectoryFragment>(EMassFragmentAccess::ReadWrite, EMassFragmentPresence::Optional)
103 Вызывает EntityQuery_Conditional.AddRequirement<FMassZoneGraphShortPathFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
104 Вызывает EntityQuery_Conditional.AddTagRequirement<FMassMediumLODTag>(EMassFragmentPresence::None)
105 Вызывает EntityQuery_Conditional.AddTagRequirement<FMassLowLODTag>(EMassFragmentPresence::None)
106 Вызывает EntityQuery_Conditional.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
107 Вызывает EntityQuery_Conditional.AddChunkRequirement<FMassVisualizationChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
108 Вызывает EntityQuery_Conditional.SetChunkFilter(&FMassVisualizationChunkFragment::AreAnyEntitiesVisibleInChunk)
109 Вызывает EntityQuery_Conditional.AddSubsystemRequirement<UMassNavigationSubsystem>(EMassFragmentAccess::ReadOnly)
110 Вызывает EntityQuery_Conditional.AddSubsystemRequirement<UMassLookAtSubsystem>(EMassFragmentAccess::ReadOnly)
111 Вызывает EntityQuery_Conditional.AddSubsystemRequirement<UZoneGraphSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-28791"></a>

## UMassLookAtProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 114 · function

```
void UMassLookAtProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 114–236

```
116 Вызывает QUICK_SCOPE_CYCLE_COUNTER(LookAtProcessor_Run)
118 Объявляет — const double CurrentTime = GetWorld()->GetTimeSeconds();
120 Вызывает EntityQuery_Conditional.ForEachEntityChunk(Context, [this, &EntityManager, CurrentTime](FMassExecutionContext& Context) { const UMassNavigationSubsystem& MassNavSystem = Context.GetSubsystemChecked<UMassNavigationSubsystem>(); const UMassLookAtSubsystem& LookAtTargetSystem = Context.GetSubsystemChecked<UMassLookAtSubsystem>(); const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>(); const TArrayView<FMassLookAtFragment> LookAtList = Context.GetMutableFragmentView<FMassLookAtFragment>(); const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>(); const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>(); const TConstArrayView<FMassZoneGraphLaneLocationFragment> ZoneGraphLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>(); const TConstArrayView<FMassZoneGraphShortPathFragment> ShortPathList = Context.GetFragmentView<FMassZoneGraphShortPathFragment>(); const TArrayView<FMassLookAtTrajectoryFragment> LookAtTrajectoryList = Context.GetMutableFragmentView<FMassLookAtTrajectoryFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassLookAtFragment& LookAt = LookAtList[EntityIt]; const FTransformFragment& TransformFragment = TransformList[EntityIt]; const bool bHasLookAtTrajectory = MoveTargetList.Num() > 0 && ZoneGraphLocationList.Num() > 0 && LookAtTrajectoryList.Num() > 0 && ShortPathList.Num() > 0; bool bDisplayDebug = false; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); #if WITH_MASSGAMEPLAY_DEBUG FColor EntityColor = FColor::White; bDisplayDebug = UE::Mass::Debug::IsDebuggingEntity(Entity, &EntityColor); #endif // WITH_MASSGAMEPLAY_DEBUG // Update gaze target when current cycle is finished. if (LookAt.RandomGazeMode != EMassLookAtGazeMode::None) { const double TimeSinceUpdate = CurrentTime - LookAt.GazeStartTime; if (TimeSinceUpdate >= LookAt.GazeDuration) { FindNewGazeTarget(MassNavSystem, LookAtTargetSystem, EntityManager, CurrentTime, TransformFragment.GetTransform(), Entity, LookAt); } } // Update specific look at mode. LookAt.Direction = FVector::ForwardVector; LookAt.MainTargetLocation = FVector::ZeroVector; switch (LookAt.LookAtMode) { case EMassLookAtMode::LookForward: // Empty, forward set already above. break; case EMassLookAtMode::LookAlongPath: if (bHasLookAtTrajectory) { const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt]; const FMassZoneGraphLaneLocationFragment& ZoneGraphLocation = ZoneGraphLocationList[EntityIt]; FMassLookAtTrajectoryFragment& LookAtTrajectory = LookAtTrajectoryList[EntityIt]; if (MoveTarget.GetCurrentActionID() != LookAt.LastSeenActionID) { const FMassZoneGraphLaneLocationFragment& LaneLocation = ZoneGraphLocationList[EntityIt]; const FMassZoneGraphShortPathFragment& ShortPath = ShortPathList[EntityIt]; BuildTrajectory(ZoneGraphSubsystem, LaneLocation, ShortPath, Entity, bDisplayDebug, LookAtTrajectory); LookAt.LastSeenActionID = MoveTarget.GetCurrentActionID(); } UpdateLookAtTrajectory(TransformFragment.GetTransform(), ZoneGraphLocation, LookAtTrajectory, bDisplayDebug, LookAt); } break; case EMassLookAtMode::LookAtEntity: UpdateLookAtTrackedEntity(EntityManager, TransformFragment.GetTransform(), bDisplayDebug, LookAt); break; default: break; } // Apply gaze if (LookAt.RandomGazeMode != EMassLookAtGazeMode::None) { const float TimeSinceUpdate = FloatCastChecked<float>(CurrentTime - LookAt.GazeStartTime, /* Precision */ 1./64.); const float GazeStrength = UE::MassBehavior::GazeEnvelope(TimeSinceUpdate, LookAt.GazeDuration, LookAt.RandomGazeMode); if (GazeStrength > KINDA_SMALL_NUMBER) { const bool bHasTarget = UpdateGazeTrackedEntity(EntityManager, TransformFragment.GetTransform(), bDisplayDebug, LookAt); if (bHasTarget) { // Treat target gaze as absolute direction. LookAt.Direction = FMath::Lerp(LookAt.Direction, LookAt.GazeDirection, GazeStrength).GetSafeNormal(); } else { // Treat random offset as relative direction. const FQuat GazeRotation = FQuat::FindBetweenNormals(FVector::ForwardVector, FMath::Lerp(FVector::ForwardVector, LookAt.GazeDirection, GazeStrength).GetSafeNormal()); LookAt.Direction = GazeRotation.RotateVector(LookAt.Direction); } } } // Clamp LookAt.Direction = UE::MassBehavior::ClampDirectionToXAxisCone(LookAt.Direction, FMath::DegreesToRadians(AngleThresholdInDegrees)); #if WITH_MASSGAMEPLAY_DEBUG if (bDisplayDebug) { const FVector Origin = TransformFragment.GetTransform().GetLocation() + FVector(0.f,0.f,DebugZOffset); const FVector Dest = Origin + 100.f*TransformFragment.GetTransform().TransformVector(LookAt.Direction); UE_VLOG_ARROW(this, LogMassBehavior, Display, Origin, Dest, EntityColor, TEXT("")); } #endif // WITH_MASSGAMEPLAY_DEBUG } })
```

<a id="sym-28792"></a>

## UMassLookAtProcessor::Execute::__anon5c7ded050102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 121 · function

```
UMassLookAtProcessor::Execute::__anon5c7ded050102(FMassExecutionContext& Context)
```

Лямбда AST · строки 121–235

```
120 Захват лямбды — [this, &EntityManager, CurrentTime]
122 Объявляет — const UMassNavigationSubsystem& MassNavSystem = Context.GetSubsystemChecked<UMassNavigationSubsystem>();
123 Объявляет — const UMassLookAtSubsystem& LookAtTargetSystem = Context.GetSubsystemChecked<UMassLookAtSubsystem>();
124 Объявляет — const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetSubsystemChecked<UZoneGraphSubsystem>();
126 Объявляет — const TArrayView<FMassLookAtFragment> LookAtList = Context.GetMutableFragmentView<FMassLookAtFragment>();
127 Объявляет — const TConstArrayView<FTransformFragment> TransformList = Context.GetFragmentView<FTransformFragment>();
128 Объявляет — const TConstArrayView<FMassMoveTargetFragment> MoveTargetList = Context.GetFragmentView<FMassMoveTargetFragment>();
129 Объявляет — const TConstArrayView<FMassZoneGraphLaneLocationFragment> ZoneGraphLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>();
130 Объявляет — const TConstArrayView<FMassZoneGraphShortPathFragment> ShortPathList = Context.GetFragmentView<FMassZoneGraphShortPathFragment>();
131 Объявляет — const TArrayView<FMassLookAtTrajectoryFragment> LookAtTrajectoryList = Context.GetMutableFragmentView<FMassLookAtTrajectoryFragment>();
133 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
135   Объявляет — FMassLookAtFragment& LookAt = LookAtList[EntityIt];
136   Объявляет — const FTransformFragment& TransformFragment = TransformList[EntityIt];
138   Объявляет — const bool bHasLookAtTrajectory = MoveTargetList.Num() > 0 && ZoneGraphLocationList.Num() > 0 && LookAtTrajectoryList.Num() > 0 && ShortPathList.Num() > 0;
144   Объявляет — bool bDisplayDebug = false;
145   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
146   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
147     Объявляет — FColor EntityColor = FColor::White;
148     Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(Entity, &EntityColor)
152   Если (LookAt.RandomGazeMode != EMassLookAtGazeMode::None)
154     Объявляет — const double TimeSinceUpdate = CurrentTime - LookAt.GazeStartTime;
155     Если (TimeSinceUpdate >= LookAt.GazeDuration)
157       Вызывает FindNewGazeTarget(MassNavSystem, LookAtTargetSystem, EntityManager, CurrentTime, TransformFragment.GetTransform(), Entity, LookAt)
162   Записывает в LookAt.Direction значение FVector::ForwardVector
163   Записывает в LookAt.MainTargetLocation значение FVector::ZeroVector
165   Выбор ветви — switch (LookAt.LookAtMode)
167     Ветка EMassLookAtMode::LookForward
169       Выходит из ближайшего цикла или switch — break;
171     Ветка EMassLookAtMode::LookAlongPath
172       Если (bHasLookAtTrajectory)
174         Объявляет — const FMassMoveTargetFragment& MoveTarget = MoveTargetList[EntityIt];
175         Объявляет — const FMassZoneGraphLaneLocationFragment& ZoneGraphLocation = ZoneGraphLocationList[EntityIt];
176         Объявляет — FMassLookAtTrajectoryFragment& LookAtTrajectory = LookAtTrajectoryList[EntityIt];
178         Если (MoveTarget.GetCurrentActionID() != LookAt.LastSeenActionID)
180           Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = ZoneGraphLocationList[EntityIt];
181           Объявляет — const FMassZoneGraphShortPathFragment& ShortPath = ShortPathList[EntityIt];
183           Вызывает BuildTrajectory(ZoneGraphSubsystem, LaneLocation, ShortPath, Entity, bDisplayDebug, LookAtTrajectory)
184           Записывает в LookAt.LastSeenActionID значение MoveTarget.GetCurrentActionID()
187         Вызывает UpdateLookAtTrajectory(TransformFragment.GetTransform(), ZoneGraphLocation, LookAtTrajectory, bDisplayDebug, LookAt)
189       Выходит из ближайшего цикла или switch — break;
191     Ветка EMassLookAtMode::LookAtEntity
192       Вызывает UpdateLookAtTrackedEntity(EntityManager, TransformFragment.GetTransform(), bDisplayDebug, LookAt)
193       Выходит из ближайшего цикла или switch — break;
195     Ветка default
196       Выходит из ближайшего цикла или switch — break;
200   Если (LookAt.RandomGazeMode != EMassLookAtGazeMode::None)
202     Объявляет — const float TimeSinceUpdate = FloatCastChecked<float>(CurrentTime - LookAt.GazeStartTime, /* Precision */ 1./64.);
203     Объявляет — const float GazeStrength = UE::MassBehavior::GazeEnvelope(TimeSinceUpdate, LookAt.GazeDuration, LookAt.RandomGazeMode);
205     Если (GazeStrength > KINDA_SMALL_NUMBER)
207       Объявляет — const bool bHasTarget = UpdateGazeTrackedEntity(EntityManager, TransformFragment.GetTransform(), bDisplayDebug, LookAt);
209       Если (bHasTarget)
212         Записывает в LookAt.Direction значение FMath::Lerp(LookAt.Direction, LookAt.GazeDirection, GazeStrength).GetSafeNormal()
214       Иначе
217         Объявляет — const FQuat GazeRotation = FQuat::FindBetweenNormals(FVector::ForwardVector, FMath::Lerp(FVector::ForwardVector, LookAt.GazeDirection, GazeStrength).GetSafeNormal());
218         Записывает в LookAt.Direction значение GazeRotation.RotateVector(LookAt.Direction)
224   Записывает в LookAt.Direction значение UE::MassBehavior::ClampDirectionToXAxisCone(LookAt.Direction, FMath::DegreesToRadians(AngleThresholdInDegrees))
226   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
227     Если (bDisplayDebug)
229       Объявляет — const FVector Origin = TransformFragment.GetTransform().GetLocation() + FVector(0.f,0.f,DebugZOffset);
230       Объявляет — const FVector Dest = Origin + 100.f*TransformFragment.GetTransform().TransformVector(LookAt.Direction);
231       Вызывает UE_VLOG_ARROW(this, LogMassBehavior, Display, Origin, Dest, EntityColor, TEXT(""))
```

<a id="sym-28793"></a>

## UMassLookAtProcessor::FindNewGazeTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 238 · function

```
void UMassLookAtProcessor::FindNewGazeTarget(const UMassNavigationSubsystem & MassNavSystem,const UMassLookAtSubsystem & LookAtSystem,const FMassEntityManager & EntityManager,const double CurrentTime,const FTransform & Transform,const FMassEntityHandle Entity,FMassLookAtFragment & LookAt) const
```

AST · строки 238–371

```
246 Объявляет — const FMassEntityHandle LastTrackedEntity = LookAt.GazeTrackedEntity;
248 Вызывает LookAt.GazeTrackedEntity.Reset()
249 Записывает в LookAt.GazeDirection значение FVector::ForwardVector
250 Записывает в LookAt.GazeTargetLocation значение FVector::ZeroVector
253 Объявляет — bool bTargetFound = false;
254 Если (LookAt.bRandomGazeEntities)
256   Объявляет — const float CosAngleThreshold = FMath::Cos(FMath::DegreesToRadians(AngleThresholdInDegrees));
257   Объявляет — const FVector Extent(QueryExtent, QueryExtent, QueryExtent);
258   Объявляет — const FVector QueryOrigin = Transform.TransformPosition(FVector(0.5f*QueryExtent, 0.f, 0.f));
259   Объявляет — const FBox QueryBox = FBox(QueryOrigin - 0.5f*Extent, QueryOrigin + 0.5f*Extent);
262   Объявляет — TArray<UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType, TInlineAllocator<UE::Mass::LookAt::HashGridResultsSoftLimit>> NearbyEntities;
263   Если (LookAtSystem.Query(QueryBox, NearbyEntities))
265     Вызывает NearbyEntities.Sort([] (const UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType& A, const UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType& B) { return A.Priority < B.Priority; })
271     Объявляет — TOptional<uint8> LastPriority;
272     Объявляет — TArray<int32, TInlineAllocator<UE::Mass::LookAt::HashGridResultsSoftLimit>> SpanIndices;
273     Цикл — for (int32 ItemIndex = 0; ItemIndex < NearbyEntities.Num(); ItemIndex++)
275       Объявляет — const UE::Mass::LookAt::FTargetHashGridItem& Item = NearbyEntities[ItemIndex];
276       Если (!LastPriority.IsSet() || Item.Priority != LastPriority.GetValue())
278         Записывает в LastPriority значение Item.Priority
279         Вызывает SpanIndices.Add(ItemIndex)
285     Цикл — for (int32 SpanIndex = 0; SpanIndex < SpanIndices.Num(); SpanIndex++)
287       Объявляет — const int32 FirstItemIndex = SpanIndices[SpanIndex];
288       Объявляет — const int32 NextSpanItemIndex = SpanIndex + 1 < SpanIndices.Num() ? SpanIndices[SpanIndex + 1] : NearbyEntities.Num();
289       Объявляет — const int32 NumItems = NextSpanItemIndex - FirstItemIndex;
290       Вызывает Algo::RandomShuffle(MakeArrayView(&NearbyEntities[FirstItemIndex], NumItems))
293     Объявляет — const FVector Location = Transform.GetLocation();
294     Перебор — for (const UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType& Item : NearbyEntities)
296       Объявляет — FMassEntityHandle CandidateEntity = Item.TargetEntity;
299       Если (!EntityManager.IsEntityValid(CandidateEntity))
301         Вызывает UE_LOGF(LogMassBehavior, VeryVerbose, "Nearby entity is invalid, skipped.")
302         Переходит к следующей итерации — continue;
306       Если (CandidateEntity == Entity)
308         Переходит к следующей итерации — continue;
312       Если (CandidateEntity == LastTrackedEntity)
314         Переходит к следующей итерации — continue;
318       Объявляет — const FTransformFragment& TargetTransform = EntityManager.GetFragmentDataChecked<FTransformFragment>(CandidateEntity);
319       Объявляет — const FMassLookAtTargetFragment& TargetFragment = EntityManager.GetFragmentDataChecked<FMassLookAtTargetFragment>(CandidateEntity);
321       Объявляет — const FVector TargetLocation = TargetTransform.GetTransform().TransformPosition(TargetFragment.Offset);
322       Если (!QueryBox.IsInside(TargetLocation))
324         Переходит к следующей итерации — continue;
327       Объявляет — FVector Direction = (TargetLocation - Location).GetSafeNormal();
328       Записывает в Direction значение Transform.InverseTransformVector(Direction)
330       Объявляет — const bool bIsTargetInView = FVector::DotProduct(FVector::ForwardVector, Direction) > CosAngleThreshold;
331       Если (bIsTargetInView)
333         Записывает в LookAt.GazeDirection значение Direction
334         Записывает в LookAt.GazeTrackedEntity значение CandidateEntity
335         Записывает в LookAt.GazeTargetLocation значение TargetLocation
336         Записывает в bTargetFound значение true
337         Выходит из ближайшего цикла или switch — break;
341       Если (const FMassVelocityFragment* Velocity = EntityManager.GetFragmentDataPtr<FMassVelocityFragment>(CandidateEntity))
343         Объявляет — const FVector MoveDirection = Transform.InverseTransformVector(Velocity->Value.GetSafeNormal());
346         Объявляет — const bool bIsTargetMovingTowards = FVector::DotProduct(MoveDirection, -Direction) > CosAngleThreshold;
347         Если (bIsTargetMovingTowards)
349           Записывает в LookAt.GazeDirection значение Direction
350           Записывает в LookAt.GazeTrackedEntity значение CandidateEntity
351           Записывает в LookAt.GazeTargetLocation значение TargetLocation
352           Записывает в bTargetFound значение true
353           Выходит из ближайшего цикла или switch — break;
361 Если (!bTargetFound)
363   Объявляет — const FRotator Rot(FMath::FRandRange(-(float)LookAt.RandomGazePitchVariation, (float)LookAt.RandomGazePitchVariation),FMath::FRandRange(-(float)LookAt.RandomGazeYawVariation, (float)LookAt.RandomGazeYawVariation), 0.f);
364   Записывает в LookAt.GazeDirection значение UE::MassBehavior::ClampDirectionToXAxisCone(Rot.Vector(), FMath::DegreesToRadians(AngleThresholdInDegrees))
365   Записывает в LookAt.GazeTargetLocation значение FVector::ZeroVector
369 Записывает в LookAt.GazeStartTime значение CurrentTime
370 Записывает в LookAt.GazeDuration значение FMath::FRandRange(FMath::Max(Duration - DurationVariation, 0.f), Duration + DurationVariation)
```

<a id="sym-28794"></a>

## UMassLookAtProcessor::FindNewGazeTarget::__anon5c7ded050202

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 267 · function

```
UMassLookAtProcessor::FindNewGazeTarget::__anon5c7ded050202(const UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType& A, const UE::Mass::LookAt::FTargetHashGrid2D::ItemIDType& B)
```

Лямбда AST · строки 267–269

```
265 Захват лямбды — []
268 Возвращает A.Priority < B.Priority
```

<a id="sym-28795"></a>

## UMassLookAtProcessor::UpdateLookAtTrajectory

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 373 · function

```
void UMassLookAtProcessor::UpdateLookAtTrajectory(const FTransform & Transform,const FMassZoneGraphLaneLocationFragment & ZoneGraphLocation,const FMassLookAtTrajectoryFragment & LookAtTrajectory,const bool bDisplayDebug,FMassLookAtFragment & LookAt) const
```

AST · строки 373–397

```
376 Если (LookAtTrajectory.NumPoints > 0 && LookAtTrajectory.LaneHandle == ZoneGraphLocation.LaneHandle)
379   Объявляет — const float LookAheadDistanceAlongPath = ZoneGraphLocation.DistanceAlongLane + UE::MassBehavior::Tweakables::TrajectoryLookAhead * (LookAtTrajectory.bMoveReverse ? -1.0f : 1.0f);
382   Объявляет — const FVector AnticipatedPosition = LookAtTrajectory.GetPointAtDistanceExtrapolated(LookAheadDistanceAlongPath);
383   Объявляет — const FVector AgentPosition = Transform.GetLocation();
384   Объявляет — const FVector NewGlobalDirection = (AnticipatedPosition - AgentPosition).GetSafeNormal();
385   Записывает в LookAt.Direction значение Transform.InverseTransformVector(NewGlobalDirection)
386   Записывает в LookAt.Direction.Z значение 0.0f
387   Записывает в LookAt.MainTargetLocation значение AnticipatedPosition
389   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
390     Если (bDisplayDebug)
392       Объявляет — const FVector ZOffset(0.f,0.f,DebugZOffset);
393       Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassBehavior, Display, AgentPosition + ZOffset, AgentPosition + ZOffset + 100.f * NewGlobalDirection, FColor::White, /*Thickness*/3, TEXT("LookAt Trajectory"))
```

<a id="sym-28796"></a>

## UMassLookAtProcessor::UpdateLookAtTrackedEntity

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 399 · function

```
void UMassLookAtProcessor::UpdateLookAtTrackedEntity(const FMassEntityManager & EntityManager,const FTransform & Transform,const bool bDisplayDebug,FMassLookAtFragment & LookAt) const
```

AST · строки 399–421

```
402 Если (EntityManager.IsEntityValid(LookAt.TrackedEntity))
404   Объявляет — const FTransformFragment& TargetTransform = EntityManager.GetFragmentDataChecked<FTransformFragment>(LookAt.TrackedEntity);
405   Объявляет — const FMassLookAtTargetFragment* TargetFragment = EntityManager.GetFragmentDataPtr<FMassLookAtTargetFragment>(LookAt.TrackedEntity);
407   Объявляет — const FVector AgentPosition = Transform.GetLocation();
408   Объявляет — const FVector TargetBaseLocation = TargetTransform.GetTransform().GetLocation();
409   Объявляет — const FVector NewGlobalDirection = (TargetBaseLocation - AgentPosition).GetSafeNormal();
410   Записывает в LookAt.Direction значение Transform.InverseTransformVector(NewGlobalDirection)
411   Записывает в LookAt.MainTargetLocation значение TargetFragment != nullptr ? TargetTransform.GetTransform().TransformPosition(TargetFragment->Offset) : TargetBaseLocation
413   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
414     Если (bDisplayDebug)
416       Объявляет — const FVector ZOffset(0.f,0.f,DebugZOffset);
417       Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassBehavior, Display, AgentPosition + ZOffset, AgentPosition + ZOffset + 100.f * NewGlobalDirection, FColor::White, /*Thickness*/3, TEXT("LookAt Track"))
```

<a id="sym-28797"></a>

## UMassLookAtProcessor::UpdateGazeTrackedEntity

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 423 · function

```
bool UMassLookAtProcessor::UpdateGazeTrackedEntity(const FMassEntityManager & EntityManager,const FTransform & Transform,const bool bDisplayDebug,FMassLookAtFragment & LookAt) const
```

AST · строки 423–450

```
425 Объявляет — bool bHasTarget = false;
428 Если (LookAt.GazeTrackedEntity.IsSet() && EntityManager.IsEntityValid(LookAt.GazeTrackedEntity))
430   Объявляет — const FTransformFragment& TargetTransform = EntityManager.GetFragmentDataChecked<FTransformFragment>(LookAt.GazeTrackedEntity);
431   Объявляет — const FMassLookAtTargetFragment* TargetFragment = EntityManager.GetFragmentDataPtr<FMassLookAtTargetFragment>(LookAt.GazeTrackedEntity);
433   Объявляет — const FVector AgentPosition = Transform.GetLocation();
434   Объявляет — const FVector TargetBaseLocation = TargetTransform.GetTransform().GetLocation();
435   Объявляет — const FVector NewGlobalDirection = (TargetBaseLocation - AgentPosition).GetSafeNormal();
436   Записывает в LookAt.GazeDirection значение Transform.InverseTransformVector(NewGlobalDirection)
437   Записывает в LookAt.GazeTargetLocation значение TargetFragment != nullptr ? TargetTransform.GetTransform().TransformPosition(TargetFragment->Offset) : TargetBaseLocation
439   Записывает в bHasTarget значение true
441   Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
442     Если (bDisplayDebug)
444       Объявляет — const FVector ZOffset(0.f, 0.f, DebugZOffset);
445       Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassBehavior, Display, AgentPosition + ZOffset, AgentPosition + ZOffset + 100.f * NewGlobalDirection, FColor(160, 160, 160), /*Thickness*/3, TEXT("Gaze Track"))
449 Возвращает bHasTarget
```

<a id="sym-28798"></a>

## UMassLookAtProcessor::BuildTrajectory

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 452 · function

```
void UMassLookAtProcessor::BuildTrajectory(const UZoneGraphSubsystem & ZoneGraphSubsystem,const FMassZoneGraphLaneLocationFragment & LaneLocation,const FMassZoneGraphShortPathFragment & ShortPath,const FMassEntityHandle Entity,const bool bDisplayDebug,FMassLookAtTrajectoryFragment & LookAtTrajectory)
```

AST · строки 452–571

```
455 Вызывает LookAtTrajectory.Reset()
457 Если (ShortPath.NumPoints < 2)
459   Завершает вызов без значения
462 Записывает в LookAtTrajectory.bMoveReverse значение ShortPath.bMoveReverse
463 Записывает в LookAtTrajectory.LaneHandle значение LaneLocation.LaneHandle
465 Объявляет — const float NextLaneLookAheadDistance = UE::MassBehavior::Tweakables::TrajectoryLookAhead;
468 Объявляет — const FMassZoneGraphPathPoint& FirstPathPoint = ShortPath.Points[0];
469 Объявляет — const FMassZoneGraphPathPoint& LastPathPoint = ShortPath.Points[ShortPath.NumPoints - 1];
470 Вызывает ensure(LookAtTrajectory.AddPoint(FirstPathPoint.Position, FirstPathPoint.Tangent.Get(), FirstPathPoint.DistanceAlongLane.Get()))
471 Вызывает ensure(LookAtTrajectory.AddPoint(LastPathPoint.Position, LastPathPoint.Tangent.Get(), LastPathPoint.DistanceAlongLane.Get()))
474 Если (ShortPath.NextLaneHandle.IsValid())
476   Объявляет — const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle);
477   Если (ZoneGraphStorage != nullptr)
479     Если (ShortPath.NextExitLinkType == EZoneLaneLinkType::Outgoing)
481       Объявляет — FZoneGraphLaneLocation Location;
482       Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(*ZoneGraphStorage, ShortPath.NextLaneHandle, NextLaneLookAheadDistance, Location)
484       Вызывает ensure(LookAtTrajectory.AddPoint(Location.Position, FVector2D(Location.Tangent), LastPathPoint.DistanceAlongLane.Get() + Location.DistanceAlongLane))
486     Иначе
486       Если (ShortPath.NextExitLinkType == EZoneLaneLinkType::Incoming)
488         Объявляет — float LaneLength = 0.0f;
489         Вызывает UE::ZoneGraph::Query::GetLaneLength(*ZoneGraphStorage, ShortPath.NextLaneHandle, LaneLength)
491         Объявляет — FZoneGraphLaneLocation Location;
492         Вызывает UE::ZoneGraph::Query::CalculateLocationAlongLane(*ZoneGraphStorage, ShortPath.NextLaneHandle, LaneLength - NextLaneLookAheadDistance, Location)
495         Вызывает ensure(LookAtTrajectory.bMoveReverse)
496         Вызывает ensure(LookAtTrajectory.AddPoint(Location.Position, FVector2D(-Location.Tangent), LastPathPoint.DistanceAlongLane.Get() - (LaneLength - Location.DistanceAlongLane)))
498       Иначе
498         Если (ShortPath.NextExitLinkType == EZoneLaneLinkType::Adjacent)
502         Иначе
504           Вызывает ensureMsgf(false, TEXT("Unhandle NextExitLinkType type %s"), *UEnum::GetValueAsString(ShortPath.NextExitLinkType))
507   Иначе
509     Вызывает UE_CVLOG(bDisplayDebug, this, LogMassBehavior, Error, TEXT("%s Could not find ZoneGraph storage for lane %s."), *Entity.DebugGetDescription(), *LaneLocation.LaneHandle.ToString())
515 Если (LookAtTrajectory.NumPoints > 1 && LookAtTrajectory.bMoveReverse)
517   Вызывает ensureMsgf(LookAtTrajectory.Points[0].DistanceAlongLane.Get() >= LookAtTrajectory.Points[LookAtTrajectory.NumPoints - 1].DistanceAlongLane.Get(), TEXT("Expecting trajectory 0 (%.1f) >= %d (%.1f)"), LookAtTrajectory.Points[0].DistanceAlongLane.Get(), LookAtTrajectory.NumPoints - 1, LookAtTrajectory.Points[LookAtTrajectory.NumPoints - 1].DistanceAlongLane.Get())
521   Вызывает Algo::Reverse(LookAtTrajectory.Points.GetData(), LookAtTrajectory.NumPoints)
523   Цикл — for (uint8 PointIndex = 0; PointIndex < LookAtTrajectory.NumPoints; PointIndex++)
525     Вызывает LookAtTrajectory.Points[PointIndex].Tangent.Set(-LookAtTrajectory.Points[PointIndex].Tangent.Get())
529 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
530   Если (bDisplayDebug)
532     Объявляет — const FVector ZOffset(0,0,35);
534     Цикл — for (uint8 PointIndex = 0; PointIndex < LookAtTrajectory.NumPoints - 1; PointIndex++)
536       Объявляет — const FMassLookAtTrajectoryPoint& CurrPoint = LookAtTrajectory.Points[PointIndex];
537       Объявляет — const FMassLookAtTrajectoryPoint& NextPoint = LookAtTrajectory.Points[PointIndex + 1];
540       Объявляет — const FVector StartPoint = CurrPoint.Position;
541       Объявляет — const FVector StartForward = CurrPoint.Tangent.GetVector();
542       Объявляет — const FVector EndPoint = NextPoint.Position;
543       Объявляет — const FVector EndForward = NextPoint.Tangent.GetVector();
544       Объявляет — const FVector::FReal TangentDistance = FVector::Dist(StartPoint, EndPoint) / 3.;
545       Объявляет — const FVector StartControlPoint = StartPoint + StartForward * TangentDistance;
546       Объявляет — const FVector EndControlPoint = EndPoint - EndForward * TangentDistance;
548       Объявляет — static constexpr int32 NumTicks = 6;
549       Объявляет — static constexpr float DeltaT = 1.0f / NumTicks;
551       Объявляет — FVector PrevPoint = StartPoint;
552       Цикл — for (int32 j = 0; j < NumTicks; j++)
554         Объявляет — const float T = static_cast<float>(j + 1) * DeltaT;
555         Объявляет — const FVector Point = UE::CubicBezier::Eval(StartPoint, StartControlPoint, EndControlPoint, EndPoint, T);
556         Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassBehavior, Display, PrevPoint + ZOffset, Point + ZOffset, FColor::White, /*Thickness*/3, TEXT(""))
557         Записывает в PrevPoint значение Point
561     Цикл — for (uint8 PointIndex = 0; PointIndex < LookAtTrajectory.NumPoints; PointIndex++)
563       Объявляет — const FMassLookAtTrajectoryPoint& CurrPoint = LookAtTrajectory.Points[PointIndex];
564       Объявляет — const FVector CurrBase = CurrPoint.Position + ZOffset * 1.1f;
566       Вызывает UE_VLOG_SEGMENT_THICK(this, LogMassBehavior, Display, CurrBase, CurrBase + CurrPoint.Tangent.GetVector() * 100.0f, FColorList::Grey, /*Thickness*/1, TEXT("D:%.1f"), CurrPoint.DistanceAlongLane.Get())
```

<a id="sym-28799"></a>

## UMassLookAtTargetGridProcessor::UMassLookAtTargetGridProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 576 · function

```
UMassLookAtTargetGridProcessor::UMassLookAtTargetGridProcessor()
```

AST · строки 576–583

```
577 Инициализирует — : AddToGridQuery(*this) , UpdateGridQuery(*this) , RemoveFromGridQuery(*this)
581 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllNetModes)
582 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Tasks)
```

<a id="sym-28800"></a>

## UMassLookAtTargetGridProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 585 · function

```
void UMassLookAtTargetGridProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 585–606

```
587 Объявляет — FMassEntityQuery BaseQuery(EntityManager);
588 Вызывает BaseQuery.AddRequirement<FTransformFragment>(EMassFragmentAccess::ReadOnly)
589 Вызывает BaseQuery.AddRequirement<FMassLookAtTargetFragment>(EMassFragmentAccess::ReadWrite)
590 Вызывает BaseQuery.AddSubsystemRequirement<UMassLookAtSubsystem>(EMassFragmentAccess::ReadWrite)
592 Записывает в AddToGridQuery значение BaseQuery
593 Вызывает AddToGridQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
594 Вызывает AddToGridQuery.AddTagRequirement<FMassInLookAtTargetGridTag>(EMassFragmentPresence::None)
595 Вызывает AddToGridQuery.RegisterWithProcessor(*this)
597 Записывает в UpdateGridQuery значение BaseQuery
598 Вызывает UpdateGridQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::None)
599 Вызывает UpdateGridQuery.AddTagRequirement<FMassInLookAtTargetGridTag>(EMassFragmentPresence::All)
600 Вызывает UpdateGridQuery.RegisterWithProcessor(*this)
602 Записывает в RemoveFromGridQuery значение BaseQuery
603 Вызывает RemoveFromGridQuery.AddTagRequirement<FMassOffLODTag>(EMassFragmentPresence::All)
604 Вызывает RemoveFromGridQuery.AddTagRequirement<FMassInLookAtTargetGridTag>(EMassFragmentPresence::All)
605 Вызывает RemoveFromGridQuery.RegisterWithProcessor(*this)
```

<a id="sym-28801"></a>

## UMassLookAtTargetGridProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 608 · function

```
void UMassLookAtTargetGridProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 608–663

```
610 Вызывает QUICK_SCOPE_CYCLE_COUNTER(LookAtProcessor_Run)
612 Объявляет — constexpr float Radius = 50.f;
614 Вызывает AddToGridQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassLookAtTargetFragment> TargetList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassLookAtTargetFragment& Target = TargetList[EntityIt]; const FMassEntityHandle Entity = Context.GetEntity(EntityIt); const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation(); const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f)); Target.CellLocation = LookAtSubsystem.AddTarget(Entity, Target, NewBounds); Context.Defer().AddTag<FMassInLookAtTargetGridTag>(Entity); } })
632 Вызывает UpdateGridQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>(); const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>(); const TArrayView<FMassLookAtTargetFragment> CellLocationList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>(); TArray<TTuple<const FMassEntityHandle, FMassLookAtTargetFragment&, const FBox>> AllUpdates; for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation(); const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f)); AllUpdates.Emplace(Context.GetEntity(EntityIt), CellLocationList[EntityIt], NewBounds); } LookAtSubsystem.BatchMoveTarget(AllUpdates); })
649 Вызывает RemoveFromGridQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>(); const TArrayView<FMassLookAtTargetFragment> TargetList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassEntityHandle Entity = Context.GetEntity(EntityIt); LookAtSubsystem.RemoveTarget(Entity, TargetList[EntityIt]); TargetList[EntityIt].CellLocation = UE::Mass::LookAt::FTargetHashGrid2D::FCellLocation(); Context.Defer().RemoveTag<FMassInLookAtTargetGridTag>(Entity); } })
```

<a id="sym-28802"></a>

## UMassLookAtTargetGridProcessor::Execute::__anon5c7ded050302

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 615 · function

```
UMassLookAtTargetGridProcessor::Execute::__anon5c7ded050302(FMassExecutionContext& Context)
```

Лямбда AST · строки 615–630

```
614 Захват лямбды — []
616 Объявляет — UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>();
617 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
618 Объявляет — const TArrayView<FMassLookAtTargetFragment> TargetList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>();
620 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
622   Объявляет — FMassLookAtTargetFragment& Target = TargetList[EntityIt];
623   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
624   Объявляет — const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation();
625   Объявляет — const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f));
626   Записывает в Target.CellLocation значение LookAtSubsystem.AddTarget(Entity, Target, NewBounds)
628   Вызывает Context.Defer().AddTag<FMassInLookAtTargetGridTag>(Entity)
```

<a id="sym-28803"></a>

## UMassLookAtTargetGridProcessor::Execute::__anon5c7ded050402

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 633 · function

```
UMassLookAtTargetGridProcessor::Execute::__anon5c7ded050402(FMassExecutionContext& Context)
```

Лямбда AST · строки 633–647

```
632 Захват лямбды — []
634 Объявляет — UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>();
635 Объявляет — const TConstArrayView<FTransformFragment> LocationList = Context.GetFragmentView<FTransformFragment>();
636 Объявляет — const TArrayView<FMassLookAtTargetFragment> CellLocationList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>();
637 Объявляет — TArray<TTuple<const FMassEntityHandle, FMassLookAtTargetFragment&, const FBox>> AllUpdates;
639 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
641   Объявляет — const FVector NewPos = LocationList[EntityIt].GetTransform().GetLocation();
642   Объявляет — const FBox NewBounds(NewPos - FVector(Radius, Radius, 0.f), NewPos + FVector(Radius, Radius, 0.f));
643   Вызывает AllUpdates.Emplace(Context.GetEntity(EntityIt), CellLocationList[EntityIt], NewBounds)
646 Вызывает LookAtSubsystem.BatchMoveTarget(AllUpdates)
```

<a id="sym-28804"></a>

## UMassLookAtTargetGridProcessor::Execute::__anon5c7ded050502

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 650 · function

```
UMassLookAtTargetGridProcessor::Execute::__anon5c7ded050502(FMassExecutionContext& Context)
```

Лямбда AST · строки 650–662

```
649 Захват лямбды — []
651 Объявляет — UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>();
652 Объявляет — const TArrayView<FMassLookAtTargetFragment> TargetList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>();
654 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
656   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
657   Вызывает LookAtSubsystem.RemoveTarget(Entity, TargetList[EntityIt])
658   Записывает в TargetList[EntityIt].CellLocation значение UE::Mass::LookAt::FTargetHashGrid2D::FCellLocation()
660   Вызывает Context.Defer().RemoveTag<FMassInLookAtTargetGridTag>(Entity)
```

<a id="sym-28805"></a>

## UMassLookAtTargetRemoverProcessor::UMassLookAtTargetRemoverProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 668 · function

```
UMassLookAtTargetRemoverProcessor::UMassLookAtTargetRemoverProcessor()
```

AST · строки 668–674

```
669 Инициализирует — : Query(*this)
671 Вызывает ObservedTypes.Add(FMassLookAtTargetFragment::StaticStruct())
672 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
673 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::AllNetModes)
```

<a id="sym-28806"></a>

## UMassLookAtTargetRemoverProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 676 · function

```
void UMassLookAtTargetRemoverProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 676–680

```
678 Вызывает Query.AddRequirement<FMassLookAtTargetFragment>(EMassFragmentAccess::ReadWrite)
679 Вызывает Query.AddSubsystemRequirement<UMassLookAtSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-28807"></a>

## UMassLookAtTargetRemoverProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 682 · function

```
void UMassLookAtTargetRemoverProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 682–694

```
684 Вызывает Query.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>(); const TArrayView<FMassLookAtTargetFragment> TargetList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { LookAtSubsystem.RemoveTarget(Context.GetEntity(EntityIt), TargetList[EntityIt]); } })
```

<a id="sym-28808"></a>

## UMassLookAtTargetRemoverProcessor::Execute::__anon5c7ded050602

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 685 · function

```
UMassLookAtTargetRemoverProcessor::Execute::__anon5c7ded050602(FMassExecutionContext& Context)
```

Лямбда AST · строки 685–693

```
684 Захват лямбды — [this]
686 Объявляет — UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>();
687 Объявляет — const TArrayView<FMassLookAtTargetFragment> TargetList = Context.GetMutableFragmentView<FMassLookAtTargetFragment>();
689 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
691   Вызывает LookAtSubsystem.RemoveTarget(Context.GetEntity(EntityIt), TargetList[EntityIt])
```

<a id="sym-28809"></a>

## UMassLookAtRequestInitializer::UMassLookAtRequestInitializer

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 699 · function

```
UMassLookAtRequestInitializer::UMassLookAtRequestInitializer()
```

AST · строки 699–705

```
700 Инициализирует — : Query(*this)
702 Вызывает ObservedTypes.Add(FMassLookAtRequestFragment::StaticStruct())
703 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
704 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
```

<a id="sym-28810"></a>

## UMassLookAtRequestInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 707 · function

```
void UMassLookAtRequestInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 707–711

```
709 Вызывает Query.AddRequirement<FMassLookAtRequestFragment>(EMassFragmentAccess::ReadOnly)
710 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLookAtSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-28811"></a>

## UMassLookAtRequestInitializer::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 713 · function

```
void UMassLookAtRequestInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 713–730

```
715 Объявляет — UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>();
716 Объявляет — TArray<UMassLookAtSubsystem::FRequest> Requests;
718 Вызывает Query.ForEachEntityChunk(Context, [&Requests](FMassExecutionContext& Context) { const TConstArrayView<FMassLookAtRequestFragment> RequestList = Context.GetFragmentView<FMassLookAtRequestFragment>(); Requests.Reserve(Requests.Num() + Context.GetNumEntities()); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { Requests.Add({ Context.GetEntity(EntityIt), RequestList[EntityIt] }); } })
729 Вызывает LookAtSubsystem.RegisterRequests(Context, MoveTemp(Requests))
```

<a id="sym-28812"></a>

## UMassLookAtRequestInitializer::Execute::__anon5c7ded050702

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 719 · function

```
UMassLookAtRequestInitializer::Execute::__anon5c7ded050702(FMassExecutionContext& Context)
```

Лямбда AST · строки 719–727

```
718 Захват лямбды — [&Requests]
720 Объявляет — const TConstArrayView<FMassLookAtRequestFragment> RequestList = Context.GetFragmentView<FMassLookAtRequestFragment>();
722 Вызывает Requests.Reserve(Requests.Num() + Context.GetNumEntities())
723 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
725   Вызывает Requests.Add({ Context.GetEntity(EntityIt), RequestList[EntityIt] })
```

<a id="sym-28813"></a>

## UMassLookAtRequestDeinitializer::UMassLookAtRequestDeinitializer

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 735 · function

```
UMassLookAtRequestDeinitializer::UMassLookAtRequestDeinitializer()
```

AST · строки 735–741

```
736 Инициализирует — : Query(*this)
738 Вызывает ObservedTypes.Add(FMassLookAtRequestFragment::StaticStruct())
739 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
740 Записывает в ExecutionFlags значение static_cast<int32>(EProcessorExecutionFlags::Client | EProcessorExecutionFlags::Standalone)
```

<a id="sym-28814"></a>

## UMassLookAtRequestDeinitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 743 · function

```
void UMassLookAtRequestDeinitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 743–747

```
745 Вызывает Query.AddRequirement<FMassLookAtRequestFragment>(EMassFragmentAccess::ReadOnly)
746 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassLookAtSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-28815"></a>

## UMassLookAtRequestDeinitializer::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 749 · function

```
void UMassLookAtRequestDeinitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 749–760

```
751 Объявляет — UMassLookAtSubsystem& LookAtSubsystem = Context.GetMutableSubsystemChecked<UMassLookAtSubsystem>();
752 Объявляет — TArray<FMassEntityHandle> Requests;
754 Вызывает Query.ForEachEntityChunk(Context, [&Requests](FMassExecutionContext& Context) { Requests.Append(Context.GetEntities()); })
759 Вызывает LookAtSubsystem.UnregisterRequests(Context, Requests)
```

<a id="sym-28816"></a>

## UMassLookAtRequestDeinitializer::Execute::__anon5c7ded050802

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtProcessors.cpp, строка 755 · function

```
UMassLookAtRequestDeinitializer::Execute::__anon5c7ded050802(FMassExecutionContext& Context)
```

Лямбда AST · строки 755–757

```
754 Захват лямбды — [&Requests]
756 Вызывает Requests.Append(Context.GetEntities())
```

<a id="sym-28817"></a>

## UMassLookAtSettings::UMassLookAtSettings

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSettings.cpp, строка 12 · function

```
UMassLookAtSettings::UMassLookAtSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–25

```
13 Инициализирует — : Super(ObjectInitializer)
16 Цикл — for (int32 PriorityIndex = 0; PriorityIndex < static_cast<int32>(EMassLookAtPriorities::MaxPriorities); PriorityIndex++)
18   Объявляет — FMassLookAtPriorityInfo& Info = Priorities[PriorityIndex];
19   Записывает в Info.Priority значение FMassLookAtPriority(static_cast<uint8>(PriorityIndex))
22 Объявляет — constexpr int32 LowestPriorityIndex = static_cast<int32>(EMassLookAtPriorities::LowestPriority);
23 Записывает в Priorities[0].Name значение FName(TEXT("Highest"))
24 Записывает в Priorities[LowestPriorityIndex].Name значение FName(TEXT("Lowest (default)"))
```

<a id="sym-28818"></a>

## UMassLookAtSettings::PostEditChangeChainProperty

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSettings.cpp, строка 28 · function

```
void UMassLookAtSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 28–43

```
30 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
32 Объявляет — const FProperty* MemberProperty = nullptr;
33 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
35   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
38 Если (MemberProperty && MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMassLookAtSettings, Priorities))
41   Вызывает OnMassLookAtPrioritiesChanged.Broadcast()
```

<a id="sym-28819"></a>

## UMassLookAtSettings::GetValidPriorityInfos

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSettings.cpp, строка 46 · function

```
void UMassLookAtSettings::GetValidPriorityInfos(TArray<FMassLookAtPriorityInfo> & OutInfos) const
```

AST · строки 46–56

```
48 Цикл — for (int32 i = 0; i < static_cast<int32>(EMassLookAtPriorities::MaxPriorities); i++)
50   Объявляет — const FMassLookAtPriorityInfo& Info = Priorities[i];
51   Если (Info.IsValid())
53     Вызывает OutInfos.Add(Info)
```

<a id="sym-28820"></a>

## UE::Mass::LookAt::Private::FlushCommands

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 16 · function

```
void UE::Mass::LookAt::Private::FlushCommands(FMassEntityManager & EntityManager,const TSharedPtr<FMassCommandBuffer> & CommandBuffer)
```

AST · строки 16–29

```
18 Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [WeakEntityManager = EntityManager.AsWeak(), CommandBuffer]() { if (const TSharedPtr<FMassEntityManager> SharedEntityManager = WeakEntityManager.Pin()) { SharedEntityManager->FlushCommands(CommandBuffer); } else { CommandBuffer->CancelCommands(); } })
```

<a id="sym-28821"></a>

## UE::Mass::LookAt::Private::FlushCommands::__anonf8434d610102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 19 · function

```
UE::Mass::LookAt::Private::FlushCommands::__anonf8434d610102()
```

Лямбда AST · строки 19–28

```
18 Захват лямбды — [WeakEntityManager = EntityManager.AsWeak(), CommandBuffer]
20 Если (const TSharedPtr<FMassEntityManager> SharedEntityManager = WeakEntityManager.Pin())
22   Вызывает SharedEntityManager->FlushCommands(CommandBuffer)
24 Иначе
26   Вызывает CommandBuffer->CancelCommands()
```

<a id="sym-28822"></a>

## UE::Mass::LookAt::Private::CreateRequests

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 31 · function

```
bool UE::Mass::LookAt::Private::CreateRequests(FMassEntityManager & InEntityManager,const FMassArchetypeHandle & RequestArchetype,const TConstArrayView<FMassEntityHandle> Viewers,const TConstArrayView<FMassEntityHandle> Requests,const FMassEntityHandle TargetEntity,const FMassLookAtPriority Priority,const EMassLookAtInterpolationSpeed InterpolationSpeed,const float CustomInterpolationSpeed=DefaultCustomInterpolationSpeed)
```

AST · строки 31–69

```
40 Если (Viewers.IsEmpty())
42   Возвращает false
45 Вызывает checkf(Viewers.Num() == Requests.Num(), TEXT("Number of reserved entities for requests must match the number of provided viewer entities."))
47 Объявляет — const TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = InEntityManager.BatchCreateReservedEntities(RequestArchetype, /*SharedFragmentValues*/{}, Requests);
49 Цикл — for (int Index = 0; Index < Requests.Num(); ++Index)
51   Вызывает InEntityManager.SetEntityFragmentValues(Requests[Index], { FInstancedStruct::Make( FMassLookAtRequestFragment { Viewers[Index] , Priority , EMassLookAtMode::LookAtEntity , TargetEntity , InterpolationSpeed , CustomInterpolationSpeed })})
62   Вызывает UE_VLOG_UELOG(InEntityManager.GetOwner(), LogMassBehavior, Log, TEXT("Created LookAt Request '%s', Target '%s', Priority=%u") , *LexToString(Requests[Index]) , *LexToString(TargetEntity) , Priority.Get())
68 Возвращает true
```

<a id="sym-28823"></a>

## UE::Mass::LookAt::Private::CreateTargets

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 71 · function

```
bool UE::Mass::LookAt::Private::CreateTargets(FMassEntityManager & InEntityManager,const FMassArchetypeHandle & TargetArchetype,const TConstArrayView<FMassEntityHandle> Targets,const TConstArrayView<const FTransform> Transforms,const FMassLookAtPriority Priority)
```

AST с фрагментами · строки 71–105

```
77 Если (Targets.IsEmpty())
79   Возвращает false
82 Вызывает checkf(Targets.Num() == Transforms.Num(), TEXT("Number of reserved entities for targets must match the number of provided transforms."))
85 Объявляет — TArray<FInstancedStruct, TInlineAllocator<2>> FragmentInstanceList;
86 Вызывает FragmentInstanceList.Add(FInstancedStruct::Make(FMassLookAtTargetFragment{ .Offset = FVector::ZeroVector, .Priority = Priority }))
87 Объявляет — FTransformFragment& TransformFragment = FragmentInstanceList.Add_GetRef({ FInstancedStruct::Make(FTransformFragment{})}).GetMutable<FTransformFragment>();
89 Объявляет — const TSharedRef<FMassEntityManager::FEntityCreationContext> CreationContext = InEntityManager.BatchCreateReservedEntities(TargetArchetype, /*SharedFragmentValues*/{}, Targets);
92 Цикл — for (int Index = 0; Index < Targets.Num(); ++Index)
94   Вызывает TransformFragment.SetTransform(Transforms[Index])
95   Вызывает InEntityManager.SetEntityFragmentValues(Targets[Index], FragmentInstanceList)
97   Вызывает UE_VLOG_UELOG(InEntityManager.GetOwner(), LogMassBehavior, Log, TEXT("Created LookAtTarget '%s' at '%s'") , *LexToString(Targets[Index]) , *LexToString(TransformFragment.GetTransform().ToString()))
100   Вызывает UE_VLOG_LOCATION(InEntityManager.GetOwner(), LogMassBehavior, Display , TransformFragment.GetTransform().GetLocation(), /*Thickness*/50, FColor::Yellow, TEXT(""))
104 Возвращает true
```

<a id="sym-28824"></a>

## UE::Mass::LookAt::Private::__anonf8434d610202

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 115 · function

```
UE::Mass::LookAt::Private::__anonf8434d610202(const TArray<FString>& Args, const UWorld* World, FOutputDevice& OutputDevice)
```

Лямбда AST · строки 115–223

```
114 Захват лямбды — []
116 Объявляет — bool bCreateRequest = true;
118 Объявляет — uint8 PriorityLevel = static_cast<uint8>(EMassLookAtPriorities::LowestPriority);
120 Если (Args.Num() > 2)
122   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed: invalid number of arguments"))
123   Завершает вызов без значения
126 Если (Args.Num() > 0)
128   Если (!LexTryParseString(bCreateRequest, *Args[0]))
130     Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Unable to parse the first argument: expecting 0|1 or true|false"))
131     Завершает вызов без значения
134   Если (Args.Num() > 1)
136     Если (!LexTryParseString(PriorityLevel, *Args[1]))
138       Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Unable to parse the second argument: expecting an [0-255] integer to represent the priority"))
139       Завершает вызов без значения
143     Если (constexpr uint8 LastPriority = static_cast<uint8>(EMassLookAtPriorities::LowestPriority); PriorityLevel > LastPriority)
145       Вызывает OutputDevice.Log(ELogVerbosity::Warning, FString::Printf(TEXT("Clamped priority level to the lowest priority %d"), LastPriority))
146       Записывает в PriorityLevel значение FMath::Clamp<uint8>(PriorityLevel, 0, LastPriority)
151 Объявляет — UMassActorSubsystem* ActorSubsystem = World->GetSubsystem<UMassActorSubsystem>();
152 Если (ActorSubsystem == nullptr)
154   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed: unable to find MassActorSubsystem"))
155   Завершает вызов без значения
158 Объявляет — const APlayerController* PlayerController = World->GetFirstPlayerController();
159 Если (PlayerController == nullptr)
161   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed: unable to find the player controller"))
162   Завершает вызов без значения
165 Объявляет — const APawn* PlayerPawn = PlayerController->GetPawn();
166 Если (PlayerPawn == nullptr)
168   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed: unable to find the player pawn"))
169   Завершает вызов без значения
172 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
173 Если (EntitySubsystem == nullptr)
175   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed: unable to find UMassEntitySubsystem"))
176   Завершает вызов без значения
179 Объявляет — const FMassEntityHandle PlayerEntity = ActorSubsystem->GetEntityHandleFromActor(PlayerPawn);
180 Если (!PlayerEntity.IsSet())
182   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed: unable to find a MassEntity associated to the player"))
183   Завершает вызов без значения
186 Объявляет — const UMassLookAtSubsystem* LookAtSubsystem = World->GetSubsystem<UMassLookAtSubsystem>();
187 Если (LookAtSubsystem == nullptr)
189   Вызывает OutputDevice.Log(ELogVerbosity::Error, TEXT("Command failed: unable to find UMassLookAtSubsystem"))
190   Завершает вызов без значения
193 Объявляет — TSharedPtr<FMassCommandBuffer> CommandBuffer = MakeShareable(new FMassCommandBuffer());
194 Если (bCreateRequest)
197   Вызывает CommandBuffer->PushCommand<FMassDeferredCreateCommand>([PlayerEntity, PriorityLevel, RequestArchetype = LookAtSubsystem->DebugGetRequestArchetype()](FMassEntityManager& InEntityManager) { FMassEntityQuery EntityQuery(InEntityManager.AsShared()); EntityQuery.AddRequirement<FMassLookAtFragment>(EMassFragmentAccess::ReadOnly); TArray<FMassEntityHandle> Viewers = EntityQuery.GetMatchingEntityHandles(); CreateRequests(InEntityManager , RequestArchetype , Viewers , InEntityManager.BatchReserveEntities(Viewers.Num(), DebugRequests) , PlayerEntity , FMassLookAtPriority{ PriorityLevel } , EMassLookAtInterpolationSpeed::Regular); })
212 Иначе
215   Вызывает CommandBuffer->PushCommand<FMassDeferredDestroyCommand>([](FMassEntityManager& InEntityManager) { InEntityManager.BatchDestroyEntities(DebugRequests); DebugRequests.Reset(); })
222 Вызывает FlushCommands(EntitySubsystem->GetMutableEntityManager(), CommandBuffer)
```

<a id="sym-28825"></a>

## UE::Mass::LookAt::Private::__anonf8434d610202::__anonf8434d610302

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 198 · function

```
UE::Mass::LookAt::Private::__anonf8434d610202::__anonf8434d610302(FMassEntityManager& InEntityManager)
```

Лямбда AST · строки 198–210

```
197 Захват лямбды — [PlayerEntity, PriorityLevel, RequestArchetype = LookAtSubsystem->DebugGetRequestArchetype()]
199 Объявляет — FMassEntityQuery EntityQuery(InEntityManager.AsShared());
200 Вызывает EntityQuery.AddRequirement<FMassLookAtFragment>(EMassFragmentAccess::ReadOnly)
201 Объявляет — TArray<FMassEntityHandle> Viewers = EntityQuery.GetMatchingEntityHandles();
203 Вызывает CreateRequests(InEntityManager , RequestArchetype , Viewers , InEntityManager.BatchReserveEntities(Viewers.Num(), DebugRequests) , PlayerEntity , FMassLookAtPriority{ PriorityLevel } , EMassLookAtInterpolationSpeed::Regular)
```

<a id="sym-28826"></a>

## UE::Mass::LookAt::Private::__anonf8434d610202::__anonf8434d610402

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 216 · function

```
UE::Mass::LookAt::Private::__anonf8434d610202::__anonf8434d610402(FMassEntityManager& InEntityManager)
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — []
217 Вызывает InEntityManager.BatchDestroyEntities(DebugRequests)
218 Вызывает DebugRequests.Reset()
```

<a id="sym-28827"></a>

## UMassLookAtSubsystem::CreateLookAtPositionRequest

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 228 · function

```
FMassLookAtRequestHandle UMassLookAtSubsystem::CreateLookAtPositionRequest(AActor * ViewerActor,const FMassLookAtPriority Priority,const FVector TargetLocation,const EMassLookAtInterpolationSpeed InterpolationSpeed,const float CustomInterpolationSpeed) const
```

AST · строки 228–296

```
235 Объявляет — const UWorld* World = GetWorld();
237 Объявляет — UMassActorSubsystem* ActorSubsystem = World->GetSubsystem<UMassActorSubsystem>();
238 Если (ActorSubsystem == nullptr)
240   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find MassActorSubsystem"), __FUNCTION__)
241   Возвращает {}
244 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
245 Если (EntitySubsystem == nullptr)
247   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find UMassEntitySubsystem"), __FUNCTION__)
248   Возвращает {}
251 Объявляет — const FMassEntityHandle ViewerEntity = ActorSubsystem->GetEntityHandleFromActor(ViewerActor);
252 Если (!ViewerEntity.IsSet())
254   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find a MassEntity associated to '%s'"), __FUNCTION__, *GetNameSafe(ViewerActor))
255   Возвращает {}
259 Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
260 Объявляет — FMassEntityHandle TargetEntity = EntityManager.ReserveEntity();
261 Объявляет — FMassEntityHandle RequestEntity = EntityManager.ReserveEntity();
262 Объявляет — FTransform TargetTransform(TargetLocation);
265 Объявляет — const TSharedPtr<FMassCommandBuffer> CommandBuffer = MakeShareable(new FMassCommandBuffer());
266 Вызывает CommandBuffer->PushCommand<FMassDeferredCreateCommand>( [ TargetArchetype = TargetArchetype , RequestArchetype = RequestArchetype , RequestEntity , ViewerEntity , TargetEntity , TargetTransform , Priority , InterpolationSpeed , CustomInterpolationSpeed ] (FMassEntityManager& InEntityManager) { UE::Mass::LookAt::Private::CreateTargets(InEntityManager, TargetArchetype, { TargetEntity }, { TargetTransform }, Priority); UE::Mass::LookAt::Private::CreateRequests( InEntityManager , RequestArchetype , { ViewerEntity } , { RequestEntity } , TargetEntity , Priority , InterpolationSpeed , CustomInterpolationSpeed); })
293 Вызывает UE::Mass::LookAt::Private::FlushCommands(EntityManager, CommandBuffer)
295 Возвращает FMassLookAtRequestHandle{RequestEntity, TargetEntity, /*bTargetEntityOwnedByRequest*/true}
```

<a id="sym-28828"></a>

## UMassLookAtSubsystem::CreateLookAtPositionRequest::__anonf8434d610502

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 279 · function

```
UMassLookAtSubsystem::CreateLookAtPositionRequest::__anonf8434d610502(FMassEntityManager& InEntityManager)
```

Лямбда AST · строки 279–291

```
267 Захват лямбды — [ TargetArchetype = TargetArchetype , RequestArchetype = RequestArchetype , RequestEntity , ViewerEntity , TargetEntity , TargetTransform , Priority , InterpolationSpeed , CustomInterpolationSpeed ]
280 Вызывает UE::Mass::LookAt::Private::CreateTargets(InEntityManager, TargetArchetype, { TargetEntity }, { TargetTransform }, Priority)
282 Вызывает UE::Mass::LookAt::Private::CreateRequests( InEntityManager , RequestArchetype , { ViewerEntity } , { RequestEntity } , TargetEntity , Priority , InterpolationSpeed , CustomInterpolationSpeed)
```

<a id="sym-28829"></a>

## UMassLookAtSubsystem::CreateLookAtActorRequest

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 298 · function

```
FMassLookAtRequestHandle UMassLookAtSubsystem::CreateLookAtActorRequest(AActor * ViewerActor,const FMassLookAtPriority Priority,AActor * TargetActor,const EMassLookAtInterpolationSpeed InterpolationSpeed,const float CustomInterpolationSpeed) const
```

AST · строки 298–373

```
305 Объявляет — const UWorld* World = GetWorld();
307 Если (TargetActor == nullptr)
309   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Log, TEXT("%hs failed: invalid target actor"), __FUNCTION__)
310   Возвращает {}
313 Объявляет — UMassActorSubsystem* ActorSubsystem = World->GetSubsystem<UMassActorSubsystem>();
314 Если (ActorSubsystem == nullptr)
316   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find MassActorSubsystem"), __FUNCTION__)
317   Возвращает {}
320 Объявляет — const FMassEntityHandle TargetEntity = ActorSubsystem->GetEntityHandleFromActor(TargetActor);
321 Если (!TargetEntity.IsSet())
323   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Log, TEXT("%hs: using static target location since no MassEntity is associated to '%s'"), __FUNCTION__, *GetNameSafe(TargetActor))
324   Возвращает CreateLookAtPositionRequest(ViewerActor, Priority, TargetActor->GetActorLocation(), InterpolationSpeed, CustomInterpolationSpeed)
327 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
328 Если (EntitySubsystem == nullptr)
330   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find UMassEntitySubsystem"), __FUNCTION__)
331   Возвращает {}
334 Объявляет — const FMassEntityHandle ViewerEntity = ActorSubsystem->GetEntityHandleFromActor(ViewerActor);
335 Если (!ViewerEntity.IsSet())
337   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find a MassEntity associated to '%s'"), __FUNCTION__, *GetNameSafe(ViewerActor))
338   Возвращает {}
342 Объявляет — FMassEntityManager& EntityManager = EntitySubsystem->GetMutableEntityManager();
343 Объявляет — FMassEntityHandle RequestEntity = EntityManager.ReserveEntity();
346 Объявляет — const TSharedPtr<FMassCommandBuffer> CommandBuffer = MakeShareable(new FMassCommandBuffer());
347 Вызывает CommandBuffer->PushCommand<FMassDeferredCreateCommand>( [ RequestArchetype = RequestArchetype , RequestEntity , ViewerEntity , TargetEntity , Priority , InterpolationSpeed , CustomInterpolationSpeed ] (FMassEntityManager& InEntityManager) { UE::Mass::LookAt::Private::CreateRequests( InEntityManager , RequestArchetype , { ViewerEntity } , { RequestEntity } , TargetEntity , Priority , InterpolationSpeed , CustomInterpolationSpeed); })
370 Вызывает UE::Mass::LookAt::Private::FlushCommands(EntityManager, CommandBuffer)
372 Возвращает FMassLookAtRequestHandle{RequestEntity, TargetEntity, /*bTargetEntityOwnedByRequest*/false}
```

<a id="sym-28830"></a>

## UMassLookAtSubsystem::CreateLookAtActorRequest::__anonf8434d610602

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 358 · function

```
UMassLookAtSubsystem::CreateLookAtActorRequest::__anonf8434d610602(FMassEntityManager& InEntityManager)
```

Лямбда AST · строки 358–368

```
348 Захват лямбды — [ RequestArchetype = RequestArchetype , RequestEntity , ViewerEntity , TargetEntity , Priority , InterpolationSpeed , CustomInterpolationSpeed ]
359 Вызывает UE::Mass::LookAt::Private::CreateRequests( InEntityManager , RequestArchetype , { ViewerEntity } , { RequestEntity } , TargetEntity , Priority , InterpolationSpeed , CustomInterpolationSpeed)
```

<a id="sym-28831"></a>

## UMassLookAtSubsystem::DeleteRequest

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 375 · function

```
void UMassLookAtSubsystem::DeleteRequest(const FMassLookAtRequestHandle RequestHandle) const
```

AST · строки 375–414

```
379 Если (!RequestHandle.Request.IsSet() && !RequestHandle.Target.IsSet())
382   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: invalid request handle"), __FUNCTION__)
383   Завершает вызов без значения
386 Объявляет — const UWorld* World = GetWorld();
387 Если (World == nullptr)
389   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find World"), __FUNCTION__)
390   Завершает вызов без значения
393 Объявляет — UMassEntitySubsystem* EntitySubsystem = World->GetSubsystem<UMassEntitySubsystem>();
394 Если (EntitySubsystem == nullptr)
396   Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("%hs failed: unable to find UMassEntitySubsystem"), __FUNCTION__)
397   Завершает вызов без значения
400 Объявляет — const TSharedPtr<FMassCommandBuffer> CommandBuffer = MakeShareable(new FMassCommandBuffer());
401 Вызывает CommandBuffer->PushCommand<FMassDeferredDestroyCommand>([RequestHandle](FMassEntityManager& InEntityManager) { if (RequestHandle.bTargetEntityOwnedByRequest) { InEntityManager.BatchDestroyEntities({ RequestHandle.Request, RequestHandle.Target }); } else { InEntityManager.DestroyEntity(RequestHandle.Request); } })
413 Вызывает UE::Mass::LookAt::Private::FlushCommands(EntitySubsystem->GetMutableEntityManager(), CommandBuffer)
```

<a id="sym-28832"></a>

## UMassLookAtSubsystem::DeleteRequest::__anonf8434d610702

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 402 · function

```
UMassLookAtSubsystem::DeleteRequest::__anonf8434d610702(FMassEntityManager& InEntityManager)
```

Лямбда AST · строки 402–411

```
401 Захват лямбды — [RequestHandle]
403 Если (RequestHandle.bTargetEntityOwnedByRequest)
405   Вызывает InEntityManager.BatchDestroyEntities({ RequestHandle.Request, RequestHandle.Target })
407 Иначе
409   Вызывает InEntityManager.DestroyEntity(RequestHandle.Request)
```

<a id="sym-28833"></a>

## UMassLookAtSubsystem::Initialize

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 419 · function

```
void UMassLookAtSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 419–435

```
421 Вызывает Super::Initialize(Collection)
423 Объявляет — FMassEntityManager& EntityManager = Collection.InitializeDependency<UMassEntitySubsystem>()->GetMutableEntityManager();
426 Объявляет — const FMassArchetypeCompositionDescriptor RequestComposition{ FMassFragmentBitSet(FMassLookAtRequestFragment::StaticStruct()) };
427 Записывает в RequestArchetype значение EntityManager.CreateArchetype(RequestComposition, FMassArchetypeCreationParams{"LookAtRequest"})
430 Объявляет — TArray<const UScriptStruct*, TInlineAllocator<2>> TargetFragmentTypes{FMassLookAtTargetFragment::StaticStruct(), FTransformFragment::StaticStruct()};
431 Объявляет — const FMassArchetypeCompositionDescriptor TargetComposition{ FMassFragmentBitSet(TargetFragmentTypes) };
432 Записывает в TargetArchetype значение EntityManager.CreateArchetype(TargetComposition, FMassArchetypeCreationParams{"LookAtTarget"})
434 Вызывает OverrideSubsystemTraits<UMassLookAtSubsystem>(Collection)
```

<a id="sym-28834"></a>

## UMassLookAtSubsystem::GetStatId

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 437 · function

```
TStatId UMassLookAtSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UMassLookAtSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UMassLookAtSubsystem, STATGROUP_Tickables)
```

<a id="sym-28835"></a>

## UMassLookAtSubsystem::RegisterRequests

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 442 · function

```
void UMassLookAtSubsystem::RegisterRequests(const FMassExecutionContext & InContext,TArray<FRequest> && InRequests)
```

AST с фрагментами · строки 442–488

```
444 Объявляет — TArray<int32> DirtyViewers;
445 Вызывает DirtyViewers.Reserve(InRequests.Num())
448 Вызывает UE_MT_SCOPED_WRITE_ACCESS(RequestsAccessDetector)
449 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassLookAt_RegisterRequests")
451 Вызывает RegisteredRequests.Reserve(RegisteredRequests.Num() + (InRequests.Num() - ActiveRequestsFreeList.Num()))
453 Перебор — for (const FRequest& NewRequest : InRequests)
455   Если (NewRequest.Parameters.LookAtMode == EMassLookAtMode::LookAtEntity && !NewRequest.Parameters.TargetEntity.IsSet())
458     Вызывает UE_VLOG_UELOG(this, LogMassBehavior, Error, TEXT("Ignoring LookAtEntity request: invalid target entity"))
459     Переходит к следующей итерации — continue;
462   Объявляет — int32 NewRequestIndex = INDEX_NONE;
463   Если (ActiveRequestsFreeList.Num())
465     Записывает в NewRequestIndex значение ActiveRequestsFreeList.Pop()
466     Записывает в RegisteredRequests[NewRequestIndex] значение NewRequest
468   Иначе
470     Записывает в NewRequestIndex значение RegisteredRequests.Add(NewRequest)
473   Вызывает RequestHandleToIndexMap.Add(NewRequest.RequestHandle, NewRequestIndex)
475   Объявляет — int32& ViewerDataIndex = ViewerHandleToIndexMap.FindOrAdd(NewRequest.Parameters.ViewerEntity, INDEX_NONE);
476   Если (ViewerDataIndex == INDEX_NONE)
478     Записывает в ViewerDataIndex значение PerViewerRequests.Num()
479     Записывает в PerViewerRequests.AddDefaulted_GetRef().Viewer значение NewRequest.Parameters.ViewerEntity
482   Вызывает DirtyViewers.Add(ViewerDataIndex)
483   Вызывает PerViewerRequests[ViewerDataIndex].RequestIndices.Add(NewRequestIndex)
487 Вызывает UpdateLookAts(InContext, DirtyViewers)
```

<a id="sym-28836"></a>

## UMassLookAtSubsystem::UnregisterRequests

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 490 · function

```
void UMassLookAtSubsystem::UnregisterRequests(const FMassExecutionContext & InContext,const TConstArrayView<FMassEntityHandle> InRequests)
```

AST с фрагментами · строки 490–524

```
492 Объявляет — TArray<int32> DirtyViewers;
493 Вызывает DirtyViewers.Reserve(InRequests.Num())
496 Вызывает UE_MT_SCOPED_WRITE_ACCESS(RequestsAccessDetector)
497 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassLookAt_UnregisterRequests")
499 Перебор — for (const FMassEntityHandle& RemovedRequest : InRequests)
501   Объявляет — int32 InvalidatedIndex = INDEX_NONE;
502   Вызывает RequestHandleToIndexMap.RemoveAndCopyValue(RemovedRequest, InvalidatedIndex)
504   Если (ensureMsgf(InvalidatedIndex != INDEX_NONE, TEXT("Trying to remove a request that was never registered")))
507     Объявляет — const FMassEntityHandle ViewerEntity = RegisteredRequests[InvalidatedIndex].Parameters.ViewerEntity;
508     Вызывает RegisteredRequests[InvalidatedIndex].RequestHandle.Reset()
509     Вызывает ActiveRequestsFreeList.Push(InvalidatedIndex)
511     Объявляет — const int32* ViewerDataIndex = ViewerHandleToIndexMap.Find(ViewerEntity);
513     Если (ensureMsgf(ViewerDataIndex, TEXT("Unable to find the per viewer data; looks like a bookkeeping issue")))
515       Вызывает checkf(*ViewerDataIndex != INDEX_NONE, TEXT("INDEX_NONEs are not expected to be stored in ViewerHandleToIndexMap"))
516       Вызывает DirtyViewers.Add(*ViewerDataIndex)
517       Вызывает PerViewerRequests[*ViewerDataIndex].RequestIndices.Remove(InvalidatedIndex)
523 Вызывает UpdateLookAts(InContext, DirtyViewers)
```

<a id="sym-28837"></a>

## UMassLookAtSubsystem::UpdateLookAts

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 526 · function

```
void UMassLookAtSubsystem::UpdateLookAts(const FMassExecutionContext & Context,const TConstArrayView<int32> DirtyViewers)
```

AST с фрагментами · строки 526–652

```
528 Операция — TRACE_CPUPROFILER_EVENT_SCOPE_STR("MassLookAt_UpdateLookAts") TArray<TPair<FMassEntityHandle, FMassLookAtRequestFragment>> Updated
531 Перебор — for (const int32 DirtyViewerIndex : DirtyViewers)
533   Вызывает check(PerViewerRequests.IsValidIndex(DirtyViewerIndex))
535   Объявляет — int32 SelectedRequestIndex = INDEX_NONE;
537   Перебор — for (const int32 RequestIndex : PerViewerRequests[DirtyViewerIndex].RequestIndices)
539     Вызывает check(RegisteredRequests.IsValidIndex(RequestIndex))
540     Записывает в RegisteredRequests[RequestIndex].bActive значение false
542     Если (SelectedRequestIndex == INDEX_NONE)
544       Записывает в SelectedRequestIndex значение RequestIndex
545       Переходит к следующей итерации — continue;
549     Если (RegisteredRequests[RequestIndex].Parameters.Priority.Get() < RegisteredRequests[SelectedRequestIndex].Parameters.Priority.Get())
552       Записывает в SelectedRequestIndex значение RequestIndex
556   Объявляет — FMassLookAtRequestFragment RequestFragment;
557   Если (SelectedRequestIndex != INDEX_NONE)
559     Записывает в RegisteredRequests[SelectedRequestIndex].bActive значение true
560     Записывает в RequestFragment значение RegisteredRequests[SelectedRequestIndex].Parameters
563   Вызывает Updated.Add({ PerViewerRequests[DirtyViewerIndex].Viewer, RequestFragment })
566 Вызывает Context.Defer().PushCommand<FMassDeferredSetCommand>([Updated = MoveTemp(Updated)](const FMassEntityManager& Manager) { TArray<FMassEntityHandle> EntitiesToSignal; EntitiesToSignal.Reserve(Updated.Num()); for (const TPair<FMassEntityHandle, FMassLookAtRequestFragment>& Pair : Updated) { const FMassEntityHandle Entity = Pair.Key; if (FMassLookAtFragment* LookAtFragment = Manager.IsEntityValid(Entity) ? Manager.GetFragmentDataPtr<FMassLookAtFragment>(Entity) : nullptr) { const FMassLookAtRequestFragment& Request = Pair.Value; // Default request is used to clear the override const bool bIsClearOverrideRequest = !Request.ViewerEntity.IsSet(); switch (LookAtFragment->OverrideState) { case FMassLookAtFragment::EOverrideState::AllDisabled: if (bIsClearOverrideRequest) { // Already disabled no need to change the fragment continue; } LookAtFragment->OverrideState = FMassLookAtFragment::EOverrideState::ActiveOverrideOnly; break; case FMassLookAtFragment::EOverrideState::ActiveOverrideOnly: if (bIsClearOverrideRequest) { LookAtFragment->OverrideState = FMassLookAtFragment::EOverrideState::AllDisabled; } // In both cases we set values from the request to apply the override or to clear the active one break; case FMassLookAtFragment::EOverrideState::ActiveSystemicOnly: if (bIsClearOverrideRequest) { // Override already cleared, do not change the fragment (systemic is active) continue; } // Switch to 'OverridenSystemic' state and apply request parameters LookAtFragment->OverrideState = FMassLookAtFragment::EOverrideState::OverridenSystemic; break; case FMassLookAtFragment::EOverrideState::OverridenSystemic: if (bIsClearOverrideRequest) { // Mark as pending reactivation and signal the entity to wake up the task to retry activation of the systemic LookAt LookAtFragment->OverrideState = FMassLookAtFragment::EOverrideState::PendingSystemicReactivation; EntitiesToSignal.Add(Pair.Key); continue; } // Stay in 'OverridenSystemic' state and apply new request parameters break; case FMassLookAtFragment::EOverrideState::PendingSystemicReactivation: if (bIsClearOverrideRequest) { // Already pending reactivation and signaled, no need to signal again continue; } // Switch back to 'OverridenSystemic' so task will not apply its values when processing the signal LookAtFragment->OverrideState = FMassLookAtFragment::EOverrideState::OverridenSystemic; break; } // Only update main LookAt information and don't modify gaze related one LookAtFragment->InterpolationSpeed = Request.InterpolationSpeed; LookAtFragment->CustomInterpolationSpeed = Request.CustomInterpolationSpeed; LookAtFragment->LookAtMode = Request.LookAtMode; LookAtFragment->TrackedEntity = Request.TargetEntity; } } // Signal all entities if (EntitiesToSignal.Num()) { if (UMassSignalSubsystem* SignalSubsystem = Manager.GetWorld()->GetSubsystem<UMassSignalSubsystem>()) { SignalSubsystem->SignalEntities(UE::Mass::Signals::LookAtFinished, EntitiesToSignal); } } })
```

<a id="sym-28838"></a>

## UMassLookAtSubsystem::UpdateLookAts::__anonf8434d610802

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 567 · function

```
UMassLookAtSubsystem::UpdateLookAts::__anonf8434d610802(const FMassEntityManager& Manager)
```

Лямбда AST · строки 567–651

```
566 Захват лямбды — [Updated = MoveTemp(Updated)]
568 Объявляет — TArray<FMassEntityHandle> EntitiesToSignal;
569 Вызывает EntitiesToSignal.Reserve(Updated.Num())
570 Перебор — for (const TPair<FMassEntityHandle, FMassLookAtRequestFragment>& Pair : Updated)
572   Объявляет — const FMassEntityHandle Entity = Pair.Key;
573   Если (FMassLookAtFragment* LookAtFragment = Manager.IsEntityValid(Entity) ? Manager.GetFragmentDataPtr<FMassLookAtFragment>(Entity) : nullptr)
575     Объявляет — const FMassLookAtRequestFragment& Request = Pair.Value;
578     Объявляет — const bool bIsClearOverrideRequest = !Request.ViewerEntity.IsSet();
580     Выбор ветви — switch (LookAtFragment->OverrideState)
582       Ветка FMassLookAtFragment::EOverrideState::AllDisabled
583         Если (bIsClearOverrideRequest)
586           Переходит к следующей итерации — continue;
589         Записывает в LookAtFragment->OverrideState значение FMassLookAtFragment::EOverrideState::ActiveOverrideOnly
590         Выходит из ближайшего цикла или switch — break;
592       Ветка FMassLookAtFragment::EOverrideState::ActiveOverrideOnly
593         Если (bIsClearOverrideRequest)
595           Записывает в LookAtFragment->OverrideState значение FMassLookAtFragment::EOverrideState::AllDisabled
599         Выходит из ближайшего цикла или switch — break;
601       Ветка FMassLookAtFragment::EOverrideState::ActiveSystemicOnly
602         Если (bIsClearOverrideRequest)
605           Переходит к следующей итерации — continue;
609         Записывает в LookAtFragment->OverrideState значение FMassLookAtFragment::EOverrideState::OverridenSystemic
610         Выходит из ближайшего цикла или switch — break;
612       Ветка FMassLookAtFragment::EOverrideState::OverridenSystemic
613         Если (bIsClearOverrideRequest)
616           Записывает в LookAtFragment->OverrideState значение FMassLookAtFragment::EOverrideState::PendingSystemicReactivation
617           Вызывает EntitiesToSignal.Add(Pair.Key)
618           Переходит к следующей итерации — continue;
621         Выходит из ближайшего цикла или switch — break;
623       Ветка FMassLookAtFragment::EOverrideState::PendingSystemicReactivation
624         Если (bIsClearOverrideRequest)
627           Переходит к следующей итерации — continue;
631         Записывает в LookAtFragment->OverrideState значение FMassLookAtFragment::EOverrideState::OverridenSystemic
632         Выходит из ближайшего цикла или switch — break;
636     Записывает в LookAtFragment->InterpolationSpeed значение Request.InterpolationSpeed
637     Записывает в LookAtFragment->CustomInterpolationSpeed значение Request.CustomInterpolationSpeed
638     Записывает в LookAtFragment->LookAtMode значение Request.LookAtMode
639     Записывает в LookAtFragment->TrackedEntity значение Request.TargetEntity
644 Если (EntitiesToSignal.Num())
646   Если (UMassSignalSubsystem* SignalSubsystem = Manager.GetWorld()->GetSubsystem<UMassSignalSubsystem>())
648     Вызывает SignalSubsystem->SignalEntities(UE::Mass::Signals::LookAtFinished, EntitiesToSignal)
```

<a id="sym-28839"></a>

## UMassLookAtSubsystem::DebugGetRequestsString

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtSubsystem.cpp, строка 655 · function

```
FString UMassLookAtSubsystem::DebugGetRequestsString(const FMassEntityHandle InEntity) const
```

AST · строки 655–676

```
657 Вызывает UE_MT_SCOPED_READ_ACCESS(RequestsAccessDetector)
659 Объявляет — const int32* ViewerDataIndex = ViewerHandleToIndexMap.Find(InEntity);
661 Объявляет — TStringBuilder<256> Builder;
662 Если (ViewerDataIndex && *ViewerDataIndex != INDEX_NONE)
664   Перебор — for (const int32 RequestIndex : PerViewerRequests[*ViewerDataIndex].RequestIndices)
666     Если (Builder.Len() > 0)
668       Операция — Builder << TEXT("\n")
671     Операция — Builder << (RegisteredRequests[RequestIndex].bActive ? TEXT(">") : TEXT("   "))
672     Операция — Builder << LexToString(RegisteredRequests[RequestIndex].Parameters)
675 Возвращает Builder.ToString()
```

<a id="sym-28840"></a>

## UMassLookAtTargetTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtTargetTrait.cpp, строка 14 · function

```
void UMassLookAtTargetTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 14–42

```
16 Объявляет — const UMassLookAtSettings* Settings = GetDefault<UMassLookAtSettings>();
18 Вызывает BuildContext.AddFragment<FTransformFragment>()
19 Объявляет — FMassLookAtTargetFragment& Target = BuildContext.AddFragment_GetRef<FMassLookAtTargetFragment>();
20 Записывает в Target.Offset значение Settings->GetDefaultTargetLocationOffset()
21 Записывает в Target.Priority значение Priority
23 Если (bShouldUseCapsuleComponentToSetTargetOffset)
25   Вызывает BuildContext.GetMutableObjectFragmentInitializers().Add([=](UObject& Owner, const FMassEntityView& EntityView, const EMassTranslationDirection) { const AActor* AsActor = Cast<AActor>(&Owner); const UCapsuleComponent* CapsuleComponent = AsActor ? AsActor->FindComponentByClass<UCapsuleComponent>() : Cast<UCapsuleComponent>(&Owner); if (CapsuleComponent != nullptr) { double Height = 2 * CapsuleComponent->GetScaledCapsuleHalfHeight(); Height *= Settings->GetTargetHeightRatio(); Height += Settings->GetFixedOffsetFromTargetHeight(); EntityView.GetFragmentData<FMassLookAtTargetFragment>().Offset = FVector(0, 0, Height); } })
```

<a id="sym-28841"></a>

## UMassLookAtTargetTrait::BuildTemplate::__anonbaa230dd0102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtTargetTrait.cpp, строка 26 · function

```
UMassLookAtTargetTrait::BuildTemplate::__anonbaa230dd0102(UObject& Owner, const FMassEntityView& EntityView, const EMassTranslationDirection)
```

Лямбда AST · строки 26–40

```
25 Захват лямбды — [=]
27 Объявляет — const AActor* AsActor = Cast<AActor>(&Owner);
29 Объявляет — const UCapsuleComponent* CapsuleComponent = AsActor ? AsActor->FindComponentByClass<UCapsuleComponent>() : Cast<UCapsuleComponent>(&Owner);
33 Если (CapsuleComponent != nullptr)
35   Объявляет — double Height = 2 * CapsuleComponent->GetScaledCapsuleHalfHeight();
36   Обновляет Height операцией *= с Settings->GetTargetHeightRatio()
37   Обновляет Height операцией += с Settings->GetFixedOffsetFromTargetHeight()
38   Записывает в EntityView.GetFragmentData<FMassLookAtTargetFragment>().Offset значение FVector(0, 0, Height)
```

<a id="sym-28842"></a>

## UMassLookAtTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassLookAtTrait.cpp, строка 9 · function

```
void UMassLookAtTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 9–13

```
11 Вызывает BuildContext.AddFragment<FMassLookAtFragment>()
12 Вызывает BuildContext.AddFragment<FMassLookAtTrajectoryFragment>()
```

<a id="sym-28843"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::FStateTreeDependencyBuilder

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeDependency.cpp, строка 10 · function

```
UE::MassBehavior::FStateTreeDependencyBuilder::FStateTreeDependencyBuilder(TArray<FMassStateTreeDependency> & InDependencies)
```

AST · строки 10–13

```
11 Инициализирует — : Dependencies(InDependencies)
12 Пустое тело функции.
```

<a id="sym-28844"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::Add

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeDependency.cpp, строка 15 · function

```
void UE::MassBehavior::FStateTreeDependencyBuilder::Add(TNotNull<const UStruct * > Struct,FStateTreeDependencyBuilder::EAccessType Access)
```

AST · строки 15–34

```
17 Операция — static_assert((int32)EAccessType::ReadOnly == (int32)EMassFragmentAccess::ReadOnly);
18 Операция — static_assert((int32)EAccessType::ReadWrite == (int32)EMassFragmentAccess::ReadWrite);
20 Объявляет — const EMassFragmentAccess FragmentAccess = static_cast<EMassFragmentAccess>(Access);
22 Если (FMassStateTreeDependency* Found = Dependencies.FindByPredicate([Struct](const FMassStateTreeDependency& Other) { return Other.Type == Struct; }))
25   Если (Found->Access != FragmentAccess && Access == EAccessType::ReadWrite)
27     Записывает в Found->Access значение EMassFragmentAccess::ReadWrite
30 Иначе
32   Вызывает Dependencies.Emplace(Struct, FragmentAccess)
```

<a id="sym-28845"></a>

## UE::MassBehavior::FStateTreeDependencyBuilder::Add::__anone22460f80102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeDependency.cpp, строка 22 · function

```
UE::MassBehavior::FStateTreeDependencyBuilder::Add::__anone22460f80102(const FMassStateTreeDependency& Other)
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — [Struct]
22 Возвращает Other.Type == Struct
```

<a id="sym-28846"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 14 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(MassStateTreeProcessor)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-28847"></a>

## UE::MassBehavior::CollectExternalData

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 18 · function

```
bool UE::MassBehavior::CollectExternalData(const FStateTreeExecutionContext & Context,const UStateTree * StateTree,TArrayView<const FStateTreeExternalDataDesc> ExternalDataDescs,TArrayView<FStateTreeDataView> OutDataViews)
```

AST · строки 18–118

```
20 Вызывает CSV_SCOPED_TIMING_STAT(MassStateTreeProcessor, CollectExternalData)
22 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<const FMassStateTreeExecutionContext&>(Context);
23 Объявляет — const FMassEntityManager& EntityManager = MassStateTreeContext.GetEntityManager();
24 Объявляет — const UWorld* World = MassStateTreeContext.GetWorld();
26 Объявляет — bool bFoundAll = true;
27 Объявляет — const FMassEntityView EntityView(EntityManager, MassStateTreeContext.GetEntity());
29 Вызывает check(ExternalDataDescs.Num() == OutDataViews.Num())
31 Цикл — for (int32 Index = 0; Index < ExternalDataDescs.Num(); Index++)
33   Объявляет — const FStateTreeExternalDataDesc& DataDesc = ExternalDataDescs[Index];
34   Если (DataDesc.Struct == nullptr)
36     Переходит к следующей итерации — continue;
39   Если (UE::Mass::IsA<FMassFragment>(DataDesc.Struct))
41     Объявляет — const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(DataDesc.Struct);
42     Объявляет — FStructView Fragment = EntityView.GetFragmentDataStruct(ScriptStruct);
43     Если (Fragment.IsValid())
45       Записывает в OutDataViews[Index] значение FStateTreeDataView(Fragment)
47     Иначе
49       Если (DataDesc.Requirement == EStateTreeExternalDataRequirement::Required)
51         Вызывает UE_LOGF(LogMass, Error, "Missing Fragment: %ls", *GetNameSafe(ScriptStruct))
54         Записывает в bFoundAll значение false
58   Иначе
58     Если (UE::Mass::IsA<FMassSharedFragment>(DataDesc.Struct))
60       Объявляет — const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(DataDesc.Struct);
61       Объявляет — FStructView Fragment = EntityView.GetSharedFragmentDataStruct(ScriptStruct);
62       Если (Fragment.IsValid())
64         Записывает в OutDataViews[Index] значение FStateTreeDataView(Fragment.GetScriptStruct(), Fragment.GetMemory())
66       Иначе
68         Если (DataDesc.Requirement == EStateTreeExternalDataRequirement::Required)
70           Вызывает UE_LOGF(LogMass, Error, "Missing Shared Fragment: %ls", *GetNameSafe(ScriptStruct))
73           Записывает в bFoundAll значение false
77     Иначе
77       Если (UE::Mass::IsA<FMassConstSharedFragment>(DataDesc.Struct))
79         Объявляет — const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(DataDesc.Struct);
80         Объявляет — FConstStructView Fragment = EntityView.GetConstSharedFragmentDataStruct(ScriptStruct);
81         Если (Fragment.IsValid())
83           Записывает в OutDataViews[Index] значение FStateTreeDataView(Fragment.GetScriptStruct(), const_cast<uint8*>(Fragment.GetMemory()))
85         Иначе
87           Если (DataDesc.Requirement == EStateTreeExternalDataRequirement::Required)
89             Вызывает UE_LOGF(LogMass, Error, "Missing Const Shared Fragment: %ls", *GetNameSafe(ScriptStruct))
92             Записывает в bFoundAll значение false
96       Иначе
96         Если (DataDesc.Struct && DataDesc.Struct->IsChildOf(UWorldSubsystem::StaticClass()))
98           Объявляет — const TSubclassOf<UWorldSubsystem> SubClass = Cast<UClass>(const_cast<UStruct*>(ToRawPtr(DataDesc.Struct)));
99           Объявляет — UWorldSubsystem* Subsystem = World->GetSubsystemBase(SubClass);
100           Если (Subsystem)
102             Записывает в OutDataViews[Index] значение FStateTreeDataView(Subsystem)
104           Иначе
106             Если (DataDesc.Requirement == EStateTreeExternalDataRequirement::Required)
108               Вызывает UE_LOGF(LogMass, Error, "Missing Subsystem: %ls", *GetNameSafe(SubClass))
111               Записывает в bFoundAll значение false
117 Возвращает bFoundAll
```

<a id="sym-28848"></a>

## FMassStateTreeExecutionContext::FMassStateTreeExecutionContext

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 122 · function

```
FMassStateTreeExecutionContext::FMassStateTreeExecutionContext(UObject & InOwner,const UStateTree & InStateTree,FStateTreeInstanceData & InInstanceData,FMassExecutionContext & InContext)
```

AST · строки 122–126

```
123 Инициализирует — : FStateTreeExecutionContext(InOwner, InStateTree, InInstanceData, FOnCollectStateTreeExternalData::CreateStatic(UE::MassBehavior::CollectExternalData)) , MassEntityExecutionContext(&InContext)
125 Пустое тело функции.
```

<a id="sym-28849"></a>

## FMassStateTreeExecutionContext::Start

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 128 · function

```
EStateTreeRunStatus FMassStateTreeExecutionContext::Start()
```

AST · строки 128–138

```
130 Вызывает ensureMsgf(Entity.IsValid(), TEXT("The entity is not valid before starting the state tree instance."))
132 Объявляет — FMassExecutionExtension Extension;
133 Записывает в Extension.Entity значение Entity
134 Возвращает FStateTreeExecutionContext::Start(FStateTreeExecutionContext::FStartParameters { .ExecutionExtension = TInstancedStruct<FMassExecutionExtension>::Make(MoveTemp(Extension)) })
```

<a id="sym-28850"></a>

## FMassStateTreeExecutionContext::Start

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 140 · function

```
EStateTreeRunStatus FMassStateTreeExecutionContext::Start(const FInstancedPropertyBag * InitialParameters,int32 RandomSeed)
```

AST · строки 140–154

```
142 Вызывает ensureMsgf(Entity.IsValid(), TEXT("The entity is not valid before starting the state tree instance."))
144 Объявляет — const TOptional<int32> ParamRandomSeed = RandomSeed == -1 ? TOptional<int32>() : RandomSeed;
146 Объявляет — FMassExecutionExtension Extension;
147 Записывает в Extension.Entity значение Entity
148 Возвращает FStateTreeExecutionContext::Start(FStateTreeExecutionContext::FStartParameters { .InitialGlobalParameters = InitialParameters ? InitialParameters->GetValue() : FConstStructView(), .ExecutionExtension = TInstancedStruct<FMassExecutionExtension>::Make(MoveTemp(Extension)), .RandomSeed = ParamRandomSeed })
```

<a id="sym-28851"></a>

## FMassStateTreeExecutionContext::SetEntity

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 156 · function

```
void FMassStateTreeExecutionContext::SetEntity(const FMassEntityHandle InEntity)
```

AST · строки 156–168

```
158 Записывает в Entity значение InEntity
160 Ветка препроцессора — #if WITH_STATETREE_DEBUG
161   Объявляет — const TInstancedStruct<FStateTreeExecutionExtension>& ExecutionExtension = Storage.GetExecutionState().ExecutionExtension;
162   Если (ExecutionExtension.IsValid())
164     Объявляет — const FMassExecutionExtension* Extension = ExecutionExtension.GetPtr<const FMassExecutionExtension>();
165     Вызывает ensureMsgf(Extension && Extension->Entity == Entity, TEXT("Incorrect extension type or the entity handle is different from previous execution."))
```

<a id="sym-28852"></a>

## FMassExecutionExtension::GetInstanceDescription

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 170 · function

```
FString FMassExecutionExtension::GetInstanceDescription(const FContextParameters & Context) const
```

AST · строки 170–173

```
172 Возвращает FString::Printf(TEXT("Entity [%s]"), *Entity.DebugGetDescription())
```

<a id="sym-28853"></a>

## FMassExecutionExtension::OnLinkedStateTreeOverridesSet

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 175 · function

```
void FMassExecutionExtension::OnLinkedStateTreeOverridesSet(const FContextParameters & Context,const FStateTreeReferenceOverrides & Overrides)
```

AST · строки 175–183

```
177 Объявляет — const uint32 NewLinkedStateTreeOverridesHash = GetTypeHash(Overrides);
178 Если (NewLinkedStateTreeOverridesHash != LinkedStateTreeOverridesHash)
180   Записывает в LinkedStateTreeOverridesHash значение NewLinkedStateTreeOverridesHash
```

<a id="sym-28854"></a>

## FMassStateTreeExecutionContext::BeginDelayedTransition

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeExecutionContext.cpp, строка 185 · function

```
void FMassStateTreeExecutionContext::BeginDelayedTransition(const FStateTreeTransitionDelayedState & DelayedState)
```

AST · строки 185–193

```
187 Объявляет — UMassSignalSubsystem* SignalSubsystem = MassEntityExecutionContext->GetMutableSubsystem<UMassSignalSubsystem>();
188 Если (SignalSubsystem != nullptr && Entity.IsSet())
191   Вызывает SignalSubsystem->DelaySignalEntityDeferred(GetMassEntityExecutionContext(), UE::Mass::Signals::DelayedTransitionWakeup, Entity, DelayedState.TimeLeft + KINDA_SMALL_NUMBER)
```

<a id="sym-28855"></a>

## CSV_DEFINE_CATEGORY

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 26 · prototype

```
CSV_DEFINE_CATEGORY(MassStateTreeProcessor,false)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-28856"></a>

## UE::MassBehavior::ForEachEntityInChunk

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 32 · function

```
void UE::MassBehavior::ForEachEntityInChunk(FMassExecutionContext & Context,UMassStateTreeSubsystem & MassStateTreeSubsystem,TFunc && Callback)
```

AST · строки 32–74

```
37 Объявляет — const TArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetMutableFragmentView<FMassStateTreeInstanceFragment>();
38 Объявляет — const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>();
41 Объявляет — const int32 NumEntities = Context.GetNumEntities();
42 Вызывает check(NumEntities > 0)
44 Объявляет — const UStateTree* StateTree = SharedStateTree.StateTree;
46 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
48   Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
49   Объявляет — FMassStateTreeInstanceFragment& StateTreeFragment = StateTreeInstanceList[EntityIt];
50   Объявляет — FStateTreeInstanceData* InstanceData = MassStateTreeSubsystem.GetInstanceData(StateTreeFragment.InstanceHandle);
51   Если (InstanceData != nullptr)
53     Объявляет — const UObject* TraceOwner = Context.GetEntityManagerChecked().GetOwner();
54     Вызывает TRACE_OBJECT(TraceOwner)
55     Вызывает TRACE_INSTANCE(TraceOwner, Entity.AsNumber(), FObjectTrace::GetObjectId(TraceOwner), FMassEntityHandle::StaticStruct(), FString::Printf(TEXT("Entity[%d:%d]"), Entity.Index, Entity.SerialNumber))
57     Объявляет — FMassStateTreeExecutionContext StateTreeContext(MassStateTreeSubsystem, *StateTree, *InstanceData, Context);
58     Вызывает StateTreeContext.SetEntity(Entity)
59     Вызывает StateTreeContext.SetOuterTraceId(Entity.AsNumber())
63     Вызывает CSV_SCOPED_TIMING_STAT(MassStateTreeProcessor, ExternalDataValidation)
65     Если (!ensureMsgf(StateTreeContext.AreContextDataViewsValid(), TEXT("StateTree will not execute due to missing external data.")))
67       Выходит из ближайшего цикла или switch — break;
71     Вызывает Callback(StateTreeContext, StateTreeFragment)
```

<a id="sym-28857"></a>

## UE::MassStateTree::FLinearQueueAllocator::Malloc

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 87 · function

```
void * UE::MassStateTree::FLinearQueueAllocator::Malloc(const SIZE_T Size,const uint32 Alignment)
```

AST · строки 87–90

```
89 Возвращает TConcurrentLinearAllocator<FBlockAllocationTag>::Malloc(Size, Alignment)
```

<a id="sym-28858"></a>

## UE::MassStateTree::FLinearQueueAllocator::Free

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 92 · function

```
void UE::MassStateTree::FLinearQueueAllocator::Free(void * Pointer)
```

AST · строки 92–95

```
94 Вызывает TConcurrentLinearAllocator<FBlockAllocationTag>::Free(Pointer)
```

<a id="sym-28859"></a>

## UMassStateTreeFragmentDestructor::UMassStateTreeFragmentDestructor

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 103 · function

```
UMassStateTreeFragmentDestructor::UMassStateTreeFragmentDestructor()
```

AST · строки 103–110

```
104 Инициализирует — : EntityQuery(*this)
106 Записывает в ExecutionFlags значение static_cast<uint8>(UE::MassStateTree::ExecutionFlags)
107 Вызывает ObservedTypes.Add(FMassStateTreeInstanceFragment::StaticStruct())
108 Записывает в ObservedOperations значение EMassObservedOperationFlags::Remove
109 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-28860"></a>

## UMassStateTreeFragmentDestructor::InitializeInternal

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 112 · function

```
void UMassStateTreeFragmentDestructor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 112–116

```
114 Записывает в SignalSubsystem значение UWorld::GetSubsystem<UMassSignalSubsystem>(Owner.GetWorld())
115 Вызывает Super::InitializeInternal(Owner, EntityManager)
```

<a id="sym-28861"></a>

## UMassStateTreeFragmentDestructor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 118 · function

```
void UMassStateTreeFragmentDestructor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 118–123

```
120 Вызывает EntityQuery.AddRequirement<FMassStateTreeInstanceFragment>(EMassFragmentAccess::ReadWrite)
121 Вызывает EntityQuery.AddConstSharedRequirement<FMassStateTreeSharedFragment>()
122 Вызывает EntityQuery.AddSubsystemRequirement<UMassStateTreeSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-28862"></a>

## UMassStateTreeFragmentDestructor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 125 · function

```
void UMassStateTreeFragmentDestructor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 125–156

```
127 Если (SignalSubsystem == nullptr)
129   Завершает вызов без значения
132 Вызывает EntityQuery.ForEachEntityChunk(Context, [](FMassExecutionContext& Context) { UMassStateTreeSubsystem& MassStateTreeSubsystem = Context.GetMutableSubsystemChecked<UMassStateTreeSubsystem>(); const TArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetMutableFragmentView<FMassStateTreeInstanceFragment>(); UE::MassBehavior::ForEachEntityInChunk(Context, MassStateTreeSubsystem, [](FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment&) { // Stop the tree instance StateTreeExecutionContext.Stop(); }); // Free the StateTree instance memory for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt]; if (StateTreeInstance.InstanceHandle.IsValid()) { MassStateTreeSubsystem.FreeInstanceData(StateTreeInstance.InstanceHandle); StateTreeInstance.InstanceHandle = FMassStateTreeInstanceHandle(); } } })
```

<a id="sym-28863"></a>

## UMassStateTreeFragmentDestructor::Execute::__anon7f5dfc8c0102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 134 · function

```
UMassStateTreeFragmentDestructor::Execute::__anon7f5dfc8c0102(FMassExecutionContext& Context)
```

Лямбда AST · строки 134–155

```
133 Захват лямбды — []
135 Объявляет — UMassStateTreeSubsystem& MassStateTreeSubsystem = Context.GetMutableSubsystemChecked<UMassStateTreeSubsystem>();
136 Объявляет — const TArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetMutableFragmentView<FMassStateTreeInstanceFragment>();
138 Вызывает UE::MassBehavior::ForEachEntityInChunk(Context, MassStateTreeSubsystem, [](FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment&) { // Stop the tree instance StateTreeExecutionContext.Stop(); })
146 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
148   Объявляет — FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt];
149   Если (StateTreeInstance.InstanceHandle.IsValid())
151     Вызывает MassStateTreeSubsystem.FreeInstanceData(StateTreeInstance.InstanceHandle)
152     Записывает в StateTreeInstance.InstanceHandle значение FMassStateTreeInstanceHandle()
```

<a id="sym-28864"></a>

## UMassStateTreeFragmentDestructor::Execute::__anon7f5dfc8c0102::__anon7f5dfc8c0202

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 140 · function

```
UMassStateTreeFragmentDestructor::Execute::__anon7f5dfc8c0102::__anon7f5dfc8c0202(FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment&)
```

Лямбда AST · строки 140–143

```
139 Захват лямбды — []
142 Вызывает StateTreeExecutionContext.Stop()
```

<a id="sym-28865"></a>

## UMassStateTreeActivationProcessor::UMassStateTreeActivationProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 161 · function

```
UMassStateTreeActivationProcessor::UMassStateTreeActivationProcessor()
```

AST · строки 161–168

```
162 Инициализирует — : EntityQuery(*this)
164 Записывает в ExecutionFlags значение static_cast<uint8>(UE::MassStateTree::ExecutionFlags)
165 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::LOD)
166 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Behavior)
167 Записывает в bRequiresGameThreadExecution значение true
```

<a id="sym-28866"></a>

## UMassStateTreeActivationProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 170 · function

```
void UMassStateTreeActivationProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 170–179

```
172 Вызывает EntityQuery.AddRequirement<FMassStateTreeInstanceFragment>(EMassFragmentAccess::ReadWrite)
173 Вызывает EntityQuery.AddConstSharedRequirement<FMassStateTreeSharedFragment>()
174 Вызывает EntityQuery.AddTagRequirement<FMassStateTreeActivatedTag>(EMassFragmentPresence::None)
175 Вызывает EntityQuery.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
176 Вызывает EntityQuery.AddSubsystemRequirement<UMassStateTreeSubsystem>(EMassFragmentAccess::ReadWrite)
178 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-28867"></a>

## UMassStateTreeActivationProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 181 · function

```
void UMassStateTreeActivationProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & ExecutionContext)
```

AST · строки 181–247

```
183 Объявляет — UMassSignalSubsystem& SignalSubsystem = ExecutionContext.GetMutableSubsystemChecked<UMassSignalSubsystem>();
185 Объявляет — const UMassBehaviorSettings* BehaviorSettings = GetDefault<UMassBehaviorSettings>();
186 Вызывает check(BehaviorSettings)
190 Объявляет — const double TimeInSeconds = EntityManager.GetWorld()->GetTimeSeconds();
192 Объявляет — TArray<FMassEntityHandle> EntitiesToSignal;
193 Объявляет — int32 ActivationCounts[EMassLOD::Max] {0,0,0,0};
195 Вызывает EntityQuery.ForEachEntityChunk(ExecutionContext, [&EntitiesToSignal, &ActivationCounts, MaxActivationsPerLOD = BehaviorSettings->MaxActivationsPerLOD, TimeInSeconds](FMassExecutionContext& Context) { UMassStateTreeSubsystem& MassStateTreeSubsystem = Context.GetMutableSubsystemChecked<UMassStateTreeSubsystem>(); const int32 NumEntities = Context.GetNumEntities(); const EMassLOD::Type ChunkLOD = FMassSimulationVariableTickChunkFragment::GetChunkLOD(Context); checkf(ChunkLOD != EMassLOD::Type::Max, TEXT("Attempting to activate a state tree with an uninitialized LOD")); // Check if we already reached the maximum for this frame if (ActivationCounts[ChunkLOD] > MaxActivationsPerLOD[ChunkLOD]) { return; } ActivationCounts[ChunkLOD] += NumEntities; const TArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetMutableFragmentView<FMassStateTreeInstanceFragment>(); const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>(); // Allocate and initialize the StateTree instance memory for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt]; StateTreeInstance.InstanceHandle = MassStateTreeSubsystem.AllocateInstanceData(SharedStateTree.StateTree); } // Start StateTree. This may do substantial amount of work, as we select and enter the first state. UE::MassBehavior::ForEachEntityInChunk(Context, MassStateTreeSubsystem, [TimeInSeconds](FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment& StateTreeFragment) { // Start the tree instance StateTreeExecutionContext.Start(); StateTreeFragment.LastUpdateTimeInSeconds = TimeInSeconds; }); // Adding a tag on each entity to remember we have sent the state tree initialization signal for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { const FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt]; if (StateTreeInstance.InstanceHandle.IsValid()) { const FMassEntityHandle Entity = Context.GetEntity(EntityIt); Context.Defer().AddTag<FMassStateTreeActivatedTag>(Entity); EntitiesToSignal.Add(Entity); } } })
243 Если (EntitiesToSignal.Num())
245   Вызывает SignalSubsystem.SignalEntities(UE::Mass::Signals::StateTreeActivate, EntitiesToSignal)
```

<a id="sym-28868"></a>

## UMassStateTreeActivationProcessor::Execute::__anon7f5dfc8c0302

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 197 · function

```
UMassStateTreeActivationProcessor::Execute::__anon7f5dfc8c0302(FMassExecutionContext& Context)
```

Лямбда AST · строки 197–240

```
196 Захват лямбды — [&EntitiesToSignal, &ActivationCounts, MaxActivationsPerLOD = BehaviorSettings->MaxActivationsPerLOD, TimeInSeconds]
198 Объявляет — UMassStateTreeSubsystem& MassStateTreeSubsystem = Context.GetMutableSubsystemChecked<UMassStateTreeSubsystem>();
199 Объявляет — const int32 NumEntities = Context.GetNumEntities();
200 Объявляет — const EMassLOD::Type ChunkLOD = FMassSimulationVariableTickChunkFragment::GetChunkLOD(Context);
201 Вызывает checkf(ChunkLOD != EMassLOD::Type::Max, TEXT("Attempting to activate a state tree with an uninitialized LOD"))
204 Если (ActivationCounts[ChunkLOD] > MaxActivationsPerLOD[ChunkLOD])
206   Завершает вызов без значения
208 Обновляет ActivationCounts[ChunkLOD] операцией += с NumEntities
210 Объявляет — const TArrayView<FMassStateTreeInstanceFragment> StateTreeInstanceList = Context.GetMutableFragmentView<FMassStateTreeInstanceFragment>();
211 Объявляет — const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>();
214 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
216   Объявляет — FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt];
217   Записывает в StateTreeInstance.InstanceHandle значение MassStateTreeSubsystem.AllocateInstanceData(SharedStateTree.StateTree)
221 Вызывает UE::MassBehavior::ForEachEntityInChunk(Context, MassStateTreeSubsystem, [TimeInSeconds](FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment& StateTreeFragment) { // Start the tree instance StateTreeExecutionContext.Start(); StateTreeFragment.LastUpdateTimeInSeconds = TimeInSeconds; })
230 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
232   Объявляет — const FMassStateTreeInstanceFragment& StateTreeInstance = StateTreeInstanceList[EntityIt];
233   Если (StateTreeInstance.InstanceHandle.IsValid())
235     Объявляет — const FMassEntityHandle Entity = Context.GetEntity(EntityIt);
236     Вызывает Context.Defer().AddTag<FMassStateTreeActivatedTag>(Entity)
237     Вызывает EntitiesToSignal.Add(Entity)
```

<a id="sym-28869"></a>

## UMassStateTreeActivationProcessor::Execute::__anon7f5dfc8c0302::__anon7f5dfc8c0402

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 223 · function

```
UMassStateTreeActivationProcessor::Execute::__anon7f5dfc8c0302::__anon7f5dfc8c0402(FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment& StateTreeFragment)
```

Лямбда AST · строки 223–227

```
222 Захват лямбды — [TimeInSeconds]
225 Вызывает StateTreeExecutionContext.Start()
226 Записывает в StateTreeFragment.LastUpdateTimeInSeconds значение TimeInSeconds
```

<a id="sym-28870"></a>

## UMassStateTreeProcessor::UMassStateTreeProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 252 · function

```
UMassStateTreeProcessor::UMassStateTreeProcessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 252–271

```
253 Инициализирует — : Super(ObjectInitializer)
255 Записывает в bRequiresGameThreadExecution значение bProcessEntitiesInParallel
257 Записывает в ExecutionFlags значение static_cast<uint8>(UE::MassStateTree::ExecutionFlags)
258 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::Behavior
263 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SyncWorldToMass)
264 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Tasks)
266 Если (UE::Mass::StateTree::bDynamicSTProcessorsEnabled)
268   Записывает в bAutoRegisterWithProcessingPhases значение false
269   Записывает в bAllowMultipleInstances значение true
```

<a id="sym-28871"></a>

## UMassStateTreeProcessor::InitializeInternal

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 273 · function

```
void UMassStateTreeProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 273–301

```
275 Вызывает Super::InitializeInternal(Owner, EntityManager)
277 Объявляет — UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(Owner.GetWorld());
279 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::StateTreeActivate)
280 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::LookAtFinished)
281 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::NewStateTreeTaskRequired)
282 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::StandTaskFinished)
283 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::DelayedTransitionWakeup)
286 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SmartObjectRequestCandidates)
287 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SmartObjectCandidatesReady)
288 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SmartObjectInteractionDone)
289 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::SmartObjectInteractionAborted)
291 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::FollowPointPathStart)
292 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::FollowPointPathDone)
293 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::CurrentLaneChanged)
295 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::AnnotationTagsChanged)
297 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::HitReceived)
300 Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::ContextualAnimTaskFinished)
```

<a id="sym-28872"></a>

## UMassStateTreeProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 303 · function

```
void UMassStateTreeProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 303–311

```
305 Вызывает EntityQuery.AddRequirement<FMassStateTreeInstanceFragment>(EMassFragmentAccess::ReadWrite)
306 Вызывает EntityQuery.AddConstSharedRequirement<FMassStateTreeSharedFragment>()
307 Вызывает EntityQuery.AddSubsystemRequirement<UMassStateTreeSubsystem>(EMassFragmentAccess::ReadWrite)
308 Вызывает EntityQuery.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
310 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-28873"></a>

## UMassStateTreeProcessor::SignalEntities

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 313 · function

```
void UMassStateTreeProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup & EntitySignals)
```

AST · строки 313–407

```
315 Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetMutableSubsystemChecked<UMassSignalSubsystem>();
317 Вызывает QUICK_SCOPE_CYCLE_COUNTER(StateTreeProcessor_Run)
318 Вызывает CSV_SCOPED_TIMING_STAT(MassStateTreeProcessor, Execute)
320 Объявляет — const double TimeInSeconds = EntityManager.GetWorld()->GetTimeSeconds();
322 Объявляет — auto TickFunc = [TimeInSeconds, &EntitySignals](FMassExecutionContext& ExecutionContext, TFunctionRef<void(FMassEntityHandle)> AddEntityToSignalFunc) { // Keep stats regarding the amount of tree instances ticked per frame CSV_CUSTOM_STAT(MassStateTreeProcessor, NumTickedStateTree, ExecutionContext.GetNumEntities(), ECsvCustomStatOp::Accumulate); UMassStateTreeSubsystem& MassStateTreeSubsystem = ExecutionContext.GetMutableSubsystemChecked<UMassStateTreeSubsystem>(); UE::MassBehavior::ForEachEntityInChunk(ExecutionContext, MassStateTreeSubsystem, [TimeInSeconds, AddEntityToSignalFunc, &EntitySignals, &MassStateTreeSubsystem] (FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment& StateTreeFragment) { // Compute adjusted delta time const float AdjustedDeltaTime = FloatCastChecked<float>(TimeInSeconds - StateTreeFragment.LastUpdateTimeInSeconds, /* Precision */ 1./256.); StateTreeFragment.LastUpdateTimeInSeconds = TimeInSeconds; #if WITH_MASSGAMEPLAY_DEBUG const FMassEntityHandle Entity = StateTreeExecutionContext.GetEntity(); if (UE::Mass::Debug::IsDebuggingEntity(Entity)) { TArray<FName> Signals; EntitySignals.GetSignalsForEntity(Entity, Signals); FString SignalsString; for (const FName& SignalName : Signals) { if (!SignalsString.IsEmpty()) { SignalsString += TEXT(", "); } SignalsString += SignalName.ToString(); } UE_VLOG_UELOG(&MassStateTreeSubsystem, LogStateTree, Log, TEXT("%s: Ticking StateTree because of signals: %s"), *Entity.DebugGetDescription(), *SignalsString); } #endif // WITH_MASSGAMEPLAY_DEBUG // Tick the tree instance StateTreeExecutionContext.Tick(AdjustedDeltaTime); // When last tick status is different from "Running", the state tree need to be tick again // For performance reason, tick again to see if we could find a new state right away instead of waiting the next frame. if (StateTreeExecutionContext.GetLastTickStatus() != EStateTreeRunStatus::Running) { StateTreeExecutionContext.Tick(0.0f); // Could not find new state yet, try again next frame if (StateTreeExecutionContext.GetLastTickStatus() != EStateTreeRunStatus::Running) { AddEntityToSignalFunc(StateTreeExecutionContext.GetEntity()); } } }); };
374 Объявляет — TArray<FMassEntityHandle, FNonconcurrentLinearArrayAllocator> EntitiesToSignal;
375 Если (bProcessEntitiesInParallel)
377   Объявляет — UE::TConsumeAllMpmcQueue<FMassEntityHandle, UE::MassStateTree::FLinearQueueAllocator> EntitiesToSignalQueue;
379   Вызывает EntityQuery.ParallelForEachEntityChunk(Context, [TickFunc, &EntitiesToSignalQueue](FMassExecutionContext& ExecutionContext) { TickFunc(ExecutionContext, [&EntitiesToSignalQueue](FMassEntityHandle Entity) { EntitiesToSignalQueue.ProduceItem(Entity); }); })
387   Вызывает EntitiesToSignalQueue.ConsumeAllFifo([&EntitiesToSignal](FMassEntityHandle&& Entity) { EntitiesToSignal.Add(MoveTemp(Entity)); })
392 Иначе
394   Вызывает EntityQuery.ForEachEntityChunk(Context, [TickFunc, &EntitiesToSignal](FMassExecutionContext& ExecutionContext) { TickFunc(ExecutionContext, [&EntitiesToSignal](FMassEntityHandle Entity) { EntitiesToSignal.Add(Entity); }); })
403 Если (EntitiesToSignal.Num() > 0)
405   Вызывает SignalSubsystem.SignalEntities(UE::Mass::Signals::NewStateTreeTaskRequired, EntitiesToSignal)
```

<a id="sym-28874"></a>

## UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0502

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 323 · function

```
UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0502(FMassExecutionContext& ExecutionContext, TFunctionRef<void(FMassEntityHandle)> AddEntityToSignalFunc)
```

Лямбда AST · строки 323–372

```
322 Захват лямбды — [TimeInSeconds, &EntitySignals]
325 Вызывает CSV_CUSTOM_STAT(MassStateTreeProcessor, NumTickedStateTree, ExecutionContext.GetNumEntities(), ECsvCustomStatOp::Accumulate)
327 Объявляет — UMassStateTreeSubsystem& MassStateTreeSubsystem = ExecutionContext.GetMutableSubsystemChecked<UMassStateTreeSubsystem>();
329 Вызывает UE::MassBehavior::ForEachEntityInChunk(ExecutionContext, MassStateTreeSubsystem, [TimeInSeconds, AddEntityToSignalFunc, &EntitySignals, &MassStateTreeSubsystem] (FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment& StateTreeFragment) { // Compute adjusted delta time const float AdjustedDeltaTime = FloatCastChecked<float>(TimeInSeconds - StateTreeFragment.LastUpdateTimeInSeconds, /* Precision */ 1./256.); StateTreeFragment.LastUpdateTimeInSeconds = TimeInSeconds; #if WITH_MASSGAMEPLAY_DEBUG const FMassEntityHandle Entity = StateTreeExecutionContext.GetEntity(); if (UE::Mass::Debug::IsDebuggingEntity(Entity)) { TArray<FName> Signals; EntitySignals.GetSignalsForEntity(Entity, Signals); FString SignalsString; for (const FName& SignalName : Signals) { if (!SignalsString.IsEmpty()) { SignalsString += TEXT(", "); } SignalsString += SignalName.ToString(); } UE_VLOG_UELOG(&MassStateTreeSubsystem, LogStateTree, Log, TEXT("%s: Ticking StateTree because of signals: %s"), *Entity.DebugGetDescription(), *SignalsString); } #endif // WITH_MASSGAMEPLAY_DEBUG // Tick the tree instance StateTreeExecutionContext.Tick(AdjustedDeltaTime); // When last tick status is different from "Running", the state tree need to be tick again // For performance reason, tick again to see if we could find a new state right away instead of waiting the next frame. if (StateTreeExecutionContext.GetLastTickStatus() != EStateTreeRunStatus::Running) { StateTreeExecutionContext.Tick(0.0f); // Could not find new state yet, try again next frame if (StateTreeExecutionContext.GetLastTickStatus() != EStateTreeRunStatus::Running) { AddEntityToSignalFunc(StateTreeExecutionContext.GetEntity()); } } })
```

<a id="sym-28875"></a>

## UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0502::__anon7f5dfc8c0602

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 332 · function

```
UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0502::__anon7f5dfc8c0602(FMassStateTreeExecutionContext& StateTreeExecutionContext, FMassStateTreeInstanceFragment& StateTreeFragment)
```

Лямбда AST · строки 332–371

```
330 Захват лямбды — [TimeInSeconds, AddEntityToSignalFunc, &EntitySignals, &MassStateTreeSubsystem]
334 Объявляет — const float AdjustedDeltaTime = FloatCastChecked<float>(TimeInSeconds - StateTreeFragment.LastUpdateTimeInSeconds, /* Precision */ 1./256.);
335 Записывает в StateTreeFragment.LastUpdateTimeInSeconds значение TimeInSeconds
337 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
338   Объявляет — const FMassEntityHandle Entity = StateTreeExecutionContext.GetEntity();
339   Если (UE::Mass::Debug::IsDebuggingEntity(Entity))
341     Объявляет — TArray<FName> Signals;
342     Вызывает EntitySignals.GetSignalsForEntity(Entity, Signals)
343     Объявляет — FString SignalsString;
344     Перебор — for (const FName& SignalName : Signals)
346       Если (!SignalsString.IsEmpty())
348         Обновляет SignalsString операцией += с TEXT(", ")
350       Обновляет SignalsString операцией += с SignalName.ToString()
352     Вызывает UE_VLOG_UELOG(&MassStateTreeSubsystem, LogStateTree, Log, TEXT("%s: Ticking StateTree because of signals: %s"), *Entity.DebugGetDescription(), *SignalsString)
357 Вызывает StateTreeExecutionContext.Tick(AdjustedDeltaTime)
361 Если (StateTreeExecutionContext.GetLastTickStatus() != EStateTreeRunStatus::Running)
363   Вызывает StateTreeExecutionContext.Tick(0.0f)
366   Если (StateTreeExecutionContext.GetLastTickStatus() != EStateTreeRunStatus::Running)
368     Вызывает AddEntityToSignalFunc(StateTreeExecutionContext.GetEntity())
```

<a id="sym-28876"></a>

## UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0702

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 380 · function

```
UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0702(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 380–385

```
379 Захват лямбды — [TickFunc, &EntitiesToSignalQueue]
381 Вызывает TickFunc(ExecutionContext, [&EntitiesToSignalQueue](FMassEntityHandle Entity) { EntitiesToSignalQueue.ProduceItem(Entity); })
```

<a id="sym-28877"></a>

## UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0702::__anon7f5dfc8c0802

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 382 · function

```
UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0702::__anon7f5dfc8c0802(FMassEntityHandle Entity)
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [&EntitiesToSignalQueue]
383 Вызывает EntitiesToSignalQueue.ProduceItem(Entity)
```

<a id="sym-28878"></a>

## UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0902

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 388 · function

```
UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0902(FMassEntityHandle&& Entity)
```

Лямбда AST · строки 388–390

```
387 Захват лямбды — [&EntitiesToSignal]
389 Вызывает EntitiesToSignal.Add(MoveTemp(Entity))
```

<a id="sym-28879"></a>

## UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0a02

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 395 · function

```
UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0a02(FMassExecutionContext& ExecutionContext)
```

Лямбда AST · строки 395–400

```
394 Захват лямбды — [TickFunc, &EntitiesToSignal]
396 Вызывает TickFunc(ExecutionContext, [&EntitiesToSignal](FMassEntityHandle Entity) { EntitiesToSignal.Add(Entity); })
```

<a id="sym-28880"></a>

## UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0a02::__anon7f5dfc8c0b02

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 397 · function

```
UMassStateTreeProcessor::SignalEntities::__anon7f5dfc8c0a02::__anon7f5dfc8c0b02(FMassEntityHandle Entity)
```

Лямбда AST · строки 397–399

```
396 Захват лямбды — [&EntitiesToSignal]
398 Вызывает EntitiesToSignal.Add(Entity)
```

<a id="sym-28881"></a>

## UMassStateTreeProcessor::SetExecutionRequirements

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 409 · function

```
void UMassStateTreeProcessor::SetExecutionRequirements(const FMassFragmentRequirements & FragmentRequirements,const FMassSubsystemRequirements & SubsystemRequirements)
```

AST · строки 409–418

```
412 Если (!ensureMsgf(IsInitialized() == false, TEXT("%hs: calling after processor's initialization is not supported."), __FUNCTION__))
414   Завершает вызов без значения
416 Вызывает FragmentRequirements.ExportRequirements(ExecutionRequirements)
417 Вызывает SubsystemRequirements.ExportRequirements(ExecutionRequirements)
```

<a id="sym-28882"></a>

## UMassStateTreeProcessor::ExportRequirements

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 420 · function

```
void UMassStateTreeProcessor::ExportRequirements(FMassExecutionRequirements & OutRequirements) const
```

AST · строки 420–424

```
422 Вызывает Super::ExportRequirements(OutRequirements)
423 Вызывает OutRequirements.Append(ExecutionRequirements)
```

<a id="sym-28883"></a>

## UMassStateTreeProcessor::AddHandledStateTree

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 426 · function

```
void UMassStateTreeProcessor::AddHandledStateTree(TNotNull<const UStateTree * > StateTree)
```

AST · строки 426–437

```
428 Вызывает HandledStateTrees.AddUnique(StateTree)
431 Вызывает EntityQuery.ClearChunkFilter()
432 Вызывает EntityQuery.SetChunkFilter([HandledStateTreesCopy = HandledStateTrees](const FMassExecutionContext& Context) -> bool { const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>(); return HandledStateTreesCopy.Find(SharedStateTree.StateTree) != INDEX_NONE; })
```

<a id="sym-28884"></a>

## UMassStateTreeProcessor::AddHandledStateTree::__anon7f5dfc8c0c02

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeProcessors.cpp, строка 433 · function

```
bool UMassStateTreeProcessor::AddHandledStateTree::__anon7f5dfc8c0c02(const FMassExecutionContext& Context)
```

Лямбда AST · строки 433–436

```
432 Захват лямбды — [HandledStateTreesCopy = HandledStateTrees]
434 Объявляет — const FMassStateTreeSharedFragment& SharedStateTree = Context.GetConstSharedFragment<FMassStateTreeSharedFragment>();
435 Возвращает HandledStateTreesCopy.Find(SharedStateTree.StateTree) != INDEX_NONE
```

<a id="sym-28885"></a>

## UMassStateTreeSchema::IsStructAllowed

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSchema.cpp, строка 20 · function

```
bool UMassStateTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 20–31

```
23 Возвращает InScriptStruct->IsChildOf(FMassStateTreeEvaluatorBase::StaticStruct()) || InScriptStruct->IsChildOf(FMassStateTreeTaskBase::StaticStruct()) || InScriptStruct->IsChildOf(FMassStateTreeConditionBase::StaticStruct()) || InScriptStruct->IsChildOf(FMassStateTreePropertyFunctionBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeEvaluatorCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeConditionCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeConsiderationCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreePropertyFunctionCommonBase::StaticStruct())
```

<a id="sym-28886"></a>

## UMassStateTreeSchema::IsExternalItemAllowed

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSchema.cpp, строка 33 · function

```
bool UMassStateTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

AST · строки 33–40

```
36 Возвращает InStruct.IsChildOf(UWorldSubsystem::StaticClass()) || UE::Mass::IsA<FMassFragment>(&InStruct) || UE::Mass::IsA<FMassSharedFragment>(&InStruct) || UE::Mass::IsA<FMassConstSharedFragment>(&InStruct)
```

<a id="sym-28887"></a>

## UMassStateTreeSchema::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSchema.cpp, строка 42 · function

```
bool UMassStateTreeSchema::Link(FStateTreeLinker & Linker)
```

AST · строки 42–96

```
44 Вызывает Dependencies.Empty()
45 Объявляет — UE::MassBehavior::FStateTreeDependencyBuilder Builder(Dependencies);
47 Объявляет — auto BuildDependencies = [&Builder](const UStateTree* StateTree) { for (FConstStructView Node : StateTree->GetNodes()) { if (const FMassStateTreeEvaluatorBase* Evaluator = Node.GetPtr<const FMassStateTreeEvaluatorBase>()) { Evaluator->GetDependencies(Builder); } else if (const FMassStateTreeTaskBase* Task = Node.GetPtr<const FMassStateTreeTaskBase>()) { Task->GetDependencies(Builder); } else if (const FMassStateTreeConditionBase* Condition = Node.GetPtr<const FMassStateTreeConditionBase>()) { Condition->GetDependencies(Builder); } else if (const FMassStateTreePropertyFunctionBase* PropertyFunction = Node.GetPtr<const FMassStateTreePropertyFunctionBase>()) { PropertyFunction->GetDependencies(Builder); } } };
70 Объявляет — TArray<const UStateTree*, TInlineAllocator<4>> StateTrees;
71 Вызывает StateTrees.Add(CastChecked<const UStateTree>(GetOuter()))
72 Цикл — for (int32 Index = 0; Index < StateTrees.Num(); ++Index)
74   Объявляет — const UStateTree* StateTree = StateTrees[Index];
75   Вызывает BuildDependencies(StateTree)
78   Перебор — for (const FCompactStateTreeState& State : StateTree->GetStates())
80     Если (State.LinkedAsset && State.Type == EStateTreeStateType::LinkedAsset)
82       Вызывает StateTrees.AddUnique(State.LinkedAsset)
87 Ветка препроцессора — #if UE_WITH_MASS_STATETREE_DEPENDENCIES_DEBUG
88   Перебор — for (const FStateTreeExternalDataDesc& Desc : Linker.GetExternalDataDescs())
90     Объявляет — const bool bContains = Dependencies.ContainsByPredicate([&Desc](const FMassStateTreeDependency& Other) { return Desc.Struct == Other.Type; });
91     Вызывает ensureMsgf(bContains, TEXT("Tree %s is missing a mass dependency"), *StateTree->GetPathName())
95 Возвращает true
```

<a id="sym-28888"></a>

## UMassStateTreeSchema::Link::__anon6a53f7ca0102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSchema.cpp, строка 48 · function

```
UMassStateTreeSchema::Link::__anon6a53f7ca0102(const UStateTree* StateTree)
```

Лямбда AST · строки 48–68

```
47 Захват лямбды — [&Builder]
49 Перебор — for (FConstStructView Node : StateTree->GetNodes())
51   Если (const FMassStateTreeEvaluatorBase* Evaluator = Node.GetPtr<const FMassStateTreeEvaluatorBase>())
53     Вызывает Evaluator->GetDependencies(Builder)
55   Иначе
55     Если (const FMassStateTreeTaskBase* Task = Node.GetPtr<const FMassStateTreeTaskBase>())
57       Вызывает Task->GetDependencies(Builder)
59     Иначе
59       Если (const FMassStateTreeConditionBase* Condition = Node.GetPtr<const FMassStateTreeConditionBase>())
61         Вызывает Condition->GetDependencies(Builder)
63       Иначе
63         Если (const FMassStateTreePropertyFunctionBase* PropertyFunction = Node.GetPtr<const FMassStateTreePropertyFunctionBase>())
65           Вызывает PropertyFunction->GetDependencies(Builder)
```

<a id="sym-28889"></a>

## UMassStateTreeSchema::Link::__anon6a53f7ca0202

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSchema.cpp, строка 90 · function

```
UMassStateTreeSchema::Link::__anon6a53f7ca0202(const FMassStateTreeDependency& Other)
```

Лямбда AST · строки 90–90

```
90 Захват лямбды — [&Desc]
90 Возвращает Desc.Struct == Other.Type
```

<a id="sym-28890"></a>

## UMassStateTreeSubsystem::Initialize

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSubsystem.cpp, строка 26 · function

```
void UMassStateTreeSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 26–43

```
28 Вызывает Super::Initialize(Collection)
30 Объявляет — UMassEntitySubsystem* EntitySubsystem = Collection.InitializeDependency<UMassEntitySubsystem>();
31 Вызывает check(EntitySubsystem)
32 Записывает в ĘntityManager значение EntitySubsystem->GetMutableEntityManager().AsShared()
34 Объявляет — const UMassBehaviorSettings* BehaviorSettings = GetDefault<UMassBehaviorSettings>();
35 Вызывает check(BehaviorSettings)
37 Объявляет — UClass* LoadedClass = BehaviorSettings->DynamicStateTreeProcessorClass.LoadSynchronous();
38 Записывает в DynamicProcessorClass значение LoadedClass ? LoadedClass : UMassStateTreeProcessor::StaticClass()
42 Записывает в SimulationSubsystem значение Collection.InitializeDependency<UMassSimulationSubsystem>()
```

<a id="sym-28891"></a>

## UMassStateTreeSubsystem::AllocateInstanceData

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSubsystem.cpp, строка 45 · function

```
FMassStateTreeInstanceHandle UMassStateTreeSubsystem::AllocateInstanceData(const UStateTree * StateTree)
```

AST · строки 45–74

```
47 Если (StateTree == nullptr)
49   Возвращает FMassStateTreeInstanceHandle()
52 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstanceDataMTDetector)
53 Объявляет — int32 Index = 0;
54 Если (InstanceDataFreelist.Num() > 0)
56   Записывает в Index значение InstanceDataFreelist.Pop()
58 Иначе
60   Записывает в Index значение InstanceDataArray.Num()
61   Вызывает InstanceDataArray.AddDefaulted()
64 Объявляет — FMassStateTreeInstanceDataItem& Item = InstanceDataArray[Index];
65 Вызывает Item.InstanceData.Reset()
67 Если (UE::Mass::StateTree::bDynamicSTProcessorsEnabled && StateTreeToProcessor.Find(StateTree) == nullptr)
70   Вызывает CreateProcessorForStateTree(StateTree)
73 Возвращает FMassStateTreeInstanceHandle::Make(Index, Item.Generation)
```

<a id="sym-28892"></a>

## UMassStateTreeSubsystem::FreeInstanceData

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSubsystem.cpp, строка 76 · function

```
void UMassStateTreeSubsystem::FreeInstanceData(const FMassStateTreeInstanceHandle Handle)
```

AST · строки 76–89

```
78 Если (!IsValidHandle(Handle))
80   Завершает вызов без значения
83 Вызывает UE_MT_SCOPED_WRITE_ACCESS(InstanceDataMTDetector)
84 Объявляет — FMassStateTreeInstanceDataItem& Item = InstanceDataArray[Handle.GetIndex()];
85 Вызывает Item.InstanceData.Reset()
86 Операция — Item.Generation++
88 Вызывает InstanceDataFreelist.Add(Handle.GetIndex())
```

<a id="sym-28893"></a>

## UMassStateTreeSubsystem::CreateProcessorForStateTree

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeSubsystem.cpp, строка 91 · function

```
void UMassStateTreeSubsystem::CreateProcessorForStateTree(TNotNull<const UStateTree * > StateTree)
```

AST · строки 91–176

```
93 Объявляет — const UMassStateTreeSchema* StateTreeSchema = Cast<UMassStateTreeSchema>(StateTree->GetSchema());
95 Объявляет — FMassSubsystemRequirements SubsystemRequirements;
96 Объявляет — FMassFragmentRequirements FragmentRequirements(ĘntityManager);
98 Если (ensure(StateTreeSchema))
100   Объявляет — const TConstArrayView<FMassStateTreeDependency> DependenciesView = StateTreeSchema->GetDependencies();
101   Если (DependenciesView.Num())
106     Перебор — for (const FMassStateTreeDependency& Dependency : DependenciesView)
108       Если (Dependency.Type)
110         Если (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(Dependency.Type.Get()))
112           Если (UE::Mass::IsA<FMassFragment>(Dependency.Type))
114             Вызывает FragmentRequirements.AddRequirement(ScriptStruct, Dependency.Access)
116           Иначе
116             Если (UE::Mass::IsA<FMassTag>(Dependency.Type))
118               Вызывает FragmentRequirements.AddTagRequirement(*ScriptStruct, EMassFragmentPresence::All)
120             Иначе
120               Если (UE::Mass::IsA<FMassChunkFragment>(Dependency.Type))
122                 Вызывает FragmentRequirements.AddChunkRequirement(ScriptStruct, Dependency.Access)
124               Иначе
124                 Если (UE::Mass::IsA<FMassSharedFragment>(Dependency.Type))
126                   Вызывает FragmentRequirements.AddSharedRequirement(ScriptStruct, Dependency.Access)
128                 Иначе
128                   Если (UE::Mass::IsA<FMassConstSharedFragment>(Dependency.Type))
130                     Вызывает FragmentRequirements.AddConstSharedRequirement(ScriptStruct)
132                   Иначе
134                     Вызывает UE_LOGF(LogMassBehavior, Error, "Unhandled Mass State Tree dependency %ls", *Dependency.Type->GetName())
137         Иначе
137           Если (Dependency.Type->IsChildOf(USubsystem::StaticClass()))
139             Вызывает check(ĘntityManager)
140             Объявляет — TSubclassOf<USubsystem> SubsystemClass = Cast<UClass>(const_cast<UStruct*>(Dependency.Type.Get()));
141             Вызывает SubsystemRequirements.AddSubsystemRequirement(SubsystemClass, Dependency.Access, ĘntityManager.ToSharedRef())
143           Иначе
145             Вызывает UE_LOGF(LogMassBehavior, Error, "Unhandled Mass State Tree dependency user-type %ls", *Dependency.Type->GetName())
152 Объявляет — UMassStateTreeProcessor* DynamicProcessor = nullptr;
154 Объявляет — const uint32 DependenciesHash = HashCombine(GetTypeHash(FragmentRequirements), GetTypeHash(SubsystemRequirements));
155 Объявляет — TObjectPtr<UMassStateTreeProcessor>& ExistingProcessor = RequirementsHashToProcessor.FindOrAddByHash(DependenciesHash, DependenciesHash);
157 Если (ExistingProcessor == nullptr)
159   Записывает в DynamicProcessor значение NewObject<UMassStateTreeProcessor>(this, DynamicProcessorClass)
160   Вызывает checkf(DynamicProcessor, TEXT("Failed to spawn an instance of %s"), *GetNameSafe(DynamicProcessorClass))
161   Вызывает DynamicProcessor->SetExecutionRequirements(FragmentRequirements, SubsystemRequirements)
162   Вызывает DynamicProcessor->CallInitialize(this, ĘntityManager.ToSharedRef())
164   Вызывает SimulationSubsystem->RegisterDynamicProcessor(*DynamicProcessor)
166   Записывает в ExistingProcessor значение DynamicProcessor
168 Иначе
170   Записывает в DynamicProcessor значение ExistingProcessor
173 Вызывает DynamicProcessor->AddHandledStateTree(StateTree)
175 Вызывает StateTreeToProcessor.Add(StateTree, DynamicProcessor)
```

<a id="sym-28894"></a>

## UMassStateTreeTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeTrait.cpp, строка 16 · function

```
void UMassStateTreeTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 16–52

```
18 Объявляет — const EProcessorExecutionFlags WorldExecutionFlags = UE::Mass::Utils::DetermineProcessorExecutionFlags(&World);
19 Если (!EnumHasAnyFlags(WorldExecutionFlags, UE::MassStateTree::ExecutionFlags))
21   Вызывает UE_VLOG_UELOG(&World, LogMassBehavior, Verbose, TEXT("StateTree doesn't run on the current execution mode '%s'"), *UEnum::GetValueAsString(WorldExecutionFlags))
22   Завершает вызов без значения
25 Объявляет — FMassEntityManager& EntityManager = UE::Mass::Utils::GetEntityManagerChecked(World);
27 Объявляет — UMassStateTreeSubsystem* MassStateTreeSubsystem = World.GetSubsystem<UMassStateTreeSubsystem>();
28 Если (!MassStateTreeSubsystem && !BuildContext.IsInspectingData())
30   Вызывает UE_VLOG_UELOG(&World, LogMassBehavior, Error, TEXT("Failed to get Mass StateTree Subsystem."))
31   Завершает вызов без значения
34 Если (!StateTree && !BuildContext.IsInspectingData())
36   Вызывает UE_VLOG_UELOG(MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree asset is not set or unavailable."))
37   Завершает вызов без значения
39 Если (StateTree != nullptr && !BuildContext.IsInspectingData() && !StateTree->IsReadyToRun())
41   Вызывает UE_VLOG_UELOG(MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree asset is ready to run."))
42   Завершает вызов без значения
45 Объявляет — FMassStateTreeSharedFragment SharedStateTree;
46 Записывает в SharedStateTree.StateTree значение StateTree
48 Объявляет — const FConstSharedStruct StateTreeFragment = EntityManager.GetOrCreateConstSharedFragment(SharedStateTree);
49 Вызывает BuildContext.AddConstSharedFragment(StateTreeFragment)
51 Вызывает BuildContext.AddFragment<FMassStateTreeInstanceFragment>()
```

<a id="sym-28895"></a>

## UMassStateTreeTrait::ValidateTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassStateTreeTrait.cpp, строка 54 · function

```
bool UMassStateTreeTrait::ValidateTemplate(const FMassEntityTemplateBuildContext & BuildContext,const UWorld & World,FAdditionalTraitRequirements & OutTraitRequirements) const
```

AST · строки 54–132

```
56 Объявляет — constexpr EProcessorExecutionFlags ExecutionFlags(EProcessorExecutionFlags::Standalone | EProcessorExecutionFlags::Server);
57 Объявляет — const EProcessorExecutionFlags WorldExecutionFlags = UE::Mass::Utils::DetermineProcessorExecutionFlags(&World);
58 Если (!EnumHasAnyFlags(WorldExecutionFlags, ExecutionFlags))
60   Вызывает UE_VLOG_UELOG(&World, LogMassBehavior, Verbose, TEXT("StateTree doesn't run on the current execution mode '%s'"), *UEnum::GetValueAsString(WorldExecutionFlags))
61   Возвращает true
64 Объявляет — UMassStateTreeSubsystem* MassStateTreeSubsystem = World.GetSubsystem<UMassStateTreeSubsystem>();
65 Если (!MassStateTreeSubsystem)
67   Вызывает UE_VLOG_UELOG(&World, LogMassBehavior, Error, TEXT("Failed to get Mass StateTree Subsystem."))
68   Возвращает false
71 Если (!StateTree)
73   Вызывает UE_VLOG_UELOG(MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree asset is not set or unavailable."))
74   Возвращает false
78 Объявляет — bool bIssuesFound = false;
79 Перебор — for (const FStateTreeExternalDataDesc& ItemDesc : StateTree->GetExternalDataDescs())
81   Если (ensure(ItemDesc.Struct) && ItemDesc.Requirement == EStateTreeExternalDataRequirement::Required)
83     Если (ItemDesc.Struct->IsChildOf(UWorldSubsystem::StaticClass()))
85       Если (BuildContext.IsInspectingData() == false)
87         Объявляет — const TSubclassOf<UWorldSubsystem> SubClass = Cast<UClass>(const_cast<UStruct*>(ToRawPtr(ItemDesc.Struct)));
88         Объявляет — USubsystem* Subsystem = World.GetSubsystemBase(SubClass);
89         Вызывает UE_CVLOG_UELOG(!Subsystem, MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree %s: Could not find required subsystem %s"), *GetNameSafe(StateTree), *GetNameSafe(ItemDesc.Struct))
90         Записывает в bIssuesFound значение bIssuesFound || !Subsystem
93     Иначе
93       Если (UE::Mass::IsA<FMassFragment>(ItemDesc.Struct))
95         Объявляет — const UScriptStruct* FragmentType = CastChecked<UScriptStruct>(ItemDesc.Struct);
96         Если (BuildContext.HasFragment(FragmentType) == false)
98           Вызывает OutTraitRequirements.Add(FragmentType)
99           Вызывает UE_VLOG_UELOG(MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree %s: Could not find required fragment %s"), *GetNameSafe(StateTree), *GetNameSafe(ItemDesc.Struct))
100           Записывает в bIssuesFound значение true
103       Иначе
103         Если (UE::Mass::IsA<FMassSharedFragment>(ItemDesc.Struct))
105           Объявляет — const UScriptStruct* FragmentType = CastChecked<UScriptStruct>(ItemDesc.Struct);
106           Если (BuildContext.HasSharedFragment(FragmentType) == false)
108             Вызывает OutTraitRequirements.Add(FragmentType)
109             Вызывает UE_VLOG_UELOG(MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree %s: Could not find required shared fragment %s"), *GetNameSafe(StateTree), *GetNameSafe(ItemDesc.Struct))
110             Записывает в bIssuesFound значение true
113         Иначе
113           Если (UE::Mass::IsA<FMassConstSharedFragment>(ItemDesc.Struct))
115             Объявляет — const UScriptStruct* FragmentType = CastChecked<UScriptStruct>(ItemDesc.Struct);
116             Если (BuildContext.HasConstSharedFragment(FragmentType) == false)
118               Вызывает OutTraitRequirements.Add(FragmentType)
119               Вызывает UE_VLOG_UELOG(MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree %s: Could not find required const shared fragment %s"), *GetNameSafe(StateTree), *GetNameSafe(ItemDesc.Struct))
120               Записывает в bIssuesFound значение true
123           Иначе
125             Вызывает UE_VLOG_UELOG(MassStateTreeSubsystem, LogMassBehavior, Error, TEXT("StateTree %s: Unsupported requirement %s"), *GetNameSafe(StateTree), *GetNameSafe(ItemDesc.Struct))
126             Записывает в bIssuesFound значение true
131 Возвращает !bIssuesFound
```

<a id="sym-28896"></a>

## FMassZoneGraphAnnotationVariableTickChunkFragment::UpdateChunk

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationFragments.cpp, строка 28 · function

```
bool FMassZoneGraphAnnotationVariableTickChunkFragment::UpdateChunk(FMassExecutionContext & Context)
```

AST · строки 28–54

```
30 Объявляет — FMassZoneGraphAnnotationVariableTickChunkFragment& ChunkFrag = Context.GetMutableChunkFragment<FMassZoneGraphAnnotationVariableTickChunkFragment>();
31 Обновляет ChunkFrag.TimeUntilNextTick операцией -= с Context.GetDeltaTimeSeconds()
32 Если (!ChunkFrag.bInitialized)
34   Объявляет — const bool bOffLOD = FMassSimulationVariableTickChunkFragment::GetChunkLOD(Context) == EMassLOD::Off;
35   Записывает в ChunkFrag.TimeUntilNextTick значение FMath::RandRange(0.0f, bOffLOD ? UE::Mass::ZoneGraphAnnotations::OffLODMaxUpdateInterval : UE::Mass::ZoneGraphAnnotations::MaxUpdateInterval)
36   Записывает в ChunkFrag.bInitialized значение true
38 Иначе
40   Обновляет ChunkFrag.TimeUntilNextTick операцией -= с Context.GetDeltaTimeSeconds()
43 Если (ChunkFrag.TimeUntilNextTick <= 0.0f)
45   Объявляет — const bool bOffLOD = FMassSimulationVariableTickChunkFragment::GetChunkLOD(Context) == EMassLOD::Off;
46   Записывает в ChunkFrag.TimeUntilNextTick значение FMath::RandRange( bOffLOD ? UE::Mass::ZoneGraphAnnotations::OffLODMinUpdateInterval : UE::Mass::ZoneGraphAnnotations::MinUpdateInterval, bOffLOD ? UE::Mass::ZoneGraphAnnotations::OffLODMaxUpdateInterval : UE::Mass::ZoneGraphAnnotations::MaxUpdateInterval)
50   Возвращает true
53 Возвращает false
```

<a id="sym-28897"></a>

## UMassZoneGraphAnnotationTagsInitializer::UMassZoneGraphAnnotationTagsInitializer

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 20 · function

```
UMassZoneGraphAnnotationTagsInitializer::UMassZoneGraphAnnotationTagsInitializer()
```

AST · строки 20–25

```
21 Инициализирует — : EntityQuery(*this)
23 Вызывает ObservedTypes.Add(FMassZoneGraphAnnotationFragment::StaticStruct())
24 Записывает в ObservedOperations значение EMassObservedOperationFlags::Add
```

<a id="sym-28898"></a>

## UMassZoneGraphAnnotationTagsInitializer::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 27 · function

```
void UMassZoneGraphAnnotationTagsInitializer::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 27–32

```
29 Вызывает EntityQuery.AddRequirement<FMassZoneGraphAnnotationFragment>(EMassFragmentAccess::ReadWrite)
30 Вызывает EntityQuery.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadOnly)
31 Вызывает EntityQuery.AddSubsystemRequirement<UZoneGraphAnnotationSubsystem>(EMassFragmentAccess::ReadOnly)
```

<a id="sym-28899"></a>

## UMassZoneGraphAnnotationTagsInitializer::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 34 · function

```
void UMassZoneGraphAnnotationTagsInitializer::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 34–58

```
36 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { const UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetSubsystemChecked<UZoneGraphAnnotationSubsystem>(); const TArrayView<FMassZoneGraphAnnotationFragment> AnnotationTagsList = Context.GetMutableFragmentView<FMassZoneGraphAnnotationFragment>(); const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassZoneGraphAnnotationFragment& AnnotationTags = AnnotationTagsList[EntityIt]; const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt]; if (!LaneLocation.LaneHandle.IsValid()) { AnnotationTags.Tags = FZoneGraphTagMask::None; } else { AnnotationTags.Tags = ZoneGraphAnnotationSubsystem.GetAnnotationTags(LaneLocation.LaneHandle); } } })
```

<a id="sym-28900"></a>

## UMassZoneGraphAnnotationTagsInitializer::Execute::__anonfa38a4840102

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 37 · function

```
UMassZoneGraphAnnotationTagsInitializer::Execute::__anonfa38a4840102(FMassExecutionContext& Context)
```

Лямбда AST · строки 37–57

```
36 Захват лямбды — [this]
38 Объявляет — const UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetSubsystemChecked<UZoneGraphAnnotationSubsystem>();
40 Объявляет — const TArrayView<FMassZoneGraphAnnotationFragment> AnnotationTagsList = Context.GetMutableFragmentView<FMassZoneGraphAnnotationFragment>();
41 Объявляет — const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>();
43 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
45   Объявляет — FMassZoneGraphAnnotationFragment& AnnotationTags = AnnotationTagsList[EntityIt];
46   Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt];
48   Если (!LaneLocation.LaneHandle.IsValid())
50     Записывает в AnnotationTags.Tags значение FZoneGraphTagMask::None
52   Иначе
54     Записывает в AnnotationTags.Tags значение ZoneGraphAnnotationSubsystem.GetAnnotationTags(LaneLocation.LaneHandle)
```

<a id="sym-28901"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::UMassZoneGraphAnnotationTagUpdateProcessor

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 63 · function

```
UMassZoneGraphAnnotationTagUpdateProcessor::UMassZoneGraphAnnotationTagUpdateProcessor()
```

AST · строки 63–68

```
65 Записывает в ExecutionOrder.ExecuteInGroup значение UE::Mass::ProcessorGroupNames::UpdateAnnotationTags
66 Вызывает ExecutionOrder.ExecuteAfter.Add(UE::Mass::ProcessorGroupNames::SyncWorldToMass)
67 Вызывает ExecutionOrder.ExecuteBefore.Add(UE::Mass::ProcessorGroupNames::Behavior)
```

<a id="sym-28902"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::InitializeInternal

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 70 · function

```
void UMassZoneGraphAnnotationTagUpdateProcessor::InitializeInternal(UObject & Owner,const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 70–79

```
72 Вызывает Super::InitializeInternal(Owner, EntityManager)
74 Объявляет — UMassSignalSubsystem* SignalSubsystem = UWorld::GetSubsystem<UMassSignalSubsystem>(Owner.GetWorld());
75 Если (ensureMsgf(SignalSubsystem, TEXT("Expecting to run this processor with UMassSignalSubsystem available")))
77   Вызывает SubscribeToSignal(*SignalSubsystem, UE::Mass::Signals::CurrentLaneChanged)
```

<a id="sym-28903"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::ConfigureQueries

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 81 · function

```
void UMassZoneGraphAnnotationTagUpdateProcessor::ConfigureQueries(const TSharedRef<FMassEntityManager> & EntityManager)
```

AST · строки 81–91

```
83 Вызывает Super::ConfigureQueries(EntityManager)
84 Вызывает EntityQuery.AddRequirement<FMassZoneGraphAnnotationFragment>(EMassFragmentAccess::ReadWrite)
85 Вызывает EntityQuery.AddRequirement<FMassZoneGraphLaneLocationFragment>(EMassFragmentAccess::ReadOnly)
86 Вызывает EntityQuery.AddChunkRequirement<FMassZoneGraphAnnotationVariableTickChunkFragment>(EMassFragmentAccess::ReadWrite)
87 Вызывает EntityQuery.AddChunkRequirement<FMassSimulationVariableTickChunkFragment>(EMassFragmentAccess::ReadOnly, EMassFragmentPresence::Optional)
88 Вызывает EntityQuery.AddSubsystemRequirement<UZoneGraphAnnotationSubsystem>(EMassFragmentAccess::ReadWrite)
90 Вызывает ProcessorRequirements.AddSubsystemRequirement<UMassSignalSubsystem>(EMassFragmentAccess::ReadWrite)
```

<a id="sym-28904"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::Execute

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 93 · function

```
void UMassZoneGraphAnnotationTagUpdateProcessor::Execute(FMassEntityManager & EntityManager,FMassExecutionContext & Context)
```

AST · строки 93–127

```
95 Вызывает TransientEntitiesToSignal.Reset()
98 Вызывает Super::Execute(EntityManager, Context)
100 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { // Periodically update tags. if (!FMassZoneGraphAnnotationVariableTickChunkFragment::UpdateChunk(Context)) { return; } UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetMutableSubsystemChecked<UZoneGraphAnnotationSubsystem>(); const TArrayView<FMassZoneGraphAnnotationFragment> AnnotationTagsList = Context.GetMutableFragmentView<FMassZoneGraphAnnotationFragment>(); const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassZoneGraphAnnotationFragment& AnnotationTags = AnnotationTagsList[EntityIt]; const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt]; UpdateAnnotationTags(ZoneGraphAnnotationSubsystem, AnnotationTags, LaneLocation, Context.GetEntity(EntityIt)); } })
122 Если (TransientEntitiesToSignal.Num())
124   Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetMutableSubsystemChecked<UMassSignalSubsystem>();
125   Вызывает SignalSubsystem.SignalEntities(UE::Mass::Signals::AnnotationTagsChanged, TransientEntitiesToSignal)
```

<a id="sym-28905"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::Execute::__anonfa38a4840202

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 101 · function

```
UMassZoneGraphAnnotationTagUpdateProcessor::Execute::__anonfa38a4840202(FMassExecutionContext& Context)
```

Лямбда AST · строки 101–120

```
100 Захват лямбды — [this]
103 Если (!FMassZoneGraphAnnotationVariableTickChunkFragment::UpdateChunk(Context))
105   Завершает вызов без значения
108 Объявляет — UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetMutableSubsystemChecked<UZoneGraphAnnotationSubsystem>();
110 Объявляет — const TArrayView<FMassZoneGraphAnnotationFragment> AnnotationTagsList = Context.GetMutableFragmentView<FMassZoneGraphAnnotationFragment>();
111 Объявляет — const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>();
113 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
115   Объявляет — FMassZoneGraphAnnotationFragment& AnnotationTags = AnnotationTagsList[EntityIt];
116   Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt];
118   Вызывает UpdateAnnotationTags(ZoneGraphAnnotationSubsystem, AnnotationTags, LaneLocation, Context.GetEntity(EntityIt))
```

<a id="sym-28906"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::UpdateAnnotationTags

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 129 · function

```
void UMassZoneGraphAnnotationTagUpdateProcessor::UpdateAnnotationTags(UZoneGraphAnnotationSubsystem & ZoneGraphAnnotationSubsystem,FMassZoneGraphAnnotationFragment & AnnotationTags,const FMassZoneGraphLaneLocationFragment & LaneLocation,const FMassEntityHandle Entity)
```

AST · строки 129–146

```
131 Объявляет — const FZoneGraphTagMask OldTags = AnnotationTags.Tags;
133 Если (LaneLocation.LaneHandle.IsValid())
135   Записывает в AnnotationTags.Tags значение ZoneGraphAnnotationSubsystem.GetAnnotationTags(LaneLocation.LaneHandle)
137 Иначе
139   Записывает в AnnotationTags.Tags значение FZoneGraphTagMask::None
142 Если (OldTags != AnnotationTags.Tags)
144   Вызывает TransientEntitiesToSignal.Add(Entity)
```

<a id="sym-28907"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::SignalEntities

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 148 · function

```
void UMassZoneGraphAnnotationTagUpdateProcessor::SignalEntities(FMassEntityManager & EntityManager,FMassExecutionContext & Context,FMassSignalNameLookup &)
```

AST · строки 148–165

```
150 Вызывает EntityQuery.ForEachEntityChunk(Context, [this](FMassExecutionContext& Context) { UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetMutableSubsystemChecked<UZoneGraphAnnotationSubsystem>(); const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>(); const TArrayView<FMassZoneGraphAnnotationFragment> AnnotationTagsList = Context.GetMutableFragmentView<FMassZoneGraphAnnotationFragment>(); for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt) { FMassZoneGraphAnnotationFragment& AnnotationTags = AnnotationTagsList[EntityIt]; const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt]; UpdateAnnotationTags(ZoneGraphAnnotationSubsystem, AnnotationTags, LaneLocation, Context.GetEntity(EntityIt)); } })
```

<a id="sym-28908"></a>

## UMassZoneGraphAnnotationTagUpdateProcessor::SignalEntities::__anonfa38a4840302

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationProcessors.cpp, строка 151 · function

```
UMassZoneGraphAnnotationTagUpdateProcessor::SignalEntities::__anonfa38a4840302(FMassExecutionContext& Context)
```

Лямбда AST · строки 151–164

```
150 Захват лямбды — [this]
152 Объявляет — UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetMutableSubsystemChecked<UZoneGraphAnnotationSubsystem>();
154 Объявляет — const TConstArrayView<FMassZoneGraphLaneLocationFragment> LaneLocationList = Context.GetFragmentView<FMassZoneGraphLaneLocationFragment>();
155 Объявляет — const TArrayView<FMassZoneGraphAnnotationFragment> AnnotationTagsList = Context.GetMutableFragmentView<FMassZoneGraphAnnotationFragment>();
157 Цикл — for (FMassExecutionContext::FEntityIterator EntityIt = Context.CreateEntityIterator(); EntityIt; ++EntityIt)
159   Объявляет — FMassZoneGraphAnnotationFragment& AnnotationTags = AnnotationTagsList[EntityIt];
160   Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = LaneLocationList[EntityIt];
162   Вызывает UpdateAnnotationTags(ZoneGraphAnnotationSubsystem, AnnotationTags, LaneLocation, Context.GetEntity(EntityIt))
```

<a id="sym-28909"></a>

## UMassZoneGraphAnnotationTrait::BuildTemplate

Plugins/AI/MassAI/Source/MassAIBehavior/Private/MassZoneGraphAnnotationTrait.cpp, строка 10 · function

```
void UMassZoneGraphAnnotationTrait::BuildTemplate(FMassEntityTemplateBuildContext & BuildContext,const UWorld & World) const
```

AST · строки 10–14

```
12 Вызывает BuildContext.AddFragment<FMassZoneGraphAnnotationFragment>()
13 Вызывает BuildContext.AddChunkFragment<FMassZoneGraphAnnotationVariableTickChunkFragment>()
```

<a id="sym-28910"></a>

## FMassClaimSmartObjectTask::FMassClaimSmartObjectTask

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassClaimSmartObjectTask.cpp, строка 23 · function

```
FMassClaimSmartObjectTask::FMassClaimSmartObjectTask()
```

Выполняет присваивание bShouldStateChangeOnReselect из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–27

```
26 Записывает в bShouldStateChangeOnReselect значение false
```

<a id="sym-28911"></a>

## FMassClaimSmartObjectTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassClaimSmartObjectTask.cpp, строка 29 · function

```
bool FMassClaimSmartObjectTask::Link(FStateTreeLinker & Linker)
```

AST · строки 29–37

```
31 Вызывает Linker.LinkExternalData(SmartObjectUserHandle)
32 Вызывает Linker.LinkExternalData(SmartObjectMRUSlotsHandle)
33 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
34 Вызывает Linker.LinkExternalData(MassSignalSubsystemHandle)
36 Возвращает true
```

<a id="sym-28912"></a>

## FMassClaimSmartObjectTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassClaimSmartObjectTask.cpp, строка 39 · function

```
void FMassClaimSmartObjectTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 39–48

```
41 Вызывает Builder.AddReadWrite(SmartObjectUserHandle)
42 Вызывает Builder.AddReadWrite(SmartObjectMRUSlotsHandle)
46 Вызывает Builder.AddReadOnly(SmartObjectSubsystemHandle)
47 Вызывает Builder.AddReadOnly(MassSignalSubsystemHandle)
```

<a id="sym-28913"></a>

## FMassClaimSmartObjectTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassClaimSmartObjectTask.cpp, строка 50 · function

```
EStateTreeRunStatus FMassClaimSmartObjectTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 50–94

```
53 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
54 Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
55 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
57 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
59 Объявляет — const FMassSmartObjectCandidateSlots* CandidateSlots = InstanceData.CandidateSlots.GetMutablePtr<FMassSmartObjectCandidateSlots>(Context);
60 Если (CandidateSlots == nullptr)
62   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Candidate slots not set"))
63   Возвращает EStateTreeRunStatus::Failed
66 Если (CandidateSlots->NumSlots == 0)
68   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("No candidate slots"))
69   Возвращает EStateTreeRunStatus::Failed
72 Вызывает InstanceData.ClaimedSlot.Invalidate()
73 Записывает в InstanceData.ClaimedSlotTransform значение FTransform::Identity
76 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
77 Объявляет — const FMassSmartObjectHandler MassSmartObjectHandler(MassStateTreeContext.GetMassEntityExecutionContext(), SmartObjectSubsystem, SignalSubsystem);
79 Записывает в InstanceData.ClaimedSlot значение MassSmartObjectHandler.ClaimCandidate(MassStateTreeContext.GetEntity(), SOUser, *CandidateSlots)
84 Записывает в SOUser.InteractionCooldownEndTime значение Context.GetWorld()->GetTimeSeconds() + InteractionCooldown
86 Если (!InstanceData.ClaimedSlot.IsValid())
88   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Failed to claim smart object slot from %d candidates"), CandidateSlots->NumSlots)
89   Возвращает EStateTreeRunStatus::Failed
92 Записывает в InstanceData.ClaimedSlotTransform значение SmartObjectSubsystem.GetSlotTransform(InstanceData.ClaimedSlot).Get(FTransform::Identity)
93 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28914"></a>

## FMassClaimSmartObjectTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassClaimSmartObjectTask.cpp, строка 96 · function

```
void FMassClaimSmartObjectTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 96–136

```
98 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
99 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
102 Записывает в SOUser.InteractionCooldownEndTime значение Context.GetWorld()->GetTimeSeconds() + InteractionCooldown
104 Если (InstanceData.ClaimedSlot.IsValid())
106   Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
107   Объявляет — FMassExecutionContext& MassContext = MassStateTreeContext.GetMassEntityExecutionContext();
108   Объявляет — const FMassEntityHandle Entity = MassStateTreeContext.GetEntity();
110   Если (UE::Mass::SmartObject::FMRUSlotsFragment* ExistingMRUSlotsFragment = Context.GetExternalDataPtr(SmartObjectMRUSlotsHandle))
112     Вызывает ExistingMRUSlotsFragment->Slots.Push(InstanceData.ClaimedSlot.SlotHandle)
114   Иначе
116     Объявляет — const UMassSmartObjectSettings* MassSmartObjectSettings = GetDefault<UMassSmartObjectSettings>();
117     Если (MassSmartObjectSettings != nullptr && MassSmartObjectSettings->MRUSlotsMaxCount > 0)
120       Объявляет — UE::Mass::SmartObject::FMRUSlotsFragment MRUSlotsFragment;
121       Вызывает MRUSlotsFragment.Slots.Push(InstanceData.ClaimedSlot.SlotHandle)
122       Вызывает MassContext.Defer().PushCommand<FMassCommandAddFragmentInstances>(Entity, MRUSlotsFragment)
126   Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
127   Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
128   Объявляет — const FMassSmartObjectHandler MassSmartObjectHandler(MassContext, SmartObjectSubsystem, SignalSubsystem);
130   Вызывает MassSmartObjectHandler.ReleaseSmartObject(Entity, SOUser, InstanceData.ClaimedSlot)
132 Иначе
134   Вызывает MASSBEHAVIOR_LOG(VeryVerbose, TEXT("Exiting state with an invalid ClaimHandle: nothing to do."))
```

<a id="sym-28915"></a>

## FMassClaimSmartObjectTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassClaimSmartObjectTask.cpp, строка 138 · function

```
EStateTreeRunStatus FMassClaimSmartObjectTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 138–162

```
140 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
141 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
146 Записывает в SOUser.InteractionCooldownEndTime значение Context.GetWorld()->GetTimeSeconds() + InteractionCooldown
151 Если (InstanceData.ClaimedSlot.IsValid())
153   Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
154   Если (!SmartObjectSubsystem.IsClaimedSmartObjectValid(InstanceData.ClaimedSlot))
156     Вызывает InstanceData.ClaimedSlot.Invalidate()
157     Записывает в InstanceData.ClaimedSlotTransform значение FTransform::Identity
161 Возвращает InstanceData.ClaimedSlot.IsValid() ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Failed
```

<a id="sym-28916"></a>

## FMassFindSmartObjectTargetTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTargetTask.cpp, строка 15 · function

```
bool FMassFindSmartObjectTargetTask::Link(FStateTreeLinker & Linker)
```

AST · строки 15–23

```
17 Вызывает Linker.LinkExternalData(TransformHandle)
18 Вызывает Linker.LinkExternalData(AgentRadiusHandle)
19 Вызывает Linker.LinkExternalData(AgentHeightHandle)
20 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
22 Возвращает true
```

<a id="sym-28917"></a>

## FMassFindSmartObjectTargetTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTargetTask.cpp, строка 25 · function

```
EStateTreeRunStatus FMassFindSmartObjectTargetTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 25–100

```
27 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
29 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
31 Вызывает InstanceData.SmartObjectLocation.Reset()
33 Если (!InstanceData.ClaimedSlot.SmartObjectHandle.IsValid())
35   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Invalid claimed smart object ID."))
36   Возвращает EStateTreeRunStatus::Failed
39 Объявляет — const FVector EntityLocation = Context.GetExternalData(TransformHandle).GetTransform().GetLocation();
40 Объявляет — const FAgentRadiusFragment* AgentRadius = Context.GetExternalDataPtr(AgentRadiusHandle);
41 Объявляет — const FAgentHeightFragment* AgentHeight = Context.GetExternalDataPtr(AgentHeightHandle);
44 Если (bUseEntranceLocationRequest)
46   Объявляет — FSmartObjectSlotEntranceLocationRequest Request = InstanceData.EntranceRequest;
48   Если (Request.bProjectNavigationLocation)
50     Если (AgentRadius != nullptr && AgentHeight != nullptr)
52       Объявляет — const FNavAgentProperties& NavAgentProperties = FNavAgentProperties(AgentRadius->Radius, AgentHeight->Height);
53       Объявляет — const UNavigationSystemV1* NavMeshSubsystem = Cast<UNavigationSystemV1>(Context.GetWorld()->GetNavigationSystem());
54       Объявляет — const ANavigationData* NavData = nullptr;
55       Если (NavMeshSubsystem)
57         Записывает в NavData значение NavMeshSubsystem->GetNavDataForProps(NavAgentProperties, EntityLocation)
60       Если (NavMeshSubsystem && NavData)
62         Записывает в Request.NavigationData значение NavData
64       Иначе
66         Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Entrance request can not be executed since no navigation data can be found and is required for 'ProjectNavigationLocation'"))
67         Возвращает EStateTreeRunStatus::Failed
70     Иначе
72       Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Entrance request can not be executed since the required AgentRadius and AgentHeight fragment for 'ProjectNavigationLocation' is missing"))
73       Возвращает EStateTreeRunStatus::Failed
77   Если (InstanceData.bUseEntityLocationAsSearchLocation)
79     Записывает в Request.SearchLocation значение EntityLocation
82   Объявляет — FSmartObjectSlotEntranceLocationResult EntryLocation;
83   Если (SmartObjectSubsystem.FindEntranceLocationForSlot(InstanceData.ClaimedSlot.SlotHandle, Request, EntryLocation))
85     Записывает в InstanceData.SmartObjectLocation.EndOfPathIntent значение EMassMovementAction::Stand
86     Записывает в InstanceData.SmartObjectLocation.EndOfPathPosition значение EntryLocation.Location
87     Записывает в InstanceData.SmartObjectLocation.EndOfPathRotation значение EntryLocation.Rotation.Quaternion()
88     Возвращает EStateTreeRunStatus::Running
93 Объявляет — const FTransform Transform = SmartObjectSubsystem.GetSlotTransform(InstanceData.ClaimedSlot).Get(FTransform::Identity);
95 Записывает в InstanceData.SmartObjectLocation.EndOfPathIntent значение EMassMovementAction::Stand
96 Записывает в InstanceData.SmartObjectLocation.EndOfPathPosition значение Transform.GetLocation()
97 Записывает в InstanceData.SmartObjectLocation.EndOfPathRotation значение Transform.GetRotation()
99 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28918"></a>

## FMassFindSmartObjectTask::FMassFindSmartObjectTask

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTask.cpp, строка 19 · function

```
FMassFindSmartObjectTask::FMassFindSmartObjectTask()
```

Выполняет присваивание bShouldStateChangeOnReselect из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 19–25

```
24 Записывает в bShouldStateChangeOnReselect значение false
```

<a id="sym-28919"></a>

## FMassFindSmartObjectTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTask.cpp, строка 27 · function

```
bool FMassFindSmartObjectTask::Link(FStateTreeLinker & Linker)
```

AST · строки 27–37

```
29 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
30 Вызывает Linker.LinkExternalData(MassSignalSubsystemHandle)
31 Вызывает Linker.LinkExternalData(EntityTransformHandle)
32 Вызывает Linker.LinkExternalData(SmartObjectUserHandle)
33 Вызывает Linker.LinkExternalData(SmartObjectMRUSlotsHandle)
34 Вызывает Linker.LinkExternalData(LocationHandle)
36 Возвращает true
```

<a id="sym-28920"></a>

## FMassFindSmartObjectTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTask.cpp, строка 39 · function

```
void FMassFindSmartObjectTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 39–50

```
44 Вызывает Builder.AddReadOnly(SmartObjectSubsystemHandle)
45 Вызывает Builder.AddReadWrite(MassSignalSubsystemHandle)
46 Вызывает Builder.AddReadOnly(EntityTransformHandle)
47 Вызывает Builder.AddReadWrite(SmartObjectUserHandle)
48 Вызывает Builder.AddReadOnly(SmartObjectMRUSlotsHandle)
49 Вызывает Builder.AddReadOnly(LocationHandle)
```

<a id="sym-28921"></a>

## FMassFindSmartObjectTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTask.cpp, строка 52 · function

```
void FMassFindSmartObjectTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 52–71

```
54 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
57 Если (InstanceData.SearchRequestID.IsSet())
59   Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
60   Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
61   Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
62   Объявляет — const FMassSmartObjectHandler MassSmartObjectHandler( MassStateTreeContext.GetMassEntityExecutionContext(), SmartObjectSubsystem, SignalSubsystem);
66   Вызывает MassSmartObjectHandler.RemoveRequest(InstanceData.SearchRequestID)
67   Вызывает InstanceData.SearchRequestID.Reset()
69   Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("Cancelling pending SmartObject search on ExitState."))
```

<a id="sym-28922"></a>

## FMassFindSmartObjectTask::StateCompleted

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTask.cpp, строка 73 · function

```
void FMassFindSmartObjectTask::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates) const
```

AST · строки 73–94

```
75 Объявляет — const UWorld* World = Context.GetWorld();
77 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
85 Если (SOUser.InteractionHandle.IsValid() || SOUser.InteractionCooldownEndTime > World->GetTimeSeconds())
87   Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("StateCompleted: Reset candidates because of interaction cooldown."))
89   Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
91   Вызывает InstanceData.FoundCandidateSlots.Reset()
92   Записывает в InstanceData.bHasCandidateSlots значение false
```

<a id="sym-28923"></a>

## FMassFindSmartObjectTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassFindSmartObjectTask.cpp, строка 96 · function

```
EStateTreeRunStatus FMassFindSmartObjectTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 96–202

```
98 Объявляет — const UWorld* World = Context.GetWorld();
99 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
100 Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
101 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
102 Объявляет — const FMassSmartObjectHandler MassSmartObjectHandler( MassStateTreeContext.GetMassEntityExecutionContext(), SmartObjectSubsystem, SignalSubsystem);
107 Объявляет — using namespace UE::Mass::SmartObject;
108 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
109 Объявляет — FMRUSlotsFragment* MRUSlots = Context.GetExternalDataPtr(SmartObjectMRUSlotsHandle);
111 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
114 Если (!InstanceData.SearchRequestID.IsSet())
117   Если (SOUser.InteractionHandle.IsValid() || SOUser.InteractionCooldownEndTime > World->GetTimeSeconds())
119     Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("Skipped: Recently interacted (%s %.1f)"), SOUser.InteractionHandle.IsValid() ? TEXT("Interacting") : TEXT("Cooldown"), FMath::Max(0.0f, SOUser.InteractionCooldownEndTime - World->GetTimeSeconds()))
123     Вызывает InstanceData.FoundCandidateSlots.Reset()
124     Записывает в InstanceData.bHasCandidateSlots значение false
126     Возвращает EStateTreeRunStatus::Running
130   Объявляет — const FMassZoneGraphLaneLocationFragment* LaneLocation = Context.GetExternalDataPtr(LocationHandle);
131   Объявляет — const bool bLaneHasChanged = (LaneLocation && InstanceData.LastLane != LaneLocation->LaneHandle);
132   Объявляет — const bool bTimeForNextUpdate = World->GetTimeSeconds() > InstanceData.NextUpdate;
134   Если (bTimeForNextUpdate || bLaneHasChanged)
137     Объявляет — const FMassEntityHandle RequestingEntity = MassStateTreeContext.GetEntity();
138     Если (bFindFromLaneLocation && LaneLocation != nullptr)
140       Вызывает MASSBEHAVIOR_CLOG(!LaneLocation->LaneHandle.IsValid(), Error, TEXT("Always expecting a valid lane from the ZoneGraph movement"))
141       Если (LaneLocation->LaneHandle.IsValid())
143         Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Requesting search candidates from lane %s (%s/%s)"), *LaneLocation->LaneHandle.ToString(), *LexToString(LaneLocation->DistanceAlongLane), *LexToString(LaneLocation->LaneLength))
148         Записывает в InstanceData.LastLane значение LaneLocation->LaneHandle
150         Объявляет — FFindCandidatesParameters Parameters { .UserTags = SOUser.UserTags, .ActivityRequirements = ActivityRequirements, .LaneLocation = { LaneLocation->LaneHandle, LaneLocation->DistanceAlongLane }, .MRUSlots = MRUSlots != nullptr ? MRUSlots->Slots : FMRUSlots{} };
158         Записывает в InstanceData.SearchRequestID значение MassSmartObjectHandler.FindCandidatesAsync(RequestingEntity, MoveTemp(Parameters))
161     Иначе
163       Объявляет — FFindCandidatesParameters Parameters { .UserTags = SOUser.UserTags, .ActivityRequirements = ActivityRequirements, .Location = Context.GetExternalData(EntityTransformHandle).GetTransform().GetLocation(), .MRUSlots = MRUSlots != nullptr ? MRUSlots->Slots : FMRUSlots{} };
171       Записывает в InstanceData.SearchRequestID значение MassSmartObjectHandler.FindCandidatesAsync(RequestingEntity, MoveTemp(Parameters))
175 Иначе
179   Если (const FMassSmartObjectCandidateSlots* NewCandidates = MassSmartObjectHandler.GetRequestCandidates(InstanceData.SearchRequestID))
181     Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Found %d smart object candidates"), NewCandidates->NumSlots)
183     Записывает в InstanceData.FoundCandidateSlots значение *NewCandidates
184     Записывает в InstanceData.bHasCandidateSlots значение InstanceData.FoundCandidateSlots.NumSlots > 0
187     Вызывает MassSmartObjectHandler.RemoveRequest(InstanceData.SearchRequestID)
188     Вызывает InstanceData.SearchRequestID.Reset()
191     Объявляет — const FMassEntityHandle Entity = MassStateTreeContext.GetEntity();
193     Объявляет — constexpr float SearchIntervalDeviation = 0.1f;
194     Объявляет — const float DelayInSeconds = SearchInterval * FMath::FRandRange(1.0f - SearchIntervalDeviation, 1.0f + SearchIntervalDeviation);
196     Записывает в InstanceData.NextUpdate значение World->GetTimeSeconds() + DelayInSeconds
197     Вызывает SignalSubsystem.DelaySignalEntityDeferred(MassStateTreeContext.GetMassEntityExecutionContext(), UE::Mass::Signals::SmartObjectRequestCandidates, Entity, DelayInSeconds)
201 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28924"></a>

## FMassLookAtTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassLookAtTask.cpp, строка 13 · function

```
bool FMassLookAtTask::Link(FStateTreeLinker & Linker)
```

AST · строки 13–19

```
15 Вызывает Linker.LinkExternalData(MassSignalSubsystemHandle)
16 Вызывает Linker.LinkExternalData(LookAtHandle)
18 Возвращает true
```

<a id="sym-28925"></a>

## FMassLookAtTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassLookAtTask.cpp, строка 21 · function

```
void FMassLookAtTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 21–26

```
23 Вызывает Builder.AddReadWrite<FMassLookAtFragment>()
25 Вызывает Builder.AddReadWrite<UMassSignalSubsystem>()
```

<a id="sym-28926"></a>

## FMassLookAtTask::TryActivateSystemicLookAt

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassLookAtTask.cpp, строка 28 · function

```
bool FMassLookAtTask::TryActivateSystemicLookAt(const FStateTreeExecutionContext & Context,const FInstanceDataType & InstanceData,FMassLookAtFragment & Fragment) const
```

AST · строки 28–59

```
34 Если (Fragment.OverrideState == FMassLookAtFragment::EOverrideState::AllDisabled || Fragment.OverrideState == FMassLookAtFragment::EOverrideState::ActiveSystemicOnly || Fragment.OverrideState == FMassLookAtFragment::EOverrideState::PendingSystemicReactivation)
38   Записывает в Fragment.InterpolationSpeed значение InterpolationSpeed
39   Записывает в Fragment.CustomInterpolationSpeed значение CustomInterpolationSpeed
40   Записывает в Fragment.LookAtMode значение LookAtMode
41   Записывает в Fragment.TrackedEntity значение InstanceData.TargetEntity
42   Записывает в Fragment.OverrideState значение FMassLookAtFragment::EOverrideState::ActiveSystemicOnly
46   Если (LookAtMode == EMassLookAtMode::LookAtEntity)
48     Если (!InstanceData.TargetEntity.IsSet())
50       Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Failed LookAt: invalid target entity"))
51       Записывает в Fragment.LookAtMode значение EMassLookAtMode::LookForward
52       Записывает в Fragment.TrackedEntity значение {}
55   Возвращает true
58 Возвращает false
```

<a id="sym-28927"></a>

## FMassLookAtTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassLookAtTask.cpp, строка 61 · function

```
EStateTreeRunStatus FMassLookAtTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 61–94

```
63 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
65 Записывает в InstanceData.Time значение 0.f
67 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
68 Объявляет — FMassLookAtFragment* LookAtFragment = MassStateTreeContext.GetExternalDataPtr(LookAtHandle);
69 Если (LookAtFragment != nullptr)
71   Вызывает TryActivateSystemicLookAt(Context, InstanceData, *LookAtFragment)
73   Записывает в LookAtFragment->RandomGazeMode значение RandomGazeMode
74   Записывает в LookAtFragment->RandomGazeYawVariation значение RandomGazeYawVariation
75   Записывает в LookAtFragment->RandomGazePitchVariation значение RandomGazePitchVariation
76   Записывает в LookAtFragment->bRandomGazeEntities значение bRandomGazeEntities
80   Если (InstanceData.Duration > 0.0f)
82     Объявляет — UMassSignalSubsystem& MassSignalSubsystem = MassStateTreeContext.GetExternalData(MassSignalSubsystemHandle);
83     Вызывает MassSignalSubsystem.DelaySignalEntityDeferred(MassStateTreeContext.GetMassEntityExecutionContext(), UE::Mass::Signals::LookAtFinished, MassStateTreeContext.GetEntity(), InstanceData.Duration)
88 Если (LookAtFragment == nullptr && InstanceData.Duration > 0.0f)
90   Возвращает EStateTreeRunStatus::Succeeded
93 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28928"></a>

## FMassLookAtTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassLookAtTask.cpp, строка 96 · function

```
void FMassLookAtTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 96–104

```
98 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
100 Если (FMassLookAtFragment* LookAtFragment = MassStateTreeContext.GetExternalDataPtr(LookAtHandle))
102   Вызывает LookAtFragment->ResetSystemicLookAt()
```

<a id="sym-28929"></a>

## FMassLookAtTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassLookAtTask.cpp, строка 106 · function

```
EStateTreeRunStatus FMassLookAtTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 106–129

```
108 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
110 Обновляет InstanceData.Time операцией += с DeltaTime
112 Объявляет — const EStateTreeRunStatus Status = InstanceData.Duration <= 0.0f ? EStateTreeRunStatus::Running : (InstanceData.Time < InstanceData.Duration ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Succeeded);
115 Если (Status == EStateTreeRunStatus::Running)
117   Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
118   Если (FMassLookAtFragment* Fragment = MassStateTreeContext.GetExternalDataPtr(LookAtHandle); Fragment != nullptr)
121     Если (Fragment->OverrideState == FMassLookAtFragment::EOverrideState::PendingSystemicReactivation)
123       Вызывает TryActivateSystemicLookAt(Context, InstanceData, *Fragment)
128 Возвращает Status
```

<a id="sym-28930"></a>

## FMassNavMeshAnimateTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshAnimateTask.cpp, строка 15 · function

```
bool FMassNavMeshAnimateTask::Link(FStateTreeLinker & Linker)
```

AST · строки 15–22

```
17 Вызывает Linker.LinkExternalData(MoveTargetHandle)
18 Вызывает Linker.LinkExternalData(MassSignalSubsystemHandle)
19 Вызывает Linker.LinkExternalData(TransformHandle)
21 Возвращает true
```

<a id="sym-28931"></a>

## FMassNavMeshAnimateTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshAnimateTask.cpp, строка 24 · function

```
EStateTreeRunStatus FMassNavMeshAnimateTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 24–58

```
26 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
28 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
30 Объявляет — FMassMoveTargetFragment& MoveTarget = Context.GetExternalData(MoveTargetHandle);
32 Объявляет — const UWorld* World = Context.GetWorld();
33 Вызывает checkf(World != nullptr, TEXT("A valid world is expected from the execution context."))
35 Объявляет — const FVector AgentNavLocation = Context.GetExternalData(TransformHandle).GetTransform().GetLocation();
36 Записывает в MoveTarget.Center значение AgentNavLocation
37 Вызывает MoveTarget.CreateNewAction(EMassMovementAction::Animate, *World)
39 Объявляет — const bool bSuccess = UE::MassNavigation::ActivateActionAnimate(Context.GetOwner(), MassStateTreeContext.GetEntity(), MoveTarget);
41 Если (!bSuccess)
43   Возвращает EStateTreeRunStatus::Failed
46 Записывает в InstanceData.Time значение 0.f
50 Если (InstanceData.Duration > 0.f)
52   Объявляет — UMassSignalSubsystem& MassSignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
53   Вызывает MassSignalSubsystem.DelaySignalEntityDeferred(MassStateTreeContext.GetMassEntityExecutionContext(), UE::Mass::Signals::AnimateTaskFinished, MassStateTreeContext.GetEntity(), InstanceData.Duration)
57 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28932"></a>

## FMassNavMeshAnimateTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshAnimateTask.cpp, строка 60 · function

```
EStateTreeRunStatus FMassNavMeshAnimateTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 60–68

```
62 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
64 Обновляет InstanceData.Time операцией += с DeltaTime
66 Возвращает InstanceData.Duration <= 0.f ? EStateTreeRunStatus::Running : (InstanceData.Time < InstanceData.Duration ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Succeeded)
```

<a id="sym-28933"></a>

## FMassNavMeshFindReachablePointTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshFindReachablePointTask.cpp, строка 15 · function

```
bool FMassNavMeshFindReachablePointTask::Link(FStateTreeLinker & Linker)
```

AST · строки 15–22

```
17 Вызывает Linker.LinkExternalData(TransformHandle)
18 Вызывает Linker.LinkExternalData(AgentRadiusHandle)
19 Вызывает Linker.LinkExternalData(AgentHeightHandle)
21 Возвращает true
```

<a id="sym-28934"></a>

## FMassNavMeshFindReachablePointTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshFindReachablePointTask.cpp, строка 24 · function

```
EStateTreeRunStatus FMassNavMeshFindReachablePointTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 24–64

```
26 Объявляет — const FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
27 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
29 Объявляет — bool bDisplayDebug = false;
30 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
31   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
34 Объявляет — const FAgentRadiusFragment& AgentRadius = Context.GetExternalData(AgentRadiusHandle);
35 Объявляет — const FAgentHeightFragment& AgentHeight = Context.GetExternalData(AgentHeightHandle);
36 Объявляет — const FVector AgentNavLocation = Context.GetExternalData(TransformHandle).GetTransform().GetLocation();
37 Объявляет — const FNavAgentProperties& NavAgentProperties = FNavAgentProperties(AgentRadius.Radius, AgentHeight.Height);
39 Объявляет — UNavigationSystemV1* NavMeshSubsystem = Cast<UNavigationSystemV1>(Context.GetWorld()->GetNavigationSystem());
40 Объявляет — const ANavigationData* NavData = NavMeshSubsystem->GetNavDataForProps(NavAgentProperties, AgentNavLocation);
42 Если (NavData == nullptr)
44   Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("Invalid NavData"))
45   Возвращает EStateTreeRunStatus::Failed
48 Объявляет — FNavLocation NavLocation;
49 Если (!NavData->GetRandomReachablePointInRadius(AgentNavLocation, InstanceData.SearchRadius, NavLocation))
51   Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("No reachable points found"))
52   Возвращает EStateTreeRunStatus::Failed
55 Записывает в InstanceData.TargetLocation.EndOfPathPosition значение NavLocation.Location
56 Записывает в InstanceData.TargetLocation.EndOfPathIntent значение EMassMovementAction::Move
58 Если (bDisplayDebug)
60   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Found target: '%s' at %s"), *UEnum::GetValueAsString(InstanceData.TargetLocation.EndOfPathIntent), *NavLocation.Location.ToString())
63 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28935"></a>

## FMassNavMeshPathFollowTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshPathFollowTask.cpp, строка 15 · function

```
bool FMassNavMeshPathFollowTask::Link(FStateTreeLinker & Linker)
```

AST · строки 15–27

```
17 Вызывает Linker.LinkExternalData(TransformHandle)
18 Вызывает Linker.LinkExternalData(MoveTargetHandle)
19 Вызывает Linker.LinkExternalData(AgentRadiusHandle)
20 Вызывает Linker.LinkExternalData(AgentHeightHandle)
21 Вызывает Linker.LinkExternalData(DesiredMovementHandle)
22 Вызывает Linker.LinkExternalData(MovementParamsHandle)
23 Вызывает Linker.LinkExternalData(CachedPathHandle)
24 Вызывает Linker.LinkExternalData(ShortPathHandle)
26 Возвращает true
```

<a id="sym-28936"></a>

## FMassNavMeshPathFollowTask::RequestPath

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshPathFollowTask.cpp, строка 29 · function

```
bool FMassNavMeshPathFollowTask::RequestPath(FStateTreeExecutionContext & Context,const FMassTargetLocation & InTargetLocation) const
```

AST · строки 29–148

```
31 Объявляет — FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
32 Объявляет — FMassNavMeshPathFollowTaskInstanceData& InstanceData = Context.GetInstanceData<FMassNavMeshPathFollowTaskInstanceData>(*this);
34 Объявляет — bool bDisplayDebug = false;
35 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
36   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
39 Объявляет — const FAgentRadiusFragment& AgentRadius = Context.GetExternalData(AgentRadiusHandle);
40 Объявляет — const FAgentHeightFragment& AgentHeight = Context.GetExternalData(AgentHeightHandle);
41 Объявляет — const FVector AgentNavLocation = Context.GetExternalData(TransformHandle).GetTransform().GetLocation();
42 Объявляет — const FNavAgentProperties& NavAgentProperties = FNavAgentProperties(AgentRadius.Radius, AgentHeight.Height);
44 Объявляет — UNavigationSystemV1* NavMeshSubsystem = Cast<UNavigationSystemV1>(Context.GetWorld()->GetNavigationSystem());
45 Если (!NavMeshSubsystem)
47   Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("Missing navigation system."))
48   Возвращает false
51 Объявляет — const ANavigationData* NavData = NavMeshSubsystem->GetNavDataForProps(NavAgentProperties, AgentNavLocation);
53 Если (!NavData || !InTargetLocation.EndOfPathPosition.IsSet())
55   Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("%s"), !NavData ? TEXT("Invalid NavData") : TEXT("EndOfPathPosition not set") )
56   Возвращает false
59 Объявляет — FPathFindingQuery Query(NavMeshSubsystem, *NavData, AgentNavLocation, InTargetLocation.EndOfPathPosition.GetValue());
62 Если (!Query.NavData.IsValid())
64   Записывает в Query.NavData значение NavMeshSubsystem->GetNavDataForProps(NavAgentProperties, Query.StartLocation)
67 Объявляет — FPathFindingResult Result(ENavigationQueryResult::Error);
68 Если (Query.NavData.IsValid())
70   Если (bDisplayDebug)
72     Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("requesting synchronous path"))
75   Записывает в Result значение Query.NavData->FindPath(NavAgentProperties, Query)
78 Если (Result.IsSuccessful())
80   Вызывает Result.Path->RemoveOverlappingPoints(FNavCorridor::OverlappingPointTolerance)
83   Если (Result.Path.Get()->GetPathPoints().Num() > 1)
86     Если (bDisplayDebug)
88       Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("path found"))
91     Объявляет — FMassNavMeshCachedPathFragment& CachedPathFragment = Context.GetExternalData(CachedPathHandle);
92     Записывает в CachedPathFragment.NavPath значение Result.Path
94     Записывает в CachedPathFragment.PathSource значение EMassNavigationPathSource::NavMesh
97     Записывает в CachedPathFragment.Corridor значение MakeShared<FNavCorridor>()
98     Объявляет — const FSharedConstNavQueryFilter NavQueryFilter = Query.QueryFilter ? Query.QueryFilter : NavData->GetDefaultQueryFilter();
100     Объявляет — FNavCorridorParams CorridorParams;
101     Вызывает CorridorParams.SetFromWidth(InstanceData.CorridorWidth)
102     Записывает в CorridorParams.PathOffsetFromBoundaries значение InstanceData.OffsetFromBoundaries
104     Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("FMassNavMeshPathFollowTask::RequestPath"))
105     Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("Start: %s, End: %s"), *CachedPathFragment.NavPath->GetPathPoints()[0].Location.ToCompactString(), *CachedPathFragment.NavPath->GetPathPoints().Last().Location.ToCompactString())
108     Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("Corridor params - %s"), *CorridorParams.ToString())
110     Вызывает CachedPathFragment.Corridor->BuildFromPath(*CachedPathFragment.NavPath, NavQueryFilter, CorridorParams)
112     Если (InstanceData.OffsetCornersFromBoundaries > 0.f)
114       Вызывает CachedPathFragment.Corridor->OffsetPathLocationsFromWalls(InstanceData.OffsetCornersFromBoundaries)
118     Объявляет — FMassNavMeshShortPathFragment& ShortPathFragment = Context.GetExternalData(ShortPathHandle);
119     Вызывает ShortPathFragment.RequestShortPath(CachedPathFragment.Corridor, /*NavCorridorStartIndex*/0, /*NumLeadingPoints*/0, InstanceData.EndDistanceThreshold)
121     Записывает в CachedPathFragment.NavPathNextStartIndex значение (uint16)FMath::Max(ShortPathFragment.NumPoints - FMassNavMeshShortPathFragment::NumPointsBeyondUpdate - FMassNavMeshCachedPathFragment::NumLeadingPoints, 0)
124     Объявляет — FMassMoveTargetFragment& MoveTarget = Context.GetExternalData(MoveTargetHandle);
125     Объявляет — const FMassMovementParameters& MovementParams = Context.GetExternalData(MovementParamsHandle);
126     Объявляет — float DesiredSpeed = FMath::Min( MovementParams.GenerateDesiredSpeed(InstanceData.MovementStyle, MassContext.GetEntity().Index) * InstanceData.SpeedScale, MovementParams.MaxSpeed);
131     Объявляет — const FMassDesiredMovementFragment& DesiredMovementFragment = Context.GetExternalData(DesiredMovementHandle);
132     Записывает в DesiredSpeed значение FMath::Min(DesiredSpeed, DesiredMovementFragment.DesiredMaxSpeedOverride)
134     Вызывает MoveTarget.DesiredSpeed.Set(DesiredSpeed)
136     Вызывает MoveTarget.CreateNewAction(EMassMovementAction::Move, *Context.GetWorld())
138     Возвращает true
141   Возвращает true
144 Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("Failed to find a path, result: %s (start: %s, end: %s"), *UEnum::GetValueAsString(Result.Result), *Query.StartLocation.ToCompactString(), *Query.EndLocation.ToCompactString())
147 Возвращает false
```

<a id="sym-28937"></a>

## FMassNavMeshPathFollowTask::UpdateShortPath

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshPathFollowTask.cpp, строка 150 · function

```
bool FMassNavMeshPathFollowTask::UpdateShortPath(FStateTreeExecutionContext & Context) const
```

AST · строки 150–164

```
152 Объявляет — FMassNavMeshPathFollowTaskInstanceData& InstanceData = Context.GetInstanceData<FMassNavMeshPathFollowTaskInstanceData>(*this);
154 Объявляет — FMassNavMeshCachedPathFragment& CachedPathFragment = Context.GetExternalData(CachedPathHandle);
155 Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("updating short path, starting at index %i"), CachedPathFragment.NavPathNextStartIndex)
157 Объявляет — FMassNavMeshShortPathFragment& ShortPathFragment = Context.GetExternalData(ShortPathHandle);
159 Вызывает ShortPathFragment.RequestShortPath(CachedPathFragment.Corridor, CachedPathFragment.NavPathNextStartIndex, CachedPathFragment.NumLeadingPoints, InstanceData.EndDistanceThreshold)
161 Обновляет CachedPathFragment.NavPathNextStartIndex операцией += с (uint16)FMath::Max(ShortPathFragment.NumPoints - FMassNavMeshShortPathFragment::NumPointsBeyondUpdate - FMassNavMeshCachedPathFragment::NumLeadingPoints, 0)
163 Возвращает true
```

<a id="sym-28938"></a>

## FMassNavMeshPathFollowTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshPathFollowTask.cpp, строка 166 · function

```
EStateTreeRunStatus FMassNavMeshPathFollowTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 166–193

```
168 Объявляет — FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
169 Объявляет — FMassNavMeshPathFollowTaskInstanceData& InstanceData = Context.GetInstanceData<FMassNavMeshPathFollowTaskInstanceData>(*this);
171 Объявляет — bool bDisplayDebug = false;
172 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
173   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
175 Если (bDisplayDebug)
177   Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("enterstate."))
180 Если (!InstanceData.TargetLocation.EndOfPathPosition.IsSet())
182   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Target is not defined."))
183   Возвращает EStateTreeRunStatus::Failed
186 Если (!RequestPath(Context, InstanceData.TargetLocation))
188   Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("Failed to request path."))
189   Возвращает EStateTreeRunStatus::Failed
192 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28939"></a>

## FMassNavMeshPathFollowTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshPathFollowTask.cpp, строка 195 · function

```
EStateTreeRunStatus FMassNavMeshPathFollowTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 195–229

```
197 Объявляет — FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
199 Объявляет — FMassNavMeshPathFollowTaskInstanceData& InstanceData = Context.GetInstanceData<FMassNavMeshPathFollowTaskInstanceData>(*this);
201 Объявляет — FMassNavMeshShortPathFragment& ShortPathFragment = Context.GetExternalData(ShortPathHandle);
203 Объявляет — bool bDisplayDebug = false;
204 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
205   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
207 Если (bDisplayDebug)
209   Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("tick"))
213 Если (ShortPathFragment.IsDone() && ShortPathFragment.bPartialResult)
215   Если (!InstanceData.TargetLocation.EndOfPathPosition.IsSet())
217     Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Target is not defined."))
218     Возвращает EStateTreeRunStatus::Failed
221   Если (!UpdateShortPath(Context))
223     Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Failed to update short path."))
224     Возвращает EStateTreeRunStatus::Failed
228 Возвращает ShortPathFragment.IsDone() ? EStateTreeRunStatus::Succeeded : EStateTreeRunStatus::Running
```

<a id="sym-28940"></a>

## FMassNavMeshStandTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshStandTask.cpp, строка 16 · function

```
bool FMassNavMeshStandTask::Link(FStateTreeLinker & Linker)
```

AST · строки 16–25

```
18 Вызывает Linker.LinkExternalData(MoveTargetHandle)
19 Вызывает Linker.LinkExternalData(ShortPathHandle)
20 Вызывает Linker.LinkExternalData(MovementParamsHandle)
21 Вызывает Linker.LinkExternalData(MassSignalSubsystemHandle)
22 Вызывает Linker.LinkExternalData(TransformHandle)
24 Возвращает true
```

<a id="sym-28941"></a>

## FMassNavMeshStandTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshStandTask.cpp, строка 27 · function

```
EStateTreeRunStatus FMassNavMeshStandTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 27–65

```
29 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
31 Объявляет — const FMassMovementParameters& MovementParams = Context.GetExternalData(MovementParamsHandle);
33 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
35 Объявляет — FMassNavMeshShortPathFragment& ShortPath = Context.GetExternalData(ShortPathHandle);
36 Объявляет — FMassMoveTargetFragment& MoveTarget = Context.GetExternalData(MoveTargetHandle);
38 Объявляет — const UWorld* World = Context.GetWorld();
39 Вызывает checkf(World != nullptr, TEXT("A valid world is expected from the execution context."))
41 Объявляет — const FVector AgentNavLocation = Context.GetExternalData(TransformHandle).GetTransform().GetLocation();
42 Записывает в MoveTarget.Center значение AgentNavLocation
43 Вызывает MoveTarget.CreateNewAction(EMassMovementAction::Stand, *World)
45 Объявляет — const bool bSuccess = UE::MassNavigation::ActivateActionStand(Context.GetOwner(), MassStateTreeContext.GetEntity(), MovementParams.DefaultDesiredSpeed, MoveTarget, ShortPath);
48 Если (!bSuccess)
50   Возвращает EStateTreeRunStatus::Failed
53 Записывает в InstanceData.Time значение 0.f
57 Если (InstanceData.Duration > 0.f)
59   Объявляет — UMassSignalSubsystem& MassSignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
60   Вызывает MassSignalSubsystem.DelaySignalEntityDeferred(MassStateTreeContext.GetMassEntityExecutionContext(), UE::Mass::Signals::StandTaskFinished, MassStateTreeContext.GetEntity(), InstanceData.Duration)
64 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28942"></a>

## FMassNavMeshStandTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassNavMeshStandTask.cpp, строка 67 · function

```
EStateTreeRunStatus FMassNavMeshStandTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 67–75

```
69 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
71 Обновляет InstanceData.Time операцией += с DeltaTime
73 Возвращает InstanceData.Duration <= 0.f ? EStateTreeRunStatus::Running : (InstanceData.Time < InstanceData.Duration ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Succeeded)
```

<a id="sym-28943"></a>

## FMassUseSmartObjectTask::FMassUseSmartObjectTask

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassUseSmartObjectTask.cpp, строка 23 · function

```
FMassUseSmartObjectTask::FMassUseSmartObjectTask()
```

Выполняет присваивание bShouldStateChangeOnReselect из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–27

```
26 Записывает в bShouldStateChangeOnReselect значение false
```

<a id="sym-28944"></a>

## FMassUseSmartObjectTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassUseSmartObjectTask.cpp, строка 29 · function

```
bool FMassUseSmartObjectTask::Link(FStateTreeLinker & Linker)
```

AST · строки 29–37

```
31 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
32 Вызывает Linker.LinkExternalData(MassSignalSubsystemHandle)
33 Вызывает Linker.LinkExternalData(SmartObjectUserHandle)
34 Вызывает Linker.LinkExternalData(MoveTargetHandle)
36 Возвращает true
```

<a id="sym-28945"></a>

## FMassUseSmartObjectTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassUseSmartObjectTask.cpp, строка 39 · function

```
void FMassUseSmartObjectTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 39–45

```
41 Вызывает Builder.AddReadWrite(SmartObjectSubsystemHandle)
42 Вызывает Builder.AddReadWrite(MassSignalSubsystemHandle)
43 Вызывает Builder.AddReadWrite(SmartObjectUserHandle)
44 Вызывает Builder.AddReadWrite(MoveTargetHandle)
```

<a id="sym-28946"></a>

## FMassUseSmartObjectTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassUseSmartObjectTask.cpp, строка 47 · function

```
EStateTreeRunStatus FMassUseSmartObjectTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 47–80

```
49 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
51 Если (SOUser.InteractionHandle.IsValid())
53   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Agent is already using smart object slot %s."), *LexToString(SOUser.InteractionHandle))
54   Возвращает EStateTreeRunStatus::Failed
57 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
58 Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
59 Объявляет — FMassMoveTargetFragment& MoveTarget = Context.GetExternalData(MoveTargetHandle);
61 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
64 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
65 Объявляет — const FMassSmartObjectHandler MassSmartObjectHandler(MassStateTreeContext.GetMassEntityExecutionContext(), SmartObjectSubsystem, SignalSubsystem);
67 Если (!MassSmartObjectHandler.StartUsingSmartObject(MassStateTreeContext.GetEntity(), SOUser, InstanceData.ClaimedSlot))
69   Возвращает EStateTreeRunStatus::Failed
73 Объявляет — const UWorld* World = Context.GetWorld();
74 Вызывает checkf(World != nullptr, TEXT("A valid world is expected from the execution context"))
76 Вызывает MoveTarget.CreateNewAction(EMassMovementAction::Animate, *World)
77 Объявляет — const bool bSuccess = UE::MassNavigation::ActivateActionAnimate(*World, Context.GetOwner(), MassStateTreeContext.GetEntity(), MoveTarget);
79 Возвращает bSuccess ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Failed
```

<a id="sym-28947"></a>

## FMassUseSmartObjectTask::ExitState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassUseSmartObjectTask.cpp, строка 82 · function

```
void FMassUseSmartObjectTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 82–100

```
84 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
86 Если (SOUser.InteractionHandle.IsValid())
88   Вызывает MASSBEHAVIOR_LOG(VeryVerbose, TEXT("Exiting state with a valid InteractionHandle: stop using the smart object."))
90   Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
91   Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
92   Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
93   Объявляет — const FMassSmartObjectHandler MassSmartObjectHandler(MassStateTreeContext.GetMassEntityExecutionContext(), SmartObjectSubsystem, SignalSubsystem);
94   Вызывает MassSmartObjectHandler.StopUsingSmartObject(MassStateTreeContext.GetEntity(), SOUser, EMassSmartObjectInteractionStatus::Aborted)
96 Иначе
98   Вызывает MASSBEHAVIOR_LOG(VeryVerbose, TEXT("Exiting state with an invalid ClaimHandle: nothing to do."))
```

<a id="sym-28948"></a>

## FMassUseSmartObjectTask::StateCompleted

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassUseSmartObjectTask.cpp, строка 102 · function

```
void FMassUseSmartObjectTask::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates) const
```

AST · строки 102–119

```
104 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
106 Если (SOUser.InteractionHandle.IsValid())
108   Вызывает MASSBEHAVIOR_LOG(VeryVerbose, TEXT("Completing state with a valid InteractionHandle: stop using the smart object."))
110   Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
111   Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
112   Объявляет — UMassSignalSubsystem& SignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
113   Объявляет — const FMassSmartObjectHandler MassSmartObjectHandler(MassStateTreeContext.GetMassEntityExecutionContext(), SmartObjectSubsystem, SignalSubsystem);
114   Объявляет — const EMassSmartObjectInteractionStatus NewStatus = (CompletionStatus == EStateTreeRunStatus::Succeeded) ? EMassSmartObjectInteractionStatus::TaskCompleted : EMassSmartObjectInteractionStatus::Aborted;
117   Вызывает MassSmartObjectHandler.StopUsingSmartObject(MassStateTreeContext.GetEntity(), SOUser, NewStatus)
```

<a id="sym-28949"></a>

## FMassUseSmartObjectTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassUseSmartObjectTask.cpp, строка 121 · function

```
EStateTreeRunStatus FMassUseSmartObjectTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 121–159

```
123 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Failed;
125 Объявляет — FMassSmartObjectUserFragment& SOUser = Context.GetExternalData(SmartObjectUserHandle);
126 Выбор ветви — switch (SOUser.InteractionStatus)
128   Ветка EMassSmartObjectInteractionStatus::InProgress
129     Вызывает MASSBEHAVIOR_LOG(VeryVerbose, TEXT("Interacting ..."))
130     Записывает в Status значение EStateTreeRunStatus::Running
131     Выходит из ближайшего цикла или switch — break;
133   Ветка EMassSmartObjectInteractionStatus::BehaviorCompleted
134     Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Behavior completed"))
135     Записывает в Status значение EStateTreeRunStatus::Succeeded
136     Выходит из ближайшего цикла или switch — break;
138   Ветка EMassSmartObjectInteractionStatus::TaskCompleted
139     Вызывает ensureMsgf(false, TEXT("Not expecting to tick an already completed task"))
140     Записывает в Status значение EStateTreeRunStatus::Failed
141     Выходит из ближайшего цикла или switch — break;
143   Ветка EMassSmartObjectInteractionStatus::Aborted
144     Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Interaction aborted"))
145     Записывает в Status значение EStateTreeRunStatus::Failed
146     Выходит из ближайшего цикла или switch — break;
148   Ветка EMassSmartObjectInteractionStatus::Unset
149     Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Error while using smart object: interaction state is not valid"))
150     Записывает в Status значение EStateTreeRunStatus::Failed
151     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Вызывает ensureMsgf(false, TEXT("Unhandled interaction status %s => Returning EStateTreeRunStatus::Failed"), *UEnum::GetValueAsString(SOUser.InteractionStatus))
155     Записывает в Status значение EStateTreeRunStatus::Failed
158 Возвращает Status
```

<a id="sym-28950"></a>

## FMassZoneGraphFindEscapeTarget::FMassZoneGraphFindEscapeTarget

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphFindEscapeTarget.cpp, строка 19 · function

```
FMassZoneGraphFindEscapeTarget::FMassZoneGraphFindEscapeTarget()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-28951"></a>

## FMassZoneGraphFindEscapeTarget::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphFindEscapeTarget.cpp, строка 23 · function

```
bool FMassZoneGraphFindEscapeTarget::Link(FStateTreeLinker & Linker)
```

AST · строки 23–30

```
25 Вызывает Linker.LinkExternalData(LocationHandle)
26 Вызывает Linker.LinkExternalData(ZoneGraphSubsystemHandle)
27 Вызывает Linker.LinkExternalData(ZoneGraphAnnotationSubsystemHandle)
29 Возвращает true
```

<a id="sym-28952"></a>

## FMassZoneGraphFindEscapeTarget::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphFindEscapeTarget.cpp, строка 32 · function

```
void FMassZoneGraphFindEscapeTarget::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 32–37

```
34 Вызывает Builder.AddReadOnly(LocationHandle)
35 Вызывает Builder.AddReadOnly(ZoneGraphSubsystemHandle)
36 Вызывает Builder.AddReadOnly(ZoneGraphAnnotationSubsystemHandle)
```

<a id="sym-28953"></a>

## FMassZoneGraphFindEscapeTarget::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphFindEscapeTarget.cpp, строка 39 · function

```
EStateTreeRunStatus FMassZoneGraphFindEscapeTarget::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 39–152

```
41 Объявляет — FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
42 Объявляет — bool bDisplayDebug = false;
44 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
45   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
48 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
49 Объявляет — UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetExternalData(ZoneGraphSubsystemHandle);
50 Объявляет — UZoneGraphAnnotationSubsystem& ZoneGraphAnnotationSubsystem = Context.GetExternalData(ZoneGraphAnnotationSubsystemHandle);
52 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
54 Если (!LaneLocation.LaneHandle.IsValid())
56   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Invalid lane handle."))
57   Возвращает EStateTreeRunStatus::Failed
60 Объявляет — const FZoneGraphStorage* ZoneGraphStorage = ZoneGraphSubsystem.GetZoneGraphStorage(LaneLocation.LaneHandle.DataHandle);
61 Если (!ZoneGraphStorage)
63   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Missing ZoneGraph Storage for current lane %s."), *LaneLocation.LaneHandle.ToString())
64   Возвращает EStateTreeRunStatus::Failed
67 Объявляет — const UZoneGraphDisturbanceAnnotation* DisturbanceAnnotation = Cast<const UZoneGraphDisturbanceAnnotation>(ZoneGraphAnnotationSubsystem.GetFirstAnnotationForTag(DisturbanceAnnotationTag));
68 Если (!DisturbanceAnnotation)
70   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Failed to find Flee Behavior for tag %s on lane %s."), *UE::ZoneGraph::Helpers::GetTagName(DisturbanceAnnotationTag).ToString(), *LaneLocation.LaneHandle.ToString())
71   Возвращает EStateTreeRunStatus::Failed
74 Объявляет — const FZoneGraphEscapeLaneAction* EscapeAction = DisturbanceAnnotation->GetEscapeAction(LaneLocation.LaneHandle);
75 Если (!EscapeAction)
77   Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("Failed to find escape action for current lane %s."), *LaneLocation.LaneHandle.ToString())
78   Возвращает EStateTreeRunStatus::Failed
81 Объявляет — const uint8 SpanIndex = EscapeAction->FindSpanIndex(LaneLocation.DistanceAlongLane);
82 Объявляет — const FZoneGraphEscapeLaneSpan& EscapeSpan = EscapeAction->Spans[SpanIndex];
83 Объявляет — const float MoveDir = EscapeSpan.bReverseLaneDirection ? -1.f : 1.f;
85 Объявляет — constexpr float AdjacentMoveDistance = 50.0f;
86 Объявляет — constexpr float MoveDistanceRandomDeviation = 250.0f;
87 Объявляет — constexpr float BaseMoveDistance = 800.0f;
88 Объявляет — const float MoveDistance = FMath::Max(0.0f, BaseMoveDistance + FMath::RandRange(-MoveDistanceRandomDeviation, MoveDistanceRandomDeviation));
90 Если (EscapeSpan.ExitLaneIndex == INDEX_NONE)
95   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Invalid flee exit lane."))
96   Возвращает EStateTreeRunStatus::Failed
99 Если (EscapeSpan.ExitLinkType == EZoneLaneLinkType::Adjacent)
108   Записывает в InstanceData.EscapeTargetLocation.LaneHandle значение LaneLocation.LaneHandle
109   Записывает в InstanceData.EscapeTargetLocation.TargetDistance значение FMath::Clamp(LaneLocation.DistanceAlongLane + AdjacentMoveDistance * MoveDir, 0.f, LaneLocation.LaneLength)
110   Записывает в InstanceData.EscapeTargetLocation.NextExitLinkType значение EZoneLaneLinkType::Adjacent
111   Записывает в InstanceData.EscapeTargetLocation.NextLaneHandle значение FZoneGraphLaneHandle(EscapeSpan.ExitLaneIndex, ZoneGraphStorage->DataHandle)
112   Записывает в InstanceData.EscapeTargetLocation.bMoveReverse значение EscapeSpan.bReverseLaneDirection
113   Записывает в InstanceData.EscapeTargetLocation.EndOfPathIntent значение EMassMovementAction::Move
115   Вызывает MASSBEHAVIOR_CLOG(bDisplayDebug, Log, TEXT("Switching from lane %s to adjacent lane %s."), *LaneLocation.LaneHandle.ToString(), *InstanceData.EscapeTargetLocation.NextLaneHandle.ToString())
118 Иначе
121   Записывает в InstanceData.EscapeTargetLocation.LaneHandle значение LaneLocation.LaneHandle
122   Записывает в InstanceData.EscapeTargetLocation.TargetDistance значение LaneLocation.DistanceAlongLane + MoveDistance * MoveDir
123   Записывает в InstanceData.EscapeTargetLocation.NextExitLinkType значение EZoneLaneLinkType::None
124   Вызывает InstanceData.EscapeTargetLocation.NextLaneHandle.Reset()
125   Записывает в InstanceData.EscapeTargetLocation.bMoveReverse значение EscapeSpan.bReverseLaneDirection
126   Записывает в InstanceData.EscapeTargetLocation.EndOfPathIntent значение EMassMovementAction::Move
129   Объявляет — const bool bPastStart = InstanceData.EscapeTargetLocation.TargetDistance < 0.0f;
130   Объявляет — const bool bPastEnd = InstanceData.EscapeTargetLocation.TargetDistance > LaneLocation.LaneLength;
131   Если (bPastStart || bPastEnd)
133     Записывает в InstanceData.EscapeTargetLocation.TargetDistance значение FMath::Clamp(InstanceData.EscapeTargetLocation.TargetDistance, 0.0f, LaneLocation.LaneLength)
135     Записывает в InstanceData.EscapeTargetLocation.NextExitLinkType значение EscapeSpan.ExitLinkType
136     Записывает в InstanceData.EscapeTargetLocation.NextLaneHandle значение FZoneGraphLaneHandle(EscapeSpan.ExitLaneIndex, ZoneGraphStorage->DataHandle)
138     Вызывает MASSBEHAVIOR_CLOG(bDisplayDebug, Log, TEXT("Advancing %s along flee lane %s to next lane %s at distance %.1f."), InstanceData.EscapeTargetLocation.bMoveReverse ? TEXT("forward") : TEXT("reverse"), *InstanceData.EscapeTargetLocation.LaneHandle.ToString(), *InstanceData.EscapeTargetLocation.NextLaneHandle.ToString(), InstanceData.EscapeTargetLocation.TargetDistance)
143   Иначе
145     Вызывает MASSBEHAVIOR_CLOG(bDisplayDebug, Log, TEXT("Advancing %s along flee lane %s to distance %.1f."), InstanceData.EscapeTargetLocation.bMoveReverse ? TEXT("forward") : TEXT("reverse"), *InstanceData.EscapeTargetLocation.LaneHandle.ToString(), InstanceData.EscapeTargetLocation.TargetDistance)
151 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28954"></a>

## FMassZoneGraphFindSmartObjectTarget::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphFindSmartObjectTarget.cpp, строка 16 · function

```
bool FMassZoneGraphFindSmartObjectTarget::Link(FStateTreeLinker & Linker)
```

AST · строки 16–23

```
18 Вызывает Linker.LinkExternalData(LocationHandle)
19 Вызывает Linker.LinkExternalData(AnnotationSubsystemHandle)
20 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
22 Возвращает true
```

<a id="sym-28955"></a>

## FMassZoneGraphFindSmartObjectTarget::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphFindSmartObjectTarget.cpp, строка 25 · function

```
void FMassZoneGraphFindSmartObjectTarget::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 25–30

```
27 Вызывает Builder.AddReadOnly(LocationHandle)
28 Вызывает Builder.AddReadOnly(AnnotationSubsystemHandle)
29 Вызывает Builder.AddReadOnly(SmartObjectSubsystemHandle)
```

<a id="sym-28956"></a>

## FMassZoneGraphFindSmartObjectTarget::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphFindSmartObjectTarget.cpp, строка 32 · function

```
EStateTreeRunStatus FMassZoneGraphFindSmartObjectTarget::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 32–92

```
34 Объявляет — const UZoneGraphAnnotationSubsystem& AnnotationSubsystem = Context.GetExternalData(AnnotationSubsystemHandle);
35 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
36 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
37 Объявляет — const FZoneGraphLaneHandle LaneHandle(LaneLocation.LaneHandle);
39 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
41 Вызывает InstanceData.SmartObjectLocation.Reset()
43 Если (!InstanceData.ClaimedSlot.SmartObjectHandle.IsValid())
45   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Invalid claimed smart object ID."))
46   Возвращает EStateTreeRunStatus::Failed
49 Если (!LaneHandle.IsValid())
51   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Invalid lane location."))
52   Возвращает EStateTreeRunStatus::Failed
55 Объявляет — const FZoneGraphTag SmartObjectTag = GetDefault<UMassSmartObjectSettings>()->SmartObjectTag;
56 Объявляет — const USmartObjectZoneAnnotations* SOAnnotations = Cast<USmartObjectZoneAnnotations>(AnnotationSubsystem.GetFirstAnnotationForTag(SmartObjectTag));
57 Объявляет — const FTransform Transform = SmartObjectSubsystem.GetSlotTransform(InstanceData.ClaimedSlot).Get(FTransform::Identity);
59 Записывает в InstanceData.SmartObjectLocation.LaneHandle значение LaneHandle
60 Записывает в InstanceData.SmartObjectLocation.NextExitLinkType значение EZoneLaneLinkType::None
61 Вызывает InstanceData.SmartObjectLocation.NextLaneHandle.Reset()
62 Записывает в InstanceData.SmartObjectLocation.bMoveReverse значение false
63 Записывает в InstanceData.SmartObjectLocation.EndOfPathIntent значение EMassMovementAction::Stand
64 Записывает в InstanceData.SmartObjectLocation.EndOfPathPosition значение Transform.GetLocation()
69 Вызывает InstanceData.SmartObjectLocation.AnticipationDistance.Set(100.f)
72 Объявляет — TOptional<FSmartObjectLaneLocation> SmartObjectLaneLocation;
73 Если (SOAnnotations != nullptr)
75   Записывает в SmartObjectLaneLocation значение SOAnnotations->GetSmartObjectLaneLocation(LaneHandle.DataHandle, InstanceData.ClaimedSlot.SmartObjectHandle)
78 Если (SmartObjectLaneLocation.IsSet())
81   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Claim successful: create path along lane to reach interaction location."))
82   Записывает в InstanceData.SmartObjectLocation.TargetDistance значение SmartObjectLaneLocation.GetValue().DistanceAlongLane
84 Иначе
87   Вызывает MASSBEHAVIOR_LOG(Warning, TEXT("Claim successful: create path from current lane location directly to interaction location since SmartObject zone annotations weren't found."))
88   Записывает в InstanceData.SmartObjectLocation.TargetDistance значение LaneLocation.DistanceAlongLane
91 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28957"></a>

## FMassZoneGraphPathFollowTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphPathFollowTask.cpp, строка 19 · function

```
bool FMassZoneGraphPathFollowTask::Link(FStateTreeLinker & Linker)
```

AST · строки 19–31

```
21 Вызывает Linker.LinkExternalData(LocationHandle)
22 Вызывает Linker.LinkExternalData(MoveTargetHandle)
23 Вызывает Linker.LinkExternalData(PathRequestHandle)
24 Вызывает Linker.LinkExternalData(ShortPathHandle)
25 Вызывает Linker.LinkExternalData(CachedLaneHandle)
26 Вызывает Linker.LinkExternalData(AgentRadiusHandle)
27 Вызывает Linker.LinkExternalData(MovementParamsHandle)
28 Вызывает Linker.LinkExternalData(ZoneGraphSubsystemHandle)
30 Возвращает true
```

<a id="sym-28958"></a>

## FMassZoneGraphPathFollowTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphPathFollowTask.cpp, строка 33 · function

```
void FMassZoneGraphPathFollowTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 33–43

```
35 Вызывает Builder.AddReadOnly(LocationHandle)
36 Вызывает Builder.AddReadWrite(MoveTargetHandle)
37 Вызывает Builder.AddReadWrite(PathRequestHandle)
38 Вызывает Builder.AddReadWrite(ShortPathHandle)
39 Вызывает Builder.AddReadWrite(CachedLaneHandle)
40 Вызывает Builder.AddReadOnly(AgentRadiusHandle)
41 Вызывает Builder.AddReadOnly(MovementParamsHandle)
42 Вызывает Builder.AddReadOnly(ZoneGraphSubsystemHandle)
```

<a id="sym-28959"></a>

## FMassZoneGraphPathFollowTask::RequestPath

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphPathFollowTask.cpp, строка 45 · function

```
bool FMassZoneGraphPathFollowTask::RequestPath(FMassStateTreeExecutionContext & Context,const FMassZoneGraphTargetLocation & RequestedTargetLocation) const
```

AST · строки 45–100

```
47 Объявляет — const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetExternalData(ZoneGraphSubsystemHandle);
48 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
49 Объявляет — const FAgentRadiusFragment& AgentRadius = Context.GetExternalData(AgentRadiusHandle);
50 Объявляет — FMassZoneGraphShortPathFragment& ShortPath = Context.GetExternalData(ShortPathHandle);
51 Объявляет — FMassZoneGraphCachedLaneFragment& CachedLane = Context.GetExternalData(CachedLaneHandle);
52 Объявляет — FMassMoveTargetFragment& MoveTarget = Context.GetExternalData(MoveTargetHandle);
53 Объявляет — FMassZoneGraphPathRequestFragment& RequestFragment = Context.GetExternalData(PathRequestHandle);
54 Объявляет — const FMassMovementParameters& MovementParams = Context.GetExternalData(MovementParamsHandle);
56 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
58 Объявляет — bool bDisplayDebug = false;
59 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
60   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(Context.GetEntity())
63 Если (RequestedTargetLocation.LaneHandle != LaneLocation.LaneHandle)
65   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Target location lane %s does not match current lane location %s."), *RequestedTargetLocation.LaneHandle.ToString(), *LaneLocation.LaneHandle.ToString())
67   Возвращает false
70 Если (bDisplayDebug)
72   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("PathFollow Request: %s, lane %s, Start: %f End:%f, next lane %s."), RequestedTargetLocation.bMoveReverse ? TEXT("reverse") : TEXT("forward"), *LaneLocation.LaneHandle.ToString(), LaneLocation.DistanceAlongLane, RequestedTargetLocation.TargetDistance, *RequestedTargetLocation.NextLaneHandle.ToString())
80 Объявляет — FZoneGraphShortPathRequest& PathRequest = RequestFragment.PathRequest;
81 Записывает в PathRequest.StartPosition значение MoveTarget.Center
82 Записывает в PathRequest.bMoveReverse значение RequestedTargetLocation.bMoveReverse
83 Записывает в PathRequest.TargetDistance значение RequestedTargetLocation.TargetDistance
84 Записывает в PathRequest.NextLaneHandle значение RequestedTargetLocation.NextLaneHandle
85 Записывает в PathRequest.NextExitLinkType значение RequestedTargetLocation.NextExitLinkType
86 Записывает в PathRequest.EndOfPathIntent значение RequestedTargetLocation.EndOfPathIntent
87 Записывает в PathRequest.bIsEndOfPathPositionSet значение RequestedTargetLocation.EndOfPathPosition.IsSet()
88 Записывает в PathRequest.EndOfPathPosition значение RequestedTargetLocation.EndOfPathPosition.Get(FVector::ZeroVector)
89 Записывает в PathRequest.bIsEndOfPathDirectionSet значение RequestedTargetLocation.EndOfPathDirection.IsSet()
90 Вызывает PathRequest.EndOfPathDirection.Set(RequestedTargetLocation.EndOfPathDirection.Get(FVector::ForwardVector))
91 Записывает в PathRequest.AnticipationDistance значение RequestedTargetLocation.AnticipationDistance
92 Вызывает PathRequest.EndOfPathOffset.Set(FMath::RandRange(-AgentRadius.Radius, AgentRadius.Radius))
94 Объявляет — const float DesiredSpeed = FMath::Min(MovementParams.GenerateDesiredSpeed(InstanceData.MovementStyle, Context.GetEntity().Index) * InstanceData.SpeedScale, MovementParams.MaxSpeed);
95 Объявляет — const UWorld* World = Context.GetWorld();
96 Вызывает checkf(World != nullptr, TEXT("A valid world is expected from the execution context"))
98 Вызывает MoveTarget.CreateNewAction(EMassMovementAction::Move, *World)
99 Возвращает UE::MassNavigation::ActivateActionMove(*World, Context.GetOwner(), Context.GetEntity(), ZoneGraphSubsystem, LaneLocation, PathRequest, AgentRadius.Radius, DesiredSpeed, MoveTarget, ShortPath, CachedLane)
```

<a id="sym-28960"></a>

## FMassZoneGraphPathFollowTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphPathFollowTask.cpp, строка 102 · function

```
EStateTreeRunStatus FMassZoneGraphPathFollowTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 102–140

```
104 Объявляет — FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
105 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
107 Объявляет — bool bDisplayDebug = false;
108 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
109   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
111 Если (bDisplayDebug)
113   Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("enterstate."))
116 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
117 Объявляет — const FMassZoneGraphTargetLocation* TargetLocation = InstanceData.TargetLocation.GetMutablePtr<FMassZoneGraphTargetLocation>(Context);
119 Если (TargetLocation == nullptr)
121   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Target is not defined."))
122   Возвращает EStateTreeRunStatus::Failed
125 Если (TargetLocation->LaneHandle != LaneLocation.LaneHandle)
130   Вызывает MASSBEHAVIOR_LOG(Log, TEXT("Target is not on current lane, target lane is %s expected %s."), *TargetLocation->LaneHandle.ToString(), *LaneLocation.LaneHandle.ToString())
131   Возвращает EStateTreeRunStatus::Failed
134 Если (!RequestPath(MassContext, *TargetLocation))
136   Возвращает EStateTreeRunStatus::Failed
139 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28961"></a>

## FMassZoneGraphPathFollowTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphPathFollowTask.cpp, строка 142 · function

```
EStateTreeRunStatus FMassZoneGraphPathFollowTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 142–182

```
144 Объявляет — FMassStateTreeExecutionContext& MassContext = static_cast<FMassStateTreeExecutionContext&>(Context);
145 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
147 Объявляет — bool bDisplayDebug = false;
148 Ветка препроцессора — #if WITH_MASSGAMEPLAY_DEBUG
149   Записывает в bDisplayDebug значение UE::Mass::Debug::IsDebuggingEntity(MassContext.GetEntity())
151 Если (bDisplayDebug)
153   Вызывает MASSBEHAVIOR_LOG(Verbose, TEXT("tick"))
156 Объявляет — const FMassZoneGraphShortPathFragment& ShortPath = Context.GetExternalData(ShortPathHandle);
157 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
158 Объявляет — const FMassZoneGraphTargetLocation* TargetLocation = InstanceData.TargetLocation.GetMutablePtr<FMassZoneGraphTargetLocation>(Context);
161 Если (ShortPath.IsDone() && ShortPath.bPartialResult)
163   Если (TargetLocation == nullptr)
165     Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Target is not defined."))
166     Возвращает EStateTreeRunStatus::Failed
168   Если (TargetLocation->LaneHandle != LaneLocation.LaneHandle)
170     Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Target is not on current lane, target lane is %s expected %s."), *TargetLocation->LaneHandle.ToString(), *LaneLocation.LaneHandle.ToString())
171     Возвращает EStateTreeRunStatus::Failed
174   Если (!RequestPath(MassContext, *TargetLocation))
176     Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Failed to request path."))
177     Возвращает EStateTreeRunStatus::Failed
181 Возвращает ShortPath.IsDone() ? EStateTreeRunStatus::Succeeded : EStateTreeRunStatus::Running
```

<a id="sym-28962"></a>

## FMassZoneGraphStandTask::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphStandTask.cpp, строка 19 · function

```
bool FMassZoneGraphStandTask::Link(FStateTreeLinker & Linker)
```

AST · строки 19–30

```
21 Вызывает Linker.LinkExternalData(LocationHandle)
22 Вызывает Linker.LinkExternalData(MoveTargetHandle)
23 Вызывает Linker.LinkExternalData(ShortPathHandle)
24 Вызывает Linker.LinkExternalData(CachedLaneHandle)
25 Вызывает Linker.LinkExternalData(MovementParamsHandle)
26 Вызывает Linker.LinkExternalData(ZoneGraphSubsystemHandle)
27 Вызывает Linker.LinkExternalData(MassSignalSubsystemHandle)
29 Возвращает true
```

<a id="sym-28963"></a>

## FMassZoneGraphStandTask::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphStandTask.cpp, строка 32 · function

```
void FMassZoneGraphStandTask::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

AST · строки 32–41

```
34 Вызывает Builder.AddReadOnly(LocationHandle)
35 Вызывает Builder.AddReadWrite(MoveTargetHandle)
36 Вызывает Builder.AddReadWrite(ShortPathHandle)
37 Вызывает Builder.AddReadWrite(CachedLaneHandle)
38 Вызывает Builder.AddReadOnly(MovementParamsHandle)
39 Вызывает Builder.AddReadOnly(ZoneGraphSubsystemHandle)
40 Вызывает Builder.AddReadWrite(MassSignalSubsystemHandle)
```

<a id="sym-28964"></a>

## FMassZoneGraphStandTask::EnterState

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphStandTask.cpp, строка 43 · function

```
EStateTreeRunStatus FMassZoneGraphStandTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 43–86

```
45 Объявляет — const FMassStateTreeExecutionContext& MassStateTreeContext = static_cast<FMassStateTreeExecutionContext&>(Context);
47 Объявляет — const FMassZoneGraphLaneLocationFragment& LaneLocation = Context.GetExternalData(LocationHandle);
48 Объявляет — const UZoneGraphSubsystem& ZoneGraphSubsystem = Context.GetExternalData(ZoneGraphSubsystemHandle);
49 Объявляет — const FMassMovementParameters& MovementParams = Context.GetExternalData(MovementParamsHandle);
51 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
53 Если (!LaneLocation.LaneHandle.IsValid())
55   Вызывает MASSBEHAVIOR_LOG(Error, TEXT("Invalid lande handle"))
56   Возвращает EStateTreeRunStatus::Failed
59 Объявляет — FMassZoneGraphShortPathFragment& ShortPath = Context.GetExternalData(ShortPathHandle);
60 Объявляет — FMassZoneGraphCachedLaneFragment& CachedLane = Context.GetExternalData(CachedLaneHandle);
61 Объявляет — FMassMoveTargetFragment& MoveTarget = Context.GetExternalData(MoveTargetHandle);
65 Объявляет — const UWorld* World = Context.GetWorld();
66 Вызывает checkf(World != nullptr, TEXT("A valid world is expected from the execution context"))
68 Вызывает MoveTarget.CreateNewAction(EMassMovementAction::Stand, *World)
69 Объявляет — const bool bSuccess = UE::MassNavigation::ActivateActionStand(*World, Context.GetOwner(), MassStateTreeContext.GetEntity(), ZoneGraphSubsystem, LaneLocation, MovementParams.DefaultDesiredSpeed, MoveTarget, ShortPath, CachedLane);
70 Если (!bSuccess)
72   Возвращает EStateTreeRunStatus::Failed
75 Записывает в InstanceData.Time значение 0.0f
79 Если (InstanceData.Duration > 0.0f)
81   Объявляет — UMassSignalSubsystem& MassSignalSubsystem = Context.GetExternalData(MassSignalSubsystemHandle);
82   Вызывает MassSignalSubsystem.DelaySignalEntityDeferred(MassStateTreeContext.GetMassEntityExecutionContext(), UE::Mass::Signals::StandTaskFinished, MassStateTreeContext.GetEntity(), InstanceData.Duration)
85 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-28965"></a>

## FMassZoneGraphStandTask::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Private/Tasks/MassZoneGraphStandTask.cpp, строка 88 · function

```
EStateTreeRunStatus FMassZoneGraphStandTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 88–94

```
90 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
92 Обновляет InstanceData.Time операцией += с DeltaTime
93 Возвращает InstanceData.Duration <= 0.0f ? EStateTreeRunStatus::Running : (InstanceData.Time < InstanceData.Duration ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Succeeded)
```

<a id="sym-28966"></a>

## FZoneGraphTagFilterCondition::FZoneGraphTagFilterCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 32 · prototype

```
FZoneGraphTagFilterCondition::FZoneGraphTagFilterCondition()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-28967"></a>

## FZoneGraphTagFilterCondition::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 34 · function

```
const UStruct * FZoneGraphTagFilterCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-28968"></a>

## FZoneGraphTagFilterCondition::TestCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 35 · prototype

```
UE_API bool FZoneGraphTagFilterCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28761)

<a id="sym-28969"></a>

## FZoneGraphTagMaskCondition::FZoneGraphTagMaskCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 67 · prototype

```
FZoneGraphTagMaskCondition::FZoneGraphTagMaskCondition()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-28970"></a>

## FZoneGraphTagMaskCondition::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 69 · function

```
const UStruct * FZoneGraphTagMaskCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-28971"></a>

## FZoneGraphTagMaskCondition::TestCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 70 · prototype

```
UE_API bool FZoneGraphTagMaskCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28762)

<a id="sym-28972"></a>

## FZoneGraphTagCondition::FZoneGraphTagCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 102 · prototype

```
FZoneGraphTagCondition::FZoneGraphTagCondition()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-28973"></a>

## FZoneGraphTagCondition::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 104 · function

```
const UStruct * FZoneGraphTagCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-28974"></a>

## FZoneGraphTagCondition::TestCondition

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Conditions/ZoneGraphTagConditions.h, строка 105 · prototype

```
UE_API bool FZoneGraphTagCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28763)

<a id="sym-28975"></a>

## FMassComponentHitEvaluator::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassComponentHitEvaluator.h, строка 41 · prototype

```
UE_API bool FMassComponentHitEvaluator::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28764)

<a id="sym-28976"></a>

## FMassComponentHitEvaluator::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassComponentHitEvaluator.h, строка 42 · function

```
const UStruct * FMassComponentHitEvaluator::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-28977"></a>

## FMassComponentHitEvaluator::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassComponentHitEvaluator.h, строка 43 · prototype

```
UE_API void FMassComponentHitEvaluator::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28766)

<a id="sym-28978"></a>

## FMassComponentHitEvaluator::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassComponentHitEvaluator.h, строка 44 · prototype

```
UE_API void FMassComponentHitEvaluator::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28765)

<a id="sym-28979"></a>

## FMassZoneGraphAnnotationEvaluator::FMassZoneGraphAnnotationEvaluator

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassZoneGraphAnnotationEvaluator.h, строка 37 · prototype

```
UE_API FMassZoneGraphAnnotationEvaluator::FMassZoneGraphAnnotationEvaluator()
```

[Разбор связанной реализации](symbols-0029.md#sym-28767)

<a id="sym-28980"></a>

## FMassZoneGraphAnnotationEvaluator::Link

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassZoneGraphAnnotationEvaluator.h, строка 40 · prototype

```
UE_API bool FMassZoneGraphAnnotationEvaluator::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0029.md#sym-28768)

<a id="sym-28981"></a>

## FMassZoneGraphAnnotationEvaluator::GetInstanceDataType

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassZoneGraphAnnotationEvaluator.h, строка 41 · function

```
const UStruct * FMassZoneGraphAnnotationEvaluator::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-28982"></a>

## FMassZoneGraphAnnotationEvaluator::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassZoneGraphAnnotationEvaluator.h, строка 42 · prototype

```
UE_API void FMassZoneGraphAnnotationEvaluator::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28770)

<a id="sym-28983"></a>

## FMassZoneGraphAnnotationEvaluator::GetDependencies

Plugins/AI/MassAI/Source/MassAIBehavior/Public/Evaluators/MassZoneGraphAnnotationEvaluator.h, строка 43 · prototype

```
UE_API void FMassZoneGraphAnnotationEvaluator::GetDependencies(UE::MassBehavior::FStateTreeDependencyBuilder & Builder) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28769)

<a id="sym-28984"></a>

## IMassAIBehaviorModule::Get

Plugins/AI/MassAI/Source/MassAIBehavior/Public/IMassAIBehaviorModule.h, строка 25 · function

```
IMassAIBehaviorModule & IMassAIBehaviorModule::Get()
```

Границы Ctags · строки 25–28

```
27 Возвращает FModuleManager::LoadModuleChecked<IMassAIBehaviorModule>( "MassAIBehavior" )
```

<a id="sym-28985"></a>

## IMassAIBehaviorModule::IsAvailable

Plugins/AI/MassAI/Source/MassAIBehavior/Public/IMassAIBehaviorModule.h, строка 35 · function

```
bool IMassAIBehaviorModule::IsAvailable()
```

AST · строки 35–38

```
37 Возвращает FModuleManager::Get().IsModuleLoaded( "MassAIBehavior" )
```

<a id="sym-28986"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassAIBehaviorTypes.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMassBehavior,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-28987"></a>

## UMassBehaviorSettings::UMassBehaviorSettings

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassBehaviorSettings.h, строка 19 · prototype

```
UE_API UMassBehaviorSettings::UMassBehaviorSettings(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0029.md#sym-28757)

<a id="sym-28988"></a>

## UMassComponentHitSubsystem::GetLastHit

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 26 · prototype

```
UE_API const FMassHitResult * UMassComponentHitSubsystem::GetLastHit(const FMassEntityHandle Entity) const
```

[Разбор связанной реализации](symbols-0029.md#sym-28783)

<a id="sym-28989"></a>

## UMassComponentHitSubsystem::Initialize

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 29 · prototype

```
UE_API void UMassComponentHitSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0029.md#sym-28776)

<a id="sym-28990"></a>

## UMassComponentHitSubsystem::Deinitialize

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 30 · prototype

```
UE_API void UMassComponentHitSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0029.md#sym-28779)

<a id="sym-28991"></a>

## UMassComponentHitSubsystem::Tick

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 31 · prototype

```
UE_API void UMassComponentHitSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0029.md#sym-28784)

<a id="sym-28992"></a>

## UMassComponentHitSubsystem::GetStatId

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 32 · prototype

```
UE_API TStatId UMassComponentHitSubsystem::GetStatId() const
```

[Разбор связанной реализации](symbols-0029.md#sym-28785)

<a id="sym-28993"></a>

## UMassComponentHitSubsystem::RegisterForComponentHit

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 34 · prototype

```
UE_API void UMassComponentHitSubsystem::RegisterForComponentHit(const FMassEntityHandle Entity,UCapsuleComponent & CapsuleComponent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28780)

<a id="sym-28994"></a>

## UMassComponentHitSubsystem::UnregisterForComponentHit

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 35 · prototype

```
UE_API void UMassComponentHitSubsystem::UnregisterForComponentHit(FMassEntityHandle Entity,UCapsuleComponent & CapsuleComponent)
```

[Разбор связанной реализации](symbols-0029.md#sym-28781)

<a id="sym-28995"></a>

## UMassComponentHitSubsystem::OnHitCallback

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitSubsystem.h, строка 38 · prototype

```
UE_API void UMassComponentHitSubsystem::OnHitCallback(UPrimitiveComponent * HitComp,AActor * OtherActor,UPrimitiveComponent * OtherComp,FVector NormalImpulse,const FHitResult & Hit)
```

[Разбор связанной реализации](symbols-0029.md#sym-28782)

<a id="sym-28996"></a>

## FMassHitResult::FMassHitResult

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitTypes.h, строка 23 · prototype

```
FMassHitResult::FMassHitResult()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-28997"></a>

## FMassHitResult::FMassHitResult

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitTypes.h, строка 25 · function

```
FMassHitResult::FMassHitResult(const FMassEntityHandle OtherEntity,const double Time)
```

AST · строки 25–30

```
26 Инициализирует — : OtherEntity(OtherEntity) , HitTime(Time) , LastFilteredHitTime(Time)
29 Пустое тело функции.
```

<a id="sym-28998"></a>

## FMassHitResult::IsValid

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassComponentHitTypes.h, строка 32 · function

```
bool FMassHitResult::IsValid() const
```

Возвращает результат OtherEntity.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает OtherEntity.IsValid()
```

<a id="sym-28999"></a>

## FMassLookAtFragment::ResetGaze

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 48 · function

```
void FMassLookAtFragment::ResetGaze()
```

AST · строки 48–59

```
50 Записывает в GazeTargetLocation значение FVector::ZeroVector
51 Записывает в GazeDirection значение FVector::ForwardVector
52 Вызывает GazeTrackedEntity.Reset()
53 Записывает в GazeStartTime значение 0.0f
54 Записывает в GazeDuration значение 0.0f
55 Записывает в RandomGazeMode значение EMassLookAtGazeMode::None
56 Записывает в RandomGazeYawVariation значение 0
57 Записывает в RandomGazePitchVariation значение 0
58 Записывает в bRandomGazeEntities значение false
```

<a id="sym-29000"></a>

## FMassLookAtFragment::ResetAll

Plugins/AI/MassAI/Source/MassAIBehavior/Public/MassLookAtFragments.h, строка 62 · function

```
void FMassLookAtFragment::ResetAll()
```

AST · строки 62–66

```
64 Вызывает ResetMainLookAt()
65 Вызывает ResetGaze()
```

