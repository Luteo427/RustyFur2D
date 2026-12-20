# Записи 1156001–1157000

[По модулям](README.md) · [Предыдущий том](symbols-1156.md) · [Следующий том](symbols-1158.md)

<a id="sym-1156001"></a>

## FBTNodeIndex::FBTNodeIndex

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 460 · function

```
FBTNodeIndex::FBTNodeIndex(uint16 InInstanceIndex,uint16 InExecutionIndex)
```

AST · строки 460–460

```
460 Инициализирует — : InstanceIndex(InInstanceIndex), ExecutionIndex(InExecutionIndex)
460 Пустое тело функции.
```

<a id="sym-1156002"></a>

## FBTNodeIndex::TakesPriorityOver

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 462 · prototype

```
bool FBTNodeIndex::TakesPriorityOver(const FBTNodeIndex & Other) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158801)

<a id="sym-1156003"></a>

## FBTNodeIndex::IsSet

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 463 · function

```
bool FBTNodeIndex::IsSet() const
```

Результат определяет оператор < для левого операнда InstanceIndex и правого операнда InvalidIndex.

AST · строки 463–463

```
463 Возвращает InstanceIndex < InvalidIndex
```

<a id="sym-1156004"></a>

## FBTNodeIndex::operator ==

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 465 · function

```
bool FBTNodeIndex::operator ==(const FBTNodeIndex & Other) const
```

AST · строки 465–465

```
465 Возвращает Other.ExecutionIndex == ExecutionIndex && Other.InstanceIndex == InstanceIndex
```

<a id="sym-1156005"></a>

## FBTNodeIndex::operator !=

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 466 · function

```
bool FBTNodeIndex::operator !=(const FBTNodeIndex & Other) const
```

AST · строки 466–466

```
466 Возвращает !operator==(Other)
```

<a id="sym-1156006"></a>

## GetTypeHash

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 467 · function

```
uint32 GetTypeHash(const FBTNodeIndex & Other)
```

AST · строки 467–467

```
467 Возвращает Other.ExecutionIndex ^ Other.InstanceIndex
```

<a id="sym-1156007"></a>

## FBTNodeIndex::Describe

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 469 · function

```
FString FBTNodeIndex::Describe() const
```

AST · строки 469–469

```
469 Возвращает FString::Printf(TEXT("[%d:%d]"), InstanceIndex, ExecutionIndex)
```

<a id="sym-1156008"></a>

## FBTNodeIndexRange::FBTNodeIndexRange

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 480 · function

```
FBTNodeIndexRange::FBTNodeIndexRange(const FBTNodeIndex & From,const FBTNodeIndex & To)
```

AST · строки 480–480

```
480 Инициализирует — : FromIndex(From), ToIndex(To)
480 Пустое тело функции.
```

<a id="sym-1156009"></a>

## FBTNodeIndexRange::IsSet

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 482 · function

```
bool FBTNodeIndexRange::IsSet() const
```

AST · строки 482–482

```
482 Возвращает FromIndex.IsSet() && ToIndex.IsSet()
```

<a id="sym-1156010"></a>

## FBTNodeIndexRange::operator ==

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 484 · function

```
bool FBTNodeIndexRange::operator ==(const FBTNodeIndexRange & Other) const
```

AST · строки 484–484

```
484 Возвращает Other.FromIndex == FromIndex && Other.ToIndex == ToIndex
```

<a id="sym-1156011"></a>

## FBTNodeIndexRange::operator !=

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 485 · function

```
bool FBTNodeIndexRange::operator !=(const FBTNodeIndexRange & Other) const
```

AST · строки 485–485

```
485 Возвращает !operator==(Other)
```

<a id="sym-1156012"></a>

## FBTNodeIndexRange::Contains

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 487 · function

```
bool FBTNodeIndexRange::Contains(const FBTNodeIndex & Index) const
```

AST · строки 487–490

```
489 Возвращает Index.InstanceIndex == FromIndex.InstanceIndex && FromIndex.ExecutionIndex <= Index.ExecutionIndex && Index.ExecutionIndex <= ToIndex.ExecutionIndex
```

<a id="sym-1156013"></a>

## FBTNodeIndexRange::Describe

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 492 · function

```
FString FBTNodeIndexRange::Describe() const
```

AST · строки 492–492

```
492 Возвращает FString::Printf(TEXT("[%s...%s]"), *FromIndex.Describe(), *ToIndex.Describe())
```

<a id="sym-1156014"></a>

## FBehaviorTreeSearchUpdate::FBehaviorTreeSearchUpdate

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 511 · function

```
FBehaviorTreeSearchUpdate::FBehaviorTreeSearchUpdate()
```

AST · строки 511–513

```
512 Инициализирует — : AuxNode(0), TaskNode(0), InstanceIndex(0), Mode(EBTNodeUpdateMode::Unknown), bPostUpdate(false), bApplySkipped(false)
513 Пустое тело функции.
```

<a id="sym-1156015"></a>

## FBehaviorTreeSearchUpdate::FBehaviorTreeSearchUpdate

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 514 · function

```
FBehaviorTreeSearchUpdate::FBehaviorTreeSearchUpdate(const UBTAuxiliaryNode * InAuxNode,uint16 InInstanceIndex,EBTNodeUpdateMode::Type InMode)
```

AST · строки 514–516

```
515 Инициализирует — : AuxNode((UBTAuxiliaryNode*)InAuxNode), TaskNode(0), InstanceIndex(InInstanceIndex), Mode(InMode), bPostUpdate(false), bApplySkipped(false)
516 Пустое тело функции.
```

<a id="sym-1156016"></a>

## FBehaviorTreeSearchUpdate::FBehaviorTreeSearchUpdate

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 517 · function

```
FBehaviorTreeSearchUpdate::FBehaviorTreeSearchUpdate(const UBTTaskNode * InTaskNode,uint16 InInstanceIndex,EBTNodeUpdateMode::Type InMode)
```

AST · строки 517–519

```
518 Инициализирует — : AuxNode(0), TaskNode((UBTTaskNode*)InTaskNode), InstanceIndex(InInstanceIndex), Mode(InMode), bPostUpdate(false), bApplySkipped(false)
519 Пустое тело функции.
```

<a id="sym-1156017"></a>

## FBehaviorTreeSearchUpdateNotify::FBehaviorTreeSearchUpdateNotify

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 528 · function

```
FBehaviorTreeSearchUpdateNotify::FBehaviorTreeSearchUpdateNotify()
```

AST · строки 528–528

```
528 Инициализирует — : InstanceIndex(0), NodeResult(EBTNodeResult::Succeeded)
528 Пустое тело функции.
```

<a id="sym-1156018"></a>

## FBehaviorTreeSearchUpdateNotify::FBehaviorTreeSearchUpdateNotify

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 529 · function

```
FBehaviorTreeSearchUpdateNotify::FBehaviorTreeSearchUpdateNotify(uint16 InInstanceIndex,EBTNodeResult::Type InNodeResult)
```

AST · строки 529–529

```
529 Инициализирует — : InstanceIndex(InInstanceIndex), NodeResult(InNodeResult)
529 Пустое тело функции.
```

<a id="sym-1156019"></a>

## FBehaviorTreeSearchData::AddUniqueUpdate

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 585 · prototype

```
void FBehaviorTreeSearchData::AddUniqueUpdate(const FBehaviorTreeSearchUpdate & UpdateInfo)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158802)

Комментарий исходника

```
adds update info to PendingUpdates array, removing all previous updates for this node
```

<a id="sym-1156020"></a>

## FBehaviorTreeSearchData::AssignSearchId

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 588 · prototype

```
void FBehaviorTreeSearchData::AssignSearchId()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158803)

Комментарий исходника

```
assign unique Id number
```

<a id="sym-1156021"></a>

## FBehaviorTreeSearchData::Reset

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 591 · prototype

```
void FBehaviorTreeSearchData::Reset()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158804)

Комментарий исходника

```
clear state of search
```

<a id="sym-1156022"></a>

## FBehaviorTreeSearchData::FBehaviorTreeSearchData

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 593 · function

```
FBehaviorTreeSearchData::FBehaviorTreeSearchData(UBehaviorTreeComponent & InOwnerComp)
```

AST · строки 593–599

```
594 Инициализирует — : OwnerComp(InOwnerComp), RollbackInstanceIdx(INDEX_NONE) , bFilterOutRequestFromDeactivatedBranch(false) , bPostponeSearch(false) , bSearchInProgress(false) , bPreserveActiveNodeMemoryOnRollback(false)
599 Пустое тело функции.
```

<a id="sym-1156023"></a>

## FBehaviorTreeSearchData::FBehaviorTreeSearchData

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 601 · prototype

```
FBehaviorTreeSearchData::FBehaviorTreeSearchData()
```

Явное объявление · строки 601–601

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1156024"></a>

## FBehaviorTreePropertyMemory::FBehaviorTreePropertyMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 614 · function

```
FBehaviorTreePropertyMemory::FBehaviorTreePropertyMemory()
```

AST · строки 614–614

```
614 Пустое тело функции.
```

<a id="sym-1156025"></a>

## FBehaviorTreePropertyMemory::FBehaviorTreePropertyMemory

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 615 · function

```
FBehaviorTreePropertyMemory::FBehaviorTreePropertyMemory(int32 Value)
```

AST · строки 615–615

```
615 Инициализирует — : Offset((uint32)Value >> 16), BlockSize((uint32)Value & 0xFFFF)
615 Пустое тело функции.
```

<a id="sym-1156026"></a>

## FBehaviorTreePropertyMemory::Pack

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 617 · function

```
int32 FBehaviorTreePropertyMemory::Pack() const
```

AST · строки 617–617

```
617 Возвращает (int32)(((uint32)Offset << 16) | BlockSize)
```

<a id="sym-1156027"></a>

## FBlackboardKeySelector::FBlackboardKeySelector

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 627 · function

```
GENERATED_USTRUCT_BODY () FBlackboardKeySelector::FBlackboardKeySelector()
```

AST · строки 627–628

```
627 Инициализирует — : SelectedKeyID(FBlackboard::InvalidKey), bNoneIsAllowedValue(false)
628 Пустое тело функции.
```

<a id="sym-1156028"></a>

## FBlackboardKeySelector::InitSelection

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 653 · prototype

```
void FBlackboardKeySelector::InitSelection(const UBlackboardData & BlackboardAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158806)

Комментарий исходника

```
find initial selection. Called when None is not a valid option for this key selector
```

<a id="sym-1156029"></a>

## FBlackboardKeySelector::ResolveSelectedKey

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 657 · prototype

```
void FBlackboardKeySelector::ResolveSelectedKey(const UBlackboardData & BlackboardAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158805)

Комментарий исходника

```
find ID and class of selected key
```

<a id="sym-1156030"></a>

## FBlackboardKeySelector::AllowNoneAsValue

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 659 · function

```
void FBlackboardKeySelector::AllowNoneAsValue(bool bAllow)
```

Выполняет присваивание bNoneIsAllowedValue из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 659–659

```
659 Записывает в bNoneIsAllowedValue значение bAllow
```

<a id="sym-1156031"></a>

## FBlackboardKeySelector::GetSelectedKeyID

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 661 · function

```
FBlackboard::FKey FBlackboardKeySelector::GetSelectedKeyID() const
```

AST · строки 661–661

```
661 Возвращает FBlackboard::FKey(IntCastChecked<uint16>(SelectedKeyID))
```

<a id="sym-1156032"></a>

## FBlackboardKeySelector::AddObjectFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 664 · prototype

```
void FBlackboardKeySelector::AddObjectFilter(UObject * Owner,FName PropertyName,TSubclassOf<UObject> AllowedClass)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158808)

Комментарий исходника

```
helper functions for setting basic filters
```

<a id="sym-1156033"></a>

## FBlackboardKeySelector::AddClassFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 665 · prototype

```
void FBlackboardKeySelector::AddClassFilter(UObject * Owner,FName PropertyName,TSubclassOf<UObject> AllowedClass)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158809)

<a id="sym-1156034"></a>

## FBlackboardKeySelector::AddEnumFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 666 · prototype

```
void FBlackboardKeySelector::AddEnumFilter(UObject * Owner,FName PropertyName,UEnum * AllowedEnum)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158810)

<a id="sym-1156035"></a>

## FBlackboardKeySelector::AddNativeEnumFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 667 · prototype

```
void FBlackboardKeySelector::AddNativeEnumFilter(UObject * Owner,FName PropertyName,const FString & AllowedEnumName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158811)

<a id="sym-1156036"></a>

## FBlackboardKeySelector::AddIntFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 668 · prototype

```
void FBlackboardKeySelector::AddIntFilter(UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158812)

<a id="sym-1156037"></a>

## FBlackboardKeySelector::AddFloatFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 669 · prototype

```
void FBlackboardKeySelector::AddFloatFilter(UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158813)

<a id="sym-1156038"></a>

## FBlackboardKeySelector::AddBoolFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 670 · prototype

```
void FBlackboardKeySelector::AddBoolFilter(UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158814)

<a id="sym-1156039"></a>

## FBlackboardKeySelector::AddVectorFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 671 · prototype

```
void FBlackboardKeySelector::AddVectorFilter(UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158815)

<a id="sym-1156040"></a>

## FBlackboardKeySelector::AddRotatorFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 672 · prototype

```
void FBlackboardKeySelector::AddRotatorFilter(UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158816)

<a id="sym-1156041"></a>

## FBlackboardKeySelector::AddStringFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 673 · prototype

```
void FBlackboardKeySelector::AddStringFilter(UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158817)

<a id="sym-1156042"></a>

## FBlackboardKeySelector::AddNameFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 674 · prototype

```
void FBlackboardKeySelector::AddNameFilter(UObject * Owner,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158818)

<a id="sym-1156043"></a>

## FBlackboardKeySelector::AddStructFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 675 · prototype

```
void FBlackboardKeySelector::AddStructFilter(UObject * Owner,FName PropertyName,const UScriptStruct * AllowedStruct)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158819)

<a id="sym-1156044"></a>

## FBlackboardKeySelector::AddStructFilter

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 678 · function

```
void FBlackboardKeySelector::AddStructFilter(UObject * Owner,FName PropertyName)
```

AST · строки 678–681

```
680 Вызывает AddStructFilter(Owner, PropertyName, TBaseStructure<T>::Get())
```

<a id="sym-1156045"></a>

## FBlackboardKeySelector::IsNone

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 683 · function

```
bool FBlackboardKeySelector::IsNone() const
```

AST · строки 683–683

```
683 Возвращает bNoneIsAllowedValue && GetSelectedKeyID() == FBlackboard::InvalidKey
```

<a id="sym-1156046"></a>

## FBlackboardKeySelector::IsSet

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 684 · function

```
bool FBlackboardKeySelector::IsSet() const
```

AST · строки 684–684

```
684 Возвращает GetSelectedKeyID() != FBlackboard::InvalidKey
```

<a id="sym-1156047"></a>

## FBlackboardKeySelector::NeedsResolving

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 685 · function

```
bool FBlackboardKeySelector::NeedsResolving() const
```

AST · строки 685–685

```
685 Возвращает GetSelectedKeyID() == FBlackboard::InvalidKey && SelectedKeyName.IsNone() == false
```

<a id="sym-1156048"></a>

## FBlackboardKeySelector::InvalidateResolvedKey

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 686 · function

```
void FBlackboardKeySelector::InvalidateResolvedKey()
```

Выполняет присваивание SelectedKeyID из FBlackboard::InvalidKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 686–686

```
686 Записывает в SelectedKeyID значение FBlackboard::InvalidKey
```

<a id="sym-1156049"></a>

## FBlackboardKeySelector::PreSave

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 689 · prototype

```
void FBlackboardKeySelector::PreSave(const UObject * Outer,const UBlackboardData & Blackboard,FName PropertyName)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158820)

<a id="sym-1156050"></a>

## UBehaviorTreeTypes::DescribeNodeHelper

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 704 · prototype

```
FString UBehaviorTreeTypes::DescribeNodeHelper(const UBTNode * Node)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158826)

<a id="sym-1156051"></a>

## UBehaviorTreeTypes::DescribeNodeResult

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 706 · prototype

```
FString UBehaviorTreeTypes::DescribeNodeResult(EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158821)

<a id="sym-1156052"></a>

## UBehaviorTreeTypes::DescribeFlowAbortMode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 707 · prototype

```
FString UBehaviorTreeTypes::DescribeFlowAbortMode(EBTFlowAbortMode::Type FlowAbortMode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158822)

<a id="sym-1156053"></a>

## UBehaviorTreeTypes::DescribeActiveNode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 708 · prototype

```
FString UBehaviorTreeTypes::DescribeActiveNode(EBTActiveNode::Type ActiveNodeType)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158823)

<a id="sym-1156054"></a>

## UBehaviorTreeTypes::DescribeTaskStatus

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 709 · prototype

```
FString UBehaviorTreeTypes::DescribeTaskStatus(EBTTaskStatus::Type TaskStatus)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158824)

<a id="sym-1156055"></a>

## UBehaviorTreeTypes::DescribeNodeUpdateMode

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 710 · prototype

```
FString UBehaviorTreeTypes::DescribeNodeUpdateMode(EBTNodeUpdateMode::Type UpdateMode)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158825)

<a id="sym-1156056"></a>

## UBehaviorTreeTypes::GetShortTypeName

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 713 · prototype

```
FString UBehaviorTreeTypes::GetShortTypeName(const UObject * Ob)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158827)

Комментарий исходника

```
returns short name of object's class (BTTaskNode_Wait -> Wait)
```

<a id="sym-1156057"></a>

## UBehaviorTreeTypes::GetBTLoggingContext

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 715 · function

```
FString UBehaviorTreeTypes::GetBTLoggingContext()
```

AST · строки 715–715

```
715 Возвращает BTLoggingContext
```

<a id="sym-1156058"></a>

## UBehaviorTreeTypes::SetBTLoggingContext

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 719 · prototype

```
void UBehaviorTreeTypes::SetBTLoggingContext(const UBTNode * NewBTLoggingContext)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158828)

Комментарий исходника

```
@param NewBTLoggingContext the object which name's will be added to some of the BT logging
pass nullptr to clear
```

<a id="sym-1156059"></a>

## FScopedBTLoggingContext::FScopedBTLoggingContext

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 725 · prototype

```
FScopedBTLoggingContext::FScopedBTLoggingContext()
```

Явное объявление · строки 725–725

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1156060"></a>

## FScopedBTLoggingContext::FScopedBTLoggingContext

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 726 · function

```
FScopedBTLoggingContext::FScopedBTLoggingContext(const UBTNode * Context)
```

Передаёт управление UBehaviorTreeTypes::SetBTLoggingContext с аргументами Context. Сам вызов записан как отдельная инструкция.

AST · строки 726–729

```
728 Вызывает UBehaviorTreeTypes::SetBTLoggingContext(Context)
```

<a id="sym-1156061"></a>

## FScopedBTLoggingContext::~FScopedBTLoggingContext

Source/Runtime/AIModule/Classes/BehaviorTree/BehaviorTreeTypes.h, строка 731 · function

```
FScopedBTLoggingContext::~FScopedBTLoggingContext()
```

Передаёт управление UBehaviorTreeTypes::SetBTLoggingContext с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 731–734

```
733 Вызывает UBehaviorTreeTypes::SetBTLoggingContext(nullptr)
```

<a id="sym-1156062"></a>

## FBlackboard::FKey::FKey

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 19 · prototype

```
FBlackboard::FKey::FKey()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1156063"></a>

## FBlackboard::FKey::FKey

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 20 · function

```
FBlackboard::FKey::FKey(int32 InKey)
```

AST · строки 20–20

```
20 Записывает в Key значение IntCastChecked<uint16>(InKey)
```

<a id="sym-1156064"></a>

## FBlackboard::FKey::FKey

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 21 · function

```
FBlackboard::FKey::FKey(uint16 InKey)
```

AST · строки 21–21

```
21 Инициализирует — : Key(InKey)
21 Пустое тело функции.
```

<a id="sym-1156065"></a>

## FBlackboard::FKey::FKey

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 22 · prototype

```
FBlackboard::FKey::FKey(uint8 InKey)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1156066"></a>

## FBlackboard::FKey::operator int32

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 23 · function

```
FBlackboard::FKey::operator int32() const
```

Границы Ctags · строки 23–23

```
23 Возвращает Key
```

<a id="sym-1156067"></a>

## FBlackboard::FKey::operator uint16

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 24 · function

```
FBlackboard::FKey::operator uint16() const
```

Границы Ctags · строки 24–24

```
24 Возвращает Key
```

<a id="sym-1156068"></a>

## FBlackboard::FKey::operator uint8

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 25 · prototype

```
FBlackboard::FKey::operator uint8() const
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1156069"></a>

## FBlackboard::FKey::operator ==

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 26 · function

```
bool FBlackboard::FKey::operator ==(const FKey & Other) const
```

Результат определяет оператор == для левого операнда Key и правого операнда Other.Key.

AST · строки 26–26

```
26 Возвращает Key == Other.Key
```

<a id="sym-1156070"></a>

## FBlackboard::FKey::operator !=

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 27 · function

```
bool FBlackboard::FKey::operator !=(const FKey & Other) const
```

Результат определяет оператор != для левого операнда Key и правого операнда Other.Key.

AST · строки 27–27

```
27 Возвращает Key != Other.Key
```

<a id="sym-1156071"></a>

## FBlackboard::GetTypeHash

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKey.h, строка 35 · function

```
uint32 FBlackboard::GetTypeHash(const FKey & Key)
```

AST · строки 35–35

```
35 Возвращает ::GetTypeHash(Key.Key)
```

<a id="sym-1156072"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBlackboard,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1156073"></a>

## UBlackboardKeyType::PreInitialize

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 28 · prototype

```
void UBlackboardKeyType::PreInitialize(UBlackboardComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158830)

Комментарий исходника

```
handle dynamic data size
```

<a id="sym-1156074"></a>

## UBlackboardKeyType::InitializeKey

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 31 · prototype

```
void UBlackboardKeyType::InitializeKey(UBlackboardComponent & OwnerComp,FBlackboard::FKey KeyID)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158831)

Комментарий исходника

```
handle instancing if needed
```

<a id="sym-1156075"></a>

## UBlackboardKeyType::IsAllowedByFilter

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 34 · prototype

```
bool UBlackboardKeyType::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158855)

Комментарий исходника

```
does it match settings in filter?
```

<a id="sym-1156076"></a>

## UBlackboardKeyType::WrappedGetLocation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 37 · prototype

```
bool UBlackboardKeyType::WrappedGetLocation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FVector & Location) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158837)

Комментарий исходника

```
extract location from entry, supports instanced keys
```

<a id="sym-1156077"></a>

## UBlackboardKeyType::WrappedGetRotation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 40 · prototype

```
bool UBlackboardKeyType::WrappedGetRotation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158839)

Комментарий исходника

```
extract rotation from entry, supports instanced keys
```

<a id="sym-1156078"></a>

## UBlackboardKeyType::WrappedFree

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 43 · prototype

```
void UBlackboardKeyType::WrappedFree(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158835)

Комментарий исходника

```
free value before removing from blackboard, supports instanced keys
```

<a id="sym-1156079"></a>

## UBlackboardKeyType::WrappedClear

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 46 · prototype

```
void UBlackboardKeyType::WrappedClear(const UBlackboardComponent & OwnerComp,uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158841)

Комментарий исходника

```
sets value to the default, supports instanced keys
```

<a id="sym-1156080"></a>

## UBlackboardKeyType::WrappedIsEmpty

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 49 · prototype

```
bool UBlackboardKeyType::WrappedIsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158843)

Комментарий исходника

```
check if key has stored value, supports instanced keys
```

<a id="sym-1156081"></a>

## UBlackboardKeyType::WrappedTestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 52 · prototype

```
bool UBlackboardKeyType::WrappedTestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158845)

Комментарий исходника

```
various value testing, used by decorators, supports instanced keys
```

<a id="sym-1156082"></a>

## UBlackboardKeyType::WrappedTestArithmeticOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 53 · prototype

```
bool UBlackboardKeyType::WrappedTestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158847)

<a id="sym-1156083"></a>

## UBlackboardKeyType::WrappedTestTextOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 54 · prototype

```
bool UBlackboardKeyType::WrappedTestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158849)

<a id="sym-1156084"></a>

## UBlackboardKeyType::DescribeArithmeticParam

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 57 · prototype

```
FString UBlackboardKeyType::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158857)

Комментарий исходника

```
describe params of arithmetic test
```

<a id="sym-1156085"></a>

## UBlackboardKeyType::WrappedDescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 60 · prototype

```
FString UBlackboardKeyType::WrappedDescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158851)

Комментарий исходника

```
convert value to text, supports instanced keys
```

<a id="sym-1156086"></a>

## UBlackboardKeyType::DescribeSelf

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 63 · prototype

```
FString UBlackboardKeyType::DescribeSelf() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158856)

Комментарий исходника

```
description of params for property view
```

<a id="sym-1156087"></a>

## UBlackboardKeyType::UpdateDeprecatedKey

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 66 · prototype

```
UBlackboardKeyType * UBlackboardKeyType::UpdateDeprecatedKey()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158858)

Комментарий исходника

```
create replacement key for deprecated data
```

<a id="sym-1156088"></a>

## UBlackboardKeyType::GetKeyInstance

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 69 · prototype

```
const UBlackboardKeyType * UBlackboardKeyType::GetKeyInstance(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158833)

Комментарий исходника

```
@return key instance if bCreateKeyInstance was set
```

<a id="sym-1156089"></a>

## UBlackboardKeyType::GetKeyInstance

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 70 · prototype

```
UBlackboardKeyType * UBlackboardKeyType::GetKeyInstance(UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158832)

<a id="sym-1156090"></a>

## UBlackboardKeyType::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 73 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158853)

Комментарий исходника

```
compares two values
```

<a id="sym-1156091"></a>

## UBlackboardKeyType::HasInstance

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 77 · prototype

```
bool UBlackboardKeyType::HasInstance() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156111)

Комментарий исходника

```
@return true if key wants to be instanced
```

<a id="sym-1156092"></a>

## UBlackboardKeyType::IsInstanced

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 80 · prototype

```
bool UBlackboardKeyType::IsInstanced() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156112)

Комментарий исходника

```
@return true if this object is instanced key
```

<a id="sym-1156093"></a>

## UBlackboardKeyType::GetValueSize

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 83 · prototype

```
uint16 UBlackboardKeyType::GetValueSize() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156109)

Комментарий исходника

```
get ValueSize
```

<a id="sym-1156094"></a>

## UBlackboardKeyType::GetTestOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 86 · prototype

```
EBlackboardKeyOperation::Type UBlackboardKeyType::GetTestOperation() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156110)

Комментарий исходника

```
get test supported by this type
```

<a id="sym-1156095"></a>

## UBlackboardKeyType::GetValueFromMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 104 · function

```
T UBlackboardKeyType::GetValueFromMemory(const uint8 * MemoryBlock)
```

AST · строки 104–107

```
106 Возвращает *((T*)MemoryBlock)
```

<a id="sym-1156096"></a>

## UBlackboardKeyType::SetValueInMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 111 · function

```
bool UBlackboardKeyType::SetValueInMemory(uint8 * MemoryBlock,const T & Value)
```

AST · строки 111–117

```
113 Объявляет — const bool bChanged = *((T*)MemoryBlock) != Value;
114 Записывает в *((T*)MemoryBlock) значение Value
116 Возвращает bChanged
```

<a id="sym-1156097"></a>

## UBlackboardKeyType::SetWeakObjectInMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 121 · function

```
bool UBlackboardKeyType::SetWeakObjectInMemory(uint8 * MemoryBlock,const TWeakObjectPtr<T> & Value)
```

AST · строки 121–132

```
123 Объявляет — TWeakObjectPtr<T>* PrevValue = (TWeakObjectPtr<T>*)MemoryBlock;
124 Объявляет — const bool bChanged = (Value.IsValid(false, true) != PrevValue->IsValid(false, true)) || (Value.IsStale(false, true) != PrevValue->IsStale(false, true)) || (*PrevValue) != Value;
129 Записывает в *((TWeakObjectPtr<T>*)MemoryBlock) значение Value
131 Возвращает bChanged
```

<a id="sym-1156098"></a>

## UBlackboardKeyType::CopyValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 137 · prototype

```
void UBlackboardKeyType::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158854)

Комментарий исходника

```
copy value from other key, works directly on provided memory/properties
```

<a id="sym-1156099"></a>

## UBlackboardKeyType::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 140 · prototype

```
void UBlackboardKeyType::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158834)

Комментарий исходника

```
initialize memory, works directly on provided memory/properties
```

<a id="sym-1156100"></a>

## UBlackboardKeyType::FreeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 143 · prototype

```
void UBlackboardKeyType::FreeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158836)

Комментарий исходника

