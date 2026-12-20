# Записи 619001–620000

[По модулям](README.md) · [Предыдущий том](symbols-0619.md) · [Следующий том](symbols-0621.md)

<a id="sym-619001"></a>

## FGameplayInteractionSyncSlotTagStateTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 124 · function

```
EDataValidationResult FGameplayInteractionSyncSlotTagStateTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

AST · строки 124–141

```
126 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
128 Если (!TagToMonitor.IsValid())
130   Вызывает Context.AddValidationError(LOCTEXT("MissingTagToMonitor", "TagToMonitor property is empty, expecting valid tag."))
131   Записывает в Result значение EDataValidationResult::Invalid
134 Если (!BreakEventTag.IsValid())
136   Вызывает Context.AddValidationError(LOCTEXT("MissingBreakEventTag", "BreakEventTag property is empty, expecting valid tag."))
137   Записывает в Result значение EDataValidationResult::Invalid
140 Возвращает Result
```

<a id="sym-619002"></a>

## FGameplayInteractionSyncSlotTagStateTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.cpp, строка 143 · function

```
FText FGameplayInteractionSyncSlotTagStateTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 143–162

```
145 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
146 Вызывает check(InstanceData)
149 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetSlot)), Formatting);
150 Если (SlotValue.IsEmpty())
152   Записывает в SlotValue значение LOCTEXT("None", "None")
155 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("SyncSlotTagStateRich", "<b>Sync Tag State</> {Tag} <s>on slot</> {Slot}") : LOCTEXT("SyncSlotTagState", "Sync Tag State {Tag} on slot {Slot}");
159 Возвращает FText::FormatNamed(Format, TEXT("Tag"), FText::FromString(TagToMonitor.ToString()), TEXT("Slot"), SlotValue)
```

<a id="sym-619003"></a>

## FGameplayInteractionSyncSlotTagStateTask::FGameplayInteractionSyncSlotTagStateTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 35 · prototype

```
FGameplayInteractionSyncSlotTagStateTask::FGameplayInteractionSyncSlotTagStateTask()
```

[Разбор связанной реализации](symbols-0619.md#sym-618995)

<a id="sym-619004"></a>

## FGameplayInteractionSyncSlotTagStateTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 40 · function

```
const UStruct * FGameplayInteractionSyncSlotTagStateTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619005"></a>

## FGameplayInteractionSyncSlotTagStateTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 42 · prototype

```
bool FGameplayInteractionSyncSlotTagStateTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0619.md#sym-618996)

<a id="sym-619006"></a>

## FGameplayInteractionSyncSlotTagStateTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 43 · prototype

```
EStateTreeRunStatus FGameplayInteractionSyncSlotTagStateTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618997)

<a id="sym-619007"></a>

## FGameplayInteractionSyncSlotTagStateTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 44 · prototype

```
void FGameplayInteractionSyncSlotTagStateTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0619.md#sym-619000)

<a id="sym-619008"></a>

## FGameplayInteractionSyncSlotTagStateTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 46 · prototype

```
EDataValidationResult FGameplayInteractionSyncSlotTagStateTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0620.md#sym-619001)

<a id="sym-619009"></a>

## FGameplayInteractionSyncSlotTagStateTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 47 · prototype

```
FText FGameplayInteractionSyncSlotTagStateTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619002)

<a id="sym-619010"></a>

## FGameplayInteractionSyncSlotTagStateTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 48 · function

```
FName FGameplayInteractionSyncSlotTagStateTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Sync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FName("StateTreeEditorStyle|Node.Sync")
```

<a id="sym-619011"></a>

## FGameplayInteractionSyncSlotTagStateTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagStateTask.h, строка 52 · function

```
FColor FGameplayInteractionSyncSlotTagStateTask::GetIconColor() const
```

AST · строки 52–55

```
54 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-619012"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::FGameplayInteractionSyncSlotTagTransitionTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 14 · function

```
FGameplayInteractionSyncSlotTagTransitionTask::FGameplayInteractionSyncSlotTagTransitionTask()
```

AST · строки 14–21

```
17 Записывает в bShouldCallTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnTick значение false
20 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-619013"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 23 · function

```
bool FGameplayInteractionSyncSlotTagTransitionTask::Link(FStateTreeLinker & Linker)
```

AST · строки 23–27

```
25 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
26 Возвращает true
```

<a id="sym-619014"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 29 · function

```
EStateTreeRunStatus FGameplayInteractionSyncSlotTagTransitionTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 29–134

```
31 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
32 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
34 Вызывает InstanceData.OnEventHandle.Reset()
36 Если (!InstanceData.TargetSlot.IsValid())
38   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Expected valid TargetSlot handle."))
39   Возвращает EStateTreeRunStatus::Failed
42 Объявляет — FOnSmartObjectEvent* OnEventDelegate = SmartObjectSubsystem.GetSlotEventDelegate(InstanceData.TargetSlot);
43 Если (OnEventDelegate == nullptr)
45   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Expected to find event delegate for the slot."))
46   Возвращает EStateTreeRunStatus::Failed
49 Объявляет — bool bHasTransitionToTag = false;
50 Объявляет — bool bHasTransitionFromTag = false;
51 Объявляет — const bool bValidSlowView = SmartObjectSubsystem.ReadSlotData(InstanceData.TargetSlot , [this, &bHasTransitionToTag, &bHasTransitionFromTag](const FConstSmartObjectSlotView& SlotView) { if (SlotView.GetTags().HasTag(TransitionToTag)) { bHasTransitionToTag = true; } else if (SlotView.GetTags().HasTag(TransitionFromTag)) { bHasTransitionFromTag = true; } });
64 Если (!bValidSlowView)
66   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Expected valid slot view."))
67   Возвращает EStateTreeRunStatus::Failed
71 Записывает в InstanceData.State значение EGameplayInteractionSyncSlotTransitionState::WaitingForFromTag
72 Если (bHasTransitionToTag)
75   Вызывает Context.SendEvent(TransitionEventTag)
76   Записывает в InstanceData.State значение EGameplayInteractionSyncSlotTransitionState::Completed
78   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition (initial): (%s) WaitingForToTag match [%s] -> Event %s"), *LexToString(InstanceData.TargetSlot), *TransitionToTag.ToString(), *TransitionEventTag.ToString())
81 Иначе
81   Если (bHasTransitionFromTag)
84     Вызывает SmartObjectSubsystem.SendSlotEvent(InstanceData.TargetSlot, TransitionEventTag)
85     Записывает в InstanceData.State значение EGameplayInteractionSyncSlotTransitionState::WaitingForToTag
87     Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition (initial): (%s) WaitingForFromTag match [%s] -> SOEvent %s"), *LexToString(InstanceData.TargetSlot), *TransitionFromTag.ToString(), *TransitionEventTag.ToString())
93 Если (InstanceData.State != EGameplayInteractionSyncSlotTransitionState::Completed)
95   Записывает в InstanceData.OnEventHandle значение OnEventDelegate->AddLambda( [this, TargetSlot = InstanceData.TargetSlot, InstanceDataRef = Context.GetInstanceDataStructRef(*this), SmartObjectSubsystem = &SmartObjectSubsystem, WeakExecutionContext = Context.MakeWeakExecutionContext()](const FSmartObjectEventData& Data) mutable { if (TargetSlot == Data.SlotHandle && Data.Reason == ESmartObjectChangeReason::OnTagAdded) { if (FInstanceDataType* InstanceData = InstanceDataRef.GetPtr()) { UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition: (%s) Tag %s added"), *LexToString(InstanceData->TargetSlot), *Data.Tag.ToString()); if (InstanceData->State == EGameplayInteractionSyncSlotTransitionState::WaitingForFromTag) { if (Data.Tag.MatchesTag(TransitionFromTag)) { SmartObjectSubsystem->SendSlotEvent(InstanceData->TargetSlot, TransitionEventTag); InstanceData->State = EGameplayInteractionSyncSlotTransitionState::WaitingForToTag; UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition: (%s) WaitingForFromTag match [%s] -> SOEvent %s"), *LexToString(InstanceData->TargetSlot), *TransitionFromTag.ToString(), *TransitionEventTag.ToString()); } } else if (InstanceData->State == EGameplayInteractionSyncSlotTransitionState::WaitingForToTag) { if (Data.Tag.MatchesTag(TransitionToTag)) { WeakExecutionContext.SendEvent(TransitionEventTag); InstanceData->State = EGameplayInteractionSyncSlotTransitionState::Completed; UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition: (%s) WaitingForToTag match [%s] -> Event %s"), *LexToString(InstanceData->TargetSlot), *TransitionToTag.ToString(), *TransitionEventTag.ToString()); } } } } })
133 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-619015"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::EnterState::__anon912d4d840102

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 53 · function

```
FGameplayInteractionSyncSlotTagTransitionTask::EnterState::__anon912d4d840102(const FConstSmartObjectSlotView& SlotView)
```

Лямбда AST · строки 53–62

```
52 Захват лямбды — [this, &bHasTransitionToTag, &bHasTransitionFromTag]
54 Если (SlotView.GetTags().HasTag(TransitionToTag))
56   Записывает в bHasTransitionToTag значение true
58 Иначе
58   Если (SlotView.GetTags().HasTag(TransitionFromTag))
60     Записывает в bHasTransitionFromTag значение true
```

<a id="sym-619016"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::EnterState::__anon912d4d840202

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 97 · function

```
FGameplayInteractionSyncSlotTagTransitionTask::EnterState::__anon912d4d840202(const FSmartObjectEventData& Data)
```

Лямбда AST · строки 97–130

```
96 Захват лямбды — [this, TargetSlot = InstanceData.TargetSlot, InstanceDataRef = Context.GetInstanceDataStructRef(*this), SmartObjectSubsystem = &SmartObjectSubsystem, WeakExecutionContext = Context.MakeWeakExecutionContext()]
98 Если (TargetSlot == Data.SlotHandle && Data.Reason == ESmartObjectChangeReason::OnTagAdded)
101   Если (FInstanceDataType* InstanceData = InstanceDataRef.GetPtr())
103     Вызывает UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition: (%s) Tag %s added"), *LexToString(InstanceData->TargetSlot), *Data.Tag.ToString())
106     Если (InstanceData->State == EGameplayInteractionSyncSlotTransitionState::WaitingForFromTag)
108       Если (Data.Tag.MatchesTag(TransitionFromTag))
110         Вызывает SmartObjectSubsystem->SendSlotEvent(InstanceData->TargetSlot, TransitionEventTag)
111         Записывает в InstanceData->State значение EGameplayInteractionSyncSlotTransitionState::WaitingForToTag
113         Вызывает UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition: (%s) WaitingForFromTag match [%s] -> SOEvent %s"), *LexToString(InstanceData->TargetSlot), *TransitionFromTag.ToString(), *TransitionEventTag.ToString())
117     Иначе
117       Если (InstanceData->State == EGameplayInteractionSyncSlotTransitionState::WaitingForToTag)
119         Если (Data.Tag.MatchesTag(TransitionToTag))
121           Вызывает WeakExecutionContext.SendEvent(TransitionEventTag)
122           Записывает в InstanceData->State значение EGameplayInteractionSyncSlotTransitionState::Completed
124           Вызывает UE_VLOG_UELOG(WeakExecutionContext.GetOwner().Get(), LogStateTree, VeryVerbose, TEXT("[GameplayInteractionSyncSlotTagTransitionTask] Sync transition: (%s) WaitingForToTag match [%s] -> Event %s"), *LexToString(InstanceData->TargetSlot), *TransitionToTag.ToString(), *TransitionEventTag.ToString())
```

<a id="sym-619017"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 136 · function

```
void FGameplayInteractionSyncSlotTagTransitionTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 136–150

```
138 Объявляет — USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
139 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
141 Если (InstanceData.OnEventHandle.IsValid())
143   Если (FOnSmartObjectEvent* OnEventDelegate = SmartObjectSubsystem.GetSlotEventDelegate(InstanceData.TargetSlot))
145     Вызывает OnEventDelegate->Remove(InstanceData.OnEventHandle)
149 Вызывает InstanceData.OnEventHandle.Reset()
```

<a id="sym-619018"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 153 · function

```
EDataValidationResult FGameplayInteractionSyncSlotTagTransitionTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

AST · строки 153–176

```
155 Объявляет — EDataValidationResult Result = EDataValidationResult::Valid;
157 Если (!TransitionFromTag.IsValid())
159   Вызывает Context.AddValidationError(LOCTEXT("MissingTransitionFromTag", "TransitionFromTag property is empty, expecting valid tag."))
160   Записывает в Result значение EDataValidationResult::Invalid
163 Если (!TransitionToTag.IsValid())
165   Вызывает Context.AddValidationError(LOCTEXT("MissingTransitionToTag", "TransitionToTag property is empty, expecting valid tag."))
166   Записывает в Result значение EDataValidationResult::Invalid
169 Если (!TransitionEventTag.IsValid())
171   Вызывает Context.AddValidationError(LOCTEXT("MissingTransitionEventTag", "TransitionEventTag property is empty, expecting valid tag."))
172   Записывает в Result значение EDataValidationResult::Invalid
175 Возвращает Result
```

<a id="sym-619019"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.cpp, строка 178 · function

```
FText FGameplayInteractionSyncSlotTagTransitionTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 178–198

```
180 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
181 Вызывает check(InstanceData)
184 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetSlot)), Formatting);
185 Если (SlotValue.IsEmpty())
187   Записывает в SlotValue значение LOCTEXT("None", "None")
190 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("SyncSlotTagTransitionRich", "<b>Sync Tag Transition</> <s>from</> {FromTag} <s>to</> {ToTag} <s>on slot</> {Slot}") : LOCTEXT("SyncSlotTagTransition", "Sync Tag Transition from {FromTag} to {ToTag} on slot {Slot}");
194 Возвращает FText::FormatNamed(Format, TEXT("FromTag"), FText::FromString(TransitionFromTag.ToString()), TEXT("ToTag"), FText::FromString(TransitionToTag.ToString()), TEXT("Slot"), SlotValue)
```

<a id="sym-619020"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::FGameplayInteractionSyncSlotTagTransitionTask

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 50 · prototype

```
FGameplayInteractionSyncSlotTagTransitionTask::FGameplayInteractionSyncSlotTagTransitionTask()
```

[Разбор связанной реализации](symbols-0620.md#sym-619012)

<a id="sym-619021"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 55 · function

```
const UStruct * FGameplayInteractionSyncSlotTagTransitionTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619022"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 57 · prototype

```
bool FGameplayInteractionSyncSlotTagTransitionTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0620.md#sym-619013)

<a id="sym-619023"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 58 · prototype

```
EStateTreeRunStatus FGameplayInteractionSyncSlotTagTransitionTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619014)

<a id="sym-619024"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 59 · prototype

```
void FGameplayInteractionSyncSlotTagTransitionTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619017)

<a id="sym-619025"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::Compile

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 61 · prototype

```
EDataValidationResult FGameplayInteractionSyncSlotTagTransitionTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0620.md#sym-619018)

<a id="sym-619026"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 62 · prototype

```
FText FGameplayInteractionSyncSlotTagTransitionTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619019)

<a id="sym-619027"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 63 · function

```
FName FGameplayInteractionSyncSlotTagTransitionTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Sync". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FName("StateTreeEditorStyle|Node.Sync")
```

<a id="sym-619028"></a>

## FGameplayInteractionSyncSlotTagTransitionTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/GameplayInteractionSyncSlotTagTransition.h, строка 67 · function

```
FColor FGameplayInteractionSyncSlotTagTransitionTask::GetIconColor() const
```

AST · строки 67–70

```
69 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-619029"></a>

## FPlayMontageStateTreeTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.cpp, строка 12 · function

```
EStateTreeRunStatus FPlayMontageStateTreeTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 12–37

```
14 Если (Montage == nullptr)
16   Возвращает EStateTreeRunStatus::Failed
19 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
21 Объявляет — ACharacter* Character = Cast<ACharacter>(InstanceData.Actor);
22 Если (Character == nullptr)
24   Возвращает EStateTreeRunStatus::Failed
28 Записывает в InstanceData.Time значение 0.f
31 Записывает в InstanceData.ComputedDuration значение Montage->GetPlayLength()
33 Вызывает Character->PlayAnimMontage(Montage)
36 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-619030"></a>

## FPlayMontageStateTreeTask::Tick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.cpp, строка 39 · function

```
EStateTreeRunStatus FPlayMontageStateTreeTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 39–45

```
41 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
43 Обновляет InstanceData.Time операцией += с DeltaTime
44 Возвращает InstanceData.ComputedDuration <= 0.0f ? EStateTreeRunStatus::Running : (InstanceData.Time < InstanceData.ComputedDuration ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Succeeded)
```

<a id="sym-619031"></a>

## FPlayMontageStateTreeTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.cpp, строка 48 · function

```
FText FPlayMontageStateTreeTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 48–71

```
50 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
51 Вызывает check(InstanceData)
54 Объявляет — const FText MontageValue = FText::FromString(GetNameSafe(Montage));
57 Объявляет — FText ActorValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, Actor)), Formatting);
58 Если (ActorValue.IsEmpty())
60   Записывает в ActorValue значение LOCTEXT("None", "None")
63 Если (Formatting == EStateTreeNodeFormatting::RichText)
66   Возвращает FText::Format(LOCTEXT("PlayMontageRich", "<b>Play Montage</> {0} <s>with </>{1}"), MontageValue, ActorValue)
70 Возвращает FText::Format(LOCTEXT("PlayMontage", "Play Montage {0} with {1}"), MontageValue, ActorValue)
```

<a id="sym-619032"></a>

## FPlayMontageStateTreeTask::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.h, строка 38 · function

```
const UStruct * FPlayMontageStateTreeTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619033"></a>

## FPlayMontageStateTreeTask::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.h, строка 40 · prototype

```
EStateTreeRunStatus FPlayMontageStateTreeTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619029)

<a id="sym-619034"></a>

## FPlayMontageStateTreeTask::Tick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.h, строка 41 · prototype

```
EStateTreeRunStatus FPlayMontageStateTreeTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619030)

<a id="sym-619035"></a>

## FPlayMontageStateTreeTask::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.h, строка 43 · prototype

```
FText FPlayMontageStateTreeTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619031)

<a id="sym-619036"></a>

## FPlayMontageStateTreeTask::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.h, строка 44 · function

```
FName FPlayMontageStateTreeTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FName("StateTreeEditorStyle|Node.Animation")
```

<a id="sym-619037"></a>

## FPlayMontageStateTreeTask::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/PlayMontageStateTreeTask.h, строка 48 · function

```
FColor FPlayMontageStateTreeTask::GetIconColor() const
```

AST · строки 48–51

```
50 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-619038"></a>

## FStateTreeTask_FindSlotEntranceLocation::FStateTreeTask_FindSlotEntranceLocation

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_FindSlotEntranceLocation.cpp, строка 13 · function

```
FStateTreeTask_FindSlotEntranceLocation::FStateTreeTask_FindSlotEntranceLocation()
```

AST · строки 13–21

```
14 Инициализирует — : SelectMethod(FSmartObjectSlotEntrySelectionMethod::First)
17 Записывает в bShouldCallTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnTick значение false
20 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-619039"></a>

## FStateTreeTask_FindSlotEntranceLocation::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_FindSlotEntranceLocation.cpp, строка 23 · function

```
bool FStateTreeTask_FindSlotEntranceLocation::Link(FStateTreeLinker & Linker)
```

AST · строки 23–27

```
25 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
26 Возвращает true
```

<a id="sym-619040"></a>

## FStateTreeTask_FindSlotEntranceLocation::UpdateResult

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_FindSlotEntranceLocation.cpp, строка 29 · function

```
bool FStateTreeTask_FindSlotEntranceLocation::UpdateResult(const FStateTreeExecutionContext & Context) const
```

AST · строки 29–70

```
31 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
32 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
34 Если (!InstanceData.ReferenceSlot.IsValid())
36   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[StateTreeTask_FindSlotNavigationLocation] Expected valid ReferenceSlot handle."))
37   Возвращает false
40 Если (!InstanceData.UserActor)
42   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[StateTreeTask_FindSlotNavigationLocation] Expected valid UserActor handle."))
43   Возвращает false
46 Объявляет — FSmartObjectSlotEntranceLocationRequest Request;
47 Записывает в Request.UserActor значение InstanceData.UserActor
48 Записывает в Request.ValidationFilter значение ValidationFilter
49 Записывает в Request.SelectMethod значение SelectMethod
50 Записывает в Request.bProjectNavigationLocation значение bProjectNavigationLocation
51 Записывает в Request.bTraceGroundLocation значение bTraceGroundLocation
52 Записывает в Request.bCheckEntranceLocationOverlap значение bCheckEntranceLocationOverlap
53 Записывает в Request.bCheckSlotLocationOverlap значение bCheckSlotLocationOverlap
54 Записывает в Request.bCheckTransitionTrajectory значение bCheckTransitionTrajectory
55 Записывает в Request.bUseUpAxisLockedRotation значение bUseUpAxisLockedRotation
56 Записывает в Request.bUseSlotLocationAsFallback значение bUseSlotLocationAsFallbackCandidate
58 Записывает в Request.LocationType значение LocationType
59 Записывает в Request.SearchLocation значение InstanceData.UserActor->GetActorLocation()
61 Объявляет — FSmartObjectSlotEntranceLocationResult EntryLocation;
62 Если (SmartObjectSubsystem.FindEntranceLocationForSlot(InstanceData.ReferenceSlot, Request, EntryLocation))
64   Записывает в InstanceData.EntryTransform значение FTransform(EntryLocation.Rotation, EntryLocation.Location)
65   Записывает в InstanceData.EntranceTags значение EntryLocation.Tags
66   Возвращает true
69 Возвращает false
```

<a id="sym-619041"></a>

## FStateTreeTask_FindSlotEntranceLocation::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_FindSlotEntranceLocation.cpp, строка 72 · function

```
EStateTreeRunStatus FStateTreeTask_FindSlotEntranceLocation::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 72–80

```
74 Если (!UpdateResult(Context))
76   Возвращает EStateTreeRunStatus::Failed
79 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-619042"></a>

## FStateTreeTask_FindSlotEntranceLocation::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_FindSlotEntranceLocation.cpp, строка 83 · function

```
FText FStateTreeTask_FindSlotEntranceLocation::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 83–112

```
85 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
86 Вызывает check(InstanceData)
89 Объявляет — FText SlotValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, ReferenceSlot)), Formatting);
90 Если (SlotValue.IsEmpty())
92   Записывает в SlotValue значение LOCTEXT("None", "None")
96 Объявляет — FText ActorValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, UserActor)), Formatting);
97 Если (ActorValue.IsEmpty())
99   Записывает в ActorValue значение LOCTEXT("None", "None")
102 Объявляет — const FText LocationTypeText = UEnum::GetDisplayValueAsText(LocationType);
104 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("FindSlotEntranceLocationRich", "<b>Find {EntryOrExit} Location</> <s>for slot</> {Slot} <s>with</> {Actor}") : LOCTEXT("FindSlotEntranceLocation", "Find {EntryOrExit} Location for slot {Slot} with {Actor}");
108 Возвращает FText::FormatNamed(Format, TEXT("EntryOrExit"), LocationTypeText, TEXT("Slot"), SlotValue, TEXT("Actor"), ActorValue)
```

<a id="sym-619043"></a>

## FStateTreeTask_GetSlotEntranceTags::FStateTreeTask_GetSlotEntranceTags

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.cpp, строка 13 · function

```
FStateTreeTask_GetSlotEntranceTags::FStateTreeTask_GetSlotEntranceTags()
```

AST · строки 13–20

```
16 Записывает в bShouldCallTick значение false
18 Записывает в bShouldCopyBoundPropertiesOnTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-619044"></a>

## FStateTreeTask_GetSlotEntranceTags::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.cpp, строка 22 · function

```
bool FStateTreeTask_GetSlotEntranceTags::Link(FStateTreeLinker & Linker)
```

AST · строки 22–26

```
24 Вызывает Linker.LinkExternalData(SmartObjectSubsystemHandle)
25 Возвращает true
```

<a id="sym-619045"></a>

## FStateTreeTask_GetSlotEntranceTags::UpdateResult

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.cpp, строка 28 · function

```
bool FStateTreeTask_GetSlotEntranceTags::UpdateResult(const FStateTreeExecutionContext & Context) const
```

AST · строки 28–57

```
30 Объявляет — const USmartObjectSubsystem& SmartObjectSubsystem = Context.GetExternalData(SmartObjectSubsystemHandle);
31 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
33 Если (!InstanceData.SlotEntranceHandle.IsValid())
35   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("[FStateTreeTask_GetSlotEntranceLocation] Expected valid SlotEntranceHandle handle."))
36   Возвращает false
40 Объявляет — FSmartObjectSlotEntranceLocationRequest Request;
41 Записывает в Request.UserActor значение nullptr
42 Записывает в Request.ValidationFilter значение USmartObjectSlotValidationFilter::StaticClass()
43 Записывает в Request.bProjectNavigationLocation значение false
44 Записывает в Request.bTraceGroundLocation значение false
45 Записывает в Request.bCheckEntranceLocationOverlap значение false
46 Записывает в Request.bCheckSlotLocationOverlap значение false
47 Записывает в Request.bCheckTransitionTrajectory значение false
49 Объявляет — FSmartObjectSlotEntranceLocationResult EntryLocation;
50 Если (SmartObjectSubsystem.UpdateEntranceLocation(InstanceData.SlotEntranceHandle, Request, EntryLocation))
52   Записывает в InstanceData.EntranceTags значение EntryLocation.Tags
53   Возвращает true
56 Возвращает false
```

<a id="sym-619046"></a>

## FStateTreeTask_GetSlotEntranceTags::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.cpp, строка 59 · function

```
EStateTreeRunStatus FStateTreeTask_GetSlotEntranceTags::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 59–67

```
61 Если (!UpdateResult(Context))
63   Возвращает EStateTreeRunStatus::Failed
66 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-619047"></a>

## FStateTreeTask_GetSlotEntranceTags::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.cpp, строка 70 · function

```
FText FStateTreeTask_GetSlotEntranceTags::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 70–88

```
72 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
73 Вызывает check(InstanceData)
76 Объявляет — FText SlotEntranceValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, SlotEntranceHandle)), Formatting);
77 Если (SlotEntranceValue.IsEmpty())
79   Записывает в SlotEntranceValue значение LOCTEXT("None", "None")
82 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("GetSlotEntranceTagsRich", "<b>Get Entrance Tags</> <s>for slot</> {Slot}") : LOCTEXT("GetSlotEntranceTags", "Get Entrance Tags for slot {Slot}");
86 Возвращает FText::FormatNamed(Format, TEXT("Slot"), SlotEntranceValue)
```

<a id="sym-619048"></a>

## FStateTreeTask_GetSlotEntranceTags::FStateTreeTask_GetSlotEntranceTags

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 35 · prototype

```
FStateTreeTask_GetSlotEntranceTags::FStateTreeTask_GetSlotEntranceTags()
```

[Разбор связанной реализации](symbols-0620.md#sym-619043)

<a id="sym-619049"></a>

## FStateTreeTask_GetSlotEntranceTags::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 40 · function

```
const UStruct * FStateTreeTask_GetSlotEntranceTags::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619050"></a>

## FStateTreeTask_GetSlotEntranceTags::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 42 · prototype

```
bool FStateTreeTask_GetSlotEntranceTags::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0620.md#sym-619044)

<a id="sym-619051"></a>

## FStateTreeTask_GetSlotEntranceTags::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 43 · prototype

```
EStateTreeRunStatus FStateTreeTask_GetSlotEntranceTags::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619046)

<a id="sym-619052"></a>

## FStateTreeTask_GetSlotEntranceTags::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 45 · prototype

```
FText FStateTreeTask_GetSlotEntranceTags::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619047)

<a id="sym-619053"></a>

## FStateTreeTask_GetSlotEntranceTags::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 46 · function

```
FName FStateTreeTask_GetSlotEntranceTags::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-619054"></a>

## FStateTreeTask_GetSlotEntranceTags::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 50 · function

```
FColor FStateTreeTask_GetSlotEntranceTags::GetIconColor() const
```

AST · строки 50–53

```
52 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-619055"></a>

## FStateTreeTask_GetSlotEntranceTags::UpdateResult

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_GetSlotEntranceTags.h, строка 55 · prototype

```
bool FStateTreeTask_GetSlotEntranceTags::UpdateResult(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619045)

<a id="sym-619056"></a>

## FStateTreeTask_PlayContextualAnim::FStateTreeTask_PlayContextualAnim

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 20 · function

```
FStateTreeTask_PlayContextualAnim::FStateTreeTask_PlayContextualAnim()
```

AST · строки 20–24

```
22 Записывает в bShouldCopyBoundPropertiesOnTick значение false
23 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-619057"></a>

## FStateTreeTask_PlayContextualAnim::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 26 · function

```
EStateTreeRunStatus FStateTreeTask_PlayContextualAnim::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 26–32

```
28 Объявляет — UInstanceDataType* InstanceData = Context.GetInstanceDataPtr<UInstanceDataType>(*this);
29 Вызывает check(InstanceData)
31 Возвращает InstanceData->OnEnterState(Context)
```

<a id="sym-619058"></a>

## FStateTreeTask_PlayContextualAnim::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 34 · function

```
void FStateTreeTask_PlayContextualAnim::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 34–40

```
36 Объявляет — UInstanceDataType* InstanceData = Context.GetInstanceDataPtr<UInstanceDataType>(*this);
37 Вызывает check(InstanceData)
39 Вызывает InstanceData->OnExitState()
```

<a id="sym-619059"></a>

## FStateTreeTask_PlayContextualAnim::Tick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 42 · function

```
EStateTreeRunStatus FStateTreeTask_PlayContextualAnim::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 42–48

```
44 Объявляет — UInstanceDataType* InstanceData = Context.GetInstanceDataPtr<UInstanceDataType>(*this);
45 Вызывает check(InstanceData)
47 Возвращает InstanceData->OnTick(Context, DeltaTime)
```

<a id="sym-619060"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnEnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 54 · function

```
EStateTreeRunStatus UStateTreeTask_PlayContextualAnim_InstanceData::OnEnterState(const FStateTreeExecutionContext & Context)
```

AST · строки 54–99

```
56 Если (SceneAsset == nullptr || !SceneAsset->HasValidData())
58   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Invalid Scene Asset"), __FUNCTION__)
59   Возвращает EStateTreeRunStatus::Failed
63 Если (PrimaryActor == nullptr)
65   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Invalid PrimaryActor"), __FUNCTION__)
66   Возвращает EStateTreeRunStatus::Failed
70 Если (SecondaryActor == nullptr || SecondaryRole == NAME_None)
72   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Invalid SecondaryActor (%s) or Role (%s)"), __FUNCTION__, *GetNameSafe(SecondaryActor), *SecondaryRole.ToString())
74   Возвращает EStateTreeRunStatus::Failed
77 Объявляет — UAnimInstance* AnimInstance = UContextualAnimUtilities::TryGetAnimInstance(SecondaryActor);
78 Если (AnimInstance == nullptr)
80   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Invalid AnimInstance. Actor: %s"), __FUNCTION__, *GetNameSafe(SecondaryActor))
82   Возвращает EStateTreeRunStatus::Failed
85 Объявляет — const EStateTreeRunStatus Result = Play(Context);
87 Если (Result == EStateTreeRunStatus::Failed)
89   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Failed to play the interaction"), __FUNCTION__)
90   Возвращает EStateTreeRunStatus::Failed
93 Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Log, TEXT("%hs: %s - %s"), __FUNCTION__, *GetName(), *UEnum::GetValueAsString(Result))
95 Вызывает AnimInstance->OnMontageBlendingOut.AddUniqueDynamic(this, &UStateTreeTask_PlayContextualAnim_InstanceData::OnMontageEnded)
96 Вызывает AnimInstance->OnPlayMontageNotifyBegin.AddUniqueDynamic(this, &UStateTreeTask_PlayContextualAnim_InstanceData::OnNotifyBeginReceived)
98 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-619061"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::StartContextualAnim

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 101 · function

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::StartContextualAnim(const FStateTreeExecutionContext & Context) const
```

AST · строки 101–184

```
103 Объявляет — int32 SectionIdx = SceneAsset->GetSectionIndex(SectionName);
104 Если (SectionIdx == INDEX_NONE)
106   Записывает в SectionIdx значение 0
107   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs. '%s' is not a valid section name in %s. Falling back to first section!"), __FUNCTION__, *SectionName.ToString(), *GetNameSafe(SceneAsset))
114 Объявляет — int32 AnimSetIdx = 0;
115 Объявляет — const int32 NumSets = SceneAsset->GetNumAnimSetsInSection(SectionIdx);
116 Если (NumSets > 1)
118   Объявляет — const FContextualAnimSceneSection* Section = SceneAsset->GetSection(SectionIdx);
120   Объявляет — int32 TotalWeight = 0;
121   Цикл — for (int32 Idx = 0; Idx < NumSets; Idx++)
123     Обновляет TotalWeight операцией += с FMath::Max(Section->GetAnimSet(Idx)->RandomWeight, 0)
126   Объявляет — int32 RandomValue = FMath::RandRange(0, TotalWeight);
127   Цикл — for (int32 Idx = 0; Idx < NumSets; Idx++)
129     Обновляет RandomValue операцией -= с FMath::Max(Section->GetAnimSet(Idx)->RandomWeight, 0)
130     Если (RandomValue <= 0)
132       Записывает в AnimSetIdx значение Idx
133       Выходит из ближайшего цикла или switch — break;
138 Объявляет — const FName PrimaryRole = SceneAsset->GetPrimaryRole();
139 Объявляет — FContextualAnimSceneBindings Bindings = FContextualAnimSceneBindings(*SceneAsset);
142 Если (Bindings.BindActorToRole(*PrimaryActor, PrimaryRole, SectionIdx, AnimSetIdx) == false)
144   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Failed to bind PrimaryActor"), __FUNCTION__)
145   Возвращает false
149 Если (Bindings.BindActorToRole(*SecondaryActor, SecondaryRole, SectionIdx, AnimSetIdx) == false)
151   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Failed to bind SecondaryActor"), __FUNCTION__)
152   Возвращает false
157 Если (TertiaryActor && TertiaryRole != NAME_None)
159   Если (Bindings.BindActorToRole(*TertiaryActor, TertiaryRole, SectionIdx, AnimSetIdx) == false)
161     Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Invalid TertiaryActor (%s) or Role (%s)"), __FUNCTION__, *GetNameSafe(TertiaryActor), *TertiaryRole.ToString())
163     Возвращает false
168 Если (!Bindings.IsValid())
170   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Invalid Bindings."), __FUNCTION__)
171   Возвращает false
176 Вызывает Bindings.GenerateUniqueId()
178 Объявляет — UContextualAnimSceneActorComponent* SceneActorComp = SecondaryActor->FindComponentByClass<UContextualAnimSceneActorComponent>();
179 Вызывает check(SceneActorComp)
181 Вызывает SceneActorComp->StartContextualAnimScene(Bindings, WarpTargets)
183 Возвращает true
```

<a id="sym-619062"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::JoinContextualAnim

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 186 · function

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::JoinContextualAnim(const FStateTreeExecutionContext & Context) const
```

AST · строки 186–199

```
188 Объявляет — UContextualAnimSceneActorComponent* SceneActorComp = PrimaryActor->FindComponentByClass<UContextualAnimSceneActorComponent>();
189 Если (SceneActorComp == nullptr)
191   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Missing SceneActorComp on PrimaryActor"), __FUNCTION__)
192   Возвращает false
195 Объявляет — const bool bResult = SceneActorComp->LateJoinContextualAnimScene(SecondaryActor, SecondaryRole, WarpTargets);
196 Вызывает UE_CVLOG_UELOG(!bResult, Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: LateJoinContextualAnimScene Failed"), __FUNCTION__)
198 Возвращает bResult
```

<a id="sym-619063"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::TransitionSingleActor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 201 · function

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::TransitionSingleActor(const FStateTreeExecutionContext & Context) const
```

AST · строки 201–231

```
203 Объявляет — UContextualAnimSceneActorComponent* SceneActorComp = SecondaryActor->FindComponentByClass<UContextualAnimSceneActorComponent>();
204 Если (SceneActorComp == nullptr)
206   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Missing SceneActorComp on SecondaryActor"), __FUNCTION__)
207   Возвращает false
210 Объявляет — const UContextualAnimSceneAsset* Asset = SceneActorComp->GetBindings().GetSceneAsset();
211 Если (Asset == nullptr)
213   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Invalid SceneAsset"), __FUNCTION__)
214   Возвращает false
217 Объявляет — const int32 SectionIdx = Asset->GetSectionIndex(SectionName);
218 Если (SectionIdx == INDEX_NONE)
220   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: '%s' is not a valid section name in %s"), __FUNCTION__, *SectionName.ToString(), *GetNameSafe(Asset))
222   Возвращает false
227 Объявляет — const bool bResult = SceneActorComp->TransitionSingleActor(SectionIdx, 0, WarpTargets);
228 Вызывает UE_CVLOG_UELOG(!bResult, Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed."), __FUNCTION__)
230 Возвращает bResult
```

<a id="sym-619064"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::TransitionAllActors

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 233 · function

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::TransitionAllActors(const FStateTreeExecutionContext & Context) const
```

AST · строки 233–246

```
235 Объявляет — UContextualAnimSceneActorComponent* SceneActorComp = SecondaryActor->FindComponentByClass<UContextualAnimSceneActorComponent>();
236 Если (SceneActorComp == nullptr)
238   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: Missing SceneActorComp on SecondaryActor"), __FUNCTION__)
239   Возвращает false
242 Объявляет — const bool bResult = SceneActorComp->TransitionContextualAnimScene(SectionName, WarpTargets);
243 Вызывает UE_CVLOG_UELOG(!bResult, Context.GetOwner(), LogStateTree, Warning, TEXT("%hs Failed. Reason: TransitionContextualAnimScene Failed"), __FUNCTION__)
245 Возвращает bResult
```

<a id="sym-619065"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 248 · function

```
void UStateTreeTask_PlayContextualAnim_InstanceData::OnExitState()
```

Передаёт управление CleanUp без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает CleanUp()
```

<a id="sym-619066"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnTick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 253 · function

```
EStateTreeRunStatus UStateTreeTask_PlayContextualAnim_InstanceData::OnTick(const FStateTreeExecutionContext & Context,float DeltaTime)
```

AST · строки 253–277

```
255 Если (bMontageInterrupted)
257   Возвращает EStateTreeRunStatus::Failed
260 Если (!bLoopForever && CompletedLoops >= LoopsToRun)
262   Возвращает EStateTreeRunStatus::Succeeded
266 Объявляет — EStateTreeRunStatus RunStatus = EStateTreeRunStatus::Running;
267 Если (TimeBeforeStartingNewLoop.IsSet())
269   Обновляет *TimeBeforeStartingNewLoop операцией -= с DeltaTime
270   Если (*TimeBeforeStartingNewLoop <= 0.f)
272     Записывает в RunStatus значение Play(Context)
276 Возвращает RunStatus
```

<a id="sym-619067"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::Play

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 279 · function

```
EStateTreeRunStatus UStateTreeTask_PlayContextualAnim_InstanceData::Play(const FStateTreeExecutionContext & Context)
```

AST · строки 279–303

```
282 Вызывает TimeBeforeStartingNewLoop.Reset()
284 Объявляет — bool bResult = false;
285 Выбор ветви — switch (ExecutionMethod)
287   Ветка EPlayContextualAnimExecutionMethod::StartInteraction
288     Записывает в bResult значение StartContextualAnim(Context)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка EPlayContextualAnimExecutionMethod::JoinInteraction
291     Записывает в bResult значение JoinContextualAnim(Context)
292     Выходит из ближайшего цикла или switch — break;
293   Ветка EPlayContextualAnimExecutionMethod::TransitionAllActors
294     Записывает в bResult значение TransitionAllActors(Context)
295     Выходит из ближайшего цикла или switch — break;
296   Ветка EPlayContextualAnimExecutionMethod::TransitionSingleActor
297     Записывает в bResult значение TransitionSingleActor(Context)
298     Выходит из ближайшего цикла или switch — break;
299   Ветка default
299     Вызывает check(false)
299     Выходит из ближайшего цикла или switch — break;
302 Возвращает bResult ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Failed
```

<a id="sym-619068"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::CleanUp

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 305 · function

```
void UStateTreeTask_PlayContextualAnim_InstanceData::CleanUp()
```

AST · строки 305–317

```
307 Записывает в CompletedLoops значение 0
308 Записывает в bMontageInterrupted значение false
309 Записывает в bExpectInterruptionFromNotifyEventLoop значение false
310 Вызывает TimeBeforeStartingNewLoop.Reset()
312 Если (UAnimInstance* AnimInstance = UContextualAnimUtilities::TryGetAnimInstance(SecondaryActor))
314   Вызывает AnimInstance->OnMontageBlendingOut.RemoveDynamic(this, &UStateTreeTask_PlayContextualAnim_InstanceData::OnMontageEnded)
315   Вызывает AnimInstance->OnPlayMontageNotifyBegin.RemoveDynamic(this, &UStateTreeTask_PlayContextualAnim_InstanceData::OnNotifyBeginReceived)
```

<a id="sym-619069"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnMontageEnded

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 319 · function

```
void UStateTreeTask_PlayContextualAnim_InstanceData::OnMontageEnded(UAnimMontage * const EndedMontage,const bool bInterrupted)
```

AST · строки 319–345

```
323 Если (bWaitForNotifyEventToEnd && bInterrupted && bExpectInterruptionFromNotifyEventLoop)
325   Записывает в bExpectInterruptionFromNotifyEventLoop значение false
327   Завершает вызов без значения
331 Если (bWaitForNotifyEventToEnd && !bInterrupted)
333   Завершает вызов без значения
336 Вызывает UE_LOGF(LogStateTree, Verbose, "%s EndedMontage: %ls bInterrupted: %d", __FUNCTION__, *GetNameSafe(EndedMontage), bInterrupted)
338 Если (bInterrupted)
340   Записывает в bMontageInterrupted значение true
343 Операция — CompletedLoops++
344 Записывает в TimeBeforeStartingNewLoop значение FMath::FRandRange(FMath::Max(0.0f, DelayBetweenLoops - RandomDeviationBetweenLoops), (DelayBetweenLoops + RandomDeviationBetweenLoops))
```

<a id="sym-619070"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnNotifyBeginReceived

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 347 · function

```
void UStateTreeTask_PlayContextualAnim_InstanceData::OnNotifyBeginReceived(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

AST · строки 347–359

```
349 Вызывает UE_LOGF(LogStateTree, Verbose, "%s NotifyName: %ls Anim: %ls", __FUNCTION__, *NotifyName.ToString(), *GetNameSafe(BranchingPointNotifyPayload.SequenceAsset))
352 Если (bWaitForNotifyEventToEnd && NotifyEventNameToEnd == NotifyName)
354   Записывает в bExpectInterruptionFromNotifyEventLoop значение true
356   Операция — CompletedLoops++
357   Записывает в TimeBeforeStartingNewLoop значение FMath::FRandRange(FMath::Max(0.0f, DelayBetweenLoops - RandomDeviationBetweenLoops), (DelayBetweenLoops + RandomDeviationBetweenLoops))
```

<a id="sym-619071"></a>

## FStateTreeTask_PlayContextualAnim::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.cpp, строка 362 · function

```
FText FStateTreeTask_PlayContextualAnim::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 362–412

```
364 Объявляет — const UInstanceDataType* InstanceData = InstanceDataView.GetPtr<UInstanceDataType>();
365 Вызывает check(InstanceData)
368 Объявляет — FText SceneAssetValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(UInstanceDataType, SceneAsset)), Formatting);
369 Если (SceneAssetValue.IsEmpty())
371   Записывает в SceneAssetValue значение FText::FromString(GetNameSafe(InstanceData->SceneAsset))
375 Объявляет — FText SectionNameValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(UInstanceDataType, SectionName)), Formatting);
376 Если (SectionNameValue.IsEmpty())
378   Записывает в SectionNameValue значение FText::FromName(InstanceData->SectionName)
382 Объявляет — TArray<FText> Roles;
383 Объявляет — const FText PrimaryActorValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(UInstanceDataType, PrimaryActor)), Formatting);
384 Если (!PrimaryActorValue.IsEmpty())
386   Вызывает Roles.Add(PrimaryActorValue)
388 Объявляет — const FText SecondaryActorValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(UInstanceDataType, SecondaryActor)), Formatting);
389 Если (!SecondaryActorValue.IsEmpty())
391   Вызывает Roles.Add(SecondaryActorValue)
393 Объявляет — const FText TertiaryActorValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(UInstanceDataType, TertiaryActor)), Formatting);
394 Если (!TertiaryActorValue.IsEmpty())
396   Вызывает Roles.Add(TertiaryActorValue)
399 Если (Roles.IsEmpty())
401   Вызывает Roles.Add(LOCTEXT("None", "None"))
404 Если (Formatting == EStateTreeNodeFormatting::RichText)
407   Возвращает FText::Format(LOCTEXT("PlayContextualAnimRich", "<b>Play CAS</> {0}/{1} <s>with </>{2}"), SceneAssetValue, SectionNameValue, FText::Join(FText::FromString(", "), Roles))
411 Возвращает FText::Format(LOCTEXT("PlayContextualAnim", "Play CAS {0}/{1} with {2}"), SceneAssetValue, SectionNameValue, FText::Join(FText::FromString(", "), Roles))
```

<a id="sym-619072"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnEnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 113 · prototype

```
EStateTreeRunStatus UStateTreeTask_PlayContextualAnim_InstanceData::OnEnterState(const FStateTreeExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0620.md#sym-619060)

<a id="sym-619073"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::StartContextualAnim

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 116 · prototype

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::StartContextualAnim(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619061)

Комментарий исходника

```
Start a new interaction
```

<a id="sym-619074"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::JoinContextualAnim

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 119 · prototype

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::JoinContextualAnim(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619062)

Комментарий исходника

```
Join an existing interaction
```

<a id="sym-619075"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::TransitionSingleActor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 122 · prototype

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::TransitionSingleActor(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619063)

Комментарий исходника

```
Transition a single actor in an interaction to a different section
```

<a id="sym-619076"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::TransitionAllActors

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 125 · prototype

```
bool UStateTreeTask_PlayContextualAnim_InstanceData::TransitionAllActors(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619064)

Комментарий исходника

```
Transition all the actors in an interaction to a different sections
```

<a id="sym-619077"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 127 · prototype

```
void UStateTreeTask_PlayContextualAnim_InstanceData::OnExitState()
```

[Разбор связанной реализации](symbols-0620.md#sym-619065)

<a id="sym-619078"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnTick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 129 · prototype

```
EStateTreeRunStatus UStateTreeTask_PlayContextualAnim_InstanceData::OnTick(const FStateTreeExecutionContext & Context,float DeltaTime)
```

[Разбор связанной реализации](symbols-0620.md#sym-619066)

<a id="sym-619079"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::Play

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 131 · prototype

```
EStateTreeRunStatus UStateTreeTask_PlayContextualAnim_InstanceData::Play(const FStateTreeExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0620.md#sym-619067)

<a id="sym-619080"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::CleanUp

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 133 · prototype

```
void UStateTreeTask_PlayContextualAnim_InstanceData::CleanUp()
```

[Разбор связанной реализации](symbols-0620.md#sym-619068)

<a id="sym-619081"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnMontageEnded

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 136 · prototype

```
void UStateTreeTask_PlayContextualAnim_InstanceData::OnMontageEnded(UAnimMontage * const EndedMontage,const bool bInterrupted)
```

[Разбор связанной реализации](symbols-0620.md#sym-619069)

<a id="sym-619082"></a>

## UStateTreeTask_PlayContextualAnim_InstanceData::OnNotifyBeginReceived

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 139 · prototype

```
void UStateTreeTask_PlayContextualAnim_InstanceData::OnNotifyBeginReceived(FName NotifyName,const FBranchingPointNotifyPayload & BranchingPointNotifyPayload)
```

[Разбор связанной реализации](symbols-0620.md#sym-619070)

<a id="sym-619083"></a>

## FStateTreeTask_PlayContextualAnim::FStateTreeTask_PlayContextualAnim

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 149 · prototype

```
FStateTreeTask_PlayContextualAnim::FStateTreeTask_PlayContextualAnim()
```

[Разбор связанной реализации](symbols-0620.md#sym-619056)

<a id="sym-619084"></a>

## FStateTreeTask_PlayContextualAnim::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 151 · function

```
const UStruct * FStateTreeTask_PlayContextualAnim::GetInstanceDataType() const
```

Возвращает результат UInstanceDataType::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает UInstanceDataType::StaticClass()
```

<a id="sym-619085"></a>

## FStateTreeTask_PlayContextualAnim::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 153 · prototype

```
EStateTreeRunStatus FStateTreeTask_PlayContextualAnim::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619057)

<a id="sym-619086"></a>

## FStateTreeTask_PlayContextualAnim::ExitState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 155 · prototype

```
void FStateTreeTask_PlayContextualAnim::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619058)

<a id="sym-619087"></a>

## FStateTreeTask_PlayContextualAnim::Tick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 157 · prototype

```
EStateTreeRunStatus FStateTreeTask_PlayContextualAnim::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619059)

<a id="sym-619088"></a>

## FStateTreeTask_PlayContextualAnim::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 160 · prototype

```
FText FStateTreeTask_PlayContextualAnim::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619071)

<a id="sym-619089"></a>

## FStateTreeTask_PlayContextualAnim::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 161 · function

```
FName FStateTreeTask_PlayContextualAnim::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает FName("StateTreeEditorStyle|Node.Animation")
```

<a id="sym-619090"></a>

## FStateTreeTask_PlayContextualAnim::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Private/StateTree/StateTreeTask_PlayContextualAnim.h, строка 165 · function

```
FColor FStateTreeTask_PlayContextualAnim::GetIconColor() const
```

AST · строки 165–168

```
167 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-619091"></a>

## FGameplayInteractionContext::GetClaimedHandle

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 27 · function

```
const FSmartObjectClaimHandle & FGameplayInteractionContext::GetClaimedHandle() const
```

Границы Ctags · строки 27–30

```
29 Возвращает ClaimedHandle
```

<a id="sym-619092"></a>

## FGameplayInteractionContext::SetClaimedHandle

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 32 · function

```
void FGameplayInteractionContext::SetClaimedHandle(const FSmartObjectClaimHandle & InClaimedHandle)
```

Выполняет присваивание ClaimedHandle из InClaimedHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в ClaimedHandle значение InClaimedHandle
```

<a id="sym-619093"></a>

## FGameplayInteractionContext::SetSlotEntranceHandle

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 37 · function

```
void FGameplayInteractionContext::SetSlotEntranceHandle(const FSmartObjectSlotEntranceHandle InSlotEntranceHandle)
```

Выполняет присваивание SlotEntranceHandle из InSlotEntranceHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в SlotEntranceHandle значение InSlotEntranceHandle
```

<a id="sym-619094"></a>

## FGameplayInteractionContext::SetContextActor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 42 · function

```
void FGameplayInteractionContext::SetContextActor(AActor * InContextActor)
```

Выполняет присваивание ContextActor из InContextActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в ContextActor значение InContextActor
```

<a id="sym-619095"></a>

## FGameplayInteractionContext::SetSmartObjectActor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 47 · function

```
void FGameplayInteractionContext::SetSmartObjectActor(AActor * InSmartObjectActor)
```

Выполняет присваивание SmartObjectActor из InSmartObjectActor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в SmartObjectActor значение InSmartObjectActor
```

<a id="sym-619096"></a>

## FGameplayInteractionContext::SetAbortContext

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 52 · function

```
void FGameplayInteractionContext::SetAbortContext(const FGameplayInteractionAbortContext & InAbortContext)
```

Выполняет присваивание AbortContext из InAbortContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в AbortContext значение InAbortContext
```

<a id="sym-619097"></a>

## FGameplayInteractionContext::IsValid

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 57 · function

```
bool FGameplayInteractionContext::IsValid() const
```

AST · строки 57–60

```
59 Возвращает ClaimedHandle.IsValid() && ContextActor != nullptr && SmartObjectActor != nullptr
```

<a id="sym-619098"></a>

## FGameplayInteractionContext::GetLastRunStatus

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 62 · function

```
EStateTreeRunStatus FGameplayInteractionContext::GetLastRunStatus() const
```

AST · строки 62–65

```
64 Возвращает LastRunStatus
```

<a id="sym-619099"></a>

## FGameplayInteractionContext::Activate

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 71 · prototype

```
bool FGameplayInteractionContext::Activate(const UGameplayInteractionSmartObjectBehaviorDefinition & Definition)
```

[Разбор связанной реализации](symbols-0619.md#sym-618861)

Комментарий исходника

```
Prepares the StateTree execution context using provided Definition then starts the underlying StateTree 
@return True if interaction has been properly initialized and ready to be ticked.
```

<a id="sym-619100"></a>

## FGameplayInteractionContext::Tick

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 77 · prototype

```
bool FGameplayInteractionContext::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0619.md#sym-618863)

Комментарий исходника

```
Updates the underlying StateTree
@return True if still requires to be ticked, false if done.
```

<a id="sym-619101"></a>

## FGameplayInteractionContext::Deactivate

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 82 · prototype

```
void FGameplayInteractionContext::Deactivate()
```

[Разбор связанной реализации](symbols-0619.md#sym-618864)

Комментарий исходника

```
Stops the underlying StateTree
```

<a id="sym-619102"></a>

## FGameplayInteractionContext::SendEvent

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 85 · prototype

```
void FGameplayInteractionContext::SendEvent(const FGameplayTag Tag,const FConstStructView Payload=FConstStructView (),const FName Origin=FName ())
```

[Разбор связанной реализации](symbols-0619.md#sym-618867)

Комментарий исходника

```
Sends event for the StateTree. Will be received on the next tick by the StateTree.
```

<a id="sym-619103"></a>

## FGameplayInteractionContext::SetContextRequirements

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 92 · prototype

```
bool FGameplayInteractionContext::SetContextRequirements(FStateTreeExecutionContext & StateTreeContext)
```

[Разбор связанной реализации](symbols-0619.md#sym-618869)

Комментарий исходника

```
Updates all external data views from the provided interaction context.  
@return True if all external data views are valid, false otherwise.
```

<a id="sym-619104"></a>

## FGameplayInteractionContext::ValidateSchema

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionContext.h, строка 95 · prototype

```
bool FGameplayInteractionContext::ValidateSchema(const FStateTreeExecutionContext & StateTreeContext) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618868)

Комментарий исходника

```
@return true of the ContextActor and SmartObjectActor match the ones set in schema.
```

<a id="sym-619105"></a>

## UGameplayInteractionSmartObjectBehaviorDefinition::SetStateTree

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionSmartObjectBehaviorDefinition.h, строка 23 · function

```
void UGameplayInteractionSmartObjectBehaviorDefinition::SetStateTree(UStateTree * NewStateTree)
```

Передаёт управление StateTreeReference.SetStateTree с аргументами NewStateTree. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает StateTreeReference.SetStateTree(NewStateTree)
```

<a id="sym-619106"></a>

## UGameplayInteractionSmartObjectBehaviorDefinition::GetStateTree

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionSmartObjectBehaviorDefinition.h, строка 29 · function

```
const UStateTree * UGameplayInteractionSmartObjectBehaviorDefinition::GetStateTree() const
```

Возвращает результат StateTreeReference.GetStateTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает StateTreeReference.GetStateTree()
```

<a id="sym-619107"></a>

## UGameplayInteractionSmartObjectBehaviorDefinition::GetPreloadDependencies

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionSmartObjectBehaviorDefinition.h, строка 37 · prototype

```
UE_API void UGameplayInteractionSmartObjectBehaviorDefinition::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

[Разбор связанной реализации](symbols-0619.md#sym-618871)

Комментарий исходника

```
~ UObject
```

<a id="sym-619108"></a>

## UGameplayInteractionStateTreeSchema::UGameplayInteractionStateTreeSchema

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 20 · prototype

```
UE_API UGameplayInteractionStateTreeSchema::UGameplayInteractionStateTreeSchema()
```

[Разбор связанной реализации](symbols-0619.md#sym-618872)

<a id="sym-619109"></a>

## UGameplayInteractionStateTreeSchema::GetContextActorClass

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 22 · function

```
UClass * UGameplayInteractionStateTreeSchema::GetContextActorClass() const
```

AST · строки 22–22

```
22 Возвращает ContextActorClass
```

<a id="sym-619110"></a>

## UGameplayInteractionStateTreeSchema::GetSmartObjectActorClass

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 23 · function

```
UClass * UGameplayInteractionStateTreeSchema::GetSmartObjectActorClass() const
```

AST · строки 23–23

```
23 Возвращает SmartObjectActorClass
```

<a id="sym-619111"></a>

## UGameplayInteractionStateTreeSchema::IsStructAllowed

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 26 · prototype

```
UE_API bool UGameplayInteractionStateTreeSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618873)

<a id="sym-619112"></a>

## UGameplayInteractionStateTreeSchema::IsClassAllowed

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 27 · prototype

```
UE_API bool UGameplayInteractionStateTreeSchema::IsClassAllowed(const UClass * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618874)

<a id="sym-619113"></a>

## UGameplayInteractionStateTreeSchema::IsExternalItemAllowed

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 28 · prototype

```
UE_API bool UGameplayInteractionStateTreeSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0619.md#sym-618875)

<a id="sym-619114"></a>

## UGameplayInteractionStateTreeSchema::GetContextDataDescs

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 30 · function

```
TConstArrayView<FStateTreeExternalDataDesc> UGameplayInteractionStateTreeSchema::GetContextDataDescs() const
```

AST · строки 30–30

```
30 Возвращает ContextDataDescs
```

<a id="sym-619115"></a>

## UGameplayInteractionStateTreeSchema::PostLoad

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 32 · prototype

```
UE_API void UGameplayInteractionStateTreeSchema::PostLoad()
```

[Разбор связанной реализации](symbols-0619.md#sym-618876)

<a id="sym-619116"></a>

## UGameplayInteractionStateTreeSchema::PostEditChangeChainProperty

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionStateTreeSchema.h, строка 35 · prototype

```
UE_API void UGameplayInteractionStateTreeSchema::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0619.md#sym-618877)

<a id="sym-619117"></a>

## IGameplayInteractionsModule::Get

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsModule.h, строка 21 · prototype

```
IGameplayInteractionsModule & IGameplayInteractionsModule::Get()
```

[Разбор связанной реализации](symbols-0619.md#sym-618878)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-619118"></a>

## IGameplayInteractionsModule::IsAvailable

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsModule.h, строка 28 · prototype

```
bool IGameplayInteractionsModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0619.md#sym-618879)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-619119"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayInteractions,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-619120"></a>

## FGameplayInteractionAbortContext::FGameplayInteractionAbortContext

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 42 · prototype

```
FGameplayInteractionAbortContext::FGameplayInteractionAbortContext()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619121"></a>

## FGameplayInteractionAbortContext::FGameplayInteractionAbortContext

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 43 · function

```
FGameplayInteractionAbortContext::FGameplayInteractionAbortContext(const EGameplayInteractionAbortReason & InReason)
```

AST · строки 43–43

```
43 Инициализирует — : Reason(InReason)
43 Пустое тело функции.
```

<a id="sym-619122"></a>

## FGameplayInteractionSlotUserData::FGameplayInteractionSlotUserData

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 57 · prototype

```
FGameplayInteractionSlotUserData::FGameplayInteractionSlotUserData()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619123"></a>

## FGameplayInteractionSlotUserData::FGameplayInteractionSlotUserData

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 58 · function

```
FGameplayInteractionSlotUserData::FGameplayInteractionSlotUserData(AActor * InUserActor)
```

AST · строки 58–58

```
58 Инициализирует — : UserActor(InUserActor)
58 Пустое тело функции.
```

<a id="sym-619124"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 147 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FGameplayTaskActuationCompleted,EGameplayTaskActuationResult,Result,AActor *,Actor)
```

Явное объявление · строки 147–147

```
Объявляет многоадресный делегат. Аргументы объявления — (FGameplayTaskActuationCompleted,EGameplayTaskActuationResult,Result,AActor *,Actor). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-619125"></a>

## UE::GameplayInteraction::Debug::VLogPath

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 151 · prototype

```
void UE::GameplayInteraction::Debug::VLogPath(const UObject * LogOwner,const FNavigationPath & Path)
```

[Разбор связанной реализации](symbols-0619.md#sym-618881)

<a id="sym-619126"></a>

## UE::GameplayInteraction::Debug::VLogCorridor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/GameplayInteractionsTypes.h, строка 152 · prototype

```
void UE::GameplayInteraction::Debug::VLogCorridor(const UObject * LogOwner,const FNavCorridor & Corridor)
```

[Разбор связанной реализации](symbols-0619.md#sym-618882)

<a id="sym-619127"></a>

## FStateTreeTask_FindSlotEntranceLocation::FStateTreeTask_FindSlotEntranceLocation

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 44 · prototype

```
FStateTreeTask_FindSlotEntranceLocation::FStateTreeTask_FindSlotEntranceLocation()
```

[Разбор связанной реализации](symbols-0620.md#sym-619038)

<a id="sym-619128"></a>

## FStateTreeTask_FindSlotEntranceLocation::GetInstanceDataType

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 49 · function

```
const UStruct * FStateTreeTask_FindSlotEntranceLocation::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619129"></a>

## FStateTreeTask_FindSlotEntranceLocation::Link

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 51 · prototype

```
bool FStateTreeTask_FindSlotEntranceLocation::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0620.md#sym-619039)

<a id="sym-619130"></a>

## FStateTreeTask_FindSlotEntranceLocation::EnterState

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 52 · prototype

```
EStateTreeRunStatus FStateTreeTask_FindSlotEntranceLocation::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619041)

<a id="sym-619131"></a>

## FStateTreeTask_FindSlotEntranceLocation::GetDescription

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 54 · prototype

```
FText FStateTreeTask_FindSlotEntranceLocation::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619042)

<a id="sym-619132"></a>

## FStateTreeTask_FindSlotEntranceLocation::GetIconName

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 55 · function

```
FName FStateTreeTask_FindSlotEntranceLocation::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Navigation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FName("StateTreeEditorStyle|Node.Navigation")
```

<a id="sym-619133"></a>

## FStateTreeTask_FindSlotEntranceLocation::GetIconColor

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 59 · function

```
FColor FStateTreeTask_FindSlotEntranceLocation::GetIconColor() const
```

AST · строки 59–62

```
61 Возвращает UE::StateTree::Colors::Blue
```

<a id="sym-619134"></a>

## FStateTreeTask_FindSlotEntranceLocation::UpdateResult

Plugins/Runtime/GameplayInteractions/Source/GameplayInteractionsModule/Public/StateTree/StateTreeTask_FindSlotEntranceLocation.h, строка 64 · prototype

```
bool FStateTreeTask_FindSlotEntranceLocation::UpdateResult(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619040)

<a id="sym-619135"></a>

## GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/GameplayStateTreeBTUtils.cpp, строка 10 · function

```
EBTNodeResult::Type GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult(EStateTreeRunStatus Result)
```

AST · строки 10–23

```
12 Выбор ветви — switch (Result)
14   Ветка EStateTreeRunStatus::Succeeded
15     Возвращает EBTNodeResult::Succeeded
16   Ветка EStateTreeRunStatus::Running
17     Возвращает EBTNodeResult::InProgress
18   Ветка EStateTreeRunStatus::Failed
19   Ветка EStateTreeRunStatus::Stopped
20   Ветка default
21     Возвращает EBTNodeResult::Failed
```

<a id="sym-619136"></a>

## UBTTask_RunDynamicStateTree::SetDynamicStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 15 · function

```
bool UBTTask_RunDynamicStateTree::SetDynamicStateTree(UBehaviorTreeComponent & OwnerComp,FGameplayTag InInjectTag,const FStateTreeReference & InStateTree,const FSetContextDataDelegate & InSetContextDataDelegate,float InInterval,float InRandomDeviation,UBTCompositeNode * OptionalStartNode)
```

AST · строки 15–51

```
17 Объявляет — bool bInjected = false;
18 Объявляет — auto ReplaceDynamicStateTree = [&](UBTTaskNode& TaskNode, const FBehaviorTreeInstance& InstanceInfo, int32 InstanceIndex) { UBTTask_RunDynamicStateTree* StateTreeTask = Cast<UBTTask_RunDynamicStateTree>(&TaskNode); if (StateTreeTask && StateTreeTask->InjectionTag == InInjectTag) { const uint8* NodeMemory = StateTreeTask->GetNodeMemory<uint8>(InstanceInfo); if (UBTTask_RunDynamicStateTree* InstancedNode = Cast<UBTTask_RunDynamicStateTree>(StateTreeTask->GetNodeInstance(OwnerComp, (uint8*)NodeMemory))) { InstancedNode->SetStateTreeToRun(OwnerComp, InStateTree, InSetContextDataDelegate, InInterval, InRandomDeviation); UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Log, TEXT("Replaced state tree in %s with %s (tag: %s)"), *UBehaviorTreeTypes::DescribeNodeHelper(StateTreeTask), *GetNameSafe(InStateTree.GetStateTree()), *InInjectTag.ToString()); bInjected = true; if (InstanceInfo.ActiveNodeType == EBTActiveNode::ActiveTask && StateTreeTask == InstanceInfo.ActiveNode) { UBTCompositeNode* RestartNode = StateTreeTask->GetParentNode(); int32 RestartChildIdx = RestartNode->GetChildIndex(*StateTreeTask); OwnerComp.RequestExecution(RestartNode, InstanceIndex, StateTreeTask, RestartChildIdx, EBTNodeResult::Aborted); } } } };
41 Если (OptionalStartNode)
43   Вызывает OwnerComp.ForEachChildTask(*OptionalStartNode, OwnerComp.FindInstanceContainingNode(OptionalStartNode), ReplaceDynamicStateTree)
45 Иначе
47   Вызывает OwnerComp.ForEachChildTask(ReplaceDynamicStateTree)
50 Возвращает bInjected
```

<a id="sym-619137"></a>

## UBTTask_RunDynamicStateTree::SetDynamicStateTree::__anonae1fd7e10102

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 19 · function

```
UBTTask_RunDynamicStateTree::SetDynamicStateTree::__anonae1fd7e10102(UBTTaskNode& TaskNode, const FBehaviorTreeInstance& InstanceInfo, int32 InstanceIndex)
```

Лямбда AST · строки 19–39

```
18 Захват лямбды — [&]
20 Объявляет — UBTTask_RunDynamicStateTree* StateTreeTask = Cast<UBTTask_RunDynamicStateTree>(&TaskNode);
21 Если (StateTreeTask && StateTreeTask->InjectionTag == InInjectTag)
23   Объявляет — const uint8* NodeMemory = StateTreeTask->GetNodeMemory<uint8>(InstanceInfo);
24   Если (UBTTask_RunDynamicStateTree* InstancedNode = Cast<UBTTask_RunDynamicStateTree>(StateTreeTask->GetNodeInstance(OwnerComp, (uint8*)NodeMemory)))
26     Вызывает InstancedNode->SetStateTreeToRun(OwnerComp, InStateTree, InSetContextDataDelegate, InInterval, InRandomDeviation)
27     Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Log, TEXT("Replaced state tree in %s with %s (tag: %s)"), *UBehaviorTreeTypes::DescribeNodeHelper(StateTreeTask), *GetNameSafe(InStateTree.GetStateTree()), *InInjectTag.ToString())
29     Записывает в bInjected значение true
31     Если (InstanceInfo.ActiveNodeType == EBTActiveNode::ActiveTask && StateTreeTask == InstanceInfo.ActiveNode)
33       Объявляет — UBTCompositeNode* RestartNode = StateTreeTask->GetParentNode();
34       Объявляет — int32 RestartChildIdx = RestartNode->GetChildIndex(*StateTreeTask);
35       Вызывает OwnerComp.RequestExecution(RestartNode, InstanceIndex, StateTreeTask, RestartChildIdx, EBTNodeResult::Aborted)
```

<a id="sym-619138"></a>

## UBTTask_RunDynamicStateTree::UBTTask_RunDynamicStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 54 · function

```
UBTTask_RunDynamicStateTree::UBTTask_RunDynamicStateTree(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–61

```
55 Инициализирует — : Super(ObjectInitializer)
57 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
58 Записывает в NodeName значение TEXT("Run Dynamic State Tree")
59 Записывает в bCreateNodeInstance значение true
60 Записывает в bTickIntervals значение true
```

<a id="sym-619139"></a>

## UBTTask_RunDynamicStateTree::ExecuteTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 63 · function

```
EBTNodeResult::Type UBTTask_RunDynamicStateTree::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 63–74

```
65 Если (!StateTreeRef.IsValid())
67   Возвращает EBTNodeResult::Failed
70 Объявляет — FStateTreeExecutionContext Context(*OwnerComp.GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
71 Вызывает SetContextDataDelegate.ExecuteIfBound(Context, OwnerComp, InjectionTag)
72 Объявляет — const EStateTreeRunStatus StartStatus = Context.Start(StateTreeRef.GetGlobalParameters());
73 Возвращает GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult(StartStatus)
```

<a id="sym-619140"></a>

## UBTTask_RunDynamicStateTree::TickTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 76 · function

```
void UBTTask_RunDynamicStateTree::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 76–98

```
78 Если (!StateTreeRef.IsValid())
80   Вызывает FinishLatentTask(OwnerComp, EBTNodeResult::Failed)
83 Объявляет — EStateTreeRunStatus TickStatus = EStateTreeRunStatus::Unset;
85 Объявляет — FStateTreeExecutionContext Context(*OwnerComp.GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
86 Вызывает SetContextDataDelegate.ExecuteIfBound(Context, OwnerComp, InjectionTag)
87 Записывает в TickStatus значение Context.Tick(DeltaSeconds)
90 Если (TickStatus != EStateTreeRunStatus::Running)
92   Вызывает FinishLatentTask(OwnerComp, GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult(TickStatus))
94 Иначе
96   Вызывает SetNextTickTime(NodeMemory, FMath::Max(0.f, Interval + FMath::FRandRange(-RandomDeviation, RandomDeviation)))
```

<a id="sym-619141"></a>

## UBTTask_RunDynamicStateTree::OnTaskFinished

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 100 · function

```
void UBTTask_RunDynamicStateTree::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 100–108

```
102 Если (StateTreeRef.IsValid())
104   Объявляет — FStateTreeExecutionContext Context(*OwnerComp.GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
105   Вызывает SetContextDataDelegate.ExecuteIfBound(Context, OwnerComp, InjectionTag)
106   Вызывает Context.Stop()
```

<a id="sym-619142"></a>

## UBTTask_RunDynamicStateTree::SetStateTreeToRun

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 110 · function

```
void UBTTask_RunDynamicStateTree::SetStateTreeToRun(UBehaviorTreeComponent & OwnerComp,const FStateTreeReference & InStateTree,const FSetContextDataDelegate & InSetContextDelegate,float InInterval,float InRandomDeviation)
```

AST · строки 110–126

```
112 Если (StateTreeRef.IsValid())
114   Объявляет — FStateTreeExecutionContext Context(*OwnerComp.GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
115   Если (Context.GetStateTreeRunStatus() == EStateTreeRunStatus::Running)
117     Вызывает SetContextDataDelegate.ExecuteIfBound(Context, OwnerComp, InjectionTag)
118     Вызывает Context.Stop()
122 Записывает в StateTreeRef значение InStateTree
123 Записывает в SetContextDataDelegate значение InSetContextDelegate
124 Записывает в Interval значение InInterval
125 Записывает в RandomDeviation значение InRandomDeviation
```

<a id="sym-619143"></a>

## UBTTask_RunDynamicStateTree::GetStaticDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 128 · function

```
FString UBTTask_RunDynamicStateTree::GetStaticDescription() const
```

AST · строки 128–131

```
130 Возвращает FString::Printf(TEXT("%s: %s"), *Super::GetStaticDescription(), *InjectionTag.ToString())
```

<a id="sym-619144"></a>

## UBTTask_RunDynamicStateTree::DescribeRuntimeValues

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 133 · function

```
void UBTTask_RunDynamicStateTree::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 133–142

```
135 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
136 Вызывает Values.Add(FString::Printf(TEXT("State tree: %s"), *GetNameSafe(StateTreeRef.GetStateTree())))
137 Если (StateTreeRef.IsValid())
139   Вызывает Values.Add(FString::Printf(TEXT("State tree path: %s"), *StateTreeRef.GetStateTree()->GetPathName()))
140   Вызывает Values.Add(FString::Printf(TEXT("Interval: %.2f RandomDeviation: %.2f"), Interval, RandomDeviation))
```

<a id="sym-619145"></a>

## UBTTask_RunDynamicStateTree::GetAssociatedAsset

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.cpp, строка 145 · function

```
const UObject * UBTTask_RunDynamicStateTree::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

AST · строки 145–159

```
147 Если (DebugContext.IsSet())
149   Объявляет — static const FRegexPattern RegexPatern(FString(TEXT("[\\n\\r].*state tree path:\\s*([^\\n\\r]*)")));
150   Объявляет — FRegexMatcher Matcher(RegexPatern, DebugContext->RuntimeDescription);
151   Если (Matcher.FindNext())
154     Объявляет — const FString StateTreePath = Matcher.GetCaptureGroup(1);
155     Возвращает FindObject<UStateTree>(nullptr, *StateTreePath)
158 Возвращает StateTreeRef.GetStateTree()
```

<a id="sym-619146"></a>

## UE::GameplayStateTree::Private::GetSchemeActorContext

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 15 · function

```
AActor * UE::GameplayStateTree::Private::GetSchemeActorContext(FStateTreeExecutionContext & Context)
```

AST · строки 15–19

```
17 Объявляет — FStateTreeDataView ActorContextView = Context.GetContextDataByName(ActorName);
18 Возвращает ActorContextView.IsValid() && ActorContextView.GetStruct()->IsChildOf(AActor::StaticClass()) ? ActorContextView.GetMutablePtr<AActor>() : nullptr
```

<a id="sym-619147"></a>

## UBTTask_RunStateTree::UBTTask_RunStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 22 · function

```
UBTTask_RunStateTree::UBTTask_RunStateTree(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–29

```
23 Инициализирует — : Super(ObjectInitializer)
25 Вызывает INIT_TASK_NODE_NOTIFY_FLAGS()
26 Записывает в NodeName значение TEXT("Run State Tree")
27 Записывает в bCreateNodeInstance значение true
28 Записывает в bTickIntervals значение true
```

<a id="sym-619148"></a>

## UBTTask_RunStateTree::ExecuteTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 31 · function

```
EBTNodeResult::Type UBTTask_RunStateTree::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 31–50

```
33 Вызывает SchemaActor.Reset()
35 Если (StateTreeRef.IsValid())
37   Объявляет — FStateTreeExecutionContext Context(*OwnerComp.GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
38   Если (SetContextRequirements(OwnerComp, Context))
40     Объявляет — const EStateTreeRunStatus StartStatus = Context.Start(StateTreeRef.GetGlobalParameters());
41     Если (StartStatus == EStateTreeRunStatus::Running)
43       Записывает в SchemaActor значение UE::GameplayStateTree::Private::GetSchemeActorContext(Context)
45     Возвращает GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult(StartStatus)
49 Возвращает EBTNodeResult::Failed
```

<a id="sym-619149"></a>

## UBTTask_RunStateTree::TickTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 52 · function

```
void UBTTask_RunStateTree::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 52–74

```
54 Если (StateTreeRef.IsValid())
56   Объявляет — FStateTreeExecutionContext Context(*OwnerComp.GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
57   Если (SetContextRequirements(OwnerComp, Context))
59     Вызывает ensureMsgf(SchemaActor == UE::GameplayStateTree::Private::GetSchemeActorContext(Context), TEXT("The schema actor is not the same from the previous tick."))
60     Объявляет — const EStateTreeRunStatus TickStatus = Context.Tick(DeltaSeconds);
61     Если (TickStatus != EStateTreeRunStatus::Running)
63       Вызывает FinishLatentTask(OwnerComp, GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult(TickStatus))
65     Иначе
67       Вызывает SetNextTickTime(NodeMemory, FMath::Max(0.f, Interval + FMath::FRandRange(-RandomDeviation, RandomDeviation)))
69     Завершает вызов без значения
73 Вызывает FinishLatentTask(OwnerComp, EBTNodeResult::Failed)
```

<a id="sym-619150"></a>

## UBTTask_RunStateTree::OnTaskFinished

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 76 · function

```
void UBTTask_RunStateTree::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 76–92

```
78 Если (StateTreeRef.IsValid())
80   Объявляет — FStateTreeExecutionContext Context(*OwnerComp.GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
81   Если (!SetContextRequirements(OwnerComp, Context))
85     Вызывает Context.SetContextDataByName(UE::GameplayStateTree::Private::ActorName, FStateTreeDataView(SchemaActor.Get()))
87   Если (ensure(Context.AreContextDataViewsValid()))
89     Вызывает Context.Stop()
```

<a id="sym-619151"></a>

## UBTTask_RunStateTree::SetContextRequirements

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 94 · function

```
bool UBTTask_RunStateTree::SetContextRequirements(UBehaviorTreeComponent & OwnerComp,FStateTreeExecutionContext & Context)
```

AST · строки 94–98

```
96 Вызывает Context.SetCollectExternalDataCallback(FOnCollectStateTreeExternalData::CreateUObject(this, &UBTTask_RunStateTree::CollectExternalData))
97 Возвращает UStateTreeAIComponentSchema::SetContextRequirements(OwnerComp, Context)
```

<a id="sym-619152"></a>

## UBTTask_RunStateTree::CollectExternalData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 100 · function

```
bool UBTTask_RunStateTree::CollectExternalData(const FStateTreeExecutionContext & Context,const UStateTree * StateTree,TArrayView<const FStateTreeExternalDataDesc> ExternalDataDescs,TArrayView<FStateTreeDataView> OutDataViews)
```

Возвращает результат UStateTreeAIComponentSchema::CollectExternalData с аргументами Context, StateTree, ExternalDataDescs, OutDataViews. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает UStateTreeAIComponentSchema::CollectExternalData(Context, StateTree, ExternalDataDescs, OutDataViews)
```

<a id="sym-619153"></a>

## UBTTask_RunStateTree::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 105 · function

```
TSubclassOf<UStateTreeSchema> UBTTask_RunStateTree::GetSchema() const
```

Возвращает результат UStateTreeAIComponentSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает UStateTreeAIComponentSchema::StaticClass()
```

<a id="sym-619154"></a>

## UBTTask_RunStateTree::GetAssociatedAsset

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/BehaviorTree/Tasks/BTTask_RunStateTree.cpp, строка 111 · function

```
const UObject * UBTTask_RunStateTree::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

Возвращает результат StateTreeRef.GetStateTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает StateTreeRef.GetStateTree()
```

<a id="sym-619155"></a>

## UStateTreeAIComponent::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeAIComponent.cpp, строка 10 · function

```
TSubclassOf<UStateTreeSchema> UStateTreeAIComponent::GetSchema() const
```

Возвращает результат UStateTreeAIComponentSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает UStateTreeAIComponentSchema::StaticClass()
```

<a id="sym-619156"></a>

## UStateTreeAIComponentSchema::UStateTreeAIComponentSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeAIComponentSchema.cpp, строка 19 · function

```
UStateTreeAIComponentSchema::UStateTreeAIComponentSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–27

```
20 Инициализирует — : AIControllerClass(AAIController::StaticClass())
22 Вызывает check(ContextDataDescs.Num() == 1 && ContextDataDescs[0].Struct == AActor::StaticClass())
24 Записывает в ContextActorClass значение APawn::StaticClass()
25 Записывает в ContextDataDescs[0].Struct значение ContextActorClass.Get()
26 Вызывает ContextDataDescs.Emplace(UE::GameplayStateTree::Private::Name_AIController, AIControllerClass.Get(), FGuid(0xEDB3CD97, 0x95F94E0A, 0xBD15207B, 0x98645CDC))
```

<a id="sym-619157"></a>

## UStateTreeAIComponentSchema::PostLoad

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeAIComponentSchema.cpp, строка 29 · function

```
void UStateTreeAIComponentSchema::PostLoad()
```

AST · строки 29–33

```
31 Вызывает Super::PostLoad()
32 Записывает в ContextDataDescs[1].Struct значение AIControllerClass.Get()
```

<a id="sym-619158"></a>

## UStateTreeAIComponentSchema::IsStructAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeAIComponentSchema.cpp, строка 35 · function

```
bool UStateTreeAIComponentSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 35–40

```
37 Возвращает Super::IsStructAllowed(InScriptStruct) || InScriptStruct->IsChildOf(FStateTreeAITaskBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeAIConditionBase::StaticStruct())
```

<a id="sym-619159"></a>

## UStateTreeAIComponentSchema::SetContextData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeAIComponentSchema.cpp, строка 42 · function

```
void UStateTreeAIComponentSchema::SetContextData(FContextDataSetter & ContextDataSetter,bool bLogErrors) const
```

AST · строки 42–48

```
44 Объявляет — const FName AIControllerName = UE::GameplayStateTree::Private::Name_AIController;
45 Вызывает ContextDataSetter.SetContextDataByName(AIControllerName, FStateTreeDataView(ContextDataSetter.GetComponent()->GetAIOwner()))
47 Вызывает Super::SetContextData(ContextDataSetter, bLogErrors)
```

<a id="sym-619160"></a>

## UStateTreeAIComponentSchema::PostEditChangeChainProperty

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeAIComponentSchema.cpp, строка 51 · function

```
void UStateTreeAIComponentSchema::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 51–63

```
53 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
55 Если (FProperty* Property = PropertyChangedEvent.Property)
57   Если (Property->GetOwnerClass() == UStateTreeAIComponentSchema::StaticClass() && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeAIComponentSchema, AIControllerClass))
60     Записывает в ContextDataDescs[1].Struct значение AIControllerClass.Get()
```

<a id="sym-619161"></a>

## FStateTreeComponentExecutionExtension::ScheduleNextTick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 30 · function

```
void FStateTreeComponentExecutionExtension::ScheduleNextTick(const FContextParameters & Context,const FNextTickArguments & Args)
```

AST · строки 30–36

```
32 Если (ensure(Component))
34   Вызывает Component->ConditionalEnableTick()
```

<a id="sym-619162"></a>

## UStateTreeComponent::UStateTreeComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 41 · function

```
UStateTreeComponent::UStateTreeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–48

```
42 Инициализирует — : Super(ObjectInitializer)
44 Записывает в bWantsInitializeComponent значение true
45 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение false
46 Записывает в bIsRunning значение false
47 Записывает в bIsPaused значение false
```

<a id="sym-619163"></a>

## UStateTreeComponent::InitializeComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 50 · function

```
void UStateTreeComponent::InitializeComponent()
```

AST · строки 50–59

```
53 Вызывает UActorComponent::InitializeComponent()
55 Если (bStartLogicAutomatically)
57   Вызывает ValidateStateTreeReference()
```

<a id="sym-619164"></a>

## UStateTreeComponent::PostLoad

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 62 · function

```
void UStateTreeComponent::PostLoad()
```

AST с фрагментами · строки 62–74

```
64 Вызывает Super::PostLoad()
66 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (StateTree_DEPRECATED != nullptr)
69 Вызывает StateTreeRef.SetStateTree(StateTree_DEPRECATED)
70 Вызывает StateTreeRef.SyncParameters()
71 Записывает в StateTree_DEPRECATED значение nullptr
73 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-619165"></a>

## UStateTreeComponent::UninitializeComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 77 · function

```
void UStateTreeComponent::UninitializeComponent()
```

Передаёт управление UActorComponent::UninitializeComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–81

```
80 Вызывает UActorComponent::UninitializeComponent()
```

<a id="sym-619166"></a>

## UStateTreeComponent::CollectExternalData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 83 · function

```
bool UStateTreeComponent::CollectExternalData(const FStateTreeExecutionContext & Context,const UStateTree * StateTree,TArrayView<const FStateTreeExternalDataDesc> ExternalDataDescs,TArrayView<FStateTreeDataView> OutDataViews) const
```

Возвращает результат UStateTreeComponentSchema::CollectExternalData с аргументами Context, StateTree, ExternalDataDescs, OutDataViews. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает UStateTreeComponentSchema::CollectExternalData(Context, StateTree, ExternalDataDescs, OutDataViews)
```

<a id="sym-619167"></a>

## UStateTreeComponent::SetContextRequirements

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 88 · function

```
bool UStateTreeComponent::SetContextRequirements(FStateTreeExecutionContext & Context,bool bLogErrors)
```

AST · строки 88–93

```
90 Вызывает Context.SetLinkedStateTreeOverrides(LinkedStateTreeOverrides)
91 Вызывает Context.SetCollectExternalDataCallback(FOnCollectStateTreeExternalData::CreateUObject(this, &UStateTreeComponent::CollectExternalData))
92 Возвращает UStateTreeComponentSchema::SetContextRequirements(*this, Context, bLogErrors)
```

<a id="sym-619168"></a>

## UStateTreeComponent::BeginPlay

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 95 · function

```
void UStateTreeComponent::BeginPlay()
```

AST · строки 95–103

```
97 Вызывает Super::BeginPlay()
99 Если (bStartLogicAutomatically)
101   Вызывает StartLogic()
```

<a id="sym-619169"></a>

## UStateTreeComponent::EndPlay

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 105 · function

```
void UStateTreeComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 105–110

```
107 Вызывает StopLogic(UEnum::GetValueAsString(EndPlayReason))
109 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-619170"></a>

## UStateTreeComponent::TickComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 112 · function

```
void UStateTreeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 112–158

```
114 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
116 Если (!bIsRunning || bIsPaused)
118   Вызывает STATETREE_LOG(Warning, TEXT("%hs: Ticking a paused or a not running State Tree component."), __FUNCTION__)
119   Вызывает DisableTick()
120   Завершает вызов без значения
123 Если (!StateTreeRef.IsValid())
125   Вызывает STATETREE_LOG(Warning, TEXT("%hs: Trying to tick State Tree component with invalid asset."), __FUNCTION__)
126   Записывает в bIsRunning значение false
127   Вызывает DisableTick()
128   Завершает вызов без значения
131 Если (CurrentlyRunningExecContext)
133   Вызывает STATETREE_LOG(Error, TEXT("Reentrant call to %hs is not allowed."), __FUNCTION__)
134   Завершает вызов без значения
137 Объявляет — FStateTreeExecutionContext Context(*GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
138 Объявляет — TGuardValue<FStateTreeExecutionContext*> ReentrantExecutionContextGuard(CurrentlyRunningExecContext, &Context);
140 Объявляет — const bool bValidContextRequirements = SetContextRequirements(Context);
141 Если (ensureMsgf(bValidContextRequirements, TEXT("The tree started with a valid context and it's now invalid.")))
143   Объявляет — const EStateTreeRunStatus PreviousRunStatus = Context.GetStateTreeRunStatus();
144   Объявляет — const EStateTreeRunStatus CurrentRunStatus = Context.Tick(DeltaTime);
146   Вызывает ScheduleTickFrame(Context.GetNextScheduledTick())
148   Если (CurrentRunStatus != PreviousRunStatus)
150     Вызывает OnStateTreeRunStatusChanged.Broadcast(CurrentRunStatus)
153 Иначе
155   Вызывает STATETREE_LOG(Warning, TEXT("Context Requirements in %hs failed. Component tick is disabled."), __FUNCTION__)
156   Вызывает DisableTick()
```

<a id="sym-619171"></a>

## UStateTreeComponent::StartLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 160 · function

```
void UStateTreeComponent::StartLogic()
```

AST · строки 160–164

```
162 Вызывает STATETREE_LOG(Log, TEXT("%hs: Start Logic"), __FUNCTION__)
163 Вызывает StartTree()
```

<a id="sym-619172"></a>

## UStateTreeComponent::RestartLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 166 · function

```
void UStateTreeComponent::RestartLogic()
```

AST · строки 166–170

```
168 Вызывает STATETREE_LOG(Log, TEXT("%hs: Restart Logic"), __FUNCTION__)
169 Вызывает StartTree()
```

<a id="sym-619173"></a>

## UStateTreeComponent::StartTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 172 · function

```
void UStateTreeComponent::StartTree()
```

AST · строки 172–213

```
174 Если (HasValidStateTreeReference().HasError())
176   Записывает в bIsRunning значение false
177   Вызывает DisableTick()
178   Завершает вызов без значения
181 Если (CurrentlyRunningExecContext)
183   Вызывает STATETREE_LOG(Error, TEXT("Reentrant call to %hs is not allowed."), __FUNCTION__)
184   Завершает вызов без значения
187 Объявляет — FStateTreeExecutionContext Context(*GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
188 Объявляет — TGuardValue<FStateTreeExecutionContext*> ReentrantExecutionContextGuard(CurrentlyRunningExecContext, &Context);
189 Если (SetContextRequirements(Context, /*bLogErrors*/true))
191   Объявляет — const EStateTreeRunStatus PreviousRunStatus = Context.GetStateTreeRunStatus();
193   Объявляет — FStateTreeComponentExecutionExtension Extension;
194   Записывает в Extension.Component значение this
195   Объявляет — const EStateTreeRunStatus CurrentRunStatus = Context.Start(FStateTreeExecutionContext::FStartParameters { .InitialGlobalParameters = StateTreeRef.GetGlobalParameters(), .ExecutionExtension = TInstancedStruct<FStateTreeComponentExecutionExtension>::Make(MoveTemp(Extension)) });
201   Записывает в bIsRunning значение CurrentRunStatus == EStateTreeRunStatus::Running
202   Вызывает ScheduleTickFrame(Context.GetNextScheduledTick())
203   Если (CurrentRunStatus != PreviousRunStatus)
205     Вызывает OnStateTreeRunStatusChanged.Broadcast(CurrentRunStatus)
208 Иначе
210   Вызывает STATETREE_LOG(Warning, TEXT("Context Requirements in %hs failed. Component tick is disabled."), __FUNCTION__)
211   Вызывает DisableTick()
```

<a id="sym-619174"></a>

## UStateTreeComponent::StopLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 215 · function

```
void UStateTreeComponent::StopLogic(const FString & Reason)
```

AST · строки 215–263

```
217 Вызывает STATETREE_LOG(Log, TEXT("%hs: Stopping, reason: \'%s\'"), __FUNCTION__, *Reason)
219 Объявляет — auto StopTree = [this](FStateTreeExecutionContext& Context) { bIsRunning = false; const EStateTreeRunStatus PreviousRunStatus = Context.GetStateTreeRunStatus(); const EStateTreeRunStatus CurrentRunStatus = Context.Stop(); // Note OnStateTreeRunStatusChanged can enable tick again. if (CurrentRunStatus != PreviousRunStatus) { OnStateTreeRunStatusChanged.Broadcast(CurrentRunStatus); } };
232 Если (!bIsRunning)
234   Завершает вызов без значения
237 Вызывает DisableTick()
239 Если (HasValidStateTreeReference().HasError())
241   Записывает в bIsRunning значение false
242   Вызывает STATETREE_LOG(Warning, TEXT("%hs: Trying to stop State Tree component with invalid asset."), __FUNCTION__)
243   Завершает вызов без значения
246 Если (CurrentlyRunningExecContext)
249   Вызывает StopTree(*CurrentlyRunningExecContext)
251 Иначе
253   Объявляет — FStateTreeExecutionContext Context(*GetOwner(), *StateTreeRef.GetStateTree(), InstanceData);
254   Если (SetContextRequirements(Context))
256     Вызывает StopTree(Context)
258   Иначе
260     Вызывает STATETREE_LOG(Warning, TEXT("Context Requirements in %hs failed. Component tick is disabled."), __FUNCTION__)
```

<a id="sym-619175"></a>

## UStateTreeComponent::StopLogic::__anon83af95e30102

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 220 · function

```
UStateTreeComponent::StopLogic::__anon83af95e30102(FStateTreeExecutionContext& Context)
```

Лямбда AST · строки 220–230

```
219 Захват лямбды — [this]
221 Записывает в bIsRunning значение false
222 Объявляет — const EStateTreeRunStatus PreviousRunStatus = Context.GetStateTreeRunStatus();
223 Объявляет — const EStateTreeRunStatus CurrentRunStatus = Context.Stop();
226 Если (CurrentRunStatus != PreviousRunStatus)
228   Вызывает OnStateTreeRunStatusChanged.Broadcast(CurrentRunStatus)
```

<a id="sym-619176"></a>

## UStateTreeComponent::Cleanup

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 265 · function

```
void UStateTreeComponent::Cleanup()
```

AST · строки 265–268

```
267 Вызывает StopLogic(TEXT("Cleanup"))
```

<a id="sym-619177"></a>

## UStateTreeComponent::PauseLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 270 · function

```
void UStateTreeComponent::PauseLogic(const FString & Reason)
```

AST · строки 270–276

```
272 Вызывает STATETREE_LOG(Log, TEXT("%hs: Execution updates: PAUSED (%s)"), __FUNCTION__, *Reason)
273 Записывает в bIsPaused значение true
275 Вызывает DisableTick()
```

<a id="sym-619178"></a>

## UStateTreeComponent::ResumeLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 278 · function

```
EAILogicResuming::Type UStateTreeComponent::ResumeLogic(const FString & Reason)
```

AST · строки 278–296

```
280 Вызывает STATETREE_LOG(Log, TEXT("%hs: Execution updates: RESUMED (%s)"), __FUNCTION__, *Reason)
282 Объявляет — const EAILogicResuming::Type SuperResumeResult = Super::ResumeLogic(Reason);
284 Записывает в bIsPaused значение false
285 Если (bIsRunning)
287   Объявляет — FStateTreeMinimalExecutionContext Context(GetOwner(), StateTreeRef.GetStateTree(), InstanceData);
288   Вызывает ScheduleTickFrame(Context.GetNextScheduledTick())
290 Иначе
292   Вызывает DisableTick()
295 Возвращает SuperResumeResult
```

<a id="sym-619179"></a>

## UStateTreeComponent::ScheduleTickFrame

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 298 · function

```
void UStateTreeComponent::ScheduleTickFrame(const FStateTreeScheduledTick & NextTick)
```

AST · строки 298–346

```
300 Если (bIsRunning && !bIsPaused)
302   Если (!UE::GameplayStateTree::Private::bScheduledTickAllowed)
305     Если (!IsComponentTickEnabled())
307       Вызывает SetComponentTickEnabled(true)
309     Завершает вызов без значения
312   Если (NextTick.ShouldSleep())
314     Если (IsComponentTickEnabled())
316       Вызывает SetComponentTickEnabled(false)
319   Иначе
321     Если (!IsComponentTickEnabled())
323       Вызывает SetComponentTickEnabled(true)
326     Если (NextTick.ShouldTickEveryFrames())
328       Вызывает SetComponentTickIntervalAndCooldown(0.0f)
330     Иначе
333       Объявляет — constexpr float FORCE_TICK_INTERVAL_DT = UE_KINDA_SMALL_NUMBER;
334       Объявляет — const float NextTickDeltaTime = !NextTick.ShouldTickOnceNextFrame() ? NextTick.GetTickRate() : FORCE_TICK_INTERVAL_DT;
335       Если (!FMath::IsNearlyEqual(GetComponentTickInterval(), NextTickDeltaTime))
337         Вызывает SetComponentTickIntervalAndCooldown(NextTickDeltaTime)
342 Иначе
344   Вызывает DisableTick()
```

<a id="sym-619180"></a>

## UStateTreeComponent::ConditionalEnableTick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 348 · function

```
void UStateTreeComponent::ConditionalEnableTick()
```

AST · строки 348–352

```
350 Вызывает STATETREE_LOG(Log, TEXT("%hs: EnabledTick manually."), __FUNCTION__)
351 Вызывает ScheduleTickFrame(FStateTreeScheduledTick::MakeNextFrame())
```

<a id="sym-619181"></a>

## UStateTreeComponent::DisableTick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 354 · function

```
void UStateTreeComponent::DisableTick()
```

AST · строки 354–360

```
356 Если (IsComponentTickEnabled())
358   Вызывает SetComponentTickEnabled(false)
```

<a id="sym-619182"></a>

## UStateTreeComponent::IsRunning

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 362 · function

```
bool UStateTreeComponent::IsRunning() const
```

AST · строки 362–365

```
364 Возвращает bIsRunning
```

<a id="sym-619183"></a>

## UStateTreeComponent::IsPaused

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 367 · function

```
bool UStateTreeComponent::IsPaused() const
```

AST · строки 367–370

```
369 Возвращает bIsPaused
```

<a id="sym-619184"></a>

## UStateTreeComponent::GetGameplayTasksComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 372 · function

```
UGameplayTasksComponent * UStateTreeComponent::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

AST · строки 372–376

```
374 Объявляет — const UAITask* AITask = Cast<const UAITask>(&Task);
375 Возвращает (AITask && AITask->GetAIController()) ? AITask->GetAIController()->GetGameplayTasksComponent(Task) : Task.GetGameplayTasksComponent()
```

<a id="sym-619185"></a>

## UStateTreeComponent::GetGameplayTaskOwner

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 378 · function

```
AActor * UStateTreeComponent::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

AST · строки 378–392

```
380 Если (Task == nullptr)
382   Возвращает GetAIOwner()
385 Если (const UAITask* AITask = Cast<const UAITask>(Task))
387   Возвращает AITask->GetAIController()
390 Объявляет — const UGameplayTasksComponent* TasksComponent = Task->GetGameplayTasksComponent();
391 Возвращает TasksComponent ? TasksComponent->GetGameplayTaskOwner(Task) : nullptr
```

<a id="sym-619186"></a>

## UStateTreeComponent::GetGameplayTaskAvatar

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 394 · function

```
AActor * UStateTreeComponent::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

AST · строки 394–408

```
396 Если (Task == nullptr)
398   Возвращает GetAIOwner() ? GetAIOwner()->GetPawn() : nullptr
401 Если (const UAITask* AITask = Cast<const UAITask>(Task))
403   Возвращает AITask->GetAIController() ? AITask->GetAIController()->GetPawn() : nullptr
406 Объявляет — const UGameplayTasksComponent* TasksComponent = Task->GetGameplayTasksComponent();
407 Возвращает TasksComponent ? TasksComponent->GetGameplayTaskAvatar(Task) : nullptr
```

<a id="sym-619187"></a>

## UStateTreeComponent::GetGameplayTaskDefaultPriority

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 410 · function

```
uint8 UStateTreeComponent::GetGameplayTaskDefaultPriority() const
```

AST · строки 410–413

```
412 Возвращает static_cast<uint8>(EAITaskPriority::AutonomousAI)
```

<a id="sym-619188"></a>

## UStateTreeComponent::OnGameplayTaskInitialized

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 415 · function

```
void UStateTreeComponent::OnGameplayTaskInitialized(UGameplayTask & Task)
```

AST · строки 415–425

```
417 Объявляет — const UAITask* AITask = Cast<const UAITask>(&Task);
418 Если (AITask && (AITask->GetAIController() == nullptr))
423   Вызывает UE_LOGF(LogStateTree, Error, "Missing AIController in AITask %ls", *AITask->GetName())
```

<a id="sym-619189"></a>

## UStateTreeComponent::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 427 · function

```
TSubclassOf<UStateTreeSchema> UStateTreeComponent::GetSchema() const
```

Возвращает результат UStateTreeComponentSchema::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает UStateTreeComponentSchema::StaticClass()
```

<a id="sym-619190"></a>

## UStateTreeComponent::ValidateStateTreeReference

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 432 · function

```
void UStateTreeComponent::ValidateStateTreeReference()
```

AST · строки 432–447

```
434 Объявляет — TValueOrError<void, FString> ValidResult = HasValidStateTreeReference();
435 Если (ValidResult.HasError())
437   Вызывает STATETREE_LOG(Error, TEXT("%hs: %s. Cannot initialize."), __FUNCTION__, * ValidResult.GetError())
438   Завершает вызов без значения
441 Объявляет — FStateTreeReadOnlyExecutionContext Context(GetOwner(), StateTreeRef.GetStateTree(), InstanceData);
442 Если (!Context.IsValid())
444   Вызывает STATETREE_LOG(Error, TEXT("%hs: Failed to init StateTreeContext."), __FUNCTION__)
445   Завершает вызов без значения
```

<a id="sym-619191"></a>

## UStateTreeComponent::HasValidStateTreeReference

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 449 · function

```
TValueOrError<void,FString> UStateTreeComponent::HasValidStateTreeReference() const
```

AST · строки 449–468

```
451 Если (!StateTreeRef.IsValid())
453   Возвращает MakeError(TEXT("The State Tree asset is not set."))
456 Если (!StateTreeRef.GetStateTree()->IsReadyToRun())
458   Возвращает MakeError(TEXT("The State Tree schema is not ready to run."))
461 Если (StateTreeRef.GetStateTree()->GetSchema() == nullptr || !StateTreeRef.GetStateTree()->GetSchema()->GetClass()->IsChildOf(UStateTreeComponentSchema::StaticClass()))
464   Возвращает MakeError(TEXT("The State Tree schema is not compatible."))
467 Возвращает MakeValue()
```

<a id="sym-619192"></a>

## UStateTreeComponent::SetStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 470 · function

```
void UStateTreeComponent::SetStateTree(UStateTree * InStateTree)
```

AST · строки 470–489

```
472 Если (const UStateTree* ActiveStateTree = StateTreeRef.GetStateTree())
475   Объявляет — FStateTreeReadOnlyExecutionContext Context(GetOwner(), ActiveStateTree, InstanceData);
476   Если (Context.GetStateTreeRunStatus() == EStateTreeRunStatus::Running)
478     Вызывает STATETREE_LOG(Warning, TEXT("%hs : Trying to change the state tree on a running instance."), __FUNCTION__)
479     Завершает вызов без значения
483 Вызывает StateTreeRef.SetStateTree(InStateTree)
485 Если (StateTreeRef.GetStateTree() != nullptr)
487   Вызывает ValidateStateTreeReference()
```

<a id="sym-619193"></a>

## UStateTreeComponent::SetStateTreeReference

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 491 · function

```
void UStateTreeComponent::SetStateTreeReference(FStateTreeReference InStateTreeReference)
```

AST · строки 491–510

```
493 Если (const UStateTree* const ActiveStateTree = StateTreeRef.GetStateTree())
496   Объявляет — FStateTreeReadOnlyExecutionContext Context(GetOwner(), StateTreeRef.GetStateTree(), InstanceData);
497   Если (Context.GetStateTreeRunStatus() == EStateTreeRunStatus::Running)
499     Вызывает STATETREE_LOG(Warning, TEXT("%hs : Trying to change the state tree on a running instance."), __FUNCTION__)
500     Завершает вызов без значения
504 Записывает в StateTreeRef значение MoveTemp(InStateTreeReference)
506 Если (StateTreeRef.GetStateTree() != nullptr)
508   Вызывает ValidateStateTreeReference()
```

<a id="sym-619194"></a>

## UStateTreeComponent::SetLinkedStateTreeOverrides

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 512 · function

```
void UStateTreeComponent::SetLinkedStateTreeOverrides(FStateTreeReferenceOverrides Overrides)
```

AST · строки 512–539

```
515 Объявляет — TSubclassOf<UStateTreeComponentSchema> BaseSchema = UStateTreeComponentSchema::StaticClass();
516 Если (StateTreeRef.GetStateTree() && StateTreeRef.GetStateTree()->GetSchema())
518   Записывает в BaseSchema значение StateTreeRef.GetStateTree()->GetSchema()->GetClass()
521 Перебор — for (const FStateTreeReferenceOverrideItem& Item : Overrides.GetOverrideItems())
523   Если (const UStateTree* ItemStateTree = Item.GetStateTreeReference().GetStateTree())
525     Если (ItemStateTree->GetSchema() == nullptr || !ItemStateTree->GetSchema()->GetClass()->IsChildOf(BaseSchema.Get()))
528       Вызывает STATETREE_LOG(Warning, TEXT("%hs: Trying to set the linked overrides '%s' with a wrong schema. %s."), __FUNCTION__, *Item.GetStateTag().ToString(), *ItemStateTree->GetFullName() )
533       Завершает вызов без значения
538 Записывает в LinkedStateTreeOverrides значение MoveTemp(Overrides)
```

<a id="sym-619195"></a>

## UStateTreeComponent::AddLinkedStateTreeOverrides

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 541 · function

```
void UStateTreeComponent::AddLinkedStateTreeOverrides(const FGameplayTag StateTag,FStateTreeReference StateTreeReference)
```

AST · строки 541–560

```
544 Если (const UStateTree* ItemStateTree = StateTreeReference.GetStateTree())
546   Объявляет — TSubclassOf<UStateTreeComponentSchema> BaseSchema = UStateTreeComponentSchema::StaticClass();
547   Если (StateTreeRef.GetStateTree() && StateTreeRef.GetStateTree()->GetSchema())
549     Записывает в BaseSchema значение StateTreeRef.GetStateTree()->GetSchema()->GetClass()
552   Если (ItemStateTree->GetSchema() == nullptr || !ItemStateTree->GetSchema()->GetClass()->IsChildOf(BaseSchema.Get()))
555     Вызывает STATETREE_LOG(Warning, TEXT("%hs: Trying to set the linked overrides with the wrong schema. %s."), __FUNCTION__, *ItemStateTree->GetFullName())
556     Завершает вызов без значения
559 Вызывает LinkedStateTreeOverrides.AddOverride(FStateTreeReferenceOverrideItem(StateTag, MoveTemp(StateTreeReference)))
```

<a id="sym-619196"></a>

## UStateTreeComponent::RemoveLinkedStateTreeOverrides

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 562 · function

```
void UStateTreeComponent::RemoveLinkedStateTreeOverrides(const FGameplayTag StateTag)
```

Передаёт управление LinkedStateTreeOverrides.RemoveOverride с аргументами StateTag. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает LinkedStateTreeOverrides.RemoveOverride(StateTag)
```

<a id="sym-619197"></a>

## UStateTreeComponent::SetStartLogicAutomatically

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 567 · function

```
void UStateTreeComponent::SetStartLogicAutomatically(const bool bInStartLogicAutomatically)
```

Выполняет присваивание bStartLogicAutomatically из bInStartLogicAutomatically. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 567–570

```
569 Записывает в bStartLogicAutomatically значение bInStartLogicAutomatically
```

<a id="sym-619198"></a>

## UStateTreeComponent::SendStateTreeEvent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 572 · function

```
void UStateTreeComponent::SendStateTreeEvent(const FStateTreeEvent & Event)
```

Передаёт управление SendStateTreeEvent с аргументами Event.Tag, Event.Payload, Event.Origin. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает SendStateTreeEvent(Event.Tag, Event.Payload, Event.Origin)
```

<a id="sym-619199"></a>

## UStateTreeComponent::SendStateTreeEvent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 577 · function

```
void UStateTreeComponent::SendStateTreeEvent(const FGameplayTag Tag,const FConstStructView Payload,const FName Origin)
```

AST · строки 577–593

```
579 Если (!bIsRunning)
581   Вызывает STATETREE_LOG(Warning, TEXT("%hs: Trying to send event to a State Tree that is not started yet."), __FUNCTION__)
582   Завершает вызов без значения
585 Если (!StateTreeRef.IsValid())
587   Вызывает STATETREE_LOG(Warning, TEXT("%hs: Trying to send event to State Tree component with invalid asset."), __FUNCTION__)
588   Завершает вызов без значения
591 Объявляет — FStateTreeMinimalExecutionContext Context(GetOwner(), StateTreeRef.GetStateTree(), InstanceData);
592 Вызывает Context.SendEvent(Tag, Payload, Origin)
```

<a id="sym-619200"></a>

## UStateTreeComponent::GetStateTreeRunStatus

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 595 · function

```
EStateTreeRunStatus UStateTreeComponent::GetStateTreeRunStatus() const
```

AST · строки 595–603

```
597 Если (const FStateTreeExecutionState* Exec = InstanceData.GetExecutionState())
599   Возвращает Exec->TreeRunStatus
602 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-619201"></a>

## UStateTreeComponent::GetDebugInfoString

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 606 · function

```
FString UStateTreeComponent::GetDebugInfoString() const
```

AST · строки 606–614

```
608 Если (!StateTreeRef.IsValid())
610   Возвращает FString("No StateTree to run.")
613 Возвращает FConstStateTreeExecutionContextView(*GetOwner(), *StateTreeRef.GetStateTree(), InstanceData).Get().GetDebugInfoString()
```

<a id="sym-619202"></a>

## UStateTreeComponent::GetActiveStateNames

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponent.cpp, строка 616 · function

```
TArray<FName> UStateTreeComponent::GetActiveStateNames() const
```

AST · строки 616–624

```
618 Если (!StateTreeRef.IsValid())
620   Возвращает TArray<FName>()
623 Возвращает FConstStateTreeExecutionContextView(*GetOwner(), *StateTreeRef.GetStateTree(), InstanceData).Get().GetActiveStateNames()
```

<a id="sym-619203"></a>

## UStateTreeComponentSchema::UStateTreeComponentSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 31 · function

```
UStateTreeComponentSchema::UStateTreeComponentSchema()
```

AST · строки 31–35

```
32 Инициализирует — : ContextActorClass(AActor::StaticClass()) , ContextDataDescs({{ UE::GameplayStateTree::Private::Name_Actor, AActor::StaticClass(), FGuid(0x1D971B00, 0x28884FDE, 0xB5436802, 0x36984FD5) }})
34 Пустое тело функции.
```

<a id="sym-619204"></a>

## UStateTreeComponentSchema::IsStructAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 37 · function

```
bool UStateTreeComponentSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 37–44

```
39 Возвращает InScriptStruct->IsChildOf(FStateTreeConditionCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeEvaluatorCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeTaskCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreeConsiderationCommonBase::StaticStruct()) || InScriptStruct->IsChildOf(FStateTreePropertyFunctionCommonBase::StaticStruct())
```

<a id="sym-619205"></a>

## UStateTreeComponentSchema::IsClassAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 46 · function

```
bool UStateTreeComponentSchema::IsClassAllowed(const UClass * InClass) const
```

Возвращает результат IsChildOfBlueprintBase с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает IsChildOfBlueprintBase(InClass)
```

<a id="sym-619206"></a>

## UStateTreeComponentSchema::IsExternalItemAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 51 · function

```
bool UStateTreeComponentSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

AST · строки 51–56

```
53 Возвращает InStruct.IsChildOf(AActor::StaticClass()) || InStruct.IsChildOf(UActorComponent::StaticClass()) || InStruct.IsChildOf(UWorldSubsystem::StaticClass())
```

<a id="sym-619207"></a>

## UStateTreeComponentSchema::IsScheduledTickAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 58 · function

```
bool UStateTreeComponentSchema::IsScheduledTickAllowed() const
```

AST · строки 58–70

```
60 Выбор ветви — switch (ScheduledTickPolicy)
62   Ветка EStateTreeComponentSchemaScheduledTickPolicy::Default
63   Ветка default
64     Возвращает UE::GameplayStateTree::Private::CVarDefaultScheduledTickAllowed->GetBool()
65   Ветка EStateTreeComponentSchemaScheduledTickPolicy::Denied
66     Возвращает false
67   Ветка EStateTreeComponentSchemaScheduledTickPolicy::Allowed
68     Возвращает true
```

<a id="sym-619208"></a>

## UStateTreeComponentSchema::GetContextDataDescs

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 72 · function

```
TConstArrayView<FStateTreeExternalDataDesc> UStateTreeComponentSchema::GetContextDataDescs() const
```

AST · строки 72–75

```
74 Возвращает ContextDataDescs
```

<a id="sym-619209"></a>

## UStateTreeComponentSchema::PostLoad

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 77 · function

```
void UStateTreeComponentSchema::PostLoad()
```

AST · строки 77–81

```
79 Вызывает Super::PostLoad()
80 Записывает в GetContextActorDataDesc().Struct значение ContextActorClass.Get() ? ContextActorClass.Get() : AActor::StaticClass()
```

<a id="sym-619210"></a>

## UStateTreeComponentSchema::PostEditChangeChainProperty

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 84 · function

```
void UStateTreeComponentSchema::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 84–98

```
86 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
88 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
90 Если (Property)
92   Если (Property->GetOwnerClass() == UStateTreeComponentSchema::StaticClass() && Property->GetFName() == GET_MEMBER_NAME_CHECKED(UStateTreeComponentSchema, ContextActorClass))
95     Записывает в GetContextActorDataDesc().Struct значение ContextActorClass.Get() ? ContextActorClass.Get() : AActor::StaticClass()
```

<a id="sym-619211"></a>

## UStateTreeComponentSchema::FContextDataSetter::FContextDataSetter

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 101 · function

```
UStateTreeComponentSchema::FContextDataSetter::FContextDataSetter(TNotNull<const UBrainComponent * > InBrainComponent,FStateTreeExecutionContext & InContext)
```

Границы Ctags · строки 101–104

```
104 Пустое тело функции.
```

<a id="sym-619212"></a>

## UStateTreeComponentSchema::FContextDataSetter::SetContextDataByName

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 106 · function

```
bool UStateTreeComponentSchema::FContextDataSetter::SetContextDataByName(FName Name,FStateTreeDataView DataView)
```

Границы Ctags · строки 106–109

```
108 Возвращает ExecutionContext.IsValid() ? ExecutionContext.SetContextDataByName(Name, DataView) : false
```

<a id="sym-619213"></a>

## UStateTreeComponentSchema::FContextDataSetter::GetStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 111 · function

```
TNotNull<const UStateTree * > UStateTreeComponentSchema::FContextDataSetter::GetStateTree() const
```

Возвращает результат ExecutionContext.GetStateTree без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–114

```
113 Возвращает ExecutionContext.GetStateTree()
```

<a id="sym-619214"></a>

## UStateTreeComponentSchema::FContextDataSetter::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 116 · function

```
TNotNull<const UStateTreeComponentSchema * > UStateTreeComponentSchema::FContextDataSetter::GetSchema() const
```

Границы Ctags · строки 116–119

```
118 Возвращает Cast<UStateTreeComponentSchema>(ExecutionContext.GetStateTree()->GetSchema())
```

<a id="sym-619215"></a>

## UStateTreeComponentSchema::SetContextData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 121 · function

```
void UStateTreeComponentSchema::SetContextData(FContextDataSetter & ContextDataSetter,bool bLogErrors) const
```

AST · строки 121–158

```
124 Объявляет — AActor* ContextActor = nullptr;
125 Объявляет — const UStateTreeComponentSchema* Schema = ContextDataSetter.GetSchema();
126 Если (Schema)
128   Объявляет — AAIController* AIOwner = ContextDataSetter.GetComponent()->GetAIOwner();
129   Если (AAIController* OwnerController = (AIOwner != nullptr) ? AIOwner : Cast<AAIController>(ContextDataSetter.GetComponent()->GetOwner()))
131     Если (OwnerController && OwnerController->IsA(Schema->GetContextActorClass()))
133       Записывает в ContextActor значение OwnerController
136   Если (ContextActor == nullptr)
138     Если (AActor* OwnerActor = (AIOwner != nullptr) ? AIOwner->GetPawn().Get() : ContextDataSetter.GetComponent()->GetOwner())
140       Если (OwnerActor && OwnerActor->IsA(Schema->GetContextActorClass()))
142         Записывает в ContextActor значение OwnerActor
146   Если (ContextActor == nullptr && bLogErrors)
148     Вызывает UE_VLOG_UELOG(ContextDataSetter.GetComponent()->GetOwner(), LogStateTree, Error, TEXT("%hs: Could not find context actor of type %s. StateTree will not update."), __FUNCTION__, *GetNameSafe(Schema->GetContextActorClass()))
151 Иначе
151   Если (bLogErrors)
153     Вызывает UE_VLOG_UELOG(ContextDataSetter.GetComponent()->GetOwner(), LogStateTree, Error, TEXT("%hs: Expected StateTree asset to contain StateTreeComponentSchema. StateTree will not update."), __FUNCTION__)
156 Объявляет — const FName ActorName = UE::GameplayStateTree::Private::Name_Actor;
157 Вызывает ContextDataSetter.SetContextDataByName(ActorName, FStateTreeDataView(ContextActor))
```

<a id="sym-619216"></a>

## UStateTreeComponentSchema::SetContextRequirements

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 160 · function

```
bool UStateTreeComponentSchema::SetContextRequirements(UBrainComponent & BrainComponent,FStateTreeExecutionContext & Context,bool bLogErrors)
```

AST · строки 160–177

```
162 Если (!Context.IsValid())
164   Возвращает false
167 Объявляет — FContextDataSetter ContextDataSetter = FContextDataSetter(&BrainComponent, Context);
168 Вызывает ContextDataSetter.GetSchema()->SetContextData(ContextDataSetter, bLogErrors)
170 Объявляет — bool bResult = Context.AreContextDataViewsValid();
171 Если (!bResult && bLogErrors)
173   Вызывает UE_VLOG_UELOG(BrainComponent.GetOwner(), LogStateTree, Error, TEXT("%hs: Missing external data requirements. StateTree will not update."), __FUNCTION__)
176 Возвращает bResult
```

<a id="sym-619217"></a>

## UStateTreeComponentSchema::CollectExternalData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Components/StateTreeComponentSchema.cpp, строка 179 · function

```
bool UStateTreeComponentSchema::CollectExternalData(const FStateTreeExecutionContext & Context,const UStateTree * StateTree,TArrayView<const FStateTreeExternalDataDesc> ExternalDataDescs,TArrayView<FStateTreeDataView> OutDataViews)
```

AST · строки 179–245

```
181 Вызывает checkf(ExternalDataDescs.Num() == OutDataViews.Num(), TEXT("The execution context failed to fill OutDataViews with empty values."))
183 Объявляет — const UWorld* World = Context.GetWorld();
184 Если (World == nullptr)
186   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("%hs: External data can't find the world ('%s' using StateTree '%s')."), __FUNCTION__, *GetNameSafe(Context.GetOwner()), *GetFullNameSafe(Context.GetStateTree()))
188   Возвращает false
191 Объявляет — AActor* Owner = Cast<AActor>(Context.GetOwner());
192 Если (!Owner)
194   Вызывает UE_VLOG_UELOG(Context.GetOwner(), LogStateTree, Error, TEXT("%hs: The external data owner is invalid ('%s' using StateTree '%s')."), __FUNCTION__, *GetNameSafe(Context.GetOwner()), *GetFullNameSafe(Context.GetStateTree()))
196   Возвращает false
199 Объявляет — int32 IssuesFoundCounter = 0;
200 Объявляет — AAIController* AIOwner = Cast<AAIController>(Owner);
201 Цикл — for (int32 Index = 0; Index < ExternalDataDescs.Num(); Index++)
203   Объявляет — const FStateTreeExternalDataDesc& ItemDesc = ExternalDataDescs[Index];
204   Если (ItemDesc.Struct != nullptr)
206     Если (ItemDesc.Struct->IsChildOf(UWorldSubsystem::StaticClass()))
208       Объявляет — UWorldSubsystem* Subsystem = World->GetSubsystemBase(Cast<UClass>(const_cast<UStruct*>(ItemDesc.Struct.Get())));
209       Записывает в OutDataViews[Index] значение FStateTreeDataView(Subsystem)
210       Вызывает UE_CVLOG(Subsystem == nullptr, Context.GetOwner(), LogStateTree, Error, TEXT("StateTree %s: Could not find required subsystem %s"), *GetNameSafe(Context.GetStateTree()), *GetNameSafe(ItemDesc.Struct))
211       Обновляет IssuesFoundCounter операцией += с Subsystem != nullptr ? 0 : 1
213     Иначе
213       Если (ItemDesc.Struct->IsChildOf(UActorComponent::StaticClass()))
215         Объявляет — UActorComponent* Component = Owner->FindComponentByClass(Cast<UClass>(const_cast<UStruct*>(ItemDesc.Struct.Get())));
216         Записывает в OutDataViews[Index] значение FStateTreeDataView(Component)
217         Вызывает UE_CVLOG(Component == nullptr, Context.GetOwner(), LogStateTree, Error, TEXT("StateTree %s: Could not find required component %s"), *GetNameSafe(Context.GetStateTree()), *GetNameSafe(ItemDesc.Struct))
218         Обновляет IssuesFoundCounter операцией += с Component != nullptr ? 0 : 1
220       Иначе
220         Если (ItemDesc.Struct->IsChildOf(APawn::StaticClass()))
222           Объявляет — APawn* OwnerPawn = (AIOwner != nullptr) ? AIOwner->GetPawn().Get() : Cast<APawn>(Owner);
223           Вызывает UE_CVLOG(OwnerPawn == nullptr, Context.GetOwner(), LogStateTree, Error, TEXT("StateTree %s: Could not find required pawn %s"), *GetNameSafe(Context.GetStateTree()), *GetNameSafe(ItemDesc.Struct))
224           Записывает в OutDataViews[Index] значение FStateTreeDataView(OwnerPawn)
225           Обновляет IssuesFoundCounter операцией += с OwnerPawn != nullptr ? 0 : 1
227         Иначе
227           Если (ItemDesc.Struct->IsChildOf(AAIController::StaticClass()))
229             Объявляет — AAIController* OwnerController = AIOwner;
230             Вызывает UE_CVLOG(OwnerController == nullptr, Context.GetOwner(), LogStateTree, Error, TEXT("StateTree %s: Could not find required controller %s"), *GetNameSafe(Context.GetStateTree()), *GetNameSafe(ItemDesc.Struct))
231             Записывает в OutDataViews[Index] значение FStateTreeDataView(OwnerController)
232             Обновляет IssuesFoundCounter операцией += с OwnerController != nullptr ? 0 : 1
234           Иначе
234             Если (ItemDesc.Struct->IsChildOf(AActor::StaticClass()))
236               Объявляет — AActor* OwnerActor = (AIOwner != nullptr) ? AIOwner->GetPawn().Get() : Owner;
237               Вызывает UE_CVLOG(OwnerActor == nullptr, Context.GetOwner(), LogStateTree, Error, TEXT("StateTree %s: Could not find required actor %s"), *GetNameSafe(Context.GetStateTree()), *GetNameSafe(ItemDesc.Struct))
238               Записывает в OutDataViews[Index] значение FStateTreeDataView(OwnerActor)
239               Обновляет IssuesFoundCounter операцией += с OwnerActor != nullptr ? 0 : 1
244 Возвращает IssuesFoundCounter == 0
```

<a id="sym-619218"></a>

## UGameplayStateTreeBlueprintFunctionLibrary::RunStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/GameplayStateTreeBlueprintFunctionLibrary.cpp, строка 13 · function

```
bool UGameplayStateTreeBlueprintFunctionLibrary::RunStateTree(AActor * Actor,UStateTree * StateTreeAsset)
```

AST · строки 13–74

```
15 Если (Actor == nullptr)
17   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Unable to run an instance of statetree '%s': null actor") , *GetNameSafe(StateTreeAsset)) , ELogVerbosity::Warning)
20   Возвращает false
23 Если (StateTreeAsset == nullptr)
25   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Unable to run an instance of statetree on actor '%s': null state tree asset") , *Actor->GetName()) , ELogVerbosity::Warning)
28   Возвращает false
31 Объявляет — AAIController* AIController = Cast<AAIController>(Actor);
32 Объявляет — UStateTreeComponent* StateTreeComponent = nullptr;
33 Если (AIController != nullptr)
35   Записывает в StateTreeComponent значение Cast<UStateTreeComponent>(AIController->GetBrainComponent())
37 Иначе
39   Записывает в StateTreeComponent значение Actor->GetComponentByClass<UStateTreeComponent>()
42 Если (StateTreeComponent == nullptr)
44   Записывает в StateTreeComponent значение NewObject<UStateTreeComponent>(Actor)
47   Вызывает StateTreeComponent->SetStartLogicAutomatically(false)
48   Вызывает StateTreeComponent->RegisterComponent()
49   Вызывает REDIRECT_OBJECT_TO_VLOG(StateTreeComponent, Actor)
53 Если (AIController != nullptr)
55   Записывает в AIController->BrainComponent значение StateTreeComponent
58 Вызывает check(StateTreeComponent)
59 Если (StateTreeComponent->IsRunning())
61   Вызывает StateTreeComponent->StopLogic(TEXT("Starting logic with new asset"))
64 Вызывает StateTreeComponent->SetStateTree(StateTreeAsset)
65 Вызывает StateTreeComponent->SetStartLogicAutomatically(true)
68 Если (StateTreeComponent->HasBegunPlay())
70   Вызывает StateTreeComponent->StartLogic()
73 Возвращает true
```

<a id="sym-619219"></a>

## IGameplayStateTreeModule::Get

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/GameplayStateTreeModule.cpp, строка 10 · function

```
IGameplayStateTreeModule & IGameplayStateTreeModule::Get()
```

Границы Ctags · строки 10–13

```
12 Возвращает FModuleManager::LoadModuleChecked<IGameplayStateTreeModule>("GameplayStateTreeModule")
```

<a id="sym-619220"></a>

## IGameplayStateTreeModule::IsAvailable

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/GameplayStateTreeModule.cpp, строка 15 · function

```
bool IGameplayStateTreeModule::IsAvailable()
```

AST · строки 15–18

```
17 Возвращает FModuleManager::Get().IsModuleLoaded("GameplayStateTreeModule")
```

<a id="sym-619221"></a>

## FStateTreeGetActorLocationPropertyFunction::Execute

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/PropertyFunctions/StateTreeActorPropertyFunctions.cpp, строка 13 · function

```
void FStateTreeGetActorLocationPropertyFunction::Execute(FStateTreeExecutionContext & Context) const
```

AST · строки 13–17

```
15 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
16 Записывает в InstanceData.Output значение InstanceData.Input ? InstanceData.Input->GetActorLocation() : FVector::ZeroVector
```

<a id="sym-619222"></a>

## FStateTreeGetActorLocationPropertyFunction::GetDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/PropertyFunctions/StateTreeActorPropertyFunctions.cpp, строка 20 · function

```
FText FStateTreeGetActorLocationPropertyFunction::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 20–23

```
22 Возвращает UE::StateTree::DescHelpers::GetDescriptionForSingleParameterFunc<FInstanceDataType>(LOCTEXT("StateTreeActorLocation", "GetActorLocation"), ID, InstanceDataView, BindingLookup, Formatting)
```

<a id="sym-619223"></a>

## FStateTreeGetActorLocationPropertyFunction::GetInstanceDataType

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/PropertyFunctions/StateTreeActorPropertyFunctions.h, строка 28 · function

```
const UStruct * FStateTreeGetActorLocationPropertyFunction::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619224"></a>

## FStateTreeGetActorLocationPropertyFunction::Execute

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/PropertyFunctions/StateTreeActorPropertyFunctions.h, строка 30 · prototype

```
void FStateTreeGetActorLocationPropertyFunction::Execute(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619221)

<a id="sym-619225"></a>

## FStateTreeGetActorLocationPropertyFunction::GetDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/PropertyFunctions/StateTreeActorPropertyFunctions.h, строка 33 · prototype

```
FText FStateTreeGetActorLocationPropertyFunction::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619222)

<a id="sym-619226"></a>

## FStateTreeMoveToTask::FStateTreeMoveToTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 16 · function

```
FStateTreeMoveToTask::FStateTreeMoveToTask()
```

AST · строки 16–21

```
18 Записывает в bShouldCallTick значение false
19 Записывает в bShouldCopyBoundPropertiesOnTick значение false
20 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-619227"></a>

## FStateTreeMoveToTask::Link

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 23 · function

```
bool FStateTreeMoveToTask::Link(FStateTreeLinker & Linker)
```

AST · строки 23–29

```
25 Записывает в bShouldCallTick значение bSavedShouldCallTick
26 Записывает в bShouldCopyBoundPropertiesOnTick значение bSavedShouldCallTick
28 Возвращает Super::Link(Linker)
```

<a id="sym-619228"></a>

## FStateTreeMoveToTask::EnterState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 31 · function

```
EStateTreeRunStatus FStateTreeMoveToTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 31–47

```
33 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
34 Если (!InstanceData.AIController)
36   Вызывает UE_VLOG(Context.GetOwner(), LogStateTree, Error, TEXT("FStateTreeMoveToTask failed since AIController is missing."))
37   Возвращает EStateTreeRunStatus::Failed
40 Записывает в InstanceData.TaskOwner значение TScriptInterface<IGameplayTaskOwnerInterface>(InstanceData.AIController->FindComponentByInterface(UGameplayTaskOwnerInterface::StaticClass()))
41 Если (!InstanceData.TaskOwner)
43   Записывает в InstanceData.TaskOwner значение InstanceData.AIController
46 Возвращает PerformMoveTask(Context, *InstanceData.AIController)
```

<a id="sym-619229"></a>

## FStateTreeMoveToTask::Tick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 49 · function

```
EStateTreeRunStatus FStateTreeMoveToTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 49–68

```
51 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
52 Если (InstanceData.MoveToTask)
54   Если (InstanceData.bTrackMovingGoal && !InstanceData.TargetActor)
56     Объявляет — const FVector CurrentDestination = InstanceData.MoveToTask->GetMoveRequestRef().GetDestination();
57     Если (FVector::DistSquared(CurrentDestination, InstanceData.Destination) > (InstanceData.DestinationMoveTolerance * InstanceData.DestinationMoveTolerance))
59       Вызывает UE_VLOG(Context.GetOwner(), LogStateTree, Log, TEXT("FStateTreeMoveToTask destination has moved enough. Restarting task."))
60       Возвращает PerformMoveTask(Context, *InstanceData.AIController)
64   Возвращает EStateTreeRunStatus::Running
67 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-619230"></a>

## FStateTreeMoveToTask::ExitState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 70 · function

```
void FStateTreeMoveToTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 70–81

```
72 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
73 Если (InstanceData.MoveToTask && InstanceData.MoveToTask->GetState() != EGameplayTaskState::Finished)
75   Вызывает UE_VLOG(Context.GetOwner(), LogStateTree, Log, TEXT("FStateTreeMoveToTask aborting move to because state finished."))
76   Вызывает InstanceData.MoveToTask->ExternalCancel()
80 Записывает в InstanceData.MoveToTask значение nullptr
```

<a id="sym-619231"></a>

## FStateTreeMoveToTask::PrepareMoveToTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 83 · function

```
UAITask_MoveTo * FStateTreeMoveToTask::PrepareMoveToTask(FStateTreeExecutionContext & Context,AAIController & Controller,UAITask_MoveTo * ExistingTask,FAIMoveRequest & MoveRequest) const
```

AST · строки 83–93

```
85 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
86 Объявляет — UAITask_MoveTo* MoveTask = ExistingTask ? ExistingTask : UAITask::NewAITask<UAITask_MoveTo>(Controller, *InstanceData.TaskOwner, EAITaskPriority::High);
87 Если (MoveTask)
89   Вызывает MoveTask->SetUp(&Controller, MoveRequest)
92 Возвращает MoveTask
```

<a id="sym-619232"></a>

## FStateTreeMoveToTask::PerformMoveTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 95 · function

```
EStateTreeRunStatus FStateTreeMoveToTask::PerformMoveTask(FStateTreeExecutionContext & Context,AAIController & Controller) const
```

AST · строки 95–164

```
97 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
98 Объявляет — FAIMoveRequest MoveReq;
99 Вызывает MoveReq.SetNavigationFilter(InstanceData.FilterClass ? InstanceData.FilterClass : Controller.GetDefaultNavigationFilterClass()) .SetAllowPartialPath(InstanceData.bAllowPartialPath) .SetAcceptanceRadius(InstanceData.AcceptableRadius) .SetCanStrafe(InstanceData.bAllowStrafe) .SetReachTestIncludesAgentRadius(InstanceData.bReachTestIncludesAgentRadius) .SetReachTestIncludesGoalRadius(InstanceData.bReachTestIncludesGoalRadius) .SetRequireNavigableEndLocation(InstanceData.bRequireNavigableEndLocation) .SetProjectGoalLocation(InstanceData.bProjectGoalLocation) .SetUsePathfinding(true)
109 Если (InstanceData.TargetActor)
111   Если (InstanceData.bTrackMovingGoal)
113     Вызывает MoveReq.SetGoalActor(InstanceData.TargetActor)
115   Иначе
117     Вызывает MoveReq.SetGoalLocation(InstanceData.TargetActor->GetActorLocation())
120 Иначе
122   Вызывает MoveReq.SetGoalLocation(InstanceData.Destination)
125 Если (MoveReq.IsValid())
127   Записывает в InstanceData.MoveToTask значение PrepareMoveToTask(Context, Controller, InstanceData.MoveToTask, MoveReq)
128   Если (InstanceData.MoveToTask)
130     Объявляет — const bool bIsGameplayTaskAlreadyActive = InstanceData.MoveToTask->IsActive();
131     Если (bIsGameplayTaskAlreadyActive)
133       Вызывает InstanceData.MoveToTask->ConditionalPerformMove()
135     Иначе
137       Вызывает InstanceData.MoveToTask->ReadyForActivation()
141     Если (!bIsGameplayTaskAlreadyActive)
145       Если (InstanceData.MoveToTask->GetState() == EGameplayTaskState::Finished)
147         Возвращает InstanceData.MoveToTask->WasMoveSuccessful() ? EStateTreeRunStatus::Succeeded : EStateTreeRunStatus::Failed
150       Вызывает InstanceData.MoveToTask->OnMoveTaskFinished.AddLambda( [WeakContext = Context.MakeWeakExecutionContext()] (TEnumAsByte<EPathFollowingResult::Type> InResult, AAIController* InController) { WeakContext.FinishTask(InResult == EPathFollowingResult::Success ? EStateTreeFinishTaskType::Succeeded : EStateTreeFinishTaskType::Failed); })
158     Возвращает EStateTreeRunStatus::Running
162 Вызывает UE_VLOG(Context.GetOwner(), LogStateTree, Error, TEXT("FStateTreeMoveToTask failed because it doesn't have a destination."))
163 Возвращает EStateTreeRunStatus::Failed
```

<a id="sym-619233"></a>

## FStateTreeMoveToTask::PerformMoveTask::__anon49dacadd0102

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 153 · function

```
FStateTreeMoveToTask::PerformMoveTask::__anon49dacadd0102(TEnumAsByte<EPathFollowingResult::Type> InResult, AAIController* InController)
```

Лямбда AST · строки 153–155

```
151 Захват лямбды — [WeakContext = Context.MakeWeakExecutionContext()]
154 Вызывает WeakContext.FinishTask(InResult == EPathFollowingResult::Success ? EStateTreeFinishTaskType::Succeeded : EStateTreeFinishTaskType::Failed)
```

<a id="sym-619234"></a>

## FStateTreeMoveToTask::Compile

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 167 · function

```
EDataValidationResult FStateTreeMoveToTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

AST · строки 167–185

```
169 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceDataView().Get<FInstanceDataType>();
172 Если (Context.HasBindingForProperty(FName(TEXT("Destination"))))
174   Если (InstanceData.bTrackMovingGoal || Context.HasBindingForProperty(FName(TEXT("bTrackMovingGoal"))))
176     Если (!InstanceData.TargetActor && !Context.HasBindingForProperty(FName(TEXT("TargetActor"))))
179       Записывает в bSavedShouldCallTick значение true
184 Возвращает EDataValidationResult::Valid
```

<a id="sym-619235"></a>

## FStateTreeMoveToTask::GetDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeMoveToTask.cpp, строка 187 · function

```
FText FStateTreeMoveToTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 187–203

```
189 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
190 Вызывает check(InstanceData)
192 Объявляет — FText TargetValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, TargetActor)), Formatting);
193 Если (TargetValue.IsEmpty())
195   Записывает в TargetValue значение BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, Destination)), Formatting)
198 Если (Formatting == EStateTreeNodeFormatting::RichText)
200   Возвращает FText::Format(LOCTEXT("MoveToRich", "<b>Move To</> {0}"), TargetValue)
202 Возвращает FText::Format(LOCTEXT("MoveTo", "Move To {0}"), TargetValue)
```

<a id="sym-619236"></a>

## FStateTreeRunEnvQueryTask::FStateTreeRunEnvQueryTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeRunEnvQueryTask.cpp, строка 14 · function

```
FStateTreeRunEnvQueryTask::FStateTreeRunEnvQueryTask()
```

AST · строки 14–19

```
16 Записывает в bShouldCallTick значение false
17 Записывает в bShouldCopyBoundPropertiesOnTick значение false
18 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-619237"></a>

## FStateTreeRunEnvQueryTask::EnterState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeRunEnvQueryTask.cpp, строка 21 · function

```
EStateTreeRunStatus FStateTreeRunEnvQueryTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 21–73

```
23 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
24 Если (!InstanceData.QueryTemplate)
26   Возвращает EStateTreeRunStatus::Failed
29 Объявляет — FEnvQueryRequest Request(InstanceData.QueryTemplate, InstanceData.QueryOwner);
31 Перебор — for (FAIDynamicParam& DynamicParam : InstanceData.QueryConfig)
33   Вызывает Request.SetDynamicParam(DynamicParam, nullptr)
36 Записывает в InstanceData.RequestId значение Request.Execute(InstanceData.RunMode, FQueryFinishedSignature::CreateLambda([WeakContext = Context.MakeWeakExecutionContext()](TSharedPtr<FEnvQueryResult> QueryResult) mutable { const FStateTreeStrongExecutionContext StrongContext = WeakContext.MakeStrongExecutionContext(); if (FInstanceDataType* InstanceDataPtr = StrongContext.GetInstanceDataPtr<FInstanceDataType>()) { InstanceDataPtr->RequestId = INDEX_NONE; bool bSuccess = false; if (QueryResult && QueryResult->IsSuccessful()) { auto [VectorPtr, ActorPtr, ArrayOfVector, ArrayOfActor] = InstanceDataPtr->Result.GetPtrTupleFromStrongExecutionContext<FVector,AActor*, TArray<FVector>, TArray<AActor*>>(StrongContext); if (VectorPtr) { *VectorPtr = QueryResult->GetItemAsLocation(0); } else if (ActorPtr) { *ActorPtr = QueryResult->GetItemAsActor(0); } else if (ArrayOfVector) { QueryResult->GetAllAsLocations(*ArrayOfVector); } else if (ArrayOfActor) { QueryResult->GetAllAsActors(*ArrayOfActor); } bSuccess = true; } StrongContext.FinishTask(bSuccess ? EStateTreeFinishTaskType::Succeeded : EStateTreeFinishTaskType::Failed); } }))
72 Возвращает InstanceData.RequestId != INDEX_NONE ? EStateTreeRunStatus::Running : EStateTreeRunStatus::Failed
```

<a id="sym-619238"></a>

## FStateTreeRunEnvQueryTask::EnterState::__anon61bdcb570102

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeRunEnvQueryTask.cpp, строка 38 · function

```
FStateTreeRunEnvQueryTask::EnterState::__anon61bdcb570102(TSharedPtr<FEnvQueryResult> QueryResult)
```

Лямбда AST · строки 38–70

```
37 Захват лямбды — [WeakContext = Context.MakeWeakExecutionContext()]
39 Объявляет — const FStateTreeStrongExecutionContext StrongContext = WeakContext.MakeStrongExecutionContext();
40 Если (FInstanceDataType* InstanceDataPtr = StrongContext.GetInstanceDataPtr<FInstanceDataType>())
42   Записывает в InstanceDataPtr->RequestId значение INDEX_NONE
44   Объявляет — bool bSuccess = false;
45   Если (QueryResult && QueryResult->IsSuccessful())
47     Объявляет — auto [VectorPtr, ActorPtr, ArrayOfVector, ArrayOfActor] = InstanceDataPtr->Result.GetPtrTupleFromStrongExecutionContext<FVector,AActor*, TArray<FVector>, TArray<AActor*>>(StrongContext);
48     Если (VectorPtr)
50       Записывает в *VectorPtr значение QueryResult->GetItemAsLocation(0)
52     Иначе
52       Если (ActorPtr)
54         Записывает в *ActorPtr значение QueryResult->GetItemAsActor(0)
56       Иначе
56         Если (ArrayOfVector)
58           Вызывает QueryResult->GetAllAsLocations(*ArrayOfVector)
60         Иначе
60           Если (ArrayOfActor)
62             Вызывает QueryResult->GetAllAsActors(*ArrayOfActor)
65     Записывает в bSuccess значение true
68   Вызывает StrongContext.FinishTask(bSuccess ? EStateTreeFinishTaskType::Succeeded : EStateTreeFinishTaskType::Failed)
```

<a id="sym-619239"></a>

## FStateTreeRunEnvQueryTask::ExitState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeRunEnvQueryTask.cpp, строка 75 · function

```
void FStateTreeRunEnvQueryTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 75–86

```
77 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
78 Если (InstanceData.RequestId != INDEX_NONE)
80   Если (UEnvQueryManager* QueryManager = UEnvQueryManager::GetCurrent(Context.GetOwner()))
82     Вызывает QueryManager->AbortQuery(InstanceData.RequestId)
84   Записывает в InstanceData.RequestId значение INDEX_NONE
```

<a id="sym-619240"></a>

## FStateTreeRunEnvQueryTask::PostEditInstanceDataChangeChainProperty

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeRunEnvQueryTask.cpp, строка 89 · function

```
void FStateTreeRunEnvQueryTask::PostEditInstanceDataChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent,FStateTreeDataView InstanceDataView)
```

AST · строки 89–119

```
91 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FStateTreeRunEnvQueryInstanceData, QueryTemplate))
93   Объявляет — FInstanceDataType& InstanceData = InstanceDataView.GetMutable<FInstanceDataType>();
94   Если (InstanceData.QueryTemplate)
96     Вызывает InstanceData.QueryTemplate->CollectQueryParams(*InstanceData.QueryTemplate, InstanceData.QueryConfig)
97     Перебор — for (FAIDynamicParam& DynamicParam : InstanceData.QueryConfig)
99       Записывает в DynamicParam.bAllowBBKey значение false
102   Иначе
104     Вызывает InstanceData.QueryConfig.Reset()
107 Иначе
107   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FAIDynamicParam, bAllowBBKey))
109     Объявляет — FInstanceDataType& InstanceData = InstanceDataView.GetMutable<FInstanceDataType>();
110     Объявляет — const int32 ChangedIndex = PropertyChangedEvent.GetArrayIndex(GET_MEMBER_NAME_CHECKED(FStateTreeRunEnvQueryInstanceData, QueryConfig).ToString());
111     Если (InstanceData.QueryConfig.IsValidIndex(ChangedIndex))
113       Если (!InstanceData.QueryConfig[ChangedIndex].bAllowBBKey)
115         Вызывает InstanceData.QueryConfig[ChangedIndex].BBKey.InvalidateResolvedKey()
```

<a id="sym-619241"></a>

## FStateTreeRunEnvQueryTask::GetDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Private/Tasks/StateTreeRunEnvQueryTask.cpp, строка 121 · function

```
FText FStateTreeRunEnvQueryTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 121–137

```
123 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
124 Вызывает check(InstanceData)
126 Объявляет — FText QueryTemplateValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, QueryTemplate)), Formatting);
127 Если (QueryTemplateValue.IsEmpty())
129   Записывает в QueryTemplateValue значение FText::FromString(GetNameSafe(InstanceData->QueryTemplate))
132 Если (Formatting == EStateTreeNodeFormatting::RichText)
134   Возвращает FText::Format(LOCTEXT("RunEQSRich", "<b>Run EQS Query</> {0}"), QueryTemplateValue)
136 Возвращает FText::Format(LOCTEXT("RunEQS", "Run EQS Query {0}"), QueryTemplateValue)
```

<a id="sym-619242"></a>

## GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/GameplayStateTreeBTUtils.h, строка 11 · prototype

```
EBTNodeResult::Type GameplayStateTreeBTUtils::StateTreeRunStatusToBTNodeResult(EStateTreeRunStatus Result)
```

[Разбор связанной реализации](symbols-0620.md#sym-619135)

<a id="sym-619243"></a>

## UBTTask_RunDynamicStateTree::DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 24 · prototype

```
UBTTask_RunDynamicStateTree::DECLARE_DELEGATE_ThreeParams(FSetContextDataDelegate,FStateTreeExecutionContext &,UBehaviorTreeComponent &,FGameplayTag InjectionTag)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FSetContextDataDelegate,FStateTreeExecutionContext &,UBehaviorTreeComponent &,FGameplayTag InjectionTag). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-619244"></a>

## UBTTask_RunDynamicStateTree::SetDynamicStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 26 · prototype

```
bool UBTTask_RunDynamicStateTree::SetDynamicStateTree(UBehaviorTreeComponent & OwnerComp,FGameplayTag InInjectTag,const FStateTreeReference & InStateTree,const FSetContextDataDelegate & InSetContextDataDelegate,float InInterval,float InRandomDeviation,UBTCompositeNode * OptionalStartNode=nullptr)
```

[Разбор связанной реализации](symbols-0620.md#sym-619136)

<a id="sym-619245"></a>

## UBTTask_RunDynamicStateTree::GetInjectionTag

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 28 · function

```
FGameplayTag UBTTask_RunDynamicStateTree::GetInjectionTag() const
```

AST · строки 28–28

```
28 Возвращает InjectionTag
```

<a id="sym-619246"></a>

## UBTTask_RunDynamicStateTree::UBTTask_RunDynamicStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 31 · prototype

```
UBTTask_RunDynamicStateTree::UBTTask_RunDynamicStateTree(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0620.md#sym-619138)

<a id="sym-619247"></a>

## UBTTask_RunDynamicStateTree::GetStaticDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 33 · prototype

```
FString UBTTask_RunDynamicStateTree::GetStaticDescription() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619143)

<a id="sym-619248"></a>

## UBTTask_RunDynamicStateTree::DescribeRuntimeValues

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 34 · prototype

```
void UBTTask_RunDynamicStateTree::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619144)

<a id="sym-619249"></a>

## UBTTask_RunDynamicStateTree::ExecuteTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 36 · prototype

```
EBTNodeResult::Type UBTTask_RunDynamicStateTree::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0620.md#sym-619139)

<a id="sym-619250"></a>

## UBTTask_RunDynamicStateTree::TickTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 37 · prototype

```
void UBTTask_RunDynamicStateTree::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0620.md#sym-619140)

<a id="sym-619251"></a>

## UBTTask_RunDynamicStateTree::OnTaskFinished

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 38 · prototype

```
void UBTTask_RunDynamicStateTree::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-0620.md#sym-619141)

<a id="sym-619252"></a>

## UBTTask_RunDynamicStateTree::SetStateTreeToRun

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 40 · prototype

```
void UBTTask_RunDynamicStateTree::SetStateTreeToRun(UBehaviorTreeComponent & OwnerComp,const FStateTreeReference & StateTreeToRun,const FSetContextDataDelegate & SetContextDelegate,float Interval,float RandomDeviation)
```

[Разбор связанной реализации](symbols-0620.md#sym-619142)

<a id="sym-619253"></a>

## UBTTask_RunDynamicStateTree::GetAssociatedAsset

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunDynamicStateTree.h, строка 43 · prototype

```
const UObject * UBTTask_RunDynamicStateTree::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619145)

<a id="sym-619254"></a>

## UBTTask_RunStateTree::UBTTask_RunStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 22 · prototype

```
UBTTask_RunStateTree::UBTTask_RunStateTree(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0620.md#sym-619147)

<a id="sym-619255"></a>

## UBTTask_RunStateTree::ExecuteTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 25 · prototype

```
EBTNodeResult::Type UBTTask_RunStateTree::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

[Разбор связанной реализации](symbols-0620.md#sym-619148)

<a id="sym-619256"></a>

## UBTTask_RunStateTree::TickTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 26 · prototype

```
void UBTTask_RunStateTree::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0620.md#sym-619149)

<a id="sym-619257"></a>

## UBTTask_RunStateTree::OnTaskFinished

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 27 · prototype

```
void UBTTask_RunStateTree::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

[Разбор связанной реализации](symbols-0620.md#sym-619150)

<a id="sym-619258"></a>

## UBTTask_RunStateTree::SetContextRequirements

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 29 · prototype

```
bool UBTTask_RunStateTree::SetContextRequirements(UBehaviorTreeComponent & OwnerComp,FStateTreeExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0620.md#sym-619151)

<a id="sym-619259"></a>

## UBTTask_RunStateTree::CollectExternalData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 30 · prototype

```
bool UBTTask_RunStateTree::CollectExternalData(const FStateTreeExecutionContext & Context,const UStateTree * StateTree,TArrayView<const FStateTreeExternalDataDesc> ExternalDataDescs,TArrayView<FStateTreeDataView> OutDataViews)
```

[Разбор связанной реализации](symbols-0620.md#sym-619152)

<a id="sym-619260"></a>

## UBTTask_RunStateTree::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 32 · prototype

```
TSubclassOf<UStateTreeSchema> UBTTask_RunStateTree::GetSchema() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619153)

<a id="sym-619261"></a>

## UBTTask_RunStateTree::GetAssociatedAsset

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/BehaviorTree/Tasks/BTTask_RunStateTree.h, строка 35 · prototype

```
const UObject * UBTTask_RunStateTree::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619154)

<a id="sym-619262"></a>

## UStateTreeAIComponent::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeAIComponent.h, строка 21 · prototype

```
UE_API TSubclassOf<UStateTreeSchema> UStateTreeAIComponent::GetSchema() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619155)

Комментарий исходника

```
~ BEGIN IStateTreeSchemaProvider
```

<a id="sym-619263"></a>

## UStateTreeAIComponentSchema::UStateTreeAIComponentSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeAIComponentSchema.h, строка 22 · prototype

```
UE_API UStateTreeAIComponentSchema::UStateTreeAIComponentSchema(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0620.md#sym-619156)

<a id="sym-619264"></a>

## UStateTreeAIComponentSchema::PostLoad

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeAIComponentSchema.h, строка 24 · prototype

```
UE_API void UStateTreeAIComponentSchema::PostLoad()
```

[Разбор связанной реализации](symbols-0620.md#sym-619157)

<a id="sym-619265"></a>

## UStateTreeAIComponentSchema::IsStructAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeAIComponentSchema.h, строка 26 · prototype

```
UE_API bool UStateTreeAIComponentSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619158)

<a id="sym-619266"></a>

## UStateTreeAIComponentSchema::SetContextData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeAIComponentSchema.h, строка 28 · prototype

```
UE_API void UStateTreeAIComponentSchema::SetContextData(FContextDataSetter & ContextDataSetter,bool bLogErrors) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619159)

<a id="sym-619267"></a>

## UStateTreeAIComponentSchema::PostEditChangeChainProperty

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeAIComponentSchema.h, строка 31 · prototype

```
UE_API void UStateTreeAIComponentSchema::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0620.md#sym-619160)

<a id="sym-619268"></a>

## FStateTreeComponentExecutionExtension::ScheduleNextTick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 30 · prototype

```
void FStateTreeComponentExecutionExtension::ScheduleNextTick(const FContextParameters & Context,const FNextTickArguments & Args)
```

[Разбор связанной реализации](symbols-0620.md#sym-619161)

<a id="sym-619269"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 36 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FStateTreeRunStatusChanged,EStateTreeRunStatus,StateTreeRunStatus)
```

Явное объявление · строки 36–36

```
Объявляет многоадресный делегат. Аргументы объявления — (FStateTreeRunStatusChanged,EStateTreeRunStatus,StateTreeRunStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-619270"></a>

## UStateTreeComponent::UStateTreeComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 43 · prototype

```
UE_API UStateTreeComponent::UStateTreeComponent(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-0620.md#sym-619162)

<a id="sym-619271"></a>

## UStateTreeComponent::InitializeComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 46 · prototype

```
UE_API void UStateTreeComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-0620.md#sym-619163)

Комментарий исходника

```
~ BEGIN UActorComponent overrides
```

<a id="sym-619272"></a>

## UStateTreeComponent::UninitializeComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 47 · prototype

```
UE_API void UStateTreeComponent::UninitializeComponent()
```

[Разбор связанной реализации](symbols-0620.md#sym-619165)

<a id="sym-619273"></a>

## UStateTreeComponent::BeginPlay

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 48 · prototype

```
UE_API void UStateTreeComponent::BeginPlay()
```

[Разбор связанной реализации](symbols-0620.md#sym-619168)

<a id="sym-619274"></a>

## UStateTreeComponent::EndPlay

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 49 · prototype

```
UE_API void UStateTreeComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0620.md#sym-619169)

<a id="sym-619275"></a>

## UStateTreeComponent::TickComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 50 · prototype

```
UE_API void UStateTreeComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0620.md#sym-619170)

<a id="sym-619276"></a>

## UStateTreeComponent::StartLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 54 · prototype

```
UE_API void UStateTreeComponent::StartLogic()
```

[Разбор связанной реализации](symbols-0620.md#sym-619171)

Комментарий исходника

```
~ BEGIN UBrainComponent overrides
```

<a id="sym-619277"></a>

## UStateTreeComponent::RestartLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 55 · prototype

```
UE_API void UStateTreeComponent::RestartLogic()
```

[Разбор связанной реализации](symbols-0620.md#sym-619172)

<a id="sym-619278"></a>

## UStateTreeComponent::StopLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 56 · prototype

```
UE_API void UStateTreeComponent::StopLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-0620.md#sym-619174)

<a id="sym-619279"></a>

## UStateTreeComponent::Cleanup

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 57 · prototype

```
UE_API void UStateTreeComponent::Cleanup()
```

[Разбор связанной реализации](symbols-0620.md#sym-619176)

<a id="sym-619280"></a>

## UStateTreeComponent::PauseLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 58 · prototype

```
UE_API void UStateTreeComponent::PauseLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-0620.md#sym-619177)

<a id="sym-619281"></a>

## UStateTreeComponent::ResumeLogic

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 59 · prototype

```
UE_API EAILogicResuming::Type UStateTreeComponent::ResumeLogic(const FString & Reason)
```

[Разбор связанной реализации](symbols-0620.md#sym-619178)

<a id="sym-619282"></a>

## UStateTreeComponent::IsRunning

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 60 · prototype

```
UE_API bool UStateTreeComponent::IsRunning() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619182)

<a id="sym-619283"></a>

## UStateTreeComponent::IsPaused

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 61 · prototype

```
UE_API bool UStateTreeComponent::IsPaused() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619183)

<a id="sym-619284"></a>

## UStateTreeComponent::GetGameplayTasksComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 65 · prototype

```
UE_API UGameplayTasksComponent * UStateTreeComponent::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619184)

Комментарий исходника

```
~ BEGIN IGameplayTaskOwnerInterface
```

<a id="sym-619285"></a>

## UStateTreeComponent::GetGameplayTaskOwner

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 66 · prototype

```
UE_API AActor * UStateTreeComponent::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619185)

<a id="sym-619286"></a>

## UStateTreeComponent::GetGameplayTaskAvatar

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 67 · prototype

```
UE_API AActor * UStateTreeComponent::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619186)

<a id="sym-619287"></a>

## UStateTreeComponent::GetGameplayTaskDefaultPriority

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 68 · prototype

```
UE_API uint8 UStateTreeComponent::GetGameplayTaskDefaultPriority() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619187)

<a id="sym-619288"></a>

## UStateTreeComponent::OnGameplayTaskInitialized

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 69 · prototype

```
UE_API void UStateTreeComponent::OnGameplayTaskInitialized(UGameplayTask & Task)
```

[Разбор связанной реализации](symbols-0620.md#sym-619188)

<a id="sym-619289"></a>

## UStateTreeComponent::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 73 · prototype

```
UE_API TSubclassOf<UStateTreeSchema> UStateTreeComponent::GetSchema() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619189)

Комментарий исходника

```
~ BEGIN IStateTreeSchemaProvider
```

<a id="sym-619290"></a>

## UStateTreeComponent::SetStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 81 · prototype

```
UE_API void UStateTreeComponent::SetStateTree(UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0620.md#sym-619192)

Комментарий исходника

```
Sets a new state tree.
The state tree won't be set if the logic is running.
```

<a id="sym-619291"></a>

## UStateTreeComponent::SetStateTreeReference

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 88 · prototype

```
UE_API void UStateTreeComponent::SetStateTreeReference(FStateTreeReference StateTreeReference)
```

[Разбор связанной реализации](symbols-0620.md#sym-619193)

Комментарий исходника

```
Sets a new state tree reference.
The state tree reference won't be set if the logic is running.
```

<a id="sym-619292"></a>

## UStateTreeComponent::SetLinkedStateTreeOverrides

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 94 · prototype

```
UE_API void UStateTreeComponent::SetLinkedStateTreeOverrides(FStateTreeReferenceOverrides Overrides)
```

[Разбор связанной реализации](symbols-0620.md#sym-619194)

Комментарий исходника

```
Set the linked state tree overrides.
The overrides won't be set if they do not use the StateTreeComponentSchema schema.
```

<a id="sym-619293"></a>

## UStateTreeComponent::AddLinkedStateTreeOverrides

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 101 · prototype

```
UE_API void UStateTreeComponent::AddLinkedStateTreeOverrides(const FGameplayTag StateTag,FStateTreeReference StateTreeReference)
```

[Разбор связанной реализации](symbols-0620.md#sym-619195)

Комментарий исходника

```
Add a linked state tree override.
The override won't be set if it doesn't use the StateTreeComponentSchema schema.
```

<a id="sym-619294"></a>

## UStateTreeComponent::RemoveLinkedStateTreeOverrides

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 105 · prototype

```
UE_API void UStateTreeComponent::RemoveLinkedStateTreeOverrides(const FGameplayTag StateTag)
```

[Разбор связанной реализации](symbols-0620.md#sym-619196)

Комментарий исходника

```
Remove a linked state tree override.
```

<a id="sym-619295"></a>

## UStateTreeComponent::SetStartLogicAutomatically

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 113 · prototype

```
UE_API void UStateTreeComponent::SetStartLogicAutomatically(const bool bInStartLogicAutomatically)
```

[Разбор связанной реализации](symbols-0620.md#sym-619197)

Комментарий исходника

```
Sets whether the State Tree is started automatically on begin play.
This function sets the bStartLogicAutomatically property, and should be used mostly from constructions scripts.
If you wish to start the logic manually, call StartLogic().
```

<a id="sym-619296"></a>

## UStateTreeComponent::SendStateTreeEvent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 117 · prototype

```
UE_API void UStateTreeComponent::SendStateTreeEvent(const FStateTreeEvent & Event)
```

[Разбор связанной реализации](symbols-0620.md#sym-619198)

Комментарий исходника

```
Sends event to the running StateTree.
```

<a id="sym-619297"></a>

## UStateTreeComponent::SendStateTreeEvent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 120 · prototype

```
UE_API void UStateTreeComponent::SendStateTreeEvent(const FGameplayTag Tag,const FConstStructView Payload=FConstStructView (),const FName Origin=FName ())
```

[Разбор связанной реализации](symbols-0620.md#sym-619199)

Комментарий исходника

```
Sends event to the running StateTree.
```

<a id="sym-619298"></a>

## UStateTreeComponent::GetStateTreeRunStatus

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 124 · prototype

```
UE_API EStateTreeRunStatus UStateTreeComponent::GetStateTreeRunStatus() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619200)

Комментарий исходника

```
Returns the current run status of the StateTree.
```

<a id="sym-619299"></a>

## UStateTreeComponent::GetDebugInfoString

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 131 · prototype

```
UE_API FString UStateTreeComponent::GetDebugInfoString() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619201)

<a id="sym-619300"></a>

## UStateTreeComponent::GetActiveStateNames

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 138 · prototype

```
UE_API TArray<FName> UStateTreeComponent::GetActiveStateNames() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619202)

Комментарий исходника

```
@return the list of active states. 
If the StateTree has linked asset StateTree, then more than one state can have the same name.
Only used for debugging purposes.
```

<a id="sym-619301"></a>

## UStateTreeComponent::PostLoad

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 144 · prototype

```
UE_API void UStateTreeComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0620.md#sym-619164)

<a id="sym-619302"></a>

## UStateTreeComponent::ValidateStateTreeReference

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 151 · prototype

```
UE_API void UStateTreeComponent::ValidateStateTreeReference()
```

[Разбор связанной реализации](symbols-0620.md#sym-619190)

Комментарий исходника

```
Called during initialize, will validate the state tree reference and create a context from the state tree to check its validity
Override this function for custom state tree validation.
Note: Override without calling super if the state tree reference is dynamically set after initialization
```

<a id="sym-619303"></a>

## UStateTreeComponent::HasValidStateTreeReference

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 154 · prototype

```
UE_API TValueOrError<void,FString> UStateTreeComponent::HasValidStateTreeReference() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619191)

Комментарий исходника

```
@return a value if the state tree reference can be used by the component or the error why it's not a valid reference.
```

<a id="sym-619304"></a>

## UStateTreeComponent::SetContextRequirements

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 156 · prototype

```
UE_API bool UStateTreeComponent::SetContextRequirements(FStateTreeExecutionContext & Context,bool bLogErrors=false)
```

[Разбор связанной реализации](symbols-0620.md#sym-619167)

<a id="sym-619305"></a>

## UStateTreeComponent::CollectExternalData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 158 · prototype

```
UE_API bool UStateTreeComponent::CollectExternalData(const FStateTreeExecutionContext & Context,const UStateTree * StateTree,TArrayView<const FStateTreeExternalDataDesc> Descs,TArrayView<FStateTreeDataView> OutDataViews) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619166)

<a id="sym-619306"></a>

## UStateTreeComponent::StartTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 160 · prototype

```
UE_API void UStateTreeComponent::StartTree()
```

[Разбор связанной реализации](symbols-0620.md#sym-619173)

<a id="sym-619307"></a>

## UStateTreeComponent::ScheduleTickFrame

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 161 · prototype

```
UE_API void UStateTreeComponent::ScheduleTickFrame(const FStateTreeScheduledTick & NextTick)
```

[Разбор связанной реализации](symbols-0620.md#sym-619179)

<a id="sym-619308"></a>

## UStateTreeComponent::ConditionalEnableTick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 162 · prototype

```
UE_API void UStateTreeComponent::ConditionalEnableTick()
```

[Разбор связанной реализации](symbols-0620.md#sym-619180)

<a id="sym-619309"></a>

## UStateTreeComponent::DisableTick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponent.h, строка 163 · prototype

```
UE_API void UStateTreeComponent::DisableTick()
```

[Разбор связанной реализации](symbols-0620.md#sym-619181)

<a id="sym-619310"></a>

## UStateTreeComponentSchema::UStateTreeComponentSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 34 · prototype

```
UE_API UStateTreeComponentSchema::UStateTreeComponentSchema()
```

[Разбор связанной реализации](symbols-0620.md#sym-619203)

<a id="sym-619311"></a>

## UStateTreeComponentSchema::GetContextActorClass

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 36 · function

```
UClass * UStateTreeComponentSchema::GetContextActorClass() const
```

AST · строки 36–36

```
36 Возвращает ContextActorClass
```

<a id="sym-619312"></a>

## UStateTreeComponentSchema::SetContextRequirements

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 38 · prototype

```
UE_API bool UStateTreeComponentSchema::SetContextRequirements(UBrainComponent & BrainComponent,FStateTreeExecutionContext & Context,bool bLogErrors=false)
```

[Разбор связанной реализации](symbols-0620.md#sym-619216)

<a id="sym-619313"></a>

## UStateTreeComponentSchema::CollectExternalData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 39 · prototype

```
UE_API bool UStateTreeComponentSchema::CollectExternalData(const FStateTreeExecutionContext & Context,const UStateTree * StateTree,TArrayView<const FStateTreeExternalDataDesc> Descs,TArrayView<FStateTreeDataView> OutDataViews)
```

[Разбор связанной реализации](symbols-0620.md#sym-619217)

<a id="sym-619314"></a>

## UStateTreeComponentSchema::IsStructAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 42 · prototype

```
UE_API bool UStateTreeComponentSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619204)

<a id="sym-619315"></a>

## UStateTreeComponentSchema::IsClassAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 43 · prototype

```
UE_API bool UStateTreeComponentSchema::IsClassAllowed(const UClass * InScriptStruct) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619205)

<a id="sym-619316"></a>

## UStateTreeComponentSchema::IsExternalItemAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 44 · prototype

```
UE_API bool UStateTreeComponentSchema::IsExternalItemAllowed(const UStruct & InStruct) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619206)

<a id="sym-619317"></a>

## UStateTreeComponentSchema::IsScheduledTickAllowed

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 45 · prototype

```
UE_API bool UStateTreeComponentSchema::IsScheduledTickAllowed() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619207)

<a id="sym-619318"></a>

## UStateTreeComponentSchema::FContextDataSetter::FContextDataSetter

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 51 · prototype

```
UE_API UStateTreeComponentSchema::FContextDataSetter::FContextDataSetter(TNotNull<const UBrainComponent * > BrainComponent,FStateTreeExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0620.md#sym-619211)

<a id="sym-619319"></a>

## UStateTreeComponentSchema::FContextDataSetter::GetComponent

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 53 · function

```
TNotNull<const UBrainComponent * > UStateTreeComponentSchema::FContextDataSetter::GetComponent() const
```

AST · строки 53–56

```
55 Возвращает BrainComponent
```

<a id="sym-619320"></a>

## UStateTreeComponentSchema::FContextDataSetter::GetStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 57 · prototype

```
UE_API TNotNull<const UStateTree * > UStateTreeComponentSchema::FContextDataSetter::GetStateTree() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619213)

<a id="sym-619321"></a>

## UStateTreeComponentSchema::FContextDataSetter::GetSchema

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 58 · prototype

```
UE_API TNotNull<const UStateTreeComponentSchema * > UStateTreeComponentSchema::FContextDataSetter::GetSchema() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619214)

<a id="sym-619322"></a>

## UStateTreeComponentSchema::FContextDataSetter::SetContextDataByName

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 60 · prototype

```
UE_API bool UStateTreeComponentSchema::FContextDataSetter::SetContextDataByName(FName Name,FStateTreeDataView DataView)
```

[Разбор связанной реализации](symbols-0620.md#sym-619212)

<a id="sym-619323"></a>

## UStateTreeComponentSchema::SetContextData

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 66 · prototype

```
UE_API void UStateTreeComponentSchema::SetContextData(FContextDataSetter & ContextDataSetter,bool bLogErrors) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619215)

<a id="sym-619324"></a>

## UStateTreeComponentSchema::GetContextDataDescs

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 68 · prototype

```
UE_API TConstArrayView<FStateTreeExternalDataDesc> UStateTreeComponentSchema::GetContextDataDescs() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619208)

<a id="sym-619325"></a>

## UStateTreeComponentSchema::PostLoad

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 71 · prototype

```
UE_API void UStateTreeComponentSchema::PostLoad()
```

[Разбор связанной реализации](symbols-0620.md#sym-619209)

<a id="sym-619326"></a>

## UStateTreeComponentSchema::PostEditChangeChainProperty

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 74 · prototype

```
UE_API void UStateTreeComponentSchema::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0620.md#sym-619210)

<a id="sym-619327"></a>

## UStateTreeComponentSchema::GetContextActorDataDesc

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 77 · function

```
const FStateTreeExternalDataDesc & UStateTreeComponentSchema::GetContextActorDataDesc() const
```

Возвращает результат индексирования ContextDataDescs значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ContextDataDescs.

Границы Ctags · строки 77–77

```
77 Возвращает ContextDataDescs[0]
```

<a id="sym-619328"></a>

## UStateTreeComponentSchema::GetContextActorDataDesc

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Components/StateTreeComponentSchema.h, строка 78 · function

```
FStateTreeExternalDataDesc & UStateTreeComponentSchema::GetContextActorDataDesc()
```

Возвращает результат индексирования ContextDataDescs значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ContextDataDescs.

Границы Ctags · строки 78–78

```
78 Возвращает ContextDataDescs[0]
```

<a id="sym-619329"></a>

## UGameplayStateTreeBlueprintFunctionLibrary::RunStateTree

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/GameplayStateTreeBlueprintFunctionLibrary.h, строка 27 · prototype

```
UE_API bool UGameplayStateTreeBlueprintFunctionLibrary::RunStateTree(AActor * Actor,UStateTree * StateTreeAsset)
```

[Разбор связанной реализации](symbols-0620.md#sym-619218)

Комментарий исходника

```
Starts executing an instance of the provided state tree asset on the specified actor.
This will use the existing required component if present or add it if missing.
@param Actor The actor on which the StateTree must be executed.
@param StateTreeAsset The state tree asset to execute
@return Whether a state tree instance was successfully started
```

<a id="sym-619330"></a>

## IGameplayStateTreeModule::Get

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/GameplayStateTreeModule.h, строка 21 · prototype

```
IGameplayStateTreeModule & IGameplayStateTreeModule::Get()
```

[Разбор связанной реализации](symbols-0620.md#sym-619219)

Комментарий исходника

```
Singleton-like access to this module's interface.  This is just for convenience!
Beware of calling this during the shutdown phase, though.  Your module might have been unloaded already.

@return Returns singleton instance, loading the module on demand if needed
```

<a id="sym-619331"></a>

## IGameplayStateTreeModule::IsAvailable

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/GameplayStateTreeModule.h, строка 28 · prototype

```
bool IGameplayStateTreeModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0620.md#sym-619220)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-619332"></a>

## FStateTreeMoveToTask::GetInstanceDataType

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 94 · function

```
const UStruct * FStateTreeMoveToTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619333"></a>

## FStateTreeMoveToTask::FStateTreeMoveToTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 96 · prototype

```
UE_API FStateTreeMoveToTask::FStateTreeMoveToTask()
```

[Разбор связанной реализации](symbols-0620.md#sym-619226)

<a id="sym-619334"></a>

## FStateTreeMoveToTask::Link

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 97 · prototype

```
UE_API bool FStateTreeMoveToTask::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0620.md#sym-619227)

<a id="sym-619335"></a>

## FStateTreeMoveToTask::EnterState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 98 · prototype

```
UE_API EStateTreeRunStatus FStateTreeMoveToTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619228)

<a id="sym-619336"></a>

## FStateTreeMoveToTask::Tick

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 99 · prototype

```
UE_API EStateTreeRunStatus FStateTreeMoveToTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619229)

<a id="sym-619337"></a>

## FStateTreeMoveToTask::ExitState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 100 · prototype

```
UE_API void FStateTreeMoveToTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619230)

<a id="sym-619338"></a>

## FStateTreeMoveToTask::PrepareMoveToTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 102 · prototype

```
UE_API UAITask_MoveTo * FStateTreeMoveToTask::PrepareMoveToTask(FStateTreeExecutionContext & Context,AAIController & Controller,UAITask_MoveTo * ExistingTask,FAIMoveRequest & MoveRequest) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619231)

<a id="sym-619339"></a>

## FStateTreeMoveToTask::PerformMoveTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 103 · prototype

```
UE_API EStateTreeRunStatus FStateTreeMoveToTask::PerformMoveTask(FStateTreeExecutionContext & Context,AAIController & Controller) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619232)

<a id="sym-619340"></a>

## FStateTreeMoveToTask::Compile

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 106 · prototype

```
UE_API EDataValidationResult FStateTreeMoveToTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0620.md#sym-619234)

<a id="sym-619341"></a>

## FStateTreeMoveToTask::GetDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 108 · prototype

```
UE_API FText FStateTreeMoveToTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619235)

<a id="sym-619342"></a>

## FStateTreeMoveToTask::GetIconName

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 109 · function

```
FName FStateTreeMoveToTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Movement". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FName("StateTreeEditorStyle|Node.Movement")
```

<a id="sym-619343"></a>

## FStateTreeMoveToTask::GetIconColor

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeMoveToTask.h, строка 113 · function

```
FColor FStateTreeMoveToTask::GetIconColor() const
```

AST · строки 113–116

```
115 Возвращает UE::StateTree::Colors::Grey
```

<a id="sym-619344"></a>

## FStateTreeRunEnvQueryTask::FStateTreeRunEnvQueryTask

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 55 · prototype

```
UE_API FStateTreeRunEnvQueryTask::FStateTreeRunEnvQueryTask()
```

[Разбор связанной реализации](symbols-0620.md#sym-619236)

<a id="sym-619345"></a>

## FStateTreeRunEnvQueryTask::GetInstanceDataType

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 57 · function

```
const UStruct * FStateTreeRunEnvQueryTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-619346"></a>

## FStateTreeRunEnvQueryTask::EnterState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 59 · prototype

```
UE_API EStateTreeRunStatus FStateTreeRunEnvQueryTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619237)

<a id="sym-619347"></a>

## FStateTreeRunEnvQueryTask::ExitState

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 60 · prototype

```
UE_API void FStateTreeRunEnvQueryTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619239)

<a id="sym-619348"></a>

## FStateTreeRunEnvQueryTask::PostEditInstanceDataChangeChainProperty

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 63 · prototype

```
UE_API void FStateTreeRunEnvQueryTask::PostEditInstanceDataChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent,FStateTreeDataView InstanceDataView)
```

[Разбор связанной реализации](symbols-0620.md#sym-619240)

<a id="sym-619349"></a>

## FStateTreeRunEnvQueryTask::GetDescription

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 64 · prototype

```
UE_API FText FStateTreeRunEnvQueryTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619241)

<a id="sym-619350"></a>

## FStateTreeRunEnvQueryTask::GetIconName

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 65 · function

```
FName FStateTreeRunEnvQueryTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Find". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FName("StateTreeEditorStyle|Node.Find")
```

<a id="sym-619351"></a>

## FStateTreeRunEnvQueryTask::GetIconColor

Plugins/Runtime/GameplayStateTree/Source/GameplayStateTreeModule/Public/Tasks/StateTreeRunEnvQueryTask.h, строка 69 · function

```
FColor FStateTreeRunEnvQueryTask::GetIconColor() const
```

AST · строки 69–72

```
71 Возвращает UE::StateTree::Colors::Grey
```

<a id="sym-619352"></a>

## FEllipsoid::FEllipsoid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/Ellipsoid.cpp, строка 12 · function

```
FEllipsoid::FEllipsoid()
```

AST · строки 12–16

```
13 Инициализирует — : FEllipsoid(1.0, 1.0, 1.0)
14 Пустое тело функции.
```

<a id="sym-619353"></a>

## FEllipsoid::FEllipsoid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/Ellipsoid.cpp, строка 18 · function

```
FEllipsoid::FEllipsoid(double RadiusX,double RadiusY,double RadiusZ)
```

AST · строки 18–22

```
19 Инициализирует — : FEllipsoid(FVector(RadiusX, RadiusY, RadiusZ))
20 Пустое тело функции.
```

<a id="sym-619354"></a>

## FEllipsoid::FEllipsoid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/Ellipsoid.cpp, строка 24 · function

```
FEllipsoid::FEllipsoid(const FVector & InRadii)
```

AST · строки 24–32

```
25 Инициализирует — : Radii(InRadii) , RadiiSquared(InRadii.X * InRadii.X, InRadii.Y * InRadii.Y, InRadii.Z * InRadii.Z)
28 Вызывает check(InRadii.X != 0 && InRadii.Y != 0 && InRadii.Z != 0)
30 Записывает в OneOverRadii значение FVector(1.0 / InRadii.X, 1.0 / InRadii.Y, 1.0 / InRadii.Z)
31 Записывает в OneOverRadiiSquared значение FVector(1.0 / (InRadii.X * InRadii.X), 1.0 / (InRadii.Y * InRadii.Y), 1.0 / (InRadii.Z * InRadii.Z))
```

<a id="sym-619355"></a>

## FEllipsoid::GetMaximumRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/Ellipsoid.cpp, строка 34 · function

```
double FEllipsoid::GetMaximumRadius()
```

Возвращает результат FMathd::Max3 с аргументами Radii.X,Radii.Y, Radii.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FMathd::Max3(Radii.X,Radii.Y, Radii.Z)
```

<a id="sym-619356"></a>

## FEllipsoid::GetMinimumRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/Ellipsoid.cpp, строка 39 · function

```
double FEllipsoid::GetMinimumRadius()
```

Возвращает результат FMathd::Min3 с аргументами Radii.X, Radii.Y, Radii.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FMathd::Min3(Radii.X, Radii.Y, Radii.Z)
```

<a id="sym-619357"></a>

## FEllipsoid::GeodeticSurfaceNormal

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/Ellipsoid.cpp, строка 44 · function

```
FVector FEllipsoid::GeodeticSurfaceNormal(const FVector & ECEFLocation) const
```

AST · строки 44–49

```
46 Объявляет — FVector Normal( ECEFLocation.X * OneOverRadiiSquared.X, ECEFLocation.Y * OneOverRadiiSquared.Y, ECEFLocation.Z * OneOverRadiiSquared.Z);
47 Вызывает Normal.Normalize(GEOREF_DOUBLE_SMALL_NUMBER)
48 Возвращает Normal
```

<a id="sym-619358"></a>

## FEllipsoid::GeodeticSurfaceNormal

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/Ellipsoid.cpp, строка 51 · function

```
FVector FEllipsoid::GeodeticSurfaceNormal(const FGeographicCoordinates & GeographicCoordinates) const
```

AST · строки 51–60

```
53 Объявляет — double LongitudeRad = FMathd::DegToRad * GeographicCoordinates.Longitude ;
54 Объявляет — double LatitudeRad = FMathd::DegToRad * GeographicCoordinates.Latitude;
55 Объявляет — double cosLatitude = FMathd::Cos(LatitudeRad);
57 Объявляет — FVector Normal(cosLatitude * FMathd::Cos(LongitudeRad), cosLatitude * FMathd::Sin(LongitudeRad), FMathd::Sin(LatitudeRad));
58 Вызывает Normal.Normalize(GEOREF_DOUBLE_SMALL_NUMBER)
59 Возвращает Normal
```

<a id="sym-619359"></a>

## UGeoReferencingBFL::ToFullText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingBFL.cpp, строка 6 · function

```
FText UGeoReferencingBFL::ToFullText(FVector & CartesianCoordinates,int32 IntegralDigits)
```

AST · строки 6–18

```
8 Объявляет — FNumberFormattingOptions NumberFormatOptions = FNumberFormattingOptions::DefaultNoGrouping();
9 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigits
10 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigits
12 Объявляет — FFormatNamedArguments Args;
13 Вызывает Args.Add(TEXT("X"), FText::AsNumber(CartesianCoordinates.X, &NumberFormatOptions))
14 Вызывает Args.Add(TEXT("Y"), FText::AsNumber(CartesianCoordinates.Y, &NumberFormatOptions))
15 Вызывает Args.Add(TEXT("Z"), FText::AsNumber(CartesianCoordinates.Z, &NumberFormatOptions))
17 Возвращает FText::Format(NSLOCTEXT("GeoReferencing", "CartesianCoordinatesFull", "Easting={X} Northing={Y} Up={Z}"), Args)
```

<a id="sym-619360"></a>

## UGeoReferencingBFL::ToCompactText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingBFL.cpp, строка 20 · function

```
FText UGeoReferencingBFL::ToCompactText(FVector & CartesianCoordinates,int32 IntegralDigits)
```

AST · строки 20–32

```
22 Объявляет — FNumberFormattingOptions NumberFormatOptions = FNumberFormattingOptions::DefaultNoGrouping();
23 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigits
24 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigits
26 Объявляет — FFormatNamedArguments Args;
27 Вызывает Args.Add(TEXT("X"), FText::AsNumber(CartesianCoordinates.X, &NumberFormatOptions))
28 Вызывает Args.Add(TEXT("Y"), FText::AsNumber(CartesianCoordinates.Y, &NumberFormatOptions))
29 Вызывает Args.Add(TEXT("Z"), FText::AsNumber(CartesianCoordinates.Z, &NumberFormatOptions))
31 Возвращает FText::Format(NSLOCTEXT("GeoReferencing", "CartesianCoordinatesCompact", "({X}, {Y}, {Z}m )"), Args)
```

<a id="sym-619361"></a>

## UGeoReferencingBFL::ToSeparateTexts

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingBFL.cpp, строка 34 · function

```
void UGeoReferencingBFL::ToSeparateTexts(FVector & CartesianCoordinates,FText & OutX,FText & OutY,FText & OutZ,int32 IntegralDigits)
```

AST · строки 34–43

```
36 Объявляет — FNumberFormattingOptions NumberFormatOptions = FNumberFormattingOptions::DefaultNoGrouping();
37 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigits
38 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigits
40 Записывает в OutX значение FText::AsNumber(CartesianCoordinates.X, &NumberFormatOptions)
41 Записывает в OutY значение FText::AsNumber(CartesianCoordinates.Y, &NumberFormatOptions)
42 Записывает в OutZ значение FText::AsNumber(CartesianCoordinates.Z, &NumberFormatOptions)
```

<a id="sym-619362"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingModule.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogGeoReferencing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-619363"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingModule.cpp, строка 9 · function

```
IMPLEMENT_MODULE(FGeoReferencingModule,GeoReferencing)
```

Границы Ctags · строки 9–18

```
14 Если (FDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms(GMaxRHIShaderPlatform))
16   Вызывает UE_LOGF(LogGeoReferencing, Display, "The engine is currently using Compressed Rotation Transforms. You may encounter accuracy issues with large neshes. We recommend setting all bSupportsSceneDataCompressedTransforms to false in the Engine/Config/[platform]/DataDrivenPlatformInfo.ini file")
```

<a id="sym-619364"></a>

## AGeoReferencingSystem::AGeoReferencingSystem

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 40 · function

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END AGeoReferencingSystem::AGeoReferencingSystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–69

```
41 Инициализирует — : Super(ObjectInitializer)
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Если (!IsRunningCommandlet())
47     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> GeoReferencingTextureObject; FName ID_GeoReferencing; FText NAME_GeoReferencing; FConstructorStatics() : GeoReferencingTextureObject(TEXT("/GeoReferencing/UI/Icons/S_GeoReferencing")) , ID_GeoReferencing(TEXT("GeoReferencing")) , NAME_GeoReferencing(NSLOCTEXT("SpriteCategory", "GeoReferencing", "GeoReferencing")) { } }
59     Объявляет — static FConstructorStatics ConstructorStatics;
61     Если (GetSpriteComponent())
63       Записывает в GetSpriteComponent()->Sprite значение ConstructorStatics.GeoReferencingTextureObject.Get()
64       Записывает в GetSpriteComponent()->SpriteInfo.Category значение ConstructorStatics.ID_GeoReferencing
65       Записывает в GetSpriteComponent()->SpriteInfo.DisplayName значение ConstructorStatics.NAME_GeoReferencing
```

<a id="sym-619365"></a>

## AGeoReferencingSystem::AGeoReferencingSystem::FConstructorStatics::FConstructorStatics

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 52 · function

```
AGeoReferencingSystem::AGeoReferencingSystem::FConstructorStatics::FConstructorStatics()
```

AST · строки 52–57

```
53 Инициализирует — : GeoReferencingTextureObject(TEXT("/GeoReferencing/UI/Icons/S_GeoReferencing")) , ID_GeoReferencing(TEXT("GeoReferencing")) , NAME_GeoReferencing(NSLOCTEXT("SpriteCategory", "GeoReferencing", "GeoReferencing"))
56 Пустое тело функции.
```

<a id="sym-619366"></a>

## AGeoReferencingSystem::GetGeoReferencingSystem

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 72 · function

```
AGeoReferencingSystem * AGeoReferencingSystem::GetGeoReferencingSystem(UObject * WorldContextObject)
```

AST · строки 72–96

```
74 Объявляет — AGeoReferencingSystem* Actor = nullptr;
76 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
78   Объявляет — TArray<AActor*> Actors;
79   Вызывает UGameplayStatics::GetAllActorsOfClass(World, AGeoReferencingSystem::StaticClass(), Actors)
80   Объявляет — int NbActors = Actors.Num();
81   Если (NbActors == 0)
83     Вызывает UE_LOGF(LogGeoReferencing, Error, "GeoReferencingSystem actor not found. Please add one to your world to configure your geo referencing system.")
85   Иначе
85     Если (NbActors > 1)
87       Вызывает UE_LOGF(LogGeoReferencing, Error, "Multiple GeoReferencingSystem actors found. Only one actor should be used to configure your geo referencing system")
89     Иначе
91       Записывает в Actor значение Cast<AGeoReferencingSystem>(Actors[0])
95 Возвращает Actor
```

<a id="sym-619367"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::FGeoReferencingSystemInternals

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 101 · function

```
AGeoReferencingSystem::FGeoReferencingSystemInternals::FGeoReferencingSystemInternals()
```

AST · строки 101–107

```
102 Инициализирует — : ProjContext(nullptr) , ProjProjectedToGeographic(nullptr) , ProjProjectedToECEF(nullptr) , ProjGeographicToECEF(nullptr)
106 Пустое тело функции.
```

<a id="sym-619368"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::InitPROJLibrary

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 110 · prototype

```
void AGeoReferencingSystem::FGeoReferencingSystemInternals::InitPROJLibrary()
```

[Разбор связанной реализации](symbols-0620.md#sym-619407)

Комментарий исходника

```
Private PROJ Utilities
```

<a id="sym-619369"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::DeInitPROJLibrary

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 111 · prototype

```
void AGeoReferencingSystem::FGeoReferencingSystemInternals::DeInitPROJLibrary()
```

[Разбор связанной реализации](symbols-0620.md#sym-619408)

<a id="sym-619370"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::GetPROJProjection

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 112 · prototype

```
PJ * AGeoReferencingSystem::FGeoReferencingSystemInternals::GetPROJProjection(FString SourceCRS,FString DestinationCRS)
```

[Разбор связанной реализации](symbols-0620.md#sym-619409)

<a id="sym-619371"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::GetEllipsoid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 113 · prototype

```
bool AGeoReferencingSystem::FGeoReferencingSystemInternals::GetEllipsoid(FString CRSString,FEllipsoid & Ellipsoid)
```

[Разбор связанной реализации](symbols-0620.md#sym-619404)

<a id="sym-619372"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::GetWorldFrameToECEFFrame

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 115 · prototype

```
FMatrix AGeoReferencingSystem::FGeoReferencingSystemInternals::GetWorldFrameToECEFFrame(const FEllipsoid & Ellipsoid,const FVector & ECEFLocation)
```

[Разбор связанной реализации](symbols-0620.md#sym-619410)

<a id="sym-619373"></a>

## AGeoReferencingSystem::PostLoad

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 138 · function

```
void AGeoReferencingSystem::PostLoad()
```

AST · строки 138–143

```
140 Вызывает Super::PostLoad()
142 Вызывает Initialize()
```

<a id="sym-619374"></a>

## AGeoReferencingSystem::PostActorCreated

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 145 · function

```
void AGeoReferencingSystem::PostActorCreated()
```

AST · строки 145–150

```
147 Вызывает Super::PostActorCreated()
149 Вызывает Initialize()
```

<a id="sym-619375"></a>

## AGeoReferencingSystem::Initialize

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 152 · function

```
void AGeoReferencingSystem::Initialize()
```

AST · строки 152–175

```
154 Если (GetWorld() && GetWorld()->GetWorldSettings()->bEnableWorldBoundsChecks)
156   Вызывает UE_LOGF(LogGeoReferencing, Display, "Enable World Bounds Checks is enabled in your World Settings. You might consider disabling it when working with large terrains, otherwise your pawns won't be able to go too far from the Origin")
160 Записывает в Impl значение MakePimpl<FGeoReferencingSystemInternals>()
162 Вызывает Impl->InitPROJLibrary()
165 Записывает в Impl->WorldFrameToUEFrame значение FMatrix( FVector(1.0, 0.0, 0.0), // Easting (X) is UE World X FVector(0.0, -1.0, 0.0), // Northing (Y) is UE World -Y because of left-handed convention FVector(0.0, 0.0, 1.0), // Up (Z) is UE World Z FVector(0.0, 0.0, 0.0))
172 Записывает в Impl->UEFrameToWorldFrame значение Impl->WorldFrameToUEFrame.Inverse()
174 Вызывает ApplySettings()
```

<a id="sym-619376"></a>

## AGeoReferencingSystem::BeginDestroy

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 177 · function

```
void AGeoReferencingSystem::BeginDestroy()
```

AST · строки 177–185

```
179 Вызывает Super::BeginDestroy()
181 Если (Impl)
183   Вызывает Impl->DeInitPROJLibrary()
```

<a id="sym-619377"></a>

## AGeoReferencingSystem::EngineToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 187 · function

```
void AGeoReferencingSystem::EngineToProjected(const FVector & EngineCoordinates,FVector & ProjectedCoordinates)
```

AST · строки 187–212

```
189 Выбор ветви — switch (PlanetShape)
191   Ветка EPlanetShape::RoundPlanet
194     Объявляет — FVector ECEFCoordinates;
195     Вызывает EngineToECEF(EngineCoordinates, ECEFCoordinates)
196     Вызывает ECEFToProjected(ECEFCoordinates, ProjectedCoordinates)
198     Выходит из ближайшего цикла или switch — break;
200   Ветка EPlanetShape::FlatPlanet
201   Ветка default
205     Объявляет — FVector UEWorldCoordinates = EngineCoordinates * FVector(0.01, -0.01, 0.01);
208     Записывает в ProjectedCoordinates значение UEWorldCoordinates + Impl->WorldOriginLocationProjected
210     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619378"></a>

## AGeoReferencingSystem::ProjectedToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 214 · function

```
void AGeoReferencingSystem::ProjectedToEngine(const FVector & ProjectedCoordinates,FVector & EngineCoordinates)
```

AST · строки 214–239

```
216 Выбор ветви — switch (PlanetShape)
218   Ветка EPlanetShape::RoundPlanet
221     Объявляет — FVector ECEFCoordinates;
222     Вызывает ProjectedToECEF(ProjectedCoordinates, ECEFCoordinates)
223     Вызывает ECEFToEngine(ECEFCoordinates, EngineCoordinates)
225     Выходит из ближайшего цикла или switch — break;
227   Ветка EPlanetShape::FlatPlanet
228   Ветка default
232     Объявляет — FVector UEWorldCoordinates = (ProjectedCoordinates - Impl->WorldOriginLocationProjected);
235     Записывает в EngineCoordinates значение UEWorldCoordinates * FVector(100.0, -100.0, 100.0)
237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619379"></a>

## AGeoReferencingSystem::EngineToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 241 · function

```
void AGeoReferencingSystem::EngineToECEF(const FVector & EngineCoordinates,FVector & ECEFCoordinates)
```

AST · строки 241–272

```
243 Выбор ветви — switch (PlanetShape)
245   Ветка EPlanetShape::RoundPlanet
248     Объявляет — FVector UEWorldCoordinates = EngineCoordinates * FVector(0.01, -0.01, 0.01);
250     Если (bOriginAtPlanetCenter)
253       Записывает в ECEFCoordinates значение UEWorldCoordinates
255     Иначе
257       Записывает в ECEFCoordinates значение Impl->WorldFrameToECEFFrame.TransformPosition(UEWorldCoordinates)
260     Выходит из ближайшего цикла или switch — break;
262   Ветка EPlanetShape::FlatPlanet
263   Ветка default
266     Объявляет — FVector ProjectedCoordinates;
267     Вызывает EngineToProjected(EngineCoordinates, ProjectedCoordinates)
268     Вызывает ProjectedToECEF(ProjectedCoordinates, ECEFCoordinates)
270     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619380"></a>

## AGeoReferencingSystem::ECEFToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 274 · function

```
void AGeoReferencingSystem::ECEFToEngine(const FVector & ECEFCoordinates,FVector & EngineCoordinates)
```

AST · строки 274–306

```
276 Выбор ветви — switch (PlanetShape)
278   Ветка EPlanetShape::RoundPlanet
280     Объявляет — FVector UEWorldCoordinates;
281     Если (bOriginAtPlanetCenter)
284       Записывает в UEWorldCoordinates значение ECEFCoordinates
286     Иначе
288       Записывает в UEWorldCoordinates значение Impl->ECEFFrameToWorldFrame.TransformPosition(ECEFCoordinates)
292     Записывает в EngineCoordinates значение UEWorldCoordinates * FVector(100.0, -100.0, 100.0)
294     Выходит из ближайшего цикла или switch — break;
296   Ветка EPlanetShape::FlatPlanet
297   Ветка default
300     Объявляет — FVector ProjectedCoordinates;
301     Вызывает ECEFToProjected(ECEFCoordinates, ProjectedCoordinates)
302     Вызывает ProjectedToEngine(ProjectedCoordinates, EngineCoordinates)
304     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619381"></a>

## AGeoReferencingSystem::EngineToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 309 · function

```
void AGeoReferencingSystem::EngineToGeographic(const FVector & EngineCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

AST · строки 309–331

```
311 Выбор ветви — switch (PlanetShape)
313   Ветка EPlanetShape::RoundPlanet
315     Объявляет — FVector ECEFCoordinates;
316     Вызывает EngineToECEF(EngineCoordinates, ECEFCoordinates)
317     Вызывает ECEFToGeographic(ECEFCoordinates, GeographicCoordinates)
319     Выходит из ближайшего цикла или switch — break;
321   Ветка EPlanetShape::FlatPlanet
322   Ветка default
324     Объявляет — FVector ProjectedCoordinates;
325     Вызывает EngineToProjected(EngineCoordinates, ProjectedCoordinates)
326     Вызывает ProjectedToGeographic(ProjectedCoordinates, GeographicCoordinates)
329     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619382"></a>

## AGeoReferencingSystem::GeographicToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 333 · function

```
void AGeoReferencingSystem::GeographicToEngine(const FGeographicCoordinates & GeographicCoordinates,FVector & EngineCoordinates)
```

AST · строки 333–354

```
335 Выбор ветви — switch (PlanetShape)
337   Ветка EPlanetShape::RoundPlanet
339     Объявляет — FVector ECEFCoordinates;
340     Вызывает GeographicToECEF(GeographicCoordinates, ECEFCoordinates)
341     Вызывает ECEFToEngine(ECEFCoordinates, EngineCoordinates)
343     Выходит из ближайшего цикла или switch — break;
345   Ветка EPlanetShape::FlatPlanet
346   Ветка default
348     Объявляет — FVector ProjectedCoordinates;
349     Вызывает GeographicToProjected(GeographicCoordinates,ProjectedCoordinates)
350     Вызывает ProjectedToEngine(ProjectedCoordinates, EngineCoordinates)
352     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619383"></a>

## AGeoReferencingSystem::ProjectedToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 357 · function

```
void AGeoReferencingSystem::ProjectedToGeographic(const FVector & ProjectedCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

AST · строки 357–366

```
359 Объявляет — PJ_COORD input, output;
360 Записывает в input значение proj_coord(ProjectedCoordinates.X, ProjectedCoordinates.Y, ProjectedCoordinates.Z, 0)
362 Записывает в output значение proj_trans(Impl->ProjProjectedToGeographic, PJ_FWD, input)
363 Записывает в GeographicCoordinates.Latitude значение output.lpz.phi
364 Записывает в GeographicCoordinates.Longitude значение output.lpz.lam
365 Записывает в GeographicCoordinates.Altitude значение output.lpz.z
```

<a id="sym-619384"></a>

## AGeoReferencingSystem::GeographicToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 368 · function

```
void AGeoReferencingSystem::GeographicToProjected(const FGeographicCoordinates & GeographicCoordinates,FVector & ProjectedCoordinates)
```

AST · строки 368–377

```
370 Объявляет — PJ_COORD input, output;
371 Записывает в input значение proj_coord(GeographicCoordinates.Longitude, GeographicCoordinates.Latitude, GeographicCoordinates.Altitude, 0)
373 Записывает в output значение proj_trans(Impl->ProjProjectedToGeographic, PJ_INV, input)
374 Записывает в ProjectedCoordinates.X значение output.xyz.x
375 Записывает в ProjectedCoordinates.Y значение output.xyz.y
376 Записывает в ProjectedCoordinates.Z значение output.xyz.z
```

<a id="sym-619385"></a>

## AGeoReferencingSystem::ProjectedToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 379 · function

```
void AGeoReferencingSystem::ProjectedToECEF(const FVector & ProjectedCoordinates,FVector & ECEFCoordinates)
```

AST · строки 379–388

```
381 Объявляет — PJ_COORD input, output;
382 Записывает в input значение proj_coord(ProjectedCoordinates.X, ProjectedCoordinates.Y, ProjectedCoordinates.Z, 0)
384 Записывает в output значение proj_trans(Impl->ProjProjectedToECEF, PJ_FWD, input)
385 Записывает в ECEFCoordinates.X значение output.xyz.x
386 Записывает в ECEFCoordinates.Y значение output.xyz.y
387 Записывает в ECEFCoordinates.Z значение output.xyz.z
```

<a id="sym-619386"></a>

## AGeoReferencingSystem::ECEFToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 390 · function

```
void AGeoReferencingSystem::ECEFToProjected(const FVector & ECEFCoordinates,FVector & ProjectedCoordinates)
```

AST · строки 390–399

```
392 Объявляет — PJ_COORD input, output;
393 Записывает в input значение proj_coord(ECEFCoordinates.X, ECEFCoordinates.Y, ECEFCoordinates.Z, 0)
395 Записывает в output значение proj_trans(Impl->ProjProjectedToECEF, PJ_INV, input)
396 Записывает в ProjectedCoordinates.X значение output.xyz.x
397 Записывает в ProjectedCoordinates.Y значение output.xyz.y
398 Записывает в ProjectedCoordinates.Z значение output.xyz.z
```

<a id="sym-619387"></a>

## AGeoReferencingSystem::GeographicToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 401 · function

```
void AGeoReferencingSystem::GeographicToECEF(const FGeographicCoordinates & GeographicCoordinates,FVector & ECEFCoordinates)
```

AST · строки 401–410

```
403 Объявляет — PJ_COORD input, output;
404 Записывает в input значение proj_coord(GeographicCoordinates.Longitude, GeographicCoordinates.Latitude, GeographicCoordinates.Altitude, 0)
406 Записывает в output значение proj_trans(Impl->ProjGeographicToECEF, PJ_FWD, input)
407 Записывает в ECEFCoordinates.X значение output.xyz.x
408 Записывает в ECEFCoordinates.Y значение output.xyz.y
409 Записывает в ECEFCoordinates.Z значение output.xyz.z
```

<a id="sym-619388"></a>

## AGeoReferencingSystem::ECEFToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 412 · function

```
void AGeoReferencingSystem::ECEFToGeographic(const FVector & ECEFCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

AST · строки 412–421

```
414 Объявляет — PJ_COORD input, output;
415 Записывает в input значение proj_coord(ECEFCoordinates.X, ECEFCoordinates.Y, ECEFCoordinates.Z, 0)
417 Записывает в output значение proj_trans(Impl->ProjGeographicToECEF, PJ_INV, input)
418 Записывает в GeographicCoordinates.Latitude значение output.lpz.phi
419 Записывает в GeographicCoordinates.Longitude значение output.lpz.lam
420 Записывает в GeographicCoordinates.Altitude значение output.lpz.z
```

<a id="sym-619389"></a>

## AGeoReferencingSystem::GetENUVectorsAtEngineLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 425 · function

```
void AGeoReferencingSystem::GetENUVectorsAtEngineLocation(const FVector & EngineCoordinates,FVector & East,FVector & North,FVector & Up)
```

AST · строки 425–430

```
427 Объявляет — FVector ECEFLocation;
428 Вызывает EngineToECEF(EngineCoordinates, ECEFLocation)
429 Вызывает GetENUVectorsAtECEFLocation(ECEFLocation, East, North, Up)
```

<a id="sym-619390"></a>

## AGeoReferencingSystem::GetENUVectorsAtProjectedLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 432 · function

```
void AGeoReferencingSystem::GetENUVectorsAtProjectedLocation(const FVector & ProjectedCoordinates,FVector & East,FVector & North,FVector & Up)
```

AST · строки 432–437

```
434 Объявляет — FVector ECEFLocation;
435 Вызывает ProjectedToECEF(ProjectedCoordinates, ECEFLocation)
436 Вызывает GetENUVectorsAtECEFLocation(ECEFLocation, East, North, Up)
```

<a id="sym-619391"></a>

## AGeoReferencingSystem::GetENUVectorsAtGeographicLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 439 · function

```
void AGeoReferencingSystem::GetENUVectorsAtGeographicLocation(const FGeographicCoordinates & GeographicCoordinates,FVector & East,FVector & North,FVector & Up)
```

AST · строки 439–444

```
441 Объявляет — FVector ECEFLocation;
442 Вызывает GeographicToECEF(GeographicCoordinates, ECEFLocation)
443 Вызывает GetENUVectorsAtECEFLocation(ECEFLocation, East, North, Up)
```

<a id="sym-619392"></a>

## AGeoReferencingSystem::GetENUVectorsAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 446 · function

```
void AGeoReferencingSystem::GetENUVectorsAtECEFLocation(const FVector & ECEFCoordinates,FVector & East,FVector & North,FVector & Up)
```

AST · строки 446–489

```
449 Объявляет — FEllipsoid& Ellipsoid = Impl->GeographicEllipsoid;
451 Если (bOriginLocationInProjectedCRS)
453   Записывает в Ellipsoid значение Impl->ProjectedEllipsoid
455 Объявляет — FMatrix WorldFrameToECEFFrameAtLocation;
456 Записывает в WorldFrameToECEFFrameAtLocation значение Impl->GetWorldFrameToECEFFrame(Ellipsoid, ECEFCoordinates)
458 Выбор ветви — switch (PlanetShape)
460   Ветка EPlanetShape::RoundPlanet
462     Объявляет — FMatrix UEtoECEF = WorldFrameToECEFFrameAtLocation * Impl->ECEFFrameToWorldFrame * Impl->UEFrameToWorldFrame;
463     Вызывает UEtoECEF.GetUnitAxes(East, North, Up)
465     Выходит из ближайшего цикла или switch — break;
467   Ветка EPlanetShape::FlatPlanet
468   Ветка default
470     Объявляет — FVector EasternPoint = ECEFCoordinates + WorldFrameToECEFFrameAtLocation.TransformVector(FVector(1.0, 0.0, 0.0));
471     Объявляет — FVector NorthernPoint = ECEFCoordinates + WorldFrameToECEFFrameAtLocation.TransformVector(FVector(0.0, 1.0, 0.0));
473     Объявляет — FVector ProjectedOrigin, ProjectedEastern, ProjectedNorthern;
474     Вызывает ECEFToProjected(ECEFCoordinates, ProjectedOrigin)
475     Вызывает ECEFToProjected(EasternPoint, ProjectedEastern)
476     Вызывает ECEFToProjected(NorthernPoint, ProjectedNorthern)
478     Объявляет — FVector EastDirection(ProjectedEastern.X - ProjectedOrigin.X, ProjectedEastern.Y - ProjectedOrigin.Y, ProjectedEastern.Z - ProjectedOrigin.Z);
479     Объявляет — FVector NorthDirection(ProjectedNorthern.X - ProjectedOrigin.X, ProjectedNorthern.Y - ProjectedOrigin.Y, ProjectedNorthern.Z - ProjectedOrigin.Z);
481     Вызывает EastDirection.Normalize(GEOREF_DOUBLE_SMALL_NUMBER)
482     Вызывает NorthDirection.Normalize(GEOREF_DOUBLE_SMALL_NUMBER)
484     Записывает в East значение FVector(EastDirection.X, -EastDirection.Y, EastDirection.Z)
485     Записывает в North значение FVector(NorthDirection.X, -NorthDirection.Y, NorthDirection.Z)
486     Записывает в Up значение FVector::CrossProduct(North, East)
487     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619393"></a>

## AGeoReferencingSystem::GetECEFENUVectorsAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 491 · function

```
void AGeoReferencingSystem::GetECEFENUVectorsAtECEFLocation(const FVector & ECEFCoordinates,FVector & ECEFEast,FVector & ECEFNorth,FVector & ECEFUp)
```

AST · строки 491–504

```
494 Объявляет — FEllipsoid& Ellipsoid = Impl->GeographicEllipsoid;
496 Если (bOriginLocationInProjectedCRS)
498   Записывает в Ellipsoid значение Impl->ProjectedEllipsoid
501 Объявляет — FMatrix WorldFrameToECEFFrameAtLocation;
502 Записывает в WorldFrameToECEFFrameAtLocation значение Impl->GetWorldFrameToECEFFrame(Ellipsoid, ECEFCoordinates)
503 Вызывает WorldFrameToECEFFrameAtLocation.GetUnitAxes(ECEFEast, ECEFNorth, ECEFUp)
```

<a id="sym-619394"></a>

## AGeoReferencingSystem::GetTangentTransformAtEngineLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 506 · function

```
FTransform AGeoReferencingSystem::GetTangentTransformAtEngineLocation(const FVector & EngineCoordinates)
```

AST · строки 506–511

```
508 Объявляет — FVector ECEFLocation;
509 Вызывает EngineToECEF(EngineCoordinates, ECEFLocation)
510 Возвращает GetTangentTransformAtECEFLocation(ECEFLocation)
```

<a id="sym-619395"></a>

## AGeoReferencingSystem::GetTangentTransformAtProjectedLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 513 · function

```
FTransform AGeoReferencingSystem::GetTangentTransformAtProjectedLocation(const FVector & ProjectedCoordinates)
```

AST · строки 513–518

```
515 Объявляет — FVector ECEFLocation;
516 Вызывает ProjectedToECEF(ProjectedCoordinates, ECEFLocation)
517 Возвращает GetTangentTransformAtECEFLocation(ECEFLocation)
```

<a id="sym-619396"></a>

## AGeoReferencingSystem::GetTangentTransformAtGeographicLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 520 · function

```
FTransform AGeoReferencingSystem::GetTangentTransformAtGeographicLocation(const FGeographicCoordinates & GeographicCoordinates)
```

AST · строки 520–525

```
522 Объявляет — FVector ECEFLocation;
523 Вызывает GeographicToECEF(GeographicCoordinates, ECEFLocation)
524 Возвращает GetTangentTransformAtECEFLocation(ECEFLocation)
```

<a id="sym-619397"></a>

## AGeoReferencingSystem::GetTangentTransformAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 527 · function

```
FTransform AGeoReferencingSystem::GetTangentTransformAtECEFLocation(const FVector & ECEFCoordinates)
```

AST · строки 527–555

```
529 Если (PlanetShape == EPlanetShape::RoundPlanet)
532   Объявляет — FEllipsoid& Ellipsoid = Impl->GeographicEllipsoid;
533   Если (bOriginLocationInProjectedCRS)
535     Записывает в Ellipsoid значение Impl->ProjectedEllipsoid
537   Объявляет — FMatrix WorldFrameToECEFFrameAtLocation = Impl->GetWorldFrameToECEFFrame(Ellipsoid, ECEFCoordinates);
540   Объявляет — FMatrix UEtoECEF = Impl->UEFrameToWorldFrame * WorldFrameToECEFFrameAtLocation * Impl->ECEFFrameToWorldFrame * Impl->WorldFrameToUEFrame;
541   Объявляет — FVector UEOrigin;
542   Вызывает ECEFToEngine(ECEFCoordinates, UEOrigin)
543   Вызывает UEtoECEF.SetOrigin(UEOrigin)
545   Возвращает FTransform(UEtoECEF)
547 Иначе
549   Объявляет — FVector East, North, Up, UEOrigin;
550   Вызывает GetENUVectorsAtECEFLocation(ECEFCoordinates, East, North, Up)
551   Вызывает ECEFToEngine(ECEFCoordinates, UEOrigin)
552   Объявляет — FMatrix TransformMatrix(East, North, Up, UEOrigin);
553   Возвращает FTransform(TransformMatrix)
```

<a id="sym-619398"></a>

## AGeoReferencingSystem::GetPlanetCenterTransform

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 557 · function

```
FTransform AGeoReferencingSystem::GetPlanetCenterTransform()
```

AST · строки 557–583

```
560 Если (PlanetShape == EPlanetShape::RoundPlanet)
562   Если (bOriginAtPlanetCenter)
564     Возвращает FTransform::Identity
566   Иначе
568     Объявляет — FMatrix TransformMatrix = Impl->UEFrameToWorldFrame * Impl->ECEFFrameToWorldFrame * Impl->WorldFrameToUEFrame;
572     Объявляет — FVector UEOrigin = TransformMatrix.GetOrigin() * FVector(100.0, 100.0, 100.0);
573     Вызывает TransformMatrix.SetOrigin(UEOrigin)
575     Возвращает FTransform(TransformMatrix)
578 Иначе
581   Возвращает FTransform::Identity
```

<a id="sym-619399"></a>

## AGeoReferencingSystem::IsCRSStringValid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 587 · function

```
bool AGeoReferencingSystem::IsCRSStringValid(FString CRSString,FString & Error)
```

AST · строки 587–609

```
589 Если (Impl->ProjContext == nullptr)
591   Записывает в Error значение FString("Proj Context has not been initialized")
592   Возвращает false
596 Объявляет — FTCHARToUTF8 Convert(*CRSString);
597 Объявляет — const ANSICHAR* UtfString = Convert.Get();
598 Объявляет — PJ* CRS = proj_create(Impl->ProjContext, UtfString);
600 Если (CRS == nullptr)
602   Объявляет — int ErrorNumber = proj_context_errno(Impl->ProjContext);
603   Записывает в Error значение FString(proj_errno_string(ErrorNumber))
604   Возвращает false
607 Вызывает proj_destroy(CRS)
608 Возвращает true
```

<a id="sym-619400"></a>

## AGeoReferencingSystem::GetGeographicEllipsoidMaxRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 613 · function

```
double AGeoReferencingSystem::GetGeographicEllipsoidMaxRadius()
```

Возвращает результат Impl->GeographicEllipsoid.GetMaximumRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 613–616

```
615 Возвращает Impl->GeographicEllipsoid.GetMaximumRadius()
```

<a id="sym-619401"></a>

## AGeoReferencingSystem::GetGeographicEllipsoidMinRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 618 · function

```
double AGeoReferencingSystem::GetGeographicEllipsoidMinRadius()
```

Возвращает результат Impl->GeographicEllipsoid.GetMinimumRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает Impl->GeographicEllipsoid.GetMinimumRadius()
```

<a id="sym-619402"></a>

## AGeoReferencingSystem::GetProjectedEllipsoidMaxRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 623 · function

```
double AGeoReferencingSystem::GetProjectedEllipsoidMaxRadius()
```

Возвращает результат Impl->ProjectedEllipsoid.GetMaximumRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает Impl->ProjectedEllipsoid.GetMaximumRadius()
```

<a id="sym-619403"></a>

## AGeoReferencingSystem::GetProjectedEllipsoidMinRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 628 · function

```
double AGeoReferencingSystem::GetProjectedEllipsoidMinRadius()
```

Возвращает результат Impl->ProjectedEllipsoid.GetMinimumRadius без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 628–631

```
630 Возвращает Impl->ProjectedEllipsoid.GetMinimumRadius()
```

<a id="sym-619404"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::GetEllipsoid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 633 · function

```
bool AGeoReferencingSystem::FGeoReferencingSystemInternals::GetEllipsoid(FString CRSString,FEllipsoid & Ellipsoid)
```

Границы Ctags · строки 633–684

```
635 Объявляет — FTCHARToUTF8 ConvertCRSString(*CRSString);
636 Объявляет — const ANSICHAR* CRS = ConvertCRSString.Get();
637 Объявляет — bool bSuccess = true;
639 Объявляет — PJ* CRSPJ = proj_create(ProjContext, CRS);
640 Если (CRSPJ != nullptr)
642   Объявляет — PJ* EllipsoidPJ = proj_get_ellipsoid(ProjContext, CRSPJ);
643   Если (EllipsoidPJ != nullptr)
645     Объявляет — double SemiMajorMetre;
646     Объявляет — double SemiMinorMetre;
647     Объявляет — double InvFlattening;
648     Объявляет — int IsSemiMinorComputed;
650     Если (proj_ellipsoid_get_parameters(ProjContext, EllipsoidPJ, &SemiMajorMetre, &SemiMinorMetre, &IsSemiMinorComputed, &InvFlattening))
652       Записывает в Ellipsoid значение FEllipsoid(SemiMajorMetre, SemiMajorMetre, SemiMinorMetre)
654     Иначе
656       Объявляет — int ErrorNumber = proj_context_errno(ProjContext);
657       Объявляет — FString ProjError = FString(proj_errno_string(ErrorNumber));
658       Вызывает UE_LOGF(LogGeoReferencing, Error, "AGeoReferencingSystem::GetEllipsoid failed in proj_ellipsoid_get_parameters : %ls ", *ProjError)
659       Записывает в bSuccess значение false
662     Вызывает proj_destroy(EllipsoidPJ)
664   Иначе
666     Объявляет — int ErrorNumber = proj_context_errno(ProjContext);
667     Объявляет — FString ProjError = FString(proj_errno_string(ErrorNumber));
668     Вызывает UE_LOGF(LogGeoReferencing, Error, "AGeoReferencingSystem::GetEllipsoid failed in proj_get_ellipsoid : %ls ", *ProjError)
669     Записывает в bSuccess значение false
672   Вызывает proj_destroy(CRSPJ)
674 Иначе
676   Объявляет — int ErrorNumber = proj_context_errno(ProjContext);
677   Объявляет — FString ProjError = FString(proj_errno_string(ErrorNumber));
678   Вызывает UE_LOGF(LogGeoReferencing, Error, "AGeoReferencingSystem::GetEllipsoid failed in proj_create : %ls ", *ProjError)
679   Вызывает UE_LOGF(LogGeoReferencing, Display, "CRSString was : %ls ", *CRSString)
680   Записывает в bSuccess значение false
683 Возвращает bSuccess
```

<a id="sym-619405"></a>

## AGeoReferencingSystem::ApplySettings

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 686 · function

```
void AGeoReferencingSystem::ApplySettings()
```

AST · строки 686–786

```
691 Если (Impl->ProjProjectedToGeographic != nullptr)
693   Вызывает proj_destroy(Impl->ProjProjectedToGeographic)
695 Записывает в Impl->ProjProjectedToGeographic значение Impl->GetPROJProjection(ProjectedCRS, GeographicCRS)
698 Если (Impl->ProjProjectedToECEF != nullptr)
700   Вызывает proj_destroy(Impl->ProjProjectedToECEF)
702 Записывает в Impl->ProjProjectedToECEF значение Impl->GetPROJProjection(ProjectedCRS, ECEF_EPSG_FSTRING)
705 Если (Impl->ProjGeographicToECEF != nullptr)
707   Вызывает proj_destroy(Impl->ProjGeographicToECEF)
709 Записывает в Impl->ProjGeographicToECEF значение Impl->GetPROJProjection(GeographicCRS, ECEF_EPSG_FSTRING)
711 Объявляет — bool bProjectedEllipsoidSuccess = Impl->GetEllipsoid(ProjectedCRS, Impl->ProjectedEllipsoid);
712 Объявляет — bool bGeographicEllipsoidSuccess = Impl->GetEllipsoid(GeographicCRS, Impl->GeographicEllipsoid);
714 Объявляет — bool bSuccess = Impl->ProjProjectedToGeographic != nullptr && Impl->ProjProjectedToECEF != nullptr && Impl->ProjGeographicToECEF != nullptr && bProjectedEllipsoidSuccess && bGeographicEllipsoidSuccess;
716 Ветка препроцессора — #if WITH_EDITOR
717   Если (!bSuccess)
720     Объявляет — const FText NotificationErrorText = NSLOCTEXT("GeoReferencing", "GeoReferencingCRSError", "Error in one CRS definition string - Check log");
721     Объявляет — FNotificationInfo Info(NotificationErrorText);
722     Записывает в Info.ExpireDuration значение 2.0f
723     Записывает в Info.bUseSuccessFailIcons значение true
724     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
725     Завершает вызов без значения
731 Выбор ветви — switch (PlanetShape)
733   Ветка EPlanetShape::RoundPlanet
735     Если (bOriginAtPlanetCenter)
738       Вызывает Impl->ECEFFrameToWorldFrame.SetIdentity()
739       Вызывает Impl->WorldFrameToECEFFrame.SetIdentity()
741     Иначе
745       Объявляет — FVector ECEFOrigin;
746       Вызывает Impl->WorldFrameToECEFFrame.SetIdentity()
747       Если (bOriginLocationInProjectedCRS)
749         Объявляет — FVector ProjectedOrigin( OriginProjectedCoordinatesEasting, OriginProjectedCoordinatesNorthing, OriginProjectedCoordinatesUp);
753         Вызывает ProjectedToECEF(ProjectedOrigin, ECEFOrigin)
755         Записывает в Impl->WorldFrameToECEFFrame значение Impl->GetWorldFrameToECEFFrame(Impl->ProjectedEllipsoid, ECEFOrigin)
757       Иначе
759         Вызывает GeographicToECEF(FGeographicCoordinates(OriginLongitude, OriginLatitude, OriginAltitude), ECEFOrigin)
760         Записывает в Impl->WorldFrameToECEFFrame значение Impl->GetWorldFrameToECEFFrame(Impl->GeographicEllipsoid, ECEFOrigin)
762       Записывает в Impl->ECEFFrameToWorldFrame значение Impl->WorldFrameToECEFFrame.Inverse()
764     Выходит из ближайшего цикла или switch — break;
766   Ветка EPlanetShape::FlatPlanet
767   Ветка default
768     Если (bOriginLocationInProjectedCRS)
771       Записывает в Impl->WorldOriginLocationProjected значение FVector( OriginProjectedCoordinatesEasting, OriginProjectedCoordinatesNorthing, OriginProjectedCoordinatesUp)
776     Иначе
779       Объявляет — FVector OriginProjected;
780       Вызывает GeographicToProjected(FGeographicCoordinates(OriginLongitude, OriginLatitude, OriginAltitude), OriginProjected)
781       Записывает в Impl->WorldOriginLocationProjected значение FVector(OriginProjected.X, OriginProjected.Y, OriginProjected.Z)
783     Выходит из ближайшего цикла или switch — break;
785 Завершает вызов без значения
```

<a id="sym-619406"></a>

## ProjLog

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 788 · function

```
void ProjLog(void * app_data,int level,const char * message)
```

AST · строки 788–803

```
790 Объявляет — FUTF8ToTCHAR Message (message);
791 Выбор ветви — switch (level)
793   Ветка PJ_LOG_ERROR
794     Вызывает UE_LOGF(LogGeoReferencing, Error, "%ls", Message.Get())
795     Выходит из ближайшего цикла или switch — break;
796   Ветка PJ_LOG_DEBUG
797     Вызывает UE_LOGF(LogGeoReferencing, Verbose, "%ls", Message.Get())
798     Выходит из ближайшего цикла или switch — break;
799   Ветка PJ_LOG_TRACE
800     Вызывает UE_LOGF(LogGeoReferencing, VeryVerbose, "%ls", Message.Get())
801     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619407"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::InitPROJLibrary

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 805 · function

```
void AGeoReferencingSystem::FGeoReferencingSystemInternals::InitPROJLibrary()
```

Границы Ctags · строки 805–875

```
808 Записывает в ProjContext значение proj_context_create()
809 Если (ProjContext == nullptr)
811   Вызывает UE_LOGF(LogGeoReferencing, Error, "proj_context_create() failed")
812   Завершает вызов без значения
816 Вызывает proj_log_func(ProjContext, nullptr, ProjLog)
817 Вызывает proj_log_level(ProjContext, PJ_LOG_TRACE)
820 Объявляет — FString PluginBaseDir = IPluginManager::Get().FindPlugin("GeoReferencing")->GetBaseDir();
821 Объявляет — FString ProjDataPath = FPaths::Combine(*PluginBaseDir, TEXT("Resources/PROJ"));
823 Вызывает UE_LOGF(LogGeoReferencing, Display, "Setting search path in %ls ", *ProjDataPath)
826 Объявляет — FTCHARToUTF8 Utf8ProjDataPath(*ProjDataPath);
827 Объявляет — const char* ProjSearchPaths[] = { Utf8ProjDataPath.Get(), };
831 Вызывает proj_context_set_search_paths(ProjContext, sizeof(ProjSearchPaths)/sizeof(ProjSearchPaths[0]), ProjSearchPaths)
834 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
835 Вызывает proj_context_set_autoclose_database(ProjContext, true)
836 Объявляет — FString ProjDBFilePath = FPaths::Combine(*ProjDataPath, TEXT("proj.db"));
837 Вызывает PlatformFile.SetReadOnly(*ProjDBFilePath, true)
844 Если (PlatformFile.IsSandboxEnabled())
847   Объявляет — FString ProjDBFileSandboxPath = PlatformFile.ConvertToAbsolutePathForExternalAppForWrite(*ProjDBFilePath);
848   Вызывает UE_LOGF(LogGeoReferencing, Warning, "Running in Sandboxed mode with Proj.db expected in %ls ", *ProjDBFileSandboxPath)
851   Если (!IFileManager::Get().FileExists(*ProjDBFileSandboxPath))
853     Вызывает UE_LOGF(LogGeoReferencing, Warning, "Missing PROJ data files in then Sandbox environment --> Copy them!")
856     Объявляет — FString TargetFolder = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*ProjDataPath);
857     Вызывает PlatformFile.GetLowerLevel()->CreateDirectoryTree(*TargetFolder)
858     Вызывает PlatformFile.GetLowerLevel()->CopyDirectoryTree(*TargetFolder, *ProjDataPath, false)
860     Вызывает PlatformFile.SetReadOnly(*ProjDBFileSandboxPath, true)
864 Если (!GIsEditor)
867   Вызывает proj_context_set_sqlite3_vfs_name(ProjContext, "unreal-fs")
870   Если (!proj_context_set_fileapi(ProjContext, &FUFSProj::FunctionTable, nullptr))
872     Вызывает UE_LOGF(LogGeoReferencing, Error, "proj_context_set_fileapi() failed")
```

<a id="sym-619408"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::DeInitPROJLibrary

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 877 · function

```
void AGeoReferencingSystem::FGeoReferencingSystemInternals::DeInitPROJLibrary()
```

Границы Ctags · строки 877–902

```
880 Если (ProjProjectedToGeographic != nullptr)
882   Вызывает proj_destroy(ProjProjectedToGeographic)
883   Записывает в ProjProjectedToGeographic значение nullptr
885 Если (ProjProjectedToECEF != nullptr)
887   Вызывает proj_destroy(ProjProjectedToECEF)
888   Записывает в ProjProjectedToECEF значение nullptr
890 Если (ProjGeographicToECEF != nullptr)
892   Вызывает proj_destroy(ProjGeographicToECEF)
893   Записывает в ProjGeographicToECEF значение nullptr
897 Если (ProjContext != nullptr)
899   Вызывает proj_context_destroy(ProjContext)
900   Записывает в ProjContext значение nullptr
```

<a id="sym-619409"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::GetPROJProjection

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 904 · function

```
PJ * AGeoReferencingSystem::FGeoReferencingSystemInternals::GetPROJProjection(FString SourceCRS,FString DestinationCRS)
```

Границы Ctags · строки 904–936

```
906 Объявляет — FTCHARToUTF8 ConvertSource(*SourceCRS);
907 Объявляет — FTCHARToUTF8 ConvertDestination(*DestinationCRS);
908 Объявляет — const ANSICHAR* Source = ConvertSource.Get();
909 Объявляет — const ANSICHAR* Destination = ConvertDestination.Get();
911 Объявляет — PJ* TempPJ = proj_create_crs_to_crs(ProjContext, Source, Destination, nullptr);
912 Если (TempPJ == nullptr)
914   Объявляет — int ErrorNumber = proj_context_errno(ProjContext);
915   Объявляет — FString ProjError = FString(proj_errno_string(ErrorNumber));
916   Вызывает UE_LOGF(LogGeoReferencing, Error, "AGeoReferencingSystem::BuildProjection failed in proj_create_crs_to_crs : %ls ", *ProjError)
918   Вызывает UE_LOGF(LogGeoReferencing, Display, "SourceCRS was : %ls ", *SourceCRS)
919   Вызывает UE_LOGF(LogGeoReferencing, Display, "DestinationCRS was : %ls ", *DestinationCRS)
921   Возвращает nullptr
926 Объявляет — PJ* P_for_GIS = proj_normalize_for_visualization(ProjContext, TempPJ);
927 Если (P_for_GIS == nullptr)
929   Объявляет — int ErrorNumber = proj_context_errno(ProjContext);
930   Объявляет — FString ProjError = FString(proj_errno_string(ErrorNumber));
931   Вызывает UE_LOGF(LogGeoReferencing, Error, "AGeoReferencingSystem::BuildProjection failed in proj_normalize_for_visualization : %ls ", *ProjError)
934 Вызывает proj_destroy(TempPJ)
935 Возвращает P_for_GIS
```

<a id="sym-619410"></a>

## AGeoReferencingSystem::FGeoReferencingSystemInternals::GetWorldFrameToECEFFrame

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 938 · function

```
FMatrix AGeoReferencingSystem::FGeoReferencingSystemInternals::GetWorldFrameToECEFFrame(const FEllipsoid & Ellipsoid,const FVector & ECEFLocation)
```

Границы Ctags · строки 938–971

```
941 Если (FMathd::Abs(ECEFLocation.X) < FMathd::Epsilon && FMathd::Abs(ECEFLocation.Y) < FMathd::Epsilon)
945   Объявляет — double Sign = 1.0;
946   Если (FMathd::Abs(ECEFLocation.Z) < FMathd::Epsilon)
951   Иначе
954     Записывает в Sign значение FMathd::SignNonZero(ECEFLocation.Z)
957   Возвращает FMatrix( FVector::YAxisVector, // East = Y -FVector::XAxisVector * Sign, // North = Sign * X FVector::ZAxisVector * Sign, // Up = Sign*Z ECEFLocation)
963 Иначе
965   Объявляет — FVector Up = Ellipsoid.GeodeticSurfaceNormal(ECEFLocation);
966   Объявляет — FVector East(-ECEFLocation.Y, ECEFLocation.X, 0.0);
967   Вызывает East.Normalize(GEOREF_DOUBLE_SMALL_NUMBER)
968   Объявляет — FVector North = Up.Cross(East);
969   Возвращает FMatrix( East, North, Up, ECEFLocation)
```

<a id="sym-619411"></a>

## AGeoReferencingSystem::PostEditChangeProperty

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeoReferencingSystem.cpp, строка 974 · function

```
void AGeoReferencingSystem::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 974–996

```
977 Объявляет — FName PropertyName = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
979 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, ProjectedCRS) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, GeographicCRS) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, bOriginAtPlanetCenter) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, bOriginLocationInProjectedCRS) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, OriginLatitude) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, OriginLongitude) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, OriginAltitude) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, OriginProjectedCoordinatesEasting) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, OriginProjectedCoordinatesNorthing) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, OriginProjectedCoordinatesUp) || PropertyName == GET_MEMBER_NAME_CHECKED(AGeoReferencingSystem, PlanetShape))
991   Вызывает ApplySettings()
995 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-619412"></a>

## FGeographicCoordinates::FGeographicCoordinates

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeographicCoordinates.cpp, строка 6 · function

```
FGeographicCoordinates::FGeographicCoordinates()
```

AST · строки 6–10

```
7 Инициализирует — : Longitude(0) , Latitude(0) , Altitude(0)
10 Пустое тело функции.
```

<a id="sym-619413"></a>

## FGeographicCoordinates::FGeographicCoordinates

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeographicCoordinates.cpp, строка 12 · function

```
FGeographicCoordinates::FGeographicCoordinates(double InLongitude,double InLatitude,double InAltitude)
```

AST · строки 12–17

```
13 Инициализирует — : Longitude(FMathd::Clamp(InLongitude, -180.0, 180.0)) , Latitude(FMathd::Clamp(InLatitude, -90.0, 90.0)) , Altitude(InAltitude)
16 Пустое тело функции.
```

<a id="sym-619414"></a>

## FGeographicCoordinates::FGeographicCoordinates

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeographicCoordinates.cpp, строка 19 · function

```
FGeographicCoordinates::FGeographicCoordinates(const FVector & LatLongAltVector)
```

AST · строки 19–23

```
20 Инициализирует — : Longitude(FMathd::Clamp(LatLongAltVector.Y, -180.0, 180.0)) , Latitude(FMathd::Clamp(LatLongAltVector.X, -90.0, 90.0)) , Altitude(LatLongAltVector.Z)
23 Пустое тело функции.
```

<a id="sym-619415"></a>

## FGeographicCoordinates::ToFullText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeographicCoordinates.cpp, строка 25 · function

```
FText FGeographicCoordinates::ToFullText(int32 IntegralDigitsLatLon,int32 IntegralDigitsAlti,bool bAsDMS)
```

AST · строки 25–42

```
27 Объявляет — FNumberFormattingOptions NumberFormatOptions = FNumberFormattingOptions::DefaultNoGrouping();
28 Объявляет — FFormatNamedArguments Args;
31 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigitsLatLon
32 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigitsLatLon
33 Вызывает Args.Add(TEXT("Latitude"), AsAngle(Latitude, &NumberFormatOptions, bAsDMS))
34 Вызывает Args.Add(TEXT("Longitude"), AsAngle(Longitude, &NumberFormatOptions, bAsDMS))
37 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigitsAlti
38 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigitsAlti
39 Вызывает Args.Add(TEXT("Altitude"), FText::AsNumber(Altitude, &NumberFormatOptions))
41 Возвращает FText::Format(NSLOCTEXT("GeoReferencing", "GeographicCoordinatesFullText", "Latitude={Latitude} Longitude={Longitude} Altitude={Altitude}m"), Args)
```

<a id="sym-619416"></a>

## FGeographicCoordinates::ToCompactText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeographicCoordinates.cpp, строка 44 · function

```
FText FGeographicCoordinates::ToCompactText(int32 IntegralDigitsLatLon,int32 IntegralDigitsAlti,bool bAsDMS)
```

AST · строки 44–61

```
46 Объявляет — FNumberFormattingOptions NumberFormatOptions = FNumberFormattingOptions::DefaultNoGrouping();
47 Объявляет — FFormatNamedArguments Args;
50 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigitsLatLon
51 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigitsLatLon
52 Вызывает Args.Add(TEXT("Latitude"), AsAngle(Latitude, &NumberFormatOptions, bAsDMS))
53 Вызывает Args.Add(TEXT("Longitude"), AsAngle(Longitude, &NumberFormatOptions, bAsDMS))
56 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigitsAlti
57 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigitsAlti
58 Вызывает Args.Add(TEXT("Altitude"), FText::AsNumber(Altitude, &NumberFormatOptions))
60 Возвращает FText::Format(NSLOCTEXT("GeoReferencing", "GeographicCoordinatesCompactText", "({Latitude}, {Longitude})  {Altitude}m"), Args)
```

<a id="sym-619417"></a>

## FGeographicCoordinates::ToSeparateTexts

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeographicCoordinates.cpp, строка 63 · function

```
void FGeographicCoordinates::ToSeparateTexts(FText & OutLatitude,FText & OutLongitude,FText & OutAltitude,int32 IntegralDigitsLatLon,int32 IntegralDigitsAlti,bool bAsDMS)
```

AST · строки 63–77

```
65 Объявляет — FNumberFormattingOptions NumberFormatOptions = FNumberFormattingOptions::DefaultNoGrouping();
68 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigitsLatLon
69 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigitsLatLon
70 Записывает в OutLatitude значение AsAngle(Latitude, &NumberFormatOptions, bAsDMS)
71 Записывает в OutLongitude значение AsAngle(Longitude, &NumberFormatOptions, bAsDMS)
74 Записывает в NumberFormatOptions.MinimumFractionalDigits значение IntegralDigitsAlti
75 Записывает в NumberFormatOptions.MaximumFractionalDigits значение IntegralDigitsAlti
76 Записывает в OutAltitude значение FText::AsNumber(Altitude, &NumberFormatOptions)
```

<a id="sym-619418"></a>

## FGeographicCoordinates::AsAngle

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/GeographicCoordinates.cpp, строка 79 · function

```
FText FGeographicCoordinates::AsAngle(double Val,const FNumberFormattingOptions * const Options,bool bAsDMS)
```

AST · строки 79–92

```
81 Если (bAsDMS)
83   Объявляет — int32 degrees = FMath::TruncToInt(Val);
84   Объявляет — int32 minutes = FMath::TruncToInt(60.0 * FMath::Abs<double>(Val - degrees));
85   Объявляет — double seconds = 3600.0 * FMath::Abs<double>(Val - degrees) - 60.0 * minutes;
86   Возвращает FText::Format(NSLOCTEXT("GeoReferencing", "AngleDMSFmt", "{0}° {1}' {2}\""), FText::AsNumber(degrees), FText::AsNumber(minutes), FText::AsNumber(seconds, Options))
88 Иначе
90   Возвращает FText::Format(NSLOCTEXT("GeoReferencing", "AngleDegFmt", "{0}°"), FText::AsNumber(Val, Options))
```

<a id="sym-619419"></a>

## ARoundPlanetPawn::ARoundPlanetPawn

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 18 · function

```
ARoundPlanetPawn::ARoundPlanetPawn()
```

AST · строки 18–21

```
18 Инициализирует — : ADefaultPawn()
20 Записывает в PrimaryActorTick.bCanEverTick значение true
```

<a id="sym-619420"></a>

## ARoundPlanetPawn::FlyToLocationECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 23 · function

```
void ARoundPlanetPawn::FlyToLocationECEF(const FVector & ECEFDestination,double YawAtDestination,double PitchAtDestination,bool CanInterruptByMoving)
```

AST · строки 23–138

```
25 Если (!GeoReferencingSystem)
27   Завершает вызов без значения
29 Объявляет — FGeographicCoordinates TempGeographic;
30 Объявляет — FVector TempLocation;
35 Объявляет — FVector ECEFOrigin;
36 Вызывает GeoReferencingSystem->EngineToECEF(GetActorLocation(), ECEFOrigin)
40 Записывает в FlyToLocationOriginRotation значение ADefaultPawn::GetViewRotation()
41 Записывает в FlyToLocationDestinationRotation значение FRotator(PitchAtDestination, YawAtDestination, 0)
46 Объявляет — FQuat TrajectoryQuat = FQuat::FindBetweenVectors(ECEFOrigin, ECEFDestination);
47 Объявляет — double TrajectoryTotalAngleRadians;
48 Объявляет — FVector TrajectoryRotationAxis;
49 Вызывает TrajectoryQuat.ToAxisAndAngle(TrajectoryRotationAxis, TrajectoryTotalAngleRadians)
53 Объявляет — int TrajectorySteps = FMath::Max(int(TrajectoryTotalAngleRadians / FMath::DegreesToRadians(GranularityDegrees)) - 1, 0);
54 Записывает в TrajectorySteps значение FMath::Clamp(TrajectorySteps, MinimumStepCount, MaximumStepCount)
55 Вызывает FlyToLocationKeypoints.Empty(TrajectorySteps + 2)
64 Объявляет — FVector OriginUpECEF, DestinationUpECEF;
65 Объявляет — float OriginRadius, DestinationRadius;
66 Вызывает ECEFOrigin.ToDirectionAndLength(OriginUpECEF, OriginRadius)
67 Вызывает ECEFDestination.ToDirectionAndLength(DestinationUpECEF, DestinationRadius)
70 Объявляет — float OriginAltitude, DestinationAltitude = 0;
71 Вызывает GeoReferencingSystem->ECEFToGeographic(ECEFOrigin, TempGeographic)
72 Записывает в OriginAltitude значение TempGeographic.Altitude
73 Вызывает GeoReferencingSystem->ECEFToGeographic(ECEFDestination, TempGeographic)
74 Записывает в DestinationAltitude значение TempGeographic.Altitude
78 Объявляет — float TravelDirectDistance = FVector::Dist(ECEFOrigin, ECEFDestination);
81 Вызывает GeoReferencingSystem->ECEFToEngine(ECEFOrigin, TempLocation)
82 Вызывает FlyToLocationKeypoints.Add(TempLocation)
87 Цикл — for (int CurrentStep = 1; CurrentStep <= TrajectorySteps; CurrentStep++)
89   Объявляет — float TravelPercentage = (float)CurrentStep / (TrajectorySteps + 1);
92   Объявляет — float ExtrapolatedAltitude = FMath::Lerp<float>(OriginAltitude, DestinationAltitude, TravelPercentage);
93   Объявляет — float TravelAngle = static_cast<float>(CurrentStep) * FMath::RadiansToDegrees(TrajectoryTotalAngleRadians) / ( TrajectorySteps + 1);
96   Объявляет — FVector RotatedOrigin = ECEFOrigin.RotateAngleAxis(TravelAngle, TrajectoryRotationAxis);
99   Вызывает GeoReferencingSystem->ECEFToGeographic(RotatedOrigin, TempGeographic)
100   Записывает в TempGeographic.Altitude значение 0
101   Объявляет — FVector RotatedProjectedOrigin;
102   Вызывает GeoReferencingSystem->GeographicToECEF(TempGeographic, RotatedProjectedOrigin)
105   Объявляет — FVector LocalUp = RotatedOrigin - RotatedProjectedOrigin;
106   Вызывает LocalUp.Normalize()
109   Объявляет — float AltitudeOffset = 0;
110   Если (AltitudeProfileCurve != NULL)
112     Объявляет — float ReferenceAltitude = MaximumAltitudeValue;
113     Если (MaximumAltitudeCurve != NULL)
115       Записывает в ReferenceAltitude значение MaximumAltitudeCurve->GetFloatValue(TravelDirectDistance)
117     Записывает в AltitudeOffset значение ReferenceAltitude * AltitudeProfileCurve->GetFloatValue(TravelPercentage)
121   Объявляет — FVector FinalPoint = RotatedProjectedOrigin + LocalUp * (ExtrapolatedAltitude + AltitudeOffset);
122   Вызывает GeoReferencingSystem->ECEFToEngine(FinalPoint, TempLocation)
123   Вызывает FlyToLocationKeypoints.Add(TempLocation)
128 Вызывает GeoReferencingSystem->ECEFToEngine(ECEFDestination, TempLocation)
129 Вызывает FlyToLocationKeypoints.Add(TempLocation)
135 Записывает в bIsFlyingToLocation значение true
136 Записывает в bCanInterruptFlight значение CanInterruptByMoving
137 Записывает в CurrentFlyTime значение 0
```

<a id="sym-619421"></a>

## ARoundPlanetPawn::FlyToLocationGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 140 · function

```
void ARoundPlanetPawn::FlyToLocationGeographic(const FGeographicCoordinates & GeographicDestination,double YawAtDestination,double PitchAtDestination,bool CanInterruptByMoving)
```

AST · строки 140–149

```
142 Если (GeoReferencingSystem)
144   Объявляет — FVector ECEFDestination;
145   Вызывает GeoReferencingSystem->GeographicToECEF(GeographicDestination, ECEFDestination)
146   Вызывает FlyToLocationECEF(ECEFDestination, YawAtDestination, PitchAtDestination, CanInterruptByMoving)
```

<a id="sym-619422"></a>

## ARoundPlanetPawn::FlyToLocationLatitudeLongitudeAltitude

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 151 · function

```
void ARoundPlanetPawn::FlyToLocationLatitudeLongitudeAltitude(const double & InLatitude,const double & InLongitude,const double & InAltitude,double YawAtDestination,double PitchAtDestination,bool CanInterruptByMoving)
```

AST · строки 151–154

```
153 Вызывает FlyToLocationGeographic(FGeographicCoordinates(InLongitude, InLatitude, InAltitude), YawAtDestination, PitchAtDestination, CanInterruptByMoving)
```

<a id="sym-619423"></a>

## ARoundPlanetPawn::InterruptFlyToLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 156 · function

```
void ARoundPlanetPawn::InterruptFlyToLocation()
```

AST · строки 156–164

```
158 Записывает в this->bIsFlyingToLocation значение false
161 Объявляет — FRotator currentRotator = GetController()->GetControlRotation();
162 Записывает в currentRotator.Roll значение 0.0
163 Вызывает GetController()->SetControlRotation(currentRotator)
```

<a id="sym-619424"></a>

## ARoundPlanetPawn::OnConstruction

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 168 · function

```
void ARoundPlanetPawn::OnConstruction(const FTransform & Transform)
```

AST · строки 168–175

```
170 Вызывает Super::OnConstruction(Transform)
171 Если (!GeoReferencingSystem)
173   Записывает в GeoReferencingSystem значение AGeoReferencingSystem::GetGeoReferencingSystem(GetWorld())
```

<a id="sym-619425"></a>

## ARoundPlanetPawn::BeginPlay

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 177 · function

```
void ARoundPlanetPawn::BeginPlay()
```

AST · строки 177–193

```
179 Вызывает Super::BeginPlay()
181 Если (!GeoReferencingSystem)
183   Записывает в GeoReferencingSystem значение AGeoReferencingSystem::GetGeoReferencingSystem(GetWorld())
185   Если (!GeoReferencingSystem)
187     Вызывает UE_LOGF(LogGeoReferencing, Error, "Impossible to use a RoundPlanetPawn without a GeoReferencingSystem.")
192 Вызывает UpdateMotionObjectsCache(true)
```

<a id="sym-619426"></a>

## ARoundPlanetPawn::Tick

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 195 · function

```
void ARoundPlanetPawn::Tick(float DeltaSeconds)
```

AST · строки 195–202

```
197 Вызывает Super::Tick(DeltaSeconds)
199 Вызывает UpdateMotionObjectsCache()
200 Вызывает HandleMotionSpeed()
201 Вызывает ProcessFlyToLocation(DeltaSeconds)
```

<a id="sym-619427"></a>

## ARoundPlanetPawn::MoveForward

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 204 · function

```
void ARoundPlanetPawn::MoveForward(float Val)
```

AST · строки 204–231

```
206 Если (Val != 0.f)
208   Если (GetController())
210     Объявляет — FRotator const ControlSpaceRot = this->GetViewRotation();
212     Объявляет — FVector MovementVector = FRotationMatrix(ControlSpaceRot).GetScaledAxis(EAxis::X);
213     Если (OrbitalMotion)
216       Объявляет — FVector ENUMovementVector = TangentTransform.InverseTransformVector(MovementVector);
217       Записывает в ENUMovementVector.Z значение 0
218       Вызывает ENUMovementVector.Normalize()
219       Записывает в MovementVector значение TangentTransform.TransformVector(ENUMovementVector)
222     Вызывает AddMovementInput(MovementVector, Val)
225     Если (bIsFlyingToLocation && bCanInterruptFlight)
227       Вызывает InterruptFlyToLocation()
```

<a id="sym-619428"></a>

## ARoundPlanetPawn::MoveRight

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 233 · function

```
void ARoundPlanetPawn::MoveRight(float Val)
```

AST · строки 233–260

```
235 Если (Val != 0.f)
237   Если (GetController())
239     Объявляет — FRotator const ControlSpaceRot = this->GetViewRotation();
241     Объявляет — FVector MovementVector = FRotationMatrix(ControlSpaceRot).GetScaledAxis(EAxis::Y);
242     Если (OrbitalMotion)
245       Объявляет — FVector ENUMovementVector = TangentTransform.InverseTransformVector(MovementVector);
246       Записывает в ENUMovementVector.Z значение 0
247       Вызывает ENUMovementVector.Normalize()
248       Записывает в MovementVector значение TangentTransform.TransformVector(ENUMovementVector)
251     Вызывает AddMovementInput(MovementVector, Val)
254     Если (bIsFlyingToLocation && bCanInterruptFlight)
256       Вызывает InterruptFlyToLocation()
```

<a id="sym-619429"></a>

## ARoundPlanetPawn::MoveUp_World

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 262 · function

```
void ARoundPlanetPawn::MoveUp_World(float Val)
```

AST · строки 262–274

```
264 Если (Val != 0.f)
267   Вызывает AddMovementInput(Up, Val)
269   Если (bIsFlyingToLocation && bCanInterruptFlight)
271     Вызывает InterruptFlyToLocation()
```

<a id="sym-619430"></a>

## ARoundPlanetPawn::GetViewRotation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 276 · function

```
FRotator ARoundPlanetPawn::GetViewRotation() const
```

AST · строки 276–281

```
279 Объявляет — FRotator LocalRotator = ADefaultPawn::GetViewRotation();
280 Возвращает TangentTransform.TransformRotation(LocalRotator.Quaternion()).Rotator()
```

<a id="sym-619431"></a>

## ARoundPlanetPawn::GetBaseAimRotation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 283 · function

```
FRotator ARoundPlanetPawn::GetBaseAimRotation() const
```

Возвращает результат this->GetViewRotation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает this->GetViewRotation()
```

<a id="sym-619432"></a>

## ARoundPlanetPawn::SetupPlayerInputComponent

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 288 · function

```
void ARoundPlanetPawn::SetupPlayerInputComponent(UInputComponent * InInputComponent)
```

AST · строки 288–310

```
290 Вызывает Super::SetupPlayerInputComponent(InInputComponent)
293 Вызывает check(InInputComponent)
294 Если (bAddDefaultMovementBindings)
296   Объявляет — static bool bRoundPlanetBindingsAdded = false;
297   Если (!bRoundPlanetBindingsAdded)
299     Записывает в bRoundPlanetBindingsAdded значение true
301     Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("RoundPlanetPawn_IncreaseSpeedScalar", EKeys::MouseScrollUp))
302     Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("RoundPlanetPawn_DecreaseSpeedScalar", EKeys::MouseScrollDown))
303     Вызывает UPlayerInput::AddEngineDefinedActionMapping(FInputActionKeyMapping("RoundPlanetPawn_ResetSpeedScalar", EKeys::MiddleMouseButton))
306   Вызывает InInputComponent->BindAction("RoundPlanetPawn_IncreaseSpeedScalar", IE_Pressed, this, &ARoundPlanetPawn::IncreaseSpeedScalar)
307   Вызывает InInputComponent->BindAction("RoundPlanetPawn_DecreaseSpeedScalar", IE_Pressed, this, &ARoundPlanetPawn::DecreaseSpeedScalar)
308   Вызывает InInputComponent->BindAction("RoundPlanetPawn_ResetSpeedScalar", IE_Pressed, this, &ARoundPlanetPawn::ResetSpeedScalar)
```

<a id="sym-619433"></a>

## ARoundPlanetPawn::ProcessFlyToLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 313 · function

```
void ARoundPlanetPawn::ProcessFlyToLocation(float DeltaSeconds)
```

AST · строки 313–362

```
315 Если (bIsFlyingToLocation)
317   Обновляет CurrentFlyTime операцией += с DeltaSeconds
318   Объявляет — float TimeProgress = CurrentFlyTime / FlyDuration;
320   Если (TimeProgress < 1.0)
323     Объявляет — float FlightProgress = TimeProgress;
324     Если (ProgressCurve != NULL)
326       Записывает в FlightProgress значение FMath::Clamp<float>(ProgressCurve->GetFloatValue(TimeProgress), 0.0, 0.9999)
330     Объявляет — int PreviousKeypointIndex = FMath::Floor(FlightProgress * (FlyToLocationKeypoints.Num() - 1));
331     Объявляет — int NextKeypointIndex = PreviousKeypointIndex + 1;
332     Объявляет — float SegmentProgress = FlightProgress * (FlyToLocationKeypoints.Num() - 1) - PreviousKeypointIndex;
335     Объявляет — FVector PreviousPosition = FlyToLocationKeypoints[PreviousKeypointIndex];
336     Объявляет — FVector NextPosition = FlyToLocationKeypoints[NextKeypointIndex];
337     Объявляет — FVector CurrentPosition = FMath::Lerp<FVector>(PreviousPosition, NextPosition, SegmentProgress);
340     Вызывает SetActorLocation(CurrentPosition)
342     Объявляет — FTransform CurrentTangentTransform = GeoReferencingSystem->GetTangentTransformAtEngineLocation(CurrentPosition);
343     Объявляет — FQuat OriginRotationENU = CurrentTangentTransform.InverseTransformRotation(FlyToLocationOriginRotation.Quaternion());
344     Объявляет — FQuat DestinationRotationENU = CurrentTangentTransform.InverseTransformRotation(FlyToLocationDestinationRotation.Quaternion());
347     Объявляет — FQuat CurrentRotatorENU = FMath::Lerp<FQuat>(OriginRotationENU, DestinationRotationENU, FlightProgress);
348     Объявляет — FRotator CurrentRotator = CurrentTangentTransform.TransformRotation(CurrentRotatorENU).Rotator();
349     Вызывает GetController()->SetControlRotation(CurrentRotator)
351   Иначе
354     Объявляет — FVector FinalPoint = FlyToLocationKeypoints.Last();
355     Вызывает SetActorLocation(FinalPoint)
356     Вызывает GetController()->SetControlRotation(FlyToLocationDestinationRotation)
357     Вызывает MovementComponent->StopMovementImmediately()
358     Записывает в bIsFlyingToLocation значение false
359     Записывает в CurrentFlyTime значение 0
```

<a id="sym-619434"></a>

## ARoundPlanetPawn::HandleMotionSpeed

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 364 · function

```
void ARoundPlanetPawn::HandleMotionSpeed()
```

AST · строки 364–387

```
367 Объявляет — float MaxSpeed = BaseSpeedKmh * SpeedScalar * 100.0 / 3.6;
368 Если (SpeedByHATModifierCurve)
370   Обновляет MaxSpeed операцией *= с SpeedByHATModifierCurve->GetFloatValue(HAT)
374 Объявляет — UFloatingPawnMovement* FPMovementComponent = Cast<UFloatingPawnMovement>(MovementComponent);
376 Записывает в FPMovementComponent->MaxSpeed значение MaxSpeed
377 Записывает в FPMovementComponent->Acceleration значение MaxSpeed * 4000.f / 1200.f
378 Записывает в FPMovementComponent->Deceleration значение MaxSpeed * 8000.f / 1200.f
380 Если (FPMovementComponent->IsExceedingMaxSpeed(MaxSpeed))
382   Объявляет — FVector Velocity = FPMovementComponent->Velocity;
383   Вызывает Velocity.Normalize()
384   Записывает в FPMovementComponent->Velocity значение Velocity * MaxSpeed * 0.999
```

<a id="sym-619435"></a>

## ARoundPlanetPawn::UpdateMotionObjectsCache

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/RoundPlanetPawn.cpp, строка 389 · function

```
void ARoundPlanetPawn::UpdateMotionObjectsCache(bool ForceUpdate)
```

AST · строки 389–439

```
391 Если (!GeoReferencingSystem)
393   Завершает вызов без значения
397 Если ((this->GetActorLocation() - LastCacheLocation).SquaredLength() > CacheUpdateThresholdSq || ForceUpdate)
401   Вызывает GeoReferencingSystem->GetENUVectorsAtEngineLocation(GetActorLocation(), East, North, Up)
402   Объявляет — FGeographicCoordinates GeographicCoordinates;
403   Вызывает GeoReferencingSystem->EngineToGeographic(GetActorLocation(), GeographicCoordinates)
406   Записывает в TangentTransform значение GeoReferencingSystem->GetTangentTransformAtEngineLocation(GetActorLocation())
409   Записывает в Altitude значение static_cast<float>(GeographicCoordinates.Altitude)
412   Записывает в bIsHATInvalid значение true
415 Если (bIsHATInvalid)
418   Объявляет — FVector LineCheckStart = GetActorLocation();
419   Объявляет — FVector LineCheckEnd = GetActorLocation() - (Altitude + 0.05 * GeoReferencingSystem->GetGeographicEllipsoidMaxRadius()) * Up;
420   Объявляет — FHitResult HitResult = FHitResult();
422   Объявляет — static const FName LineTraceSingleName(TEXT("RoundPlanetPawnLineTrace"));
423   Объявляет — FCollisionQueryParams CollisionParams(LineTraceSingleName);
424   Записывает в CollisionParams.bTraceComplex значение true
425   Вызывает CollisionParams.AddIgnoredActor(this)
427   Объявляет — FCollisionObjectQueryParams ObjectParams = FCollisionObjectQueryParams(ECC_WorldStatic);
428   Вызывает ObjectParams.AddObjectTypesToQuery(ECC_WorldDynamic)
429   Вызывает ObjectParams.AddObjectTypesToQuery(ECC_Pawn)
430   Вызывает ObjectParams.AddObjectTypesToQuery(ECC_Visibility)
433   Если (GetWorld()->LineTraceSingleByObjectType(HitResult, LineCheckStart, LineCheckEnd, ObjectParams, CollisionParams))
435     Записывает в HAT значение FVector::Dist(GetActorLocation(), HitResult.ImpactPoint) / 100.0
436     Записывает в bIsHATInvalid значение false
```

<a id="sym-619436"></a>

## FUFSProj::Open

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 42 · function

```
PROJ_FILE_HANDLE * FUFSProj::Open(PJ_CONTEXT * ctx,const char * filename,PROJ_OPEN_ACCESS access,void * user_data)
```

AST · строки 42–58

```
44 Объявляет — FUTF8ToTCHAR FilePath(filename);
45 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::open '%ls'", FilePath.Get())
47 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
48 Объявляет — PROJ_FILE_HANDLE* Result = new PROJ_FILE_HANDLE;
49 Записывает в Result->RequestedFile значение FilePath.Get()
50 Вызывает Result->Handle.Reset(PlatformFile.OpenRead(FilePath.Get()))
51 Если (!Result->Handle.IsValid())
53   Операция — delete Result
54   Записывает в Result значение nullptr
57 Возвращает Result
```

<a id="sym-619437"></a>

## FUFSProj::Read

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 61 · function

```
size_t FUFSProj::Read(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,void * buffer,size_t sizeBytes,void * user_data)
```

AST · строки 61–65

```
63 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::read '%ls'", *handle->RequestedFile)
64 Возвращает handle->Handle->Read(static_cast<uint8*>(buffer), sizeBytes)
```

<a id="sym-619438"></a>

## FUFSProj::Write

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 68 · function

```
size_t FUFSProj::Write(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,const void * buffer,size_t sizeBytes,void * user_data)
```

AST · строки 68–72

```
70 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::write '%ls'", *handle->RequestedFile)
71 Возвращает handle->Handle->Write(static_cast<const uint8*>(buffer), sizeBytes)
```

<a id="sym-619439"></a>

## FUFSProj::Seek

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 75 · function

```
int FUFSProj::Seek(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,long long offset,int whence,void * user_data)
```

AST · строки 75–87

```
77 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::seek '%ls'", *handle->RequestedFile)
78 Выбор ветви — switch (whence)
80   Ветка SEEK_CUR
81     Возвращает handle->Handle->Seek(handle->Handle->Tell() + offset)
82   Ветка SEEK_END
83     Возвращает handle->Handle->SeekFromEnd(offset)
84   Ветка default
85     Возвращает handle->Handle->Seek(offset)
```

<a id="sym-619440"></a>

## FUFSProj::Tell

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 90 · function

```
unsigned long long FUFSProj::Tell(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,void * user_data)
```

AST · строки 90–94

```
92 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::tell '%ls'", *handle->RequestedFile)
93 Возвращает handle->Handle->Tell()
```

<a id="sym-619441"></a>

## FUFSProj::Close

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 97 · function

```
void FUFSProj::Close(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,void * user_data)
```

AST · строки 97–102

```
99 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::close '%ls'", *handle->RequestedFile)
100 Записывает в handle->Handle значение nullptr
101 Операция — delete handle
```

<a id="sym-619442"></a>

## FUFSProj::Exists

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 105 · function

```
int FUFSProj::Exists(PJ_CONTEXT * ctx,const char * filename,void * user_data)
```

AST · строки 105–117

```
107 Объявляет — FUTF8ToTCHAR FilePath(filename);
108 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::exists '%ls'", FilePath.Get())
110 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
111 Если (PlatformFile.FileExists(FilePath.Get()))
113   Возвращает TRUE
116 Возвращает FALSE
```

<a id="sym-619443"></a>

## FUFSProj::MkDir

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 120 · function

```
int FUFSProj::MkDir(PJ_CONTEXT * ctx,const char * filename,void * user_data)
```

AST · строки 120–132

```
122 Объявляет — FUTF8ToTCHAR FilePath(filename);
123 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::mkdir '%ls'", FilePath.Get())
125 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
126 Если (PlatformFile.DirectoryExists(FilePath.Get()) || PlatformFile.CreateDirectory(FilePath.Get()))
128   Возвращает TRUE
131 Возвращает FALSE
```

<a id="sym-619444"></a>

## FUFSProj::Unlink

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 135 · function

```
int FUFSProj::Unlink(PJ_CONTEXT * ctx,const char * filename,void * user_data)
```

AST · строки 135–147

```
137 Объявляет — FUTF8ToTCHAR FilePath(filename);
138 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::unlink '%ls'", FilePath.Get())
140 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
141 Если (PlatformFile.DeleteFile(FilePath.Get()))
143   Возвращает TRUE
146 Возвращает FALSE
```

<a id="sym-619445"></a>

## FUFSProj::Rename

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Private/UFSProjSupport.cpp, строка 150 · function

```
int FUFSProj::Rename(PJ_CONTEXT * ctx,const char * oldPath,const char * newPath,void * user_data)
```

AST · строки 150–156

```
152 Объявляет — FUTF8ToTCHAR OldFilePath(oldPath);
153 Объявляет — FUTF8ToTCHAR NewFilePath(newPath);
154 Вызывает UE_CLOGF(EnableLogging, LogGeoReferencing, Log, "FUFSProj::rename '%ls' -> '%ls'", OldFilePath.Get(), NewFilePath.Get())
155 Возвращает FALSE
```

<a id="sym-619446"></a>

## FEllipsoid::GENERATED_USTRUCT_BODY

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/Ellipsoid.h, строка 13 · prototype

```
FEllipsoid::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-619447"></a>

## FEllipsoid::FEllipsoid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/Ellipsoid.h, строка 17 · prototype

```
FEllipsoid::FEllipsoid(double RadiusX,double RadiusY,double RadiusZ)
```

[Разбор связанной реализации](symbols-0620.md#sym-619353)

<a id="sym-619448"></a>

## FEllipsoid::FEllipsoid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/Ellipsoid.h, строка 18 · prototype

```
FEllipsoid::FEllipsoid(const FVector & InRadii)
```

[Разбор связанной реализации](symbols-0620.md#sym-619354)

<a id="sym-619449"></a>

## FEllipsoid::GetMaximumRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/Ellipsoid.h, строка 25 · prototype

```
double FEllipsoid::GetMaximumRadius()
```

[Разбор связанной реализации](symbols-0620.md#sym-619355)

<a id="sym-619450"></a>

## FEllipsoid::GetMinimumRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/Ellipsoid.h, строка 26 · prototype

```
double FEllipsoid::GetMinimumRadius()
```

[Разбор связанной реализации](symbols-0620.md#sym-619356)

<a id="sym-619451"></a>

## FEllipsoid::GeodeticSurfaceNormal

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/Ellipsoid.h, строка 28 · prototype

```
FVector FEllipsoid::GeodeticSurfaceNormal(const FVector & ECEFLocation) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619357)

<a id="sym-619452"></a>

## FEllipsoid::GeodeticSurfaceNormal

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/Ellipsoid.h, строка 29 · prototype

```
FVector FEllipsoid::GeodeticSurfaceNormal(const FGeographicCoordinates & GeographicCoordinates) const
```

[Разбор связанной реализации](symbols-0620.md#sym-619358)

<a id="sym-619453"></a>

## UGeoReferencingBFL::ToFullText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingBFL.h, строка 21 · prototype

```
FText UGeoReferencingBFL::ToFullText(FVector & CartesianCoordinates,int32 IntegralDigits=3)
```

[Разбор связанной реализации](symbols-0620.md#sym-619359)

Комментарий исходника

```
Converts a LargeCoordinates value to localized formatted text, in the form 'X= Y= Z='
```

<a id="sym-619454"></a>

## UGeoReferencingBFL::ToCompactText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingBFL.h, строка 27 · prototype

```
FText UGeoReferencingBFL::ToCompactText(FVector & CartesianCoordinates,int32 IntegralDigits=3)
```

[Разбор связанной реализации](symbols-0620.md#sym-619360)

Комментарий исходника

```
Converts a LargeCoordinates value to formatted text, in the form '(X, Y, Z)'
```

<a id="sym-619455"></a>

## UGeoReferencingBFL::ToSeparateTexts

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingBFL.h, строка 33 · prototype

```
void UGeoReferencingBFL::ToSeparateTexts(FVector & CartesianCoordinates,FText & OutX,FText & OutY,FText & OutZ,int32 IntegralDigits=3)
```

[Разбор связанной реализации](symbols-0620.md#sym-619361)

Комментарий исходника

```
Converts a LargeCoordinates value to 3 separate text values
```

<a id="sym-619456"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingModule.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGeoReferencing,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-619457"></a>

## FGeoReferencingModule::FGeoReferencingModule

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingModule.h, строка 16 · prototype

```
FGeoReferencingModule::FGeoReferencingModule()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619458"></a>

## FGeoReferencingModule::StartupModule

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingModule.h, строка 18 · prototype

```
void FGeoReferencingModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-619459"></a>

## AGeoReferencingSystem::AGeoReferencingSystem

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 44 · prototype

```
AGeoReferencingSystem::AGeoReferencingSystem(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

Реализация для этой записи пока не установлена.

<a id="sym-619460"></a>

## AGeoReferencingSystem::PostLoad

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 46 · prototype

```
void AGeoReferencingSystem::PostLoad()
```

[Разбор связанной реализации](symbols-0620.md#sym-619373)

<a id="sym-619461"></a>

## AGeoReferencingSystem::PostActorCreated

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 47 · prototype

```
void AGeoReferencingSystem::PostActorCreated()
```

[Разбор связанной реализации](symbols-0620.md#sym-619374)

<a id="sym-619462"></a>

## AGeoReferencingSystem::BeginDestroy

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 48 · prototype

```
void AGeoReferencingSystem::BeginDestroy()
```

[Разбор связанной реализации](symbols-0620.md#sym-619376)

<a id="sym-619463"></a>

## AGeoReferencingSystem::GetGeoReferencingSystem

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 51 · prototype

```
AGeoReferencingSystem * AGeoReferencingSystem::GetGeoReferencingSystem(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0620.md#sym-619366)

<a id="sym-619464"></a>

## AGeoReferencingSystem::K2_EngineToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 63 · function

```
void AGeoReferencingSystem::K2_EngineToProjected(const FVector & EngineCoordinates,FVector & ProjectedCoordinates)
```

Передаёт управление EngineToProjected с аргументами EngineCoordinates, ProjectedCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 63–63

```
63 Вызывает EngineToProjected(EngineCoordinates, ProjectedCoordinates)
```

<a id="sym-619465"></a>

## AGeoReferencingSystem::K2_ProjectedToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 69 · function

```
void AGeoReferencingSystem::K2_ProjectedToEngine(const FVector & ProjectedCoordinates,FVector & EngineCoordinates)
```

Передаёт управление ProjectedToEngine с аргументами ProjectedCoordinates, EngineCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает ProjectedToEngine(ProjectedCoordinates, EngineCoordinates)
```

<a id="sym-619466"></a>

## AGeoReferencingSystem::K2_EngineToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 77 · function

```
void AGeoReferencingSystem::K2_EngineToECEF(const FVector & EngineCoordinates,FVector & ECEFCoordinates)
```

Передаёт управление EngineToECEF с аргументами EngineCoordinates, ECEFCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает EngineToECEF(EngineCoordinates, ECEFCoordinates)
```

<a id="sym-619467"></a>

## AGeoReferencingSystem::K2_ECEFToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 83 · function

```
void AGeoReferencingSystem::K2_ECEFToEngine(const FVector & ECEFCoordinates,FVector & EngineCoordinates)
```

Передаёт управление ECEFToEngine с аргументами ECEFCoordinates, EngineCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает ECEFToEngine(ECEFCoordinates, EngineCoordinates)
```

<a id="sym-619468"></a>

## AGeoReferencingSystem::K2_ProjectedToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 91 · function

```
void AGeoReferencingSystem::K2_ProjectedToGeographic(const FVector & ProjectedCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

Передаёт управление ProjectedToGeographic с аргументами ProjectedCoordinates, GeographicCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает ProjectedToGeographic(ProjectedCoordinates, GeographicCoordinates)
```

<a id="sym-619469"></a>

## AGeoReferencingSystem::K2_GeographicToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 97 · function

```
void AGeoReferencingSystem::K2_GeographicToProjected(const FGeographicCoordinates & GeographicCoordinates,FVector & ProjectedCoordinates)
```

Передаёт управление GeographicToProjected с аргументами GeographicCoordinates, ProjectedCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 97–97

```
97 Вызывает GeographicToProjected(GeographicCoordinates, ProjectedCoordinates)
```

<a id="sym-619470"></a>

## AGeoReferencingSystem::K2_ProjectedToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 105 · function

```
void AGeoReferencingSystem::K2_ProjectedToECEF(const FVector & ProjectedCoordinates,FVector & ECEFCoordinates)
```

Передаёт управление ProjectedToECEF с аргументами ProjectedCoordinates, ECEFCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает ProjectedToECEF(ProjectedCoordinates, ECEFCoordinates)
```

<a id="sym-619471"></a>

## AGeoReferencingSystem::K2_ECEFToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 111 · function

```
void AGeoReferencingSystem::K2_ECEFToProjected(const FVector & ECEFCoordinates,FVector & ProjectedCoordinates)
```

Передаёт управление ECEFToProjected с аргументами ECEFCoordinates, ProjectedCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает ECEFToProjected(ECEFCoordinates, ProjectedCoordinates)
```

<a id="sym-619472"></a>

## AGeoReferencingSystem::K2_GeographicToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 119 · function

```
void AGeoReferencingSystem::K2_GeographicToECEF(const FGeographicCoordinates & GeographicCoordinates,FVector & ECEFCoordinates)
```

Передаёт управление GeographicToECEF с аргументами GeographicCoordinates, ECEFCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает GeographicToECEF(GeographicCoordinates, ECEFCoordinates)
```

<a id="sym-619473"></a>

## AGeoReferencingSystem::K2_ECEFToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 125 · function

```
void AGeoReferencingSystem::K2_ECEFToGeographic(const FVector & ECEFCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

Передаёт управление ECEFToGeographic с аргументами ECEFCoordinates, GeographicCoordinates. Сам вызов записан как отдельная инструкция.

AST · строки 125–125

```
125 Вызывает ECEFToGeographic(ECEFCoordinates, GeographicCoordinates)
```

<a id="sym-619474"></a>

## AGeoReferencingSystem::K2_GetENUVectorsAtProjectedLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 133 · function

```
void AGeoReferencingSystem::K2_GetENUVectorsAtProjectedLocation(const FVector & ProjectedCoordinates,FVector & East,FVector & North,FVector & Up)
```

Передаёт управление GetENUVectorsAtProjectedLocation с аргументами ProjectedCoordinates, East, North, Up. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает GetENUVectorsAtProjectedLocation(ProjectedCoordinates, East, North, Up)
```

<a id="sym-619475"></a>

## AGeoReferencingSystem::K2_GetENUVectorsAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 139 · function

```
void AGeoReferencingSystem::K2_GetENUVectorsAtECEFLocation(const FVector & ECEFCoordinates,FVector & East,FVector & North,FVector & Up)
```

Передаёт управление GetENUVectorsAtECEFLocation с аргументами ECEFCoordinates, East, North, Up. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает GetENUVectorsAtECEFLocation(ECEFCoordinates, East, North, Up)
```

<a id="sym-619476"></a>

## AGeoReferencingSystem::K2_GetECEFENUVectorsAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 145 · function

```
void AGeoReferencingSystem::K2_GetECEFENUVectorsAtECEFLocation(const FVector & ECEFCoordinates,FVector & ECEFEast,FVector & ECEFNorth,FVector & ECEFUp)
```

Передаёт управление GetECEFENUVectorsAtECEFLocation с аргументами ECEFCoordinates, ECEFEast, ECEFNorth, ECEFUp. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает GetECEFENUVectorsAtECEFLocation(ECEFCoordinates, ECEFEast, ECEFNorth, ECEFUp)
```

<a id="sym-619477"></a>

## AGeoReferencingSystem::K2_GetTangentTransformAtProjectedLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 151 · function

```
FTransform AGeoReferencingSystem::K2_GetTangentTransformAtProjectedLocation(const FVector & ProjectedCoordinates)
```

Возвращает результат GetTangentTransformAtProjectedLocation с аргументами ProjectedCoordinates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает GetTangentTransformAtProjectedLocation(ProjectedCoordinates)
```

<a id="sym-619478"></a>

## AGeoReferencingSystem::K2_GetTangentTransformAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 157 · function

```
FTransform AGeoReferencingSystem::K2_GetTangentTransformAtECEFLocation(const FVector & ECEFCoordinates)
```

Возвращает результат GetTangentTransformAtECEFLocation с аргументами ECEFCoordinates. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает GetTangentTransformAtECEFLocation(ECEFCoordinates)
```

<a id="sym-619479"></a>

## AGeoReferencingSystem::EngineToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 168 · prototype

```
void AGeoReferencingSystem::EngineToProjected(const FVector & EngineCoordinates,FVector & ProjectedCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619377)

Комментарий исходника

```
Convert a Vector expressed in ENGINE space to the PROJECTED CRS
```

<a id="sym-619480"></a>

## AGeoReferencingSystem::ProjectedToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 173 · prototype

```
void AGeoReferencingSystem::ProjectedToEngine(const FVector & ProjectedCoordinates,FVector & EngineCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619378)

Комментарий исходника

```
Convert a Vector expressed in PROJECTED CRS to ENGINE space
```

<a id="sym-619481"></a>

## AGeoReferencingSystem::EngineToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 180 · prototype

```
void AGeoReferencingSystem::EngineToECEF(const FVector & EngineCoordinates,FVector & ECEFCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619379)

Комментарий исходника

```
Convert a Vector expressed in ENGINE space to the ECEF CRS
```

<a id="sym-619482"></a>

## AGeoReferencingSystem::ECEFToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 185 · prototype

```
void AGeoReferencingSystem::ECEFToEngine(const FVector & ECEFCoordinates,FVector & EngineCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619380)

Комментарий исходника

```
Convert a Vector expressed in ECEF CRS to ENGINE space
```

<a id="sym-619483"></a>

## AGeoReferencingSystem::EngineToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 193 · prototype

```
void AGeoReferencingSystem::EngineToGeographic(const FVector & EngineCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619381)

Комментарий исходника

```
Convert a Vector expressed in ENGINE space to the GEOGRAPHIC CRS
```

<a id="sym-619484"></a>

## AGeoReferencingSystem::GeographicToEngine

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 199 · prototype

```
void AGeoReferencingSystem::GeographicToEngine(const FGeographicCoordinates & GeographicCoordinates,FVector & EngineCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619382)

Комментарий исходника

```
Convert a Vector expressed in GEOGRAPHIC CRS to ENGINE space
```

<a id="sym-619485"></a>

## AGeoReferencingSystem::ProjectedToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 207 · prototype

```
void AGeoReferencingSystem::ProjectedToGeographic(const FVector & ProjectedCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619383)

Комментарий исходника

```
Convert a Coordinate expressed in PROJECTED CRS to GEOGRAPHIC CRS
```

<a id="sym-619486"></a>

## AGeoReferencingSystem::GeographicToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 212 · prototype

```
void AGeoReferencingSystem::GeographicToProjected(const FGeographicCoordinates & GeographicCoordinates,FVector & ProjectedCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619384)

Комментарий исходника

```
Convert a Coordinate expressed in GEOGRAPHIC CRS to PROJECTED CRS
```

<a id="sym-619487"></a>

## AGeoReferencingSystem::ProjectedToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 219 · prototype

```
void AGeoReferencingSystem::ProjectedToECEF(const FVector & ProjectedCoordinates,FVector & ECEFCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619385)

Комментарий исходника

```
Convert a Coordinate expressed in PROJECTED CRS to ECEF CRS
```

<a id="sym-619488"></a>

## AGeoReferencingSystem::ECEFToProjected

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 224 · prototype

```
void AGeoReferencingSystem::ECEFToProjected(const FVector & ECEFCoordinates,FVector & ProjectedCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619386)

Комментарий исходника

```
Convert a Coordinate expressed in ECEF CRS to PROJECTED CRS
```

<a id="sym-619489"></a>

## AGeoReferencingSystem::GeographicToECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 231 · prototype

```
void AGeoReferencingSystem::GeographicToECEF(const FGeographicCoordinates & GeographicCoordinates,FVector & ECEFCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619387)

Комментарий исходника

```
Convert a Coordinate expressed in GEOGRAPHIC CRS to ECEF CRS
```

<a id="sym-619490"></a>

## AGeoReferencingSystem::ECEFToGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 236 · prototype

```
void AGeoReferencingSystem::ECEFToGeographic(const FVector & ECEFCoordinates,FGeographicCoordinates & GeographicCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619388)

Комментарий исходника

```
Convert a Coordinate expressed in ECEF CRS to GEOGRAPHIC CRS
```

<a id="sym-619491"></a>

## AGeoReferencingSystem::GetENUVectorsAtEngineLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 244 · prototype

```
void AGeoReferencingSystem::GetENUVectorsAtEngineLocation(const FVector & EngineCoordinates,FVector & East,FVector & North,FVector & Up)
```

[Разбор связанной реализации](symbols-0620.md#sym-619389)

Комментарий исходника

```
Get the East North Up vectors at a specific location
```

<a id="sym-619492"></a>

## AGeoReferencingSystem::GetENUVectorsAtProjectedLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 249 · prototype

```
void AGeoReferencingSystem::GetENUVectorsAtProjectedLocation(const FVector & ProjectedCoordinates,FVector & East,FVector & North,FVector & Up)
```

[Разбор связанной реализации](symbols-0620.md#sym-619390)

Комментарий исходника

```
Get the East North Up vectors at a specific location
```

<a id="sym-619493"></a>

## AGeoReferencingSystem::GetENUVectorsAtGeographicLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 255 · prototype

```
void AGeoReferencingSystem::GetENUVectorsAtGeographicLocation(const FGeographicCoordinates & GeographicCoordinates,FVector & East,FVector & North,FVector & Up)
```

[Разбор связанной реализации](symbols-0620.md#sym-619391)

Комментарий исходника

```
Get the East North Up vectors at a specific location
```

<a id="sym-619494"></a>

## AGeoReferencingSystem::GetENUVectorsAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 260 · prototype

```
void AGeoReferencingSystem::GetENUVectorsAtECEFLocation(const FVector & ECEFCoordinates,FVector & East,FVector & North,FVector & Up)
```

[Разбор связанной реализации](symbols-0620.md#sym-619392)

Комментарий исходника

```
Get the East North Up vectors at a specific location
```

<a id="sym-619495"></a>

## AGeoReferencingSystem::GetECEFENUVectorsAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 265 · prototype

```
void AGeoReferencingSystem::GetECEFENUVectorsAtECEFLocation(const FVector & ECEFCoordinates,FVector & ECEFEast,FVector & ECEFNorth,FVector & ECEFUp)
```

[Разбор связанной реализации](symbols-0620.md#sym-619393)

Комментарий исходника

```
Get the East North Up vectors at a specific location - Not in engine frame, but in pure ECEF Frame !
```

<a id="sym-619496"></a>

## AGeoReferencingSystem::GetTangentTransformAtEngineLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 271 · prototype

```
FTransform AGeoReferencingSystem::GetTangentTransformAtEngineLocation(const FVector & EngineCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619394)

Комментарий исходника

```
Get the the transform to locate an object tangent to Ellipsoid at a specific location
```

<a id="sym-619497"></a>

## AGeoReferencingSystem::GetTangentTransformAtProjectedLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 276 · prototype

```
FTransform AGeoReferencingSystem::GetTangentTransformAtProjectedLocation(const FVector & ProjectedCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619395)

Комментарий исходника

```
Get the the transform to locate an object tangent to Ellipsoid at a specific location
```

<a id="sym-619498"></a>

## AGeoReferencingSystem::GetTangentTransformAtGeographicLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 282 · prototype

```
FTransform AGeoReferencingSystem::GetTangentTransformAtGeographicLocation(const FGeographicCoordinates & GeographicCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619396)

Комментарий исходника

```
Get the the transform to locate an object tangent to Ellipsoid at a specific location
```

<a id="sym-619499"></a>

## AGeoReferencingSystem::GetTangentTransformAtECEFLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 287 · prototype

```
FTransform AGeoReferencingSystem::GetTangentTransformAtECEFLocation(const FVector & ECEFCoordinates)
```

[Разбор связанной реализации](symbols-0620.md#sym-619397)

Комментарий исходника

```
Get the the transform to locate an object tangent to Ellipsoid at a specific location
```

<a id="sym-619500"></a>

## AGeoReferencingSystem::GetPlanetCenterTransform

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 293 · prototype

```
FTransform AGeoReferencingSystem::GetPlanetCenterTransform()
```

[Разбор связанной реализации](symbols-0620.md#sym-619398)

Комментарий исходника

```
Set this transform to an Ellipsoid to have it positioned tangent to the origin.
```

<a id="sym-619501"></a>

## AGeoReferencingSystem::IsCRSStringValid

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 301 · prototype

```
bool AGeoReferencingSystem::IsCRSStringValid(FString CRSString,FString & Error)
```

[Разбор связанной реализации](symbols-0620.md#sym-619399)

Комментарий исходника

```
Check if the string corresponds to a valid CRS descriptor
```

<a id="sym-619502"></a>

## AGeoReferencingSystem::GetGeographicEllipsoidMaxRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 310 · prototype

```
double AGeoReferencingSystem::GetGeographicEllipsoidMaxRadius()
```

[Разбор связанной реализации](symbols-0620.md#sym-619400)

Комментарий исходника

```
Find the underlying Geographic CRS Ellipsoid and return its maximum radius
```

<a id="sym-619503"></a>

## AGeoReferencingSystem::GetGeographicEllipsoidMinRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 315 · prototype

```
double AGeoReferencingSystem::GetGeographicEllipsoidMinRadius()
```

[Разбор связанной реализации](symbols-0620.md#sym-619401)

Комментарий исходника

```
Find the underlying Geographic CRS Ellipsoid and return its minimum radius
```

<a id="sym-619504"></a>

## AGeoReferencingSystem::GetProjectedEllipsoidMaxRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 321 · prototype

```
double AGeoReferencingSystem::GetProjectedEllipsoidMaxRadius()
```

[Разбор связанной реализации](symbols-0620.md#sym-619402)

Комментарий исходника

```
Find the underlying Projected CRS Ellipsoid and return its maximum radius
```

<a id="sym-619505"></a>

## AGeoReferencingSystem::GetProjectedEllipsoidMinRadius

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 326 · prototype

```
double AGeoReferencingSystem::GetProjectedEllipsoidMinRadius()
```

[Разбор связанной реализации](symbols-0620.md#sym-619403)

Комментарий исходника

```
Find the underlying Projected CRS Ellipsoid and return its minimum radius
```

<a id="sym-619506"></a>

## AGeoReferencingSystem::ApplySettings

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 336 · prototype

```
void AGeoReferencingSystem::ApplySettings()
```

[Разбор связанной реализации](symbols-0620.md#sym-619405)

Комментарий исходника

```
In case you want to change the Origin or CRS definition properties during application execution, you need to call this function to update the internal transformation cache.
Note this is not a recommended practice, because it will not move the level actors accordingly.
Can be useful though if you rebase your actors yourself, or if you want to change one CRS used for displaying coordinates.
```

<a id="sym-619507"></a>

## AGeoReferencingSystem::PostEditChangeProperty

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 425 · prototype

```
void AGeoReferencingSystem::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0620.md#sym-619411)

<a id="sym-619508"></a>

## AGeoReferencingSystem::Initialize

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeoReferencingSystem.h, строка 429 · prototype

```
void AGeoReferencingSystem::Initialize()
```

[Разбор связанной реализации](symbols-0620.md#sym-619375)

<a id="sym-619509"></a>

## FGeographicCoordinates::GENERATED_USTRUCT_BODY

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 14 · prototype

```
FGeographicCoordinates::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-619510"></a>

## FGeographicCoordinates::FGeographicCoordinates

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 19 · prototype

```
FGeographicCoordinates::FGeographicCoordinates(double InLongitude,double InLatitude,double InAltitude)
```

[Разбор связанной реализации](symbols-0620.md#sym-619413)

<a id="sym-619511"></a>

## FGeographicCoordinates::FGeographicCoordinates

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 20 · prototype

```
FGeographicCoordinates::FGeographicCoordinates(const FVector & LatLongAltVector)
```

[Разбор связанной реализации](symbols-0620.md#sym-619414)

<a id="sym-619512"></a>

## FGeographicCoordinates::ToFullText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 29 · prototype

```
FText FGeographicCoordinates::ToFullText(int32 IntegralDigitsLatLon=8,int32 IntegralDigitsAlti=2,bool bAsDMS=false)
```

[Разбор связанной реализации](symbols-0620.md#sym-619415)

<a id="sym-619513"></a>

## FGeographicCoordinates::ToCompactText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 30 · prototype

```
FText FGeographicCoordinates::ToCompactText(int32 IntegralDigitsLatLon=8,int32 IntegralDigitsAlti=2,bool bAsDMS=false)
```

[Разбор связанной реализации](symbols-0620.md#sym-619416)

<a id="sym-619514"></a>

## FGeographicCoordinates::ToSeparateTexts

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 31 · prototype

```
void FGeographicCoordinates::ToSeparateTexts(FText & OutLatitude,FText & OutLongitude,FText & OutAltitude,int32 IntegralDigitsLatLon=8,int32 IntegralDigitsAlti=2,bool bAsDMS=false)
```

[Разбор связанной реализации](symbols-0620.md#sym-619417)

<a id="sym-619515"></a>

## FGeographicCoordinates::AsAngle

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 34 · prototype

```
FText FGeographicCoordinates::AsAngle(double Val,const FNumberFormattingOptions * const Options=NULL,bool bAsDMS=false)
```

[Разбор связанной реализации](symbols-0620.md#sym-619418)

<a id="sym-619516"></a>

## UGeographicCoordinatesFunctionLibrary::ToFullText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 46 · function

```
FText UGeographicCoordinatesFunctionLibrary::ToFullText(FGeographicCoordinates & GeographicCoordinates,int32 IntegralDigitsLatLon=8,int32 IntegralDigitsAlti=2,bool bAsDMS=false)
```

Возвращает результат GeographicCoordinates.ToFullText с аргументами IntegralDigitsLatLon, IntegralDigitsAlti, bAsDMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GeographicCoordinates.ToFullText(IntegralDigitsLatLon, IntegralDigitsAlti, bAsDMS)
```

<a id="sym-619517"></a>

## UGeographicCoordinatesFunctionLibrary::ToCompactText

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 55 · function

```
FText UGeographicCoordinatesFunctionLibrary::ToCompactText(FGeographicCoordinates & GeographicCoordinates,int32 IntegralDigitsLatLon=8,int32 IntegralDigitsAlti=2,bool bAsDMS=false)
```

Возвращает результат GeographicCoordinates.ToCompactText с аргументами IntegralDigitsLatLon, IntegralDigitsAlti, bAsDMS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает GeographicCoordinates.ToCompactText(IntegralDigitsLatLon, IntegralDigitsAlti, bAsDMS)
```

<a id="sym-619518"></a>

## UGeographicCoordinatesFunctionLibrary::ToSeparateTexts

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 64 · function

```
void UGeographicCoordinatesFunctionLibrary::ToSeparateTexts(FGeographicCoordinates & GeographicCoordinates,FText & OutLatitude,FText & OutLongitude,FText & OutAltitude,int32 IntegralDigitsLatLon=8,int32 IntegralDigitsAlti=2,bool bAsDMS=false)
```

Передаёт управление GeographicCoordinates.ToSeparateTexts с аргументами OutLatitude, OutLongitude, OutAltitude, IntegralDigitsLatLon, IntegralDigitsAlti, bAsDMS. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает GeographicCoordinates.ToSeparateTexts(OutLatitude, OutLongitude, OutAltitude, IntegralDigitsLatLon, IntegralDigitsAlti, bAsDMS)
```

<a id="sym-619519"></a>

## UGeographicCoordinatesFunctionLibrary::MakeGeographicCoordinates

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 75 · function

```
FGeographicCoordinates UGeographicCoordinatesFunctionLibrary::MakeGeographicCoordinates(const FVector & LatLongAltVector)
```

Возвращает результат FGeographicCoordinates с аргументами LatLongAltVector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает FGeographicCoordinates(LatLongAltVector)
```

<a id="sym-619520"></a>

## UGeographicCoordinatesFunctionLibrary::ToLatLongAltVector

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/GeographicCoordinates.h, строка 84 · function

```
void UGeographicCoordinatesFunctionLibrary::ToLatLongAltVector(FGeographicCoordinates & GeographicCoordinates,FVector & OutLatLongAltVector)
```

AST · строки 84–87

```
86 Записывает в OutLatLongAltVector значение FVector(GeographicCoordinates.Latitude, GeographicCoordinates.Longitude, GeographicCoordinates.Altitude)
```

<a id="sym-619521"></a>

## ARoundPlanetPawn::ARoundPlanetPawn

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 25 · prototype

```
ARoundPlanetPawn::ARoundPlanetPawn()
```

[Разбор связанной реализации](symbols-0620.md#sym-619419)

<a id="sym-619522"></a>

## ARoundPlanetPawn::FlyToLocationECEF

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 147 · prototype

```
void ARoundPlanetPawn::FlyToLocationECEF(const FVector & ECEFDestination,double YawAtDestination,double PitchAtDestination,bool CanInterruptByMoving)
```

[Разбор связанной реализации](symbols-0620.md#sym-619420)

Комментарий исходника

```
Begin a smooth camera flight to the given ECEF destination such that the camera ends at the specified yaw and pitch.
The flight can be enforced or canceled if the user moves the pawn
```

<a id="sym-619523"></a>

## ARoundPlanetPawn::FlyToLocationGeographic

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 154 · prototype

```
void ARoundPlanetPawn::FlyToLocationGeographic(const FGeographicCoordinates & GeographicDestination,double YawAtDestination,double PitchAtDestination,bool CanInterruptByMoving)
```

[Разбор связанной реализации](symbols-0620.md#sym-619421)

Комментарий исходника

```
Begin a smooth camera flight to the given Latitude/Longitude destination such that the camera ends at the specified yaw and pitch.
The flight can be enforced or canceled if the user moves the pawn
```

<a id="sym-619524"></a>

## ARoundPlanetPawn::FlyToLocationLatitudeLongitudeAltitude

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 161 · prototype

```
void ARoundPlanetPawn::FlyToLocationLatitudeLongitudeAltitude(const double & InLatitude,const double & InLongitude,const double & InAltitude,double YawAtDestination,double PitchAtDestination,bool CanInterruptByMoving)
```

[Разбор связанной реализации](symbols-0620.md#sym-619422)

Комментарий исходника

```
Begin a smooth camera flight to the given Latitude/Longitude destination such that the camera ends at the specified yaw and pitch.
The flight can be enforced or canceled if the user moves the pawn
```

<a id="sym-619525"></a>

## ARoundPlanetPawn::InterruptFlyToLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 167 · prototype

```
void ARoundPlanetPawn::InterruptFlyToLocation()
```

[Разбор связанной реализации](symbols-0620.md#sym-619423)

Комментарий исходника

```
Stop the current Fly To Location motion
```

<a id="sym-619526"></a>

## ARoundPlanetPawn::ResetSpeedScalar

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 173 · function

```
void ARoundPlanetPawn::ResetSpeedScalar()
```

Выполняет присваивание SpeedScalar из 1.0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 173–173

```
173 Записывает в SpeedScalar значение 1.0
```

<a id="sym-619527"></a>

## ARoundPlanetPawn::IncreaseSpeedScalar

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 179 · function

```
void ARoundPlanetPawn::IncreaseSpeedScalar()
```

AST · строки 179–179

```
179 Обновляет SpeedScalar операцией *= с SpeedScalarIncrement
```

<a id="sym-619528"></a>

## ARoundPlanetPawn::DecreaseSpeedScalar

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 185 · function

```
void ARoundPlanetPawn::DecreaseSpeedScalar()
```

AST · строки 185–185

```
185 Обновляет SpeedScalar операцией /= с SpeedScalarIncrement
```

<a id="sym-619529"></a>

## ARoundPlanetPawn::OnConstruction

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 189 · prototype

```
void ARoundPlanetPawn::OnConstruction(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-0620.md#sym-619424)

<a id="sym-619530"></a>

## ARoundPlanetPawn::BeginPlay

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 191 · prototype

```
void ARoundPlanetPawn::BeginPlay()
```

[Разбор связанной реализации](symbols-0620.md#sym-619425)

<a id="sym-619531"></a>

## ARoundPlanetPawn::Tick

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 193 · prototype

```
void ARoundPlanetPawn::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0620.md#sym-619426)

<a id="sym-619532"></a>

## ARoundPlanetPawn::MoveForward

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 200 · prototype

```
void ARoundPlanetPawn::MoveForward(float Val)
```

[Разбор связанной реализации](symbols-0620.md#sym-619427)

Комментарий исходника

```
Input callback to move forward in local space (or backward if Val is negative).
@param Val Amount of movement in the forward direction (or backward if negative).
@see APawn::AddMovementInput()
```

<a id="sym-619533"></a>

## ARoundPlanetPawn::MoveRight

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 207 · prototype

```
void ARoundPlanetPawn::MoveRight(float Val)
```

[Разбор связанной реализации](symbols-0620.md#sym-619428)

Комментарий исходника

```
Input callback to strafe right in local space (or left if Val is negative).
@param Val Amount of movement in the right direction (or left if negative).
@see APawn::AddMovementInput()
```

<a id="sym-619534"></a>

## ARoundPlanetPawn::MoveUp_World

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 214 · prototype

```
void ARoundPlanetPawn::MoveUp_World(float Val)
```

[Разбор связанной реализации](symbols-0620.md#sym-619429)

Комментарий исходника

```
Input callback to move up in world space (or down if Val is negative).
@param Val Amount of movement in the world up direction (or down if negative).
@see APawn::AddMovementInput()
```

<a id="sym-619535"></a>

## ARoundPlanetPawn::GetViewRotation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 220 · prototype

```
FRotator ARoundPlanetPawn::GetViewRotation() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619430)

Комментарий исходника

```
Don't return the controller rotation but a transformed rotation to consider planet roundness.
```

<a id="sym-619536"></a>

## ARoundPlanetPawn::GetBaseAimRotation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 225 · prototype

```
FRotator ARoundPlanetPawn::GetBaseAimRotation() const
```

[Разбор связанной реализации](symbols-0620.md#sym-619431)

Комментарий исходника

```
Don't return the controller rotation but a transformed rotation to consider planet roundness.
```

<a id="sym-619537"></a>

## ARoundPlanetPawn::SetupPlayerInputComponent

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 230 · prototype

```
void ARoundPlanetPawn::SetupPlayerInputComponent(UInputComponent * InInputComponent)
```

[Разбор связанной реализации](symbols-0620.md#sym-619432)

Комментарий исходника

```
Adds to the default pawn the Mouse Wheel inputs to tune the speed scalar
```

<a id="sym-619538"></a>

## ARoundPlanetPawn::UpdateMotionObjectsCache

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 242 · prototype

```
void ARoundPlanetPawn::UpdateMotionObjectsCache(bool ForceUpdate=false)
```

[Разбор связанной реализации](symbols-0620.md#sym-619435)

Комментарий исходника

```
In order to limit computations, we keep a cache for some values : TangentTransform, ENU, Altitude, HAT
They are updated each time the pawn travels more than CacheUpdateThresholdSq (In UE Units). 
if not HAT is found, we retry each tick.
```

<a id="sym-619539"></a>

## ARoundPlanetPawn::HandleMotionSpeed

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 246 · prototype

```
void ARoundPlanetPawn::HandleMotionSpeed()
```

[Разбор связанной реализации](symbols-0620.md#sym-619434)

Комментарий исходника

```
Updates the Movement Component Speed and Inertia based on the speed scalar changes.
```

<a id="sym-619540"></a>

## ARoundPlanetPawn::ProcessFlyToLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/RoundPlanetPawn.h, строка 250 · prototype

```
void ARoundPlanetPawn::ProcessFlyToLocation(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0620.md#sym-619433)

Комментарий исходника

```
When flying to a specific location, this function computes at each tick the Planet-relative trajectory.
```

<a id="sym-619541"></a>

## FUFSProj::Open

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 13 · prototype

```
PROJ_FILE_HANDLE * FUFSProj::Open(PJ_CONTEXT * ctx,const char * filename,PROJ_OPEN_ACCESS access,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619436)

<a id="sym-619542"></a>

## FUFSProj::Read

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 14 · prototype

```
size_t FUFSProj::Read(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,void * buffer,size_t sizeBytes,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619437)

<a id="sym-619543"></a>

## FUFSProj::Write

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 15 · prototype

```
size_t FUFSProj::Write(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,const void * buffer,size_t sizeBytes,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619438)

<a id="sym-619544"></a>

## FUFSProj::Seek

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 16 · prototype

```
int FUFSProj::Seek(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,long long offset,int whence,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619439)

<a id="sym-619545"></a>

## FUFSProj::Tell

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 17 · prototype

```
unsigned long long FUFSProj::Tell(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619440)

<a id="sym-619546"></a>

## FUFSProj::Close

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 18 · prototype

```
void FUFSProj::Close(PJ_CONTEXT * ctx,PROJ_FILE_HANDLE * handle,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619441)

<a id="sym-619547"></a>

## FUFSProj::Exists

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 19 · prototype

```
int FUFSProj::Exists(PJ_CONTEXT * ctx,const char * filename,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619442)

<a id="sym-619548"></a>

## FUFSProj::MkDir

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 20 · prototype

```
int FUFSProj::MkDir(PJ_CONTEXT * ctx,const char * filename,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619443)

<a id="sym-619549"></a>

## FUFSProj::Unlink

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 21 · prototype

```
int FUFSProj::Unlink(PJ_CONTEXT * ctx,const char * filename,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619444)

<a id="sym-619550"></a>

## FUFSProj::Rename

Plugins/Runtime/GeoReferencing/Source/GeoReferencing/Public/UFSProjSupport.h, строка 22 · prototype

```
int FUFSProj::Rename(PJ_CONTEXT * ctx,const char * oldPath,const char * newPath,void * user_data)
```

[Разбор связанной реализации](symbols-0620.md#sym-619445)

<a id="sym-619551"></a>

## FGeoReferencingEditorModule::StartupModule

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Private/GeoReferencingEditor.cpp, строка 16 · function

```
void FGeoReferencingEditorModule::StartupModule()
```

AST · строки 16–27

```
18 Объявляет — FString RootDir = IPluginManager::Get().FindPlugin(TEXT("GeoReferencing"))->GetBaseDir() / TEXT("Resources");
20 Записывает в StyleSet значение MakeUnique<FSlateStyleSet>(FName(TEXT("GeoReferencingStyle")))
21 Вызывает StyleSet->SetContentRoot(RootDir)
23 Вызывает StyleSet->Set("ClassIcon.GeoReferencingSystem", new IMAGE_BRUSH("GeoReferencingSystem_16x", FVector2D(16.0f, 16.0f)))
24 Вызывает StyleSet->Set("ClassThumbnail.GeoReferencingSystem", new IMAGE_BRUSH("GeoReferencingSystem_64x", FVector2D(64.0f, 64.0f)))
26 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-619552"></a>

## FGeoReferencingEditorModule::ShutdownModule

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Private/GeoReferencingEditor.cpp, строка 29 · function

```
void FGeoReferencingEditorModule::ShutdownModule()
```

AST · строки 29–33

```
31 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
32 Вызывает StyleSet.Reset()
```

<a id="sym-619553"></a>

## UGeoReferencingEditorBPLibrary::GetViewportCursorLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Private/GeoReferencingEditorBPLibrary.cpp, строка 9 · function

```
void UGeoReferencingEditorBPLibrary::GetViewportCursorLocation(bool & Focused,FVector2D & Location)
```

AST · строки 9–22

```
11 Записывает в Focused значение false
12 Записывает в Location значение FVector2D(-1, -1)
14 Если (GCurrentLevelEditingViewportClient != nullptr && GCurrentLevelEditingViewportClient->Viewport->HasFocus())
16   Объявляет — FViewportCursorLocation cursor = GCurrentLevelEditingViewportClient->GetCursorWorldLocationFromMousePos();
17   Объявляет — FIntPoint pos = cursor.GetCursorPos();
18   Записывает в Location.X значение pos.X
19   Записывает в Location.Y значение pos.Y
20   Записывает в Focused значение true
```

<a id="sym-619554"></a>

## UGeoReferencingEditorBPLibrary::GetViewportCursorInformation

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Private/GeoReferencingEditorBPLibrary.cpp, строка 24 · function

```
void UGeoReferencingEditorBPLibrary::GetViewportCursorInformation(bool & Focused,FVector2D & ScreenLocation,FVector & WorldLocation,FVector & WorldDirection)
```

AST · строки 24–42

```
26 Записывает в Focused значение false
27 Записывает в ScreenLocation значение FVector2D(-1, -1)
28 Записывает в WorldLocation значение FVector::ZeroVector
29 Записывает в WorldDirection значение FVector::ZeroVector
31 Если (GCurrentLevelEditingViewportClient != nullptr && GCurrentLevelEditingViewportClient->Viewport->HasFocus())
33   Объявляет — FViewportCursorLocation cursorWL = GCurrentLevelEditingViewportClient->GetCursorWorldLocationFromMousePos();
35   Объявляет — FIntPoint pos = cursorWL.GetCursorPos();
36   Записывает в ScreenLocation.X значение pos.X
37   Записывает в ScreenLocation.Y значение pos.Y
38   Записывает в WorldLocation значение cursorWL.GetOrigin()
39   Записывает в WorldDirection значение cursorWL.GetDirection()
40   Записывает в Focused значение true
```

<a id="sym-619555"></a>

## UGeoReferencingEditorBPLibrary::LineTraceViewport

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Private/GeoReferencingEditorBPLibrary.cpp, строка 44 · function

```
void UGeoReferencingEditorBPLibrary::LineTraceViewport(FVector2D & ScreenLocation,const TArray<AActor * > & ActorsToIgnore,const bool bTraceComplex,const bool bShowTrace,bool & bSuccess,FHitResult & HitResult)
```

AST · строки 44–58

```
46 Записывает в HitResult значение FHitResult()
47 Записывает в bSuccess значение false
48 Объявляет — bool bFocused;
50 Объявляет — FVector WorldLocation;
51 Объявляет — FVector WorldDirection;
52 Вызывает GetViewportCursorInformation(bFocused, ScreenLocation, WorldLocation, WorldDirection)
54 Если (bFocused)
56   Вызывает LineTrace(WorldLocation, WorldDirection, ActorsToIgnore, bTraceComplex, bShowTrace, bSuccess, HitResult)
```

<a id="sym-619556"></a>

## UGeoReferencingEditorBPLibrary::LineTrace

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Private/GeoReferencingEditorBPLibrary.cpp, строка 60 · function

```
void UGeoReferencingEditorBPLibrary::LineTrace(const FVector WorldLocation,const FVector WorldDirection,const TArray<AActor * > & ActorsToIgnore,const bool bTraceComplex,const bool bShowTrace,bool & bSuccess,FHitResult & HitResult)
```

AST · строки 60–96

```
62 Записывает в HitResult значение FHitResult()
63 Записывает в bSuccess значение false
64 Если (GWorld == nullptr)
66   Завершает вызов без значения
69 Объявляет — FVector LineCheckStart = WorldLocation;
70 Объявляет — FVector LineCheckEnd = WorldLocation + WorldDirection * 1000000000;
72 Объявляет — static const FName LineTraceSingleName(TEXT("LevelEditorLineTrace"));
73 Если (bShowTrace)
75   Записывает в GWorld->DebugDrawTraceTag значение LineTraceSingleName
77 Иначе
79   Записывает в GWorld->DebugDrawTraceTag значение NAME_None
82 Объявляет — FCollisionQueryParams CollisionParams(LineTraceSingleName);
83 Записывает в CollisionParams.bTraceComplex значение bTraceComplex
84 Записывает в CollisionParams.bReturnPhysicalMaterial значение true
85 Записывает в CollisionParams.bReturnFaceIndex значение !UPhysicsSettings::Get()->bSuppressFaceRemapTable
86 Вызывает CollisionParams.AddIgnoredActors(ActorsToIgnore)
88 Объявляет — FCollisionObjectQueryParams ObjectParams = FCollisionObjectQueryParams(ECC_WorldStatic);
89 Вызывает ObjectParams.AddObjectTypesToQuery(ECC_WorldDynamic)
90 Вызывает ObjectParams.AddObjectTypesToQuery(ECC_Pawn)
92 Если (GWorld->LineTraceSingleByObjectType(HitResult, LineCheckStart, LineCheckEnd, ObjectParams, CollisionParams))
94   Записывает в bSuccess значение true
```

<a id="sym-619557"></a>

## UGeoReferencingEditorBPLibrary::GetViewportCursorLocation

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Public/GeoReferencingEditorBPLibrary.h, строка 23 · prototype

```
void UGeoReferencingEditorBPLibrary::GetViewportCursorLocation(bool & Focused,FVector2D & ScreenLocation)
```

[Разбор связанной реализации](symbols-0620.md#sym-619553)

Комментарий исходника

```
Retrieve the Viewport-Space position of the mouse in the Level Editor Viewport. If the Level editor not are in focus it will return false.

@param	Focused			If the Level editor not are in focus it will return false.
@param	ScreenLocation	The screen location result.
```

<a id="sym-619558"></a>

## UGeoReferencingEditorBPLibrary::GetViewportCursorInformation

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Public/GeoReferencingEditorBPLibrary.h, строка 34 · prototype

```
void UGeoReferencingEditorBPLibrary::GetViewportCursorInformation(bool & Focused,FVector2D & ScreenLocation,FVector & WorldLocation,FVector & WorldDirection)
```

[Разбор связанной реализации](symbols-0620.md#sym-619554)

Комментарий исходника

```
Retrieve information about the viewport under the mouse cursor.

@param	Focused			If the Level editor not are in focus it will return false.
@param	ScreenLocation	Viewport-Space position of cursor.
@param	WorldLocation	Location of viewport origin (camera) in world space.
@param	WorldDirection	Direction of viewport (camera) in world space.
```

<a id="sym-619559"></a>

## UGeoReferencingEditorBPLibrary::LineTraceViewport

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Public/GeoReferencingEditorBPLibrary.h, строка 47 · prototype

```
void UGeoReferencingEditorBPLibrary::LineTraceViewport(FVector2D & ScreenLocation,const TArray<AActor * > & ActorsToIgnore,const bool bTraceComplex,const bool bShowTrace,bool & bSuccess,FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-0620.md#sym-619555)

Комментарий исходника

```
LineTrace under mouse cursor and return various information

@param	ScreenLocation	Viewport-Space position of cursor.
@param	ActorsToIgnore	Collection of actors for this trace to ignore.
@param	TraceComplex	Whether we should trace against complex collision.
@param	ShowTrace		Whether we should debug draw the trace.
@param	Success			If the Level editor not are in focus it will return false, and same if nothing is hit.
@param	HitResult		The trace hits result.
```

<a id="sym-619560"></a>

## UGeoReferencingEditorBPLibrary::LineTrace

Plugins/Runtime/GeoReferencing/Source/GeoReferencingEditor/Public/GeoReferencingEditorBPLibrary.h, строка 60 · prototype

```
void UGeoReferencingEditorBPLibrary::LineTrace(const FVector WorldLocation,const FVector WorldDirection,const TArray<AActor * > & ActorsToIgnore,const bool TraceComplex,const bool ShowTrace,bool & Success,FHitResult & HitResult)
```

[Разбор связанной реализации](symbols-0620.md#sym-619556)

Комментарий исходника

```
LineTrace at specific location/direction

@param	WorldLocation	Location of viewport origin (camera) in world space
@param	WorldDirection	Direction of viewport (camera) in world space
@param	TraceComplex	Whether we should trace against complex collision
@param	ShowTrace		Whether we should debug draw the trace
@param	Success			If the Level editor not are in focus it will return false, and same if nothing is hit.
@param	HitResult		The trace hits result.
```

<a id="sym-619561"></a>

## geod_init

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 145 · prototype

```
void GEOD_DLL geod_init(struct geod_geodesic * g,double a,double f)
```

Комментарий исходника

```
Initialize a geod_geodesic object.

@param[out] g a pointer to the object to be initialized.
@param[in] a the equatorial radius (meters).
@param[in] f the flattening.
********************************************************************
```

<a id="sym-619562"></a>

## geod_direct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 183 · prototype

```
void GEOD_DLL geod_direct(const struct geod_geodesic * g,double lat1,double lon1,double azi1,double s12,double * plat2,double * plon2,double * pazi2)
```

Комментарий исходника

```
Solve the direct geodesic problem.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] azi1 azimuth at point 1 (degrees).
@param[in] s12 distance from point 1 to point 2 (meters); it can be
  negative.
@param[out] plat2 pointer to the latitude of point 2 (degrees).
@param[out] plon2 pointer to the longitude of point 2 (degrees).
@param[out] pazi2 pointer to the (forward) azimuth at point 2 (degrees).

\e g must have been initialized with a call to geod_init().  \e lat1
should be in the range [&minus;90&deg;, 90&deg;].  The values of \e lon2
and \e azi2 returned are in the range [&minus;180&deg;, 180&deg;].  Any of
the "return" arguments \e plat2, etc., may be replaced by 0, if you do not
need some quantities computed.

If either point is at a pole, the azimuth is defined by keeping the
longitude fixed, writing \e lat = &plusmn;(90&deg; &minus; &epsilon;), and
taking the limit &epsilon; &rarr; 0+.  An arc length greater that 180&deg;
signifies a geodesic which is not a shortest path.  (For a prolate
ellipsoid, an additional condition is necessary for a shortest path: the
longitudinal extent must not exceed of 180&deg;.)

Example, determine the point 10000 km NE of JFK:
@code{.c}
struct geod_geodesic g;
double lat, lon;
geod_init(&g, 6378137, 1/298.257223563);
geod_direct(&g, 40.64, -73.78, 45.0, 10e6, &lat, &lon, 0);
printf("%.5f %.5f\n", lat, lon);
@endcode
********************************************************************
```

<a id="sym-619563"></a>

## geod_gendirect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 225 · prototype

```
double GEOD_DLL geod_gendirect(const struct geod_geodesic * g,double lat1,double lon1,double azi1,unsigned flags,double s12_a12,double * plat2,double * plon2,double * pazi2,double * ps12,double * pm12,double * pM12,double * pM21,double * pS12)
```

Комментарий исходника

```
The general direct geodesic problem.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] azi1 azimuth at point 1 (degrees).
@param[in] flags bitor'ed combination of ::geod_flags; \e flags &
  ::GEOD_ARCMODE determines the meaning of \e s12_a12 and \e flags &
  ::GEOD_LONG_UNROLL "unrolls" \e lon2.
@param[in] s12_a12 if \e flags & ::GEOD_ARCMODE is 0, this is the distance
  from point 1 to point 2 (meters); otherwise it is the arc length
  from point 1 to point 2 (degrees); it can be negative.
@param[out] plat2 pointer to the latitude of point 2 (degrees).
@param[out] plon2 pointer to the longitude of point 2 (degrees).
@param[out] pazi2 pointer to the (forward) azimuth at point 2 (degrees).
@param[out] ps12 pointer to the distance from point 1 to point 2
  (meters).
@param[out] pm12 pointer to the reduced length of geodesic (meters).
@param[out] pM12 pointer to the geodesic scale of point 2 relative to
  point 1 (dimensionless).
@param[out] pM21 pointer to the geodesic scale of point 1 relative to
  point 2 (dimensionless).
@param[out] pS12 pointer to the area under the geodesic
  (meters<sup>2</sup>).
@return \e a12 arc length from point 1 to point 2 (degrees).

\e g must have been initialized with a call to geod_init().  \e lat1
should be in the range [&minus;90&deg;, 90&deg;].  The function value \e
a12 equals \e s12_a12 if \e flags & ::GEOD_ARCMODE.  Any of the "return"
arguments, \e plat2, etc., may be replaced by 0, if you do not need some
quantities computed.

With \e flags & ::GEOD_LONG_UNROLL bit set, the longitude is "unrolled" so
that the quantity \e lon2 &minus; \e lon1 indicates how many times and in
what sense the geodesic encircles the ellipsoid.
********************************************************************
```

<a id="sym-619564"></a>

## geod_inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 271 · prototype

```
void GEOD_DLL geod_inverse(const struct geod_geodesic * g,double lat1,double lon1,double lat2,double lon2,double * ps12,double * pazi1,double * pazi2)
```

Комментарий исходника

```
Solve the inverse geodesic problem.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] lat2 latitude of point 2 (degrees).
@param[in] lon2 longitude of point 2 (degrees).
@param[out] ps12 pointer to the distance from point 1 to point 2
  (meters).
@param[out] pazi1 pointer to the azimuth at point 1 (degrees).
@param[out] pazi2 pointer to the (forward) azimuth at point 2 (degrees).

\e g must have been initialized with a call to geod_init().  \e lat1 and
\e lat2 should be in the range [&minus;90&deg;, 90&deg;].  The values of
\e azi1 and \e azi2 returned are in the range [&minus;180&deg;, 180&deg;].
Any of the "return" arguments, \e ps12, etc., may be replaced by 0, if you
do not need some quantities computed.

If either point is at a pole, the azimuth is defined by keeping the
longitude fixed, writing \e lat = &plusmn;(90&deg; &minus; &epsilon;), and
taking the limit &epsilon; &rarr; 0+.

The solution to the inverse problem is found using Newton's method.  If
this fails to converge (this is very unlikely in geodetic applications
but does occur for very eccentric ellipsoids), then the bisection method
is used to refine the solution.

Example, determine the distance between JFK and Singapore Changi Airport:
@code{.c}
struct geod_geodesic g;
double s12;
geod_init(&g, 6378137, 1/298.257223563);
geod_inverse(&g, 40.64, -73.78, 1.36, 103.99, &s12, 0, 0);
printf("%.3f\n", s12);
@endcode
********************************************************************
```

<a id="sym-619565"></a>

## geod_geninverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 303 · prototype

```
double GEOD_DLL geod_geninverse(const struct geod_geodesic * g,double lat1,double lon1,double lat2,double lon2,double * ps12,double * pazi1,double * pazi2,double * pm12,double * pM12,double * pM21,double * pS12)
```

Комментарий исходника

```
The general inverse geodesic calculation.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] lat2 latitude of point 2 (degrees).
@param[in] lon2 longitude of point 2 (degrees).
@param[out] ps12 pointer to the distance from point 1 to point 2
 (meters).
@param[out] pazi1 pointer to the azimuth at point 1 (degrees).
@param[out] pazi2 pointer to the (forward) azimuth at point 2 (degrees).
@param[out] pm12 pointer to the reduced length of geodesic (meters).
@param[out] pM12 pointer to the geodesic scale of point 2 relative to
  point 1 (dimensionless).
@param[out] pM21 pointer to the geodesic scale of point 1 relative to
  point 2 (dimensionless).
@param[out] pS12 pointer to the area under the geodesic
  (meters<sup>2</sup>).
@return \e a12 arc length from point 1 to point 2 (degrees).

\e g must have been initialized with a call to geod_init().  \e lat1 and
\e lat2 should be in the range [&minus;90&deg;, 90&deg;].  Any of the
"return" arguments \e ps12, etc., may be replaced by 0, if you do not need
some quantities computed.
********************************************************************
```

<a id="sym-619566"></a>

## geod_lineinit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 349 · prototype

```
void GEOD_DLL geod_lineinit(struct geod_geodesicline * l,const struct geod_geodesic * g,double lat1,double lon1,double azi1,unsigned caps)
```

Комментарий исходника

```
Initialize a geod_geodesicline object.

@param[out] l a pointer to the object to be initialized.
@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] azi1 azimuth at point 1 (degrees).
@param[in] caps bitor'ed combination of ::geod_mask values specifying the
  capabilities the geod_geodesicline object should possess, i.e., which
  quantities can be returned in calls to geod_position() and
  geod_genposition().

\e g must have been initialized with a call to geod_init().  \e lat1
should be in the range [&minus;90&deg;, 90&deg;].

The ::geod_mask values are:
- \e caps |= ::GEOD_LATITUDE for the latitude \e lat2; this is
  added automatically,
- \e caps |= ::GEOD_LONGITUDE for the latitude \e lon2,
- \e caps |= ::GEOD_AZIMUTH for the latitude \e azi2; this is
  added automatically,
- \e caps |= ::GEOD_DISTANCE for the distance \e s12,
- \e caps |= ::GEOD_REDUCEDLENGTH for the reduced length \e m12,
- \e caps |= ::GEOD_GEODESICSCALE for the geodesic scales \e M12
  and \e M21,
- \e caps |= ::GEOD_AREA for the area \e S12,
- \e caps |= ::GEOD_DISTANCE_IN permits the length of the
  geodesic to be given in terms of \e s12; without this capability the
  length can only be specified in terms of arc length.
.
A value of \e caps = 0 is treated as ::GEOD_LATITUDE | ::GEOD_LONGITUDE |
::GEOD_AZIMUTH | ::GEOD_DISTANCE_IN (to support the solution of the
"standard" direct problem).

When initialized by this function, point 3 is undefined (l->s13 = l->a13 =
NaN).
********************************************************************
```

<a id="sym-619567"></a>

## geod_directline

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 375 · prototype

```
void GEOD_DLL geod_directline(struct geod_geodesicline * l,const struct geod_geodesic * g,double lat1,double lon1,double azi1,double s12,unsigned caps)
```

Комментарий исходника

```
Initialize a geod_geodesicline object in terms of the direct geodesic
problem.

@param[out] l a pointer to the object to be initialized.
@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] azi1 azimuth at point 1 (degrees).
@param[in] s12 distance from point 1 to point 2 (meters); it can be
  negative.
@param[in] caps bitor'ed combination of ::geod_mask values specifying the
  capabilities the geod_geodesicline object should possess, i.e., which
  quantities can be returned in calls to geod_position() and
  geod_genposition().

This function sets point 3 of the geod_geodesicline to correspond to point
2 of the direct geodesic problem.  See geod_lineinit() for more
information.
********************************************************************
```

<a id="sym-619568"></a>

## geod_gendirectline

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 406 · prototype

```
void GEOD_DLL geod_gendirectline(struct geod_geodesicline * l,const struct geod_geodesic * g,double lat1,double lon1,double azi1,unsigned flags,double s12_a12,unsigned caps)
```

Комментарий исходника

```
Initialize a geod_geodesicline object in terms of the direct geodesic
problem specified in terms of either distance or arc length.

@param[out] l a pointer to the object to be initialized.
@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] azi1 azimuth at point 1 (degrees).
@param[in] flags either ::GEOD_NOFLAGS or ::GEOD_ARCMODE to determining
  the meaning of the \e s12_a12.
@param[in] s12_a12 if \e flags = ::GEOD_NOFLAGS, this is the distance
  from point 1 to point 2 (meters); if \e flags = ::GEOD_ARCMODE, it is
  the arc length from point 1 to point 2 (degrees); it can be
  negative.
@param[in] caps bitor'ed combination of ::geod_mask values specifying the
  capabilities the geod_geodesicline object should possess, i.e., which
  quantities can be returned in calls to geod_position() and
  geod_genposition().

This function sets point 3 of the geod_geodesicline to correspond to point
2 of the direct geodesic problem.  See geod_lineinit() for more
information.
********************************************************************
```

<a id="sym-619569"></a>

## geod_inverseline

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 432 · prototype

```
void GEOD_DLL geod_inverseline(struct geod_geodesicline * l,const struct geod_geodesic * g,double lat1,double lon1,double lat2,double lon2,unsigned caps)
```

Комментарий исходника

```
Initialize a geod_geodesicline object in terms of the inverse geodesic
problem.

@param[out] l a pointer to the object to be initialized.
@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lat1 latitude of point 1 (degrees).
@param[in] lon1 longitude of point 1 (degrees).
@param[in] lat2 latitude of point 2 (degrees).
@param[in] lon2 longitude of point 2 (degrees).
@param[in] caps bitor'ed combination of ::geod_mask values specifying the
  capabilities the geod_geodesicline object should possess, i.e., which
  quantities can be returned in calls to geod_position() and
  geod_genposition().

This function sets point 3 of the geod_geodesicline to correspond to point
2 of the inverse geodesic problem.  See geod_lineinit() for more
information.
********************************************************************
```

<a id="sym-619570"></a>

## geod_position

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 483 · prototype

```
void GEOD_DLL geod_position(const struct geod_geodesicline * l,double s12,double * plat2,double * plon2,double * pazi2)
```

Комментарий исходника

```
Compute the position along a geod_geodesicline.

@param[in] l a pointer to the geod_geodesicline object specifying the
  geodesic line.
@param[in] s12 distance from point 1 to point 2 (meters); it can be
  negative.
@param[out] plat2 pointer to the latitude of point 2 (degrees).
@param[out] plon2 pointer to the longitude of point 2 (degrees); requires
  that \e l was initialized with \e caps |= ::GEOD_LONGITUDE.
@param[out] pazi2 pointer to the (forward) azimuth at point 2 (degrees).

\e l must have been initialized with a call, e.g., to geod_lineinit(),
with \e caps |= ::GEOD_DISTANCE_IN (or \e caps = 0).  The values of \e
lon2 and \e azi2 returned are in the range [&minus;180&deg;, 180&deg;].
Any of the "return" arguments \e plat2, etc., may be replaced by 0, if you
do not need some quantities computed.

Example, compute way points between JFK and Singapore Changi Airport
the "obvious" way using geod_direct():
@code{.c}
struct geod_geodesic g;
double s12, azi1, lat[101], lon[101];
int i;
geod_init(&g, 6378137, 1/298.257223563);
geod_inverse(&g, 40.64, -73.78, 1.36, 103.99, &s12, &azi1, 0);
for (i = 0; i < 101; ++i) {
geod_direct(&g, 40.64, -73.78, azi1, i * s12 * 0.01, lat + i, lon + i, 0);
printf("%.5f %.5f\n", lat[i], lon[i]);
}
@endcode
A faster way using geod_position():
@code{.c}
struct geod_geodesic g;
struct geod_geodesicline l;
double lat[101], lon[101];
int i;
geod_init(&g, 6378137, 1/298.257223563);
geod_inverseline(&l, &g, 40.64, -73.78, 1.36, 103.99, 0);
for (i = 0; i <= 100; ++i) {
geod_position(&l, i * l.s13 * 0.01, lat + i, lon + i, 0);
printf("%.5f %.5f\n", lat[i], lon[i]);
}
@endcode
********************************************************************
```

<a id="sym-619571"></a>

## geod_genposition

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 550 · prototype

```
double GEOD_DLL geod_genposition(const struct geod_geodesicline * l,unsigned flags,double s12_a12,double * plat2,double * plon2,double * pazi2,double * ps12,double * pm12,double * pM12,double * pM21,double * pS12)
```

Комментарий исходника

```
The general position function.

@param[in] l a pointer to the geod_geodesicline object specifying the
  geodesic line.
@param[in] flags bitor'ed combination of ::geod_flags; \e flags &
  ::GEOD_ARCMODE determines the meaning of \e s12_a12 and \e flags &
  ::GEOD_LONG_UNROLL "unrolls" \e lon2; if \e flags & ::GEOD_ARCMODE is 0,
  then \e l must have been initialized with \e caps |= ::GEOD_DISTANCE_IN.
@param[in] s12_a12 if \e flags & ::GEOD_ARCMODE is 0, this is the
  distance from point 1 to point 2 (meters); otherwise it is the
  arc length from point 1 to point 2 (degrees); it can be
  negative.
@param[out] plat2 pointer to the latitude of point 2 (degrees).
@param[out] plon2 pointer to the longitude of point 2 (degrees); requires
  that \e l was initialized with \e caps |= ::GEOD_LONGITUDE.
@param[out] pazi2 pointer to the (forward) azimuth at point 2 (degrees).
@param[out] ps12 pointer to the distance from point 1 to point 2
  (meters); requires that \e l was initialized with \e caps |=
  ::GEOD_DISTANCE.
@param[out] pm12 pointer to the reduced length of geodesic (meters);
  requires that \e l was initialized with \e caps |= ::GEOD_REDUCEDLENGTH.
@param[out] pM12 pointer to the geodesic scale of point 2 relative to
  point 1 (dimensionless); requires that \e l was initialized with \e caps
  |= ::GEOD_GEODESICSCALE.
@param[out] pM21 pointer to the geodesic scale of point 1 relative to
  point 2 (dimensionless); requires that \e l was initialized with \e caps
  |= ::GEOD_GEODESICSCALE.
@param[out] pS12 pointer to the area under the geodesic
  (meters<sup>2</sup>); requires that \e l was initialized with \e caps |=
  ::GEOD_AREA.
@return \e a12 arc length from point 1 to point 2 (degrees).

\e l must have been initialized with a call to geod_lineinit() with \e
caps |= ::GEOD_DISTANCE_IN.  The value \e azi2 returned is in the range
[&minus;180&deg;, 180&deg;].  Any of the "return" arguments \e plat2,
etc., may be replaced by 0, if you do not need some quantities
computed.  Requesting a value which \e l is not capable of computing
is not an error; the corresponding argument will not be altered.

With \e flags & ::GEOD_LONG_UNROLL bit set, the longitude is "unrolled" so
that the quantity \e lon2 &minus; \e lon1 indicates how many times and in
what sense the geodesic encircles the ellipsoid.

Example, compute way points between JFK and Singapore Changi Airport using
geod_genposition().  In this example, the points are evenly spaced in arc
length (and so only approximately equally spaced in distance).  This is
faster than using geod_position() and would be appropriate if drawing the
path on a map.
@code{.c}
struct geod_geodesic g;
struct geod_geodesicline l;
double lat[101], lon[101];
int i;
geod_init(&g, 6378137, 1/298.257223563);
geod_inverseline(&l, &g, 40.64, -73.78, 1.36, 103.99,
GEOD_LATITUDE | GEOD_LONGITUDE);
for (i = 0; i <= 100; ++i) {
geod_genposition(&l, GEOD_ARCMODE, i * l.a13 * 0.01,
lat + i, lon + i, 0, 0, 0, 0, 0, 0);
printf("%.5f %.5f\n", lat[i], lon[i]);
}
@endcode
********************************************************************
```

<a id="sym-619572"></a>

## geod_setdistance

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 567 · prototype

```
void GEOD_DLL geod_setdistance(struct geod_geodesicline * l,double s13)
```

Комментарий исходника

```
Specify position of point 3 in terms of distance.

@param[in,out] l a pointer to the geod_geodesicline object.
@param[in] s13 the distance from point 1 to point 3 (meters); it
  can be negative.

This is only useful if the geod_geodesicline object has been constructed
with \e caps |= ::GEOD_DISTANCE_IN.
********************************************************************
```

<a id="sym-619573"></a>

## geod_gensetdistance

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 584 · prototype

```
void GEOD_DLL geod_gensetdistance(struct geod_geodesicline * l,unsigned flags,double s13_a13)
```

Комментарий исходника

```
Specify position of point 3 in terms of either distance or arc length.

@param[in,out] l a pointer to the geod_geodesicline object.
@param[in] flags either ::GEOD_NOFLAGS or ::GEOD_ARCMODE to determining
  the meaning of the \e s13_a13.
@param[in] s13_a13 if \e flags = ::GEOD_NOFLAGS, this is the distance
  from point 1 to point 3 (meters); if \e flags = ::GEOD_ARCMODE, it is
  the arc length from point 1 to point 3 (degrees); it can be
  negative.

If flags = ::GEOD_NOFLAGS, this calls geod_setdistance().  If flags =
::GEOD_ARCMODE, the \e s13 is only set if the geod_geodesicline object has
been constructed with \e caps |= ::GEOD_DISTANCE.
********************************************************************
```

<a id="sym-619574"></a>

## geod_polygon_init

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 606 · prototype

```
void GEOD_DLL geod_polygon_init(struct geod_polygon * p,int polylinep)
```

Комментарий исходника

```
Initialize a geod_polygon object.

@param[out] p a pointer to the object to be initialized.
@param[in] polylinep non-zero if a polyline instead of a polygon.

If \e polylinep is zero, then the sequence of vertices and edges added by
geod_polygon_addpoint() and geod_polygon_addedge() define a polygon and
the perimeter and area are returned by geod_polygon_compute().  If \e
polylinep is non-zero, then the vertices and edges define a polyline and
only the perimeter is returned by geod_polygon_compute().

The area and perimeter are accumulated at two times the standard floating
point precision to guard against the loss of accuracy with many-sided
polygons.  At any point you can ask for the perimeter and area so far.

An example of the use of this function is given in the documentation for
geod_polygon_compute().
********************************************************************
```

<a id="sym-619575"></a>

## geod_polygon_clear

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 613 · prototype

```
void GEOD_DLL geod_polygon_clear(struct geod_polygon * p)
```

Комментарий исходника

```
Clear the polygon, allowing a new polygon to be started.

@param[in,out] p a pointer to the object to be cleared.
********************************************************************
```

<a id="sym-619576"></a>

## geod_polygon_addpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 633 · prototype

```
void GEOD_DLL geod_polygon_addpoint(const struct geod_geodesic * g,struct geod_polygon * p,double lat,double lon)
```

Комментарий исходника

```
Add a point to the polygon or polyline.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in,out] p a pointer to the geod_polygon object specifying the
  polygon.
@param[in] lat the latitude of the point (degrees).
@param[in] lon the longitude of the point (degrees).

\e g and \e p must have been initialized with calls to geod_init() and
geod_polygon_init(), respectively.  The same \e g must be used for all the
points and edges in a polygon.  \e lat should be in the range
[&minus;90&deg;, 90&deg;].

An example of the use of this function is given in the documentation for
geod_polygon_compute().
********************************************************************
```

<a id="sym-619577"></a>

## geod_polygon_addedge

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 653 · prototype

```
void GEOD_DLL geod_polygon_addedge(const struct geod_geodesic * g,struct geod_polygon * p,double azi,double s)
```

Комментарий исходника

```
Add an edge to the polygon or polyline.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in,out] p a pointer to the geod_polygon object specifying the
  polygon.
@param[in] azi azimuth at current point (degrees).
@param[in] s distance from current point to next point (meters).

\e g and \e p must have been initialized with calls to geod_init() and
geod_polygon_init(), respectively.  The same \e g must be used for all the
points and edges in a polygon.  This does nothing if no points have been
added yet.  The \e lat and \e lon fields of \e p give the location of the
new vertex.
********************************************************************
```

<a id="sym-619578"></a>

## geod_polygon_compute

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 702 · prototype

```
unsigned GEOD_DLL geod_polygon_compute(const struct geod_geodesic * g,const struct geod_polygon * p,int reverse,int sign,double * pA,double * pP)
```

Комментарий исходника

```
Return the results for a polygon.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] p a pointer to the geod_polygon object specifying the polygon.
@param[in] reverse if non-zero then clockwise (instead of
  counter-clockwise) traversal counts as a positive area.
@param[in] sign if non-zero then return a signed result for the area if
  the polygon is traversed in the "wrong" direction instead of returning
  the area for the rest of the earth.
@param[out] pA pointer to the area of the polygon (meters<sup>2</sup>);
  only set if \e polyline is non-zero in the call to geod_polygon_init().
@param[out] pP pointer to the perimeter of the polygon or length of the
  polyline (meters).
@return the number of points.

The area and perimeter are accumulated at two times the standard floating
point precision to guard against the loss of accuracy with many-sided
polygons.  Arbitrarily complex polygons are allowed.  In the case of
self-intersecting polygons the area is accumulated "algebraically", e.g.,
the areas of the 2 loops in a figure-8 polygon will partially cancel.
There's no need to "close" the polygon by repeating the first vertex.  Set
\e pA or \e pP to zero, if you do not want the corresponding quantity
returned.

More points can be added to the polygon after this call.

Example, compute the perimeter and area of the geodesic triangle with
vertices (0&deg;N,0&deg;E), (0&deg;N,90&deg;E), (90&deg;N,0&deg;E).
@code{.c}
double A, P;
int n;
struct geod_geodesic g;
struct geod_polygon p;
geod_init(&g, 6378137, 1/298.257223563);
geod_polygon_init(&p, 0);

geod_polygon_addpoint(&g, &p,  0,  0);
geod_polygon_addpoint(&g, &p,  0, 90);
geod_polygon_addpoint(&g, &p, 90,  0);
n = geod_polygon_compute(&g, &p, 0, 1, &A, &P);
printf("%d %.8f %.3f\n", n, P, A);
@endcode
********************************************************************
```

<a id="sym-619579"></a>

## geod_polygon_testpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 733 · prototype

```
unsigned GEOD_DLL geod_polygon_testpoint(const struct geod_geodesic * g,const struct geod_polygon * p,double lat,double lon,int reverse,int sign,double * pA,double * pP)
```

Комментарий исходника

```
Return the results assuming a tentative final test point is added;
however, the data for the test point is not saved.  This lets you report a
running result for the perimeter and area as the user moves the mouse
cursor.  Ordinary floating point arithmetic is used to accumulate the data
for the test point; thus the area and perimeter returned are less accurate
than if geod_polygon_addpoint() and geod_polygon_compute() are used.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] p a pointer to the geod_polygon object specifying the polygon.
@param[in] lat the latitude of the test point (degrees).
@param[in] lon the longitude of the test point (degrees).
@param[in] reverse if non-zero then clockwise (instead of
  counter-clockwise) traversal counts as a positive area.
@param[in] sign if non-zero then return a signed result for the area if
  the polygon is traversed in the "wrong" direction instead of returning
  the area for the rest of the earth.
@param[out] pA pointer to the area of the polygon (meters<sup>2</sup>);
  only set if \e polyline is non-zero in the call to geod_polygon_init().
@param[out] pP pointer to the perimeter of the polygon or length of the
  polyline (meters).
@return the number of points.

\e lat should be in the range [&minus;90&deg;, 90&deg;].
********************************************************************
```

<a id="sym-619580"></a>

## geod_polygon_testedge

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 764 · prototype

```
unsigned GEOD_DLL geod_polygon_testedge(const struct geod_geodesic * g,const struct geod_polygon * p,double azi,double s,int reverse,int sign,double * pA,double * pP)
```

Комментарий исходника

```
Return the results assuming a tentative final test point is added via an
azimuth and distance; however, the data for the test point is not saved.
This lets you report a running result for the perimeter and area as the
user moves the mouse cursor.  Ordinary floating point arithmetic is used
to accumulate the data for the test point; thus the area and perimeter
returned are less accurate than if geod_polygon_addedge() and
geod_polygon_compute() are used.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] p a pointer to the geod_polygon object specifying the polygon.
@param[in] azi azimuth at current point (degrees).
@param[in] s distance from current point to final test point (meters).
@param[in] reverse if non-zero then clockwise (instead of
  counter-clockwise) traversal counts as a positive area.
@param[in] sign if non-zero then return a signed result for the area if
  the polygon is traversed in the "wrong" direction instead of returning
  the area for the rest of the earth.
@param[out] pA pointer to the area of the polygon (meters<sup>2</sup>);
  only set if \e polyline is non-zero in the call to geod_polygon_init().
@param[out] pP pointer to the perimeter of the polygon or length of the
  polyline (meters).
@return the number of points.
********************************************************************
```

<a id="sym-619581"></a>

## geod_polygonarea

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/geodesic.h, строка 803 · prototype

```
void GEOD_DLL geod_polygonarea(const struct geod_geodesic * g,double lats[],double lons[],int n,double * pA,double * pP)
```

Комментарий исходника

```
A simple interface for computing the area of a geodesic polygon.

@param[in] g a pointer to the geod_geodesic object specifying the
  ellipsoid.
@param[in] lats an array of latitudes of the polygon vertices (degrees).
@param[in] lons an array of longitudes of the polygon vertices (degrees).
@param[in] n the number of vertices.
@param[out] pA pointer to the area of the polygon (meters<sup>2</sup>).
@param[out] pP pointer to the perimeter of the polygon (meters).

\e lats should be in the range [&minus;90&deg;, 90&deg;].

Arbitrarily complex polygons are allowed.  In the case self-intersecting
of polygons the area is accumulated "algebraically", e.g., the areas of
the 2 loops in a figure-8 polygon will partially cancel.  There's no need
to "close" the polygon by repeating the first vertex.  The area returned
is signed with counter-clockwise traversal being treated as positive.

Example, compute the area of Antarctica:
@code{.c}
double
lats[] = {-72.9, -71.9, -74.9, -74.3, -77.5, -77.4, -71.7, -65.9, -65.7,
-66.6, -66.9, -69.8, -70.0, -71.0, -77.3, -77.9, -74.7},
lons[] = {-74, -102, -102, -131, -163, 163, 172, 140, 113,
88, 59, 25, -4, -14, -33, -46, -61};
struct geod_geodesic g;
double A, P;
geod_init(&g, 6378137, 1/298.257223563);
geod_polygonarea(&g, lats, lons, (sizeof lats) / (sizeof lats[0]), &A, &P);
printf("%.0f %.2f\n", A, P);
@endcode
********************************************************************
```

<a id="sym-619582"></a>

## adl_serializer::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/adl_serializer.hpp, строка 27 · function

```
auto adl_serializer::from_json(BasicJsonType && j,TargetType & val)
```

AST · строки 27–32

```
31 Вызывает ::nlohmann::from_json(std::forward<BasicJsonType>(j), val)
```

<a id="sym-619583"></a>

## adl_serializer::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/adl_serializer.hpp, строка 37 · function

```
auto adl_serializer::from_json(BasicJsonType && j)
```

AST · строки 37–42

```
41 Возвращает ::nlohmann::from_json(std::forward<BasicJsonType>(j), detail::identity_tag<TargetType> {})
```

<a id="sym-619584"></a>

## adl_serializer::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/adl_serializer.hpp, строка 47 · function

```
auto adl_serializer::to_json(BasicJsonType & j,TargetType && val)
```

AST · строки 47–52

```
51 Вызывает ::nlohmann::to_json(j, std::forward<TargetType>(val))
```

<a id="sym-619585"></a>

## byte_container_with_subtype::byte_container_with_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 29 · function

```
byte_container_with_subtype::byte_container_with_subtype()
```

AST · строки 29–31

```
30 Инициализирует — : container_type()
31 Пустое тело функции.
```

<a id="sym-619586"></a>

## byte_container_with_subtype::byte_container_with_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 34 · function

```
byte_container_with_subtype::byte_container_with_subtype(const container_type & b)
```

AST · строки 34–36

```
35 Инициализирует — : container_type(b)
36 Пустое тело функции.
```

<a id="sym-619587"></a>

## byte_container_with_subtype::byte_container_with_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 39 · function

```
byte_container_with_subtype::byte_container_with_subtype(container_type && b)
```

AST · строки 39–41

```
40 Инициализирует — : container_type(std::move(b))
41 Пустое тело функции.
```

<a id="sym-619588"></a>

## byte_container_with_subtype::byte_container_with_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 44 · function

```
byte_container_with_subtype::byte_container_with_subtype(const container_type & b,subtype_type subtype_)
```

AST · строки 44–48

```
45 Инициализирует — : container_type(b) , m_subtype(subtype_) , m_has_subtype(true)
48 Пустое тело функции.
```

<a id="sym-619589"></a>

## byte_container_with_subtype::byte_container_with_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 51 · function

```
byte_container_with_subtype::byte_container_with_subtype(container_type && b,subtype_type subtype_)
```

AST · строки 51–55

```
52 Инициализирует — : container_type(std::move(b)) , m_subtype(subtype_) , m_has_subtype(true)
55 Пустое тело функции.
```

<a id="sym-619590"></a>

## byte_container_with_subtype::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 57 · function

```
bool byte_container_with_subtype::operator ==(const byte_container_with_subtype & rhs) const
```

AST · строки 57–61

```
59 Возвращает std::tie(static_cast<const BinaryType&>(*this), m_subtype, m_has_subtype) == std::tie(static_cast<const BinaryType&>(rhs), rhs.m_subtype, rhs.m_has_subtype)
```

<a id="sym-619591"></a>

## byte_container_with_subtype::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 63 · function

```
bool byte_container_with_subtype::operator !=(const byte_container_with_subtype & rhs) const
```

AST · строки 63–66

```
65 Возвращает !(rhs == *this)
```

<a id="sym-619592"></a>

## byte_container_with_subtype::set_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 70 · function

```
void byte_container_with_subtype::set_subtype(subtype_type subtype_)
```

AST · строки 70–74

```
72 Записывает в m_subtype значение subtype_
73 Записывает в m_has_subtype значение true
```

<a id="sym-619593"></a>

## byte_container_with_subtype::subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 78 · function

```
subtype_type byte_container_with_subtype::subtype() const
```

AST · строки 78–81

```
80 Возвращает m_has_subtype ? m_subtype : static_cast<subtype_type>(-1)
```

<a id="sym-619594"></a>

## byte_container_with_subtype::has_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 85 · function

```
bool byte_container_with_subtype::has_subtype() const
```

AST · строки 85–88

```
87 Возвращает m_has_subtype
```

<a id="sym-619595"></a>

## byte_container_with_subtype::clear_subtype

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/byte_container_with_subtype.hpp, строка 92 · function

```
void byte_container_with_subtype::clear_subtype()
```

AST · строки 92–96

```
94 Записывает в m_subtype значение 0
95 Записывает в m_has_subtype значение false
```

<a id="sym-619596"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 37 · function

```
void detail::from_json(const BasicJsonType & j,typename std::nullptr_t & n)
```

AST · строки 37–44

```
39 Если (JSON_HEDLEY_UNLIKELY(!j.is_null()))
41   Вызывает JSON_THROW(type_error::create(302, concat("type must be null, but is ", j.type_name()), &j))
43 Записывает в n значение nullptr
```

<a id="sym-619597"></a>

## detail::get_arithmetic_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 51 · function

```
void detail::get_arithmetic_value(const BasicJsonType & j,ArithmeticType & val)
```

AST · строки 51–81

```
53 Выбор ветви — switch (static_cast<value_t>(j))
55   Ветка value_t::number_unsigned
57     Записывает в val значение static_cast<ArithmeticType>(*j.template get_ptr<const typename BasicJsonType::number_unsigned_t*>())
58     Выходит из ближайшего цикла или switch — break;
60   Ветка value_t::number_integer
62     Записывает в val значение static_cast<ArithmeticType>(*j.template get_ptr<const typename BasicJsonType::number_integer_t*>())
63     Выходит из ближайшего цикла или switch — break;
65   Ветка value_t::number_float
67     Записывает в val значение static_cast<ArithmeticType>(*j.template get_ptr<const typename BasicJsonType::number_float_t*>())
68     Выходит из ближайшего цикла или switch — break;
71   Ветка value_t::null
72   Ветка value_t::object
73   Ветка value_t::array
74   Ветка value_t::string
75   Ветка value_t::boolean
76   Ветка value_t::binary
77   Ветка value_t::discarded
78   Ветка default
79     Вызывает JSON_THROW(type_error::create(302, concat("type must be number, but is ", j.type_name()), &j))
```

<a id="sym-619598"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 84 · function

```
void detail::from_json(const BasicJsonType & j,typename BasicJsonType::boolean_t & b)
```

AST · строки 84–91

```
86 Если (JSON_HEDLEY_UNLIKELY(!j.is_boolean()))
88   Вызывает JSON_THROW(type_error::create(302, concat("type must be boolean, but is ", j.type_name()), &j))
90 Записывает в b значение *j.template get_ptr<const typename BasicJsonType::boolean_t*>()
```

<a id="sym-619599"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 94 · function

```
void detail::from_json(const BasicJsonType & j,typename BasicJsonType::string_t & s)
```

AST · строки 94–101

```
96 Если (JSON_HEDLEY_UNLIKELY(!j.is_string()))
98   Вызывает JSON_THROW(type_error::create(302, concat("type must be string, but is ", j.type_name()), &j))
100 Записывает в s значение *j.template get_ptr<const typename BasicJsonType::string_t*>()
```

<a id="sym-619600"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 110 · function

```
void detail::from_json(const BasicJsonType & j,StringType & s)
```

AST · строки 110–118

```
112 Если (JSON_HEDLEY_UNLIKELY(!j.is_string()))
114   Вызывает JSON_THROW(type_error::create(302, concat("type must be string, but is ", j.type_name()), &j))
117 Записывает в s значение *j.template get_ptr<const typename BasicJsonType::string_t*>()
```

<a id="sym-619601"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 121 · function

```
void detail::from_json(const BasicJsonType & j,typename BasicJsonType::number_float_t & val)
```

Передаёт управление get_arithmetic_value с аргументами j, val. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает get_arithmetic_value(j, val)
```

<a id="sym-619602"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 127 · function

```
void detail::from_json(const BasicJsonType & j,typename BasicJsonType::number_unsigned_t & val)
```

Передаёт управление get_arithmetic_value с аргументами j, val. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает get_arithmetic_value(j, val)
```

<a id="sym-619603"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 133 · function

```
void detail::from_json(const BasicJsonType & j,typename BasicJsonType::number_integer_t & val)
```

Передаёт управление get_arithmetic_value с аргументами j, val. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает get_arithmetic_value(j, val)
```

<a id="sym-619604"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 141 · function

```
void detail::from_json(const BasicJsonType & j,EnumType & e)
```

AST · строки 141–146

```
143 Объявляет — typename std::underlying_type<EnumType>::type val;
144 Вызывает get_arithmetic_value(j, val)
145 Записывает в e значение static_cast<EnumType>(val)
```

<a id="sym-619605"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 152 · function

```
void detail::from_json(const BasicJsonType & j,std::forward_list<T,Allocator> & l)
```

AST · строки 152–164

```
154 Если (JSON_HEDLEY_UNLIKELY(!j.is_array()))
156   Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", j.type_name()), &j))
158 Вызывает l.clear()
159 Вызывает std::transform(j.rbegin(), j.rend(), std::front_inserter(l), [](const BasicJsonType & i) { return i.template get<T>(); })
```

<a id="sym-619606"></a>

## detail::from_json::__anonaf627bfd0102

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 161 · function

```
detail::from_json::__anonaf627bfd0102(const BasicJsonType & i)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Возвращает i.template get<T>()
```

<a id="sym-619607"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 169 · function

```
void detail::from_json(const BasicJsonType & j,std::valarray<T> & l)
```

AST · строки 169–181

```
171 Если (JSON_HEDLEY_UNLIKELY(!j.is_array()))
173   Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", j.type_name()), &j))
175 Вызывает l.resize(j.size())
176 Вызывает std::transform(j.begin(), j.end(), std::begin(l), [](const BasicJsonType & elem) { return elem.template get<T>(); })
```

<a id="sym-619608"></a>

## detail::from_json::__anonaf627bfd0202

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 178 · function

```
detail::from_json::__anonaf627bfd0202(const BasicJsonType & elem)
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — []
179 Возвращает elem.template get<T>()
```

<a id="sym-619609"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 184 · function

```
decltype(j.template get<T> (),void ()) detail::from_json(const BasicJsonType & j,T (& arr)[N])
```

AST · строки 184–191

```
187 Цикл — for (std::size_t i = 0; i < N; ++i)
189   Записывает в arr[i] значение j.at(i).template get<T>()
```

<a id="sym-619610"></a>

## detail::from_json_array_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 194 · function

```
void detail::from_json_array_impl(const BasicJsonType & j,typename BasicJsonType::array_t & arr,priority_tag<3>)
```

AST · строки 194–197

```
196 Записывает в arr значение *j.template get_ptr<const typename BasicJsonType::array_t*>()
```

<a id="sym-619611"></a>

## detail::from_json_array_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 200 · function

```
decltype(j.template get<T> (),void ()) detail::from_json_array_impl(const BasicJsonType & j,std::array<T,N> & arr,priority_tag<2>)
```

AST · строки 200–208

```
204 Цикл — for (std::size_t i = 0; i < N; ++i)
206   Записывает в arr[i] значение j.at(i).template get<T>()
```

<a id="sym-619612"></a>

## detail::from_json_array_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 214 · function

```
decltype(arr.reserve (std::declval<typename ConstructibleArrayType::size_type> ()),j.template get<typename ConstructibleArrayType::value_type> (),void ()) detail::from_json_array_impl(const BasicJsonType & j,ConstructibleArrayType & arr,priority_tag<1>)
```

AST · строки 214–232

```
220 Объявляет — using std::end;
222 Объявляет — ConstructibleArrayType ret;
223 Вызывает ret.reserve(j.size())
224 Вызывает std::transform(j.begin(), j.end(), std::inserter(ret, end(ret)), [](const BasicJsonType & i) { // get<BasicJsonType>() returns *this, this won't call a from_json // method when value_type is BasicJsonType return i.template get<typename ConstructibleArrayType::value_type>(); })
231 Записывает в arr значение std::move(ret)
```

<a id="sym-619613"></a>

## detail::from_json_array_impl::__anonaf627bfd0302

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 226 · function

```
detail::from_json_array_impl::__anonaf627bfd0302(const BasicJsonType & i)
```

Лямбда AST · строки 226–230

```
225 Захват лямбды — []
229 Возвращает i.template get<typename ConstructibleArrayType::value_type>()
```

<a id="sym-619614"></a>

## detail::from_json_array_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 238 · function

```
void detail::from_json_array_impl(const BasicJsonType & j,ConstructibleArrayType & arr,priority_tag<0>)
```

AST · строки 238–253

```
241 Объявляет — using std::end;
243 Объявляет — ConstructibleArrayType ret;
244 Вызывает std::transform( j.begin(), j.end(), std::inserter(ret, end(ret)), [](const BasicJsonType & i) { // get<BasicJsonType>() returns *this, this won't call a from_json // method when value_type is BasicJsonType return i.template get<typename ConstructibleArrayType::value_type>(); })
252 Записывает в arr значение std::move(ret)
```

<a id="sym-619615"></a>

## detail::from_json_array_impl::__anonaf627bfd0402

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 247 · function

```
detail::from_json_array_impl::__anonaf627bfd0402(const BasicJsonType & i)
```

Лямбда AST · строки 247–251

```
246 Захват лямбды — []
250 Возвращает i.template get<typename ConstructibleArrayType::value_type>()
```

<a id="sym-619616"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 263 · function

```
decltype(from_json_array_impl (j,arr,priority_tag<3>{}),j.template get<typename ConstructibleArrayType::value_type> (),void ()) detail::from_json(const BasicJsonType & j,ConstructibleArrayType & arr)
```

AST · строки 263–274

```
268 Если (JSON_HEDLEY_UNLIKELY(!j.is_array()))
270   Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", j.type_name()), &j))
273 Вызывает from_json_array_impl(j, arr, priority_tag<3> {})
```

<a id="sym-619617"></a>

## detail::from_json_inplace_array_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 277 · function

```
std::array<T,sizeof...(Idx)> detail::from_json_inplace_array_impl(BasicJsonType && j,identity_tag<std::array<T,sizeof...(Idx)>>,index_sequence<Idx...>)
```

AST · строки 277–281

```
280 Возвращает { { std::forward<BasicJsonType>(j).at(Idx).template get<T>()... } }
```

<a id="sym-619618"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 284 · function

```
decltype(from_json_inplace_array_impl (std::forward<BasicJsonType> (j),tag,make_index_sequence<N>{})) detail::from_json(BasicJsonType && j,identity_tag<std::array<T,N>> tag)
```

AST · строки 284–293

```
287 Если (JSON_HEDLEY_UNLIKELY(!j.is_array()))
289   Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", j.type_name()), &j))
292 Возвращает from_json_inplace_array_impl(std::forward<BasicJsonType>(j), tag, make_index_sequence<N> {})
```

<a id="sym-619619"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 296 · function

```
void detail::from_json(const BasicJsonType & j,typename BasicJsonType::binary_t & bin)
```

AST · строки 296–304

```
298 Если (JSON_HEDLEY_UNLIKELY(!j.is_binary()))
300   Вызывает JSON_THROW(type_error::create(302, concat("type must be binary, but is ", j.type_name()), &j))
303 Записывает в bin значение *j.template get_ptr<const typename BasicJsonType::binary_t*>()
```

<a id="sym-619620"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 308 · function

```
void detail::from_json(const BasicJsonType & j,ConstructibleObjectType & obj)
```

AST · строки 308–326

```
310 Если (JSON_HEDLEY_UNLIKELY(!j.is_object()))
312   Вызывает JSON_THROW(type_error::create(302, concat("type must be object, but is ", j.type_name()), &j))
315 Объявляет — ConstructibleObjectType ret;
316 Объявляет — const auto* inner_object = j.template get_ptr<const typename BasicJsonType::object_t*>();
317 Операция — using value_type = typename ConstructibleObjectType::value_type;
318 Вызывает std::transform( inner_object->begin(), inner_object->end(), std::inserter(ret, ret.begin()), [](typename BasicJsonType::object_t::value_type const & p) { return value_type(p.first, p.second.template get<typename ConstructibleObjectType::mapped_type>()); })
325 Записывает в obj значение std::move(ret)
```

<a id="sym-619621"></a>

## detail::from_json::__anonaf627bfd0502

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 322 · function

```
detail::from_json::__anonaf627bfd0502(typename BasicJsonType::object_t::value_type const & p)
```

Лямбда AST · строки 322–324

```
321 Захват лямбды — []
323 Возвращает value_type(p.first, p.second.template get<typename ConstructibleObjectType::mapped_type>())
```

<a id="sym-619622"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 340 · function

```
void detail::from_json(const BasicJsonType & j,ArithmeticType & val)
```

AST · строки 340–374

```
342 Выбор ветви — switch (static_cast<value_t>(j))
344   Ветка value_t::number_unsigned
346     Записывает в val значение static_cast<ArithmeticType>(*j.template get_ptr<const typename BasicJsonType::number_unsigned_t*>())
347     Выходит из ближайшего цикла или switch — break;
349   Ветка value_t::number_integer
351     Записывает в val значение static_cast<ArithmeticType>(*j.template get_ptr<const typename BasicJsonType::number_integer_t*>())
352     Выходит из ближайшего цикла или switch — break;
354   Ветка value_t::number_float
356     Записывает в val значение static_cast<ArithmeticType>(*j.template get_ptr<const typename BasicJsonType::number_float_t*>())
357     Выходит из ближайшего цикла или switch — break;
359   Ветка value_t::boolean
361     Записывает в val значение static_cast<ArithmeticType>(*j.template get_ptr<const typename BasicJsonType::boolean_t*>())
362     Выходит из ближайшего цикла или switch — break;
365   Ветка value_t::null
366   Ветка value_t::object
367   Ветка value_t::array
368   Ветка value_t::string
369   Ветка value_t::binary
370   Ветка value_t::discarded
371   Ветка default
372     Вызывает JSON_THROW(type_error::create(302, concat("type must be number, but is ", j.type_name()), &j))
```

<a id="sym-619623"></a>

## detail::from_json_tuple_impl_base

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 377 · function

```
std::tuple<Args...> detail::from_json_tuple_impl_base(BasicJsonType && j,index_sequence<Idx...>)
```

AST · строки 377–380

```
379 Возвращает std::make_tuple(std::forward<BasicJsonType>(j).at(Idx).template get<Args>()...)
```

<a id="sym-619624"></a>

## detail::from_json_tuple_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 383 · function

```
std::pair<A1,A2> detail::from_json_tuple_impl(BasicJsonType && j,identity_tag<std::pair<A1,A2>>,priority_tag<0>)
```

AST · строки 383–387

```
385 Возвращает {std::forward<BasicJsonType>(j).at(0).template get<A1>(), std::forward<BasicJsonType>(j).at(1).template get<A2>()}
```

<a id="sym-619625"></a>

## detail::from_json_tuple_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 390 · function

```
void detail::from_json_tuple_impl(BasicJsonType && j,std::pair<A1,A2> & p,priority_tag<1>)
```

AST · строки 390–393

```
392 Записывает в p значение from_json_tuple_impl(std::forward<BasicJsonType>(j), identity_tag<std::pair<A1, A2>> {}, priority_tag<0> {})
```

<a id="sym-619626"></a>

## detail::from_json_tuple_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 396 · function

```
std::tuple<Args...> detail::from_json_tuple_impl(BasicJsonType && j,identity_tag<std::tuple<Args...>>,priority_tag<2>)
```

AST · строки 396–399

```
398 Возвращает from_json_tuple_impl_base<BasicJsonType, Args...>(std::forward<BasicJsonType>(j), index_sequence_for<Args...> {})
```

<a id="sym-619627"></a>

## detail::from_json_tuple_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 402 · function

```
void detail::from_json_tuple_impl(BasicJsonType && j,std::tuple<Args...> & t,priority_tag<3>)
```

AST · строки 402–405

```
404 Записывает в t значение from_json_tuple_impl_base<BasicJsonType, Args...>(std::forward<BasicJsonType>(j), index_sequence_for<Args...> {})
```

<a id="sym-619628"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 408 · function

```
decltype(from_json_tuple_impl (std::forward<BasicJsonType> (j),std::forward<TupleRelated> (t),priority_tag<3>{})) detail::from_json(BasicJsonType && j,TupleRelated && t)
```

AST · строки 408–417

```
411 Если (JSON_HEDLEY_UNLIKELY(!j.is_array()))
413   Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", j.type_name()), &j))
416 Возвращает from_json_tuple_impl(std::forward<BasicJsonType>(j), std::forward<TupleRelated>(t), priority_tag<3> {})
```

<a id="sym-619629"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 422 · function

```
void detail::from_json(const BasicJsonType & j,std::map<Key,Value,Compare,Allocator> & m)
```

AST · строки 422–437

```
424 Если (JSON_HEDLEY_UNLIKELY(!j.is_array()))
426   Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", j.type_name()), &j))
428 Вызывает m.clear()
429 Перебор — for (const auto& p : j)
431   Если (JSON_HEDLEY_UNLIKELY(!p.is_array()))
433     Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", p.type_name()), &j))
435   Вызывает m.emplace(p.at(0).template get<Key>(), p.at(1).template get<Value>())
```

<a id="sym-619630"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 442 · function

```
void detail::from_json(const BasicJsonType & j,std::unordered_map<Key,Value,Hash,KeyEqual,Allocator> & m)
```

AST · строки 442–457

```
444 Если (JSON_HEDLEY_UNLIKELY(!j.is_array()))
446   Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", j.type_name()), &j))
448 Вызывает m.clear()
449 Перебор — for (const auto& p : j)
451   Если (JSON_HEDLEY_UNLIKELY(!p.is_array()))
453     Вызывает JSON_THROW(type_error::create(302, concat("type must be array, but is ", p.type_name()), &j))
455   Вызывает m.emplace(p.at(0).template get<Key>(), p.at(1).template get<Value>())
```

<a id="sym-619631"></a>

## detail::from_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 461 · function

```
void detail::from_json(const BasicJsonType & j,std_fs::path & p)
```

AST · строки 461–468

```
463 Если (JSON_HEDLEY_UNLIKELY(!j.is_string()))
465   Вызывает JSON_THROW(type_error::create(302, concat("type must be string, but is ", j.type_name()), &j))
467 Записывает в p значение *j.template get_ptr<const typename BasicJsonType::string_t*>()
```

<a id="sym-619632"></a>

## detail::from_json_fn::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/from_json.hpp, строка 474 · function

```
auto detail::from_json_fn::operator ()(const BasicJsonType & j,T && val) const
```

AST · строки 474–479

```
478 Возвращает from_json(j, std::forward<T>(val))
```

<a id="sym-619633"></a>

## detail::dtoa_impl::reinterpret_bits

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 48 · function

```
Target detail::dtoa_impl::reinterpret_bits(const Source source)
```

AST · строки 48–55

```
50 Операция — static_assert(sizeof(Target) == sizeof(Source), "size mismatch");
52 Объявляет — Target target;
53 Вызывает std::memcpy(&target, &source, sizeof(Source))
54 Возвращает target
```

<a id="sym-619634"></a>

## detail::dtoa_impl::diyfp::diyfp

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 64 · function

```
detail::dtoa_impl::diyfp::diyfp(std::uint64_t f_,int e_)
```

AST · строки 64–64

```
64 Инициализирует — : f(f_), e(e_)
64 Пустое тело функции.
```

<a id="sym-619635"></a>

## detail::dtoa_impl::diyfp::sub

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 70 · function

```
diyfp detail::dtoa_impl::diyfp::sub(const diyfp & x,const diyfp & y)
```

AST · строки 70–76

```
72 Вызывает JSON_ASSERT(x.e == y.e)
73 Вызывает JSON_ASSERT(x.f >= y.f)
75 Возвращает {x.f - y.f, x.e}
```

<a id="sym-619636"></a>

## detail::dtoa_impl::diyfp::mul

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 82 · function

```
diyfp detail::dtoa_impl::diyfp::mul(const diyfp & x,const diyfp & y)
```

AST · строки 82–141

```
84 Операция — static_assert(kPrecision == 64, "internal error");
109 Объявляет — const std::uint64_t u_lo = x.f & 0xFFFFFFFFu;
110 Объявляет — const std::uint64_t u_hi = x.f >> 32u;
111 Объявляет — const std::uint64_t v_lo = y.f & 0xFFFFFFFFu;
112 Объявляет — const std::uint64_t v_hi = y.f >> 32u;
114 Объявляет — const std::uint64_t p0 = u_lo * v_lo;
115 Объявляет — const std::uint64_t p1 = u_lo * v_hi;
116 Объявляет — const std::uint64_t p2 = u_hi * v_lo;
117 Объявляет — const std::uint64_t p3 = u_hi * v_hi;
119 Объявляет — const std::uint64_t p0_hi = p0 >> 32u;
120 Объявляет — const std::uint64_t p1_lo = p1 & 0xFFFFFFFFu;
121 Объявляет — const std::uint64_t p1_hi = p1 >> 32u;
122 Объявляет — const std::uint64_t p2_lo = p2 & 0xFFFFFFFFu;
123 Объявляет — const std::uint64_t p2_hi = p2 >> 32u;
125 Объявляет — std::uint64_t Q = p0_hi + p1_lo + p2_lo;
136 Обновляет Q операцией += с std::uint64_t{1} << (64u - 32u - 1u)
138 Объявляет — const std::uint64_t h = p3 + p2_hi + p1_hi + (Q >> 32u);
140 Возвращает {h, x.e + y.e + 64}
```

<a id="sym-619637"></a>

## detail::dtoa_impl::diyfp::normalize

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 147 · function

```
diyfp detail::dtoa_impl::diyfp::normalize(diyfp x)
```

AST · строки 147–158

```
149 Вызывает JSON_ASSERT(x.f != 0)
151 Цикл с условием — while ((x.f >> 63u) == 0)
153   Обновляет x.f операцией <<= с 1u
154   Операция — x.e--
157 Возвращает x
```

<a id="sym-619638"></a>

## detail::dtoa_impl::diyfp::normalize_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 164 · function

```
diyfp detail::dtoa_impl::diyfp::normalize_to(const diyfp & x,const int target_exponent)
```

AST · строки 164–172

```
166 Объявляет — const int delta = x.e - target_exponent;
168 Вызывает JSON_ASSERT(delta >= 0)
169 Вызывает JSON_ASSERT(((x.f << delta) >> delta) == x.f)
171 Возвращает {x.f << delta, target_exponent}
```

<a id="sym-619639"></a>

## detail::dtoa_impl::compute_boundaries

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 189 · function

```
boundaries detail::dtoa_impl::compute_boundaries(FloatType value)
```

AST · строки 189–254

```
191 Вызывает JSON_ASSERT(std::isfinite(value))
192 Вызывает JSON_ASSERT(value > 0)
201 Операция — static_assert(std::numeric_limits<FloatType>::is_iec559, "internal error: dtoa_short requires an IEEE-754 floating-point implementation");
204 Объявляет — constexpr int kPrecision = std::numeric_limits<FloatType>::digits;
205 Объявляет — constexpr int kBias = std::numeric_limits<FloatType>::max_exponent - 1 + (kPrecision - 1);
206 Объявляет — constexpr int kMinExp = 1 - kBias;
207 Объявляет — constexpr std::uint64_t kHiddenBit = std::uint64_t{1} << (kPrecision - 1);
209 Операция — using bits_type = typename std::conditional<kPrecision == 24, std::uint32_t, std::uint64_t >::type;
211 Объявляет — const auto bits = static_cast<std::uint64_t>(reinterpret_bits<bits_type>(value));
212 Объявляет — const std::uint64_t E = bits >> (kPrecision - 1);
213 Объявляет — const std::uint64_t F = bits & (kHiddenBit - 1);
215 Объявляет — const bool is_denormal = E == 0;
216 Объявляет — const diyfp v = is_denormal ? diyfp(F, kMinExp) : diyfp(F + kHiddenBit, static_cast<int>(E) - kBias);
241 Объявляет — const bool lower_boundary_is_closer = F == 0 && E > 1;
242 Объявляет — const diyfp m_plus = diyfp(2 * v.f + 1, v.e - 1);
243 Объявляет — const diyfp m_minus = lower_boundary_is_closer ? diyfp(4 * v.f - 1, v.e - 2) // (B) : diyfp(2 * v.f - 1, v.e - 1);
248 Объявляет — const diyfp w_plus = diyfp::normalize(m_plus);
251 Объявляет — const diyfp w_minus = diyfp::normalize_to(m_minus, w_plus.e);
253 Возвращает {diyfp::normalize(v), w_minus, w_plus}
```

<a id="sym-619640"></a>

## detail::dtoa_impl::get_cached_power_for_binary_exponent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 328 · function

```
cached_power detail::dtoa_impl::get_cached_power_for_binary_exponent(int e)
```

AST · строки 328–486

```
380 Объявляет — constexpr int kCachedPowersMinDecExp = -300;
381 Объявляет — constexpr int kCachedPowersDecStep = 8;
383 Объявляет — static constexpr std::array<cached_power, 79> kCachedPowers = { { { 0xAB70FE17C79AC6CA, -1060, -300 }, { 0xFF77B1FCBEBCDC4F, -1034, -292 }, { 0xBE5691EF416BD60C, -1007, -284 }, { 0x8DD01FAD907FFC3C, -980, -276 }, { 0xD3515C2831559A83, -954, -268 }, { 0x9D71AC8FADA6C9B5, -927, -260 }, { 0xEA9C227723EE8BCB, -901, -252 }, { 0xAECC49914078536D, -874, -244 }, { 0x823C12795DB6CE57, -847, -236 }, { 0xC21094364DFB5637, -821, -228 }, { 0x9096EA6F3848984F, -794, -220 }, { 0xD77485CB25823AC7, -768, -212 }, { 0xA086CFCD97BF97F4, -741, -204 }, { 0xEF340A98172AACE5, -715, -196 }, { 0xB23867FB2A35B28E, -688, -188 }, { 0x84C8D4DFD2C63F3B, -661, -180 }, { 0xC5DD44271AD3CDBA, -635, -172 }, { 0x936B9FCEBB25C996, -608, -164 }, { 0xDBAC6C247D62A584, -582, -156 }, { 0xA3AB66580D5FDAF6, -555, -148 }, { 0xF3E2F893DEC3F126, -529, -140 }, { 0xB5B5ADA8AAFF80B8, -502, -132 }, { 0x87625F056C7C4A8B, -475, -124 }, { 0xC9BCFF6034C13053, -449, -116 }, { 0x964E858C91BA2655, -422, -108 }, { 0xDFF9772470297EBD, -396, -100 }, { 0xA6DFBD9FB8E5B88F, -369, -92 }, { 0xF8A95FCF88747D94, -343, -84 }, { 0xB94470938FA89BCF, -316, -76 }, { 0x8A08F0F8BF0F156B, -289, -68 }, { 0xCDB02555653131B6, -263, -60 }, { 0x993FE2C6D07B7FAC, -236, -52 }, { 0xE45C10C42A2B3B06, -210, -44 }, { 0xAA242499697392D3, -183, -36 }, { 0xFD87B5F28300CA0E, -157, -28 }, { 0xBCE5086492111AEB, -130, -20 }, { 0x8CBCCC096F5088CC, -103, -12 }, { 0xD1B71758E219652C, -77, -4 }, { 0x9C40000000000000, -50, 4 }, { 0xE8D4A51000000000, -24, 12 }, { 0xAD78EBC5AC620000, 3, 20 }, { 0x813F3978F8940984, 30, 28 }, { 0xC097CE7BC90715B3, 56, 36 }, { 0x8F7E32CE7BEA5C70, 83, 44 }, { 0xD5D238A4ABE98068, 109, 52 }, { 0x9F4F2726179A2245, 136, 60 }, { 0xED63A231D4C4FB27, 162, 68 }, { 0xB0DE65388CC8ADA8, 189, 76 }, { 0x83C7088E1AAB65DB, 216, 84 }, { 0xC45D1DF942711D9A, 242, 92 }, { 0x924D692CA61BE758, 269, 100 }, { 0xDA01EE641A708DEA, 295, 108 }, { 0xA26DA3999AEF774A, 322, 116 }, { 0xF209787BB47D6B85, 348, 124 }, { 0xB454E4A179DD1877, 375, 132 }, { 0x865B86925B9BC5C2, 402, 140 }, { 0xC83553C5C8965D3D, 428, 148 }, { 0x952AB45CFA97A0B3, 455, 156 }, { 0xDE469FBD99A05FE3, 481, 164 }, { 0xA59BC234DB398C25, 508, 172 }, { 0xF6C69A72A3989F5C, 534, 180 }, { 0xB7DCBF5354E9BECE, 561, 188 }, { 0x88FCF317F22241E2, 588, 196 }, { 0xCC20CE9BD35C78A5, 614, 204 }, { 0x98165AF37B2153DF, 641, 212 }, { 0xE2A0B5DC971F303A, 667, 220 }, { 0xA8D9D1535CE3B396, 694, 228 }, { 0xFB9B7CD9A4A7443C, 720, 236 }, { 0xBB764C4CA7A44410, 747, 244 }, { 0x8BAB8EEFB6409C1A, 774, 252 }, { 0xD01FEF10A657842C, 800, 260 }, { 0x9B10A4E5E9913129, 827, 268 }, { 0xE7109BFBA19C0C9D, 853, 276 }, { 0xAC2820D9623BF429, 880, 284 }, { 0x80444B5E7AA7CF85, 907, 292 }, { 0xBF21E44003ACDD2D, 933, 300 }, { 0x8E679C2F5E44FF8F, 960, 308 }, { 0xD433179D9C8CB841, 986, 316 }, { 0x9E19DB92B4E31BA9, 1013, 324 }, } };
472 Вызывает JSON_ASSERT(e >= -1500)
473 Вызывает JSON_ASSERT(e <= 1500)
474 Объявляет — const int f = kAlpha - e - 1;
475 Объявляет — const int k = (f * 78913) / (1 << 18) + static_cast<int>(f > 0);
477 Объявляет — const int index = (-kCachedPowersMinDecExp + k + (kCachedPowersDecStep - 1)) / kCachedPowersDecStep;
478 Вызывает JSON_ASSERT(index >= 0)
479 Вызывает JSON_ASSERT(static_cast<std::size_t>(index) < kCachedPowers.size())
481 Объявляет — const cached_power cached = kCachedPowers[static_cast<std::size_t>(index)];
482 Вызывает JSON_ASSERT(kAlpha <= cached.e + e + 64)
483 Вызывает JSON_ASSERT(kGamma >= cached.e + e + 64)
485 Возвращает cached
```

<a id="sym-619641"></a>

## detail::dtoa_impl::find_largest_pow10

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 492 · function

```
int detail::dtoa_impl::find_largest_pow10(const std::uint32_t n,std::uint32_t & pow10)
```

AST · строки 492–544

```
495 Если (n >= 1000000000)
497   Записывает в pow10 значение 1000000000
498   Возвращает 10
501 Если (n >= 100000000)
503   Записывает в pow10 значение 100000000
504   Возвращает 9
506 Если (n >= 10000000)
508   Записывает в pow10 значение 10000000
509   Возвращает 8
511 Если (n >= 1000000)
513   Записывает в pow10 значение 1000000
514   Возвращает 7
516 Если (n >= 100000)
518   Записывает в pow10 значение 100000
519   Возвращает 6
521 Если (n >= 10000)
523   Записывает в pow10 значение 10000
524   Возвращает 5
526 Если (n >= 1000)
528   Записывает в pow10 значение 1000
529   Возвращает 4
531 Если (n >= 100)
533   Записывает в pow10 значение 100
534   Возвращает 3
536 Если (n >= 10)
538   Записывает в pow10 значение 10
539   Возвращает 2
542 Записывает в pow10 значение 1
543 Возвращает 1
```

<a id="sym-619642"></a>

## detail::dtoa_impl::grisu2_round

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 546 · function

```
void detail::dtoa_impl::grisu2_round(char * buf,int len,std::uint64_t dist,std::uint64_t delta,std::uint64_t rest,std::uint64_t ten_k)
```

AST · строки 546–581

```
549 Вызывает JSON_ASSERT(len >= 1)
550 Вызывает JSON_ASSERT(dist <= delta)
551 Вызывает JSON_ASSERT(rest <= delta)
552 Вызывает JSON_ASSERT(ten_k > 0)
573 Цикл с условием — while (rest < dist && delta - rest >= ten_k && (rest + ten_k < dist || dist - rest > rest + ten_k - dist))
577   Вызывает JSON_ASSERT(buf[len - 1] != '0')
578   Операция — buf[len - 1]--
579   Обновляет rest операцией += с ten_k
```

<a id="sym-619643"></a>

## detail::dtoa_impl::grisu2_digit_gen

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 587 · function

```
void detail::dtoa_impl::grisu2_digit_gen(char * buffer,int & length,int & decimal_exponent,diyfp M_minus,diyfp w,diyfp M_plus)
```

AST · строки 587–820

```
590 Операция — static_assert(kAlpha >= -60, "internal error");
591 Операция — static_assert(kGamma <= -32, "internal error");
605 Вызывает JSON_ASSERT(M_plus.e >= kAlpha)
606 Вызывает JSON_ASSERT(M_plus.e <= kGamma)
608 Объявляет — std::uint64_t delta = diyfp::sub(M_plus, M_minus).f;
609 Объявляет — std::uint64_t dist = diyfp::sub(M_plus, w ).f;
618 Объявляет — const diyfp one(std::uint64_t{1} << -M_plus.e, M_plus.e);
620 Объявляет — auto p1 = static_cast<std::uint32_t>(M_plus.f >> -one.e);
621 Объявляет — std::uint64_t p2 = M_plus.f & (one.f - 1);
627 Вызывает JSON_ASSERT(p1 > 0)
629 Объявляет — std::uint32_t pow10{};
630 Объявляет — const int k = find_largest_pow10(p1, pow10);
650 Объявляет — int n = k;
651 Цикл с условием — while (n > 0)
657   Объявляет — const std::uint32_t d = p1 / pow10;
658   Объявляет — const std::uint32_t r = p1 % pow10;
663   Вызывает JSON_ASSERT(d <= 9)
664   Записывает в buffer[length++] значение static_cast<char>('0' + d)
668   Записывает в p1 значение r
669   Операция — n--
683   Объявляет — const std::uint64_t rest = (std::uint64_t{p1} << -one.e) + p2;
684   Если (rest <= delta)
688     Обновляет decimal_exponent операцией += с n
699     Объявляет — const std::uint64_t ten_n = std::uint64_t{pow10} << -one.e;
700     Вызывает grisu2_round(buffer, length, dist, delta, rest, ten_n)
702     Завершает вызов без значения
705   Обновляет pow10 операцией /= с 10
750 Вызывает JSON_ASSERT(p2 > delta)
752 Объявляет — int m = 0;
753 Цикл — for (;;)
761   Вызывает JSON_ASSERT(p2 <= (std::numeric_limits<std::uint64_t>::max)() / 10)
762   Обновляет p2 операцией *= с 10
763   Объявляет — const std::uint64_t d = p2 >> -one.e;
764   Объявляет — const std::uint64_t r = p2 & (one.f - 1);
770   Вызывает JSON_ASSERT(d <= 9)
771   Записывает в buffer[length++] значение static_cast<char>('0' + d)
775   Записывает в p2 значение r
776   Операция — m++
786   Обновляет delta операцией *= с 10
787   Обновляет dist операцией *= с 10
788   Если (p2 <= delta)
790     Выходит из ближайшего цикла или switch — break;
796 Обновляет decimal_exponent операцией -= с m
804 Объявляет — const std::uint64_t ten_m = one.f;
805 Вызывает grisu2_round(buffer, length, dist, delta, p2, ten_m)
```

<a id="sym-619644"></a>

## detail::dtoa_impl::grisu2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 828 · function

```
JSON_HEDLEY_NON_NULL (1)void detail::dtoa_impl::grisu2(char * buf,int & len,int & decimal_exponent,diyfp m_minus,diyfp v,diyfp m_plus)
```

AST · строки 828–879

```
831 Вызывает JSON_ASSERT(m_plus.e == m_minus.e)
832 Вызывает JSON_ASSERT(m_plus.e == v.e)
843 Объявляет — const cached_power cached = get_cached_power_for_binary_exponent(m_plus.e);
845 Объявляет — const diyfp c_minus_k(cached.f, cached.e);
848 Объявляет — const diyfp w = diyfp::mul(v, c_minus_k);
849 Объявляет — const diyfp w_minus = diyfp::mul(m_minus, c_minus_k);
850 Объявляет — const diyfp w_plus = diyfp::mul(m_plus, c_minus_k);
873 Объявляет — const diyfp M_minus(w_minus.f + 1, w_minus.e);
874 Объявляет — const diyfp M_plus (w_plus.f - 1, w_plus.e );
876 Записывает в decimal_exponent значение -cached.k
878 Вызывает grisu2_digit_gen(buf, len, decimal_exponent, M_minus, w, M_plus)
```

<a id="sym-619645"></a>

## detail::dtoa_impl::grisu2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 888 · function

```
JSON_HEDLEY_NON_NULL (1)void detail::dtoa_impl::grisu2(char * buf,int & len,int & decimal_exponent,FloatType value)
```

AST · строки 888–919

```
890 Операция — static_assert(diyfp::kPrecision >= std::numeric_limits<FloatType>::digits + 3, "internal error: not enough precision");
893 Вызывает JSON_ASSERT(std::isfinite(value))
894 Вызывает JSON_ASSERT(value > 0)
912 Ветка препроцессора — #if 0
913   Объявляет — const boundaries w = compute_boundaries(static_cast<double>(value));
914   Ветка препроцессора — #else
915     Объявляет — const boundaries w = compute_boundaries(value);
918 Вызывает grisu2(buf, len, decimal_exponent, w.minus, w.w, w.plus)
```

<a id="sym-619646"></a>

## detail::dtoa_impl::append_exponent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 928 · function

```
detail::dtoa_impl::append_exponent(char * buf,int e)
```

AST · строки 928–967

```
930 Вызывает JSON_ASSERT(e > -1000)
931 Вызывает JSON_ASSERT(e < 1000)
933 Если (e < 0)
935   Записывает в e значение -e
936   Записывает в *buf++ значение '-'
938 Иначе
940   Записывает в *buf++ значение '+'
943 Объявляет — auto k = static_cast<std::uint32_t>(e);
944 Если (k < 10)
948   Записывает в *buf++ значение '0'
949   Записывает в *buf++ значение static_cast<char>('0' + k)
951 Иначе
951   Если (k < 100)
953     Записывает в *buf++ значение static_cast<char>('0' + k / 10)
954     Обновляет k операцией %= с 10
955     Записывает в *buf++ значение static_cast<char>('0' + k)
957   Иначе
959     Записывает в *buf++ значение static_cast<char>('0' + k / 100)
960     Обновляет k операцией %= с 100
961     Записывает в *buf++ значение static_cast<char>('0' + k / 10)
962     Обновляет k операцией %= с 10
963     Записывает в *buf++ значение static_cast<char>('0' + k)
966 Возвращает buf
```

<a id="sym-619647"></a>

## detail::dtoa_impl::format_buffer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 980 · function

```
detail::dtoa_impl::format_buffer(char * buf,int len,int decimal_exponent,int min_exp,int max_exp)
```

AST · строки 980–1048

```
983 Вызывает JSON_ASSERT(min_exp < 0)
984 Вызывает JSON_ASSERT(max_exp > 0)
986 Объявляет — const int k = len;
987 Объявляет — const int n = len + decimal_exponent;
993 Если (k <= n && n <= max_exp)
998   Вызывает std::memset(buf + k, '0', static_cast<size_t>(n) - static_cast<size_t>(k))
1000   Записывает в buf[n + 0] значение '.'
1001   Записывает в buf[n + 1] значение '0'
1002   Возвращает buf + (static_cast<size_t>(n) + 2)
1005 Если (0 < n && n <= max_exp)
1010   Вызывает JSON_ASSERT(k > n)
1012   Вызывает std::memmove(buf + (static_cast<size_t>(n) + 1), buf + n, static_cast<size_t>(k) - static_cast<size_t>(n))
1013   Записывает в buf[n] значение '.'
1014   Возвращает buf + (static_cast<size_t>(k) + 1U)
1017 Если (min_exp < n && n <= 0)
1022   Вызывает std::memmove(buf + (2 + static_cast<size_t>(-n)), buf, static_cast<size_t>(k))
1023   Записывает в buf[0] значение '0'
1024   Записывает в buf[1] значение '.'
1025   Вызывает std::memset(buf + 2, '0', static_cast<size_t>(-n))
1026   Возвращает buf + (2U + static_cast<size_t>(-n) + static_cast<size_t>(k))
1029 Если (k == 1)
1034   Обновляет buf операцией += с 1
1036 Иначе
1041   Вызывает std::memmove(buf + 2, buf + 1, static_cast<size_t>(k) - 1)
1042   Записывает в buf[1] значение '.'
1043   Обновляет buf операцией += с 1 + static_cast<size_t>(k)
1046 Записывает в *buf++ значение 'e'
1047 Возвращает append_exponent(buf, n - 1)
```

<a id="sym-619648"></a>

## detail::to_chars

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_chars.hpp, строка 1065 · function

```
detail::to_chars(char * first,const char * last,FloatType value)
```

AST · строки 1065–1115

```
1067 Вызывает static_cast<void>(last)
1068 Вызывает JSON_ASSERT(std::isfinite(value))
1071 Если (std::signbit(value))
1073   Записывает в value значение -value
1074   Записывает в *first++ значение '-'
1077 Ветка препроцессора — #ifdef __GNUC__
1078   Операция — #pragma GCC diagnostic push
1079   Операция — #pragma GCC diagnostic ignored "-Wfloat-equal"
1081 Если (value == 0)
1083   Записывает в *first++ значение '0'
1085   Записывает в *first++ значение '.'
1086   Записывает в *first++ значение '0'
1087   Возвращает first
1089 Ветка препроцессора — #ifdef __GNUC__
1090   Операция — #pragma GCC diagnostic pop
1093 Вызывает JSON_ASSERT(last - first >= std::numeric_limits<FloatType>::max_digits10)
1099 Объявляет — int len = 0;
1100 Объявляет — int decimal_exponent = 0;
1101 Вызывает dtoa_impl::grisu2(first, len, decimal_exponent, value)
1103 Вызывает JSON_ASSERT(len <= std::numeric_limits<FloatType>::max_digits10)
1106 Объявляет — constexpr int kMinExp = -4;
1108 Объявляет — constexpr int kMaxExp = std::numeric_limits<FloatType>::digits10;
1110 Вызывает JSON_ASSERT(last - first >= kMaxExp + 2)
1111 Вызывает JSON_ASSERT(last - first >= 2 + (-kMinExp - 1) + std::numeric_limits<FloatType>::max_digits10)
1112 Вызывает JSON_ASSERT(last - first >= std::numeric_limits<FloatType>::max_digits10 + 6)
1114 Возвращает dtoa_impl::format_buffer(first, len, decimal_exponent, kMinExp, kMaxExp)
```

<a id="sym-619649"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 48 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::boolean_t b)
```

AST · строки 48–54

```
50 Вызывает j.m_value.destroy(j.m_type)
51 Записывает в j.m_type значение value_t::boolean
52 Записывает в j.m_value значение b
53 Вызывает j.assert_invariant()
```

<a id="sym-619650"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 61 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const typename BasicJsonType::string_t & s)
```

AST · строки 61–67

```
63 Вызывает j.m_value.destroy(j.m_type)
64 Записывает в j.m_type значение value_t::string
65 Записывает в j.m_value значение s
66 Вызывает j.assert_invariant()
```

<a id="sym-619651"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 70 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::string_t && s)
```

AST · строки 70–76

```
72 Вызывает j.m_value.destroy(j.m_type)
73 Записывает в j.m_type значение value_t::string
74 Записывает в j.m_value значение std::move(s)
75 Вызывает j.assert_invariant()
```

<a id="sym-619652"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 81 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const CompatibleStringType & str)
```

AST · строки 81–87

```
83 Вызывает j.m_value.destroy(j.m_type)
84 Записывает в j.m_type значение value_t::string
85 Записывает в j.m_value.string значение j.template create<typename BasicJsonType::string_t>(str)
86 Вызывает j.assert_invariant()
```

<a id="sym-619653"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 94 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const typename BasicJsonType::binary_t & b)
```

AST с фрагментами · строки 94–100

```
96 Вызывает j.m_value.destroy(j.m_type)
97 Записывает в j.m_type значение value_t::binary
98 Обновляет j.m_value операцией = typename с BasicJsonType::binary_t(b)
99 Вызывает j.assert_invariant()
```

<a id="sym-619654"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 103 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::binary_t && b)
```

AST с фрагментами · строки 103–109

```
105 Вызывает j.m_value.destroy(j.m_type)
106 Записывает в j.m_type значение value_t::binary
107 Обновляет j.m_value операцией = typename с BasicJsonType::binary_t(std::move(b))
108 Вызывает j.assert_invariant()
```

<a id="sym-619655"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 116 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::number_float_t val)
```

AST · строки 116–122

```
118 Вызывает j.m_value.destroy(j.m_type)
119 Записывает в j.m_type значение value_t::number_float
120 Записывает в j.m_value значение val
121 Вызывает j.assert_invariant()
```

<a id="sym-619656"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 129 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::number_unsigned_t val)
```

AST · строки 129–135

```
131 Вызывает j.m_value.destroy(j.m_type)
132 Записывает в j.m_type значение value_t::number_unsigned
133 Записывает в j.m_value значение val
134 Вызывает j.assert_invariant()
```

<a id="sym-619657"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 142 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::number_integer_t val)
```

AST · строки 142–148

```
144 Вызывает j.m_value.destroy(j.m_type)
145 Записывает в j.m_type значение value_t::number_integer
146 Записывает в j.m_value значение val
147 Вызывает j.assert_invariant()
```

<a id="sym-619658"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 155 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const typename BasicJsonType::array_t & arr)
```

AST · строки 155–162

```
157 Вызывает j.m_value.destroy(j.m_type)
158 Записывает в j.m_type значение value_t::array
159 Записывает в j.m_value значение arr
160 Вызывает j.set_parents()
161 Вызывает j.assert_invariant()
```

<a id="sym-619659"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 165 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::array_t && arr)
```

AST · строки 165–172

```
167 Вызывает j.m_value.destroy(j.m_type)
168 Записывает в j.m_type значение value_t::array
169 Записывает в j.m_value значение std::move(arr)
170 Вызывает j.set_parents()
171 Вызывает j.assert_invariant()
```

<a id="sym-619660"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 177 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const CompatibleArrayType & arr)
```

AST · строки 177–187

```
179 Объявляет — using std::begin;
180 Объявляет — using std::end;
182 Вызывает j.m_value.destroy(j.m_type)
183 Записывает в j.m_type значение value_t::array
184 Записывает в j.m_value.array значение j.template create<typename BasicJsonType::array_t>(begin(arr), end(arr))
185 Вызывает j.set_parents()
186 Вызывает j.assert_invariant()
```

<a id="sym-619661"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 190 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const std::vector<bool> & arr)
```

AST · строки 190–202

```
192 Вызывает j.m_value.destroy(j.m_type)
193 Записывает в j.m_type значение value_t::array
194 Записывает в j.m_value значение value_t::array
195 Вызывает j.m_value.array->reserve(arr.size())
196 Перебор — for (const bool x : arr)
198   Вызывает j.m_value.array->push_back(x)
199   Вызывает j.set_parent(j.m_value.array->back())
201 Вызывает j.assert_invariant()
```

<a id="sym-619662"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 206 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const std::valarray<T> & arr)
```

AST · строки 206–218

```
208 Вызывает j.m_value.destroy(j.m_type)
209 Записывает в j.m_type значение value_t::array
210 Записывает в j.m_value значение value_t::array
211 Вызывает j.m_value.array->resize(arr.size())
212 Если (arr.size() > 0)
214   Вызывает std::copy(std::begin(arr), std::end(arr), j.m_value.array->begin())
216 Вызывает j.set_parents()
217 Вызывает j.assert_invariant()
```

<a id="sym-619663"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 225 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const typename BasicJsonType::object_t & obj)
```

AST · строки 225–232

```
227 Вызывает j.m_value.destroy(j.m_type)
228 Записывает в j.m_type значение value_t::object
229 Записывает в j.m_value значение obj
230 Вызывает j.set_parents()
231 Вызывает j.assert_invariant()
```

<a id="sym-619664"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 235 · function

```
void detail::external_constructor::construct(BasicJsonType & j,typename BasicJsonType::object_t && obj)
```

AST · строки 235–242

```
237 Вызывает j.m_value.destroy(j.m_type)
238 Записывает в j.m_type значение value_t::object
239 Записывает в j.m_value значение std::move(obj)
240 Вызывает j.set_parents()
241 Вызывает j.assert_invariant()
```

<a id="sym-619665"></a>

## detail::external_constructor::construct

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 246 · function

```
void detail::external_constructor::construct(BasicJsonType & j,const CompatibleObjectType & obj)
```

AST · строки 246–256

```
248 Объявляет — using std::begin;
249 Объявляет — using std::end;
251 Вызывает j.m_value.destroy(j.m_type)
252 Записывает в j.m_type значение value_t::object
253 Записывает в j.m_value.object значение j.template create<typename BasicJsonType::object_t>(begin(obj), end(obj))
254 Вызывает j.set_parents()
255 Вызывает j.assert_invariant()
```

<a id="sym-619666"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 265 · function

```
void detail::to_json(BasicJsonType & j,T b)
```

AST · строки 265–268

```
267 Вызывает external_constructor<value_t::boolean>::construct(j, b)
```

<a id="sym-619667"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 278 · function

```
void detail::to_json(BasicJsonType & j,const BoolRef & b)
```

AST · строки 278–281

```
280 Вызывает external_constructor<value_t::boolean>::construct(j, static_cast<typename BasicJsonType::boolean_t>(b))
```

<a id="sym-619668"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 285 · function

```
void detail::to_json(BasicJsonType & j,const CompatibleString & s)
```

AST · строки 285–288

```
287 Вызывает external_constructor<value_t::string>::construct(j, s)
```

<a id="sym-619669"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 291 · function

```
void detail::to_json(BasicJsonType & j,typename BasicJsonType::string_t && s)
```

AST · строки 291–294

```
293 Вызывает external_constructor<value_t::string>::construct(j, std::move(s))
```

<a id="sym-619670"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 298 · function

```
void detail::to_json(BasicJsonType & j,FloatType val)
```

AST · строки 298–301

```
300 Вызывает external_constructor<value_t::number_float>::construct(j, static_cast<typename BasicJsonType::number_float_t>(val))
```

<a id="sym-619671"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 305 · function

```
void detail::to_json(BasicJsonType & j,CompatibleNumberUnsignedType val)
```

AST · строки 305–308

```
307 Вызывает external_constructor<value_t::number_unsigned>::construct(j, static_cast<typename BasicJsonType::number_unsigned_t>(val))
```

<a id="sym-619672"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 312 · function

```
void detail::to_json(BasicJsonType & j,CompatibleNumberIntegerType val)
```

AST · строки 312–315

```
314 Вызывает external_constructor<value_t::number_integer>::construct(j, static_cast<typename BasicJsonType::number_integer_t>(val))
```

<a id="sym-619673"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 320 · function

```
void detail::to_json(BasicJsonType & j,EnumType e)
```

AST · строки 320–324

```
322 Операция — using underlying_type = typename std::underlying_type<EnumType>::type;
323 Вызывает external_constructor<value_t::number_integer>::construct(j, static_cast<underlying_type>(e))
```

<a id="sym-619674"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 328 · function

```
void detail::to_json(BasicJsonType & j,const std::vector<bool> & e)
```

AST · строки 328–331

```
330 Вызывает external_constructor<value_t::array>::construct(j, e)
```

<a id="sym-619675"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 341 · function

```
void detail::to_json(BasicJsonType & j,const CompatibleArrayType & arr)
```

AST · строки 341–344

```
343 Вызывает external_constructor<value_t::array>::construct(j, arr)
```

<a id="sym-619676"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 347 · function

```
void detail::to_json(BasicJsonType & j,const typename BasicJsonType::binary_t & bin)
```

AST · строки 347–350

```
349 Вызывает external_constructor<value_t::binary>::construct(j, bin)
```

<a id="sym-619677"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 354 · function

```
void detail::to_json(BasicJsonType & j,const std::valarray<T> & arr)
```

AST · строки 354–357

```
356 Вызывает external_constructor<value_t::array>::construct(j, std::move(arr))
```

<a id="sym-619678"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 360 · function

```
void detail::to_json(BasicJsonType & j,typename BasicJsonType::array_t && arr)
```

AST · строки 360–363

```
362 Вызывает external_constructor<value_t::array>::construct(j, std::move(arr))
```

<a id="sym-619679"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 367 · function

```
void detail::to_json(BasicJsonType & j,const CompatibleObjectType & obj)
```

AST · строки 367–370

```
369 Вызывает external_constructor<value_t::object>::construct(j, obj)
```

<a id="sym-619680"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 373 · function

```
void detail::to_json(BasicJsonType & j,typename BasicJsonType::object_t && obj)
```

AST · строки 373–376

```
375 Вызывает external_constructor<value_t::object>::construct(j, std::move(obj))
```

<a id="sym-619681"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 383 · function

```
void detail::to_json(BasicJsonType & j,const T (& arr)[N])
```

AST · строки 383–386

```
385 Вызывает external_constructor<value_t::array>::construct(j, arr)
```

<a id="sym-619682"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 389 · function

```
void detail::to_json(BasicJsonType & j,const std::pair<T1,T2> & p)
```

AST · строки 389–392

```
391 Записывает в j значение { p.first, p.second }
```

<a id="sym-619683"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 397 · function

```
void detail::to_json(BasicJsonType & j,const T & b)
```

AST · строки 397–400

```
399 Записывает в j значение { {b.key(), b.value()} }
```

<a id="sym-619684"></a>

## detail::to_json_tuple_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 403 · function

```
void detail::to_json_tuple_impl(BasicJsonType & j,const Tuple & t,index_sequence<Idx...>)
```

AST · строки 403–406

```
405 Записывает в j значение { std::get<Idx>(t)... }
```

<a id="sym-619685"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 409 · function

```
void detail::to_json(BasicJsonType & j,const T & t)
```

Передаёт управление to_json_tuple_impl с аргументами j, t, make_index_sequence<std::tuple_size<T>::value> {}. Сам вызов записан как отдельная инструкция.

AST · строки 409–412

```
411 Вызывает to_json_tuple_impl(j, t, make_index_sequence<std::tuple_size<T>::value> {})
```

<a id="sym-619686"></a>

## detail::to_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 416 · function

```
void detail::to_json(BasicJsonType & j,const std_fs::path & p)
```

AST · строки 416–419

```
418 Записывает в j значение p.string()
```

<a id="sym-619687"></a>

## detail::to_json_fn::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/conversions/to_json.hpp, строка 425 · function

```
auto detail::to_json_fn::operator ()(BasicJsonType & j,T && val) const
```

AST · строки 425–429

```
428 Возвращает to_json(j, std::forward<T>(val))
```

<a id="sym-619688"></a>

## detail::exception::what

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 40 · function

```
const char * detail::exception::what() const
```

Возвращает результат m.what без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает m.what()
```

<a id="sym-619689"></a>

## detail::exception::exception

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 50 · function

```
detail::exception::exception(int id_,const char * what_arg)
```

AST · строки 50–50

```
50 Инициализирует — : id(id_), m(what_arg)
50 Пустое тело функции.
```

<a id="sym-619690"></a>

## detail::exception::name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 52 · function

```
std::string detail::exception::name(const std::string & ename,int id_)
```

AST · строки 52–55

```
54 Возвращает concat("[json.exception.", ename, '.', std::to_string(id_), "] ")
```

<a id="sym-619691"></a>

## detail::exception::diagnostics

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 57 · function

```
std::string detail::exception::diagnostics(std::nullptr_t)
```

AST · строки 57–60

```
59 Возвращает ""
```

<a id="sym-619692"></a>

## detail::exception::diagnostics

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 63 · function

```
std::string detail::exception::diagnostics(const BasicJsonType * leaf_element)
```

AST с фрагментами · строки 63–125

```
65 Ветка препроцессора — #if JSON_DIAGNOSTICS
66   Объявляет — std::vector<std::string> tokens;
67   Цикл — for (const auto* current = leaf_element; current != nullptr && current->m_parent != nullptr; current = current->m_parent)
69     Выбор ветви — switch (current->m_parent->type())
71       Ветка value_t::array
73         Цикл — for (std::size_t i = 0; i < current->m_parent->m_value.array->size(); ++i)
75           Если (&current->m_parent->m_value.array->operator[](i) == current)
77             Вызывает tokens.emplace_back(std::to_string(i))
78             Выходит из ближайшего цикла или switch — break;
81         Выходит из ближайшего цикла или switch — break;
84       Ветка value_t::object
86         Перебор — for (const auto& element : *current->m_parent->m_value.object)
88           Если (&element.second == current)
90             Вызывает tokens.emplace_back(element.first.c_str())
91             Выходит из ближайшего цикла или switch — break;
94         Выходит из ближайшего цикла или switch — break;
97       Ветка value_t::null
98       Ветка value_t::string
99       Ветка value_t::boolean
100       Ветка value_t::number_integer
101       Ветка value_t::number_unsigned
102       Ветка value_t::number_float
103       Ветка value_t::binary
104       Ветка value_t::discarded
105       Ветка default
106         Выходит из ближайшего цикла или switch — break;
110   Если (tokens.empty())
112     Возвращает ""
115   Объявляет — auto str = std::accumulate(tokens.rbegin(), tokens.rend(), std::string{}, [](const std::string & a, const std::string & b) { return concat(a, '/', detail::escape(b)); });
120   Возвращает concat('(', str, ") ")
121   Ветка препроцессора — #else
122     Вызывает static_cast<void>(leaf_element)
123     Возвращает ""
```

<a id="sym-619693"></a>

## detail::exception::diagnostics::__anon36caffca0102

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 117 · function

```
detail::exception::diagnostics::__anon36caffca0102(const std::string & a, const std::string & b)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — []
118 Возвращает concat(a, '/', detail::escape(b))
```

<a id="sym-619694"></a>

## detail::parse_error::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 147 · function

```
parse_error detail::parse_error::create(int id_,const position_t & pos,const std::string & what_arg,BasicJsonContext context)
```

AST · строки 147–152

```
149 Объявляет — std::string w = concat(exception::name("parse_error", id_), "parse error", position_string(pos), ": ", exception::diagnostics(context), what_arg);
151 Возвращает {id_, pos.chars_read_total, w.c_str()}
```

<a id="sym-619695"></a>

## detail::parse_error::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 155 · function

```
parse_error detail::parse_error::create(int id_,std::size_t byte_,const std::string & what_arg,BasicJsonContext context)
```

AST · строки 155–161

```
157 Объявляет — std::string w = concat(exception::name("parse_error", id_), "parse error", (byte_ != 0 ? (concat(" at byte ", std::to_string(byte_))) : ""), ": ", exception::diagnostics(context), what_arg);
160 Возвращает {id_, byte_, w.c_str()}
```

<a id="sym-619696"></a>

## detail::parse_error::parse_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 175 · function

```
detail::parse_error::parse_error(int id_,std::size_t byte_,const char * what_arg)
```

AST · строки 175–176

```
176 Инициализирует — : exception(id_, what_arg), byte(byte_)
176 Пустое тело функции.
```

<a id="sym-619697"></a>

## detail::parse_error::position_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 178 · function

```
std::string detail::parse_error::position_string(const position_t & pos)
```

AST · строки 178–182

```
180 Возвращает concat(" at line ", std::to_string(pos.lines_read + 1), ", column ", std::to_string(pos.chars_read_current_line))
```

<a id="sym-619698"></a>

## detail::invalid_iterator::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 191 · function

```
invalid_iterator detail::invalid_iterator::create(int id_,const std::string & what_arg,BasicJsonContext context)
```

AST · строки 191–195

```
193 Объявляет — std::string w = concat(exception::name("invalid_iterator", id_), exception::diagnostics(context), what_arg);
194 Возвращает {id_, w.c_str()}
```

<a id="sym-619699"></a>

## detail::invalid_iterator::invalid_iterator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 199 · function

```
detail::invalid_iterator::invalid_iterator(int id_,const char * what_arg)
```

AST · строки 199–200

```
200 Инициализирует — : exception(id_, what_arg)
200 Пустое тело функции.
```

<a id="sym-619700"></a>

## detail::type_error::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 209 · function

```
type_error detail::type_error::create(int id_,const std::string & what_arg,BasicJsonContext context)
```

AST · строки 209–213

```
211 Объявляет — std::string w = concat(exception::name("type_error", id_), exception::diagnostics(context), what_arg);
212 Возвращает {id_, w.c_str()}
```

<a id="sym-619701"></a>

## detail::type_error::type_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 217 · function

```
detail::type_error::type_error(int id_,const char * what_arg)
```

AST · строки 217–217

```
217 Инициализирует — : exception(id_, what_arg)
217 Пустое тело функции.
```

<a id="sym-619702"></a>

## detail::out_of_range::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 226 · function

```
out_of_range detail::out_of_range::create(int id_,const std::string & what_arg,BasicJsonContext context)
```

AST · строки 226–230

```
228 Объявляет — std::string w = concat(exception::name("out_of_range", id_), exception::diagnostics(context), what_arg);
229 Возвращает {id_, w.c_str()}
```

<a id="sym-619703"></a>

## detail::out_of_range::out_of_range

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 234 · function

```
detail::out_of_range::out_of_range(int id_,const char * what_arg)
```

AST · строки 234–234

```
234 Инициализирует — : exception(id_, what_arg)
234 Пустое тело функции.
```

<a id="sym-619704"></a>

## detail::other_error::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 243 · function

```
other_error detail::other_error::create(int id_,const std::string & what_arg,BasicJsonContext context)
```

AST · строки 243–247

```
245 Объявляет — std::string w = concat(exception::name("other_error", id_), exception::diagnostics(context), what_arg);
246 Возвращает {id_, w.c_str()}
```

<a id="sym-619705"></a>

## detail::other_error::other_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/exceptions.hpp, строка 251 · function

```
detail::other_error::other_error(int id_,const char * what_arg)
```

AST · строки 251–251

```
251 Инициализирует — : exception(id_, what_arg)
251 Пустое тело функции.
```

<a id="sym-619706"></a>

## detail::combine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/hash.hpp, строка 23 · function

```
std::size_t detail::combine(std::size_t seed,std::size_t h)
```

AST · строки 23–27

```
25 Обновляет seed операцией ^= с h + 0x9e3779b9 + (seed << 6U) + (seed >> 2U)
26 Возвращает seed
```

<a id="sym-619707"></a>

## detail::hash

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/hash.hpp, строка 41 · function

```
std::size_t detail::hash(const BasicJsonType & j)
```

AST · строки 41–126

```
43 Операция — using string_t = typename BasicJsonType::string_t;
44 Операция — using number_integer_t = typename BasicJsonType::number_integer_t;
45 Операция — using number_unsigned_t = typename BasicJsonType::number_unsigned_t;
46 Операция — using number_float_t = typename BasicJsonType::number_float_t;
48 Объявляет — const auto type = static_cast<std::size_t>(j.type());
49 Выбор ветви — switch (j.type())
51   Ветка BasicJsonType::value_t::null
52   Ветка BasicJsonType::value_t::discarded
54     Возвращает combine(type, 0)
57   Ветка BasicJsonType::value_t::object
59     Объявляет — auto seed = combine(type, j.size());
60     Перебор — for (const auto& element : j.items())
62       Объявляет — const auto h = std::hash<string_t> {}(element.key());
63       Записывает в seed значение combine(seed, h)
64       Записывает в seed значение combine(seed, hash(element.value()))
66     Возвращает seed
69   Ветка BasicJsonType::value_t::array
71     Объявляет — auto seed = combine(type, j.size());
72     Перебор — for (const auto& element : j)
74       Записывает в seed значение combine(seed, hash(element))
76     Возвращает seed
79   Ветка BasicJsonType::value_t::string
81     Объявляет — const auto h = std::hash<string_t> {}(j.template get_ref<const string_t&>());
82     Возвращает combine(type, h)
85   Ветка BasicJsonType::value_t::boolean
87     Объявляет — const auto h = std::hash<bool> {}(j.template get<bool>());
88     Возвращает combine(type, h)
91   Ветка BasicJsonType::value_t::number_integer
93     Объявляет — const auto h = std::hash<number_integer_t> {}(j.template get<number_integer_t>());
94     Возвращает combine(type, h)
97   Ветка BasicJsonType::value_t::number_unsigned
99     Объявляет — const auto h = std::hash<number_unsigned_t> {}(j.template get<number_unsigned_t>());
100     Возвращает combine(type, h)
103   Ветка BasicJsonType::value_t::number_float
105     Объявляет — const auto h = std::hash<number_float_t> {}(j.template get<number_float_t>());
106     Возвращает combine(type, h)
109   Ветка BasicJsonType::value_t::binary
111     Объявляет — auto seed = combine(type, j.get_binary().size());
112     Объявляет — const auto h = std::hash<bool> {}(j.get_binary().has_subtype());
113     Записывает в seed значение combine(seed, h)
114     Записывает в seed значение combine(seed, static_cast<std::size_t>(j.get_binary().subtype()))
115     Перебор — for (const auto byte : j.get_binary())
117       Записывает в seed значение combine(seed, std::hash<std::uint8_t> {}(byte))
119     Возвращает seed
122   Ветка default
123     Вызывает JSON_ASSERT(false)
124     Возвращает 0
```

<a id="sym-619708"></a>

## detail::little_endianness

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 53 · function

```
bool detail::little_endianness(int num=1)
```

AST · строки 53–56

```
55 Возвращает *reinterpret_cast<char*>(&num) == 1
```

<a id="sym-619709"></a>

## detail::binary_reader::binary_reader

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 84 · function

```
detail::binary_reader::binary_reader(InputAdapterType && adapter,const input_format_t format=input_format_t::json)
```

AST · строки 84–87

```
84 Инициализирует — : ia(std::move(adapter)), input_format(format)
86 Операция — (void)detail::is_sax_static_asserts<SAX, BasicJsonType> {}
```

<a id="sym-619710"></a>

## detail::binary_reader::binary_reader

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 90 · prototype

```
detail::binary_reader::binary_reader(const binary_reader &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-619711"></a>

## detail::binary_reader::binary_reader

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 91 · prototype

```
detail::binary_reader::binary_reader(binary_reader &&)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619712"></a>

## detail::binary_reader::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 92 · prototype

```
binary_reader & detail::binary_reader::operator =(const binary_reader &)
```

Явное объявление · строки 92–92

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619713"></a>

## detail::binary_reader::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 93 · prototype

```
binary_reader & detail::binary_reader::operator =(binary_reader &&)
```

Явное объявление · строки 93–93

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619714"></a>

## detail::binary_reader::~binary_reader

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 94 · prototype

```
detail::binary_reader::~binary_reader()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619715"></a>

## detail::binary_reader::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 105 · function

```
JSON_HEDLEY_NON_NULL (3)bool detail::binary_reader::sax_parse(const input_format_t format,json_sax_t * sax_,const bool strict=true,const cbor_tag_handler_t tag_handler=cbor_tag_handler_t::error)
```

AST · строки 105–157

```
110 Записывает в sax значение sax_
111 Объявляет — bool result = false;
113 Выбор ветви — switch (format)
115   Ветка input_format_t::bson
116     Записывает в result значение parse_bson_internal()
117     Выходит из ближайшего цикла или switch — break;
119   Ветка input_format_t::cbor
120     Записывает в result значение parse_cbor_internal(true, tag_handler)
121     Выходит из ближайшего цикла или switch — break;
123   Ветка input_format_t::msgpack
124     Записывает в result значение parse_msgpack_internal()
125     Выходит из ближайшего цикла или switch — break;
127   Ветка input_format_t::ubjson
128   Ветка input_format_t::bjdata
129     Записывает в result значение parse_ubjson_internal()
130     Выходит из ближайшего цикла или switch — break;
132   Ветка input_format_t::json
133   Ветка default
134     Вызывает JSON_ASSERT(false)
138 Если (result && strict)
140   Если (input_format == input_format_t::ubjson || input_format == input_format_t::bjdata)
142     Вызывает get_ignore_noop()
144   Иначе
146     Вызывает get()
149   Если (JSON_HEDLEY_UNLIKELY(current != std::char_traits<char_type>::eof()))
151     Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(110, chars_read, exception_message(input_format, concat("expected end of input; last byte: 0x", get_token_string()), "value"), nullptr))
156 Возвращает result
```

<a id="sym-619716"></a>

## detail::binary_reader::parse_bson_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 168 · function

```
bool detail::binary_reader::parse_bson_internal()
```

AST · строки 168–184

```
170 Объявляет — std::int32_t document_size{};
171 Вызывает get_number<std::int32_t, true>(input_format_t::bson, document_size)
173 Если (JSON_HEDLEY_UNLIKELY(!sax->start_object(static_cast<std::size_t>(-1))))
175   Возвращает false
178 Если (JSON_HEDLEY_UNLIKELY(!parse_bson_element_list(/*is_array*/false)))
180   Возвращает false
183 Возвращает sax->end_object()
```

<a id="sym-619717"></a>

## detail::binary_reader::get_bson_cstr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 193 · function

```
bool detail::binary_reader::get_bson_cstr(string_t & result)
```

AST · строки 193–209

```
195 Объявляет — auto out = std::back_inserter(result);
196 Цикл с условием — while (true)
198   Вызывает get()
199   Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format_t::bson, "cstring")))
201     Возвращает false
203   Если (current == 0x00)
205     Возвращает true
207   Записывает в *out++ значение static_cast<typename string_t::value_type>(current)
```

<a id="sym-619718"></a>

## detail::binary_reader::get_bson_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 223 · function

```
bool detail::binary_reader::get_bson_string(const NumberType len,string_t & result)
```

AST · строки 223–233

```
225 Если (JSON_HEDLEY_UNLIKELY(len < 1))
227   Объявляет — auto last_token = get_token_string();
228   Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format_t::bson, concat("string length must be at least 1, is ", std::to_string(len)), "string"), nullptr))
232 Возвращает get_string(input_format_t::bson, len - static_cast<NumberType>(1), result) && get() != std::char_traits<char_type>::eof()
```

<a id="sym-619719"></a>

## detail::binary_reader::get_bson_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 245 · function

```
bool detail::binary_reader::get_bson_binary(const NumberType len,binary_t & result)
```

AST · строки 245–260

```
247 Если (JSON_HEDLEY_UNLIKELY(len < 0))
249   Объявляет — auto last_token = get_token_string();
250   Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format_t::bson, concat("byte array length cannot be negative, is ", std::to_string(len)), "binary"), nullptr))
255 Объявляет — std::uint8_t subtype{};
256 Вызывает get_number<std::uint8_t>(input_format_t::bson, subtype)
257 Вызывает result.set_subtype(subtype)
259 Возвращает get_binary(input_format_t::bson, len, result)
```

<a id="sym-619720"></a>

## detail::binary_reader::parse_bson_element_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 272 · function

```
bool detail::binary_reader::parse_bson_element_internal(const char_int_type element_type,const std::size_t element_type_parse_position)
```

AST · строки 272–338

```
275 Выбор ветви — switch (element_type)
277   Ветка 0x01
279     Объявляет — double number{};
280     Возвращает get_number<double, true>(input_format_t::bson, number) && sax->number_float(static_cast<number_float_t>(number), "")
283   Ветка 0x02
285     Объявляет — std::int32_t len{};
286     Объявляет — string_t value;
287     Возвращает get_number<std::int32_t, true>(input_format_t::bson, len) && get_bson_string(len, value) && sax->string(value)
290   Ветка 0x03
292     Возвращает parse_bson_internal()
295   Ветка 0x04
297     Возвращает parse_bson_array()
300   Ветка 0x05
302     Объявляет — std::int32_t len{};
303     Объявляет — binary_t value;
304     Возвращает get_number<std::int32_t, true>(input_format_t::bson, len) && get_bson_binary(len, value) && sax->binary(value)
307   Ветка 0x08
309     Возвращает sax->boolean(get() != 0)
312   Ветка 0x0A
314     Возвращает sax->null()
317   Ветка 0x10
319     Объявляет — std::int32_t value{};
320     Возвращает get_number<std::int32_t, true>(input_format_t::bson, value) && sax->number_integer(value)
323   Ветка 0x12
325     Объявляет — std::int64_t value{};
326     Возвращает get_number<std::int64_t, true>(input_format_t::bson, value) && sax->number_integer(value)
329   Ветка default
331     Объявляет — std::array<char, 3> cr{{}};
332     Вызывает static_cast<void>((std::snprintf)(cr.data(), cr.size(), "%.2hhX", static_cast<unsigned char>(element_type)))
333     Объявляет — std::string cr_str{cr.data()};
334     Возвращает sax->parse_error(element_type_parse_position, cr_str, parse_error::create(114, element_type_parse_position, concat("Unsupported BSON record type 0x", cr_str), nullptr))
```

<a id="sym-619721"></a>

## detail::binary_reader::parse_bson_element_list

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 352 · function

```
bool detail::binary_reader::parse_bson_element_list(const bool is_array)
```

AST · строки 352–384

```
354 Объявляет — string_t key;
356 Цикл с условием — while (auto element_type = get())
358   Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format_t::bson, "element list")))
360     Возвращает false
363   Объявляет — const std::size_t element_type_parse_position = chars_read;
364   Если (JSON_HEDLEY_UNLIKELY(!get_bson_cstr(key)))
366     Возвращает false
369   Если (!is_array && !sax->key(key))
371     Возвращает false
374   Если (JSON_HEDLEY_UNLIKELY(!parse_bson_element_internal(element_type, element_type_parse_position)))
376     Возвращает false
380   Вызывает key.clear()
383 Возвращает true
```

<a id="sym-619722"></a>

## detail::binary_reader::parse_bson_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 390 · function

```
bool detail::binary_reader::parse_bson_array()
```

AST · строки 390–406

```
392 Объявляет — std::int32_t document_size{};
393 Вызывает get_number<std::int32_t, true>(input_format_t::bson, document_size)
395 Если (JSON_HEDLEY_UNLIKELY(!sax->start_array(static_cast<std::size_t>(-1))))
397   Возвращает false
400 Если (JSON_HEDLEY_UNLIKELY(!parse_bson_element_list(/*is_array*/true)))
402   Возвращает false
405 Возвращает sax->end_array()
```

<a id="sym-619723"></a>

## detail::binary_reader::parse_cbor_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 420 · function

```
bool detail::binary_reader::parse_cbor_internal(const bool get_char,const cbor_tag_handler_t tag_handler)
```

AST · строки 420–898

```
423 Выбор ветви — switch (get_char ? get() : current)
426   Ветка std::char_traits<char_type>::eof()
427     Возвращает unexpect_eof(input_format_t::cbor, "value")
430   Ветка 0x00
431   Ветка 0x01
432   Ветка 0x02
433   Ветка 0x03
434   Ветка 0x04
435   Ветка 0x05
436   Ветка 0x06
437   Ветка 0x07
438   Ветка 0x08
439   Ветка 0x09
440   Ветка 0x0A
441   Ветка 0x0B
442   Ветка 0x0C
443   Ветка 0x0D
444   Ветка 0x0E
445   Ветка 0x0F
446   Ветка 0x10
447   Ветка 0x11
448   Ветка 0x12
449   Ветка 0x13
450   Ветка 0x14
451   Ветка 0x15
452   Ветка 0x16
453   Ветка 0x17
454     Возвращает sax->number_unsigned(static_cast<number_unsigned_t>(current))
456   Ветка 0x18
458     Объявляет — std::uint8_t number{};
459     Возвращает get_number(input_format_t::cbor, number) && sax->number_unsigned(number)
462   Ветка 0x19
464     Объявляет — std::uint16_t number{};
465     Возвращает get_number(input_format_t::cbor, number) && sax->number_unsigned(number)
468   Ветка 0x1A
470     Объявляет — std::uint32_t number{};
471     Возвращает get_number(input_format_t::cbor, number) && sax->number_unsigned(number)
474   Ветка 0x1B
476     Объявляет — std::uint64_t number{};
477     Возвращает get_number(input_format_t::cbor, number) && sax->number_unsigned(number)
481   Ветка 0x20
482   Ветка 0x21
483   Ветка 0x22
484   Ветка 0x23
485   Ветка 0x24
486   Ветка 0x25
487   Ветка 0x26
488   Ветка 0x27
489   Ветка 0x28
490   Ветка 0x29
491   Ветка 0x2A
492   Ветка 0x2B
493   Ветка 0x2C
494   Ветка 0x2D
495   Ветка 0x2E
496   Ветка 0x2F
497   Ветка 0x30
498   Ветка 0x31
499   Ветка 0x32
500   Ветка 0x33
501   Ветка 0x34
502   Ветка 0x35
503   Ветка 0x36
504   Ветка 0x37
505     Возвращает sax->number_integer(static_cast<std::int8_t>(0x20 - 1 - current))
507   Ветка 0x38
509     Объявляет — std::uint8_t number{};
510     Возвращает get_number(input_format_t::cbor, number) && sax->number_integer(static_cast<number_integer_t>(-1) - number)
513   Ветка 0x39
515     Объявляет — std::uint16_t number{};
516     Возвращает get_number(input_format_t::cbor, number) && sax->number_integer(static_cast<number_integer_t>(-1) - number)
519   Ветка 0x3A
521     Объявляет — std::uint32_t number{};
522     Возвращает get_number(input_format_t::cbor, number) && sax->number_integer(static_cast<number_integer_t>(-1) - number)
525   Ветка 0x3B
527     Объявляет — std::uint64_t number{};
528     Возвращает get_number(input_format_t::cbor, number) && sax->number_integer(static_cast<number_integer_t>(-1) - static_cast<number_integer_t>(number))
533   Ветка 0x40
534   Ветка 0x41
535   Ветка 0x42
536   Ветка 0x43
537   Ветка 0x44
538   Ветка 0x45
539   Ветка 0x46
540   Ветка 0x47
541   Ветка 0x48
542   Ветка 0x49
543   Ветка 0x4A
544   Ветка 0x4B
545   Ветка 0x4C
546   Ветка 0x4D
547   Ветка 0x4E
548   Ветка 0x4F
549   Ветка 0x50
550   Ветка 0x51
551   Ветка 0x52
552   Ветка 0x53
553   Ветка 0x54
554   Ветка 0x55
555   Ветка 0x56
556   Ветка 0x57
557   Ветка 0x58
558   Ветка 0x59
559   Ветка 0x5A
560   Ветка 0x5B
561   Ветка 0x5F
563     Объявляет — binary_t b;
564     Возвращает get_cbor_binary(b) && sax->binary(b)
568   Ветка 0x60
569   Ветка 0x61
570   Ветка 0x62
571   Ветка 0x63
572   Ветка 0x64
573   Ветка 0x65
574   Ветка 0x66
575   Ветка 0x67
576   Ветка 0x68
577   Ветка 0x69
578   Ветка 0x6A
579   Ветка 0x6B
580   Ветка 0x6C
581   Ветка 0x6D
582   Ветка 0x6E
583   Ветка 0x6F
584   Ветка 0x70
585   Ветка 0x71
586   Ветка 0x72
587   Ветка 0x73
588   Ветка 0x74
589   Ветка 0x75
590   Ветка 0x76
591   Ветка 0x77
592   Ветка 0x78
593   Ветка 0x79
594   Ветка 0x7A
595   Ветка 0x7B
596   Ветка 0x7F
598     Объявляет — string_t s;
599     Возвращает get_cbor_string(s) && sax->string(s)
603   Ветка 0x80
604   Ветка 0x81
605   Ветка 0x82
606   Ветка 0x83
607   Ветка 0x84
608   Ветка 0x85
609   Ветка 0x86
610   Ветка 0x87
611   Ветка 0x88
612   Ветка 0x89
613   Ветка 0x8A
614   Ветка 0x8B
615   Ветка 0x8C
616   Ветка 0x8D
617   Ветка 0x8E
618   Ветка 0x8F
619   Ветка 0x90
620   Ветка 0x91
621   Ветка 0x92
622   Ветка 0x93
623   Ветка 0x94
624   Ветка 0x95
625   Ветка 0x96
626   Ветка 0x97
627     Возвращает get_cbor_array( conditional_static_cast<std::size_t>(static_cast<unsigned int>(current) & 0x1Fu), tag_handler)
630   Ветка 0x98
632     Объявляет — std::uint8_t len{};
633     Возвращает get_number(input_format_t::cbor, len) && get_cbor_array(static_cast<std::size_t>(len), tag_handler)
636   Ветка 0x99
638     Объявляет — std::uint16_t len{};
639     Возвращает get_number(input_format_t::cbor, len) && get_cbor_array(static_cast<std::size_t>(len), tag_handler)
642   Ветка 0x9A
644     Объявляет — std::uint32_t len{};
645     Возвращает get_number(input_format_t::cbor, len) && get_cbor_array(conditional_static_cast<std::size_t>(len), tag_handler)
648   Ветка 0x9B
650     Объявляет — std::uint64_t len{};
651     Возвращает get_number(input_format_t::cbor, len) && get_cbor_array(conditional_static_cast<std::size_t>(len), tag_handler)
654   Ветка 0x9F
655     Возвращает get_cbor_array(static_cast<std::size_t>(-1), tag_handler)
658   Ветка 0xA0
659   Ветка 0xA1
660   Ветка 0xA2
661   Ветка 0xA3
662   Ветка 0xA4
663   Ветка 0xA5
664   Ветка 0xA6
665   Ветка 0xA7
666   Ветка 0xA8
667   Ветка 0xA9
668   Ветка 0xAA
669   Ветка 0xAB
670   Ветка 0xAC
671   Ветка 0xAD
672   Ветка 0xAE
673   Ветка 0xAF
674   Ветка 0xB0
675   Ветка 0xB1
676   Ветка 0xB2
677   Ветка 0xB3
678   Ветка 0xB4
679   Ветка 0xB5
680   Ветка 0xB6
681   Ветка 0xB7
682     Возвращает get_cbor_object(conditional_static_cast<std::size_t>(static_cast<unsigned int>(current) & 0x1Fu), tag_handler)
684   Ветка 0xB8
686     Объявляет — std::uint8_t len{};
687     Возвращает get_number(input_format_t::cbor, len) && get_cbor_object(static_cast<std::size_t>(len), tag_handler)
690   Ветка 0xB9
692     Объявляет — std::uint16_t len{};
693     Возвращает get_number(input_format_t::cbor, len) && get_cbor_object(static_cast<std::size_t>(len), tag_handler)
696   Ветка 0xBA
698     Объявляет — std::uint32_t len{};
699     Возвращает get_number(input_format_t::cbor, len) && get_cbor_object(conditional_static_cast<std::size_t>(len), tag_handler)
702   Ветка 0xBB
704     Объявляет — std::uint64_t len{};
705     Возвращает get_number(input_format_t::cbor, len) && get_cbor_object(conditional_static_cast<std::size_t>(len), tag_handler)
708   Ветка 0xBF
709     Возвращает get_cbor_object(static_cast<std::size_t>(-1), tag_handler)
711   Ветка 0xC6
712   Ветка 0xC7
713   Ветка 0xC8
714   Ветка 0xC9
715   Ветка 0xCA
716   Ветка 0xCB
717   Ветка 0xCC
718   Ветка 0xCD
719   Ветка 0xCE
720   Ветка 0xCF
721   Ветка 0xD0
722   Ветка 0xD1
723   Ветка 0xD2
724   Ветка 0xD3
725   Ветка 0xD4
726   Ветка 0xD8
727   Ветка 0xD9
728   Ветка 0xDA
729   Ветка 0xDB
731     Выбор ветви — switch (tag_handler)
733       Ветка cbor_tag_handler_t::error
735         Объявляет — auto last_token = get_token_string();
736         Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format_t::cbor, concat("invalid byte: 0x", last_token), "value"), nullptr))
740       Ветка cbor_tag_handler_t::ignore
743         Выбор ветви — switch (current)
745           Ветка 0xD8
747             Объявляет — std::uint8_t subtype_to_ignore{};
748             Вызывает get_number(input_format_t::cbor, subtype_to_ignore)
749             Выходит из ближайшего цикла или switch — break;
751           Ветка 0xD9
753             Объявляет — std::uint16_t subtype_to_ignore{};
754             Вызывает get_number(input_format_t::cbor, subtype_to_ignore)
755             Выходит из ближайшего цикла или switch — break;
757           Ветка 0xDA
759             Объявляет — std::uint32_t subtype_to_ignore{};
760             Вызывает get_number(input_format_t::cbor, subtype_to_ignore)
761             Выходит из ближайшего цикла или switch — break;
763           Ветка 0xDB
765             Объявляет — std::uint64_t subtype_to_ignore{};
766             Вызывает get_number(input_format_t::cbor, subtype_to_ignore)
767             Выходит из ближайшего цикла или switch — break;
769           Ветка default
770             Выходит из ближайшего цикла или switch — break;
772         Возвращает parse_cbor_internal(true, tag_handler)
775       Ветка cbor_tag_handler_t::store
777         Объявляет — binary_t b;
779         Выбор ветви — switch (current)
781           Ветка 0xD8
783             Объявляет — std::uint8_t subtype{};
784             Вызывает get_number(input_format_t::cbor, subtype)
785             Вызывает b.set_subtype(detail::conditional_static_cast<typename binary_t::subtype_type>(subtype))
786             Выходит из ближайшего цикла или switch — break;
788           Ветка 0xD9
790             Объявляет — std::uint16_t subtype{};
791             Вызывает get_number(input_format_t::cbor, subtype)
792             Вызывает b.set_subtype(detail::conditional_static_cast<typename binary_t::subtype_type>(subtype))
793             Выходит из ближайшего цикла или switch — break;
795           Ветка 0xDA
797             Объявляет — std::uint32_t subtype{};
798             Вызывает get_number(input_format_t::cbor, subtype)
799             Вызывает b.set_subtype(detail::conditional_static_cast<typename binary_t::subtype_type>(subtype))
800             Выходит из ближайшего цикла или switch — break;
802           Ветка 0xDB
804             Объявляет — std::uint64_t subtype{};
805             Вызывает get_number(input_format_t::cbor, subtype)
806             Вызывает b.set_subtype(detail::conditional_static_cast<typename binary_t::subtype_type>(subtype))
807             Выходит из ближайшего цикла или switch — break;
809           Ветка default
810             Возвращает parse_cbor_internal(true, tag_handler)
812         Вызывает get()
813         Возвращает get_cbor_binary(b) && sax->binary(b)
816       Ветка default
817         Вызывает JSON_ASSERT(false)
818         Возвращает false
822   Ветка 0xF4
823     Возвращает sax->boolean(false)
825   Ветка 0xF5
826     Возвращает sax->boolean(true)
828   Ветка 0xF6
829     Возвращает sax->null()
831   Ветка 0xF9
833     Объявляет — const auto byte1_raw = get();
834     Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format_t::cbor, "number")))
836       Возвращает false
838     Объявляет — const auto byte2_raw = get();
839     Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format_t::cbor, "number")))
841       Возвращает false
844     Объявляет — const auto byte1 = static_cast<unsigned char>(byte1_raw);
845     Объявляет — const auto byte2 = static_cast<unsigned char>(byte2_raw);
855     Объявляет — const auto half = static_cast<unsigned int>((byte1 << 8u) + byte2);
856     Объявляет — const double val = [&half] { const int exp = (half >> 10u) & 0x1Fu; const unsigned int mant = half & 0x3FFu; JSON_ASSERT(0 <= exp&& exp <= 32); JSON_ASSERT(mant <= 1024); switch (exp) { case 0: return std::ldexp(mant, -24); case 31: return (mant == 0) ? std::numeric_limits<double>::infinity() : std::numeric_limits<double>::quiet_NaN(); default: return std::ldexp(mant + 1024, exp - 25); } }();
874     Возвращает sax->number_float((half & 0x8000u) != 0 ? static_cast<number_float_t>(-val) : static_cast<number_float_t>(val), "")
879   Ветка 0xFA
881     Объявляет — float number{};
882     Возвращает get_number(input_format_t::cbor, number) && sax->number_float(static_cast<number_float_t>(number), "")
885   Ветка 0xFB
887     Объявляет — double number{};
888     Возвращает get_number(input_format_t::cbor, number) && sax->number_float(static_cast<number_float_t>(number), "")
891   Ветка default
893     Объявляет — auto last_token = get_token_string();
894     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format_t::cbor, concat("invalid byte: 0x", last_token), "value"), nullptr))
```

<a id="sym-619724"></a>

## detail::binary_reader::parse_cbor_internal::__anond8c39a3e0102

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 857 · function

```
detail::binary_reader::parse_cbor_internal::__anond8c39a3e0102
```

Лямбда AST · строки 857–873

```
856 Захват лямбды — [&half]
858 Объявляет — const int exp = (half >> 10u) & 0x1Fu;
859 Объявляет — const unsigned int mant = half & 0x3FFu;
860 Вызывает JSON_ASSERT(0 <= exp&& exp <= 32)
861 Вызывает JSON_ASSERT(mant <= 1024)
862 Выбор ветви — switch (exp)
864   Ветка 0
865     Возвращает std::ldexp(mant, -24)
866   Ветка 31
867     Возвращает (mant == 0) ? std::numeric_limits<double>::infinity() : std::numeric_limits<double>::quiet_NaN()
870   Ветка default
871     Возвращает std::ldexp(mant + 1024, exp - 25)
```

<a id="sym-619725"></a>

## detail::binary_reader::get_cbor_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 911 · function

```
bool detail::binary_reader::get_cbor_string(string_t & result)
```

AST · строки 911–994

```
913 Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format_t::cbor, "string")))
915   Возвращает false
918 Выбор ветви — switch (current)
921   Ветка 0x60
922   Ветка 0x61
923   Ветка 0x62
924   Ветка 0x63
925   Ветка 0x64
926   Ветка 0x65
927   Ветка 0x66
928   Ветка 0x67
929   Ветка 0x68
930   Ветка 0x69
931   Ветка 0x6A
932   Ветка 0x6B
933   Ветка 0x6C
934   Ветка 0x6D
935   Ветка 0x6E
936   Ветка 0x6F
937   Ветка 0x70
938   Ветка 0x71
939   Ветка 0x72
940   Ветка 0x73
941   Ветка 0x74
942   Ветка 0x75
943   Ветка 0x76
944   Ветка 0x77
946     Возвращает get_string(input_format_t::cbor, static_cast<unsigned int>(current) & 0x1Fu, result)
949   Ветка 0x78
951     Объявляет — std::uint8_t len{};
952     Возвращает get_number(input_format_t::cbor, len) && get_string(input_format_t::cbor, len, result)
955   Ветка 0x79
957     Объявляет — std::uint16_t len{};
958     Возвращает get_number(input_format_t::cbor, len) && get_string(input_format_t::cbor, len, result)
961   Ветка 0x7A
963     Объявляет — std::uint32_t len{};
964     Возвращает get_number(input_format_t::cbor, len) && get_string(input_format_t::cbor, len, result)
967   Ветка 0x7B
969     Объявляет — std::uint64_t len{};
970     Возвращает get_number(input_format_t::cbor, len) && get_string(input_format_t::cbor, len, result)
973   Ветка 0x7F
975     Цикл с условием — while (get() != 0xFF)
977       Объявляет — string_t chunk;
978       Если (!get_cbor_string(chunk))
980         Возвращает false
982       Вызывает result.append(chunk)
984     Возвращает true
987   Ветка default
989     Объявляет — auto last_token = get_token_string();
990     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(113, chars_read, exception_message(input_format_t::cbor, concat("expected length specification (0x60-0x7B) or indefinite string type (0x7F); last byte: 0x", last_token), "string"), nullptr))
```

<a id="sym-619726"></a>

## detail::binary_reader::get_cbor_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1007 · function

```
bool detail::binary_reader::get_cbor_binary(binary_t & result)
```

AST · строки 1007–1094

```
1009 Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format_t::cbor, "binary")))
1011   Возвращает false
1014 Выбор ветви — switch (current)
1017   Ветка 0x40
1018   Ветка 0x41
1019   Ветка 0x42
1020   Ветка 0x43
1021   Ветка 0x44
1022   Ветка 0x45
1023   Ветка 0x46
1024   Ветка 0x47
1025   Ветка 0x48
1026   Ветка 0x49
1027   Ветка 0x4A
1028   Ветка 0x4B
1029   Ветка 0x4C
1030   Ветка 0x4D
1031   Ветка 0x4E
1032   Ветка 0x4F
1033   Ветка 0x50
1034   Ветка 0x51
1035   Ветка 0x52
1036   Ветка 0x53
1037   Ветка 0x54
1038   Ветка 0x55
1039   Ветка 0x56
1040   Ветка 0x57
1042     Возвращает get_binary(input_format_t::cbor, static_cast<unsigned int>(current) & 0x1Fu, result)
1045   Ветка 0x58
1047     Объявляет — std::uint8_t len{};
1048     Возвращает get_number(input_format_t::cbor, len) && get_binary(input_format_t::cbor, len, result)
1052   Ветка 0x59
1054     Объявляет — std::uint16_t len{};
1055     Возвращает get_number(input_format_t::cbor, len) && get_binary(input_format_t::cbor, len, result)
1059   Ветка 0x5A
1061     Объявляет — std::uint32_t len{};
1062     Возвращает get_number(input_format_t::cbor, len) && get_binary(input_format_t::cbor, len, result)
1066   Ветка 0x5B
1068     Объявляет — std::uint64_t len{};
1069     Возвращает get_number(input_format_t::cbor, len) && get_binary(input_format_t::cbor, len, result)
1073   Ветка 0x5F
1075     Цикл с условием — while (get() != 0xFF)
1077       Объявляет — binary_t chunk;
1078       Если (!get_cbor_binary(chunk))
1080         Возвращает false
1082       Вызывает result.insert(result.end(), chunk.begin(), chunk.end())
1084     Возвращает true
1087   Ветка default
1089     Объявляет — auto last_token = get_token_string();
1090     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(113, chars_read, exception_message(input_format_t::cbor, concat("expected length specification (0x40-0x5B) or indefinite binary array type (0x5F); last byte: 0x", last_token), "binary"), nullptr))
```

<a id="sym-619727"></a>

## detail::binary_reader::get_cbor_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1102 · function

```
bool detail::binary_reader::get_cbor_array(const std::size_t len,const cbor_tag_handler_t tag_handler)
```

AST · строки 1102–1132

```
1105 Если (JSON_HEDLEY_UNLIKELY(!sax->start_array(len)))
1107   Возвращает false
1110 Если (len != static_cast<std::size_t>(-1))
1112   Цикл — for (std::size_t i = 0; i < len; ++i)
1114     Если (JSON_HEDLEY_UNLIKELY(!parse_cbor_internal(true, tag_handler)))
1116       Возвращает false
1120 Иначе
1122   Цикл с условием — while (get() != 0xFF)
1124     Если (JSON_HEDLEY_UNLIKELY(!parse_cbor_internal(false, tag_handler)))
1126       Возвращает false
1131 Возвращает sax->end_array()
```

<a id="sym-619728"></a>

## detail::binary_reader::get_cbor_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1140 · function

```
bool detail::binary_reader::get_cbor_object(const std::size_t len,const cbor_tag_handler_t tag_handler)
```

AST · строки 1140–1187

```
1143 Если (JSON_HEDLEY_UNLIKELY(!sax->start_object(len)))
1145   Возвращает false
1148 Если (len != 0)
1150   Объявляет — string_t key;
1151   Если (len != static_cast<std::size_t>(-1))
1153     Цикл — for (std::size_t i = 0; i < len; ++i)
1155       Вызывает get()
1156       Если (JSON_HEDLEY_UNLIKELY(!get_cbor_string(key) || !sax->key(key)))
1158         Возвращает false
1161       Если (JSON_HEDLEY_UNLIKELY(!parse_cbor_internal(true, tag_handler)))
1163         Возвращает false
1165       Вызывает key.clear()
1168   Иначе
1170     Цикл с условием — while (get() != 0xFF)
1172       Если (JSON_HEDLEY_UNLIKELY(!get_cbor_string(key) || !sax->key(key)))
1174         Возвращает false
1177       Если (JSON_HEDLEY_UNLIKELY(!parse_cbor_internal(true, tag_handler)))
1179         Возвращает false
1181       Вызывает key.clear()
1186 Возвращает sax->end_object()
```

<a id="sym-619729"></a>

## detail::binary_reader::parse_msgpack_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1196 · function

```
bool detail::binary_reader::parse_msgpack_internal()
```

AST · строки 1196–1565

```
1198 Выбор ветви — switch (get())
1201   Ветка std::char_traits<char_type>::eof()
1202     Возвращает unexpect_eof(input_format_t::msgpack, "value")
1205   Ветка 0x00
1206   Ветка 0x01
1207   Ветка 0x02
1208   Ветка 0x03
1209   Ветка 0x04
1210   Ветка 0x05
1211   Ветка 0x06
1212   Ветка 0x07
1213   Ветка 0x08
1214   Ветка 0x09
1215   Ветка 0x0A
1216   Ветка 0x0B
1217   Ветка 0x0C
1218   Ветка 0x0D
1219   Ветка 0x0E
1220   Ветка 0x0F
1221   Ветка 0x10
1222   Ветка 0x11
1223   Ветка 0x12
1224   Ветка 0x13
1225   Ветка 0x14
1226   Ветка 0x15
1227   Ветка 0x16
1228   Ветка 0x17
1229   Ветка 0x18
1230   Ветка 0x19
1231   Ветка 0x1A
1232   Ветка 0x1B
1233   Ветка 0x1C
1234   Ветка 0x1D
1235   Ветка 0x1E
1236   Ветка 0x1F
1237   Ветка 0x20
1238   Ветка 0x21
1239   Ветка 0x22
1240   Ветка 0x23
1241   Ветка 0x24
1242   Ветка 0x25
1243   Ветка 0x26
1244   Ветка 0x27
1245   Ветка 0x28
1246   Ветка 0x29
1247   Ветка 0x2A
1248   Ветка 0x2B
1249   Ветка 0x2C
1250   Ветка 0x2D
1251   Ветка 0x2E
1252   Ветка 0x2F
1253   Ветка 0x30
1254   Ветка 0x31
1255   Ветка 0x32
1256   Ветка 0x33
1257   Ветка 0x34
1258   Ветка 0x35
1259   Ветка 0x36
1260   Ветка 0x37
1261   Ветка 0x38
1262   Ветка 0x39
1263   Ветка 0x3A
1264   Ветка 0x3B
1265   Ветка 0x3C
1266   Ветка 0x3D
1267   Ветка 0x3E
1268   Ветка 0x3F
1269   Ветка 0x40
1270   Ветка 0x41
1271   Ветка 0x42
1272   Ветка 0x43
1273   Ветка 0x44
1274   Ветка 0x45
1275   Ветка 0x46
1276   Ветка 0x47
1277   Ветка 0x48
1278   Ветка 0x49
1279   Ветка 0x4A
1280   Ветка 0x4B
1281   Ветка 0x4C
1282   Ветка 0x4D
1283   Ветка 0x4E
1284   Ветка 0x4F
1285   Ветка 0x50
1286   Ветка 0x51
1287   Ветка 0x52
1288   Ветка 0x53
1289   Ветка 0x54
1290   Ветка 0x55
1291   Ветка 0x56
1292   Ветка 0x57
1293   Ветка 0x58
1294   Ветка 0x59
1295   Ветка 0x5A
1296   Ветка 0x5B
1297   Ветка 0x5C
1298   Ветка 0x5D
1299   Ветка 0x5E
1300   Ветка 0x5F
1301   Ветка 0x60
1302   Ветка 0x61
1303   Ветка 0x62
1304   Ветка 0x63
1305   Ветка 0x64
1306   Ветка 0x65
1307   Ветка 0x66
1308   Ветка 0x67
1309   Ветка 0x68
1310   Ветка 0x69
1311   Ветка 0x6A
1312   Ветка 0x6B
1313   Ветка 0x6C
1314   Ветка 0x6D
1315   Ветка 0x6E
1316   Ветка 0x6F
1317   Ветка 0x70
1318   Ветка 0x71
1319   Ветка 0x72
1320   Ветка 0x73
1321   Ветка 0x74
1322   Ветка 0x75
1323   Ветка 0x76
1324   Ветка 0x77
1325   Ветка 0x78
1326   Ветка 0x79
1327   Ветка 0x7A
1328   Ветка 0x7B
1329   Ветка 0x7C
1330   Ветка 0x7D
1331   Ветка 0x7E
1332   Ветка 0x7F
1333     Возвращает sax->number_unsigned(static_cast<number_unsigned_t>(current))
1336   Ветка 0x80
1337   Ветка 0x81
1338   Ветка 0x82
1339   Ветка 0x83
1340   Ветка 0x84
1341   Ветка 0x85
1342   Ветка 0x86
1343   Ветка 0x87
1344   Ветка 0x88
1345   Ветка 0x89
1346   Ветка 0x8A
1347   Ветка 0x8B
1348   Ветка 0x8C
1349   Ветка 0x8D
1350   Ветка 0x8E
1351   Ветка 0x8F
1352     Возвращает get_msgpack_object(conditional_static_cast<std::size_t>(static_cast<unsigned int>(current) & 0x0Fu))
1355   Ветка 0x90
1356   Ветка 0x91
1357   Ветка 0x92
1358   Ветка 0x93
1359   Ветка 0x94
1360   Ветка 0x95
1361   Ветка 0x96
1362   Ветка 0x97
1363   Ветка 0x98
1364   Ветка 0x99
1365   Ветка 0x9A
1366   Ветка 0x9B
1367   Ветка 0x9C
1368   Ветка 0x9D
1369   Ветка 0x9E
1370   Ветка 0x9F
1371     Возвращает get_msgpack_array(conditional_static_cast<std::size_t>(static_cast<unsigned int>(current) & 0x0Fu))
1374   Ветка 0xA0
1375   Ветка 0xA1
1376   Ветка 0xA2
1377   Ветка 0xA3
1378   Ветка 0xA4
1379   Ветка 0xA5
1380   Ветка 0xA6
1381   Ветка 0xA7
1382   Ветка 0xA8
1383   Ветка 0xA9
1384   Ветка 0xAA
1385   Ветка 0xAB
1386   Ветка 0xAC
1387   Ветка 0xAD
1388   Ветка 0xAE
1389   Ветка 0xAF
1390   Ветка 0xB0
1391   Ветка 0xB1
1392   Ветка 0xB2
1393   Ветка 0xB3
1394   Ветка 0xB4
1395   Ветка 0xB5
1396   Ветка 0xB6
1397   Ветка 0xB7
1398   Ветка 0xB8
1399   Ветка 0xB9
1400   Ветка 0xBA
1401   Ветка 0xBB
1402   Ветка 0xBC
1403   Ветка 0xBD
1404   Ветка 0xBE
1405   Ветка 0xBF
1406   Ветка 0xD9
1407   Ветка 0xDA
1408   Ветка 0xDB
1410     Объявляет — string_t s;
1411     Возвращает get_msgpack_string(s) && sax->string(s)
1414   Ветка 0xC0
1415     Возвращает sax->null()
1417   Ветка 0xC2
1418     Возвращает sax->boolean(false)
1420   Ветка 0xC3
1421     Возвращает sax->boolean(true)
1423   Ветка 0xC4
1424   Ветка 0xC5
1425   Ветка 0xC6
1426   Ветка 0xC7
1427   Ветка 0xC8
1428   Ветка 0xC9
1429   Ветка 0xD4
1430   Ветка 0xD5
1431   Ветка 0xD6
1432   Ветка 0xD7
1433   Ветка 0xD8
1435     Объявляет — binary_t b;
1436     Возвращает get_msgpack_binary(b) && sax->binary(b)
1439   Ветка 0xCA
1441     Объявляет — float number{};
1442     Возвращает get_number(input_format_t::msgpack, number) && sax->number_float(static_cast<number_float_t>(number), "")
1445   Ветка 0xCB
1447     Объявляет — double number{};
1448     Возвращает get_number(input_format_t::msgpack, number) && sax->number_float(static_cast<number_float_t>(number), "")
1451   Ветка 0xCC
1453     Объявляет — std::uint8_t number{};
1454     Возвращает get_number(input_format_t::msgpack, number) && sax->number_unsigned(number)
1457   Ветка 0xCD
1459     Объявляет — std::uint16_t number{};
1460     Возвращает get_number(input_format_t::msgpack, number) && sax->number_unsigned(number)
1463   Ветка 0xCE
1465     Объявляет — std::uint32_t number{};
1466     Возвращает get_number(input_format_t::msgpack, number) && sax->number_unsigned(number)
1469   Ветка 0xCF
1471     Объявляет — std::uint64_t number{};
1472     Возвращает get_number(input_format_t::msgpack, number) && sax->number_unsigned(number)
1475   Ветка 0xD0
1477     Объявляет — std::int8_t number{};
1478     Возвращает get_number(input_format_t::msgpack, number) && sax->number_integer(number)
1481   Ветка 0xD1
1483     Объявляет — std::int16_t number{};
1484     Возвращает get_number(input_format_t::msgpack, number) && sax->number_integer(number)
1487   Ветка 0xD2
1489     Объявляет — std::int32_t number{};
1490     Возвращает get_number(input_format_t::msgpack, number) && sax->number_integer(number)
1493   Ветка 0xD3
1495     Объявляет — std::int64_t number{};
1496     Возвращает get_number(input_format_t::msgpack, number) && sax->number_integer(number)
1499   Ветка 0xDC
1501     Объявляет — std::uint16_t len{};
1502     Возвращает get_number(input_format_t::msgpack, len) && get_msgpack_array(static_cast<std::size_t>(len))
1505   Ветка 0xDD
1507     Объявляет — std::uint32_t len{};
1508     Возвращает get_number(input_format_t::msgpack, len) && get_msgpack_array(conditional_static_cast<std::size_t>(len))
1511   Ветка 0xDE
1513     Объявляет — std::uint16_t len{};
1514     Возвращает get_number(input_format_t::msgpack, len) && get_msgpack_object(static_cast<std::size_t>(len))
1517   Ветка 0xDF
1519     Объявляет — std::uint32_t len{};
1520     Возвращает get_number(input_format_t::msgpack, len) && get_msgpack_object(conditional_static_cast<std::size_t>(len))
1524   Ветка 0xE0
1525   Ветка 0xE1
1526   Ветка 0xE2
1527   Ветка 0xE3
1528   Ветка 0xE4
1529   Ветка 0xE5
1530   Ветка 0xE6
1531   Ветка 0xE7
1532   Ветка 0xE8
1533   Ветка 0xE9
1534   Ветка 0xEA
1535   Ветка 0xEB
1536   Ветка 0xEC
1537   Ветка 0xED
1538   Ветка 0xEE
1539   Ветка 0xEF
1540   Ветка 0xF0
1541   Ветка 0xF1
1542   Ветка 0xF2
1543   Ветка 0xF3
1544   Ветка 0xF4
1545   Ветка 0xF5
1546   Ветка 0xF6
1547   Ветка 0xF7
1548   Ветка 0xF8
1549   Ветка 0xF9
1550   Ветка 0xFA
1551   Ветка 0xFB
1552   Ветка 0xFC
1553   Ветка 0xFD
1554   Ветка 0xFE
1555   Ветка 0xFF
1556     Возвращает sax->number_integer(static_cast<std::int8_t>(current))
1558   Ветка default
1560     Объявляет — auto last_token = get_token_string();
1561     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format_t::msgpack, concat("invalid byte: 0x", last_token), "value"), nullptr))
```

<a id="sym-619730"></a>

## detail::binary_reader::get_msgpack_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1577 · function

```
bool detail::binary_reader::get_msgpack_string(string_t & result)
```

AST · строки 1577–1648

```
1579 Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format_t::msgpack, "string")))
1581   Возвращает false
1584 Выбор ветви — switch (current)
1587   Ветка 0xA0
1588   Ветка 0xA1
1589   Ветка 0xA2
1590   Ветка 0xA3
1591   Ветка 0xA4
1592   Ветка 0xA5
1593   Ветка 0xA6
1594   Ветка 0xA7
1595   Ветка 0xA8
1596   Ветка 0xA9
1597   Ветка 0xAA
1598   Ветка 0xAB
1599   Ветка 0xAC
1600   Ветка 0xAD
1601   Ветка 0xAE
1602   Ветка 0xAF
1603   Ветка 0xB0
1604   Ветка 0xB1
1605   Ветка 0xB2
1606   Ветка 0xB3
1607   Ветка 0xB4
1608   Ветка 0xB5
1609   Ветка 0xB6
1610   Ветка 0xB7
1611   Ветка 0xB8
1612   Ветка 0xB9
1613   Ветка 0xBA
1614   Ветка 0xBB
1615   Ветка 0xBC
1616   Ветка 0xBD
1617   Ветка 0xBE
1618   Ветка 0xBF
1620     Возвращает get_string(input_format_t::msgpack, static_cast<unsigned int>(current) & 0x1Fu, result)
1623   Ветка 0xD9
1625     Объявляет — std::uint8_t len{};
1626     Возвращает get_number(input_format_t::msgpack, len) && get_string(input_format_t::msgpack, len, result)
1629   Ветка 0xDA
1631     Объявляет — std::uint16_t len{};
1632     Возвращает get_number(input_format_t::msgpack, len) && get_string(input_format_t::msgpack, len, result)
1635   Ветка 0xDB
1637     Объявляет — std::uint32_t len{};
1638     Возвращает get_number(input_format_t::msgpack, len) && get_string(input_format_t::msgpack, len, result)
1641   Ветка default
1643     Объявляет — auto last_token = get_token_string();
1644     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(113, chars_read, exception_message(input_format_t::msgpack, concat("expected length specification (0xA0-0xBF, 0xD9-0xDB); last byte: 0x", last_token), "string"), nullptr))
```

<a id="sym-619731"></a>

## detail::binary_reader::get_msgpack_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1660 · function

```
bool detail::binary_reader::get_msgpack_binary(binary_t & result)
```

AST · строки 1660–1765

```
1663 Объявляет — auto assign_and_return_true = [&result](std::int8_t subtype) { result.set_subtype(static_cast<std::uint8_t>(subtype)); return true; };
1669 Выбор ветви — switch (current)
1671   Ветка 0xC4
1673     Объявляет — std::uint8_t len{};
1674     Возвращает get_number(input_format_t::msgpack, len) && get_binary(input_format_t::msgpack, len, result)
1678   Ветка 0xC5
1680     Объявляет — std::uint16_t len{};
1681     Возвращает get_number(input_format_t::msgpack, len) && get_binary(input_format_t::msgpack, len, result)
1685   Ветка 0xC6
1687     Объявляет — std::uint32_t len{};
1688     Возвращает get_number(input_format_t::msgpack, len) && get_binary(input_format_t::msgpack, len, result)
1692   Ветка 0xC7
1694     Объявляет — std::uint8_t len{};
1695     Объявляет — std::int8_t subtype{};
1696     Возвращает get_number(input_format_t::msgpack, len) && get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, len, result) && assign_and_return_true(subtype)
1702   Ветка 0xC8
1704     Объявляет — std::uint16_t len{};
1705     Объявляет — std::int8_t subtype{};
1706     Возвращает get_number(input_format_t::msgpack, len) && get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, len, result) && assign_and_return_true(subtype)
1712   Ветка 0xC9
1714     Объявляет — std::uint32_t len{};
1715     Объявляет — std::int8_t subtype{};
1716     Возвращает get_number(input_format_t::msgpack, len) && get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, len, result) && assign_and_return_true(subtype)
1722   Ветка 0xD4
1724     Объявляет — std::int8_t subtype{};
1725     Возвращает get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, 1, result) && assign_and_return_true(subtype)
1730   Ветка 0xD5
1732     Объявляет — std::int8_t subtype{};
1733     Возвращает get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, 2, result) && assign_and_return_true(subtype)
1738   Ветка 0xD6
1740     Объявляет — std::int8_t subtype{};
1741     Возвращает get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, 4, result) && assign_and_return_true(subtype)
1746   Ветка 0xD7
1748     Объявляет — std::int8_t subtype{};
1749     Возвращает get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, 8, result) && assign_and_return_true(subtype)
1754   Ветка 0xD8
1756     Объявляет — std::int8_t subtype{};
1757     Возвращает get_number(input_format_t::msgpack, subtype) && get_binary(input_format_t::msgpack, 16, result) && assign_and_return_true(subtype)
1762   Ветка default
1763     Возвращает false
```

<a id="sym-619732"></a>

## detail::binary_reader::get_msgpack_binary::__anond8c39a3e0202

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1664 · function

```
detail::binary_reader::get_msgpack_binary::__anond8c39a3e0202(std::int8_t subtype)
```

Лямбда AST · строки 1664–1667

```
1663 Захват лямбды — [&result]
1665 Вызывает result.set_subtype(static_cast<std::uint8_t>(subtype))
1666 Возвращает true
```

<a id="sym-619733"></a>

## detail::binary_reader::get_msgpack_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1771 · function

```
bool detail::binary_reader::get_msgpack_array(const std::size_t len)
```

AST · строки 1771–1787

```
1773 Если (JSON_HEDLEY_UNLIKELY(!sax->start_array(len)))
1775   Возвращает false
1778 Цикл — for (std::size_t i = 0; i < len; ++i)
1780   Если (JSON_HEDLEY_UNLIKELY(!parse_msgpack_internal()))
1782     Возвращает false
1786 Возвращает sax->end_array()
```

<a id="sym-619734"></a>

## detail::binary_reader::get_msgpack_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1793 · function

```
bool detail::binary_reader::get_msgpack_object(const std::size_t len)
```

AST · строки 1793–1817

```
1795 Если (JSON_HEDLEY_UNLIKELY(!sax->start_object(len)))
1797   Возвращает false
1800 Объявляет — string_t key;
1801 Цикл — for (std::size_t i = 0; i < len; ++i)
1803   Вызывает get()
1804   Если (JSON_HEDLEY_UNLIKELY(!get_msgpack_string(key) || !sax->key(key)))
1806     Возвращает false
1809   Если (JSON_HEDLEY_UNLIKELY(!parse_msgpack_internal()))
1811     Возвращает false
1813   Вызывает key.clear()
1816 Возвращает sax->end_object()
```

<a id="sym-619735"></a>

## detail::binary_reader::parse_ubjson_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1830 · function

```
bool detail::binary_reader::parse_ubjson_internal(const bool get_char=true)
```

AST · строки 1830–1833

```
1832 Возвращает get_ubjson_value(get_char ? get_ignore_noop() : current)
```

<a id="sym-619736"></a>

## detail::binary_reader::get_ubjson_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1849 · function

```
bool detail::binary_reader::get_ubjson_string(string_t & result,const bool get_char=true)
```

AST · строки 1849–1938

```
1851 Если (get_char)
1853   Вызывает get()
1856 Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format, "value")))
1858   Возвращает false
1861 Выбор ветви — switch (current)
1863   Ветка 'U'
1865     Объявляет — std::uint8_t len{};
1866     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1869   Ветка 'i'
1871     Объявляет — std::int8_t len{};
1872     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1875   Ветка 'I'
1877     Объявляет — std::int16_t len{};
1878     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1881   Ветка 'l'
1883     Объявляет — std::int32_t len{};
1884     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1887   Ветка 'L'
1889     Объявляет — std::int64_t len{};
1890     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1893   Ветка 'u'
1895     Если (input_format != input_format_t::bjdata)
1897       Выходит из ближайшего цикла или switch — break;
1899     Объявляет — std::uint16_t len{};
1900     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1903   Ветка 'm'
1905     Если (input_format != input_format_t::bjdata)
1907       Выходит из ближайшего цикла или switch — break;
1909     Объявляет — std::uint32_t len{};
1910     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1913   Ветка 'M'
1915     Если (input_format != input_format_t::bjdata)
1917       Выходит из ближайшего цикла или switch — break;
1919     Объявляет — std::uint64_t len{};
1920     Возвращает get_number(input_format, len) && get_string(input_format, len, result)
1923   Ветка default
1924     Выходит из ближайшего цикла или switch — break;
1926 Объявляет — auto last_token = get_token_string();
1927 Объявляет — std::string message;
1929 Если (input_format != input_format_t::bjdata)
1931   Записывает в message значение "expected length type specification (U, i, I, l, L); last byte: 0x" + last_token
1933 Иначе
1935   Записывает в message значение "expected length type specification (U, i, u, I, m, l, M, L); last byte: 0x" + last_token
1937 Возвращает sax->parse_error(chars_read, last_token, parse_error::create(113, chars_read, exception_message(input_format, message, "string"), nullptr))
```

<a id="sym-619737"></a>

## detail::binary_reader::get_ubjson_ndarray_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 1944 · function

```
bool detail::binary_reader::get_ubjson_ndarray_size(std::vector<size_t> & dim)
```

AST · строки 1944–1996

```
1946 Объявляет — std::pair<std::size_t, char_int_type> size_and_type;
1947 Объявляет — size_t dimlen = 0;
1948 Объявляет — bool no_ndarray = true;
1950 Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_size_type(size_and_type, no_ndarray)))
1952   Возвращает false
1955 Если (size_and_type.first != npos)
1957   Если (size_and_type.second != 0)
1959     Если (size_and_type.second != 'N')
1961       Цикл — for (std::size_t i = 0; i < size_and_type.first; ++i)
1963         Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_size_value(dimlen, no_ndarray, size_and_type.second)))
1965           Возвращает false
1967         Вызывает dim.push_back(dimlen)
1971   Иначе
1973     Цикл — for (std::size_t i = 0; i < size_and_type.first; ++i)
1975       Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_size_value(dimlen, no_ndarray)))
1977         Возвращает false
1979       Вызывает dim.push_back(dimlen)
1983 Иначе
1985   Цикл с условием — while (current != ']')
1987     Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_size_value(dimlen, no_ndarray, current)))
1989       Возвращает false
1991     Вызывает dim.push_back(dimlen)
1992     Вызывает get_ignore_noop()
1995 Возвращает true
```

<a id="sym-619738"></a>

## detail::binary_reader::get_ubjson_size_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2009 · function

```
bool detail::binary_reader::get_ubjson_size_value(std::size_t & result,bool & is_ndarray,char_int_type prefix=0)
```

AST · строки 2009–2219

```
2011 Если (prefix == 0)
2013   Записывает в prefix значение get_ignore_noop()
2016 Выбор ветви — switch (prefix)
2018   Ветка 'U'
2020     Объявляет — std::uint8_t number{};
2021     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2023       Возвращает false
2025     Записывает в result значение static_cast<std::size_t>(number)
2026     Возвращает true
2029   Ветка 'i'
2031     Объявляет — std::int8_t number{};
2032     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2034       Возвращает false
2036     Если (number < 0)
2038       Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(113, chars_read, exception_message(input_format, "count in an optimized container must be positive", "size"), nullptr))
2041     Записывает в result значение static_cast<std::size_t>(number)
2042     Возвращает true
2045   Ветка 'I'
2047     Объявляет — std::int16_t number{};
2048     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2050       Возвращает false
2052     Если (number < 0)
2054       Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(113, chars_read, exception_message(input_format, "count in an optimized container must be positive", "size"), nullptr))
2057     Записывает в result значение static_cast<std::size_t>(number)
2058     Возвращает true
2061   Ветка 'l'
2063     Объявляет — std::int32_t number{};
2064     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2066       Возвращает false
2068     Если (number < 0)
2070       Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(113, chars_read, exception_message(input_format, "count in an optimized container must be positive", "size"), nullptr))
2073     Записывает в result значение static_cast<std::size_t>(number)
2074     Возвращает true
2077   Ветка 'L'
2079     Объявляет — std::int64_t number{};
2080     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2082       Возвращает false
2084     Если (number < 0)
2086       Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(113, chars_read, exception_message(input_format, "count in an optimized container must be positive", "size"), nullptr))
2089     Если (!value_in_range_of<std::size_t>(number))
2091       Возвращает sax->parse_error(chars_read, get_token_string(), out_of_range::create(408, exception_message(input_format, "integer value overflow", "size"), nullptr))
2094     Записывает в result значение static_cast<std::size_t>(number)
2095     Возвращает true
2098   Ветка 'u'
2100     Если (input_format != input_format_t::bjdata)
2102       Выходит из ближайшего цикла или switch — break;
2104     Объявляет — std::uint16_t number{};
2105     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2107       Возвращает false
2109     Записывает в result значение static_cast<std::size_t>(number)
2110     Возвращает true
2113   Ветка 'm'
2115     Если (input_format != input_format_t::bjdata)
2117       Выходит из ближайшего цикла или switch — break;
2119     Объявляет — std::uint32_t number{};
2120     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2122       Возвращает false
2124     Записывает в result значение conditional_static_cast<std::size_t>(number)
2125     Возвращает true
2128   Ветка 'M'
2130     Если (input_format != input_format_t::bjdata)
2132       Выходит из ближайшего цикла или switch — break;
2134     Объявляет — std::uint64_t number{};
2135     Если (JSON_HEDLEY_UNLIKELY(!get_number(input_format, number)))
2137       Возвращает false
2139     Если (!value_in_range_of<std::size_t>(number))
2141       Возвращает sax->parse_error(chars_read, get_token_string(), out_of_range::create(408, exception_message(input_format, "integer value overflow", "size"), nullptr))
2144     Записывает в result значение detail::conditional_static_cast<std::size_t>(number)
2145     Возвращает true
2148   Ветка '['
2150     Если (input_format != input_format_t::bjdata)
2152       Выходит из ближайшего цикла или switch — break;
2154     Если (is_ndarray)
2156       Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(113, chars_read, exception_message(input_format, "ndarray dimentional vector is not allowed", "size"), nullptr))
2158     Объявляет — std::vector<size_t> dim;
2159     Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_ndarray_size(dim)))
2161       Возвращает false
2163     Если (dim.size() == 1 || (dim.size() == 2 && dim.at(0) == 1))
2165       Записывает в result значение dim.at(dim.size() - 1)
2166       Возвращает true
2168     Если (!dim.empty())
2170       Перебор — for (auto i : dim) // test if any dimension in an ndarray is 0, if so, return a 1D empty container
2172         Если ( i == 0 )
2174           Записывает в result значение 0
2175           Возвращает true
2179       Объявляет — string_t key = "_ArraySize_";
2180       Если (JSON_HEDLEY_UNLIKELY(!sax->start_object(3) || !sax->key(key) || !sax->start_array(dim.size())))
2182         Возвращает false
2184       Записывает в result значение 1
2185       Перебор — for (auto i : dim)
2187         Обновляет result операцией *= с i
2188         Если (result == 0 || result == npos)
2190           Возвращает sax->parse_error(chars_read, get_token_string(), out_of_range::create(408, exception_message(input_format, "excessive ndarray size caused overflow", "size"), nullptr))
2192         Если (JSON_HEDLEY_UNLIKELY(!sax->number_unsigned(static_cast<number_unsigned_t>(i))))
2194           Возвращает false
2197       Записывает в is_ndarray значение true
2198       Возвращает sax->end_array()
2200     Записывает в result значение 0
2201     Возвращает true
2204   Ветка default
2205     Выходит из ближайшего цикла или switch — break;
2207 Объявляет — auto last_token = get_token_string();
2208 Объявляет — std::string message;
2210 Если (input_format != input_format_t::bjdata)
2212   Записывает в message значение "expected length type specification (U, i, I, l, L) after '#'; last byte: 0x" + last_token
2214 Иначе
2216   Записывает в message значение "expected length type specification (U, i, u, I, m, l, M, L) after '#'; last byte: 0x" + last_token
2218 Возвращает sax->parse_error(chars_read, last_token, parse_error::create(113, chars_read, exception_message(input_format, message, "size"), nullptr))
```

<a id="sym-619739"></a>

## detail::binary_reader::get_ubjson_size_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2232 · function

```
bool detail::binary_reader::get_ubjson_size_type(std::pair<std::size_t,char_int_type> & result,bool inside_ndarray=false)
```

AST · строки 2232–2293

```
2234 Записывает в result.first значение npos
2235 Записывает в result.second значение 0
2236 Объявляет — bool is_ndarray = false;
2238 Вызывает get_ignore_noop()
2240 Если (current == '$')
2242   Записывает в result.second значение get()
2243   Если (input_format == input_format_t::bjdata && JSON_HEDLEY_UNLIKELY(std::binary_search(bjd_optimized_type_markers.begin(), bjd_optimized_type_markers.end(), result.second)))
2246     Объявляет — auto last_token = get_token_string();
2247     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format, concat("marker 0x", last_token, " is not a permitted optimized array type"), "type"), nullptr))
2251   Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format, "type")))
2253     Возвращает false
2256   Вызывает get_ignore_noop()
2257   Если (JSON_HEDLEY_UNLIKELY(current != '#'))
2259     Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format, "value")))
2261       Возвращает false
2263     Объявляет — auto last_token = get_token_string();
2264     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format, concat("expected '#' after type information; last byte: 0x", last_token), "size"), nullptr))
2268   Объявляет — bool is_error = get_ubjson_size_value(result.first, is_ndarray);
2269   Если (input_format == input_format_t::bjdata && is_ndarray)
2271     Если (inside_ndarray)
2273       Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(112, chars_read, exception_message(input_format, "ndarray can not be recursive", "size"), nullptr))
2276     Обновляет result.second операцией |= с (1 << 8)
2278   Возвращает is_error
2281 Если (current == '#')
2283   Объявляет — bool is_error = get_ubjson_size_value(result.first, is_ndarray);
2284   Если (input_format == input_format_t::bjdata && is_ndarray)
2286     Возвращает sax->parse_error(chars_read, get_token_string(), parse_error::create(112, chars_read, exception_message(input_format, "ndarray requires both type and size", "size"), nullptr))
2289   Возвращает is_error
2292 Возвращает true
```

<a id="sym-619740"></a>

## detail::binary_reader::get_ubjson_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2299 · function

```
bool detail::binary_reader::get_ubjson_value(const char_int_type prefix)
```

AST · строки 2299–2477

```
2301 Выбор ветви — switch (prefix)
2303   Ветка std::char_traits<char_type>::eof()
2304     Возвращает unexpect_eof(input_format, "value")
2306   Ветка 'T'
2307     Возвращает sax->boolean(true)
2308   Ветка 'F'
2309     Возвращает sax->boolean(false)
2311   Ветка 'Z'
2312     Возвращает sax->null()
2314   Ветка 'U'
2316     Объявляет — std::uint8_t number{};
2317     Возвращает get_number(input_format, number) && sax->number_unsigned(number)
2320   Ветка 'i'
2322     Объявляет — std::int8_t number{};
2323     Возвращает get_number(input_format, number) && sax->number_integer(number)
2326   Ветка 'I'
2328     Объявляет — std::int16_t number{};
2329     Возвращает get_number(input_format, number) && sax->number_integer(number)
2332   Ветка 'l'
2334     Объявляет — std::int32_t number{};
2335     Возвращает get_number(input_format, number) && sax->number_integer(number)
2338   Ветка 'L'
2340     Объявляет — std::int64_t number{};
2341     Возвращает get_number(input_format, number) && sax->number_integer(number)
2344   Ветка 'u'
2346     Если (input_format != input_format_t::bjdata)
2348       Выходит из ближайшего цикла или switch — break;
2350     Объявляет — std::uint16_t number{};
2351     Возвращает get_number(input_format, number) && sax->number_unsigned(number)
2354   Ветка 'm'
2356     Если (input_format != input_format_t::bjdata)
2358       Выходит из ближайшего цикла или switch — break;
2360     Объявляет — std::uint32_t number{};
2361     Возвращает get_number(input_format, number) && sax->number_unsigned(number)
2364   Ветка 'M'
2366     Если (input_format != input_format_t::bjdata)
2368       Выходит из ближайшего цикла или switch — break;
2370     Объявляет — std::uint64_t number{};
2371     Возвращает get_number(input_format, number) && sax->number_unsigned(number)
2374   Ветка 'h'
2376     Если (input_format != input_format_t::bjdata)
2378       Выходит из ближайшего цикла или switch — break;
2380     Объявляет — const auto byte1_raw = get();
2381     Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format, "number")))
2383       Возвращает false
2385     Объявляет — const auto byte2_raw = get();
2386     Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format, "number")))
2388       Возвращает false
2391     Объявляет — const auto byte1 = static_cast<unsigned char>(byte1_raw);
2392     Объявляет — const auto byte2 = static_cast<unsigned char>(byte2_raw);
2402     Объявляет — const auto half = static_cast<unsigned int>((byte2 << 8u) + byte1);
2403     Объявляет — const double val = [&half] { const int exp = (half >> 10u) & 0x1Fu; const unsigned int mant = half & 0x3FFu; JSON_ASSERT(0 <= exp&& exp <= 32); JSON_ASSERT(mant <= 1024); switch (exp) { case 0: return std::ldexp(mant, -24); case 31: return (mant == 0) ? std::numeric_limits<double>::infinity() : std::numeric_limits<double>::quiet_NaN(); default: return std::ldexp(mant + 1024, exp - 25); } }();
2421     Возвращает sax->number_float((half & 0x8000u) != 0 ? static_cast<number_float_t>(-val) : static_cast<number_float_t>(val), "")
2426   Ветка 'd'
2428     Объявляет — float number{};
2429     Возвращает get_number(input_format, number) && sax->number_float(static_cast<number_float_t>(number), "")
2432   Ветка 'D'
2434     Объявляет — double number{};
2435     Возвращает get_number(input_format, number) && sax->number_float(static_cast<number_float_t>(number), "")
2438   Ветка 'H'
2440     Возвращает get_ubjson_high_precision_number()
2443   Ветка 'C'
2445     Вызывает get()
2446     Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format, "char")))
2448       Возвращает false
2450     Если (JSON_HEDLEY_UNLIKELY(current > 127))
2452       Объявляет — auto last_token = get_token_string();
2453       Возвращает sax->parse_error(chars_read, last_token, parse_error::create(113, chars_read, exception_message(input_format, concat("byte after 'C' must be in range 0x00..0x7F; last byte: 0x", last_token), "char"), nullptr))
2456     Объявляет — string_t s(1, static_cast<typename string_t::value_type>(current));
2457     Возвращает sax->string(s)
2460   Ветка 'S'
2462     Объявляет — string_t s;
2463     Возвращает get_ubjson_string(s) && sax->string(s)
2466   Ветка '['
2467     Возвращает get_ubjson_array()
2469   Ветка '{'
2470     Возвращает get_ubjson_object()
2472   Ветка default
2473     Выходит из ближайшего цикла или switch — break;
2475 Объявляет — auto last_token = get_token_string();
2476 Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format, "invalid byte: 0x" + last_token, "value"), nullptr))
```

<a id="sym-619741"></a>

## detail::binary_reader::get_ubjson_value::__anond8c39a3e0302

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2404 · function

```
detail::binary_reader::get_ubjson_value::__anond8c39a3e0302
```

Лямбда AST · строки 2404–2420

```
2403 Захват лямбды — [&half]
2405 Объявляет — const int exp = (half >> 10u) & 0x1Fu;
2406 Объявляет — const unsigned int mant = half & 0x3FFu;
2407 Вызывает JSON_ASSERT(0 <= exp&& exp <= 32)
2408 Вызывает JSON_ASSERT(mant <= 1024)
2409 Выбор ветви — switch (exp)
2411   Ветка 0
2412     Возвращает std::ldexp(mant, -24)
2413   Ветка 31
2414     Возвращает (mant == 0) ? std::numeric_limits<double>::infinity() : std::numeric_limits<double>::quiet_NaN()
2417   Ветка default
2418     Возвращает std::ldexp(mant + 1024, exp - 25)
```

<a id="sym-619742"></a>

## detail::binary_reader::get_ubjson_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2482 · function

```
bool detail::binary_reader::get_ubjson_array()
```

AST · строки 2482–2585

```
2484 Объявляет — std::pair<std::size_t, char_int_type> size_and_type;
2485 Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_size_type(size_and_type)))
2487   Возвращает false
2493 Если (input_format == input_format_t::bjdata && size_and_type.first != npos && (size_and_type.second & (1 << 8)) != 0)
2495   Обновляет size_and_type.second операцией &= с ~(static_cast<char_int_type>(1) << 8)
2496   Объявляет — auto it = std::lower_bound(bjd_types_map.begin(), bjd_types_map.end(), size_and_type.second, [](const bjd_type & p, char_int_type t) { return p.first < t; });
2500   Объявляет — string_t key = "_ArrayType_";
2501   Если (JSON_HEDLEY_UNLIKELY(it == bjd_types_map.end() || it->first != size_and_type.second))
2503     Объявляет — auto last_token = get_token_string();
2504     Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format, "invalid byte: 0x" + last_token, "type"), nullptr))
2508   Объявляет — string_t type = it->second;
2509   Если (JSON_HEDLEY_UNLIKELY(!sax->key(key) || !sax->string(type)))
2511     Возвращает false
2514   Если (size_and_type.second == 'C')
2516     Записывает в size_and_type.second значение 'U'
2519   Записывает в key значение "_ArrayData_"
2520   Если (JSON_HEDLEY_UNLIKELY(!sax->key(key) || !sax->start_array(size_and_type.first) ))
2522     Возвращает false
2525   Цикл — for (std::size_t i = 0; i < size_and_type.first; ++i)
2527     Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_value(size_and_type.second)))
2529       Возвращает false
2533   Возвращает (sax->end_array() && sax->end_object())
2536 Если (size_and_type.first != npos)
2538   Если (JSON_HEDLEY_UNLIKELY(!sax->start_array(size_and_type.first)))
2540     Возвращает false
2543   Если (size_and_type.second != 0)
2545     Если (size_and_type.second != 'N')
2547       Цикл — for (std::size_t i = 0; i < size_and_type.first; ++i)
2549         Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_value(size_and_type.second)))
2551           Возвращает false
2556   Иначе
2558     Цикл — for (std::size_t i = 0; i < size_and_type.first; ++i)
2560       Если (JSON_HEDLEY_UNLIKELY(!parse_ubjson_internal()))
2562         Возвращает false
2567 Иначе
2569   Если (JSON_HEDLEY_UNLIKELY(!sax->start_array(static_cast<std::size_t>(-1))))
2571     Возвращает false
2574   Цикл с условием — while (current != ']')
2576     Если (JSON_HEDLEY_UNLIKELY(!parse_ubjson_internal(false)))
2578       Возвращает false
2580     Вызывает get_ignore_noop()
2584 Возвращает sax->end_array()
```

<a id="sym-619743"></a>

## detail::binary_reader::get_ubjson_array::__anond8c39a3e0402

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2497 · function

```
detail::binary_reader::get_ubjson_array::__anond8c39a3e0402(const bjd_type & p, char_int_type t)
```

Лямбда AST · строки 2497–2499

```
2496 Захват лямбды — []
2498 Возвращает p.first < t
```

<a id="sym-619744"></a>

## detail::binary_reader::get_ubjson_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2590 · function

```
bool detail::binary_reader::get_ubjson_object()
```

AST · строки 2590–2668

```
2592 Объявляет — std::pair<std::size_t, char_int_type> size_and_type;
2593 Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_size_type(size_and_type)))
2595   Возвращает false
2599 Если (input_format == input_format_t::bjdata && size_and_type.first != npos && (size_and_type.second & (1 << 8)) != 0)
2601   Объявляет — auto last_token = get_token_string();
2602   Возвращает sax->parse_error(chars_read, last_token, parse_error::create(112, chars_read, exception_message(input_format, "BJData object does not support ND-array size in optimized format", "object"), nullptr))
2606 Объявляет — string_t key;
2607 Если (size_and_type.first != npos)
2609   Если (JSON_HEDLEY_UNLIKELY(!sax->start_object(size_and_type.first)))
2611     Возвращает false
2614   Если (size_and_type.second != 0)
2616     Цикл — for (std::size_t i = 0; i < size_and_type.first; ++i)
2618       Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_string(key) || !sax->key(key)))
2620         Возвращает false
2622       Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_value(size_and_type.second)))
2624         Возвращает false
2626       Вызывает key.clear()
2629   Иначе
2631     Цикл — for (std::size_t i = 0; i < size_and_type.first; ++i)
2633       Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_string(key) || !sax->key(key)))
2635         Возвращает false
2637       Если (JSON_HEDLEY_UNLIKELY(!parse_ubjson_internal()))
2639         Возвращает false
2641       Вызывает key.clear()
2645 Иначе
2647   Если (JSON_HEDLEY_UNLIKELY(!sax->start_object(static_cast<std::size_t>(-1))))
2649     Возвращает false
2652   Цикл с условием — while (current != '}')
2654     Если (JSON_HEDLEY_UNLIKELY(!get_ubjson_string(key, false) || !sax->key(key)))
2656       Возвращает false
2658     Если (JSON_HEDLEY_UNLIKELY(!parse_ubjson_internal()))
2660       Возвращает false
2662     Вызывает get_ignore_noop()
2663     Вызывает key.clear()
2667 Возвращает sax->end_object()
```

<a id="sym-619745"></a>

## detail::binary_reader::get_ubjson_high_precision_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2673 · function

```
bool detail::binary_reader::get_ubjson_high_precision_number()
```

AST · строки 2673–2737

```
2676 Объявляет — std::size_t size{};
2677 Объявляет — bool no_ndarray = true;
2678 Объявляет — auto res = get_ubjson_size_value(size, no_ndarray);
2679 Если (JSON_HEDLEY_UNLIKELY(!res))
2681   Возвращает res
2685 Объявляет — std::vector<char> number_vector;
2686 Цикл — for (std::size_t i = 0; i < size; ++i)
2688   Вызывает get()
2689   Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(input_format, "number")))
2691     Возвращает false
2693   Вызывает number_vector.push_back(static_cast<char>(current))
2697 Операция — using ia_type = decltype(detail::input_adapter(number_vector));
2698 Объявляет — auto number_lexer = detail::lexer<BasicJsonType, ia_type>(detail::input_adapter(number_vector), false);
2699 Объявляет — const auto result_number = number_lexer.scan();
2700 Объявляет — const auto number_string = number_lexer.get_token_string();
2701 Объявляет — const auto result_remainder = number_lexer.scan();
2703 Операция — using token_type = typename detail::lexer_base<BasicJsonType>::token_type;
2705 Если (JSON_HEDLEY_UNLIKELY(result_remainder != token_type::end_of_input))
2707   Возвращает sax->parse_error(chars_read, number_string, parse_error::create(115, chars_read, exception_message(input_format, concat("invalid number text: ", number_lexer.get_token_string()), "high-precision number"), nullptr))
2711 Выбор ветви — switch (result_number)
2713   Ветка token_type::value_integer
2714     Возвращает sax->number_integer(number_lexer.get_number_integer())
2715   Ветка token_type::value_unsigned
2716     Возвращает sax->number_unsigned(number_lexer.get_number_unsigned())
2717   Ветка token_type::value_float
2718     Возвращает sax->number_float(number_lexer.get_number_float(), std::move(number_string))
2719   Ветка token_type::uninitialized
2720   Ветка token_type::literal_true
2721   Ветка token_type::literal_false
2722   Ветка token_type::literal_null
2723   Ветка token_type::value_string
2724   Ветка token_type::begin_array
2725   Ветка token_type::begin_object
2726   Ветка token_type::end_array
2727   Ветка token_type::end_object
2728   Ветка token_type::name_separator
2729   Ветка token_type::value_separator
2730   Ветка token_type::parse_error
2731   Ветка token_type::end_of_input
2732   Ветка token_type::literal_or_value
2733   Ветка default
2734     Возвращает sax->parse_error(chars_read, number_string, parse_error::create(115, chars_read, exception_message(input_format, concat("invalid number text: ", number_lexer.get_token_string()), "high-precision number"), nullptr))
```

<a id="sym-619746"></a>

## detail::binary_reader::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2752 · function

```
char_int_type detail::binary_reader::get()
```

AST · строки 2752–2756

```
2754 Операция — ++chars_read
2755 Возвращает current = ia.get_character()
```

<a id="sym-619747"></a>

## detail::binary_reader::get_ignore_noop

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2761 · function

```
char_int_type detail::binary_reader::get_ignore_noop()
```

AST · строки 2761–2770

```
2763 Тело цикла — do
2765   Вызывает get()
2763 Условие продолжения — (current == 'N')
2769 Возвращает current
```

<a id="sym-619748"></a>

## detail::binary_reader::get_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2788 · function

```
bool detail::binary_reader::get_number(const input_format_t format,NumberType & result)
```

AST · строки 2788–2814

```
2791 Объявляет — std::array<std::uint8_t, sizeof(NumberType)> vec{};
2792 Цикл — for (std::size_t i = 0; i < sizeof(NumberType); ++i)
2794   Вызывает get()
2795   Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(format, "number")))
2797     Возвращает false
2801   Если (is_little_endian != (InputIsLittleEndian || format == input_format_t::bjdata))
2803     Записывает в vec[sizeof(NumberType) - i - 1] значение static_cast<std::uint8_t>(current)
2805   Иначе
2807     Записывает в vec[i] значение static_cast<std::uint8_t>(current)
2812 Вызывает std::memcpy(&result, vec.data(), sizeof(NumberType))
2813 Возвращает true
```

<a id="sym-619749"></a>

## detail::binary_reader::get_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2831 · function

```
bool detail::binary_reader::get_string(const input_format_t format,const NumberType len,string_t & result)
```

AST · строки 2831–2847

```
2835 Объявляет — bool success = true;
2836 Цикл — for (NumberType i = 0; i < len; i++)
2838   Вызывает get()
2839   Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(format, "string")))
2841     Записывает в success значение false
2842     Выходит из ближайшего цикла или switch — break;
2844   Вызывает result.push_back(static_cast<typename string_t::value_type>(current))
2846 Возвращает success
```

<a id="sym-619750"></a>

## detail::binary_reader::get_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2864 · function

```
bool detail::binary_reader::get_binary(const input_format_t format,const NumberType len,binary_t & result)
```

AST · строки 2864–2880

```
2868 Объявляет — bool success = true;
2869 Цикл — for (NumberType i = 0; i < len; i++)
2871   Вызывает get()
2872   Если (JSON_HEDLEY_UNLIKELY(!unexpect_eof(format, "binary")))
2874     Записывает в success значение false
2875     Выходит из ближайшего цикла или switch — break;
2877   Вызывает result.push_back(static_cast<std::uint8_t>(current))
2879 Возвращает success
```

<a id="sym-619751"></a>

## detail::binary_reader::unexpect_eof

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2888 · function

```
JSON_HEDLEY_NON_NULL (3)bool detail::binary_reader::unexpect_eof(const input_format_t format,const char * context) const
```

AST · строки 2888–2896

```
2890 Если (JSON_HEDLEY_UNLIKELY(current == std::char_traits<char_type>::eof()))
2892   Возвращает sax->parse_error(chars_read, "<end of file>", parse_error::create(110, chars_read, exception_message(format, "unexpected end of input", context), nullptr))
2895 Возвращает true
```

<a id="sym-619752"></a>

## detail::binary_reader::get_token_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2901 · function

```
std::string detail::binary_reader::get_token_string() const
```

AST · строки 2901–2906

```
2903 Объявляет — std::array<char, 3> cr{{}};
2904 Вызывает static_cast<void>((std::snprintf)(cr.data(), cr.size(), "%.2hhX", static_cast<unsigned char>(current)))
2905 Возвращает std::string{cr.data()}
```

<a id="sym-619753"></a>

## detail::binary_reader::exception_message

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/binary_reader.hpp, строка 2914 · function

```
std::string detail::binary_reader::exception_message(const input_format_t format,const std::string & detail,const std::string & context) const
```

AST · строки 2914–2948

```
2918 Объявляет — std::string error_msg = "syntax error while parsing ";
2920 Выбор ветви — switch (format)
2922   Ветка input_format_t::cbor
2923     Обновляет error_msg операцией += с "CBOR"
2924     Выходит из ближайшего цикла или switch — break;
2926   Ветка input_format_t::msgpack
2927     Обновляет error_msg операцией += с "MessagePack"
2928     Выходит из ближайшего цикла или switch — break;
2930   Ветка input_format_t::ubjson
2931     Обновляет error_msg операцией += с "UBJSON"
2932     Выходит из ближайшего цикла или switch — break;
2934   Ветка input_format_t::bson
2935     Обновляет error_msg операцией += с "BSON"
2936     Выходит из ближайшего цикла или switch — break;
2938   Ветка input_format_t::bjdata
2939     Обновляет error_msg операцией += с "BJData"
2940     Выходит из ближайшего цикла или switch — break;
2942   Ветка input_format_t::json
2943   Ветка default
2944     Вызывает JSON_ASSERT(false)
2947 Возвращает concat(error_msg, ' ', context, ": ", detail)
```

<a id="sym-619754"></a>

## detail::file_input_adapter::file_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 51 · function

```
detail::file_input_adapter::file_input_adapter(std::FILE * f)
```

AST · строки 51–55

```
52 Инициализирует — : m_file(f)
54 Вызывает JSON_ASSERT(m_file != nullptr)
```

<a id="sym-619755"></a>

## detail::file_input_adapter::file_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 58 · prototype

```
detail::file_input_adapter::file_input_adapter(const file_input_adapter &)
```

Явное объявление · строки 58–58

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-619756"></a>

## detail::file_input_adapter::file_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 59 · prototype

```
detail::file_input_adapter::file_input_adapter(file_input_adapter &&)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619757"></a>

## detail::file_input_adapter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 60 · prototype

```
file_input_adapter & detail::file_input_adapter::operator =(const file_input_adapter &)
```

Явное объявление · строки 60–60

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619758"></a>

## detail::file_input_adapter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 61 · prototype

```
file_input_adapter & detail::file_input_adapter::operator =(file_input_adapter &&)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619759"></a>

## detail::file_input_adapter::~file_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 62 · prototype

```
detail::file_input_adapter::~file_input_adapter()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619760"></a>

## detail::file_input_adapter::get_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 64 · function

```
std::char_traits<char>::int_type detail::file_input_adapter::get_character()
```

Возвращает результат std::fgetc с аргументами m_file. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает std::fgetc(m_file)
```

<a id="sym-619761"></a>

## detail::input_stream_adapter::~input_stream_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 89 · function

```
detail::input_stream_adapter::~input_stream_adapter()
```

AST · строки 89–97

```
93 Если (is != nullptr)
95   Вызывает is->clear(is->rdstate() & std::ios::eofbit)
```

<a id="sym-619762"></a>

## detail::input_stream_adapter::input_stream_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 99 · function

```
detail::input_stream_adapter::input_stream_adapter(std::istream & i)
```

AST · строки 99–101

```
100 Инициализирует — : is(&i), sb(i.rdbuf())
101 Пустое тело функции.
```

<a id="sym-619763"></a>

## detail::input_stream_adapter::input_stream_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 104 · prototype

```
detail::input_stream_adapter::input_stream_adapter(const input_stream_adapter &)
```

Явное объявление · строки 104–104

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-619764"></a>

## detail::input_stream_adapter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 105 · prototype

```
input_stream_adapter & detail::input_stream_adapter::operator =(input_stream_adapter &)
```

Явное объявление · строки 105–105

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619765"></a>

## detail::input_stream_adapter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 106 · prototype

```
input_stream_adapter & detail::input_stream_adapter::operator =(input_stream_adapter &&)
```

Явное объявление · строки 106–106

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619766"></a>

## detail::input_stream_adapter::input_stream_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 108 · function

```
detail::input_stream_adapter::input_stream_adapter(input_stream_adapter && rhs)
```

AST · строки 108–113

```
109 Инициализирует — : is(rhs.is), sb(rhs.sb)
111 Записывает в rhs.is значение nullptr
112 Записывает в rhs.sb значение nullptr
```

<a id="sym-619767"></a>

## detail::input_stream_adapter::get_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 118 · function

```
std::char_traits<char>::int_type detail::input_stream_adapter::get_character()
```

AST · строки 118–127

```
120 Объявляет — auto res = sb->sbumpc();
122 Если (JSON_HEDLEY_UNLIKELY(res == std::char_traits<char>::eof()))
124   Вызывает is->clear(is->rdstate() | std::ios::eofbit)
126 Возвращает res
```

<a id="sym-619768"></a>

## detail::iterator_input_adapter::iterator_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 144 · function

```
detail::iterator_input_adapter::iterator_input_adapter(IteratorType first,IteratorType last)
```

AST · строки 144–146

```
145 Инициализирует — : current(std::move(first)), end(std::move(last))
146 Пустое тело функции.
```

<a id="sym-619769"></a>

## detail::iterator_input_adapter::get_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 148 · function

```
std::char_traits<char_type>::int_type detail::iterator_input_adapter::get_character()
```

AST · строки 148–158

```
150 Если (JSON_HEDLEY_LIKELY(current != end))
152   Объявляет — auto result = std::char_traits<char_type>::to_int_type(*current);
153   Вызывает std::advance(current, 1)
154   Возвращает result
157 Возвращает std::char_traits<char_type>::eof()
```

<a id="sym-619770"></a>

## detail::iterator_input_adapter::empty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 167 · function

```
bool detail::iterator_input_adapter::empty() const
```

Результат определяет оператор == для левого операнда current и правого операнда end.

AST · строки 167–170

```
169 Возвращает current == end
```

<a id="sym-619771"></a>

## detail::wide_string_input_helper::fill_buffer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 181 · function

```
void detail::wide_string_input_helper::fill_buffer(BaseInputAdapter & input,std::array<std::char_traits<char>::int_type,4> & utf8_bytes,size_t & utf8_bytes_index,size_t & utf8_bytes_filled)
```

AST · строки 181–232

```
186 Записывает в utf8_bytes_index значение 0
188 Если (JSON_HEDLEY_UNLIKELY(input.empty()))
190   Записывает в utf8_bytes[0] значение std::char_traits<char>::eof()
191   Записывает в utf8_bytes_filled значение 1
193 Иначе
196   Объявляет — const auto wc = input.get_character();
199   Если (wc < 0x80)
201     Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(wc)
202     Записывает в utf8_bytes_filled значение 1
204   Иначе
204     Если (wc <= 0x7FF)
206       Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(0xC0u | ((static_cast<unsigned int>(wc) >> 6u) & 0x1Fu))
207       Записывает в utf8_bytes[1] значение static_cast<std::char_traits<char>::int_type>(0x80u | (static_cast<unsigned int>(wc) & 0x3Fu))
208       Записывает в utf8_bytes_filled значение 2
210     Иначе
210       Если (wc <= 0xFFFF)
212         Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(0xE0u | ((static_cast<unsigned int>(wc) >> 12u) & 0x0Fu))
213         Записывает в utf8_bytes[1] значение static_cast<std::char_traits<char>::int_type>(0x80u | ((static_cast<unsigned int>(wc) >> 6u) & 0x3Fu))
214         Записывает в utf8_bytes[2] значение static_cast<std::char_traits<char>::int_type>(0x80u | (static_cast<unsigned int>(wc) & 0x3Fu))
215         Записывает в utf8_bytes_filled значение 3
217       Иначе
217         Если (wc <= 0x10FFFF)
219           Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(0xF0u | ((static_cast<unsigned int>(wc) >> 18u) & 0x07u))
220           Записывает в utf8_bytes[1] значение static_cast<std::char_traits<char>::int_type>(0x80u | ((static_cast<unsigned int>(wc) >> 12u) & 0x3Fu))
221           Записывает в utf8_bytes[2] значение static_cast<std::char_traits<char>::int_type>(0x80u | ((static_cast<unsigned int>(wc) >> 6u) & 0x3Fu))
222           Записывает в utf8_bytes[3] значение static_cast<std::char_traits<char>::int_type>(0x80u | (static_cast<unsigned int>(wc) & 0x3Fu))
223           Записывает в utf8_bytes_filled значение 4
225         Иначе
228           Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(wc)
229           Записывает в utf8_bytes_filled значение 1
```

<a id="sym-619772"></a>

## detail::wide_string_input_helper::fill_buffer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 239 · function

```
void detail::wide_string_input_helper::fill_buffer(BaseInputAdapter & input,std::array<std::char_traits<char>::int_type,4> & utf8_bytes,size_t & utf8_bytes_index,size_t & utf8_bytes_filled)
```

AST · строки 239–294

```
244 Записывает в utf8_bytes_index значение 0
246 Если (JSON_HEDLEY_UNLIKELY(input.empty()))
248   Записывает в utf8_bytes[0] значение std::char_traits<char>::eof()
249   Записывает в utf8_bytes_filled значение 1
251 Иначе
254   Объявляет — const auto wc = input.get_character();
257   Если (wc < 0x80)
259     Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(wc)
260     Записывает в utf8_bytes_filled значение 1
262   Иначе
262     Если (wc <= 0x7FF)
264       Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(0xC0u | ((static_cast<unsigned int>(wc) >> 6u)))
265       Записывает в utf8_bytes[1] значение static_cast<std::char_traits<char>::int_type>(0x80u | (static_cast<unsigned int>(wc) & 0x3Fu))
266       Записывает в utf8_bytes_filled значение 2
268     Иначе
268       Если (0xD800 > wc || wc >= 0xE000)
270         Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(0xE0u | ((static_cast<unsigned int>(wc) >> 12u)))
271         Записывает в utf8_bytes[1] значение static_cast<std::char_traits<char>::int_type>(0x80u | ((static_cast<unsigned int>(wc) >> 6u) & 0x3Fu))
272         Записывает в utf8_bytes[2] значение static_cast<std::char_traits<char>::int_type>(0x80u | (static_cast<unsigned int>(wc) & 0x3Fu))
273         Записывает в utf8_bytes_filled значение 3
275       Иначе
277         Если (JSON_HEDLEY_UNLIKELY(!input.empty()))
279           Объявляет — const auto wc2 = static_cast<unsigned int>(input.get_character());
280           Объявляет — const auto charcode = 0x10000u + (((static_cast<unsigned int>(wc) & 0x3FFu) << 10u) | (wc2 & 0x3FFu));
281           Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(0xF0u | (charcode >> 18u))
282           Записывает в utf8_bytes[1] значение static_cast<std::char_traits<char>::int_type>(0x80u | ((charcode >> 12u) & 0x3Fu))
283           Записывает в utf8_bytes[2] значение static_cast<std::char_traits<char>::int_type>(0x80u | ((charcode >> 6u) & 0x3Fu))
284           Записывает в utf8_bytes[3] значение static_cast<std::char_traits<char>::int_type>(0x80u | (charcode & 0x3Fu))
285           Записывает в utf8_bytes_filled значение 4
287         Иначе
289           Записывает в utf8_bytes[0] значение static_cast<std::char_traits<char>::int_type>(wc)
290           Записывает в utf8_bytes_filled значение 1
```

<a id="sym-619773"></a>

## detail::wide_string_input_adapter::wide_string_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 304 · function

```
detail::wide_string_input_adapter::wide_string_input_adapter(BaseInputAdapter base)
```

AST · строки 304–305

```
305 Инициализирует — : base_adapter(base)
305 Пустое тело функции.
```

<a id="sym-619774"></a>

## detail::wide_string_input_adapter::get_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 307 · function

```
std::char_traits<char>::int_type detail::wide_string_input_adapter::get_character()
```

AST · строки 307–322

```
310 Если (utf8_bytes_index == utf8_bytes_filled)
312   Вызывает fill_buffer<sizeof(WideCharType)>()
314   Вызывает JSON_ASSERT(utf8_bytes_filled > 0)
315   Вызывает JSON_ASSERT(utf8_bytes_index == 0)
319 Вызывает JSON_ASSERT(utf8_bytes_filled > 0)
320 Вызывает JSON_ASSERT(utf8_bytes_index < utf8_bytes_filled)
321 Возвращает utf8_bytes[utf8_bytes_index++]
```

<a id="sym-619775"></a>

## detail::wide_string_input_adapter::fill_buffer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 328 · function

```
void detail::wide_string_input_adapter::fill_buffer()
```

AST · строки 328–331

```
330 Вызывает wide_string_input_helper<BaseInputAdapter, T>::fill_buffer(base_adapter, utf8_bytes, utf8_bytes_index, utf8_bytes_filled)
```

<a id="sym-619776"></a>

## detail::iterator_input_adapter_factory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 350 · function

```
adapter_type detail::iterator_input_adapter_factory::create(IteratorType first,IteratorType last)
```

AST · строки 350–353

```
352 Возвращает adapter_type(std::move(first), std::move(last))
```

<a id="sym-619777"></a>

## detail::iterator_input_adapter_factory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 374 · function

```
adapter_type detail::iterator_input_adapter_factory::create(IteratorType first,IteratorType last)
```

AST · строки 374–377

```
376 Возвращает adapter_type(base_adapter_type(std::move(first), std::move(last)))
```

<a id="sym-619778"></a>

## detail::input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 382 · function

```
iterator_input_adapter_factory<IteratorType>::adapter_type detail::input_adapter(IteratorType first,IteratorType last)
```

AST · строки 382–386

```
384 Операция — using factory_type = iterator_input_adapter_factory<IteratorType>;
385 Возвращает factory_type::create(first, last)
```

<a id="sym-619779"></a>

## detail::container_input_adapter_factory_impl::container_input_adapter_factory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 407 · function

```
adapter_type detail::container_input_adapter_factory_impl::container_input_adapter_factory::create(const ContainerType & container)
```

AST · строки 407–410

```
409 Возвращает input_adapter(begin(container), end(container))
```

<a id="sym-619780"></a>

## detail::input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 416 · function

```
container_input_adapter_factory_impl::container_input_adapter_factory<ContainerType>::adapter_type detail::input_adapter(const ContainerType & container)
```

AST · строки 416–419

```
418 Возвращает container_input_adapter_factory_impl::container_input_adapter_factory<ContainerType>::create(container)
```

<a id="sym-619781"></a>

## detail::input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 423 · function

```
file_input_adapter detail::input_adapter(std::FILE * file)
```

Возвращает результат file_input_adapter с аргументами file. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 423–426

```
425 Возвращает file_input_adapter(file)
```

<a id="sym-619782"></a>

## detail::input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 428 · function

```
input_stream_adapter detail::input_adapter(std::istream & stream)
```

Возвращает результат input_stream_adapter с аргументами stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает input_stream_adapter(stream)
```

<a id="sym-619783"></a>

## detail::input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 433 · function

```
input_stream_adapter detail::input_adapter(std::istream && stream)
```

Возвращает результат input_stream_adapter с аргументами stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–436

```
435 Возвращает input_stream_adapter(stream)
```

<a id="sym-619784"></a>

## detail::input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 449 · function

```
contiguous_bytes_input_adapter detail::input_adapter(CharT b)
```

AST · строки 449–454

```
451 Объявляет — auto length = std::strlen(reinterpret_cast<const char*>(b));
452 Объявляет — const auto* ptr = reinterpret_cast<const char*>(b);
453 Возвращает input_adapter(ptr, ptr + length)
```

<a id="sym-619785"></a>

## detail::input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 457 · function

```
decltype(input_adapter (array,array+N)) detail::input_adapter(T (& array)[N])
```

Возвращает результат input_adapter с аргументами array, array + N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает input_adapter(array, array + N)
```

<a id="sym-619786"></a>

## detail::span_input_adapter::span_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 474 · function

```
detail::span_input_adapter::span_input_adapter(CharT b,std::size_t l)
```

AST · строки 474–475

```
475 Инициализирует — : ia(reinterpret_cast<const char*>(b), reinterpret_cast<const char*>(b) + l)
475 Пустое тело функции.
```

<a id="sym-619787"></a>

## detail::span_input_adapter::span_input_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 481 · function

```
detail::span_input_adapter::span_input_adapter(IteratorType first,IteratorType last)
```

AST · строки 481–482

```
482 Инициализирует — : ia(input_adapter(first, last))
482 Пустое тело функции.
```

<a id="sym-619788"></a>

## detail::span_input_adapter::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/input_adapters.hpp, строка 484 · function

```
contiguous_bytes_input_adapter && detail::span_input_adapter::get()
```

Возвращает результат std::move с аргументами ia. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 484–487

```
486 Возвращает std::move(ia)
```

<a id="sym-619789"></a>

## json_sax::null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 43 · prototype

```
bool json_sax::null()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619790"></a>

## json_sax::boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 50 · prototype

```
bool json_sax::boolean(bool val)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619791"></a>

## json_sax::number_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 57 · prototype

```
bool json_sax::number_integer(number_integer_t val)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619792"></a>

## json_sax::number_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 64 · prototype

```
bool json_sax::number_unsigned(number_unsigned_t val)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619793"></a>

## json_sax::number_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 72 · prototype

```
bool json_sax::number_float(number_float_t val,const string_t & s)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619794"></a>

## json_sax::string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 80 · prototype

```
bool json_sax::string(string_t & val)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619795"></a>

## json_sax::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 88 · prototype

```
bool json_sax::binary(binary_t & val)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619796"></a>

## json_sax::start_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 96 · prototype

```
bool json_sax::start_object(std::size_t elements)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619797"></a>

## json_sax::key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 104 · prototype

```
bool json_sax::key(string_t & val)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619798"></a>

## json_sax::end_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 110 · prototype

```
bool json_sax::end_object()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619799"></a>

## json_sax::start_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 118 · prototype

```
bool json_sax::start_array(std::size_t elements)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619800"></a>

## json_sax::end_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 124 · prototype

```
bool json_sax::end_array()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619801"></a>

## json_sax::parse_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 133 · prototype

```
bool json_sax::parse_error(std::size_t position,const std::string & last_token,const detail::exception & ex)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-619802"></a>

## json_sax::json_sax

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 137 · prototype

```
json_sax::json_sax()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619803"></a>

## json_sax::json_sax

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 138 · prototype

```
json_sax::json_sax(const json_sax &)
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619804"></a>

## json_sax::json_sax

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 139 · prototype

```
json_sax::json_sax(json_sax &&)
```

Явное объявление · строки 139–139

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619805"></a>

## json_sax::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 140 · prototype

```
json_sax & json_sax::operator =(const json_sax &)
```

Явное объявление · строки 140–140

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619806"></a>

## json_sax::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 141 · prototype

```
json_sax & json_sax::operator =(json_sax &&)
```

Явное объявление · строки 141–141

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619807"></a>

## json_sax::~json_sax

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 142 · prototype

```
json_sax::~json_sax()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619808"></a>

## detail::json_sax_dom_parser::json_sax_dom_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 176 · function

```
detail::json_sax_dom_parser::json_sax_dom_parser(BasicJsonType & r,const bool allow_exceptions_=true)
```

AST · строки 176–178

```
177 Инициализирует — : root(r), allow_exceptions(allow_exceptions_)
178 Пустое тело функции.
```

<a id="sym-619809"></a>

## detail::json_sax_dom_parser::json_sax_dom_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 181 · prototype

```
detail::json_sax_dom_parser::json_sax_dom_parser(const json_sax_dom_parser &)
```

Явное объявление · строки 181–181

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-619810"></a>

## detail::json_sax_dom_parser::json_sax_dom_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 182 · prototype

```
detail::json_sax_dom_parser::json_sax_dom_parser(json_sax_dom_parser &&)
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619811"></a>

## detail::json_sax_dom_parser::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 183 · prototype

```
json_sax_dom_parser & detail::json_sax_dom_parser::operator =(const json_sax_dom_parser &)
```

Явное объявление · строки 183–183

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619812"></a>

## detail::json_sax_dom_parser::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 184 · prototype

```
json_sax_dom_parser & detail::json_sax_dom_parser::operator =(json_sax_dom_parser &&)
```

Явное объявление · строки 184–184

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619813"></a>

## detail::json_sax_dom_parser::~json_sax_dom_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 185 · prototype

```
detail::json_sax_dom_parser::~json_sax_dom_parser()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619814"></a>

## detail::json_sax_dom_parser::null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 187 · function

```
bool detail::json_sax_dom_parser::null()
```

AST · строки 187–191

```
189 Вызывает handle_value(nullptr)
190 Возвращает true
```

<a id="sym-619815"></a>

## detail::json_sax_dom_parser::boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 193 · function

```
bool detail::json_sax_dom_parser::boolean(bool val)
```

AST · строки 193–197

```
195 Вызывает handle_value(val)
196 Возвращает true
```

<a id="sym-619816"></a>

## detail::json_sax_dom_parser::number_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 199 · function

```
bool detail::json_sax_dom_parser::number_integer(number_integer_t val)
```

AST · строки 199–203

```
201 Вызывает handle_value(val)
202 Возвращает true
```

<a id="sym-619817"></a>

## detail::json_sax_dom_parser::number_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 205 · function

```
bool detail::json_sax_dom_parser::number_unsigned(number_unsigned_t val)
```

AST · строки 205–209

```
207 Вызывает handle_value(val)
208 Возвращает true
```

<a id="sym-619818"></a>

## detail::json_sax_dom_parser::number_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 211 · function

```
bool detail::json_sax_dom_parser::number_float(number_float_t val,const string_t &)
```

AST · строки 211–215

```
213 Вызывает handle_value(val)
214 Возвращает true
```

<a id="sym-619819"></a>

## detail::json_sax_dom_parser::string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 217 · function

```
bool detail::json_sax_dom_parser::string(string_t & val)
```

AST · строки 217–221

```
219 Вызывает handle_value(val)
220 Возвращает true
```

<a id="sym-619820"></a>

## detail::json_sax_dom_parser::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 223 · function

```
bool detail::json_sax_dom_parser::binary(binary_t & val)
```

AST · строки 223–227

```
225 Вызывает handle_value(std::move(val))
226 Возвращает true
```

<a id="sym-619821"></a>

## detail::json_sax_dom_parser::start_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 229 · function

```
bool detail::json_sax_dom_parser::start_object(std::size_t len)
```

AST · строки 229–239

```
231 Вызывает ref_stack.push_back(handle_value(BasicJsonType::value_t::object))
233 Если (JSON_HEDLEY_UNLIKELY(len != static_cast<std::size_t>(-1) && len > ref_stack.back()->max_size()))
235   Вызывает JSON_THROW(out_of_range::create(408, concat("excessive object size: ", std::to_string(len)), ref_stack.back()))
238 Возвращает true
```

<a id="sym-619822"></a>

## detail::json_sax_dom_parser::key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 241 · function

```
bool detail::json_sax_dom_parser::key(string_t & val)
```

AST с фрагментами · строки 241–249

```
243 Вызывает JSON_ASSERT(!ref_stack.empty())
244 Вызывает JSON_ASSERT(ref_stack.back()->is_object())
247 Записывает в object_element значение &(ref_stack.back()->m_value.object->operator[](val))
248 Возвращает true
```

<a id="sym-619823"></a>

## detail::json_sax_dom_parser::end_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 251 · function

```
bool detail::json_sax_dom_parser::end_object()
```

AST · строки 251–259

```
253 Вызывает JSON_ASSERT(!ref_stack.empty())
254 Вызывает JSON_ASSERT(ref_stack.back()->is_object())
256 Вызывает ref_stack.back()->set_parents()
257 Вызывает ref_stack.pop_back()
258 Возвращает true
```

<a id="sym-619824"></a>

## detail::json_sax_dom_parser::start_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 261 · function

```
bool detail::json_sax_dom_parser::start_array(std::size_t len)
```

AST · строки 261–271

```
263 Вызывает ref_stack.push_back(handle_value(BasicJsonType::value_t::array))
265 Если (JSON_HEDLEY_UNLIKELY(len != static_cast<std::size_t>(-1) && len > ref_stack.back()->max_size()))
267   Вызывает JSON_THROW(out_of_range::create(408, concat("excessive array size: ", std::to_string(len)), ref_stack.back()))
270 Возвращает true
```

<a id="sym-619825"></a>

## detail::json_sax_dom_parser::end_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 273 · function

```
bool detail::json_sax_dom_parser::end_array()
```

AST · строки 273–281

```
275 Вызывает JSON_ASSERT(!ref_stack.empty())
276 Вызывает JSON_ASSERT(ref_stack.back()->is_array())
278 Вызывает ref_stack.back()->set_parents()
279 Вызывает ref_stack.pop_back()
280 Возвращает true
```

<a id="sym-619826"></a>

## detail::json_sax_dom_parser::parse_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 284 · function

```
bool detail::json_sax_dom_parser::parse_error(std::size_t,const std::string &,const Exception & ex)
```

AST · строки 284–294

```
287 Записывает в errored значение true
288 Вызывает static_cast<void>(ex)
289 Если (allow_exceptions)
291   Вызывает JSON_THROW(ex)
293 Возвращает false
```

<a id="sym-619827"></a>

## detail::json_sax_dom_parser::is_errored

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 296 · function

```
bool detail::json_sax_dom_parser::is_errored() const
```

AST · строки 296–299

```
298 Возвращает errored
```

<a id="sym-619828"></a>

## detail::json_sax_dom_parser::handle_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 310 · function

```
JSON_HEDLEY_RETURNS_NON_NULL BasicJsonType * detail::json_sax_dom_parser::handle_value(Value && v)
```

AST · строки 310–330

```
312 Если (ref_stack.empty())
314   Записывает в root значение BasicJsonType(std::forward<Value>(v))
315   Возвращает &root
318 Вызывает JSON_ASSERT(ref_stack.back()->is_array() || ref_stack.back()->is_object())
320 Если (ref_stack.back()->is_array())
322   Вызывает ref_stack.back()->m_value.array->emplace_back(std::forward<Value>(v))
323   Возвращает &(ref_stack.back()->m_value.array->back())
326 Вызывает JSON_ASSERT(ref_stack.back()->is_object())
327 Вызывает JSON_ASSERT(object_element)
328 Записывает в *object_element значение BasicJsonType(std::forward<Value>(v))
329 Возвращает object_element
```

<a id="sym-619829"></a>

## detail::json_sax_dom_callback_parser::json_sax_dom_callback_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 356 · function

```
detail::json_sax_dom_callback_parser::json_sax_dom_callback_parser(BasicJsonType & r,const parser_callback_t cb,const bool allow_exceptions_=true)
```

AST · строки 356–362

```
359 Инициализирует — : root(r), callback(cb), allow_exceptions(allow_exceptions_)
361 Вызывает keep_stack.push_back(true)
```

<a id="sym-619830"></a>

## detail::json_sax_dom_callback_parser::json_sax_dom_callback_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 365 · prototype

```
detail::json_sax_dom_callback_parser::json_sax_dom_callback_parser(const json_sax_dom_callback_parser &)
```

Явное объявление · строки 365–365

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-619831"></a>

## detail::json_sax_dom_callback_parser::json_sax_dom_callback_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 366 · prototype

```
detail::json_sax_dom_callback_parser::json_sax_dom_callback_parser(json_sax_dom_callback_parser &&)
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619832"></a>

## detail::json_sax_dom_callback_parser::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 367 · prototype

```
json_sax_dom_callback_parser & detail::json_sax_dom_callback_parser::operator =(const json_sax_dom_callback_parser &)
```

Явное объявление · строки 367–367

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619833"></a>

## detail::json_sax_dom_callback_parser::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 368 · prototype

```
json_sax_dom_callback_parser & detail::json_sax_dom_callback_parser::operator =(json_sax_dom_callback_parser &&)
```

Явное объявление · строки 368–368

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619834"></a>

## detail::json_sax_dom_callback_parser::~json_sax_dom_callback_parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 369 · prototype

```
detail::json_sax_dom_callback_parser::~json_sax_dom_callback_parser()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619835"></a>

## detail::json_sax_dom_callback_parser::null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 371 · function

```
bool detail::json_sax_dom_callback_parser::null()
```

AST · строки 371–375

```
373 Вызывает handle_value(nullptr)
374 Возвращает true
```

<a id="sym-619836"></a>

## detail::json_sax_dom_callback_parser::boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 377 · function

```
bool detail::json_sax_dom_callback_parser::boolean(bool val)
```

AST · строки 377–381

```
379 Вызывает handle_value(val)
380 Возвращает true
```

<a id="sym-619837"></a>

## detail::json_sax_dom_callback_parser::number_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 383 · function

```
bool detail::json_sax_dom_callback_parser::number_integer(number_integer_t val)
```

AST · строки 383–387

```
385 Вызывает handle_value(val)
386 Возвращает true
```

<a id="sym-619838"></a>

## detail::json_sax_dom_callback_parser::number_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 389 · function

```
bool detail::json_sax_dom_callback_parser::number_unsigned(number_unsigned_t val)
```

AST · строки 389–393

```
391 Вызывает handle_value(val)
392 Возвращает true
```

<a id="sym-619839"></a>

## detail::json_sax_dom_callback_parser::number_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 395 · function

```
bool detail::json_sax_dom_callback_parser::number_float(number_float_t val,const string_t &)
```

AST · строки 395–399

```
397 Вызывает handle_value(val)
398 Возвращает true
```

<a id="sym-619840"></a>

## detail::json_sax_dom_callback_parser::string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 401 · function

```
bool detail::json_sax_dom_callback_parser::string(string_t & val)
```

AST · строки 401–405

```
403 Вызывает handle_value(val)
404 Возвращает true
```

<a id="sym-619841"></a>

## detail::json_sax_dom_callback_parser::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 407 · function

```
bool detail::json_sax_dom_callback_parser::binary(binary_t & val)
```

AST · строки 407–411

```
409 Вызывает handle_value(std::move(val))
410 Возвращает true
```

<a id="sym-619842"></a>

## detail::json_sax_dom_callback_parser::start_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 413 · function

```
bool detail::json_sax_dom_callback_parser::start_object(std::size_t len)
```

AST · строки 413–429

```
416 Объявляет — const bool keep = callback(static_cast<int>(ref_stack.size()), parse_event_t::object_start, discarded);
417 Вызывает keep_stack.push_back(keep)
419 Объявляет — auto val = handle_value(BasicJsonType::value_t::object, true);
420 Вызывает ref_stack.push_back(val.second)
423 Если (ref_stack.back() && JSON_HEDLEY_UNLIKELY(len != static_cast<std::size_t>(-1) && len > ref_stack.back()->max_size()))
425   Вызывает JSON_THROW(out_of_range::create(408, concat("excessive object size: ", std::to_string(len)), ref_stack.back()))
428 Возвращает true
```

<a id="sym-619843"></a>

## detail::json_sax_dom_callback_parser::key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 431 · function

```
bool detail::json_sax_dom_callback_parser::key(string_t & val)
```

AST с фрагментами · строки 431–446

```
433 Объявляет — BasicJsonType k = BasicJsonType(val);
436 Объявляет — const bool keep = callback(static_cast<int>(ref_stack.size()), parse_event_t::key, k);
437 Вызывает key_keep_stack.push_back(keep)
440 Если (keep && ref_stack.back())
442   Записывает в object_element значение &(ref_stack.back()->m_value.object->operator[](val) = discarded)
445 Возвращает true
```

<a id="sym-619844"></a>

## detail::json_sax_dom_callback_parser::end_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 448 · function

```
bool detail::json_sax_dom_callback_parser::end_object()
```

AST · строки 448–482

```
450 Если (ref_stack.back())
452   Если (!callback(static_cast<int>(ref_stack.size()) - 1, parse_event_t::object_end, *ref_stack.back()))
455     Записывает в *ref_stack.back() значение discarded
457   Иначе
459     Вызывает ref_stack.back()->set_parents()
463 Вызывает JSON_ASSERT(!ref_stack.empty())
464 Вызывает JSON_ASSERT(!keep_stack.empty())
465 Вызывает ref_stack.pop_back()
466 Вызывает keep_stack.pop_back()
468 Если (!ref_stack.empty() && ref_stack.back() && ref_stack.back()->is_structured())
471   Цикл — for (auto it = ref_stack.back()->begin(); it != ref_stack.back()->end(); ++it)
473     Если (it->is_discarded())
475       Вызывает ref_stack.back()->erase(it)
476       Выходит из ближайшего цикла или switch — break;
481 Возвращает true
```

<a id="sym-619845"></a>

## detail::json_sax_dom_callback_parser::start_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 484 · function

```
bool detail::json_sax_dom_callback_parser::start_array(std::size_t len)
```

AST · строки 484–499

```
486 Объявляет — const bool keep = callback(static_cast<int>(ref_stack.size()), parse_event_t::array_start, discarded);
487 Вызывает keep_stack.push_back(keep)
489 Объявляет — auto val = handle_value(BasicJsonType::value_t::array, true);
490 Вызывает ref_stack.push_back(val.second)
493 Если (ref_stack.back() && JSON_HEDLEY_UNLIKELY(len != static_cast<std::size_t>(-1) && len > ref_stack.back()->max_size()))
495   Вызывает JSON_THROW(out_of_range::create(408, concat("excessive array size: ", std::to_string(len)), ref_stack.back()))
498 Возвращает true
```

<a id="sym-619846"></a>

## detail::json_sax_dom_callback_parser::end_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 501 · function

```
bool detail::json_sax_dom_callback_parser::end_array()
```

AST · строки 501–531

```
503 Объявляет — bool keep = true;
505 Если (ref_stack.back())
507   Записывает в keep значение callback(static_cast<int>(ref_stack.size()) - 1, parse_event_t::array_end, *ref_stack.back())
508   Если (keep)
510     Вызывает ref_stack.back()->set_parents()
512   Иначе
515     Записывает в *ref_stack.back() значение discarded
519 Вызывает JSON_ASSERT(!ref_stack.empty())
520 Вызывает JSON_ASSERT(!keep_stack.empty())
521 Вызывает ref_stack.pop_back()
522 Вызывает keep_stack.pop_back()
525 Если (!keep && !ref_stack.empty() && ref_stack.back()->is_array())
527   Вызывает ref_stack.back()->m_value.array->pop_back()
530 Возвращает true
```

<a id="sym-619847"></a>

## detail::json_sax_dom_callback_parser::parse_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 534 · function

```
bool detail::json_sax_dom_callback_parser::parse_error(std::size_t,const std::string &,const Exception & ex)
```

AST · строки 534–544

```
537 Записывает в errored значение true
538 Вызывает static_cast<void>(ex)
539 Если (allow_exceptions)
541   Вызывает JSON_THROW(ex)
543 Возвращает false
```

<a id="sym-619848"></a>

## detail::json_sax_dom_callback_parser::is_errored

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 546 · function

```
bool detail::json_sax_dom_callback_parser::is_errored() const
```

AST · строки 546–549

```
548 Возвращает errored
```

<a id="sym-619849"></a>

## detail::json_sax_dom_callback_parser::handle_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 568 · function

```
std::pair<bool,BasicJsonType * > detail::json_sax_dom_callback_parser::handle_value(Value && v,const bool skip_callback=false)
```

AST · строки 568–629

```
570 Вызывает JSON_ASSERT(!keep_stack.empty())
574 Если (!keep_stack.back())
576   Возвращает {false, nullptr}
580 Объявляет — auto value = BasicJsonType(std::forward<Value>(v));
583 Объявляет — const bool keep = skip_callback || callback(static_cast<int>(ref_stack.size()), parse_event_t::value, value);
586 Если (!keep)
588   Возвращает {false, nullptr}
591 Если (ref_stack.empty())
593   Записывает в root значение std::move(value)
594   Возвращает {true, &root}
599 Если (!ref_stack.back())
601   Возвращает {false, nullptr}
605 Вызывает JSON_ASSERT(ref_stack.back()->is_array() || ref_stack.back()->is_object())
608 Если (ref_stack.back()->is_array())
610   Вызывает ref_stack.back()->m_value.array->emplace_back(std::move(value))
611   Возвращает {true, &(ref_stack.back()->m_value.array->back())}
615 Вызывает JSON_ASSERT(ref_stack.back()->is_object())
617 Вызывает JSON_ASSERT(!key_keep_stack.empty())
618 Объявляет — const bool store_element = key_keep_stack.back();
619 Вызывает key_keep_stack.pop_back()
621 Если (!store_element)
623   Возвращает {false, nullptr}
626 Вызывает JSON_ASSERT(object_element)
627 Записывает в *object_element значение std::move(value)
628 Возвращает {true, object_element}
```

<a id="sym-619850"></a>

## detail::json_sax_acceptor::null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 661 · function

```
bool detail::json_sax_acceptor::null()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 661–664

```
663 Возвращает true
```

<a id="sym-619851"></a>

## detail::json_sax_acceptor::boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 666 · function

```
bool detail::json_sax_acceptor::boolean(bool)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 666–669

```
668 Возвращает true
```

<a id="sym-619852"></a>

## detail::json_sax_acceptor::number_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 671 · function

```
bool detail::json_sax_acceptor::number_integer(number_integer_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 671–674

```
673 Возвращает true
```

<a id="sym-619853"></a>

## detail::json_sax_acceptor::number_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 676 · function

```
bool detail::json_sax_acceptor::number_unsigned(number_unsigned_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 676–679

```
678 Возвращает true
```

<a id="sym-619854"></a>

## detail::json_sax_acceptor::number_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 681 · function

```
bool detail::json_sax_acceptor::number_float(number_float_t,const string_t &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 681–684

```
683 Возвращает true
```

<a id="sym-619855"></a>

## detail::json_sax_acceptor::string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 686 · function

```
bool detail::json_sax_acceptor::string(string_t &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 686–689

```
688 Возвращает true
```

<a id="sym-619856"></a>

## detail::json_sax_acceptor::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 691 · function

```
bool detail::json_sax_acceptor::binary(binary_t &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 691–694

```
693 Возвращает true
```

<a id="sym-619857"></a>

## detail::json_sax_acceptor::start_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 696 · function

```
bool detail::json_sax_acceptor::start_object(std::size_t=static_cast<std::size_t> (-1))
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 696–699

```
698 Возвращает true
```

<a id="sym-619858"></a>

## detail::json_sax_acceptor::key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 701 · function

```
bool detail::json_sax_acceptor::key(string_t &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 701–704

```
703 Возвращает true
```

<a id="sym-619859"></a>

## detail::json_sax_acceptor::end_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 706 · function

```
bool detail::json_sax_acceptor::end_object()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 706–709

```
708 Возвращает true
```

<a id="sym-619860"></a>

## detail::json_sax_acceptor::start_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 711 · function

```
bool detail::json_sax_acceptor::start_array(std::size_t=static_cast<std::size_t> (-1))
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 711–714

```
713 Возвращает true
```

<a id="sym-619861"></a>

## detail::json_sax_acceptor::end_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 716 · function

```
bool detail::json_sax_acceptor::end_array()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 716–719

```
718 Возвращает true
```

<a id="sym-619862"></a>

## detail::json_sax_acceptor::parse_error

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/json_sax.hpp, строка 721 · function

```
bool detail::json_sax_acceptor::parse_error(std::size_t,const std::string &,const detail::exception &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 721–724

```
723 Возвращает false
```

<a id="sym-619863"></a>

## detail::lexer_base::token_type_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 62 · function

```
JSON_HEDLEY_RETURNS_NON_NULL JSON_HEDLEY_CONST const char * detail::lexer_base::token_type_name(const token_type t)
```

AST · строки 62–103

```
64 Выбор ветви — switch (t)
66   Ветка token_type::uninitialized
67     Возвращает "<uninitialized>"
68   Ветка token_type::literal_true
69     Возвращает "true literal"
70   Ветка token_type::literal_false
71     Возвращает "false literal"
72   Ветка token_type::literal_null
73     Возвращает "null literal"
74   Ветка token_type::value_string
75     Возвращает "string literal"
76   Ветка token_type::value_unsigned
77   Ветка token_type::value_integer
78   Ветка token_type::value_float
79     Возвращает "number literal"
80   Ветка token_type::begin_array
81     Возвращает "'['"
82   Ветка token_type::begin_object
83     Возвращает "'{'"
84   Ветка token_type::end_array
85     Возвращает "']'"
86   Ветка token_type::end_object
87     Возвращает "'}'"
88   Ветка token_type::name_separator
89     Возвращает "':'"
90   Ветка token_type::value_separator
91     Возвращает "','"
92   Ветка token_type::parse_error
93     Возвращает "<parse error>"
94   Ветка token_type::end_of_input
95     Возвращает "end of input"
96   Ветка token_type::literal_or_value
97     Возвращает "'[', '{', or a literal"
99   Ветка default
100     Возвращает "unknown token"
```

<a id="sym-619864"></a>

## detail::lexer::lexer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 123 · function

```
detail::lexer::lexer(InputAdapterType && adapter,bool ignore_comments_=false)
```

AST · строки 123–127

```
124 Инициализирует — : ia(std::move(adapter)) , ignore_comments(ignore_comments_) , decimal_point_char(static_cast<char_int_type>(get_decimal_point()))
127 Пустое тело функции.
```

<a id="sym-619865"></a>

## detail::lexer::lexer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 130 · prototype

```
detail::lexer::lexer(const lexer &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-619866"></a>

## detail::lexer::lexer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 131 · prototype

```
detail::lexer::lexer(lexer &&)
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619867"></a>

## detail::lexer::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 132 · prototype

```
lexer & detail::lexer::operator =(lexer &)
```

Явное объявление · строки 132–132

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-619868"></a>

## detail::lexer::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 133 · prototype

```
lexer & detail::lexer::operator =(lexer &&)
```

Явное объявление · строки 133–133

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619869"></a>

## detail::lexer::~lexer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 134 · prototype

```
detail::lexer::~lexer()
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619870"></a>

## detail::lexer::get_decimal_point

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 143 · function

```
JSON_HEDLEY_PURE char detail::lexer::get_decimal_point()
```

AST · строки 143–148

```
145 Объявляет — const auto* loc = localeconv();
146 Вызывает JSON_ASSERT(loc != nullptr)
147 Возвращает (loc->decimal_point == nullptr) ? '.' : *(loc->decimal_point)
```

<a id="sym-619871"></a>

## detail::lexer::get_codepoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 169 · function

```
int detail::lexer::get_codepoint()
```

AST · строки 169–200

```
172 Вызывает JSON_ASSERT(current == 'u')
173 Объявляет — int codepoint = 0;
175 Объявляет — const auto factors = { 12u, 8u, 4u, 0u };
176 Перебор — for (const auto factor : factors)
178   Вызывает get()
180   Если (current >= '0' && current <= '9')
182     Обновляет codepoint операцией += с static_cast<int>((static_cast<unsigned int>(current) - 0x30u) << factor)
184   Иначе
184     Если (current >= 'A' && current <= 'F')
186       Обновляет codepoint операцией += с static_cast<int>((static_cast<unsigned int>(current) - 0x37u) << factor)
188     Иначе
188       Если (current >= 'a' && current <= 'f')
190         Обновляет codepoint операцией += с static_cast<int>((static_cast<unsigned int>(current) - 0x57u) << factor)
192       Иначе
194         Возвращает -1
198 Вызывает JSON_ASSERT(0x0000 <= codepoint && codepoint <= 0xFFFF)
199 Возвращает codepoint
```

<a id="sym-619872"></a>

## detail::lexer::next_byte_in_range

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 217 · function

```
bool detail::lexer::next_byte_in_range(std::initializer_list<char_int_type> ranges)
```

AST · строки 217–237

```
219 Вызывает JSON_ASSERT(ranges.size() == 2 || ranges.size() == 4 || ranges.size() == 6)
220 Вызывает add(current)
222 Цикл — for (auto range = ranges.begin(); range != ranges.end(); ++range)
224   Вызывает get()
225   Если (JSON_HEDLEY_LIKELY(*range <= current && current <= *(++range)))
227     Вызывает add(current)
229   Иначе
231     Записывает в error_message значение "invalid string: ill-formed UTF-8 byte"
232     Возвращает false
236 Возвращает true
```

<a id="sym-619873"></a>

## detail::lexer::scan_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 254 · function

```
token_type detail::lexer::scan_string()
```

AST · строки 254–838

```
257 Вызывает reset()
260 Вызывает JSON_ASSERT(current == '\"')
262 Цикл с условием — while (true)
265   Выбор ветви — switch (get())
268     Ветка std::char_traits<char_type>::eof()
270       Записывает в error_message значение "invalid string: missing closing quote"
271       Возвращает token_type::parse_error
275     Ветка '\"'
277       Возвращает token_type::value_string
281     Ветка '\\'
283       Выбор ветви — switch (get())
286         Ветка '\"'
287           Вызывает add('\"')
288           Выходит из ближайшего цикла или switch — break;
290         Ветка '\\'
291           Вызывает add('\\')
292           Выходит из ближайшего цикла или switch — break;
294         Ветка '/'
295           Вызывает add('/')
296           Выходит из ближайшего цикла или switch — break;
298         Ветка 'b'
299           Вызывает add('\b')
300           Выходит из ближайшего цикла или switch — break;
302         Ветка 'f'
303           Вызывает add('\f')
304           Выходит из ближайшего цикла или switch — break;
306         Ветка 'n'
307           Вызывает add('\n')
308           Выходит из ближайшего цикла или switch — break;
310         Ветка 'r'
311           Вызывает add('\r')
312           Выходит из ближайшего цикла или switch — break;
314         Ветка 't'
315           Вызывает add('\t')
316           Выходит из ближайшего цикла или switch — break;
319         Ветка 'u'
321           Объявляет — const int codepoint1 = get_codepoint();
322           Объявляет — int codepoint = codepoint1;
324           Если (JSON_HEDLEY_UNLIKELY(codepoint1 == -1))
326             Записывает в error_message значение "invalid string: '\\u' must be followed by 4 hex digits"
327             Возвращает token_type::parse_error
331           Если (0xD800 <= codepoint1 && codepoint1 <= 0xDBFF)
334             Если (JSON_HEDLEY_LIKELY(get() == '\\' && get() == 'u'))
336               Объявляет — const int codepoint2 = get_codepoint();
338               Если (JSON_HEDLEY_UNLIKELY(codepoint2 == -1))
340                 Записывает в error_message значение "invalid string: '\\u' must be followed by 4 hex digits"
341                 Возвращает token_type::parse_error
345               Если (JSON_HEDLEY_LIKELY(0xDC00 <= codepoint2 && codepoint2 <= 0xDFFF))
348                 Записывает в codepoint значение static_cast<int>( // high surrogate occupies the most significant 22 bits (static_cast<unsigned int>(codepoint1) << 10u) // low surrogate occupies the least significant 15 bits + static_cast<unsigned int>(codepoint2) // there is still the 0xD800, 0xDC00 and 0x10000 noise // in the result, so we have to subtract with: // (0xD800 << 10) + DC00 - 0x10000 = 0x35FDC00 - 0x35FDC00u)
358               Иначе
360                 Записывает в error_message значение "invalid string: surrogate U+D800..U+DBFF must be followed by U+DC00..U+DFFF"
361                 Возвращает token_type::parse_error
364             Иначе
366               Записывает в error_message значение "invalid string: surrogate U+D800..U+DBFF must be followed by U+DC00..U+DFFF"
367               Возвращает token_type::parse_error
370           Иначе
372             Если (JSON_HEDLEY_UNLIKELY(0xDC00 <= codepoint1 && codepoint1 <= 0xDFFF))
374               Записывает в error_message значение "invalid string: surrogate U+DC00..U+DFFF must follow U+D800..U+DBFF"
375               Возвращает token_type::parse_error
380           Вызывает JSON_ASSERT(0x00 <= codepoint && codepoint <= 0x10FFFF)
383           Если (codepoint < 0x80)
386             Вызывает add(static_cast<char_int_type>(codepoint))
388           Иначе
388             Если (codepoint <= 0x7FF)
391               Вызывает add(static_cast<char_int_type>(0xC0u | (static_cast<unsigned int>(codepoint) >> 6u)))
392               Вызывает add(static_cast<char_int_type>(0x80u | (static_cast<unsigned int>(codepoint) & 0x3Fu)))
394             Иначе
394               Если (codepoint <= 0xFFFF)
397                 Вызывает add(static_cast<char_int_type>(0xE0u | (static_cast<unsigned int>(codepoint) >> 12u)))
398                 Вызывает add(static_cast<char_int_type>(0x80u | ((static_cast<unsigned int>(codepoint) >> 6u) & 0x3Fu)))
399                 Вызывает add(static_cast<char_int_type>(0x80u | (static_cast<unsigned int>(codepoint) & 0x3Fu)))
401               Иначе
404                 Вызывает add(static_cast<char_int_type>(0xF0u | (static_cast<unsigned int>(codepoint) >> 18u)))
405                 Вызывает add(static_cast<char_int_type>(0x80u | ((static_cast<unsigned int>(codepoint) >> 12u) & 0x3Fu)))
406                 Вызывает add(static_cast<char_int_type>(0x80u | ((static_cast<unsigned int>(codepoint) >> 6u) & 0x3Fu)))
407                 Вызывает add(static_cast<char_int_type>(0x80u | (static_cast<unsigned int>(codepoint) & 0x3Fu)))
410           Выходит из ближайшего цикла или switch — break;
414         Ветка default
415           Записывает в error_message значение "invalid string: forbidden character after backslash"
416           Возвращает token_type::parse_error
419       Выходит из ближайшего цикла или switch — break;
423     Ветка 0x00
425       Записывает в error_message значение "invalid string: control character U+0000 (NUL) must be escaped to \\u0000"
426       Возвращает token_type::parse_error
429     Ветка 0x01
431       Записывает в error_message значение "invalid string: control character U+0001 (SOH) must be escaped to \\u0001"
432       Возвращает token_type::parse_error
435     Ветка 0x02
437       Записывает в error_message значение "invalid string: control character U+0002 (STX) must be escaped to \\u0002"
438       Возвращает token_type::parse_error
441     Ветка 0x03
443       Записывает в error_message значение "invalid string: control character U+0003 (ETX) must be escaped to \\u0003"
444       Возвращает token_type::parse_error
447     Ветка 0x04
449       Записывает в error_message значение "invalid string: control character U+0004 (EOT) must be escaped to \\u0004"
450       Возвращает token_type::parse_error
453     Ветка 0x05
455       Записывает в error_message значение "invalid string: control character U+0005 (ENQ) must be escaped to \\u0005"
456       Возвращает token_type::parse_error
459     Ветка 0x06
461       Записывает в error_message значение "invalid string: control character U+0006 (ACK) must be escaped to \\u0006"
462       Возвращает token_type::parse_error
465     Ветка 0x07
467       Записывает в error_message значение "invalid string: control character U+0007 (BEL) must be escaped to \\u0007"
468       Возвращает token_type::parse_error
471     Ветка 0x08
473       Записывает в error_message значение "invalid string: control character U+0008 (BS) must be escaped to \\u0008 or \\b"
474       Возвращает token_type::parse_error
477     Ветка 0x09
479       Записывает в error_message значение "invalid string: control character U+0009 (HT) must be escaped to \\u0009 or \\t"
480       Возвращает token_type::parse_error
483     Ветка 0x0A
485       Записывает в error_message значение "invalid string: control character U+000A (LF) must be escaped to \\u000A or \\n"
486       Возвращает token_type::parse_error
489     Ветка 0x0B
491       Записывает в error_message значение "invalid string: control character U+000B (VT) must be escaped to \\u000B"
492       Возвращает token_type::parse_error
495     Ветка 0x0C
497       Записывает в error_message значение "invalid string: control character U+000C (FF) must be escaped to \\u000C or \\f"
498       Возвращает token_type::parse_error
501     Ветка 0x0D
503       Записывает в error_message значение "invalid string: control character U+000D (CR) must be escaped to \\u000D or \\r"
504       Возвращает token_type::parse_error
507     Ветка 0x0E
509       Записывает в error_message значение "invalid string: control character U+000E (SO) must be escaped to \\u000E"
510       Возвращает token_type::parse_error
513     Ветка 0x0F
515       Записывает в error_message значение "invalid string: control character U+000F (SI) must be escaped to \\u000F"
516       Возвращает token_type::parse_error
519     Ветка 0x10
521       Записывает в error_message значение "invalid string: control character U+0010 (DLE) must be escaped to \\u0010"
522       Возвращает token_type::parse_error
525     Ветка 0x11
527       Записывает в error_message значение "invalid string: control character U+0011 (DC1) must be escaped to \\u0011"
528       Возвращает token_type::parse_error
531     Ветка 0x12
533       Записывает в error_message значение "invalid string: control character U+0012 (DC2) must be escaped to \\u0012"
534       Возвращает token_type::parse_error
537     Ветка 0x13
539       Записывает в error_message значение "invalid string: control character U+0013 (DC3) must be escaped to \\u0013"
540       Возвращает token_type::parse_error
543     Ветка 0x14
545       Записывает в error_message значение "invalid string: control character U+0014 (DC4) must be escaped to \\u0014"
546       Возвращает token_type::parse_error
549     Ветка 0x15
551       Записывает в error_message значение "invalid string: control character U+0015 (NAK) must be escaped to \\u0015"
552       Возвращает token_type::parse_error
555     Ветка 0x16
557       Записывает в error_message значение "invalid string: control character U+0016 (SYN) must be escaped to \\u0016"
558       Возвращает token_type::parse_error
561     Ветка 0x17
563       Записывает в error_message значение "invalid string: control character U+0017 (ETB) must be escaped to \\u0017"
564       Возвращает token_type::parse_error
567     Ветка 0x18
569       Записывает в error_message значение "invalid string: control character U+0018 (CAN) must be escaped to \\u0018"
570       Возвращает token_type::parse_error
573     Ветка 0x19
575       Записывает в error_message значение "invalid string: control character U+0019 (EM) must be escaped to \\u0019"
576       Возвращает token_type::parse_error
579     Ветка 0x1A
581       Записывает в error_message значение "invalid string: control character U+001A (SUB) must be escaped to \\u001A"
582       Возвращает token_type::parse_error
585     Ветка 0x1B
587       Записывает в error_message значение "invalid string: control character U+001B (ESC) must be escaped to \\u001B"
588       Возвращает token_type::parse_error
591     Ветка 0x1C
593       Записывает в error_message значение "invalid string: control character U+001C (FS) must be escaped to \\u001C"
594       Возвращает token_type::parse_error
597     Ветка 0x1D
599       Записывает в error_message значение "invalid string: control character U+001D (GS) must be escaped to \\u001D"
600       Возвращает token_type::parse_error
603     Ветка 0x1E
605       Записывает в error_message значение "invalid string: control character U+001E (RS) must be escaped to \\u001E"
606       Возвращает token_type::parse_error
609     Ветка 0x1F
611       Записывает в error_message значение "invalid string: control character U+001F (US) must be escaped to \\u001F"
612       Возвращает token_type::parse_error
616     Ветка 0x20
617     Ветка 0x21
618     Ветка 0x23
619     Ветка 0x24
620     Ветка 0x25
621     Ветка 0x26
622     Ветка 0x27
623     Ветка 0x28
624     Ветка 0x29
625     Ветка 0x2A
626     Ветка 0x2B
627     Ветка 0x2C
628     Ветка 0x2D
629     Ветка 0x2E
630     Ветка 0x2F
631     Ветка 0x30
632     Ветка 0x31
633     Ветка 0x32
634     Ветка 0x33
635     Ветка 0x34
636     Ветка 0x35
637     Ветка 0x36
638     Ветка 0x37
639     Ветка 0x38
640     Ветка 0x39
641     Ветка 0x3A
642     Ветка 0x3B
643     Ветка 0x3C
644     Ветка 0x3D
645     Ветка 0x3E
646     Ветка 0x3F
647     Ветка 0x40
648     Ветка 0x41
649     Ветка 0x42
650     Ветка 0x43
651     Ветка 0x44
652     Ветка 0x45
653     Ветка 0x46
654     Ветка 0x47
655     Ветка 0x48
656     Ветка 0x49
657     Ветка 0x4A
658     Ветка 0x4B
659     Ветка 0x4C
660     Ветка 0x4D
661     Ветка 0x4E
662     Ветка 0x4F
663     Ветка 0x50
664     Ветка 0x51
665     Ветка 0x52
666     Ветка 0x53
667     Ветка 0x54
668     Ветка 0x55
669     Ветка 0x56
670     Ветка 0x57
671     Ветка 0x58
672     Ветка 0x59
673     Ветка 0x5A
674     Ветка 0x5B
675     Ветка 0x5D
676     Ветка 0x5E
677     Ветка 0x5F
678     Ветка 0x60
679     Ветка 0x61
680     Ветка 0x62
681     Ветка 0x63
682     Ветка 0x64
683     Ветка 0x65
684     Ветка 0x66
685     Ветка 0x67
686     Ветка 0x68
687     Ветка 0x69
688     Ветка 0x6A
689     Ветка 0x6B
690     Ветка 0x6C
691     Ветка 0x6D
692     Ветка 0x6E
693     Ветка 0x6F
694     Ветка 0x70
695     Ветка 0x71
696     Ветка 0x72
697     Ветка 0x73
698     Ветка 0x74
699     Ветка 0x75
700     Ветка 0x76
701     Ветка 0x77
702     Ветка 0x78
703     Ветка 0x79
704     Ветка 0x7A
705     Ветка 0x7B
706     Ветка 0x7C
707     Ветка 0x7D
708     Ветка 0x7E
709     Ветка 0x7F
711       Вызывает add(current)
712       Выходит из ближайшего цикла или switch — break;
716     Ветка 0xC2
717     Ветка 0xC3
718     Ветка 0xC4
719     Ветка 0xC5
720     Ветка 0xC6
721     Ветка 0xC7
722     Ветка 0xC8
723     Ветка 0xC9
724     Ветка 0xCA
725     Ветка 0xCB
726     Ветка 0xCC
727     Ветка 0xCD
728     Ветка 0xCE
729     Ветка 0xCF
730     Ветка 0xD0
731     Ветка 0xD1
732     Ветка 0xD2
733     Ветка 0xD3
734     Ветка 0xD4
735     Ветка 0xD5
736     Ветка 0xD6
737     Ветка 0xD7
738     Ветка 0xD8
739     Ветка 0xD9
740     Ветка 0xDA
741     Ветка 0xDB
742     Ветка 0xDC
743     Ветка 0xDD
744     Ветка 0xDE
745     Ветка 0xDF
747       Если (JSON_HEDLEY_UNLIKELY(!next_byte_in_range({0x80, 0xBF})))
749         Возвращает token_type::parse_error
751       Выходит из ближайшего цикла или switch — break;
755     Ветка 0xE0
757       Если (JSON_HEDLEY_UNLIKELY(!(next_byte_in_range({0xA0, 0xBF, 0x80, 0xBF}))))
759         Возвращает token_type::parse_error
761       Выходит из ближайшего цикла или switch — break;
766     Ветка 0xE1
767     Ветка 0xE2
768     Ветка 0xE3
769     Ветка 0xE4
770     Ветка 0xE5
771     Ветка 0xE6
772     Ветка 0xE7
773     Ветка 0xE8
774     Ветка 0xE9
775     Ветка 0xEA
776     Ветка 0xEB
777     Ветка 0xEC
778     Ветка 0xEE
779     Ветка 0xEF
781       Если (JSON_HEDLEY_UNLIKELY(!(next_byte_in_range({0x80, 0xBF, 0x80, 0xBF}))))
783         Возвращает token_type::parse_error
785       Выходит из ближайшего цикла или switch — break;
789     Ветка 0xED
791       Если (JSON_HEDLEY_UNLIKELY(!(next_byte_in_range({0x80, 0x9F, 0x80, 0xBF}))))
793         Возвращает token_type::parse_error
795       Выходит из ближайшего цикла или switch — break;
799     Ветка 0xF0
801       Если (JSON_HEDLEY_UNLIKELY(!(next_byte_in_range({0x90, 0xBF, 0x80, 0xBF, 0x80, 0xBF}))))
803         Возвращает token_type::parse_error
805       Выходит из ближайшего цикла или switch — break;
809     Ветка 0xF1
810     Ветка 0xF2
811     Ветка 0xF3
813       Если (JSON_HEDLEY_UNLIKELY(!(next_byte_in_range({0x80, 0xBF, 0x80, 0xBF, 0x80, 0xBF}))))
815         Возвращает token_type::parse_error
817       Выходит из ближайшего цикла или switch — break;
821     Ветка 0xF4
823       Если (JSON_HEDLEY_UNLIKELY(!(next_byte_in_range({0x80, 0x8F, 0x80, 0xBF, 0x80, 0xBF}))))
825         Возвращает token_type::parse_error
827       Выходит из ближайшего цикла или switch — break;
831     Ветка default
833       Записывает в error_message значение "invalid string: ill-formed UTF-8 byte"
834       Возвращает token_type::parse_error
```

<a id="sym-619874"></a>

## detail::lexer::scan_comment

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 844 · function

```
bool detail::lexer::scan_comment()
```

AST · строки 844–909

```
846 Выбор ветви — switch (get())
849   Ветка '/'
851     Цикл с условием — while (true)
853       Выбор ветви — switch (get())
855         Ветка '\n'
856         Ветка '\r'
857         Ветка std::char_traits<char_type>::eof()
858         Ветка '\0'
859           Возвращает true
861         Ветка default
862           Выходит из ближайшего цикла или switch — break;
868   Ветка '*'
870     Цикл с условием — while (true)
872       Выбор ветви — switch (get())
874         Ветка std::char_traits<char_type>::eof()
875         Ветка '\0'
877           Записывает в error_message значение "invalid comment; missing closing '*/'"
878           Возвращает false
881         Ветка '*'
883           Выбор ветви — switch (get())
885             Ветка '/'
886               Возвращает true
888             Ветка default
890               Вызывает unget()
891               Переходит к следующей итерации — continue;
896         Ветка default
897           Переходит к следующей итерации — continue;
903   Ветка default
905     Записывает в error_message значение "invalid comment; expecting '/' or '*' after '/'"
906     Возвращает false
```

<a id="sym-619875"></a>

## detail::lexer::strtof

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 912 · function

```
JSON_HEDLEY_NON_NULL (2)void detail::lexer::strtof(float & f,const char * str,char ** endptr)
```

AST · строки 912–915

```
914 Записывает в f значение std::strtof(str, endptr)
```

<a id="sym-619876"></a>

## detail::lexer::strtof

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 918 · function

```
JSON_HEDLEY_NON_NULL (2)void detail::lexer::strtof(double & f,const char * str,char ** endptr)
```

AST · строки 918–921

```
920 Записывает в f значение std::strtod(str, endptr)
```

<a id="sym-619877"></a>

## detail::lexer::strtof

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 924 · function

```
JSON_HEDLEY_NON_NULL (2)void detail::lexer::strtof(long double & f,const char * str,char ** endptr)
```

AST · строки 924–927

```
926 Записывает в f значение std::strtold(str, endptr)
```

<a id="sym-619878"></a>

## detail::lexer::scan_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 969 · function

```
token_type detail::lexer::scan_number()
```

AST · строки 969–1292

```
972 Вызывает reset()
976 Объявляет — token_type number_type = token_type::value_unsigned;
979 Выбор ветви — switch (current)
981   Ветка '-'
983     Вызывает add(current)
984     Переходит к метке — goto scan_number_minus;
987   Ветка '0'
989     Вызывает add(current)
990     Переходит к метке — goto scan_number_zero;
993   Ветка '1'
994   Ветка '2'
995   Ветка '3'
996   Ветка '4'
997   Ветка '5'
998   Ветка '6'
999   Ветка '7'
1000   Ветка '8'
1001   Ветка '9'
1003     Вызывает add(current)
1004     Переходит к метке — goto scan_number_any1;
1008   Ветка default
1009     Вызывает JSON_ASSERT(false)
1012 Операция — scan_number_minus: // state: we just parsed a leading minus sign number_type = token_type::value_integer;
1015 Выбор ветви — switch (get())
1017   Ветка '0'
1019     Вызывает add(current)
1020     Переходит к метке — goto scan_number_zero;
1023   Ветка '1'
1024   Ветка '2'
1025   Ветка '3'
1026   Ветка '4'
1027   Ветка '5'
1028   Ветка '6'
1029   Ветка '7'
1030   Ветка '8'
1031   Ветка '9'
1033     Вызывает add(current)
1034     Переходит к метке — goto scan_number_any1;
1037   Ветка default
1039     Записывает в error_message значение "invalid number; expected digit after '-'"
1040     Возвращает token_type::parse_error
1044 Операция — scan_number_zero: // state: we just parse a zero (maybe with a leading minus sign) switch (get()) { case '.': { add(decimal_point_char); goto scan_number_decimal1; } case 'e': case 'E': { add(current); goto scan_number_exponent; } default: goto scan_number_done; }
1065 Операция — scan_number_any1: // state: we just parsed a number 0-9 (maybe with a leading minus sign) switch (get()) { case '0': case '1': case '2': case '3': case '4': case '5': case '6': case '7': case '8': case '9': { add(current); goto scan_number_any1; } case '.': { add(decimal_point_char); goto scan_number_decimal1; } case 'e': case 'E': { add(current); goto scan_number_exponent; } default: goto scan_number_done; }
1101 Операция — scan_number_decimal1: // state: we just parsed a decimal point number_type = token_type::value_float;
1104 Выбор ветви — switch (get())
1106   Ветка '0'
1107   Ветка '1'
1108   Ветка '2'
1109   Ветка '3'
1110   Ветка '4'
1111   Ветка '5'
1112   Ветка '6'
1113   Ветка '7'
1114   Ветка '8'
1115   Ветка '9'
1117     Вызывает add(current)
1118     Переходит к метке — goto scan_number_decimal2;
1121   Ветка default
1123     Записывает в error_message значение "invalid number; expected digit after '.'"
1124     Возвращает token_type::parse_error
1128 Операция — scan_number_decimal2: // we just parsed at least one number after a decimal point switch (get()) { case '0': case '1': case '2': case '3': case '4': case '5': case '6': case '7': case '8': case '9': { add(current); goto scan_number_decimal2; } case 'e': case 'E': { add(current); goto scan_number_exponent; } default: goto scan_number_done; }
1158 Операция — scan_number_exponent: // we just parsed an exponent number_type = token_type::value_float;
1161 Выбор ветви — switch (get())
1163   Ветка '+'
1164   Ветка '-'
1166     Вызывает add(current)
1167     Переходит к метке — goto scan_number_sign;
1170   Ветка '0'
1171   Ветка '1'
1172   Ветка '2'
1173   Ветка '3'
1174   Ветка '4'
1175   Ветка '5'
1176   Ветка '6'
1177   Ветка '7'
1178   Ветка '8'
1179   Ветка '9'
1181     Вызывает add(current)
1182     Переходит к метке — goto scan_number_any2;
1185   Ветка default
1187     Записывает в error_message значение "invalid number; expected '+', '-', or digit after exponent"
1189     Возвращает token_type::parse_error
1193 Операция — scan_number_sign: // we just parsed an exponent sign switch (get()) { case '0': case '1': case '2': case '3': case '4': case '5': case '6': case '7': case '8': case '9': { add(current); goto scan_number_any2; } default: { error_message = "invalid number; expected digit after exponent sign"; return token_type::parse_error; } }
1219 Операция — scan_number_any2: // we just parsed a number after the exponent or exponent sign switch (get()) { case '0': case '1': case '2': case '3': case '4': case '5': case '6': case '7': case '8': case '9': { add(current); goto scan_number_any2; } default: goto scan_number_done; }
1242 Операция — scan_number_done: // unget the character after the number (we only read it to know that // we are done scanning a number) unget();
1247 Объявляет — char* endptr = nullptr;
1248 Записывает в errno значение 0
1251 Если (number_type == token_type::value_unsigned)
1253   Объявляет — const auto x = std::strtoull(token_buffer.data(), &endptr, 10);
1256   Вызывает JSON_ASSERT(endptr == token_buffer.data() + token_buffer.size())
1258   Если (errno == 0)
1260     Записывает в value_unsigned значение static_cast<number_unsigned_t>(x)
1261     Если (value_unsigned == x)
1263       Возвращает token_type::value_unsigned
1267 Иначе
1267   Если (number_type == token_type::value_integer)
1269     Объявляет — const auto x = std::strtoll(token_buffer.data(), &endptr, 10);
1272     Вызывает JSON_ASSERT(endptr == token_buffer.data() + token_buffer.size())
1274     Если (errno == 0)
1276       Записывает в value_integer значение static_cast<number_integer_t>(x)
1277       Если (value_integer == x)
1279         Возвращает token_type::value_integer
1286 Вызывает strtof(value_float, token_buffer.data(), &endptr)
1289 Вызывает JSON_ASSERT(endptr == token_buffer.data() + token_buffer.size())
1291 Возвращает token_type::value_float
```

<a id="sym-619879"></a>

## detail::lexer::scan_literal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1300 · function

```
detail::lexer::scan_literal(const char_type * literal_text,const std::size_t length,token_type return_type)
```

AST · строки 1300–1313

```
1303 Вызывает JSON_ASSERT(std::char_traits<char_type>::to_char_type(current) == literal_text[0])
1304 Цикл — for (std::size_t i = 1; i < length; ++i)
1306   Если (JSON_HEDLEY_UNLIKELY(std::char_traits<char_type>::to_char_type(get()) != literal_text[i]))
1308     Записывает в error_message значение "invalid literal"
1309     Возвращает token_type::parse_error
1312 Возвращает return_type
```

<a id="sym-619880"></a>

## detail::lexer::reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1320 · function

```
void detail::lexer::reset()
```

AST · строки 1320–1325

```
1322 Вызывает token_buffer.clear()
1323 Вызывает token_string.clear()
1324 Вызывает token_string.push_back(std::char_traits<char_type>::to_char_type(current))
```

<a id="sym-619881"></a>

## detail::lexer::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1337 · function

```
char_int_type detail::lexer::get()
```

AST · строки 1337–1364

```
1339 Операция — ++position.chars_read_total
1340 Операция — ++position.chars_read_current_line
1342 Если (next_unget)
1345   Записывает в next_unget значение false
1347 Иначе
1349   Записывает в current значение ia.get_character()
1352 Если (JSON_HEDLEY_LIKELY(current != std::char_traits<char_type>::eof()))
1354   Вызывает token_string.push_back(std::char_traits<char_type>::to_char_type(current))
1357 Если (current == '\n')
1359   Операция — ++position.lines_read
1360   Записывает в position.chars_read_current_line значение 0
1363 Возвращает current
```

<a id="sym-619882"></a>

## detail::lexer::unget

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1374 · function

```
void detail::lexer::unget()
```

AST · строки 1374–1398

```
1376 Записывает в next_unget значение true
1378 Операция — --position.chars_read_total
1381 Если (position.chars_read_current_line == 0)
1383   Если (position.lines_read > 0)
1385     Операция — --position.lines_read
1388 Иначе
1390   Операция — --position.chars_read_current_line
1393 Если (JSON_HEDLEY_LIKELY(current != std::char_traits<char_type>::eof()))
1395   Вызывает JSON_ASSERT(!token_string.empty())
1396   Вызывает token_string.pop_back()
```

<a id="sym-619883"></a>

## detail::lexer::add

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1401 · function

```
void detail::lexer::add(char_int_type c)
```

AST · строки 1401–1404

```
1403 Вызывает token_buffer.push_back(static_cast<typename string_t::value_type>(c))
```

<a id="sym-619884"></a>

## detail::lexer::get_number_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1412 · function

```
number_integer_t detail::lexer::get_number_integer() const
```

AST · строки 1412–1415

```
1414 Возвращает value_integer
```

<a id="sym-619885"></a>

## detail::lexer::get_number_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1418 · function

```
number_unsigned_t detail::lexer::get_number_unsigned() const
```

AST · строки 1418–1421

```
1420 Возвращает value_unsigned
```

<a id="sym-619886"></a>

## detail::lexer::get_number_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1424 · function

```
number_float_t detail::lexer::get_number_float() const
```

AST · строки 1424–1427

```
1426 Возвращает value_float
```

<a id="sym-619887"></a>

## detail::lexer::get_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1430 · function

```
string_t & detail::lexer::get_string()
```

Границы Ctags · строки 1430–1433

```
1432 Возвращает token_buffer
```

<a id="sym-619888"></a>

## detail::lexer::get_position

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1440 · function

```
position_t detail::lexer::get_position() const
```

AST · строки 1440–1443

```
1442 Возвращает position
```

<a id="sym-619889"></a>

## detail::lexer::get_token_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1448 · function

```
std::string detail::lexer::get_token_string() const
```

AST · строки 1448–1469

```
1451 Объявляет — std::string result;
1452 Перебор — for (const auto c : token_string)
1454   Если (static_cast<unsigned char>(c) <= '\x1F')
1457     Объявляет — std::array<char, 9> cs{{}};
1458     Вызывает static_cast<void>((std::snprintf)(cs.data(), cs.size(), "<U+%.4X>", static_cast<unsigned char>(c)))
1459     Обновляет result операцией += с cs.data()
1461   Иначе
1464     Вызывает result.push_back(static_cast<std::string::value_type>(c))
1468 Возвращает result
```

<a id="sym-619890"></a>

## detail::lexer::get_error_message

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1473 · function

```
JSON_HEDLEY_RETURNS_NON_NULL const char * detail::lexer::get_error_message() const
```

AST · строки 1473–1476

```
1475 Возвращает error_message
```

<a id="sym-619891"></a>

## detail::lexer::skip_bom

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1486 · function

```
bool detail::lexer::skip_bom()
```

AST · строки 1486–1498

```
1488 Если (get() == 0xEF)
1491   Возвращает get() == 0xBB && get() == 0xBF
1496 Вызывает unget()
1497 Возвращает true
```

<a id="sym-619892"></a>

## detail::lexer::skip_whitespace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1500 · function

```
void detail::lexer::skip_whitespace()
```

AST · строки 1500–1507

```
1502 Тело цикла — do
1504   Вызывает get()
1502 Условие продолжения — (current == ' ' || current == '\t' || current == '\n' || current == '\r')
```

<a id="sym-619893"></a>

## detail::lexer::scan

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/lexer.hpp, строка 1509 · function

```
token_type detail::lexer::scan()
```

AST · строки 1509–1595

```
1512 Если (position.chars_read_total == 0 && !skip_bom())
1514   Записывает в error_message значение "invalid BOM; must be 0xEF 0xBB 0xBF if given"
1515   Возвращает token_type::parse_error
1519 Вызывает skip_whitespace()
1522 Цикл с условием — while (ignore_comments && current == '/')
1524   Если (!scan_comment())
1526     Возвращает token_type::parse_error
1530   Вызывает skip_whitespace()
1533 Выбор ветви — switch (current)
1536   Ветка '['
1537     Возвращает token_type::begin_array
1538   Ветка ']'
1539     Возвращает token_type::end_array
1540   Ветка '{'
1541     Возвращает token_type::begin_object
1542   Ветка '}'
1543     Возвращает token_type::end_object
1544   Ветка ':'
1545     Возвращает token_type::name_separator
1546   Ветка ','
1547     Возвращает token_type::value_separator
1550   Ветка 't'
1552     Объявляет — std::array<char_type, 4> true_literal = {{static_cast<char_type>('t'), static_cast<char_type>('r'), static_cast<char_type>('u'), static_cast<char_type>('e')}};
1553     Возвращает scan_literal(true_literal.data(), true_literal.size(), token_type::literal_true)
1555   Ветка 'f'
1557     Объявляет — std::array<char_type, 5> false_literal = {{static_cast<char_type>('f'), static_cast<char_type>('a'), static_cast<char_type>('l'), static_cast<char_type>('s'), static_cast<char_type>('e')}};
1558     Возвращает scan_literal(false_literal.data(), false_literal.size(), token_type::literal_false)
1560   Ветка 'n'
1562     Объявляет — std::array<char_type, 4> null_literal = {{static_cast<char_type>('n'), static_cast<char_type>('u'), static_cast<char_type>('l'), static_cast<char_type>('l')}};
1563     Возвращает scan_literal(null_literal.data(), null_literal.size(), token_type::literal_null)
1567   Ветка '\"'
1568     Возвращает scan_string()
1571   Ветка '-'
1572   Ветка '0'
1573   Ветка '1'
1574   Ветка '2'
1575   Ветка '3'
1576   Ветка '4'
1577   Ветка '5'
1578   Ветка '6'
1579   Ветка '7'
1580   Ветка '8'
1581   Ветка '9'
1582     Возвращает scan_number()
1586   Ветка '\0'
1587   Ветка std::char_traits<char_type>::eof()
1588     Возвращает token_type::end_of_input
1591   Ветка default
1592     Записывает в error_message значение "invalid literal"
1593     Возвращает token_type::parse_error
```

<a id="sym-619894"></a>

## detail::parser::parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/parser.hpp, строка 71 · function

```
detail::parser::parser(InputAdapterType && adapter,const parser_callback_t<BasicJsonType> cb=nullptr,const bool allow_exceptions_=true,const bool skip_comments=false)
```

AST · строки 71–81

```
75 Инициализирует — : callback(cb) , m_lexer(std::move(adapter), skip_comments) , allow_exceptions(allow_exceptions_)
80 Вызывает get_token()
```

<a id="sym-619895"></a>

## detail::parser::parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/parser.hpp, строка 93 · function

```
void detail::parser::parse(const bool strict,BasicJsonType & result)
```

AST · строки 93–145

```
95 Если (callback)
97   Объявляет — json_sax_dom_callback_parser<BasicJsonType> sdp(result, callback, allow_exceptions);
98   Вызывает sax_parse_internal(&sdp)
101   Если (strict && (get_token() != token_type::end_of_input))
103     Вызывает sdp.parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::end_of_input, "value"), nullptr))
110   Если (sdp.is_errored())
112     Записывает в result значение value_t::discarded
113     Завершает вызов без значения
118   Если (result.is_discarded())
120     Записывает в result значение nullptr
123 Иначе
125   Объявляет — json_sax_dom_parser<BasicJsonType> sdp(result, allow_exceptions);
126   Вызывает sax_parse_internal(&sdp)
129   Если (strict && (get_token() != token_type::end_of_input))
131     Вызывает sdp.parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::end_of_input, "value"), nullptr))
137   Если (sdp.is_errored())
139     Записывает в result значение value_t::discarded
140     Завершает вызов без значения
144 Вызывает result.assert_invariant()
```

<a id="sym-619896"></a>

## detail::parser::accept

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/parser.hpp, строка 153 · function

```
bool detail::parser::accept(const bool strict=true)
```

AST · строки 153–157

```
155 Объявляет — json_sax_acceptor<BasicJsonType> sax_acceptor;
156 Возвращает sax_parse(&sax_acceptor, strict)
```

<a id="sym-619897"></a>

## detail::parser::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/parser.hpp, строка 161 · function

```
JSON_HEDLEY_NON_NULL (2)bool detail::parser::sax_parse(SAX * sax,const bool strict=true)
```

AST · строки 161–175

```
163 Операция — (void)detail::is_sax_static_asserts<SAX, BasicJsonType> {}
164 Объявляет — const bool result = sax_parse_internal(sax);
167 Если (result && strict && (get_token() != token_type::end_of_input))
169   Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::end_of_input, "value"), nullptr))
174 Возвращает result
```

<a id="sym-619898"></a>

## detail::parser::sax_parse_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/parser.hpp, строка 180 · function

```
JSON_HEDLEY_NON_NULL (2)bool detail::parser::sax_parse_internal(SAX * sax)
```

AST · строки 180–458

```
184 Объявляет — std::vector<bool> states;
186 Объявляет — bool skip_to_state_evaluation = false;
188 Цикл с условием — while (true)
190   Если (!skip_to_state_evaluation)
193     Выбор ветви — switch (last_token)
195       Ветка token_type::begin_object
197         Если (JSON_HEDLEY_UNLIKELY(!sax->start_object(static_cast<std::size_t>(-1))))
199           Возвращает false
203         Если (get_token() == token_type::end_object)
205           Если (JSON_HEDLEY_UNLIKELY(!sax->end_object()))
207             Возвращает false
209           Выходит из ближайшего цикла или switch — break;
213         Если (JSON_HEDLEY_UNLIKELY(last_token != token_type::value_string))
215           Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::value_string, "object key"), nullptr))
219         Если (JSON_HEDLEY_UNLIKELY(!sax->key(m_lexer.get_string())))
221           Возвращает false
225         Если (JSON_HEDLEY_UNLIKELY(get_token() != token_type::name_separator))
227           Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::name_separator, "object separator"), nullptr))
233         Вызывает states.push_back(false)
236         Вызывает get_token()
237         Переходит к следующей итерации — continue;
240       Ветка token_type::begin_array
242         Если (JSON_HEDLEY_UNLIKELY(!sax->start_array(static_cast<std::size_t>(-1))))
244           Возвращает false
248         Если (get_token() == token_type::end_array)
250           Если (JSON_HEDLEY_UNLIKELY(!sax->end_array()))
252             Возвращает false
254           Выходит из ближайшего цикла или switch — break;
258         Вызывает states.push_back(true)
261         Переходит к следующей итерации — continue;
264       Ветка token_type::value_float
266         Объявляет — const auto res = m_lexer.get_number_float();
268         Если (JSON_HEDLEY_UNLIKELY(!std::isfinite(res)))
270           Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), out_of_range::create(406, concat("number overflow parsing '", m_lexer.get_token_string(), '\''), nullptr))
275         Если (JSON_HEDLEY_UNLIKELY(!sax->number_float(res, m_lexer.get_string())))
277           Возвращает false
280         Выходит из ближайшего цикла или switch — break;
283       Ветка token_type::literal_false
285         Если (JSON_HEDLEY_UNLIKELY(!sax->boolean(false)))
287           Возвращает false
289         Выходит из ближайшего цикла или switch — break;
292       Ветка token_type::literal_null
294         Если (JSON_HEDLEY_UNLIKELY(!sax->null()))
296           Возвращает false
298         Выходит из ближайшего цикла или switch — break;
301       Ветка token_type::literal_true
303         Если (JSON_HEDLEY_UNLIKELY(!sax->boolean(true)))
305           Возвращает false
307         Выходит из ближайшего цикла или switch — break;
310       Ветка token_type::value_integer
312         Если (JSON_HEDLEY_UNLIKELY(!sax->number_integer(m_lexer.get_number_integer())))
314           Возвращает false
316         Выходит из ближайшего цикла или switch — break;
319       Ветка token_type::value_string
321         Если (JSON_HEDLEY_UNLIKELY(!sax->string(m_lexer.get_string())))
323           Возвращает false
325         Выходит из ближайшего цикла или switch — break;
328       Ветка token_type::value_unsigned
330         Если (JSON_HEDLEY_UNLIKELY(!sax->number_unsigned(m_lexer.get_number_unsigned())))
332           Возвращает false
334         Выходит из ближайшего цикла или switch — break;
337       Ветка token_type::parse_error
340         Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::uninitialized, "value"), nullptr))
345       Ветка token_type::uninitialized
346       Ветка token_type::end_array
347       Ветка token_type::end_object
348       Ветка token_type::name_separator
349       Ветка token_type::value_separator
350       Ветка token_type::end_of_input
351       Ветка token_type::literal_or_value
352       Ветка default
354         Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::literal_or_value, "value"), nullptr))
360   Иначе
362     Записывает в skip_to_state_evaluation значение false
366   Если (states.empty())
369     Возвращает true
372   Если (states.back())
375     Если (get_token() == token_type::value_separator)
378       Вызывает get_token()
379       Переходит к следующей итерации — continue;
383     Если (JSON_HEDLEY_LIKELY(last_token == token_type::end_array))
385       Если (JSON_HEDLEY_UNLIKELY(!sax->end_array()))
387         Возвращает false
394       Вызывает JSON_ASSERT(!states.empty())
395       Вызывает states.pop_back()
396       Записывает в skip_to_state_evaluation значение true
397       Переходит к следующей итерации — continue;
400     Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::end_array, "array"), nullptr))
408   Если (get_token() == token_type::value_separator)
411     Если (JSON_HEDLEY_UNLIKELY(get_token() != token_type::value_string))
413       Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::value_string, "object key"), nullptr))
418     Если (JSON_HEDLEY_UNLIKELY(!sax->key(m_lexer.get_string())))
420       Возвращает false
424     Если (JSON_HEDLEY_UNLIKELY(get_token() != token_type::name_separator))
426       Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::name_separator, "object separator"), nullptr))
432     Вызывает get_token()
433     Переходит к следующей итерации — continue;
437   Если (JSON_HEDLEY_LIKELY(last_token == token_type::end_object))
439     Если (JSON_HEDLEY_UNLIKELY(!sax->end_object()))
441       Возвращает false
448     Вызывает JSON_ASSERT(!states.empty())
449     Вызывает states.pop_back()
450     Записывает в skip_to_state_evaluation значение true
451     Переходит к следующей итерации — continue;
454   Возвращает sax->parse_error(m_lexer.get_position(), m_lexer.get_token_string(), parse_error::create(101, m_lexer.get_position(), exception_message(token_type::end_object, "object"), nullptr))
```

<a id="sym-619899"></a>

## detail::parser::get_token

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/parser.hpp, строка 461 · function

```
token_type detail::parser::get_token()
```

AST · строки 461–464

```
463 Возвращает last_token = m_lexer.scan()
```

<a id="sym-619900"></a>

## detail::parser::exception_message

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/parser.hpp, строка 466 · function

```
std::string detail::parser::exception_message(const token_type expected,const std::string & context)
```

AST · строки 466–493

```
468 Объявляет — std::string error_msg = "syntax error ";
470 Если (!context.empty())
472   Обновляет error_msg операцией += с concat("while parsing ", context, ' ')
475 Обновляет error_msg операцией += с "- "
477 Если (last_token == token_type::parse_error)
479   Обновляет error_msg операцией += с concat(m_lexer.get_error_message(), "; last read: '", m_lexer.get_token_string(), '\'')
482 Иначе
484   Обновляет error_msg операцией += с concat("unexpected ", lexer_t::token_type_name(last_token))
487 Если (expected != token_type::uninitialized)
489   Обновляет error_msg операцией += с concat("; expected ", lexer_t::token_type_name(expected))
492 Возвращает error_msg
```

<a id="sym-619901"></a>

## detail::position_t::operator size_t

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/input/position_t.hpp, строка 30 · function

```
detail::position_t::operator size_t() const
```

Границы Ctags · строки 30–33

```
32 Возвращает chars_read_total
```

<a id="sym-619902"></a>

## detail::iter_impl::iter_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 89 · prototype

```
detail::iter_impl::iter_impl()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619903"></a>

## detail::iter_impl::~iter_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 90 · prototype

```
detail::iter_impl::~iter_impl()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619904"></a>

## detail::iter_impl::iter_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 91 · prototype

```
detail::iter_impl::iter_impl(iter_impl &&)
```

Явное объявление · строки 91–91

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619905"></a>

## detail::iter_impl::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 92 · prototype

```
iter_impl & detail::iter_impl::operator =(iter_impl &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619906"></a>

## detail::iter_impl::iter_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 100 · function

```
detail::iter_impl::iter_impl(pointer object)
```

AST с фрагментами · строки 100–132

```
100 Инициализирует — : m_object(object)
102 Вызывает JSON_ASSERT(m_object != nullptr)
104 Выбор ветви — switch (m_object->m_type)
106   Ветка value_t::object
108     Обновляет m_it.object_iterator операцией = typename с object_t::iterator()
109     Выходит из ближайшего цикла или switch — break;
112   Ветка value_t::array
114     Записывает в m_it.array_iterator значение typename array_t::iterator()
115     Выходит из ближайшего цикла или switch — break;
118   Ветка value_t::null
119   Ветка value_t::string
120   Ветка value_t::boolean
121   Ветка value_t::number_integer
122   Ветка value_t::number_unsigned
123   Ветка value_t::number_float
124   Ветка value_t::binary
125   Ветка value_t::discarded
126   Ветка default
128     Записывает в m_it.primitive_iterator значение primitive_iterator_t()
129     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619907"></a>

## detail::iter_impl::iter_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 150 · function

```
detail::iter_impl::iter_impl(const iter_impl<const BasicJsonType> & other)
```

AST · строки 150–152

```
151 Инициализирует — : m_object(other.m_object), m_it(other.m_it)
152 Пустое тело функции.
```

<a id="sym-619908"></a>

## detail::iter_impl::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 160 · function

```
iter_impl & detail::iter_impl::operator =(const iter_impl<const BasicJsonType> & other)
```

Границы Ctags · строки 160–168

```
162 Если (&other != this)
164   Записывает в m_object значение other.m_object
165   Записывает в m_it значение other.m_it
167 Возвращает *this
```

<a id="sym-619909"></a>

## detail::iter_impl::iter_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 175 · function

```
detail::iter_impl::iter_impl(const iter_impl<typename std::remove_const<BasicJsonType>::type> & other)
```

AST · строки 175–177

```
176 Инициализирует — : m_object(other.m_object), m_it(other.m_it)
177 Пустое тело функции.
```

<a id="sym-619910"></a>

## detail::iter_impl::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 185 · function

```
iter_impl & detail::iter_impl::operator =(const iter_impl<typename std::remove_const<BasicJsonType>::type> & other)
```

Границы Ctags · строки 185–190

```
187 Записывает в m_object значение other.m_object
188 Записывает в m_it значение other.m_it
189 Возвращает *this
```

<a id="sym-619911"></a>

## detail::iter_impl::set_end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 218 · prototype

```
m_it.primitive_iterator. detail::iter_impl::set_end()
```

Комментарий исходника

```
set to end so begin()==end() is true: null is empty
```

<a id="sym-619912"></a>

## detail::iter_impl::set_begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 231 · prototype

```
m_it.primitive_iterator. detail::iter_impl::set_begin()
```

Реализация для этой записи пока не установлена.

<a id="sym-619913"></a>

## detail::iter_impl::set_end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 241 · function

```
void detail::iter_impl::set_end()
```

AST · строки 241–273

```
243 Вызывает JSON_ASSERT(m_object != nullptr)
245 Выбор ветви — switch (m_object->m_type)
247   Ветка value_t::object
249     Записывает в m_it.object_iterator значение m_object->m_value.object->end()
250     Выходит из ближайшего цикла или switch — break;
253   Ветка value_t::array
255     Записывает в m_it.array_iterator значение m_object->m_value.array->end()
256     Выходит из ближайшего цикла или switch — break;
259   Ветка value_t::null
260   Ветка value_t::string
261   Ветка value_t::boolean
262   Ветка value_t::number_integer
263   Ветка value_t::number_unsigned
264   Ветка value_t::number_float
265   Ветка value_t::binary
266   Ветка value_t::discarded
267   Ветка default
269     Вызывает m_it.primitive_iterator.set_end()
270     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-619914"></a>

## detail::iter_impl::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 280 · function

```
reference detail::iter_impl::operator *() const
```

AST · строки 280–318

```
282 Вызывает JSON_ASSERT(m_object != nullptr)
284 Выбор ветви — switch (m_object->m_type)
286   Ветка value_t::object
288     Вызывает JSON_ASSERT(m_it.object_iterator != m_object->m_value.object->end())
289     Возвращает m_it.object_iterator->second
292   Ветка value_t::array
294     Вызывает JSON_ASSERT(m_it.array_iterator != m_object->m_value.array->end())
295     Возвращает *m_it.array_iterator
298   Ветка value_t::null
299     Вызывает JSON_THROW(invalid_iterator::create(214, "cannot get value", m_object))
301   Ветка value_t::string
302   Ветка value_t::boolean
303   Ветка value_t::number_integer
304   Ветка value_t::number_unsigned
305   Ветка value_t::number_float
306   Ветка value_t::binary
307   Ветка value_t::discarded
308   Ветка default
310     Если (JSON_HEDLEY_LIKELY(m_it.primitive_iterator.is_begin()))
312       Возвращает *m_object
315     Вызывает JSON_THROW(invalid_iterator::create(214, "cannot get value", m_object))
```

<a id="sym-619915"></a>

## detail::iter_impl::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 324 · function

```
pointer detail::iter_impl::operator ->() const
```

AST · строки 324–360

```
326 Вызывает JSON_ASSERT(m_object != nullptr)
328 Выбор ветви — switch (m_object->m_type)
330   Ветка value_t::object
332     Вызывает JSON_ASSERT(m_it.object_iterator != m_object->m_value.object->end())
333     Возвращает &(m_it.object_iterator->second)
336   Ветка value_t::array
338     Вызывает JSON_ASSERT(m_it.array_iterator != m_object->m_value.array->end())
339     Возвращает &*m_it.array_iterator
342   Ветка value_t::null
343   Ветка value_t::string
344   Ветка value_t::boolean
345   Ветка value_t::number_integer
346   Ветка value_t::number_unsigned
347   Ветка value_t::number_float
348   Ветка value_t::binary
349   Ветка value_t::discarded
350   Ветка default
352     Если (JSON_HEDLEY_LIKELY(m_it.primitive_iterator.is_begin()))
354       Возвращает m_object
357     Вызывает JSON_THROW(invalid_iterator::create(214, "cannot get value", m_object))
```

<a id="sym-619916"></a>

## detail::iter_impl::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 366 · function

```
iter_impl detail::iter_impl::operator ++(int)
```

AST · строки 366–371

```
368 Объявляет — auto result = *this;
369 Операция — ++(*this)
370 Возвращает result
```

<a id="sym-619917"></a>

## detail::iter_impl::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 377 · function

```
iter_impl & detail::iter_impl::operator ++()
```

Границы Ctags · строки 377–411

```
379 Вызывает JSON_ASSERT(m_object != nullptr)
381 Выбор ветви — switch (m_object->m_type)
383   Ветка value_t::object
385     Вызывает std::advance(m_it.object_iterator, 1)
386     Выходит из ближайшего цикла или switch — break;
389   Ветка value_t::array
391     Вызывает std::advance(m_it.array_iterator, 1)
392     Выходит из ближайшего цикла или switch — break;
395   Ветка value_t::null
396   Ветка value_t::string
397   Ветка value_t::boolean
398   Ветка value_t::number_integer
399   Ветка value_t::number_unsigned
400   Ветка value_t::number_float
401   Ветка value_t::binary
402   Ветка value_t::discarded
403   Ветка default
405     Операция — ++m_it.primitive_iterator
406     Выходит из ближайшего цикла или switch — break;
410 Возвращает *this
```

<a id="sym-619918"></a>

## detail::iter_impl::operator --

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 417 · function

```
iter_impl detail::iter_impl::operator --(int)
```

AST · строки 417–422

```
419 Объявляет — auto result = *this;
420 Операция — --(*this)
421 Возвращает result
```

<a id="sym-619919"></a>

## detail::iter_impl::operator --

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 428 · function

```
iter_impl & detail::iter_impl::operator --()
```

Границы Ctags · строки 428–462

```
430 Вызывает JSON_ASSERT(m_object != nullptr)
432 Выбор ветви — switch (m_object->m_type)
434   Ветка value_t::object
436     Вызывает std::advance(m_it.object_iterator, -1)
437     Выходит из ближайшего цикла или switch — break;
440   Ветка value_t::array
442     Вызывает std::advance(m_it.array_iterator, -1)
443     Выходит из ближайшего цикла или switch — break;
446   Ветка value_t::null
447   Ветка value_t::string
448   Ветка value_t::boolean
449   Ветка value_t::number_integer
450   Ветка value_t::number_unsigned
451   Ветка value_t::number_float
452   Ветка value_t::binary
453   Ветка value_t::discarded
454   Ветка default
456     Операция — --m_it.primitive_iterator
457     Выходит из ближайшего цикла или switch — break;
461 Возвращает *this
```

<a id="sym-619920"></a>

## detail::iter_impl::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 469 · function

```
bool detail::iter_impl::operator ==(const IterImpl & other) const
```

AST · строки 469–498

```
472 Если (JSON_HEDLEY_UNLIKELY(m_object != other.m_object))
474   Вызывает JSON_THROW(invalid_iterator::create(212, "cannot compare iterators of different containers", m_object))
477 Вызывает JSON_ASSERT(m_object != nullptr)
479 Выбор ветви — switch (m_object->m_type)
481   Ветка value_t::object
482     Возвращает (m_it.object_iterator == other.m_it.object_iterator)
484   Ветка value_t::array
485     Возвращает (m_it.array_iterator == other.m_it.array_iterator)
487   Ветка value_t::null
488   Ветка value_t::string
489   Ветка value_t::boolean
490   Ветка value_t::number_integer
491   Ветка value_t::number_unsigned
492   Ветка value_t::number_float
493   Ветка value_t::binary
494   Ветка value_t::discarded
495   Ветка default
496     Возвращает (m_it.primitive_iterator == other.m_it.primitive_iterator)
```

<a id="sym-619921"></a>

## detail::iter_impl::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 505 · function

```
bool detail::iter_impl::operator !=(const IterImpl & other) const
```

AST · строки 505–508

```
507 Возвращает !operator==(other)
```

<a id="sym-619922"></a>

## detail::iter_impl::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 514 · function

```
bool detail::iter_impl::operator <(const iter_impl & other) const
```

AST · строки 514–543

```
517 Если (JSON_HEDLEY_UNLIKELY(m_object != other.m_object))
519   Вызывает JSON_THROW(invalid_iterator::create(212, "cannot compare iterators of different containers", m_object))
522 Вызывает JSON_ASSERT(m_object != nullptr)
524 Выбор ветви — switch (m_object->m_type)
526   Ветка value_t::object
527     Вызывает JSON_THROW(invalid_iterator::create(213, "cannot compare order of object iterators", m_object))
529   Ветка value_t::array
530     Возвращает (m_it.array_iterator < other.m_it.array_iterator)
532   Ветка value_t::null
533   Ветка value_t::string
534   Ветка value_t::boolean
535   Ветка value_t::number_integer
536   Ветка value_t::number_unsigned
537   Ветка value_t::number_float
538   Ветка value_t::binary
539   Ветка value_t::discarded
540   Ветка default
541     Возвращает (m_it.primitive_iterator < other.m_it.primitive_iterator)
```

<a id="sym-619923"></a>

## detail::iter_impl::operator <=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 549 · function

```
bool detail::iter_impl::operator <=(const iter_impl & other) const
```

AST с фрагментами · строки 549–552

```
551 Возвращает !other.operator < (*this)
```

<a id="sym-619924"></a>

## detail::iter_impl::operator >

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 558 · function

```
bool detail::iter_impl::operator >(const iter_impl & other) const
```

AST · строки 558–561

```
560 Возвращает !operator<=(other)
```

<a id="sym-619925"></a>

## detail::iter_impl::operator >=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 567 · function

```
bool detail::iter_impl::operator >=(const iter_impl & other) const
```

AST · строки 567–570

```
569 Возвращает !operator<(other)
```

<a id="sym-619926"></a>

## detail::iter_impl::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 576 · function

```
iter_impl & detail::iter_impl::operator +=(difference_type i)
```

Границы Ctags · строки 576–607

```
578 Вызывает JSON_ASSERT(m_object != nullptr)
580 Выбор ветви — switch (m_object->m_type)
582   Ветка value_t::object
583     Вызывает JSON_THROW(invalid_iterator::create(209, "cannot use offsets with object iterators", m_object))
585   Ветка value_t::array
587     Вызывает std::advance(m_it.array_iterator, i)
588     Выходит из ближайшего цикла или switch — break;
591   Ветка value_t::null
592   Ветка value_t::string
593   Ветка value_t::boolean
594   Ветка value_t::number_integer
595   Ветка value_t::number_unsigned
596   Ветка value_t::number_float
597   Ветка value_t::binary
598   Ветка value_t::discarded
599   Ветка default
601     Обновляет m_it.primitive_iterator операцией += с i
602     Выходит из ближайшего цикла или switch — break;
606 Возвращает *this
```

<a id="sym-619927"></a>

## detail::iter_impl::operator -=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 613 · function

```
iter_impl & detail::iter_impl::operator -=(difference_type i)
```

Границы Ctags · строки 613–616

```
615 Возвращает operator+=(-i)
```

<a id="sym-619928"></a>

## detail::iter_impl::operator +

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 622 · function

```
iter_impl detail::iter_impl::operator +(difference_type i) const
```

AST · строки 622–627

```
624 Объявляет — auto result = *this;
625 Обновляет result операцией += с i
626 Возвращает result
```

<a id="sym-619929"></a>

## detail::operator +

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 633 · function

```
iter_impl detail::operator +(difference_type i,const iter_impl & it)
```

AST · строки 633–638

```
635 Объявляет — auto result = it;
636 Обновляет result операцией += с i
637 Возвращает result
```

<a id="sym-619930"></a>

## detail::iter_impl::operator -

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 644 · function

```
iter_impl detail::iter_impl::operator -(difference_type i) const
```

AST · строки 644–649

```
646 Объявляет — auto result = *this;
647 Обновляет result операцией -= с i
648 Возвращает result
```

<a id="sym-619931"></a>

## detail::iter_impl::operator -

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 655 · function

```
difference_type detail::iter_impl::operator -(const iter_impl & other) const
```

AST · строки 655–678

```
657 Вызывает JSON_ASSERT(m_object != nullptr)
659 Выбор ветви — switch (m_object->m_type)
661   Ветка value_t::object
662     Вызывает JSON_THROW(invalid_iterator::create(209, "cannot use offsets with object iterators", m_object))
664   Ветка value_t::array
665     Возвращает m_it.array_iterator - other.m_it.array_iterator
667   Ветка value_t::null
668   Ветка value_t::string
669   Ветка value_t::boolean
670   Ветка value_t::number_integer
671   Ветка value_t::number_unsigned
672   Ветка value_t::number_float
673   Ветка value_t::binary
674   Ветка value_t::discarded
675   Ветка default
676     Возвращает m_it.primitive_iterator - other.m_it.primitive_iterator
```

<a id="sym-619932"></a>

## detail::iter_impl::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 684 · function

```
reference detail::iter_impl::operator [](difference_type n) const
```

AST · строки 684–716

```
686 Вызывает JSON_ASSERT(m_object != nullptr)
688 Выбор ветви — switch (m_object->m_type)
690   Ветка value_t::object
691     Вызывает JSON_THROW(invalid_iterator::create(208, "cannot use operator[] for object iterators", m_object))
693   Ветка value_t::array
694     Возвращает *std::next(m_it.array_iterator, n)
696   Ветка value_t::null
697     Вызывает JSON_THROW(invalid_iterator::create(214, "cannot get value", m_object))
699   Ветка value_t::string
700   Ветка value_t::boolean
701   Ветка value_t::number_integer
702   Ветка value_t::number_unsigned
703   Ветка value_t::number_float
704   Ветка value_t::binary
705   Ветка value_t::discarded
706   Ветка default
708     Если (JSON_HEDLEY_LIKELY(m_it.primitive_iterator.get_value() == -n))
710       Возвращает *m_object
713     Вызывает JSON_THROW(invalid_iterator::create(214, "cannot get value", m_object))
```

<a id="sym-619933"></a>

## detail::iter_impl::key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 722 · function

```
const typename object_t::key_type & detail::iter_impl::key() const
```

Границы Ctags · строки 722–732

```
724 Вызывает JSON_ASSERT(m_object != nullptr)
726 Если (JSON_HEDLEY_LIKELY(m_object->is_object()))
728   Возвращает m_it.object_iterator->first
731 Вызывает JSON_THROW(invalid_iterator::create(207, "cannot use key() for non-object iterators", m_object))
```

<a id="sym-619934"></a>

## detail::iter_impl::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iter_impl.hpp, строка 738 · function

```
reference detail::iter_impl::value() const
```

AST с фрагментами · строки 738–741

```
740 Возвращает operator*()
```

<a id="sym-619935"></a>

## detail::int_to_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 30 · function

```
void detail::int_to_string(string_type & target,std::size_t value)
```

AST · строки 30–35

```
33 Объявляет — using std::to_string;
34 Записывает в target значение to_string(value)
```

<a id="sym-619936"></a>

## detail::iteration_proxy_value::iteration_proxy_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 59 · prototype

```
detail::iteration_proxy_value::iteration_proxy_value()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619937"></a>

## detail::iteration_proxy_value::iteration_proxy_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 60 · function

```
detail::iteration_proxy_value::iteration_proxy_value(IteratorType it,std::size_t array_index_=0)
```

AST · строки 60–65

```
63 Инициализирует — : anchor(std::move(it)) , array_index(array_index_)
65 Пустое тело функции.
```

<a id="sym-619938"></a>

## detail::iteration_proxy_value::iteration_proxy_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 67 · prototype

```
detail::iteration_proxy_value::iteration_proxy_value(iteration_proxy_value const &)
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619939"></a>

## detail::iteration_proxy_value::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 68 · prototype

```
iteration_proxy_value & detail::iteration_proxy_value::operator =(iteration_proxy_value const &)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619940"></a>

## detail::iteration_proxy_value::iteration_proxy_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 70 · prototype

```
detail::iteration_proxy_value::iteration_proxy_value(iteration_proxy_value &&)
```

Комментарий исходника

```
older GCCs are a bit fussy and require explicit noexcept specifiers on defaulted functions
```

<a id="sym-619941"></a>

## detail::iteration_proxy_value::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 73 · prototype

```
iteration_proxy_value & detail::iteration_proxy_value::operator =(iteration_proxy_value &&)
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619942"></a>

## detail::iteration_proxy_value::~iteration_proxy_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 76 · prototype

```
detail::iteration_proxy_value::~iteration_proxy_value()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619943"></a>

## detail::iteration_proxy_value::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 79 · function

```
const iteration_proxy_value & detail::iteration_proxy_value::operator *() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 79–82

```
81 Возвращает *this
```

<a id="sym-619944"></a>

## detail::iteration_proxy_value::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 85 · function

```
iteration_proxy_value & detail::iteration_proxy_value::operator ++()
```

Границы Ctags · строки 85–91

```
87 Операция — ++anchor
88 Операция — ++array_index
90 Возвращает *this
```

<a id="sym-619945"></a>

## detail::iteration_proxy_value::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 93 · function

```
iteration_proxy_value detail::iteration_proxy_value::operator ++(int)
```

AST · строки 93–99

```
95 Объявляет — auto tmp = iteration_proxy_value(anchor, array_index);
96 Операция — ++anchor
97 Операция — ++array_index
98 Возвращает tmp
```

<a id="sym-619946"></a>

## detail::iteration_proxy_value::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 102 · function

```
bool detail::iteration_proxy_value::operator ==(const iteration_proxy_value & o) const
```

Результат определяет оператор == для левого операнда anchor и правого операнда o.anchor.

AST · строки 102–105

```
104 Возвращает anchor == o.anchor
```

<a id="sym-619947"></a>

## detail::iteration_proxy_value::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 108 · function

```
bool detail::iteration_proxy_value::operator !=(const iteration_proxy_value & o) const
```

Результат определяет оператор != для левого операнда anchor и правого операнда o.anchor.

AST · строки 108–111

```
110 Возвращает anchor != o.anchor
```

<a id="sym-619948"></a>

## detail::iteration_proxy_value::key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 114 · function

```
const string_type & detail::iteration_proxy_value::key() const
```

Границы Ctags · строки 114–147

```
116 Вызывает JSON_ASSERT(anchor.m_object != nullptr)
118 Выбор ветви — switch (anchor.m_object->type())
121   Ветка value_t::array
123     Если (array_index != array_index_last)
125       Вызывает int_to_string( array_index_str, array_index )
126       Записывает в array_index_last значение array_index
128     Возвращает array_index_str
132   Ветка value_t::object
133     Возвращает anchor.key()
136   Ветка value_t::null
137   Ветка value_t::string
138   Ветка value_t::boolean
139   Ветка value_t::number_integer
140   Ветка value_t::number_unsigned
141   Ветка value_t::number_float
142   Ветка value_t::binary
143   Ветка value_t::discarded
144   Ветка default
145     Возвращает empty_str
```

<a id="sym-619949"></a>

## detail::iteration_proxy_value::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 150 · function

```
IteratorType::reference detail::iteration_proxy_value::value() const
```

Возвращает результат anchor.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает anchor.value()
```

<a id="sym-619950"></a>

## detail::iteration_proxy::iteration_proxy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 164 · prototype

```
detail::iteration_proxy::iteration_proxy()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619951"></a>

## detail::iteration_proxy::iteration_proxy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 167 · function

```
detail::iteration_proxy::iteration_proxy(typename IteratorType::reference cont)
```

AST · строки 167–168

```
168 Инициализирует — : container(&cont)
168 Пустое тело функции.
```

<a id="sym-619952"></a>

## detail::iteration_proxy::iteration_proxy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 170 · prototype

```
detail::iteration_proxy::iteration_proxy(iteration_proxy const &)
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619953"></a>

## detail::iteration_proxy::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 171 · prototype

```
iteration_proxy & detail::iteration_proxy::operator =(iteration_proxy const &)
```

Явное объявление · строки 171–171

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619954"></a>

## detail::iteration_proxy::iteration_proxy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 172 · prototype

```
detail::iteration_proxy::iteration_proxy(iteration_proxy &&)
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619955"></a>

## detail::iteration_proxy::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 173 · prototype

```
iteration_proxy & detail::iteration_proxy::operator =(iteration_proxy &&)
```

Явное объявление · строки 173–173

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-619956"></a>

## detail::iteration_proxy::~iteration_proxy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 174 · prototype

```
detail::iteration_proxy::~iteration_proxy()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-619957"></a>

## detail::iteration_proxy::begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 177 · function

```
iteration_proxy_value<IteratorType> detail::iteration_proxy::begin() const
```

AST · строки 177–180

```
179 Возвращает iteration_proxy_value<IteratorType>(container->begin())
```

<a id="sym-619958"></a>

## detail::iteration_proxy::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 183 · function

```
iteration_proxy_value<IteratorType> detail::iteration_proxy::end() const
```

AST · строки 183–186

```
185 Возвращает iteration_proxy_value<IteratorType>(container->end())
```

<a id="sym-619959"></a>

## detail::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 193 · function

```
decltype(i.key ()) detail::get(const nlohmann::detail::iteration_proxy_value<IteratorType> & i)
```

Возвращает результат i.key без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает i.key()
```

<a id="sym-619960"></a>

## detail::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/iteration_proxy.hpp, строка 201 · function

```
decltype(i.value ()) detail::get(const nlohmann::detail::iteration_proxy_value<IteratorType> & i)
```

Возвращает результат i.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает i.value()
```

<a id="sym-619961"></a>

## detail::json_reverse_iterator::json_reverse_iterator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 54 · function

```
detail::json_reverse_iterator::json_reverse_iterator(const typename base_iterator::iterator_type & it)
```

AST · строки 54–55

```
55 Инициализирует — : base_iterator(it)
55 Пустое тело функции.
```

<a id="sym-619962"></a>

## detail::json_reverse_iterator::json_reverse_iterator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 58 · function

```
detail::json_reverse_iterator::json_reverse_iterator(const base_iterator & it)
```

AST · строки 58–58

```
58 Инициализирует — : base_iterator(it)
58 Пустое тело функции.
```

<a id="sym-619963"></a>

## detail::json_reverse_iterator::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 61 · function

```
json_reverse_iterator detail::json_reverse_iterator::operator ++(int)
```

AST · строки 61–64

```
63 Возвращает static_cast<json_reverse_iterator>(base_iterator::operator++(1))
```

<a id="sym-619964"></a>

## detail::json_reverse_iterator::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 67 · function

```
json_reverse_iterator & detail::json_reverse_iterator::operator ++()
```

Границы Ctags · строки 67–70

```
69 Возвращает static_cast<json_reverse_iterator&>(base_iterator::operator++())
```

<a id="sym-619965"></a>

## detail::json_reverse_iterator::operator --

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 73 · function

```
json_reverse_iterator detail::json_reverse_iterator::operator --(int)
```

AST · строки 73–76

```
75 Возвращает static_cast<json_reverse_iterator>(base_iterator::operator--(1))
```

<a id="sym-619966"></a>

## detail::json_reverse_iterator::operator --

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 79 · function

```
json_reverse_iterator & detail::json_reverse_iterator::operator --()
```

Границы Ctags · строки 79–82

```
81 Возвращает static_cast<json_reverse_iterator&>(base_iterator::operator--())
```

<a id="sym-619967"></a>

## detail::json_reverse_iterator::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 85 · function

```
json_reverse_iterator & detail::json_reverse_iterator::operator +=(difference_type i)
```

Границы Ctags · строки 85–88

```
87 Возвращает static_cast<json_reverse_iterator&>(base_iterator::operator+=(i))
```

<a id="sym-619968"></a>

## detail::json_reverse_iterator::operator +

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 91 · function

```
json_reverse_iterator detail::json_reverse_iterator::operator +(difference_type i) const
```

AST · строки 91–94

```
93 Возвращает static_cast<json_reverse_iterator>(base_iterator::operator+(i))
```

<a id="sym-619969"></a>

## detail::json_reverse_iterator::operator -

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 97 · function

```
json_reverse_iterator detail::json_reverse_iterator::operator -(difference_type i) const
```

AST · строки 97–100

```
99 Возвращает static_cast<json_reverse_iterator>(base_iterator::operator-(i))
```

<a id="sym-619970"></a>

## detail::json_reverse_iterator::operator -

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 103 · function

```
difference_type detail::json_reverse_iterator::operator -(const json_reverse_iterator & other) const
```

AST · строки 103–106

```
105 Возвращает base_iterator(*this) - base_iterator(other)
```

<a id="sym-619971"></a>

## detail::json_reverse_iterator::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 109 · function

```
reference detail::json_reverse_iterator::operator [](difference_type n) const
```

AST с фрагментами · строки 109–112

```
111 Возвращает *(this->operator+(n))
```

<a id="sym-619972"></a>

## detail::json_reverse_iterator::key

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 115 · function

```
decltype(std::declval<Base> ().key ()) detail::json_reverse_iterator::key() const
```

AST · строки 115–119

```
117 Объявляет — auto it = --this->base();
118 Возвращает it.key()
```

<a id="sym-619973"></a>

## detail::json_reverse_iterator::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/json_reverse_iterator.hpp, строка 122 · function

```
reference detail::json_reverse_iterator::value() const
```

AST с фрагментами · строки 122–126

```
124 Объявляет — auto it = --this->base();
125 Возвращает it.operator * ()
```

<a id="sym-619974"></a>

## detail::primitive_iterator_t::get_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 41 · function

```
difference_type detail::primitive_iterator_t::get_value() const
```

AST · строки 41–44

```
43 Возвращает m_it
```

<a id="sym-619975"></a>

## detail::primitive_iterator_t::set_begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 47 · function

```
void detail::primitive_iterator_t::set_begin()
```

Выполняет присваивание m_it из begin_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в m_it значение begin_value
```

<a id="sym-619976"></a>

## detail::primitive_iterator_t::set_end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 53 · function

```
void detail::primitive_iterator_t::set_end()
```

Выполняет присваивание m_it из end_value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в m_it значение end_value
```

<a id="sym-619977"></a>

## detail::primitive_iterator_t::is_begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 59 · function

```
bool detail::primitive_iterator_t::is_begin() const
```

Результат определяет оператор == для левого операнда m_it и правого операнда begin_value.

AST · строки 59–62

```
61 Возвращает m_it == begin_value
```

<a id="sym-619978"></a>

## detail::primitive_iterator_t::is_end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 65 · function

```
bool detail::primitive_iterator_t::is_end() const
```

Результат определяет оператор == для левого операнда m_it и правого операнда end_value.

AST · строки 65–68

```
67 Возвращает m_it == end_value
```

<a id="sym-619979"></a>

## detail::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 70 · function

```
bool detail::operator ==(primitive_iterator_t lhs,primitive_iterator_t rhs)
```

Результат определяет оператор == для левого операнда lhs.m_it и правого операнда rhs.m_it.

AST · строки 70–73

```
72 Возвращает lhs.m_it == rhs.m_it
```

<a id="sym-619980"></a>

## detail::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 75 · function

```
bool detail::operator <(primitive_iterator_t lhs,primitive_iterator_t rhs)
```

Результат определяет оператор < для левого операнда lhs.m_it и правого операнда rhs.m_it.

AST · строки 75–78

```
77 Возвращает lhs.m_it < rhs.m_it
```

<a id="sym-619981"></a>

## detail::primitive_iterator_t::operator +

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 80 · function

```
primitive_iterator_t detail::primitive_iterator_t::operator +(difference_type n)
```

AST · строки 80–85

```
82 Объявляет — auto result = *this;
83 Обновляет result операцией += с n
84 Возвращает result
```

<a id="sym-619982"></a>

## detail::operator -

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 87 · function

```
difference_type detail::operator -(primitive_iterator_t lhs,primitive_iterator_t rhs)
```

AST · строки 87–90

```
89 Возвращает lhs.m_it - rhs.m_it
```

<a id="sym-619983"></a>

## detail::primitive_iterator_t::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 92 · function

```
primitive_iterator_t & detail::primitive_iterator_t::operator ++()
```

Границы Ctags · строки 92–96

```
94 Операция — ++m_it
95 Возвращает *this
```

<a id="sym-619984"></a>

## detail::primitive_iterator_t::operator ++

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 98 · function

```
primitive_iterator_t detail::primitive_iterator_t::operator ++(int)
```

AST · строки 98–103

```
100 Объявляет — auto result = *this;
101 Операция — ++m_it
102 Возвращает result
```

<a id="sym-619985"></a>

## detail::primitive_iterator_t::operator --

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 105 · function

```
primitive_iterator_t & detail::primitive_iterator_t::operator --()
```

Границы Ctags · строки 105–109

```
107 Операция — --m_it
108 Возвращает *this
```

<a id="sym-619986"></a>

## detail::primitive_iterator_t::operator --

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 111 · function

```
primitive_iterator_t detail::primitive_iterator_t::operator --(int)
```

AST · строки 111–116

```
113 Объявляет — auto result = *this;
114 Операция — --m_it
115 Возвращает result
```

<a id="sym-619987"></a>

## detail::primitive_iterator_t::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 118 · function

```
primitive_iterator_t & detail::primitive_iterator_t::operator +=(difference_type n)
```

Границы Ctags · строки 118–122

```
120 Обновляет m_it операцией += с n
121 Возвращает *this
```

<a id="sym-619988"></a>

## detail::primitive_iterator_t::operator -=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/iterators/primitive_iterator.hpp, строка 124 · function

```
primitive_iterator_t & detail::primitive_iterator_t::operator -=(difference_type n)
```

Границы Ctags · строки 124–128

```
126 Обновляет m_it операцией -= с n
127 Возвращает *this
```

<a id="sym-619989"></a>

## json_pointer::json_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 62 · function

```
json_pointer::json_pointer(const string_t & s="")
```

AST · строки 62–64

```
63 Инициализирует — : reference_tokens(split(s))
64 Пустое тело функции.
```

<a id="sym-619990"></a>

## json_pointer::to_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 68 · function

```
string_t json_pointer::to_string() const
```

AST · строки 68–76

```
70 Возвращает std::accumulate(reference_tokens.begin(), reference_tokens.end(), string_t{}, [](const string_t& a, const string_t& b) { return detail::concat(a, '/', detail::escape(b)); })
```

<a id="sym-619991"></a>

## json_pointer::to_string::__anon89181c820102

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 73 · function

```
json_pointer::to_string::__anon89181c820102(const string_t& a, const string_t& b)
```

Лямбда AST · строки 73–75

```
72 Захват лямбды — []
74 Возвращает detail::concat(a, '/', detail::escape(b))
```

<a id="sym-619992"></a>

## json_pointer::to_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 80 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.0,)operator string_t ()const json_pointer::to_string()
```

Возвращает результат to_string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–84

```
83 Возвращает to_string()
```

<a id="sym-619993"></a>

## operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 89 · function

```
std::ostream & operator <<(std::ostream & o,const json_pointer & ptr)
```

Границы Ctags · строки 89–93

```
91 Операция — o << ptr.to_string()
92 Возвращает o
```

<a id="sym-619994"></a>

## json_pointer::operator /=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 98 · function

```
json_pointer & json_pointer::operator /=(const json_pointer & ptr)
```

Границы Ctags · строки 98–104

```
100 Вызывает reference_tokens.insert(reference_tokens.end(), ptr.reference_tokens.begin(), ptr.reference_tokens.end())
103 Возвращает *this
```

<a id="sym-619995"></a>

## json_pointer::operator /=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 108 · function

```
json_pointer & json_pointer::operator /=(string_t token)
```

Границы Ctags · строки 108–112

```
110 Вызывает push_back(std::move(token))
111 Возвращает *this
```

<a id="sym-619996"></a>

## json_pointer::operator /=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 116 · function

```
json_pointer & json_pointer::operator /=(std::size_t array_idx)
```

Границы Ctags · строки 116–119

```
118 Возвращает *this /= std::to_string(array_idx)
```

<a id="sym-619997"></a>

## operator /

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 123 · function

```
json_pointer operator /(const json_pointer & lhs,const json_pointer & rhs)
```

AST · строки 123–127

```
126 Возвращает json_pointer(lhs) /= rhs
```

<a id="sym-619998"></a>

## operator /

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 131 · function

```
json_pointer operator /(const json_pointer & lhs,string_t token)
```

AST · строки 131–134

```
133 Возвращает json_pointer(lhs) /= std::move(token)
```

<a id="sym-619999"></a>

## operator /

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 138 · function

```
json_pointer operator /(const json_pointer & lhs,std::size_t array_idx)
```

AST · строки 138–141

```
140 Возвращает json_pointer(lhs) /= array_idx
```

<a id="sym-620000"></a>

## json_pointer::parent_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 145 · function

```
json_pointer json_pointer::parent_pointer() const
```

AST · строки 145–155

```
147 Если (empty())
149   Возвращает *this
152 Объявляет — json_pointer res = *this;
153 Вызывает res.pop_back()
154 Возвращает res
```

