# Записи 753001–754000

[По модулям](README.md) · [Предыдущий том](symbols-0753.md) · [Следующий том](symbols-0755.md)

<a id="sym-753001"></a>

## FStateTreeExecutionContext::FStateSelectionResult::FStateSelectionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 891 · function

```
FStateTreeExecutionContext::FStateSelectionResult::FStateSelectionResult(TConstArrayView<FStateTreeExecutionFrame> InFrames)
```

AST · строки 891–895

```
893 Записывает в SelectedFrames значение InFrames
894 Вызывает FramesStateSelectionEvents.SetNum(SelectedFrames.Num())
```

<a id="sym-753002"></a>

## FStateTreeExecutionContext::FStateSelectionResult::IsFull

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 897 · function

```
bool FStateTreeExecutionContext::FStateSelectionResult::IsFull() const
```

AST · строки 897–900

```
899 Возвращает SelectedFrames.Num() == MaxExecutionFrames
```

<a id="sym-753003"></a>

## FStateTreeExecutionContext::FStateSelectionResult::PushFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 902 · function

```
void FStateTreeExecutionContext::FStateSelectionResult::PushFrame(FStateTreeExecutionFrame Frame)
```

AST · строки 902–906

```
904 Вызывает SelectedFrames.Add(Frame)
905 Вызывает FramesStateSelectionEvents.AddDefaulted()
```

<a id="sym-753004"></a>

## FStateTreeExecutionContext::FStateSelectionResult::PopFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 908 · function

```
void FStateTreeExecutionContext::FStateSelectionResult::PopFrame()
```

AST · строки 908–912

```
910 Вызывает SelectedFrames.Pop()
911 Вызывает FramesStateSelectionEvents.Pop()
```

<a id="sym-753005"></a>

## FStateTreeExecutionContext::FStateSelectionResult::ContainsFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 914 · function

```
bool FStateTreeExecutionContext::FStateSelectionResult::ContainsFrames() const
```

AST · строки 914–917

```
916 Возвращает !SelectedFrames.IsEmpty()
```

<a id="sym-753006"></a>

## FStateTreeExecutionContext::FStateSelectionResult::FramesNum

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 919 · function

```
int32 FStateTreeExecutionContext::FStateSelectionResult::FramesNum() const
```

Возвращает результат SelectedFrames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 919–922

```
921 Возвращает SelectedFrames.Num()
```

<a id="sym-753007"></a>

## FStateTreeExecutionContext::FStateSelectionResult::GetSelectedFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 924 · function

```
TArrayView<FStateTreeExecutionFrame> FStateTreeExecutionContext::FStateSelectionResult::GetSelectedFrames()
```

AST · строки 924–927

```
926 Возвращает SelectedFrames
```

<a id="sym-753008"></a>

## FStateTreeExecutionContext::FStateSelectionResult::GetSelectedFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 929 · function

```
TConstArrayView<FStateTreeExecutionFrame> FStateTreeExecutionContext::FStateSelectionResult::GetSelectedFrames() const
```

AST · строки 929–932

```
931 Возвращает SelectedFrames
```

<a id="sym-753009"></a>

## FStateTreeExecutionContext::FStateSelectionResult::GetFramesStateSelectionEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 934 · function

```
TArrayView<FStateTreeFrameStateSelectionEvents> FStateTreeExecutionContext::FStateSelectionResult::GetFramesStateSelectionEvents()
```

AST · строки 934–937

```
936 Возвращает FramesStateSelectionEvents
```

<a id="sym-753010"></a>

## FStateTreeExecutionContext::GetInstanceDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 955 · prototype

```
UE_API FString FStateTreeExecutionContext::GetInstanceDescription() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751824)

Комментарий исходника

```
@return Prefix that will be used by STATETREE_LOG and STATETREE_CLOG, Owner name by default.
```

<a id="sym-753011"></a>

## FStateTreeExecutionContext::BeginDelayedTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 958 · function

```
void FStateTreeExecutionContext::BeginDelayedTransition(const FStateTreeTransitionDelayedState & DelayedState)
```

Границы Ctags · строки 958–958

```
958 Пустое тело функции.
```

<a id="sym-753012"></a>

## FStateTreeExecutionContext::UpdateInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 961 · prototype

```
UE_API void FStateTreeExecutionContext::UpdateInstanceData(TConstArrayView<FStateTreeExecutionFrame> CurrentActiveFrames,TArrayView<FStateTreeExecutionFrame> NextActiveFrames)
```

[Разбор связанной реализации](symbols-0752.md#sym-751705)

<a id="sym-753013"></a>

## FStateTreeExecutionContext::UpdateInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 964 · prototype

```
UE_API void FStateTreeExecutionContext::UpdateInstanceData(const TSharedPtr<FSelectStateResult> & SelectStateResult)
```

[Разбор связанной реализации](symbols-0752.md#sym-751706)

Комментарий исходника

```
Allocate the instance data. Fixup the TemporarySelectedFrame with the correct data.
```

<a id="sym-753014"></a>

## FStateTreeExecutionContext::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 967 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::EnterState(FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751742)

<a id="sym-753015"></a>

## FStateTreeExecutionContext::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 975 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::EnterState(const TSharedPtr<FSelectStateResult> & SelectStateResult,const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751743)

Комментарий исходника

```
Handles logic for entering State. EnterState is called on new active Evaluators and Tasks that are part of the re-planned tree.
Re-planned tree is from the transition target up to the leaf state. States that are parent to the transition target state
and still active after the transition will remain intact.
@return run status returned by the tasks.
```

<a id="sym-753016"></a>

## FStateTreeExecutionContext::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 978 · prototype

```
UE_API void FStateTreeExecutionContext::ExitState(const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751744)

<a id="sym-753017"></a>

## FStateTreeExecutionContext::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 985 · prototype

```
UE_API void FStateTreeExecutionContext::ExitState(const TSharedPtr<const FSelectStateResult> & SelectStateResult,const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751745)

Комментарий исходника

```
Handles logic for exiting State. ExitState is called on current active Evaluators and Tasks that are part of the re-planned tree.
Re-planned tree is from the transition target up to the leaf state. States that are parent to the transition target state
and still active after the transition will remain intact.
```

<a id="sym-753018"></a>

## FStateTreeExecutionContext::RemoveAllDelegateListeners

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 990 · prototype

```
UE_API void FStateTreeExecutionContext::RemoveAllDelegateListeners()
```

[Разбор связанной реализации](symbols-0752.md#sym-751747)

Комментарий исходника

```
Removes all delegate listeners.
```

<a id="sym-753019"></a>

## FStateTreeExecutionContext::StateCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 995 · prototype

```
UE_API void FStateTreeExecutionContext::StateCompleted()
```

[Разбор связанной реализации](symbols-0752.md#sym-751748)

Комментарий исходника

```
Handles logic for signaling State completed. StateCompleted is called on current active Evaluators and Tasks in reverse order (from leaf to root).
```

<a id="sym-753020"></a>

## FStateTreeExecutionContext::TickGlobalEvaluatorsForFrameInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 999 · prototype

```
void FStateTreeExecutionContext::TickGlobalEvaluatorsForFrameInternal(float DeltaTime,const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & Frame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751751)

<a id="sym-753021"></a>

## FStateTreeExecutionContext::TickGlobalEvaluatorsForFrameOnActiveInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1006 · prototype

```
UE_API void FStateTreeExecutionContext::TickGlobalEvaluatorsForFrameOnActiveInstances(float DeltaTime,const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & Frame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751749)

Комментарий исходника

```
Stop the frame's evaluators.
Should be used only on active node instances, assumes valid data handles and does not consider temporary node instances.
```

<a id="sym-753022"></a>

## FStateTreeExecutionContext::TickGlobalEvaluatorsForFrameWithValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1012 · prototype

```
UE_API void FStateTreeExecutionContext::TickGlobalEvaluatorsForFrameWithValidation(float DeltaTime,const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & Frame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751750)

Комментарий исходника

```
Tick the frame's evaluators.
This version validates the data handles and looks up temporary instances.
```

<a id="sym-753023"></a>

## FStateTreeExecutionContext::TickEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1017 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::TickEvaluatorsAndGlobalTasks(float DeltaTime,bool bTickGlobalTasks=true)
```

[Разбор связанной реализации](symbols-0752.md#sym-751752)

Комментарий исходника

```
Tick evaluators and global tasks by delta time.
```

<a id="sym-753024"></a>

## FStateTreeExecutionContext::TickEvaluatorsAndGlobalTasksForFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1022 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::TickEvaluatorsAndGlobalTasksForFrame(float DeltaTime,bool bTickGlobalTasks,int32 FrameIndex,const FStateTreeExecutionFrame * CurrentParentFrame,const TNotNull<FStateTreeExecutionFrame * > CurrentFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751753)

Комментарий исходника

```
Tick the frame's evaluators and the frame's tasks.
```

<a id="sym-753025"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedStateSelection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1025 · prototype

```
UE_API TSharedPtr<FSelectStateResult> FStateTreeExecutionContext::GetCurrentlyProcessedStateSelection() const
```

Комментарий исходника

```
@return in progress transition or the latest requested transition.
```

<a id="sym-753026"></a>

## FStateTreeExecutionContext::MoveGlobalTemporariesToInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1029 · prototype

```
void FStateTreeExecutionContext::MoveGlobalTemporariesToInstances(FStateTreeExecutionFrame & Frame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751755)

Комментарий исходника

```
Move the temporary data for each evaluators and tasks to instance data.
```

<a id="sym-753027"></a>

## FStateTreeExecutionContext::StartGlobalsForFrameInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1032 · prototype

```
EStateTreeRunStatus FStateTreeExecutionContext::StartGlobalsForFrameInternal(const FStateTreeExecutionFrame * ParentFrame,FStateTreeExecutionFrame & Frame,FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751758)

<a id="sym-753028"></a>

## FStateTreeExecutionContext::StartGlobalsForFrameOnActiveInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1039 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::StartGlobalsForFrameOnActiveInstances(const FStateTreeExecutionFrame * ParentFrame,FStateTreeExecutionFrame & Frame,FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751756)

Комментарий исходника

```
Start the frame's evaluators and the frame's tasks.
Should be used only on active node instances, assumes valid data handles and does not consider temporary node instances.
```

<a id="sym-753029"></a>

## FStateTreeExecutionContext::StartGlobalsForFrameWithValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1045 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::StartGlobalsForFrameWithValidation(const FStateTreeExecutionFrame * ParentFrame,FStateTreeExecutionFrame & Frame,FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751757)

Комментарий исходника

```
Start the frame's evaluators and the frame's tasks.
This version validates the data handles and looks up temporary instances.
```

<a id="sym-753030"></a>

## FStateTreeExecutionContext::StartEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1048 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::StartEvaluatorsAndGlobalTasks(FStateTreeIndex16 & OutLastInitializedTaskIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751759)

<a id="sym-753031"></a>

## FStateTreeExecutionContext::StartEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1054 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::StartEvaluatorsAndGlobalTasks()
```

[Разбор связанной реализации](symbols-0752.md#sym-751760)

Комментарий исходника

```
Starts active global evaluators and global tasks.
@return run status returned by the global tasks.
```

<a id="sym-753032"></a>

## FStateTreeExecutionContext::StopGlobalsForFrameInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1058 · prototype

```
void FStateTreeExecutionContext::StopGlobalsForFrameInternal(const FStateTreeExecutionFrame * ParentFrame,FStateTreeExecutionFrame & Frame,const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751766)

<a id="sym-753033"></a>

## FStateTreeExecutionContext::StopGlobalsForFrameOnActiveInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1065 · prototype

```
UE_API void FStateTreeExecutionContext::StopGlobalsForFrameOnActiveInstances(const FStateTreeExecutionFrame * ParentFrame,FStateTreeExecutionFrame & Frame,const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751764)

Комментарий исходника

```
Stop the frame's evaluators and the frame's tasks.
Should be used only on active node instances, assumes valid data handles and does not consider temporary node instances.
```

<a id="sym-753034"></a>

## FStateTreeExecutionContext::StopGlobalsForFrameWithValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1071 · prototype

```
UE_API void FStateTreeExecutionContext::StopGlobalsForFrameWithValidation(const FStateTreeExecutionFrame * ParentFrame,FStateTreeExecutionFrame & Frame,const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751765)

Комментарий исходника

```
Stop the frame's evaluators and the frame's tasks.
This version validates the data handles and looks up temporary instances.
```

<a id="sym-753035"></a>

## FStateTreeExecutionContext::StopEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1074 · prototype

```
UE_API void FStateTreeExecutionContext::StopEvaluatorsAndGlobalTasks(const EStateTreeRunStatus CompletionStatus,const FStateTreeIndex16 LastInitializedTaskIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751762)

<a id="sym-753036"></a>

## FStateTreeExecutionContext::StopEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1079 · prototype

```
UE_API void FStateTreeExecutionContext::StopEvaluatorsAndGlobalTasks(const EStateTreeRunStatus CompletionStatus)
```

[Разбор связанной реализации](symbols-0752.md#sym-751763)

Комментарий исходника

```
Stops active global evaluators and active global tasks.
```

<a id="sym-753037"></a>

## FStateTreeExecutionContext::CallStopOnEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1082 · prototype

```
UE_API void FStateTreeExecutionContext::CallStopOnEvaluatorsAndGlobalTasks(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & Frame,const FStateTreeTransitionResult & Transition,const FStateTreeIndex16 LastInitializedTaskIndex=FStateTreeIndex16 ())
```

[Разбор связанной реализации](symbols-0752.md#sym-751767)

<a id="sym-753038"></a>

## FStateTreeExecutionContext::StartTemporaryEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1085 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::StartTemporaryEvaluatorsAndGlobalTasks(const FStateTreeExecutionFrame * CurrentParentFrame,FStateTreeExecutionFrame & CurrentFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751761)

Комментарий исходника

```
Starts temporary instances of global evaluators and tasks for a given frame.
```

<a id="sym-753039"></a>

## FStateTreeExecutionContext::StartTemporaryEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1088 · function

```
EStateTreeRunStatus FStateTreeExecutionContext::StartTemporaryEvaluatorsAndGlobalTasks(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame)
```

AST · строки 1088–1091

```
1090 Возвращает StartTemporaryEvaluatorsAndGlobalTasks(CurrentParentFrame, const_cast<FStateTreeExecutionFrame&>(CurrentFrame))
```

<a id="sym-753040"></a>

## FStateTreeExecutionContext::StopTemporaryEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1094 · prototype

```
UE_API void FStateTreeExecutionContext::StopTemporaryEvaluatorsAndGlobalTasks(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751768)

<a id="sym-753041"></a>

## FStateTreeExecutionContext::StopTemporaryEvaluatorsAndGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1097 · prototype

```
UE_API void FStateTreeExecutionContext::StopTemporaryEvaluatorsAndGlobalTasks(const FStateTreeExecutionFrame * CurrentParentFrame,FStateTreeExecutionFrame & CurrentFrame,EStateTreeRunStatus StartResult)
```

[Разбор связанной реализации](symbols-0752.md#sym-751769)

Комментарий исходника

```
Stops temporary frame's evaluators and frame's tasks for the provided frame.
```

<a id="sym-753042"></a>

## FStateTreeExecutionContext::TickTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1103 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::TickTasks(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751770)

Комментарий исходника

```
Ticks tasks of all active states starting from current state by delta time.
@return Run status returned by the tasks.
```

<a id="sym-753043"></a>

## FStateTreeExecutionContext::FTickTaskArguments::FTickTaskArguments

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1111 · prototype

```
FStateTreeExecutionContext::FTickTaskArguments::FTickTaskArguments()
```

Явное объявление · строки 1111–1111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753044"></a>

## FStateTreeExecutionContext::TickTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1124 · prototype

```
UE_API FTickTaskResult FStateTreeExecutionContext::TickTasks(const FTickTaskArguments & Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751771)

Комментарий исходника

```
Ticks tasks and updates the bindings for a specific state or frame.
```

<a id="sym-753045"></a>

## FStateTreeExecutionContext::TickPrelude

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1127 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::TickPrelude()
```

[Разбор связанной реализации](symbols-0752.md#sym-751680)

Комментарий исходника

```
Common functionality shared by the tick methods.
```

<a id="sym-753046"></a>

## FStateTreeExecutionContext::TickPostlude

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1128 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::TickPostlude()
```

[Разбор связанной реализации](symbols-0752.md#sym-751681)

<a id="sym-753047"></a>

## FStateTreeExecutionContext::TickUpdateTasksInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1131 · prototype

```
UE_API void FStateTreeExecutionContext::TickUpdateTasksInternal(float DeltaTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751685)

Комментарий исходника

```
Handles task ticking part of the tick.
```

<a id="sym-753048"></a>

## FStateTreeExecutionContext::TickTriggerTransitionsInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1134 · prototype

```
UE_API void FStateTreeExecutionContext::TickTriggerTransitionsInternal()
```

[Разбор связанной реализации](symbols-0752.md#sym-751688)

Комментарий исходника

```
Handles transition triggering part of the tick.
```

<a id="sym-753049"></a>

## FStateTreeExecutionContext::BroadcastTaskCompletionDispatchers

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1137 · prototype

```
void FStateTreeExecutionContext::BroadcastTaskCompletionDispatchers(TNotNull<const UStateTree * > StateTree,int32 NodeIndex,UE::StateTree::ETaskCompletionStatus TaskStatus)
```

[Разбор связанной реализации](symbols-0752.md#sym-751692)

Комментарий исходника

```
Broadcasts task completion dispatchers when a task completes.
```

<a id="sym-753050"></a>

## FStateTreeExecutionContext::BeginApplyTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1140 · prototype

```
UE_API void FStateTreeExecutionContext::BeginApplyTransition(const FStateTreeTransitionResult & InTransitionResult)
```

[Разбор связанной реализации](symbols-0752.md#sym-751689)

Комментарий исходника

```
Gives Execution Extension a chance to react.
```

<a id="sym-753051"></a>

## FStateTreeExecutionContext::TestAllConditionsInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1147 · prototype

```
bool FStateTreeExecutionContext::TestAllConditionsInternal(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeStateHandle CurrentStateHandle,const FMemoryRequirement & MemoryRequirement,const int32 ConditionsOffset,const int32 ConditionsNum,EStateTreeUpdatePhase Phase)
```

[Разбор связанной реализации](symbols-0752.md#sym-751775)

<a id="sym-753052"></a>

## FStateTreeExecutionContext::RunAllConditionsInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1156 · prototype

```
void FStateTreeExecutionContext::RunAllConditionsInternal(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FCompactStateTreeState & CurrentState,const FStateTreeTransitionResult & CurrentTransition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751776)

<a id="sym-753053"></a>

## FStateTreeExecutionContext::TestAllConditionsOnActiveInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1164 · prototype

```
UE_API bool FStateTreeExecutionContext::TestAllConditionsOnActiveInstances(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeStateHandle CurrentStateHandle,const FMemoryRequirement & MemoryRequirement,const int32 ConditionsOffset,const int32 ConditionsNum,EStateTreeUpdatePhase Phase)
```

[Разбор связанной реализации](symbols-0752.md#sym-751773)

Комментарий исходника

```
Checks all conditions at given range.
Should be used only on active node instances, assumes valid data handles and does not consider temporary node instances.
@return True if all conditions pass.
```

<a id="sym-753054"></a>

## FStateTreeExecutionContext::TestAllConditionsWithValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1171 · prototype

```
UE_API bool FStateTreeExecutionContext::TestAllConditionsWithValidation(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeStateHandle CurrentStateHandle,const FMemoryRequirement & MemoryRequirement,const int32 ConditionsOffset,const int32 ConditionsNum,EStateTreeUpdatePhase Phase)
```

[Разбор связанной реализации](symbols-0752.md#sym-751774)

Комментарий исходника

```
Checks all conditions at given range.
This version validates the data handles and looks up temporary instances.
@return True if all conditions pass.
```

<a id="sym-753055"></a>

## FStateTreeExecutionContext::TestAllConditions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1174 · prototype

```
UE_API bool FStateTreeExecutionContext::TestAllConditions(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const int32 ConditionsOffset,const int32 ConditionsNum)
```

[Разбор связанной реализации](symbols-0752.md#sym-751772)

<a id="sym-753056"></a>

## FStateTreeExecutionContext::EvaluateUtilityWithValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1180 · prototype

```
UE_API float FStateTreeExecutionContext::EvaluateUtilityWithValidation(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeStateHandle StateHandle,const FMemoryRequirement & MemoryRequirement,const int32 ConsiderationsBegin,const int32 ConsiderationsNum,const float StateWeight)
```

[Разбор связанной реализации](symbols-0752.md#sym-751778)

Комментарий исходника

```
Calculate the final score of all considerations at given range.
@return the final score
```

<a id="sym-753057"></a>

## FStateTreeExecutionContext::EvaluateUtility

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1183 · prototype

```
UE_API float FStateTreeExecutionContext::EvaluateUtility(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const int32 ConsiderationsOffset,const int32 ConsiderationsNum,const float StateWeight)
```

[Разбор связанной реализации](symbols-0752.md#sym-751777)

<a id="sym-753058"></a>

## FStateTreeExecutionContext::EvaluatePropertyFunctionsInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1187 · prototype

```
void FStateTreeExecutionContext::EvaluatePropertyFunctionsInternal(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeIndex16 FuncsBegin,uint16 FuncsNum)
```

[Разбор связанной реализации](symbols-0752.md#sym-751781)

<a id="sym-753059"></a>

## FStateTreeExecutionContext::EvaluatePropertyFunctionsOnActiveInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1194 · prototype

```
UE_API void FStateTreeExecutionContext::EvaluatePropertyFunctionsOnActiveInstances(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeIndex16 FuncsBegin,uint16 FuncsNum)
```

[Разбор связанной реализации](symbols-0752.md#sym-751779)

Комментарий исходника

```
Evaluate all function at given range.
Should be used only on active node instances, assumes valid data handles and does not consider temporary node instances.
```

<a id="sym-753060"></a>

## FStateTreeExecutionContext::EvaluatePropertyFunctionsWithValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1200 · prototype

```
UE_API void FStateTreeExecutionContext::EvaluatePropertyFunctionsWithValidation(const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeIndex16 FuncsBegin,uint16 FuncsNum)
```

[Разбор связанной реализации](symbols-0752.md#sym-751780)

Комментарий исходника

```
Evaluate all function at given range.
This version validates the data handles and looks up temporary instances.
```

<a id="sym-753061"></a>

## FStateTreeExecutionContext::RequestTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1203 · prototype

```
UE_API bool FStateTreeExecutionContext::RequestTransition(const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeStateHandle NextState,const EStateTreeTransitionPriority Priority,const FStateTreeSharedEvent * TransitionEvent=nullptr,const EStateTreeSelectionFallback Fallback=EStateTreeSelectionFallback::None)
```

[Разбор связанной реализации](symbols-0752.md#sym-751783)

<a id="sym-753062"></a>

## FStateTreeExecutionContext::SetupNextTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1212 · prototype

```
UE_API void FStateTreeExecutionContext::SetupNextTransition(const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeStateHandle NextState,const EStateTreeTransitionPriority Priority)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5519](symbols-0752.md#sym-751784)

<a id="sym-753063"></a>

## FStateTreeExecutionContext::RequestTransitionInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1224 · prototype

```
UE_API bool FStateTreeExecutionContext::RequestTransitionInternal(const FStateTreeExecutionFrame & SourceFrame,UE::StateTree::FActiveStateID SourceStateID,UE::StateTree::ExecutionContext::FStateHandleContext TargetState,const FTransitionArguments & Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751784)

Комментарий исходника

```
Requests transition to a specified state.
```

<a id="sym-753064"></a>

## FStateTreeExecutionContext::SetupNextTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1230 · prototype

```
UE_API void FStateTreeExecutionContext::SetupNextTransition(const FStateTreeExecutionFrame & SourceFrame,UE::StateTree::FActiveStateID SourceStateID,UE::StateTree::ExecutionContext::FStateHandleContext TargetState,const FTransitionArguments & Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751786)

Комментарий исходника

```
Sets up NextTransition based on the provided parameters and the current execution status.
```

<a id="sym-753065"></a>

## FStateTreeExecutionContext::SetupNextTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1236 · prototype

```
UE_API void FStateTreeExecutionContext::SetupNextTransition(const FStateTreeExecutionFrame & SourceFrame,UE::StateTree::FActiveStateID SourceStateID,UE::StateTree::ExecutionContext::FStateHandleContext TargetState,const FTransitionArguments & Args,FStateTreeTransitionResult & OutTransitionResult)
```

[Разбор связанной реализации](symbols-0752.md#sym-751787)

Комментарий исходника

```
Sets up NextTransition based on the provided parameters and the current execution status.
```

<a id="sym-753066"></a>

## FStateTreeExecutionContext::TriggerTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1252 · prototype

```
UE_API bool FStateTreeExecutionContext::TriggerTransitions(const FTriggerTransitionsInternalArgs Args=FTriggerTransitionsInternalArgs ())
```

[Разбор связанной реализации](symbols-0752.md#sym-751788)

<a id="sym-753067"></a>

## FStateTreeExecutionContext::MakeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1256 · prototype

```
UE_API TOptional<FStateTreeTransitionResult> FStateTreeExecutionContext::MakeTransitionResult(const FRecordedStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751795)

Комментарий исходника

```
Create a new transition result from a recorded transition result. It will fail if the recorded transition is malformed.
```

<a id="sym-753068"></a>

## FStateTreeExecutionContext::MakeRecordedTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1260 · prototype

```
UE_API FRecordedStateTreeTransitionResult FStateTreeExecutionContext::MakeRecordedTransitionResult(const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751797)

Комментарий исходника

```
Create a new recorded transition from a transition result.
```

<a id="sym-753069"></a>

## FStateTreeExecutionContext::MakeRecordedTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1263 · prototype

```
UE_API FRecordedStateTreeTransitionResult FStateTreeExecutionContext::MakeRecordedTransitionResult(const TSharedRef<FSelectStateResult> & Args,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751798)

Комментарий исходника

```
Create a new recorded transition from a select state result.
```

<a id="sym-753070"></a>

## FStateTreeExecutionContext::IsFinishedTaskValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1268 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API bool FStateTreeExecutionContext::IsFinishedTaskValid(const UE::StateTree::FFinishedTask & Task) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751702)

Комментарий исходника

```
Confirms that the frame and state ID are valid and the task index is correct.
```

<a id="sym-753071"></a>

## FStateTreeExecutionContext::UpdateCompletedStateList

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1277 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void FStateTreeExecutionContext::UpdateCompletedStateList(bool bMarkTaskProcessed)
```

Комментарий исходника

```
Removes stale entries and fills the completed states list.
The tree can be in a different state from when a finished task was added to the pending list and the finished task may not be valid.
@param bMarkTaskProcessed when true, marks the tasks as processed. When false, only used the already marked tasks.
```

<a id="sym-753072"></a>

## FStateTreeExecutionContext::UpdateCompletedStateList

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1280 · prototype

```
UE_API void FStateTreeExecutionContext::UpdateCompletedStateList()
```

[Разбор связанной реализации](symbols-0752.md#sym-751703)

<a id="sym-753073"></a>

## FStateTreeExecutionContext::MarkStateCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1285 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API void FStateTreeExecutionContext::MarkStateCompleted(UE::StateTree::FFinishedTask & FinisedTask)
```

[Разбор связанной реализации](symbols-0752.md#sym-751704)

Комментарий исходника

```
Adds the state to the completed list from a finished task.
```

<a id="sym-753074"></a>

## FStateTreeExecutionContext::GetGlobalTasksCompletedStatesStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1290 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API EStateTreeRunStatus FStateTreeExecutionContext::GetGlobalTasksCompletedStatesStatus() const
```

Комментарий исходника

```
In the list of completed states, returns the run status when it's completed by a global task.
```

<a id="sym-753075"></a>

## FStateTreeExecutionContext::ForceTransitionInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1293 · prototype

```
UE_API bool FStateTreeExecutionContext::ForceTransitionInternal(const TArrayView<const UE::StateTree::ExecutionContext::FStateHandleContext> States,const TSharedRef<FSelectStateResult> & OutSelectionResult)
```

[Разбор связанной реализации](symbols-0752.md#sym-751719)

Комментарий исходника

```
Forces transition to a state. It will skip all conditions.
```

<a id="sym-753076"></a>

## FStateTreeExecutionContext::SelectState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1297 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API bool FStateTreeExecutionContext::SelectState(const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeStateHandle NextState,FStateSelectionResult & OutSelectionResult,const FStateTreeSharedEvent * TransitionEvent=nullptr,const EStateTreeSelectionFallback Fallback=EStateTreeSelectionFallback::None)
```

[Разбор связанной реализации](symbols-0752.md#sym-751799)

<a id="sym-753077"></a>

## FStateTreeExecutionContext::SelectState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1336 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectState(const FSelectStateArguments & SelectStateArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult)
```

[Разбор связанной реализации](symbols-0752.md#sym-751800)

Комментарий исходника

```
Starting at the specified state, walking towards the leaf states.
@param SelectStateArgs the arguments for SelectState.
@param OutSelectionResult the result of the selection.
@return True if succeeded to select new active states.
```

<a id="sym-753078"></a>

## FStateTreeExecutionContext::SelectStateInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1340 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API bool FStateTreeExecutionContext::SelectStateInternal(const FStateTreeExecutionFrame * CurrentParentFrame,FStateTreeExecutionFrame & CurrentFrame,const FStateTreeExecutionFrame * CurrentFrameInActiveFrames,TConstArrayView<FStateTreeStateHandle> PathToNextState,FStateSelectionResult & OutSelectionResult,const FStateTreeSharedEvent * TransitionEvent=nullptr)
```

[Разбор связанной реализации](symbols-0752.md#sym-751801)

<a id="sym-753079"></a>

## FStateTreeExecutionContext::SelectStateInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1352 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult)
```

[Разбор связанной реализации](symbols-0752.md#sym-751802)

Комментарий исходника

```
Used internally to do the recursive part of the SelectState().
```

<a id="sym-753080"></a>

## FStateTreeExecutionContext::SelectStateFromSourceInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1358 · prototype

```
UE_API TOptional<bool> FStateTreeExecutionContext::SelectStateFromSourceInternal(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,const FStateTreeExecutionFrame & NextFrame,const FCompactStateTreeState & NextState,FStateTreeStateHandle NextStateHandle,bool bNewFrameCreated)
```

[Разбор связанной реализации](symbols-0752.md#sym-751808)

Комментарий исходника

```
Used internally to select state until we reach the transition source or the transition target.
```

<a id="sym-753081"></a>

## FStateTreeExecutionContext::SelectStateInternal_Linked

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1367 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal_Linked(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,TNotNull<const UStateTree * > NextStateTree,const FCompactStateTreeState & NextState,bool bShouldCreateNewState)
```

[Разбор связанной реализации](symbols-0752.md#sym-751812)

<a id="sym-753082"></a>

## FStateTreeExecutionContext::SelectStateInternal_LinkedAsset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1376 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal_LinkedAsset(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,TNotNull<const UStateTree * > NextStateTree,const FCompactStateTreeState & NextState,const UStateTree * NextLinkedStateAsset,bool bShouldCreateNewState)
```

[Разбор связанной реализации](symbols-0752.md#sym-751813)

<a id="sym-753083"></a>

## FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenInOrder

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1385 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenInOrder(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,TNotNull<const UStateTree * > NextStateTree,const FCompactStateTreeState & TargetState,const FStateTreeStateHandle TargetStateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751814)

<a id="sym-753084"></a>

## FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenAtRandom

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1393 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenAtRandom(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,TNotNull<const UStateTree * > NextStateTree,const FCompactStateTreeState & TargetState,const FStateTreeStateHandle TargetStateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751815)

<a id="sym-753085"></a>

## FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenWithHighestUtility

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1401 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenWithHighestUtility(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,TNotNull<const UStateTree * > NextStateTree,const FCompactStateTreeState & TargetState,const FStateTreeStateHandle TargetStateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751816)

<a id="sym-753086"></a>

## FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenAtRandomWeightedByUtility

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1409 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal_TrySelectChildrenAtRandomWeightedByUtility(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,TNotNull<const UStateTree * > NextStateTree,const FCompactStateTreeState & TargetState,const FStateTreeStateHandle TargetStateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751817)

<a id="sym-753087"></a>

## FStateTreeExecutionContext::SelectStateInternal_TryFollowTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1417 · prototype

```
UE_API bool FStateTreeExecutionContext::SelectStateInternal_TryFollowTransitions(const FSelectStateArguments & Args,const FSelectStateInternalArguments & InternalArgs,const TSharedRef<FSelectStateResult> & OutSelectionResult,TNotNull<const UStateTree * > NextStateTree,const FCompactStateTreeState & TargetState,const FStateTreeStateHandle TargetStateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751818)

<a id="sym-753088"></a>

## FStateTreeExecutionContext::GetExecState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1426 · function

```
FStateTreeExecutionState & FStateTreeExecutionContext::GetExecState()
```

Возвращает результат Storage.GetMutableExecutionState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1426–1429

```
1428 Возвращает Storage.GetMutableExecutionState()
```

<a id="sym-753089"></a>

## FStateTreeExecutionContext::GetExecState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1432 · function

```
const FStateTreeExecutionState & FStateTreeExecutionContext::GetExecState() const
```

Возвращает результат Storage.GetExecutionState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1432–1435

```
1434 Возвращает Storage.GetExecutionState()
```

<a id="sym-753090"></a>

## FStateTreeExecutionContext::SetUpdatePhaseInExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1438 · prototype

```
UE_API void FStateTreeExecutionContext::SetUpdatePhaseInExecutionState(FStateTreeExecutionState & ExecutionState,EStateTreeUpdatePhase UpdatePhase) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751677)

Комментарий исходника

```
Updates the update phase of the statetree execution state.
```

<a id="sym-753091"></a>

## FStateTreeExecutionContext::GetStateStatusString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1441 · prototype

```
UE_API FString FStateTreeExecutionContext::GetStateStatusString(const FStateTreeExecutionState & ExecState) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751823)

Комментарий исходника

```
@return String describing state status for logging and debug.
```

<a id="sym-753092"></a>

## FStateTreeExecutionContext::GetSafeStateName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1444 · prototype

```
UE_API FString FStateTreeExecutionContext::GetSafeStateName(const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeStateHandle State) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751820)

Комментарий исходника

```
@return String describing state name for logging and debug.
```

<a id="sym-753093"></a>

## FStateTreeExecutionContext::GetSafeStateName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1447 · prototype

```
UE_API FString FStateTreeExecutionContext::GetSafeStateName(const UStateTree * StateTree,const FStateTreeStateHandle State) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751821)

Комментарий исходника

```
@return String describing state name for logging and debug.
```

<a id="sym-753094"></a>

## FStateTreeExecutionContext::DebugGetStatePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1450 · prototype

```
UE_API FString FStateTreeExecutionContext::DebugGetStatePath(TConstArrayView<FStateTreeExecutionFrame> ActiveFrames,const FStateTreeExecutionFrame * CurrentFrame=nullptr,const int32 ActiveStateIndex=INDEX_NONE) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751822)

Комментарий исходника

```
@return String describing full path of an activate state for logging and debug.
```

<a id="sym-753095"></a>

## FStateTreeExecutionContext::DebugGetEventsAsString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1453 · prototype

```
UE_API FString FStateTreeExecutionContext::DebugGetEventsAsString() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751782)

Комментарий исходника

```
@return String describing all events that are currently being processed  for logging and debug.
```

<a id="sym-753096"></a>

## FStateTreeExecutionContext::MoveTemporaryToInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1459 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::MoveTemporaryToInstance(const FStateTreeExecutionFrame & Frame,const FStateTreeIndex16 NodeIndex,const FStateTreeDataHandle Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751710)

Комментарий исходника

```
Move the data from the temporary buffer to the allocated instance data relative to given frame.
@return instanced data of the specified handle relative to given frame.
```

<a id="sym-753097"></a>

## FStateTreeExecutionContext::GetDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1462 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::GetDataView(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751713)

Комментарий исходника

```
@return data view of the specified handle relative to given frame.
```

<a id="sym-753098"></a>

## FStateTreeExecutionContext::GetDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1463 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::GetDataView(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FPropertyBindingCopyInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-0752.md#sym-751715)

Комментарий исходника

```
@return data view of the specified handle relative to given frame.
```

<a id="sym-753099"></a>

## FStateTreeExecutionContext::GetExecutionRuntimeDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1466 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::GetExecutionRuntimeDataView() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751716)

Комментарий исходника

```
@return data view for the execution runtime view of the current node and frame.
```

<a id="sym-753100"></a>

## FStateTreeExecutionContext::IsHandleSourceValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1469 · prototype

```
UE_API bool FStateTreeExecutionContext::IsHandleSourceValid(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle Handle) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751723)

Комментарий исходника

```
@return true if handle source is valid cified handle relative to given frame.
```

<a id="sym-753101"></a>

## FStateTreeExecutionContext::IsHandleSourceValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1470 · prototype

```
UE_API bool FStateTreeExecutionContext::IsHandleSourceValid(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FPropertyBindingCopyInfo & CopyInfo) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751724)

Комментарий исходника

```
@return true if handle source is valid cified handle relative to given frame.
```

<a id="sym-753102"></a>

## FStateTreeExecutionContext::GetDataViewOrTemporary

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1473 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::GetDataViewOrTemporary(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751725)

Комментарий исходника

```
@return data view of the specified handle relative to the given frame, or tries to find a matching temporary instance.
```

<a id="sym-753103"></a>

## FStateTreeExecutionContext::GetDataViewOrTemporary

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1474 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::GetDataViewOrTemporary(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FPropertyBindingCopyInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-0752.md#sym-751726)

Комментарий исходника

```
@return data view of the specified handle relative to the given frame, or tries to find a matching temporary instance.
```

<a id="sym-753104"></a>

## FStateTreeExecutionContext::GetTemporaryDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1477 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::GetTemporaryDataView(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751727)

Комментарий исходника

```
@return data view of the specified handle from temporary instance.
```

<a id="sym-753105"></a>

## FStateTreeExecutionContext::AddTemporaryInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1483 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::AddTemporaryInstance(const FStateTreeExecutionFrame & Frame,const FStateTreeIndex16 OwnerNodeIndex,const FStateTreeDataHandle DataHandle,FConstStructView NewInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751728)

Комментарий исходника

```
Adds a temporary instance that can be located using frame and data handle later.
@returns view to the newly added instance. If NewInstanceData is Object wrapper, the new object is returned.
```

<a id="sym-753106"></a>

## FStateTreeExecutionContext::CopyAllBindingsOnActiveInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1493 · prototype

```
UE_API void FStateTreeExecutionContext::CopyAllBindingsOnActiveInstances(ECopyBindings CopyType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751731)

Комментарий исходника

```
Copy the binding on all valid active instances.
```

<a id="sym-753107"></a>

## FStateTreeExecutionContext::CopyBatchInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1497 · prototype

```
bool FStateTreeExecutionContext::CopyBatchInternal(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataView TargetView,const FStateTreeIndex16 BindingsBatch)
```

[Разбор связанной реализации](symbols-0752.md#sym-751734)

<a id="sym-753108"></a>

## FStateTreeExecutionContext::CopyBatchOnActiveInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1504 · prototype

```
UE_API bool FStateTreeExecutionContext::CopyBatchOnActiveInstances(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataView TargetView,const FStateTreeIndex16 BindingsBatch)
```

[Разбор связанной реализации](symbols-0752.md#sym-751732)

Комментарий исходника

```
Copies a batch of properties to the data in TargetView.
Should be used only on active node instances, assumes valid data handles and does not consider temporary node instances.
```

<a id="sym-753109"></a>

## FStateTreeExecutionContext::CopyBatchWithValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1507 · prototype

```
UE_API bool FStateTreeExecutionContext::CopyBatchWithValidation(const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataView TargetView,const FStateTreeIndex16 BindingsBatch)
```

[Разбор связанной реализации](symbols-0752.md#sym-751733)

Комментарий исходника

```
Copies a batch of properties to the data in TargetView. This version validates the data handles and looks up temporary instances.
```

<a id="sym-753110"></a>

## FStateTreeExecutionContext::CollectActiveExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1513 · prototype

```
UE_API bool FStateTreeExecutionContext::CollectActiveExternalData()
```

[Разбор связанной реализации](symbols-0752.md#sym-751735)

Комментарий исходника

```
Collects external data for all StateTrees in active frames.
@returns true if all external data are set successfully.
```

<a id="sym-753111"></a>

## FStateTreeExecutionContext::CollectActiveExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1519 · prototype

```
UE_API bool FStateTreeExecutionContext::CollectActiveExternalData(const TArrayView<FStateTreeExecutionFrame> Frames)
```

[Разбор связанной реализации](symbols-0752.md#sym-751736)

Комментарий исходника

```
Collects external data for all StateTrees in active frames.
@returns true if all external data are set successfully.
```

<a id="sym-753112"></a>

## FStateTreeExecutionContext::CollectExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1525 · prototype

```
UE_API FStateTreeIndex16 FStateTreeExecutionContext::CollectExternalData(const UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751737)

Комментарий исходника

```
Collects external data for specific State Tree asset. If the data is already collected, cached index is returned.
@returns index in ContextAndExternalDataViews for the first external data.
```

<a id="sym-753113"></a>

## FStateTreeExecutionContext::SetGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1532 · prototype

```
UE_API bool FStateTreeExecutionContext::SetGlobalParameters(FConstStructView Parameters)
```

[Разбор связанной реализации](symbols-0752.md#sym-751738)

Комментарий исходника

```
Stores copy of provided parameters as State Tree global parameters.
@param Parameters parameters to copy
@returns true if successfully set the parameters
```

<a id="sym-753114"></a>

## FStateTreeExecutionContext::SetGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1535 · prototype

```
UE_API bool FStateTreeExecutionContext::SetGlobalParameters(const FInstancedPropertyBag & Parameters)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1510](symbols-0752.md#sym-751678)

<a id="sym-753115"></a>

## FStateTreeExecutionContext::CaptureNewStateEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1539 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FStateTreeExecutionContext::CaptureNewStateEvents(TConstArrayView<FStateTreeExecutionFrame> PrevFrames,TConstArrayView<FStateTreeExecutionFrame> NewFrames,TArrayView<FStateTreeFrameStateSelectionEvents> FramesStateSelectionEvents)
```

[Разбор связанной реализации](symbols-0752.md#sym-751739)

<a id="sym-753116"></a>

## FStateTreeExecutionContext::CaptureNewStateEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1545 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API void FStateTreeExecutionContext::CaptureNewStateEvents(const TSharedRef<const FSelectStateResult> & Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751740)

Комментарий исходника

```
Captures StateTree events used during the state selection.
```

<a id="sym-753117"></a>

## FStateTreeExecutionContext::MakeWeakTaskRefInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1550 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FStateTreeWeakTaskRef FStateTreeExecutionContext::MakeWeakTaskRefInternal() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751673)

<a id="sym-753118"></a>

## FStateTreeExecutionContext::PushEvaluationScopeInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1595 · prototype

```
UE_API void FStateTreeExecutionContext::PushEvaluationScopeInstanceContainer(UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer & Container,const FStateTreeExecutionFrame & Frame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751729)

<a id="sym-753119"></a>

## FStateTreeExecutionContext::PopEvaluationScopeInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1596 · prototype

```
UE_API void FStateTreeExecutionContext::PopEvaluationScopeInstanceContainer(UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer & Container)
```

[Разбор связанной реализации](symbols-0752.md#sym-751730)

<a id="sym-753120"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::FCurrentlyProcessedFrameScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1631 · prototype

```
FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::FCurrentlyProcessedFrameScope(FStateTreeExecutionContext & InContext,const FStateTreeExecutionFrame * CurrentParentFrame,const FStateTreeExecutionFrame & CurrentFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751649)

<a id="sym-753121"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::FCurrentlyProcessedFrameScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1632 · prototype

```
FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::FCurrentlyProcessedFrameScope(const FCurrentlyProcessedFrameScope &)
```

Явное объявление · строки 1632–1632

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-753122"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1633 · prototype

```
FCurrentlyProcessedFrameScope & FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::operator =(const FCurrentlyProcessedFrameScope &)
```

Явное объявление · строки 1633–1633

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-753123"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::~FCurrentlyProcessedFrameScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1634 · prototype

```
FStateTreeExecutionContext::FCurrentlyProcessedFrameScope::~FCurrentlyProcessedFrameScope()
```

[Разбор связанной реализации](symbols-0752.md#sym-751650)

<a id="sym-753124"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedStateScope::FCurrentlyProcessedStateScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1658 · function

```
FStateTreeExecutionContext::FCurrentlyProcessedStateScope::FCurrentlyProcessedStateScope(FStateTreeExecutionContext & InContext,const FStateTreeStateHandle State)
```

AST · строки 1658–1663

```
1659 Инициализирует — : Context(InContext)
1661 Записывает в SavedState значение Context.CurrentlyProcessedState
1662 Записывает в Context.CurrentlyProcessedState значение State
```

<a id="sym-753125"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedStateScope::FCurrentlyProcessedStateScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1664 · prototype

```
FStateTreeExecutionContext::FCurrentlyProcessedStateScope::FCurrentlyProcessedStateScope(const FCurrentlyProcessedStateScope &)
```

Явное объявление · строки 1664–1664

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-753126"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedStateScope::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1665 · prototype

```
FCurrentlyProcessedStateScope & FStateTreeExecutionContext::FCurrentlyProcessedStateScope::operator =(const FCurrentlyProcessedStateScope &)
```

Явное объявление · строки 1665–1665

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-753127"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedStateScope::~FCurrentlyProcessedStateScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1666 · function

```
FStateTreeExecutionContext::FCurrentlyProcessedStateScope::~FCurrentlyProcessedStateScope()
```

Выполняет присваивание Context.CurrentlyProcessedState из SavedState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1666–1669

```
1668 Записывает в Context.CurrentlyProcessedState значение SavedState
```

<a id="sym-753128"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedTransitionEventScope::FCurrentlyProcessedTransitionEventScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1682 · function

```
FStateTreeExecutionContext::FCurrentlyProcessedTransitionEventScope::FCurrentlyProcessedTransitionEventScope(FStateTreeExecutionContext & InContext,const FStateTreeEvent * Event)
```

AST · строки 1682–1687

```
1683 Инициализирует — : Context(InContext)
1685 Вызывает check(Context.CurrentlyProcessedTransitionEvent == nullptr)
1686 Записывает в Context.CurrentlyProcessedTransitionEvent значение Event
```

<a id="sym-753129"></a>

## FStateTreeExecutionContext::FCurrentlyProcessedTransitionEventScope::~FCurrentlyProcessedTransitionEventScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1689 · function

```
FStateTreeExecutionContext::FCurrentlyProcessedTransitionEventScope::~FCurrentlyProcessedTransitionEventScope()
```

Выполняет присваивание Context.CurrentlyProcessedTransitionEvent из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1689–1692

```
1691 Записывает в Context.CurrentlyProcessedTransitionEvent значение nullptr
```

<a id="sym-753130"></a>

## FStateTreeExecutionContext::FCurrentFrameStateSelectionEventsScope::FCurrentFrameStateSelectionEventsScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1717 · function

```
FStateTreeExecutionContext::FCurrentFrameStateSelectionEventsScope::FCurrentFrameStateSelectionEventsScope(FStateTreeExecutionContext & InContext,FStateTreeFrameStateSelectionEvents & InCurrentlyProcessedStateSelectionEvents)
```

AST · строки 1717–1722

```
1718 Инициализирует — : Context(InContext)
1720 Записывает в SavedStateSelectionEvents значение Context.CurrentlyProcessedStateSelectionEvents
1721 Записывает в Context.CurrentlyProcessedStateSelectionEvents значение &InCurrentlyProcessedStateSelectionEvents
```

<a id="sym-753131"></a>

## FStateTreeExecutionContext::FCurrentFrameStateSelectionEventsScope::~FCurrentFrameStateSelectionEventsScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1724 · function

```
FStateTreeExecutionContext::FCurrentFrameStateSelectionEventsScope::~FCurrentFrameStateSelectionEventsScope()
```

Выполняет присваивание Context.CurrentlyProcessedStateSelectionEvents из SavedStateSelectionEvents. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1724–1727

```
1726 Записывает в Context.CurrentlyProcessedStateSelectionEvents значение SavedStateSelectionEvents
```

<a id="sym-753132"></a>

## FStateTreeExecutionContext::FAllowDirectTransitionsScope::FAllowDirectTransitionsScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1742 · function

```
FStateTreeExecutionContext::FAllowDirectTransitionsScope::FAllowDirectTransitionsScope(FStateTreeExecutionContext & InContext)
```

AST · строки 1742–1747

```
1743 Инициализирует — : Context(InContext)
1745 Записывает в bSavedAllowDirectTransitions значение Context.bAllowDirectTransitions
1746 Записывает в Context.bAllowDirectTransitions значение true
```

<a id="sym-753133"></a>

## FStateTreeExecutionContext::FAllowDirectTransitionsScope::~FAllowDirectTransitionsScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1749 · function

```
FStateTreeExecutionContext::FAllowDirectTransitionsScope::~FAllowDirectTransitionsScope()
```

Выполняет присваивание Context.bAllowDirectTransitions из bSavedAllowDirectTransitions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1749–1752

```
1751 Записывает в Context.bAllowDirectTransitions значение bSavedAllowDirectTransitions
```

<a id="sym-753134"></a>

## FStateTreeExecutionContext::FNodeInstanceDataScope::FNodeInstanceDataScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1768 · prototype

```
FStateTreeExecutionContext::FNodeInstanceDataScope::FNodeInstanceDataScope(FStateTreeExecutionContext & InContext,const FStateTreeNodeBase * InNode,const int32 InNodeIndex,const FStateTreeDataHandle InNodeDataHandle,const FStateTreeDataView InNodeInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751651)

<a id="sym-753135"></a>

## FStateTreeExecutionContext::FNodeInstanceDataScope::~FNodeInstanceDataScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1769 · prototype

```
FStateTreeExecutionContext::FNodeInstanceDataScope::~FNodeInstanceDataScope()
```

[Разбор связанной реализации](symbols-0752.md#sym-751652)

<a id="sym-753136"></a>

## FConstStateTreeExecutionContextView::FConstStateTreeExecutionContextView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1795 · function

```
FConstStateTreeExecutionContextView::FConstStateTreeExecutionContextView(UObject & InOwner,const UStateTree & InStateTree,const FStateTreeInstanceData & InInstanceData)
```

AST · строки 1795–1797

```
1796 Инициализирует — : ExecutionContext(InOwner, InStateTree, const_cast<FStateTreeInstanceData&>(InInstanceData))
1797 Пустое тело функции.
```

<a id="sym-753137"></a>

## FConstStateTreeExecutionContextView::operator const FStateTreeExecutionContext&

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1799 · function

```
FConstStateTreeExecutionContextView::operator const FStateTreeExecutionContext&()
```

Границы Ctags · строки 1799–1802

```
1801 Возвращает ExecutionContext
```

<a id="sym-753138"></a>

## FConstStateTreeExecutionContextView::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1804 · function

```
const FStateTreeExecutionContext & FConstStateTreeExecutionContextView::Get() const
```

Границы Ctags · строки 1804–1807

```
1806 Возвращает ExecutionContext
```

<a id="sym-753139"></a>

## FConstStateTreeExecutionContextView::FConstStateTreeExecutionContextView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1810 · prototype

```
FConstStateTreeExecutionContextView::FConstStateTreeExecutionContextView(const FConstStateTreeExecutionContextView &)
```

Явное объявление · строки 1810–1810

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-753140"></a>

## FConstStateTreeExecutionContextView::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 1811 · prototype

```
FConstStateTreeExecutionContextView & FConstStateTreeExecutionContextView::operator =(const FConstStateTreeExecutionContextView &)
```

Явное объявление · строки 1811–1811

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-753141"></a>

## UE::StateTree::ExecutionContext::FStateHandleContext::FStateHandleContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 18 · prototype

```
UE::StateTree::ExecutionContext::FStateHandleContext::FStateHandleContext()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753142"></a>

## UE::StateTree::ExecutionContext::FStateHandleContext::FStateHandleContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 19 · function

```
UE::StateTree::ExecutionContext::FStateHandleContext::FStateHandleContext(TNotNull<const UStateTree * > InStateTree,FStateTreeStateHandle InStateHandle)
```

AST · строки 19–23

```
20 Инициализирует — : StateTree(InStateTree) , StateHandle(InStateHandle)
22 Пустое тело функции.
```

<a id="sym-753143"></a>

## UE::StateTree::ExecutionContext::FStateHandleContext::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 25 · prototype

```
bool UE::StateTree::ExecutionContext::FStateHandleContext::operator ==(const FStateHandleContext &) const
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753144"></a>

## UE::StateTree::ExecutionContext::ITemporaryStorage::~ITemporaryStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 34 · prototype

```
UE::StateTree::ExecutionContext::ITemporaryStorage::~ITemporaryStorage()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753145"></a>

## UE::StateTree::ExecutionContext::ITemporaryStorage::GetExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 42 · prototype

```
FFrameAndParent UE::StateTree::ExecutionContext::ITemporaryStorage::GetExecutionFrame(UE::StateTree::FActiveFrameID ID)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753146"></a>

## UE::StateTree::ExecutionContext::ITemporaryStorage::GetStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 43 · prototype

```
UE::StateTree::FActiveState UE::StateTree::ExecutionContext::ITemporaryStorage::GetStateHandle(UE::StateTree::FActiveStateID ID) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753147"></a>

## UE::StateTree::ExecutionContext::ITemporaryStorage::GetTemporaryFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 44 · prototype

```
TConstArrayView<FStateTreeExecutionFrame> UE::StateTree::ExecutionContext::ITemporaryStorage::GetTemporaryFrames() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753148"></a>

## UE::StateTree::ExecutionContext::FindExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContextTypes.h, строка 47 · prototype

```
UE_API const FStateTreeExecutionFrame * UE::StateTree::ExecutionContext::FindExecutionFrame(FActiveFrameID InFrameID,TConstArrayView<FStateTreeExecutionFrame> InActiveFrames,TConstArrayView<FStateTreeExecutionFrame> InTemporaryFrames)
```

[Разбор связанной реализации](symbols-0752.md#sym-751825)

<a id="sym-753149"></a>

## FStateTreeExecutionExtension::FContextParameters::FContextParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 29 · function

```
FStateTreeExecutionExtension::FContextParameters::FContextParameters(UObject & Owner,const UStateTree & StateTree,FStateTreeInstanceStorage & InstanceData)
```

AST · строки 29–33

```
30 Инициализирует — : Owner(Owner) , StateTree(StateTree) , InstanceData(InstanceData)
33 Пустое тело функции.
```

<a id="sym-753150"></a>

## FStateTreeExecutionExtension::FContextParameters::FContextParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 34 · function

```
FStateTreeExecutionExtension::FContextParameters::FContextParameters(TNotNull<UObject * > Owner,TNotNull<const UStateTree * > StateTree,FStateTreeInstanceStorage & InstanceData)
```

AST · строки 34–39

```
35 Инициализирует — : Owner(*Owner) , StateTree(*StateTree) , InstanceData(InstanceData)
38 Пустое тело функции.
```

<a id="sym-753151"></a>

## FStateTreeExecutionExtension::~FStateTreeExecutionExtension

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 45 · prototype

```
FStateTreeExecutionExtension::~FStateTreeExecutionExtension()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753152"></a>

## FStateTreeExecutionExtension::GetInstanceDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 48 · function

```
FString FStateTreeExecutionExtension::GetInstanceDescription(const FContextParameters & Context) const
```

Возвращает результат Context.Owner.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает Context.Owner.GetName()
```

<a id="sym-753153"></a>

## FStateTreeExecutionExtension::FNextTickArguments::FNextTickArguments

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 55 · prototype

```
UE_API FStateTreeExecutionExtension::FNextTickArguments::FNextTickArguments()
```

[Разбор связанной реализации](symbols-0752.md#sym-751828)

<a id="sym-753154"></a>

## FStateTreeExecutionExtension::FNextTickArguments::FNextTickArguments

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 56 · prototype

```
UE_API FStateTreeExecutionExtension::FNextTickArguments::FNextTickArguments(UE::StateTree::ETickReason Reason)
```

[Разбор связанной реализации](symbols-0752.md#sym-751829)

<a id="sym-753155"></a>

## FStateTreeExecutionExtension::ScheduleNextTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 62 · function

```
void FStateTreeExecutionExtension::ScheduleNextTick(const FContextParameters & Context,const FNextTickArguments & Args)
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-753156"></a>

## FStateTreeExecutionExtension::ScheduleNextTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 68 · function

```
void FStateTreeExecutionExtension::ScheduleNextTick(const FContextParameters & Context)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-753157"></a>

## FStateTreeExecutionExtension::OnLinkedStateTreeOverridesSet

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 71 · function

```
void FStateTreeExecutionExtension::OnLinkedStateTreeOverridesSet(const FContextParameters & Context,const FStateTreeReferenceOverrides & Overrides)
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-753158"></a>

## FStateTreeExecutionExtension::OnBeginApplyTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionExtension.h, строка 77 · function

```
void FStateTreeExecutionExtension::OnBeginApplyTransition(const FContextParameters & Context,const FStateTreeTransitionResult & TransitionResult)
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-753159"></a>

## FStateTreeExternalDataHandle::FStateTreeExternalDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 124 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeExternalDataHandle::FStateTreeExternalDataHandle()
```

Явное объявление · строки 124–124

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753160"></a>

## FStateTreeExternalDataHandle::FStateTreeExternalDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 125 · prototype

```
FStateTreeExternalDataHandle::FStateTreeExternalDataHandle(const FStateTreeExternalDataHandle & Other)
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753161"></a>

## FStateTreeExternalDataHandle::FStateTreeExternalDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 126 · prototype

```
FStateTreeExternalDataHandle::FStateTreeExternalDataHandle(FStateTreeExternalDataHandle && Other)
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753162"></a>

## FStateTreeExternalDataHandle::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 127 · prototype

```
FStateTreeExternalDataHandle & FStateTreeExternalDataHandle::operator =(FStateTreeExternalDataHandle const & Other)
```

Явное объявление · строки 127–127

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753163"></a>

## FStateTreeExternalDataHandle::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 128 · prototype

```
FStateTreeExternalDataHandle & FStateTreeExternalDataHandle::operator =(FStateTreeExternalDataHandle && Other)
```

Явное объявление · строки 128–128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753164"></a>

## FStateTreeExternalDataHandle::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 133 · function

```
bool FStateTreeExternalDataHandle::IsValid() const
```

Возвращает результат DataHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает DataHandle.IsValid()
```

<a id="sym-753165"></a>

## FStateTreeExternalDataDesc::FStateTreeExternalDataDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 181 · prototype

```
FStateTreeExternalDataDesc::FStateTreeExternalDataDesc()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753166"></a>

## FStateTreeExternalDataDesc::FStateTreeExternalDataDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 182 · function

```
FStateTreeExternalDataDesc::FStateTreeExternalDataDesc(const UStruct * InStruct,const EStateTreeExternalDataRequirement InRequirement)
```

AST · строки 182–182

```
182 Инициализирует — : Struct(InStruct), Requirement(InRequirement)
182 Пустое тело функции.
```

<a id="sym-753167"></a>

## FStateTreeExternalDataDesc::FStateTreeExternalDataDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 184 · function

```
FStateTreeExternalDataDesc::FStateTreeExternalDataDesc(const FName InName,const UStruct * InStruct,const FGuid InGuid)
```

AST · строки 184–190

```
185 Инициализирует — : Struct(InStruct) , Name(InName) #if WITH_EDITORONLY_DATA , ID(InGuid)
190 Пустое тело функции.
```

<a id="sym-753168"></a>

## FStateTreeExternalDataDesc::IsCompatibleWith

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 193 · function

```
bool FStateTreeExternalDataDesc::IsCompatibleWith(const FStateTreeDataView & DataView) const
```

AST · строки 193–209

```
195 Если (DataView.GetStruct()->IsChildOf(Struct))
197   Возвращает true
200 Если (const UClass* DataDescClass = Cast<UClass>(Struct))
202   Если (const UClass* DataViewClass = Cast<UClass>(DataView.GetStruct()))
204     Возвращает DataViewClass->ImplementsInterface(DataDescClass)
208 Возвращает false
```

<a id="sym-753169"></a>

## FStateTreeExternalDataDesc::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 211 · function

```
bool FStateTreeExternalDataDesc::operator ==(const FStateTreeExternalDataDesc & Other) const
```

AST · строки 211–214

```
213 Возвращает Struct == Other.Struct && Requirement == Other.Requirement
```

<a id="sym-753170"></a>

## FStateTreeTransitionRequest::FStateTreeTransitionRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 251 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeTransitionRequest::FStateTreeTransitionRequest()
```

Явное объявление · строки 251–251

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753171"></a>

## FStateTreeTransitionRequest::FStateTreeTransitionRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 253 · function

```
FStateTreeTransitionRequest::FStateTreeTransitionRequest(const FStateTreeStateLink & InStateLink)
```

AST · строки 253–257

```
254 Инициализирует — : TargetState(InStateLink.StateHandle) , Fallback(InStateLink.Fallback)
256 Пустое тело функции.
```

<a id="sym-753172"></a>

## FStateTreeTransitionRequest::FStateTreeTransitionRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 259 · function

```
FStateTreeTransitionRequest::FStateTreeTransitionRequest(const FStateTreeStateHandle InTargetState,const EStateTreeTransitionPriority InPriority=EStateTreeTransitionPriority::Normal,const EStateTreeSelectionFallback InFallback=EStateTreeSelectionFallback::None)
```

AST · строки 259–267

```
263 Инициализирует — : TargetState(InTargetState) , Priority(InPriority) , Fallback(InFallback)
266 Пустое тело функции.
```

<a id="sym-753173"></a>

## FStateTreeTransitionRequest::FStateTreeTransitionRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 269 · prototype

```
FStateTreeTransitionRequest::FStateTreeTransitionRequest(const FStateTreeTransitionRequest &)
```

Явное объявление · строки 269–269

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753174"></a>

## FStateTreeTransitionRequest::FStateTreeTransitionRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 270 · prototype

```
FStateTreeTransitionRequest::FStateTreeTransitionRequest(FStateTreeTransitionRequest &&)
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753175"></a>

## FStateTreeTransitionRequest::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 271 · prototype

```
FStateTreeTransitionRequest & FStateTreeTransitionRequest::operator =(const FStateTreeTransitionRequest &)
```

Явное объявление · строки 271–271

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753176"></a>

## FStateTreeTransitionRequest::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 272 · prototype

```
FStateTreeTransitionRequest & FStateTreeTransitionRequest::operator =(FStateTreeTransitionRequest &&)
```

Явное объявление · строки 272–272

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753177"></a>

## FStateTreeActiveStates::FStateTreeActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 322 · prototype

```
FStateTreeActiveStates::FStateTreeActiveStates()
```

Явное объявление · строки 322–322

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753178"></a>

## FStateTreeActiveStates::FStateTreeActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 325 · function

```
FStateTreeActiveStates::FStateTreeActiveStates(const FStateTreeStateHandle StateHandle)
```

Передаёт управление Push с аргументами StateHandle, UE::StateTree::FActiveStateID::Invalid. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает Push(StateHandle, UE::StateTree::FActiveStateID::Invalid)
```

<a id="sym-753179"></a>

## FStateTreeActiveStates::FStateTreeActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 329 · function

```
FStateTreeActiveStates::FStateTreeActiveStates(const FStateTreeStateHandle StateHandle,UE::StateTree::FActiveStateID StateID)
```

Передаёт управление Push с аргументами StateHandle, StateID. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает Push(StateHandle, StateID)
```

<a id="sym-753180"></a>

## FStateTreeActiveStates::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 335 · function

```
void FStateTreeActiveStates::Reset()
```

Выполняет присваивание NumStates из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–338

```
337 Записывает в NumStates значение 0
```

<a id="sym-753181"></a>

## FStateTreeActiveStates::Push

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 342 · function

```
bool FStateTreeActiveStates::Push(const FStateTreeStateHandle StateHandle)
```

Возвращает результат Push с аргументами StateHandle, UE::StateTree::FActiveStateID::Invalid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает Push(StateHandle, UE::StateTree::FActiveStateID::Invalid)
```

<a id="sym-753182"></a>

## FStateTreeActiveStates::Push

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 348 · function

```
bool FStateTreeActiveStates::Push(const FStateTreeStateHandle StateHandle,UE::StateTree::FActiveStateID StateID)
```

AST · строки 348–360

```
350 Если ((NumStates + 1) > MaxStates)
352   Возвращает false
355 Записывает в States[NumStates] значение StateHandle
356 Записывает в StateIDs[NumStates] значение StateID
357 Операция — ++NumStates
359 Возвращает true
```

<a id="sym-753183"></a>

## FStateTreeActiveStates::PushFront

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 364 · function

```
bool FStateTreeActiveStates::PushFront(const FStateTreeStateHandle StateHandle)
```

Возвращает результат PushFront с аргументами StateHandle, UE::StateTree::FActiveStateID::Invalid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает PushFront(StateHandle, UE::StateTree::FActiveStateID::Invalid)
```

<a id="sym-753184"></a>

## FStateTreeActiveStates::PushFront

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 370 · function

```
bool FStateTreeActiveStates::PushFront(const FStateTreeStateHandle StateHandle,UE::StateTree::FActiveStateID StateID)
```

AST · строки 370–387

```
372 Если ((NumStates + 1) > MaxStates)
374   Возвращает false
377 Операция — NumStates++
378 Цикл — for (int32 Index = (int32)NumStates - 1; Index > 0; Index--)
380   Записывает в States[Index] значение States[Index - 1]
381   Записывает в StateIDs[Index] значение StateIDs[Index - 1]
383 Записывает в States[0] значение StateHandle
384 Записывает в StateIDs[0] значение StateID
386 Возвращает true
```

<a id="sym-753185"></a>

## FStateTreeActiveStates::Pop

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 390 · function

```
FStateTreeStateHandle FStateTreeActiveStates::Pop()
```

AST · строки 390–400

```
392 Если (NumStates == 0)
394   Возвращает FStateTreeStateHandle::Invalid
397 Объявляет — const FStateTreeStateHandle Ret = States[NumStates - 1];
398 Операция — NumStates--
399 Возвращает Ret
```

<a id="sym-753186"></a>

## FStateTreeActiveStates::SetNum

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 403 · function

```
void FStateTreeActiveStates::SetNum(const int32 NewNum)
```

AST · строки 403–415

```
405 Вызывает check(NewNum >= 0 && NewNum <= MaxStates)
406 Если (NewNum > (int32)NumStates)
408   Цикл — for (int32 Index = NumStates; Index < NewNum; Index++)
410     Записывает в States[Index] значение FStateTreeStateHandle::Invalid
411     Записывает в StateIDs[Index] значение UE::StateTree::FActiveStateID::Invalid
414 Записывает в NumStates значение static_cast<uint8>(NewNum)
```

<a id="sym-753187"></a>

## FStateTreeActiveStates::FindStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 418 · function

```
FStateTreeStateHandle FStateTreeActiveStates::FindStateHandle(UE::StateTree::FActiveStateID StateId) const
```

AST · строки 418–429

```
420 Цикл — for (int32 Index = (int32)NumStates - 1; Index >= 0; Index--)
422   Если (StateIDs[Index] == StateId)
424     Возвращает States[Index]
428 Возвращает FStateTreeStateHandle::Invalid
```

<a id="sym-753188"></a>

## FStateTreeActiveStates::FindStateID

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 432 · function

```
UE::StateTree::FActiveStateID FStateTreeActiveStates::FindStateID(FStateTreeStateHandle StateHandle) const
```

AST · строки 432–443

```
434 Цикл — for (int32 Index = (int32)NumStates - 1; Index >= 0; Index--)
436   Если (States[Index] == StateHandle)
438     Возвращает StateIDs[Index]
442 Возвращает UE::StateTree::FActiveStateID::Invalid
```

<a id="sym-753189"></a>

## FStateTreeActiveStates::IndexOfReverse

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 446 · function

```
int32 FStateTreeActiveStates::IndexOfReverse(const FStateTreeStateHandle StateHandle) const
```

AST · строки 446–456

```
448 Цикл — for (int32 Index = (int32)NumStates - 1; Index >= 0; Index--)
450   Если (States[Index] == StateHandle)
452     Возвращает Index
455 Возвращает INDEX_NONE
```

<a id="sym-753190"></a>

## FStateTreeActiveStates::IndexOfReverse

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 459 · function

```
int32 FStateTreeActiveStates::IndexOfReverse(const UE::StateTree::FActiveStateID StateId) const
```

AST · строки 459–469

```
461 Цикл — for (int32 Index = (int32)NumStates - 1; Index >= 0; Index--)
463   Если (StateIDs[Index] == StateId)
465     Возвращает Index
468 Возвращает INDEX_NONE
```

<a id="sym-753191"></a>

## FStateTreeActiveStates::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 472 · function

```
bool FStateTreeActiveStates::Contains(const FStateTreeStateHandle StateHandle) const
```

AST · строки 472–482

```
474 Цикл — for (int32 Index = 0; Index < NumStates; ++Index)
476   Если (States[Index] == StateHandle)
478     Возвращает true
481 Возвращает false
```

<a id="sym-753192"></a>

## FStateTreeActiveStates::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 485 · function

```
bool FStateTreeActiveStates::Contains(const FStateTreeStateHandle StateHandle,const uint8 MaxNumStatesToCheck) const
```

AST · строки 485–496

```
487 Объявляет — const int32 Num = (int32)FMath::Min(NumStates, MaxNumStatesToCheck);
488 Цикл — for (int32 Index = 0; Index < Num; ++Index)
490   Если (States[Index] == StateHandle)
492     Возвращает true
495 Возвращает false
```

<a id="sym-753193"></a>

## FStateTreeActiveStates::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 499 · function

```
bool FStateTreeActiveStates::Contains(const UE::StateTree::FActiveStateID StateId) const
```

AST · строки 499–509

```
501 Цикл — for (int32 Index = (int32)NumStates - 1; Index >= 0; Index--)
503   Если (StateIDs[Index] == StateId)
505     Возвращает true
508 Возвращает false
```

<a id="sym-753194"></a>

## FStateTreeActiveStates::Last

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 512 · function

```
FStateTreeStateHandle FStateTreeActiveStates::Last() const
```

AST · строки 512–515

```
514 Возвращает NumStates > 0 ? States[NumStates - 1] : FStateTreeStateHandle::Invalid
```

<a id="sym-753195"></a>

## FStateTreeActiveStates::Num

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 518 · function

```
int32 FStateTreeActiveStates::Num() const
```

AST · строки 518–521

```
520 Возвращает NumStates
```

<a id="sym-753196"></a>

## FStateTreeActiveStates::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 524 · function

```
bool FStateTreeActiveStates::IsValidIndex(const int32 Index) const
```

AST · строки 524–527

```
526 Возвращает Index >= 0 && Index < (int32)NumStates
```

<a id="sym-753197"></a>

## FStateTreeActiveStates::IsEmpty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 530 · function

```
bool FStateTreeActiveStates::IsEmpty() const
```

Результат определяет оператор == для левого операнда NumStates и правого операнда 0.

AST · строки 530–533

```
532 Возвращает NumStates == 0
```

<a id="sym-753198"></a>

## FStateTreeActiveStates::operator []

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 536 · function

```
const FStateTreeStateHandle & FStateTreeActiveStates::operator [](const int32 Index) const
```

Границы Ctags · строки 536–540

```
538 Вызывает check(Index >= 0 && Index < (int32)NumStates)
539 Возвращает States[Index]
```

<a id="sym-753199"></a>

## FStateTreeActiveStates::operator []

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 543 · function

```
FStateTreeStateHandle & FStateTreeActiveStates::operator [](const int32 Index)
```

Границы Ctags · строки 543–547

```
545 Вызывает check(Index >= 0 && Index < (int32)NumStates)
546 Возвращает States[Index]
```

<a id="sym-753200"></a>

## FStateTreeActiveStates::operator TArrayView<FStateTreeStateHandle>

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 550 · function

```
FStateTreeActiveStates::operator TArrayView<FStateTreeStateHandle>()
```

Границы Ctags · строки 550–553

```
552 Возвращает TArrayView<FStateTreeStateHandle>(&States[0], Num())
```

<a id="sym-753201"></a>

## FStateTreeActiveStates::operator TConstArrayView<FStateTreeStateHandle>

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 556 · function

```
FStateTreeActiveStates::operator TConstArrayView<FStateTreeStateHandle>() const
```

Границы Ctags · строки 556–559

```
558 Возвращает TConstArrayView<FStateTreeStateHandle>(&States[0], Num())
```

<a id="sym-753202"></a>

## FStateTreeActiveStates::GetStateSafe

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 562 · function

```
FStateTreeStateHandle FStateTreeActiveStates::GetStateSafe(const int32 Index) const
```

AST · строки 562–565

```
564 Возвращает (Index >= 0 && Index < (int32)NumStates) ? States[Index] : FStateTreeStateHandle::Invalid
```

<a id="sym-753203"></a>

## FStateTreeActiveStates::begin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 571 · function

```
FStateTreeStateHandle * FStateTreeActiveStates::begin()
```

AST · строки 571–571

```
571 Возвращает &States[0]
```

<a id="sym-753204"></a>

## FStateTreeActiveStates::end

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 572 · function

```
FStateTreeStateHandle * FStateTreeActiveStates::end()
```

AST · строки 572–572

```
572 Возвращает &States[0] + Num()
```

<a id="sym-753205"></a>

## FStateTreeActiveStates::begin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 573 · function

```
const FStateTreeStateHandle * FStateTreeActiveStates::begin() const
```

AST · строки 573–573

```
573 Возвращает &States[0]
```

<a id="sym-753206"></a>

## FStateTreeActiveStates::end

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 574 · function

```
const FStateTreeStateHandle * FStateTreeActiveStates::end() const
```

AST · строки 574–574

```
574 Возвращает &States[0] + Num()
```

<a id="sym-753207"></a>

## FStateTreeTransitionSource::FStateTreeTransitionSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 603 · prototype

```
FStateTreeTransitionSource::FStateTreeTransitionSource()
```

Явное объявление · строки 603–603

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753208"></a>

## FStateTreeTransitionSource::FStateTreeTransitionSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 606 · function

```
FStateTreeTransitionSource::FStateTreeTransitionSource(const EStateTreeTransitionSourceType SourceType,const FStateTreeIndex16 TransitionIndex,const FStateTreeStateHandle TargetState,const EStateTreeTransitionPriority Priority)
```

AST · строки 606–609

```
607 Инициализирует — : FStateTreeTransitionSource(nullptr, SourceType, TransitionIndex, TargetState, Priority)
608 Пустое тело функции.
```

<a id="sym-753209"></a>

## FStateTreeTransitionSource::FStateTreeTransitionSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 612 · function

```
FStateTreeTransitionSource::FStateTreeTransitionSource(const FStateTreeIndex16 TransitionIndex,const FStateTreeStateHandle TargetState,const EStateTreeTransitionPriority Priority)
```

AST · строки 612–615

```
613 Инициализирует — : FStateTreeTransitionSource(nullptr, EStateTreeTransitionSourceType::Asset, TransitionIndex, TargetState, Priority)
614 Пустое тело функции.
```

<a id="sym-753210"></a>

## FStateTreeTransitionSource::FStateTreeTransitionSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 618 · function

```
FStateTreeTransitionSource::FStateTreeTransitionSource(const EStateTreeTransitionSourceType SourceType,const FStateTreeStateHandle TargetState,const EStateTreeTransitionPriority Priority)
```

AST · строки 618–621

```
619 Инициализирует — : FStateTreeTransitionSource(nullptr, SourceType, FStateTreeIndex16::Invalid, TargetState, Priority)
620 Пустое тело функции.
```

<a id="sym-753211"></a>

## FStateTreeTransitionSource::FStateTreeTransitionSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 623 · prototype

```
UE_API FStateTreeTransitionSource::FStateTreeTransitionSource(const UStateTree * StateTree,const EStateTreeTransitionSourceType SourceType,const FStateTreeIndex16 TransitionIndex,const FStateTreeStateHandle TargetState,const EStateTreeTransitionPriority Priority)
```

[Разбор связанной реализации](symbols-0752.md#sym-751830)

<a id="sym-753212"></a>

## FStateTreeTransitionSource::FStateTreeTransitionSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 625 · function

```
FStateTreeTransitionSource::FStateTreeTransitionSource(const UStateTree * StateTree,const FStateTreeIndex16 TransitionIndex,const FStateTreeStateHandle TargetState,const EStateTreeTransitionPriority Priority)
```

AST · строки 625–628

```
626 Инициализирует — : FStateTreeTransitionSource(StateTree, EStateTreeTransitionSourceType::Asset, TransitionIndex, TargetState, Priority)
627 Пустое тело функции.
```

<a id="sym-753213"></a>

## FStateTreeTransitionSource::FStateTreeTransitionSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 630 · function

```
FStateTreeTransitionSource::FStateTreeTransitionSource(const UStateTree * StateTree,const EStateTreeTransitionSourceType SourceType,const FStateTreeStateHandle TargetState,const EStateTreeTransitionPriority Priority)
```

AST · строки 630–633

```
631 Инициализирует — : FStateTreeTransitionSource(StateTree, SourceType, FStateTreeIndex16::Invalid, TargetState, Priority)
632 Пустое тело функции.
```

<a id="sym-753214"></a>

## FStateTreeTransitionSource::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 635 · function

```
void FStateTreeTransitionSource::Reset()
```

AST · строки 635–638

```
637 Записывает в *this значение {}
```

<a id="sym-753215"></a>

## FStateTreeInstanceDebugId::FStateTreeInstanceDebugId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 660 · prototype

```
FStateTreeInstanceDebugId::FStateTreeInstanceDebugId()
```

Явное объявление · строки 660–660

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753216"></a>

## FStateTreeInstanceDebugId::FStateTreeInstanceDebugId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 661 · function

```
FStateTreeInstanceDebugId::FStateTreeInstanceDebugId(const uint32 InstanceId,const uint32 SerialNumber)
```

AST · строки 661–665

```
662 Инициализирует — : Id(InstanceId) , SerialNumber(SerialNumber)
664 Пустое тело функции.
```

<a id="sym-753217"></a>

## FStateTreeInstanceDebugId::FStateTreeInstanceDebugId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 666 · function

```
FStateTreeInstanceDebugId::FStateTreeInstanceDebugId(const uint64 Id)
```

AST · строки 666–670

```
667 Инициализирует — : Id(static_cast<uint32>(Id >> 32)) , SerialNumber(static_cast<uint32>(Id))
669 Пустое тело функции.
```

<a id="sym-753218"></a>

## FStateTreeInstanceDebugId::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 672 · function

```
bool FStateTreeInstanceDebugId::IsValid() const
```

AST · строки 672–672

```
672 Возвращает Id != INDEX_NONE && SerialNumber != INDEX_NONE
```

<a id="sym-753219"></a>

## FStateTreeInstanceDebugId::IsInvalid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 673 · function

```
bool FStateTreeInstanceDebugId::IsInvalid() const
```

AST · строки 673–673

```
673 Возвращает !IsValid()
```

<a id="sym-753220"></a>

## FStateTreeInstanceDebugId::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 674 · function

```
void FStateTreeInstanceDebugId::Reset()
```

AST · строки 674–674

```
674 Записывает в *this значение Invalid
```

<a id="sym-753221"></a>

## FStateTreeInstanceDebugId::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 676 · function

```
bool FStateTreeInstanceDebugId::operator ==(const FStateTreeInstanceDebugId & Other) const
```

AST · строки 676–679

```
678 Возвращает Id == Other.Id && SerialNumber == Other.SerialNumber
```

<a id="sym-753222"></a>

## FStateTreeInstanceDebugId::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 681 · function

```
bool FStateTreeInstanceDebugId::operator !=(const FStateTreeInstanceDebugId & Other) const
```

AST · строки 681–684

```
683 Возвращает !(*this == Other)
```

<a id="sym-753223"></a>

## FStateTreeInstanceDebugId::ToUint64

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 686 · function

```
uint64 FStateTreeInstanceDebugId::ToUint64() const
```

AST · строки 686–689

```
688 Возвращает (static_cast<uint64>(Id) << 32) | static_cast<uint64>(SerialNumber)
```

<a id="sym-753224"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 691 · function

```
uint32 GetTypeHash(const FStateTreeInstanceDebugId InstanceDebugId)
```

Возвращает результат HashCombine с аргументами InstanceDebugId.Id, InstanceDebugId.SerialNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–694

```
693 Возвращает HashCombine(InstanceDebugId.Id, InstanceDebugId.SerialNumber)
```

<a id="sym-753225"></a>

## LexToString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 696 · function

```
FString LexToString(const FStateTreeInstanceDebugId InstanceDebugId)
```

AST · строки 696–699

```
698 Возвращает FString::Printf(TEXT("0x%llx"), InstanceDebugId.ToUint64())
```

<a id="sym-753226"></a>

## FStateTreeTransitionDelayedState::FStateTreeTransitionDelayedState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 715 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeTransitionDelayedState::FStateTreeTransitionDelayedState()
```

Явное объявление · строки 715–715

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753227"></a>

## FStateTreeTransitionDelayedState::FStateTreeTransitionDelayedState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 716 · prototype

```
FStateTreeTransitionDelayedState::FStateTreeTransitionDelayedState(const FStateTreeTransitionDelayedState &)
```

Явное объявление · строки 716–716

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753228"></a>

## FStateTreeTransitionDelayedState::FStateTreeTransitionDelayedState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 717 · prototype

```
FStateTreeTransitionDelayedState::FStateTreeTransitionDelayedState(FStateTreeTransitionDelayedState &&)
```

Явное объявление · строки 717–717

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753229"></a>

## FStateTreeTransitionDelayedState::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 718 · prototype

```
FStateTreeTransitionDelayedState & FStateTreeTransitionDelayedState::operator =(const FStateTreeTransitionDelayedState &)
```

Явное объявление · строки 718–718

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753230"></a>

## FStateTreeTransitionDelayedState::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 719 · prototype

```
FStateTreeTransitionDelayedState & FStateTreeTransitionDelayedState::operator =(FStateTreeTransitionDelayedState &&)
```

Явное объявление · строки 719–719

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753231"></a>

## UE::StateTree::FFinishedTask::FFinishedTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 763 · prototype

```
UE::StateTree::FFinishedTask::FFinishedTask()
```

Явное объявление · строки 763–763

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753232"></a>

## UE::StateTree::FFinishedTask::FFinishedTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 764 · prototype

```
UE::StateTree::FFinishedTask::FFinishedTask(FActiveFrameID FrameID,FActiveStateID StateID,FStateTreeIndex16 TaskIndex,EStateTreeRunStatus RunStatus,EReasonType Reason,bool bTickProcessed)
```

[Разбор связанной реализации](symbols-0752.md#sym-751849)

<a id="sym-753233"></a>

## FStateTreeScheduledTick::FStateTreeScheduledTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 820 · prototype

```
FStateTreeScheduledTick::FStateTreeScheduledTick()
```

Явное объявление · строки 820–820

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753234"></a>

## FStateTreeScheduledTick::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 822 · prototype

```
bool FStateTreeScheduledTick::operator ==(const FStateTreeScheduledTick &) const
```

Явное объявление · строки 822–822

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753235"></a>

## FStateTreeScheduledTick::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 823 · prototype

```
bool FStateTreeScheduledTick::operator !=(const FStateTreeScheduledTick &) const
```

Явное объявление · строки 823–823

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753236"></a>

## FStateTreeScheduledTick::MakeSleep

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 826 · prototype

```
UE_API FStateTreeScheduledTick FStateTreeScheduledTick::MakeSleep()
```

[Разбор связанной реализации](symbols-0752.md#sym-751850)

Комментарий исходника

```
Make a scheduled tick that returns Sleep.
```

<a id="sym-753237"></a>

## FStateTreeScheduledTick::MakeEveryFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 828 · prototype

```
UE_API FStateTreeScheduledTick FStateTreeScheduledTick::MakeEveryFrames(UE::StateTree::ETickReason Reason=UE::StateTree::ETickReason::None)
```

[Разбор связанной реализации](symbols-0752.md#sym-751851)

Комментарий исходника

```
Make a scheduled tick that returns EveryFrame.
```

<a id="sym-753238"></a>

## FStateTreeScheduledTick::MakeNextFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 830 · prototype

```
UE_API FStateTreeScheduledTick FStateTreeScheduledTick::MakeNextFrame(UE::StateTree::ETickReason Reason=UE::StateTree::ETickReason::None)
```

[Разбор связанной реализации](symbols-0752.md#sym-751852)

Комментарий исходника

```
Make a scheduled tick that returns NextFrame.
```

<a id="sym-753239"></a>

## FStateTreeScheduledTick::MakeCustomTickRate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 832 · prototype

```
UE_API FStateTreeScheduledTick FStateTreeScheduledTick::MakeCustomTickRate(float DeltaTime,UE::StateTree::ETickReason Reason=UE::StateTree::ETickReason::None)
```

[Разбор связанной реализации](symbols-0752.md#sym-751853)

Комментарий исходника

```
Make a scheduled tick that returns a tick rate. The value needs to be greater than zero.
```

<a id="sym-753240"></a>

## FStateTreeScheduledTick::ShouldSleep

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 836 · prototype

```
UE_API bool FStateTreeScheduledTick::ShouldSleep() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751854)

Комментарий исходника

```
@return true if it doesn't need to tick until an event/delegate/transition/... occurs.
```

<a id="sym-753241"></a>

## FStateTreeScheduledTick::ShouldTickEveryFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 838 · prototype

```
UE_API bool FStateTreeScheduledTick::ShouldTickEveryFrames() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751855)

Комментарий исходника

```
@return true if it the needs to tick every frame.
```

<a id="sym-753242"></a>

## FStateTreeScheduledTick::ShouldTickOnceNextFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 840 · prototype

```
UE_API bool FStateTreeScheduledTick::ShouldTickOnceNextFrame() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751856)

Комментарий исходника

```
@return true if it usually doesn't need to tick but it needs to tick once next frame.
```

<a id="sym-753243"></a>

## FStateTreeScheduledTick::HasCustomTickRate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 842 · prototype

```
UE_API bool FStateTreeScheduledTick::HasCustomTickRate() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751857)

Комментарий исходника

```
@return true if it has a custom tick rate.
```

<a id="sym-753244"></a>

## FStateTreeScheduledTick::GetTickRate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 844 · prototype

```
UE_API float FStateTreeScheduledTick::GetTickRate() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751858)

Комментарий исходника

```
@return the delay in seconds between ticks.
```

<a id="sym-753245"></a>

## FStateTreeScheduledTick::GetReason

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 847 · function

```
UE::StateTree::ETickReason FStateTreeScheduledTick::GetReason() const
```

AST · строки 847–850

```
849 Возвращает Reason
```

<a id="sym-753246"></a>

## FStateTreeScheduledTick::FStateTreeScheduledTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 853 · function

```
FStateTreeScheduledTick::FStateTreeScheduledTick(float DeltaTime,UE::StateTree::ETickReason Reason)
```

AST · строки 853–856

```
854 Инициализирует — : NextDeltaTime(DeltaTime) , Reason(Reason)
856 Пустое тело функции.
```

<a id="sym-753247"></a>

## UE::StateTree::FScheduledTickHandle::FScheduledTickHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 872 · prototype

```
UE::StateTree::FScheduledTickHandle::FScheduledTickHandle()
```

Явное объявление · строки 872–872

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753248"></a>

## UE::StateTree::FScheduledTickHandle::FScheduledTickHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 873 · prototype

```
UE::StateTree::FScheduledTickHandle::FScheduledTickHandle(const FScheduledTickHandle &)
```

Явное объявление · строки 873–873

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753249"></a>

## UE::StateTree::FScheduledTickHandle::GenerateNewHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 875 · prototype

```
FScheduledTickHandle UE::StateTree::FScheduledTickHandle::GenerateNewHandle()
```

[Разбор связанной реализации](symbols-0752.md#sym-751859)

<a id="sym-753250"></a>

## UE::StateTree::FScheduledTickHandle::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 877 · function

```
bool UE::StateTree::FScheduledTickHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда 0.

AST · строки 877–880

```
879 Возвращает Value != 0
```

<a id="sym-753251"></a>

## UE::StateTree::FScheduledTickHandle::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 882 · prototype

```
bool UE::StateTree::FScheduledTickHandle::operator ==(const FScheduledTickHandle & Other) const
```

Явное объявление · строки 882–882

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753252"></a>

## UE::StateTree::FScheduledTickHandle::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 883 · prototype

```
bool UE::StateTree::FScheduledTickHandle::operator !=(const FScheduledTickHandle & Other) const
```

Явное объявление · строки 883–883

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753253"></a>

## UE::StateTree::FScheduledTickHandle::FScheduledTickHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 886 · function

```
UE::StateTree::FScheduledTickHandle::FScheduledTickHandle(uint32 InValue)
```

AST · строки 886–888

```
887 Инициализирует — : Value(InValue)
888 Пустое тело функции.
```

<a id="sym-753254"></a>

## FStateTreeDelegateActiveListeners::FStateTreeDelegateActiveListeners

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 898 · prototype

```
FStateTreeDelegateActiveListeners::FStateTreeDelegateActiveListeners()
```

Явное объявление · строки 898–898

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753255"></a>

## FStateTreeDelegateActiveListeners::~FStateTreeDelegateActiveListeners

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 899 · prototype

```
FStateTreeDelegateActiveListeners::~FStateTreeDelegateActiveListeners()
```

[Разбор связанной реализации](symbols-0752.md#sym-751861)

<a id="sym-753256"></a>

## FStateTreeDelegateActiveListeners::Add

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 902 · prototype

```
void FStateTreeDelegateActiveListeners::Add(const FStateTreeDelegateListener & Listener,FSimpleDelegate Delegate,UE::StateTree::FActiveFrameID FrameID,UE::StateTree::FActiveStateID StateID,FStateTreeIndex16 OwningNodeIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751862)

Комментарий исходника

```
Adds a delegate bound in the editor to the list. Safe to be called during broadcasting.
```

<a id="sym-753257"></a>

## FStateTreeDelegateActiveListeners::Remove

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 905 · prototype

```
void FStateTreeDelegateActiveListeners::Remove(const FStateTreeDelegateListener & Listener)
```

[Разбор связанной реализации](symbols-0752.md#sym-751863)

Комментарий исходника

```
Removes a delegate bound in the editor from the list. Safe to be called during broadcasting.
```

<a id="sym-753258"></a>

## FStateTreeDelegateActiveListeners::RemoveAll

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 908 · prototype

```
void FStateTreeDelegateActiveListeners::RemoveAll(UE::StateTree::FActiveFrameID FrameID)
```

[Разбор связанной реализации](symbols-0752.md#sym-751865)

Комментарий исходника

```
Removes the listener by predicate.
```

<a id="sym-753259"></a>

## FStateTreeDelegateActiveListeners::RemoveAll

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 911 · prototype

```
void FStateTreeDelegateActiveListeners::RemoveAll(UE::StateTree::FActiveStateID StateID)
```

[Разбор связанной реализации](symbols-0752.md#sym-751867)

Комментарий исходника

```
Removes the listener that match.
```

<a id="sym-753260"></a>

## FStateTreeDelegateActiveListeners::BroadcastDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 914 · prototype

```
void FStateTreeDelegateActiveListeners::BroadcastDelegate(const FStateTreeDelegateDispatcher & Dispatcher,const FStateTreeExecutionState & Exec)
```

[Разбор связанной реализации](symbols-0752.md#sym-751869)

Комментарий исходника

```
Broadcasts the listener by predicate.
```

<a id="sym-753261"></a>

## FStateTreeDelegateActiveListeners::RemoveUnbounds

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 917 · prototype

```
void FStateTreeDelegateActiveListeners::RemoveUnbounds()
```

[Разбор связанной реализации](symbols-0752.md#sym-751870)

<a id="sym-753262"></a>

## FStateTreeDelegateActiveListeners::FActiveListener::FActiveListener

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 921 · prototype

```
FStateTreeDelegateActiveListeners::FActiveListener::FActiveListener()
```

Явное объявление · строки 921–921

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753263"></a>

## FStateTreeDelegateActiveListeners::FActiveListener::FActiveListener

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 922 · prototype

```
FStateTreeDelegateActiveListeners::FActiveListener::FActiveListener(const FStateTreeDelegateListener & Listener,FSimpleDelegate InDelegate,UE::StateTree::FActiveFrameID FrameID,UE::StateTree::FActiveStateID StateID,FStateTreeIndex16 OwningNodeIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751860)

<a id="sym-753264"></a>

## FStateTreeDelegateActiveListeners::FActiveListener::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 924 · function

```
bool FStateTreeDelegateActiveListeners::FActiveListener::IsValid() const
```

AST · строки 924–927

```
926 Возвращает Listener.IsValid() && Delegate.IsBound()
```

<a id="sym-753265"></a>

## UE::StateTree::FExecutionFrameHandle::FExecutionFrameHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 949 · prototype

```
UE::StateTree::FExecutionFrameHandle::FExecutionFrameHandle()
```

Явное объявление · строки 949–949

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753266"></a>

## UE::StateTree::FExecutionFrameHandle::FExecutionFrameHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 950 · function

```
UE::StateTree::FExecutionFrameHandle::FExecutionFrameHandle(TNotNull<const UStateTree * > InStateTree,FStateTreeStateHandle InRootState)
```

AST · строки 950–954

```
951 Инициализирует — : StateTree(InStateTree) , RootState(InRootState)
953 Пустое тело функции.
```

<a id="sym-753267"></a>

## UE::StateTree::FExecutionFrameHandle::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 956 · function

```
bool UE::StateTree::FExecutionFrameHandle::IsValid() const
```

AST · строки 956–959

```
958 Возвращает RootState.IsValid() && StateTree != nullptr
```

<a id="sym-753268"></a>

## UE::StateTree::FExecutionFrameHandle::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 961 · function

```
const UStateTree * UE::StateTree::FExecutionFrameHandle::GetStateTree() const
```

AST · строки 961–964

```
963 Возвращает StateTree
```

<a id="sym-753269"></a>

## UE::StateTree::FExecutionFrameHandle::GetRootState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 966 · function

```
FStateTreeStateHandle UE::StateTree::FExecutionFrameHandle::GetRootState() const
```

AST · строки 966–969

```
968 Возвращает RootState
```

<a id="sym-753270"></a>

## FStateTreeExecutionFrame::FStateTreeExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 987 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeExecutionFrame::FStateTreeExecutionFrame()
```

Явное объявление · строки 987–987

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753271"></a>

## FStateTreeExecutionFrame::FStateTreeExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 988 · prototype

```
FStateTreeExecutionFrame::FStateTreeExecutionFrame(const FStateTreeExecutionFrame &)
```

Явное объявление · строки 988–988

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753272"></a>

## FStateTreeExecutionFrame::FStateTreeExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 989 · prototype

```
FStateTreeExecutionFrame::FStateTreeExecutionFrame(FStateTreeExecutionFrame &&)
```

Явное объявление · строки 989–989

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753273"></a>

## FStateTreeExecutionFrame::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 990 · prototype

```
FStateTreeExecutionFrame & FStateTreeExecutionFrame::operator =(const FStateTreeExecutionFrame &)
```

Явное объявление · строки 990–990

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753274"></a>

## FStateTreeExecutionFrame::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 991 · prototype

```
FStateTreeExecutionFrame & FStateTreeExecutionFrame::operator =(FStateTreeExecutionFrame &&)
```

Явное объявление · строки 991–991

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753275"></a>

## FStateTreeExecutionFrame::FStateTreeExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 993 · prototype

```
UE_API FStateTreeExecutionFrame::FStateTreeExecutionFrame(const FRecordedStateTreeExecutionFrame & RecordedExecutionFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751847)

<a id="sym-753276"></a>

## FStateTreeExecutionFrame::IsSameFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 997 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FStateTreeExecutionFrame::IsSameFrame(const FStateTreeExecutionFrame & OtherFrame) const
```

AST · строки 997–1000

```
999 Возвращает StateTree == OtherFrame.StateTree && RootState == OtherFrame.RootState
```

<a id="sym-753277"></a>

## FStateTreeExecutionFrame::HasSameRoot

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1003 · function

```
bool FStateTreeExecutionFrame::HasSameRoot(const FStateTreeExecutionFrame & OtherFrame) const
```

AST · строки 1003–1006

```
1005 Возвращает StateTree == OtherFrame.StateTree && RootState == OtherFrame.RootState
```

<a id="sym-753278"></a>

## FStateTreeExecutionFrame::HasRoot

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1009 · function

```
bool FStateTreeExecutionFrame::HasRoot(const UE::StateTree::FExecutionFrameHandle & FrameHandle) const
```

AST · строки 1009–1012

```
1011 Возвращает StateTree == FrameHandle.GetStateTree() && RootState == FrameHandle.GetRootState()
```

<a id="sym-753279"></a>

## FStateTreeExecutionFrame::HasRoot

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1015 · function

```
bool FStateTreeExecutionFrame::HasRoot(TNotNull<const UStateTree * > InStateTree,FStateTreeStateHandle InRootState) const
```

AST · строки 1015–1018

```
1017 Возвращает StateTree == InStateTree && RootState == InRootState
```

<a id="sym-753280"></a>

## FStateTreeExecutionState::FStateTreeExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1128 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeExecutionState::FStateTreeExecutionState()
```

Явное объявление · строки 1128–1128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753281"></a>

## FStateTreeExecutionState::FStateTreeExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1129 · prototype

```
FStateTreeExecutionState::FStateTreeExecutionState(const FStateTreeExecutionState &)
```

Явное объявление · строки 1129–1129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753282"></a>

## FStateTreeExecutionState::FStateTreeExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1130 · prototype

```
FStateTreeExecutionState::FStateTreeExecutionState(FStateTreeExecutionState &&)
```

Явное объявление · строки 1130–1130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753283"></a>

## FStateTreeExecutionState::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1131 · prototype

```
FStateTreeExecutionState & FStateTreeExecutionState::operator =(const FStateTreeExecutionState &)
```

Явное объявление · строки 1131–1131

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753284"></a>

## FStateTreeExecutionState::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1132 · prototype

```
FStateTreeExecutionState & FStateTreeExecutionState::operator =(FStateTreeExecutionState &&)
```

Явное объявление · строки 1132–1132

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753285"></a>

## FStateTreeExecutionState::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1136 · function

```
void FStateTreeExecutionState::Reset()
```

AST · строки 1136–1139

```
1138 Записывает в *this значение FStateTreeExecutionState()
```

<a id="sym-753286"></a>

## FStateTreeExecutionState::GetActiveStatePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1142 · prototype

```
UE_API UE::StateTree::FActiveStatePath FStateTreeExecutionState::GetActiveStatePath() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751833)

Комментарий исходника

```
@return the unique path of all the active states of all the active execution frames.
```

<a id="sym-753287"></a>

## FStateTreeExecutionState::FindAndRemoveExpiredDelayedTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1146 · function

```
TArray<FStateTreeTransitionDelayedState,TInlineAllocator<8>> FStateTreeExecutionState::FindAndRemoveExpiredDelayedTransitions(const UStateTree * OwnerStateTree,const FStateTreeIndex16 TransitionIndex)
```

AST с фрагментами · строки 1146–1161

```
1148 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FStateTreeTransitionDelayedState, TInlineAllocator<8>> Result;
1150 Цикл — for (TArray<FStateTreeTransitionDelayedState>::TIterator It = DelayedTransitions.CreateIterator(); It; ++It)
1152   Если (It->TimeLeft <= 0.0f && It->StateTree == OwnerStateTree && It->TransitionIndex == TransitionIndex)
1154     Вызывает Result.Emplace(MoveTemp(*It))
1155     Вызывает It.RemoveCurrentSwap()
1159 Возвращает Result
1160 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-753288"></a>

## FStateTreeExecutionState::FindActiveFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1164 · prototype

```
UE_API const FStateTreeExecutionFrame * FStateTreeExecutionState::FindActiveFrame(UE::StateTree::FActiveFrameID FrameID) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751834)

Комментарий исходника

```
@return the active frame that matches the unique frame ID.
```

<a id="sym-753289"></a>

## FStateTreeExecutionState::FindActiveFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1167 · prototype

```
UE_API FStateTreeExecutionFrame * FStateTreeExecutionState::FindActiveFrame(UE::StateTree::FActiveFrameID FrameID)
```

[Разбор связанной реализации](symbols-0752.md#sym-751836)

Комментарий исходника

```
@return the active frame that matches the unique frame ID.
```

<a id="sym-753290"></a>

## FStateTreeExecutionState::IndexOfActiveFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1170 · prototype

```
UE_API int32 FStateTreeExecutionState::IndexOfActiveFrame(UE::StateTree::FActiveFrameID FrameID) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751838)

Комментарий исходника

```
@return the active frame index that matches the unique frame ID.
```

<a id="sym-753291"></a>

## FStateTreeExecutionState::HasScheduledTickRequests

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1173 · function

```
bool FStateTreeExecutionState::HasScheduledTickRequests() const
```

AST · строки 1173–1176

```
1175 Возвращает ScheduledTickRequests.Num() > 0
```

<a id="sym-753292"></a>

## FStateTreeExecutionState::GetScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1179 · function

```
FStateTreeScheduledTick FStateTreeExecutionState::GetScheduledTickRequest() const
```

AST · строки 1179–1182

```
1181 Возвращает HasScheduledTickRequests() ? CachedScheduledTickRequest : FStateTreeScheduledTick()
```

<a id="sym-753293"></a>

## FStateTreeExecutionState::AddScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1185 · prototype

```
UE_API UE::StateTree::FScheduledTickHandle FStateTreeExecutionState::AddScheduledTickRequest(FStateTreeScheduledTick ScheduledTick)
```

[Разбор связанной реализации](symbols-0752.md#sym-751840)

Комментарий исходника

```
Adds a scheduled tick request.
```

<a id="sym-753294"></a>

## FStateTreeExecutionState::UpdateScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1188 · prototype

```
UE_API bool FStateTreeExecutionState::UpdateScheduledTickRequest(UE::StateTree::FScheduledTickHandle Handle,FStateTreeScheduledTick ScheduledTick)
```

[Разбор связанной реализации](symbols-0752.md#sym-751841)

Комментарий исходника

```
Updates the scheduled tick of a previous request.
```

<a id="sym-753295"></a>

## FStateTreeExecutionState::RemoveScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1191 · prototype

```
UE_API bool FStateTreeExecutionState::RemoveScheduledTickRequest(UE::StateTree::FScheduledTickHandle Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751843)

Комментарий исходника

```
Removes a request.
```

<a id="sym-753296"></a>

## FStateTreeExecutionState::CacheScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1194 · prototype

```
UE_API void FStateTreeExecutionState::CacheScheduledTickRequest()
```

[Разбор связанной реализации](symbols-0752.md#sym-751845)

<a id="sym-753297"></a>

## FStateTreeTransitionResult::FStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1310 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeTransitionResult::FStateTreeTransitionResult()
```

Явное объявление · строки 1310–1310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753298"></a>

## FStateTreeTransitionResult::FStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1311 · prototype

```
FStateTreeTransitionResult::FStateTreeTransitionResult(const FStateTreeTransitionResult &)
```

Явное объявление · строки 1311–1311

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753299"></a>

## FStateTreeTransitionResult::FStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1312 · prototype

```
FStateTreeTransitionResult::FStateTreeTransitionResult(FStateTreeTransitionResult &&)
```

Явное объявление · строки 1312–1312

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753300"></a>

## FStateTreeTransitionResult::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1313 · prototype

```
FStateTreeTransitionResult & FStateTreeTransitionResult::operator =(const FStateTreeTransitionResult &)
```

Явное объявление · строки 1313–1313

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753301"></a>

## FStateTreeTransitionResult::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1314 · prototype

```
FStateTreeTransitionResult & FStateTreeTransitionResult::operator =(FStateTreeTransitionResult &&)
```

Явное объявление · строки 1314–1314

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753302"></a>

## FStateTreeTransitionResult::FStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1318 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API FStateTreeTransitionResult::FStateTreeTransitionResult(const FRecordedStateTreeTransitionResult & RecordedTransition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751831)

<a id="sym-753303"></a>

## FStateTreeTransitionResult::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1320 · function

```
void FStateTreeTransitionResult::Reset()
```

AST · строки 1320–1323

```
1322 Записывает в *this значение FStateTreeTransitionResult()
```

<a id="sym-753304"></a>

## FRecordedStateTreeExecutionFrame::FRecordedStateTreeExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1403 · prototype

```
FRecordedStateTreeExecutionFrame::FRecordedStateTreeExecutionFrame()
```

Явное объявление · строки 1403–1403

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753305"></a>

## FRecordedStateTreeExecutionFrame::FRecordedStateTreeExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1405 · prototype

```
UE_API FRecordedStateTreeExecutionFrame::FRecordedStateTreeExecutionFrame(const FStateTreeExecutionFrame & ExecutionFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751848)

<a id="sym-753306"></a>

## FRecordedActiveState::FRecordedActiveState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1433 · prototype

```
FRecordedActiveState::FRecordedActiveState()
```

Явное объявление · строки 1433–1433

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753307"></a>

## FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1459 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult()
```

Явное объявление · строки 1459–1459

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753308"></a>

## FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1460 · prototype

```
FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult(const FRecordedStateTreeTransitionResult &)
```

Явное объявление · строки 1460–1460

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753309"></a>

## FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1461 · prototype

```
FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult(FRecordedStateTreeTransitionResult &&)
```

Явное объявление · строки 1461–1461

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753310"></a>

## FRecordedStateTreeTransitionResult::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1462 · prototype

```
FRecordedStateTreeTransitionResult & FRecordedStateTreeTransitionResult::operator =(const FRecordedStateTreeTransitionResult &)
```

Явное объявление · строки 1462–1462

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753311"></a>

## FRecordedStateTreeTransitionResult::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1463 · prototype

```
FRecordedStateTreeTransitionResult & FRecordedStateTreeTransitionResult::operator =(FRecordedStateTreeTransitionResult &&)
```

Явное объявление · строки 1463–1463

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753312"></a>

## FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionTypes.h, строка 1467 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API FRecordedStateTreeTransitionResult::FRecordedStateTreeTransitionResult(const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751832)

<a id="sym-753313"></a>

## UStateTreeExtension::Link

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExtension.h, строка 21 · function

```
bool UStateTreeExtension::Link(FStateTreeLinker & Linker)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-753314"></a>

## UStateTreeExtension::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExtension.h, строка 27 · function

```
UStateTree * UStateTreeExtension::GetStateTree() const
```

Возвращает результат GetOuterUStateTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает GetOuterUStateTree()
```

<a id="sym-753315"></a>

## UStateTreeFunctionLibrary::SetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeFunctionLibrary.h, строка 22 · prototype

```
UE_API void UStateTreeFunctionLibrary::SetStateTree(FStateTreeReference & Reference,UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751872)

<a id="sym-753316"></a>

## UStateTreeFunctionLibrary::MakeStateTreeReference

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeFunctionLibrary.h, строка 25 · prototype

```
UE_API FStateTreeReference UStateTreeFunctionLibrary::MakeStateTreeReference(UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751873)

<a id="sym-753317"></a>

## UStateTreeFunctionLibrary::K2_SetParametersProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeFunctionLibrary.h, строка 28 · prototype

```
UE_API void UStateTreeFunctionLibrary::K2_SetParametersProperty(FStateTreeReference & Reference,FGuid PropertyID,const int32 & NewValue)
```

[Разбор связанной реализации](symbols-0752.md#sym-751874)

<a id="sym-753318"></a>

## UStateTreeFunctionLibrary::K2_GetParametersProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeFunctionLibrary.h, строка 31 · prototype

```
UE_API void UStateTreeFunctionLibrary::K2_GetParametersProperty(const FStateTreeReference & Reference,FGuid PropertyID,int32 & ReturnValue)
```

[Разбор связанной реализации](symbols-0752.md#sym-751875)

<a id="sym-753319"></a>

## UStateTreeFunctionLibrary::DECLARE_FUNCTION

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeFunctionLibrary.h, строка 34 · prototype

```
UStateTreeFunctionLibrary::DECLARE_FUNCTION(execK2_SetParametersProperty)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-753320"></a>

## UStateTreeFunctionLibrary::DECLARE_FUNCTION

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeFunctionLibrary.h, строка 35 · prototype

```
UStateTreeFunctionLibrary::DECLARE_FUNCTION(execK2_GetParametersProperty)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-753321"></a>

## FStateTreeIndex16::SerializeFromMismatchedTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.cpp, строка 8 · function

```
bool FStateTreeIndex16::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 8–38

```
10 Если (Tag.Type == NAME_UInt16Property)
14   Объявляет — uint16 OldValue = 0;
15   Операция — Slot << OldValue
17   Записывает в *this значение FStateTreeIndex16(OldValue)
18   Возвращает true
20 Иначе
20   Если (Tag.GetType().IsStruct(FStateTreeIndex8::StaticStruct()->GetFName()))
23     Объявляет — FStateTreeIndex8 OldValue;
24     Вызывает FStateTreeIndex8::StaticStruct()->SerializeItem(Slot, &OldValue, nullptr)
26     Объявляет — int32 NewValue = OldValue.AsInt32();
27     Если (!IsValidIndex(NewValue))
29       Записывает в NewValue значение INDEX_NONE
32     Записывает в *this значение FStateTreeIndex16(NewValue)
34     Возвращает true
37 Возвращает false
```

<a id="sym-753322"></a>

## FStateTreeIndex8::SerializeFromMismatchedTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.cpp, строка 41 · function

```
bool FStateTreeIndex8::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 41–61

```
44 Если (Tag.GetType().IsStruct(FStateTreeIndex16::StaticStruct()->GetFName()))
46   Объявляет — FStateTreeIndex16 OldValue;
47   Вызывает FStateTreeIndex16::StaticStruct()->SerializeItem(Slot, &OldValue, nullptr)
49   Объявляет — int32 NewValue = OldValue.AsInt32();
50   Если (!IsValidIndex(NewValue))
52     Записывает в NewValue значение INDEX_NONE
55   Записывает в *this значение FStateTreeIndex8(NewValue)
57   Возвращает true
60 Возвращает false
```

<a id="sym-753323"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 19 · function

```
uint32 GetTypeHash(const FStateTreeIndex16 Index)
```

Возвращает результат GetTypeHash с аргументами Index.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает GetTypeHash(Index.Value)
```

<a id="sym-753324"></a>

## FStateTreeIndex16::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 25 · function

```
bool FStateTreeIndex16::IsValidIndex(const int32 Index)
```

AST · строки 25–28

```
27 Возвращает Index >= 0 && Index < (int32)MAX_uint16
```

<a id="sym-753325"></a>

## FStateTreeIndex16::FStateTreeIndex16

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 30 · prototype

```
FStateTreeIndex16::FStateTreeIndex16()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753326"></a>

## FStateTreeIndex16::FStateTreeIndex16

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 36 · function

```
FStateTreeIndex16::FStateTreeIndex16(const uint16 InIndex)
```

AST · строки 36–38

```
36 Инициализирует — : Value(InIndex)
37 Пустое тело функции.
```

<a id="sym-753327"></a>

## FStateTreeIndex16::FStateTreeIndex16

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 44 · function

```
FStateTreeIndex16::FStateTreeIndex16(const int32 InIndex)
```

AST · строки 44–48

```
46 Вызывает check(InIndex == INDEX_NONE || IsValidIndex(InIndex))
47 Записывает в Value значение InIndex == INDEX_NONE ? InvalidValue : (uint16)InIndex
```

<a id="sym-753328"></a>

## FStateTreeIndex16::FStateTreeIndex16

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 53 · function

```
FStateTreeIndex16::FStateTreeIndex16(const FPropertyBindingIndex16 InIndex)
```

AST · строки 53–55

```
53 Инициализирует — : Value(InIndex.Get())
54 Пустое тело функции.
```

<a id="sym-753329"></a>

## FStateTreeIndex16::operator FPropertyBindingIndex16

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 62 · function

```
FStateTreeIndex16::operator FPropertyBindingIndex16() const
```

Возвращает результат FPropertyBindingIndex16 с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–65

```
64 Возвращает FPropertyBindingIndex16(Value)
```

<a id="sym-753330"></a>

## FStateTreeIndex16::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 68 · function

```
uint16 FStateTreeIndex16::Get() const
```

AST · строки 68–68

```
68 Возвращает Value
```

<a id="sym-753331"></a>

## FStateTreeIndex16::AsInt32

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 71 · function

```
int32 FStateTreeIndex16::AsInt32() const
```

AST · строки 71–71

```
71 Возвращает Value == InvalidValue ? INDEX_NONE : Value
```

<a id="sym-753332"></a>

## FStateTreeIndex16::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 74 · function

```
bool FStateTreeIndex16::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда InvalidValue.

AST · строки 74–74

```
74 Возвращает Value != InvalidValue
```

<a id="sym-753333"></a>

## FStateTreeIndex16::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 76 · function

```
bool FStateTreeIndex16::operator ==(const FStateTreeIndex16 & RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 76–76

```
76 Возвращает Value == RHS.Value
```

<a id="sym-753334"></a>

## FStateTreeIndex16::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 77 · function

```
bool FStateTreeIndex16::operator !=(const FStateTreeIndex16 & RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 77–77

```
77 Возвращает Value != RHS.Value
```

<a id="sym-753335"></a>

## FStateTreeIndex16::SerializeFromMismatchedTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 79 · prototype

```
UE_API bool FStateTreeIndex16::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0754.md#sym-753321)

<a id="sym-753336"></a>

## FStateTreeIndex8::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 105 · function

```
bool FStateTreeIndex8::IsValidIndex(const int32 Index)
```

AST · строки 105–108

```
107 Возвращает Index >= 0 && Index < (int32)MAX_uint8
```

<a id="sym-753337"></a>

## FStateTreeIndex8::FStateTreeIndex8

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 110 · prototype

```
FStateTreeIndex8::FStateTreeIndex8()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753338"></a>

## FStateTreeIndex8::FStateTreeIndex8

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 112 · function

```
FStateTreeIndex8::FStateTreeIndex8(const int32 InIndex)
```

AST · строки 112–116

```
114 Вызывает check(InIndex == INDEX_NONE || IsValidIndex(InIndex))
115 Записывает в Value значение InIndex == INDEX_NONE ? InvalidValue : (uint8)InIndex
```

<a id="sym-753339"></a>

## FStateTreeIndex8::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 119 · function

```
uint8 FStateTreeIndex8::Get() const
```

AST · строки 119–119

```
119 Возвращает Value
```

<a id="sym-753340"></a>

## FStateTreeIndex8::AsInt32

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 122 · function

```
int32 FStateTreeIndex8::AsInt32() const
```

AST · строки 122–122

```
122 Возвращает Value == InvalidValue ? INDEX_NONE : Value
```

<a id="sym-753341"></a>

## FStateTreeIndex8::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 125 · function

```
bool FStateTreeIndex8::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда InvalidValue.

AST · строки 125–125

```
125 Возвращает Value != InvalidValue
```

<a id="sym-753342"></a>

## FStateTreeIndex8::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 127 · function

```
bool FStateTreeIndex8::operator ==(const FStateTreeIndex8 & RHS) const
```

Результат определяет оператор == для левого операнда Value и правого операнда RHS.Value.

AST · строки 127–127

```
127 Возвращает Value == RHS.Value
```

<a id="sym-753343"></a>

## FStateTreeIndex8::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 128 · function

```
bool FStateTreeIndex8::operator !=(const FStateTreeIndex8 & RHS) const
```

Результат определяет оператор != для левого операнда Value и правого операнда RHS.Value.

AST · строки 128–128

```
128 Возвращает Value != RHS.Value
```

<a id="sym-753344"></a>

## FStateTreeIndex8::SerializeFromMismatchedTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeIndexTypes.h, строка 130 · prototype

```
UE_API bool FStateTreeIndex8::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0754.md#sym-753322)

<a id="sym-753345"></a>

## FStateTreeInstanceObjectWrapper::FStateTreeInstanceObjectWrapper

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 17 · prototype

```
FStateTreeInstanceObjectWrapper::FStateTreeInstanceObjectWrapper()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753346"></a>

## FStateTreeInstanceObjectWrapper::FStateTreeInstanceObjectWrapper

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 18 · function

```
FStateTreeInstanceObjectWrapper::FStateTreeInstanceObjectWrapper(UObject * Object)
```

AST · строки 18–20

```
19 Инициализирует — : InstanceObject(Object)
20 Пустое тело функции.
```

<a id="sym-753347"></a>

## UE::StateTree::InstanceData::FInstanceContainer::FInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 34 · prototype

```
UE::StateTree::InstanceData::FInstanceContainer::FInstanceContainer()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753348"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Init

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 44 · prototype

```
UE_API void UE::StateTree::InstanceData::FInstanceContainer::Init(TNotNull<UObject * > InOwner,const FInstanceContainer & InStructs,FAddArgs Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751878)

Комментарий исходника

```
Initializes the array with specified items.
```

<a id="sym-753349"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Init

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 46 · prototype

```
UE_API void UE::StateTree::InstanceData::FInstanceContainer::Init(TNotNull<UObject * > InOwner,TConstArrayView<FInstancedStruct> InStructs,FAddArgs Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751879)

Комментарий исходника

```
Initializes the array with specified items.
```

<a id="sym-753350"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Init

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 48 · prototype

```
UE_API void UE::StateTree::InstanceData::FInstanceContainer::Init(TNotNull<UObject * > InOwner,TConstArrayView<FConstStructView> InStructs,FAddArgs Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751880)

Комментарий исходника

```
Initializes the array with specified items.
```

<a id="sym-753351"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Append

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 50 · prototype

```
UE_API int32 UE::StateTree::InstanceData::FInstanceContainer::Append(TNotNull<UObject * > InOwner,const FInstanceContainer & InStructs,FAddArgs Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751881)

Комментарий исходника

```
Append the specified items to the array.
```

<a id="sym-753352"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Append

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 52 · prototype

```
UE_API int32 UE::StateTree::InstanceData::FInstanceContainer::Append(TNotNull<UObject * > InOwner,TConstArrayView<FInstancedStruct> InStructs,FAddArgs Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751882)

Комментарий исходника

```
Append the specified items to the array.
```

<a id="sym-753353"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Append

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 54 · prototype

```
UE_API int32 UE::StateTree::InstanceData::FInstanceContainer::Append(TNotNull<UObject * > InOwner,TConstArrayView<FConstStructView> InStructs,FAddArgs Args)
```

[Разбор связанной реализации](symbols-0752.md#sym-751883)

Комментарий исходника

```
Append the specified items to the array.
```

<a id="sym-753354"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Num

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 57 · function

```
int32 UE::StateTree::InstanceData::FInstanceContainer::Num() const
```

Возвращает результат InstanceStructs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает InstanceStructs.Num()
```

<a id="sym-753355"></a>

## UE::StateTree::InstanceData::FInstanceContainer::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 63 · function

```
bool UE::StateTree::InstanceData::FInstanceContainer::IsValidIndex(const int32 Index) const
```

Возвращает результат InstanceStructs.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает InstanceStructs.IsValidIndex(Index)
```

<a id="sym-753356"></a>

## UE::StateTree::InstanceData::FInstanceContainer::IsObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 69 · function

```
bool UE::StateTree::InstanceData::FInstanceContainer::IsObject(const int32 Index) const
```

AST · строки 69–72

```
71 Возвращает InstanceStructs[Index].GetScriptStruct() == TBaseStructure<FStateTreeInstanceObjectWrapper>::Get()
```

<a id="sym-753357"></a>

## UE::StateTree::InstanceData::FInstanceContainer::GetStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 75 · function

```
FConstStructView UE::StateTree::InstanceData::FInstanceContainer::GetStruct(const int32 Index) const
```

Возвращает результат индексирования InstanceStructs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа InstanceStructs.

AST · строки 75–78

```
77 Возвращает InstanceStructs[Index]
```

<a id="sym-753358"></a>

## UE::StateTree::InstanceData::FInstanceContainer::GetMutableStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 81 · function

```
FStructView UE::StateTree::InstanceData::FInstanceContainer::GetMutableStruct(const int32 Index)
```

Возвращает результат индексирования InstanceStructs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа InstanceStructs.

AST · строки 81–84

```
83 Возвращает InstanceStructs[Index]
```

<a id="sym-753359"></a>

## UE::StateTree::InstanceData::FInstanceContainer::GetObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 87 · function

```
const UObject * UE::StateTree::InstanceData::FInstanceContainer::GetObject(const int32 Index) const
```

AST · строки 87–91

```
89 Объявляет — const FStateTreeInstanceObjectWrapper& Wrapper = InstanceStructs[Index].Get<const FStateTreeInstanceObjectWrapper>();
90 Возвращает Wrapper.InstanceObject
```

<a id="sym-753360"></a>

## UE::StateTree::InstanceData::FInstanceContainer::GetMutableObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 94 · function

```
UObject * UE::StateTree::InstanceData::FInstanceContainer::GetMutableObject(const int32 Index) const
```

AST · строки 94–98

```
96 Объявляет — const FStateTreeInstanceObjectWrapper& Wrapper = InstanceStructs[Index].Get<const FStateTreeInstanceObjectWrapper>();
97 Возвращает Wrapper.InstanceObject
```

<a id="sym-753361"></a>

## UE::StateTree::InstanceData::FInstanceContainer::AreAllInstancesValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 101 · prototype

```
UE_API bool UE::StateTree::InstanceData::FInstanceContainer::AreAllInstancesValid() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751884)

Комментарий исходника

```
@return true if all instances are valid.
```

<a id="sym-753362"></a>

## UE::StateTree::InstanceData::FInstanceContainer::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 104 · function

```
void UE::StateTree::InstanceData::FInstanceContainer::Reset()
```

Передаёт управление InstanceStructs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает InstanceStructs.Reset()
```

<a id="sym-753363"></a>

## UE::StateTree::InstanceData::FInstanceContainer::GetAllocatedMemory

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 110 · prototype

```
UE_API int32 UE::StateTree::InstanceData::FInstanceContainer::GetAllocatedMemory() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751885)

Комментарий исходника

```
Returns the estimated memory allocated by the container.
```

<a id="sym-753364"></a>

## UE::StateTree::InstanceData::FInstanceContainer::begin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 116 · function

```
FIterator UE::StateTree::InstanceData::FInstanceContainer::begin()
```

Возвращает результат InstanceStructs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает InstanceStructs.begin()
```

<a id="sym-753365"></a>

## UE::StateTree::InstanceData::FInstanceContainer::end

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 120 · function

```
FIterator UE::StateTree::InstanceData::FInstanceContainer::end()
```

Возвращает результат InstanceStructs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает InstanceStructs.end()
```

<a id="sym-753366"></a>

## UE::StateTree::InstanceData::FInstanceContainer::begin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 125 · function

```
FConstIterator UE::StateTree::InstanceData::FInstanceContainer::begin() const
```

Возвращает результат InstanceStructs.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает InstanceStructs.begin()
```

<a id="sym-753367"></a>

## UE::StateTree::InstanceData::FInstanceContainer::end

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceContainer.h, строка 129 · function

```
FConstIterator UE::StateTree::InstanceData::FInstanceContainer::end() const
```

Возвращает результат InstanceStructs.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает InstanceStructs.end()
```

<a id="sym-753368"></a>

## UE::StateTree::InstanceData::GetDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 33 · prototype

```
UE_API FStateTreeDataView UE::StateTree::InstanceData::GetDataView(FStateTreeInstanceStorage & InstanceStorage,FStateTreeInstanceStorage * SharedInstanceStorage,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle & Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751897)

Комментарий исходника

```
@return data view of the specified handle relative to the given frame.
```

<a id="sym-753369"></a>

## UE::StateTree::InstanceData::GetDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 40 · function

```
FStateTreeDataView UE::StateTree::InstanceData::GetDataView(FStateTreeInstanceStorage & InstanceStorage,FStateTreeInstanceStorage * SharedInstanceStorage,const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle & Handle)
```

Возвращает результат GetDataView с аргументами InstanceStorage, SharedInstanceStorage, CurrentFrame, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–48

```
47 Возвращает GetDataView(InstanceStorage, SharedInstanceStorage, CurrentFrame, Handle)
```

<a id="sym-753370"></a>

## UE::StateTree::InstanceData::GetDataViewOrTemporary

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 51 · prototype

```
UE_API FStateTreeDataView UE::StateTree::InstanceData::GetDataViewOrTemporary(FStateTreeInstanceStorage & InstanceStorage,FStateTreeInstanceStorage * SharedInstanceStorage,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle & Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751898)

Комментарий исходника

```
@return data view of the specified handle relative to the given frame, or tries to find a matching temporary instance.
```

<a id="sym-753371"></a>

## UE::StateTree::InstanceData::GetDataViewOrTemporary

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 58 · function

```
FStateTreeDataView UE::StateTree::InstanceData::GetDataViewOrTemporary(FStateTreeInstanceStorage & InstanceStorage,FStateTreeInstanceStorage * SharedInstanceStorage,const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle & Handle)
```

Возвращает результат GetDataViewOrTemporary с аргументами InstanceStorage, SharedInstanceStorage, CurrentFrame, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–66

```
65 Возвращает GetDataViewOrTemporary(InstanceStorage, SharedInstanceStorage, CurrentFrame, Handle)
```

<a id="sym-753372"></a>

## UE::StateTree::InstanceData::DoesRequireExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 74 · prototype

```
UE_API bool UE::StateTree::InstanceData::DoesRequireExecutionContext(EStateTreeDataSourceType SourceType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751899)

Комментарий исходника

```
Check if a data source type requires FStateTreeExecutionContext to access.
Sources that require execution context include context data, external data, and evaluation scope data.
@param SourceType The data source type to check.
@return true if the source requires a full FStateTreeExecutionContext to access.
```

<a id="sym-753373"></a>

## UE::StateTree::InstanceData::DoesRequireInstanceStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 81 · prototype

```
UE_API bool UE::StateTree::InstanceData::DoesRequireInstanceStorage(EStateTreeDataSourceType SourceType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751900)

Комментарий исходника

```
Check if a data source type can be access from the UE::StateTree::InstanceData::GetDataView function.
@param SourceType The data source type to check.
@return true if the source doesn't requires anything other than the provided arguments.
```

<a id="sym-753374"></a>

## FStateTreeTemporaryInstanceData::FStateTreeTemporaryInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 93 · prototype

```
FStateTreeTemporaryInstanceData::FStateTreeTemporaryInstanceData()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753375"></a>

## FStateTreeTemporaryInstanceData::FStateTreeTemporaryInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 96 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeTemporaryInstanceData::FStateTreeTemporaryInstanceData(const FStateTreeTemporaryInstanceData & Other)
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753376"></a>

## FStateTreeTemporaryInstanceData::FStateTreeTemporaryInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 97 · prototype

```
FStateTreeTemporaryInstanceData::FStateTreeTemporaryInstanceData(FStateTreeTemporaryInstanceData && Other)
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753377"></a>

## FStateTreeTemporaryInstanceData::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 98 · prototype

```
FStateTreeTemporaryInstanceData & FStateTreeTemporaryInstanceData::operator =(FStateTreeTemporaryInstanceData const & Other)
```

Явное объявление · строки 98–98

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753378"></a>

## FStateTreeTemporaryInstanceData::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 99 · prototype

```
FStateTreeTemporaryInstanceData & FStateTreeTemporaryInstanceData::operator =(FStateTreeTemporaryInstanceData && Other)
```

Явное объявление · строки 99–99

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753379"></a>

## FStateTreeInstanceStorageCustomVersion::FStateTreeInstanceStorageCustomVersion

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 143 · prototype

```
FStateTreeInstanceStorageCustomVersion::FStateTreeInstanceStorageCustomVersion()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753380"></a>

## FStateTreeInstanceStorage::FStateTreeInstanceStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 163 · prototype

```
UE_API FStateTreeInstanceStorage::FStateTreeInstanceStorage()
```

[Разбор связанной реализации](symbols-0752.md#sym-751892)

<a id="sym-753381"></a>

## FStateTreeInstanceStorage::FStateTreeInstanceStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 164 · prototype

```
UE_API FStateTreeInstanceStorage::FStateTreeInstanceStorage(const FStateTreeInstanceStorage & Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751901)

<a id="sym-753382"></a>

## FStateTreeInstanceStorage::FStateTreeInstanceStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 165 · prototype

```
UE_API FStateTreeInstanceStorage::FStateTreeInstanceStorage(FStateTreeInstanceStorage && Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751902)

<a id="sym-753383"></a>

## FStateTreeInstanceStorage::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 167 · prototype

```
UE_API FStateTreeInstanceStorage & FStateTreeInstanceStorage::operator =(const FStateTreeInstanceStorage & Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751903)

<a id="sym-753384"></a>

## FStateTreeInstanceStorage::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 168 · prototype

```
UE_API FStateTreeInstanceStorage & FStateTreeInstanceStorage::operator =(FStateTreeInstanceStorage && Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751904)

<a id="sym-753385"></a>

## FStateTreeInstanceStorage::GetMutableEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 171 · function

```
FStateTreeEventQueue & FStateTreeInstanceStorage::GetMutableEventQueue()
```

Границы Ctags · строки 171–174

```
173 Возвращает *EventQueue
```

<a id="sym-753386"></a>

## FStateTreeInstanceStorage::GetEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 177 · function

```
const FStateTreeEventQueue & FStateTreeInstanceStorage::GetEventQueue() const
```

Границы Ctags · строки 177–180

```
179 Возвращает *EventQueue
```

<a id="sym-753387"></a>

## FStateTreeInstanceStorage::IsOwningEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 183 · function

```
bool FStateTreeInstanceStorage::IsOwningEventQueue() const
```

AST · строки 183–186

```
185 Возвращает bIsOwningEventQueue
```

<a id="sym-753388"></a>

## FStateTreeInstanceStorage::GetSharedMutableEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 189 · function

```
const TSharedRef<FStateTreeEventQueue> & FStateTreeInstanceStorage::GetSharedMutableEventQueue()
```

Границы Ctags · строки 189–192

```
191 Возвращает EventQueue
```

<a id="sym-753389"></a>

## FStateTreeInstanceStorage::SetSharedEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 195 · prototype

```
UE_API void FStateTreeInstanceStorage::SetSharedEventQueue(const TSharedRef<FStateTreeEventQueue> & InSharedEventQueue)
```

[Разбор связанной реализации](symbols-0752.md#sym-751905)

Комментарий исходника

```
Sets event queue from another storage. Marks the event queue not owned.
```

<a id="sym-753390"></a>

## FStateTreeInstanceStorage::AddTransitionRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 202 · prototype

```
UE_API void FStateTreeInstanceStorage::AddTransitionRequest(const UObject * Owner,const FStateTreeTransitionRequest & Request)
```

[Разбор связанной реализации](symbols-0752.md#sym-751906)

Комментарий исходника

```
Buffers a transition request to be sent to the State Tree.
@param Owner Optional pointer to an owner UObject that is used for logging errors.
@param Request transition to request.
```

<a id="sym-753391"></a>

## FStateTreeInstanceStorage::MarkDelegateAsBroadcasted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 205 · prototype

```
UE_API void FStateTreeInstanceStorage::MarkDelegateAsBroadcasted(const FStateTreeDelegateDispatcher & Dispatcher)
```

[Разбор связанной реализации](symbols-0752.md#sym-751907)

Комментарий исходника

```
Marks delegate as broadcasted. Use for transitions.
```

<a id="sym-753392"></a>

## FStateTreeInstanceStorage::IsDelegateBroadcasted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 208 · prototype

```
UE_API bool FStateTreeInstanceStorage::IsDelegateBroadcasted(const FStateTreeDelegateDispatcher & Dispatcher) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751908)

Комментарий исходника

```
@return true if a delegate was broadcasted.
```

<a id="sym-753393"></a>

## FStateTreeInstanceStorage::ResetBroadcastedDelegates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 211 · prototype

```
UE_API void FStateTreeInstanceStorage::ResetBroadcastedDelegates()
```

Комментарий исходника

```
Resets the list of broadcasted delegates.
```

<a id="sym-753394"></a>

## FStateTreeInstanceStorage::StealBroadcastedDelegates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 214 · prototype

```
UE_API TArray<FStateTreeDelegateDispatcher> FStateTreeInstanceStorage::StealBroadcastedDelegates()
```

[Разбор связанной реализации](symbols-0752.md#sym-751909)

Комментарий исходника

```
Resets the list of broadcasted delegates and returns it's copy.
```

<a id="sym-753395"></a>

## FStateTreeInstanceStorage::HasBroadcastedDelegates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 217 · prototype

```
UE_API bool FStateTreeInstanceStorage::HasBroadcastedDelegates() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751910)

Комментарий исходника

```
@return true if there's any broadcasted delegates.
```

<a id="sym-753396"></a>

## FStateTreeInstanceStorage::GetTransitionRequests

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 220 · function

```
TConstArrayView<FStateTreeTransitionRequest> FStateTreeInstanceStorage::GetTransitionRequests() const
```

AST · строки 220–223

```
222 Возвращает TransitionRequests
```

<a id="sym-753397"></a>

## FStateTreeInstanceStorage::ResetTransitionRequests

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 226 · prototype

```
UE_API void FStateTreeInstanceStorage::ResetTransitionRequests()
```

[Разбор связанной реализации](symbols-0752.md#sym-751911)

Комментарий исходника

```
Reset all pending transition requests.
```

<a id="sym-753398"></a>

## FStateTreeInstanceStorage::AreAllInstancesValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 229 · prototype

```
UE_API bool FStateTreeInstanceStorage::AreAllInstancesValid() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751912)

Комментарий исходника

```
@return true if all instances are valid.
```

<a id="sym-753399"></a>

## FStateTreeInstanceStorage::Num

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 232 · function

```
int32 FStateTreeInstanceStorage::Num() const
```

Возвращает результат InstanceStructs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает InstanceStructs.Num()
```

<a id="sym-753400"></a>

## FStateTreeInstanceStorage::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 238 · function

```
bool FStateTreeInstanceStorage::IsValidIndex(const int32 Index) const
```

Возвращает результат InstanceStructs.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает InstanceStructs.IsValidIndex(Index)
```

<a id="sym-753401"></a>

## FStateTreeInstanceStorage::IsObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 244 · function

```
bool FStateTreeInstanceStorage::IsObject(const int32 Index) const
```

AST · строки 244–247

```
246 Возвращает InstanceStructs[Index].GetScriptStruct() == TBaseStructure<FStateTreeInstanceObjectWrapper>::Get()
```

<a id="sym-753402"></a>

## FStateTreeInstanceStorage::GetStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 250 · function

```
FConstStructView FStateTreeInstanceStorage::GetStruct(const int32 Index) const
```

Возвращает результат индексирования InstanceStructs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа InstanceStructs.

AST · строки 250–253

```
252 Возвращает InstanceStructs[Index]
```

<a id="sym-753403"></a>

## FStateTreeInstanceStorage::GetMutableStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 256 · function

```
FStructView FStateTreeInstanceStorage::GetMutableStruct(const int32 Index)
```

Возвращает результат индексирования InstanceStructs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа InstanceStructs.

AST · строки 256–259

```
258 Возвращает InstanceStructs[Index]
```

<a id="sym-753404"></a>

## FStateTreeInstanceStorage::GetObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 262 · function

```
const UObject * FStateTreeInstanceStorage::GetObject(const int32 Index) const
```

AST · строки 262–266

```
264 Объявляет — const FStateTreeInstanceObjectWrapper& Wrapper = InstanceStructs[Index].Get<const FStateTreeInstanceObjectWrapper>();
265 Возвращает Wrapper.InstanceObject
```

<a id="sym-753405"></a>

## FStateTreeInstanceStorage::GetMutableObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 269 · function

```
UObject * FStateTreeInstanceStorage::GetMutableObject(const int32 Index) const
```

AST · строки 269–273

```
271 Объявляет — const FStateTreeInstanceObjectWrapper& Wrapper = InstanceStructs[Index].Get<const FStateTreeInstanceObjectWrapper>();
272 Возвращает Wrapper.InstanceObject
```

<a id="sym-753406"></a>

## FStateTreeInstanceStorage::GetExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 276 · function

```
const FStateTreeExecutionState & FStateTreeInstanceStorage::GetExecutionState() const
```

Границы Ctags · строки 276–279

```
278 Возвращает ExecutionState
```

<a id="sym-753407"></a>

## FStateTreeInstanceStorage::GetMutableExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 282 · function

```
FStateTreeExecutionState & FStateTreeInstanceStorage::GetMutableExecutionState()
```

Границы Ctags · строки 282–285

```
284 Возвращает ExecutionState
```

<a id="sym-753408"></a>

## FStateTreeInstanceStorage::GetExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 288 · function

```
const UE::StateTree::InstanceData::FInstanceContainer & FStateTreeInstanceStorage::GetExecutionRuntimeData() const
```

Границы Ctags · строки 288–291

```
290 Возвращает ExecutionRuntimeData
```

<a id="sym-753409"></a>

## FStateTreeInstanceStorage::GetExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 294 · function

```
UE::StateTree::InstanceData::FInstanceContainer & FStateTreeInstanceStorage::GetExecutionRuntimeData()
```

Границы Ctags · строки 294–297

```
296 Возвращает ExecutionRuntimeData
```

<a id="sym-753410"></a>

## FStateTreeInstanceStorage::AddExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 303 · prototype

```
UE_API int32 FStateTreeInstanceStorage::AddExecutionRuntimeData(TNotNull<UObject * > Owner,UE::StateTree::FExecutionFrameHandle FrameHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751913)

Комментарий исходника

```
Add or reuse the execution runtime data for the state tree.
Return the base index for the execution runtime data.
```

<a id="sym-753411"></a>

## FStateTreeInstanceStorage::AddTemporaryInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 309 · prototype

```
UE_API FStructView FStateTreeInstanceStorage::AddTemporaryInstance(UObject & InOwner,const FStateTreeExecutionFrame & Frame,const FStateTreeIndex16 OwnerNodeIndex,const FStateTreeDataHandle DataHandle,FConstStructView NewInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751915)

Комментарий исходника

```
Adds temporary instance data associated with specified frame and data handle.
@returns mutable struct view to the instance.
```

<a id="sym-753412"></a>

## FStateTreeInstanceStorage::RemoveTemporaryInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 312 · prototype

```
UE_API void FStateTreeInstanceStorage::RemoveTemporaryInstance(const UE::StateTree::FActiveFrameID FrameID,const FStateTreeIndex16 OwnerNodeIndex,const FStateTreeDataHandle DataHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751917)

Комментарий исходника

```
Removes a temporary instance data associated with specified frame and data handle.
```

<a id="sym-753413"></a>

## FStateTreeInstanceStorage::GetMutableTemporaryStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 315 · function

```
FStructView FStateTreeInstanceStorage::GetMutableTemporaryStruct(const FStateTreeExecutionFrame & Frame,const FStateTreeDataHandle DataHandle)
```

Возвращает результат GetMutableTemporaryStruct с аргументами Frame.FrameID, DataHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–315

```
315 Возвращает GetMutableTemporaryStruct(Frame.FrameID, DataHandle)
```

<a id="sym-753414"></a>

## FStateTreeInstanceStorage::GetMutableTemporaryStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 318 · prototype

```
UE_API FStructView FStateTreeInstanceStorage::GetMutableTemporaryStruct(UE::StateTree::FActiveFrameID FrameID,const FStateTreeDataHandle DataHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751919)

Комментарий исходника

```
@returns mutable view to the specified instance data, or invalid view if not found.
```

<a id="sym-753415"></a>

## FStateTreeInstanceStorage::GetMutableTemporaryObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 321 · function

```
UObject * FStateTreeInstanceStorage::GetMutableTemporaryObject(const FStateTreeExecutionFrame & Frame,const FStateTreeDataHandle DataHandle)
```

Возвращает результат GetMutableTemporaryObject с аргументами Frame.FrameID, DataHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает GetMutableTemporaryObject(Frame.FrameID, DataHandle)
```

<a id="sym-753416"></a>

## FStateTreeInstanceStorage::GetMutableTemporaryObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 324 · prototype

```
UE_API UObject * FStateTreeInstanceStorage::GetMutableTemporaryObject(UE::StateTree::FActiveFrameID FrameID,const FStateTreeDataHandle DataHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751921)

Комментарий исходника

```
@returns mutable pointer to the specified instance data object, or invalid view if not found. Will check() if called on non-object data.
```

<a id="sym-753417"></a>

## FStateTreeInstanceStorage::ResetTemporaryInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 327 · prototype

```
UE_API void FStateTreeInstanceStorage::ResetTemporaryInstances()
```

[Разбор связанной реализации](symbols-0752.md#sym-751923)

Комментарий исходника

```
Empties the temporary instances.
```

<a id="sym-753418"></a>

## FStateTreeInstanceStorage::GetMutableTemporaryInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 330 · function

```
TArrayView<FStateTreeTemporaryInstanceData> FStateTreeInstanceStorage::GetMutableTemporaryInstances()
```

AST · строки 330–333

```
332 Возвращает TemporaryInstances
```

<a id="sym-753419"></a>

## FStateTreeInstanceStorage::SetGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 336 · prototype

```
UE_API void FStateTreeInstanceStorage::SetGlobalParameters(FConstStructView Parameters)
```

[Разбор связанной реализации](symbols-0752.md#sym-751925)

Комментарий исходника

```
Stores copy of provided parameters as State Tree global parameters.
```

<a id="sym-753420"></a>

## FStateTreeInstanceStorage::SetGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 339 · prototype

```
UE_API void FStateTreeInstanceStorage::SetGlobalParameters(const FInstancedPropertyBag & Parameters)
```

[Разбор связанной реализации](symbols-0752.md#sym-751924)

<a id="sym-753421"></a>

## FStateTreeInstanceStorage::GetGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 342 · function

```
FConstStructView FStateTreeInstanceStorage::GetGlobalParameters() const
```

AST · строки 342–345

```
344 Возвращает GlobalParameters
```

<a id="sym-753422"></a>

## FStateTreeInstanceStorage::GetMutableGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 348 · function

```
FStructView FStateTreeInstanceStorage::GetMutableGlobalParameters()
```

AST · строки 348–351

```
350 Возвращает GlobalParameters
```

<a id="sym-753423"></a>

## FStateTreeInstanceStorage::GenerateUniqueId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 354 · prototype

```
UE_API uint32 FStateTreeInstanceStorage::GenerateUniqueId()
```

[Разбор связанной реализации](symbols-0752.md#sym-751926)

Комментарий исходника

```
@return a unique number used to make active frame id and active state id.
```

<a id="sym-753424"></a>

## FStateTreeInstanceStorage::AddStructReferencedObjects

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 357 · prototype

```
UE_API void FStateTreeInstanceStorage::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0752.md#sym-751927)

Комментарий исходника

```
Note, called by FStateTreeInstanceData.
```

<a id="sym-753425"></a>

## FStateTreeInstanceStorage::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 360 · prototype

```
UE_API void FStateTreeInstanceStorage::Reset()
```

[Разбор связанной реализации](symbols-0752.md#sym-751928)

Комментарий исходника

```
Resets the storage to initial state.
```

<a id="sym-753426"></a>

## FStateTreeInstanceStorage::AcquireReadAccess

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 363 · prototype

```
UE_API void FStateTreeInstanceStorage::AcquireReadAccess()
```

[Разбор связанной реализации](symbols-0752.md#sym-751929)

Комментарий исходника

```
Start the invalid multithreading read-only access detection.
```

<a id="sym-753427"></a>

## FStateTreeInstanceStorage::ReleaseReadAccess

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 366 · prototype

```
UE_API void FStateTreeInstanceStorage::ReleaseReadAccess()
```

[Разбор связанной реализации](symbols-0752.md#sym-751930)

Комментарий исходника

```
Stop the multitheading read-only access detection.
```

<a id="sym-753428"></a>

## FStateTreeInstanceStorage::AcquireWriteAccess

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 369 · prototype

```
UE_API void FStateTreeInstanceStorage::AcquireWriteAccess()
```

[Разбор связанной реализации](symbols-0752.md#sym-751931)

Комментарий исходника

```
Start the invalid multithreading write access detection.
```

<a id="sym-753429"></a>

## FStateTreeInstanceStorage::ReleaseWriteAccess

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 372 · prototype

```
UE_API void FStateTreeInstanceStorage::ReleaseWriteAccess()
```

[Разбор связанной реализации](symbols-0752.md#sym-751932)

Комментарий исходника

```
Stop the multitheading write access detection.
```

<a id="sym-753430"></a>

## FStateTreeInstanceStorage::GetRuntimeValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 375 · prototype

```
UE_API UE::StateTree::Debug::FRuntimeValidation FStateTreeInstanceStorage::GetRuntimeValidation() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751933)

Комментарий исходника

```
Get the data used at runtime to confirm the inner working of the StateTree.
```

<a id="sym-753431"></a>

## FStateTreeInstanceStorage::UE_MT_DECLARE_MRSW_RECURSIVE_ACCESS_DETECTOR

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 437 · prototype

```
FStateTreeInstanceStorage::UE_MT_DECLARE_MRSW_RECURSIVE_ACCESS_DETECTOR(AccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1948)

Комментарий исходника

```
Used to detect if we are using the instance data on multiple threads in a safe way.
The instance data supports multiple reader threads or a single writer thread.
The detector supports recursive access.
```

<a id="sym-753432"></a>

## FStateTreeInstanceData::FStateTreeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 462 · prototype

```
UE_API FStateTreeInstanceData::FStateTreeInstanceData()
```

[Разбор связанной реализации](symbols-0752.md#sym-751934)

<a id="sym-753433"></a>

## FStateTreeInstanceData::FStateTreeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 463 · prototype

```
UE_API FStateTreeInstanceData::FStateTreeInstanceData(const FStateTreeInstanceData & Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751935)

<a id="sym-753434"></a>

## FStateTreeInstanceData::FStateTreeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 464 · prototype

```
UE_API FStateTreeInstanceData::FStateTreeInstanceData(FStateTreeInstanceData && Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751936)

<a id="sym-753435"></a>

## FStateTreeInstanceData::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 466 · prototype

```
UE_API FStateTreeInstanceData & FStateTreeInstanceData::operator =(const FStateTreeInstanceData & Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751937)

<a id="sym-753436"></a>

## FStateTreeInstanceData::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 467 · prototype

```
UE_API FStateTreeInstanceData & FStateTreeInstanceData::operator =(FStateTreeInstanceData && Other)
```

[Разбор связанной реализации](symbols-0752.md#sym-751938)

<a id="sym-753437"></a>

## FStateTreeInstanceData::~FStateTreeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 469 · prototype

```
UE_API FStateTreeInstanceData::~FStateTreeInstanceData()
```

[Разбор связанной реализации](symbols-0752.md#sym-751939)

<a id="sym-753438"></a>

## FStateTreeInstanceData::Init

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 479 · prototype

```
UE_API void FStateTreeInstanceData::Init(UObject & InOwner,TConstArrayView<FInstancedStruct> InStructs,FAddArgs Args=FAddArgs::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751960)

Комментарий исходника

```
Initializes the array with specified items.
```

<a id="sym-753439"></a>

## FStateTreeInstanceData::Init

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 480 · prototype

```
UE_API void FStateTreeInstanceData::Init(UObject & InOwner,TConstArrayView<FConstStructView> InStructs,FAddArgs Args=FAddArgs::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751961)

<a id="sym-753440"></a>

## FStateTreeInstanceData::Append

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 483 · prototype

```
UE_API void FStateTreeInstanceData::Append(UObject & InOwner,TConstArrayView<FInstancedStruct> InStructs,FAddArgs Args=FAddArgs::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751962)

Комментарий исходника

```
Appends new items to the instance.
```

<a id="sym-753441"></a>

## FStateTreeInstanceData::Append

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 484 · prototype

```
UE_API void FStateTreeInstanceData::Append(UObject & InOwner,TConstArrayView<FConstStructView> InStructs,FAddArgs Args=FAddArgs::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751963)

<a id="sym-753442"></a>

## FStateTreeInstanceData::Append

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 490 · prototype

```
UE_API void FStateTreeInstanceData::Append(UObject & InOwner,TConstArrayView<FConstStructView> InStructs,TConstArrayView<FInstancedStruct * > InInstancesToMove,FAddArgs Args=FAddArgs::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751964)

Комментарий исходника

```
Appends new items to the instance, and moves existing data into the allocated instances.
If the struct is of type FStateTreeInstanceObjectWrapper then this will duplicate the UObject instance.
```

<a id="sym-753443"></a>

## FStateTreeInstanceData::Append

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 495 · prototype

```
UE_API void FStateTreeInstanceData::Append(UObject & InOwner,TConstArrayView<FConstStructView> InStructs,TConstArrayView<TOptional<FInstancedStruct * >> InInstancesToMove,FAddArgs Args=FAddArgs::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751965)

Комментарий исходника

```
Appends new items to the instance, and moves existing data into the allocated instances, if provided.
If the struct is of type FStateTreeInstanceObjectWrapper then this will duplicate the UObject instance only if the InstanceToMove is set.
```

<a id="sym-753444"></a>

## FStateTreeInstanceData::ShrinkTo

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 498 · prototype

```
UE_API void FStateTreeInstanceData::ShrinkTo(const int32 Num)
```

[Разбор связанной реализации](symbols-0752.md#sym-751966)

Комментарий исходника

```
Shrinks the array sizes to specified lengths. Sizes must be small or equal than current size.
```

<a id="sym-753445"></a>

## FStateTreeInstanceData::CopyFrom

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 501 · prototype

```
UE_API void FStateTreeInstanceData::CopyFrom(UObject & InOwner,const FStateTreeInstanceData & InOther)
```

[Разбор связанной реализации](symbols-0752.md#sym-751959)

Комментарий исходника

```
Shares the layout from another instance data, and copies the data over.
```

<a id="sym-753446"></a>

## FStateTreeInstanceData::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 504 · prototype

```
UE_API void FStateTreeInstanceData::Reset()
```

[Разбор связанной реализации](symbols-0752.md#sym-751967)

Комментарий исходника

```
Resets the data to empty.
```

<a id="sym-753447"></a>

## FStateTreeInstanceData::Num

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 507 · function

```
int32 FStateTreeInstanceData::Num() const
```

AST · строки 507–510

```
509 Возвращает GetStorage().Num()
```

<a id="sym-753448"></a>

## FStateTreeInstanceData::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 513 · function

```
bool FStateTreeInstanceData::IsValidIndex(const int32 Index) const
```

AST · строки 513–516

```
515 Возвращает GetStorage().IsValidIndex(Index)
```

<a id="sym-753449"></a>

## FStateTreeInstanceData::IsObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 519 · function

```
bool FStateTreeInstanceData::IsObject(const int32 Index) const
```

AST · строки 519–522

```
521 Возвращает GetStorage().IsObject(Index)
```

<a id="sym-753450"></a>

## FStateTreeInstanceData::GetMutableStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 525 · function

```
FStructView FStateTreeInstanceData::GetMutableStruct(const int32 Index)
```

AST · строки 525–528

```
527 Возвращает GetMutableStorage().GetMutableStruct(Index)
```

<a id="sym-753451"></a>

## FStateTreeInstanceData::GetStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 531 · function

```
FConstStructView FStateTreeInstanceData::GetStruct(const int32 Index) const
```

AST · строки 531–534

```
533 Возвращает GetStorage().GetStruct(Index)
```

<a id="sym-753452"></a>

## FStateTreeInstanceData::GetMutableObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 537 · function

```
UObject * FStateTreeInstanceData::GetMutableObject(const int32 Index)
```

AST · строки 537–540

```
539 Возвращает GetMutableStorage().GetMutableObject(Index)
```

<a id="sym-753453"></a>

## FStateTreeInstanceData::GetObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 543 · function

```
const UObject * FStateTreeInstanceData::GetObject(const int32 Index) const
```

AST · строки 543–546

```
545 Возвращает GetStorage().GetObject(Index)
```

<a id="sym-753454"></a>

## FStateTreeInstanceData::GetExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 549 · function

```
const FStateTreeExecutionState * FStateTreeInstanceData::GetExecutionState() const
```

AST · строки 549–552

```
551 Возвращает &GetStorage().GetExecutionState()
```

<a id="sym-753455"></a>

## FStateTreeInstanceData::GetMutableExecutionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 555 · function

```
FStateTreeExecutionState * FStateTreeInstanceData::GetMutableExecutionState()
```

AST · строки 555–558

```
557 Возвращает &GetMutableStorage().GetMutableExecutionState()
```

<a id="sym-753456"></a>

## FStateTreeInstanceData::GetMutableEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 561 · prototype

```
UE_API FStateTreeEventQueue & FStateTreeInstanceData::GetMutableEventQueue()
```

[Разбор связанной реализации](symbols-0752.md#sym-751944)

Комментарий исходника

```
@return reference to the event queue.
```

<a id="sym-753457"></a>

## FStateTreeInstanceData::GetEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 562 · prototype

```
UE_API const FStateTreeEventQueue & FStateTreeInstanceData::GetEventQueue() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751946)

<a id="sym-753458"></a>

## FStateTreeInstanceData::GetSharedMutableEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 563 · prototype

```
UE_API const TSharedRef<FStateTreeEventQueue> & FStateTreeInstanceData::GetSharedMutableEventQueue()
```

[Разбор связанной реализации](symbols-0752.md#sym-751945)

<a id="sym-753459"></a>

## FStateTreeInstanceData::IsOwningEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 566 · prototype

```
UE_API bool FStateTreeInstanceData::IsOwningEventQueue() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751947)

Комментарий исходника

```
@return true if the instance data owns its' event queue.
```

<a id="sym-753460"></a>

## FStateTreeInstanceData::SetSharedEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 569 · prototype

```
UE_API void FStateTreeInstanceData::SetSharedEventQueue(const TSharedRef<FStateTreeEventQueue> & InSharedEventQueue)
```

[Разбор связанной реализации](symbols-0752.md#sym-751948)

Комментарий исходника

```
Sets event queue from another instance data. Marks the event queue not owned.
```

<a id="sym-753461"></a>

## FStateTreeInstanceData::AddTransitionRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 576 · prototype

```
UE_API void FStateTreeInstanceData::AddTransitionRequest(const UObject * Owner,const FStateTreeTransitionRequest & Request)
```

[Разбор связанной реализации](symbols-0752.md#sym-751949)

Комментарий исходника

```
Buffers a transition request to be sent to the State Tree.
@param Owner Optional pointer to an owner UObject that is used for logging errors.
@param Request transition to request.
```

<a id="sym-753462"></a>

## FStateTreeInstanceData::GetTransitionRequests

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 579 · prototype

```
UE_API TConstArrayView<FStateTreeTransitionRequest> FStateTreeInstanceData::GetTransitionRequests() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751950)

Комментарий исходника

```
@return currently pending transition requests.
```

<a id="sym-753463"></a>

## FStateTreeInstanceData::ResetTransitionRequests

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 582 · prototype

```
UE_API void FStateTreeInstanceData::ResetTransitionRequests()
```

[Разбор связанной реализации](symbols-0752.md#sym-751951)

Комментарий исходника

```
Reset all pending transition requests.
```

<a id="sym-753464"></a>

## FStateTreeInstanceData::AreAllInstancesValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 585 · prototype

```
UE_API bool FStateTreeInstanceData::AreAllInstancesValid() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751952)

Комментарий исходника

```
@return true if all instances are valid.
```

<a id="sym-753465"></a>

## FStateTreeInstanceData::GetMutableStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 587 · prototype

```
UE_API FStateTreeInstanceStorage & FStateTreeInstanceData::GetMutableStorage()
```

[Разбор связанной реализации](symbols-0752.md#sym-751943)

<a id="sym-753466"></a>

## FStateTreeInstanceData::GetStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 588 · prototype

```
UE_API const FStateTreeInstanceStorage & FStateTreeInstanceData::GetStorage() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751940)

<a id="sym-753467"></a>

## FStateTreeInstanceData::GetWeakMutableStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 590 · prototype

```
UE_API TWeakPtr<FStateTreeInstanceStorage> FStateTreeInstanceData::GetWeakMutableStorage()
```

[Разбор связанной реализации](symbols-0752.md#sym-751941)

<a id="sym-753468"></a>

## FStateTreeInstanceData::GetWeakStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 591 · prototype

```
UE_API TWeakPtr<const FStateTreeInstanceStorage> FStateTreeInstanceData::GetWeakStorage() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751942)

<a id="sym-753469"></a>

## FStateTreeInstanceData::GetEstimatedMemoryUsage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 593 · prototype

```
UE_API int32 FStateTreeInstanceData::GetEstimatedMemoryUsage() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751953)

<a id="sym-753470"></a>

## FStateTreeInstanceData::Identical

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 596 · prototype

```
UE_API bool FStateTreeInstanceData::Identical(const FStateTreeInstanceData * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751954)

Комментарий исходника

```
Type traits
```

<a id="sym-753471"></a>

## FStateTreeInstanceData::AddStructReferencedObjects

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 597 · prototype

```
UE_API void FStateTreeInstanceData::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0752.md#sym-751956)

<a id="sym-753472"></a>

## FStateTreeInstanceData::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 598 · prototype

```
UE_API bool FStateTreeInstanceData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0752.md#sym-751957)

<a id="sym-753473"></a>

## FStateTreeInstanceData::GetPreloadDependencies

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 599 · prototype

```
UE_API void FStateTreeInstanceData::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0752.md#sym-751958)

<a id="sym-753474"></a>

## FStateTreeInstanceData::AddTemporaryInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 605 · function

```
FStructView FStateTreeInstanceData::AddTemporaryInstance(UObject & InOwner,const FStateTreeExecutionFrame & Frame,const FStateTreeIndex16 OwnerNodeIndex,const FStateTreeDataHandle DataHandle,FConstStructView NewInstanceData)
```

AST · строки 605–608

```
607 Возвращает GetMutableStorage().AddTemporaryInstance(InOwner, Frame, OwnerNodeIndex, DataHandle, NewInstanceData)
```

<a id="sym-753475"></a>

## FStateTreeInstanceData::GetMutableTemporaryStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 611 · function

```
FStructView FStateTreeInstanceData::GetMutableTemporaryStruct(const FStateTreeExecutionFrame & Frame,const FStateTreeDataHandle DataHandle)
```

AST · строки 611–614

```
613 Возвращает GetMutableStorage().GetMutableTemporaryStruct(Frame.FrameID, DataHandle)
```

<a id="sym-753476"></a>

## FStateTreeInstanceData::GetMutableTemporaryObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 617 · function

```
UObject * FStateTreeInstanceData::GetMutableTemporaryObject(const FStateTreeExecutionFrame & Frame,const FStateTreeDataHandle DataHandle)
```

AST · строки 617–620

```
619 Возвращает GetMutableStorage().GetMutableTemporaryObject(Frame.FrameID, DataHandle)
```

<a id="sym-753477"></a>

## FStateTreeInstanceData::ResetTemporaryInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 623 · function

```
void FStateTreeInstanceData::ResetTemporaryInstances()
```

AST · строки 623–626

```
625 Возвращает GetMutableStorage().ResetTemporaryInstances()
```

<a id="sym-753478"></a>

## FStateTreeInstanceData::GetRuntimeValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 629 · function

```
UE::StateTree::Debug::FRuntimeValidation FStateTreeInstanceData::GetRuntimeValidation() const
```

AST · строки 629–632

```
631 Возвращает GetStorage().GetRuntimeValidation()
```

<a id="sym-753479"></a>

## UE::StateTree::RegisterInstanceDataForLocalization

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 651 · prototype

```
void UE::StateTree::RegisterInstanceDataForLocalization()
```

[Разбор связанной реализации](symbols-0752.md#sym-751891)

<a id="sym-753480"></a>

## TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 699 · function

```
TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef(TWeakPtr<FStateTreeInstanceStorage> InWeakStorage,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle InDataHandle)
```

AST · строки 699–709

```
700 Инициализирует — : WeakStorage(InWeakStorage) , FrameID(CurrentFrame.FrameID) , DataHandle(InDataHandle)
704 Вызывает checkf(InDataHandle.GetSource() == EStateTreeDataSourceType::ActiveInstanceData || InDataHandle.GetSource() == EStateTreeDataSourceType::ActiveInstanceDataObject || InDataHandle.GetSource() == EStateTreeDataSourceType::GlobalInstanceData || InDataHandle.GetSource() == EStateTreeDataSourceType::GlobalInstanceDataObject, TEXT("TStateTreeInstanceDataStructRef supports only instance data."))
```

<a id="sym-753481"></a>

## TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 711 · function

```
TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef(FStateTreeInstanceData & InInstanceData,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle InDataHandle)
```

AST · строки 711–714

```
712 Инициализирует — : TStateTreeInstanceDataStructRef(InInstanceData.GetWeakMutableStorage(), CurrentFrame, InDataHandle)
713 Пустое тело функции.
```

<a id="sym-753482"></a>

## TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 717 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef(const TStateTreeInstanceDataStructRef & Other)
```

Явное объявление · строки 717–717

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753483"></a>

## TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 718 · prototype

```
TStateTreeInstanceDataStructRef::TStateTreeInstanceDataStructRef(TStateTreeInstanceDataStructRef && Other)
```

Явное объявление · строки 718–718

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753484"></a>

## TStateTreeInstanceDataStructRef::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 719 · prototype

```
TStateTreeInstanceDataStructRef & TStateTreeInstanceDataStructRef::operator =(TStateTreeInstanceDataStructRef const & Other)
```

Явное объявление · строки 719–719

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753485"></a>

## TStateTreeInstanceDataStructRef::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 720 · prototype

```
TStateTreeInstanceDataStructRef & TStateTreeInstanceDataStructRef::operator =(TStateTreeInstanceDataStructRef && Other)
```

Явное объявление · строки 720–720

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753486"></a>

## TStateTreeInstanceDataStructRef::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 723 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool TStateTreeInstanceDataStructRef::IsValid() const
```

AST · строки 723–726

```
725 Возвращает FrameID.IsValid() && DataHandle.IsValid()
```

<a id="sym-753487"></a>

## TStateTreeInstanceDataStructRef::GetPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 728 · function

```
T * TStateTreeInstanceDataStructRef::GetPtr() const
```

AST · строки 728–783

```
730 Объявляет — TSharedPtr<FStateTreeInstanceStorage> StoragePtr = WeakStorage.Pin();
731 Если (StoragePtr == nullptr)
733   Возвращает nullptr
736 Объявляет — const FStateTreeExecutionState& Exec = StoragePtr->GetExecutionState();
737 Объявляет — const FStateTreeExecutionFrame* CurrentFrame = Exec.FindActiveFrame(FrameID);
739 Объявляет — FStateTreeDataView DataView;
740 Если (CurrentFrame)
742   Объявляет — FStateTreeInstanceStorage& Storage = *(StoragePtr.Get());
743   Если (IsHandleSourceValid(Storage, *CurrentFrame, DataHandle))
745     Записывает в DataView значение GetDataView(Storage, *CurrentFrame, DataHandle)
747   Иначе
749     Записывает в DataView значение Storage.GetMutableTemporaryStruct(CurrentFrame->FrameID, DataHandle)
752 Иначе
755   Объявляет — FStateTreeTemporaryInstanceData* ExistingInstance = StoragePtr->GetMutableTemporaryInstances().FindByPredicate([FrameID = FrameID, DataHandle = DataHandle](const FStateTreeTemporaryInstanceData& TempInstance) { return TempInstance.FrameID == FrameID && TempInstance.DataHandle == DataHandle; });
760   Если (ExistingInstance)
762     Если (const FStateTreeInstanceObjectWrapper* ObjectWrapper = ExistingInstance->Instance.GetPtr<FStateTreeInstanceObjectWrapper>())
764       Записывает в DataView значение FStateTreeDataView(ObjectWrapper->InstanceObject)
766     Иначе
768       Записывает в DataView значение FStateTreeDataView(ExistingInstance->Instance)
773 Если (!std::is_same_v<T, void>)
775   Объявляет — const bool bIsValidType = DataView.GetStruct() == nullptr || DataView.GetStruct()->IsChildOf<T>();
776   Если (!ensure(bIsValidType))
778     Возвращает nullptr
782 Возвращает static_cast<T*>(DataView.GetMutableMemory())
```

<a id="sym-753488"></a>

## TStateTreeInstanceDataStructRef::GetPtr::__anonc52f7c530202

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 756 · function

```
TStateTreeInstanceDataStructRef::GetPtr::__anonc52f7c530202(const FStateTreeTemporaryInstanceData& TempInstance)
```

Лямбда AST · строки 756–759

```
755 Захват лямбды — [FrameID = FrameID, DataHandle = DataHandle]
757 Возвращает TempInstance.FrameID == FrameID && TempInstance.DataHandle == DataHandle
```

<a id="sym-753489"></a>

## TStateTreeInstanceDataStructRef::GetDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 786 · function

```
FStateTreeDataView TStateTreeInstanceDataStructRef::GetDataView(FStateTreeInstanceStorage & Storage,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle Handle) const
```

AST · строки 786–802

```
788 Выбор ветви — switch (Handle.GetSource())
790   Ветка EStateTreeDataSourceType::GlobalInstanceData
791     Возвращает Storage.GetMutableStruct(CurrentFrame.GlobalInstanceIndexBase.Get() + Handle.GetIndex())
792   Ветка EStateTreeDataSourceType::GlobalInstanceDataObject
793     Возвращает Storage.GetMutableObject(CurrentFrame.GlobalInstanceIndexBase.Get() + Handle.GetIndex())
794   Ветка EStateTreeDataSourceType::ActiveInstanceData
795     Возвращает Storage.GetMutableStruct(CurrentFrame.ActiveInstanceIndexBase.Get() + Handle.GetIndex())
796   Ветка EStateTreeDataSourceType::ActiveInstanceDataObject
797     Возвращает Storage.GetMutableObject(CurrentFrame.ActiveInstanceIndexBase.Get() + Handle.GetIndex())
798   Ветка default
799     Вызывает checkf(false, TEXT("Unhandle case %s"), *UEnum::GetValueAsString(Handle.GetSource()))
801 Возвращает {}
```

<a id="sym-753490"></a>

## TStateTreeInstanceDataStructRef::IsHandleSourceValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeInstanceData.h, строка 804 · function

```
bool TStateTreeInstanceDataStructRef::IsHandleSourceValid(FStateTreeInstanceStorage & Storage,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle Handle) const
```

AST · строки 804–822

```
806 Выбор ветви — switch (Handle.GetSource())
808   Ветка EStateTreeDataSourceType::GlobalInstanceData
809   Ветка EStateTreeDataSourceType::GlobalInstanceDataObject
810     Возвращает CurrentFrame.GlobalInstanceIndexBase.IsValid() && Storage.IsValidIndex(CurrentFrame.GlobalInstanceIndexBase.Get() + Handle.GetIndex())
813   Ветка EStateTreeDataSourceType::ActiveInstanceData
814   Ветка EStateTreeDataSourceType::ActiveInstanceDataObject
815     Возвращает CurrentFrame.ActiveInstanceIndexBase.IsValid() && CurrentFrame.ActiveStates.Contains(Handle.GetState()) && Storage.IsValidIndex(CurrentFrame.ActiveInstanceIndexBase.Get() + Handle.GetIndex())
818   Ветка default
819     Вызывает checkf(false, TEXT("Unhandle case %s"), *UEnum::GetValueAsString(Handle.GetSource()))
821 Возвращает false
```

<a id="sym-753491"></a>

## FStateTreeLinker::FStateTreeLinker

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 26 · prototype

```
UE_API FStateTreeLinker::FStateTreeLinker(TNotNull<const UStateTree * > InStateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751976)

<a id="sym-753492"></a>

## FStateTreeLinker::FStateTreeLinker

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 29 · function

```
FStateTreeLinker::FStateTreeLinker(const UStateTreeSchema * InSchema)
```

AST · строки 29–31

```
30 Инициализирует — : Schema(InSchema)
31 Пустое тело функции.
```

<a id="sym-753493"></a>

## FStateTreeLinker::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 34 · function

```
EStateTreeLinkerStatus FStateTreeLinker::GetStatus() const
```

AST · строки 34–37

```
36 Возвращает Status
```

<a id="sym-753494"></a>

## FStateTreeLinker::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 40 · function

```
const UStateTree * FStateTreeLinker::GetStateTree() const
```

Возвращает результат StateTree.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает StateTree.Get()
```

<a id="sym-753495"></a>

## FStateTreeLinker::LinkExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 50 · function

```
TEnableIf<TIsDerivedFrom<typename T::DataType,UObject>::IsDerived,void>::Type FStateTreeLinker::LinkExternalData(T & Handle)
```

AST · строки 50–53

```
52 Вызывает LinkExternalData(Handle, T::DataType::StaticClass(), T::DataRequirement)
```

<a id="sym-753496"></a>

## FStateTreeLinker::LinkExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 60 · function

```
TEnableIf<!TIsDerivedFrom<typename T::DataType,UObject>::IsDerived &&!TIsIInterface<typename T::DataType>::Value,void>::Type FStateTreeLinker::LinkExternalData(T & Handle)
```

AST · строки 60–63

```
62 Вызывает LinkExternalData(Handle, T::DataType::StaticStruct(), T::DataRequirement)
```

<a id="sym-753497"></a>

## FStateTreeLinker::LinkExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 70 · function

```
TEnableIf<TIsIInterface<typename T::DataType>::Value,void>::Type FStateTreeLinker::LinkExternalData(T & Handle)
```

AST · строки 70–73

```
72 Вызывает LinkExternalData(Handle, T::DataType::UClassType::StaticClass(), T::DataRequirement)
```

<a id="sym-753498"></a>

## FStateTreeLinker::LinkExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 82 · prototype

```
UE_API void FStateTreeLinker::LinkExternalData(FStateTreeExternalDataHandle & Handle,const UStruct * Struct,const EStateTreeExternalDataRequirement Requirement)
```

[Разбор связанной реализации](symbols-0752.md#sym-751977)

Комментарий исходника

```
Links reference to an external Object or Struct.
This function should only be used when TStateTreeExternalDataHandle<> cannot be used, i.e. the Struct is based on some data.
@param Handle Reference to link to.
@param Struct Expected type of the Object or Struct to link to.
@param Requirement Describes if the external data is expected to be required or optional.
```

<a id="sym-753499"></a>

## FStateTreeLinker::GetExternalDataDescs

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeLinker.h, строка 85 · function

```
const TArrayView<const FStateTreeExternalDataDesc> FStateTreeLinker::GetExternalDataDescs() const
```

AST · строки 85–88

```
87 Возвращает ExternalDataDescs
```

<a id="sym-753500"></a>

## IStateTreeModule::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 33 · function

```
IStateTreeModule & IStateTreeModule::Get()
```

Границы Ctags · строки 33–36

```
35 Возвращает FModuleManager::LoadModuleChecked<IStateTreeModule>("StateTreeModule")
```

<a id="sym-753501"></a>

## IStateTreeModule::IsAvailable

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 43 · function

```
bool IStateTreeModule::IsAvailable()
```

AST · строки 43–46

```
45 Возвращает FModuleManager::Get().IsModuleLoaded("StateTreeModule")
```

<a id="sym-753502"></a>

## IStateTreeModule::StartTraces

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 56 · prototype

```
bool IStateTreeModule::StartTraces(int32 & OutTraceId)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753503"></a>

## IStateTreeModule::StopTraces

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 62 · prototype

```
void IStateTreeModule::StopTraces()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753504"></a>

## IStateTreeModule::IsTracing

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 68 · prototype

```
bool IStateTreeModule::IsTracing() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753505"></a>

## IStateTreeModule::GetDebugInfoProvider

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 75 · prototype

```
TNotNull<const IStateTreeDebugInfoProvider * > IStateTreeModule::GetDebugInfoProvider()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753506"></a>

## IStateTreeModule::SetDebugInfoProvider

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 81 · prototype

```
void IStateTreeModule::SetDebugInfoProvider(TSharedPtr<IStateTreeDebugInfoProvider> InDebugInfoProvider)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753507"></a>

## IStateTreeModule::GetStoreClient

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 86 · prototype

```
UE::Trace::FStoreClient * IStateTreeModule::GetStoreClient()
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753508"></a>

## IStateTreeDebugInfoProvider::~IStateTreeDebugInfoProvider

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 97 · prototype

```
IStateTreeDebugInfoProvider::~IStateTreeDebugInfoProvider()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753509"></a>

## IStateTreeDebugInfoProvider::GetNodeDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeModule.h, строка 100 · prototype

```
FText IStateTreeDebugInfoProvider::GetNodeDescription(TNotNull<const UStateTree * > StateTree,FStateTreeIndex16 NodeIndex) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753510"></a>

## UE::StateTree::ICompileNodeContext::~ICompileNodeContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 31 · prototype

```
UE::StateTree::ICompileNodeContext::~ICompileNodeContext()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753511"></a>

## UE::StateTree::ICompileNodeContext::AddValidationError

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 32 · prototype

```
void UE::StateTree::ICompileNodeContext::AddValidationError(const FText & Message)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753512"></a>

## UE::StateTree::ICompileNodeContext::GetInstanceDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 33 · prototype

```
FStateTreeDataView UE::StateTree::ICompileNodeContext::GetInstanceDataView() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753513"></a>

## UE::StateTree::ICompileNodeContext::HasBindingForProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 34 · prototype

```
bool UE::StateTree::ICompileNodeContext::HasBindingForProperty(const FName PropertyName) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753514"></a>

## FStateTreeNodeBase::FStateTreeNodeBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 68 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeNodeBase::FStateTreeNodeBase()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753515"></a>

## FStateTreeNodeBase::FStateTreeNodeBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 69 · prototype

```
FStateTreeNodeBase::FStateTreeNodeBase(const FStateTreeNodeBase &)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753516"></a>

## FStateTreeNodeBase::FStateTreeNodeBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 70 · prototype

```
FStateTreeNodeBase::FStateTreeNodeBase(FStateTreeNodeBase &&)
```

Явное объявление · строки 70–70

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753517"></a>

## FStateTreeNodeBase::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 71 · prototype

```
FStateTreeNodeBase & FStateTreeNodeBase::operator =(const FStateTreeNodeBase &)
```

Явное объявление · строки 71–71

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753518"></a>

## FStateTreeNodeBase::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 72 · prototype

```
FStateTreeNodeBase & FStateTreeNodeBase::operator =(FStateTreeNodeBase &&)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753519"></a>

## FStateTreeNodeBase::~FStateTreeNodeBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 91 · prototype

```
FStateTreeNodeBase::~FStateTreeNodeBase()
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753520"></a>

## FStateTreeNodeBase::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 94 · function

```
const UStruct * FStateTreeNodeBase::GetInstanceDataType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 94–97

```
96 Возвращает nullptr
```

<a id="sym-753521"></a>

## FStateTreeNodeBase::GetExecutionRuntimeDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 105 · function

```
const UStruct * FStateTreeNodeBase::GetExecutionRuntimeDataType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 105–108

```
107 Возвращает nullptr
```

<a id="sym-753522"></a>

## FStateTreeNodeBase::Link

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 116 · function

```
bool FStateTreeNodeBase::Link(FStateTreeLinker & Linker)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-753523"></a>

## FStateTreeNodeBase::Compile

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 129 · function

```
EDataValidationResult FStateTreeNodeBase::Compile(UE::StateTree::ICompileNodeContext & CompileContext)
```

AST · строки 129–132

```
131 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-753524"></a>

## FStateTreeNodeBase::Compile

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 142 · function

```
EDataValidationResult FStateTreeNodeBase::Compile(FStateTreeDataView InstanceDataView,TArray<FText> & ValidationMessages)
```

AST · строки 142–142

```
142 Возвращает EDataValidationResult::NotValidated
```

<a id="sym-753525"></a>

## FStateTreeNodeBase::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 155 · function

```
FText FStateTreeNodeBase::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает FText::GetEmpty()
```

<a id="sym-753526"></a>

## FStateTreeNodeBase::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 166 · function

```
FName FStateTreeNodeBase::GetIconName() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FName()
```

<a id="sym-753527"></a>

## FStateTreeNodeBase::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 172 · function

```
FColor FStateTreeNodeBase::GetIconColor() const
```

AST · строки 172–175

```
174 Возвращает UE::StateTree::Colors::DarkGrey
```

<a id="sym-753528"></a>

## FStateTreeNodeBase::OnBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 185 · function

```
void FStateTreeNodeBase::OnBindingChanged(const FGuid & ID,FStateTreeDataView InstanceDataView,const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath,const IStateTreeBindingLookup & BindingLookup)
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-753529"></a>

## FStateTreeNodeBase::OnBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 187 · function

```
void FStateTreeNodeBase::OnBindingChanged(const FGuid & ID,FStateTreeDataView InstanceDataView,const FStateTreePropertyPath & SourcePath,const FStateTreePropertyPath & TargetPath,const IStateTreeBindingLookup & BindingLookup)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-753530"></a>

## FStateTreeNodeBase::PostEditNodeChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 194 · function

```
void FStateTreeNodeBase::PostEditNodeChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent,FStateTreeDataView InstanceDataView)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-753531"></a>

## FStateTreeNodeBase::PostEditInstanceDataChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 201 · function

```
void FStateTreeNodeBase::PostEditInstanceDataChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent,FStateTreeDataView InstanceDataView)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-753532"></a>

## FStateTreeNodeBase::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeBase.h, строка 208 · function

```
void FStateTreeNodeBase::PostLoad(FStateTreeDataView InstanceDataView)
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-753533"></a>

## UE::StateTree::DescHelpers::GetOperatorText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 23 · prototype

```
FText UE::StateTree::DescHelpers::GetOperatorText(const EComparisonOperator Operator,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752006)

Комментарий исходника

```
@return description for a EComparisonOperator.
```

<a id="sym-753534"></a>

## UE::StateTree::DescHelpers::GetOperatorText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 27 · prototype

```
FText UE::StateTree::DescHelpers::GetOperatorText(const EGenericAICheck Operator,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752007)

Комментарий исходника

```
@return description for a EComparisonOperator.
```

<a id="sym-753535"></a>

## UE::StateTree::DescHelpers::GetInvertText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 30 · prototype

```
FText UE::StateTree::DescHelpers::GetInvertText(bool bInvert,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752008)

Комментарий исходника

```
@return description for condition inversion (returns "Not" plus a space).
```

<a id="sym-753536"></a>

## UE::StateTree::DescHelpers::GetBoolText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 33 · prototype

```
FText UE::StateTree::DescHelpers::GetBoolText(bool bValue,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752009)

Комментарий исходника

```
@return description of a boolean value.
```

<a id="sym-753537"></a>

## UE::StateTree::DescHelpers::GetIntervalText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 36 · prototype

```
FText UE::StateTree::DescHelpers::GetIntervalText(const FFloatInterval & Interval,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752010)

Комментарий исходника

```
@return description of a float interval.
```

<a id="sym-753538"></a>

## UE::StateTree::DescHelpers::GetIntervalText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 39 · prototype

```
FText UE::StateTree::DescHelpers::GetIntervalText(float Min,float Max,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752011)

Комментарий исходника

```
@return description of a float interval.
```

<a id="sym-753539"></a>

## UE::StateTree::DescHelpers::GetIntervalText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 42 · prototype

```
FText UE::StateTree::DescHelpers::GetIntervalText(const FText & MinValueText,const FText & MaxValueText,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752012)

Комментарий исходника

```
@return description of a float interval.
```

<a id="sym-753540"></a>

## UE::StateTree::DescHelpers::GetGameplayTagContainerAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 45 · prototype

```
FText UE::StateTree::DescHelpers::GetGameplayTagContainerAsText(const FGameplayTagContainer & TagContainer,const int ApproxMaxLength=60)
```

[Разбор связанной реализации](symbols-0753.md#sym-752013)

Комментарий исходника

```
@return description for a Gameplay Tag Container. If the length of container description is longer than ApproxMaxLength, the it truncated and ... as added to the end.
```

<a id="sym-753541"></a>

## UE::StateTree::DescHelpers::GetGameplayTagQueryAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 48 · prototype

```
FText UE::StateTree::DescHelpers::GetGameplayTagQueryAsText(const FGameplayTagQuery & TagQuery,const int ApproxMaxLength=120)
```

[Разбор связанной реализации](symbols-0753.md#sym-752014)

Комментарий исходника

```
@return description for a Gameplay Tag Query. If the query description is longer than ApproxMaxLength, the it truncated and ... as added to the end.
```

<a id="sym-753542"></a>

## UE::StateTree::DescHelpers::GetExactMatchText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 51 · prototype

```
FText UE::StateTree::DescHelpers::GetExactMatchText(bool bExactMatch,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752015)

Комментарий исходника

```
@return description for exact match, used for Gameplay Tag matching functions (returns "Exactly" plus space).
```

<a id="sym-753543"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 54 · prototype

```
FText UE::StateTree::DescHelpers::GetText(const FVector & Value,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752016)

Комментарий исходника

```
@return description of a vector value.
```

<a id="sym-753544"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 57 · prototype

```
FText UE::StateTree::DescHelpers::GetText(float Value,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752017)

Комментарий исходника

```
@return description of a float value.
```

<a id="sym-753545"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 60 · prototype

```
FText UE::StateTree::DescHelpers::GetText(int32 Value,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752018)

Комментарий исходника

```
@return description of an int value.
```

<a id="sym-753546"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 63 · prototype

```
FText UE::StateTree::DescHelpers::GetText(const UObject * Value,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752019)

Комментарий исходника

```
@return description of a UObject value.
```

<a id="sym-753547"></a>

## UE::StateTree::DescHelpers::GetMathOperationText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 65 · prototype

```
FText UE::StateTree::DescHelpers::GetMathOperationText(const FText & OperationText,const FText & LeftText,const FText & RightText,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752020)

<a id="sym-753548"></a>

## UE::StateTree::DescHelpers::GetSingleParamFunctionText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 67 · prototype

```
FText UE::StateTree::DescHelpers::GetSingleParamFunctionText(const FText & FunctionText,const FText & ParamText,EStateTreeNodeFormatting Formatting)
```

[Разбор связанной реализации](symbols-0753.md#sym-752021)

<a id="sym-753549"></a>

## UE::StateTree::DescHelpers::GetDescriptionForMathOperation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 77 · function

```
FText UE::StateTree::DescHelpers::GetDescriptionForMathOperation(FText OperationText,const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting)
```

AST · строки 77–94

```
79 Объявляет — const TInstanceDataType& InstanceData = InstanceDataView.Get<TInstanceDataType>();
81 Объявляет — FText LeftValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(TInstanceDataType, Left)), Formatting);
82 Если (LeftValue.IsEmpty())
84   Записывает в LeftValue значение UE::StateTree::DescHelpers::GetText(InstanceData.Left, Formatting)
87 Объявляет — FText RightValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(TInstanceDataType, Right)), Formatting);
88 Если (RightValue.IsEmpty())
90   Записывает в RightValue значение UE::StateTree::DescHelpers::GetText(InstanceData.Right, Formatting)
93 Возвращает GetMathOperationText(OperationText, LeftValue, RightValue, Formatting)
```

<a id="sym-753550"></a>

## UE::StateTree::DescHelpers::GetDescriptionForSingleParameterFunc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeDescriptionHelpers.h, строка 100 · function

```
FText UE::StateTree::DescHelpers::GetDescriptionForSingleParameterFunc(FText OperationText,const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting)
```

AST · строки 100–111

```
102 Объявляет — const TInstanceDataType& InstanceData = InstanceDataView.Get<TInstanceDataType>();
104 Объявляет — FText InputValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(TInstanceDataType, Input)), Formatting);
105 Если (InputValue.IsEmpty())
107   Записывает в InputValue значение UE::StateTree::DescHelpers::GetText(InstanceData.Input, Formatting)
110 Возвращает GetSingleParamFunctionText(OperationText, InputValue, Formatting)
```

<a id="sym-753551"></a>

## FStateTreeStrongTaskRef::FStateTreeStrongTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 17 · prototype

```
FStateTreeStrongTaskRef::FStateTreeStrongTaskRef()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753552"></a>

## FStateTreeStrongTaskRef::FStateTreeStrongTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 19 · prototype

```
FStateTreeStrongTaskRef::FStateTreeStrongTaskRef(TStrongObjectPtr<const UStateTree> StateTree,const FStateTreeTaskBase * Task,FStateTreeIndex16 NodeIndex,FGuid NodeId)
```

[Разбор связанной реализации](symbols-0753.md#sym-752022)

<a id="sym-753553"></a>

## FStateTreeStrongTaskRef::FStateTreeStrongTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 21 · prototype

```
FStateTreeStrongTaskRef::FStateTreeStrongTaskRef(TStrongObjectPtr<const UStateTree> StateTree,const FStateTreeTaskBase * Task,FStateTreeIndex16 NodeIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-753554"></a>

## FStateTreeStrongTaskRef::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 24 · prototype

```
const UStateTree * FStateTreeStrongTaskRef::GetStateTree() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752023)

<a id="sym-753555"></a>

## FStateTreeStrongTaskRef::GetTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 25 · prototype

```
const FStateTreeTaskBase * FStateTreeStrongTaskRef::GetTask() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752024)

<a id="sym-753556"></a>

## FStateTreeStrongTaskRef::GetTaskIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 26 · function

```
FStateTreeIndex16 FStateTreeStrongTaskRef::GetTaskIndex() const
```

AST · строки 26–29

```
28 Возвращает NodeIndex
```

<a id="sym-753557"></a>

## FStateTreeStrongTaskRef::operator bool

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 31 · function

```
FStateTreeStrongTaskRef::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 31–34

```
33 Возвращает IsValid()
```

<a id="sym-753558"></a>

## FStateTreeStrongTaskRef::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 36 · prototype

```
bool FStateTreeStrongTaskRef::IsValid() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752025)

<a id="sym-753559"></a>

## FStateTreeWeakTaskRef::FStateTreeWeakTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 53 · prototype

```
FStateTreeWeakTaskRef::FStateTreeWeakTaskRef()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753560"></a>

## FStateTreeWeakTaskRef::FStateTreeWeakTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 54 · prototype

```
FStateTreeWeakTaskRef::FStateTreeWeakTaskRef(TNotNull<const UStateTree * > StateTree,FStateTreeIndex16 TaskIndex)
```

[Разбор связанной реализации](symbols-0753.md#sym-752026)

<a id="sym-753561"></a>

## FStateTreeWeakTaskRef::Pin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 57 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeStrongTaskRef FStateTreeWeakTaskRef::Pin() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752027)

<a id="sym-753562"></a>

## FStateTreeWeakTaskRef::Release

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeNodeRef.h, строка 60 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FStateTreeWeakTaskRef::Release()
```

AST · строки 60–63

```
62 Записывает в *this значение FStateTreeWeakTaskRef()
```

<a id="sym-753563"></a>

## UE::StateTree::AcceptTaskInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 57 · prototype

```
UE_API bool UE::StateTree::AcceptTaskInstanceData(EStateTreeBindableStructSource Target)
```

[Разбор связанной реализации](symbols-0753.md#sym-752028)

Комментарий исходника

```
Can that binding type accept a task instance data for a source.
```

<a id="sym-753564"></a>

## FStateTreeBindableStructDesc::FStateTreeBindableStructDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 69 · prototype

```
FStateTreeBindableStructDesc::FStateTreeBindableStructDesc()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753565"></a>

## FStateTreeBindableStructDesc::FStateTreeBindableStructDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 72 · function

```
FStateTreeBindableStructDesc::FStateTreeBindableStructDesc(const FString & InStatePath,const FName InName,const UStruct * InStruct,const FStateTreeDataHandle InDataHandle,const EStateTreeBindableStructSource InDataSource,const FGuid InGuid)
```

AST · строки 72–78

```
73 Инициализирует — : FPropertyBindingBindableStructDescriptor(InName, InStruct, InGuid) , DataHandle(InDataHandle) , DataSource(InDataSource) , StatePath(InStatePath)
77 Пустое тело функции.
```

<a id="sym-753566"></a>

## FStateTreeBindableStructDesc::GetSection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 80 · function

```
FString FStateTreeBindableStructDesc::GetSection() const
```

AST · строки 80–83

```
82 Возвращает StatePath
```

<a id="sym-753567"></a>

## FStateTreeBindableStructDesc::ToString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 86 · prototype

```
UE_API FString FStateTreeBindableStructDesc::ToString() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752034)

<a id="sym-753568"></a>

## FStateTreeEditorPropertyPath::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 117 · function

```
bool FStateTreeEditorPropertyPath::IsValid() const
```

Возвращает результат StructID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает StructID.IsValid()
```

<a id="sym-753569"></a>

## FStateTreePropertyPathBinding::FStateTreePropertyPathBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 133 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreePropertyPathBinding::FStateTreePropertyPathBinding()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753570"></a>

## FStateTreePropertyPathBinding::FStateTreePropertyPathBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 135 · function

```
FStateTreePropertyPathBinding::FStateTreePropertyPathBinding(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath,const bool bInIsOutputBinding)
```

AST · строки 135–139

```
136 Инициализирует — : FPropertyBindingBinding(InSourcePath, InTargetPath) , bIsOutputBinding(bInIsOutputBinding)
138 Пустое тело функции.
```

<a id="sym-753571"></a>

## FStateTreePropertyPathBinding::FStateTreePropertyPathBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 142 · function

```
FStateTreePropertyPathBinding::FStateTreePropertyPathBinding(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 142–145

```
143 Инициализирует — : FStateTreePropertyPathBinding(InSourcePath, InTargetPath, false)
144 Пустое тело функции.
```

<a id="sym-753572"></a>

## FStateTreePropertyPathBinding::FStateTreePropertyPathBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 147 · function

```
FStateTreePropertyPathBinding::FStateTreePropertyPathBinding(const FStateTreeDataHandle InSourceDataHandle,const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath,const bool bInIsOutputBinding)
```

AST · строки 147–152

```
148 Инициализирует — : FPropertyBindingBinding(InSourcePath, InTargetPath) , SourceDataHandle(InSourceDataHandle) , bIsOutputBinding(bInIsOutputBinding)
151 Пустое тело функции.
```

<a id="sym-753573"></a>

## FStateTreePropertyPathBinding::FStateTreePropertyPathBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 155 · function

```
FStateTreePropertyPathBinding::FStateTreePropertyPathBinding(const FStateTreeDataHandle InSourceDataHandle,const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 155–158

```
156 Инициализирует — : FStateTreePropertyPathBinding(InSourceDataHandle, InSourcePath, InTargetPath, false)
157 Пустое тело функции.
```

<a id="sym-753574"></a>

## FStateTreePropertyPathBinding::FStateTreePropertyPathBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 161 · function

```
FStateTreePropertyPathBinding::FStateTreePropertyPathBinding(FConstStructView InFunctionNodeStruct,const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 161–164

```
162 Инициализирует — : FPropertyBindingBinding(InFunctionNodeStruct, InSourcePath, InTargetPath)
163 Пустое тело функции.
```

<a id="sym-753575"></a>

## FStateTreePropertyPathBinding::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 170 · prototype

```
UE_API PRAGMA_ENABLE_DEPRECATION_WARNINGS void FStateTreePropertyPathBinding::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0753.md#sym-752033)

<a id="sym-753576"></a>

## FStateTreePropertyPathBinding::SetSourceDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 173 · function

```
void FStateTreePropertyPathBinding::SetSourceDataHandle(const FStateTreeDataHandle NewSourceDataHandle)
```

Выполняет присваивание SourceDataHandle из NewSourceDataHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–176

```
175 Записывает в SourceDataHandle значение NewSourceDataHandle
```

<a id="sym-753577"></a>

## FStateTreePropertyPathBinding::GetSourceDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 178 · function

```
FStateTreeDataHandle FStateTreePropertyPathBinding::GetSourceDataHandle() const
```

AST · строки 178–181

```
180 Возвращает SourceDataHandle
```

<a id="sym-753578"></a>

## FStateTreePropertyPathBinding::SetIsOutputBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 183 · function

```
void FStateTreePropertyPathBinding::SetIsOutputBinding(const bool bInIsOutputBinding)
```

Выполняет присваивание bIsOutputBinding из bInIsOutputBinding. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 183–186

```
185 Записывает в bIsOutputBinding значение bInIsOutputBinding
```

<a id="sym-753579"></a>

## FStateTreePropertyPathBinding::IsOutputBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 188 · function

```
bool FStateTreePropertyPathBinding::IsOutputBinding() const
```

AST · строки 188–191

```
190 Возвращает bIsOutputBinding
```

<a id="sym-753580"></a>

## FStateTreePropertyPathBinding::SetCompletionBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 193 · function

```
void FStateTreePropertyPathBinding::SetCompletionBinding(const UE::StateTree::ETaskCompletionCondition Condition)
```

Выполняет присваивание TaskCompletionCondition из Condition. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 193–196

```
195 Записывает в TaskCompletionCondition значение Condition
```

<a id="sym-753581"></a>

## FStateTreePropertyPathBinding::GetCompletionBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 198 · function

```
TOptional<UE::StateTree::ETaskCompletionCondition> FStateTreePropertyPathBinding::GetCompletionBinding() const
```

AST · строки 198–201

```
200 Возвращает TaskCompletionCondition
```

<a id="sym-753582"></a>

## FStateTreePropertyPathBinding::IsTaskCompletionBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 203 · function

```
bool FStateTreePropertyPathBinding::IsTaskCompletionBinding() const
```

Возвращает результат TaskCompletionCondition.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает TaskCompletionCondition.IsSet()
```

<a id="sym-753583"></a>

## FStateTreePropertyPathBinding::GetSourceDataHandleStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 209 · function

```
FConstStructView FStateTreePropertyPathBinding::GetSourceDataHandleStruct() const
```

Возвращает результат FConstStructView::Make с аргументами SourceDataHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает FConstStructView::Make(SourceDataHandle)
```

<a id="sym-753584"></a>

## FStateTreePropertyRefPath::FStateTreePropertyRefPath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 261 · prototype

```
FStateTreePropertyRefPath::FStateTreePropertyRefPath()
```

Явное объявление · строки 261–261

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753585"></a>

## FStateTreePropertyRefPath::FStateTreePropertyRefPath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 263 · function

```
FStateTreePropertyRefPath::FStateTreePropertyRefPath(FStateTreeDataHandle InSourceDataHandle,const FPropertyBindingPath & InSourcePath)
```

AST · строки 263–267

```
264 Инициализирует — : SourcePropertyPath(InSourcePath) , SourceDataHandle(InSourceDataHandle)
266 Пустое тело функции.
```

<a id="sym-753586"></a>

## FStateTreePropertyRefPath::GetSourcePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 269 · function

```
const FPropertyBindingPath & FStateTreePropertyRefPath::GetSourcePath() const
```

Границы Ctags · строки 269–269

```
269 Возвращает SourcePropertyPath
```

<a id="sym-753587"></a>

## FStateTreePropertyRefPath::GetMutableSourcePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 271 · function

```
FPropertyBindingPath & FStateTreePropertyRefPath::GetMutableSourcePath()
```

Границы Ctags · строки 271–271

```
271 Возвращает SourcePropertyPath
```

<a id="sym-753588"></a>

## FStateTreePropertyRefPath::SetSourceDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 273 · function

```
void FStateTreePropertyRefPath::SetSourceDataHandle(const FStateTreeDataHandle NewSourceDataHandle)
```

Выполняет присваивание SourceDataHandle из NewSourceDataHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 273–273

```
273 Записывает в SourceDataHandle значение NewSourceDataHandle
```

<a id="sym-753589"></a>

## FStateTreePropertyRefPath::GetSourceDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 274 · function

```
FStateTreeDataHandle FStateTreePropertyRefPath::GetSourceDataHandle() const
```

AST · строки 274–274

```
274 Возвращает SourceDataHandle
```

<a id="sym-753590"></a>

## FStateTreePropertyBindings::FStateTreePropertyBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 318 · prototype

```
UE_API FStateTreePropertyBindings::FStateTreePropertyBindings()
```

[Разбор связанной реализации](symbols-0753.md#sym-752035)

<a id="sym-753591"></a>

## FStateTreePropertyBindings::OnReset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 323 · prototype

```
UE_API void FStateTreePropertyBindings::OnReset()
```

[Разбор связанной реализации](symbols-0753.md#sym-752038)

Комментарий исходника

```
Clears all bindings.
```

<a id="sym-753592"></a>

## FStateTreePropertyBindings::GetPropertyAccess

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 328 · prototype

```
UE_API const FStateTreePropertyAccess * FStateTreePropertyBindings::GetPropertyAccess(const FStateTreePropertyRef & Reference) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752057)

Комментарий исходника

```
@return Referenced property access for provided PropertyRef.
```

<a id="sym-753593"></a>

## FStateTreePropertyBindings::GetMutablePropertyPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 337 · prototype

```
T * FStateTreePropertyBindings::GetMutablePropertyPtr(FStateTreeDataView SourceView,const FStateTreePropertyAccess & PropertyAccess) const
```

[Разбор связанной реализации](symbols-0754.md#sym-753611)

Комментарий исходника

```
Pointer to referenced property 
@param SourceView Data view to referenced property's owner.
@param PropertyAccess Access to the property for which we want to obtain a pointer.
@return Pointer to referenced property if it's type match, nullptr otherwise.
```

<a id="sym-753594"></a>

## FStateTreePropertyBindings::GetNumBindableStructDescriptors

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 340 · prototype

```
UE_API int32 FStateTreePropertyBindings::GetNumBindableStructDescriptors() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752039)

Комментарий исходника

```
~ Begin FPropertyBindingBindingCollection overrides
```

<a id="sym-753595"></a>

## FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 341 · prototype

```
UE_API const FPropertyBindingBindableStructDescriptor * FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle(FConstStructView InSourceHandleView) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752040)

<a id="sym-753596"></a>

## FStateTreePropertyBindings::VisitSourceStructDescriptorInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 342 · prototype

```
UE_API void FStateTreePropertyBindings::VisitSourceStructDescriptorInternal(TFunctionRef<EVisitResult (const FPropertyBindingBindableStructDescriptor & Descriptor)> InFunction) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752043)

<a id="sym-753597"></a>

## FStateTreePropertyBindings::ResolveBindingCopyInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 343 · prototype

```
UE_API bool FStateTreePropertyBindings::ResolveBindingCopyInfo(const FPropertyBindingBinding & InResolvedBinding,const FPropertyBindingPathIndirection & InBindingSourceLeafIndirection,const FPropertyBindingPathIndirection & InBindingTargetLeafIndirection,FPropertyBindingCopyInfo & OutCopyInfo)
```

[Разбор связанной реализации](symbols-0753.md#sym-752044)

<a id="sym-753598"></a>

## FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 347 · prototype

```
UE_API const FPropertyBindingBindableStructDescriptor * FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle(FStateTreeDataHandle InSourceHandle) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752041)

<a id="sym-753599"></a>

## FStateTreePropertyBindings::OnResolvingPaths

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 350 · prototype

```
UE_API bool FStateTreePropertyBindings::OnResolvingPaths()
```

[Разбор связанной реализации](symbols-0753.md#sym-752045)

Комментарий исходника

```
~ Begin FPropertyBindingBindingCollection overrides
```

<a id="sym-753600"></a>

## FStateTreePropertyBindings::GetNumBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 352 · prototype

```
UE_API int32 FStateTreePropertyBindings::GetNumBindings() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752046)

<a id="sym-753601"></a>

## FStateTreePropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 353 · prototype

```
UE_API void FStateTreePropertyBindings::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752047)

<a id="sym-753602"></a>

## FStateTreePropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 354 · prototype

```
UE_API void FStateTreePropertyBindings::ForEachBinding(const FPropertyBindingIndex16 InBegin,const FPropertyBindingIndex16 InEnd,const TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752048)

<a id="sym-753603"></a>

## FStateTreePropertyBindings::ForEachMutableBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 355 · prototype

```
UE_API void FStateTreePropertyBindings::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0753.md#sym-752049)

<a id="sym-753604"></a>

## FStateTreePropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 356 · prototype

```
UE_API void FStateTreePropertyBindings::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752050)

<a id="sym-753605"></a>

## FStateTreePropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 357 · prototype

```
UE_API void FStateTreePropertyBindings::VisitBindings(const FPropertyBindingIndex16 InBegin,const FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752051)

<a id="sym-753606"></a>

## FStateTreePropertyBindings::VisitMutableBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 358 · prototype

```
UE_API void FStateTreePropertyBindings::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0753.md#sym-752052)

<a id="sym-753607"></a>

## FStateTreePropertyBindings::AddBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 361 · prototype

```
UE_API FPropertyBindingBinding * FStateTreePropertyBindings::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0753.md#sym-752053)

<a id="sym-753608"></a>

## FStateTreePropertyBindings::RemoveBindingsInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 362 · prototype

```
UE_API void FStateTreePropertyBindings::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

[Разбор связанной реализации](symbols-0753.md#sym-752054)

<a id="sym-753609"></a>

## FStateTreePropertyBindings::HasBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 363 · prototype

```
UE_API bool FStateTreePropertyBindings::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752055)

<a id="sym-753610"></a>

## FStateTreePropertyBindings::FindBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 364 · prototype

```
UE_API const FPropertyBindingBinding * FStateTreePropertyBindings::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752056)

<a id="sym-753611"></a>

## FStateTreePropertyBindings::GetMutablePropertyPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 389 · function

```
T * FStateTreePropertyBindings::GetMutablePropertyPtr(FStateTreeDataView SourceView,const FStateTreePropertyAccess & PropertyAccess) const
```

AST · строки 389–399

```
391 Вызывает check(SourceView.GetStruct() == PropertyAccess.SourceStructType)
393 Если (!UE::StateTree::PropertyRefHelpers::Validator<std::remove_cv_t<T>>::IsValid(*PropertyAccess.SourceLeafProperty))
395   Возвращает nullptr
398 Возвращает reinterpret_cast<T*>(Super::GetAddress(SourceView, PropertyAccess.SourceIndirection, PropertyAccess.SourceLeafProperty))
```

<a id="sym-753612"></a>

## IStateTreeBindingLookup::~IStateTreeBindingLookup

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 406 · prototype

```
IStateTreeBindingLookup::~IStateTreeBindingLookup()
```

Явное объявление · строки 406–406

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753613"></a>

## IStateTreeBindingLookup::GetPropertyBindingSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 409 · prototype

```
const FPropertyBindingPath * IStateTreeBindingLookup::GetPropertyBindingSource(const FPropertyBindingPath & InTargetPath) const
```

Явное объявление · строки 409–409

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753614"></a>

## IStateTreeBindingLookup::GetPropertyPathDisplayName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 412 · prototype

```
FText IStateTreeBindingLookup::GetPropertyPathDisplayName(const FPropertyBindingPath & InPath,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753615"></a>

## IStateTreeBindingLookup::GetPropertyPathLeafProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 415 · prototype

```
const FProperty * IStateTreeBindingLookup::GetPropertyPathLeafProperty(const FPropertyBindingPath & InPath) const
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753616"></a>

## IStateTreeBindingLookup::GetBindingSourceDisplayName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 418 · prototype

```
FText IStateTreeBindingLookup::GetBindingSourceDisplayName(const FPropertyBindingPath & InTargetPath,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

Явное объявление · строки 418–418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-753617"></a>

## UE::StateTree::GetDescAndPathAsString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 425 · prototype

```
FString UE::StateTree::GetDescAndPathAsString(const FStateTreeBindableStructDesc & Desc,const FPropertyBindingPath & Path)
```

[Разбор связанной реализации](symbols-0753.md#sym-752029)

Комментарий исходника

```
@return desc and path as a display string.
```

<a id="sym-753618"></a>

## UE::StateTree::GetUsageFromMetaData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 433 · prototype

```
EStateTreePropertyUsage UE::StateTree::GetUsageFromMetaData(const FProperty * Property)
```

[Разбор связанной реализации](symbols-0753.md#sym-752030)

Комментарий исходника

```
Returns property usage based on the Category metadata of given property.
@param Property Handle to property where value is got from.
@return found usage type, or EStateTreePropertyUsage::Invalid if not found.
```

<a id="sym-753619"></a>

## UE::StateTree::GetStructSingleOutputProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyBindings.h, строка 436 · prototype

```
const FProperty * UE::StateTree::GetStructSingleOutputProperty(const UStruct & InStruct)
```

[Разбор связанной реализации](symbols-0753.md#sym-752031)

Комментарий исходника

```
@return struct's property which is the only one marked as Output. Returns null otherwise.
```

<a id="sym-753620"></a>

## FStateTreePropertyFunctionBase::Execute

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyFunctionBase.h, строка 48 · function

```
void FStateTreePropertyFunctionBase::Execute(FStateTreeExecutionContext & Context) const
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-753621"></a>

## FStateTreePropertyFunctionBase::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyFunctionBase.h, строка 51 · function

```
FName FStateTreePropertyFunctionBase::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Function". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает FName("StateTreeEditorStyle|Node.Function")
```

<a id="sym-753622"></a>

## FStateTreePropertyFunctionBase::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyFunctionBase.h, строка 56 · prototype

```
UE_API FColor FStateTreePropertyFunctionBase::GetIconColor() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752058)

<a id="sym-753623"></a>

## UE::StateTree::PropertyRefHelpers::Private::ResolvePropertyReferenceIndirections

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 26 · prototype

```
UE_API TOptional<FResolvePropertyReferenceIndirectionsResult> UE::StateTree::PropertyRefHelpers::Private::ResolvePropertyReferenceIndirections(const FStateTreePropertyRef & InPropertyRef,FStateTreeInstanceStorage & InInstanceDataStorage,const ExecutionContext::ITemporaryStorage * InTemporaryStorage,const FStateTreeExecutionFrame & InExecutionFrame)
```

[Разбор связанной реализации](symbols-0753.md#sym-752059)

<a id="sym-753624"></a>

## UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 35 · function

```
T * UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty(const FStateTreePropertyRef & PropertyRef,FStateTreeInstanceStorage & InstanceDataStorage,const FStateTreeExecutionFrame & ExecutionFrame,const FStateTreeExecutionFrame * ParentExecutionFrame,const FProperty ** OutSourceProperty=nullptr)
```

AST · строки 35–39

```
37 Объявляет — constexpr ExecutionContext::ITemporaryStorage* TemporaryStorage = nullptr;
38 Возвращает GetMutablePtrToProperty<T>(PropertyRef, InstanceDataStorage, TemporaryStorage, ExecutionFrame, OutSourceProperty)
```

<a id="sym-753625"></a>

## UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 50 · function

```
T * UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty(const FStateTreePropertyRef & InPropertyRef,FStateTreeInstanceStorage & InInstanceDataStorage,const ExecutionContext::ITemporaryStorage * InTemporaryStorage,const FStateTreeExecutionFrame & InExecutionFrame,const FProperty ** OutSourceProperty=nullptr)
```

AST · строки 50–67

```
52 Объявляет — using namespace Private;
53 Если (TOptional<FResolvePropertyReferenceIndirectionsResult> OptionalResult = ResolvePropertyReferenceIndirections(InPropertyRef, InInstanceDataStorage, InTemporaryStorage, InExecutionFrame))
55   Объявляет — const FResolvePropertyReferenceIndirectionsResult& Result = OptionalResult.GetValue();
56   Вызывает check(Result.PropertyAccess && Result.PropertyBindings)
58   Если (OutSourceProperty)
60     Записывает в *OutSourceProperty значение Result.PropertyAccess->SourceLeafProperty
63   Возвращает Result.PropertyBindings->GetMutablePropertyPtr<T>(Result.SourceView, *Result.PropertyAccess)
66 Возвращает nullptr
```

<a id="sym-753626"></a>

## UE::StateTree::PropertyRefHelpers::GetMutablePtrTupleToProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 71 · function

```
TTuple<T * ...> UE::StateTree::PropertyRefHelpers::GetMutablePtrTupleToProperty(const FStateTreePropertyRef & PropertyRef,FStateTreeInstanceStorage & InstanceDataStorage,const FStateTreeExecutionFrame & ExecutionFrame,const FStateTreeExecutionFrame * ParentExecutionFrame)
```

AST · строки 71–75

```
73 Объявляет — constexpr ExecutionContext::ITemporaryStorage* TemporaryStorage = nullptr;
74 Возвращает GetMutablePtrTupleToProperty<T...>(PropertyRef, InstanceDataStorage, TemporaryStorage, ExecutionFrame)
```

<a id="sym-753627"></a>

## UE::StateTree::PropertyRefHelpers::GetMutablePtrTupleToProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 85 · function

```
TTuple<T * ...> UE::StateTree::PropertyRefHelpers::GetMutablePtrTupleToProperty(const FStateTreePropertyRef & InPropertyRef,FStateTreeInstanceStorage & InInstanceDataStorage,const ExecutionContext::ITemporaryStorage * InTemporaryStorage,const FStateTreeExecutionFrame & InExecutionFrame)
```

AST · строки 85–97

```
87 Объявляет — using namespace Private;
88 Если (TOptional<FResolvePropertyReferenceIndirectionsResult> OptionalResult = ResolvePropertyReferenceIndirections(InPropertyRef, InInstanceDataStorage, InTemporaryStorage, InExecutionFrame))
90   Объявляет — const FResolvePropertyReferenceIndirectionsResult& Result = OptionalResult.GetValue();
91   Вызывает check(Result.PropertyAccess && Result.PropertyBindings)
93   Возвращает TTuple<T*...>(Result.PropertyBindings->GetMutablePropertyPtr<T>(Result.SourceView, *Result.PropertyAccess)...)
96 Возвращает TTuple<T*...>{}
```

<a id="sym-753628"></a>

## FStateTreePropertyRef::FStateTreePropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 140 · prototype

```
FStateTreePropertyRef::FStateTreePropertyRef()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753629"></a>

## FStateTreePropertyRef::GetMutablePtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 144 · function

```
T * FStateTreePropertyRef::GetMutablePtr(const FStateTreeExecutionContext & Context) const
```

AST · строки 144–150

```
146 Объявляет — const FStateTreeExecutionFrame* CurrentlyProcessedFrame = Context.GetCurrentlyProcessedFrame();
147 Вызывает check(CurrentlyProcessedFrame)
149 Возвращает UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<T>(*this, Context.GetMutableInstanceData()->GetMutableStorage(), Context.GetCurrentlyProcessedTemporaryStorage().Get(), *CurrentlyProcessedFrame)
```

<a id="sym-753630"></a>

## FStateTreePropertyRef::GetPtrFromStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 154 · function

```
std::conditional_t<bWithWriteAccess,T *,const T * > FStateTreePropertyRef::GetPtrFromStrongExecutionContext(const TStateTreeStrongExecutionContext<bWithWriteAccess> & Context)
```

AST · строки 154–163

```
156 Объявляет — UE::StateTree::Async::FActivePathInfo ActivePath = Context.GetActivePathInfo();
157 Если (ActivePath.IsValid())
159   Возвращает UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<T>(*this, *Context.Storage, Context.TemporaryStorage.Get(), *ActivePath.Frame)
162 Возвращает nullptr
```

<a id="sym-753631"></a>

## FStateTreePropertyRef::GetMutablePtrTuple

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 167 · function

```
TTuple<T * ...> FStateTreePropertyRef::GetMutablePtrTuple(const FStateTreeExecutionContext & Context) const
```

AST · строки 167–173

```
169 Объявляет — const FStateTreeExecutionFrame* CurrentlyProcessedFrame = Context.GetCurrentlyProcessedFrame();
170 Вызывает check(CurrentlyProcessedFrame)
172 Возвращает UE::StateTree::PropertyRefHelpers::GetMutablePtrTupleToProperty<T...>(*this, Context.GetMutableInstanceData()->GetMutableStorage(), Context.GetCurrentlyProcessedTemporaryStorage().Get(), *CurrentlyProcessedFrame, Context.GetCurrentlyProcessedParentFrame())
```

<a id="sym-753632"></a>

## FStateTreePropertyRef::GetPtrTupleFromStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 177 · function

```
std::conditional_t<bWithWriteAccess,TTuple<T * ...>,TTuple<const T * ...>> FStateTreePropertyRef::GetPtrTupleFromStrongExecutionContext(const TStateTreeStrongExecutionContext<bWithWriteAccess> & Context) const
```

AST · строки 177–186

```
179 Объявляет — UE::StateTree::Async::FActivePathInfo ActivePath = Context.GetActivePathInfo();
180 Если (ActivePath.IsValid())
182   Возвращает UE::StateTree::PropertyRefHelpers::GetMutablePtrTupleToProperty<T...>(*this, *Context.Storage, Context.TemporaryStorage.Get(), *ActivePath.Frame)
185 Возвращает {}
```

<a id="sym-753633"></a>

## FStateTreePropertyRef::GetRefAccessIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 192 · function

```
FStateTreeIndex16 FStateTreePropertyRef::GetRefAccessIndex() const
```

AST · строки 192–195

```
194 Возвращает RefAccessIndex
```

<a id="sym-753634"></a>

## FStateTreePropertyRef::SerializeFromMismatchedTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 198 · function

```
bool FStateTreePropertyRef::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 198–211

```
200 Объявляет — static const FName StateTreeStructRefName("StateTreeStructRef");
201 Если (Tag.GetType().IsStruct(StateTreeStructRefName))
205   Объявляет — FStateTreeStructRef TempStructRef;
206   Вызывает FStateTreeStructRef::StaticStruct()->SerializeItem(Slot, &TempStructRef, nullptr)
207   Возвращает true
210 Возвращает false
```

<a id="sym-753635"></a>

## TStateTreePropertyRef::GetMutablePtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 256 · function

```
TRef * TStateTreePropertyRef::GetMutablePtr(const FStateTreeExecutionContext & Context) const
```

AST · строки 256–259

```
258 Возвращает PropertyRef.GetMutablePtr<TRef>(Context)
```

<a id="sym-753636"></a>

## TStateTreePropertyRef::GetPtrFromStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 263 · function

```
std::conditional_t<bWithWriteAccess,TRef *,const TRef * > TStateTreePropertyRef::GetPtrFromStrongExecutionContext(const TStateTreeStrongExecutionContext<bWithWriteAccess> & Context)
```

AST · строки 263–266

```
265 Возвращает PropertyRef.GetPtrFromStrongExecutionContext<TRef, bWithWriteAccess>(Context)
```

<a id="sym-753637"></a>

## TStateTreePropertyRef::GetMutablePtrTuple

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 269 · function

```
TTuple<TRef *,TArray<TRef> * > TStateTreePropertyRef::GetMutablePtrTuple(const FStateTreeExecutionContext & Context) const
```

AST · строки 269–272

```
271 Возвращает PropertyRef.GetMutablePtrTuple<TRef, TArray<TRef>>(Context)
```

<a id="sym-753638"></a>

## TStateTreePropertyRef::GetPtrTupleFromStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 276 · function

```
TStateTreePropertyRef::GetPtrTupleFromStrongExecutionContext(const TStateTreeStrongExecutionContext<bWithWriteAccess> & Context) const
```

AST · строки 276–279

```
278 Возвращает PropertyRef.GetPtrTupleFromStrongExecutionContext<TRef, TArray<TRef>>(Context)
```

<a id="sym-753639"></a>

## TStateTreePropertyRef::GetInternalPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 285 · function

```
FStateTreePropertyRef TStateTreePropertyRef::GetInternalPropertyRef() const
```

AST · строки 285–288

```
287 Возвращает PropertyRef
```

<a id="sym-753640"></a>

## FStateTreePropertyRefExternalHandle::FStateTreePropertyRefExternalHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 297 · function

```
FStateTreePropertyRefExternalHandle::FStateTreePropertyRefExternalHandle(FStateTreePropertyRef InPropertyRef,FStateTreeExecutionContext & InContext)
```

AST · строки 297–303

```
298 Инициализирует — : WeakInstanceStorage(InContext.GetMutableInstanceData()->GetWeakMutableStorage()) , WeakStateTree(InContext.GetCurrentlyProcessedFrame()->StateTree) , RootState(InContext.GetCurrentlyProcessedFrame()->RootState) , PropertyRef(InPropertyRef)
302 Пустое тело функции.
```

<a id="sym-753641"></a>

## FStateTreePropertyRefExternalHandle::GetMutablePtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 307 · function

```
TRef * FStateTreePropertyRefExternalHandle::GetMutablePtr() const
```

AST · строки 307–310

```
309 Возвращает GetMutablePtrTuple<TRef>().template Get<0>()
```

<a id="sym-753642"></a>

## FStateTreePropertyRefExternalHandle::GetMutablePtrTuple

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 314 · function

```
TTuple<TRef * ...> FStateTreePropertyRefExternalHandle::GetMutablePtrTuple() const
```

AST · строки 314–332

```
316 Если (!WeakInstanceStorage.IsValid())
318   Возвращает TTuple<TRef*...>{}
321 Объявляет — FStateTreeInstanceStorage& InstanceStorage = *WeakInstanceStorage.Pin();
322 Объявляет — TConstArrayView<FStateTreeExecutionFrame> ActiveFrames = InstanceStorage.GetExecutionState().ActiveFrames;
323 Объявляет — const FStateTreeExecutionFrame* ParentFrame = nullptr;
324 Объявляет — const FStateTreeExecutionFrame* Frame = FStateTreeExecutionContext::FindFrame(WeakStateTree.Get(), RootState, ActiveFrames, ParentFrame);
326 Если (Frame == nullptr)
328   Возвращает TTuple<TRef*...>{}
331 Возвращает UE::StateTree::PropertyRefHelpers::GetMutablePtrTupleToProperty<TRef...>(PropertyRef, InstanceStorage, *Frame, ParentFrame)
```

<a id="sym-753643"></a>

## TStateTreePropertyRefExternalHandle::TStateTreePropertyRefExternalHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 345 · function

```
TStateTreePropertyRefExternalHandle::TStateTreePropertyRefExternalHandle(TStateTreePropertyRef<TRef> InPropertyRef,FStateTreeExecutionContext & InContext)
```

AST · строки 345–348

```
346 Инициализирует — : FStateTreePropertyRefExternalHandle(InPropertyRef.GetInternalPropertyRef(), InContext)
347 Пустое тело функции.
```

<a id="sym-753644"></a>

## TStateTreePropertyRefExternalHandle::GetMutablePtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 351 · function

```
TRef * TStateTreePropertyRefExternalHandle::GetMutablePtr() const
```

AST · строки 351–354

```
353 Возвращает FStateTreePropertyRefExternalHandle::GetMutablePtr<TRef>()
```

<a id="sym-753645"></a>

## TStateTreePropertyRefExternalHandle::GetMutablePtrTuple

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 357 · function

```
TTuple<TRef *,TArray<TRef> * > TStateTreePropertyRefExternalHandle::GetMutablePtrTuple() const
```

AST · строки 357–360

```
359 Возвращает FStateTreePropertyRefExternalHandle::GetMutablePtrTuple<TRef, TArray<TRef>>()
```

<a id="sym-753646"></a>

## FStateTreeBlueprintPropertyRef::FStateTreeBlueprintPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 397 · prototype

```
FStateTreeBlueprintPropertyRef::FStateTreeBlueprintPropertyRef()
```

Явное объявление · строки 397–397

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753647"></a>

## FStateTreeBlueprintPropertyRef::GetRefType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 400 · function

```
EStateTreePropertyRefType FStateTreeBlueprintPropertyRef::GetRefType() const
```

AST · строки 400–400

```
400 Возвращает RefType
```

<a id="sym-753648"></a>

## FStateTreeBlueprintPropertyRef::IsRefToArray

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 403 · function

```
bool FStateTreeBlueprintPropertyRef::IsRefToArray() const
```

AST · строки 403–403

```
403 Возвращает bIsRefToArray
```

<a id="sym-753649"></a>

## FStateTreeBlueprintPropertyRef::GetTypeObject

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 406 · function

```
UObject * FStateTreeBlueprintPropertyRef::GetTypeObject() const
```

AST · строки 406–406

```
406 Возвращает TypeObject
```

<a id="sym-753650"></a>

## FStateTreeBlueprintPropertyRef::IsOptional

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRef.h, строка 409 · function

```
bool FStateTreeBlueprintPropertyRef::IsOptional() const
```

AST · строки 409–409

```
409 Возвращает bIsOptional
```

<a id="sym-753651"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyRefCompatibleWithProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 36 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyRefCompatibleWithProperty(const FProperty & RefProperty,const FProperty & SourceProperty,const void * PropertyRefAddress,const void * SourceAddress)
```

[Разбор связанной реализации](symbols-0753.md#sym-752062)

Комментарий исходника

```
@param RefProperty Property of PropertyRef type.
@param SourceProperty Property to check its type compatibility.
@param PropertyRefAddress Address of PropertyRef
@param SourceAddress Address of checked property value.
@return true if SourceProperty type is compatible with PropertyRef.
```

<a id="sym-753652"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 43 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(TConstArrayView<FPropertyBindingPathIndirection> SourcePropertyPathIndirections,FStateTreeBindableStructDesc SourceStruct)
```

[Разбор связанной реализации](symbols-0753.md#sym-752065)

Комментарий исходника

```
@param SourcePropertyPathIndirections Path indirections of the referenced property.
@param SourceStruct Bindable owner of referenced property.
@return true if property can be referenced by PropertyRef.
```

<a id="sym-753653"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 46 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(TConstArrayView<FStateTreePropertyPathIndirection> SourcePropertyPathIndirections,FStateTreeBindableStructDesc SourceStruct)
```

[Разбор связанной реализации](symbols-0753.md#sym-752064)

<a id="sym-753654"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 54 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(const FProperty & SourceProperty,TConstArrayView<FBindingChainElement> BindingChain,FStateTreeBindableStructDesc SourceStruct)
```

[Разбор связанной реализации](symbols-0753.md#sym-752066)

Комментарий исходника

```
@param SourceProperty Referenced property.
@param BindingChain Binding chain to referenced property.
@param SourceStruct Bindable owner of referenced property.
@return true if property can be referenced by PropertyRef.
```

<a id="sym-753655"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyRefMarkedAsOptional

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 61 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyRefMarkedAsOptional(const FProperty & RefProperty,const void * PropertyRefAddress)
```

[Разбор связанной реализации](symbols-0753.md#sym-752071)

Комментарий исходника

```
@param RefProperty Property of PropertyRef type.
@param PropertyRefAddress Address of PropertyRef.
@return true if PropertyRef is marked as optional.
```

<a id="sym-753656"></a>

## UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypesAsPins

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 67 · prototype

```
TArray<FEdGraphPinType,TInlineAllocator<1>> UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypesAsPins(const FProperty & RefProperty)
```

[Разбор связанной реализации](symbols-0753.md#sym-752072)

Комментарий исходника

```
@param RefProperty Property of PropertyRef type
@return PinTypes for PropertyRef's internal types
```

<a id="sym-753657"></a>

## UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypeAsPin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 74 · prototype

```
FEdGraphPinType UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypeAsPin(const FProperty & RefProperty,const void * PropertyRefAddress)
```

[Разбор связанной реализации](symbols-0753.md#sym-752069)

Комментарий исходника

```
@param RefProperty Property of PropertyRef type
@param PropertyRefAddress Address of PropertyRef.
@return PinType for PropertyRef's internal type
```

<a id="sym-753658"></a>

## UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 80 · prototype

```
FEdGraphPinType UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin(const FStateTreeBlueprintPropertyRef & InPropertyRef)
```

[Разбор связанной реализации](symbols-0753.md#sym-752067)

Комментарий исходника

```
@param InPropertyRef PropertyRef to get internal type from.
@return PinType for Blueprint PropertyRef's internal type
```

<a id="sym-753659"></a>

## UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeFromPin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 88 · prototype

```
void UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeFromPin(const FEdGraphPinType & PinType,EStateTreePropertyRefType & OutRefType,bool & bOutIsArray,UObject * & OutObjectType)
```

[Разбор связанной реализации](symbols-0753.md#sym-752070)

Комментарий исходника

```
@param PinType Pin to get type from.
@param OutRefType PropertyRef's referenced type.
@param bOutIsArray True if PropertyRef references an array property.
@param OutObjectType Referenced type's specific object.
```

<a id="sym-753660"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 95 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyRef(const FProperty & Property)
```

[Разбор связанной реализации](symbols-0753.md#sym-752074)

Комментарий исходника

```
@param Property Property to check
@return true if Property is a PropertyRef
```

<a id="sym-753661"></a>

## UE::StateTree::PropertyRefHelpers::IsBlueprintPropertyRefCompatibleWithProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 102 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsBlueprintPropertyRefCompatibleWithProperty(const FProperty & SourceProperty,const void * PropertyRefAddress)
```

[Разбор связанной реализации](symbols-0753.md#sym-752073)

Комментарий исходника

```
@param SourceProperty Property to check it's type compatibility.
@param PropertyRefAddress Address of PropertyRef
@return true if SourceProperty type is compatible with Blueprint PropertyRef.
```

<a id="sym-753662"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 111 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 111–111

```
111 Возвращает true
```

<a id="sym-753663"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 117 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 117–117

```
117 Возвращает Property.IsA<FBoolProperty>()
```

<a id="sym-753664"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 123 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 123–123

```
123 Возвращает Property.IsA<FByteProperty>()
```

<a id="sym-753665"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 129 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 129–129

```
129 Возвращает Property.IsA<FIntProperty>()
```

<a id="sym-753666"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 135 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 135–135

```
135 Возвращает Property.IsA<FInt64Property>()
```

<a id="sym-753667"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 141 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 141–141

```
141 Возвращает Property.IsA<FFloatProperty>()
```

<a id="sym-753668"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 147 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 147–147

```
147 Возвращает Property.IsA<FDoubleProperty>()
```

<a id="sym-753669"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 153 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 153–153

```
153 Возвращает Property.IsA<FNameProperty>()
```

<a id="sym-753670"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 159 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 159–159

```
159 Возвращает Property.IsA<FStrProperty>()
```

<a id="sym-753671"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 165 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 165–165

```
165 Возвращает Property.IsA<FTextProperty>()
```

<a id="sym-753672"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 171 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 171–179

```
173 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(&Property))
175   Возвращает Validator<typename T::ElementType>::IsValid(*ArrayProperty->Inner)
178 Возвращает false
```

<a id="sym-753673"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 185 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 185–188

```
187 Возвращает Property.IsA<FByteProperty>()
```

<a id="sym-753674"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 192 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithStruct(const FProperty & Property,const class UScriptStruct & Struct)
```

[Разбор связанной реализации](symbols-0753.md#sym-752077)

Комментарий исходника

```
Checks if provided property is compatible with selected ScriptStruct.
```

<a id="sym-753675"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 197 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 197–205

```
199 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&Property))
201   Возвращает StructProperty->Struct->IsChildOf(TBaseStructure<T>::Get())
204 Возвращает false
```

<a id="sym-753676"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithClass

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 209 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithClass(const FProperty & Property,const class UClass & Class)
```

[Разбор связанной реализации](symbols-0753.md#sym-752076)

Комментарий исходника

```
Checks if provided property is compatible with selected Class.
```

<a id="sym-753677"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 214 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 214–222

```
216 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(&Property))
218   Возвращает ObjectProperty->PropertyClass == TRemovePointer<T>::Type::StaticClass()
221 Возвращает false
```

<a id="sym-753678"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithEnum

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 226 · prototype

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithEnum(const FProperty & Property,const class UEnum & Enum)
```

[Разбор связанной реализации](symbols-0753.md#sym-752075)

Комментарий исходника

```
Checks if provided property is compatible with selected Enum.
```

<a id="sym-753679"></a>

## UE::StateTree::PropertyRefHelpers::Validator::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreePropertyRefHelpers.h, строка 231 · function

```
bool UE::StateTree::PropertyRefHelpers::Validator::IsValid(const FProperty & Property)
```

AST · строки 231–239

```
233 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(&Property))
235   Возвращает EnumProperty->GetEnum() == StaticEnum<T>()
238 Возвращает false
```

<a id="sym-753680"></a>

## FStateTreeReference::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 22 · function

```
bool FStateTreeReference::IsValid() const
```

Результат определяет оператор != для левого операнда StateTree и правого операнда nullptr.

AST · строки 22–25

```
24 Возвращает StateTree != nullptr
```

<a id="sym-753681"></a>

## FStateTreeReference::SetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 28 · function

```
void FStateTreeReference::SetStateTree(UStateTree * NewStateTree)
```

AST · строки 28–32

```
30 Записывает в StateTree значение NewStateTree
31 Вызывает SyncParameters()
```

<a id="sym-753682"></a>

## FStateTreeReference::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 35 · function

```
const UStateTree * FStateTreeReference::GetStateTree() const
```

AST · строки 35–38

```
37 Возвращает StateTree
```

<a id="sym-753683"></a>

## FStateTreeReference::GetMutableStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 41 · function

```
UStateTree * FStateTreeReference::GetMutableStateTree()
```

AST · строки 41–44

```
43 Возвращает StateTree
```

<a id="sym-753684"></a>

## FStateTreeReference::GetGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 47 · function

```
FConstStructView FStateTreeReference::GetGlobalParameters() const
```

AST · строки 47–51

```
49 Вызывает ConditionallySyncParameters()
50 Возвращает Parameters.GetValue()
```

<a id="sym-753685"></a>

## FStateTreeReference::GetMutableGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 54 · function

```
FStructView FStateTreeReference::GetMutableGlobalParameters()
```

AST · строки 54–58

```
56 Вызывает ConditionallySyncParameters()
57 Возвращает Parameters.GetMutableValue()
```

<a id="sym-753686"></a>

## FStateTreeReference::GetParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 61 · function

```
const FInstancedPropertyBag & FStateTreeReference::GetParameters() const
```

Границы Ctags · строки 61–65

```
63 Вызывает ConditionallySyncParameters()
64 Возвращает Parameters
```

<a id="sym-753687"></a>

## FStateTreeReference::GetMutableParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 68 · function

```
FInstancedPropertyBag & FStateTreeReference::GetMutableParameters()
```

Границы Ctags · строки 68–72

```
70 Вызывает ConditionallySyncParameters()
71 Возвращает Parameters
```

<a id="sym-753688"></a>

## FStateTreeReference::SyncParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 77 · prototype

```
UE_API void FStateTreeReference::SyncParameters()
```

[Разбор связанной реализации](symbols-0753.md#sym-752078)

Комментарий исходника

```
Enforce self parameters to be compatible with those exposed by the selected StateTree asset.
```

<a id="sym-753689"></a>

## FStateTreeReference::RequiresParametersSync

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 83 · prototype

```
UE_API bool FStateTreeReference::RequiresParametersSync() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752079)

Комментарий исходника

```
Indicates if current parameters are compatible with those available in the selected StateTree asset.
@return true when parameters requires to be synced to be compatible with those available in the selected StateTree asset, false otherwise.
```

<a id="sym-753690"></a>

## FStateTreeReference::ConditionallySyncParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 86 · prototype

```
UE_API void FStateTreeReference::ConditionallySyncParameters() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752080)

Комментарий исходника

```
Sync parameters to match the asset if required.
```

<a id="sym-753691"></a>

## FStateTreeReference::IsPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 89 · function

```
bool FStateTreeReference::IsPropertyOverridden(const FGuid PropertyID) const
```

Возвращает результат PropertyOverrides.Contains с аргументами PropertyID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает PropertyOverrides.Contains(PropertyID)
```

<a id="sym-753692"></a>

## FStateTreeReference::SetPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 95 · prototype

```
UE_API void FStateTreeReference::SetPropertyOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

[Разбор связанной реализации](symbols-0753.md#sym-752081)

Комментарий исходника

```
Sets the override status of specified property by ID.
```

<a id="sym-753693"></a>

## FStateTreeReference::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 97 · prototype

```
UE_API bool FStateTreeReference::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0753.md#sym-752082)

<a id="sym-753694"></a>

## FStateTreeReference::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 98 · prototype

```
UE_API void FStateTreeReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0753.md#sym-752083)

<a id="sym-753695"></a>

## FStateTreeReferenceOverrideItem::FStateTreeReferenceOverrideItem

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 133 · prototype

```
FStateTreeReferenceOverrideItem::FStateTreeReferenceOverrideItem()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753696"></a>

## FStateTreeReferenceOverrideItem::FStateTreeReferenceOverrideItem

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 134 · function

```
FStateTreeReferenceOverrideItem::FStateTreeReferenceOverrideItem(const FGameplayTag InStateTag,const FStateTreeReference & InStateTreeReference)
```

AST · строки 134–138

```
135 Инициализирует — : StateTag(InStateTag) , StateTreeReference(InStateTreeReference)
137 Пустое тело функции.
```

<a id="sym-753697"></a>

## FStateTreeReferenceOverrideItem::FStateTreeReferenceOverrideItem

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 139 · function

```
FStateTreeReferenceOverrideItem::FStateTreeReferenceOverrideItem(const FGameplayTag InStateTag,FStateTreeReference && InStateTreeReference)
```

AST · строки 139–143

```
140 Инициализирует — : StateTag(InStateTag) , StateTreeReference(MoveTemp(InStateTreeReference))
142 Пустое тело функции.
```

<a id="sym-753698"></a>

## FStateTreeReferenceOverrideItem::GetStateTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 145 · function

```
FGameplayTag FStateTreeReferenceOverrideItem::GetStateTag() const
```

AST · строки 145–148

```
147 Возвращает StateTag
```

<a id="sym-753699"></a>

## FStateTreeReferenceOverrideItem::GetStateTreeReference

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 150 · function

```
const FStateTreeReference & FStateTreeReferenceOverrideItem::GetStateTreeReference() const
```

Границы Ctags · строки 150–153

```
152 Возвращает StateTreeReference
```

<a id="sym-753700"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 155 · function

```
uint32 GetTypeHash(const FStateTreeReferenceOverrideItem & Item)
```

AST · строки 155–158

```
157 Возвращает HashCombine(GetTypeHash(Item.StateTag), GetTypeHash(Item.StateTreeReference.GetStateTree()))
```

<a id="sym-753701"></a>

## FStateTreeReferenceOverrides::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 182 · function

```
void FStateTreeReferenceOverrides::Reset()
```

Передаёт управление OverrideItems.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает OverrideItems.Empty()
```

<a id="sym-753702"></a>

## FStateTreeReferenceOverrides::AddOverride

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 188 · function

```
void FStateTreeReferenceOverrides::AddOverride(const FGameplayTag StateTag,const FStateTreeReference & StateTreeReference)
```

AST · строки 188–203

```
190 Объявляет — FStateTreeReferenceOverrideItem* FoundOverride = OverrideItems.FindByPredicate([StateTag](const FStateTreeReferenceOverrideItem& Override) { return Override.GetStateTag() == StateTag; });
195 Если (FoundOverride)
197   Записывает в *FoundOverride значение FStateTreeReferenceOverrideItem(StateTag, StateTreeReference)
199 Иначе
201   Вызывает OverrideItems.Emplace(StateTag, StateTreeReference)
```

<a id="sym-753703"></a>

## FStateTreeReferenceOverrides::AddOverride::__anon61ed1b730202

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 191 · function

```
FStateTreeReferenceOverrides::AddOverride::__anon61ed1b730202(const FStateTreeReferenceOverrideItem& Override)
```

Лямбда AST · строки 191–193

```
190 Захват лямбды — [StateTag]
192 Возвращает Override.GetStateTag() == StateTag
```

<a id="sym-753704"></a>

## FStateTreeReferenceOverrides::AddOverride

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 206 · function

```
void FStateTreeReferenceOverrides::AddOverride(FStateTreeReferenceOverrideItem OverrideItem)
```

AST · строки 206–221

```
208 Объявляет — FStateTreeReferenceOverrideItem* FoundOverride = OverrideItems.FindByPredicate([&OverrideItem](const FStateTreeReferenceOverrideItem& Override) { return Override.GetStateTag() == OverrideItem.GetStateTag(); });
213 Если (FoundOverride)
215   Записывает в *FoundOverride значение MoveTemp(OverrideItem)
217 Иначе
219   Вызывает OverrideItems.Emplace(MoveTemp(OverrideItem))
```

<a id="sym-753705"></a>

## FStateTreeReferenceOverrides::AddOverride::__anon61ed1b730302

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 209 · function

```
FStateTreeReferenceOverrides::AddOverride::__anon61ed1b730302(const FStateTreeReferenceOverrideItem& Override)
```

Лямбда AST · строки 209–211

```
208 Захват лямбды — [&OverrideItem]
210 Возвращает Override.GetStateTag() == OverrideItem.GetStateTag()
```

<a id="sym-753706"></a>

## FStateTreeReferenceOverrides::RemoveOverride

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 224 · function

```
bool FStateTreeReferenceOverrides::RemoveOverride(const FGameplayTag StateTag)
```

AST · строки 224–238

```
226 Объявляет — const int32 Index = OverrideItems.IndexOfByPredicate([StateTag](const FStateTreeReferenceOverrideItem& Override) { return Override.GetStateTag() == StateTag; });
231 Если (Index != INDEX_NONE)
233   Вызывает OverrideItems.RemoveAtSwap(Index)
234   Возвращает true
237 Возвращает false
```

<a id="sym-753707"></a>

## FStateTreeReferenceOverrides::RemoveOverride::__anon61ed1b730402

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 227 · function

```
FStateTreeReferenceOverrides::RemoveOverride::__anon61ed1b730402(const FStateTreeReferenceOverrideItem& Override)
```

Лямбда AST · строки 227–229

```
226 Захват лямбды — [StateTag]
228 Возвращает Override.GetStateTag() == StateTag
```

<a id="sym-753708"></a>

## FStateTreeReferenceOverrides::GetOverrideItems

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 240 · function

```
TConstArrayView<FStateTreeReferenceOverrideItem> FStateTreeReferenceOverrides::GetOverrideItems() const
```

AST · строки 240–243

```
242 Возвращает OverrideItems
```

<a id="sym-753709"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeReference.h, строка 245 · function

```
uint32 GetTypeHash(const FStateTreeReferenceOverrides & Overrides)
```

Возвращает результат GetTypeHash с аргументами Overrides.OverrideItems. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает GetTypeHash(Overrides.OverrideItems)
```

<a id="sym-753710"></a>

## UStateTreeSchema::IsStructAllowed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 36 · function

```
bool UStateTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-753711"></a>

## UStateTreeSchema::IsClassAllowed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 42 · function

```
bool UStateTreeSchema::IsClassAllowed(const UClass * InScriptStruct) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-753712"></a>

## UStateTreeSchema::IsExternalItemAllowed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 48 · function

```
bool UStateTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-753713"></a>

## UStateTreeSchema::IsScheduledTickAllowed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 54 · function

```
bool UStateTreeSchema::IsScheduledTickAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-753714"></a>

## UStateTreeSchema::IsStateSelectionAllowed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 60 · function

```
bool UStateTreeSchema::IsStateSelectionAllowed(EStateTreeStateSelectionBehavior InBehavior) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 60–63

```
62 Возвращает true
```

<a id="sym-753715"></a>

## UStateTreeSchema::IsStateTypeAllowed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 66 · function

```
bool UStateTreeSchema::IsStateTypeAllowed(EStateTreeStateType InStateType) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 66–69

```
68 Возвращает true
```

<a id="sym-753716"></a>

## UStateTreeSchema::IsChildOfBlueprintBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 76 · prototype

```
UE_API bool UStateTreeSchema::IsChildOfBlueprintBase(const UClass * InClass)
```

[Разбор связанной реализации](symbols-0753.md#sym-752084)

Комментарий исходника

```
Helper function to check if a class is any of the Blueprint extendable item classes (Eval, Task, Condition).
Can be used to quickly accept all of those classes in IsClassAllowed().
@return True if the class is a StateTree item Blueprint base class.
```

<a id="sym-753717"></a>

## UStateTreeSchema::GetContextDataDescs

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 79 · function

```
TConstArrayView<FStateTreeExternalDataDesc> UStateTreeSchema::GetContextDataDescs() const
```

AST · строки 79–82

```
81 Возвращает {}
```

<a id="sym-753718"></a>

## UStateTreeSchema::GetGlobalParameterDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 85 · prototype

```
UE_API EStateTreeParameterDataType UStateTreeSchema::GetGlobalParameterDataType() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752085)

Комментарий исходника

```
@return the global parameter type used by the schema.
```

<a id="sym-753719"></a>

## UStateTreeSchema::GetStateSelectionRules

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 88 · prototype

```
UE_API EStateTreeStateSelectionRules UStateTreeSchema::GetStateSelectionRules() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752086)

Комментарий исходника

```
@return the selection rules used by the schema.
```

<a id="sym-753720"></a>

## UStateTreeSchema::Link

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 91 · function

```
bool UStateTreeSchema::Link(FStateTreeLinker & Linker)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–94

```
93 Возвращает true
```

<a id="sym-753721"></a>

## UStateTreeSchema::AllowEnterConditions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 98 · function

```
bool UStateTreeSchema::AllowEnterConditions() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 98–101

```
100 Возвращает true
```

<a id="sym-753722"></a>

## UStateTreeSchema::AllowUtilityConsiderations

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 104 · function

```
bool UStateTreeSchema::AllowUtilityConsiderations() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 104–107

```
106 Возвращает true
```

<a id="sym-753723"></a>

## UStateTreeSchema::AllowEvaluators

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 110 · function

```
bool UStateTreeSchema::AllowEvaluators() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 110–113

```
112 Возвращает true
```

<a id="sym-753724"></a>

## UStateTreeSchema::AllowMultipleTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 116 · function

```
bool UStateTreeSchema::AllowMultipleTasks() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–119

```
118 Возвращает true
```

<a id="sym-753725"></a>

## UStateTreeSchema::AllowGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 122 · function

```
bool UStateTreeSchema::AllowGlobalParameters() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-753726"></a>

## UStateTreeSchema::AllowTasksCompletion

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 128 · function

```
bool UStateTreeSchema::AllowTasksCompletion() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 128–131

```
130 Возвращает true
```

<a id="sym-753727"></a>

## UStateTreeSchema::AllowQueuedCompilation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSchema.h, строка 134 · function

```
bool UStateTreeSchema::AllowQueuedCompilation() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–137

```
136 Возвращает true
```

<a id="sym-753728"></a>

## UStateTreeSettings::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeSettings.h, строка 17 · function

```
UStateTreeSettings & UStateTreeSettings::Get()
```

Границы Ctags · строки 17–17

```
17 Возвращает *CastChecked<UStateTreeSettings>(StaticClass()->GetDefaultObject())
```

<a id="sym-753729"></a>

## UE::StateTree::FActiveFrameID::FActiveFrameID

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 25 · prototype

```
UE::StateTree::FActiveFrameID::FActiveFrameID()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753730"></a>

## UE::StateTree::FActiveFrameID::FActiveFrameID

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 26 · function

```
UE::StateTree::FActiveFrameID::FActiveFrameID(uint32 NewID)
```

AST · строки 26–30

```
27 Инициализирует — : Value(NewID)
29 Вызывает check(NewID != InvalidValue)
```

<a id="sym-753731"></a>

## UE::StateTree::FActiveFrameID::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 32 · prototype

```
bool UE::StateTree::FActiveFrameID::operator ==(const FActiveFrameID &) const
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753732"></a>

## UE::StateTree::FActiveFrameID::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 33 · prototype

```
bool UE::StateTree::FActiveFrameID::operator !=(const FActiveFrameID &) const
```

Явное объявление · строки 33–33

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753733"></a>

## UE::StateTree::FActiveFrameID::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 35 · function

```
bool UE::StateTree::FActiveFrameID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда InvalidValue.

AST · строки 35–38

```
37 Возвращает Value != InvalidValue
```

<a id="sym-753734"></a>

## UE::StateTree::FActiveStateID::FActiveStateID

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 53 · prototype

```
UE::StateTree::FActiveStateID::FActiveStateID()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753735"></a>

## UE::StateTree::FActiveStateID::FActiveStateID

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 54 · function

```
UE::StateTree::FActiveStateID::FActiveStateID(uint32 NewID)
```

AST · строки 54–58

```
55 Инициализирует — : Value(NewID)
57 Вызывает check(NewID != InvalidValue)
```

<a id="sym-753736"></a>

## UE::StateTree::FActiveStateID::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 60 · prototype

```
bool UE::StateTree::FActiveStateID::operator ==(const FActiveStateID &) const
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753737"></a>

## UE::StateTree::FActiveStateID::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 61 · prototype

```
bool UE::StateTree::FActiveStateID::operator !=(const FActiveStateID &) const
```

Явное объявление · строки 61–61

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753738"></a>

## UE::StateTree::FActiveStateID::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 63 · function

```
bool UE::StateTree::FActiveStateID::IsValid() const
```

Результат определяет оператор != для левого операнда Value и правого операнда InvalidValue.

AST · строки 63–66

```
65 Возвращает Value != InvalidValue
```

<a id="sym-753739"></a>

## UE::StateTree::FActiveState::FActiveState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 75 · prototype

```
UE::StateTree::FActiveState::FActiveState()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753740"></a>

## UE::StateTree::FActiveState::FActiveState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 76 · prototype

```
UE::StateTree::FActiveState::FActiveState(FActiveFrameID InFrameID,FActiveStateID InStateID,FStateTreeStateHandle InHandle)
```

[Разбор связанной реализации](symbols-0754.md#sym-753772)

<a id="sym-753741"></a>

## UE::StateTree::FActiveState::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 78 · prototype

```
bool UE::StateTree::FActiveState::operator ==(const FActiveState &) const
```

Явное объявление · строки 78–78

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753742"></a>

## UE::StateTree::FActiveState::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 79 · prototype

```
bool UE::StateTree::FActiveState::operator !=(const FActiveState &) const
```

Явное объявление · строки 79–79

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753743"></a>

## UE::StateTree::FActiveState::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 81 · function

```
bool UE::StateTree::FActiveState::IsValid() const
```

Возвращает результат StateHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает StateHandle.IsValid()
```

<a id="sym-753744"></a>

## UE::StateTree::FActiveState::GetFrameID

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 86 · function

```
FActiveFrameID UE::StateTree::FActiveState::GetFrameID() const
```

AST · строки 86–89

```
88 Возвращает FrameID
```

<a id="sym-753745"></a>

## UE::StateTree::FActiveState::GetStateID

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 91 · function

```
FActiveStateID UE::StateTree::FActiveState::GetStateID() const
```

AST · строки 91–94

```
93 Возвращает StateID
```

<a id="sym-753746"></a>

## UE::StateTree::FActiveState::GetStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 96 · function

```
FStateTreeStateHandle UE::StateTree::FActiveState::GetStateHandle() const
```

AST · строки 96–99

```
98 Возвращает StateHandle
```

<a id="sym-753747"></a>

## UE::StateTree::FActiveStatePath::FActiveStatePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 128 · prototype

```
UE::StateTree::FActiveStatePath::FActiveStatePath()
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753748"></a>

## UE::StateTree::FActiveStatePath::FActiveStatePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 129 · prototype

```
UE_API UE::StateTree::FActiveStatePath::FActiveStatePath(TNotNull<const UStateTree * > InStateTree,const TArrayView<const FActiveState> InElements)
```

[Разбор связанной реализации](symbols-0753.md#sym-752087)

<a id="sym-753749"></a>

## UE::StateTree::FActiveStatePath::FActiveStatePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 130 · prototype

```
UE_API UE::StateTree::FActiveStatePath::FActiveStatePath(TNotNull<const UStateTree * > InStateTree,TArray<FActiveState> InElements)
```

[Разбор связанной реализации](symbols-0753.md#sym-752088)

<a id="sym-753750"></a>

## UE::StateTree::FActiveStatePath::Num

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 133 · function

```
int32 UE::StateTree::FActiveStatePath::Num() const
```

Возвращает результат States.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает States.Num()
```

<a id="sym-753751"></a>

## UE::StateTree::FActiveStatePath::GetView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 139 · function

```
const TArrayView<const FActiveState> UE::StateTree::FActiveStatePath::GetView() const
```

AST · строки 139–142

```
141 Возвращает States
```

<a id="sym-753752"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 145 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Matches(const TArrayView<const FActiveState> & A,const TArrayView<const FActiveState> & B)
```

[Разбор связанной реализации](symbols-0753.md#sym-752089)

Комментарий исходника

```
@return true if both paths match exactly.
```

<a id="sym-753753"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 148 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Matches(const FActiveStatePath & Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752090)

Комментарий исходника

```
@return true if both paths match exactly.
```

<a id="sym-753754"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 151 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Matches(const TArrayView<const FActiveState> & Path,FActiveState Other)
```

[Разбор связанной реализации](symbols-0753.md#sym-752091)

Комментарий исходника

```
@return true if the last element in the path matches.
```

<a id="sym-753755"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 154 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Matches(FActiveState Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752092)

Комментарий исходника

```
@return true if the last element in the path matches.
```

<a id="sym-753756"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 157 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Matches(const TArrayView<const FActiveState> & Path,FActiveStateID Other)
```

[Разбор связанной реализации](symbols-0753.md#sym-752093)

Комментарий исходника

```
@return true if the last element in the path matches.
```

<a id="sym-753757"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 160 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Matches(FActiveStateID Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752094)

Комментарий исходника

```
@return true if the last element in the path matches.
```

<a id="sym-753758"></a>

## UE::StateTree::FActiveStatePath::Intersect

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 163 · prototype

```
UE_API const TArrayView<const FActiveState> UE::StateTree::FActiveStatePath::Intersect(const TArrayView<const FActiveState> & A,const TArrayView<const FActiveState> & B)
```

[Разбор связанной реализации](symbols-0753.md#sym-752095)

Комментарий исходника

```
@return the elements that are in both paths.
```

<a id="sym-753759"></a>

## UE::StateTree::FActiveStatePath::Intersect

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 166 · prototype

```
UE_API const TArrayView<const FActiveState> UE::StateTree::FActiveStatePath::Intersect(const FActiveStatePath & Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752096)

Комментарий исходника

```
@return the path where the 2 paths intersect.
```

<a id="sym-753760"></a>

## UE::StateTree::FActiveStatePath::StartsWith

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 169 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::StartsWith(const TArrayView<const FActiveState> & Path,const TArrayView<const FActiveState> & B)
```

[Разбор связанной реализации](symbols-0753.md#sym-752097)

Комментарий исходника

```
@return true if the path starts with and contains the other path.
```

<a id="sym-753761"></a>

## UE::StateTree::FActiveStatePath::StartsWith

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 172 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::StartsWith(const FActiveStatePath & Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752098)

Комментарий исходника

```
@return true if this path starts with and contains the other path.
```

<a id="sym-753762"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 175 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Contains(const TArrayView<const FActiveState> & Path,FActiveState Other)
```

[Разбор связанной реализации](symbols-0753.md#sym-752099)

Комментарий исходника

```
@return true if the path contains anywhere the other element.
```

<a id="sym-753763"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 178 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Contains(FActiveState Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752100)

Комментарий исходника

```
@return true if this path contains anywhere the other element.
```

<a id="sym-753764"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 181 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Contains(const TArrayView<const FActiveState> & Path,FActiveStateID Other)
```

[Разбор связанной реализации](symbols-0753.md#sym-752101)

Комментарий исходника

```
@return true if the path contains anywhere the other element.
```

<a id="sym-753765"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 184 · prototype

```
UE_API bool UE::StateTree::FActiveStatePath::Contains(FActiveStateID Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752103)

Комментарий исходника

```
@return true if this path contains anywhere the other element.
```

<a id="sym-753766"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 187 · prototype

```
UE_API int32 UE::StateTree::FActiveStatePath::IndexOf(const TArrayView<const FActiveState> & Path,FActiveState Other)
```

[Разбор связанной реализации](symbols-0753.md#sym-752104)

Комментарий исходника

```
@return true the index of element inside the path.
```

<a id="sym-753767"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 190 · prototype

```
UE_API int32 UE::StateTree::FActiveStatePath::IndexOf(FActiveState Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752105)

Комментарий исходника

```
@return true the index of element inside the path.
```

<a id="sym-753768"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 193 · prototype

```
UE_API int32 UE::StateTree::FActiveStatePath::IndexOf(const TArrayView<const FActiveState> & Path,FActiveStateID Other)
```

[Разбор связанной реализации](symbols-0753.md#sym-752106)

Комментарий исходника

```
@return true the index of element inside the path.
```

<a id="sym-753769"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 196 · prototype

```
UE_API int32 UE::StateTree::FActiveStatePath::IndexOf(FActiveStateID Other) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752108)

Комментарий исходника

```
@return true the index of element inside the path.
```

<a id="sym-753770"></a>

## UE::StateTree::FActiveStatePath::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 199 · prototype

```
UE_API TValueOrError<FString,void> UE::StateTree::FActiveStatePath::Describe(TNotNull<const UStateTree * > StateTree,const TArrayView<const FActiveState> & Path)
```

[Разбор связанной реализации](symbols-0753.md#sym-752109)

Комментарий исходника

```
@return debugging information about the path.
```

<a id="sym-753771"></a>

## UE::StateTree::FActiveStatePath::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 202 · prototype

```
UE_API TValueOrError<FString,void> UE::StateTree::FActiveStatePath::Describe() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752110)

Комментарий исходника

```
@return debugging information about the path.
```

<a id="sym-753772"></a>

## UE::StateTree::FActiveState::FActiveState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeStatePath.h, строка 210 · function

```
UE::StateTree::FActiveState::FActiveState(FActiveFrameID InFrameID,FActiveStateID InStateID,FStateTreeStateHandle InHandle)
```

AST · строки 210–215

```
211 Инициализирует — : FrameID(InFrameID) , StateID(InStateID) , StateHandle(InHandle)
214 Пустое тело функции.
```

<a id="sym-753773"></a>

## FStateTreeTaskBase::FStateTreeTaskBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 23 · function

```
FStateTreeTaskBase::FStateTreeTaskBase()
```

AST · строки 23–38

```
24 Инициализирует — : bShouldStateChangeOnReselect(true) , bShouldCallTick(true) , bShouldCallTickOnlyOnEvents(false) , bShouldCopyBoundPropertiesOnTick(true) , bShouldCopyBoundPropertiesOnExitState(true) , bShouldAffectTransitions(false) , bConsideredForScheduling(true) , bTaskEnabled(true) , bHasTaskCompletionDelegateDispatcher(false) #if WITH_EDITORONLY_DATA , bConsideredForCompletion(true) , bCanEditConsideredForCompletion(true)
37 Пустое тело функции.
```

<a id="sym-753774"></a>

## FStateTreeTaskBase::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 46 · function

```
EStateTreeRunStatus FStateTreeTaskBase::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 46–49

```
48 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-753775"></a>

## FStateTreeTaskBase::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 56 · function

```
void FStateTreeTaskBase::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-753776"></a>

## FStateTreeTaskBase::StateCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 67 · function

```
void FStateTreeTaskBase::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates) const
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-753777"></a>

## FStateTreeTaskBase::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 78 · function

```
EStateTreeRunStatus FStateTreeTaskBase::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 78–81

```
80 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-753778"></a>

## FStateTreeTaskBase::TriggerTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 88 · function

```
void FStateTreeTaskBase::TriggerTransitions(FStateTreeExecutionContext & Context) const
```

Границы Ctags · строки 88–90

```
89 Пустое тело функции.
```

<a id="sym-753779"></a>

## FStateTreeTaskBase::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 93 · function

```
FName FStateTreeTaskBase::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Task". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает FName("StateTreeEditorStyle|Node.Task")
```

<a id="sym-753780"></a>

## FStateTreeTaskBase::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 97 · function

```
FColor FStateTreeTaskBase::GetIconColor() const
```

AST · строки 97–100

```
99 Возвращает UE::StateTree::Colors::Grey
```

<a id="sym-753781"></a>

## FStateTreeTaskBase::GetDebugInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTaskBase.h, строка 104 · prototype

```
UE_API FString FStateTreeTaskBase::GetDebugInfo(const FStateTreeReadOnlyExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752111)

<a id="sym-753782"></a>

## UE::StateTree::TTasksCompletionStatus::TTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 51 · function

```
UE::StateTree::TTasksCompletionStatus::TTasksCompletionStatus(TNotNull<T * > InFirstCompletionBits,TNotNull<T * > InSecondCompletionBits,T InCompletionMask,int32 InBitIndex,EStateTreeTaskCompletionType InTaskControl)
```

AST · строки 51–57

```
52 Инициализирует — : FirstCompletionBits(InFirstCompletionBits) , SecondCompletionBits(InSecondCompletionBits) , CompletionMask(InCompletionMask) , BitIndex(InBitIndex) , TaskControl(InTaskControl)
57 Пустое тело функции.
```

<a id="sym-753783"></a>

## UE::StateTree::TTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 64 · function

```
ETaskCompletionStatus UE::StateTree::TTasksCompletionStatus::GetStatus(int32 StateTaskIndex) const
```

AST · строки 64–69

```
66 Обновляет StateTaskIndex операцией += с BitIndex
67 Вызывает check(StateTaskIndex < MaxNumTasks)
68 Возвращает static_cast<ETaskCompletionStatus>(GetStatusInternal(StateTaskIndex))
```

<a id="sym-753784"></a>

## UE::StateTree::TTasksCompletionStatus::GetCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 77 · function

```
ETaskCompletionStatus UE::StateTree::TTasksCompletionStatus::GetCompletionStatus() const
```

AST · строки 77–106

```
79 Объявляет — const T FirstCompletionBitsMasked = (*FirstCompletionBits) & CompletionMask;
80 Объявляет — const T SecondCompletionBitsMasked = (*SecondCompletionBits) & CompletionMask;
81 Если ((SecondCompletionBitsMasked & FirstCompletionBitsMasked) != 0)
83   Возвращает ETaskCompletionStatus::Failed
85 Если (TaskControl == EStateTreeTaskCompletionType::All)
87   Если (SecondCompletionBitsMasked == CompletionMask)
89     Возвращает ETaskCompletionStatus::Succeeded
91   Если (FirstCompletionBitsMasked == CompletionMask)
93     Возвращает ETaskCompletionStatus::Stopped
96   Возвращает (FirstCompletionBitsMasked | SecondCompletionBitsMasked) == CompletionMask ? ETaskCompletionStatus::Succeeded : ETaskCompletionStatus::Running
98 Иначе
100   Если (SecondCompletionBitsMasked != 0)
102     Возвращает ETaskCompletionStatus::Succeeded
104   Возвращает FirstCompletionBitsMasked != 0 ? ETaskCompletionStatus::Stopped : ETaskCompletionStatus::Running
```

<a id="sym-753785"></a>

## UE::StateTree::TTasksCompletionStatus::IsConsideredForCompletion

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 112 · function

```
bool UE::StateTree::TTasksCompletionStatus::IsConsideredForCompletion(int32 StateTaskIndex) const
```

AST · строки 112–118

```
114 Обновляет StateTaskIndex операцией += с BitIndex
115 Вызывает check(StateTaskIndex < MaxNumTasks)
116 Объявляет — const T TaskMask = T(1) << StateTaskIndex;
117 Возвращает (TaskMask & CompletionMask) != 0
```

<a id="sym-753786"></a>

## UE::StateTree::TTasksCompletionStatus::IsRunning

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 124 · function

```
bool UE::StateTree::TTasksCompletionStatus::IsRunning(int32 StateTaskIndex) const
```

AST · строки 124–130

```
126 Обновляет StateTaskIndex операцией += с BitIndex
127 Вызывает check(StateTaskIndex < MaxNumTasks)
128 Объявляет — const T TaskMask = T(1) << StateTaskIndex;
129 Возвращает (((*FirstCompletionBits) | (*SecondCompletionBits)) & TaskMask) == 0
```

<a id="sym-753787"></a>

## UE::StateTree::TTasksCompletionStatus::HasFailed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 136 · function

```
bool UE::StateTree::TTasksCompletionStatus::HasFailed(int32 StateTaskIndex) const
```

AST · строки 136–142

```
138 Обновляет StateTaskIndex операцией += с BitIndex
139 Вызывает check(StateTaskIndex < MaxNumTasks)
140 Объявляет — const T TaskMask = T(1) << StateTaskIndex;
141 Возвращает ((*FirstCompletionBits) & (*SecondCompletionBits) & TaskMask) != 0
```

<a id="sym-753788"></a>

## UE::StateTree::TTasksCompletionStatus::HasAllCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 145 · function

```
bool UE::StateTree::TTasksCompletionStatus::HasAllCompleted() const
```

AST · строки 145–150

```
147 Объявляет — const bool bHasAnyFailure = ((*FirstCompletionBits) & (*SecondCompletionBits) & CompletionMask) != 0;
148 Объявляет — const T CompletionResult = (((*FirstCompletionBits) | (*SecondCompletionBits)) & CompletionMask);
149 Возвращает bHasAnyFailure || CompletionResult == CompletionMask
```

<a id="sym-753789"></a>

## UE::StateTree::TTasksCompletionStatus::HasAnyCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 153 · function

```
bool UE::StateTree::TTasksCompletionStatus::HasAnyCompleted() const
```

AST · строки 153–156

```
155 Возвращает (((*FirstCompletionBits) | (*SecondCompletionBits)) & CompletionMask) != 0
```

<a id="sym-753790"></a>

## UE::StateTree::TTasksCompletionStatus::HasAnyFailed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 159 · function

```
bool UE::StateTree::TTasksCompletionStatus::HasAnyFailed() const
```

AST · строки 159–162

```
161 Возвращает ((*FirstCompletionBits) & (*SecondCompletionBits) & CompletionMask) != 0
```

<a id="sym-753791"></a>

## UE::StateTree::TTasksCompletionStatus::IsCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 165 · function

```
bool UE::StateTree::TTasksCompletionStatus::IsCompleted() const
```

AST · строки 165–168

```
167 Возвращает TaskControl == EStateTreeTaskCompletionType::All ? HasAllCompleted() : HasAnyCompleted()
```

<a id="sym-753792"></a>

## UE::StateTree::TTasksCompletionStatus::SetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 174 · function

```
void UE::StateTree::TTasksCompletionStatus::SetStatus(int32 StateTaskIndex,ETaskCompletionStatus NewStatus)
```

AST · строки 174–179

```
176 Обновляет StateTaskIndex операцией += с BitIndex
177 Вызывает check(StateTaskIndex < MaxNumTasks)
178 Вызывает SetStatusInternal(StateTaskIndex, NewStatus)
```

<a id="sym-753793"></a>

## UE::StateTree::TTasksCompletionStatus::SetStatusWithPriority

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 186 · function

```
ETaskCompletionStatus UE::StateTree::TTasksCompletionStatus::SetStatusWithPriority(int32 StateTaskIndex,ETaskCompletionStatus NewStatus)
```

AST · строки 186–197

```
188 Обновляет StateTaskIndex операцией += с BitIndex
189 Вызывает check(StateTaskIndex < MaxNumTasks)
190 Объявляет — uint8 CurrentStatus = GetStatusInternal(StateTaskIndex);
191 Если (static_cast<uint8>(NewStatus) > CurrentStatus)
193   Вызывает SetStatusInternal(StateTaskIndex, NewStatus)
194   Записывает в CurrentStatus значение static_cast<uint8>(NewStatus)
196 Возвращает static_cast<ETaskCompletionStatus>(CurrentStatus)
```

<a id="sym-753794"></a>

## UE::StateTree::TTasksCompletionStatus::SetTaskStatusWithPriority

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 212 · function

```
FSetStatusResult UE::StateTree::TTasksCompletionStatus::SetTaskStatusWithPriority(int32 StateTaskIndex,ETaskCompletionStatus NewStatus)
```

AST · строки 212–226

```
214 Обновляет StateTaskIndex операцией += с BitIndex
215 Вызывает check(StateTaskIndex < MaxNumTasks)
216 Объявляет — const uint8 OldStatus = GetStatusInternal(StateTaskIndex);
217 Объявляет — uint8 CurrentStatus = OldStatus;
218 Объявляет — bool bChanged = false;
219 Если (static_cast<uint8>(NewStatus) > OldStatus)
221   Вызывает SetStatusInternal(StateTaskIndex, NewStatus)
222   Записывает в CurrentStatus значение static_cast<uint8>(NewStatus)
223   Записывает в bChanged значение true
225 Возвращает FSetStatusResult{ static_cast<ETaskCompletionStatus>(CurrentStatus), bChanged }
```

<a id="sym-753795"></a>

## UE::StateTree::TTasksCompletionStatus::SetCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 229 · function

```
void UE::StateTree::TTasksCompletionStatus::SetCompletionStatus(ETaskCompletionStatus NewStatus)
```

AST · строки 229–242

```
231 Объявляет — const T ClearMask = ~CompletionMask;
232 Обновляет (*FirstCompletionBits) операцией &= с ClearMask
233 Обновляет (*SecondCompletionBits) операцией &= с ClearMask
234 Если ((static_cast<uint8>(NewStatus) & 0x1) != 0)
236   Обновляет (*FirstCompletionBits) операцией |= с CompletionMask
238 Если ((static_cast<uint8>(NewStatus) & 0x2) != 0)
240   Обновляет (*SecondCompletionBits) операцией |= с CompletionMask
```

<a id="sym-753796"></a>

## UE::StateTree::TTasksCompletionStatus::ResetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 245 · function

```
void UE::StateTree::TTasksCompletionStatus::ResetStatus(int32 NumberOfTasksInTheCompletionMask)
```

AST · строки 245–265

```
247 Объявляет — T ClearBuffer = 0;
248 Если (NumberOfTasksInTheCompletionMask == 0)
251   Записывает в ClearBuffer значение 1 << BitIndex
253 Иначе
253   Если (NumberOfTasksInTheCompletionMask == MaxNumTasks)
256     Записывает в ClearBuffer значение (T)(-1)
258   Иначе
260     Записывает в ClearBuffer значение ((1 << NumberOfTasksInTheCompletionMask) - 1) << BitIndex
262 Объявляет — const T ClearMask = ~ClearBuffer;
263 Обновляет (*FirstCompletionBits) операцией &= с ClearMask
264 Обновляет (*SecondCompletionBits) операцией &= с ClearMask
```

<a id="sym-753797"></a>

## UE::StateTree::TTasksCompletionStatus::GetStatusInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 268 · function

```
uint8 UE::StateTree::TTasksCompletionStatus::GetStatusInternal(int32 Index) const
```

AST · строки 268–274

```
270 Объявляет — T Result = ((*SecondCompletionBits) >> Index) & 0x1;
271 Обновляет Result операцией <<= с 1
272 Обновляет Result операцией += с ((*FirstCompletionBits) >> Index) & 0x1
273 Возвращает static_cast<uint8>(Result)
```

<a id="sym-753798"></a>

## UE::StateTree::TTasksCompletionStatus::SetStatusInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 276 · function

```
void UE::StateTree::TTasksCompletionStatus::SetStatusInternal(int32 Index,ETaskCompletionStatus NewStatus)
```

AST · строки 276–284

```
279 Объявляет — const T ClearMask = ~(T(1) << Index);
280 Обновляет (*FirstCompletionBits) операцией &= с ClearMask
281 Обновляет (*SecondCompletionBits) операцией &= с ClearMask
282 Обновляет (*FirstCompletionBits) операцией |= с (static_cast<T>(NewStatus) & 0x1) << Index
283 Обновляет (*SecondCompletionBits) операцией |= с ((static_cast<T>(NewStatus) & 0x2) >> 1) << Index
```

<a id="sym-753799"></a>

## FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 340 · prototype

```
FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus()
```

Явное объявление · строки 340–340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753800"></a>

## FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 341 · prototype

```
FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus(const FCompactStateTreeFrame & Frame)
```

[Разбор связанной реализации](symbols-0753.md#sym-752113)

<a id="sym-753801"></a>

## FStateTreeTasksCompletionStatus::~FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 342 · prototype

```
FStateTreeTasksCompletionStatus::~FStateTreeTasksCompletionStatus()
```

[Разбор связанной реализации](symbols-0753.md#sym-752114)

<a id="sym-753802"></a>

## FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 344 · prototype

```
FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus(const FStateTreeTasksCompletionStatus &)
```

[Разбор связанной реализации](symbols-0753.md#sym-752115)

<a id="sym-753803"></a>

## FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 345 · prototype

```
FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus(FStateTreeTasksCompletionStatus &&)
```

[Разбор связанной реализации](symbols-0753.md#sym-752116)

<a id="sym-753804"></a>

## FStateTreeTasksCompletionStatus::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 346 · prototype

```
FStateTreeTasksCompletionStatus & FStateTreeTasksCompletionStatus::operator =(const FStateTreeTasksCompletionStatus &)
```

[Разбор связанной реализации](symbols-0753.md#sym-752117)

<a id="sym-753805"></a>

## FStateTreeTasksCompletionStatus::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 347 · prototype

```
FStateTreeTasksCompletionStatus & FStateTreeTasksCompletionStatus::operator =(FStateTreeTasksCompletionStatus &&)
```

[Разбор связанной реализации](symbols-0753.md#sym-752118)

<a id="sym-753806"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 350 · prototype

```
UE::StateTree::FTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(const FCompactStateTreeState & State)
```

[Разбор связанной реализации](symbols-0753.md#sym-752122)

<a id="sym-753807"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 351 · prototype

```
UE::StateTree::FConstTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(const FCompactStateTreeState & State) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752123)

<a id="sym-753808"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 353 · prototype

```
UE::StateTree::FTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(TNotNull<const UStateTree * > StateTree)
```

[Разбор связанной реализации](symbols-0753.md#sym-752124)

<a id="sym-753809"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 354 · prototype

```
UE::StateTree::FConstTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(TNotNull<const UStateTree * > StateTree) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752125)

<a id="sym-753810"></a>

## FStateTreeTasksCompletionStatus::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 357 · function

```
bool FStateTreeTasksCompletionStatus::IsValid() const
```

Результат определяет оператор > для левого операнда BufferNum и правого операнда 0.

AST · строки 357–360

```
359 Возвращает BufferNum > 0
```

<a id="sym-753811"></a>

## FStateTreeTasksCompletionStatus::Push

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 362 · prototype

```
void FStateTreeTasksCompletionStatus::Push(const FCompactStateTreeState & State)
```

[Разбор связанной реализации](symbols-0753.md#sym-752126)

<a id="sym-753812"></a>

## FStateTreeTasksCompletionStatus::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 364 · prototype

```
bool FStateTreeTasksCompletionStatus::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0753.md#sym-752127)

<a id="sym-753813"></a>

## FStateTreeTasksCompletionStatus::NetSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 365 · prototype

```
bool FStateTreeTasksCompletionStatus::NetSerialize(FArchive & Ar,UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-0753.md#sym-752128)

<a id="sym-753814"></a>

## FStateTreeTasksCompletionStatus::UseInlineBuffer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 370 · function

```
bool FStateTreeTasksCompletionStatus::UseInlineBuffer() const
```

Результат определяет оператор <= для левого операнда BufferNum и правого операнда 1.

AST · строки 370–373

```
372 Возвращает BufferNum <= 1
```

<a id="sym-753815"></a>

## FStateTreeTasksCompletionStatus::MallocBufferIfNeeded

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 375 · prototype

```
void FStateTreeTasksCompletionStatus::MallocBufferIfNeeded()
```

[Разбор связанной реализации](symbols-0753.md#sym-752119)

<a id="sym-753816"></a>

## FStateTreeTasksCompletionStatus::CopyBuffer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 376 · prototype

```
void FStateTreeTasksCompletionStatus::CopyBuffer(const FStateTreeTasksCompletionStatus & Other)
```

[Разбор связанной реализации](symbols-0753.md#sym-752120)

<a id="sym-753817"></a>

## FStateTreeTasksCompletionStatus::GetStatusInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTasksStatus.h, строка 379 · prototype

```
TTasksCompletionStatusType FStateTreeTasksCompletionStatus::GetStatusInternal(FMaskType Mask,uint8 BufferIndex,uint8 BitsOffset,EStateTreeTaskCompletionType Control)
```

[Разбор связанной реализации](symbols-0753.md#sym-752121)

<a id="sym-753818"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStateTree,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-753819"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 133 · prototype

```
ENUM_CLASS_FLAGS(EStateTreeStateSelectionRules)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-753820"></a>

## UE::StateTree::IsSelectionBehaviorUsingUtility

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 202 · function

```
bool UE::StateTree::IsSelectionBehaviorUsingUtility(const EStateTreeStateSelectionBehavior Value)
```

AST · строки 202–212

```
204 Выбор ветви — switch(Value)
206   Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenWithHighestUtility
207   Ветка EStateTreeStateSelectionBehavior::TrySelectChildrenAtRandomWeightedByUtility
208     Возвращает true
209   Ветка default
210     Возвращает false
```

<a id="sym-753821"></a>

## operator <

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 267 · function

```
bool operator <(const EStateTreeTransitionPriority Lhs,const EStateTreeTransitionPriority Rhs)
```

AST · строки 267–267

```
267 Возвращает static_cast<uint8>(Lhs) < static_cast<uint8>(Rhs)
```

<a id="sym-753822"></a>

## operator >

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 268 · function

```
bool operator >(const EStateTreeTransitionPriority Lhs,const EStateTreeTransitionPriority Rhs)
```

AST · строки 268–268

```
268 Возвращает static_cast<uint8>(Lhs) > static_cast<uint8>(Rhs)
```

<a id="sym-753823"></a>

## operator <=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 269 · function

```
bool operator <=(const EStateTreeTransitionPriority Lhs,const EStateTreeTransitionPriority Rhs)
```

AST · строки 269–269

```
269 Возвращает static_cast<uint8>(Lhs) <= static_cast<uint8>(Rhs)
```

<a id="sym-753824"></a>

## operator >=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 270 · function

```
bool operator >=(const EStateTreeTransitionPriority Lhs,const EStateTreeTransitionPriority Rhs)
```

AST · строки 270–270

```
270 Возвращает static_cast<uint8>(Lhs) >= static_cast<uint8>(Rhs)
```

<a id="sym-753825"></a>

## operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 271 · function

```
bool operator ==(const EStateTreeTransitionPriority Lhs,const EStateTreeTransitionPriority Rhs)
```

AST · строки 271–271

```
271 Возвращает static_cast<uint8>(Lhs) == static_cast<uint8>(Rhs)
```

<a id="sym-753826"></a>

## operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 272 · function

```
bool operator !=(const EStateTreeTransitionPriority Lhs,const EStateTreeTransitionPriority Rhs)
```

AST · строки 272–272

```
272 Возвращает static_cast<uint8>(Lhs) != static_cast<uint8>(Rhs)
```

<a id="sym-753827"></a>

## FStateTreeStateHandle::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 292 · function

```
bool FStateTreeStateHandle::IsValidIndex(const int32 Index)
```

AST · строки 292–295

```
294 Возвращает Index >= 0 && Index < (int32)MAX_uint16
```

<a id="sym-753828"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 297 · function

```
uint32 GetTypeHash(const FStateTreeStateHandle & Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–300

```
299 Возвращает GetTypeHash(Handle.Index)
```

<a id="sym-753829"></a>

## FStateTreeStateHandle::FStateTreeStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 302 · prototype

```
FStateTreeStateHandle::FStateTreeStateHandle()
```

Явное объявление · строки 302–302

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753830"></a>

## FStateTreeStateHandle::FStateTreeStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 303 · function

```
FStateTreeStateHandle::FStateTreeStateHandle(const uint16 InIndex)
```

AST · строки 303–303

```
303 Инициализирует — : Index(InIndex)
303 Пустое тело функции.
```

<a id="sym-753831"></a>

## FStateTreeStateHandle::FStateTreeStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 304 · function

```
FStateTreeStateHandle::FStateTreeStateHandle(const int32 InIndex)
```

AST · строки 304–308

```
304 Инициализирует — : Index()
306 Вызывает check(InIndex == INDEX_NONE || IsValidIndex(InIndex))
307 Записывает в Index значение InIndex == INDEX_NONE ? InvalidIndex : static_cast<uint16>(InIndex)
```

<a id="sym-753832"></a>

## FStateTreeStateHandle::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 310 · function

```
bool FStateTreeStateHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidIndex.

AST · строки 310–310

```
310 Возвращает Index != InvalidIndex
```

<a id="sym-753833"></a>

## FStateTreeStateHandle::Invalidate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 311 · function

```
void FStateTreeStateHandle::Invalidate()
```

Выполняет присваивание Index из InvalidIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–311

```
311 Записывает в Index значение InvalidIndex
```

<a id="sym-753834"></a>

## FStateTreeStateHandle::IsCompletionState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 312 · function

```
bool FStateTreeStateHandle::IsCompletionState() const
```

AST · строки 312–312

```
312 Возвращает Index == SucceededIndex || Index == FailedIndex || Index == StoppedIndex
```

<a id="sym-753835"></a>

## FStateTreeStateHandle::ToCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 313 · prototype

```
EStateTreeRunStatus FStateTreeStateHandle::ToCompletionStatus() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752131)

<a id="sym-753836"></a>

## FStateTreeStateHandle::FromCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 314 · prototype

```
FStateTreeStateHandle FStateTreeStateHandle::FromCompletionStatus(const EStateTreeRunStatus Status)
```

[Разбор связанной реализации](symbols-0753.md#sym-752132)

<a id="sym-753837"></a>

## FStateTreeStateHandle::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 316 · function

```
bool FStateTreeStateHandle::operator ==(const FStateTreeStateHandle & RHS) const
```

Результат определяет оператор == для левого операнда Index и правого операнда RHS.Index.

AST · строки 316–316

```
316 Возвращает Index == RHS.Index
```

<a id="sym-753838"></a>

## FStateTreeStateHandle::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 317 · function

```
bool FStateTreeStateHandle::operator !=(const FStateTreeStateHandle & RHS) const
```

Результат определяет оператор != для левого операнда Index и правого операнда RHS.Index.

AST · строки 317–317

```
317 Возвращает Index != RHS.Index
```

<a id="sym-753839"></a>

## FStateTreeStateHandle::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 319 · prototype

```
FString FStateTreeStateHandle::Describe() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752133)

<a id="sym-753840"></a>

## UE::StateTree::CastToDataSourceType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 400 · function

```
EStateTreeDataSourceType UE::StateTree::CastToDataSourceType(EStateTreeParameterDataType Value)
```

AST · строки 400–403

```
402 Возвращает Value == EStateTreeParameterDataType::ExternalGlobalParameterData ? EStateTreeDataSourceType::ExternalGlobalParameterData : EStateTreeDataSourceType::GlobalParameterData
```

<a id="sym-753841"></a>

## FStateTreeDataHandle::IsValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 416 · function

```
bool FStateTreeDataHandle::IsValidIndex(const int32 Index)
```

AST · строки 416–419

```
418 Возвращает Index >= 0 && Index < (int32)InvalidIndex
```

<a id="sym-753842"></a>

## FStateTreeDataHandle::HasValidIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 421 · function

```
bool FStateTreeDataHandle::HasValidIndex() const
```

Возвращает результат IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает IsValidIndex(Index)
```

<a id="sym-753843"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 426 · function

```
uint32 GetTypeHash(const FStateTreeDataHandle & Handle)
```

AST · строки 426–432

```
428 Объявляет — uint32 Hash = GetTypeHash(Handle.Index);
429 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Handle.Source))
430 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Handle.StateHandle))
431 Возвращает Hash
```

<a id="sym-753844"></a>

## FStateTreeDataHandle::FStateTreeDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 434 · prototype

```
FStateTreeDataHandle::FStateTreeDataHandle()
```

Явное объявление · строки 434–434

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753845"></a>

## FStateTreeDataHandle::FStateTreeDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 436 · function

```
FStateTreeDataHandle::FStateTreeDataHandle(const EStateTreeDataSourceType InSource,const uint16 InIndex,const FStateTreeStateHandle InStateHandle=FStateTreeStateHandle::Invalid)
```

AST · строки 436–445

```
437 Инициализирует — : Source(InSource) , Index(InIndex) , StateHandle(InStateHandle)
442 Вызывает check(Source != EStateTreeDataSourceType::ActiveInstanceData || (Source == EStateTreeDataSourceType::ActiveInstanceData && StateHandle.IsValid()))
443 Вызывает check(Source != EStateTreeDataSourceType::ActiveInstanceDataObject || (Source == EStateTreeDataSourceType::ActiveInstanceDataObject && StateHandle.IsValid()))
444 Вызывает check(Source == EStateTreeDataSourceType::GlobalParameterData || Source == EStateTreeDataSourceType::ExternalGlobalParameterData || IsValidIndex(InIndex))
```

<a id="sym-753846"></a>

## FStateTreeDataHandle::FStateTreeDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 447 · function

```
FStateTreeDataHandle::FStateTreeDataHandle(const EStateTreeDataSourceType InSource,const int32 InIndex,const FStateTreeStateHandle InStateHandle=FStateTreeStateHandle::Invalid)
```

AST · строки 447–456

```
448 Инициализирует — : Source(InSource) , StateHandle(InStateHandle)
452 Вызывает check(Source != EStateTreeDataSourceType::ActiveInstanceData || (Source == EStateTreeDataSourceType::ActiveInstanceData && StateHandle.IsValid()))
453 Вызывает check(Source != EStateTreeDataSourceType::ActiveInstanceDataObject || (Source == EStateTreeDataSourceType::ActiveInstanceDataObject && StateHandle.IsValid()))
454 Вызывает check(Source == EStateTreeDataSourceType::GlobalParameterData || Source == EStateTreeDataSourceType::ExternalGlobalParameterData || IsValidIndex(InIndex))
455 Записывает в Index значение static_cast<uint16>(InIndex)
```

<a id="sym-753847"></a>

## FStateTreeDataHandle::FStateTreeDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 458 · function

```
FStateTreeDataHandle::FStateTreeDataHandle(const EStateTreeDataSourceType InSource)
```

AST · строки 458–460

```
459 Инициализирует — : FStateTreeDataHandle(InSource, FStateTreeDataHandle::InvalidIndex)
460 Пустое тело функции.
```

<a id="sym-753848"></a>

## FStateTreeDataHandle::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 462 · function

```
bool FStateTreeDataHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Source и правого операнда EStateTreeDataSourceType::None.

AST · строки 462–465

```
464 Возвращает Source != EStateTreeDataSourceType::None
```

<a id="sym-753849"></a>

## FStateTreeDataHandle::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 467 · function

```
void FStateTreeDataHandle::Reset()
```

AST · строки 467–472

```
469 Записывает в Source значение EStateTreeDataSourceType::None
470 Записывает в Index значение InvalidIndex
471 Записывает в StateHandle значение FStateTreeStateHandle::Invalid
```

<a id="sym-753850"></a>

## FStateTreeDataHandle::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 474 · function

```
bool FStateTreeDataHandle::operator ==(const FStateTreeDataHandle & RHS) const
```

AST · строки 474–477

```
476 Возвращает Source == RHS.Source && Index == RHS.Index && StateHandle == RHS.StateHandle
```

<a id="sym-753851"></a>

## FStateTreeDataHandle::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 479 · function

```
bool FStateTreeDataHandle::operator !=(const FStateTreeDataHandle & RHS) const
```

AST · строки 479–482

```
481 Возвращает !(*this == RHS)
```

<a id="sym-753852"></a>

## FStateTreeDataHandle::GetSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 484 · function

```
EStateTreeDataSourceType FStateTreeDataHandle::GetSource() const
```

AST · строки 484–487

```
486 Возвращает Source
```

<a id="sym-753853"></a>

## FStateTreeDataHandle::GetIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 489 · function

```
int32 FStateTreeDataHandle::GetIndex() const
```

AST · строки 489–492

```
491 Возвращает Index
```

<a id="sym-753854"></a>

## FStateTreeDataHandle::GetState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 494 · function

```
FStateTreeStateHandle FStateTreeDataHandle::GetState() const
```

AST · строки 494–497

```
496 Возвращает StateHandle
```

<a id="sym-753855"></a>

## FStateTreeDataHandle::IsObjectSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 499 · prototype

```
bool FStateTreeDataHandle::IsObjectSource() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752136)

<a id="sym-753856"></a>

## FStateTreeDataHandle::ToObjectSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 501 · prototype

```
FStateTreeDataHandle FStateTreeDataHandle::ToObjectSource() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752137)

<a id="sym-753857"></a>

## FStateTreeDataHandle::ToStructSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 502 · prototype

```
FStateTreeDataHandle FStateTreeDataHandle::ToStructSource() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752138)

<a id="sym-753858"></a>

## FStateTreeDataHandle::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 504 · prototype

```
FString FStateTreeDataHandle::Describe() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752139)

<a id="sym-753859"></a>

## UE::StateTree::InstanceData::FEvaluationScopeMemoryRequirement::HasMemory

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 525 · function

```
bool UE::StateTree::InstanceData::FEvaluationScopeMemoryRequirement::HasMemory() const
```

Результат определяет оператор > для левого операнда Size и правого операнда 0.

AST · строки 525–528

```
527 Возвращает Size > 0
```

<a id="sym-753860"></a>

## FStateTreeRandomTimeDuration::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 542 · function

```
void FStateTreeRandomTimeDuration::Reset()
```

AST · строки 542–546

```
544 Записывает в Duration значение 0
545 Записывает в RandomVariance значение 0
```

<a id="sym-753861"></a>

## FStateTreeRandomTimeDuration::Set

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 549 · function

```
void FStateTreeRandomTimeDuration::Set(const float InDuration,const float InRandomVariance)
```

AST · строки 549–553

```
551 Записывает в Duration значение Quantize(InDuration)
552 Записывает в RandomVariance значение Quantize(InRandomVariance)
```

<a id="sym-753862"></a>

## FStateTreeRandomTimeDuration::GetDuration

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 556 · function

```
float FStateTreeRandomTimeDuration::GetDuration() const
```

AST · строки 556–559

```
558 Возвращает Duration / Scale
```

<a id="sym-753863"></a>

## FStateTreeRandomTimeDuration::GetRandomVariance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 562 · function

```
float FStateTreeRandomTimeDuration::GetRandomVariance() const
```

AST · строки 562–565

```
564 Возвращает RandomVariance / Scale
```

<a id="sym-753864"></a>

## FStateTreeRandomTimeDuration::IsEmpty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 568 · function

```
bool FStateTreeRandomTimeDuration::IsEmpty() const
```

AST · строки 568–571

```
570 Возвращает Duration == 0 && RandomVariance == 0
```

<a id="sym-753865"></a>

## FStateTreeRandomTimeDuration::GetRandomDuration

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 574 · function

```
float FStateTreeRandomTimeDuration::GetRandomDuration(const FRandomStream & RandomStream) const
```

AST · строки 574–579

```
576 Объявляет — const int32 MinVal = FMath::Max(0, static_cast<int32>(Duration) - static_cast<int32>(RandomVariance));
577 Объявляет — const int32 MaxVal = static_cast<int32>(Duration) + static_cast<int32>(RandomVariance);
578 Возвращает static_cast<decltype(Scale)>(RandomStream.RandRange(MinVal, MaxVal)) / Scale
```

<a id="sym-753866"></a>

## FStateTreeRandomTimeDuration::Quantize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 584 · function

```
uint16 FStateTreeRandomTimeDuration::Quantize(const float Value) const
```

AST · строки 584–587

```
586 Возвращает (uint16)FMath::Clamp(FMath::RoundToInt32(Value * Scale), 0, (int32)MAX_uint16)
```

<a id="sym-753867"></a>

## FCompactEventDesc::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 624 · function

```
bool FCompactEventDesc::IsValid() const
```

AST · строки 624–627

```
626 Возвращает Tag.IsValid() || PayloadStruct
```

<a id="sym-753868"></a>

## FCompactEventDesc::IsSubsetOfAnotherDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 630 · function

```
bool FCompactEventDesc::IsSubsetOfAnotherDesc(const FCompactEventDesc & Desc) const
```

AST · строки 630–646

```
632 Если (Tag.IsValid() && Desc.Tag.IsValid())
634   Если (!Desc.Tag.MatchesTag(Tag) || !Tag.MatchesTag(Desc.Tag))
636     Возвращает false
640 Если (PayloadStruct && Desc.PayloadStruct)
642   Возвращает PayloadStruct->IsChildOf(Desc.PayloadStruct)
645 Возвращает true
```

<a id="sym-753869"></a>

## FCompactEventDesc::DoesEventMatchDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 649 · prototype

```
bool FCompactEventDesc::DoesEventMatchDesc(const FStateTreeEvent & Event) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752140)

Комментарий исходника

```
Returns true provided event matches description.
```

<a id="sym-753870"></a>

## FCompactStateTransition::FCompactStateTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 672 · function

```
FCompactStateTransition::FCompactStateTransition()
```

AST · строки 672–674

```
673 Пустое тело функции.
```

<a id="sym-753871"></a>

## FCompactStateTransition::HasDelay

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 677 · function

```
bool FCompactStateTransition::HasDelay() const
```

AST · строки 677–680

```
679 Возвращает !Delay.IsEmpty()
```

<a id="sym-753872"></a>

## FCompactStateTransition::GetStateSelectionRulesForTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 683 · function

```
EStateTreeStateSelectionRules FCompactStateTransition::GetStateSelectionRulesForTransition(EStateTreeStateSelectionRules ModifiedStateSelectionRules) const
```

AST · строки 683–695

```
685 Выбор ветви — switch (ChangeTypeTargetStateRule)
687   Ветка EStateTreeTransitionChangeTypeRules::ForceChanged
688     Возвращает ModifiedStateSelectionRules | EStateTreeStateSelectionRules::ReselectedStateCreatesNewStates
689   Ветка EStateTreeTransitionChangeTypeRules::ForceSustained
690     Возвращает ModifiedStateSelectionRules & ~EStateTreeStateSelectionRules::ReselectedStateCreatesNewStates
691   Ветка EStateTreeTransitionChangeTypeRules::Default
692   Ветка default
693     Возвращает ModifiedStateSelectionRules
```

<a id="sym-753873"></a>

## FCompactStateTreeState::GetNextSibling

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 779 · function

```
uint16 FCompactStateTreeState::GetNextSibling() const
```

AST · строки 779–782

```
781 Возвращает ChildrenEnd
```

<a id="sym-753874"></a>

## FCompactStateTreeState::HasChildren

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 785 · function

```
bool FCompactStateTreeState::HasChildren() const
```

Результат определяет оператор > для левого операнда ChildrenEnd и правого операнда ChildrenBegin.

AST · строки 785–788

```
787 Возвращает ChildrenEnd > ChildrenBegin
```

<a id="sym-753875"></a>

## FCompactStateTreeState::DoesRequestTickTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 791 · function

```
bool FCompactStateTreeState::DoesRequestTickTasks(bool bHasEvent) const
```

AST · строки 791–794

```
793 Возвращает bCachedRequestTick || (bHasEvent && bCachedRequestTickOnlyOnEvents)
```

<a id="sym-753876"></a>

## FCompactStateTreeState::ShouldTickTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 797 · function

```
bool FCompactStateTreeState::ShouldTickTasks(bool bHasEvent) const
```

AST · строки 797–800

```
799 Возвращает bHasTickTasks || (bHasEvent && bHasTickTasksOnlyOnEvents)
```

<a id="sym-753877"></a>

## FCompactStateTreeState::ShouldTickTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 803 · function

```
bool FCompactStateTreeState::ShouldTickTransitions(bool bHasEvent,bool bHasBroadcastedDelegates) const
```

AST · строки 803–806

```
805 Возвращает bHasTickTriggerTransitions || (bHasEvent && bHasEventTriggerTransitions) || (bHasBroadcastedDelegates && bHasDelegateTriggerTransitions)
```

<a id="sym-753878"></a>

## FCompactStateTreeState::ShouldTickCompletionTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 815 · function

```
bool FCompactStateTreeState::ShouldTickCompletionTransitions(bool bSucceeded,bool bFailed) const
```

AST · строки 815–820

```
817 Возвращает bHasCompletedTriggerTransitions || (bHasSucceededTriggerTransitions && bSucceeded) || (bHasFailedTriggerTransitions && bFailed)
```

<a id="sym-753879"></a>

## FCompactStateTreeParameters::FCompactStateTreeParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1047 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FCompactStateTreeParameters::FCompactStateTreeParameters()
```

Явное объявление · строки 1047–1047

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753880"></a>

## FCompactStateTreeParameters::FCompactStateTreeParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1048 · prototype

```
FCompactStateTreeParameters::FCompactStateTreeParameters(const FCompactStateTreeParameters &)
```

Явное объявление · строки 1048–1048

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753881"></a>

## FCompactStateTreeParameters::FCompactStateTreeParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1049 · prototype

```
FCompactStateTreeParameters::FCompactStateTreeParameters(FCompactStateTreeParameters &&)
```

Явное объявление · строки 1049–1049

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753882"></a>

## FCompactStateTreeParameters::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1050 · prototype

```
FCompactStateTreeParameters & FCompactStateTreeParameters::operator =(const FCompactStateTreeParameters &)
```

Явное объявление · строки 1050–1050

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753883"></a>

## FCompactStateTreeParameters::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1051 · prototype

```
FCompactStateTreeParameters & FCompactStateTreeParameters::operator =(FCompactStateTreeParameters &&)
```

Явное объявление · строки 1051–1051

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753884"></a>

## FCompactStateTreeParameters::FCompactStateTreeParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1054 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FCompactStateTreeParameters::FCompactStateTreeParameters(FInstancedPropertyBag InParameters)
```

AST · строки 1054–1057

```
1055 Инициализирует — : Parameters(MoveTemp(InParameters))
1056 Пустое тело функции.
```

<a id="sym-753885"></a>

## FCompactStateTreeParameters::FCompactStateTreeParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1059 · function

```
FCompactStateTreeParameters::FCompactStateTreeParameters(FInstancedStruct InParameters)
```

AST · строки 1059–1062

```
1060 Инициализирует — : InstancedParameters(MoveTemp(InParameters))
1061 Пустое тело функции.
```

<a id="sym-753886"></a>

## FCompactStateTreeParameters::GetValue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1065 · function

```
FConstStructView FCompactStateTreeParameters::GetValue() const
```

AST с фрагментами · строки 1065–1070

```
1067 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Parameters.IsValid() ? Parameters.GetValue() : FConstStructView(InstancedParameters);
1069 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-753887"></a>

## FCompactStateTreeParameters::GetMutableValue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1072 · function

```
FStructView FCompactStateTreeParameters::GetMutableValue()
```

AST с фрагментами · строки 1072–1077

```
1074 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Parameters.IsValid() ? Parameters.GetMutableValue() : FStructView(InstancedParameters);
1076 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-753888"></a>

## FStateTreeStateIdToHandle::FStateTreeStateIdToHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1116 · prototype

```
FStateTreeStateIdToHandle::FStateTreeStateIdToHandle()
```

Явное объявление · строки 1116–1116

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753889"></a>

## FStateTreeStateIdToHandle::FStateTreeStateIdToHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1117 · function

```
FStateTreeStateIdToHandle::FStateTreeStateIdToHandle(const FGuid & Id,const FStateTreeStateHandle Handle)
```

AST · строки 1117–1121

```
1118 Инициализирует — : Id(Id) , Handle(Handle)
1120 Пустое тело функции.
```

<a id="sym-753890"></a>

## FStateTreeNodeIdToIndex::FStateTreeNodeIdToIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1138 · prototype

```
FStateTreeNodeIdToIndex::FStateTreeNodeIdToIndex()
```

Явное объявление · строки 1138–1138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753891"></a>

## FStateTreeNodeIdToIndex::FStateTreeNodeIdToIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1139 · function

```
FStateTreeNodeIdToIndex::FStateTreeNodeIdToIndex(const FGuid & Id,const FStateTreeIndex16 Index)
```

AST · строки 1139–1143

```
1140 Инициализирует — : Id(Id) , Index(Index)
1142 Пустое тело функции.
```

<a id="sym-753892"></a>

## FStateTreeTransitionIdToIndex::FStateTreeTransitionIdToIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1160 · prototype

```
FStateTreeTransitionIdToIndex::FStateTreeTransitionIdToIndex()
```

Явное объявление · строки 1160–1160

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753893"></a>

## FStateTreeTransitionIdToIndex::FStateTreeTransitionIdToIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1161 · function

```
FStateTreeTransitionIdToIndex::FStateTreeTransitionIdToIndex(const FGuid & Id,const FStateTreeIndex16 Index)
```

AST · строки 1161–1165

```
1162 Инициализирует — : Id(Id) , Index(Index)
1164 Пустое тело функции.
```

<a id="sym-753894"></a>

## FStateTreeStructRef::FStateTreeStructRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1203 · prototype

```
FStateTreeStructRef::FStateTreeStructRef()
```

Явное объявление · строки 1203–1203

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753895"></a>

## FStateTreeStructRef::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1206 · function

```
bool FStateTreeStructRef::IsValid() const
```

Возвращает результат Data.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1206–1209

```
1208 Возвращает Data.IsValid()
```

<a id="sym-753896"></a>

## FStateTreeStructRef::Set

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1212 · function

```
void FStateTreeStructRef::Set(FStructView NewData)
```

Выполняет присваивание Data из NewData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1212–1215

```
1214 Записывает в Data значение NewData
```

<a id="sym-753897"></a>

## FStateTreeStructRef::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1219 · function

```
const T & FStateTreeStructRef::Get() const
```

Границы Ctags · строки 1219–1222

```
1221 Возвращает Data.template Get<T>()
```

<a id="sym-753898"></a>

## FStateTreeStructRef::GetPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1226 · function

```
const T * FStateTreeStructRef::GetPtr() const
```

AST · строки 1226–1229

```
1228 Возвращает Data.template GetPtr<T>()
```

<a id="sym-753899"></a>

## FStateTreeStructRef::GetMutable

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1233 · function

```
T & FStateTreeStructRef::GetMutable()
```

Границы Ctags · строки 1233–1236

```
1235 Возвращает Data.template Get<T>()
```

<a id="sym-753900"></a>

## FStateTreeStructRef::GetMutablePtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1240 · function

```
T * FStateTreeStructRef::GetMutablePtr()
```

AST · строки 1240–1243

```
1242 Возвращает Data.template GetPtr<T>()
```

<a id="sym-753901"></a>

## FStateTreeStructRef::GetScriptStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1246 · function

```
const UScriptStruct * FStateTreeStructRef::GetScriptStruct() const
```

Возвращает результат Data.GetScriptStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1246–1249

```
1248 Возвращает Data.GetScriptStruct()
```

<a id="sym-753902"></a>

## FStateTreeStructRef::ExportTextItem

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1252 · prototype

```
bool FStateTreeStructRef::ExportTextItem(FString & ValueStr,const FStateTreeStructRef & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0754.md#sym-753903)

Комментарий исходника

```
~ For StructOpsTypeTraits
```

<a id="sym-753903"></a>

## FStateTreeStructRef::ExportTextItem

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1258 · function

```
bool FStateTreeStructRef::ExportTextItem(FString & ValueStr,const FStateTreeStructRef & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 1258–1267

```
1260 Если (Data.IsValid())
1262   Вызывает Data.GetScriptStruct()->ExportText(ValueStr, Data.GetMemory(), Data.GetMemory(), Parent, PortFlags, ExportRootScope)
1265 Объявляет — constexpr bool bSkipGenericExport = true;
1266 Возвращает bSkipGenericExport
```

<a id="sym-753904"></a>

## FStateTreeStateLink::FStateTreeStateLink

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1296 · prototype

```
FStateTreeStateLink::FStateTreeStateLink()
```

Явное объявление · строки 1296–1296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753905"></a>

## FStateTreeStateLink::FStateTreeStateLink

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1299 · function

```
FStateTreeStateLink::FStateTreeStateLink(const EStateTreeTransitionType InType)
```

AST · строки 1299–1299

```
1299 Инициализирует — : LinkType(InType)
1299 Пустое тело функции.
```

<a id="sym-753906"></a>

## FStateTreeStateLink::FStateTreeStateLink

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1303 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeStateLink::FStateTreeStateLink(const FStateTreeStateLink & Other)
```

Явное объявление · строки 1303–1303

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753907"></a>

## FStateTreeStateLink::FStateTreeStateLink

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1304 · prototype

```
FStateTreeStateLink::FStateTreeStateLink(FStateTreeStateLink && Other)
```

Явное объявление · строки 1304–1304

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-753908"></a>

## FStateTreeStateLink::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1305 · prototype

```
FStateTreeStateLink & FStateTreeStateLink::operator =(FStateTreeStateLink const & Other)
```

Явное объявление · строки 1305–1305

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753909"></a>

## FStateTreeStateLink::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1306 · prototype

```
FStateTreeStateLink & FStateTreeStateLink::operator =(FStateTreeStateLink && Other)
```

Явное объявление · строки 1306–1306

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-753910"></a>

## FStateTreeStateLink::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1309 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FStateTreeStateLink::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-0753.md#sym-752134)

<a id="sym-753911"></a>

## FStateTreeStateLink::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeTypes.h, строка 1310 · prototype

```
void FStateTreeStateLink::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0753.md#sym-752135)

<a id="sym-753912"></a>

## FStateTreeRunParallelStateTreeTaskInstanceData::UpdateGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 20 · prototype

```
UE_API void FStateTreeRunParallelStateTreeTaskInstanceData::UpdateGlobalParameters()
```

[Разбор связанной реализации](symbols-0753.md#sym-752167)

Комментарий исходника

```
Copies the global parameters from the parent tree to the parallel tree's root parameters.
```

<a id="sym-753913"></a>

## FStateTreeRunParallelStateTreeExecutionExtension::ScheduleNextTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 43 · prototype

```
void FStateTreeRunParallelStateTreeExecutionExtension::ScheduleNextTick(const FContextParameters & Context,const FNextTickArguments & Args)
```

[Разбор связанной реализации](symbols-0753.md#sym-752168)

<a id="sym-753914"></a>

## FStateTreeRunParallelStateTreeTask::FStateTreeRunParallelStateTreeTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 60 · prototype

```
UE_API FStateTreeRunParallelStateTreeTask::FStateTreeRunParallelStateTreeTask()
```

[Разбор связанной реализации](symbols-0753.md#sym-752169)

<a id="sym-753915"></a>

## FStateTreeRunParallelStateTreeTask::SetEventHandlingPriority

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 64 · function

```
void FStateTreeRunParallelStateTreeTask::SetEventHandlingPriority(const EStateTreeTransitionPriority NewPriority)
```

Выполняет присваивание EventHandlingPriority из NewPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–67

```
66 Записывает в EventHandlingPriority значение NewPriority
```

<a id="sym-753916"></a>

## FStateTreeRunParallelStateTreeTask::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 71 · function

```
const UStruct * FStateTreeRunParallelStateTreeTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-753917"></a>

## FStateTreeRunParallelStateTreeTask::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 73 · prototype

```
UE_API EStateTreeRunStatus FStateTreeRunParallelStateTreeTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transitions) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752170)

<a id="sym-753918"></a>

## FStateTreeRunParallelStateTreeTask::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 74 · prototype

```
UE_API EStateTreeRunStatus FStateTreeRunParallelStateTreeTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752172)

<a id="sym-753919"></a>

## FStateTreeRunParallelStateTreeTask::TriggerTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 75 · prototype

```
UE_API void FStateTreeRunParallelStateTreeTask::TriggerTransitions(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752173)

<a id="sym-753920"></a>

## FStateTreeRunParallelStateTreeTask::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 76 · prototype

```
UE_API void FStateTreeRunParallelStateTreeTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752174)

<a id="sym-753921"></a>

## FStateTreeRunParallelStateTreeTask::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 78 · prototype

```
UE_API void FStateTreeRunParallelStateTreeTask::PostLoad(FStateTreeDataView InstanceDataView)
```

[Разбор связанной реализации](symbols-0753.md#sym-752176)

<a id="sym-753922"></a>

## FStateTreeRunParallelStateTreeTask::Compile

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 81 · prototype

```
UE_API EDataValidationResult FStateTreeRunParallelStateTreeTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0753.md#sym-752177)

<a id="sym-753923"></a>

## FStateTreeRunParallelStateTreeTask::PostEditInstanceDataChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 82 · prototype

```
UE_API void FStateTreeRunParallelStateTreeTask::PostEditInstanceDataChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent,FStateTreeDataView InstanceDataView)
```

[Разбор связанной реализации](symbols-0753.md#sym-752178)

<a id="sym-753924"></a>

## FStateTreeRunParallelStateTreeTask::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 83 · prototype

```
UE_API FText FStateTreeRunParallelStateTreeTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752179)

<a id="sym-753925"></a>

## FStateTreeRunParallelStateTreeTask::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 84 · function

```
FName FStateTreeRunParallelStateTreeTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.RunParallel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FName("StateTreeEditorStyle|Node.RunParallel")
```

<a id="sym-753926"></a>

## FStateTreeRunParallelStateTreeTask::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 88 · function

```
FColor FStateTreeRunParallelStateTreeTask::GetIconColor() const
```

AST · строки 88–91

```
90 Возвращает UE::StateTree::Colors::Grey
```

<a id="sym-753927"></a>

## FStateTreeRunParallelStateTreeTask::GetStateTreeToRun

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Tasks/StateTreeRunParallelStateTreeTask.h, строка 94 · prototype

```
UE_API const FStateTreeReference & FStateTreeRunParallelStateTreeTask::GetStateTreeToRun(FStateTreeExecutionContext & Context,FInstanceDataType & InstanceData) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752175)

<a id="sym-753928"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 23 · function

```
bool UE::StateTree::Tests::FStateTreeTest_BindingsCompiler::InstantTest()
```

AST · строки 23–212

```
25 Объявляет — FStateTreeCompilerLog Log;
26 Объявляет — FStateTreePropertyBindings Bindings;
27 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
29 Объявляет — const bool bInitResult = BindingCompiler.Init(Bindings, Log);
30 Вызывает AITEST_TRUE(TEXT("Expect init to succeed"), bInitResult)
32 Объявляет — FStateTreeBindableStructDesc SourceADesc;
33 Записывает в SourceADesc.Name значение FName(TEXT("SourceA"))
34 Записывает в SourceADesc.Struct значение TBaseStructure<FStateTreeTest_PropertyCopy>::Get()
35 Записывает в SourceADesc.DataSource значение EStateTreeBindableStructSource::Parameter
36 Записывает в SourceADesc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, 0)
37 Записывает в SourceADesc.ID значение FGuid::NewGuid()
39 Объявляет — FStateTreeBindableStructDesc SourceBDesc;
40 Записывает в SourceBDesc.Name значение FName(TEXT("SourceB"))
41 Записывает в SourceBDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyCopy>::Get()
42 Записывает в SourceBDesc.DataSource значение EStateTreeBindableStructSource::Parameter
43 Записывает в SourceBDesc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, 1)
44 Записывает в SourceBDesc.ID значение FGuid::NewGuid()
46 Объявляет — FStateTreeBindableStructDesc TargetDesc;
47 Записывает в TargetDesc.Name значение FName(TEXT("Target"))
48 Записывает в TargetDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyCopy>::Get()
49 Записывает в TargetDesc.DataSource значение EStateTreeBindableStructSource::Parameter
50 Записывает в TargetDesc.ID значение FGuid::NewGuid()
52 Объявляет — const int32 SourceAIndex = BindingCompiler.AddSourceStruct(SourceADesc);
53 Объявляет — const int32 SourceBIndex = BindingCompiler.AddSourceStruct(SourceBDesc);
55 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
56 Вызывает PropertyBindings.Add(MakeBinding(SourceBDesc.ID, TEXT("Item"), TargetDesc.ID, TEXT("Array[1]")))
57 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("Item.B"), TargetDesc.ID, TEXT("Array[1].B")))
58 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("Array"), TargetDesc.ID, TEXT("Array")))
60 Вызывает PropertyBindings.Add(MakeBinding(SourceBDesc.ID, TEXT("Item"), TargetDesc.ID, TEXT("FixedArray[1]")))
61 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("Item.B"), TargetDesc.ID, TEXT("FixedArray[1].B")))
62 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("FixedArray"), TargetDesc.ID, TEXT("FixedArray")))
64 Вызывает PropertyBindings.Add(MakeBinding(SourceBDesc.ID, TEXT("Item"), TargetDesc.ID, TEXT("CArray[1]")))
65 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("Item.B"), TargetDesc.ID, TEXT("CArray[1].B")))
66 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("CArray"), TargetDesc.ID, TEXT("CArray")))
68 Объявляет — int32 CopyBatchIndex = INDEX_NONE;
70 Объявляет — const bool bCompileBatchResult = BindingCompiler.CompileBatch(TargetDesc, PropertyBindings, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, CopyBatchIndex);
71 Вызывает AITEST_TRUE(TEXT("CompileBatch should succeed"), bCompileBatchResult)
72 Вызывает AITEST_NOT_EQUAL(TEXT("CopyBatchIndex should not be INDEX_NONE"), CopyBatchIndex, (int32)INDEX_NONE)
75 Вызывает PropertyBindings.Reset()
76 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayOfFloat"), TargetDesc.ID, TEXT("ArrayOfDouble")))
77 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayOfDouble"), TargetDesc.ID, TEXT("ArrayOfFloat")))
78 Объявляет — int32 CopyBatchIndex2 = INDEX_NONE;
80 Объявляет — const bool bCompileBatchResult = BindingCompiler.CompileBatch(TargetDesc, PropertyBindings, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, CopyBatchIndex2);
81 Вызывает AITEST_TRUE(TEXT("CompileBatch 2 should succeed"), bCompileBatchResult)
82 Вызывает AITEST_NOT_EQUAL(TEXT("CopyBatchIndex2 should not be INDEX_NONE"), CopyBatchIndex2, (int32)INDEX_NONE)
85 Вызывает BindingCompiler.Finalize()
87 Объявляет — const bool bResolveResult = Bindings.ResolvePaths();
88 Вызывает AITEST_TRUE(TEXT("ResolvePaths should succeed"), bResolveResult)
90 Объявляет — FStateTreeTest_PropertyCopy SourceA;
91 Записывает в SourceA.Item.B значение 123
92 Записывает в SourceA.Array.AddDefaulted_GetRef().A значение 1
93 Записывает в SourceA.Array.AddDefaulted_GetRef().B значение 2
95 Объявляет — constexpr int32 FixedArraySize = 4;
96 Вызывает SourceA.FixedArray.SetNum(FixedArraySize, EAllowShrinking::No)
97 Записывает в SourceA.FixedArray[0].A значение 1
98 Записывает в SourceA.FixedArray[1].B значение 2
100 Записывает в SourceA.CArray[0].A значение 1
101 Записывает в SourceA.CArray[0].B значение 2
103 Вызывает SourceA.ArrayOfFloat.Add(1.0f)
104 Вызывает SourceA.ArrayOfFloat.Add(2.0f)
105 Вызывает SourceA.ArrayOfFloat.Add(3.0f)
106 Вызывает SourceA.ArrayOfDouble.Add(11.0)
107 Вызывает SourceA.ArrayOfDouble.Add(12.0)
109 Объявляет — FStateTreeTest_PropertyCopy SourceB;
110 Записывает в SourceB.Item.A значение 41
111 Записывает в SourceB.Item.B значение 42
112 Вызывает SourceB.FixedArray.SetNum(FixedArraySize, EAllowShrinking::No)
114 Объявляет — FStateTreeTest_PropertyCopy Target;
115 Вызывает Target.FixedArray.SetNum(FixedArraySize, EAllowShrinking::No)
117 Вызывает AITEST_TRUE(TEXT("SourceAIndex should be less than max number of source structs."), SourceAIndex < Bindings.GetNumBindableStructDescriptors())
118 Вызывает AITEST_TRUE(TEXT("SourceBIndex should be less than max number of source structs."), SourceBIndex < Bindings.GetNumBindableStructDescriptors())
120 Объявляет — TArray<FStateTreeDataView> SourceViews;
121 Вызывает SourceViews.SetNum(Bindings.GetNumBindableStructDescriptors())
122 Записывает в SourceViews[SourceAIndex] значение FStateTreeDataView(FStructView::Make(SourceA))
123 Записывает в SourceViews[SourceBIndex] значение FStateTreeDataView(FStructView::Make(SourceB))
124 Объявляет — FPropertyBindingDataView TargetView(FStructView::Make(Target));
127 Объявляет — bool bCopyResult = true;
128 Перебор — for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FPropertyBindingIndex16(CopyBatchIndex)))
130   Обновляет bCopyResult операцией &= с Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], TargetView)
132 Вызывает AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResult)
146 Вызывает AITEST_EQUAL(TEXT("Expect TargetArray to be copied from SourceA"), Target.Array.Num(), SourceA.Array.Num())
147 Вызывает AITEST_EQUAL(TEXT("Expect Target.Array[0].A copied from SourceA.Array[0].A"), Target.Array[0].A, SourceA.Array[0].A)
148 Вызывает AITEST_EQUAL(TEXT("Expect Target.Array[0].B copied from SourceA.Array[0].B"), Target.Array[0].B, SourceA.Array[0].B)
149 Вызывает AITEST_EQUAL(TEXT("Expect Target.Array[1].A copied from SourceB.Item.A"), Target.Array[1].A, SourceB.Item.A)
150 Вызывает AITEST_EQUAL(TEXT("Expect Target.Array[1].B copied from SourceA.Item.B"), Target.Array[1].B, SourceA.Item.B)
152 Вызывает AITEST_EQUAL(TEXT("Expect TargetArray to be copied from SourceA"), Target.FixedArray.Num(), SourceA.FixedArray.Num())
153 Вызывает AITEST_EQUAL(TEXT("Expect Target.FixedArray[0].A copied from SourceA.FixedArray[0].A"), Target.FixedArray[0].A, SourceA.FixedArray[0].A)
154 Вызывает AITEST_EQUAL(TEXT("Expect Target.FixedArray[0].B copied from SourceA.FixedArray[0].B"), Target.FixedArray[0].B, SourceA.FixedArray[0].B)
155 Вызывает AITEST_EQUAL(TEXT("Expect Target.FixedArray[1].A copied from SourceB.Item.A"), Target.FixedArray[1].A, SourceB.Item.A)
156 Вызывает AITEST_EQUAL(TEXT("Expect Target.FixedArray[1].B copied from SourceA.Item.B"), Target.FixedArray[1].B, SourceA.Item.B)
157 Вызывает AITEST_EQUAL(TEXT("Expect Target.FixedArray to not have changed size"), Target.FixedArray.Num(), FixedArraySize)
159 Вызывает AITEST_EQUAL(TEXT("Expect Target.CArray[0].A copied from SourceA.CArray[0].A"), Target.CArray[0].A, SourceA.CArray[0].A)
160 Вызывает AITEST_EQUAL(TEXT("Expect Target.CArray[0].B copied from SourceA.CArray[0].B"), Target.CArray[0].B, SourceA.CArray[0].B)
161 Вызывает AITEST_EQUAL(TEXT("Expect Target.CArray[1].A copied from SourceB.Item.A"), Target.CArray[1].A, SourceB.Item.A)
162 Вызывает AITEST_EQUAL(TEXT("Expect Target.CArray[1].B copied from SourceA.Item.B"), Target.CArray[1].B, SourceA.Item.B)
164 Объявляет — const int32 NumAllocated_FStateTreeTest_PropertyStructB_BeforeReset = FStateTreeTest_PropertyStructB::NumConstructed;
165 Объявляет — bool bResetResult = Bindings.FPropertyBindingBindingCollection::ResetObjects(FPropertyBindingIndex16(CopyBatchIndex), TargetView);
166 Вызывает AITEST_TRUE(TEXT("ResetObjects should succeed"), bResetResult)
167 Вызывает AITEST_EQUAL(TEXT("Expect Target dynamic array to be empty"), Target.Array.Num(), 0)
168 Вызывает AITEST_EQUAL(TEXT("Expect Target fixed size Array to not have changed size."), Target.FixedArray.Num(), FixedArraySize)
169 Вызывает AITEST_NOT_EQUAL(TEXT("Expect the count of constructed FStateTreeTest_PropertyStructB to be smaller after calling ResetObjects"), FStateTreeTest_PropertyStructB::NumConstructed, NumAllocated_FStateTreeTest_PropertyStructB_BeforeReset)
173 Объявляет — bool bCopyResult = true;
174 Перебор — for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FPropertyBindingIndex16(CopyBatchIndex2)))
176   Обновляет bCopyResult операцией &= с Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], TargetView)
178 Вызывает AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResult)
183 Объявляет — bool bDoubleEqualFloat = Target.ArrayOfDouble.Num() == SourceA.ArrayOfFloat.Num();
184 Если (bDoubleEqualFloat)
186   Цикл — for (int32 Index = 0; Index < Target.ArrayOfDouble.Num(); ++Index)
188     Если ((int32)SourceA.ArrayOfFloat[Index] != (int32)Target.ArrayOfDouble[Index])
190       Записывает в bDoubleEqualFloat значение false
191       Выходит из ближайшего цикла или switch — break;
195 Вызывает AITEST_TRUE(TEXT("Expect Target.ArrayOfDouble copied from SourceA.ArrayOfFloat"), bDoubleEqualFloat)
197 Объявляет — bool bFloatEqualDouble = Target.ArrayOfFloat.Num() == SourceA.ArrayOfDouble.Num();
198 Если (bFloatEqualDouble)
200   Цикл — for (int32 Index = 0; Index < Target.ArrayOfFloat.Num(); ++Index)
202     Если ((int32)SourceA.ArrayOfDouble[Index] != (int32)Target.ArrayOfFloat[Index])
204       Записывает в bFloatEqualDouble значение false
205       Выходит из ближайшего цикла или switch — break;
209 Вызывает AITEST_TRUE(TEXT("Expect Target.ArrayOfFloat copied from SourceA.ArrayOfDouble"), bFloatEqualDouble)
211 Возвращает true
```

<a id="sym-753929"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 218 · function

```
bool UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest()
```

AST · строки 218–516

```
220 Объявляет — FStateTreeCompilerLog Log;
221 Объявляет — FStateTreePropertyBindings Bindings;
222 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
224 Объявляет — const bool bInitResult = BindingCompiler.Init(Bindings, Log);
225 Вызывает AITEST_TRUE(TEXT("Expect init to succeed"), bInitResult)
227 Объявляет — FStateTreeBindableStructDesc SourceADesc;
228 Записывает в SourceADesc.Name значение FName(TEXT("SourceA"))
229 Записывает в SourceADesc.Struct значение TBaseStructure<FStateTreeTest_PropertyStructObjectPtr>::Get()
230 Записывает в SourceADesc.DataSource значение EStateTreeBindableStructSource::Parameter
231 Записывает в SourceADesc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, 0)
232 Записывает в SourceADesc.ID значение FGuid::NewGuid()
234 Объявляет — FStateTreeBindableStructDesc TargetDesc;
235 Записывает в TargetDesc.Name значение FName(TEXT("Target"))
236 Записывает в TargetDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyStructObjectPtr>::Get()
237 Записывает в TargetDesc.DataSource значение EStateTreeBindableStructSource::Parameter
238 Записывает в TargetDesc.ID значение FGuid::NewGuid()
240 Объявляет — const int32 SourceAIndex = BindingCompiler.AddSourceStruct(SourceADesc);
242 Объявляет — auto CompileBatch=[this, &BindingCompiler , &TargetDesc](TArrayView<FStateTreePropertyPathBinding> PropertyBindings, int32& CopyBatchIndex) { CopyBatchIndex = INDEX_NONE; const bool bCompileBatchResult = BindingCompiler.CompileBatch(TargetDesc, PropertyBindings, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, CopyBatchIndex); AITEST_TRUE(TEXT("CompileBatch should succeed"), bCompileBatchResult); AITEST_NOT_EQUAL(TEXT("CopyBatchIndex should not be INDEX_NONE"), CopyBatchIndex, (int32)INDEX_NONE); return true; };
252 Объявляет — int32 CopyBatchIndex1 = INDEX_NONE;
254 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
255 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("A"), TargetDesc.ID, TEXT("A")))
256 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("A"), TargetDesc.ID, TEXT("B")))
257 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("A"), TargetDesc.ID, TEXT("C")))
258 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("A"), TargetDesc.ID, TEXT("ArrayA[1]")))
259 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("A"), TargetDesc.ID, TEXT("ArrayB[1]")))
260 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("A"), TargetDesc.ID, TEXT("ArrayC[1]")))
261 Если (!CompileBatch(PropertyBindings, CopyBatchIndex1))
263   Возвращает false
267 Объявляет — int32 CopyBatchIndex2 = INDEX_NONE;
269 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
270 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA[2]"), TargetDesc.ID, TEXT("A")))
271 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA[2]"), TargetDesc.ID, TEXT("B")))
272 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA[2]"), TargetDesc.ID, TEXT("C")))
273 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA[2]"), TargetDesc.ID, TEXT("ArrayA[1]")))
274 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA[2]"), TargetDesc.ID, TEXT("ArrayB[1]")))
275 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA[2]"), TargetDesc.ID, TEXT("ArrayC[1]")))
276 Если (!CompileBatch(PropertyBindings, CopyBatchIndex2))
278   Возвращает false
282 Объявляет — int32 CopyBatchIndex3 = INDEX_NONE;
284 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
285 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("B"), TargetDesc.ID, TEXT("A")))
286 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("B"), TargetDesc.ID, TEXT("B")))
287 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("B"), TargetDesc.ID, TEXT("C")))
288 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("B"), TargetDesc.ID, TEXT("ArrayA[1]")))
289 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("B"), TargetDesc.ID, TEXT("ArrayB[1]")))
290 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("B"), TargetDesc.ID, TEXT("ArrayC[1]")))
291 Если (!CompileBatch(PropertyBindings, CopyBatchIndex3))
293   Возвращает false
297 Объявляет — int32 CopyBatchIndex4 = INDEX_NONE;
299 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
300 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB[2]"), TargetDesc.ID, TEXT("A")))
301 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB[2]"), TargetDesc.ID, TEXT("B")))
302 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB[2]"), TargetDesc.ID, TEXT("C")))
303 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB[2]"), TargetDesc.ID, TEXT("ArrayA[1]")))
304 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB[2]"), TargetDesc.ID, TEXT("ArrayB[1]")))
305 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB[2]"), TargetDesc.ID, TEXT("ArrayC[1]")))
306 Если (!CompileBatch(PropertyBindings, CopyBatchIndex4))
308   Возвращает false
312 Объявляет — int32 CopyBatchIndex5 = INDEX_NONE;
314 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
315 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("C"), TargetDesc.ID, TEXT("A")))
316 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("C"), TargetDesc.ID, TEXT("B")))
317 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("C"), TargetDesc.ID, TEXT("C")))
318 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("C"), TargetDesc.ID, TEXT("ArrayA[1]")))
319 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("C"), TargetDesc.ID, TEXT("ArrayB[1]")))
320 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("C"), TargetDesc.ID, TEXT("ArrayC[1]")))
321 Если (!CompileBatch(PropertyBindings, CopyBatchIndex5))
323   Возвращает false
327 Объявляет — int32 CopyBatchIndex6 = INDEX_NONE;
329 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
330 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC[2]"), TargetDesc.ID, TEXT("A")))
331 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC[2]"), TargetDesc.ID, TEXT("B")))
332 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC[2]"), TargetDesc.ID, TEXT("C")))
333 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC[2]"), TargetDesc.ID, TEXT("ArrayA[1]")))
334 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC[2]"), TargetDesc.ID, TEXT("ArrayB[1]")))
335 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC[2]"), TargetDesc.ID, TEXT("ArrayC[1]")))
336 Если (!CompileBatch(PropertyBindings, CopyBatchIndex6))
338   Возвращает false
342 Объявляет — int32 CopyBatchIndex9 = INDEX_NONE;
344 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
345 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA"), TargetDesc.ID, TEXT("ArrayA")))
346 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA"), TargetDesc.ID, TEXT("ArrayB")))
347 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayA"), TargetDesc.ID, TEXT("ArrayC")))
348 Если (!CompileBatch(PropertyBindings, CopyBatchIndex9))
350   Возвращает false
354 Объявляет — int32 CopyBatchIndex10 = INDEX_NONE;
356 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
357 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB"), TargetDesc.ID, TEXT("ArrayA")))
358 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB"), TargetDesc.ID, TEXT("ArrayB")))
359 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayB"), TargetDesc.ID, TEXT("ArrayC")))
360 Если (!CompileBatch(PropertyBindings, CopyBatchIndex10))
362   Возвращает false
366 Объявляет — int32 CopyBatchIndex11 = INDEX_NONE;
368 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
369 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC"), TargetDesc.ID, TEXT("ArrayA")))
370 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC"), TargetDesc.ID, TEXT("ArrayB")))
371 Вызывает PropertyBindings.Add(MakeBinding(SourceADesc.ID, TEXT("ArrayC"), TargetDesc.ID, TEXT("ArrayC")))
372 Если (!CompileBatch(PropertyBindings, CopyBatchIndex11))
374   Возвращает false
377 Вызывает BindingCompiler.Finalize()
379 Объявляет — const bool bResolveResult = Bindings.ResolvePaths();
380 Вызывает AITEST_TRUE(TEXT("ResolvePaths should succeed"), bResolveResult)
382 Объявляет — FStateTreeTest_PropertyStructObjectPtr SourceA;
383 Записывает в SourceA.A значение TBaseStructure<FVector>::Get()
384 Записывает в SourceA.B значение TBaseStructure<FRotator>::Get()
385 Записывает в SourceA.C значение TBaseStructure<FMatrix>::Get()
386 Объявляет — constexpr int32 NumberOfElements = 4;
387 Вызывает SourceA.ArrayA.SetNum(NumberOfElements, EAllowShrinking::No)
388 Вызывает SourceA.ArrayB.SetNum(NumberOfElements, EAllowShrinking::No)
389 Вызывает SourceA.ArrayC.SetNum(NumberOfElements, EAllowShrinking::No)
391 Записывает в SourceA.ArrayA[2] значение TBaseStructure<FVector>::Get()
392 Записывает в SourceA.ArrayB[2] значение TBaseStructure<FRotator>::Get()
393 Записывает в SourceA.ArrayC[2] значение TBaseStructure<FMatrix>::Get()
395 Объявляет — FStateTreeTest_PropertyStruct SourceB;
397 Объявляет — FStateTreeTest_PropertyStructObjectPtr Target;
398 Вызывает Target.ArrayA.SetNum(2, EAllowShrinking::No)
399 Вызывает Target.ArrayB.SetNum(2, EAllowShrinking::No)
400 Вызывает Target.ArrayC.SetNum(2, EAllowShrinking::No)
402 Объявляет — auto ResetTargetData = [&Target]() { Target.A = nullptr; Target.B = nullptr; Target.C = nullptr; for (int32 Index = 0; Index < Target.ArrayA.Num(); ++Index) { Target.ArrayA[Index] = nullptr; Target.ArrayB[Index] = nullptr; Target.ArrayC[Index] = nullptr; } return true; };
415 Вызывает ResetTargetData()
417 Объявляет — auto TestCopy = [this, &Target](UObject* Object, const FStringView SourceStr) { AITEST_EQUAL(FString::Printf(TEXT("Expect A to be copied from %s"), SourceStr.GetData()), Target.A.Get(), Object); AITEST_EQUAL(FString::Printf(TEXT("Expect B to be copied from %s"), SourceStr.GetData()), Target.B.Get(), Object); AITEST_EQUAL(FString::Printf(TEXT("Expect C to be copied from %s"), SourceStr.GetData()), Target.C.Get(), Object); AITEST_EQUAL(FString::Printf(TEXT("Expect A[] to be copied from %s"), SourceStr.GetData()), Target.ArrayA[1].Get(), Object); AITEST_EQUAL(FString::Printf(TEXT("Expect B[] to be copied from %s"), SourceStr.GetData()), Target.ArrayB[1].Get(), Object); AITEST_EQUAL(FString::Printf(TEXT("Expect C[] to be copied from %s"), SourceStr.GetData()), Target.ArrayC[1].Get(), Object); return true; };
428 Вызывает AITEST_TRUE(TEXT("SourceAIndex should be less than max number of source structs."), SourceAIndex < Bindings.GetNumBindableStructDescriptors())
430 Объявляет — TArray<FStateTreeDataView> SourceViews;
431 Вызывает SourceViews.SetNum(Bindings.GetNumBindableStructDescriptors())
432 Записывает в SourceViews[SourceAIndex] значение FStateTreeDataView(FStructView::Make(SourceA))
433 Объявляет — FPropertyBindingDataView TargetView(FStructView::Make(Target));
435 Объявляет — auto CopyAndTestBatch = [this, &ResetTargetData, &TestCopy, &Bindings, &SourceViews, &TargetView](int32 CopyBatchIndex, UObject* Object, FStringView SourceStr) { ResetTargetData(); bool bCopyResult = true; for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FPropertyBindingIndex16(CopyBatchIndex))) { bCopyResult &= Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], TargetView); } AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResult); return TestCopy(Object, SourceStr); };
447 Если (!CopyAndTestBatch(CopyBatchIndex1, SourceA.A.Get(), TEXT("SourceA.A")))
449   Возвращает false
451 Если (!CopyAndTestBatch(CopyBatchIndex2, SourceA.A.Get(), TEXT("SourceA.ArrayA")))
453   Возвращает false
455 Если (!CopyAndTestBatch(CopyBatchIndex3, SourceA.B.Get(), TEXT("SourceA.B")))
457   Возвращает false
459 Если (!CopyAndTestBatch(CopyBatchIndex4, SourceA.B.Get(), TEXT("SourceA.ArrayB")))
461   Возвращает false
463 Если (!CopyAndTestBatch(CopyBatchIndex5, SourceA.C.Get(), TEXT("SourceA.C")))
465   Возвращает false
467 Если (!CopyAndTestBatch(CopyBatchIndex6, SourceA.C.Get(), TEXT("SourceA.ArrayC")))
469   Возвращает false
473 Цикл — for (int32 Index = 0; Index < NumberOfElements; ++Index)
475   Записывает в SourceA.ArrayA[Index] значение TBaseStructure<FVector>::Get()
476   Записывает в SourceA.ArrayB[Index] значение TBaseStructure<FRotator>::Get()
477   Записывает в SourceA.ArrayC[Index] значение TBaseStructure<FMatrix>::Get()
480 Объявляет — auto TestCopyArray = [this, &Target, NumberOfElements](UObject* Object, const FStringView SourceStr) { for (int32 Index = 0; Index < NumberOfElements; ++Index) { AITEST_EQUAL(FString::Printf(TEXT("Expect A[] to be copied from %s"), SourceStr.GetData()), Target.ArrayA[Index].Get(), Object); AITEST_EQUAL(FString::Printf(TEXT("Expect B[] to be copied from %s"), SourceStr.GetData()), Target.ArrayB[Index].Get(), Object); AITEST_EQUAL(FString::Printf(TEXT("Expect C[] to be copied from %s"), SourceStr.GetData()), Target.ArrayC[Index].Get(), Object); } return true; };
491 Объявляет — auto CopyAndTestBatchArray = [this, &ResetTargetData, &TestCopyArray, &Bindings, &SourceViews, &TargetView](int32 CopyBatchIndex, UObject* Object, FStringView SourceStr) { ResetTargetData(); bool bCopyResult = true; for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FPropertyBindingIndex16(CopyBatchIndex))) { bCopyResult &= Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], TargetView); } AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResult); return TestCopyArray(Object, SourceStr); };
502 Если (!CopyAndTestBatchArray(CopyBatchIndex9, SourceA.A.Get(), TEXT("SourceA.ArrayA")))
504   Возвращает false
506 Если (!CopyAndTestBatchArray(CopyBatchIndex10, SourceA.B.Get(), TEXT("SourceA.ArrayB")))
508   Возвращает false
510 Если (!CopyAndTestBatchArray(CopyBatchIndex11, SourceA.C.Get(), TEXT("SourceA.ArrayC")))
512   Возвращает false
515 Возвращает true
```

<a id="sym-753930"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0102

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 243 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0102(TArrayView<FStateTreePropertyPathBinding> PropertyBindings, int32& CopyBatchIndex)
```

Лямбда AST · строки 243–249

```
242 Захват лямбды — [this, &BindingCompiler , &TargetDesc]
244 Записывает в CopyBatchIndex значение INDEX_NONE
245 Объявляет — const bool bCompileBatchResult = BindingCompiler.CompileBatch(TargetDesc, PropertyBindings, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, CopyBatchIndex);
246 Вызывает AITEST_TRUE(TEXT("CompileBatch should succeed"), bCompileBatchResult)
247 Вызывает AITEST_NOT_EQUAL(TEXT("CopyBatchIndex should not be INDEX_NONE"), CopyBatchIndex, (int32)INDEX_NONE)
248 Возвращает true
```

<a id="sym-753931"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0202

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 403 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0202()
```

Лямбда AST · строки 403–414

```
402 Захват лямбды — [&Target]
404 Записывает в Target.A значение nullptr
405 Записывает в Target.B значение nullptr
406 Записывает в Target.C значение nullptr
407 Цикл — for (int32 Index = 0; Index < Target.ArrayA.Num(); ++Index)
409   Записывает в Target.ArrayA[Index] значение nullptr
410   Записывает в Target.ArrayB[Index] значение nullptr
411   Записывает в Target.ArrayC[Index] значение nullptr
413 Возвращает true
```

<a id="sym-753932"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0302

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 418 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0302(UObject* Object, const FStringView SourceStr)
```

Лямбда AST · строки 418–426

```
417 Захват лямбды — [this, &Target]
419 Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect A to be copied from %s"), SourceStr.GetData()), Target.A.Get(), Object)
420 Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect B to be copied from %s"), SourceStr.GetData()), Target.B.Get(), Object)
421 Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect C to be copied from %s"), SourceStr.GetData()), Target.C.Get(), Object)
422 Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect A[] to be copied from %s"), SourceStr.GetData()), Target.ArrayA[1].Get(), Object)
423 Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect B[] to be copied from %s"), SourceStr.GetData()), Target.ArrayB[1].Get(), Object)
424 Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect C[] to be copied from %s"), SourceStr.GetData()), Target.ArrayC[1].Get(), Object)
425 Возвращает true
```

<a id="sym-753933"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0402

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 436 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0402(int32 CopyBatchIndex, UObject* Object, FStringView SourceStr)
```

Лямбда AST · строки 436–445

```
435 Захват лямбды — [this, &ResetTargetData, &TestCopy, &Bindings, &SourceViews, &TargetView]
437 Вызывает ResetTargetData()
438 Объявляет — bool bCopyResult = true;
439 Перебор — for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FPropertyBindingIndex16(CopyBatchIndex)))
441   Обновляет bCopyResult операцией &= с Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], TargetView)
443 Вызывает AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResult)
444 Возвращает TestCopy(Object, SourceStr)
```

<a id="sym-753934"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0502

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 481 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0502(UObject* Object, const FStringView SourceStr)
```

Лямбда AST · строки 481–489

```
480 Захват лямбды — [this, &Target, NumberOfElements]
482 Цикл — for (int32 Index = 0; Index < NumberOfElements; ++Index)
484   Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect A[] to be copied from %s"), SourceStr.GetData()), Target.ArrayA[Index].Get(), Object)
485   Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect B[] to be copied from %s"), SourceStr.GetData()), Target.ArrayB[Index].Get(), Object)
486   Вызывает AITEST_EQUAL(FString::Printf(TEXT("Expect C[] to be copied from %s"), SourceStr.GetData()), Target.ArrayC[Index].Get(), Object)
488 Возвращает true
```

<a id="sym-753935"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0602

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 492 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingsCompiler_WithObjectPtr::InstantTest::__anonc980efba0602(int32 CopyBatchIndex, UObject* Object, FStringView SourceStr)
```

Лямбда AST · строки 492–501

```
491 Захват лямбды — [this, &ResetTargetData, &TestCopyArray, &Bindings, &SourceViews, &TargetView]
493 Вызывает ResetTargetData()
494 Объявляет — bool bCopyResult = true;
495 Перебор — for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FPropertyBindingIndex16(CopyBatchIndex)))
497   Обновляет bCopyResult операцией &= с Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], TargetView)
499 Вызывает AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResult)
500 Возвращает TestCopyArray(Object, SourceStr)
```

<a id="sym-753936"></a>

## UE::StateTree::Tests::FStateTreeTest_PropertyFunctions::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 522 · function

```
bool UE::StateTree::Tests::FStateTreeTest_PropertyFunctions::InstantTest()
```

AST · строки 522–593

```
524 Объявляет — UStateTree& StateTree = NewStateTree();
525 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
526 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
527 Объявляет — FPropertyBindingPathSegment PathSegmentToFuncResult = FPropertyBindingPathSegment(TEXT("Result"));
531 Объявляет — TStateTreeEditorNode<FStateTreeCompareIntCondition>& EnterCond = Root.AddEnterCondition<FStateTreeCompareIntCondition>(UE::StateTree::EComparisonOperator::Equal);
532 Записывает в EnterCond.GetInstanceData().Right значение 1
533 Вызывает EditorData.AddPropertyBinding(CastChecked<UScriptStruct>(FTestPropertyFunction::StaticStruct()), {PathSegmentToFuncResult}, FPropertyBindingPath(EnterCond.ID, TEXT("Left")))
537 Объявляет — auto& TaskA = Root.AddTask<FTestTask_PrintAndResetValue>(FName(TEXT("TaskA")));
538 Объявляет — constexpr int32 TaskAPropertyFunctionsAmount = 10;
540 Вызывает EditorData.AddPropertyBinding(CastChecked<UScriptStruct>(FTestPropertyFunction::StaticStruct()), {PathSegmentToFuncResult}, FPropertyBindingPath(TaskA.ID, TEXT("Value")))
542 Цикл — for (int32 i = 0; i < TaskAPropertyFunctionsAmount - 1; ++i)
544   Объявляет — const FStateTreePropertyPathBinding& LastBinding = EditorData.GetPropertyEditorBindings()->GetBindings().Last();
545   Объявляет — const FGuid LastBindingPropertyFuncID = LastBinding.GetPropertyFunctionNode().Get<const FStateTreeEditorNode>().ID;
546   Вызывает EditorData.AddPropertyBinding(CastChecked<UScriptStruct>(FTestPropertyFunction::StaticStruct()), {PathSegmentToFuncResult}, FPropertyBindingPath(LastBindingPropertyFuncID, TEXT("Input")))
551 Объявляет — auto& TaskB = Root.AddTask<FTestTask_PrintAndResetValue>(FName(TEXT("TaskB")));
552 Объявляет — constexpr int32 ParameterPropertyFunctionsAmount = 5;
554 Вызывает Root.Parameters.Parameters.AddProperty(FName(TEXT("Int")), EPropertyBagPropertyType::Int32)
555 Объявляет — const FPropertyBindingPath PathToProperty = FPropertyBindingPath(Root.Parameters.ID, TEXT("Int"));
556 Вызывает EditorData.AddPropertyBinding(PathToProperty, FPropertyBindingPath(TaskB.ID, TEXT("Value")))
557 Вызывает EditorData.AddPropertyBinding(CastChecked<UScriptStruct>(FTestPropertyFunction::StaticStruct()), {PathSegmentToFuncResult}, PathToProperty)
559 Цикл — for (int32 i = 0; i < ParameterPropertyFunctionsAmount - 1; ++i)
561   Объявляет — const FStateTreePropertyPathBinding& LastBinding = EditorData.GetPropertyEditorBindings()->GetBindings().Last();
562   Объявляет — const FGuid LastBindingPropertyFuncID = LastBinding.GetPropertyFunctionNode().Get<const FStateTreeEditorNode>().ID;
563   Вызывает EditorData.AddPropertyBinding(CastChecked<UScriptStruct>(FTestPropertyFunction::StaticStruct()), {PathSegmentToFuncResult}, FPropertyBindingPath(LastBindingPropertyFuncID, TEXT("Input")))
567 Объявляет — FStateTreeCompilerLog Log;
568 Объявляет — FStateTreeCompiler Compiler(Log);
569 Объявляет — const bool bResult = Compiler.Compile(StateTree);
570 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
572 Объявляет — FStateTreeInstanceData InstanceData;
573 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
574 Объявляет — const bool bInitSucceeded = Exec.IsValid();
575 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
577 Вызывает Exec.Start()
578 Вызывает AITEST_TRUE(*FString::Printf(TEXT("StateTree TaskA should enter state with value %d"), TaskAPropertyFunctionsAmount), Exec.Expect(TaskA.GetName(), *FString::Printf(TEXT("EnterState%d"), TaskAPropertyFunctionsAmount)))
579 Вызывает AITEST_TRUE(*FString::Printf(TEXT("StateTree TaskB should enter state with value %d"), ParameterPropertyFunctionsAmount), Exec.Expect(TaskB.GetName(), *FString::Printf(TEXT("EnterState%d"), ParameterPropertyFunctionsAmount)))
580 Вызывает Exec.LogClear()
582 Вызывает Exec.Tick(0.1f)
583 Вызывает AITEST_TRUE(*FString::Printf(TEXT("StateTree TaskA should tick with value %d"), TaskAPropertyFunctionsAmount), Exec.Expect(TaskA.GetName(), *FString::Printf(TEXT("Tick%d"), TaskAPropertyFunctionsAmount)))
584 Вызывает AITEST_TRUE(*FString::Printf(TEXT("StateTree TaskB should tick with value %d"), ParameterPropertyFunctionsAmount), Exec.Expect(TaskB.GetName(), *FString::Printf(TEXT("Tick%d"), ParameterPropertyFunctionsAmount)))
585 Вызывает Exec.LogClear()
587 Вызывает Exec.Stop(EStateTreeRunStatus::Stopped)
588 Вызывает AITEST_TRUE(*FString::Printf(TEXT("StateTree TaskA should exit state with value %d"), TaskAPropertyFunctionsAmount), Exec.Expect(TaskA.GetName(), *FString::Printf(TEXT("ExitState%d"), TaskAPropertyFunctionsAmount)))
589 Вызывает AITEST_TRUE(*FString::Printf(TEXT("StateTree TaskB should exit state with value %d"), ParameterPropertyFunctionsAmount), Exec.Expect(TaskB.GetName(), *FString::Printf(TEXT("ExitState%d"), ParameterPropertyFunctionsAmount)))
590 Вызывает Exec.LogClear()
592 Возвращает true
```

<a id="sym-753937"></a>

## UE::StateTree::Tests::FStateTreeTest_CopyObjects::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 599 · function

```
bool UE::StateTree::Tests::FStateTreeTest_CopyObjects::InstantTest()
```

AST · строки 599–723

```
601 Объявляет — FStateTreeCompilerLog Log;
602 Объявляет — FStateTreePropertyBindings Bindings;
603 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
605 Объявляет — const bool bInitResult = BindingCompiler.Init(Bindings, Log);
606 Вызывает AITEST_TRUE(TEXT("Expect init to succeed"), bInitResult)
608 Объявляет — FStateTreeBindableStructDesc SourceDesc;
609 Записывает в SourceDesc.Name значение FName(TEXT("Source"))
610 Записывает в SourceDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyCopyObjects>::Get()
611 Записывает в SourceDesc.DataSource значение EStateTreeBindableStructSource::Parameter
612 Записывает в SourceDesc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, 0)
613 Записывает в SourceDesc.ID значение FGuid::NewGuid()
615 Объявляет — FStateTreeBindableStructDesc TargetADesc;
616 Записывает в TargetADesc.Name значение FName(TEXT("TargetA"))
617 Записывает в TargetADesc.Struct значение TBaseStructure<FStateTreeTest_PropertyCopyObjects>::Get()
618 Записывает в TargetADesc.DataSource значение EStateTreeBindableStructSource::Parameter
619 Записывает в TargetADesc.ID значение FGuid::NewGuid()
621 Объявляет — FStateTreeBindableStructDesc TargetBDesc;
622 Записывает в TargetBDesc.Name значение FName(TEXT("TargetB"))
623 Записывает в TargetBDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyCopyObjects>::Get()
624 Записывает в TargetBDesc.DataSource значение EStateTreeBindableStructSource::Parameter
625 Записывает в TargetBDesc.ID значение FGuid::NewGuid()
627 Объявляет — const int32 SourceIndex = BindingCompiler.AddSourceStruct(SourceDesc);
629 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
631 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("Object"), TargetADesc.ID, TEXT("Object")))
632 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("SoftObject"), TargetADesc.ID, TEXT("SoftObject")))
633 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("Class"), TargetADesc.ID, TEXT("Class")))
634 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("SoftClass"), TargetADesc.ID, TEXT("SoftClass")))
637 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("SoftObject"), TargetBDesc.ID, TEXT("Object")))
638 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("Object"), TargetBDesc.ID, TEXT("SoftObject")))
639 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("SoftClass"), TargetBDesc.ID, TEXT("Class")))
640 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("Class"), TargetBDesc.ID, TEXT("SoftClass")))
642 Объявляет — int32 TargetACopyBatchIndex = INDEX_NONE;
643 Объявляет — const bool bCompileBatchResultA = BindingCompiler.CompileBatch(TargetADesc, PropertyBindings, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, TargetACopyBatchIndex);
644 Вызывает AITEST_TRUE(TEXT("CompileBatchResultA should succeed"), bCompileBatchResultA)
645 Вызывает AITEST_NOT_EQUAL(TEXT("TargetACopyBatchIndex should not be INDEX_NONE"), TargetACopyBatchIndex, (int32)INDEX_NONE)
647 Объявляет — int32 TargetBCopyBatchIndex = INDEX_NONE;
648 Объявляет — const bool bCompileBatchResultB = BindingCompiler.CompileBatch(TargetBDesc, PropertyBindings, FStateTreeIndex16::Invalid, FStateTreeIndex16::Invalid, TargetBCopyBatchIndex);
649 Вызывает AITEST_TRUE(TEXT("CompileBatchResultB should succeed"), bCompileBatchResultB)
650 Вызывает AITEST_NOT_EQUAL(TEXT("TargetBCopyBatchIndex should not be INDEX_NONE"), TargetBCopyBatchIndex, (int32)INDEX_NONE)
652 Вызывает BindingCompiler.Finalize()
654 Объявляет — const bool bResolveResult = Bindings.ResolvePaths();
655 Вызывает AITEST_TRUE(TEXT("ResolvePaths should succeed"), bResolveResult)
657 Объявляет — UStateTreeTest_PropertyObject* ObjectA = NewObject<UStateTreeTest_PropertyObject>();
658 Объявляет — UStateTreeTest_PropertyObject2* ObjectB = NewObject<UStateTreeTest_PropertyObject2>();
660 Объявляет — FStateTreeTest_PropertyCopyObjects Source;
661 Записывает в Source.Object значение ObjectA
662 Записывает в Source.SoftObject значение ObjectB
663 Записывает в Source.Class значение UStateTreeTest_PropertyObject::StaticClass()
664 Записывает в Source.SoftClass значение UStateTreeTest_PropertyObject::StaticClass()
666 Вызывает AITEST_TRUE(TEXT("SourceIndex should be less than max number of source structs."), SourceIndex < Bindings.GetNumBindableStructDescriptors())
668 Объявляет — TArray<FStateTreeDataView> SourceViews;
669 Вызывает SourceViews.SetNum(Bindings.GetNumBindableStructDescriptors())
670 Записывает в SourceViews[SourceIndex] значение FStateTreeDataView(FStructView::Make(Source))
672 Объявляет — FStateTreeTest_PropertyCopyObjects TargetA;
673 Объявляет — bool bCopyResultA = true;
674 Перебор — for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FStateTreeIndex16(TargetACopyBatchIndex)))
676   Обновляет bCopyResultA операцией &= с Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], FStructView::Make(TargetA))
678 Вызывает AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResultA)
680 Вызывает AITEST_TRUE(TEXT("Expect TargetA.Object == Source.Object"), TargetA.Object == Source.Object)
681 Вызывает AITEST_TRUE(TEXT("Expect TargetA.SoftObject == Source.SoftObject"), TargetA.SoftObject == Source.SoftObject)
682 Вызывает AITEST_TRUE(TEXT("Expect TargetA.Class == Source.Class"), TargetA.Class == Source.Class)
683 Вызывает AITEST_TRUE(TEXT("Expect TargetA.SoftClass == Source.SoftClass"), TargetA.SoftClass == Source.SoftClass)
686 Записывает в TargetA.Object значение nullptr
688 Объявляет — FStateTreeTest_PropertyCopyObjects TargetB;
689 Объявляет — bool bCopyResultB = true;
690 Перебор — for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FStateTreeIndex16(TargetBCopyBatchIndex)))
692   Обновляет bCopyResultB операцией &= с Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], FStructView::Make(TargetB))
694 Вызывает AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResultB)
696 Вызывает AITEST_TRUE(TEXT("Expect TargetB.Object == Source.SoftObject"), TSoftObjectPtr<UObject>(TargetB.Object) == Source.SoftObject)
697 Вызывает AITEST_TRUE(TEXT("Expect TargetB.SoftObject == Source.Object"), TargetB.SoftObject == TSoftObjectPtr<UObject>(Source.Object))
698 Вызывает AITEST_TRUE(TEXT("Expect TargetB.Class == Source.SoftClass"), TSoftClassPtr<UObject>(TargetB.Class) == Source.SoftClass)
699 Вызывает AITEST_TRUE(TEXT("Expect TargetB.SoftClass == Source.Class"), TargetB.SoftClass == TSoftClassPtr<UObject>(Source.Class))
701 Вызывает AITEST_TRUE(TEXT("Expect TargetA.Object == nullptr after copy of TargetB"), TargetA.Object == nullptr)
704 Записывает в ObjectA значение nullptr
705 Записывает в ObjectB значение nullptr
706 Записывает в Source.Object значение nullptr
709 Вызывает TryCollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
711 Объявляет — FStateTreeTest_PropertyCopyObjects TargetC;
712 Объявляет — bool bCopyResultC = true;
713 Перебор — for (const FPropertyBindingCopyInfo& Copy : Bindings.Super::GetBatchCopies(FStateTreeIndex16(TargetACopyBatchIndex)))
715   Обновляет bCopyResultB операцией &= с Bindings.Super::CopyProperty(Copy, SourceViews[Copy.SourceDataHandle.Get<FStateTreeDataHandle>().GetIndex()], FStructView::Make(TargetC))
719 Вызывает AITEST_TRUE(TEXT("CopyTo should succeed"), bCopyResultC)
720 Вызывает AITEST_TRUE(TEXT("Expect TargetC.SoftObject == Source.SoftObject after GC"), TargetC.SoftObject == Source.SoftObject)
722 Возвращает true
```

<a id="sym-753938"></a>

## UE::StateTree::Tests::FStateTreeTest_References::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 729 · function

```
bool UE::StateTree::Tests::FStateTreeTest_References::InstantTest()
```

AST · строки 729–800

```
731 Объявляет — FStateTreeCompilerLog Log;
732 Объявляет — FStateTreePropertyBindings Bindings;
733 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
735 Объявляет — const bool bInitResult = BindingCompiler.Init(Bindings, Log);
736 Вызывает AITEST_TRUE(TEXT("Expect init to succeed"), bInitResult)
738 Объявляет — FStateTreeBindableStructDesc SourceDesc;
739 Записывает в SourceDesc.Name значение FName(TEXT("Source"))
740 Записывает в SourceDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyRefSourceStruct>::Get()
741 Записывает в SourceDesc.DataSource значение EStateTreeBindableStructSource::Parameter
742 Записывает в SourceDesc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, 0)
743 Записывает в SourceDesc.ID значение FGuid::NewGuid()
744 Вызывает BindingCompiler.AddSourceStruct(SourceDesc)
746 Объявляет — FStateTreeBindableStructDesc TargetDesc;
747 Записывает в TargetDesc.Name значение FName(TEXT("Target"))
748 Записывает в TargetDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyRefTargetStruct>::Get()
749 Записывает в TargetDesc.DataSource значение EStateTreeBindableStructSource::Parameter
750 Записывает в TargetDesc.ID значение FGuid::NewGuid()
752 Объявляет — TArray<FStateTreePropertyPathBinding> PropertyBindings;
753 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("Item"), TargetDesc.ID, TEXT("RefToStruct")))
754 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("Item.A"), TargetDesc.ID, TEXT("RefToInt")))
755 Вызывает PropertyBindings.Add(MakeBinding(SourceDesc.ID, TEXT("Array"), TargetDesc.ID, TEXT("RefToStructArray")))
757 Объявляет — FStateTreeTest_PropertyRefSourceStruct Source;
758 Объявляет — FStateTreeDataView SourceView = FStateTreeDataView(FStructView::Make(Source));
760 Объявляет — FStateTreeTest_PropertyRefTargetStruct Target;
761 Объявляет — FStateTreeDataView TargetView(FStructView::Make(Target));
763 Объявляет — TMap<FGuid, const FStateTreeDataView> IDToStructValue;
764 Вызывает IDToStructValue.Emplace(SourceDesc.ID, SourceView)
765 Вызывает IDToStructValue.Emplace(TargetDesc.ID, TargetView)
767 Объявляет — const bool bCompileReferencesResult = BindingCompiler.CompileReferences(TargetDesc, PropertyBindings, TargetView, IDToStructValue);
768 Вызывает AITEST_TRUE(TEXT("CompileReferences should succeed"), bCompileReferencesResult)
770 Вызывает BindingCompiler.Finalize()
772 Объявляет — const bool bResolveResult = Bindings.ResolvePaths();
773 Вызывает AITEST_TRUE(TEXT("ResolvePaths should succeed"), bResolveResult)
776 Объявляет — const FStateTreePropertyAccess* PropertyAccess = Bindings.GetPropertyAccess(Target.RefToStruct);
777 Вызывает AITEST_NOT_NULL(TEXT("GetPropertyAccess should succeed"), PropertyAccess)
779 Объявляет — FStateTreeTest_PropertyStruct* Reference = Bindings.GetMutablePropertyPtr<FStateTreeTest_PropertyStruct>(SourceView, *PropertyAccess);
780 Вызывает AITEST_EQUAL(TEXT("Expect RefToStruct to point to SourceA.Item"), Reference, &Source.Item)
784 Объявляет — const FStateTreePropertyAccess* PropertyAccess = Bindings.GetPropertyAccess(Target.RefToInt);
785 Вызывает AITEST_NOT_NULL(TEXT("GetPropertyAccess should succeed"), PropertyAccess)
787 Объявляет — int32* Reference = Bindings.GetMutablePropertyPtr<int32>(SourceView, *PropertyAccess);
788 Вызывает AITEST_EQUAL(TEXT("Expect RefToInt to point to SourceA.Item.A"), Reference, &Source.Item)
792 Объявляет — const FStateTreePropertyAccess* PropertyAccess = Bindings.GetPropertyAccess(Target.RefToStructArray);
793 Вызывает AITEST_NOT_NULL(TEXT("GetPropertyAccess should succeed"), PropertyAccess)
795 Объявляет — TArray<FStateTreeTest_PropertyStruct>* Reference = Bindings.GetMutablePropertyPtr<TArray<FStateTreeTest_PropertyStruct>>(SourceView, *PropertyAccess);
796 Вызывает AITEST_EQUAL(TEXT("Expect RefToStructArray to point to SourceA.Array"), Reference, &Source.Array)
799 Возвращает true
```

<a id="sym-753939"></a>

## UE::StateTree::Tests::FStateTreeTest_ReferencesConstness::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 806 · function

```
bool UE::StateTree::Tests::FStateTreeTest_ReferencesConstness::InstantTest()
```

AST · строки 806–878

```
808 Объявляет — FStateTreeCompilerLog Log;
809 Объявляет — FStateTreePropertyBindings Bindings;
810 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
812 Объявляет — const bool bInitResult = BindingCompiler.Init(Bindings, Log);
813 Вызывает AITEST_TRUE(TEXT("Expect init to succeed"), bInitResult)
815 Объявляет — FStateTreeBindableStructDesc SourceAsTaskDesc;
816 Записывает в SourceAsTaskDesc.Name значение FName(TEXT("SourceTask"))
817 Записывает в SourceAsTaskDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyRefSourceStruct>::Get()
818 Записывает в SourceAsTaskDesc.DataSource значение EStateTreeBindableStructSource::Task
819 Записывает в SourceAsTaskDesc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, 0)
820 Записывает в SourceAsTaskDesc.ID значение FGuid::NewGuid()
821 Вызывает BindingCompiler.AddSourceStruct(SourceAsTaskDesc)
823 Объявляет — FStateTreeBindableStructDesc SourceAsContextDesc;
824 Записывает в SourceAsContextDesc.Name значение FName(TEXT("SourceContext"))
825 Записывает в SourceAsContextDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyRefSourceStruct>::Get()
826 Записывает в SourceAsContextDesc.DataSource значение EStateTreeBindableStructSource::Context
827 Записывает в SourceAsContextDesc.DataHandle значение FStateTreeDataHandle(EStateTreeDataSourceType::ContextData, 0)
828 Записывает в SourceAsContextDesc.ID значение FGuid::NewGuid()
829 Вызывает BindingCompiler.AddSourceStruct(SourceAsContextDesc)
831 Объявляет — FStateTreeBindableStructDesc TargetDesc;
832 Записывает в TargetDesc.Name значение FName(TEXT("Target"))
833 Записывает в TargetDesc.Struct значение TBaseStructure<FStateTreeTest_PropertyRefTargetStruct>::Get()
834 Записывает в TargetDesc.DataSource значение EStateTreeBindableStructSource::Parameter
835 Записывает в TargetDesc.ID значение FGuid::NewGuid()
837 Объявляет — FStateTreePropertyPathBinding TaskPropertyBinding = MakeBinding(SourceAsTaskDesc.ID, TEXT("Item"), TargetDesc.ID, TEXT("RefToStruct"));
838 Объявляет — FStateTreePropertyPathBinding TaskOutputPropertyBinding = MakeBinding(SourceAsTaskDesc.ID, TEXT("OutputItem"), TargetDesc.ID, TEXT("RefToStruct"));
840 Объявляет — FStateTreePropertyPathBinding ContextPropertyBinding = MakeBinding(SourceAsTaskDesc.ID, TEXT("Item"), TargetDesc.ID, TEXT("RefToStruct"));
841 Объявляет — FStateTreePropertyPathBinding ContextOutputPropertyBinding = MakeBinding(SourceAsTaskDesc.ID, TEXT("Item"), TargetDesc.ID, TEXT("RefToStruct"));
843 Объявляет — FStateTreeTest_PropertyRefSourceStruct SourceAsTask;
844 Объявляет — FStateTreeDataView SourceAsTaskView(FStructView::Make(SourceAsTask));
846 Объявляет — FStateTreeTest_PropertyRefSourceStruct SourceAsContext;
847 Объявляет — FStateTreeDataView SourceAsContextView(FStructView::Make(SourceAsContext));
849 Объявляет — FStateTreeTest_PropertyRefTargetStruct Target;
850 Объявляет — FStateTreeDataView TargetView(FStructView::Make(Target));
852 Объявляет — TMap<FGuid, const FStateTreeDataView> IDToStructValue;
853 Вызывает IDToStructValue.Emplace(SourceAsTaskDesc.ID, SourceAsTaskView)
854 Вызывает IDToStructValue.Emplace(SourceAsContextDesc.ID, SourceAsContextView)
855 Вызывает IDToStructValue.Emplace(TargetDesc.ID, TargetView)
858 Объявляет — const bool bCompileReferenceResult = BindingCompiler.CompileReferences(TargetDesc, { TaskPropertyBinding }, TargetView, IDToStructValue);
859 Вызывает AITEST_FALSE(TEXT("CompileReferences should fail"), bCompileReferenceResult)
863 Объявляет — const bool bCompileReferenceResult = BindingCompiler.CompileReferences(TargetDesc, { TaskOutputPropertyBinding }, TargetView, IDToStructValue);
864 Вызывает AITEST_TRUE(TEXT("CompileReferences should succeed"), bCompileReferenceResult)
868 Объявляет — const bool bCompileReferenceResult = BindingCompiler.CompileReferences(TargetDesc, { ContextPropertyBinding }, TargetView, IDToStructValue);
869 Вызывает AITEST_FALSE(TEXT("CompileReferences should fail"), bCompileReferenceResult)
873 Объявляет — const bool bCompileReferenceResult = BindingCompiler.CompileReferences(TargetDesc, { ContextOutputPropertyBinding }, TargetView, IDToStructValue);
874 Вызывает AITEST_FALSE(TEXT("CompileReferences should fail"), bCompileReferenceResult)
877 Возвращает true
```

<a id="sym-753940"></a>

## UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 884 · function

```
bool UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest()
```

AST · строки 884–973

```
890 Объявляет — UStateTree& StateTree = NewStateTree();
891 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
893 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
894 Объявляет — UStateTreeState& State1 = Root.AddChildState(FName(TEXT("State1")));
895 Объявляет — UStateTreeState& State2 = State1.AddChildState(FName(TEXT("State2")));
897 Объявляет — TStateTreeEditorNode<FTestTask_IntegersOutput>& RootTaskNode = Root.AddTask<FTestTask_IntegersOutput>(FName(TEXT("RootTask")));
898 Объявляет — TStateTreeEditorNode<FTestTask_PropertyRefOnNodeAndInstance>& State1TaskNode = State1.AddTask<FTestTask_PropertyRefOnNodeAndInstance>(FName(TEXT("State1Task")));
899 Объявляет — TStateTreeEditorNode<FTestTask_PropertyRefOnNodeAndInstance>& State2TaskNode = State2.AddTask<FTestTask_PropertyRefOnNodeAndInstance>(FName(TEXT("State2Task")));
901 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(RootTaskNode.ID, GET_MEMBER_NAME_CHECKED(FTestTask_IntegersOutput_InstanceData, IntA)), FPropertyBindingPath(State1TaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_PropertyRefOnNodeAndInstance, RefOnNode)))
904 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(RootTaskNode.ID, GET_MEMBER_NAME_CHECKED(FTestTask_IntegersOutput_InstanceData, IntB)), FPropertyBindingPath(State1TaskNode.ID, GET_MEMBER_NAME_CHECKED(FTestTask_PropertyRefOnNodeAndInstance_InstanceData, RefOnInstance)))
907 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(State1TaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_PropertyRefOnNodeAndInstance, RefOnNode)), FPropertyBindingPath(State2TaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_PropertyRefOnNodeAndInstance, RefOnNode)))
910 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(State1TaskNode.ID, GET_MEMBER_NAME_CHECKED(FTestTask_PropertyRefOnNodeAndInstance_InstanceData, RefOnInstance)), FPropertyBindingPath(State2TaskNode.ID, GET_MEMBER_NAME_CHECKED(FTestTask_PropertyRefOnNodeAndInstance_InstanceData, RefOnInstance)))
914 Объявляет — void* IntAAddress = nullptr;
915 Объявляет — void* IntBAddress = nullptr;
916 Объявляет — void* State1RefOnNodeAddress = nullptr;
917 Объявляет — void* State1RefOnInstanceAddress = nullptr;
918 Объявляет — void* State2RefOnNodeAddress = nullptr;
919 Объявляет — void* State2RefOnInstanceAddress = nullptr;
921 Записывает в RootTaskNode.GetNode().CustomEnterStateFunc значение [&IntAAddress, &IntBAddress](FStateTreeExecutionContext& ExecContext, const FTestTask_IntegersOutput& Node) { auto& InstanceData = ExecContext.GetInstanceData<FTestTask_IntegersOutput::FInstanceDataType>(Node); IntAAddress = &InstanceData.IntA; IntBAddress = &InstanceData.IntB; }
929 Записывает в State1TaskNode.GetNode().CustomEnterStateFunc значение [&State1RefOnNodeAddress, &State1RefOnInstanceAddress](FStateTreeExecutionContext& ExecContext, const FTestTask_PropertyRefOnNodeAndInstance& Node) { auto& InstanceData = ExecContext.GetInstanceData<FTestTask_PropertyRefOnNodeAndInstance::FInstanceDataType>(Node); State1RefOnNodeAddress = Node.RefOnNode.GetMutablePtr<int32>(ExecContext); State1RefOnInstanceAddress = InstanceData.RefOnInstance.GetMutablePtr<int32>(ExecContext); }
938 Записывает в State2TaskNode.GetNode().CustomEnterStateFunc значение [&State2RefOnNodeAddress, &State2RefOnInstanceAddress](FStateTreeExecutionContext& ExecContext, const FTestTask_PropertyRefOnNodeAndInstance& Node) { auto& InstanceData = ExecContext.GetInstanceData<FTestTask_PropertyRefOnNodeAndInstance::FInstanceDataType>(Node); State2RefOnNodeAddress = Node.RefOnNode.GetMutablePtr<int32>(ExecContext); State2RefOnInstanceAddress = InstanceData.RefOnInstance.GetMutablePtr<int32>(ExecContext); }
948 Объявляет — FStateTreeCompilerLog Log;
949 Объявляет — FStateTreeCompiler Compiler(Log);
950 Объявляет — const bool bResult = Compiler.Compile(StateTree);
951 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
955 Объявляет — FStateTreeInstanceData InstanceData;
956 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
957 Объявляет — const bool bInitSucceeded = Exec.IsValid();
958 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
960 Вызывает Exec.Start()
961 Вызывает AITEST_TRUE("Expected Root to be active.", Exec.ExpectInActiveStates("Root", "State1", "State2"))
962 Вызывает AITEST_TRUE("int addresses should have been initialized", IntAAddress && IntBAddress)
963 Вызывает AITEST_EQUAL("Ref on Node should fetch IntA", IntAAddress, State1RefOnNodeAddress)
964 Вызывает AITEST_EQUAL("Chained refs on Node should point to the same address", State1RefOnNodeAddress, State2RefOnNodeAddress)
965 Вызывает AITEST_EQUAL("Ref on Instance should fetch IntB", IntBAddress, State1RefOnInstanceAddress)
966 Вызывает AITEST_EQUAL("Chained refs on Instance should point to the same address", State1RefOnInstanceAddress, State2RefOnInstanceAddress)
967 Вызывает Exec.LogClear()
969 Вызывает Exec.Stop()
972 Возвращает true
```

<a id="sym-753941"></a>

## UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest::__anonc980efba0702

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 923 · function

```
UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest::__anonc980efba0702(FStateTreeExecutionContext& ExecContext, const FTestTask_IntegersOutput& Node)
```

Лямбда AST · строки 923–927

```
922 Захват лямбды — [&IntAAddress, &IntBAddress]
924 Объявляет — auto& InstanceData = ExecContext.GetInstanceData<FTestTask_IntegersOutput::FInstanceDataType>(Node);
925 Записывает в IntAAddress значение &InstanceData.IntA
926 Записывает в IntBAddress значение &InstanceData.IntB
```

<a id="sym-753942"></a>

## UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest::__anonc980efba0802

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 931 · function

```
UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest::__anonc980efba0802(FStateTreeExecutionContext& ExecContext, const FTestTask_PropertyRefOnNodeAndInstance& Node)
```

Лямбда AST · строки 931–936

```
930 Захват лямбды — [&State1RefOnNodeAddress, &State1RefOnInstanceAddress]
932 Объявляет — auto& InstanceData = ExecContext.GetInstanceData<FTestTask_PropertyRefOnNodeAndInstance::FInstanceDataType>(Node);
934 Записывает в State1RefOnNodeAddress значение Node.RefOnNode.GetMutablePtr<int32>(ExecContext)
935 Записывает в State1RefOnInstanceAddress значение InstanceData.RefOnInstance.GetMutablePtr<int32>(ExecContext)
```

<a id="sym-753943"></a>

## UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest::__anonc980efba0902

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 940 · function

```
UE::StateTree::Tests::FStateTreeTest_ReferencesOnNode::InstantTest::__anonc980efba0902(FStateTreeExecutionContext& ExecContext, const FTestTask_PropertyRefOnNodeAndInstance& Node)
```

Лямбда AST · строки 940–945

```
939 Захват лямбды — [&State2RefOnNodeAddress, &State2RefOnInstanceAddress]
941 Объявляет — auto& InstanceData = ExecContext.GetInstanceData<FTestTask_PropertyRefOnNodeAndInstance::FInstanceDataType>(Node);
943 Записывает в State2RefOnNodeAddress значение Node.RefOnNode.GetMutablePtr<int32>(ExecContext)
944 Записывает в State2RefOnInstanceAddress значение InstanceData.RefOnInstance.GetMutablePtr<int32>(ExecContext)
```

<a id="sym-753944"></a>

## UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 979 · function

```
bool UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest()
```

AST · строки 979–1162

```
995 Объявляет — const void* GlobalParamAddressFromCondition = nullptr;
996 Объявляет — const void* GlobalParamAddressFromTask = nullptr;
998 Объявляет — auto AddPropertyRefPropertyToPropertyBag = [](FInstancedPropertyBag& PropertyBag, FName VarName) { PropertyBag.AddProperty(VarName, EPropertyBagPropertyType::Struct, FStateTreePropertyRef::StaticStruct()); const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag.FindPropertyDescByName(VarName); check(PropertyDesc && PropertyDesc->CachedProperty); const_cast<FProperty*>(PropertyDesc->CachedProperty)->SetMetaData(TEXT("Optional"), nullptr); const_cast<FProperty*>(PropertyDesc->CachedProperty)->SetMetaData(TEXT("RefType"), TEXT("int32")); return PropertyDesc->ID; };
1009 Объявляет — constexpr auto PropertyRefName = TEXT("PropertyRef");
1011 Объявляет — FGuid StateTreeDPropertyRefParameterID;
1012 Объявляет — UStateTree& StateTreeD = NewStateTree();
1014 Объявляет — UStateTreeEditorData& EditorDataD = *Cast<UStateTreeEditorData>(StateTreeD.EditorData);
1016 Записывает в StateTreeDPropertyRefParameterID значение AddPropertyRefPropertyToPropertyBag(const_cast<FInstancedPropertyBag&>(EditorDataD.GetRootParametersPropertyBag()), PropertyRefName)
1018 Объявляет — auto& RootE = EditorDataD.AddSubTree(TEXT("RootE"));
1020 Объявляет — auto& SubtreeF = EditorDataD.AddSubTree(TEXT("SubtreeF"), EStateTreeStateType::Subtree);
1022 Объявляет — auto& SubtreeG = EditorDataD.AddSubTree(TEXT("SubtreeG"), EStateTreeStateType::Subtree);
1024 Объявляет — constexpr auto NodePropertyRefName = TEXT("RefOnNode");
1026 Объявляет — TStateTreeEditorNode<FTestCondition_PropertyRefOnNodeAndInstance>& ConditionNode = SubtreeG.AddEnterCondition<FTestCondition_PropertyRefOnNodeAndInstance>(TEXT("SubtreeGStateCondition"));
1028 Записывает в ConditionNode.GetNode().CustomTestConditionFunc значение [&GlobalParamAddressFromCondition](FStateTreeExecutionContext& Context, const FTestCondition_PropertyRefOnNodeAndInstance& Node) { GlobalParamAddressFromCondition = Node.RefOnNode.GetMutablePtr<int32>(Context); }
1033 Вызывает EditorDataD.AddPropertyBinding( FPropertyBindingPath(EditorDataD.GetRootParametersGuid(), PropertyRefName), FPropertyBindingPath(ConditionNode.GetNodeID(), NodePropertyRefName) )
1039 Объявляет — TStateTreeEditorNode<FTestTask_PropertyRefOnNodeAndInstance>& TaskNode = SubtreeG.AddTask<FTestTask_PropertyRefOnNodeAndInstance>(TEXT("SubtreeGStateTask"));
1041 Записывает в TaskNode.GetNode().CustomEnterStateFunc значение [&GlobalParamAddressFromTask](FStateTreeExecutionContext& Context, const FTestTask_PropertyRefOnNodeAndInstance& Node) { GlobalParamAddressFromTask = Node.RefOnNode.GetMutablePtr<int32>(Context); }
1046 Вызывает EditorDataD.AddPropertyBinding( FPropertyBindingPath(EditorDataD.GetRootParametersGuid(), PropertyRefName), FPropertyBindingPath(TaskNode.GetNodeID(), NodePropertyRefName) )
1053 Объявляет — auto& LinkedF = RootE.AddChildState(TEXT("LinkedF"), EStateTreeStateType::Linked);
1054 Вызывает LinkedF.SetLinkedState(SubtreeF.GetLinkToState())
1056 Объявляет — auto& LinkedG = SubtreeF.AddChildState(TEXT("LinkedG"), EStateTreeStateType::Linked);
1057 Вызывает LinkedG.SetLinkedState(SubtreeG.GetLinkToState())
1062 Объявляет — FStateTreeCompilerLog Log;
1063 Объявляет — FStateTreeCompiler Compiler(Log);
1064 Объявляет — const bool bResult = Compiler.Compile(StateTreeD);
1065 Вызывает AITEST_TRUE(TEXT("StateTreeD should get compiled"), bResult)
1068 Объявляет — constexpr auto GlobalIntParameterName = TEXT("GlobalInt");
1069 Объявляет — UStateTree& StateTreeA = NewStateTree();
1071 Объявляет — UStateTreeEditorData& EditorDataA = *Cast<UStateTreeEditorData>(StateTreeA.EditorData);
1073 Вызывает const_cast<FInstancedPropertyBag&>(EditorDataA.GetRootParametersPropertyBag()).AddProperty(GlobalIntParameterName, EPropertyBagPropertyType::Int32)
1074 Вызывает const_cast<FInstancedPropertyBag&>(EditorDataA.GetRootParametersPropertyBag()).SetValueInt32(GlobalIntParameterName, 10)
1076 Объявляет — auto& RootA = EditorDataA.AddSubTree(TEXT("RootA"));
1078 Объявляет — FGuid SubtreeBPropertyRefParameterID;
1079 Объявляет — auto& SubtreeB = EditorDataA.AddSubTree(TEXT("SubtreeB"), EStateTreeStateType::Subtree);
1081 Записывает в SubtreeBPropertyRefParameterID значение AddPropertyRefPropertyToPropertyBag(SubtreeB.Parameters.Parameters, PropertyRefName)
1084 Объявляет — FGuid SubtreeCPropertyRefParameterID;
1085 Объявляет — auto& SubtreeC = EditorDataA.AddSubTree(TEXT("SubtreeC"), EStateTreeStateType::Subtree);
1087 Записывает в SubtreeCPropertyRefParameterID значение AddPropertyRefPropertyToPropertyBag(SubtreeC.Parameters.Parameters, PropertyRefName)
1090 Объявляет — auto& LinkedB = RootA.AddChildState(TEXT("LinkedB"), EStateTreeStateType::Linked);
1092 Вызывает LinkedB.SetLinkedState(SubtreeB.GetLinkToState())
1094 Объявляет — constexpr bool bIsOverridden = true;
1095 Вызывает LinkedB.SetParametersPropertyOverridden(SubtreeBPropertyRefParameterID, bIsOverridden)
1097 Вызывает EditorDataA.AddPropertyBinding( FPropertyBindingPath(EditorDataA.GetRootParametersGuid(), GlobalIntParameterName), FPropertyBindingPath(LinkedB.Parameters.ID, PropertyRefName))
1102 Объявляет — auto& LinkedC = SubtreeB.AddChildState(TEXT("LinkedC"), EStateTreeStateType::Linked);
1104 Вызывает LinkedC.SetLinkedState(SubtreeC.GetLinkToState())
1106 Объявляет — constexpr bool bIsOverridden = true;
1107 Вызывает LinkedC.SetParametersPropertyOverridden(SubtreeCPropertyRefParameterID, bIsOverridden)
1109 Вызывает EditorDataA.AddPropertyBinding( FPropertyBindingPath(SubtreeB.Parameters.ID, PropertyRefName), FPropertyBindingPath(LinkedC.Parameters.ID, PropertyRefName))
1114 Объявляет — auto& LinkedAssetD = SubtreeC.AddChildState(TEXT("LinkedAssetD"), EStateTreeStateType::LinkedAsset);
1116 Вызывает LinkedAssetD.SetLinkedStateAsset(&StateTreeD)
1118 Объявляет — constexpr bool bIsOverridden = true;
1119 Вызывает LinkedAssetD.SetParametersPropertyOverridden(StateTreeDPropertyRefParameterID, bIsOverridden)
1121 Вызывает EditorDataA.AddPropertyBinding( FPropertyBindingPath(SubtreeC.Parameters.ID, PropertyRefName), FPropertyBindingPath(LinkedAssetD.Parameters.ID, PropertyRefName))
1129 Объявляет — FStateTreeCompilerLog Log;
1130 Объявляет — FStateTreeCompiler Compiler(Log);
1131 Объявляет — const bool bResult = Compiler.Compile(StateTreeA);
1132 Вызывает AITEST_TRUE(TEXT("StateTreeA should get compiled"), bResult)
1137 Объявляет — FStateTreeInstanceData InstanceData;
1138 Объявляет — FTestStateTreeExecutionContext Exec(StateTreeA, StateTreeA, InstanceData);
1140 Объявляет — const bool bInitSucceeded = Exec.IsValid();
1141 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
1143 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Unset;
1145 Записывает в Status значение Exec.Start()
1147 Объявляет — const void* GlobalIntParameterActualAddress = InstanceData.GetStorage().GetGlobalParameters().GetMemory() + StateTreeA.GetDefaultParameters().FindPropertyDescByName(GlobalIntParameterName)->CachedProperty->GetOffset_ForInternal();
1150 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1151 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("RootA", "LinkedB", "SubtreeB", "LinkedC", "SubtreeC", "LinkedAssetD", "RootE", "LinkedF", "SubtreeF", "LinkedG", "SubtreeG"))
1153 Вызывает AITEST_TRUE(TEXT("Condition Node should correctly fetch global parameter address."), GlobalIntParameterActualAddress == GlobalParamAddressFromCondition)
1154 Вызывает AITEST_TRUE(TEXT("Task Node should correctly fetch global parameter address."), GlobalIntParameterActualAddress == GlobalParamAddressFromTask)
1156 Вызывает Exec.LogClear()
1158 Вызывает Exec.Stop()
1161 Возвращает true
```

<a id="sym-753945"></a>

## UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest::__anonc980efba0a02

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 999 · function

```
UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest::__anonc980efba0a02(FInstancedPropertyBag& PropertyBag, FName VarName)
```

Лямбда AST · строки 999–1007

```
998 Захват лямбды — []
1000 Вызывает PropertyBag.AddProperty(VarName, EPropertyBagPropertyType::Struct, FStateTreePropertyRef::StaticStruct())
1001 Объявляет — const FPropertyBagPropertyDesc* PropertyDesc = PropertyBag.FindPropertyDescByName(VarName);
1002 Вызывает check(PropertyDesc && PropertyDesc->CachedProperty)
1003 Вызывает const_cast<FProperty*>(PropertyDesc->CachedProperty)->SetMetaData(TEXT("Optional"), nullptr)
1004 Вызывает const_cast<FProperty*>(PropertyDesc->CachedProperty)->SetMetaData(TEXT("RefType"), TEXT("int32"))
1006 Возвращает PropertyDesc->ID
```

<a id="sym-753946"></a>

## UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest::__anonc980efba0b02

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1029 · function

```
UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest::__anonc980efba0b02(FStateTreeExecutionContext& Context, const FTestCondition_PropertyRefOnNodeAndInstance& Node)
```

Лямбда AST · строки 1029–1031

```
1028 Захват лямбды — [&GlobalParamAddressFromCondition]
1030 Записывает в GlobalParamAddressFromCondition значение Node.RefOnNode.GetMutablePtr<int32>(Context)
```

<a id="sym-753947"></a>

## UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest::__anonc980efba0c02

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1042 · function

```
UE::StateTree::Tests::FStateTreeTest_ChainedReferences::InstantTest::__anonc980efba0c02(FStateTreeExecutionContext& Context, const FTestTask_PropertyRefOnNodeAndInstance& Node)
```

Лямбда AST · строки 1042–1044

```
1041 Захват лямбды — [&GlobalParamAddressFromTask]
1043 Записывает в GlobalParamAddressFromTask значение Node.RefOnNode.GetMutablePtr<int32>(Context)
```

<a id="sym-753948"></a>

## UE::StateTree::Tests::FStateTreeTest_MutableArray::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1168 · function

```
bool UE::StateTree::Tests::FStateTreeTest_MutableArray::InstantTest()
```

AST · строки 1168–1274

```
1174 Объявляет — FStateTreeCompilerLog Log;
1175 Объявляет — FStateTreePropertyBindings Bindings;
1176 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
1178 Объявляет — UStateTree& StateTree = NewStateTree();
1180 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1183 Объявляет — FInstancedPropertyBag& RootPropertyBag = GetRootPropertyBag(EditorData);
1184 Вызывает RootPropertyBag.AddProperty("Value", EPropertyBagPropertyType::Int32)
1185 Вызывает RootPropertyBag.SetValueInt32("Value", -111)
1186 Вызывает RootPropertyBag.AddContainerProperty("ArrayValue", FPropertyBagContainerTypes(EPropertyBagContainerType::Array), EPropertyBagPropertyType::Int32, nullptr)
1187 Объявляет — FPropertyBagArrayRef ValueArrayRef = RootPropertyBag.GetMutableArrayRef("ArrayValue").GetValue();
1188 Вызывает ValueArrayRef.EmptyAndAddValues(4)
1189 Вызывает ValueArrayRef.SetValueInt32(0, -11)
1190 Вызывает ValueArrayRef.SetValueInt32(1, -22)
1191 Вызывает ValueArrayRef.SetValueInt32(2, -33)
1192 Вызывает ValueArrayRef.SetValueInt32(3, -44)
1195 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& TaskA = EditorData.AddGlobalTask<FTestTask_PrintValue>("Tree1GlobalTaskA");
1196 Записывает в TaskA.GetInstanceData().Value значение -2
1197 Записывает в TaskA.GetInstanceData().ArrayValue значение {-1, -2}
1198 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskA.ID, TEXT("Value")))
1199 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("ArrayValue")), FPropertyBindingPath(TaskA.ID, TEXT("ArrayValue")))
1202 Объявляет — UStateTreeState& Root = EditorData.AddSubTree("Tree1StateRoot");
1204 Объявляет — UStateTreeState& State = Root.AddChildState("Tree1StateA", EStateTreeStateType::State);
1206 Объявляет — FStateTreeTransition& Transition = State.AddTransition(EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionType::Succeeded);
1207 Записывает в Transition.bDelayTransition значение true
1208 Записывает в Transition.DelayDuration значение 60.0
1210 Объявляет — FPropertyBindingPath RootParametersArrayValue3(EditorData.GetRootParametersGuid());
1211 Вызывает RootParametersArrayValue3.AddPathSegment("ArrayValue", 3)
1213 Объявляет — TStateTreeEditorNode<FTestTask_PrintAndResetValue>& TaskA = State.AddTask<FTestTask_PrintAndResetValue>("Tree1StateATaskA");
1214 Записывает в TaskA.GetInstanceData().Value значение -2
1215 Записывает в TaskA.GetInstanceData().ArrayValue значение { -1, -2, -3, -4 }
1216 Записывает в TaskA.GetNode().ResetValue значение 22
1217 Записывает в TaskA.GetNode().ResetArrayValue значение {200, 201, 202, 203, 204, 205}
1219 Объявляет — FPropertyBindingPath TaskAArrayValue3(TaskA.ID);
1220 Вызывает TaskAArrayValue3.AddPathSegment("ArrayValue", 3)
1222 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), "Value"), FPropertyBindingPath(TaskA.ID, TEXT("Value")))
1223 Вызывает EditorData.AddPropertyBinding(RootParametersArrayValue3, TaskAArrayValue3)
1225 Объявляет — TStateTreeEditorNode<FTestTask_PrintAndResetValue>& TaskB = State.AddTask<FTestTask_PrintAndResetValue>("Tree1StateATaskB");
1226 Записывает в TaskB.GetInstanceData().Value значение -2
1227 Записывает в TaskB.GetInstanceData().ArrayValue значение { -1, -2, -3, -4 }
1228 Записывает в TaskB.GetNode().ResetValue значение 33
1229 Записывает в TaskB.GetNode().ResetArrayValue значение { 300, 301, 302, 303, 304, 305, 306, 307, 308, 309, 310, 311, 312, 313, 314, 315 }
1231 Объявляет — FPropertyBindingPath TaskBArrayValue3(TaskB.ID);
1232 Вызывает TaskBArrayValue3.AddPathSegment("ArrayValue", 3)
1234 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(TaskA.ID, TEXT("Value")), FPropertyBindingPath(TaskB.ID, TEXT("Value")))
1235 Вызывает EditorData.AddPropertyBinding(TaskAArrayValue3, TaskBArrayValue3)
1239 Объявляет — FStateTreeCompiler Compiler(Log);
1240 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1241 Вызывает AITEST_TRUE(TEXT("StateTree2 should get compiled"), bResult)
1244 Объявляет — FStateTreeInstanceData InstanceData;
1245 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1247 Объявляет — const bool bInitSucceeded = Exec.IsValid();
1248 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
1250 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Unset;
1251 Объявляет — FInstancedPropertyBag GlobalParameters = StateTree.GetDefaultParameters();
1253 Вызывает GlobalParameters.SetValueInt32("Value", 11)
1254 Объявляет — FPropertyBagArrayRef ValueArrayRef = GlobalParameters.GetMutableArrayRef("ArrayValue").GetValue();
1255 Вызывает ValueArrayRef.EmptyAndAddValues(2)
1256 Вызывает ValueArrayRef.SetValueInt32(0, 911)
1257 Вызывает ValueArrayRef.SetValueInt32(1, 922)
1258 Записывает в Status значение Exec.Start(GlobalParameters.GetValue())
1260 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1261 Вызывает AITEST_TRUE(TEXT("Start should enter Global tasks"), Exec.Expect("Tree1GlobalTaskA", TEXT("EnterState11")) .Then("Tree1GlobalTaskA", TEXT("EnterState:{911, 922}")) // should copy the full array .Then("Tree1StateATaskA", TEXT("EnterState11")) .Then("Tree1StateATaskA", TEXT("EnterState:{-1, -2, -3, -4}")) // should not copy anything since [3] is out of scope .Then("Tree1StateATaskB", TEXT("EnterState22")) // TaskA set the value to 22 and {200, 201, 202, 203, 204, 205} (in EnterTask) .Then("Tree1StateATaskB", TEXT("EnterState:{-1, -2, -3, 203}")) )
1268 Вызывает Exec.LogClear()
1270 Вызывает Exec.Stop()
1273 Возвращает true
```

<a id="sym-753949"></a>

## UE::StateTree::Tests::FStateTreeTest_TransitionTaskWithBinding::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1280 · function

```
bool UE::StateTree::Tests::FStateTreeTest_TransitionTaskWithBinding::InstantTest()
```

AST · строки 1280–1404

```
1286 Объявляет — FStateTreeCompilerLog Log;
1287 Объявляет — FStateTreePropertyBindings Bindings;
1288 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
1290 Объявляет — UStateTree& StateTree = NewStateTree();
1292 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1295 Объявляет — FInstancedPropertyBag& RootPropertyBag = GetRootPropertyBag(EditorData);
1296 Вызывает RootPropertyBag.AddProperty("Value", EPropertyBagPropertyType::Int32)
1297 Вызывает RootPropertyBag.SetValueInt32("Value", -111)
1300 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& TaskA = EditorData.AddGlobalTask<FTestTask_PrintValue>("Tree1GlobalTaskA");
1301 Записывает в TaskA.GetInstanceData().Value значение -2
1302 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskA.ID, TEXT("Value")))
1304 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_TransitionTick>& TaskB = EditorData.AddGlobalTask<FTestTask_PrintValue_TransitionTick>("Tree1GlobalTaskB");
1305 Записывает в TaskB.GetInstanceData().Value значение -2
1306 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskB.ID, TEXT("Value")))
1308 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_TransitionNoTick>& TaskC = EditorData.AddGlobalTask<FTestTask_PrintValue_TransitionNoTick>("Tree1GlobalTaskC");
1309 Записывает в TaskC.GetInstanceData().Value значение -2
1310 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskC.ID, TEXT("Value")))
1312 Объявляет — UStateTreeState& Root = EditorData.AddSubTree("Tree1StateRoot");
1314 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& TaskA = Root.AddTask<FTestTask_PrintValue>("Tree1StateRootTaskA");
1315 Записывает в TaskA.GetInstanceData().Value значение -2
1316 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskA.ID, TEXT("Value")))
1318 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_TransitionTick>& TaskB = Root.AddTask<FTestTask_PrintValue_TransitionTick>("Tree1StateRootTaskB");
1319 Записывает в TaskB.GetInstanceData().Value значение -2
1320 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskB.ID, TEXT("Value")))
1322 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_TransitionNoTick>& TaskC = Root.AddTask<FTestTask_PrintValue_TransitionNoTick>("Tree1StateRootTaskC");
1323 Записывает в TaskC.GetInstanceData().Value значение -2
1324 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskC.ID, TEXT("Value")))
1327 Объявляет — UStateTreeState& State = Root.AddChildState("Tree1StateA", EStateTreeStateType::State);
1329 Объявляет — FStateTreeTransition& Transition = State.AddTransition(EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionType::Succeeded);
1330 Записывает в Transition.bDelayTransition значение true
1331 Записывает в Transition.DelayDuration значение 5.0
1333 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& TaskA = State.AddTask<FTestTask_PrintValue>("Tree1StateATaskA");
1334 Записывает в TaskA.GetInstanceData().Value значение -2
1335 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskA.ID, TEXT("Value")))
1337 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_TransitionTick>& TaskB = State.AddTask<FTestTask_PrintValue_TransitionTick>("Tree1StateATaskB");
1338 Записывает в TaskB.GetInstanceData().Value значение -2
1339 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskB.ID, TEXT("Value")))
1341 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_TransitionNoTick>& TaskC = State.AddTask<FTestTask_PrintValue_TransitionNoTick>("Tree1StateATaskC");
1342 Записывает в TaskC.GetInstanceData().Value значение -2
1343 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Value")), FPropertyBindingPath(TaskC.ID, TEXT("Value")))
1347 Объявляет — FStateTreeCompiler Compiler(Log);
1348 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1349 Вызывает AITEST_TRUE(TEXT("StateTree2 should get compiled"), bResult)
1352 Объявляет — FStateTreeInstanceData InstanceData;
1353 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1355 Объявляет — const bool bInitSucceeded = Exec.IsValid();
1356 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
1358 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Unset;
1359 Объявляет — FInstancedPropertyBag GlobalParameters = StateTree.GetDefaultParameters();
1362 Вызывает GlobalParameters.SetValueInt32("Value", 99)
1363 Записывает в Status значение Exec.Start(GlobalParameters.GetValue())
1365 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1366 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Tree1StateRoot", "Tree1StateA"))
1367 Вызывает AITEST_TRUE(TEXT("Start should enter Global tasks"), Exec.Expect("Tree1GlobalTaskA", TEXT("EnterState99")) .Then("Tree1GlobalTaskB", TEXT("EnterState99")) .Then("Tree1GlobalTaskC", TEXT("EnterState99")) .Then("Tree1StateRootTaskA", TEXT("EnterState99")) .Then("Tree1StateRootTaskB", TEXT("EnterState99")) .Then("Tree1StateRootTaskC", TEXT("EnterState99")) .Then("Tree1StateATaskA", TEXT("EnterState99")) .Then("Tree1StateATaskB", TEXT("EnterState99")) .Then("Tree1StateATaskC", TEXT("EnterState99")) )
1377 Вызывает Exec.LogClear()
1379 Вызывает GlobalParameters.SetValueInt32("Value", 88)
1380 Вызывает InstanceData.GetMutableStorage().SetGlobalParameters(GlobalParameters.GetValue())
1382 Записывает в Status значение Exec.Tick(1.0f)
1383 Вызывает AITEST_EQUAL(TEXT("2nd Tick should complete with Running"), Status, EStateTreeRunStatus::Running)
1384 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Tree1StateRoot", "Tree1StateA"))
1385 Вызывает AITEST_TRUE(TEXT("2nd Tick should tick tasks"), Exec.Expect("Tree1GlobalTaskA", TEXT("Tick88")) .Then("Tree1GlobalTaskB", TEXT("Tick88")) .Then("Tree1StateRootTaskA", TEXT("Tick88")) .Then("Tree1StateRootTaskB", TEXT("Tick88")) .Then("Tree1StateATaskA", TEXT("Tick88")) .Then("Tree1StateATaskB", TEXT("Tick88")) .Then("Tree1StateATaskC", TEXT("TriggerTransitions88")) .Then("Tree1StateATaskB", TEXT("TriggerTransitions88")) .Then("Tree1StateRootTaskC", TEXT("TriggerTransitions88")) .Then("Tree1StateRootTaskB", TEXT("TriggerTransitions88")) .Then("Tree1GlobalTaskC", TEXT("TriggerTransitions88")) .Then("Tree1GlobalTaskB", TEXT("TriggerTransitions88")) )
1398 Вызывает Exec.LogClear()
1400 Вызывает Exec.Stop()
1403 Возвращает true
```

<a id="sym-753950"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingStructRef::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1410 · function

```
bool UE::StateTree::Tests::FStateTreeTest_BindingStructRef::InstantTest()
```

AST · строки 1410–1575

```
1418 Объявляет — const FStateTreeTest_PropertyStruct* TaskA_State_PropertyStructPtr = nullptr;
1419 Объявляет — const FStateTreeTest_PropertyStruct* TaskB_State_PropertyStructPtr = nullptr;
1420 Объявляет — const FStateTreeTest_PropertyStruct* TaskA_Task_PropertyStructPtr = nullptr;
1421 Объявляет — const FStateTreeTest_PropertyStruct* TaskB_Task_PropertyStructPtr = nullptr;
1423 Объявляет — FStateTreeCompilerLog Log;
1424 Объявляет — FStateTreePropertyBindings Bindings;
1425 Объявляет — FStateTreePropertyBindingCompiler BindingCompiler;
1427 Объявляет — UStateTree& StateTree = NewStateTree();
1429 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1431 Объявляет — UStateTreeState& Root = EditorData.AddSubTree("Tree1StateRoot");
1432 Объявляет — UStateTreeState& State1 = Root.AddChildState("Tree1State1", EStateTreeStateType::State);
1433 Объявляет — UStateTreeState& State2 = State1.AddChildState("Tree1State2", EStateTreeStateType::State);
1434 Объявляет — UStateTreeState& State3 = State1.AddChildState("Tree1State3", EStateTreeStateType::State);
1435 Объявляет — UStateTreeState& State4 = State3.AddChildState("Tree1State4", EStateTreeStateType::State);
1437 Вызывает Root.Parameters.Parameters.AddProperty("RootParam", EPropertyBagPropertyType::Struct, FStateTreeTest_PropertyStruct::StaticStruct())
1438 Объявляет — FStateTreeTest_PropertyStruct PropertyStruct;
1439 Записывает в PropertyStruct.A значение 111
1440 Записывает в PropertyStruct.B значение 222
1441 Записывает в PropertyStruct.StructB.B значение 333
1442 Вызывает Root.Parameters.Parameters.SetValueStruct("RootParam", PropertyStruct)
1445 Объявляет — FPropertyBagPropertyDesc Desc = FPropertyBagPropertyDesc("StateParam", EPropertyBagPropertyType::Struct, FStateTreeStructRef::StaticStruct());
1446 Вызывает Desc.MetaData.Emplace(FName("BaseStruct"), TEXT("/Script/StateTreeTestSuite.StateTreeTest_PropertyStruct"))
1447 Вызывает State1.Parameters.Parameters.AddProperties({ Desc }, /*bOverwrite*/false)
1449 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, TEXT("RootParam")), FPropertyBindingPath(State1.Parameters.ID, TEXT("StateParam")))
1452 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_StructRef_NoBindingUpdate>& TaskA = State1.AddTask<FTestTask_PrintValue_StructRef_NoBindingUpdate>("Tree1State1TaskA");
1453 Записывает в TaskA.GetNode().CustomTickFunc значение [&TaskA_State_PropertyStructPtr, &TaskA_Task_PropertyStructPtr](FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task) { TaskA_State_PropertyStructPtr = nullptr; TaskA_Task_PropertyStructPtr = nullptr; FConstStructView RootParameters = Context.GetInstanceData()->GetStorage().GetStruct(0); if (const FCompactStateTreeParameters* Parameters = RootParameters.GetPtr<const FCompactStateTreeParameters>()) { if (Parameters->GetValue().GetScriptStruct() != nullptr) { if (const FStructProperty* StructProperty = CastField<const FStructProperty>(Parameters->GetValue().GetScriptStruct()->FindPropertyByName("RootParam"))) { if (StructProperty->Struct == TBaseStructure<FStateTreeTest_PropertyStruct>()) { TaskA_State_PropertyStructPtr = StructProperty->ContainerPtrToValuePtr<const FStateTreeTest_PropertyStruct>(Parameters->GetValue().GetMemory()); } } } } FTestTask_PrintValue_StructRef_NoBindingUpdate::FInstanceDataType& InstanceData = Context.GetInstanceData(*static_cast<const FTestTask_PrintValue_StructRef_NoBindingUpdate*>(Task)); TaskA_Task_PropertyStructPtr = &InstanceData.PropertyStruct; }
1476 Записывает в TaskA.GetInstanceData().PropertyStruct.A значение 11
1477 Записывает в TaskA.GetInstanceData().PropertyStruct.B значение 22
1478 Записывает в TaskA.GetInstanceData().PropertyStruct.StructB.B значение 33
1480 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue_StructRef_NoBindingUpdate>& TaskB = State1.AddTask<FTestTask_PrintValue_StructRef_NoBindingUpdate>("Tree1State1TaskB");
1481 Записывает в TaskB.GetNode().CustomTickFunc значение [&TaskB_State_PropertyStructPtr, &TaskB_Task_PropertyStructPtr](FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task) { TaskB_State_PropertyStructPtr = nullptr; FStateTreeTestLog& TestLog = Context.GetExternalData(Task->LogHandle); FConstStructView State1Parameters = Context.GetInstanceData()->GetStorage().GetStruct(1); if (const FCompactStateTreeParameters* Parameters = State1Parameters.GetPtr<const FCompactStateTreeParameters>()) { if (Parameters->GetValue().GetScriptStruct() != nullptr) { if (const FStructProperty* StructProperty = CastField<const FStructProperty>(Parameters->GetValue().GetScriptStruct()->FindPropertyByName("StateParam"))) { if (StructProperty->Struct == TBaseStructure<FStateTreeStructRef>()) { if (const FStateTreeStructRef* StructRef = StructProperty->ContainerPtrToValuePtr<const FStateTreeStructRef>(Parameters->GetValue().GetMemory())) { TaskB_State_PropertyStructPtr = StructRef->GetPtr<const FStateTreeTest_PropertyStruct>(); } } } } if (const FStateTreeStructRef* PropertyStruct = Parameters->GetValue().GetPtr<FStateTreeStructRef>()) { TaskB_State_PropertyStructPtr = PropertyStruct->GetPtr<const FStateTreeTest_PropertyStruct>(); } } FTestTask_PrintValue_StructRef_NoBindingUpdate::FInstanceDataType& InstanceData = Context.GetInstanceData(*static_cast<const FTestTask_PrintValue_StructRef_NoBindingUpdate*>(Task)); TaskB_Task_PropertyStructPtr = InstanceData.StructRef.GetPtr<const FStateTreeTest_PropertyStruct>(); }
1513 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(TaskA.ID, TEXT("PropertyStruct")), FPropertyBindingPath(TaskB.ID, TEXT("StructRef")))
1516 Записывает в State2.SelectionBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
1517 Вызывает State2.AddTransition(EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionType::GotoState, &State3)
1520 Цикл — for (int32 Index = 0; Index < 32; ++Index)
1522   Вызывает State3.AddTask<FTestTask_PrintValue>("Tree1State3TaskX")
1526 Цикл — for (int32 Index = 0; Index < 32; ++Index)
1528   Вызывает State4.AddTask<FTestTask_PrintValue>("Tree1State4TaskX")
1534 Объявляет — FStateTreeCompiler Compiler(Log);
1535 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1536 Вызывает AITEST_TRUE(TEXT("StateTree2 should get compiled"), bResult)
1539 Объявляет — FStateTreeInstanceData InstanceData;
1541 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1542 Объявляет — const bool bInitSucceeded = Exec.IsValid();
1543 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
1546 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1547 Объявляет — EStateTreeRunStatus Status = Exec.Start();
1548 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1549 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Tree1StateRoot", "Tree1State1", "Tree1State2"))
1552 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1553 Объявляет — EStateTreeRunStatus Status = Exec.Tick(0.1f);
1554 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1555 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Tree1StateRoot", "Tree1State1", "Tree1State3", "Tree1State4"))
1556 Вызывает AITEST_TRUE(TEXT("Both task should point to the same StructRef"), TaskA_State_PropertyStructPtr != nullptr && TaskA_State_PropertyStructPtr == TaskB_State_PropertyStructPtr)
1557 Вызывает AITEST_TRUE(TEXT("Both task should point to the same StructRef"), TaskA_Task_PropertyStructPtr != nullptr && TaskA_Task_PropertyStructPtr == TaskB_Task_PropertyStructPtr)
1560 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1561 Объявляет — EStateTreeRunStatus Status = Exec.Tick(0.1f);
1562 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1563 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Tree1StateRoot", "Tree1State1", "Tree1State3", "Tree1State4"))
1564 Вызывает AITEST_TRUE(TEXT("Both task should point to the same StructRef"), TaskA_State_PropertyStructPtr != nullptr && TaskA_State_PropertyStructPtr == TaskB_State_PropertyStructPtr)
1566 Вызывает AITEST_FALSE(TEXT("Both task should point to the same StructRef"), TaskA_Task_PropertyStructPtr != nullptr && TaskA_Task_PropertyStructPtr == TaskB_Task_PropertyStructPtr)
1569 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1570 Вызывает Exec.Stop()
1574 Возвращает true
```

<a id="sym-753951"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingStructRef::InstantTest::__anonc980efba0d02

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1454 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingStructRef::InstantTest::__anonc980efba0d02(FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task)
```

Лямбда AST · строки 1454–1475

```
1453 Захват лямбды — [&TaskA_State_PropertyStructPtr, &TaskA_Task_PropertyStructPtr]
1455 Записывает в TaskA_State_PropertyStructPtr значение nullptr
1456 Записывает в TaskA_Task_PropertyStructPtr значение nullptr
1458 Объявляет — FConstStructView RootParameters = Context.GetInstanceData()->GetStorage().GetStruct(0);
1459 Если (const FCompactStateTreeParameters* Parameters = RootParameters.GetPtr<const FCompactStateTreeParameters>())
1461   Если (Parameters->GetValue().GetScriptStruct() != nullptr)
1463     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Parameters->GetValue().GetScriptStruct()->FindPropertyByName("RootParam")))
1465       Если (StructProperty->Struct == TBaseStructure<FStateTreeTest_PropertyStruct>())
1467         Записывает в TaskA_State_PropertyStructPtr значение StructProperty->ContainerPtrToValuePtr<const FStateTreeTest_PropertyStruct>(Parameters->GetValue().GetMemory())
1473 Объявляет — FTestTask_PrintValue_StructRef_NoBindingUpdate::FInstanceDataType& InstanceData = Context.GetInstanceData(*static_cast<const FTestTask_PrintValue_StructRef_NoBindingUpdate*>(Task));
1474 Записывает в TaskA_Task_PropertyStructPtr значение &InstanceData.PropertyStruct
```

<a id="sym-753952"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingStructRef::InstantTest::__anonc980efba0e02

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1482 · function

```
UE::StateTree::Tests::FStateTreeTest_BindingStructRef::InstantTest::__anonc980efba0e02(FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task)
```

Лямбда AST · строки 1482–1512

```
1481 Захват лямбды — [&TaskB_State_PropertyStructPtr, &TaskB_Task_PropertyStructPtr]
1483 Записывает в TaskB_State_PropertyStructPtr значение nullptr
1485 Объявляет — FStateTreeTestLog& TestLog = Context.GetExternalData(Task->LogHandle);
1487 Объявляет — FConstStructView State1Parameters = Context.GetInstanceData()->GetStorage().GetStruct(1);
1488 Если (const FCompactStateTreeParameters* Parameters = State1Parameters.GetPtr<const FCompactStateTreeParameters>())
1490   Если (Parameters->GetValue().GetScriptStruct() != nullptr)
1492     Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Parameters->GetValue().GetScriptStruct()->FindPropertyByName("StateParam")))
1494       Если (StructProperty->Struct == TBaseStructure<FStateTreeStructRef>())
1496         Если (const FStateTreeStructRef* StructRef = StructProperty->ContainerPtrToValuePtr<const FStateTreeStructRef>(Parameters->GetValue().GetMemory()))
1498           Записывает в TaskB_State_PropertyStructPtr значение StructRef->GetPtr<const FStateTreeTest_PropertyStruct>()
1504   Если (const FStateTreeStructRef* PropertyStruct = Parameters->GetValue().GetPtr<FStateTreeStructRef>())
1506     Записывает в TaskB_State_PropertyStructPtr значение PropertyStruct->GetPtr<const FStateTreeTest_PropertyStruct>()
1510 Объявляет — FTestTask_PrintValue_StructRef_NoBindingUpdate::FInstanceDataType& InstanceData = Context.GetInstanceData(*static_cast<const FTestTask_PrintValue_StructRef_NoBindingUpdate*>(Task));
1511 Записывает в TaskB_Task_PropertyStructPtr значение InstanceData.StructRef.GetPtr<const FStateTreeTest_PropertyStruct>()
```

<a id="sym-753953"></a>

## UE::StateTree::Tests::FStateTreeTest_BindingEnum::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1585 · function

```
bool UE::StateTree::Tests::FStateTreeTest_BindingEnum::InstantTest()
```

AST · строки 1585–1827

```
1590 Объявляет — UStateTree& StateTree = NewStateTree();
1592 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1594 Объявляет — UStateTreeState& Root = EditorData.AddSubTree("Tree1StateRoot");
1595 Объявляет — UStateTreeState& State1 = Root.AddChildState("Tree1State1", EStateTreeStateType::State);
1597 Объявляет — using namespace UE::StateTree::Test;
1598 Вызывает Root.Parameters.Parameters.AddProperty("StructWithEnum", EPropertyBagPropertyType::Struct, FStructWithEnum::StaticStruct())
1599 Объявляет — FStructWithEnum StructValue;
1600 Записывает в StructValue.CppClassEnumByte значение ECppClassEnumByte::B
1601 Записывает в StructValue.CppClassEnumInt значение ECppClassEnumInt::B
1602 Записывает в StructValue.NamespaceEnumByte значение ENamespaceEnumByte::B
1603 Записывает в StructValue.EnumByte значение EEnumByte::EEnumByte_B
1604 Вызывает Root.Parameters.Parameters.SetValueStruct("StructWithEnum", StructValue)
1606 Вызывает Root.Parameters.Parameters.AddProperty("CppClassEnumByte", EPropertyBagPropertyType::Enum, StaticEnum<ECppClassEnumByte>())
1607 Вызывает Root.Parameters.Parameters.SetValueEnum("CppClassEnumByte", ECppClassEnumByte::B)
1608 Вызывает Root.Parameters.Parameters.AddProperty("CppClassEnumInt", EPropertyBagPropertyType::Enum, StaticEnum<ECppClassEnumInt>())
1609 Вызывает Root.Parameters.Parameters.SetValueEnum("CppClassEnumInt", ECppClassEnumInt::B)
1610 Вызывает Root.Parameters.Parameters.AddProperty("NamespaceEnumByte", EPropertyBagPropertyType::Enum, StaticEnum<ENamespaceEnumByte::Type>())
1611 Вызывает Root.Parameters.Parameters.SetValueEnum("NamespaceEnumByte", ENamespaceEnumByte::B)
1612 Вызывает Root.Parameters.Parameters.AddProperty("EnumByte", EPropertyBagPropertyType::Enum, StaticEnum<EEnumByte>())
1613 Вызывает Root.Parameters.Parameters.SetValueEnum("EnumByte", EEnumByte::EEnumByte_B)
1616 Объявляет — using namespace UE::StateTree::Test;
1617 Записывает в State1.Parameters.Parameters значение Root.Parameters.Parameters
1618 Вызывает State1.Parameters.Parameters.AddProperty("StructWithEnumRef1", EPropertyBagPropertyType::Struct, FStructWithEnumRef::StaticStruct())
1619 Вызывает State1.Parameters.Parameters.AddProperty("StructWithEnumRef2", EPropertyBagPropertyType::Struct, FStructWithEnumRef::StaticStruct())
1621 Объявляет — FStructWithEnum StructValue;
1622 Записывает в StructValue.CppClassEnumByte значение ECppClassEnumByte::C
1623 Записывает в StructValue.CppClassEnumInt значение ECppClassEnumInt::C
1624 Записывает в StructValue.NamespaceEnumByte значение ENamespaceEnumByte::C
1625 Записывает в StructValue.EnumByte значение EEnumByte::EEnumByte_C
1626 Вызывает State1.Parameters.Parameters.SetValueStruct("StructWithEnum", StructValue)
1627 Вызывает State1.Parameters.Parameters.SetValueEnum("CppClassEnumByte", ECppClassEnumByte::C)
1628 Вызывает State1.Parameters.Parameters.SetValueEnum("CppClassEnumInt", ECppClassEnumInt::C)
1629 Вызывает State1.Parameters.Parameters.SetValueEnum("NamespaceEnumByte", ENamespaceEnumByte::C)
1630 Вызывает State1.Parameters.Parameters.SetValueEnum("EnumByte", EEnumByte::EEnumByte_C)
1632 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "StructWithEnum"), FPropertyBindingPath(State1.Parameters.ID, "StructWithEnum"))
1633 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "CppClassEnumByte"), FPropertyBindingPath(State1.Parameters.ID, "CppClassEnumByte"))
1634 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "CppClassEnumInt"), FPropertyBindingPath(State1.Parameters.ID, "CppClassEnumInt"))
1635 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "NamespaceEnumByte"), FPropertyBindingPath(State1.Parameters.ID, "NamespaceEnumByte"))
1636 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "EnumByte"), FPropertyBindingPath(State1.Parameters.ID, "EnumByte"))
1637 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "CppClassEnumByte"), FPropertyBindingPath(State1.Parameters.ID, {FPropertyBindingPathSegment("StructWithEnumRef1"), FPropertyBindingPathSegment("CppClassEnumByte")}))
1638 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "CppClassEnumInt"), FPropertyBindingPath(State1.Parameters.ID, {FPropertyBindingPathSegment("StructWithEnumRef1"), FPropertyBindingPathSegment("CppClassEnumInt")}))
1639 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "NamespaceEnumByte"), FPropertyBindingPath(State1.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnumRef1"), FPropertyBindingPathSegment("NamespaceEnumByte") }))
1640 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, "EnumByte"), FPropertyBindingPath(State1.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnumRef1"), FPropertyBindingPathSegment("EnumByte") }))
1641 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnum"), FPropertyBindingPathSegment("CppClassEnumByte") }), FPropertyBindingPath(State1.Parameters.ID, {FPropertyBindingPathSegment("StructWithEnumRef2"), FPropertyBindingPathSegment("CppClassEnumByte")}))
1642 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnum"), FPropertyBindingPathSegment("CppClassEnumInt") }), FPropertyBindingPath(State1.Parameters.ID, {FPropertyBindingPathSegment("StructWithEnumRef2"), FPropertyBindingPathSegment("CppClassEnumInt")}))
1643 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnum"), FPropertyBindingPathSegment("NamespaceEnumByte") }), FPropertyBindingPath(State1.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnumRef2"), FPropertyBindingPathSegment("NamespaceEnumByte") }))
1644 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(Root.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnum"), FPropertyBindingPathSegment("EnumByte") }), FPropertyBindingPath(State1.Parameters.ID, { FPropertyBindingPathSegment("StructWithEnumRef2"), FPropertyBindingPathSegment("EnumByte") }))
1648 Объявляет — FStateTreeCompilerLog Log;
1649 Объявляет — FStateTreeCompiler Compiler(Log);
1650 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1651 Вызывает AITEST_TRUE(TEXT("StateTree1 should compiled"), bResult)
1654 Объявляет — const FStateTreeStateHandle State1Handle = FStateTreeStateHandle(1);
1655 Объявляет — const FCompactStateTreeState* CompactState1 = StateTree.GetStateFromHandle(State1Handle);
1656 Вызывает AITEST_TRUE(TEXT("Invalid state"), CompactState1 != nullptr)
1657 Вызывает CA_ASSUME(CompactState1)
1660 Объявляет — FStateTreeInstanceData InstanceData;
1662 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1663 Объявляет — const bool bInitSucceeded = Exec.IsValid();
1664 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
1665 Объявляет — const EStateTreeRunStatus Status = Exec.Start();
1666 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1669 Вызывает AITEST_TRUE(TEXT("A single frame"), InstanceData.GetExecutionState()->ActiveFrames.Num() == 1)
1670 Объявляет — FStateTreeDataView State1DataView = UE::StateTree::InstanceData::GetDataView( InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0], CompactState1->ParameterDataHandle);
1676 Объявляет — const UStruct* Struct = State1DataView.GetStruct();
1677 Объявляет — const void* Memory = State1DataView.GetMemory();
1678 Вызывает AITEST_TRUE(TEXT("Valid data view"), Struct != nullptr && Memory != nullptr)
1679 Вызывает CA_ASSUME(Struct)
1680 Вызывает CA_ASSUME(Memory)
1683 Объявляет — using namespace UE::StateTree::Test;
1684 Объявляет — const FStructProperty* Property = CastField<const FStructProperty>(Struct->FindPropertyByName("StructWithEnum"));
1685 Вызывает AITEST_TRUE(TEXT("StructProperty"), Property != nullptr)
1686 Вызывает CA_ASSUME(Property)
1687 Объявляет — FStructWithEnum StructValue;
1688 Вызывает Property->GetValue_InContainer(Memory, &StructValue)
1689 Вызывает AITEST_TRUE(TEXT("StructWithEnum"), StructValue.CppClassEnumByte == ECppClassEnumByte::B)
1690 Вызывает AITEST_TRUE(TEXT("StructWithEnum"), StructValue.CppClassEnumInt == ECppClassEnumInt::B)
1691 Вызывает AITEST_TRUE(TEXT("StructWithEnum"), StructValue.NamespaceEnumByte == ENamespaceEnumByte::B)
1692 Вызывает AITEST_TRUE(TEXT("StructWithEnum"), StructValue.EnumByte == EEnumByte::EEnumByte_B)
1695 Объявляет — using namespace UE::StateTree::Test;
1696 Объявляет — const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Struct->FindPropertyByName("CppClassEnumByte"));
1697 Вызывает AITEST_TRUE(TEXT("CppClassEnumByte"), EnumProperty != nullptr)
1698 Вызывает CA_ASSUME(EnumProperty)
1699 Вызывает AITEST_TRUE(TEXT("FByteProperty"), CastField<const FByteProperty>(EnumProperty->GetUnderlyingProperty()) != nullptr)
1700 Объявляет — ECppClassEnumByte Value;
1701 Вызывает EnumProperty->GetValue_InContainer(Memory, &Value)
1702 Вызывает AITEST_TRUE(TEXT("Value"), Value == ECppClassEnumByte::B)
1715 Объявляет — using namespace UE::StateTree::Test;
1716 Объявляет — const FProperty* Property = CastField<const FByteProperty>(Struct->FindPropertyByName("NamespaceEnumByte"));
1717 Вызывает AITEST_TRUE(TEXT("NamespaceEnumByte"), Property != nullptr)
1718 Вызывает CA_ASSUME(Property)
1719 Объявляет — TEnumAsByte<ENamespaceEnumByte::Type> Value;
1720 Вызывает Property->GetValue_InContainer(Memory, &Value)
1721 Вызывает AITEST_TRUE(TEXT("Value"), Value == ENamespaceEnumByte::B)
1724 Объявляет — using namespace UE::StateTree::Test;
1725 Объявляет — const FProperty* Property = CastField<const FByteProperty>(Struct->FindPropertyByName("EnumByte"));
1726 Вызывает AITEST_TRUE(TEXT("EnumByte"), Property != nullptr)
1727 Вызывает CA_ASSUME(Property)
1728 Объявляет — TEnumAsByte<EEnumByte> Value;
1729 Вызывает Property->GetValue_InContainer(Memory, &Value)
1730 Вызывает AITEST_TRUE(TEXT("Value"), Value == EEnumByte::EEnumByte_B)
1733 Объявляет — using namespace UE::StateTree::Test;
1734 Объявляет — const FStructProperty* Property = CastField<const FStructProperty>(Struct->FindPropertyByName("StructWithEnumRef1"));
1735 Вызывает AITEST_TRUE(TEXT("StructWithEnumRef1 property"), Property != nullptr)
1736 Вызывает CA_ASSUME(Property)
1737 Объявляет — FStructWithEnumRef Value;
1738 Вызывает Property->GetValue_InContainer(Memory, &Value)
1740 Объявляет — ECppClassEnumByte* CppClassEnumByte = UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<ECppClassEnumByte>( Value.CppClassEnumByte.GetInternalPropertyRef(), InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0]);
1745 Вызывает AITEST_TRUE(TEXT("CppClassEnumByte"), CppClassEnumByte != nullptr)
1746 Вызывает CA_ASSUME(CppClassEnumByte)
1747 Вызывает AITEST_TRUE(TEXT("Value"), *CppClassEnumByte == ECppClassEnumByte::B)
1758 Объявляет — TEnumAsByte<ENamespaceEnumByte::Type>* NamespaceEnumByte = UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<TEnumAsByte<ENamespaceEnumByte::Type>>( Value.NamespaceEnumByte.GetInternalPropertyRef(), InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0]);
1763 Вызывает AITEST_TRUE(TEXT("NamespaceEnumByte"), NamespaceEnumByte != nullptr)
1764 Вызывает CA_ASSUME(NamespaceEnumByte)
1765 Вызывает AITEST_TRUE(TEXT("Value"), *NamespaceEnumByte == ENamespaceEnumByte::B)
1767 Объявляет — TEnumAsByte<EEnumByte>* EnumByte = UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<TEnumAsByte<EEnumByte>>( Value.EnumByte.GetInternalPropertyRef(), InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0]);
1772 Вызывает AITEST_TRUE(TEXT("EnumByte"), EnumByte != nullptr)
1773 Вызывает CA_ASSUME(EnumByte)
1774 Вызывает AITEST_TRUE(TEXT("Value"), *EnumByte == EEnumByte::EEnumByte_B)
1777 Объявляет — using namespace UE::StateTree::Test;
1778 Объявляет — const FStructProperty* Property = CastField<const FStructProperty>(Struct->FindPropertyByName("StructWithEnumRef2"));
1779 Вызывает AITEST_TRUE(TEXT("StructWithEnumRef2 property"), Property != nullptr)
1780 Вызывает CA_ASSUME(Property)
1781 Объявляет — FStructWithEnumRef Value;
1782 Вызывает Property->GetValue_InContainer(Memory, &Value)
1784 Объявляет — ECppClassEnumByte* CppClassEnumByte = UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<ECppClassEnumByte>( Value.CppClassEnumByte.GetInternalPropertyRef(), InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0]);
1789 Вызывает AITEST_TRUE(TEXT("CppClassEnumByte"), CppClassEnumByte != nullptr)
1790 Вызывает CA_ASSUME(CppClassEnumByte)
1791 Вызывает AITEST_TRUE(TEXT("Value"), *CppClassEnumByte == ECppClassEnumByte::B)
1793 Объявляет — ECppClassEnumInt* CppClassEnumInt = UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<ECppClassEnumInt>( Value.CppClassEnumInt.GetInternalPropertyRef(), InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0]);
1798 Вызывает AITEST_TRUE(TEXT("CppClassEnumInt"), CppClassEnumInt != nullptr)
1799 Вызывает CA_ASSUME(CppClassEnumInt)
1800 Вызывает AITEST_TRUE(TEXT("Value"), *CppClassEnumInt == ECppClassEnumInt::B)
1802 Объявляет — TEnumAsByte<ENamespaceEnumByte::Type>* NamespaceEnumByte = UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<TEnumAsByte<ENamespaceEnumByte::Type>>( Value.NamespaceEnumByte.GetInternalPropertyRef(), InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0]);
1807 Вызывает AITEST_TRUE(TEXT("NamespaceEnumByte"), NamespaceEnumByte != nullptr)
1808 Вызывает AITEST_TRUE(TEXT("Value"), *NamespaceEnumByte == ENamespaceEnumByte::B)
1810 Объявляет — TEnumAsByte<EEnumByte>* EnumByte = UE::StateTree::PropertyRefHelpers::GetMutablePtrToProperty<TEnumAsByte<EEnumByte>>( Value.EnumByte.GetInternalPropertyRef(), InstanceData.GetMutableStorage(), nullptr, InstanceData.GetExecutionState()->ActiveFrames[0]);
1815 Вызывает AITEST_TRUE(TEXT("EnumByte"), EnumByte != nullptr)
1816 Вызывает CA_ASSUME(EnumByte)
1817 Вызывает AITEST_TRUE(TEXT("Value"), *EnumByte == EEnumByte::EEnumByte_B)
1821 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1822 Вызывает Exec.Stop()
1826 Возвращает true
```

<a id="sym-753954"></a>

## UE::StateTree::Tests::FStateTreeTest_OutputBinding::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 1833 · function

```
bool UE::StateTree::Tests::FStateTreeTest_OutputBinding::InstantTest()
```

AST · строки 1833–2006

```
1838 Объявляет — FStateTreeCompilerLog Log;
1840 Объявляет — int32 Value = 0;
1841 Объявляет — UStateTree& StateTree = NewStateTree();
1843 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1846 Объявляет — FInstancedPropertyBag& GlobalPropertyBag = GetRootPropertyBag(EditorData);
1847 Вызывает GlobalPropertyBag.AddProperty("Int1Param", EPropertyBagPropertyType::Int32)
1848 Вызывает GlobalPropertyBag.AddProperty("Int2Param", EPropertyBagPropertyType::Int32)
1849 Вызывает GlobalPropertyBag.AddProperty("IntWrapperParam", EPropertyBagPropertyType::Struct, FIntWrapper::StaticStruct())
1850 Вызывает GlobalPropertyBag.AddContainerProperty("IntWrapperArrayParam", EPropertyBagContainerType::Array, EPropertyBagPropertyType::Struct, FIntWrapper::StaticStruct())
1852 Объявляет — TStateTreeEditorNode<FTestTask_OutputBindingsTask>& TaskA = EditorData.AddGlobalTask<FTestTask_OutputBindingsTask>("Tree1GlobalTaskA");
1853 Записывает в TaskA.GetInstanceData().OutputBool значение static_cast<bool>(++Value)
1854 Записывает в TaskA.GetInstanceData().OutputInt значение { ++Value }
1855 Записывает в TaskA.GetInstanceData().OutputIntWrapper значение { ++Value }
1856 Записывает в TaskA.GetInstanceData().OutputIntWrapperArray значение TArray<FIntWrapper>()
1857 Вызывает TaskA.GetInstanceData().OutputIntWrapperArray.Append({ {++Value}, {++Value}, {++Value} })
1859 Вызывает EditorData.GetPropertyEditorBindings()->AddOutputBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Int1Param")), FPropertyBindingPath(TaskA.ID, TEXT("OutputBool")))
1863 Вызывает EditorData.GetPropertyEditorBindings()->AddOutputBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Int2Param")), FPropertyBindingPath(TaskA.ID, TEXT("OutputInt")))
1867 Вызывает EditorData.GetPropertyEditorBindings()->AddOutputBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("IntWrapperParam")), FPropertyBindingPath(TaskA.ID, TEXT("OutputIntWrapper")))
1871 Вызывает EditorData.GetPropertyEditorBindings()->AddOutputBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("IntWrapperArrayParam")), FPropertyBindingPath(TaskA.ID, TEXT("OutputIntWrapperArray")))
1875 Вызывает EditorData.GetPropertyEditorBindings()->AddBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Int1Param")), FPropertyBindingPath(TaskA.ID, TEXT("InputIntA")))
1879 Вызывает EditorData.GetPropertyEditorBindings()->AddBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("Int2Param")), FPropertyBindingPath(TaskA.ID, TEXT("InputIntB")))
1883 Вызывает EditorData.GetPropertyEditorBindings()->AddBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("IntWrapperParam")), FPropertyBindingPath(TaskA.ID, TEXT("InputIntWrapper")))
1887 Вызывает EditorData.GetPropertyEditorBindings()->AddBinding( FPropertyBindingPath(EditorData.GetRootParametersGuid(), TEXT("IntWrapperArrayParam")), FPropertyBindingPath(TaskA.ID, TEXT("InputIntWrapperArray")))
1892 Объявляет — auto& RootState = EditorData.AddSubTree(TEXT("Root"));
1893 Объявляет — auto& RootPropertyBag = const_cast<FInstancedPropertyBag&>(*RootState.GetDefaultParameters());
1894 Вызывает RootState.Parameters.Parameters.AddProperty("IntParam", EPropertyBagPropertyType::Int32)
1896 Объявляет — TStateTreeEditorNode<FTestTask_OutputBindingsTask>& TaskB = RootState.AddTask<FTestTask_OutputBindingsTask>("Tree1RootTaskB");
1897 Записывает в TaskB.GetInstanceData().OutputBool значение static_cast<bool>(++Value)
1898 Записывает в TaskB.GetInstanceData().OutputInt значение { ++Value }
1899 Записывает в TaskB.GetInstanceData().OutputIntWrapper значение { ++Value }
1900 Записывает в TaskB.GetInstanceData().OutputIntWrapperArray значение TArray<FIntWrapper>()
1901 Вызывает TaskB.GetInstanceData().OutputIntWrapperArray.Append({ {++Value}, {++Value}, {++Value} })
1903 Объявляет — FPropertyBindingPath Path;
1904 Вызывает Path.SetStructID(TaskB.ID)
1905 Вызывает Path.FromString(TEXT("OutputIntWrapperArray[1].Value"))
1906 Вызывает EditorData.GetPropertyEditorBindings()->AddOutputBinding( FPropertyBindingPath(RootState.Parameters.ID, TEXT("IntParam")), Path)
1910 Вызывает EditorData.GetPropertyEditorBindings()->AddBinding( FPropertyBindingPath(RootState.Parameters.ID, TEXT("IntParam")), FPropertyBindingPath(TaskB.ID, TEXT("InputIntA")))
1917 Объявляет — FStateTreeCompiler Compiler(Log);
1918 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1919 Вызывает AITEST_TRUE(TEXT("StateTree2 should get compiled"), bResult)
1924 Объявляет — constexpr EPropertyCopyType OutputBoolToIntCopyType = EPropertyCopyType::PromoteBoolToInt32;
1925 Объявляет — constexpr int32 OutputBoolToIntCopySize = 0;
1926 Объявляет — constexpr EPropertyCopyType OutputIntToIntCopyType = EPropertyCopyType::CopyPlain;
1927 Объявляет — constexpr int32 OutputIntToIntCopySize = sizeof(int32);
1928 Объявляет — constexpr EPropertyCopyType OutputIntWrapperToIntWrapperCopyType = EPropertyCopyType::CopyStruct;
1929 Объявляет — constexpr int32 OutputIntWrapperToIntWrapperCopySize = 0;
1930 Объявляет — constexpr EPropertyCopyType OutputIntWrapperArrayToIntWrapperArrayCopyType = EPropertyCopyType::CopyComplex;
1931 Объявляет — constexpr int32 OutputIntWrapperArrayToIntWrapperArrayCopySize = 0;
1933 Объявляет — constexpr int32 TaskAOutputBindingBatchIndex = 1;
1934 Объявляет — TConstArrayView<FPropertyBindingCopyInfo> TaskAOutputBindingsCopyInfo = StateTree.GetPropertyBindings().Super::GetBatchCopies(FStateTreeIndex16(TaskAOutputBindingBatchIndex));
1935 Вызывает AITEST_TRUE(TEXT("TaskA should have 4 output bindings"), TaskAOutputBindingsCopyInfo.Num() == 4)
1938 Объявляет — constexpr int32 TaskAOutputBoolBindingIndex = 0;
1939 Объявляет — constexpr int32 TaskAOutputIntBindingIndex = 1;
1940 Объявляет — constexpr int32 TaskAOutputIntWrapperBindingIndex = 2;
1941 Объявляет — constexpr int32 TaskAOutputIntWrapperArrayBindingIndex = 3;
1943 Вызывает AITEST_TRUE(TEXT("TaskA Copy Info should have been resolved correctly"), TaskAOutputBindingsCopyInfo[TaskAOutputBoolBindingIndex].Type == OutputBoolToIntCopyType && TaskAOutputBindingsCopyInfo[TaskAOutputBoolBindingIndex].CopySize == OutputBoolToIntCopySize)
1946 Вызывает AITEST_TRUE(TEXT("TaskA Copy Info should have been resolved correctly"), TaskAOutputBindingsCopyInfo[TaskAOutputIntBindingIndex].Type == OutputIntToIntCopyType && TaskAOutputBindingsCopyInfo[TaskAOutputIntBindingIndex].CopySize == OutputIntToIntCopySize)
1949 Вызывает AITEST_TRUE(TEXT("TaskA Copy Info should have been resolved correctly"), TaskAOutputBindingsCopyInfo[TaskAOutputIntWrapperBindingIndex].Type == OutputIntWrapperToIntWrapperCopyType && TaskAOutputBindingsCopyInfo[TaskAOutputIntWrapperBindingIndex].CopySize == OutputIntWrapperToIntWrapperCopySize)
1952 Вызывает AITEST_TRUE(TEXT("TaskA Copy Info should have been resolved correctly"), TaskAOutputBindingsCopyInfo[TaskAOutputIntWrapperArrayBindingIndex].Type == OutputIntWrapperArrayToIntWrapperArrayCopyType && TaskAOutputBindingsCopyInfo[TaskAOutputIntWrapperArrayBindingIndex].CopySize == OutputIntWrapperArrayToIntWrapperArrayCopySize)
1956 Объявляет — constexpr int32 TaskBOutputBindingBatchIndex = 3;
1957 Объявляет — TConstArrayView<FPropertyBindingCopyInfo> TaskBOutputBindingsCopyInfo = StateTree.GetPropertyBindings().Super::GetBatchCopies(FStateTreeIndex16(TaskBOutputBindingBatchIndex));
1958 Вызывает AITEST_TRUE(TEXT("TaskB should have 1 output bindings"), TaskBOutputBindingsCopyInfo.Num() == 1)
1960 Объявляет — constexpr int32 TaskBOutputBindingIndex = 0;
1962 Вызывает AITEST_TRUE(TEXT("TaskB Copy Info should have been resolved correctly"), TaskBOutputBindingsCopyInfo[TaskBOutputBindingIndex].Type == OutputIntToIntCopyType && TaskBOutputBindingsCopyInfo[TaskBOutputBindingIndex].CopySize == OutputIntToIntCopySize)
1967 Объявляет — FStateTreeInstanceData InstanceData;
1968 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1970 Объявляет — const bool bInitSucceeded = Exec.IsValid();
1971 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
1973 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Unset;
1975 Записывает в Status значение Exec.Start()
1977 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
1978 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Root"))
1980 Объявляет — constexpr int32 TaskAInstanceDataIndex = 0;
1981 Объявляет — constexpr int32 TaskBInstanceDataIndex = 2;
1982 Объявляет — const auto& TaskAInstanceData = InstanceData.GetStruct(TaskAInstanceDataIndex).Get<const FTestTask_OutputBindingsTaskInstanceData>();
1983 Объявляет — const auto& TaskBInstanceData = InstanceData.GetStruct(TaskBInstanceDataIndex).Get<const FTestTask_OutputBindingsTaskInstanceData>();
1985 Вызывает Exec.LogClear()
1987 Записывает в Status значение Exec.Tick(1.0f)
1988 Вызывает AITEST_EQUAL(TEXT("2nd Tick should complete with Running"), Status, EStateTreeRunStatus::Running)
1989 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Root"))
1991 Вызывает AITEST_TRUE(TEXT("Task A pushed output values to parameters successfully."), TaskAInstanceData.InputIntA == 1 && TaskAInstanceData.InputIntB == 2 && TaskAInstanceData.InputIntWrapper.Value == 3 && TaskAInstanceData.InputIntWrapperArray == TArray<FIntWrapper>({{4}, { 5 }, { 6 }}) )
1998 Вызывает AITEST_TRUE(TEXT("Task B pushed output values to parameters successfully."), TaskBInstanceData.InputIntA == 11)
2000 Вызывает Exec.LogClear()
2002 Вызывает Exec.Stop()
2005 Возвращает true
```

<a id="sym-753955"></a>

## UE::StateTree::Tests::FStateTreeTest_SubtreeParameter::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 2012 · function

```
bool UE::StateTree::Tests::FStateTreeTest_SubtreeParameter::InstantTest()
```

AST · строки 2012–2088

```
2018 Объявляет — auto AddIntPropertyToPropertyBag = [](FInstancedPropertyBag& PropertyBag, FName VarName, int32 DefaultValue) { PropertyBag.AddProperty(VarName, EPropertyBagPropertyType::Int32); PropertyBag.SetValueInt32(VarName, DefaultValue); return PropertyBag.FindPropertyDescByName(VarName)->ID; };
2025 Объявляет — UStateTree& StateTree = NewStateTree();
2027 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
2029 Объявляет — auto& RootState = EditorData.AddSubTree(TEXT("Root"));
2031 Объявляет — FGuid SubtreeAIntID;
2032 Объявляет — auto& SubtreeA = EditorData.AddSubTree(TEXT("SubtreeA"));
2034 Записывает в SubtreeA.Type значение EStateTreeStateType::Subtree
2035 Записывает в SubtreeAIntID значение AddIntPropertyToPropertyBag(SubtreeA.Parameters.Parameters, TEXT("SubtreeAInt"), 10)
2036 Объявляет — TStateTreeEditorNode<FTestCondition_PrintValue>& ConditionANode = SubtreeA.AddEnterCondition<FTestCondition_PrintValue>(TEXT("ConditionA"));
2037 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(SubtreeA.Parameters.ID, TEXT("SubtreeAInt")), FPropertyBindingPath(ConditionANode.ID, TEXT("Value")) )
2041 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& TaskANode = SubtreeA.AddTask<FTestTask_PrintValue>(TEXT("TaskA"));
2042 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(SubtreeA.Parameters.ID, TEXT("SubtreeAInt")), FPropertyBindingPath(TaskANode.ID, TEXT("Value")) )
2048 Объявляет — auto& LinkedState = RootState.AddChildState(TEXT("LinkedState"), EStateTreeStateType::Linked);
2049 Вызывает LinkedState.SetLinkedState(SubtreeA.GetLinkToState())
2050 Объявляет — constexpr bool bIsOverridden = true;
2051 Вызывает LinkedState.SetParametersPropertyOverridden(SubtreeAIntID, bIsOverridden)
2052 Вызывает LinkedState.Parameters.Parameters.SetValueInt32(TEXT("SubtreeAInt"), 30)
2056 Объявляет — FStateTreeCompilerLog Log;
2057 Объявляет — FStateTreeCompiler Compiler(Log);
2058 Объявляет — const bool bResult = Compiler.Compile(StateTree);
2059 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
2063 Объявляет — FStateTreeInstanceData InstanceData;
2064 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
2066 Объявляет — const bool bInitSucceeded = Exec.IsValid();
2067 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
2069 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Unset;
2071 Записывает в Status значение Exec.Start()
2073 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
2074 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Root", "LinkedState", "SubtreeA"))
2076 Вызывает AITEST_TRUE(TEXT("Conditions should correctly update bindings from temporary data"), Exec.Expect("ConditionA", TEXT("TestCondition30")))
2079 Вызывает AITEST_TRUE(TEXT("Tasks should correctly update bindings from instance data"), Exec.Expect("TaskA", TEXT("EnterState30")))
2082 Вызывает Exec.LogClear()
2084 Вызывает Exec.Stop()
2087 Возвращает true
```

<a id="sym-753956"></a>

## UE::StateTree::Tests::FStateTreeTest_SubtreeParameter::InstantTest::__anonc980efba0f02

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 2019 · function

```
UE::StateTree::Tests::FStateTreeTest_SubtreeParameter::InstantTest::__anonc980efba0f02(FInstancedPropertyBag& PropertyBag, FName VarName, int32 DefaultValue)
```

Лямбда AST · строки 2019–2023

```
2018 Захват лямбды — []
2020 Вызывает PropertyBag.AddProperty(VarName, EPropertyBagPropertyType::Int32)
2021 Вызывает PropertyBag.SetValueInt32(VarName, DefaultValue)
2022 Возвращает PropertyBag.FindPropertyDescByName(VarName)->ID
```

<a id="sym-753957"></a>

## UE::StateTree::Tests::FStateTreeTest_GlobalInstanceData::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 2094 · function

```
bool UE::StateTree::Tests::FStateTreeTest_GlobalInstanceData::InstantTest()
```

AST · строки 2094–2183

```
2103 Объявляет — UStateTree& StateTree = NewStateTree();
2105 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
2107 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& GlobalTask = EditorData.AddGlobalTask<FTestTask_PrintValue>(TEXT("GlobalTask"));
2108 Записывает в GlobalTask.GetInstanceData().Value значение 10
2110 Объявляет — auto AddStateConditionAndTask = [&EditorData, &GlobalTask](UStateTreeState& InState, const FName InConditionName, const FName InTaskName) { TStateTreeEditorNode<FTestCondition_PrintValue>& ConditionNode = InState.AddEnterCondition<FTestCondition_PrintValue>(InConditionName); EditorData.AddPropertyBinding( FPropertyBindingPath(GlobalTask.ID, TEXT("Value")), FPropertyBindingPath(ConditionNode.ID, TEXT("Value")) ); TStateTreeEditorNode<FTestTask_PrintValue>& TaskNode = InState.AddTask<FTestTask_PrintValue>(InTaskName); EditorData.AddPropertyBinding( FPropertyBindingPath(GlobalTask.ID, TEXT("Value")), FPropertyBindingPath(TaskNode.ID, TEXT("Value")) ); };
2124 Объявляет — auto& RootState = EditorData.AddSubTree(TEXT("Root"));
2126 Вызывает AddStateConditionAndTask(RootState, TEXT("RootCondition"), TEXT("RootTask"))
2128 Объявляет — auto& SubtreeA = EditorData.AddSubTree(TEXT("SubtreeA"));
2130 Записывает в SubtreeA.Type значение EStateTreeStateType::Subtree
2131 Вызывает AddStateConditionAndTask(SubtreeA, TEXT("ConditionA"), TEXT("TaskA"))
2133 Объявляет — auto& SubtreeB = EditorData.AddSubTree(TEXT("SubtreeB"));
2135 Записывает в SubtreeB.Type значение EStateTreeStateType::Subtree
2136 Вызывает AddStateConditionAndTask(SubtreeB, TEXT("ConditionB"), TEXT("TaskB"))
2139 Объявляет — auto& LinkedStateA = RootState.AddChildState(TEXT("LinkedStateA"), EStateTreeStateType::Linked);
2140 Вызывает LinkedStateA.SetLinkedState(SubtreeA.GetLinkToState())
2142 Объявляет — auto& LinkedStateB = SubtreeA.AddChildState(TEXT("LinkedStateB"), EStateTreeStateType::Linked);
2143 Вызывает LinkedStateB.SetLinkedState(SubtreeB.GetLinkToState())
2147 Объявляет — FStateTreeCompilerLog Log;
2148 Объявляет — FStateTreeCompiler Compiler(Log);
2149 Объявляет — const bool bResult = Compiler.Compile(StateTree);
2150 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
2154 Объявляет — FStateTreeInstanceData InstanceData;
2155 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
2157 Объявляет — const bool bInitSucceeded = Exec.IsValid();
2158 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
2160 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Unset;
2162 Записывает в Status значение Exec.Start()
2164 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
2165 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Root", "LinkedStateA", "SubtreeA", "LinkedStateB", "SubtreeB"))
2167 Вызывает AITEST_TRUE(TEXT("Conditions should correctly update bindings from temporary data"), Exec.Expect("RootCondition", TEXT("TestCondition10")) .Then("ConditionA", TEXT("TestCondition10")) .Then("ConditionB", TEXT("TestCondition10")))
2172 Вызывает AITEST_TRUE(TEXT("Tasks should correctly update bindings from instance data"), Exec.Expect("RootTask", TEXT("EnterState10")) .Then("TaskA", TEXT("EnterState10")) .Then("TaskB", TEXT("EnterState10")))
2177 Вызывает Exec.LogClear()
2179 Вызывает Exec.Stop()
2182 Возвращает true
```

<a id="sym-753958"></a>

## UE::StateTree::Tests::FStateTreeTest_GlobalInstanceData::InstantTest::__anonc980efba1002

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 2111 · function

```
UE::StateTree::Tests::FStateTreeTest_GlobalInstanceData::InstantTest::__anonc980efba1002(UStateTreeState& InState, const FName InConditionName, const FName InTaskName)
```

Лямбда AST · строки 2111–2122

```
2110 Захват лямбды — [&EditorData, &GlobalTask]
2112 Объявляет — TStateTreeEditorNode<FTestCondition_PrintValue>& ConditionNode = InState.AddEnterCondition<FTestCondition_PrintValue>(InConditionName);
2113 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(GlobalTask.ID, TEXT("Value")), FPropertyBindingPath(ConditionNode.ID, TEXT("Value")) )
2117 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& TaskNode = InState.AddTask<FTestTask_PrintValue>(InTaskName);
2118 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(GlobalTask.ID, TEXT("Value")), FPropertyBindingPath(TaskNode.ID, TEXT("Value")) )
```

<a id="sym-753959"></a>

## UE::StateTree::Tests::FStateTreeTest_GlobalParameter::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 2189 · function

```
bool UE::StateTree::Tests::FStateTreeTest_GlobalParameter::InstantTest()
```

AST · строки 2189–2319

```
2201 Объявляет — auto AddIntPropertyToPropertyBag = [](FInstancedPropertyBag& PropertyBag, FName VarName, int32 DefaultValue) { PropertyBag.AddProperty(VarName, EPropertyBagPropertyType::Int32); PropertyBag.SetValueInt32(VarName, DefaultValue); return PropertyBag.FindPropertyDescByName(VarName)->ID; };
2208 Объявляет — auto AddStateConditionAndTask = [](UStateTreeEditorData& InEditorData, UStateTreeState& InState, const FName InConditionName, const FName InTaskName, const FName InRootParameterName) { TStateTreeEditorNode<FTestCondition_PrintValue>& ConditionNode = InState.AddEnterCondition<FTestCondition_PrintValue>(InConditionName); InEditorData.AddPropertyBinding( FPropertyBindingPath(InEditorData.GetRootParametersGuid(), InRootParameterName), FPropertyBindingPath(ConditionNode.ID, TEXT("Value")) ); TStateTreeEditorNode<FTestTask_PrintValue>& TaskNode = InState.AddTask<FTestTask_PrintValue>(InTaskName); InEditorData.AddPropertyBinding( FPropertyBindingPath(InEditorData.GetRootParametersGuid(), InRootParameterName), FPropertyBindingPath(TaskNode.ID, TEXT("Value")) ); };
2222 Объявляет — UStateTree& StateTreeC = NewStateTree();
2224 Объявляет — UStateTreeEditorData& EditorDataC = *Cast<UStateTreeEditorData>(StateTreeC.EditorData);
2226 Вызывает AddIntPropertyToPropertyBag(const_cast<FInstancedPropertyBag&>(EditorDataC.GetRootParametersPropertyBag()), TEXT("TreeCInt32"), 20)
2228 Объявляет — auto& RootCState = EditorDataC.AddSubTree(TEXT("RootC"));
2230 Вызывает AddStateConditionAndTask(EditorDataC, RootCState, TEXT("ConditionC"), TEXT("TaskC"), TEXT("TreeCInt32"))
2233 Объявляет — auto& SubtreeDState = EditorDataC.AddSubTree(TEXT("SubtreeD"));
2235 Записывает в SubtreeDState.Type значение EStateTreeStateType::Subtree
2236 Вызывает AddStateConditionAndTask(EditorDataC, SubtreeDState, TEXT("ConditionD"), TEXT("TaskD"), TEXT("TreeCInt32"))
2239 Объявляет — auto& LinkedStateD = RootCState.AddChildState(TEXT("LinkedStateD"), EStateTreeStateType::Linked);
2240 Вызывает LinkedStateD.SetLinkedState(SubtreeDState.GetLinkToState())
2245 Объявляет — FStateTreeCompilerLog Log;
2246 Объявляет — FStateTreeCompiler Compiler(Log);
2247 Объявляет — const bool bResult = Compiler.Compile(StateTreeC);
2248 Вызывает AITEST_TRUE(TEXT("StateTreeC should get compiled"), bResult)
2251 Объявляет — UStateTree& StateTreeA = NewStateTree();
2253 Объявляет — UStateTreeEditorData& EditorDataA = *Cast<UStateTreeEditorData>(StateTreeA.EditorData);
2255 Вызывает AddIntPropertyToPropertyBag(const_cast<FInstancedPropertyBag&>(EditorDataA.GetRootParametersPropertyBag()), TEXT("TreeAInt32"), 10)
2257 Объявляет — auto& RootAState = EditorDataA.AddSubTree(TEXT("RootA"));
2259 Вызывает AddStateConditionAndTask(EditorDataA, RootAState, TEXT("ConditionA"), TEXT("TaskA"), TEXT("TreeAInt32"))
2262 Объявляет — auto& SubtreeB = EditorDataA.AddSubTree(TEXT("SubtreeB"));
2264 Записывает в SubtreeB.Type значение EStateTreeStateType::Subtree
2265 Вызывает AddStateConditionAndTask(EditorDataA, SubtreeB, TEXT("ConditionB"), TEXT("TaskB"), TEXT("TreeAInt32"))
2268 Объявляет — auto& LinkedAssetStateC = SubtreeB.AddChildState(TEXT("LinkedAssetStateC"), EStateTreeStateType::LinkedAsset);
2270 Вызывает LinkedAssetStateC.SetLinkedStateAsset(&StateTreeC)
2273 Объявляет — auto& LinkedStateB = RootAState.AddChildState(TEXT("LinkedStateB"), EStateTreeStateType::Linked);
2275 Вызывает LinkedStateB.SetLinkedState(SubtreeB.GetLinkToState())
2281 Объявляет — FStateTreeCompilerLog Log;
2282 Объявляет — FStateTreeCompiler Compiler(Log);
2283 Объявляет — const bool bResult = Compiler.Compile(StateTreeA);
2284 Вызывает AITEST_TRUE(TEXT("StateTreeA should get compiled"), bResult)
2288 Объявляет — FStateTreeInstanceData InstanceData;
2289 Объявляет — FTestStateTreeExecutionContext Exec(StateTreeA, StateTreeA, InstanceData);
2291 Объявляет — const bool bInitSucceeded = Exec.IsValid();
2292 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
2294 Объявляет — EStateTreeRunStatus Status = EStateTreeRunStatus::Unset;
2296 Записывает в Status значение Exec.Start()
2298 Вызывает AITEST_EQUAL(TEXT("Start should complete with Running"), Status, EStateTreeRunStatus::Running)
2299 Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("RootA", "LinkedStateB", "SubtreeB", "LinkedAssetStateC", "RootC", "LinkedStateD", "SubtreeD"))
2301 Вызывает AITEST_TRUE(TEXT("Conditions should correctly update bindings from temporary data"), Exec.Expect("ConditionA", TEXT("TestCondition10")) .Then("ConditionB", TEXT("TestCondition10")) .Then("ConditionC", TEXT("TestCondition20")) .Then("ConditionD", TEXT("TestCondition20")))
2307 Вызывает AITEST_TRUE(TEXT("Tasks should correctly update bindings from instance data"), Exec.Expect("TaskA", TEXT("EnterState10")) .Then("TaskB", TEXT("EnterState10")) .Then("TaskC", TEXT("EnterState20")) .Then("TaskD", TEXT("EnterState20")))
2313 Вызывает Exec.LogClear()
2315 Вызывает Exec.Stop()
2318 Возвращает true
```

<a id="sym-753960"></a>

## UE::StateTree::Tests::FStateTreeTest_GlobalParameter::InstantTest::__anonc980efba1102

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 2202 · function

```
UE::StateTree::Tests::FStateTreeTest_GlobalParameter::InstantTest::__anonc980efba1102(FInstancedPropertyBag& PropertyBag, FName VarName, int32 DefaultValue)
```

Лямбда AST · строки 2202–2206

```
2201 Захват лямбды — []
2203 Вызывает PropertyBag.AddProperty(VarName, EPropertyBagPropertyType::Int32)
2204 Вызывает PropertyBag.SetValueInt32(VarName, DefaultValue)
2205 Возвращает PropertyBag.FindPropertyDescByName(VarName)->ID
```

<a id="sym-753961"></a>

## UE::StateTree::Tests::FStateTreeTest_GlobalParameter::InstantTest::__anonc980efba1202

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeBindingTest.cpp, строка 2209 · function

```
UE::StateTree::Tests::FStateTreeTest_GlobalParameter::InstantTest::__anonc980efba1202(UStateTreeEditorData& InEditorData, UStateTreeState& InState, const FName InConditionName, const FName InTaskName, const FName InRootParameterName)
```

Лямбда AST · строки 2209–2220

```
2208 Захват лямбды — []
2210 Объявляет — TStateTreeEditorNode<FTestCondition_PrintValue>& ConditionNode = InState.AddEnterCondition<FTestCondition_PrintValue>(InConditionName);
2211 Вызывает InEditorData.AddPropertyBinding( FPropertyBindingPath(InEditorData.GetRootParametersGuid(), InRootParameterName), FPropertyBindingPath(ConditionNode.ID, TEXT("Value")) )
2215 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& TaskNode = InState.AddTask<FTestTask_PrintValue>(InTaskName);
2216 Вызывает InEditorData.AddPropertyBinding( FPropertyBindingPath(InEditorData.GetRootParametersGuid(), InRootParameterName), FPropertyBindingPath(TaskNode.ID, TEXT("Value")) )
```

<a id="sym-753962"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ConcurrentListeners::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 22 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_ConcurrentListeners::InstantTest()
```

AST · строки 22–64

```
24 Объявляет — UStateTree& StateTree = NewStateTree();
25 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
26 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
28 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName("DispatcherTask"));
29 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTaskA = Root.AddTask<FTestTask_ListenDelegate>(FName("ListenerTaskA"));
30 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTaskB = Root.AddTask<FTestTask_ListenDelegate>(FName("ListenerTaskB"));
32 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), ListenerTaskB, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
33 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), ListenerTaskA, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
35 Объявляет — FStateTreeCompilerLog Log;
36 Объявляет — FStateTreeCompiler Compiler(Log);
37 Объявляет — const bool bResult = Compiler.Compile(StateTree);
38 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
40 Объявляет — FStateTreeInstanceData InstanceData;
41 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
42 Объявляет — const bool bInitSucceeded = Exec.IsValid();
43 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
45 Вызывает Exec.Start()
46 Вызывает AITEST_FALSE(TEXT("StateTree ListenerTaskA should not trigger."), Exec.Expect(ListenerTaskA.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
47 Вызывает AITEST_FALSE(TEXT("StateTree ListenerTaskB should not trigger."), Exec.Expect(ListenerTaskB.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
48 Вызывает Exec.LogClear()
50 Вызывает Exec.Tick(0.1f)
51 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskA should be triggered once."), Exec.Expect(ListenerTaskA.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
52 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskB should be triggered once."), Exec.Expect(ListenerTaskB.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
54 Вызывает Exec.LogClear()
56 Вызывает Exec.Tick(0.1f)
57 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskA should be triggered twice."), Exec.Expect(ListenerTaskA.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 2)))
58 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskB should be triggered twice."), Exec.Expect(ListenerTaskB.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 2)))
59 Вызывает Exec.LogClear()
61 Вызывает Exec.Stop()
63 Возвращает true
```

<a id="sym-753963"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_MutuallyExclusiveListeners::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 70 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_MutuallyExclusiveListeners::InstantTest()
```

AST · строки 70–122

```
72 Объявляет — UStateTree& StateTree = NewStateTree();
73 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
74 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
76 Объявляет — UStateTreeState& StateA = Root.AddChildState("A");
77 Объявляет — UStateTreeState& StateB = Root.AddChildState("B");
79 Вызывает StateA.AddTransition(EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionType::GotoState, &StateB)
80 Вызывает StateB.AddTransition(EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionType::GotoState, &StateA)
82 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask")));
83 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTaskA0 = StateA.AddTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTaskA0")));
84 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTaskA1 = StateA.AddTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTaskA1")));
85 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTaskB = StateB.AddTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTaskB")));
87 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), ListenerTaskA0, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
88 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), ListenerTaskA1, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
89 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), ListenerTaskB, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
91 Объявляет — FStateTreeCompilerLog Log;
92 Объявляет — FStateTreeCompiler Compiler(Log);
93 Объявляет — const bool bResult = Compiler.Compile(StateTree);
94 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
96 Объявляет — FStateTreeInstanceData InstanceData;
97 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
98 Объявляет — const bool bInitSucceeded = Exec.IsValid();
99 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
101 Вызывает Exec.Start()
102 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/A"), Exec.ExpectInActiveStates(Root.Name, StateA.Name))
103 Вызывает Exec.LogClear()
105 Вызывает Exec.Tick(0.1f)
106 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskA0 should be triggered once"), Exec.Expect(ListenerTaskA0.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
107 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskA1 should be triggered once"), Exec.Expect(ListenerTaskA1.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
108 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskB shouldn't be triggered."), !Exec.Expect(ListenerTaskB.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
109 Вызывает AITEST_TRUE("StateTree Active States should be in Root/B", Exec.ExpectInActiveStates(Root.Name, StateB.Name))
110 Вызывает Exec.LogClear()
112 Вызывает Exec.Tick(0.1f)
113 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskB should be triggered once"), Exec.Expect(ListenerTaskB.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
114 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskA0 shouldn't be triggered."), !Exec.Expect(ListenerTaskA0.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
115 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTaskA1 shouldn't be triggered."), !Exec.Expect(ListenerTaskA1.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
116 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/A"), Exec.ExpectInActiveStates(Root.Name, StateA.Name))
117 Вызывает Exec.LogClear()
119 Вызывает Exec.Stop()
121 Возвращает true
```

<a id="sym-753964"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_Transitions::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 128 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_Transitions::InstantTest()
```

AST · строки 128–171

```
130 Объявляет — UStateTree& StateTree = NewStateTree();
131 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
132 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
134 Объявляет — UStateTreeState& StateA = Root.AddChildState("A");
135 Объявляет — UStateTreeState& StateB = Root.AddChildState("B");
137 Объявляет — FStateTreeTransition& TransitionAToB = StateA.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::GotoState, &StateB);
138 Объявляет — FStateTreeTransition& TransitionBToA = StateB.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::GotoState, &StateA);
140 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask0 = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask0")));
141 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask1 = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask1")));
143 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(DispatcherTask0.ID, GET_MEMBER_NAME_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate)), FPropertyBindingPath(TransitionAToB.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)))
144 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(DispatcherTask1.ID, GET_MEMBER_NAME_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate)), FPropertyBindingPath(TransitionBToA.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)))
146 Объявляет — FStateTreeCompilerLog Log;
147 Объявляет — FStateTreeCompiler Compiler(Log);
148 Объявляет — const bool bResult = Compiler.Compile(StateTree);
149 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
151 Объявляет — FStateTreeInstanceData InstanceData;
152 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
153 Объявляет — const bool bInitSucceeded = Exec.IsValid();
154 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
156 Вызывает Exec.Start()
157 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/A"), Exec.ExpectInActiveStates(Root.Name, StateA.Name))
158 Вызывает Exec.LogClear()
160 Вызывает Exec.Tick(0.1f)
161 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/B"), Exec.ExpectInActiveStates(Root.Name, StateB.Name))
162 Вызывает Exec.LogClear()
164 Вызывает Exec.Tick(0.1f)
165 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/A"), Exec.ExpectInActiveStates(Root.Name, StateA.Name))
166 Вызывает Exec.LogClear()
168 Вызывает Exec.Stop()
170 Возвращает true
```

<a id="sym-753965"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_BroadcastingInTransitionsTick::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 177 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_BroadcastingInTransitionsTick::InstantTest()
```

AST · строки 177–216

```
179 Объявляет — UStateTree& StateTree = NewStateTree();
180 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
181 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
183 Объявляет — UStateTreeState& StateA = Root.AddChildState("A");
184 Объявляет — UStateTreeState& StateB = Root.AddChildState("B");
186 Объявляет — FStateTreeTransition& TransitionAToA = StateA.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::GotoState, &StateA);
187 Объявляет — FStateTreeTransition& TransitionRootToB = Root.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::GotoState, &StateB);
189 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask0 = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask0")));
190 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask1 = StateA.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask1")));
192 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(DispatcherTask0.ID, GET_MEMBER_NAME_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate)), FPropertyBindingPath(TransitionAToA.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)))
193 Вызывает EditorData.AddPropertyBinding(FPropertyBindingPath(DispatcherTask1.ID, GET_MEMBER_NAME_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnExitDelegate)), FPropertyBindingPath(TransitionRootToB.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)))
195 Объявляет — FStateTreeCompilerLog Log;
196 Объявляет — FStateTreeCompiler Compiler(Log);
197 Объявляет — const bool bResult = Compiler.Compile(StateTree);
198 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
200 Объявляет — FStateTreeInstanceData InstanceData;
201 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
202 Объявляет — const bool bInitSucceeded = Exec.IsValid();
203 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
205 Вызывает Exec.Start()
206 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/A"), Exec.ExpectInActiveStates(Root.Name, StateA.Name))
207 Вызывает Exec.LogClear()
209 Вызывает Exec.Tick(0.1f)
210 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/B"), Exec.ExpectInActiveStates(Root.Name, StateB.Name))
211 Вызывает Exec.LogClear()
213 Вызывает Exec.Stop()
215 Возвращает true
```

<a id="sym-753966"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_Rebroadcasting::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 222 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_Rebroadcasting::InstantTest()
```

AST · строки 222–259

```
224 Объявляет — UStateTree& StateTree = NewStateTree();
225 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
226 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
228 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask")));
229 Объявляет — TStateTreeEditorNode<FTestTask_RebroadcastDelegate>& RedispatcherTask = Root.AddTask<FTestTask_RebroadcastDelegate>(FName(TEXT("RedispatcherTask")));
230 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTask = Root.AddTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTask")));
232 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), RedispatcherTask, TEXT("Listener"))
233 Вызывает EditorData.AddPropertyBinding(RedispatcherTask, TEXT("Dispatcher"), ListenerTask, TEXT("Listener"))
235 Объявляет — FStateTreeCompilerLog Log;
236 Объявляет — FStateTreeCompiler Compiler(Log);
237 Объявляет — const bool bResult = Compiler.Compile(StateTree);
238 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
240 Объявляет — FStateTreeInstanceData InstanceData;
241 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
242 Объявляет — const bool bInitSucceeded = Exec.IsValid();
243 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
245 Вызывает Exec.Start()
246 Вызывает Exec.LogClear()
248 Вызывает Exec.Tick(0.1f)
249 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTask should be triggered once."), Exec.Expect(ListenerTask.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
250 Вызывает Exec.LogClear()
252 Вызывает Exec.Tick(0.1f)
253 Вызывает AITEST_TRUE(TEXT("StateTree ListenerTask should be triggered twice."), Exec.Expect(ListenerTask.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 2)))
254 Вызывает Exec.LogClear()
256 Вызывает Exec.Stop()
258 Возвращает true
```

<a id="sym-753967"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_SelfRemoval::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 265 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_SelfRemoval::InstantTest()
```

AST · строки 265–307

```
267 Объявляет — UStateTree& StateTree = NewStateTree();
268 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
269 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
271 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask")));
272 Объявляет — TStateTreeEditorNode<FTestTask_CustomFuncOnDelegate>& CustomFuncTask = Root.AddTask<FTestTask_CustomFuncOnDelegate>(FName(TEXT("CustomFuncTask")));
274 Объявляет — uint32 TriggersCounter = 0;
276 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), CustomFuncTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_CustomFuncOnDelegate_InstanceData, Listener))
277 Записывает в CustomFuncTask.GetNode().CustomFunc значение [&TriggersCounter](const FStateTreeWeakExecutionContext& WeakContext, FStateTreeDelegateListener Listener) { ++TriggersCounter; WeakContext.UnbindDelegate(Listener); }
283 Объявляет — FStateTreeCompilerLog Log;
284 Объявляет — FStateTreeCompiler Compiler(Log);
285 Объявляет — const bool bResult = Compiler.Compile(StateTree);
286 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
288 Объявляет — FStateTreeInstanceData InstanceData;
289 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
290 Объявляет — const bool bInitSucceeded = Exec.IsValid();
291 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
293 Вызывает Exec.Start()
294 Вызывает Exec.LogClear()
296 Вызывает Exec.Tick(0.1f)
297 Вызывает AITEST_EQUAL(TEXT("StateTree Delegate should be triggered once"), TriggersCounter, 1)
298 Вызывает Exec.LogClear()
300 Вызывает Exec.Tick(0.1f)
301 Вызывает AITEST_EQUAL(TEXT("StateTree Delegate should be triggered once"), TriggersCounter, 1)
302 Вызывает Exec.LogClear()
304 Вызывает Exec.Stop()
306 Возвращает true
```

<a id="sym-753968"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_SelfRemoval::InstantTest::__anon436cd0da0102

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 278 · function

```
UE::StateTree::Tests::FStateTreeTest_Delegate_SelfRemoval::InstantTest::__anon436cd0da0102(const FStateTreeWeakExecutionContext& WeakContext, FStateTreeDelegateListener Listener)
```

Лямбда AST · строки 278–281

```
277 Захват лямбды — [&TriggersCounter]
279 Операция — ++TriggersCounter
280 Вызывает WeakContext.UnbindDelegate(Listener)
```

<a id="sym-753969"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_WithoutRemoval::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 313 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_WithoutRemoval::InstantTest()
```

AST · строки 313–356

```
315 Объявляет — UStateTree& StateTree = NewStateTree();
316 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
317 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
319 Объявляет — UStateTreeState& StateA = Root.AddChildState("A");
320 Объявляет — UStateTreeState& StateB = Root.AddChildState("B");
322 Объявляет — FStateTreeTransition& TransitionAToB = StateA.AddTransition(EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionType::GotoState, &StateB);
324 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask")));
325 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTask = StateA.AddTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTask")));
326 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), ListenerTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
327 Записывает в ListenerTask.GetNode().bRemoveOnExit значение false
329 Объявляет — FStateTreeCompilerLog Log;
330 Объявляет — FStateTreeCompiler Compiler(Log);
331 Объявляет — const bool bResult = Compiler.Compile(StateTree);
332 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
334 Объявляет — FStateTreeInstanceData InstanceData;
335 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
336 Объявляет — const bool bInitSucceeded = Exec.IsValid();
337 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
339 Вызывает Exec.Start()
340 Вызывает Exec.LogClear()
341 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/A"), Exec.ExpectInActiveStates(Root.Name, StateA.Name))
343 Вызывает Exec.Tick(0.1f)
344 Вызывает AITEST_TRUE(TEXT("StateTree Delegate should be triggered once."), Exec.Expect(ListenerTask.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
345 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/B"), Exec.ExpectInActiveStates(Root.Name, StateB.Name))
346 Вызывает Exec.LogClear()
348 Вызывает Exec.Tick(0.1f)
349 Вызывает AITEST_FALSE(TEXT("StateTree Delegate shouldn't be triggered again."), Exec.Expect(ListenerTask.GetName()))
350 Вызывает AITEST_TRUE(TEXT("StateTree Active States should be in Root/B"), Exec.ExpectInActiveStates(Root.Name, StateB.Name))
351 Вызывает Exec.LogClear()
353 Вызывает Exec.Stop()
355 Возвращает true
```

<a id="sym-753970"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_GlobalDispatcherAndListener::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 362 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_GlobalDispatcherAndListener::InstantTest()
```

AST · строки 362–400

```
364 Объявляет — UStateTree& StateTree = NewStateTree();
365 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
366 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
367 Объявляет — TStateTreeEditorNode<FTestTask_Stand>& RootTask = Root.AddTask<FTestTask_Stand>();
368 Записывает в RootTask.GetNode().TicksToCompletion значение 100
370 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = EditorData.AddGlobalTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask")));
371 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTask = EditorData.AddGlobalTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTask")));
372 Записывает в ListenerTask.GetNode().bRemoveOnExit значение false
374 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), ListenerTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_CustomFuncOnDelegate_InstanceData, Listener))
376 Объявляет — FStateTreeCompilerLog Log;
377 Объявляет — FStateTreeCompiler Compiler(Log);
378 Объявляет — const bool bResult = Compiler.Compile(StateTree);
379 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
381 Объявляет — FStateTreeInstanceData InstanceData;
382 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
383 Объявляет — const bool bInitSucceeded = Exec.IsValid();
384 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
386 Вызывает Exec.Start()
387 Вызывает Exec.LogClear()
389 Вызывает Exec.Tick(0.1f)
390 Вызывает AITEST_TRUE(TEXT("StateTree Delegate should be triggered once."), Exec.Expect(ListenerTask.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
391 Вызывает Exec.LogClear()
393 Вызывает Exec.Tick(0.1f)
394 Вызывает AITEST_TRUE(TEXT("StateTree Delegate should be triggered twice."), Exec.Expect(ListenerTask.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 2)))
395 Вызывает Exec.LogClear()
397 Вызывает Exec.Stop()
399 Возвращает true
```

<a id="sym-753971"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ListeningToDelegateOnExit::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 406 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_ListeningToDelegateOnExit::InstantTest()
```

AST · строки 406–437

```
408 Объявляет — UStateTree& StateTree = NewStateTree();
409 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
410 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
412 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask")));
413 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTask = Root.AddTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTask")));
414 Записывает в ListenerTask.GetNode().bRemoveOnExit значение false
416 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnExitDelegate), ListenerTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_CustomFuncOnDelegate_InstanceData, Listener))
418 Объявляет — FStateTreeCompilerLog Log;
419 Объявляет — FStateTreeCompiler Compiler(Log);
420 Объявляет — const bool bResult = Compiler.Compile(StateTree);
421 Вызывает AITEST_TRUE(TEXT("StateTree should get compiled"), bResult)
423 Объявляет — FStateTreeInstanceData InstanceData;
424 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
425 Объявляет — const bool bInitSucceeded = Exec.IsValid();
426 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
428 Вызывает Exec.Start()
429 Вызывает AITEST_TRUE("Expected Root to be active.", Exec.ExpectInActiveStates(Root.Name))
430 Вызывает Exec.LogClear()
432 Вызывает Exec.Stop()
433 Вызывает AITEST_FALSE(TEXT("StateTree Delegate shouldn't be triggered"), Exec.Expect(ListenerTask.GetName()))
434 Вызывает Exec.LogClear()
436 Возвращает true
```

<a id="sym-753972"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ListeningToDelegateOnExit2::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 444 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_ListeningToDelegateOnExit2::InstantTest()
```

AST · строки 444–506

```
446 Объявляет — UStateTree& StateTree = NewStateTree();
447 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
448 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
449 Объявляет — UStateTreeState& StateB = Root.AddChildState("StateA") .AddChildState("StateB");
451 Объявляет — UStateTreeState& StateC= Root.AddChildState("StateC");
453 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
454 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
455 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
456 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
457 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
458 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
459 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
460 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
461 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
462 Записывает в EditorData.AddGlobalTask<FTestTask_Stand>().GetNode().TicksToCompletion значение 100
465 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& DispatcherTask = StateB.AddTask<FTestTask_BroadcastDelegate>(FName(TEXT("DispatcherTask")));
466 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTask = StateB.AddTask<FTestTask_ListenDelegate>(FName(TEXT("ListenerTask")));
467 Записывает в ListenerTask.GetNode().bRemoveOnExit значение false
469 Вызывает EditorData.AddPropertyBinding(DispatcherTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnExitDelegate), ListenerTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_CustomFuncOnDelegate_InstanceData, Listener))
471 Объявляет — FStateTreeTransition& Transition = StateB.AddTransition(EStateTreeTransitionTrigger::OnTick, EStateTreeTransitionType::GotoState, &StateC);
472 Записывает в Transition.bDelayTransition значение true
473 Записывает в Transition.DelayDuration значение 0.1f
476 Объявляет — FStateTreeCompilerLog Log;
477 Объявляет — FStateTreeCompiler Compiler(Log);
478 Объявляет — const bool bResult = Compiler.Compile(StateTree);
479 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
482 Объявляет — FStateTreeInstanceData InstanceData;
483 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
484 Объявляет — const bool bInitSucceeded = Exec.IsValid();
485 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
487 Вызывает Exec.Start()
488 Вызывает AITEST_TRUE("Expected Root to be active.", Exec.ExpectInActiveStates("Root", "StateA", "StateB"))
489 Вызывает Exec.LogClear()
491 Вызывает Exec.Tick(1.0f)
492 Вызывает AITEST_TRUE("Expected Root to be active.", Exec.ExpectInActiveStates("Root", "StateA", "StateB"))
493 Вызывает AITEST_FALSE(TEXT("StateTree Delegate shouldn't be triggered"), Exec.Expect("ListenerTask"))
494 Вызывает Exec.LogClear()
496 Вызывает Exec.Tick(1.0f)
497 Вызывает AITEST_TRUE("Expected Root to be active.", Exec.ExpectInActiveStates("Root", "StateC"))
498 Вызывает AITEST_FALSE(TEXT("StateTree Delegate shouldn't be triggered"), Exec.Expect("ListenerTask"))
499 Вызывает Exec.LogClear()
501 Вызывает Exec.Stop()
502 Вызывает AITEST_FALSE(TEXT("StateTree Delegate shouldn't be triggered"), Exec.Expect("ListenerTask"))
503 Вызывает Exec.LogClear()
505 Возвращает true
```

<a id="sym-753973"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 512 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest()
```

AST · строки 512–614

```
516 Объявляет — UStateTree& StateTree = NewStateTree();
517 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
518 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
520 Объявляет — bool bListenerOnNode1Broadcasted = false;
521 Объявляет — bool bListenerOnNode2Broadcasted = false;
522 Объявляет — bool bListenerOnInstanceBroadcasted = false;
525 Объявляет — TStateTreeEditorNode<FTestTask_DispatcherOnNodeAndInstance>& DispatcherTaskNode = Root.AddTask<FTestTask_DispatcherOnNodeAndInstance>(FName(TEXT("Dispatcher")));
527 Объявляет — TStateTreeEditorNode<FTestTask_ListenerOnNode>& ListenerOnNode1TaskNode = Root.AddTask<FTestTask_ListenerOnNode>(FName(TEXT("ListenerOnNode1")));
528 Записывает в ListenerOnNode1TaskNode.GetNode().CustomFunc значение [&bListenerOnNode1Broadcasted](const FStateTreeWeakExecutionContext& WeakExecContext) { bListenerOnNode1Broadcasted = true; }
533 Объявляет — TStateTreeEditorNode<FTestTask_ListenerOnNode>& ListenerOnNode2TaskNode = Root.AddTask<FTestTask_ListenerOnNode>(FName(TEXT("ListenerOnNode2")));
534 Записывает в ListenerOnNode2TaskNode.GetNode().CustomFunc значение [&bListenerOnNode2Broadcasted](const FStateTreeWeakExecutionContext& WeakExecContext) { bListenerOnNode2Broadcasted = true; }
539 Объявляет — TStateTreeEditorNode<FTestTask_ListenerOnInstance>& ListenerOnInstanceTaskNode = Root.AddTask<FTestTask_ListenerOnInstance>(FName(TEXT("ListenerOnInstance")));
540 Записывает в ListenerOnInstanceTaskNode.GetNode().CustomFunc значение [&bListenerOnInstanceBroadcasted](const FStateTreeWeakExecutionContext& WeakExecContext) { bListenerOnInstanceBroadcasted = true; }
545 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(DispatcherTaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_DispatcherOnNodeAndInstance, DispatcherOnNode)), FPropertyBindingPath(ListenerOnNode1TaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_ListenerOnNode, ListenerOnNode)))
549 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(DispatcherTaskNode.ID, GET_MEMBER_NAME_CHECKED(FTestTask_DispatcherOnNodeAndInstance_InstanceData, DispatcherOnInstance)), FPropertyBindingPath(ListenerOnNode2TaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_ListenerOnNode, ListenerOnNode)))
553 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(DispatcherTaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_DispatcherOnNodeAndInstance, DispatcherOnNode)), FPropertyBindingPath(ListenerOnInstanceTaskNode.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenerOnInstance_InstanceData, ListenerOnInstance)))
559 Объявляет — FStateTreeCompilerLog Log;
560 Объявляет — FStateTreeCompiler Compiler(Log);
561 Объявляет — const bool bResult = Compiler.Compile(StateTree);
562 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
564 Объявляет — const FCompactStateTreeState& RootState = StateTree.GetStates()[0];
565 Объявляет — int32 TaskNodeIndex = RootState.TasksBegin;
567 Объявляет — FConstStructView DispatcherView = StateTree.GetNode(TaskNodeIndex++);
568 Объявляет — FConstStructView DispatcherInstanceDataView = StateTree.GetDefaultInstanceData().GetStruct(DispatcherView.Get<const FStateTreeTaskBase>().InstanceTemplateIndex.Get());
570 Объявляет — FConstStructView ListenerOnNode1View = StateTree.GetNode(TaskNodeIndex++);
572 Объявляет — FConstStructView ListenerOnNode2View = StateTree.GetNode(TaskNodeIndex++);
574 Объявляет — FConstStructView ListenerOnInstanceView = StateTree.GetNode(TaskNodeIndex++);
575 Объявляет — FConstStructView ListenerOnInstanceInstanceDataView = StateTree.GetDefaultInstanceData().GetStruct(ListenerOnInstanceView.Get<const FStateTreeTaskBase>().InstanceTemplateIndex.Get());
577 Объявляет — const FStateTreeDelegateDispatcher DispatcherOnNode = DispatcherView.Get<const FTestTask_DispatcherOnNodeAndInstance>().DispatcherOnNode;
578 Объявляет — const FStateTreeDelegateDispatcher DispatcherOnInstance = DispatcherInstanceDataView.Get<const FTestTask_DispatcherOnNodeAndInstance_InstanceData>().DispatcherOnInstance;
579 Объявляет — const FStateTreeDelegateListener ListenerOnNode1 = ListenerOnNode1View.Get<const FTestTask_ListenerOnNode>().ListenerOnNode;
580 Объявляет — const FStateTreeDelegateListener ListenerOnNode2 = ListenerOnNode2View.Get<const FTestTask_ListenerOnNode>().ListenerOnNode;
581 Объявляет — const FStateTreeDelegateListener ListenerOnInstance = ListenerOnInstanceInstanceDataView.Get<const FTestTask_ListenerOnInstance_InstanceData>().ListenerOnInstance;
583 Вызывает AITEST_TRUE("Dispatcher on Node should init", DispatcherOnNode.IsValid())
584 Вызывает AITEST_TRUE("Dispatcher on Instance should init", DispatcherOnInstance.IsValid())
585 Вызывает AITEST_TRUE("Listener on Node should init", ListenerOnNode1.IsValid() && ListenerOnNode2.IsValid())
586 Вызывает AITEST_TRUE("Listener on Instance should init", ListenerOnInstance.IsValid())
588 Вызывает AITEST_EQUAL("ListenerOnNode1 should be bound to Dispatcher on Node", DispatcherOnNode, ListenerOnNode1.GetDispatcher())
589 Вызывает AITEST_EQUAL("ListenerOnNode2 should be bound to Dispatcher on Instance", DispatcherOnInstance, ListenerOnNode2.GetDispatcher())
590 Вызывает AITEST_EQUAL("ListenerOnInstance should be bound to Dispatcher on Node", DispatcherOnNode, ListenerOnInstance.GetDispatcher())
594 Объявляет — FStateTreeInstanceData InstanceData;
595 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
596 Объявляет — const bool bInitSucceeded = Exec.IsValid();
597 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
599 Вызывает Exec.Start()
600 Вызывает AITEST_TRUE("Expected Root to be active.", Exec.ExpectInActiveStates("Root"))
601 Вызывает Exec.LogClear()
603 Вызывает Exec.Tick(0.1f)
604 Вызывает AITEST_TRUE("Expected Root to be active.", Exec.ExpectInActiveStates("Root"))
605 Вызывает AITEST_TRUE("ListenerOnNode1 should be broadcasted", bListenerOnNode1Broadcasted)
606 Вызывает AITEST_TRUE("ListenerOnNode2 should be broadcasted", bListenerOnNode2Broadcasted)
607 Вызывает AITEST_TRUE("ListenerOnInstance should be broadcasted", bListenerOnInstanceBroadcasted)
609 Вызывает Exec.Stop()
613 Возвращает true
```

<a id="sym-753974"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest::__anon436cd0da0202

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 529 · function

```
UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest::__anon436cd0da0202(const FStateTreeWeakExecutionContext& WeakExecContext)
```

Лямбда AST · строки 529–531

```
528 Захват лямбды — [&bListenerOnNode1Broadcasted]
530 Записывает в bListenerOnNode1Broadcasted значение true
```

<a id="sym-753975"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest::__anon436cd0da0302

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 535 · function

```
UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest::__anon436cd0da0302(const FStateTreeWeakExecutionContext& WeakExecContext)
```

Лямбда AST · строки 535–537

```
534 Захват лямбды — [&bListenerOnNode2Broadcasted]
536 Записывает в bListenerOnNode2Broadcasted значение true
```

<a id="sym-753976"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest::__anon436cd0da0402

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 541 · function

```
UE::StateTree::Tests::FStateTreeTest_Delegate_ListenerDispatcherOnNode::InstantTest::__anon436cd0da0402(const FStateTreeWeakExecutionContext& WeakExecContext)
```

Лямбда AST · строки 541–543

```
540 Захват лямбды — [&bListenerOnInstanceBroadcasted]
542 Записывает в bListenerOnInstanceBroadcasted значение true
```

<a id="sym-753977"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_DispatcherOnNodeListenerOnTransition::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 620 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_DispatcherOnNodeListenerOnTransition::InstantTest()
```

AST · строки 620–691

```
626 Объявляет — UStateTree& StateTree = NewStateTree();
627 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
629 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName(TEXT("Root")));
630 Объявляет — TStateTreeEditorNode<FTestTask_DispatcherOnNodeAndInstance>& DispatcherTaskNode = Root.AddTask<FTestTask_DispatcherOnNodeAndInstance>(TEXT("Dispatcher"));
631 Объявляет — UStateTreeState& State1 = Root.AddChildState(FName(TEXT("State1")));
632 Объявляет — FStateTreeTransition& DelegateOnNodeTransition = State1.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::NextState);
634 Объявляет — UStateTreeState& State2 = Root.AddChildState(FName(TEXT("State2")));
635 Объявляет — FStateTreeTransition& DelegateOnInstanceTransition = State2.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::Succeeded);
637 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(DispatcherTaskNode.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_DispatcherOnNodeAndInstance, DispatcherOnNode)), FPropertyBindingPath(DelegateOnNodeTransition.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)))
641 Вызывает EditorData.AddPropertyBinding( FPropertyBindingPath(DispatcherTaskNode.GetInstanceDataID(), GET_MEMBER_NAME_CHECKED(FTestTask_DispatcherOnNodeAndInstance_InstanceData, DispatcherOnInstance)), FPropertyBindingPath(DelegateOnInstanceTransition.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)))
646 Объявляет — FStateTreeCompilerLog Log;
647 Объявляет — FStateTreeCompiler Compiler(Log);
648 Объявляет — const bool bResult = Compiler.Compile(StateTree);
649 Вызывает AITEST_TRUE("StateTree should get compiled", bResult)
651 Объявляет — const FCompactStateTreeState& RootState = StateTree.GetStates()[0];
652 Объявляет — const FCompactStateTreeState& State1State = StateTree.GetStates()[1];
653 Объявляет — const FCompactStateTreeState& State2State = StateTree.GetStates()[2];
655 Объявляет — const FTestTask_DispatcherOnNodeAndInstance& DispatcherTask = StateTree.GetNode(RootState.TasksBegin).Get<const FTestTask_DispatcherOnNodeAndInstance>();
656 Объявляет — const FStateTreeDelegateDispatcher DispatcherOnNode = DispatcherTask.DispatcherOnNode;
657 Объявляет — const FStateTreeDelegateDispatcher DispatcherOnInstance = StateTree.GetDefaultInstanceData().GetStruct(DispatcherTask.InstanceTemplateIndex.Get()).Get<const FTestTask_DispatcherOnNodeAndInstance_InstanceData>().DispatcherOnInstance;
659 Вызывает AITEST_TRUE("Dispatcher on node should be valid", DispatcherOnNode.IsValid())
660 Вызывает AITEST_TRUE("Dispatcher on instance should be valid", DispatcherOnInstance.IsValid())
662 Объявляет — const FCompactStateTransition* CompactDelegateOnNodeTransition = StateTree.GetTransitionFromIndex(FStateTreeIndex16(State1State.TransitionsBegin));
663 Объявляет — const FCompactStateTransition* CompactDelegateOnInstanceTransition = StateTree.GetTransitionFromIndex(FStateTreeIndex16(State2State.TransitionsBegin));
665 Вызывает AITEST_EQUAL("State1 Transition Delegate Listener should be bound to Dispatcher on Node", CompactDelegateOnNodeTransition->RequiredDelegateDispatcher, DispatcherOnNode)
666 Вызывает AITEST_EQUAL("State2 Transition Delegate Listener should be bound to Dispatcher on Instance", CompactDelegateOnInstanceTransition->RequiredDelegateDispatcher, DispatcherOnInstance)
670 Объявляет — FStateTreeInstanceData InstanceData;
671 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
672 Объявляет — const bool bInitSucceeded = Exec.IsValid();
673 Вызывает AITEST_TRUE("StateTree should init", bInitSucceeded)
675 Вызывает Exec.Start()
676 Вызывает AITEST_TRUE("Expected [Root, State1] to be active.", Exec.ExpectInActiveStates("Root", "State1"))
677 Вызывает Exec.LogClear()
679 Вызывает Exec.Tick(0.1f)
680 Вызывает AITEST_TRUE("Expected [Root, State2] to be active.", Exec.ExpectInActiveStates("Root", "State2"))
681 Вызывает Exec.LogClear()
683 Вызывает Exec.Tick(0.1f)
684 Вызывает AITEST_TRUE("Expected Tree to be succeeded.", Exec.GetStateTreeRunStatus() == EStateTreeRunStatus::Succeeded)
685 Вызывает Exec.LogClear()
687 Вызывает Exec.Stop()
690 Возвращает true
```

<a id="sym-753978"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_CompilerValidation_InvalidSourceType::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 698 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_CompilerValidation_InvalidSourceType::InstantTest()
```

AST · строки 698–717

```
700 Объявляет — UStateTree& StateTree = NewStateTree();
701 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
702 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
704 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& SourceTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName("Source"));
705 Объявляет — TStateTreeEditorNode<FTestTask_IntegersOutput>& TargetTask = Root.AddTask<FTestTask_IntegersOutput>(FName("Target"));
707 Вызывает EditorData.AddPropertyBinding(SourceTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), TargetTask, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_IntegersOutput_InstanceData, IntA))
709 Объявляет — FStateTreeCompilerLog Log;
710 Объявляет — FStateTreeCompiler Compiler(Log);
711 Объявляет — const bool bResult = Compiler.Compile(StateTree);
713 Вызывает AITEST_FALSE("Compilation should fail for invalid binding type", bResult)
714 Вызывает AITEST_TRUE("Compiler log should contain errors", Log.ToTokenizedMessages().Num() > 0)
716 Возвращает true
```

<a id="sym-753979"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_SelfReferential::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 723 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_SelfReferential::InstantTest()
```

AST · строки 723–751

```
725 Объявляет — UStateTree& StateTree = NewStateTree();
726 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
727 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
729 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& Source = Root.AddTask<FTestTask_BroadcastDelegate>(FName("Source"));
730 Объявляет — TStateTreeEditorNode<FTestTask_RebroadcastDelegate>& Relay = Root.AddTask<FTestTask_RebroadcastDelegate>(FName("Relay"));
731 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& Listener = Root.AddTask<FTestTask_ListenDelegate>(FName("Listener"));
733 Вызывает EditorData.AddPropertyBinding(Source, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate), Relay, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_RebroadcastDelegate_InstanceData, Listener))
734 Вызывает EditorData.AddPropertyBinding(Relay, TEXT("Dispatcher"), Listener, GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
736 Объявляет — FStateTreeCompilerLog Log;
737 Объявляет — FStateTreeCompiler Compiler(Log);
738 Объявляет — const bool bResult = Compiler.Compile(StateTree);
739 Вызывает AITEST_TRUE("Self-referential relay should compile", bResult)
741 Объявляет — FStateTreeInstanceData InstanceData;
742 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
743 Вызывает AITEST_TRUE("Should initialize", Exec.IsValid())
745 Вызывает Exec.Start()
746 Вызывает Exec.Tick(0.1f)
747 Вызывает AITEST_TRUE("Listener should be triggered through relay", Exec.Expect(Listener.GetName()))
748 Вызывает Exec.Stop()
750 Возвращает true
```

<a id="sym-753980"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_CircularBinding::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 757 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_CircularBinding::InstantTest()
```

AST · строки 757–785

```
759 Объявляет — UStateTree& StateTree = NewStateTree();
760 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
761 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
763 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& TaskA = Root.AddTask<FTestTask_BroadcastDelegate>(FName("TaskA"));
764 Объявляет — TStateTreeEditorNode<FTestTask_RebroadcastDelegate>& TaskB = Root.AddTask<FTestTask_RebroadcastDelegate>(FName("TaskB"));
765 Объявляет — TStateTreeEditorNode<FTestTask_RebroadcastDelegate>& TaskC = Root.AddTask<FTestTask_RebroadcastDelegate>(FName("TaskC"));
767 Вызывает EditorData.AddPropertyBinding(TaskA, TEXT("OnTickDelegate"), TaskB, TEXT("Listener"))
768 Вызывает EditorData.AddPropertyBinding(TaskB, TEXT("Dispatcher"), TaskC, TEXT("Listener"))
770 Объявляет — FStateTreeCompilerLog Log;
771 Объявляет — FStateTreeCompiler Compiler(Log);
772 Объявляет — const bool bResult = Compiler.Compile(StateTree);
773 Вызывает AITEST_TRUE("Circular binding should compile", bResult)
775 Объявляет — FStateTreeInstanceData InstanceData;
776 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
777 Вызывает AITEST_TRUE("Should execute without infinite loop", Exec.IsValid())
779 Вызывает Exec.Start()
780 Вызывает Exec.Tick(0.1f)
781 Вызывает Exec.Tick(0.1f)
782 Вызывает Exec.Stop()
784 Возвращает true
```

<a id="sym-753981"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_DanglingListener::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 791 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_DanglingListener::InstantTest()
```

AST · строки 791–814

```
793 Объявляет — UStateTree& StateTree = NewStateTree();
794 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
795 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
797 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ListenerTask = Root.AddTask<FTestTask_ListenDelegate>(FName("Listener"));
799 Объявляет — FStateTreeCompilerLog Log;
800 Объявляет — FStateTreeCompiler Compiler(Log);
801 Объявляет — const bool bResult = Compiler.Compile(StateTree);
802 Вызывает AITEST_TRUE("Dangling listener should compile (not an error)", bResult)
804 Объявляет — FStateTreeInstanceData InstanceData;
805 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
806 Вызывает AITEST_TRUE("Should initialize", Exec.IsValid())
808 Вызывает Exec.Start()
809 Вызывает Exec.Tick(0.1f)
810 Вызывает AITEST_FALSE("Dangling listener should not trigger", Exec.Expect(ListenerTask.GetName()))
811 Вызывает Exec.Stop()
813 Возвращает true
```

<a id="sym-753982"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_ManyToMany::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 820 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_ManyToMany::InstantTest()
```

AST · строки 820–880

```
822 Объявляет — UStateTree& StateTree = NewStateTree();
823 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
824 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
826 Объявляет — constexpr int32 NumDispatcher = 5;
827 Объявляет — TArray<FGuid> DispatcherIDs;
828 Вызывает DispatcherIDs.Reserve(NumDispatcher)
830 Объявляет — constexpr int32 NumListener = 5;
831 Объявляет — TArray<FGuid> ListenerIDs;
832 Вызывает ListenerIDs.Reserve(NumListener)
833 Цикл — for (int32 Index = 0; Index < NumDispatcher; ++Index)
835   Вызывает DispatcherIDs.Add(Root.AddTask<FTestTask_BroadcastDelegate>(*FString::Printf(TEXT("Dispatcher%d"), Index)).ID)
838 Цикл — for (int32 Index = 0; Index < NumListener; ++Index)
840   Вызывает ListenerIDs.Add(Root.AddTask<FTestTask_ListenDelegate>(*FString::Printf(TEXT("Listener%d"), Index)).ID)
844 Перебор — for (const FGuid& DispatcherID : DispatcherIDs)
846   Перебор — for (const FGuid& ListenerID : ListenerIDs)
848     Объявляет — FPropertyBindingPath SourcePath;
849     Объявляет — FPropertyBindingPath TargetPath;
850     Вызывает SourcePath.SetStructID(DispatcherID)
851     Вызывает TargetPath.SetStructID(ListenerID)
852     Вызывает SourcePath.FromString(GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate))
853     Вызывает TargetPath.FromString(GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
854     Вызывает EditorData.EditorBindings.AddBinding(SourcePath, TargetPath)
858 Объявляет — FStateTreeCompilerLog Log;
859 Объявляет — FStateTreeCompiler Compiler(Log);
860 Объявляет — const bool bResult = Compiler.Compile(StateTree);
861 Вызывает AITEST_TRUE("Many-to-many binding should compile", bResult)
863 Объявляет — FStateTreeInstanceData InstanceData;
864 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
865 Вызывает AITEST_TRUE("Should initialize", Exec.IsValid())
867 Вызывает Exec.Start()
868 Вызывает Exec.LogClear()
870 Вызывает Exec.Tick(0.1f)
872 Цикл — for (int32 Index = 0; Index < NumListener; ++Index)
874   Вызывает AITEST_TRUE(*FString::Printf(TEXT("Listener%d should be triggered"), Index), Exec.Expect(*FString::Printf(TEXT("Listener%d"), Index), TEXT("OnDelegate1")))
876 Вызывает Exec.LogClear()
878 Вызывает Exec.Stop()
879 Возвращает true
```

<a id="sym-753983"></a>

## UE::StateTree::Tests::FStateTreeTest_Delegate_StressTest_ManyListeners::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 886 · function

```
bool UE::StateTree::Tests::FStateTreeTest_Delegate_StressTest_ManyListeners::InstantTest()
```

AST · строки 886–931

```
888 Объявляет — UStateTree& StateTree = NewStateTree();
889 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
890 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
892 Объявляет — FGuid DispatcherID;
895 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& Dispatcher = Root.AddTask<FTestTask_BroadcastDelegate>(FName("Dispatcher"));
896 Записывает в DispatcherID значение Dispatcher.ID
899 Объявляет — constexpr int32 NumListeners = 31;
900 Цикл — for (int32 Index = 0; Index < NumListeners; ++Index)
902   Объявляет — const FName TaskName = *FString::Printf(TEXT("Listener%d"), Index);
903   Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& Listener = Root.AddTask<FTestTask_ListenDelegate>(TaskName);
905   Объявляет — FPropertyBindingPath SourcePath;
906   Объявляет — FPropertyBindingPath TargetPath;
907   Вызывает SourcePath.SetStructID(DispatcherID)
908   Вызывает SourcePath.FromString(GET_MEMBER_NAME_STRING_CHECKED(FTestTask_BroadcastDelegate_InstanceData, OnTickDelegate))
909   Вызывает TargetPath.SetStructID(Listener.ID)
910   Вызывает TargetPath.FromString(GET_MEMBER_NAME_STRING_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener))
911   Вызывает EditorData.AddPropertyBinding(SourcePath, TargetPath)
914 Объявляет — FStateTreeCompilerLog Log;
915 Объявляет — FStateTreeCompiler Compiler(Log);
916 Объявляет — const bool bResult = Compiler.Compile(StateTree);
917 Вызывает AITEST_TRUE("Stress test: compilation with 31 listeners should succeed", bResult)
919 Объявляет — FStateTreeInstanceData InstanceData;
920 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
921 Вызывает AITEST_TRUE("Should initialize with 31 listeners", Exec.IsValid())
923 Вызывает Exec.Start()
924 Вызывает Exec.Tick(0.1f)
926 Вызывает AITEST_TRUE("First listener should be triggered", Exec.Expect(FName("Listener0")))
927 Вызывает AITEST_TRUE("Last listener should be triggered", Exec.Expect(*FString::Printf(TEXT("Listener%d"), NumListeners - 1)))
929 Вызывает Exec.Stop()
930 Возвращает true
```

<a id="sym-753984"></a>

## UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_Compilation::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 937 · function

```
bool UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_Compilation::InstantTest()
```

AST · строки 937–991

```
939 Объявляет — UStateTree& StateTree = NewStateTree();
940 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
941 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
944 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& ProducerTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName("ProducerTask"));
945 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerTask = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerTask"));
949 Объявляет — FStateTreeCompilerLog Log;
950 Объявляет — FStateTreeCompiler Compiler(Log);
951 Объявляет — const bool bResult = Compiler.Compile(StateTree);
952 Вызывает AITEST_TRUE("StateTree should compile successfully", bResult)
955 Вызывает AITEST_TRUE("TaskCompletionDispatchers should initially be empty", StateTree.GetTaskCompletionDispatchers().Num() == 0)
959 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerTask.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Completes)
963 Объявляет — FStateTreeCompilerLog Log;
964 Объявляет — FStateTreeCompiler Compiler(Log);
965 Объявляет — const bool bResult = Compiler.Compile(StateTree);
966 Вызывает AITEST_TRUE("StateTree should compile successfully with task completion binding", bResult)
969 Вызывает AITEST_TRUE("TaskCompletionDispatchers should have exactly 1 dispatcher", StateTree.GetTaskCompletionDispatchers().Num() == 1)
973 Объявляет — FStateTreeTransition& Transition = Root.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::GotoState, &Root);
977 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(Transition.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)), UE::StateTree::ETaskCompletionCondition::Succeeds)
981 Объявляет — FStateTreeCompilerLog Log;
982 Объявляет — FStateTreeCompiler Compiler(Log);
983 Объявляет — const bool bResult = Compiler.Compile(StateTree);
984 Вызывает AITEST_TRUE("StateTree should compile successfully with transition delegate binding", bResult)
987 Вызывает AITEST_TRUE("TaskCompletionDispatchers should have exactly 2 dispatchers (different conditions)", StateTree.GetTaskCompletionDispatchers().Num() == 2)
990 Возвращает true
```

<a id="sym-753985"></a>

## UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_DeterministicGUID::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 997 · function

```
bool UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_DeterministicGUID::InstantTest()
```

AST · строки 997–1045

```
1000 Объявляет — UStateTree& StateTree = NewStateTree();
1001 Объявляет — TArray<FStateTreeDelegateDispatcher> Dispatchers;
1003 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1004 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
1005 Объявляет — UStateTreeState& State = Root.AddChildState(FName("State1"));
1006 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& ProducerTask = State.AddTask<FTestTask_BroadcastDelegate>(FName("ProducerTask"));
1007 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerTask = State.AddTask<FTestTask_ListenDelegate>(FName("ConsumerTask"));
1010 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerTask.GetNodeID(), GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Completes)
1013 Объявляет — FStateTreeTransition& DelegateTransition = State.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::GotoState, &Root);
1016 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(DelegateTransition.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)), UE::StateTree::ETaskCompletionCondition::Completes)
1020 Объявляет — FStateTreeCompilerLog Log;
1021 Объявляет — FStateTreeCompiler Compiler(Log);
1022 Вызывает Compiler.Compile(StateTree)
1025 Перебор — for (const UE::StateTree::FTaskCompletionDispatcher& TaskCompletionDispatcher : StateTree.GetTaskCompletionDispatchers())
1027   Вызывает Dispatchers.Add(TaskCompletionDispatcher.Dispatcher)
1031 Объявляет — FStateTreeCompilerLog Log;
1032 Объявляет — FStateTreeCompiler Compiler(Log);
1033 Вызывает Compiler.Compile(StateTree)
1036 Объявляет — const TConstArrayView<UE::StateTree::FTaskCompletionDispatcher> RecompiledDispatchers = StateTree.GetTaskCompletionDispatchers();
1037 Вызывает AITEST_TRUE("Dispatcher count should match", Dispatchers.Num() == RecompiledDispatchers.Num())
1038 Цикл — for (int32 Index = 0; Index < Dispatchers.Num() && Index < RecompiledDispatchers.Num(); ++Index)
1040   Вызывает AITEST_TRUE(FString::Printf(TEXT("Dispatcher %d GUID should be deterministic"), Index), Dispatchers[Index] == RecompiledDispatchers[Index].Dispatcher)
1044 Возвращает true
```

<a id="sym-753986"></a>

## UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_MultipleListeners::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 1051 · function

```
bool UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_MultipleListeners::InstantTest()
```

AST · строки 1051–1124

```
1053 Объявляет — UStateTree& StateTree = NewStateTree();
1054 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1055 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
1058 Объявляет — TStateTreeEditorNode<FTestTask_BroadcastDelegate>& ProducerTask = Root.AddTask<FTestTask_BroadcastDelegate>(FName("ProducerTask"));
1059 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerTask1 = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerTask1"));
1060 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerTask2 = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerTask2"));
1061 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerTask3 = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerTask3"));
1065 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerTask1.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Completes)
1066 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerTask2.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Completes)
1069 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerTask3.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Fails)
1071 Объявляет — FStateTreeCompilerLog Log;
1072 Объявляет — FStateTreeCompiler Compiler(Log);
1073 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1074 Вызывает AITEST_TRUE("StateTree should compile with multiple listeners", bResult)
1077 Вызывает AITEST_TRUE("TaskCompletionDispatchers should have exactly 2 dispatchers (different conditions)", StateTree.GetTaskCompletionDispatchers().Num() == 2)
1080 Объявляет — TArray<FStateTreeDelegateDispatcher, TInlineAllocator<3>> CompiledDispatchers;
1081 Объявляет — TArray<FStateTreeDelegateListener, TInlineAllocator<3>> CompiledListeners;
1082 Перебор — for (const FConstStructView Node : StateTree.GetNodes())
1084   Если (const FTestTask_ListenDelegate* ListenDelegate = Node.GetPtr<const FTestTask_ListenDelegate>())
1086     Если (ListenDelegate->InstanceTemplateIndex.IsValid())
1088       Объявляет — const FConstStructView InstanceDataView = StateTree.GetDefaultInstanceData().GetStruct(ListenDelegate->InstanceTemplateIndex.Get());
1089       Если (const FTestTask_ListenDelegate_InstanceData* InstanceData = InstanceDataView.GetPtr<const FTestTask_ListenDelegate_InstanceData>())
1091         Вызывает CompiledListeners.Add(InstanceData->Listener)
1092         Вызывает CompiledDispatchers.AddUnique(InstanceData->Listener.GetDispatcher())
1098 Перебор — for (const FCompactStateTreeState& State : StateTree.GetStates())
1100   Объявляет — const int32 TransitionEnd = State.TransitionsBegin + State.TransitionsNum;
1101   Цикл — for (int32 TransitionIndex = State.TransitionsBegin; TransitionIndex < TransitionEnd; ++TransitionIndex)
1103     Если (const FCompactStateTransition* Transition = StateTree.GetTransitionFromIndex(FStateTreeIndex16(TransitionIndex)))
1105       Если (Transition->Trigger == EStateTreeTransitionTrigger::OnDelegate && Transition->RequiredDelegateDispatcher.IsValid())
1108         Вызывает CompiledDispatchers.AddUnique(Transition->RequiredDelegateDispatcher)
1114 Вызывает AITEST_EQUAL(TEXT("Incorrect number of compiled FStateTreeDelegateDispatcher."), CompiledDispatchers.Num(), 2)
1115 Вызывает AITEST_EQUAL(TEXT("Incorrect number of compiled FStateTreeDelegateListener."), CompiledListeners.Num(), 3)
1117 Перебор — for (const UE::StateTree::FTaskCompletionDispatcher& CompletionDispatcher : StateTree.GetTaskCompletionDispatchers())
1119   Вызывает CompiledDispatchers.RemoveSingleSwap(CompletionDispatcher.Dispatcher)
1121 Вызывает AITEST_EQUAL(TEXT("GetTaskCompletionDispatchers do not matches with the discovered FStateTreeDelegateDispatcher."), CompiledDispatchers.Num(), 0)
1123 Возвращает true
```

<a id="sym-753987"></a>

## UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_ExecutionOnCompletion::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 1134 · function

```
bool UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_ExecutionOnCompletion::InstantTest()
```

AST · строки 1134–1200

```
1137 Объявляет — UStateTree& StateTree = NewStateTree();
1138 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1139 Объявляет — UStateTreeState& Root = EditorData.AddSubTree("Root");
1140 Объявляет — UStateTreeState& State1 = Root.AddChildState("State1");
1141 Объявляет — UStateTreeState& State2 = Root.AddChildState("State2");
1142 Объявляет — UStateTreeState& State3 = Root.AddChildState("State3");
1144 Объявляет — bool bState1ConsumerTriggered = false;
1147 Объявляет — TStateTreeEditorNode<FTestTask_Stand>& State1ProducerTask = State1.AddTask<FTestTask_Stand>("State1Producer");
1148 Объявляет — TStateTreeEditorNode<FTestTask_CustomFuncOnDelegate>& State1ConsumerTask = State1.AddTask<FTestTask_CustomFuncOnDelegate>("State1Consumer");
1149 Записывает в State1ConsumerTask.GetNode().CustomFunc значение [&bState1ConsumerTriggered](const FStateTreeWeakExecutionContext& WeakContext, FStateTreeDelegateListener Listener) { bState1ConsumerTriggered = true; WeakContext.FinishTask(EStateTreeFinishTaskType::Succeeded); }
1154 Объявляет — TStateTreeEditorNode<FTestTask_Stand>& State2ProducerTask = State2.AddTask<FTestTask_Stand>("State2Producer");
1155 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& State3Task1 = State3.AddTask<FTestTask_PrintValue>("State3Task1");
1158 Объявляет — FStateTreeTransition& State1Transition = State1.AddTransition(EStateTreeTransitionTrigger::OnStateCompleted, EStateTreeTransitionType::GotoState, &State2);
1159 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(State1ProducerTask.GetNodeID(), FPropertyBindingPath(State1ConsumerTask.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Completes)
1161 Объявляет — FStateTreeTransition& State2Transition = State2.AddTransition(EStateTreeTransitionTrigger::OnDelegate, EStateTreeTransitionType::GotoState, &State3);
1162 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(State2ProducerTask.GetNodeID(), FPropertyBindingPath(State2Transition.ID, GET_MEMBER_NAME_CHECKED(FStateTreeTransition, DelegateListener)), UE::StateTree::ETaskCompletionCondition::Completes)
1164 Объявляет — FStateTreeCompilerLog Log;
1165 Объявляет — FStateTreeCompiler Compiler(Log);
1166 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1167 Вызывает AITEST_TRUE("StateTree should compile successfully", bResult)
1170 Вызывает AITEST_TRUE("Task completion dispatcher should be created", StateTree.GetTaskCompletionDispatchers().Num() == 2)
1173 Объявляет — FStateTreeInstanceData InstanceData;
1174 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1175 Объявляет — const bool bInitSucceeded = Exec.IsValid();
1176 Вызывает AITEST_TRUE("StateTree should initialize", bInitSucceeded)
1179 Вызывает Exec.Start()
1180 Вызывает AITEST_TRUE("Expected [Root, State1] to be active", Exec.ExpectInActiveStates("Root", "State1"))
1181 Вызывает AITEST_FALSE("bState1ConsumerTriggered should be false before tick", bState1ConsumerTriggered)
1182 Вызывает Exec.LogClear()
1185 Вызывает Exec.Tick(0.1f)
1186 Вызывает AITEST_TRUE("Expected [Root, State2] to be active", Exec.ExpectInActiveStates("Root", "State2"))
1187 Вызывает AITEST_TRUE("bState1ConsumerTriggered should be true after tick", bState1ConsumerTriggered)
1188 Записывает в bState1ConsumerTriggered значение false
1189 Вызывает Exec.LogClear()
1192 Вызывает Exec.Tick(0.1f)
1193 Вызывает AITEST_TRUE("Expected [Root, State3] to be active", Exec.ExpectInActiveStates("Root", "State3"))
1194 Вызывает AITEST_FALSE("bState1ConsumerTriggered should be false", bState1ConsumerTriggered)
1195 Вызывает Exec.LogClear()
1197 Вызывает Exec.Stop()
1199 Возвращает true
```

<a id="sym-753988"></a>

## UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_ExecutionOnCompletion::InstantTest::__anon436cd0da0502

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 1150 · function

```
UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_ExecutionOnCompletion::InstantTest::__anon436cd0da0502(const FStateTreeWeakExecutionContext& WeakContext, FStateTreeDelegateListener Listener)
```

Лямбда AST · строки 1150–1153

```
1149 Захват лямбды — [&bState1ConsumerTriggered]
1151 Записывает в bState1ConsumerTriggered значение true
1152 Вызывает WeakContext.FinishTask(EStateTreeFinishTaskType::Succeeded)
```

<a id="sym-753989"></a>

## UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_SucceedsCondition::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 1206 · function

```
bool UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_SucceedsCondition::InstantTest()
```

AST · строки 1206–1246

```
1208 Объявляет — UStateTree& StateTree = NewStateTree();
1209 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1210 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
1212 Объявляет — TStateTreeEditorNode<FTestTask_Stand>& ProducerTask = Root.AddTask<FTestTask_Stand>(FName("ProducerTask"));
1213 Записывает в ProducerTask.GetNode().TickCompletionResult значение EStateTreeRunStatus::Succeeded
1215 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerSucceeds = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerSucceeds"));
1216 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerFails = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerFails"));
1217 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerFailsSecond = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerFailsSecond"));
1219 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerSucceeds.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Succeeds)
1220 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerFails.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Fails)
1221 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerFailsSecond.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Fails)
1223 Объявляет — FStateTreeCompilerLog Log;
1224 Объявляет — FStateTreeCompiler Compiler(Log);
1225 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1226 Вызывает AITEST_TRUE("StateTree should compile with Succeeds and Fails conditions", bResult)
1228 Вызывает AITEST_TRUE("TaskCompletionDispatchers should have exactly 2 dispatchers (Succeeds and Fails)", StateTree.GetTaskCompletionDispatchers().Num() == 2)
1230 Объявляет — FStateTreeInstanceData InstanceData;
1231 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1232 Вызывает AITEST_TRUE("StateTree should initialize", Exec.IsValid())
1234 Вызывает Exec.Start()
1235 Вызывает Exec.LogClear()
1237 Вызывает Exec.Tick(0.1f)
1238 Вызывает AITEST_TRUE(TEXT("ConsumerSucceeds should be triggered once."), Exec.Expect(ConsumerSucceeds.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
1239 Вызывает AITEST_FALSE(TEXT("ConsumerFails shouldn't be triggered."), Exec.Expect(ConsumerFails.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
1240 Вызывает AITEST_FALSE(TEXT("ConsumerFailsSecond shouldn't be triggered."), Exec.Expect(ConsumerFailsSecond.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
1241 Вызывает Exec.LogClear()
1243 Вызывает Exec.Stop()
1245 Возвращает true
```

<a id="sym-753990"></a>

## UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_FailsCondition::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeDelegateTest.cpp, строка 1252 · function

```
bool UE::StateTree::Tests::FStateTreeTest_TaskCompletionDispatcher_FailsCondition::InstantTest()
```

AST · строки 1252–1292

```
1254 Объявляет — UStateTree& StateTree = NewStateTree();
1255 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
1256 Объявляет — UStateTreeState& Root = EditorData.AddSubTree(FName("Root"));
1258 Объявляет — TStateTreeEditorNode<FTestTask_Stand>& ProducerTask = Root.AddTask<FTestTask_Stand>(FName("ProducerTask"));
1259 Записывает в ProducerTask.GetNode().TickCompletionResult значение EStateTreeRunStatus::Failed
1261 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerSucceeds = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerSucceeds"));
1262 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerFails = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerFails"));
1263 Объявляет — TStateTreeEditorNode<FTestTask_ListenDelegate>& ConsumerFailsSecond = Root.AddTask<FTestTask_ListenDelegate>(FName("ConsumerFailsSecond"));
1265 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerSucceeds.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Succeeds)
1266 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerFails.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Fails)
1267 Вызывает EditorData.EditorBindings.AddTaskCompletionBinding(ProducerTask.GetNodeID(), FPropertyBindingPath(ConsumerFailsSecond.ID, GET_MEMBER_NAME_CHECKED(FTestTask_ListenDelegate_InstanceData, Listener)), UE::StateTree::ETaskCompletionCondition::Fails)
1269 Объявляет — FStateTreeCompilerLog Log;
1270 Объявляет — FStateTreeCompiler Compiler(Log);
1271 Объявляет — const bool bResult = Compiler.Compile(StateTree);
1272 Вызывает AITEST_TRUE("StateTree should compile with Succeeds and Fails conditions", bResult)
1274 Вызывает AITEST_TRUE("TaskCompletionDispatchers should have exactly 2 dispatchers (Succeeds and Fails)", StateTree.GetTaskCompletionDispatchers().Num() == 2)
1276 Объявляет — FStateTreeInstanceData InstanceData;
1277 Объявляет — FTestStateTreeExecutionContext Exec(StateTree, StateTree, InstanceData);
1278 Вызывает AITEST_TRUE("StateTree should initialize", Exec.IsValid())
1280 Вызывает Exec.Start()
1281 Вызывает Exec.LogClear()
1283 Вызывает Exec.Tick(0.1f)
1284 Вызывает AITEST_FALSE(TEXT("ConsumerSucceeds shouldn't be triggered."), Exec.Expect(ConsumerSucceeds.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
1285 Вызывает AITEST_TRUE(TEXT("ConsumerFails should be triggered once."), Exec.Expect(ConsumerFails.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
1286 Вызывает AITEST_TRUE(TEXT("ConsumerFailsSecond should be triggered once."), Exec.Expect(ConsumerFailsSecond.GetName(), *FString::Printf(TEXT("OnDelegate%d"), 1)))
1287 Вызывает Exec.LogClear()
1289 Вызывает Exec.Stop()
1291 Возвращает true
```

<a id="sym-753991"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddSubTree

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 28 · function

```
UStateTreeState & UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddSubTree(UStateTreeEditorData & EditorData,FName StateName,EStateTreeStateType StateType)
```

Границы Ctags · строки 28–46

```
30 Объявляет — UStateTreeState& State = EditorData.AddSubTree(StateName);
31 Записывает в State.Type значение StateType
32 Записывает в State.SelectionBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
33 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& Task = State.AddTask<FTestTask_PrintValue>(StateName);
34 Записывает в Task.GetInstanceData().Value значение AddStateTaskIndex + (AddStateTreeIndex*100)
35 Операция — ++AddStateTaskIndex
36 Записывает в Task.GetNode().CustomTickFunc значение [this](FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task) { FTestTask_PrintValue::FInstanceDataType& InstanceData = Context.GetInstanceData(*Task); if ((InstanceData.Value % 100) == TransitionIfTaskIndex && (InstanceData.Value / 100) == TransitionIfTreeIndex) { Context.RequestTransition(TransitionTo); } }
45 Возвращает State
```

<a id="sym-753992"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddSubTree::__anon41c274990102

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 37 · function

```
UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddSubTree::__anon41c274990102(FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task)
```

Лямбда AST · строки 37–44

```
36 Захват лямбды — [this]
38 Объявляет — FTestTask_PrintValue::FInstanceDataType& InstanceData = Context.GetInstanceData(*Task);
39 Если ((InstanceData.Value % 100) == TransitionIfTaskIndex && (InstanceData.Value / 100) == TransitionIfTreeIndex)
42   Вызывает Context.RequestTransition(TransitionTo)
```

<a id="sym-753993"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddChildState

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 48 · function

```
UStateTreeState & UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddChildState(UStateTreeState & ParentState,FName StateName,EStateTreeStateType StateType)
```

Границы Ctags · строки 48–64

```
50 Объявляет — UStateTreeState& State = ParentState.AddChildState(StateName, StateType);
51 Записывает в State.SelectionBehavior значение EStateTreeStateSelectionBehavior::TryEnterState
52 Объявляет — TStateTreeEditorNode<FTestTask_PrintValue>& Task = State.AddTask<FTestTask_PrintValue>(StateName);
53 Записывает в Task.GetInstanceData().Value значение AddStateTaskIndex++
54 Записывает в Task.GetNode().CustomTickFunc значение [this](FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task) { FTestTask_PrintValue::FInstanceDataType& InstanceData = Context.GetInstanceData(*Task); if ((InstanceData.Value % 100) == TransitionIfTaskIndex && (InstanceData.Value / 100) == TransitionIfTreeIndex) { Context.RequestTransition(TransitionTo); } }
63 Возвращает State
```

<a id="sym-753994"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddChildState::__anon41c274990202

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 55 · function

```
UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::AddChildState::__anon41c274990202(FStateTreeExecutionContext& Context, const FTestTask_PrintValue* Task)
```

Лямбда AST · строки 55–62

```
54 Захват лямбды — [this]
56 Объявляет — FTestTask_PrintValue::FInstanceDataType& InstanceData = Context.GetInstanceData(*Task);
57 Если ((InstanceData.Value % 100) == TransitionIfTaskIndex && (InstanceData.Value / 100) == TransitionIfTreeIndex)
60   Вызывает Context.RequestTransition(TransitionTo)
```

<a id="sym-753995"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::BuildTree1

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 66 · function

```
UStateTree * UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::BuildTree1(TNotNull<UStateTree * > Tree2)
```

AST · строки 66–114

```
84 Объявляет — UStateTree& StateTree = NewStateTree();
85 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
87 Записывает в AddStateTaskIndex значение 0
88 Записывает в AddStateTreeIndex значение 0
89 Объявляет — UStateTreeState& StateA = AddSubTree(EditorData, "Tree1StateA", EStateTreeStateType::State);
90 Объявляет — UStateTreeState& StateB = AddChildState(StateA, "Tree1StateB", EStateTreeStateType::State);
91 Объявляет — UStateTreeState& StateC = AddChildState(StateB, "Tree1StateC", EStateTreeStateType::State);
92 Объявляет — UStateTreeState& StateD = AddChildState(StateA, "Tree1StateD", EStateTreeStateType::State);
93 Объявляет — UStateTreeState& StateE = AddChildState(StateD, "Tree1StateE", EStateTreeStateType::Linked);
94 Объявляет — UStateTreeState& StateF = AddChildState(StateA, "Tree1StateF", EStateTreeStateType::State);
95 Объявляет — UStateTreeState& StateG = AddChildState(StateF, "Tree1StateG", EStateTreeStateType::LinkedAsset);
96 Объявляет — UStateTreeState& StateH = AddChildState(StateA, "Tree1StateH", EStateTreeStateType::Linked);
97 Объявляет — UStateTreeState& StateI = AddChildState(StateA, "Tree1StateI", EStateTreeStateType::LinkedAsset);
98 Объявляет — UStateTreeState& StateQ = AddSubTree(EditorData, "Tree1StateQ", EStateTreeStateType::State);
99 Объявляет — UStateTreeState& StateR = AddChildState(StateQ, "Tree1StateR", EStateTreeStateType::State);
100 Объявляет — UStateTreeState& StateS = AddChildState(StateR, "Tree1StateS", EStateTreeStateType::State);
101 Объявляет — UStateTreeState& StateT = AddChildState(StateQ, "Tree1StateT", EStateTreeStateType::Linked);
102 Объявляет — UStateTreeState& StateX = AddSubTree(EditorData, "Tree1StateX", EStateTreeStateType::Subtree);
103 Объявляет — UStateTreeState& StateY = AddChildState(StateX, "Tree1StateY", EStateTreeStateType::State);
105 Вызывает StateE.SetLinkedState(StateX.GetLinkToState())
106 Вызывает StateG.SetLinkedStateAsset(Tree2)
107 Вызывает StateH.SetLinkedState(StateX.GetLinkToState())
108 Вызывает StateI.SetLinkedStateAsset(Tree2)
109 Вызывает StateT.SetLinkedState(StateX.GetLinkToState())
111 Объявляет — FStateTreeCompilerLog Log;
112 Объявляет — FStateTreeCompiler Compiler(Log);
113 Возвращает Compiler.Compile(StateTree) ? &StateTree : nullptr
```

<a id="sym-753996"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::BuildTree2

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 116 · function

```
UStateTree * UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::BuildTree2(TNotNull<UStateTree * > Tree3)
```

AST · строки 116–155

```
130 Объявляет — UStateTree& StateTree = NewStateTree();
131 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
133 Записывает в AddStateTaskIndex значение 0
134 Записывает в AddStateTreeIndex значение 1
135 Объявляет — UStateTreeState& StateA = AddSubTree(EditorData, "Tree2StateA", EStateTreeStateType::State);
136 Объявляет — UStateTreeState& StateB = AddChildState(StateA, "Tree2StateB", EStateTreeStateType::State);
137 Объявляет — UStateTreeState& StateC = AddChildState(StateB, "Tree2StateC", EStateTreeStateType::State);
138 Объявляет — UStateTreeState& StateD = AddChildState(StateB, "Tree2StateD", EStateTreeStateType::Linked);
139 Объявляет — UStateTreeState& StateE = AddChildState(StateB, "Tree2StateE", EStateTreeStateType::LinkedAsset);
140 Объявляет — UStateTreeState& StateQ = AddSubTree(EditorData, "Tree2StateQ", EStateTreeStateType::State);
141 Объявляет — UStateTreeState& StateR = AddChildState(StateQ, "Tree2StateR", EStateTreeStateType::State);
142 Объявляет — UStateTreeState& StateS = AddChildState(StateR, "Tree2StateS", EStateTreeStateType::State);
143 Объявляет — UStateTreeState& StateT = AddChildState(StateQ, "Tree2StateT", EStateTreeStateType::Linked);
144 Объявляет — UStateTreeState& StateX = AddSubTree(EditorData, "Tree2StateX", EStateTreeStateType::Subtree);
145 Объявляет — UStateTreeState& StateY = AddChildState(StateX, "Tree2StateY", EStateTreeStateType::State);
147 Вызывает StateD.SetLinkedState(StateX.GetLinkToState())
148 Вызывает StateE.SetLinkedStateAsset(Tree3)
149 Вызывает StateT.SetLinkedState(StateX.GetLinkToState())
151 Объявляет — FStateTreeCompilerLog Log;
152 Объявляет — FStateTreeCompiler Compiler(Log);
153 Возвращает Compiler.Compile(StateTree) ? &StateTree : nullptr
```

<a id="sym-753997"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::BuildTree3

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 156 · function

```
UStateTree * UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::BuildTree3()
```

AST · строки 156–172

```
161 Объявляет — UStateTree& StateTree = NewStateTree();
162 Объявляет — UStateTreeEditorData& EditorData = *Cast<UStateTreeEditorData>(StateTree.EditorData);
164 Записывает в AddStateTaskIndex значение 0
165 Записывает в AddStateTreeIndex значение 2
166 Объявляет — UStateTreeState& StateA = AddSubTree(EditorData, "Tree3StateA", EStateTreeStateType::Subtree);
167 Объявляет — UStateTreeState& StateB = AddChildState(StateA, "Tree3StateB", EStateTreeStateType::State);
169 Объявляет — FStateTreeCompilerLog Log;
170 Объявляет — FStateTreeCompiler Compiler(Log);
171 Возвращает Compiler.Compile(StateTree) ? &StateTree : nullptr
```

<a id="sym-753998"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::InstantTest

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 174 · function

```
bool UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::InstantTest()
```

AST · строки 174–399

```
176 Объявляет — UStateTree* StateTree3 = BuildTree3();
177 Вызывает AITEST_TRUE(TEXT("StateTree3 should get compiled"), StateTree3 != nullptr)
179 Объявляет — UStateTree* StateTree2 = BuildTree2(StateTree3);
180 Вызывает AITEST_TRUE(TEXT("StateTree2 should get compiled"), StateTree2 != nullptr)
182 Объявляет — UStateTree* StateTree1 = BuildTree1(StateTree2);
183 Вызывает AITEST_TRUE(TEXT("StateTree2 should get compiled"), StateTree1 != nullptr)
186 Вызывает CA_ASSUME(StateTree1)
187 Вызывает CA_ASSUME(StateTree2)
188 Вызывает CA_ASSUME(StateTree3)
190 Объявляет — FStateTreeInstanceData InstanceData;
191 Объявляет — FStateTreeInstanceData OldForceInstanceData;
193 Объявляет — FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, InstanceData);
194 Объявляет — const bool bInitSucceeded = Exec.IsValid();
195 Вызывает AITEST_TRUE(TEXT("StateTree should init"), bInitSucceeded)
198 Объявляет — constexpr int32 Tree1StateAIndex = 0;
199 Объявляет — constexpr int32 Tree1StateQIndex = 9;
200 Объявляет — constexpr int32 Tree1StateXIndex = 13;
201 Вызывает AITEST_TRUE(TEXT("Invalid Tree1StateA index."), StateTree1->GetStates().IsValidIndex(Tree1StateAIndex) && StateTree1->GetStates()[Tree1StateAIndex].Name == "Tree1StateA")
202 Вызывает AITEST_TRUE(TEXT("Invalid Tree1StateQ index."), StateTree1->GetStates().IsValidIndex(Tree1StateQIndex) && StateTree1->GetStates()[Tree1StateQIndex].Name == "Tree1StateQ")
203 Вызывает AITEST_TRUE(TEXT("Invalid Tree1StateX index."), StateTree1->GetStates().IsValidIndex(Tree1StateXIndex) && StateTree1->GetStates()[Tree1StateXIndex].Name == "Tree1StateX")
204 Объявляет — constexpr int32 Tree2StateAIndex = 0;
205 Объявляет — constexpr int32 Tree2StateQIndex = 5;
206 Объявляет — constexpr int32 Tree2StateXIndex = 9;
207 Вызывает AITEST_TRUE(TEXT("Invalid Tree2StateA index."), StateTree2->GetStates().IsValidIndex(Tree2StateAIndex) && StateTree2->GetStates()[Tree2StateAIndex].Name == "Tree2StateA")
208 Вызывает AITEST_TRUE(TEXT("Invalid Tree2StateQ index."), StateTree2->GetStates().IsValidIndex(Tree2StateQIndex) && StateTree2->GetStates()[Tree2StateQIndex].Name == "Tree2StateQ")
209 Вызывает AITEST_TRUE(TEXT("Invalid Tree2StateX index."), StateTree2->GetStates().IsValidIndex(Tree2StateXIndex) && StateTree2->GetStates()[Tree2StateXIndex].Name == "Tree2StateX")
210 Объявляет — constexpr int32 Tree3StateAIndex = 0;
211 Вызывает AITEST_TRUE(TEXT("Invalid Tree3StateA index."), StateTree3->GetStates().IsValidIndex(Tree3StateAIndex) && StateTree3->GetStates()[Tree3StateAIndex].Name == "Tree3StateA")
213 Операция — struct FTransition { FStateTreeStateHandle TargetState; int32 ActiveStateSourceIndex; int32 ActiveTreeSourceIndex; bool bTestNextTree; TArray<FName> ExpectedActiveStateNames; }
222 Объявляет — const FTransition Tree1TransitionsToTest[] = { FTransition{FStateTreeStateHandle(Tree1StateAIndex + 0), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateA"}}, FTransition{FStateTreeStateHandle(Tree1StateAIndex + 1), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateB"}}, FTransition{FStateTreeStateHandle(Tree1StateAIndex + 2), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateB", "Tree1StateC"}}, FTransition{FStateTreeStateHandle(Tree1StateAIndex + 3), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateD"}}, FTransition{FStateTreeStateHandle(Tree1StateAIndex + 4), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateD", "Tree1StateE", "Tree1StateX"}}, FTransition{FStateTreeStateHandle(Tree1StateXIndex + 1), Tree1StateXIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateD", "Tree1StateE", "Tree1StateX", "Tree1StateY"}}, //5 FTransition{FStateTreeStateHandle(Tree1StateAIndex + 5), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateF"}}, FTransition{FStateTreeStateHandle(Tree1StateAIndex + 6), Tree1StateAIndex, 0, true, TArray<FName>{"Tree1StateA", "Tree1StateF", "Tree1StateG", "Tree2StateA"}}, FTransition{FStateTreeStateHandle(Tree1StateAIndex + 7), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateH", "Tree1StateX"}}, FTransition{FStateTreeStateHandle(Tree1StateXIndex + 1), Tree1StateXIndex, 0, false, TArray<FName>{"Tree1StateA", "Tree1StateH", "Tree1StateX", "Tree1StateY"}}, FTransition{FStateTreeStateHandle(Tree1StateAIndex + 8), Tree1StateAIndex, 0, true, TArray<FName>{"Tree1StateA", "Tree1StateI", "Tree2StateA"}}, //10 FTransition{FStateTreeStateHandle(Tree1StateQIndex + 0), Tree1StateAIndex, 0, false, TArray<FName>{"Tree1StateQ"}}, FTransition{FStateTreeStateHandle(Tree1StateQIndex + 1), Tree1StateQIndex, 0, false, TArray<FName>{"Tree1StateQ", "Tree1StateR"}}, FTransition{FStateTreeStateHandle(Tree1StateQIndex + 2), Tree1StateQIndex, 0, false, TArray<FName>{"Tree1StateQ", "Tree1StateR", "Tree1StateS"}}, FTransition{FStateTreeStateHandle(Tree1StateQIndex + 3), Tree1StateQIndex, 0, false, TArray<FName>{"Tree1StateQ", "Tree1StateT", "Tree1StateX"}}, FTransition{FStateTreeStateHandle(Tree1StateXIndex + 1), Tree1StateXIndex, 0, false, TArray<FName>{"Tree1StateQ", "Tree1StateT", "Tree1StateX", "Tree1StateY"}}, //15 };
241 Объявляет — const FTransition Tree2TransitionsToTest[] = { FTransition{FStateTreeStateHandle(Tree2StateAIndex + 0), Tree2StateAIndex, 1, false, TArray<FName>{"Tree2StateA"}}, FTransition{FStateTreeStateHandle(Tree2StateAIndex + 1), Tree2StateAIndex, 1, false, TArray<FName>{"Tree2StateA", "Tree2StateB"}}, FTransition{FStateTreeStateHandle(Tree2StateAIndex + 2), Tree2StateAIndex, 1, false, TArray<FName>{"Tree2StateA", "Tree2StateB", "Tree2StateC"}}, FTransition{FStateTreeStateHandle(Tree2StateAIndex + 3), Tree2StateAIndex, 1, false, TArray<FName>{"Tree2StateA", "Tree2StateB", "Tree2StateD", "Tree2StateX"}}, FTransition{FStateTreeStateHandle(Tree2StateXIndex + 1), Tree2StateXIndex, 1, false, TArray<FName>{"Tree2StateA", "Tree2StateB", "Tree2StateD", "Tree2StateX", "Tree2StateY"}}, FTransition{FStateTreeStateHandle(Tree2StateAIndex + 4), Tree2StateAIndex, 1, true, TArray<FName>{"Tree2StateA", "Tree2StateB", "Tree2StateE", "Tree3StateA"}}, // 5 FTransition{FStateTreeStateHandle(Tree2StateQIndex + 0), Tree2StateAIndex, 1, false, TArray<FName>{"Tree2StateQ"}}, FTransition{FStateTreeStateHandle(Tree2StateQIndex + 1), Tree2StateQIndex, 1, false, TArray<FName>{"Tree2StateQ", "Tree2StateR"}}, FTransition{FStateTreeStateHandle(Tree2StateQIndex + 2), Tree2StateQIndex, 1, false, TArray<FName>{"Tree2StateQ", "Tree2StateR", "Tree2StateS"}}, FTransition{FStateTreeStateHandle(Tree2StateQIndex + 3), Tree2StateQIndex, 1, false, TArray<FName>{"Tree2StateQ", "Tree2StateT", "Tree2StateX"}}, FTransition{FStateTreeStateHandle(Tree2StateXIndex + 1), Tree2StateXIndex, 1, false, TArray<FName>{"Tree2StateQ", "Tree2StateT", "Tree2StateX", "Tree2StateY"}}, //10 };
255 Объявляет — const FTransition Tree3TransitionsToTest[] = { FTransition{FStateTreeStateHandle(Tree3StateAIndex + 0), Tree3StateAIndex, 2, false, TArray<FName>{"Tree3StateA"}}, FTransition{FStateTreeStateHandle(Tree3StateAIndex + 1), Tree3StateAIndex, 2, false, TArray<FName>{"Tree3StateA", "Tree3StateB"}} };
260 Объявляет — const TArrayView<const FTransition> AllTranstionsToTest[] = { MakeConstArrayView(Tree1TransitionsToTest), MakeConstArrayView(Tree2TransitionsToTest), MakeConstArrayView(Tree3TransitionsToTest) };
261 Объявляет — const int32 AllRootStates[] = { Tree1StateAIndex, Tree2StateAIndex, Tree3StateAIndex };
263 Объявляет — auto TestAllTransitions = [&](const auto& RecursiveLambda, int32 TreeIndex, const TArray<FName>& PreviousTreeActiveStateName, bool bUseRoot) { const auto& TreeTransitionsToTest = AllTranstionsToTest[TreeIndex]; for (int32 TransitionIndex = 0; TransitionIndex < TreeTransitionsToTest.Num(); ++TransitionIndex) { TArray<FName> ActiveStateNames; TArray<FRecordedStateTreeTransitionResult> RecordedTransitions; TArray<UE::StateTree::ExecutionContext::FStateHandleContext> ActiveStateHandles; { FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, InstanceData, {}, EStateTreeRecordTransitions::Yes); if (bUseRoot && TreeTransitionsToTest[TransitionIndex].ActiveStateSourceIndex == 0) { Exec.RequestTransition(TreeTransitionsToTest[TransitionIndex].TargetState); } else { TransitionIfTaskIndex = TreeTransitionsToTest[TransitionIndex].ActiveStateSourceIndex; TransitionIfTreeIndex = TreeTransitionsToTest[TransitionIndex].ActiveTreeSourceIndex; TransitionTo = TreeTransitionsToTest[TransitionIndex].TargetState; } Exec.Tick(0.01f); RecordedTransitions = Exec.GetRecordedTransitions(); ActiveStateNames = Exec.GetActiveStateNames(); TArray<FName> ExpectedActiveStateNames = PreviousTreeActiveStateName; ExpectedActiveStateNames.Append(TreeTransitionsToTest[TransitionIndex].ExpectedActiveStateNames); AITEST_TRUE(FString::Printf(TEXT("Normal transition is not in expected states %d:%d"), TreeIndex, TransitionIndex), ActiveStateNames == ExpectedActiveStateNames); // Build force transition ActiveStateHandles.Reserve(ActiveStateNames.Num()); const FStateTreeExecutionState* ExecState = InstanceData.GetExecutionState(); for (const FStateTreeExecutionFrame& CurrentFrame : ExecState->ActiveFrames) { const UStateTree* CurrentStateTree = CurrentFrame.StateTree; for (int32 Index = 0; Index < CurrentFrame.ActiveStates.Num(); Index++) { const FStateTreeStateHandle Handle = CurrentFrame.ActiveStates[Index]; ActiveStateHandles.Emplace(CurrentStateTree, Handle); } } // Reset TransitionIfTaskIndex = INDEX_NONE; TransitionIfTreeIndex = INDEX_NONE; TransitionTo = FStateTreeStateHandle(); Exec.LogClear(); } { FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, OldForceInstanceData); for(const FRecordedStateTreeTransitionResult& ForcedTransition : RecordedTransitions) { AITEST_TRUE(FString::Printf(TEXT("Old Force transition %d:%d"), TreeIndex, TransitionIndex), Exec.ForceTransition(ForcedTransition) != EStateTreeRunStatus::Unset); } const TArray<FName> NewActiveStateNames = Exec.GetActiveStateNames(); AITEST_TRUE(FString::Printf(TEXT("Old force transition is not in expected states %d:%d"), TreeIndex, TransitionIndex), ActiveStateNames == NewActiveStateNames); Exec.LogClear(); } if (TreeTransitionsToTest[TransitionIndex].bTestNextTree) { ActiveStateNames.Pop(); if (!RecursiveLambda(RecursiveLambda, TreeIndex + 1, ActiveStateNames, false)) { return false; } } } return true; };
336 Объявляет — constexpr int32 MaxRules = 4;
337 Объявляет — auto MakeStateSelectionRule = [](int32 Index) { EStateTreeStateSelectionRules Rule = EStateTreeStateSelectionRules::None; if ((Index % 2) == 1) { Rule |= EStateTreeStateSelectionRules::CompletedTransitionStatesCreateNewStates; Rule |= EStateTreeStateSelectionRules::CompletedStateBeforeTransitionSourceFailsTransition; } if (Index >= 2) { Rule |= EStateTreeStateSelectionRules::ReselectedStateCreatesNewStates; } return Rule; };
353 Цикл — for (int32 Index = 0; Index < MaxRules; ++Index)
355   Объявляет — const EStateTreeStateSelectionRules StateSelectionRules = MakeStateSelectionRule(Index);
356   Записывает в InstanceData значение FStateTreeInstanceData()
357   Записывает в OldForceInstanceData значение FStateTreeInstanceData()
359   Объявляет — auto CompileTree = [StateSelectionRules](TNotNull<UStateTree*> StateTree) { StateTree->ResetCompiled(); UStateTreeEditorData* EditorData = CastChecked<UStateTreeEditorData>(StateTree->EditorData); UStateTreeTestSchema* Schema = CastChecked<UStateTreeTestSchema>(EditorData->Schema); Schema->SetStateSelectionRules(StateSelectionRules); FStateTreeCompilerLog Log; FStateTreeCompiler Compiler(Log); return Compiler.Compile(StateTree); };
371   Вызывает AITEST_TRUE("StateTree3 should get compiled", CompileTree(StateTree3))
372   Вызывает AITEST_TRUE("StateTree2 should get compiled", CompileTree(StateTree2))
373   Вызывает AITEST_TRUE("StateTree1 should get compiled", CompileTree(StateTree1))
376   Объявляет — FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, InstanceData);
377   Вызывает Exec.Start()
378   Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Tree1StateA"))
381   Объявляет — FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, OldForceInstanceData);
382   Вызывает Exec.Start()
383   Вызывает AITEST_TRUE(TEXT("In correct states"), Exec.ExpectInActiveStates("Tree1StateA"))
385   Объявляет — bool bCurrentResult = TestAllTransitions(TestAllTransitions, 0, TArray<FName>(), true);
387   Объявляет — FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, InstanceData);
388   Вызывает Exec.Stop()
391   Объявляет — FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, OldForceInstanceData);
392   Вызывает Exec.Stop()
395   Вызывает AITEST_TRUE("Test failed", bCurrentResult)
398 Возвращает true
```

<a id="sym-753999"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::InstantTest::__anon41c274990302

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 264 · function

```
UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::InstantTest::__anon41c274990302(const auto& RecursiveLambda, int32 TreeIndex, const TArray<FName>& PreviousTreeActiveStateName, bool bUseRoot)
```

Лямбда AST · строки 264–334

```
263 Захват лямбды — [&]
265 Объявляет — const auto& TreeTransitionsToTest = AllTranstionsToTest[TreeIndex];
266 Цикл — for (int32 TransitionIndex = 0; TransitionIndex < TreeTransitionsToTest.Num(); ++TransitionIndex)
268   Объявляет — TArray<FName> ActiveStateNames;
269   Объявляет — TArray<FRecordedStateTreeTransitionResult> RecordedTransitions;
270   Объявляет — TArray<UE::StateTree::ExecutionContext::FStateHandleContext> ActiveStateHandles;
272   Объявляет — FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, InstanceData, {}, EStateTreeRecordTransitions::Yes);
274   Если (bUseRoot && TreeTransitionsToTest[TransitionIndex].ActiveStateSourceIndex == 0)
276     Вызывает Exec.RequestTransition(TreeTransitionsToTest[TransitionIndex].TargetState)
278   Иначе
280     Записывает в TransitionIfTaskIndex значение TreeTransitionsToTest[TransitionIndex].ActiveStateSourceIndex
281     Записывает в TransitionIfTreeIndex значение TreeTransitionsToTest[TransitionIndex].ActiveTreeSourceIndex
282     Записывает в TransitionTo значение TreeTransitionsToTest[TransitionIndex].TargetState
285   Вызывает Exec.Tick(0.01f)
287   Записывает в RecordedTransitions значение Exec.GetRecordedTransitions()
289   Записывает в ActiveStateNames значение Exec.GetActiveStateNames()
290   Объявляет — TArray<FName> ExpectedActiveStateNames = PreviousTreeActiveStateName;
291   Вызывает ExpectedActiveStateNames.Append(TreeTransitionsToTest[TransitionIndex].ExpectedActiveStateNames)
292   Вызывает AITEST_TRUE(FString::Printf(TEXT("Normal transition is not in expected states %d:%d"), TreeIndex, TransitionIndex), ActiveStateNames == ExpectedActiveStateNames)
295   Вызывает ActiveStateHandles.Reserve(ActiveStateNames.Num())
296   Объявляет — const FStateTreeExecutionState* ExecState = InstanceData.GetExecutionState();
297   Перебор — for (const FStateTreeExecutionFrame& CurrentFrame : ExecState->ActiveFrames)
299     Объявляет — const UStateTree* CurrentStateTree = CurrentFrame.StateTree;
300     Цикл — for (int32 Index = 0; Index < CurrentFrame.ActiveStates.Num(); Index++)
302       Объявляет — const FStateTreeStateHandle Handle = CurrentFrame.ActiveStates[Index];
303       Вызывает ActiveStateHandles.Emplace(CurrentStateTree, Handle)
308   Записывает в TransitionIfTaskIndex значение INDEX_NONE
309   Записывает в TransitionIfTreeIndex значение INDEX_NONE
310   Записывает в TransitionTo значение FStateTreeStateHandle()
311   Вызывает Exec.LogClear()
314   Объявляет — FTestStateTreeExecutionContext Exec(*StateTree1, *StateTree1, OldForceInstanceData);
315   Перебор — for(const FRecordedStateTreeTransitionResult& ForcedTransition : RecordedTransitions)
317     Вызывает AITEST_TRUE(FString::Printf(TEXT("Old Force transition %d:%d"), TreeIndex, TransitionIndex), Exec.ForceTransition(ForcedTransition) != EStateTreeRunStatus::Unset)
319   Объявляет — const TArray<FName> NewActiveStateNames = Exec.GetActiveStateNames();
320   Вызывает AITEST_TRUE(FString::Printf(TEXT("Old force transition is not in expected states %d:%d"), TreeIndex, TransitionIndex), ActiveStateNames == NewActiveStateNames)
321   Вызывает Exec.LogClear()
324   Если (TreeTransitionsToTest[TransitionIndex].bTestNextTree)
326     Вызывает ActiveStateNames.Pop()
327     Если (!RecursiveLambda(RecursiveLambda, TreeIndex + 1, ActiveStateNames, false))
329       Возвращает false
333 Возвращает true
```

<a id="sym-754000"></a>

## UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::InstantTest::__anon41c274990402

Plugins/Runtime/StateTree/Source/StateTreeTestSuite/Private/StateTreeForceTransitionTest.cpp, строка 338 · function

```
UE::StateTree::Tests::FStateTreeTest_ForceTransition_All::InstantTest::__anon41c274990402(int32 Index)
```

Лямбда AST · строки 338–350

```
337 Захват лямбды — []
339 Объявляет — EStateTreeStateSelectionRules Rule = EStateTreeStateSelectionRules::None;
340 Если ((Index % 2) == 1)
342   Обновляет Rule операцией |= с EStateTreeStateSelectionRules::CompletedTransitionStatesCreateNewStates
343   Обновляет Rule операцией |= с EStateTreeStateSelectionRules::CompletedStateBeforeTransitionSourceFailsTransition
345 Если (Index >= 2)
347   Обновляет Rule операцией |= с EStateTreeStateSelectionRules::ReselectedStateCreatesNewStates
349 Возвращает Rule
```