```
free value before removing from blackboard, works directly on provided memory/properties
```

<a id="sym-1156101"></a>

## UBlackboardKeyType::GetLocation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 146 · prototype

```
bool UBlackboardKeyType::GetLocation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FVector & Location) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158838)

Комментарий исходника

```
extract location from entry, works directly on provided memory/properties
```

<a id="sym-1156102"></a>

## UBlackboardKeyType::GetRotation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 149 · prototype

```
bool UBlackboardKeyType::GetRotation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158840)

Комментарий исходника

```
extract rotation from entry, works directly on provided memory/properties
```

<a id="sym-1156103"></a>

## UBlackboardKeyType::Clear

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 152 · prototype

```
void UBlackboardKeyType::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158842)

Комментарий исходника

```
sets value to the default, works directly on provided memory/properties
```

<a id="sym-1156104"></a>

## UBlackboardKeyType::IsEmpty

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 155 · prototype

```
bool UBlackboardKeyType::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158844)

Комментарий исходника

```
check if key has stored value, works directly on provided memory/properties
```

<a id="sym-1156105"></a>

## UBlackboardKeyType::TestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 158 · prototype

```
bool UBlackboardKeyType::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158846)

Комментарий исходника

```
various value testing, works directly on provided memory/properties
```

<a id="sym-1156106"></a>

## UBlackboardKeyType::TestArithmeticOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 159 · prototype

```
bool UBlackboardKeyType::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158848)

<a id="sym-1156107"></a>

## UBlackboardKeyType::TestTextOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 160 · prototype

```
bool UBlackboardKeyType::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158850)

<a id="sym-1156108"></a>

## UBlackboardKeyType::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 163 · prototype

```
FString UBlackboardKeyType::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158852)

Комментарий исходника

```
convert value to text, works directly on provided memory/properties
```

<a id="sym-1156109"></a>

## UBlackboardKeyType::GetValueSize

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 169 · function

```
uint16 UBlackboardKeyType::GetValueSize() const
```

AST · строки 169–172

```
171 Возвращает ValueSize
```

<a id="sym-1156110"></a>

## UBlackboardKeyType::GetTestOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 174 · function

```
EBlackboardKeyOperation::Type UBlackboardKeyType::GetTestOperation() const
```

AST · строки 174–177

```
176 Возвращает SupportedOp
```

<a id="sym-1156111"></a>

## UBlackboardKeyType::HasInstance

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 179 · function

```
bool UBlackboardKeyType::HasInstance() const
```

AST · строки 179–182

```
181 Возвращает bCreateKeyInstance
```

<a id="sym-1156112"></a>

## UBlackboardKeyType::IsInstanced

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType.h, строка 184 · function

```
bool UBlackboardKeyType::IsInstanced() const
```

AST · строки 184–187

```
186 Возвращает bIsInstanced
```

<a id="sym-1156113"></a>

## UBlackboardKeyType_Bool::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Bool.h, строка 19 · prototype

```
bool UBlackboardKeyType_Bool::GetValue(const UBlackboardKeyType_Bool * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158860)

<a id="sym-1156114"></a>

## UBlackboardKeyType_Bool::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Bool.h, строка 20 · prototype

```
bool UBlackboardKeyType_Bool::SetValue(UBlackboardKeyType_Bool * KeyOb,uint8 * RawData,bool bValue)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158861)

<a id="sym-1156115"></a>

## UBlackboardKeyType_Bool::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Bool.h, строка 22 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Bool::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158862)

<a id="sym-1156116"></a>

## UBlackboardKeyType_Bool::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Bool.h, строка 29 · prototype

```
void UBlackboardKeyType_Bool::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158863)

<a id="sym-1156117"></a>

## UBlackboardKeyType_Bool::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Bool.h, строка 30 · prototype

```
FString UBlackboardKeyType_Bool::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158864)

<a id="sym-1156118"></a>

## UBlackboardKeyType_Bool::TestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Bool.h, строка 31 · prototype

```
bool UBlackboardKeyType_Bool::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158865)

<a id="sym-1156119"></a>

## UBlackboardKeyType_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 25 · prototype

```
UClass * UBlackboardKeyType_Class::GetValue(const UBlackboardKeyType_Class * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158867)

<a id="sym-1156120"></a>

## UBlackboardKeyType_Class::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 26 · prototype

```
bool UBlackboardKeyType_Class::SetValue(UBlackboardKeyType_Class * KeyOb,uint8 * RawData,UClass * Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158868)

<a id="sym-1156121"></a>

## UBlackboardKeyType_Class::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 28 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Class::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158869)

<a id="sym-1156122"></a>

## UBlackboardKeyType_Class::DescribeSelf

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 31 · prototype

```
FString UBlackboardKeyType_Class::DescribeSelf() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158872)

<a id="sym-1156123"></a>

## UBlackboardKeyType_Class::IsAllowedByFilter

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 32 · prototype

```
bool UBlackboardKeyType_Class::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158873)

<a id="sym-1156124"></a>

## UBlackboardKeyType_Class::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 34 · prototype

```
void UBlackboardKeyType_Class::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158870)

<a id="sym-1156125"></a>

## UBlackboardKeyType_Class::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 37 · prototype

```
FString UBlackboardKeyType_Class::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158871)

<a id="sym-1156126"></a>

## UBlackboardKeyType_Class::TestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Class.h, строка 38 · prototype

```
bool UBlackboardKeyType_Class::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158874)

<a id="sym-1156127"></a>

## UBlackboardKeyType_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 33 · prototype

```
FDataType UBlackboardKeyType_Enum::GetValue(const UBlackboardKeyType_Enum * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158876)

<a id="sym-1156128"></a>

## UBlackboardKeyType_Enum::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 34 · prototype

```
bool UBlackboardKeyType_Enum::SetValue(UBlackboardKeyType_Enum * KeyOb,uint8 * RawData,FDataType Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158877)

<a id="sym-1156129"></a>

## UBlackboardKeyType_Enum::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 36 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Enum::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158878)

<a id="sym-1156130"></a>

## UBlackboardKeyType_Enum::DescribeSelf

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 39 · prototype

```
FString UBlackboardKeyType_Enum::DescribeSelf() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158880)

<a id="sym-1156131"></a>

## UBlackboardKeyType_Enum::DescribeArithmeticParam

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 40 · prototype

```
FString UBlackboardKeyType_Enum::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158883)

<a id="sym-1156132"></a>

## UBlackboardKeyType_Enum::IsAllowedByFilter

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 41 · prototype

```
bool UBlackboardKeyType_Enum::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158881)

<a id="sym-1156133"></a>

## UBlackboardKeyType_Enum::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 43 · prototype

```
void UBlackboardKeyType_Enum::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158884)

<a id="sym-1156134"></a>

## UBlackboardKeyType_Enum::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 47 · prototype

```
void UBlackboardKeyType_Enum::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158885)

<a id="sym-1156135"></a>

## UBlackboardKeyType_Enum::ValidateEnum

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 48 · prototype

```
bool UBlackboardKeyType_Enum::ValidateEnum(const UEnum & EnumType)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158886)

<a id="sym-1156136"></a>

## UBlackboardKeyType_Enum::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 51 · prototype

```
FString UBlackboardKeyType_Enum::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158879)

<a id="sym-1156137"></a>

## UBlackboardKeyType_Enum::TestArithmeticOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Enum.h, строка 52 · prototype

```
bool UBlackboardKeyType_Enum::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158882)

<a id="sym-1156138"></a>

## UBlackboardKeyType_Float::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Float.h, строка 19 · prototype

```
float UBlackboardKeyType_Float::GetValue(const UBlackboardKeyType_Float * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158888)

<a id="sym-1156139"></a>

## UBlackboardKeyType_Float::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Float.h, строка 20 · prototype

```
bool UBlackboardKeyType_Float::SetValue(UBlackboardKeyType_Float * KeyOb,uint8 * RawData,float Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158889)

<a id="sym-1156140"></a>

## UBlackboardKeyType_Float::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Float.h, строка 22 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Float::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158890)

<a id="sym-1156141"></a>

## UBlackboardKeyType_Float::DescribeArithmeticParam

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Float.h, строка 25 · prototype

```
FString UBlackboardKeyType_Float::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158894)

<a id="sym-1156142"></a>

## UBlackboardKeyType_Float::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Float.h, строка 31 · prototype

```
void UBlackboardKeyType_Float::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158891)

<a id="sym-1156143"></a>

## UBlackboardKeyType_Float::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Float.h, строка 32 · prototype

```
FString UBlackboardKeyType_Float::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158892)

<a id="sym-1156144"></a>

## UBlackboardKeyType_Float::TestArithmeticOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Float.h, строка 33 · prototype

```
bool UBlackboardKeyType_Float::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158893)

<a id="sym-1156145"></a>

## UBlackboardKeyType_Int::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Int.h, строка 19 · prototype

```
int32 UBlackboardKeyType_Int::GetValue(const UBlackboardKeyType_Int * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158896)

<a id="sym-1156146"></a>

## UBlackboardKeyType_Int::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Int.h, строка 20 · prototype

```
bool UBlackboardKeyType_Int::SetValue(UBlackboardKeyType_Int * KeyOb,uint8 * RawData,int32 Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158897)

<a id="sym-1156147"></a>

## UBlackboardKeyType_Int::DescribeArithmeticParam

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Int.h, строка 22 · prototype

```
FString UBlackboardKeyType_Int::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158902)

<a id="sym-1156148"></a>

## UBlackboardKeyType_Int::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Int.h, строка 23 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Int::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158898)

<a id="sym-1156149"></a>

## UBlackboardKeyType_Int::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Int.h, строка 30 · prototype

```
void UBlackboardKeyType_Int::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158899)

<a id="sym-1156150"></a>

## UBlackboardKeyType_Int::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Int.h, строка 31 · prototype

```
FString UBlackboardKeyType_Int::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158900)

<a id="sym-1156151"></a>

## UBlackboardKeyType_Int::TestArithmeticOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Int.h, строка 32 · prototype

```
bool UBlackboardKeyType_Int::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158901)

<a id="sym-1156152"></a>

## UBlackboardKeyType_Name::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Name.h, строка 19 · prototype

```
FName UBlackboardKeyType_Name::GetValue(const UBlackboardKeyType_Name * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158904)

<a id="sym-1156153"></a>

## UBlackboardKeyType_Name::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Name.h, строка 20 · prototype

```
bool UBlackboardKeyType_Name::SetValue(UBlackboardKeyType_Name * KeyOb,uint8 * RawData,const FName & Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158905)

<a id="sym-1156154"></a>

## UBlackboardKeyType_Name::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Name.h, строка 22 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Name::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158906)

<a id="sym-1156155"></a>

## UBlackboardKeyType_Name::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Name.h, строка 29 · prototype

```
void UBlackboardKeyType_Name::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158907)

<a id="sym-1156156"></a>

## UBlackboardKeyType_Name::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Name.h, строка 30 · prototype

```
FString UBlackboardKeyType_Name::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158908)

<a id="sym-1156157"></a>

## UBlackboardKeyType_Name::TestTextOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Name.h, строка 31 · prototype

```
bool UBlackboardKeyType_Name::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158909)

<a id="sym-1156158"></a>

## UBlackboardKeyType_NativeEnum::UpdateDeprecatedKey

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_NativeEnum.h, строка 26 · prototype

```
UBlackboardKeyType * UBlackboardKeyType_NativeEnum::UpdateDeprecatedKey()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158911)

<a id="sym-1156159"></a>

## UBlackboardKeyType_NativeEnum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_NativeEnum.h, строка 28 · prototype

```
uint8 UBlackboardKeyType_NativeEnum::GetValue(const UBlackboardKeyType_NativeEnum * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158912)

<a id="sym-1156160"></a>

## UBlackboardKeyType_NativeEnum::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_NativeEnum.h, строка 29 · prototype

```
bool UBlackboardKeyType_NativeEnum::SetValue(UBlackboardKeyType_NativeEnum * KeyOb,uint8 * RawData,uint8 Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158913)

<a id="sym-1156161"></a>

## UBlackboardKeyType_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 25 · prototype

```
UObject * UBlackboardKeyType_Object::GetValue(const UBlackboardKeyType_Object * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158915)

<a id="sym-1156162"></a>

## UBlackboardKeyType_Object::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 26 · prototype

```
bool UBlackboardKeyType_Object::SetValue(UBlackboardKeyType_Object * KeyOb,uint8 * RawData,UObject * Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158916)

<a id="sym-1156163"></a>

## UBlackboardKeyType_Object::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 28 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Object::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158917)

<a id="sym-1156164"></a>

## UBlackboardKeyType_Object::DescribeSelf

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 31 · prototype

```
FString UBlackboardKeyType_Object::DescribeSelf() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158919)

<a id="sym-1156165"></a>

## UBlackboardKeyType_Object::IsAllowedByFilter

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 32 · prototype

```
bool UBlackboardKeyType_Object::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158920)

<a id="sym-1156166"></a>

## UBlackboardKeyType_Object::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 34 · prototype

```
void UBlackboardKeyType_Object::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158924)

<a id="sym-1156167"></a>

## UBlackboardKeyType_Object::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 37 · prototype

```
FString UBlackboardKeyType_Object::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158918)

<a id="sym-1156168"></a>

## UBlackboardKeyType_Object::GetLocation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 38 · prototype

```
bool UBlackboardKeyType_Object::GetLocation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FVector & Location) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158921)

<a id="sym-1156169"></a>

## UBlackboardKeyType_Object::GetRotation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 39 · prototype

```
bool UBlackboardKeyType_Object::GetRotation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158922)

<a id="sym-1156170"></a>

## UBlackboardKeyType_Object::TestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Object.h, строка 40 · prototype

```
bool UBlackboardKeyType_Object::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158923)

<a id="sym-1156171"></a>

## UBlackboardKeyType_Rotator::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 19 · prototype

```
FRotator UBlackboardKeyType_Rotator::GetValue(const UBlackboardKeyType_Rotator * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158926)

<a id="sym-1156172"></a>

## UBlackboardKeyType_Rotator::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 20 · prototype

```
bool UBlackboardKeyType_Rotator::SetValue(UBlackboardKeyType_Rotator * KeyOb,uint8 * RawData,const FRotator & Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158927)

<a id="sym-1156173"></a>

## UBlackboardKeyType_Rotator::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 22 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Rotator::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158928)

<a id="sym-1156174"></a>

## UBlackboardKeyType_Rotator::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 33 · prototype

```
void UBlackboardKeyType_Rotator::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158933)

<a id="sym-1156175"></a>

## UBlackboardKeyType_Rotator::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 34 · prototype

```
FString UBlackboardKeyType_Rotator::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158931)

<a id="sym-1156176"></a>

## UBlackboardKeyType_Rotator::GetRotation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 35 · prototype

```
bool UBlackboardKeyType_Rotator::GetRotation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158932)

<a id="sym-1156177"></a>

## UBlackboardKeyType_Rotator::IsEmpty

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 36 · prototype

```
bool UBlackboardKeyType_Rotator::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158930)

<a id="sym-1156178"></a>

## UBlackboardKeyType_Rotator::Clear

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 37 · prototype

```
void UBlackboardKeyType_Rotator::Clear(UBlackboardComponent & OwnerComp,uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158929)

<a id="sym-1156179"></a>

## UBlackboardKeyType_Rotator::TestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.h, строка 38 · prototype

```
bool UBlackboardKeyType_Rotator::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158934)

<a id="sym-1156180"></a>

## UBlackboardKeyType_String::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 19 · prototype

```
FString UBlackboardKeyType_String::GetValue(const UBlackboardKeyType_String * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158936)

<a id="sym-1156181"></a>

## UBlackboardKeyType_String::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 20 · prototype

```
bool UBlackboardKeyType_String::SetValue(UBlackboardKeyType_String * KeyOb,uint8 * RawData,const FString & Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158937)

<a id="sym-1156182"></a>

## UBlackboardKeyType_String::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 22 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_String::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158938)

<a id="sym-1156183"></a>

## UBlackboardKeyType_String::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 32 · prototype

```
void UBlackboardKeyType_String::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158940)

<a id="sym-1156184"></a>

## UBlackboardKeyType_String::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 33 · prototype

```
FString UBlackboardKeyType_String::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158941)

<a id="sym-1156185"></a>

## UBlackboardKeyType_String::TestTextOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 34 · prototype

```
bool UBlackboardKeyType_String::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158942)

<a id="sym-1156186"></a>

## UBlackboardKeyType_String::Clear

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 35 · prototype

```
void UBlackboardKeyType_String::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158943)

<a id="sym-1156187"></a>

## UBlackboardKeyType_String::IsEmpty

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 36 · prototype

```
bool UBlackboardKeyType_String::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158944)

<a id="sym-1156188"></a>

## UBlackboardKeyType_String::CopyValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_String.h, строка 37 · prototype

```
void UBlackboardKeyType_String::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158939)

<a id="sym-1156189"></a>

## UBlackboardKeyType_Struct::UBlackboardKeyType_Struct

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 23 · prototype

```
UBlackboardKeyType_Struct::UBlackboardKeyType_Struct(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158945)

<a id="sym-1156190"></a>

## UBlackboardKeyType_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 25 · prototype

```
FConstStructView UBlackboardKeyType_Struct::GetValue(UBlackboardKeyType_Struct * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158946)

<a id="sym-1156191"></a>

## UBlackboardKeyType_Struct::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 26 · prototype

```
bool UBlackboardKeyType_Struct::SetValue(UBlackboardKeyType_Struct * KeyOb,uint8 * RawData,FConstStructView Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158947)

<a id="sym-1156192"></a>

## UBlackboardKeyType_Struct::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 28 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Struct::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158948)

<a id="sym-1156193"></a>

## UBlackboardKeyType_Struct::CopyValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 29 · prototype

```
void UBlackboardKeyType_Struct::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158949)

<a id="sym-1156194"></a>

## UBlackboardKeyType_Struct::DescribeSelf

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 31 · prototype

```
FString UBlackboardKeyType_Struct::DescribeSelf() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158952)

<a id="sym-1156195"></a>

## UBlackboardKeyType_Struct::IsAllowedByFilter

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 32 · prototype

```
bool UBlackboardKeyType_Struct::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158953)

<a id="sym-1156196"></a>

## UBlackboardKeyType_Struct::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 34 · prototype

```
void UBlackboardKeyType_Struct::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158954)

<a id="sym-1156197"></a>

## UBlackboardKeyType_Struct::FreeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 35 · prototype

```
void UBlackboardKeyType_Struct::FreeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158955)

<a id="sym-1156198"></a>

## UBlackboardKeyType_Struct::Clear

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 36 · prototype

```
void UBlackboardKeyType_Struct::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158956)

<a id="sym-1156199"></a>

## UBlackboardKeyType_Struct::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 38 · prototype

```
void UBlackboardKeyType_Struct::PostLoad()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158957)

<a id="sym-1156200"></a>

## UBlackboardKeyType_Struct::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 41 · prototype

```
void UBlackboardKeyType_Struct::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158958)

<a id="sym-1156201"></a>

## UBlackboardKeyType_Struct::UpdateNeedsInstance

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 52 · prototype

```
void UBlackboardKeyType_Struct::UpdateNeedsInstance()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158950)

<a id="sym-1156202"></a>

## UBlackboardKeyType_Struct::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 54 · prototype

```
FString UBlackboardKeyType_Struct::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158951)

<a id="sym-1156203"></a>

## UBlackboardKeyType_Struct::TestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Struct.h, строка 55 · prototype

```
bool UBlackboardKeyType_Struct::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158959)

<a id="sym-1156204"></a>

## UBlackboardKeyType_Vector::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 19 · prototype

```
FVector UBlackboardKeyType_Vector::GetValue(const UBlackboardKeyType_Vector * KeyOb,const uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158961)

<a id="sym-1156205"></a>

## UBlackboardKeyType_Vector::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 20 · prototype

```
bool UBlackboardKeyType_Vector::SetValue(UBlackboardKeyType_Vector * KeyOb,uint8 * RawData,const FVector & Value)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158962)

<a id="sym-1156206"></a>

## UBlackboardKeyType_Vector::CompareValues

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 22 · prototype

```
EBlackboardCompare::Type UBlackboardKeyType_Vector::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158963)

<a id="sym-1156207"></a>

## UBlackboardKeyType_Vector::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 33 · prototype

```
void UBlackboardKeyType_Vector::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * RawData)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158968)

<a id="sym-1156208"></a>

## UBlackboardKeyType_Vector::DescribeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 34 · prototype

```
FString UBlackboardKeyType_Vector::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158966)

<a id="sym-1156209"></a>

## UBlackboardKeyType_Vector::GetLocation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 35 · prototype

```
bool UBlackboardKeyType_Vector::GetLocation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FVector & Location) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158967)

<a id="sym-1156210"></a>

## UBlackboardKeyType_Vector::IsEmpty

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 36 · prototype

```
bool UBlackboardKeyType_Vector::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158965)

<a id="sym-1156211"></a>

## UBlackboardKeyType_Vector::Clear

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 37 · prototype

```
void UBlackboardKeyType_Vector::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158964)

<a id="sym-1156212"></a>

## UBlackboardKeyType_Vector::TestBasicOperation

Source/Runtime/AIModule/Classes/BehaviorTree/Blackboard/BlackboardKeyType_Vector.h, строка 38 · prototype

```
bool UBlackboardKeyType_Vector::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158969)

<a id="sym-1156213"></a>

## IBlackboardAssetProvider::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardAssetProvider.h, строка 27 · prototype

```
GENERATED_IINTERFACE_BODY () IBlackboardAssetProvider::DECLARE_MULTICAST_DELEGATE_TwoParams(FBlackboardOwnerChanged,UObject *,UBlackboardData *)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FBlackboardOwnerChanged,UObject *,UBlackboardData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1156214"></a>

## IBlackboardAssetProvider::GetBlackboardAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardAssetProvider.h, строка 32 · prototype

```
UBlackboardData * IBlackboardAssetProvider::GetBlackboardAsset() const
```

Явное объявление · строки 32–32

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1156215"></a>

## UBlackboardComponent::UBlackboardComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 47 · prototype

```
UBlackboardComponent::UBlackboardComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1159.md#sym-1158972)

<a id="sym-1156216"></a>

## UBlackboardComponent::InitializeComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 50 · prototype

```
void UBlackboardComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158973)

Комментарий исходника

```
BEGIN UActorComponent overrides
```

<a id="sym-1156217"></a>

## UBlackboardComponent::UninitializeComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 51 · prototype

```
void UBlackboardComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158974)

<a id="sym-1156218"></a>

## UBlackboardComponent::GetKeyName

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 55 · prototype

```
FName UBlackboardComponent::GetKeyName(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158986)

Комментарий исходника

```
@return name of key
```

<a id="sym-1156219"></a>

## UBlackboardComponent::GetKeyID

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 58 · prototype

```
FBlackboard::FKey UBlackboardComponent::GetKeyID(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158987)

Комментарий исходника

```
@return key ID from name
```

<a id="sym-1156220"></a>

## UBlackboardComponent::GetKeyType

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 61 · prototype

```
TSubclassOf<UBlackboardKeyType> UBlackboardComponent::GetKeyType(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158988)

Комментарий исходника

```
@return class of value for given key
```

<a id="sym-1156221"></a>

## UBlackboardComponent::IsKeyInstanceSynced

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 64 · prototype

```
bool UBlackboardComponent::IsKeyInstanceSynced(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158989)

Комментарий исходника

```
@return true if the key is marked as instance synced
```

<a id="sym-1156222"></a>

## UBlackboardComponent::GetNumKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 67 · prototype

```
int32 UBlackboardComponent::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158990)

Комментарий исходника

```
@return number of entries in data asset
```

<a id="sym-1156223"></a>

## UBlackboardComponent::HasValidAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 70 · prototype

```
bool UBlackboardComponent::HasValidAsset() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156286)

Комментарий исходника

```
@return true if blackboard have valid data asset
```

<a id="sym-1156224"></a>

## UBlackboardComponent::RegisterObserver

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 73 · prototype

```
FDelegateHandle UBlackboardComponent::RegisterObserver(FBlackboard::FKey KeyID,const UObject * NotifyOwner,FOnBlackboardChangeNotification ObserverDelegate)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158991)

Комментарий исходника

```
register observer for blackboard key
```

<a id="sym-1156225"></a>

## UBlackboardComponent::UnregisterObserver

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 76 · prototype

```
void UBlackboardComponent::UnregisterObserver(FBlackboard::FKey KeyID,FDelegateHandle ObserverHandle)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158992)

Комментарий исходника

```
unregister observer from blackboard key
```

<a id="sym-1156226"></a>

## UBlackboardComponent::UnregisterObserversFrom

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 79 · prototype

```
void UBlackboardComponent::UnregisterObserversFrom(const UObject * NotifyOwner)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158993)

Комментарий исходника

```
unregister all observers associated with given owner
```

<a id="sym-1156227"></a>

## UBlackboardComponent::PauseObserverNotifications

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 82 · prototype

```
void UBlackboardComponent::PauseObserverNotifications()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158994)

Комментарий исходника

```
pause observer change notifications, any new ones will be added to a queue
```

<a id="sym-1156228"></a>

## UBlackboardComponent::ResumeObserverNotifications

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 85 · prototype

```
void UBlackboardComponent::ResumeObserverNotifications(bool bSendQueuedObserverNotifications)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158995)

Комментарий исходника

```
resume observer change notifications and, optionally, process the queued observation list
```

<a id="sym-1156229"></a>

## UBlackboardComponent::GetBrainComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 88 · prototype

```
UBrainComponent * UBlackboardComponent::GetBrainComponent() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158984)

Комментарий исходника

```
@return associated behavior tree component
```

<a id="sym-1156230"></a>

## UBlackboardComponent::GetBlackboardAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 91 · prototype

```
UBlackboardData * UBlackboardComponent::GetBlackboardAsset() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158985)

Комментарий исходника

```
@return blackboard data asset
```

<a id="sym-1156231"></a>

## UBlackboardComponent::CacheBrainComponent

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 94 · prototype

```
void UBlackboardComponent::CacheBrainComponent(UBrainComponent & BrainComponent)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158975)

Комментарий исходника

```
caches UBrainComponent pointer to be used in communication
```

<a id="sym-1156232"></a>

## UBlackboardComponent::InitializeBlackboard

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 97 · prototype

```
bool UBlackboardComponent::InitializeBlackboard(UBlackboardData & NewAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158980)

Комментарий исходника

```
setup component for using given blackboard asset, returns true if blackboard is properly initialized for specified blackboard data
```

<a id="sym-1156233"></a>

## UBlackboardComponent::IsCompatibleWith

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 100 · prototype

```
bool UBlackboardComponent::IsCompatibleWith(const UBlackboardData * TestAsset) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158997)

Комментарий исходника

```
@return true if component can be used with specified blackboard asset
```

<a id="sym-1156234"></a>

## UBlackboardComponent::GetValueAsObject

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 103 · prototype

```
UObject * UBlackboardComponent::GetValueAsObject(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159003)

<a id="sym-1156235"></a>

## UBlackboardComponent::GetValueAsClass

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 106 · prototype

```
UClass * UBlackboardComponent::GetValueAsClass(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159004)

<a id="sym-1156236"></a>

## UBlackboardComponent::GetValueAsEnum

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 109 · prototype

```
uint8 UBlackboardComponent::GetValueAsEnum(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159005)

<a id="sym-1156237"></a>

## UBlackboardComponent::GetValueAsInt

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 112 · prototype

```
int32 UBlackboardComponent::GetValueAsInt(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159006)

<a id="sym-1156238"></a>

## UBlackboardComponent::GetValueAsFloat

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 115 · prototype

```
float UBlackboardComponent::GetValueAsFloat(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159007)

<a id="sym-1156239"></a>

## UBlackboardComponent::GetValueAsBool

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 118 · prototype

```
bool UBlackboardComponent::GetValueAsBool(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159008)

<a id="sym-1156240"></a>

## UBlackboardComponent::GetValueAsString

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 121 · prototype

```
FString UBlackboardComponent::GetValueAsString(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159009)

<a id="sym-1156241"></a>

## UBlackboardComponent::GetValueAsName

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 124 · prototype

```
FName UBlackboardComponent::GetValueAsName(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159010)

<a id="sym-1156242"></a>

## UBlackboardComponent::GetValueAsVector

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 127 · prototype

```
FVector UBlackboardComponent::GetValueAsVector(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159011)

<a id="sym-1156243"></a>

## UBlackboardComponent::GetValueAsRotator

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 130 · prototype

```
FRotator UBlackboardComponent::GetValueAsRotator(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159012)

<a id="sym-1156244"></a>

## UBlackboardComponent::SetValueAsObject

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 133 · prototype

```
void UBlackboardComponent::SetValueAsObject(const FName & KeyName,UObject * ObjectValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159013)

<a id="sym-1156245"></a>

## UBlackboardComponent::SetValueAsClass

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 136 · prototype

```
void UBlackboardComponent::SetValueAsClass(const FName & KeyName,UClass * ClassValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159014)

<a id="sym-1156246"></a>

## UBlackboardComponent::SetValueAsEnum

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 139 · prototype

```
void UBlackboardComponent::SetValueAsEnum(const FName & KeyName,uint8 EnumValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159015)

<a id="sym-1156247"></a>

## UBlackboardComponent::SetValueAsInt

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 142 · prototype

```
void UBlackboardComponent::SetValueAsInt(const FName & KeyName,int32 IntValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159016)

<a id="sym-1156248"></a>

## UBlackboardComponent::SetValueAsFloat

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 145 · prototype

```
void UBlackboardComponent::SetValueAsFloat(const FName & KeyName,float FloatValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159017)

<a id="sym-1156249"></a>

## UBlackboardComponent::SetValueAsBool

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 148 · prototype

```
void UBlackboardComponent::SetValueAsBool(const FName & KeyName,bool BoolValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159018)

<a id="sym-1156250"></a>

## UBlackboardComponent::SetValueAsString

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 151 · prototype

```
void UBlackboardComponent::SetValueAsString(const FName & KeyName,FString StringValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159019)

<a id="sym-1156251"></a>

## UBlackboardComponent::SetValueAsName

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 154 · prototype

```
void UBlackboardComponent::SetValueAsName(const FName & KeyName,FName NameValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159020)

<a id="sym-1156252"></a>

## UBlackboardComponent::SetValueAsVector

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 157 · prototype

```
void UBlackboardComponent::SetValueAsVector(const FName & KeyName,FVector VectorValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159021)

<a id="sym-1156253"></a>

## UBlackboardComponent::SetValueAsRotator

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 160 · prototype

```
void UBlackboardComponent::SetValueAsRotator(const FName & KeyName,FRotator VectorValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159022)

<a id="sym-1156254"></a>

## UBlackboardComponent::IsVectorValueSet

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 164 · prototype

```
bool UBlackboardComponent::IsVectorValueSet(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159023)

<a id="sym-1156255"></a>

## UBlackboardComponent::IsVectorValueSet

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 165 · prototype

```
bool UBlackboardComponent::IsVectorValueSet(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159024)

<a id="sym-1156256"></a>

## UBlackboardComponent::GetLocationFromEntry

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 169 · prototype

```
bool UBlackboardComponent::GetLocationFromEntry(const FName & KeyName,FVector & ResultLocation) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159028)

Комментарий исходника

```
return false if call failed (most probably no such entry in BB)
```

<a id="sym-1156257"></a>

## UBlackboardComponent::GetLocationFromEntry

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 170 · prototype

```
bool UBlackboardComponent::GetLocationFromEntry(FBlackboard::FKey KeyID,FVector & ResultLocation) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159029)

<a id="sym-1156258"></a>

## UBlackboardComponent::GetRotationFromEntry

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 174 · prototype

```
bool UBlackboardComponent::GetRotationFromEntry(const FName & KeyName,FRotator & ResultRotation) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159030)

Комментарий исходника

```
return false if call failed (most probably no such entry in BB)
```

<a id="sym-1156259"></a>

## UBlackboardComponent::GetRotationFromEntry

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 175 · prototype

```
bool UBlackboardComponent::GetRotationFromEntry(FBlackboard::FKey KeyID,FRotator & ResultRotation) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159031)

<a id="sym-1156260"></a>

## UBlackboardComponent::ClearValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 178 · prototype

```
void UBlackboardComponent::ClearValue(const FName & KeyName)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159025)

<a id="sym-1156261"></a>

## UBlackboardComponent::ClearValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 179 · prototype

```
void UBlackboardComponent::ClearValue(FBlackboard::FKey KeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159026)

<a id="sym-1156262"></a>

## UBlackboardComponent::CopyKeyValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 182 · prototype

```
bool UBlackboardComponent::CopyKeyValue(FBlackboard::FKey SourceKeyID,FBlackboard::FKey DestinationID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159027)

Комментарий исходника

```
Copy content from SourceKeyID to DestinationID and return true if it worked
```

<a id="sym-1156263"></a>

## UBlackboardComponent::IsKeyOfType

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 185 · prototype

```
bool UBlackboardComponent::IsKeyOfType(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156287)

<a id="sym-1156264"></a>

## UBlackboardComponent::IsKeyOfType

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 188 · prototype

```
bool UBlackboardComponent::IsKeyOfType(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156288)

<a id="sym-1156265"></a>

## UBlackboardComponent::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 191 · prototype

```
bool UBlackboardComponent::SetValue(const FName & KeyName,typename TDataClass::FDataType Value)
```

[Разбор связанной реализации](symbols-1157.md#sym-1156289)

<a id="sym-1156266"></a>

## UBlackboardComponent::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 194 · prototype

```
bool UBlackboardComponent::SetValue(FBlackboard::FKey KeyID,typename TDataClass::FDataType Value)
```

[Разбор связанной реализации](symbols-1157.md#sym-1156290)

<a id="sym-1156267"></a>

## UBlackboardComponent::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 197 · prototype

```
TDataClass::FDataType UBlackboardComponent::GetValue(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156291)

<a id="sym-1156268"></a>

## UBlackboardComponent::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 200 · prototype

```
TDataClass::FDataType UBlackboardComponent::GetValue(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156292)

<a id="sym-1156269"></a>

## UBlackboardComponent::GetKeyRawData

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 203 · function

```
uint8 * UBlackboardComponent::GetKeyRawData(const FName & KeyName)
```

AST · строки 203–203

```
203 Возвращает GetKeyRawData(GetKeyID(KeyName))
```

<a id="sym-1156270"></a>

## UBlackboardComponent::GetKeyRawData

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 204 · function

```
uint8 * UBlackboardComponent::GetKeyRawData(FBlackboard::FKey KeyID)
```

AST · строки 204–204

```
204 Возвращает ValueMemory.Num() && ValueOffsets.IsValidIndex(KeyID) ? (ValueMemory.GetData() + ValueOffsets[KeyID]) : NULL
```

<a id="sym-1156271"></a>

## UBlackboardComponent::GetKeyRawData

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 206 · function

```
const uint8 * UBlackboardComponent::GetKeyRawData(const FName & KeyName) const
```

AST · строки 206–206

```
206 Возвращает GetKeyRawData(GetKeyID(KeyName))
```

<a id="sym-1156272"></a>

## UBlackboardComponent::GetKeyRawData

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 207 · function

```
const uint8 * UBlackboardComponent::GetKeyRawData(FBlackboard::FKey KeyID) const
```

AST · строки 207–207

```
207 Возвращает ValueMemory.Num() && ValueOffsets.IsValidIndex(KeyID) ? (ValueMemory.GetData() + ValueOffsets[KeyID]) : NULL
```

<a id="sym-1156273"></a>

## UBlackboardComponent::IsValidKey

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 210 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UBlackboardComponent::IsValidKey(FBlackboard::FKey KeyID) const
```

AST · строки 210–210

```
210 Вызывает check(BlackboardAsset)
210 Возвращает BlackboardAsset->IsValidKey(KeyID)
```

<a id="sym-1156274"></a>

## UBlackboardComponent::CompareKeyValues

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 214 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS EBlackboardCompare::Type UBlackboardComponent::CompareKeyValues(TSubclassOf<UBlackboardKeyType> KeyType,FBlackboard::FKey KeyA,FBlackboard::FKey KeyB) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158998)

Комментарий исходника

```
compares blackboard's values under specified keys
```

<a id="sym-1156275"></a>

## UBlackboardComponent::GetDebugInfoString

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 216 · prototype

```
FString UBlackboardComponent::GetDebugInfoString(EBlackboardDescription::Type Mode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158999)

<a id="sym-1156276"></a>

## UBlackboardComponent::DescribeKeyValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 219 · prototype

```
FString UBlackboardComponent::DescribeKeyValue(const FName & KeyName,EBlackboardDescription::Type Mode) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1159000)

Комментарий исходника

```
get description of value under given key
```

<a id="sym-1156277"></a>

## UBlackboardComponent::DescribeKeyValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 220 · prototype

```
FString UBlackboardComponent::DescribeKeyValue(FBlackboard::FKey KeyID,EBlackboardDescription::Type Mode) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159001)

<a id="sym-1156278"></a>

## UBlackboardComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 224 · prototype

```
void UBlackboardComponent::DescribeSelfToVisLog(struct FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159002)

Комментарий исходника

```
prepare blackboard snapshot for logs
```

<a id="sym-1156279"></a>

## UBlackboardComponent::FOnBlackboardChangeNotificationInfo::FOnBlackboardChangeNotificationInfo

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 260 · function

```
UBlackboardComponent::FOnBlackboardChangeNotificationInfo::FOnBlackboardChangeNotificationInfo(const FOnBlackboardChangeNotification & InDelegateHandle)
```

AST · строки 260–263

```
261 Инициализирует — : DelegateHandle(InDelegateHandle)
262 Пустое тело функции.
```

<a id="sym-1156280"></a>

## UBlackboardComponent::FOnBlackboardChangeNotificationInfo::GetHandle

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 265 · function

```
FDelegateHandle UBlackboardComponent::FOnBlackboardChangeNotificationInfo::GetHandle() const
```

Возвращает результат DelegateHandle.GetHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает DelegateHandle.GetHandle()
```

<a id="sym-1156281"></a>

## UBlackboardComponent::NotifyObservers

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 297 · prototype

```
void UBlackboardComponent::NotifyObservers(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158996)

Комментарий исходника

```
notifies behavior tree decorators about change in blackboard
```

<a id="sym-1156282"></a>

## UBlackboardComponent::InitializeParentChain

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 300 · prototype

```
void UBlackboardComponent::InitializeParentChain(UBlackboardData * NewAsset)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158979)

Комментарий исходника

```
initializes parent chain in asset
```

<a id="sym-1156283"></a>

## UBlackboardComponent::DestroyValues

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 303 · prototype

```
void UBlackboardComponent::DestroyValues()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158981)

Комментарий исходника

```
destroy allocated values
```

<a id="sym-1156284"></a>

## UBlackboardComponent::PopulateSynchronizedKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 306 · prototype

```
void UBlackboardComponent::PopulateSynchronizedKeys()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158982)

Комментарий исходника

```
populates BB's synchronized entries
```

<a id="sym-1156285"></a>

## UBlackboardComponent::ShouldSyncWithBlackboard

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 308 · prototype

```
bool UBlackboardComponent::ShouldSyncWithBlackboard(UBlackboardComponent & OtherBlackboardComponent) const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158983)

<a id="sym-1156286"></a>

## UBlackboardComponent::HasValidAsset

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 318 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UBlackboardComponent::HasValidAsset() const
```

AST · строки 318–321

```
320 Возвращает BlackboardAsset && BlackboardAsset->IsValid()
```

<a id="sym-1156287"></a>

## UBlackboardComponent::IsKeyOfType

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 324 · function

```
bool UBlackboardComponent::IsKeyOfType(const FName & KeyName) const
```

AST · строки 324–328

```
326 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
327 Возвращает IsKeyOfType<TDataClass>(KeyID)
```

<a id="sym-1156288"></a>

## UBlackboardComponent::IsKeyOfType

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 331 · function

```
bool UBlackboardComponent::IsKeyOfType(FBlackboard::FKey KeyID) const
```

AST · строки 331–335

```
333 Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset ? BlackboardAsset->GetKey(KeyID) : nullptr;
334 Возвращает (EntryInfo != nullptr) && (EntryInfo->KeyType != nullptr) && (EntryInfo->KeyType->GetClass() == TDataClass::StaticClass())
```

<a id="sym-1156289"></a>

## UBlackboardComponent::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 338 · function

```
bool UBlackboardComponent::SetValue(const FName & KeyName,typename TDataClass::FDataType Value)
```

AST · строки 338–342

```
340 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
341 Возвращает SetValue<TDataClass>(KeyID, Value)
```

<a id="sym-1156290"></a>

## UBlackboardComponent::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 345 · function

```
bool UBlackboardComponent::SetValue(FBlackboard::FKey KeyID,typename TDataClass::FDataType Value)
```

AST · строки 345–389

```
347 Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset ? BlackboardAsset->GetKey(KeyID) : nullptr;
348 Если ((EntryInfo == nullptr) || (EntryInfo->KeyType == nullptr) || (EntryInfo->KeyType->GetClass() != TDataClass::StaticClass()))
350   Возвращает false
353 Объявляет — const uint16 DataOffset = EntryInfo->KeyType->HasInstance() ? sizeof(FBlackboardInstancedKeyMemory) : 0;
354 Объявляет — uint8* RawData = GetKeyRawData(KeyID) + DataOffset;
355 Если (RawData)
357   Объявляет — UBlackboardKeyType* KeyOb = EntryInfo->KeyType->HasInstance() ? KeyInstances[KeyID] : EntryInfo->KeyType;
358   Объявляет — const bool bChanged = TDataClass::SetValue((TDataClass*)KeyOb, RawData, Value);
359   Если (bChanged)
361     Вызывает NotifyObservers(KeyID)
362     Если (BlackboardAsset->HasSynchronizedKeys() && IsKeyInstanceSynced(KeyID))
364       Объявляет — UAISystem* AISystem = UAISystem::GetCurrentSafe(GetWorld());
365       Цикл — for (auto Iter = AISystem->CreateBlackboardDataToComponentsIterator(*BlackboardAsset); Iter; ++Iter)
367         Объявляет — UBlackboardComponent* OtherBlackboard = Iter.Value();
368         Если (OtherBlackboard != nullptr && ShouldSyncWithBlackboard(*OtherBlackboard))
370           Объявляет — UBlackboardData* const OtherBlackboardAsset = OtherBlackboard->GetBlackboardAsset();
371           Объявляет — const FBlackboard::FKey OtherKeyID = OtherBlackboardAsset ? OtherBlackboardAsset->GetKeyID(EntryInfo->EntryName) : FBlackboard::InvalidKey;
372           Если (OtherKeyID != FBlackboard::InvalidKey)
374             Объявляет — UBlackboardKeyType* OtherKeyOb = EntryInfo->KeyType->HasInstance() ? OtherBlackboard->KeyInstances[OtherKeyID] : EntryInfo->KeyType;
375             Объявляет — uint8* OtherRawData = OtherBlackboard->GetKeyRawData(OtherKeyID) + DataOffset;
377             Вызывает TDataClass::SetValue((TDataClass*)OtherKeyOb, OtherRawData, Value)
378             Вызывает OtherBlackboard->NotifyObservers(OtherKeyID)
385   Возвращает true
388 Возвращает false
```

<a id="sym-1156291"></a>

## UBlackboardComponent::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 392 · function

```
TDataClass::FDataType UBlackboardComponent::GetValue(const FName & KeyName) const
```

AST · строки 392–396

```
394 Объявляет — const FBlackboard::FKey KeyID = GetKeyID(KeyName);
395 Возвращает GetValue<TDataClass>(KeyID)
```

<a id="sym-1156292"></a>

## UBlackboardComponent::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 399 · function

```
TDataClass::FDataType UBlackboardComponent::GetValue(FBlackboard::FKey KeyID) const
```

AST · строки 399–412

```
401 Объявляет — const FBlackboardEntry* EntryInfo = BlackboardAsset ? BlackboardAsset->GetKey(KeyID) : nullptr;
402 Если ((EntryInfo == nullptr) || (EntryInfo->KeyType == nullptr) || (EntryInfo->KeyType->GetClass() != TDataClass::StaticClass()))
404   Возвращает TDataClass::InvalidValue
407 Объявляет — UBlackboardKeyType* KeyOb = EntryInfo->KeyType->HasInstance() ? KeyInstances[KeyID] : EntryInfo->KeyType;
408 Объявляет — const uint16 DataOffset = EntryInfo->KeyType->HasInstance() ? sizeof(FBlackboardInstancedKeyMemory) : 0;
410 Объявляет — const uint8* RawData = GetKeyRawData(KeyID) + DataOffset;
411 Возвращает RawData ? TDataClass::GetValue((TDataClass*)KeyOb, RawData) : TDataClass::InvalidValue
```

<a id="sym-1156293"></a>

## FBBKeyCachedAccessor::FBBKeyCachedAccessor

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 449 · function

```
FBBKeyCachedAccessor::FBBKeyCachedAccessor()
```

AST · строки 449–450

```
449 Инициализирует — : BBKey(FBlackboard::InvalidKey), CachedValue(TBlackboardKey::InvalidValue)
450 Пустое тело функции.
```

<a id="sym-1156294"></a>

## FBBKeyCachedAccessor::FBBKeyCachedAccessor

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 452 · function

```
FBBKeyCachedAccessor::FBBKeyCachedAccessor(const UBlackboardComponent & BBComponent,FBlackboard::FKey InBBKey)
```

AST · строки 452–460

```
454 Вызывает ensure(InBBKey != FBlackboard::InvalidKey)
455 Если (ensure(BBComponent.IsKeyOfType<TBlackboardKey>(InBBKey)))
457   Записывает в BBKey значение InBBKey
458   Записывает в CachedValue значение BBComponent.GetValue<TBlackboardKey>(InBBKey)
```

<a id="sym-1156295"></a>

## FBBKeyCachedAccessor::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 463 · function

```
bool FBBKeyCachedAccessor::SetValue(UBlackboardComponent & BBComponent,const T2 InValue)
```

AST · строки 463–466

```
465 Возвращает SetValue(BBComponent, FStoredType(InValue))
```

<a id="sym-1156296"></a>

## FBBKeyCachedAccessor::SetValue

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 469 · function

```
bool FBBKeyCachedAccessor::SetValue(UBlackboardComponent & BBComponent,const FStoredType InValue)
```

AST · строки 469–479

```
471 Вызывает ensure(BBKey != FBlackboard::InvalidKey)
472 Если (InValue != CachedValue)
474   Записывает в CachedValue значение InValue
475   Вызывает BBComponent.SetValue<TBlackboardKey>(BBKey, InValue)
476   Возвращает true
478 Возвращает false
```

<a id="sym-1156297"></a>

## FBBKeyCachedAccessor::Get

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 481 · function

```
const FStoredType & FBBKeyCachedAccessor::Get() const
```

Границы Ctags · строки 481–485

```
483 Вызывает ensure(BBKey != FBlackboard::InvalidKey)
484 Возвращает CachedValue
```

<a id="sym-1156298"></a>

## FBBKeyCachedAccessor::Get

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 488 · function

```
T2 FBBKeyCachedAccessor::Get() const
```

AST · строки 488–492

```
490 Вызывает ensure(BBKey != FBlackboard::InvalidKey)
491 Возвращает (T2)CachedValue
```

<a id="sym-1156299"></a>

## FBBKeyCachedAccessor::IsValid

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardComponent.h, строка 494 · function

```
bool FBBKeyCachedAccessor::IsValid() const
```

Результат определяет оператор != для левого операнда BBKey и правого операнда FBlackboard::InvalidKey.

AST · строки 494–494

```
494 Возвращает BBKey != FBlackboard::InvalidKey
```

<a id="sym-1156300"></a>

## FBlackboardEntry::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 16 · prototype

```
FBlackboardEntry::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1156301"></a>

## FBlackboardEntry::FBlackboardEntry

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 37 · function

```
FBlackboardEntry::FBlackboardEntry()
```

AST · строки 37–39

```
38 Инициализирует — : KeyType(nullptr), bInstanceSynced(0)
39 Пустое тело функции.
```

<a id="sym-1156302"></a>

## FBlackboardEntry::operator ==

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 41 · prototype

```
bool FBlackboardEntry::operator ==(const FBlackboardEntry & Other) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159034)

<a id="sym-1156303"></a>

## UBlackboardData::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 48 · prototype

```
UBlackboardData::DECLARE_MULTICAST_DELEGATE_OneParam(FKeyUpdate,UBlackboardData *)
```

Явное объявление · строки 48–48

```
Объявляет многоадресный делегат. Аргументы объявления — (FKeyUpdate,UBlackboardData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1156304"></a>

## UBlackboardData::HasSynchronizedKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 70 · function

```
bool UBlackboardData::HasSynchronizedKeys() const
```

AST · строки 70–70

```
70 Возвращает bHasSynchronizedKeys
```

<a id="sym-1156305"></a>

## UBlackboardData::IsKeyInstanceSynced

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 73 · prototype

```
bool UBlackboardData::IsKeyInstanceSynced(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159039)

Комментарий исходника

```
@return true if the key is instance synced
```

<a id="sym-1156306"></a>

## UBlackboardData::GetKeyID

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 76 · prototype

```
FBlackboard::FKey UBlackboardData::GetKeyID(const FName & KeyName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159036)

Комментарий исходника

```
@return key ID from name
```

<a id="sym-1156307"></a>

## UBlackboardData::GetKeyName

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 79 · prototype

```
FName UBlackboardData::GetKeyName(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159037)

Комментарий исходника

```
@return name of key
```

<a id="sym-1156308"></a>

## UBlackboardData::GetKeyType

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 82 · prototype

```
TSubclassOf<UBlackboardKeyType> UBlackboardData::GetKeyType(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159038)

Комментарий исходника

```
@return class of value for given key
```

<a id="sym-1156309"></a>

## UBlackboardData::GetNumKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 85 · prototype

```
int32 UBlackboardData::GetNumKeys() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159041)

Комментарий исходника

```
@return number of defined keys, including parent chain
```

<a id="sym-1156310"></a>

## UBlackboardData::GetFirstKeyID

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 87 · function

```
FBlackboard::FKey UBlackboardData::GetFirstKeyID() const
```

AST · строки 87–87

```
87 Возвращает FirstKeyID
```

<a id="sym-1156311"></a>

## UBlackboardData::IsValidKey

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 89 · function

```
bool UBlackboardData::IsValidKey(FBlackboard::FKey KeyID) const
```

AST · строки 89–89

```
89 Возвращает KeyID != FBlackboard::InvalidKey && (int32)KeyID < GetNumKeys()
```

<a id="sym-1156312"></a>

## UBlackboardData::GetKey

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 92 · prototype

```
const FBlackboardEntry * UBlackboardData::GetKey(FBlackboard::FKey KeyID) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159040)

Комментарий исходника

```
@return key data
```

<a id="sym-1156313"></a>

## UBlackboardData::GetKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 94 · function

```
const TArray<FBlackboardEntry> & UBlackboardData::GetKeys() const
```

Границы Ctags · строки 94–94

```
94 Возвращает Keys
```

<a id="sym-1156314"></a>

## UBlackboardData::PostInitProperties

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 96 · prototype

```
void UBlackboardData::PostInitProperties()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159045)

<a id="sym-1156315"></a>

## UBlackboardData::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 97 · prototype

```
void UBlackboardData::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159046)

<a id="sym-1156316"></a>

## UBlackboardData::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 99 · prototype

```
void UBlackboardData::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159047)

<a id="sym-1156317"></a>

## UBlackboardData::PropagateKeyChangesToDerivedBlackboardAssets

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 101 · prototype

```
void UBlackboardData::PropagateKeyChangesToDerivedBlackboardAssets()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159048)

<a id="sym-1156318"></a>

## UBlackboardData::IsValid

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 104 · prototype

```
bool UBlackboardData::IsValid() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159043)

Комментарий исходника

```
@return true if blackboard keys are not conflicting with parent key chain
```

<a id="sym-1156319"></a>

## UBlackboardData::UpdatePersistentKey

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 110 · function

```
T * UBlackboardData::UpdatePersistentKey(const FName & KeyName)
```

AST · строки 110–136

```
112 Объявляет — T* CreatedKeyType = NULL;
114 Объявляет — const FBlackboard::FKey KeyID = InternalGetKeyID(KeyName, DontCheckParentKeys);
115 Если (KeyID == FBlackboard::InvalidKey && Parent == NULL)
117   Объявляет — FBlackboardEntry Entry;
118   Записывает в Entry.EntryName значение KeyName
120   Записывает в CreatedKeyType значение NewObject<T>(this)
121   Записывает в Entry.KeyType значение CreatedKeyType
123   Вызывает Keys.Add(Entry)
124   Вызывает MarkPackageDirty()
125   Вызывает PropagateKeyChangesToDerivedBlackboardAssets()
127 Иначе
127   Если (KeyID != FBlackboard::InvalidKey && Parent != NULL)
129     Объявляет — const FBlackboard::FKey KeyIndex = (int32)KeyID - (int32)FirstKeyID;
130     Вызывает Keys.RemoveAt(KeyIndex)
131     Вызывает MarkPackageDirty()
132     Вызывает PropagateKeyChangesToDerivedBlackboardAssets()
135 Возвращает CreatedKeyType
```

<a id="sym-1156320"></a>

## UBlackboardData::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 140 · prototype

```
UBlackboardData::DECLARE_MULTICAST_DELEGATE_OneParam(FBlackboardDataChanged,UBlackboardData *)
```

Явное объявление · строки 140–140

```
Объявляет многоадресный делегат. Аргументы объявления — (FBlackboardDataChanged,UBlackboardData *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1156321"></a>

## UBlackboardData::UpdateParentKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 149 · prototype

```
void UBlackboardData::UpdateParentKeys()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159050)

Комментарий исходника

```
updates parent key cache for editor
```

<a id="sym-1156322"></a>

## UBlackboardData::UpdateKeyIDs

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 152 · prototype

```
void UBlackboardData::UpdateKeyIDs()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159051)

Комментарий исходника

```
forces update of FirstKeyID, which depends on parent chain
```

<a id="sym-1156323"></a>

## UBlackboardData::UpdateIfHasSynchronizedKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 154 · prototype

```
void UBlackboardData::UpdateIfHasSynchronizedKeys()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159044)

<a id="sym-1156324"></a>

## UBlackboardData::UpdateDeprecatedKeys

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 157 · prototype

```
void UBlackboardData::UpdateDeprecatedKeys()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159052)

Комментарий исходника

```
fix entries with deprecated key types
```

<a id="sym-1156325"></a>

## UBlackboardData::IsChildOf

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 160 · prototype

```
bool UBlackboardData::IsChildOf(const UBlackboardData & OtherAsset) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159053)

Комментарий исходника

```
returns true if OtherAsset is somewhere up the parent chain of this asset. Node that it will return false if *this == OtherAsset
```

<a id="sym-1156326"></a>

## UBlackboardData::IsRelatedTo

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 163 · function

```
bool UBlackboardData::IsRelatedTo(const UBlackboardData & OtherAsset) const
```

AST · строки 163–167

```
165 Возвращает this == &OtherAsset || IsChildOf(OtherAsset) || OtherAsset.IsChildOf(*this) || (Parent && OtherAsset.Parent && Parent->IsRelatedTo(*OtherAsset.Parent))
```

<a id="sym-1156327"></a>

## UBlackboardData::InternalGetKeyID

Source/Runtime/AIModule/Classes/BehaviorTree/BlackboardData.h, строка 181 · prototype

```
FBlackboard::FKey UBlackboardData::InternalGetKeyID(const FName & KeyName,EKeyLookupMode LookupMode) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159042)

Комментарий исходника

```
@return key ID from name
```

<a id="sym-1156328"></a>

## UBTComposite_Selector::GetNextChildHandler

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_Selector.h, строка 19 · prototype

```
int32 UBTComposite_Selector::GetNextChildHandler(struct FBehaviorTreeSearchData & SearchData,int32 PrevChild,EBTNodeResult::Type LastResult) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159068)

<a id="sym-1156329"></a>

## UBTComposite_Selector::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_Selector.h, строка 22 · prototype

```
FName UBTComposite_Selector::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159069)

<a id="sym-1156330"></a>

## UBTComposite_Sequence::GetNextChildHandler

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_Sequence.h, строка 19 · prototype

```
int32 UBTComposite_Sequence::GetNextChildHandler(struct FBehaviorTreeSearchData & SearchData,int32 PrevChild,EBTNodeResult::Type LastResult) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159071)

<a id="sym-1156331"></a>

## UBTComposite_Sequence::CanAbortLowerPriority

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_Sequence.h, строка 22 · prototype

```
bool UBTComposite_Sequence::CanAbortLowerPriority() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159072)

<a id="sym-1156332"></a>

## UBTComposite_Sequence::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_Sequence.h, строка 23 · prototype

```
FName UBTComposite_Sequence::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159073)

<a id="sym-1156333"></a>

## UBTComposite_SimpleParallel::GetNextChildHandler

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 63 · prototype

```
int32 UBTComposite_SimpleParallel::GetNextChildHandler(FBehaviorTreeSearchData & SearchData,int32 PrevChild,EBTNodeResult::Type LastResult) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159075)

Комментарий исходника

```
handle child updates
```

<a id="sym-1156334"></a>

## UBTComposite_SimpleParallel::NotifyChildExecution

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 65 · prototype

```
void UBTComposite_SimpleParallel::NotifyChildExecution(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159076)

<a id="sym-1156335"></a>

## UBTComposite_SimpleParallel::NotifyNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 66 · prototype

```
void UBTComposite_SimpleParallel::NotifyNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159077)

<a id="sym-1156336"></a>

## UBTComposite_SimpleParallel::CanNotifyDecoratorsOnDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 67 · prototype

```
bool UBTComposite_SimpleParallel::CanNotifyDecoratorsOnDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159078)

<a id="sym-1156337"></a>

## UBTComposite_SimpleParallel::CanPushSubtree

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 68 · prototype

```
bool UBTComposite_SimpleParallel::CanPushSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159082)

<a id="sym-1156338"></a>

## UBTComposite_SimpleParallel::SetChildOverride

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 69 · prototype

```
void UBTComposite_SimpleParallel::SetChildOverride(FBehaviorTreeSearchData & SearchData,int8 Index) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159083)

<a id="sym-1156339"></a>

## UBTComposite_SimpleParallel::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 70 · prototype

```
uint16 UBTComposite_SimpleParallel::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159079)

<a id="sym-1156340"></a>

## UBTComposite_SimpleParallel::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 71 · prototype

```
void UBTComposite_SimpleParallel::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159080)

<a id="sym-1156341"></a>

## UBTComposite_SimpleParallel::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 72 · prototype

```
void UBTComposite_SimpleParallel::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159081)

<a id="sym-1156342"></a>

## UBTComposite_SimpleParallel::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 73 · prototype

```
FString UBTComposite_SimpleParallel::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159085)

<a id="sym-1156343"></a>

## UBTComposite_SimpleParallel::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 74 · prototype

```
void UBTComposite_SimpleParallel::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159086)

<a id="sym-1156344"></a>

## UBTComposite_SimpleParallel::DescribeFinishMode

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 77 · prototype

```
FString UBTComposite_SimpleParallel::DescribeFinishMode(EBTParallelMode::Type Mode)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159084)

Комментарий исходника

```
helper for showing values of EBTParallelMode enum
```

<a id="sym-1156345"></a>

## UBTComposite_SimpleParallel::CanAbortLowerPriority

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 80 · prototype

```
bool UBTComposite_SimpleParallel::CanAbortLowerPriority() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159087)

<a id="sym-1156346"></a>

## UBTComposite_SimpleParallel::CanAbortSelf

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 81 · prototype

```
bool UBTComposite_SimpleParallel::CanAbortSelf() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159088)

<a id="sym-1156347"></a>

## UBTComposite_SimpleParallel::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Composites/BTComposite_SimpleParallel.h, строка 82 · prototype

```
FName UBTComposite_SimpleParallel::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159089)

<a id="sym-1156348"></a>

## UBTDecorator_Blackboard::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 40 · prototype

```
bool UBTDecorator_Blackboard::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159091)

<a id="sym-1156349"></a>

## UBTDecorator_Blackboard::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 41 · prototype

```
EBlackboardNotificationResult UBTDecorator_Blackboard::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159093)

<a id="sym-1156350"></a>

## UBTDecorator_Blackboard::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 42 · prototype

```
void UBTDecorator_Blackboard::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159094)

<a id="sym-1156351"></a>

## UBTDecorator_Blackboard::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 43 · prototype

```
FString UBTDecorator_Blackboard::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159095)

<a id="sym-1156352"></a>

## UBTDecorator_Blackboard::BuildDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 87 · prototype

```
void UBTDecorator_Blackboard::BuildDescription()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159097)

Комментарий исходника

```
describe decorator and cache it
```

<a id="sym-1156353"></a>

## UBTDecorator_Blackboard::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 89 · prototype

```
void UBTDecorator_Blackboard::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159098)

<a id="sym-1156354"></a>

## UBTDecorator_Blackboard::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 92 · prototype

```
void UBTDecorator_Blackboard::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159099)

<a id="sym-1156355"></a>

## UBTDecorator_Blackboard::RefreshEnumBasedDecorator

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 99 · prototype

```
void UBTDecorator_Blackboard::RefreshEnumBasedDecorator(const FBlackboardEntry & Entry)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159100)

Комментарий исходника

```
decorator using enum based key requires to synchronize 'StringValue' used for storage with 'IntValue' used for runtime evaluation.
@note using custom serialization version was not possible since we require blackboard and used types (e.g. UserDefinedEnumerations)
to be loaded and keys to be resolved (i.e. InitializeFromAsset).
```

<a id="sym-1156356"></a>

## UBTDecorator_Blackboard::EvaluateOnBlackboard

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Blackboard.h, строка 102 · prototype

```
bool UBTDecorator_Blackboard::EvaluateOnBlackboard(const UBlackboardComponent & BlackboardComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159092)

Комментарий исходника

```
take blackboard value and evaluate decorator's condition
```

<a id="sym-1156357"></a>

## UBTDecorator_BlackboardBase::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 20 · prototype

```
void UBTDecorator_BlackboardBase::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159102)

Комментарий исходника

```
initialize any asset related data
```

<a id="sym-1156358"></a>

## UBTDecorator_BlackboardBase::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 23 · prototype

```
EBlackboardNotificationResult UBTDecorator_BlackboardBase::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159105)

Комментарий исходника

```
notify about change in blackboard keys
```

<a id="sym-1156359"></a>

## UBTDecorator_BlackboardBase::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 26 · prototype

```
FName UBTDecorator_BlackboardBase::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159106)

<a id="sym-1156360"></a>

## UBTDecorator_BlackboardBase::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 27 · prototype

```
FString UBTDecorator_BlackboardBase::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159107)

<a id="sym-1156361"></a>

## UBTDecorator_BlackboardBase::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 32 · prototype

```
FName UBTDecorator_BlackboardBase::GetSelectedBlackboardKey() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156364)

Комментарий исходника

```
get name of selected blackboard key
```

<a id="sym-1156362"></a>

## UBTDecorator_BlackboardBase::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 41 · prototype

```
void UBTDecorator_BlackboardBase::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159103)

Комментарий исходника

```
called when execution flow controller becomes active
```

<a id="sym-1156363"></a>

## UBTDecorator_BlackboardBase::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 44 · prototype

```
void UBTDecorator_BlackboardBase::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159104)

Комментарий исходника

```
called when execution flow controller becomes inactive
```

<a id="sym-1156364"></a>

## UBTDecorator_BlackboardBase::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlackboardBase.h, строка 50 · function

```
FName UBTDecorator_BlackboardBase::GetSelectedBlackboardKey() const
```

AST · строки 50–53

```
52 Возвращает BlackboardKey.SelectedKeyName
```

<a id="sym-1156365"></a>

## UBTDecorator_BlueprintBase::UBTDecorator_BlueprintBase

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 38 · prototype

```
UBTDecorator_BlueprintBase::UBTDecorator_BlueprintBase(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159108)

<a id="sym-1156366"></a>

## UBTDecorator_BlueprintBase::InitializeProperties

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 41 · prototype

```
void UBTDecorator_BlueprintBase::InitializeProperties()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159109)

Комментарий исходника

```
initialize data about blueprint defined properties
```

<a id="sym-1156367"></a>

## UBTDecorator_BlueprintBase::PostInitProperties

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 44 · prototype

```
void UBTDecorator_BlueprintBase::PostInitProperties()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159110)

Комментарий исходника

```
setup node name
```

<a id="sym-1156368"></a>

## UBTDecorator_BlueprintBase::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 45 · prototype

```
void UBTDecorator_BlueprintBase::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159111)

<a id="sym-1156369"></a>

## UBTDecorator_BlueprintBase::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 48 · prototype

```
EBlackboardNotificationResult UBTDecorator_BlueprintBase::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159126)

Комментарий исходника

```
notify about changes in blackboard
```

<a id="sym-1156370"></a>

## UBTDecorator_BlueprintBase::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 50 · prototype

```
FString UBTDecorator_BlueprintBase::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159124)

<a id="sym-1156371"></a>

## UBTDecorator_BlueprintBase::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 51 · prototype

```
void UBTDecorator_BlueprintBase::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159125)

<a id="sym-1156372"></a>

## UBTDecorator_BlueprintBase::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 52 · prototype

```
bool UBTDecorator_BlueprintBase::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159121)

<a id="sym-1156373"></a>

## UBTDecorator_BlueprintBase::OnInstanceDestroyed

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 53 · prototype

```
void UBTDecorator_BlueprintBase::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159127)

<a id="sym-1156374"></a>

## UBTDecorator_BlueprintBase::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 54 · prototype

```
void UBTDecorator_BlueprintBase::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159112)

<a id="sym-1156375"></a>

## UBTDecorator_BlueprintBase::EvaluateAbortType

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 65 · prototype

```
EAbortType UBTDecorator_BlueprintBase::EvaluateAbortType(UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159119)

Комментарий исходника

```
return this decorator abort type in current circumstances
```

<a id="sym-1156376"></a>

## UBTDecorator_BlueprintBase::GetShouldAbort

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 68 · function

```
bool UBTDecorator_BlueprintBase::GetShouldAbort(UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 68–71

```
70 Возвращает EvaluateAbortType(OwnerComp) != EAbortType::NoAbort
```

<a id="sym-1156377"></a>

## UBTDecorator_BlueprintBase::SetOwner

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 73 · prototype

```
void UBTDecorator_BlueprintBase::SetOwner(AActor * ActorOwner)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159113)

<a id="sym-1156378"></a>

## UBTDecorator_BlueprintBase::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 76 · prototype

```
FName UBTDecorator_BlueprintBase::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159128)

<a id="sym-1156379"></a>

## UBTDecorator_BlueprintBase::UsesBlueprint

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 77 · prototype

```
bool UBTDecorator_BlueprintBase::UsesBlueprint() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159129)

<a id="sym-1156380"></a>

## UBTDecorator_BlueprintBase::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 132 · prototype

```
void UBTDecorator_BlueprintBase::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159114)

<a id="sym-1156381"></a>

## UBTDecorator_BlueprintBase::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 133 · prototype

```
void UBTDecorator_BlueprintBase::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159115)

<a id="sym-1156382"></a>

## UBTDecorator_BlueprintBase::OnNodeActivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 134 · prototype

```
void UBTDecorator_BlueprintBase::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159116)

<a id="sym-1156383"></a>

## UBTDecorator_BlueprintBase::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 135 · prototype

```
void UBTDecorator_BlueprintBase::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159117)

<a id="sym-1156384"></a>

## UBTDecorator_BlueprintBase::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 136 · prototype

```
void UBTDecorator_BlueprintBase::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159118)

<a id="sym-1156385"></a>

## UBTDecorator_BlueprintBase::ReceiveTick

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 142 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveTick(AActor * OwnerActor,float DeltaSeconds)
```

Явное объявление · строки 142–142

```
142 Объявляет событие UBTDecorator_BlueprintBase::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156386"></a>

## UBTDecorator_BlueprintBase::ReceiveExecutionStart

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 148 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveExecutionStart(AActor * OwnerActor)
```

Явное объявление · строки 148–148

```
148 Объявляет событие UBTDecorator_BlueprintBase::ReceiveExecutionStart для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156387"></a>

## UBTDecorator_BlueprintBase::ReceiveExecutionFinish

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 154 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveExecutionFinish(AActor * OwnerActor,enum EBTNodeResult::Type NodeResult)
```

Явное объявление · строки 154–154

```
154 Объявляет событие UBTDecorator_BlueprintBase::ReceiveExecutionFinish для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156388"></a>

## UBTDecorator_BlueprintBase::ReceiveObserverActivated

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 160 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveObserverActivated(AActor * OwnerActor)
```

Явное объявление · строки 160–160

```
160 Объявляет событие UBTDecorator_BlueprintBase::ReceiveObserverActivated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156389"></a>

## UBTDecorator_BlueprintBase::ReceiveObserverDeactivated

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 166 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveObserverDeactivated(AActor * OwnerActor)
```

Явное объявление · строки 166–166

```
166 Объявляет событие UBTDecorator_BlueprintBase::ReceiveObserverDeactivated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156390"></a>

## UBTDecorator_BlueprintBase::PerformConditionCheck

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 172 · prototype

```
bool UBTDecorator_BlueprintBase::PerformConditionCheck(AActor * OwnerActor)
```

Явное объявление · строки 172–172

```
172 Объявляет событие UBTDecorator_BlueprintBase::PerformConditionCheck для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156391"></a>

## UBTDecorator_BlueprintBase::ReceiveTickAI

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 179 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveTickAI(AAIController * OwnerController,APawn * ControlledPawn,float DeltaSeconds)
```

Явное объявление · строки 179–179

```
179 Объявляет событие UBTDecorator_BlueprintBase::ReceiveTickAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156392"></a>

## UBTDecorator_BlueprintBase::ReceiveExecutionStartAI

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 186 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveExecutionStartAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 186–186

```
186 Объявляет событие UBTDecorator_BlueprintBase::ReceiveExecutionStartAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156393"></a>

## UBTDecorator_BlueprintBase::ReceiveExecutionFinishAI

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 193 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveExecutionFinishAI(AAIController * OwnerController,APawn * ControlledPawn,enum EBTNodeResult::Type NodeResult)
```

Явное объявление · строки 193–193

```
193 Объявляет событие UBTDecorator_BlueprintBase::ReceiveExecutionFinishAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156394"></a>

## UBTDecorator_BlueprintBase::ReceiveObserverActivatedAI

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 200 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveObserverActivatedAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 200–200

```
200 Объявляет событие UBTDecorator_BlueprintBase::ReceiveObserverActivatedAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156395"></a>

## UBTDecorator_BlueprintBase::ReceiveObserverDeactivatedAI

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 207 · prototype

```
void UBTDecorator_BlueprintBase::ReceiveObserverDeactivatedAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 207–207

```
207 Объявляет событие UBTDecorator_BlueprintBase::ReceiveObserverDeactivatedAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156396"></a>

## UBTDecorator_BlueprintBase::PerformConditionCheckAI

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 214 · prototype

```
bool UBTDecorator_BlueprintBase::PerformConditionCheckAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 214–214

```
214 Объявляет событие UBTDecorator_BlueprintBase::PerformConditionCheckAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156397"></a>

## UBTDecorator_BlueprintBase::IsDecoratorExecutionActive

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 218 · prototype

```
bool UBTDecorator_BlueprintBase::IsDecoratorExecutionActive() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159122)

Комментарий исходника

```
check if decorator is part of currently active branch
```

<a id="sym-1156398"></a>

## UBTDecorator_BlueprintBase::IsDecoratorObserverActive

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 222 · prototype

```
bool UBTDecorator_BlueprintBase::IsDecoratorObserverActive() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159123)

Комментарий исходника

```
check if decorator's observer is currently active
```

<a id="sym-1156399"></a>

## UBTDecorator_BlueprintBase::GetNeedsTickForConditionChecking

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 224 · function

```
bool UBTDecorator_BlueprintBase::GetNeedsTickForConditionChecking() const
```

AST · строки 224–224

```
224 Возвращает PerformConditionCheckImplementations != 0 && (bIsObservingBB == false || bCheckConditionOnlyBlackBoardChanges == false)
```

<a id="sym-1156400"></a>

## UBTDecorator_BlueprintBase::RequestAbort

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_BlueprintBase.h, строка 227 · prototype

```
void UBTDecorator_BlueprintBase::RequestAbort(UBehaviorTreeComponent & OwnerComp,const EAbortType Type)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159120)

Комментарий исходника

```
Handle abort request calls from the specified abort type
```

<a id="sym-1156401"></a>

## UBTDecorator_CheckGameplayTagsOnActor::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.h, строка 23 · prototype

```
bool UBTDecorator_CheckGameplayTagsOnActor::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159131)

<a id="sym-1156402"></a>

## UBTDecorator_CheckGameplayTagsOnActor::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.h, строка 24 · prototype

```
void UBTDecorator_CheckGameplayTagsOnActor::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159132)

<a id="sym-1156403"></a>

## UBTDecorator_CheckGameplayTagsOnActor::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.h, строка 25 · prototype

```
FString UBTDecorator_CheckGameplayTagsOnActor::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159133)

<a id="sym-1156404"></a>

## UBTDecorator_CheckGameplayTagsOnActor::BuildDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.h, строка 45 · prototype

```
void UBTDecorator_CheckGameplayTagsOnActor::BuildDescription()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159134)

Комментарий исходника

```
describe decorator and cache it
```

<a id="sym-1156405"></a>

## UBTDecorator_CheckGameplayTagsOnActor::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.h, строка 46 · prototype

```
FString UBTDecorator_CheckGameplayTagsOnActor::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159136)

<a id="sym-1156406"></a>

## UBTDecorator_CheckGameplayTagsOnActor::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.h, строка 47 · prototype

```
void UBTDecorator_CheckGameplayTagsOnActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159135)

<a id="sym-1156407"></a>

## UBTDecorator_CheckGameplayTagsOnActor::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CheckGameplayTagsOnActor.h, строка 50 · prototype

```
void UBTDecorator_CheckGameplayTagsOnActor::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159137)

<a id="sym-1156408"></a>

## UBTDecorator_CompareBBEntries::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 50 · prototype

```
bool UBTDecorator_CompareBBEntries::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159140)

<a id="sym-1156409"></a>

## UBTDecorator_CompareBBEntries::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 51 · prototype

```
FString UBTDecorator_CompareBBEntries::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159141)

<a id="sym-1156410"></a>

## UBTDecorator_CompareBBEntries::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 53 · prototype

```
void UBTDecorator_CompareBBEntries::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159139)

<a id="sym-1156411"></a>

## UBTDecorator_CompareBBEntries::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 55 · prototype

```
EBlackboardNotificationResult UBTDecorator_CompareBBEntries::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159144)

<a id="sym-1156412"></a>

## UBTDecorator_CompareBBEntries::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 56 · prototype

```
void UBTDecorator_CompareBBEntries::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159142)

<a id="sym-1156413"></a>

## UBTDecorator_CompareBBEntries::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 57 · prototype

```
void UBTDecorator_CompareBBEntries::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159143)

<a id="sym-1156414"></a>

## UBTDecorator_CompareBBEntries::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 60 · prototype

```
FName UBTDecorator_CompareBBEntries::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159145)

<a id="sym-1156415"></a>

## UBTDecorator_CompareBBEntries::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_CompareBBEntries.h, строка 61 · prototype

```
FString UBTDecorator_CompareBBEntries::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159146)

<a id="sym-1156416"></a>

## UBTDecorator_ConditionalLoop::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.h, строка 27 · prototype

```
bool UBTDecorator_ConditionalLoop::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159148)

<a id="sym-1156417"></a>

## UBTDecorator_ConditionalLoop::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.h, строка 28 · prototype

```
EBlackboardNotificationResult UBTDecorator_ConditionalLoop::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159149)

<a id="sym-1156418"></a>

## UBTDecorator_ConditionalLoop::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.h, строка 29 · prototype

```
void UBTDecorator_ConditionalLoop::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159150)

<a id="sym-1156419"></a>

## UBTDecorator_ConditionalLoop::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.h, строка 31 · prototype

```
uint16 UBTDecorator_ConditionalLoop::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159151)

<a id="sym-1156420"></a>

## UBTDecorator_ConditionalLoop::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.h, строка 32 · prototype

```
void UBTDecorator_ConditionalLoop::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159152)

<a id="sym-1156421"></a>

## UBTDecorator_ConditionalLoop::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.h, строка 33 · prototype

```
void UBTDecorator_ConditionalLoop::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159153)

<a id="sym-1156422"></a>

## UBTDecorator_ConditionalLoop::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConditionalLoop.h, строка 36 · prototype

```
FName UBTDecorator_ConditionalLoop::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159154)

<a id="sym-1156423"></a>

## UBTDecorator_ConeCheck::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 48 · prototype

```
void UBTDecorator_ConeCheck::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159156)

<a id="sym-1156424"></a>

## UBTDecorator_ConeCheck::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 49 · prototype

```
uint16 UBTDecorator_ConeCheck::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159166)

<a id="sym-1156425"></a>

## UBTDecorator_ConeCheck::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 50 · prototype

```
void UBTDecorator_ConeCheck::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159167)

<a id="sym-1156426"></a>

## UBTDecorator_ConeCheck::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 51 · prototype

```
void UBTDecorator_ConeCheck::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159168)

<a id="sym-1156427"></a>

## UBTDecorator_ConeCheck::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 52 · prototype

```
void UBTDecorator_ConeCheck::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159165)

<a id="sym-1156428"></a>

## UBTDecorator_ConeCheck::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 53 · prototype

```
FString UBTDecorator_ConeCheck::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159164)

<a id="sym-1156429"></a>

## UBTDecorator_ConeCheck::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 56 · prototype

```
FName UBTDecorator_ConeCheck::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159169)

<a id="sym-1156430"></a>

## UBTDecorator_ConeCheck::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 57 · prototype

```
FString UBTDecorator_ConeCheck::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159170)

<a id="sym-1156431"></a>

## UBTDecorator_ConeCheck::GetConeHalfAngleDot

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 61 · prototype

```
float UBTDecorator_ConeCheck::GetConeHalfAngleDot(const UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159159)

<a id="sym-1156432"></a>

## UBTDecorator_ConeCheck::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 62 · prototype

```
bool UBTDecorator_ConeCheck::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159160)

<a id="sym-1156433"></a>

## UBTDecorator_ConeCheck::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 63 · prototype

```
void UBTDecorator_ConeCheck::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159161)

<a id="sym-1156434"></a>

## UBTDecorator_ConeCheck::OnBlackboardChange

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 64 · prototype

```
void UBTDecorator_ConeCheck::OnBlackboardChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159162)

<a id="sym-1156435"></a>

## UBTDecorator_ConeCheck::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 66 · prototype

```
void UBTDecorator_ConeCheck::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159163)

<a id="sym-1156436"></a>

## UBTDecorator_ConeCheck::CalculateDirection

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 68 · prototype

```
bool UBTDecorator_ConeCheck::CalculateDirection(const UBlackboardComponent * BlackboardComp,const FBlackboardKeySelector & Origin,const FBlackboardKeySelector & End,FVector & Direction) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159157)

<a id="sym-1156437"></a>

## UBTDecorator_ConeCheck::CalcConditionImpl

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ConeCheck.h, строка 71 · prototype

```
bool UBTDecorator_ConeCheck::CalcConditionImpl(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159158)

<a id="sym-1156438"></a>

## UBTDecorator_Cooldown::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 31 · prototype

```
void UBTDecorator_Cooldown::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159172)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1156439"></a>

## UBTDecorator_Cooldown::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 34 · prototype

```
bool UBTDecorator_Cooldown::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159173)

<a id="sym-1156440"></a>

## UBTDecorator_Cooldown::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 35 · prototype

```
void UBTDecorator_Cooldown::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159179)

<a id="sym-1156441"></a>

## UBTDecorator_Cooldown::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 36 · prototype

```
void UBTDecorator_Cooldown::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159180)

<a id="sym-1156442"></a>

## UBTDecorator_Cooldown::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 37 · prototype

```
uint16 UBTDecorator_Cooldown::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159178)

<a id="sym-1156443"></a>

## UBTDecorator_Cooldown::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 38 · prototype

```
void UBTDecorator_Cooldown::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159177)

<a id="sym-1156444"></a>

## UBTDecorator_Cooldown::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 39 · prototype

```
FString UBTDecorator_Cooldown::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159176)

<a id="sym-1156445"></a>

## UBTDecorator_Cooldown::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 42 · prototype

```
FName UBTDecorator_Cooldown::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159181)

<a id="sym-1156446"></a>

## UBTDecorator_Cooldown::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 47 · prototype

```
void UBTDecorator_Cooldown::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159174)

<a id="sym-1156447"></a>

## UBTDecorator_Cooldown::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Cooldown.h, строка 48 · prototype

```
void UBTDecorator_Cooldown::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159175)

<a id="sym-1156448"></a>

## UBTDecorator_DoesPathExist::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_DoesPathExist.h, строка 59 · prototype

```
bool UBTDecorator_DoesPathExist::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159184)

<a id="sym-1156449"></a>

## UBTDecorator_DoesPathExist::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_DoesPathExist.h, строка 60 · prototype

```
FString UBTDecorator_DoesPathExist::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159185)

<a id="sym-1156450"></a>

## UBTDecorator_DoesPathExist::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_DoesPathExist.h, строка 61 · prototype

```
void UBTDecorator_DoesPathExist::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159183)

<a id="sym-1156451"></a>

## UBTDecorator_DoesPathExist::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_DoesPathExist.h, строка 64 · prototype

```
FName UBTDecorator_DoesPathExist::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159186)

<a id="sym-1156452"></a>

## UBTDecorator_DoesPathExist::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_DoesPathExist.h, строка 65 · prototype

```
FString UBTDecorator_DoesPathExist::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159187)

<a id="sym-1156453"></a>

## UBTDecorator_ForceSuccess::OnNodeProcessed

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ForceSuccess.h, строка 26 · prototype

```
void UBTDecorator_ForceSuccess::OnNodeProcessed(struct FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159189)

<a id="sym-1156454"></a>

## UBTDecorator_ForceSuccess::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ForceSuccess.h, строка 29 · prototype

```
FName UBTDecorator_ForceSuccess::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159190)

<a id="sym-1156455"></a>

## UBTDecorator_IsAtLocation::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsAtLocation.h, строка 44 · prototype

```
bool UBTDecorator_IsAtLocation::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159193)

<a id="sym-1156456"></a>

## UBTDecorator_IsAtLocation::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsAtLocation.h, строка 46 · prototype

```
FString UBTDecorator_IsAtLocation::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159194)

<a id="sym-1156457"></a>

## UBTDecorator_IsAtLocation::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsAtLocation.h, строка 49 · prototype

```
FName UBTDecorator_IsAtLocation::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159195)

<a id="sym-1156458"></a>

## UBTDecorator_IsAtLocation::GetGeometricDistanceSquared

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsAtLocation.h, строка 53 · prototype

```
FVector::FReal UBTDecorator_IsAtLocation::GetGeometricDistanceSquared(const FVector & A,const FVector & B) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159192)

<a id="sym-1156459"></a>

## UBTDecorator_IsBBEntryOfClass::UBTDecorator_IsBBEntryOfClass

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.h, строка 23 · prototype

```
UBTDecorator_IsBBEntryOfClass::UBTDecorator_IsBBEntryOfClass(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159196)

<a id="sym-1156460"></a>

## UBTDecorator_IsBBEntryOfClass::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.h, строка 31 · prototype

```
bool UBTDecorator_IsBBEntryOfClass::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159197)

<a id="sym-1156461"></a>

## UBTDecorator_IsBBEntryOfClass::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.h, строка 32 · prototype

```
EBlackboardNotificationResult UBTDecorator_IsBBEntryOfClass::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159198)

<a id="sym-1156462"></a>

## UBTDecorator_IsBBEntryOfClass::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.h, строка 33 · prototype

```
void UBTDecorator_IsBBEntryOfClass::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159199)

<a id="sym-1156463"></a>

## UBTDecorator_IsBBEntryOfClass::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_IsBBEntryOfClass.h, строка 34 · prototype

```
FString UBTDecorator_IsBBEntryOfClass::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159200)

<a id="sym-1156464"></a>

## UBTDecorator_KeepInCone::GetConeHalfAngleDot

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 50 · prototype

```
float UBTDecorator_KeepInCone::GetConeHalfAngleDot(const UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159202)

<a id="sym-1156465"></a>

## UBTDecorator_KeepInCone::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 52 · prototype

```
void UBTDecorator_KeepInCone::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159203)

<a id="sym-1156466"></a>

## UBTDecorator_KeepInCone::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 53 · prototype

```
uint16 UBTDecorator_KeepInCone::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159209)

<a id="sym-1156467"></a>

## UBTDecorator_KeepInCone::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 54 · prototype

```
void UBTDecorator_KeepInCone::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159210)

<a id="sym-1156468"></a>

## UBTDecorator_KeepInCone::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 55 · prototype

```
void UBTDecorator_KeepInCone::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159211)

<a id="sym-1156469"></a>

## UBTDecorator_KeepInCone::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 56 · prototype

```
void UBTDecorator_KeepInCone::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159208)

<a id="sym-1156470"></a>

## UBTDecorator_KeepInCone::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 57 · prototype

```
FString UBTDecorator_KeepInCone::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159207)

<a id="sym-1156471"></a>

## UBTDecorator_KeepInCone::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 60 · prototype

```
FName UBTDecorator_KeepInCone::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159212)

<a id="sym-1156472"></a>

## UBTDecorator_KeepInCone::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 61 · prototype

```
FString UBTDecorator_KeepInCone::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159213)

<a id="sym-1156473"></a>

## UBTDecorator_KeepInCone::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 66 · prototype

```
void UBTDecorator_KeepInCone::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159205)

<a id="sym-1156474"></a>

## UBTDecorator_KeepInCone::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 67 · prototype

```
void UBTDecorator_KeepInCone::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159206)

<a id="sym-1156475"></a>

## UBTDecorator_KeepInCone::CalculateCurrentDirection

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_KeepInCone.h, строка 69 · prototype

```
bool UBTDecorator_KeepInCone::CalculateCurrentDirection(const UBehaviorTreeComponent & OwnerComp,FVector & Direction) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159204)

<a id="sym-1156476"></a>

## UBTDecorator_Loop::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Loop.h, строка 38 · prototype

```
uint16 UBTDecorator_Loop::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159218)

<a id="sym-1156477"></a>

## UBTDecorator_Loop::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Loop.h, строка 39 · prototype

```
void UBTDecorator_Loop::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159219)

<a id="sym-1156478"></a>

## UBTDecorator_Loop::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Loop.h, строка 40 · prototype

```
void UBTDecorator_Loop::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159220)

<a id="sym-1156479"></a>

## UBTDecorator_Loop::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Loop.h, строка 41 · prototype

```
void UBTDecorator_Loop::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159217)

<a id="sym-1156480"></a>

## UBTDecorator_Loop::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Loop.h, строка 42 · prototype

```
FString UBTDecorator_Loop::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159216)

<a id="sym-1156481"></a>

## UBTDecorator_Loop::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Loop.h, строка 45 · prototype

```
FName UBTDecorator_Loop::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159221)

<a id="sym-1156482"></a>

## UBTDecorator_Loop::OnNodeActivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_Loop.h, строка 50 · prototype

```
void UBTDecorator_Loop::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159215)

<a id="sym-1156483"></a>

## UBTDecorator_LoopUntil::UBTDecorator_LoopUntil

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 26 · prototype

```
UBTDecorator_LoopUntil::UBTDecorator_LoopUntil(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159222)

<a id="sym-1156484"></a>

## UBTDecorator_LoopUntil::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 29 · prototype

```
void UBTDecorator_LoopUntil::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159223)

<a id="sym-1156485"></a>

## UBTDecorator_LoopUntil::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 31 · prototype

```
uint16 UBTDecorator_LoopUntil::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159224)

<a id="sym-1156486"></a>

## UBTDecorator_LoopUntil::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 32 · prototype

```
void UBTDecorator_LoopUntil::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159225)

<a id="sym-1156487"></a>

## UBTDecorator_LoopUntil::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 33 · prototype

```
void UBTDecorator_LoopUntil::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159226)

<a id="sym-1156488"></a>

## UBTDecorator_LoopUntil::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 36 · prototype

```
FString UBTDecorator_LoopUntil::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159227)

<a id="sym-1156489"></a>

## UBTDecorator_LoopUntil::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 37 · prototype

```
FName UBTDecorator_LoopUntil::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159228)

<a id="sym-1156490"></a>

## UBTDecorator_LoopUntil::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 38 · prototype

```
void UBTDecorator_LoopUntil::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159229)

<a id="sym-1156491"></a>

## UBTDecorator_LoopUntil::SetNodeName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_LoopUntil.h, строка 40 · prototype

```
void UBTDecorator_LoopUntil::SetNodeName()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159230)

<a id="sym-1156492"></a>

## UBTDecorator_ReachedMoveGoal::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ReachedMoveGoal.h, строка 19 · prototype

```
bool UBTDecorator_ReachedMoveGoal::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159232)

<a id="sym-1156493"></a>

## UBTDecorator_ReachedMoveGoal::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_ReachedMoveGoal.h, строка 22 · prototype

```
FName UBTDecorator_ReachedMoveGoal::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159233)

<a id="sym-1156494"></a>

## UBTDecorator_SetTagCooldown::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_SetTagCooldown.h, строка 33 · prototype

```
FString UBTDecorator_SetTagCooldown::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159236)

<a id="sym-1156495"></a>

## UBTDecorator_SetTagCooldown::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_SetTagCooldown.h, строка 36 · prototype

```
FName UBTDecorator_SetTagCooldown::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159237)

<a id="sym-1156496"></a>

## UBTDecorator_SetTagCooldown::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_SetTagCooldown.h, строка 40 · prototype

```
void UBTDecorator_SetTagCooldown::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159235)

<a id="sym-1156497"></a>

## UBTDecorator_TagCooldown::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 43 · prototype

```
void UBTDecorator_TagCooldown::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159239)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1156498"></a>

## UBTDecorator_TagCooldown::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 46 · prototype

```
bool UBTDecorator_TagCooldown::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159241)

<a id="sym-1156499"></a>

## UBTDecorator_TagCooldown::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 47 · prototype

```
void UBTDecorator_TagCooldown::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159242)

<a id="sym-1156500"></a>

## UBTDecorator_TagCooldown::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 48 · prototype

```
void UBTDecorator_TagCooldown::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159243)

<a id="sym-1156501"></a>

## UBTDecorator_TagCooldown::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 49 · prototype

```
uint16 UBTDecorator_TagCooldown::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159248)

<a id="sym-1156502"></a>

## UBTDecorator_TagCooldown::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 50 · prototype

```
void UBTDecorator_TagCooldown::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159247)

<a id="sym-1156503"></a>

## UBTDecorator_TagCooldown::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 51 · prototype

```
FString UBTDecorator_TagCooldown::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159246)

<a id="sym-1156504"></a>

## UBTDecorator_TagCooldown::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 54 · prototype

```
FName UBTDecorator_TagCooldown::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159249)

<a id="sym-1156505"></a>

## UBTDecorator_TagCooldown::OnNodeDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 59 · prototype

```
void UBTDecorator_TagCooldown::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159244)

<a id="sym-1156506"></a>

## UBTDecorator_TagCooldown::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 60 · prototype

```
void UBTDecorator_TagCooldown::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159245)

<a id="sym-1156507"></a>

## UBTDecorator_TagCooldown::HasCooldownFinished

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TagCooldown.h, строка 63 · prototype

```
bool UBTDecorator_TagCooldown::HasCooldownFinished(const UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159240)

<a id="sym-1156508"></a>

## UBTDecorator_TimeLimit::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 23 · prototype

```
void UBTDecorator_TimeLimit::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159259)

<a id="sym-1156509"></a>

## UBTDecorator_TimeLimit::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 24 · prototype

```
FString UBTDecorator_TimeLimit::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159258)

<a id="sym-1156510"></a>

## UBTDecorator_TimeLimit::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 27 · prototype

```
FName UBTDecorator_TimeLimit::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159260)

<a id="sym-1156511"></a>

## UBTDecorator_TimeLimit::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 31 · prototype

```
void UBTDecorator_TimeLimit::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159252)

<a id="sym-1156512"></a>

## UBTDecorator_TimeLimit::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 32 · prototype

```
void UBTDecorator_TimeLimit::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159253)

<a id="sym-1156513"></a>

## UBTDecorator_TimeLimit::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 33 · prototype

```
uint16 UBTDecorator_TimeLimit::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159251)

<a id="sym-1156514"></a>

## UBTDecorator_TimeLimit::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 34 · prototype

```
void UBTDecorator_TimeLimit::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159254)

<a id="sym-1156515"></a>

## UBTDecorator_TimeLimit::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 35 · prototype

```
void UBTDecorator_TimeLimit::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159255)

<a id="sym-1156516"></a>

## UBTDecorator_TimeLimit::CalculateRawConditionValue

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 36 · prototype

```
bool UBTDecorator_TimeLimit::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159256)

<a id="sym-1156517"></a>

## UBTDecorator_TimeLimit::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Decorators/BTDecorator_TimeLimit.h, строка 37 · prototype

```
void UBTDecorator_TimeLimit::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159257)

<a id="sym-1156518"></a>

## UBTService_BlackboardBase::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlackboardBase.h, строка 17 · prototype

```
void UBTService_BlackboardBase::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159262)

Комментарий исходника

```
initialize any asset related data
```

<a id="sym-1156519"></a>

## UBTService_BlackboardBase::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlackboardBase.h, строка 20 · prototype

```
FName UBTService_BlackboardBase::GetSelectedBlackboardKey() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156521)

Комментарий исходника

```
get name of selected blackboard key
```

<a id="sym-1156520"></a>

## UBTService_BlackboardBase::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlackboardBase.h, строка 25 · prototype

```
FString UBTService_BlackboardBase::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159263)

<a id="sym-1156521"></a>

## UBTService_BlackboardBase::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlackboardBase.h, строка 36 · function

```
FName UBTService_BlackboardBase::GetSelectedBlackboardKey() const
```

AST · строки 36–39

```
38 Возвращает BlackboardKey.SelectedKeyName
```

<a id="sym-1156522"></a>

## UBTService_BlueprintBase::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 28 · prototype

```
void UBTService_BlueprintBase::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159273)

<a id="sym-1156523"></a>

## UBTService_BlueprintBase::OnInstanceDestroyed

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 29 · prototype

```
void UBTService_BlueprintBase::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159274)

<a id="sym-1156524"></a>

## UBTService_BlueprintBase::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 30 · prototype

```
void UBTService_BlueprintBase::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159265)

<a id="sym-1156525"></a>

## UBTService_BlueprintBase::SetOwner

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 32 · prototype

```
void UBTService_BlueprintBase::SetOwner(AActor * ActorOwner)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159266)

<a id="sym-1156526"></a>

## UBTService_BlueprintBase::UsesBlueprint

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 35 · prototype

```
bool UBTService_BlueprintBase::UsesBlueprint() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159275)

<a id="sym-1156527"></a>

## UBTService_BlueprintBase::GetStaticServiceDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 48 · prototype

```
FString UBTService_BlueprintBase::GetStaticServiceDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159272)

Комментарий исходника

```
Gets the description for our service
```

<a id="sym-1156528"></a>

## UBTService_BlueprintBase::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 78 · prototype

```
void UBTService_BlueprintBase::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159267)

<a id="sym-1156529"></a>

## UBTService_BlueprintBase::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 79 · prototype

```
void UBTService_BlueprintBase::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159268)

<a id="sym-1156530"></a>

## UBTService_BlueprintBase::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 80 · prototype

```
void UBTService_BlueprintBase::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159270)

<a id="sym-1156531"></a>

## UBTService_BlueprintBase::OnSearchStart

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 81 · prototype

```
void UBTService_BlueprintBase::OnSearchStart(FBehaviorTreeSearchData & SearchData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159269)

<a id="sym-1156532"></a>

## UBTService_BlueprintBase::ReceiveTick

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 87 · prototype

```
void UBTService_BlueprintBase::ReceiveTick(AActor * OwnerActor,float DeltaSeconds)
```

Явное объявление · строки 87–87

```
87 Объявляет событие UBTService_BlueprintBase::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156533"></a>

## UBTService_BlueprintBase::ReceiveSearchStart

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 93 · prototype

```
void UBTService_BlueprintBase::ReceiveSearchStart(AActor * OwnerActor)
```

Явное объявление · строки 93–93

```
93 Объявляет событие UBTService_BlueprintBase::ReceiveSearchStart для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156534"></a>

## UBTService_BlueprintBase::ReceiveActivation

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 99 · prototype

```
void UBTService_BlueprintBase::ReceiveActivation(AActor * OwnerActor)
```

Явное объявление · строки 99–99

```
99 Объявляет событие UBTService_BlueprintBase::ReceiveActivation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156535"></a>

## UBTService_BlueprintBase::ReceiveDeactivation

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 105 · prototype

```
void UBTService_BlueprintBase::ReceiveDeactivation(AActor * OwnerActor)
```

Явное объявление · строки 105–105

```
105 Объявляет событие UBTService_BlueprintBase::ReceiveDeactivation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156536"></a>

## UBTService_BlueprintBase::ReceiveTickAI

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 112 · prototype

```
void UBTService_BlueprintBase::ReceiveTickAI(AAIController * OwnerController,APawn * ControlledPawn,float DeltaSeconds)
```

Явное объявление · строки 112–112

```
112 Объявляет событие UBTService_BlueprintBase::ReceiveTickAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156537"></a>

## UBTService_BlueprintBase::ReceiveSearchStartAI

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 119 · prototype

```
void UBTService_BlueprintBase::ReceiveSearchStartAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 119–119

```
119 Объявляет событие UBTService_BlueprintBase::ReceiveSearchStartAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156538"></a>

## UBTService_BlueprintBase::ReceiveActivationAI

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 126 · prototype

```
void UBTService_BlueprintBase::ReceiveActivationAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 126–126

```
126 Объявляет событие UBTService_BlueprintBase::ReceiveActivationAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156539"></a>

## UBTService_BlueprintBase::ReceiveDeactivationAI

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 133 · prototype

```
void UBTService_BlueprintBase::ReceiveDeactivationAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 133–133

```
133 Объявляет событие UBTService_BlueprintBase::ReceiveDeactivationAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156540"></a>

## UBTService_BlueprintBase::IsServiceActive

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_BlueprintBase.h, строка 137 · prototype

```
bool UBTService_BlueprintBase::IsServiceActive() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159271)

Комментарий исходника

```
check if service is currently being active
```

<a id="sym-1156541"></a>

## FBTFocusMemory::Reset

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 21 · function

```
void FBTFocusMemory::Reset()
```

AST · строки 21–26

```
23 Записывает в FocusActorSet значение nullptr
24 Записывает в FocusLocationSet значение FAISystem::InvalidLocation
25 Записывает в bActorSet значение false
```

<a id="sym-1156542"></a>

## UBTService_DefaultFocus::UBTService_DefaultFocus

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 43 · prototype

```
UBTService_DefaultFocus::UBTService_DefaultFocus(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159276)

<a id="sym-1156543"></a>

## UBTService_DefaultFocus::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 45 · function

```
uint16 UBTService_DefaultFocus::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTFocusMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает sizeof(FBTFocusMemory)
```

<a id="sym-1156544"></a>

## UBTService_DefaultFocus::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 46 · prototype

```
void UBTService_DefaultFocus::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159281)

<a id="sym-1156545"></a>

## UBTService_DefaultFocus::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 47 · prototype

```
void UBTService_DefaultFocus::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159282)

<a id="sym-1156546"></a>

## UBTService_DefaultFocus::OnBecomeRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 48 · prototype

```
void UBTService_DefaultFocus::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159277)

<a id="sym-1156547"></a>

## UBTService_DefaultFocus::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 49 · prototype

```
void UBTService_DefaultFocus::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159278)

<a id="sym-1156548"></a>

## UBTService_DefaultFocus::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 51 · prototype

```
FString UBTService_DefaultFocus::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159279)

<a id="sym-1156549"></a>

## UBTService_DefaultFocus::OnBlackboardKeyValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 53 · prototype

```
EBlackboardNotificationResult UBTService_DefaultFocus::OnBlackboardKeyValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159280)

<a id="sym-1156550"></a>

## UBTService_DefaultFocus::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_DefaultFocus.h, строка 56 · prototype

```
FName UBTService_DefaultFocus::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159283)

<a id="sym-1156551"></a>

## UBTService_RunEQS::UBTService_RunEQS

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 35 · prototype

```
UBTService_RunEQS::UBTService_RunEQS(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159284)

<a id="sym-1156552"></a>

## UBTService_RunEQS::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 37 · prototype

```
void UBTService_RunEQS::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159285)

<a id="sym-1156553"></a>

## UBTService_RunEQS::TickNode

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 38 · prototype

```
void UBTService_RunEQS::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159286)

<a id="sym-1156554"></a>

## UBTService_RunEQS::OnCeaseRelevant

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 39 · prototype

```
void UBTService_RunEQS::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159289)

<a id="sym-1156555"></a>

## UBTService_RunEQS::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 40 · prototype

```
void UBTService_RunEQS::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159290)

<a id="sym-1156556"></a>

## UBTService_RunEQS::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 41 · prototype

```
void UBTService_RunEQS::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159291)

<a id="sym-1156557"></a>

## UBTService_RunEQS::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 42 · function

```
uint16 UBTService_RunEQS::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTEQSServiceMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает sizeof(FBTEQSServiceMemory)
```

<a id="sym-1156558"></a>

## UBTService_RunEQS::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 44 · prototype

```
FString UBTService_RunEQS::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159287)

<a id="sym-1156559"></a>

## UBTService_RunEQS::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 48 · prototype

```
void UBTService_RunEQS::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159292)

Комментарий исходника

```
prepare query params
```

<a id="sym-1156560"></a>

## UBTService_RunEQS::OnQueryFinished

Source/Runtime/AIModule/Classes/BehaviorTree/Services/BTService_RunEQS.h, строка 52 · prototype

```
void UBTService_RunEQS::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159288)

<a id="sym-1156561"></a>

## UBTTask_BlackboardBase::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlackboardBase.h, строка 18 · prototype

```
void UBTTask_BlackboardBase::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159294)

Комментарий исходника

```
initialize any asset related data
```

<a id="sym-1156562"></a>

## UBTTask_BlackboardBase::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlackboardBase.h, строка 21 · prototype

```
FName UBTTask_BlackboardBase::GetSelectedBlackboardKey() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156564)

Комментарий исходника

```
get name of selected blackboard key
```

<a id="sym-1156563"></a>

## UBTTask_BlackboardBase::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlackboardBase.h, строка 26 · prototype

```
FString UBTTask_BlackboardBase::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159295)

<a id="sym-1156564"></a>

## UBTTask_BlackboardBase::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlackboardBase.h, строка 37 · function

```
FName UBTTask_BlackboardBase::GetSelectedBlackboardKey() const
```

AST · строки 37–40

```
39 Возвращает BlackboardKey.SelectedKeyName
```

<a id="sym-1156565"></a>

## UBTTask_BlueprintBase::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 28 · prototype

```
EBTNodeResult::Type UBTTask_BlueprintBase::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159299)

<a id="sym-1156566"></a>

## UBTTask_BlueprintBase::AbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 29 · prototype

```
EBTNodeResult::Type UBTTask_BlueprintBase::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159300)

<a id="sym-1156567"></a>

## UBTTask_BlueprintBase::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 31 · prototype

```
FString UBTTask_BlueprintBase::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159309)

<a id="sym-1156568"></a>

## UBTTask_BlueprintBase::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 32 · prototype

```
void UBTTask_BlueprintBase::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159310)

<a id="sym-1156569"></a>

## UBTTask_BlueprintBase::OnInstanceDestroyed

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 33 · prototype

```
void UBTTask_BlueprintBase::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159311)

<a id="sym-1156570"></a>

## UBTTask_BlueprintBase::OnTaskFinished

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 34 · prototype

```
void UBTTask_BlueprintBase::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159302)

<a id="sym-1156571"></a>

## UBTTask_BlueprintBase::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 35 · prototype

```
void UBTTask_BlueprintBase::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159297)

<a id="sym-1156572"></a>

## UBTTask_BlueprintBase::SetOwner

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 37 · prototype

```
void UBTTask_BlueprintBase::SetOwner(AActor * ActorOwner)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159298)

<a id="sym-1156573"></a>

## UBTTask_BlueprintBase::UsesBlueprint

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 40 · prototype

```
bool UBTTask_BlueprintBase::UsesBlueprint() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159312)

<a id="sym-1156574"></a>

## UBTTask_BlueprintBase::ReceiveExecute

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 92 · prototype

```
void UBTTask_BlueprintBase::ReceiveExecute(AActor * OwnerActor)
```

Явное объявление · строки 92–92

```
92 Объявляет событие UBTTask_BlueprintBase::ReceiveExecute для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156575"></a>

## UBTTask_BlueprintBase::ReceiveAbort

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 98 · prototype

```
void UBTTask_BlueprintBase::ReceiveAbort(AActor * OwnerActor)
```

Явное объявление · строки 98–98

```
98 Объявляет событие UBTTask_BlueprintBase::ReceiveAbort для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156576"></a>

## UBTTask_BlueprintBase::ReceiveTick

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 104 · prototype

```
void UBTTask_BlueprintBase::ReceiveTick(AActor * OwnerActor,float DeltaSeconds)
```

Явное объявление · строки 104–104

```
104 Объявляет событие UBTTask_BlueprintBase::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156577"></a>

## UBTTask_BlueprintBase::ReceiveExecuteAI

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 111 · prototype

```
void UBTTask_BlueprintBase::ReceiveExecuteAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 111–111

```
111 Объявляет событие UBTTask_BlueprintBase::ReceiveExecuteAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156578"></a>

## UBTTask_BlueprintBase::ReceiveAbortAI

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 118 · prototype

```
void UBTTask_BlueprintBase::ReceiveAbortAI(AAIController * OwnerController,APawn * ControlledPawn)
```

Явное объявление · строки 118–118

```
118 Объявляет событие UBTTask_BlueprintBase::ReceiveAbortAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156579"></a>

## UBTTask_BlueprintBase::ReceiveTickAI

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 125 · prototype

```
void UBTTask_BlueprintBase::ReceiveTickAI(AAIController * OwnerController,APawn * ControlledPawn,float DeltaSeconds)
```

Явное объявление · строки 125–125

```
125 Объявляет событие UBTTask_BlueprintBase::ReceiveTickAI для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156580"></a>

## UBTTask_BlueprintBase::FinishExecute

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 129 · prototype

```
void UBTTask_BlueprintBase::FinishExecute(bool bSuccess)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159303)

Комментарий исходника

```
finishes task execution with Success or Fail result
```

<a id="sym-1156581"></a>

## UBTTask_BlueprintBase::FinishAbort

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 133 · prototype

```
void UBTTask_BlueprintBase::FinishAbort()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159304)

Комментарий исходника

```
aborts task execution
```

<a id="sym-1156582"></a>

## UBTTask_BlueprintBase::SetFinishOnMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 137 · prototype

```
void UBTTask_BlueprintBase::SetFinishOnMessage(FName MessageName)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159307)

Комментарий исходника

```
task execution will be finished (with result 'Success') after receiving specified message
```

<a id="sym-1156583"></a>

## UBTTask_BlueprintBase::SetFinishOnMessageWithId

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 141 · prototype

```
void UBTTask_BlueprintBase::SetFinishOnMessageWithId(FName MessageName,int32 RequestID=-1)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159308)

Комментарий исходника

```
task execution will be finished (with result 'Success') after receiving specified message with indicated ID
```

<a id="sym-1156584"></a>

## UBTTask_BlueprintBase::IsTaskExecuting

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 145 · prototype

```
bool UBTTask_BlueprintBase::IsTaskExecuting() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159305)

Комментарий исходника

```
check if task is currently being executed
```

<a id="sym-1156585"></a>

## UBTTask_BlueprintBase::IsTaskAborting

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 149 · prototype

```
bool UBTTask_BlueprintBase::IsTaskAborting() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159306)

Комментарий исходника

```
check if task is currently being aborted
```

<a id="sym-1156586"></a>

## UBTTask_BlueprintBase::TickTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_BlueprintBase.h, строка 152 · prototype

```
void UBTTask_BlueprintBase::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159301)

Комментарий исходника

```
ticks this task
```

<a id="sym-1156587"></a>

## UBTTask_FinishWithResult::UBTTask_FinishWithResult

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_FinishWithResult.h, строка 17 · prototype

```
UBTTask_FinishWithResult::UBTTask_FinishWithResult(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159313)

<a id="sym-1156588"></a>

## UBTTask_FinishWithResult::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_FinishWithResult.h, строка 19 · prototype

```
EBTNodeResult::Type UBTTask_FinishWithResult::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159314)

<a id="sym-1156589"></a>

## UBTTask_FinishWithResult::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_FinishWithResult.h, строка 20 · prototype

```
FString UBTTask_FinishWithResult::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159315)

<a id="sym-1156590"></a>

## UBTTask_GameplayTaskBase::AbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 31 · prototype

```
EBTNodeResult::Type UBTTask_GameplayTaskBase::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159318)

<a id="sym-1156591"></a>

## UBTTask_GameplayTaskBase::OnTaskFinished

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 32 · prototype

```
void UBTTask_GameplayTaskBase::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159319)

<a id="sym-1156592"></a>

## UBTTask_GameplayTaskBase::OnGameplayTaskDeactivated

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 33 · prototype

```
void UBTTask_GameplayTaskBase::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159321)

<a id="sym-1156593"></a>

## UBTTask_GameplayTaskBase::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 34 · prototype

```
uint16 UBTTask_GameplayTaskBase::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159322)

<a id="sym-1156594"></a>

## UBTTask_GameplayTaskBase::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 35 · prototype

```
void UBTTask_GameplayTaskBase::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159323)

<a id="sym-1156595"></a>

## UBTTask_GameplayTaskBase::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 36 · prototype

```
void UBTTask_GameplayTaskBase::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159324)

<a id="sym-1156596"></a>

## UBTTask_GameplayTaskBase::StartGameplayTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 45 · prototype

```
EBTNodeResult::Type UBTTask_GameplayTaskBase::StartGameplayTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,UAITask & Task)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159317)

Комментарий исходника

```
start task and initialize FBTGameplayTaskMemory memory block
```

<a id="sym-1156597"></a>

## UBTTask_GameplayTaskBase::DetermineGameplayTaskResult

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_GameplayTaskBase.h, строка 48 · prototype

```
EBTNodeResult::Type UBTTask_GameplayTaskBase::DetermineGameplayTaskResult(UAITask & Task) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159320)

Комментарий исходника

```
get finish result from task
```

<a id="sym-1156598"></a>

## UBTTask_MakeNoise::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MakeNoise.h, строка 24 · prototype

```
EBTNodeResult::Type UBTTask_MakeNoise::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159326)

<a id="sym-1156599"></a>

## UBTTask_MakeNoise::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MakeNoise.h, строка 27 · prototype

```
FName UBTTask_MakeNoise::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159327)

<a id="sym-1156600"></a>

## UBTTask_MoveDirectlyToward::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveDirectlyToward.h, строка 22 · prototype

```
FName UBTTask_MoveDirectlyToward::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159329)

<a id="sym-1156601"></a>

## UBTTask_MoveTo::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 91 · prototype

```
EBTNodeResult::Type UBTTask_MoveTo::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159331)

<a id="sym-1156602"></a>

## UBTTask_MoveTo::AbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 92 · prototype

```
EBTNodeResult::Type UBTTask_MoveTo::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159335)

<a id="sym-1156603"></a>

## UBTTask_MoveTo::OnTaskFinished

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 93 · prototype

```
void UBTTask_MoveTo::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159336)

<a id="sym-1156604"></a>

## UBTTask_MoveTo::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 94 · prototype

```
uint16 UBTTask_MoveTo::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159341)

<a id="sym-1156605"></a>

## UBTTask_MoveTo::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 95 · prototype

```
void UBTTask_MoveTo::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159342)

<a id="sym-1156606"></a>

## UBTTask_MoveTo::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 96 · prototype

```
void UBTTask_MoveTo::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159343)

<a id="sym-1156607"></a>

## UBTTask_MoveTo::OnGameplayTaskDeactivated

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 98 · prototype

```
void UBTTask_MoveTo::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159338)

<a id="sym-1156608"></a>

## UBTTask_MoveTo::OnMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 99 · prototype

```
void UBTTask_MoveTo::OnMessage(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,FName Message,int32 RequestID,bool bSuccess)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159337)

<a id="sym-1156609"></a>

## UBTTask_MoveTo::OnBlackboardValueChange

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 100 · prototype

```
EBlackboardNotificationResult UBTTask_MoveTo::OnBlackboardValueChange(const UBlackboardComponent & Blackboard,FBlackboard::FKey ChangedKeyID)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159334)

<a id="sym-1156610"></a>

## UBTTask_MoveTo::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 102 · prototype

```
void UBTTask_MoveTo::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159340)

<a id="sym-1156611"></a>

## UBTTask_MoveTo::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 103 · prototype

```
FString UBTTask_MoveTo::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159339)

<a id="sym-1156612"></a>

## UBTTask_MoveTo::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 106 · prototype

```
FName UBTTask_MoveTo::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159344)

<a id="sym-1156613"></a>

## UBTTask_MoveTo::PerformMoveTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 111 · prototype

```
EBTNodeResult::Type UBTTask_MoveTo::PerformMoveTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159332)

<a id="sym-1156614"></a>

## UBTTask_MoveTo::PrepareMoveTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_MoveTo.h, строка 114 · prototype

```
UAITask_MoveTo * UBTTask_MoveTo::PrepareMoveTask(UBehaviorTreeComponent & OwnerComp,UAITask_MoveTo * ExistingTask,FAIMoveRequest & MoveRequest)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159333)

Комментарий исходника

```
prepares move task for activation
```

<a id="sym-1156615"></a>

## UBTTask_PlayAnimation::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlayAnimation.h, строка 47 · prototype

```
EBTNodeResult::Type UBTTask_PlayAnimation::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159346)

<a id="sym-1156616"></a>

## UBTTask_PlayAnimation::AbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlayAnimation.h, строка 48 · prototype

```
EBTNodeResult::Type UBTTask_PlayAnimation::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159347)

<a id="sym-1156617"></a>

## UBTTask_PlayAnimation::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlayAnimation.h, строка 49 · prototype

```
FString UBTTask_PlayAnimation::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159348)

<a id="sym-1156618"></a>

## UBTTask_PlayAnimation::OnAnimationTimerDone

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlayAnimation.h, строка 51 · prototype

```
void UBTTask_PlayAnimation::OnAnimationTimerDone()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159349)

<a id="sym-1156619"></a>

## UBTTask_PlayAnimation::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlayAnimation.h, строка 54 · prototype

```
FName UBTTask_PlayAnimation::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159351)

<a id="sym-1156620"></a>

## UBTTask_PlayAnimation::CleanUp

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlayAnimation.h, строка 58 · prototype

```
void UBTTask_PlayAnimation::CleanUp(UBehaviorTreeComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159350)

<a id="sym-1156621"></a>

## UBTTask_PlaySound::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlaySound.h, строка 27 · prototype

```
EBTNodeResult::Type UBTTask_PlaySound::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159353)

<a id="sym-1156622"></a>

## UBTTask_PlaySound::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlaySound.h, строка 28 · prototype

```
FString UBTTask_PlaySound::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159354)

<a id="sym-1156623"></a>

## UBTTask_PlaySound::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_PlaySound.h, строка 31 · prototype

```
FName UBTTask_PlaySound::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159355)

<a id="sym-1156624"></a>

## UBTTask_RotateToFaceBBEntry::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 29 · prototype

```
EBTNodeResult::Type UBTTask_RotateToFaceBBEntry::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159358)

<a id="sym-1156625"></a>

## UBTTask_RotateToFaceBBEntry::TickTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 30 · prototype

```
void UBTTask_RotateToFaceBBEntry::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159359)

<a id="sym-1156626"></a>

## UBTTask_RotateToFaceBBEntry::AbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 31 · prototype

```
EBTNodeResult::Type UBTTask_RotateToFaceBBEntry::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159362)

<a id="sym-1156627"></a>

## UBTTask_RotateToFaceBBEntry::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 32 · prototype

```
void UBTTask_RotateToFaceBBEntry::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159363)

<a id="sym-1156628"></a>

## UBTTask_RotateToFaceBBEntry::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 33 · prototype

```
FString UBTTask_RotateToFaceBBEntry::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159364)

<a id="sym-1156629"></a>

## UBTTask_RotateToFaceBBEntry::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 35 · function

```
uint16 UBTTask_RotateToFaceBBEntry::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTFocusMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает sizeof(FBTFocusMemory)
```

<a id="sym-1156630"></a>

## UBTTask_RotateToFaceBBEntry::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 36 · prototype

```
void UBTTask_RotateToFaceBBEntry::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159365)

<a id="sym-1156631"></a>

## UBTTask_RotateToFaceBBEntry::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 37 · prototype

```
void UBTTask_RotateToFaceBBEntry::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159366)

<a id="sym-1156632"></a>

## UBTTask_RotateToFaceBBEntry::GetPrecisionDot

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 41 · prototype

```
float UBTTask_RotateToFaceBBEntry::GetPrecisionDot(const UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159360)

<a id="sym-1156633"></a>

## UBTTask_RotateToFaceBBEntry::CleanUp

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RotateToFaceBBEntry.h, строка 42 · prototype

```
void UBTTask_RotateToFaceBBEntry::CleanUp(AAIController & AIController,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159361)

<a id="sym-1156634"></a>

## UBTTask_RunBehavior::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 27 · prototype

```
EBTNodeResult::Type UBTTask_RunBehavior::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159368)

<a id="sym-1156635"></a>

## UBTTask_RunBehavior::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 28 · prototype

```
FString UBTTask_RunBehavior::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159370)

<a id="sym-1156636"></a>

## UBTTask_RunBehavior::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 31 · prototype

```
FName UBTTask_RunBehavior::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159371)

<a id="sym-1156637"></a>

## UBTTask_RunBehavior::GetAssociatedAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 32 · prototype

```
const UObject * UBTTask_RunBehavior::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159372)

<a id="sym-1156638"></a>

## UBTTask_RunBehavior::GetInjectedNodesCount

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 36 · prototype

```
int32 UBTTask_RunBehavior::GetInjectedNodesCount() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156642)

Комментарий исходника

```
@returns number of injected nodes
```

<a id="sym-1156639"></a>

## UBTTask_RunBehavior::GetSubtreeAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 39 · prototype

```
UBehaviorTree * UBTTask_RunBehavior::GetSubtreeAsset() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156641)

Комментарий исходника

```
@returns subtree asset
```

<a id="sym-1156640"></a>

## UBTTask_RunBehavior::OnSubtreeDeactivated

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 48 · prototype

```
void UBTTask_RunBehavior::OnSubtreeDeactivated(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159369)

Комментарий исходника

```
called when subtree is removed from active stack
```

<a id="sym-1156641"></a>

## UBTTask_RunBehavior::GetSubtreeAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 54 · function

```
UBehaviorTree * UBTTask_RunBehavior::GetSubtreeAsset() const
```

AST · строки 54–57

```
56 Возвращает BehaviorAsset
```

<a id="sym-1156642"></a>

## UBTTask_RunBehavior::GetInjectedNodesCount

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehavior.h, строка 59 · function

```
int32 UBTTask_RunBehavior::GetInjectedNodesCount() const
```

AST · строки 59–62

```
61 Возвращает BehaviorAsset ? BehaviorAsset->RootDecorators.Num() : 0
```

<a id="sym-1156643"></a>

## UBTTask_RunBehaviorDynamic::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 25 · prototype

```
EBTNodeResult::Type UBTTask_RunBehaviorDynamic::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159374)

<a id="sym-1156644"></a>

## UBTTask_RunBehaviorDynamic::OnInstanceCreated

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 26 · prototype

```
void UBTTask_RunBehaviorDynamic::OnInstanceCreated(UBehaviorTreeComponent & OwnerComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159375)

<a id="sym-1156645"></a>

## UBTTask_RunBehaviorDynamic::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 27 · prototype

```
FString UBTTask_RunBehaviorDynamic::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159377)

<a id="sym-1156646"></a>

## UBTTask_RunBehaviorDynamic::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 28 · prototype

```
void UBTTask_RunBehaviorDynamic::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159378)

<a id="sym-1156647"></a>

## UBTTask_RunBehaviorDynamic::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 31 · prototype

```
FName UBTTask_RunBehaviorDynamic::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159380)

<a id="sym-1156648"></a>

## UBTTask_RunBehaviorDynamic::GetAssociatedAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 32 · prototype

```
const UObject * UBTTask_RunBehaviorDynamic::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159381)

<a id="sym-1156649"></a>

## UBTTask_RunBehaviorDynamic::GetBehaviorAssetFromRuntimeValue

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 35 · prototype

```
UBehaviorTree * UBTTask_RunBehaviorDynamic::GetBehaviorAssetFromRuntimeValue(const FString & RuntimeValue) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159382)

<a id="sym-1156650"></a>

## UBTTask_RunBehaviorDynamic::HasMatchingTag

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 39 · prototype

```
bool UBTTask_RunBehaviorDynamic::HasMatchingTag(const FGameplayTag & Tag) const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156655)

<a id="sym-1156651"></a>

## UBTTask_RunBehaviorDynamic::GetInjectionTag

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 40 · prototype

```
const FGameplayTag & UBTTask_RunBehaviorDynamic::GetInjectionTag() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156657)

<a id="sym-1156652"></a>

## UBTTask_RunBehaviorDynamic::SetBehaviorAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 41 · prototype

```
bool UBTTask_RunBehaviorDynamic::SetBehaviorAsset(UBehaviorTree * NewBehaviorAsset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159379)

<a id="sym-1156653"></a>

## UBTTask_RunBehaviorDynamic::GetDefaultBehaviorAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 44 · prototype

```
UBehaviorTree * UBTTask_RunBehaviorDynamic::GetDefaultBehaviorAsset() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156656)

Комментарий исходника

```
@returns default subtree asset
```

<a id="sym-1156654"></a>

## UBTTask_RunBehaviorDynamic::OnSubtreeDeactivated

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 61 · prototype

```
void UBTTask_RunBehaviorDynamic::OnSubtreeDeactivated(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type NodeResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159376)

Комментарий исходника

```
called when subtree is removed from active stack
```

<a id="sym-1156655"></a>

## UBTTask_RunBehaviorDynamic::HasMatchingTag

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 67 · function

```
bool UBTTask_RunBehaviorDynamic::HasMatchingTag(const FGameplayTag & Tag) const
```

Результат определяет оператор == для левого операнда InjectionTag и правого операнда Tag.

AST · строки 67–70

```
69 Возвращает InjectionTag == Tag
```

<a id="sym-1156656"></a>

## UBTTask_RunBehaviorDynamic::GetDefaultBehaviorAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 72 · function

```
UBehaviorTree * UBTTask_RunBehaviorDynamic::GetDefaultBehaviorAsset() const
```

AST · строки 72–75

```
74 Возвращает DefaultBehaviorAsset
```

<a id="sym-1156657"></a>

## UBTTask_RunBehaviorDynamic::GetInjectionTag

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunBehaviorDynamic.h, строка 77 · function

```
const FGameplayTag & UBTTask_RunBehaviorDynamic::GetInjectionTag() const
```

Границы Ctags · строки 77–80

```
79 Возвращает InjectionTag
```

<a id="sym-1156658"></a>

## UBTTask_RunEQSQuery::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 40 · prototype

```
void UBTTask_RunEQSQuery::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159384)

<a id="sym-1156659"></a>

## UBTTask_RunEQSQuery::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 41 · prototype

```
EBTNodeResult::Type UBTTask_RunEQSQuery::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159385)

<a id="sym-1156660"></a>

## UBTTask_RunEQSQuery::AbortTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 42 · prototype

```
EBTNodeResult::Type UBTTask_RunEQSQuery::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159386)

<a id="sym-1156661"></a>

## UBTTask_RunEQSQuery::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 44 · prototype

```
void UBTTask_RunEQSQuery::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159388)

<a id="sym-1156662"></a>

## UBTTask_RunEQSQuery::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 45 · prototype

```
FString UBTTask_RunEQSQuery::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159387)

<a id="sym-1156663"></a>

## UBTTask_RunEQSQuery::GetInstanceMemorySize

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 46 · prototype

```
uint16 UBTTask_RunEQSQuery::GetInstanceMemorySize() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159389)

<a id="sym-1156664"></a>

## UBTTask_RunEQSQuery::InitializeMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 47 · prototype

```
void UBTTask_RunEQSQuery::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159390)

<a id="sym-1156665"></a>

## UBTTask_RunEQSQuery::CleanupMemory

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 48 · prototype

```
void UBTTask_RunEQSQuery::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159391)

<a id="sym-1156666"></a>

## UBTTask_RunEQSQuery::OnQueryFinished

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 51 · prototype

```
void UBTTask_RunEQSQuery::OnQueryFinished(TSharedPtr<FEnvQueryResult> Result)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159392)

Комментарий исходника

```
finish task
```

<a id="sym-1156667"></a>

## UBTTask_RunEQSQuery::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 55 · prototype

```
void UBTTask_RunEQSQuery::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159394)

Комментарий исходника

```
prepare query params
```

<a id="sym-1156668"></a>

## UBTTask_RunEQSQuery::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 56 · prototype

```
FName UBTTask_RunEQSQuery::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159395)

<a id="sym-1156669"></a>

## UBTTask_RunEQSQuery::CollectKeyFilters

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_RunEQSQuery.h, строка 62 · prototype

```
void UBTTask_RunEQSQuery::CollectKeyFilters()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159393)

Комментарий исходника

```
gather all filters from existing EnvQueryItemTypes
```

<a id="sym-1156670"></a>

## UBTTask_SetKeyValueBool::UBTTask_SetKeyValueBool

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 15 · prototype

```
UBTTask_SetKeyValueBool::UBTTask_SetKeyValueBool(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159397)

<a id="sym-1156671"></a>

## UBTTask_SetKeyValueBool::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 17 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueBool::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159408)

<a id="sym-1156672"></a>

## UBTTask_SetKeyValueBool::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 18 · prototype

```
FString UBTTask_SetKeyValueBool::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159419)

<a id="sym-1156673"></a>

## UBTTask_SetKeyValueClass::UBTTask_SetKeyValueClass

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 31 · prototype

```
UBTTask_SetKeyValueClass::UBTTask_SetKeyValueClass(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159398)

<a id="sym-1156674"></a>

## UBTTask_SetKeyValueClass::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 33 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueClass::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159409)

<a id="sym-1156675"></a>

## UBTTask_SetKeyValueClass::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 34 · prototype

```
FString UBTTask_SetKeyValueClass::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159420)

<a id="sym-1156676"></a>

## UBTTask_SetKeyValueClass::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 36 · prototype

```
void UBTTask_SetKeyValueClass::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159430)

<a id="sym-1156677"></a>

## UBTTask_SetKeyValueClass::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 38 · prototype

```
void UBTTask_SetKeyValueClass::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159434)

<a id="sym-1156678"></a>

## UBTTask_SetKeyValueEnum::UBTTask_SetKeyValueEnum

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 54 · prototype

```
UBTTask_SetKeyValueEnum::UBTTask_SetKeyValueEnum(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159399)

<a id="sym-1156679"></a>

## UBTTask_SetKeyValueEnum::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 56 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueEnum::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159410)

<a id="sym-1156680"></a>

## UBTTask_SetKeyValueEnum::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 57 · prototype

```
FString UBTTask_SetKeyValueEnum::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159421)

<a id="sym-1156681"></a>

## UBTTask_SetKeyValueEnum::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 59 · prototype

```
void UBTTask_SetKeyValueEnum::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159431)

<a id="sym-1156682"></a>

## UBTTask_SetKeyValueEnum::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 61 · prototype

```
void UBTTask_SetKeyValueEnum::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159435)

<a id="sym-1156683"></a>

## UBTTask_SetKeyValueInt32::UBTTask_SetKeyValueInt32

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 77 · prototype

```
UBTTask_SetKeyValueInt32::UBTTask_SetKeyValueInt32(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159400)

<a id="sym-1156684"></a>

## UBTTask_SetKeyValueInt32::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 79 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueInt32::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159411)

<a id="sym-1156685"></a>

## UBTTask_SetKeyValueInt32::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 80 · prototype

```
FString UBTTask_SetKeyValueInt32::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159422)

<a id="sym-1156686"></a>

## UBTTask_SetKeyValueFloat::UBTTask_SetKeyValueFloat

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 93 · prototype

```
UBTTask_SetKeyValueFloat::UBTTask_SetKeyValueFloat(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159401)

<a id="sym-1156687"></a>

## UBTTask_SetKeyValueFloat::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 95 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueFloat::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159412)

<a id="sym-1156688"></a>

## UBTTask_SetKeyValueFloat::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 96 · prototype

```
FString UBTTask_SetKeyValueFloat::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159423)

<a id="sym-1156689"></a>

## UBTTask_SetKeyValueName::UBTTask_SetKeyValueName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 109 · prototype

```
UBTTask_SetKeyValueName::UBTTask_SetKeyValueName(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159402)

<a id="sym-1156690"></a>

## UBTTask_SetKeyValueName::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 111 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueName::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159413)

<a id="sym-1156691"></a>

## UBTTask_SetKeyValueName::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 112 · prototype

```
FString UBTTask_SetKeyValueName::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159424)

<a id="sym-1156692"></a>

## UBTTask_SetKeyValueString::UBTTask_SetKeyValueString

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 125 · prototype

```
UBTTask_SetKeyValueString::UBTTask_SetKeyValueString(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159403)

<a id="sym-1156693"></a>

## UBTTask_SetKeyValueString::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 127 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueString::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159414)

<a id="sym-1156694"></a>

## UBTTask_SetKeyValueString::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 128 · prototype

```
FString UBTTask_SetKeyValueString::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159425)

<a id="sym-1156695"></a>

## UBTTask_SetKeyValueObject::UBTTask_SetKeyValueObject

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 141 · prototype

```
UBTTask_SetKeyValueObject::UBTTask_SetKeyValueObject(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159404)

<a id="sym-1156696"></a>

## UBTTask_SetKeyValueObject::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 143 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueObject::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159415)

<a id="sym-1156697"></a>

## UBTTask_SetKeyValueObject::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 144 · prototype

```
FString UBTTask_SetKeyValueObject::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159426)

<a id="sym-1156698"></a>

## UBTTask_SetKeyValueObject::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 146 · prototype

```
void UBTTask_SetKeyValueObject::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159432)

<a id="sym-1156699"></a>

## UBTTask_SetKeyValueObject::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 148 · prototype

```
void UBTTask_SetKeyValueObject::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159436)

<a id="sym-1156700"></a>

## UBTTask_SetKeyValueRotator::UBTTask_SetKeyValueRotator

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 164 · prototype

```
UBTTask_SetKeyValueRotator::UBTTask_SetKeyValueRotator(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159405)

<a id="sym-1156701"></a>

## UBTTask_SetKeyValueRotator::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 166 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueRotator::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159416)

<a id="sym-1156702"></a>

## UBTTask_SetKeyValueRotator::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 167 · prototype

```
FString UBTTask_SetKeyValueRotator::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159427)

<a id="sym-1156703"></a>

## UBTTask_SetKeyValueStruct::UBTTask_SetKeyValueStruct

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 180 · prototype

```
UBTTask_SetKeyValueStruct::UBTTask_SetKeyValueStruct(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159406)

<a id="sym-1156704"></a>

## UBTTask_SetKeyValueStruct::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 182 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueStruct::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159417)

<a id="sym-1156705"></a>

## UBTTask_SetKeyValueStruct::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 183 · prototype

```
FString UBTTask_SetKeyValueStruct::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159428)

<a id="sym-1156706"></a>

## UBTTask_SetKeyValueStruct::PostLoad

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 185 · prototype

```
void UBTTask_SetKeyValueStruct::PostLoad()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159433)

<a id="sym-1156707"></a>

## UBTTask_SetKeyValueStruct::PostEditChangeProperty

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 187 · prototype

```
void UBTTask_SetKeyValueStruct::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159437)

<a id="sym-1156708"></a>

## UBTTask_SetKeyValueVector::UBTTask_SetKeyValueVector

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 203 · prototype

```
UBTTask_SetKeyValueVector::UBTTask_SetKeyValueVector(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159407)

<a id="sym-1156709"></a>

## UBTTask_SetKeyValueVector::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 205 · prototype

```
EBTNodeResult::Type UBTTask_SetKeyValueVector::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159418)

<a id="sym-1156710"></a>

## UBTTask_SetKeyValueVector::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetKeyValue.h, строка 206 · prototype

```
FString UBTTask_SetKeyValueVector::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159429)

<a id="sym-1156711"></a>

## UBTTask_SetTagCooldown::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetTagCooldown.h, строка 32 · prototype

```
EBTNodeResult::Type UBTTask_SetTagCooldown::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159439)

<a id="sym-1156712"></a>

## UBTTask_SetTagCooldown::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetTagCooldown.h, строка 33 · prototype

```
FString UBTTask_SetTagCooldown::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159440)

<a id="sym-1156713"></a>

## UBTTask_SetTagCooldown::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_SetTagCooldown.h, строка 36 · prototype

```
FName UBTTask_SetTagCooldown::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159441)

<a id="sym-1156714"></a>

## UBTTask_Wait::ExecuteTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_Wait.h, строка 31 · prototype

```
EBTNodeResult::Type UBTTask_Wait::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159443)

<a id="sym-1156715"></a>

## UBTTask_Wait::DescribeRuntimeValues

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_Wait.h, строка 32 · prototype

```
void UBTTask_Wait::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159446)

<a id="sym-1156716"></a>

## UBTTask_Wait::GetStaticDescription

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_Wait.h, строка 33 · prototype

```
FString UBTTask_Wait::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159445)

<a id="sym-1156717"></a>

## UBTTask_Wait::GetNodeIconName

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_Wait.h, строка 36 · prototype

```
FName UBTTask_Wait::GetNodeIconName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159447)

<a id="sym-1156718"></a>

## UBTTask_Wait::TickTask

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_Wait.h, строка 41 · prototype

```
void UBTTask_Wait::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159444)

<a id="sym-1156719"></a>

## UBTTask_WaitBlackboardTime::InitializeFromAsset

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_WaitBlackboardTime.h, строка 21 · prototype

```
void UBTTask_WaitBlackboardTime::InitializeFromAsset(UBehaviorTree & Asset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159449)

<a id="sym-1156720"></a>

## UBTTask_WaitBlackboardTime::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_WaitBlackboardTime.h, строка 24 · prototype

```
FName UBTTask_WaitBlackboardTime::GetSelectedBlackboardKey() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156722)

Комментарий исходника

```
get name of selected blackboard key
```

<a id="sym-1156721"></a>

## UBTTask_WaitBlackboardTime::GetErrorMessage

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_WaitBlackboardTime.h, строка 30 · prototype

```
FString UBTTask_WaitBlackboardTime::GetErrorMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159450)

<a id="sym-1156722"></a>

## UBTTask_WaitBlackboardTime::GetSelectedBlackboardKey

Source/Runtime/AIModule/Classes/BehaviorTree/Tasks/BTTask_WaitBlackboardTime.h, строка 42 · function

```
FName UBTTask_WaitBlackboardTime::GetSelectedBlackboardKey() const
```

AST · строки 42–45

```
44 Возвращает BlackboardKey.SelectedKeyName
```

<a id="sym-1156723"></a>

## FBlackboard::TryGetBlackboardKeyValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 37 · function

```
TOptional<typename T::FDataType> FBlackboard::TryGetBlackboardKeyValue(const UBlackboardComponent & Blackboard,const FName & Name,FBlackboard::FKey & InOutCachedKey)
```

AST · строки 37–48

```
39 Если (InOutCachedKey == FBlackboard::InvalidKey)
41   Записывает в InOutCachedKey значение Blackboard.GetKeyID(Name)
43 Если (Blackboard.GetKeyType(InOutCachedKey) == T::StaticClass())
45   Возвращает { Blackboard.GetValue<T>(InOutCachedKey) }
47 Возвращает {}
```

<a id="sym-1156724"></a>

## FBlackboard::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 51 · function

```
T::FDataType FBlackboard::GetValue(const UBlackboardComponent & Blackboard,const FName & Name,FBlackboard::FKey & InOutCachedKey,const typename T::FDataType & DefaultValue)
```

AST · строки 51–61

```
53 Если (!Name.IsNone())
55   Если (const TOptional<typename T::FDataType> KeyValue = FBlackboard::TryGetBlackboardKeyValue<T>(Blackboard, Name, InOutCachedKey))
57     Возвращает KeyValue.GetValue()
60 Возвращает DefaultValue
```

<a id="sym-1156725"></a>

## FBlackboard::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 64 · function

```
T::FDataType FBlackboard::GetValue(const UBehaviorTreeComponent & BehaviorComp,const FName & Name,FBlackboard::FKey & InOutCachedKey,const typename T::FDataType & DefaultValue)
```

AST · строки 64–71

```
66 Если (const UBlackboardComponent* Blackboard = BehaviorComp.GetBlackboardComponent())
68   Возвращает GetValue<T>(*Blackboard, Name, InOutCachedKey, DefaultValue)
70 Возвращает DefaultValue
```

<a id="sym-1156726"></a>

## FBlackboard::TryGetBlackboardKeyStruct

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 73 · prototype

```
FConstStructView FBlackboard::TryGetBlackboardKeyStruct(const UBlackboardComponent & Blackboard,const FName & Name,FBlackboard::FKey & InOutCachedKey,const UScriptStruct * TargetStruct)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159451)

<a id="sym-1156727"></a>

## FBlackboard::GetStructValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 75 · prototype

```
FConstStructView FBlackboard::GetStructValue(const UBlackboardComponent & Blackboard,const FName & Name,FBlackboard::FKey & InOutCachedKey,const FConstStructView & DefaultValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159452)

<a id="sym-1156728"></a>

## FBlackboard::GetStructValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 77 · prototype

```
FConstStructView FBlackboard::GetStructValue(const UBehaviorTreeComponent & BehaviorComp,const FName & Name,FBlackboard::FKey & InOutCachedKey,const FConstStructView & DefaultValue)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159453)

<a id="sym-1156729"></a>

## FValueOrBlackboardKeyBase::~FValueOrBlackboardKeyBase

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 87 · prototype

```
FValueOrBlackboardKeyBase::~FValueOrBlackboardKeyBase()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1156730"></a>

## FValueOrBlackboardKeyBase::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 90 · function

```
bool FValueOrBlackboardKeyBase::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1156731"></a>

## FValueOrBlackboardKeyBase::PreSave

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 91 · prototype

```
void FValueOrBlackboardKeyBase::PreSave(const UObject * Outer,const UBlackboardData & Blackboard,FName PropertyName)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159524)

<a id="sym-1156732"></a>

## FValueOrBlackboardKeyBase::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 94 · function

```
FString FValueOrBlackboardKeyBase::ToString() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает FString()
```

<a id="sym-1156733"></a>

## FValueOrBlackboardKeyBase::GetKey

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 96 · function

```
const FName & FValueOrBlackboardKeyBase::GetKey() const
```

Границы Ctags · строки 96–96

```
96 Возвращает Key
```

<a id="sym-1156734"></a>

## FValueOrBlackboardKeyBase::SetKey

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 97 · function

```
void FValueOrBlackboardKeyBase::SetKey(FName NewKey)
```

Выполняет присваивание Key из NewKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–97

```
97 Записывает в Key значение NewKey
```

<a id="sym-1156735"></a>

## FValueOrBlackboardKeyBase::GetKeyId

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 99 · prototype

```
FBlackboard::FKey FValueOrBlackboardKeyBase::GetKeyId(const UBehaviorTreeComponent & OwnerComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159454)

<a id="sym-1156736"></a>

## FValueOrBlackboardKeyBase::ToStringInternal

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 103 · function

```
FString FValueOrBlackboardKeyBase::ToStringInternal(const T & DefaultValue) const
```

AST · строки 103–113

```
105 Если (!Key.IsNone())
107   Возвращает ToStringKeyName()
109 Иначе
111   Возвращает FString::Format(TEXT("{0}"), { DefaultValue })
```

<a id="sym-1156737"></a>

## FValueOrBlackboardKeyBase::ToStringKeyName

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 115 · prototype

```
FString FValueOrBlackboardKeyBase::ToStringKeyName() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159455)

<a id="sym-1156738"></a>

## FValueOrBBKey_Bool::FValueOrBBKey_Bool

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 128 · function

```
FValueOrBBKey_Bool::FValueOrBBKey_Bool(bool Default=false)
```

AST · строки 128–129

```
129 Инициализирует — : DefaultValue(Default)
129 Пустое тело функции.
```

<a id="sym-1156739"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 130 · prototype

```
bool FValueOrBBKey_Bool::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159467)

<a id="sym-1156740"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 131 · prototype

```
bool FValueOrBBKey_Bool::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159468)

<a id="sym-1156741"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 132 · prototype

```
bool FValueOrBBKey_Bool::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159465)

<a id="sym-1156742"></a>

## FValueOrBBKey_Bool::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 133 · prototype

```
bool FValueOrBBKey_Bool::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159466)

<a id="sym-1156743"></a>

## FValueOrBBKey_Bool::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 136 · prototype

```
bool FValueOrBBKey_Bool::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159525)

<a id="sym-1156744"></a>

## FValueOrBBKey_Bool::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 139 · prototype

```
bool FValueOrBBKey_Bool::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159509)

<a id="sym-1156745"></a>

## FValueOrBBKey_Bool::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 141 · function

```
FString FValueOrBBKey_Bool::ToString() const
```

Возвращает результат ToStringInternal с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает ToStringInternal(DefaultValue)
```

<a id="sym-1156746"></a>

## FValueOrBBKey_Bool::operator bool

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 144 · function

```
FValueOrBBKey_Bool::operator bool() const
```

Границы Ctags · строки 144–144

```
144 Возвращает DefaultValue
```

<a id="sym-1156747"></a>

## FValueOrBBKey_Class::FValueOrBBKey_Class

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 158 · prototype

```
FValueOrBBKey_Class::FValueOrBBKey_Class()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1156748"></a>

## FValueOrBBKey_Class::FValueOrBBKey_Class

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 161 · function

```
FValueOrBBKey_Class::FValueOrBBKey_Class(TSubclassOf<T> Default)
```

AST · строки 161–162

```
162 Инициализирует — : DefaultValue(Default), BaseClass(T::StaticClass())
162 Пустое тело функции.
```

<a id="sym-1156749"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 165 · function

```
TSubclassOf<T> FValueOrBBKey_Class::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 165–168

```
167 Возвращает TSubclassOf<T>(GetValue(BehaviorComp))
```

<a id="sym-1156750"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 171 · function

```
TSubclassOf<T> FValueOrBBKey_Class::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 171–174

```
173 Возвращает TSubclassOf<T>(GetValue(BehaviorComp))
```

<a id="sym-1156751"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 177 · function

```
TSubclassOf<T> FValueOrBBKey_Class::GetValue(const UBlackboardComponent & BlackboardComp) const
```

AST · строки 177–180

```
179 Возвращает TSubclassOf<T>(GetValue(BlackboardComp))
```

<a id="sym-1156752"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 183 · function

```
TSubclassOf<T> FValueOrBBKey_Class::GetValue(const UBlackboardComponent * BlackboardComp) const
```

AST · строки 183–186

```
185 Возвращает TSubclassOf<T>(GetValue(BlackboardComp))
```

<a id="sym-1156753"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 188 · prototype

```
UClass * FValueOrBBKey_Class::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159471)

<a id="sym-1156754"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 189 · prototype

```
UClass * FValueOrBBKey_Class::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159472)

<a id="sym-1156755"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 190 · prototype

```
UClass * FValueOrBBKey_Class::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159469)

<a id="sym-1156756"></a>

## FValueOrBBKey_Class::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 191 · prototype

```
UClass * FValueOrBBKey_Class::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159470)

<a id="sym-1156757"></a>

## FValueOrBBKey_Class::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 193 · prototype

```
bool FValueOrBBKey_Class::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159510)

<a id="sym-1156758"></a>

## FValueOrBBKey_Class::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 196 · prototype

```
bool FValueOrBBKey_Class::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159526)

<a id="sym-1156759"></a>

## FValueOrBBKey_Class::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 199 · prototype

```
FString FValueOrBBKey_Class::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159456)

<a id="sym-1156760"></a>

## FValueOrBBKey_Class::operator UClass*

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 202 · function

```
FValueOrBBKey_Class::operator UClass*() const
```

Границы Ctags · строки 202–202

```
202 Возвращает DefaultValue
```

<a id="sym-1156761"></a>

## FValueOrBBKey_Class::SetBaseClass

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 204 · prototype

```
void FValueOrBBKey_Class::SetBaseClass(UClass * NewBaseClass)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159520)

<a id="sym-1156762"></a>

## FValueOrBBKey_Enum::FValueOrBBKey_Enum

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 221 · prototype

```
FValueOrBBKey_Enum::FValueOrBBKey_Enum()
```

Явное объявление · строки 221–221

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1156763"></a>

## FValueOrBBKey_Enum::FValueOrBBKey_Enum

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 224 · function

```
FValueOrBBKey_Enum::FValueOrBBKey_Enum(T Default)
```

AST · строки 224–225

```
225 Инициализирует — : DefaultValue(static_cast<uint8>(Default)), EnumType(StaticEnum<T>()), NativeEnumTypeName(GetNameSafe(EnumType))
225 Пустое тело функции.
```

<a id="sym-1156764"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 228 · function

```
T FValueOrBBKey_Enum::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 228–231

```
230 Возвращает static_cast<T>(GetValue(BehaviorComp))
```

<a id="sym-1156765"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 234 · function

```
T FValueOrBBKey_Enum::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 234–237

```
236 Возвращает static_cast<T>(GetValue(BehaviorComp))
```

<a id="sym-1156766"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 240 · function

```
T FValueOrBBKey_Enum::GetValue(const UBlackboardComponent & BlackboardComp) const
```

AST · строки 240–243

```
242 Возвращает static_cast<T>(GetValue(BlackboardComp))
```

<a id="sym-1156767"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 246 · function

```
T FValueOrBBKey_Enum::GetValue(const UBlackboardComponent * BlackboardComp) const
```

AST · строки 246–249

```
248 Возвращает static_cast<T>(GetValue(BlackboardComp))
```

<a id="sym-1156768"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 251 · prototype

```
uint8 FValueOrBBKey_Enum::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159475)

<a id="sym-1156769"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 252 · prototype

```
uint8 FValueOrBBKey_Enum::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159476)

<a id="sym-1156770"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 253 · prototype

```
uint8 FValueOrBBKey_Enum::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159473)

<a id="sym-1156771"></a>

## FValueOrBBKey_Enum::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 254 · prototype

```
uint8 FValueOrBBKey_Enum::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159474)

<a id="sym-1156772"></a>

## FValueOrBBKey_Enum::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 256 · prototype

```
bool FValueOrBBKey_Enum::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159511)

<a id="sym-1156773"></a>

## FValueOrBBKey_Enum::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 259 · prototype

```
bool FValueOrBBKey_Enum::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159527)

<a id="sym-1156774"></a>

## FValueOrBBKey_Enum::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 262 · prototype

```
FString FValueOrBBKey_Enum::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159457)

<a id="sym-1156775"></a>

## FValueOrBBKey_Enum::operator uint8

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 265 · function

```
FValueOrBBKey_Enum::operator uint8() const
```

Границы Ctags · строки 265–265

```
265 Возвращает DefaultValue
```

<a id="sym-1156776"></a>

## FValueOrBBKey_Enum::SetEnumType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 267 · prototype

```
void FValueOrBBKey_Enum::SetEnumType(UEnum * NewEnumType)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159521)

<a id="sym-1156777"></a>

## FValueOrBBKey_Float::FValueOrBBKey_Float

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 286 · function

```
FValueOrBBKey_Float::FValueOrBBKey_Float(float Default=0.f)
```

AST · строки 286–287

```
287 Инициализирует — : DefaultValue(Default)
287 Пустое тело функции.
```

<a id="sym-1156778"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 288 · prototype

```
float FValueOrBBKey_Float::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159479)

<a id="sym-1156779"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 289 · prototype

```
float FValueOrBBKey_Float::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159480)

<a id="sym-1156780"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 290 · prototype

```
float FValueOrBBKey_Float::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159477)

<a id="sym-1156781"></a>

## FValueOrBBKey_Float::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 291 · prototype

```
float FValueOrBBKey_Float::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159478)

<a id="sym-1156782"></a>

## FValueOrBBKey_Float::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 293 · prototype

```
bool FValueOrBBKey_Float::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159512)

<a id="sym-1156783"></a>

## FValueOrBBKey_Float::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 296 · prototype

```
bool FValueOrBBKey_Float::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159528)

<a id="sym-1156784"></a>

## FValueOrBBKey_Float::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 299 · prototype

```
FString FValueOrBBKey_Float::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159458)

<a id="sym-1156785"></a>

## FValueOrBBKey_Float::IsBoundOrNonZero

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 300 · prototype

```
bool FValueOrBBKey_Float::IsBoundOrNonZero() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159459)

<a id="sym-1156786"></a>

## FValueOrBBKey_Float::operator float

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 303 · function

```
FValueOrBBKey_Float::operator float() const
```

Границы Ctags · строки 303–303

```
303 Возвращает DefaultValue
```

<a id="sym-1156787"></a>

## FValueOrBBKey_Int32::FValueOrBBKey_Int32

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 314 · function

```
FValueOrBBKey_Int32::FValueOrBBKey_Int32(int32 Default=0)
```

AST · строки 314–315

```
315 Инициализирует — : DefaultValue(Default)
315 Пустое тело функции.
```

<a id="sym-1156788"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 316 · prototype

```
int32 FValueOrBBKey_Int32::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159483)

<a id="sym-1156789"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 317 · prototype

```
int32 FValueOrBBKey_Int32::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159484)

<a id="sym-1156790"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 318 · prototype

```
int32 FValueOrBBKey_Int32::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159481)

<a id="sym-1156791"></a>

## FValueOrBBKey_Int32::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 319 · prototype

```
int32 FValueOrBBKey_Int32::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159482)

<a id="sym-1156792"></a>

## FValueOrBBKey_Int32::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 321 · prototype

```
bool FValueOrBBKey_Int32::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159513)

<a id="sym-1156793"></a>

## FValueOrBBKey_Int32::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 324 · prototype

```
bool FValueOrBBKey_Int32::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159529)

<a id="sym-1156794"></a>

## FValueOrBBKey_Int32::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 327 · function

```
FString FValueOrBBKey_Int32::ToString() const
```

Возвращает результат ToStringInternal с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает ToStringInternal(DefaultValue)
```

<a id="sym-1156795"></a>

## FValueOrBBKey_Int32::operator int32

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 330 · function

```
FValueOrBBKey_Int32::operator int32() const
```

Границы Ctags · строки 330–330

```
330 Возвращает DefaultValue
```

<a id="sym-1156796"></a>

## FValueOrBBKey_Name::FValueOrBBKey_Name

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 342 · function

```
FValueOrBBKey_Name::FValueOrBBKey_Name(FName Default=FName ())
```

AST · строки 342–343

```
343 Инициализирует — : DefaultValue(Default)
343 Пустое тело функции.
```

<a id="sym-1156797"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 344 · prototype

```
FName FValueOrBBKey_Name::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159487)

<a id="sym-1156798"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 345 · prototype

```
FName FValueOrBBKey_Name::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159488)

<a id="sym-1156799"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 346 · prototype

```
FName FValueOrBBKey_Name::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159485)

<a id="sym-1156800"></a>

## FValueOrBBKey_Name::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 347 · prototype

```
FName FValueOrBBKey_Name::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159486)

<a id="sym-1156801"></a>

## FValueOrBBKey_Name::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 349 · prototype

```
bool FValueOrBBKey_Name::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159514)

<a id="sym-1156802"></a>

## FValueOrBBKey_Name::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 352 · prototype

```
bool FValueOrBBKey_Name::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159530)

<a id="sym-1156803"></a>

## FValueOrBBKey_Name::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 355 · prototype

```
FString FValueOrBBKey_Name::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159460)

<a id="sym-1156804"></a>

## FValueOrBBKey_Name::operator FName

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 358 · function

```
FValueOrBBKey_Name::operator FName() const
```

Границы Ctags · строки 358–358

```
358 Возвращает DefaultValue
```

<a id="sym-1156805"></a>

## FValueOrBBKey_String::FValueOrBBKey_String

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 370 · function

```
FValueOrBBKey_String::FValueOrBBKey_String(FString Default=FString ())
```

AST · строки 370–371

```
371 Инициализирует — : DefaultValue(MoveTemp(Default))
371 Пустое тело функции.
```

<a id="sym-1156806"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 372 · prototype

```
FString FValueOrBBKey_String::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159491)

<a id="sym-1156807"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 373 · prototype

```
FString FValueOrBBKey_String::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159492)

<a id="sym-1156808"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 374 · prototype

```
FString FValueOrBBKey_String::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159489)

<a id="sym-1156809"></a>

## FValueOrBBKey_String::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 375 · prototype

```
FString FValueOrBBKey_String::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159490)

<a id="sym-1156810"></a>

## FValueOrBBKey_String::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 377 · prototype

```
bool FValueOrBBKey_String::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159515)

<a id="sym-1156811"></a>

## FValueOrBBKey_String::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 380 · prototype

```
bool FValueOrBBKey_String::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159531)

<a id="sym-1156812"></a>

## FValueOrBBKey_String::operator FString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 384 · function

```
FValueOrBBKey_String::operator FString() const
```

Границы Ctags · строки 384–384

```
384 Возвращает DefaultValue
```

<a id="sym-1156813"></a>

## FValueOrBBKey_String::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 386 · function

```
FString FValueOrBBKey_String::ToString() const
```

Возвращает результат ToStringInternal с аргументами DefaultValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 386–386

```
386 Возвращает ToStringInternal(DefaultValue)
```

<a id="sym-1156814"></a>

## FValueOrBBKey_Object::FValueOrBBKey_Object

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 399 · prototype

```
FValueOrBBKey_Object::FValueOrBBKey_Object()
```

Явное объявление · строки 399–399

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1156815"></a>

## FValueOrBBKey_Object::FValueOrBBKey_Object

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 402 · function

```
FValueOrBBKey_Object::FValueOrBBKey_Object(TObjectPtr<T> Default)
```

AST · строки 402–403

```
403 Инициализирует — : DefaultValue(Default), BaseClass(T::StaticClass())
403 Пустое тело функции.
```

<a id="sym-1156816"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 406 · function

```
T * FValueOrBBKey_Object::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

AST · строки 406–409

```
408 Возвращает Cast<T>(GetValue(BehaviorComp))
```

<a id="sym-1156817"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 412 · function

```
T * FValueOrBBKey_Object::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

AST · строки 412–415

```
414 Возвращает Cast<T>(GetValue(BehaviorComp))
```

<a id="sym-1156818"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 418 · function

```
T * FValueOrBBKey_Object::GetValue(const UBlackboardComponent & BlackboardComp) const
```

AST · строки 418–421

```
420 Возвращает Cast<T>(GetValue(BlackboardComp))
```

<a id="sym-1156819"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 424 · function

```
T * FValueOrBBKey_Object::GetValue(const UBlackboardComponent * BlackboardComp) const
```

AST · строки 424–427

```
426 Возвращает Cast<T>(GetValue(BlackboardComp))
```

<a id="sym-1156820"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 429 · prototype

```
UObject * FValueOrBBKey_Object::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159495)

<a id="sym-1156821"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 430 · prototype

```
UObject * FValueOrBBKey_Object::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159496)

<a id="sym-1156822"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 431 · prototype

```
UObject * FValueOrBBKey_Object::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159493)

<a id="sym-1156823"></a>

## FValueOrBBKey_Object::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 432 · prototype

```
UObject * FValueOrBBKey_Object::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159494)

<a id="sym-1156824"></a>

## FValueOrBBKey_Object::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 434 · prototype

```
bool FValueOrBBKey_Object::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159516)

<a id="sym-1156825"></a>

## FValueOrBBKey_Object::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 437 · prototype

```
bool FValueOrBBKey_Object::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159532)

<a id="sym-1156826"></a>

## FValueOrBBKey_Object::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 440 · prototype

```
FString FValueOrBBKey_Object::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159461)

<a id="sym-1156827"></a>

## FValueOrBBKey_Object::operator UObject*

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 443 · function

```
FValueOrBBKey_Object::operator UObject*() const
```

Границы Ctags · строки 443–443

```
443 Возвращает DefaultValue
```

<a id="sym-1156828"></a>

## FValueOrBBKey_Object::SetBaseClass

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 445 · prototype

```
void FValueOrBBKey_Object::SetBaseClass(UClass * NewBaseClass)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159522)

<a id="sym-1156829"></a>

## FValueOrBBKey_Rotator::FValueOrBBKey_Rotator

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 460 · function

```
FValueOrBBKey_Rotator::FValueOrBBKey_Rotator(FRotator Default=FRotator::ZeroRotator)
```

AST · строки 460–461

```
461 Инициализирует — : DefaultValue(MoveTemp(Default))
461 Пустое тело функции.
```

<a id="sym-1156830"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 462 · prototype

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159499)

<a id="sym-1156831"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 463 · prototype

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159500)

<a id="sym-1156832"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 464 · prototype

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159497)

<a id="sym-1156833"></a>

## FValueOrBBKey_Rotator::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 465 · prototype

```
FRotator FValueOrBBKey_Rotator::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159498)

<a id="sym-1156834"></a>

## FValueOrBBKey_Rotator::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 467 · prototype

```
bool FValueOrBBKey_Rotator::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159517)

<a id="sym-1156835"></a>

## FValueOrBBKey_Rotator::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 470 · prototype

```
bool FValueOrBBKey_Rotator::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159533)

<a id="sym-1156836"></a>

## FValueOrBBKey_Rotator::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 473 · prototype

```
FString FValueOrBBKey_Rotator::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159462)

<a id="sym-1156837"></a>

## FValueOrBBKey_Rotator::operator FRotator

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 476 · function

```
FValueOrBBKey_Rotator::operator FRotator() const
```

Границы Ctags · строки 476–476

```
476 Возвращает DefaultValue
```

<a id="sym-1156838"></a>

## FValueOrBBKey_Vector::FValueOrBBKey_Vector

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 488 · function

```
FValueOrBBKey_Vector::FValueOrBBKey_Vector(FVector Default=FVector::ZeroVector)
```

AST · строки 488–489

```
489 Инициализирует — : DefaultValue(MoveTemp(Default))
489 Пустое тело функции.
```

<a id="sym-1156839"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 490 · prototype

```
FVector FValueOrBBKey_Vector::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159507)

<a id="sym-1156840"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 491 · prototype

```
FVector FValueOrBBKey_Vector::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159508)

<a id="sym-1156841"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 492 · prototype

```
FVector FValueOrBBKey_Vector::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159505)

<a id="sym-1156842"></a>

## FValueOrBBKey_Vector::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 493 · prototype

```
FVector FValueOrBBKey_Vector::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159506)

<a id="sym-1156843"></a>

## FValueOrBBKey_Vector::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 495 · prototype

```
bool FValueOrBBKey_Vector::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159519)

<a id="sym-1156844"></a>

## FValueOrBBKey_Vector::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 498 · prototype

```
bool FValueOrBBKey_Vector::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159535)

<a id="sym-1156845"></a>

## FValueOrBBKey_Vector::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 501 · prototype

```
FString FValueOrBBKey_Vector::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159464)

<a id="sym-1156846"></a>

## FValueOrBBKey_Vector::operator FVector

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 504 · function

```
FValueOrBBKey_Vector::operator FVector() const
```

Границы Ctags · строки 504–504

```
504 Возвращает DefaultValue
```

<a id="sym-1156847"></a>

## FValueOrBBKey_Struct::FValueOrBBKey_Struct

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 518 · function

```
FValueOrBBKey_Struct::FValueOrBBKey_Struct(const T & Value)
```

AST · строки 518–521

```
520 Вызывает DefaultValue.InitializeAs<T>(Value)
```

<a id="sym-1156848"></a>

## FValueOrBBKey_Struct::FValueOrBBKey_Struct

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 522 · prototype

```
FValueOrBBKey_Struct::FValueOrBBKey_Struct()
```

Явное объявление · строки 522–522

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1156849"></a>

## FValueOrBBKey_Struct::IsCompatibleType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 525 · prototype

```
bool FValueOrBBKey_Struct::IsCompatibleType(const UBlackboardKeyType * KeyType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159534)

<a id="sym-1156850"></a>

## FValueOrBBKey_Struct::ToString

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 528 · prototype

```
FString FValueOrBBKey_Struct::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159463)

<a id="sym-1156851"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 531 · function

```
const T & FValueOrBBKey_Struct::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

Границы Ctags · строки 531–535

```
533 Вызывает check(DefaultValue.GetScriptStruct() == TBaseStructure<T>::Get())
534 Возвращает GetValue(BehaviorComp).Get<const T>()
```

<a id="sym-1156852"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 538 · function

```
const T & FValueOrBBKey_Struct::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

Границы Ctags · строки 538–542

```
540 Вызывает check(DefaultValue.GetScriptStruct() == TBaseStructure<T>::Get())
541 Возвращает GetValue(BehaviorComp).Get<const T>()
```

<a id="sym-1156853"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 545 · function

```
const T & FValueOrBBKey_Struct::GetValue(const UBlackboardComponent & BlackboardComp) const
```

Границы Ctags · строки 545–549

```
547 Вызывает check(DefaultValue.GetScriptStruct() == TBaseStructure<T>::Get())
548 Возвращает GetValue(BlackboardComp).Get<const T>()
```

<a id="sym-1156854"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 552 · function

```
const T & FValueOrBBKey_Struct::GetValue(const UBlackboardComponent * BlackboardComp) const
```

Границы Ctags · строки 552–556

```
554 Вызывает check(DefaultValue.GetScriptStruct() == TBaseStructure<T>::Get())
555 Возвращает GetValue(BlackboardComp).Get<const T>()
```

<a id="sym-1156855"></a>

## FValueOrBBKey_Struct::SerializeFromMismatchedTag

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 558 · prototype

```
bool FValueOrBBKey_Struct::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159518)

<a id="sym-1156856"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 560 · prototype

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBehaviorTreeComponent & BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159503)

<a id="sym-1156857"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 561 · prototype

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBehaviorTreeComponent * BehaviorComp) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159504)

<a id="sym-1156858"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 562 · prototype

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBlackboardComponent & Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159501)

<a id="sym-1156859"></a>

## FValueOrBBKey_Struct::GetValue

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 563 · prototype

```
FConstStructView FValueOrBBKey_Struct::GetValue(const UBlackboardComponent * Blackboard) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159502)

<a id="sym-1156860"></a>

## FValueOrBBKey_Struct::SetStructType

Source/Runtime/AIModule/Classes/BehaviorTree/ValueOrBBKey.h, строка 565 · prototype

```
void FValueOrBBKey_Struct::SetStructType(UScriptStruct * NewStructType)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159523)

<a id="sym-1156861"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/Blueprint/AIAsyncTaskBlueprintProxy.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOAISimpleDelegate,EPathFollowingResult::Type,MovementResult)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FOAISimpleDelegate,EPathFollowingResult::Type,MovementResult). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1156862"></a>

## UAIAsyncTaskBlueprintProxy::OnMoveCompleted

Source/Runtime/AIModule/Classes/Blueprint/AIAsyncTaskBlueprintProxy.h, строка 29 · prototype

```
void UAIAsyncTaskBlueprintProxy::OnMoveCompleted(FAIRequestID RequestID,EPathFollowingResult::Type MovementResult)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159560)

<a id="sym-1156863"></a>

## UAIAsyncTaskBlueprintProxy::OnNoPath

Source/Runtime/AIModule/Classes/Blueprint/AIAsyncTaskBlueprintProxy.h, строка 31 · prototype

```
void UAIAsyncTaskBlueprintProxy::OnNoPath()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159561)

<a id="sym-1156864"></a>

## UAIAsyncTaskBlueprintProxy::OnAtGoal

Source/Runtime/AIModule/Classes/Blueprint/AIAsyncTaskBlueprintProxy.h, строка 32 · prototype

```
void UAIAsyncTaskBlueprintProxy::OnAtGoal()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159562)

<a id="sym-1156865"></a>

## UAIAsyncTaskBlueprintProxy::BeginDestroy

Source/Runtime/AIModule/Classes/Blueprint/AIAsyncTaskBlueprintProxy.h, строка 35 · prototype

```
void UAIAsyncTaskBlueprintProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159563)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1156866"></a>

## UAIBlueprintHelperLibrary::CreateMoveToProxyObject

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 31 · prototype

```
UAIAsyncTaskBlueprintProxy * UAIBlueprintHelperLibrary::CreateMoveToProxyObject(UObject * WorldContextObject,APawn * Pawn,FVector Destination,AActor * TargetActor=NULL,float AcceptanceRadius=5.f,bool bStopOnOverlap=false)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159565)

<a id="sym-1156867"></a>

## UAIBlueprintHelperLibrary::SendAIMessage

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 34 · prototype

```
void UAIBlueprintHelperLibrary::SendAIMessage(APawn * Target,FName Message,UObject * MessageSource,bool bSuccess=true)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159566)

<a id="sym-1156868"></a>

## UAIBlueprintHelperLibrary::SpawnAIFromClass

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 45 · prototype

```
APawn * UAIBlueprintHelperLibrary::SpawnAIFromClass(UObject * WorldContextObject,TSubclassOf<APawn> PawnClass,UBehaviorTree * BehaviorTree,FVector Location,FRotator Rotation=FRotator::ZeroRotator,bool bNoCollisionFail=false,AActor * Owner=nullptr)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159567)

Комментарий исходника

```
Spawns AI agent of a given class. The PawnClass needs to have AIController 
set for the function to spawn a controller as well.
@param BehaviorTree if set, and the function has successfully spawned 
	and AI controller, this BehaviorTree asset will be assigned to the AI 
	controller, and run.
@param Owner lets you spawn the AI in a sublevel rather than in the 
	persistent level (which is the default behavior).
```

<a id="sym-1156869"></a>

## UAIBlueprintHelperLibrary::GetAIController

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 50 · prototype

```
AAIController * UAIBlueprintHelperLibrary::GetAIController(AActor * ControlledActor)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159568)

Комментарий исходника

```
The way it works exactly is if the actor passed in is a pawn, then the function retrieves 
pawn's controller cast to AIController. Otherwise the function returns actor cast to AIController.
```

<a id="sym-1156870"></a>

## UAIBlueprintHelperLibrary::GetBlackboard

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 53 · prototype

```
UBlackboardComponent * UAIBlueprintHelperLibrary::GetBlackboard(AActor * Target)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159569)

<a id="sym-1156871"></a>

## UAIBlueprintHelperLibrary::LockAIResourcesWithAnimation

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 57 · prototype

```
void UAIBlueprintHelperLibrary::LockAIResourcesWithAnimation(UAnimInstance * AnimInstance,bool bLockMovement,bool LockAILogic)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159570)

Комментарий исходника

```
locks indicated AI resources of animated pawn
```

<a id="sym-1156872"></a>

## UAIBlueprintHelperLibrary::UnlockAIResourcesWithAnimation

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 61 · prototype

```
void UAIBlueprintHelperLibrary::UnlockAIResourcesWithAnimation(UAnimInstance * AnimInstance,bool bUnlockMovement,bool UnlockAILogic)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159571)

Комментарий исходника

```
unlocks indicated AI resources of animated pawn. Will unlock only animation-locked resources
```

<a id="sym-1156873"></a>

## UAIBlueprintHelperLibrary::IsValidAILocation

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 64 · prototype

```
bool UAIBlueprintHelperLibrary::IsValidAILocation(FVector Location)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159572)

<a id="sym-1156874"></a>

## UAIBlueprintHelperLibrary::IsValidAIDirection

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 67 · prototype

```
bool UAIBlueprintHelperLibrary::IsValidAIDirection(FVector DirectionVector)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159573)

<a id="sym-1156875"></a>

## UAIBlueprintHelperLibrary::IsValidAIRotation

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 70 · prototype

```
bool UAIBlueprintHelperLibrary::IsValidAIRotation(FRotator Rotation)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159574)

<a id="sym-1156876"></a>

## UAIBlueprintHelperLibrary::GetCurrentPath

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 77 · prototype

```
UNavigationPath * UAIBlueprintHelperLibrary::GetCurrentPath(AController * Controller)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159575)

Комментарий исходника

```
Returns a NEW UOBJECT that is a COPY of navigation path given controller is currently using. 
The result being a copy means you won't be able to influence agent's pathfollowing 
by manipulating received path.
Please use GetCurrentPathPoints if you only need the array of path points.
```

<a id="sym-1156877"></a>

## UAIBlueprintHelperLibrary::GetCurrentPathPoints

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 81 · prototype

```
const TArray<FVector> UAIBlueprintHelperLibrary::GetCurrentPathPoints(AController * Controller)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159576)

Комментарий исходника

```
Returns an array of navigation path points given controller is currently using.
```

<a id="sym-1156878"></a>

## UAIBlueprintHelperLibrary::GetCurrentPathIndex

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 85 · prototype

```
int32 UAIBlueprintHelperLibrary::GetCurrentPathIndex(const AController * Controller)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159578)

Комментарий исходника

```
Return the path index the given controller is currently at. Returns INDEX_NONE if no path.
```

<a id="sym-1156879"></a>

## UAIBlueprintHelperLibrary::GetNextNavLinkIndex

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 89 · prototype

```
int32 UAIBlueprintHelperLibrary::GetNextNavLinkIndex(const AController * Controller)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159579)

Комментарий исходника

```
Return the path index of the next nav link for the current path of the given controller. Returns INDEX_NONE if no path or no incoming nav link.
```

<a id="sym-1156880"></a>

## UAIBlueprintHelperLibrary::SimpleMoveToActor

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 92 · prototype

```
void UAIBlueprintHelperLibrary::SimpleMoveToActor(AController * Controller,const AActor * Goal)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159581)

<a id="sym-1156881"></a>

## UAIBlueprintHelperLibrary::SimpleMoveToLocation

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 95 · prototype

```
void UAIBlueprintHelperLibrary::SimpleMoveToLocation(AController * Controller,const FVector & Goal)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159582)

<a id="sym-1156882"></a>

## UAIBlueprintHelperLibrary::GetPathComp

Source/Runtime/AIModule/Classes/Blueprint/AIBlueprintHelperLibrary.h, строка 98 · prototype

```
UPathFollowingComponent * UAIBlueprintHelperLibrary::GetPathComp(const AController * Controller)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159577)

<a id="sym-1156883"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 22 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnAIMessage,UBrainComponent *,const FAIMessage &)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAIMessage,UBrainComponent *,const FAIMessage &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1156884"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBrain,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1156885"></a>

## FAIMessage::FAIMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 49 · function

```
FAIMessage::FAIMessage()
```

AST · строки 49–49

```
49 Инициализирует — : MessageName(NAME_None), Sender(nullptr), RequestID(0), Status(FAIMessage::Success), MessageFlags(0)
49 Пустое тело функции.
```

<a id="sym-1156886"></a>

## FAIMessage::FAIMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 50 · function

```
FAIMessage::FAIMessage(FName InMessage,UObject * InSender)
```

AST · строки 50–50

```
50 Инициализирует — : MessageName(InMessage), Sender(InSender), RequestID(0), Status(FAIMessage::Success), MessageFlags(0)
50 Пустое тело функции.
```

<a id="sym-1156887"></a>

## FAIMessage::FAIMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 51 · function

```
FAIMessage::FAIMessage(FName InMessage,UObject * InSender,FAIRequestID InID,EStatus InStatus)
```

AST · строки 51–51

```
51 Инициализирует — : MessageName(InMessage), Sender(InSender), RequestID(InID), Status(InStatus), MessageFlags(0)
51 Пустое тело функции.
```

<a id="sym-1156888"></a>

## FAIMessage::FAIMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 52 · function

```
FAIMessage::FAIMessage(FName InMessage,UObject * InSender,FAIRequestID InID,bool bSuccess)
```

AST · строки 52–52

```
52 Инициализирует — : MessageName(InMessage), Sender(InSender), RequestID(InID), Status(bSuccess ? Success : Failure), MessageFlags(0)
52 Пустое тело функции.
```

<a id="sym-1156889"></a>

## FAIMessage::FAIMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 53 · function

```
FAIMessage::FAIMessage(FName InMessage,UObject * InSender,EStatus InStatus)
```

AST · строки 53–53

```
53 Инициализирует — : MessageName(InMessage), Sender(InSender), RequestID(0), Status(InStatus), MessageFlags(0)
53 Пустое тело функции.
```

<a id="sym-1156890"></a>

## FAIMessage::FAIMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 54 · function

```
FAIMessage::FAIMessage(FName InMessage,UObject * InSender,bool bSuccess)
```

AST · строки 54–54

```
54 Инициализирует — : MessageName(InMessage), Sender(InSender), RequestID(0), Status(bSuccess ? Success : Failure), MessageFlags(0)
54 Пустое тело функции.
```

<a id="sym-1156891"></a>

## FAIMessage::SetFlags

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 56 · function

```
void FAIMessage::SetFlags(uint8 Flags)
```

Выполняет присваивание MessageFlags из Flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 56–56

```
56 Записывает в MessageFlags значение Flags
```

<a id="sym-1156892"></a>

## FAIMessage::SetFlag

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 57 · function

```
void FAIMessage::SetFlag(uint8 Flag)
```

AST · строки 57–57

```
57 Обновляет MessageFlags операцией |= с Flag
```

<a id="sym-1156893"></a>

## FAIMessage::ClearFlag

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 58 · function

```
void FAIMessage::ClearFlag(uint8 Flag)
```

AST · строки 58–58

```
58 Обновляет MessageFlags операцией &= с ~Flag
```

<a id="sym-1156894"></a>

## FAIMessage::HasFlag

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 59 · function

```
bool FAIMessage::HasFlag(uint8 Flag) const
```

AST · строки 59–59

```
59 Возвращает (MessageFlags & Flag) != 0
```

<a id="sym-1156895"></a>

## FAIMessage::Send

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 61 · prototype

```
void FAIMessage::Send(AController * Controller,const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159586)

<a id="sym-1156896"></a>

## FAIMessage::Send

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 62 · prototype

```
void FAIMessage::Send(APawn * Pawn,const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159587)

<a id="sym-1156897"></a>

## FAIMessage::Send

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 63 · prototype

```
void FAIMessage::Send(UBrainComponent * BrainComp,const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159588)

<a id="sym-1156898"></a>

## FAIMessage::Broadcast

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 65 · prototype

```
void FAIMessage::Broadcast(UObject * WorldContextObject,const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159589)

<a id="sym-1156899"></a>

## FAIMessageObserver::FAIMessageObserver

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 73 · prototype

```
FAIMessageObserver::FAIMessageObserver()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159590)

<a id="sym-1156900"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 75 · prototype

```
FAIMessageObserverHandle FAIMessageObserver::Create(AController * Controller,FName MessageType,FOnAIMessage const & Delegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159591)

<a id="sym-1156901"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 76 · prototype

```
FAIMessageObserverHandle FAIMessageObserver::Create(AController * Controller,FName MessageType,FAIRequestID MessageID,FOnAIMessage const & Delegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159592)

<a id="sym-1156902"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 78 · prototype

```
FAIMessageObserverHandle FAIMessageObserver::Create(APawn * Pawn,FName MessageType,FOnAIMessage const & Delegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159593)

<a id="sym-1156903"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 79 · prototype

```
FAIMessageObserverHandle FAIMessageObserver::Create(APawn * Pawn,FName MessageType,FAIRequestID MessageID,FOnAIMessage const & Delegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159594)

<a id="sym-1156904"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 81 · prototype

```
FAIMessageObserverHandle FAIMessageObserver::Create(UBrainComponent * BrainComp,FName MessageType,FOnAIMessage const & Delegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159595)

<a id="sym-1156905"></a>

## FAIMessageObserver::Create

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 82 · prototype

```
FAIMessageObserverHandle FAIMessageObserver::Create(UBrainComponent * BrainComp,FName MessageType,FAIRequestID MessageID,FOnAIMessage const & Delegate)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159596)

<a id="sym-1156906"></a>

## FAIMessageObserver::~FAIMessageObserver

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 84 · prototype

```
FAIMessageObserver::~FAIMessageObserver()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159597)

<a id="sym-1156907"></a>

## FAIMessageObserver::OnMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 86 · prototype

```
void FAIMessageObserver::OnMessage(const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159600)

<a id="sym-1156908"></a>

## FAIMessageObserver::DescribeObservedMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 87 · prototype

```
FString FAIMessageObserver::DescribeObservedMessage() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159601)

<a id="sym-1156909"></a>

## FAIMessageObserver::GetObservedMessageType

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 89 · function

```
FName FAIMessageObserver::GetObservedMessageType() const
```

AST · строки 89–89

```
89 Возвращает MessageType
```

<a id="sym-1156910"></a>

## FAIMessageObserver::GetObservedMessageID

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 90 · function

```
FAIRequestID FAIMessageObserver::GetObservedMessageID() const
```

AST · строки 90–90

```
90 Возвращает MessageID
```

<a id="sym-1156911"></a>

## FAIMessageObserver::IsObservingMessageID

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 91 · function

```
bool FAIMessageObserver::IsObservingMessageID() const
```

AST · строки 91–91

```
91 Возвращает bFilterByID
```

<a id="sym-1156912"></a>

## FAIMessageObserver::Register

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 95 · prototype

```
void FAIMessageObserver::Register(UBrainComponent * OwnerComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159598)

<a id="sym-1156913"></a>

## FAIMessageObserver::Unregister

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 96 · prototype

```
void FAIMessageObserver::Unregister()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159599)

<a id="sym-1156914"></a>

## FAIMessageObserver::FAIMessageObserver

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 112 · prototype

```
FAIMessageObserver::FAIMessageObserver(const FAIMessageObserver &)
```

Комментарий исходника

```
Non-copyable
```

<a id="sym-1156915"></a>

## FAIMessageObserver::operator =

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 113 · prototype

```
FAIMessageObserver & FAIMessageObserver::operator =(const FAIMessageObserver &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1156916"></a>

## UBrainComponent::GetDebugInfoString

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 134 · function

```
FString UBrainComponent::GetDebugInfoString() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает TEXT("")
```

<a id="sym-1156917"></a>

## UBrainComponent::RequestLogicRestartOnUnlock

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 139 · prototype

```
void UBrainComponent::RequestLogicRestartOnUnlock()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159613)

Комментарий исходника

```
To be called in case we want to restart AI logic while it's still being locked.
On subsequent ResumeLogic instead RestartLogic will be called. 
@note this call does nothing if logic is not locked at the moment of call
```

<a id="sym-1156918"></a>

## UBrainComponent::StartLogic

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 143 · prototype

```
void UBrainComponent::StartLogic()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159615)

Комментарий исходника

```
Starts brain logic. If brain is already running, will not do anything.
```

<a id="sym-1156919"></a>

## UBrainComponent::RestartLogic

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 147 · prototype

```
void UBrainComponent::RestartLogic()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159616)

Комментарий исходника

```
Restarts currently running or previously ran brain logic.
```

<a id="sym-1156920"></a>

## UBrainComponent::StopLogic

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 151 · prototype

```
void UBrainComponent::StopLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159617)

Комментарий исходника

```
Stops currently running brain logic.
```

<a id="sym-1156921"></a>

## UBrainComponent::Cleanup

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 154 · function

```
void UBrainComponent::Cleanup()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1156922"></a>

## UBrainComponent::PauseLogic

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 157 · function

```
void UBrainComponent::PauseLogic(const FString & Reason)
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1156923"></a>

## UBrainComponent::ResumeLogic

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 163 · prototype

```
EAILogicResuming::Type UBrainComponent::ResumeLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159614)

Комментарий исходника

```
Resumes paused brain logic.
 MUST be called by child implementations!
@return indicates whether child class' ResumeLogic should be called (true) or has it been 
handled in a different way and no other actions are required (false)
```

<a id="sym-1156924"></a>

## UBrainComponent::IsRunning

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 167 · prototype

```
bool UBrainComponent::IsRunning() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159618)

<a id="sym-1156925"></a>

## UBrainComponent::IsPaused

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 170 · prototype

```
bool UBrainComponent::IsPaused() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159619)

<a id="sym-1156926"></a>

## UBrainComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 173 · prototype

```
void UBrainComponent::DescribeSelfToVisLog(struct FVisualLogEntry * Snapshot) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159603)

<a id="sym-1156927"></a>

## UBrainComponent::LockResource

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 177 · prototype

```
void UBrainComponent::LockResource(EAIRequestPriority::Type LockSource)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159604)

Комментарий исходника

```
IAIResourceInterface begin
```

<a id="sym-1156928"></a>

## UBrainComponent::ClearResourceLock

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 178 · prototype

```
void UBrainComponent::ClearResourceLock(EAIRequestPriority::Type LockSource)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159605)

<a id="sym-1156929"></a>

## UBrainComponent::ForceUnlockResource

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 179 · prototype

```
void UBrainComponent::ForceUnlockResource()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159606)

<a id="sym-1156930"></a>

## UBrainComponent::IsResourceLocked

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 180 · prototype

```
bool UBrainComponent::IsResourceLocked() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159607)

<a id="sym-1156931"></a>

## UBrainComponent::HandleMessage

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 183 · prototype

```
void UBrainComponent::HandleMessage(const FAIMessage & Message)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159612)

<a id="sym-1156932"></a>

## UBrainComponent::InitializeComponent

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 186 · prototype

```
void UBrainComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159609)

Комментарий исходника

```
BEGIN UActorComponent overrides
```

<a id="sym-1156933"></a>

## UBrainComponent::TickComponent

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 187 · prototype

```
void UBrainComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159610)

<a id="sym-1156934"></a>

## UBrainComponent::OnRegister

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 188 · prototype

```
void UBrainComponent::OnRegister()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159608)

<a id="sym-1156935"></a>

## UBrainComponent::CacheBlackboardComponent

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 192 · prototype

```
void UBrainComponent::CacheBlackboardComponent(UBlackboardComponent * BBComp)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159611)

Комментарий исходника

```
caches BlackboardComponent's pointer to be used with this brain component
```

<a id="sym-1156936"></a>

## UBrainComponent::GetBlackboardComponent

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 195 · prototype

```
UBlackboardComponent * UBrainComponent::GetBlackboardComponent()
```

[Разбор связанной реализации](symbols-1157.md#sym-1156939)

Комментарий исходника

```
@return blackboard used with this component
```

<a id="sym-1156937"></a>

## UBrainComponent::GetBlackboardComponent

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 198 · prototype

```
const UBlackboardComponent * UBrainComponent::GetBlackboardComponent() const
```

[Разбор связанной реализации](symbols-1157.md#sym-1156940)

Комментарий исходника

```
@return blackboard used with this component
```

<a id="sym-1156938"></a>

## UBrainComponent::GetAIOwner

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 200 · function

```
AAIController * UBrainComponent::GetAIOwner() const
```

AST · строки 200–200

```
200 Возвращает AIOwner
```

<a id="sym-1156939"></a>

## UBrainComponent::GetBlackboardComponent

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 227 · function

```
UBlackboardComponent * UBrainComponent::GetBlackboardComponent()
```

AST · строки 227–230

```
229 Возвращает BlackboardComp
```

<a id="sym-1156940"></a>

## UBrainComponent::GetBlackboardComponent

Source/Runtime/AIModule/Classes/BrainComponent.h, строка 232 · function

```
const UBlackboardComponent * UBrainComponent::GetBlackboardComponent() const
```

AST · строки 232–235

```
234 Возвращает BlackboardComp
```

<a id="sym-1156941"></a>

## FAIDataProviderValue::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 27 · prototype

```
FAIDataProviderValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1156942"></a>

## FAIDataProviderValue::ValueToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 43 · prototype

```
FString FAIDataProviderValue::ValueToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159624)

Комментарий исходника

```
describe default data
```

<a id="sym-1156943"></a>

## FAIDataProviderValue::ToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 44 · prototype

```
FString FAIDataProviderValue::ToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159623)

<a id="sym-1156944"></a>

## FAIDataProviderValue::IsMatchingType

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 47 · prototype

```
bool FAIDataProviderValue::IsMatchingType(FProperty * PropType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159620)

Комментарий исходника

```
filter for provider's properties
```

<a id="sym-1156945"></a>

## FAIDataProviderValue::GetMatchingProperties

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 50 · prototype

```
void FAIDataProviderValue::GetMatchingProperties(TArray<FName> & MatchingProperties) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159621)

Комментарий исходника

```
find all properties of provider that are matching filter
```

<a id="sym-1156946"></a>

## FAIDataProviderValue::GetRawValuePtr

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 54 · function

```
T * FAIDataProviderValue::GetRawValuePtr() const
```

AST · строки 54–57

```
56 Возвращает CachedProperty ? CachedProperty->ContainerPtrToValuePtr<T>(DataBinding) : nullptr
```

<a id="sym-1156947"></a>

## FAIDataProviderValue::BindData

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 60 · prototype

```
void FAIDataProviderValue::BindData(const UObject * Owner,int32 RequestId) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159622)

Комментарий исходника

```
bind data in provider and cache property for faster access
```

<a id="sym-1156948"></a>

## FAIDataProviderValue::IsDynamic

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 62 · function

```
bool FAIDataProviderValue::IsDynamic() const
```

Результат определяет оператор != для левого операнда DataBinding и правого операнда nullptr.

AST · строки 62–62

```
62 Возвращает DataBinding != nullptr
```

<a id="sym-1156949"></a>

## FAIDataProviderValue::FAIDataProviderValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 64 · function

```
FAIDataProviderValue::FAIDataProviderValue()
```

AST · строки 64–68

```
64 Инициализирует — : CachedProperty(nullptr), DataBinding(nullptr)
67 Пустое тело функции.
```

<a id="sym-1156950"></a>

## FAIDataProviderValue::~FAIDataProviderValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 70 · prototype

```
FAIDataProviderValue::~FAIDataProviderValue()
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1156951"></a>

## FAIDataProviderTypedValue::FAIDataProviderTypedValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 78 · function

```
GENERATED_USTRUCT_BODY () FAIDataProviderTypedValue::FAIDataProviderTypedValue()
```

AST · строки 78–81

```
79 Инициализирует — : PropertyType_DEPRECATED(nullptr) , PropertyType(nullptr)
81 Пустое тело функции.
```

<a id="sym-1156952"></a>

## FAIDataProviderTypedValue::IsMatchingType

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 89 · prototype

```
bool FAIDataProviderTypedValue::IsMatchingType(FProperty * PropType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159625)

Комментарий исходника

```
filter for provider's properties
```

<a id="sym-1156953"></a>

## FAIDataProviderTypedValue::Serialize

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 92 · prototype

```
bool FAIDataProviderTypedValue::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159626)

Комментарий исходника

```
Implementing Serialize to convert UClass to FFieldClass
```

<a id="sym-1156954"></a>

## FAIDataProviderStructValue::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 107 · prototype

```
FAIDataProviderStructValue::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1156955"></a>

## FAIDataProviderStructValue::IsMatchingType

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 112 · prototype

```
bool FAIDataProviderStructValue::IsMatchingType(FProperty * PropType) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159627)

<a id="sym-1156956"></a>

## FAIDataProviderIntValue::FAIDataProviderIntValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 119 · prototype

```
GENERATED_USTRUCT_BODY () FAIDataProviderIntValue::FAIDataProviderIntValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1156957"></a>

## FAIDataProviderIntValue::GetValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 124 · prototype

```
int32 FAIDataProviderIntValue::GetValue() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159629)

<a id="sym-1156958"></a>

## FAIDataProviderIntValue::ValueToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 125 · prototype

```
FString FAIDataProviderIntValue::ValueToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159630)

<a id="sym-1156959"></a>

## FAIDataProviderFloatValue::FAIDataProviderFloatValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 132 · prototype

```
GENERATED_USTRUCT_BODY () FAIDataProviderFloatValue::FAIDataProviderFloatValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1156960"></a>

## FAIDataProviderFloatValue::GetValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 137 · prototype

```
float FAIDataProviderFloatValue::GetValue() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159632)

<a id="sym-1156961"></a>

## FAIDataProviderFloatValue::ValueToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 138 · prototype

```
FString FAIDataProviderFloatValue::ValueToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159633)

<a id="sym-1156962"></a>

## FAIDataProviderBoolValue::FAIDataProviderBoolValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 145 · prototype

```
GENERATED_USTRUCT_BODY () FAIDataProviderBoolValue::FAIDataProviderBoolValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1156963"></a>

## FAIDataProviderBoolValue::GetValue

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 150 · prototype

```
bool FAIDataProviderBoolValue::GetValue() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159635)

<a id="sym-1156964"></a>

## FAIDataProviderBoolValue::ValueToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 151 · prototype

```
FString FAIDataProviderBoolValue::ValueToString() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159636)

<a id="sym-1156965"></a>

## UAIDataProvider::BindData

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 159 · prototype

```
void UAIDataProvider::BindData(const UObject & Owner,int32 RequestId)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159638)

<a id="sym-1156966"></a>

## UAIDataProvider::ToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider.h, строка 160 · prototype

```
FString UAIDataProvider::ToString(FName PropName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159639)

<a id="sym-1156967"></a>

## UAIDataProvider_QueryParams::BindData

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider_QueryParams.h, строка 24 · prototype

```
void UAIDataProvider_QueryParams::BindData(const UObject & Owner,int32 RequestId)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159640)

<a id="sym-1156968"></a>

## UAIDataProvider_QueryParams::ToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider_QueryParams.h, строка 25 · prototype

```
FString UAIDataProvider_QueryParams::ToString(FName PropName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159641)

<a id="sym-1156969"></a>

## UAIDataProvider_Random::UAIDataProvider_Random

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider_Random.h, строка 24 · prototype

```
UAIDataProvider_Random::UAIDataProvider_Random(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159642)

<a id="sym-1156970"></a>

## UAIDataProvider_Random::BindData

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider_Random.h, строка 26 · prototype

```
void UAIDataProvider_Random::BindData(const UObject & Owner,int32 RequestId)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159643)

<a id="sym-1156971"></a>

## UAIDataProvider_Random::ToString

Source/Runtime/AIModule/Classes/DataProviders/AIDataProvider_Random.h, строка 27 · prototype

```
FString UAIDataProvider_Random::ToString(FName PropName) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159644)

<a id="sym-1156972"></a>

## ADetourCrowdAIController::ADetourCrowdAIController

Source/Runtime/AIModule/Classes/DetourCrowdAIController.h, строка 18 · prototype

```
UE_API ADetourCrowdAIController::ADetourCrowdAIController(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159645)

<a id="sym-1156973"></a>

## UEnvQueryContext_BlueprintBase::GetWorld

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.h, строка 31 · prototype

```
UWorld * UEnvQueryContext_BlueprintBase::GetWorld() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159650)

Комментарий исходника

```
We need to implement GetWorld() so that blueprint functions which use a hidden WorldContextObject* will work properly.
```

<a id="sym-1156974"></a>

## UEnvQueryContext_BlueprintBase::ProvideContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.h, строка 33 · prototype

```
void UEnvQueryContext_BlueprintBase::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159648)

<a id="sym-1156975"></a>

## UEnvQueryContext_BlueprintBase::ProvideSingleActor

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.h, строка 36 · prototype

```
void UEnvQueryContext_BlueprintBase::ProvideSingleActor(UObject * QuerierObject,AActor * QuerierActor,AActor * & ResultingActor) const
```

Явное объявление · строки 36–36

```
36 Объявляет событие UEnvQueryContext_BlueprintBase::ProvideSingleActor для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156976"></a>

## UEnvQueryContext_BlueprintBase::ProvideSingleLocation

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.h, строка 39 · prototype

```
void UEnvQueryContext_BlueprintBase::ProvideSingleLocation(UObject * QuerierObject,AActor * QuerierActor,FVector & ResultingLocation) const
```

Явное объявление · строки 39–39

```
39 Объявляет событие UEnvQueryContext_BlueprintBase::ProvideSingleLocation для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156977"></a>

## UEnvQueryContext_BlueprintBase::ProvideActorsSet

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.h, строка 42 · prototype

```
void UEnvQueryContext_BlueprintBase::ProvideActorsSet(UObject * QuerierObject,AActor * QuerierActor,TArray<AActor * > & ResultingActorsSet) const
```

Явное объявление · строки 42–42

```
42 Объявляет событие UEnvQueryContext_BlueprintBase::ProvideActorsSet для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156978"></a>

## UEnvQueryContext_BlueprintBase::ProvideLocationsSet

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_BlueprintBase.h, строка 45 · prototype

```
void UEnvQueryContext_BlueprintBase::ProvideLocationsSet(UObject * QuerierObject,AActor * QuerierActor,TArray<FVector> & ResultingLocationSet) const
```

Явное объявление · строки 45–45

```
45 Объявляет событие UEnvQueryContext_BlueprintBase::ProvideLocationsSet для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1156979"></a>

## UEnvQueryContext_NavigationData::ProvideContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_NavigationData.h, строка 20 · prototype

```
void UEnvQueryContext_NavigationData::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159653)

Комментарий исходника

```
Return the NavigationData setup in NavAgentProperties
```

<a id="sym-1156980"></a>

## UEnvQueryContext_Querier::ProvideContext

Source/Runtime/AIModule/Classes/EnvironmentQuery/Contexts/EnvQueryContext_Querier.h, строка 18 · prototype

```
void UEnvQueryContext_Querier::ProvideContext(FEnvQueryInstance & QueryInstance,FEnvQueryContextData & ContextData) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159655)

<a id="sym-1156981"></a>

## IEQSQueryResultSourceInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSQueryResultSourceInterface.h, строка 18 · function

```
IEQSQueryResultSourceInterface::GENERATED_IINTERFACE_BODY() const
```

Границы Ctags · строки 18–20

```
20 Возвращает NULL
```

<a id="sym-1156982"></a>

## IEQSQueryResultSourceInterface::GetQueryInstance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSQueryResultSourceInterface.h, строка 21 · function

```
const struct FEnvQueryInstance * IEQSQueryResultSourceInterface::GetQueryInstance() const
```

AST · строки 21–21

```
21 Возвращает NULL
```

<a id="sym-1156983"></a>

## IEQSQueryResultSourceInterface::GetShouldDebugDrawLabels

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSQueryResultSourceInterface.h, строка 24 · function

```
bool IEQSQueryResultSourceInterface::GetShouldDebugDrawLabels() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-1156984"></a>

## IEQSQueryResultSourceInterface::GetShouldDrawFailedItems

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSQueryResultSourceInterface.h, строка 25 · function

```
bool IEQSQueryResultSourceInterface::GetShouldDrawFailedItems() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-1156985"></a>

## IEQSQueryResultSourceInterface::GetHighlightRangePct

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSQueryResultSourceInterface.h, строка 26 · function

```
float IEQSQueryResultSourceInterface::GetHighlightRangePct() const
```

AST · строки 26–26

```
26 Возвращает 1.0f
```

<a id="sym-1156986"></a>

## FEQSSceneProxy::GetTypeHash

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 21 · prototype

```
SIZE_T FEQSSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159657)

<a id="sym-1156987"></a>

## FEQSSceneProxy::FEQSSceneProxy

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 23 · prototype

```
FEQSSceneProxy::FEQSSceneProxy(const UPrimitiveComponent & InComponent,const FString & ViewFlagName=TEXT ("DebugAI"),const TArray<FSphere> & Spheres=TArray<FSphere> (),const TArray<FText3d> & Texts=TArray<FText3d> ())
```

[Разбор связанной реализации](symbols-1160.md#sym-1159658)

<a id="sym-1156988"></a>

## FEQSSceneProxy::GetViewRelevance

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 25 · prototype

```
FPrimitiveViewRelevance FEQSSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159663)

<a id="sym-1156989"></a>

## FEQSSceneProxy::CollectEQSData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 28 · prototype

```
void FEQSSceneProxy::CollectEQSData(const UPrimitiveComponent * InComponent,const IEQSQueryResultSourceInterface * QueryDataSource,TArray<FSphere> & Spheres,TArray<FText3d> & Texts,TArray<EQSDebug::FDebugHelper> & DebugItems)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159659)

<a id="sym-1156990"></a>

## FEQSSceneProxy::CollectEQSData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 29 · prototype

```
void FEQSSceneProxy::CollectEQSData(const FEnvQueryResult * ResultItems,const FEnvQueryInstance * QueryInstance,float HighlightRangePct,bool ShouldDrawFailedItems,TArray<FSphere> & Spheres,TArray<FText3d> & Texts,TArray<EQSDebug::FDebugHelper> & DebugItems)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159660)

<a id="sym-1156991"></a>

## FEQSSceneProxy::SafeIsActorSelected

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 40 · prototype

```
bool FEQSSceneProxy::SafeIsActorSelected() const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159662)

<a id="sym-1156992"></a>

## FEQSRenderingDebugDrawDelegateHelper::FEQSRenderingDebugDrawDelegateHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 49 · function

```
FEQSRenderingDebugDrawDelegateHelper::FEQSRenderingDebugDrawDelegateHelper()
```

AST · строки 49–54

```
50 Инициализирует — : ActorOwner(nullptr) , QueryDataSource(nullptr) , bDrawOnlyWhenSelected(false)
53 Пустое тело функции.
```

<a id="sym-1156993"></a>

## FEQSRenderingDebugDrawDelegateHelper::SetupFromProxy

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 56 · function

```
void FEQSRenderingDebugDrawDelegateHelper::SetupFromProxy(const FEQSSceneProxy * InSceneProxy)
```

AST · строки 56–61

```
58 Записывает в ActorOwner значение InSceneProxy->ActorOwner
59 Записывает в QueryDataSource значение InSceneProxy->QueryDataSource
60 Записывает в bDrawOnlyWhenSelected значение InSceneProxy->bDrawOnlyWhenSelected
```

<a id="sym-1156994"></a>

## FEQSRenderingDebugDrawDelegateHelper::Reset

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 63 · function

```
void FEQSRenderingDebugDrawDelegateHelper::Reset()
```

Передаёт управление ResetTexts без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает ResetTexts()
```

<a id="sym-1156995"></a>

## FEQSRenderingDebugDrawDelegateHelper::DrawDebugLabels

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 69 · prototype

```
void FEQSRenderingDebugDrawDelegateHelper::DrawDebugLabels(UCanvas * Canvas,APlayerController *)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159661)

<a id="sym-1156996"></a>

## UEQSRenderingComponent::ClearStoredDebugData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 87 · prototype

```
void UEQSRenderingComponent::ClearStoredDebugData()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159666)

<a id="sym-1156997"></a>

## UEQSRenderingComponent::StoreDebugData

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 89 · prototype

```
void UEQSRenderingComponent::StoreDebugData(const EQSDebug::FQueryData & DebugData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159667)

<a id="sym-1156998"></a>

## UEQSRenderingComponent::CalcBounds

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 93 · prototype

```
FBoxSphereBounds UEQSRenderingComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-1160.md#sym-1159668)

<a id="sym-1156999"></a>

## UEQSRenderingComponent::CreateDebugSceneProxy

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 96 · prototype

```
FDebugRenderSceneProxy * UEQSRenderingComponent::CreateDebugSceneProxy()
```

[Разбор связанной реализации](symbols-1160.md#sym-1159665)

<a id="sym-1157000"></a>

## UEQSRenderingComponent::GetDebugDrawDelegateHelper

Source/Runtime/AIModule/Classes/EnvironmentQuery/EQSRenderingComponent.h, строка 97 · function

```
FDebugDrawDelegateHelper & UEQSRenderingComponent::GetDebugDrawDelegateHelper()
```

Границы Ctags · строки 97–97

```
97 Возвращает EQSRenderingDebugDrawDelegateHelper
```

