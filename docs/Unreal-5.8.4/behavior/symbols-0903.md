# Записи 902001–903000

[По модулям](README.md) · [Предыдущий том](symbols-0902.md) · [Следующий том](symbols-0904.md)

<a id="sym-902001"></a>

## FSceneState::InstanceTaskObjects

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 264 · function

```
void FSceneState::InstanceTaskObjects(UObject * InOuter,TConstArrayView<FStructView> InTargets,TConstArrayView<FConstStructView> InSources,TFunctionRef<UObject * (FObjectDuplicationParameters &)> InDuplicationFunc) const
```

AST · строки 264–329

```
266 Вызывает check(InTargets.Num() == InSources.Num())
268 Цикл — for (int32 TaskIndex = 0; TaskIndex < InSources.Num(); ++TaskIndex)
270   Объявляет — const FConstStructView Source = InSources[TaskIndex];
271   Объявляет — const FStructView Target = InTargets[TaskIndex];
273   Вызывает check(Source.GetScriptStruct() == Target.GetScriptStruct())
275   Если (!Source.GetScriptStruct())
277     Переходит к следующей итерации — continue;
282   Вызывает Source.GetScriptStruct()->Visit(const_cast<uint8*>(Source.GetMemory()), [&InDuplicationFunc, InOuter, Target](const FPropertyVisitorContext& InContext)->EPropertyVisitorControlFlow { const FProperty* const Property = InContext.Path.Top().Property; if (!Property) { return EPropertyVisitorControlFlow::StepOver; } const FObjectProperty* const ObjectProperty = CastField<FObjectProperty>(Property); if (!ObjectProperty) { return Property->IsA<FObjectPropertyBase>() ? EPropertyVisitorControlFlow::StepOver // step over for other object property types (e.g. soft/weak). : EPropertyVisitorControlFlow::StepInto; } // TODO: There could be potential cases where a property isn't marked as an instanced reference, that we'd want to duplicate. if (!ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference)) { return EPropertyVisitorControlFlow::StepOver; } const void* const SourcePropertyMemory = InContext.Data.PropertyData; UObject* InstanceObject = nullptr; if (UObject* TemplateObject = ObjectProperty->GetObjectPropertyValue(SourcePropertyMemory)) { FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(TemplateObject, InOuter); Parameters.DestName = MakeUniqueObjectName(Parameters.DestOuter, Parameters.SourceObject->GetClass(), Parameters.SourceObject->GetFName()); Parameters.FlagMask = RF_AllFlags & ~RF_DefaultSubObject; Parameters.PortFlags |= PPF_DuplicateVerbatim; // Skip resetting text IDs InstanceObject = InDuplicationFunc(Parameters); UE_LOGF(LogSceneState, Verbose, "Instantiated object '%ls' (Outer: '%ls') from template '%ls' (Outer: '%ls')" , *GetNameSafe(InstanceObject) , *InOuter->GetName() , *TemplateObject->GetName() , *GetNameSafe(TemplateObject->GetOuter())); } void* const TargetPropertyMemory = PropertyVisitorHelpers::ResolveVisitedPath(Target.GetScriptStruct(), Target.GetMemory(), InContext.Path); ObjectProperty->SetPropertyValue(TargetPropertyMemory, InstanceObject); return EPropertyVisitorControlFlow::StepOver; })
```

<a id="sym-902002"></a>

## FSceneState::InstanceTaskObjects::__anond8c103f90702

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 284 · function

```
EPropertyVisitorControlFlow FSceneState::InstanceTaskObjects::__anond8c103f90702(const FPropertyVisitorContext& InContext)
```

Лямбда AST · строки 284–327

```
283 Захват лямбды — [&InDuplicationFunc, InOuter, Target]
285 Объявляет — const FProperty* const Property = InContext.Path.Top().Property;
286 Если (!Property)
288   Возвращает EPropertyVisitorControlFlow::StepOver
291 Объявляет — const FObjectProperty* const ObjectProperty = CastField<FObjectProperty>(Property);
292 Если (!ObjectProperty)
294   Возвращает Property->IsA<FObjectPropertyBase>() ? EPropertyVisitorControlFlow::StepOver // step over for other object property types (e.g. soft/weak). : EPropertyVisitorControlFlow::StepInto
300 Если (!ObjectProperty->HasAnyPropertyFlags(CPF_InstancedReference))
302   Возвращает EPropertyVisitorControlFlow::StepOver
305 Объявляет — const void* const SourcePropertyMemory = InContext.Data.PropertyData;
307 Объявляет — UObject* InstanceObject = nullptr;
308 Если (UObject* TemplateObject = ObjectProperty->GetObjectPropertyValue(SourcePropertyMemory))
310   Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(TemplateObject, InOuter);
311   Записывает в Parameters.DestName значение MakeUniqueObjectName(Parameters.DestOuter, Parameters.SourceObject->GetClass(), Parameters.SourceObject->GetFName())
312   Записывает в Parameters.FlagMask значение RF_AllFlags & ~RF_DefaultSubObject
313   Обновляет Parameters.PortFlags операцией |= с PPF_DuplicateVerbatim
315   Записывает в InstanceObject значение InDuplicationFunc(Parameters)
317   Вызывает UE_LOGF(LogSceneState, Verbose, "Instantiated object '%ls' (Outer: '%ls') from template '%ls' (Outer: '%ls')" , *GetNameSafe(InstanceObject) , *InOuter->GetName() , *TemplateObject->GetName() , *GetNameSafe(TemplateObject->GetOuter()))
324 Объявляет — void* const TargetPropertyMemory = PropertyVisitorHelpers::ResolveVisitedPath(Target.GetScriptStruct(), Target.GetMemory(), InContext.Path);
325 Вызывает ObjectProperty->SetPropertyValue(TargetPropertyMemory, InstanceObject)
326 Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-902003"></a>

## FSceneState::CaptureEvents

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 331 · function

```
void FSceneState::CaptureEvents(const FSceneStateExecutionContext & InContext) const
```

AST · строки 331–338

```
333 Если (USceneStateEventStream* EventStream = InContext.GetEventStream())
335   Объявляет — TConstArrayView<FSceneStateEventHandler> EventHandlers = InContext.GetEventHandlers(*this);
336   Вызывает EventStream->CaptureEvents(EventHandlers)
```

<a id="sym-902004"></a>

## FSceneState::ResetCapturedEvents

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneState.cpp, строка 340 · function

```
void FSceneState::ResetCapturedEvents(const FSceneStateExecutionContext & InContext) const
```

AST · строки 340–347

```
342 Если (USceneStateEventStream* EventStream = InContext.GetEventStream())
344   Объявляет — TConstArrayView<FSceneStateEventHandler> EventHandlers = InContext.GetEventHandlers(*this);
345   Вызывает EventStream->ResetCapturedEvents(EventHandlers)
```

<a id="sym-902005"></a>

## FSceneStateExecutionContext::~FSceneStateExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 25 · function

```
FSceneStateExecutionContext::~FSceneStateExecutionContext()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Reset()
```

<a id="sym-902006"></a>

## FSceneStateExecutionContext::GetContextRegistry

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 30 · function

```
TWeakPtr<const UE::SceneState::FExecutionContextRegistry> FSceneStateExecutionContext::GetContextRegistry() const
```

AST · строки 30–33

```
32 Возвращает ContextRegistryWeak
```

<a id="sym-902007"></a>

## FSceneStateExecutionContext::GetContextHandle

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 35 · function

```
UE::SceneState::FExecutionContextHandle FSceneStateExecutionContext::GetContextHandle() const
```

AST · строки 35–38

```
37 Возвращает ContextHandle
```

<a id="sym-902008"></a>

## FSceneStateExecutionContext::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 40 · function

```
const FSceneStateBindingCollection & FSceneStateExecutionContext::GetBindingCollection() const
```

Границы Ctags · строки 40–43

```
42 Возвращает TemplateData->BindingCollection
```

<a id="sym-902009"></a>

## FSceneStateExecutionContext::GetExecutionContextName

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 45 · function

```
const FString & FSceneStateExecutionContext::GetExecutionContextName() const
```

Границы Ctags · строки 45–48

```
47 Возвращает ContextName
```

<a id="sym-902010"></a>

## FSceneStateExecutionContext::GetRootObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 50 · function

```
USceneStateObject * FSceneStateExecutionContext::GetRootObject() const
```

AST · строки 50–53

```
52 Возвращает RootObject
```

<a id="sym-902011"></a>

## FSceneStateExecutionContext::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 55 · function

```
UObject * FSceneStateExecutionContext::GetContextObject() const
```

Возвращает результат ContextObjectWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает ContextObjectWeak.Get()
```

<a id="sym-902012"></a>

## FSceneStateExecutionContext::GetEventStream

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 60 · function

```
USceneStateEventStream * FSceneStateExecutionContext::GetEventStream() const
```

Возвращает результат EventStreamWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает EventStreamWeak.Get()
```

<a id="sym-902013"></a>

## FSceneStateExecutionContext::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 65 · function

```
void FSceneStateExecutionContext::Setup(const FSceneStateExecutionContext & InParentContext)
```

AST · строки 65–82

```
67 Объявляет — const FSetupParams SetupParams { .TemplateData = InParentContext.TemplateData, .RootObject = InParentContext.GetRootObject(), .ContextObject = InParentContext.GetContextObject(), .EventStream = InParentContext.GetEventStream(), .ContextRegistry = InParentContext.ContextRegistryWeak.Pin(), .ContextName = InParentContext.GetExecutionContextName(), };
76 Вызывает Setup(SetupParams)
78 Если (SetupParams.ContextRegistry.IsValid())
80   Записывает в ParentHandle значение SetupParams.ContextRegistry->FindHandle(InParentContext)
```

<a id="sym-902014"></a>

## FSceneStateExecutionContext::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 84 · function

```
void FSceneStateExecutionContext::Setup(TNotNull<USceneStateObject * > InRootState)
```

AST · строки 84–96

```
86 Объявляет — const FSetupParams SetupParams { .TemplateData = InRootState->GetTemplateData(), .RootObject = InRootState, .ContextObject = InRootState->GetContextObject(), .EventStream = InRootState->GetEventStream(), .ContextRegistry = InRootState->GetContextRegistry(), .ContextName = InRootState->GetContextName(), };
95 Вызывает Setup(SetupParams)
```

<a id="sym-902015"></a>

## FSceneStateExecutionContext::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 98 · function

```
void FSceneStateExecutionContext::Setup(const FSetupParams & InParams)
```

AST · строки 98–117

```
100 Вызывает Reset()
102 Записывает в TemplateData значение InParams.TemplateData
103 Записывает в RootObject значение InParams.RootObject
104 Записывает в ContextObjectWeak значение InParams.ContextObject
105 Записывает в EventStreamWeak значение InParams.EventStream
106 Записывает в ContextRegistryWeak значение InParams.ContextRegistry
107 Записывает в ContextName значение InParams.ContextName
109 Если (InParams.ContextRegistry.IsValid())
111   Записывает в ContextHandle значение InParams.ContextRegistry->RegisterContext(this)
113 Иначе
115   Записывает в ContextHandle значение UE::SceneState::FExecutionContextHandle()
```

<a id="sym-902016"></a>

## FSceneStateExecutionContext::Reset

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 119 · function

```
void FSceneStateExecutionContext::Reset()
```

AST · строки 119–140

```
121 Записывает в TemplateData значение nullptr
123 Вызывает StateInstances.Reset()
124 Вызывает StateMachineInstances.Reset()
125 Вызывает TransitionInstances.Reset()
126 Вызывает ConduitInstances.Reset()
127 Вызывает StateMachineExecutionStack.Reset()
128 Вызывает FunctionInstanceBatches.Reset()
129 Вызывает FunctionInstanceViews.Reset()
131 Если (TSharedPtr<UE::SceneState::FExecutionContextRegistry> ContextRegistry = ContextRegistryWeak.Pin())
133   Вызывает ContextRegistry->UnregisterContext(this)
136 Записывает в ContextHandle значение UE::SceneState::FExecutionContextHandle()
137 Записывает в ParentHandle значение UE::SceneState::FExecutionContextHandle()
139 Вызывает ContextRegistryWeak.Reset()
```

<a id="sym-902017"></a>

## FSceneStateExecutionContext::FindDataView

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 142 · function

```
FPropertyBindingDataView FSceneStateExecutionContext::FindDataView(const FSceneStateBindingDataHandle & InDataHandle) const
```

AST · строки 142–222

```
144 Объявляет — const uint16 DataIndex = InDataHandle.GetDataIndex();
145 Объявляет — const uint16 DataSubIndex = InDataHandle.GetDataSubIndex();
147 Если (InDataHandle.IsExternalDataType())
150   Возвращает FPropertyBindingDataView()
153 Объявляет — const ESceneStateDataType DataType = static_cast<ESceneStateDataType>(InDataHandle.GetDataType());
155 Выбор ветви — switch (DataType)
157   Ветка ESceneStateDataType::Root
158     Возвращает FPropertyBindingDataView(RootObject)
160   Ветка ESceneStateDataType::Task
161     Возвращает FindTaskInstance(DataIndex)
163   Ветка ESceneStateDataType::EventHandler
164     Если (USceneStateEventStream* EventStream = GetEventStream())
166       Если (const FSceneStateEventHandler* EventHandler = GetEventHandler(DataIndex))
168         Если (FSceneStateEvent* Event = EventStream->FindCapturedEvent(EventHandler->GetHandlerId()))
170           Возвращает Event->GetDataViewMutable()
174     Выходит из ближайшего цикла или switch — break;
176   Ветка ESceneStateDataType::TaskExtension
177     Если (const FSceneStateTask* Task = FindTask(DataIndex).GetPtr<const FSceneStateTask>())
179       Если (const FSceneStateTaskBindingExtension* BindingExtension = Task->GetBindingExtension())
181         Объявляет — FStructView DataView;
182         Если (BindingExtension->FindDataByIndex(FindTaskInstance(DataIndex), DataSubIndex, DataView))
184           Возвращает DataView
188     Выходит из ближайшего цикла или switch — break;
190   Ветка ESceneStateDataType::Transition
191     Если (FSceneStateTransitionInstance* TransitionInstance = FindTransitionInstance(DataIndex))
193       Возвращает TransitionInstance->Parameters.GetMutableValue()
195     Выходит из ближайшего цикла или switch — break;
197   Ветка ESceneStateDataType::StateMachine
198     Если (FSceneStateMachineInstance* StateMachineInstance = FindStateMachineInstance(DataIndex))
200       Возвращает StateMachineInstance->Parameters.GetMutableValue()
202     Выходит из ближайшего цикла или switch — break;
204   Ветка ESceneStateDataType::Function
205     Возвращает FindFunctionInstance(DataIndex)
207   Ветка ESceneStateDataType::State
208     Если (FSceneStateInstance* StateInstance = FindStateInstance(DataIndex))
210       Возвращает StateInstance->GetParameters().GetMutableValue()
212     Выходит из ближайшего цикла или switch — break;
216 Если (const FSceneStateExecutionContext* ParentContext = FindParentContext())
218   Возвращает ParentContext->FindDataView(InDataHandle)
221 Возвращает FPropertyBindingDataView()
```

<a id="sym-902018"></a>

## FSceneStateExecutionContext::ForEachTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 224 · function

```
void FSceneStateExecutionContext::ForEachTask(const FSceneState & InState,TFunctionRef<UE::SceneState::EIterationResult (const FSceneStateTask &,uint16)> InCallable) const
```

AST · строки 224–250

```
226 Объявляет — const FSceneStateRange TaskRange = InState.GetTaskRange();
227 Если (TaskRange.Count == 0)
229   Завершает вызов без значения
232 Объявляет — const FInstancedStructContainer& Tasks = TemplateData->Tasks;
234 Вызывает checkfSlow(Tasks.IsValidIndex(TaskRange.Index) && Tasks.IsValidIndex(TaskRange.GetLastIndex()) , TEXT("[Context: %s] State Task Range [%d, %d] is out of bounds! (Total Task Count: %d)") , *GetExecutionContextName() , TaskRange.Index , TaskRange.GetLastIndex() , Tasks.Num())
241 Цикл — for (uint16 RelativeIndex = 0; RelativeIndex < TaskRange.Count; ++RelativeIndex)
243   Объявляет — const uint16 AbsoluteIndex = TaskRange.Index + RelativeIndex;
244   Объявляет — const FSceneStateTask& Task = Tasks[AbsoluteIndex].Get<const FSceneStateTask>();
245   Если (InCallable(Task, RelativeIndex) == UE::SceneState::EIterationResult::Break)
247     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-902019"></a>

## FSceneStateExecutionContext::GetTemplateTaskInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 252 · function

```
TArray<FConstStructView> FSceneStateExecutionContext::GetTemplateTaskInstances(const FSceneState & InState) const
```

AST · строки 252–255

```
254 Возвращает UE::SceneState::GetConstStructViews(TemplateData->TaskInstances, InState.GetTaskRange())
```

<a id="sym-902020"></a>

## FSceneStateExecutionContext::GetTaskPrerequisites

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 257 · function

```
TConstArrayView<uint16> FSceneStateExecutionContext::GetTaskPrerequisites(const FSceneStateTask & InTask) const
```

AST · строки 257–275

```
259 Объявляет — const FSceneStateRange TaskPrerequisiteRange = InTask.GetPrerequisiteRange();
260 Если (TaskPrerequisiteRange.Count == 0)
262   Возвращает {}
265 Объявляет — const TConstArrayView<uint16> TaskPrerequisitesView = TemplateData->TaskPrerequisites;
267 Вызывает checkfSlow(TaskPrerequisitesView.IsValidIndex(TaskPrerequisiteRange.Index) && TaskPrerequisitesView.IsValidIndex(TaskPrerequisiteRange.GetLastIndex()) , TEXT("[Context: %s] Task Prerequisite Range [%d, %d] is out of bounds! (Total Prerequisite Count: %d)") , *GetExecutionContextName() , TaskPrerequisiteRange.Index , TaskPrerequisiteRange.GetLastIndex() , TaskPrerequisitesView.Num())
274 Возвращает TaskPrerequisitesView.Slice(TaskPrerequisiteRange.Index, TaskPrerequisiteRange.Count)
```

<a id="sym-902021"></a>

## FSceneStateExecutionContext::GetTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 277 · function

```
TConstArrayView<FSceneStateTransition> FSceneStateExecutionContext::GetTransitions(const FSceneState & InState) const
```

AST · строки 277–295

```
279 Объявляет — const FSceneStateRange TransitionRange = InState.GetTransitionRange();
280 Если (TransitionRange.Count == 0)
282   Возвращает {}
285 Объявляет — const TConstArrayView<FSceneStateTransition> TransitionsView = TemplateData->Transitions;
287 Вызывает checkfSlow(TransitionsView.IsValidIndex(TransitionRange.Index) && TransitionsView.IsValidIndex(TransitionRange.GetLastIndex()) , TEXT("[Context: %s] State Transition Range [%d, %d] is out of bounds! (Total Transition Count: %d)") , *GetExecutionContextName() , TransitionRange.Index , TransitionRange.GetLastIndex() , TransitionsView.Num())
294 Возвращает TransitionsView.Slice(TransitionRange.Index, TransitionRange.Count)
```

<a id="sym-902022"></a>

## FSceneStateExecutionContext::GetTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 297 · function

```
TConstArrayView<FSceneStateTransition> FSceneStateExecutionContext::GetTransitions(const FSceneStateConduit & InConduit) const
```

AST · строки 297–315

```
299 Объявляет — const FSceneStateRange TransitionRange = InConduit.GetTransitionRange();
300 Если (TransitionRange.Count == 0)
302   Возвращает {}
305 Объявляет — const TConstArrayView<FSceneStateTransition> TransitionsView = TemplateData->Transitions;
307 Вызывает checkfSlow(TransitionsView.IsValidIndex(TransitionRange.Index) && TransitionsView.IsValidIndex(TransitionRange.GetLastIndex()) , TEXT("[Context: %s] Conduit Transition Range [%d, %d] is out of bounds! (Total Transition Count: %d)") , *GetExecutionContextName() , TransitionRange.Index , TransitionRange.GetLastIndex() , TransitionsView.Num())
314 Возвращает TransitionsView.Slice(TransitionRange.Index, TransitionRange.Count)
```

<a id="sym-902023"></a>

## FSceneStateExecutionContext::GetTemplateTransitionParameter

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 317 · function

```
FInstancedPropertyBag FSceneStateExecutionContext::GetTemplateTransitionParameter(const FSceneStateTransition & InTransition) const
```

AST · строки 317–320

```
319 Возвращает TemplateData->TransitionParameters.FindRef(GetTransitionIndex(InTransition))
```

<a id="sym-902024"></a>

## FSceneStateExecutionContext::GetStateMachines

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 322 · function

```
TConstArrayView<FSceneStateMachine> FSceneStateExecutionContext::GetStateMachines(const FSceneState & InState) const
```

AST · строки 322–340

```
324 Объявляет — const FSceneStateRange StateMachineRange = InState.GetStateMachineRange();
325 Если (StateMachineRange.Count == 0)
327   Возвращает {}
330 Объявляет — const TConstArrayView<FSceneStateMachine> StateMachinesView = TemplateData->StateMachines;
332 Вызывает checkfSlow(StateMachinesView.IsValidIndex(StateMachineRange.Index) && StateMachinesView.IsValidIndex(StateMachineRange.GetLastIndex()) , TEXT("[Context: %s] State State Machine Range [%d, %d] is out of bounds! (Total State Machine Count: %d)") , *GetExecutionContextName() , StateMachineRange.Index , StateMachineRange.GetLastIndex() , StateMachinesView.Num())
339 Возвращает StateMachinesView.Slice(StateMachineRange.Index, StateMachineRange.Count)
```

<a id="sym-902025"></a>

## FSceneStateExecutionContext::GetEventHandlers

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 342 · function

```
TConstArrayView<FSceneStateEventHandler> FSceneStateExecutionContext::GetEventHandlers(const FSceneState & InState) const
```

AST · строки 342–360

```
344 Объявляет — const FSceneStateRange EventHandlerRange = InState.GetEventHandlerRange();
345 Если (EventHandlerRange.Count == 0)
347   Возвращает {}
350 Объявляет — const TConstArrayView<FSceneStateEventHandler> EventHandlersView = TemplateData->EventHandlers;
352 Вызывает checkfSlow(EventHandlersView.IsValidIndex(EventHandlerRange.Index) && EventHandlersView.IsValidIndex(EventHandlerRange.GetLastIndex()) , TEXT("[Context: %s] State Event Handler Range [%d, %d] is out of bounds! (Total Event Handler Count: %d)") , *GetExecutionContextName() , EventHandlerRange.Index , EventHandlerRange.GetLastIndex() , EventHandlersView.Num())
359 Возвращает EventHandlersView.Slice(EventHandlerRange.Index, EventHandlerRange.Count)
```

<a id="sym-902026"></a>

## FSceneStateExecutionContext::GetStateMetadata

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 363 · function

```
const FSceneStateMetadata * FSceneStateExecutionContext::GetStateMetadata(const FSceneState & InState) const
```

AST · строки 363–379

```
365 Объявляет — const uint16 StateIndex = GetStateIndex(InState);
366 Объявляет — const TConstArrayView<FSceneStateMetadata> StateMetadataView = TemplateData->StateMetadata;
368 Если (!StateMetadataView.IsValidIndex(StateIndex))
370   Вызывает UE_LOGF(LogSceneState, Error, "[Context: %ls] Metadata for State Index %d is not available!" "Be sure to have compiled the Scene State Object. Metadata count: %d" , *GetExecutionContextName() , StateIndex , StateMetadataView.Num())
375   Возвращает nullptr
378 Возвращает &StateMetadataView[StateIndex]
```

<a id="sym-902027"></a>

## FSceneStateExecutionContext::GetStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 382 · function

```
const FSceneStateMachine * FSceneStateExecutionContext::GetStateMachine(const FGuid & InStateMachineId) const
```

Возвращает результат TemplateData->FindStateMachine с аргументами InStateMachineId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает TemplateData->FindStateMachine(InStateMachineId)
```

<a id="sym-902028"></a>

## FSceneStateExecutionContext::GetStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 387 · function

```
const FSceneStateMachine * FSceneStateExecutionContext::GetStateMachine(uint16 InAbsoluteIndex) const
```

AST · строки 387–398

```
389 Объявляет — const TConstArrayView<FSceneStateMachine> StateMachinesView = TemplateData->StateMachines;
391 Вызывает checkfSlow(StateMachinesView.IsValidIndex(InAbsoluteIndex) , TEXT("[Context: %s] Absolute Index %d is out of bounds! (Total State Machine Count: %d)") , *GetExecutionContextName() , InAbsoluteIndex , StateMachinesView.Num())
397 Возвращает &StateMachinesView[InAbsoluteIndex]
```

<a id="sym-902029"></a>

## FSceneStateExecutionContext::GetContextStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 400 · function

```
const FSceneStateMachine * FSceneStateExecutionContext::GetContextStateMachine() const
```

AST · строки 400–407

```
402 Если (!StateMachineExecutionStack.IsEmpty())
404   Возвращает GetStateMachine(StateMachineExecutionStack.Last())
406 Возвращает nullptr
```

<a id="sym-902030"></a>

## FSceneStateExecutionContext::GetActiveState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 409 · function

```
const FSceneState * FSceneStateExecutionContext::GetActiveState(const FSceneStateMachine & InStateMachine) const
```

AST · строки 409–416

```
411 Если (const FSceneStateMachineInstance* Instance = FindStateMachineInstance(InStateMachine))
413   Возвращает GetState(InStateMachine, Instance->ActiveIndex)
415 Возвращает nullptr
```

<a id="sym-902031"></a>

## FSceneStateExecutionContext::GetState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 418 · function

```
const FSceneState * FSceneStateExecutionContext::GetState(uint16 InAbsoluteIndex) const
```

AST · строки 418–429

```
420 Объявляет — const TConstArrayView<FSceneState> StatesView = TemplateData->States;
422 Вызывает checkfSlow(StatesView.IsValidIndex(InAbsoluteIndex) , TEXT("[Context: %s] Absolute Index %d is out of bounds! (Total State Count: %d)") , *GetExecutionContextName() , InAbsoluteIndex , StatesView.Num())
428 Возвращает &StatesView[InAbsoluteIndex]
```

<a id="sym-902032"></a>

## FSceneStateExecutionContext::GetEventHandler

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 431 · function

```
const FSceneStateEventHandler * FSceneStateExecutionContext::GetEventHandler(uint16 InAbsoluteIndex) const
```

AST · строки 431–442

```
433 Объявляет — const TConstArrayView<FSceneStateEventHandler> EventHandlers = TemplateData->EventHandlers;
435 Вызывает checkfSlow(EventHandlers.IsValidIndex(InAbsoluteIndex) , TEXT("[Context: %s] Absolute Index %d is out of bounds! (Total Event Handlers Count: %d)") , *GetExecutionContextName() , InAbsoluteIndex , EventHandlers.Num())
441 Возвращает &EventHandlers[InAbsoluteIndex]
```

<a id="sym-902033"></a>

## FSceneStateExecutionContext::GetState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 444 · function

```
const FSceneState * FSceneStateExecutionContext::GetState(const FSceneStateMachine & InStateMachine,uint16 InRelativeIndex) const
```

AST · строки 444–465

```
446 Объявляет — const FSceneStateRange StateRange = InStateMachine.GetStateRange();
447 Если (StateRange.Count == 0)
449   Возвращает nullptr
452 Объявляет — const TConstArrayView<FSceneState> StatesView = TemplateData->States;
454 Объявляет — const uint16 AbsoluteIndex = StateRange.Index + InRelativeIndex;
456 Вызывает checkfSlow(StatesView.IsValidIndex(AbsoluteIndex) , TEXT("[Context: %s] State Machine Relative Active Index %d from [%d, %d] is out of bounds! (Total State Count: %d)") , *GetExecutionContextName() , InRelativeIndex , StateRange.Index , StateRange.GetLastIndex() , StatesView.Num())
464 Возвращает &StatesView[AbsoluteIndex]
```

<a id="sym-902034"></a>

## FSceneStateExecutionContext::GetConduit

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 467 · function

```
const FSceneStateConduit * FSceneStateExecutionContext::GetConduit(const FSceneStateMachine & InStateMachine,uint16 InRelativeIndex) const
```

AST · строки 467–488

```
469 Объявляет — const FSceneStateRange ConduitRange = InStateMachine.GetConduitRange();
470 Если (ConduitRange.Count == 0)
472   Возвращает nullptr
475 Объявляет — const TConstArrayView<FSceneStateConduit> ConduitsView = TemplateData->Conduits;
477 Объявляет — const uint16 AbsoluteIndex = ConduitRange.Index + InRelativeIndex;
479 Вызывает checkfSlow(ConduitsView.IsValidIndex(AbsoluteIndex) , TEXT("[Context: %s] State machine conduit relative index %d from [%d, %d] is out of bounds! (Total conduit count: %d)") , *GetExecutionContextName() , InRelativeIndex , ConduitRange.Index , ConduitRange.GetLastIndex() , ConduitsView.Num())
487 Возвращает &ConduitsView[AbsoluteIndex]
```

<a id="sym-902035"></a>

## FSceneStateExecutionContext::FindOrAddStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 490 · function

```
FSceneStateInstance & FSceneStateExecutionContext::FindOrAddStateInstance(const FSceneState & InState) const
```

Границы Ctags · строки 490–493

```
492 Возвращает StateInstances.FindOrAdd(GetStateIndex(InState))
```

<a id="sym-902036"></a>

## FSceneStateExecutionContext::FindStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 495 · function

```
FSceneStateInstance * FSceneStateExecutionContext::FindStateInstance(uint16 InAbsoluteIndex) const
```

Возвращает результат StateInstances.Find с аргументами InAbsoluteIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает StateInstances.Find(InAbsoluteIndex)
```

<a id="sym-902037"></a>

## FSceneStateExecutionContext::FindStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 500 · function

```
FSceneStateInstance * FSceneStateExecutionContext::FindStateInstance(const FSceneState & InState) const
```

AST · строки 500–503

```
502 Возвращает FindStateInstance(GetStateIndex(InState))
```

<a id="sym-902038"></a>

## FSceneStateExecutionContext::RemoveStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 505 · function

```
void FSceneStateExecutionContext::RemoveStateInstance(const FSceneState & InState) const
```

AST · строки 505–508

```
507 Вызывает StateInstances.Remove(GetStateIndex(InState))
```

<a id="sym-902039"></a>

## FSceneStateExecutionContext::ForEachStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 510 · function

```
void FSceneStateExecutionContext::ForEachStateInstance(TFunctionRef<void (uint16,const FSceneStateInstance &)> InFunc) const
```

AST · строки 510–516

```
512 Перебор — for (const TPair<uint16, FSceneStateInstance>& StateInstance : StateInstances)
514   Вызывает InFunc(StateInstance.Key, StateInstance.Value)
```

<a id="sym-902040"></a>

## FSceneStateExecutionContext::FindTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 518 · function

```
FConstStructView FSceneStateExecutionContext::FindTask(uint16 InAbsoluteIndex) const
```

AST · строки 518–525

```
520 Если (TemplateData->Tasks.IsValidIndex(InAbsoluteIndex))
522   Возвращает TemplateData->Tasks[InAbsoluteIndex]
524 Возвращает {}
```

<a id="sym-902041"></a>

## FSceneStateExecutionContext::FindTaskRelativeIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 527 · function

```
uint16 FSceneStateExecutionContext::FindTaskRelativeIndex(const FSceneStateTask & InTask) const
```

AST · строки 527–541

```
529 Объявляет — const uint16 StateIndex = InTask.GetParentStateIndex();
531 Объявляет — const TConstArrayView<FSceneState> StatesView = TemplateData->States;
533 Вызывает checkf(StatesView.IsValidIndex(StateIndex) , TEXT("[Context: %s] Task Parent State Index %d is out of bounds! (Total State Count: %d)") , *GetExecutionContextName() , StateIndex , StatesView.Num())
539 Объявляет — const FSceneState& State = StatesView[StateIndex];
540 Возвращает InTask.GetTaskIndex() - State.GetTaskRange().Index
```

<a id="sym-902042"></a>

## FSceneStateExecutionContext::FindTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 543 · function

```
FStructView FSceneStateExecutionContext::FindTaskInstance(const FSceneStateTask & InTask) const
```

AST · строки 543–562

```
545 Объявляет — const uint16 StateIndex = InTask.GetParentStateIndex();
547 Объявляет — FSceneStateInstance* const StateInstance = FindStateInstance(StateIndex);
548 Если (!StateInstance)
550   Возвращает {}
553 Объявляет — FInstancedStructContainer& TaskInstanceContainer = StateInstance->GetTaskInstances();
555 Объявляет — const uint16 TaskRelativeIndex = FindTaskRelativeIndex(InTask);
556 Если (!TaskInstanceContainer.IsValidIndex(TaskRelativeIndex))
558   Возвращает {}
561 Возвращает TaskInstanceContainer[TaskRelativeIndex]
```

<a id="sym-902043"></a>

## FSceneStateExecutionContext::FindTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 564 · function

```
FStructView FSceneStateExecutionContext::FindTaskInstance(uint16 InTaskAbsoluteIndex) const
```

AST · строки 564–574

```
566 Объявляет — const FInstancedStructContainer& Tasks = TemplateData->Tasks;
567 Если (!Tasks.IsValidIndex(InTaskAbsoluteIndex))
569   Возвращает {}
572 Объявляет — const FSceneStateTask& Task = Tasks[InTaskAbsoluteIndex].Get<const FSceneStateTask>();
573 Возвращает FindTaskInstance(Task)
```

<a id="sym-902044"></a>

## FSceneStateExecutionContext::GetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 576 · function

```
TOptional<UE::SceneState::EExecutionStatus> FSceneStateExecutionContext::GetTaskStatus(const FSceneStateTask & InTask) const
```

AST · строки 576–583

```
578 Если (FSceneStateInstance* const StateInstance = FindStateInstance(InTask.GetParentStateIndex()))
580   Возвращает StateInstance->GetTaskStatus(FindTaskRelativeIndex(InTask))
582 Возвращает {}
```

<a id="sym-902045"></a>

## FSceneStateExecutionContext::SetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 585 · function

```
void FSceneStateExecutionContext::SetTaskStatus(const FSceneStateTask & InTask,UE::SceneState::EExecutionStatus InStatus) const
```

AST · строки 585–591

```
587 Если (FSceneStateInstance* const StateInstance = FindStateInstance(InTask.GetParentStateIndex()))
589   Вызывает StateInstance->SetTaskStatus(FindTaskRelativeIndex(InTask), InStatus)
```

<a id="sym-902046"></a>

## FSceneStateExecutionContext::FindOrAddStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 593 · function

```
FSceneStateMachineInstance * FSceneStateExecutionContext::FindOrAddStateMachineInstance(const FSceneStateMachine & InStateMachine) const
```

AST · строки 593–596

```
595 Возвращает &StateMachineInstances.FindOrAdd(GetStateMachineIndex(InStateMachine))
```

<a id="sym-902047"></a>

## FSceneStateExecutionContext::FindStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 598 · function

```
FSceneStateMachineInstance * FSceneStateExecutionContext::FindStateMachineInstance(uint16 InAbsoluteIndex) const
```

Возвращает результат StateMachineInstances.Find с аргументами InAbsoluteIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 598–601

```
600 Возвращает StateMachineInstances.Find(InAbsoluteIndex)
```

<a id="sym-902048"></a>

## FSceneStateExecutionContext::FindStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 603 · function

```
FSceneStateMachineInstance * FSceneStateExecutionContext::FindStateMachineInstance(const FSceneStateMachine & InStateMachine) const
```

AST · строки 603–606

```
605 Возвращает FindStateMachineInstance(GetStateMachineIndex(InStateMachine))
```

<a id="sym-902049"></a>

## FSceneStateExecutionContext::RemoveStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 608 · function

```
void FSceneStateExecutionContext::RemoveStateMachineInstance(const FSceneStateMachine & InStateMachine) const
```

AST · строки 608–611

```
610 Вызывает StateMachineInstances.Remove(GetStateMachineIndex(InStateMachine))
```

<a id="sym-902050"></a>

## FSceneStateExecutionContext::FindOrAddTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 613 · function

```
FSceneStateTransitionInstance * FSceneStateExecutionContext::FindOrAddTransitionInstance(const FSceneStateTransition & InTransition) const
```

AST · строки 613–616

```
615 Возвращает &TransitionInstances.FindOrAdd(GetTransitionIndex(InTransition))
```

<a id="sym-902051"></a>

## FSceneStateExecutionContext::FindTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 618 · function

```
FSceneStateTransitionInstance * FSceneStateExecutionContext::FindTransitionInstance(uint16 InAbsoluteIndex) const
```

Возвращает результат TransitionInstances.Find с аргументами InAbsoluteIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–621

```
620 Возвращает TransitionInstances.Find(InAbsoluteIndex)
```

<a id="sym-902052"></a>

## FSceneStateExecutionContext::FindTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 623 · function

```
FSceneStateTransitionInstance * FSceneStateExecutionContext::FindTransitionInstance(const FSceneStateTransition & InTransition) const
```

AST · строки 623–626

```
625 Возвращает FindTransitionInstance(GetTransitionIndex(InTransition))
```

<a id="sym-902053"></a>

## FSceneStateExecutionContext::RemoveTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 628 · function

```
void FSceneStateExecutionContext::RemoveTransitionInstance(const FSceneStateTransition & InTransition) const
```

AST · строки 628–631

```
630 Вызывает TransitionInstances.Remove(GetTransitionIndex(InTransition))
```

<a id="sym-902054"></a>

## FSceneStateExecutionContext::FindOrAddConduitInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 633 · function

```
FSceneStateConduitInstance * FSceneStateExecutionContext::FindOrAddConduitInstance(const FSceneStateConduit & InConduit) const
```

AST · строки 633–636

```
635 Возвращает &ConduitInstances.FindOrAdd(GetConduitIndex(InConduit))
```

<a id="sym-902055"></a>

## FSceneStateExecutionContext::RemoveConduitInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 638 · function

```
void FSceneStateExecutionContext::RemoveConduitInstance(const FSceneStateConduit & InConduit) const
```

AST · строки 638–641

```
640 Вызывает ConduitInstances.Remove(GetConduitIndex(InConduit))
```

<a id="sym-902056"></a>

## FSceneStateExecutionContext::SetupFunctionInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 643 · function

```
bool FSceneStateExecutionContext::SetupFunctionInstances(FPropertyBindingIndex16 InBindingsBatch) const
```

AST · строки 643–692

```
645 Если (!InBindingsBatch.IsValid())
648   Возвращает false
651 Объявляет — const FPropertyBindingCopyInfoBatch& CopyInfoBatch = TemplateData->BindingCollection.GetBatch(InBindingsBatch);
653 Если (!UE::SceneState::IsValidRange(CopyInfoBatch.PropertyFunctionsBegin, CopyInfoBatch.PropertyFunctionsEnd))
656   Возвращает false
659 Объявляет — FSceneStateFunctionInstanceBatch& FunctionInstanceBatch = FunctionInstanceBatches.Add(InBindingsBatch);
660 Записывает в FunctionInstanceBatch.FunctionRange значение FSceneStateRange::MakeBeginEndRange(CopyInfoBatch.PropertyFunctionsBegin.Get(), CopyInfoBatch.PropertyFunctionsEnd.Get())
664 Объявляет — TArray<FConstStructView> TemplateFunctionInstances;
665 Вызывает TemplateFunctionInstances.Reserve(FunctionInstanceBatch.FunctionRange.Count)
667 Цикл — for (uint16 FunctionIndex = FunctionInstanceBatch.FunctionRange.Index; FunctionIndex <= FunctionInstanceBatch.FunctionRange.GetLastIndex(); ++FunctionIndex)
669   Вызывает TemplateFunctionInstances.Add(TemplateData->FunctionInstances[FunctionIndex])
672 Вызывает FunctionInstanceBatch.FunctionInstances.Append(TemplateFunctionInstances)
676 Цикл — for (uint16 FunctionIndex = FunctionInstanceBatch.FunctionRange.Index; FunctionIndex <= FunctionInstanceBatch.FunctionRange.GetLastIndex(); ++FunctionIndex)
678   Объявляет — const uint16 RelativeIndex = FunctionIndex - FunctionInstanceBatch.FunctionRange.Index;
679   Вызывает FunctionInstanceViews.Add(FunctionIndex, FunctionInstanceBatch.FunctionInstances[RelativeIndex])
683 Цикл — for (uint16 FunctionIndex = FunctionInstanceBatch.FunctionRange.Index; FunctionIndex <= FunctionInstanceBatch.FunctionRange.GetLastIndex(); ++FunctionIndex)
685   Если (const FSceneStateFunction* Function = TemplateData->Functions[FunctionIndex].GetPtr<const FSceneStateFunction>())
687     Вызывает Function->Setup(*this)
691 Возвращает true
```

<a id="sym-902057"></a>

## FSceneStateExecutionContext::RemoveFunctionInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 694 · function

```
void FSceneStateExecutionContext::RemoveFunctionInstances(FPropertyBindingIndex16 InBindingsBatch) const
```

AST · строки 694–726

```
696 Если (!InBindingsBatch.IsValid())
698   Завершает вызов без значения
701 Объявляет — FSceneStateRange FunctionRange;
702 Если (FSceneStateFunctionInstanceBatch* Batch = FunctionInstanceBatches.Find(InBindingsBatch))
704   Записывает в FunctionRange значение Batch->FunctionRange
706 Иначе
708   Завершает вызов без значения
712 Цикл — for (uint16 FunctionIndex = FunctionRange.Index; FunctionIndex <= FunctionRange.GetLastIndex(); ++FunctionIndex)
714   Если (const FSceneStateFunction* Function = TemplateData->Functions[FunctionIndex].GetPtr<const FSceneStateFunction>())
716     Вызывает Function->Cleanup(*this)
721 Цикл — for (uint16 FunctionIndex = FunctionRange.Index; FunctionIndex <= FunctionRange.GetLastIndex(); ++FunctionIndex)
723   Вызывает FunctionInstanceViews.Remove(FunctionIndex)
725 Вызывает FunctionInstanceBatches.Remove(InBindingsBatch)
```

<a id="sym-902058"></a>

## FSceneStateExecutionContext::FindFunction

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 728 · function

```
FConstStructView FSceneStateExecutionContext::FindFunction(uint16 InAbsoluteIndex) const
```

AST · строки 728–736

```
730 Объявляет — const FInstancedStructContainer& Functions = TemplateData->Functions;
731 Если (Functions.IsValidIndex(InAbsoluteIndex))
733   Возвращает Functions[InAbsoluteIndex]
735 Возвращает {}
```

<a id="sym-902059"></a>

## FSceneStateExecutionContext::FindFunctionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 738 · function

```
FStructView FSceneStateExecutionContext::FindFunctionInstance(uint16 InAbsoluteIndex) const
```

Возвращает результат FunctionInstanceViews.FindRef с аргументами InAbsoluteIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 738–741

```
740 Возвращает FunctionInstanceViews.FindRef(InAbsoluteIndex)
```

<a id="sym-902060"></a>

## FSceneStateExecutionContext::SetStateStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 743 · function

```
void FSceneStateExecutionContext::SetStateStatus(const FSceneState & InState,FSceneStateInstance & InStateInstance,UE::SceneState::EExecutionStatus InStatus) const
```

AST · строки 743–762

```
745 Если (InStateInstance.GetStatus() == InStatus)
747   Завершает вызов без значения
750 Вызывает InStateInstance.SetStatus(InStatus)
752 Ветка препроцессора — #if WITH_EDITOR
753   Если (RootObject)
755     Если (TSharedPtr<UE::SceneState::FDebugger> Debugger = RootObject->GetDebugger())
757       Объявляет — const UE::SceneState::FDebugStateContext StateContext(GetStateIndex(InState), InStateInstance);
758       Вызывает Debugger->NotifyStateStatusChanged(StateContext, InStatus)
```

<a id="sym-902061"></a>

## FSceneStateExecutionContext::FindParentContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 764 · function

```
const FSceneStateExecutionContext * FSceneStateExecutionContext::FindParentContext() const
```

AST · строки 764–771

```
766 Если (TSharedPtr<UE::SceneState::FExecutionContextRegistry> ContextRegistry = ContextRegistryWeak.Pin())
768   Возвращает ContextRegistry->FindContext(ParentHandle)
770 Возвращает nullptr
```

<a id="sym-902062"></a>

## FSceneStateExecutionContext::GetStateIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 773 · function

```
uint16 FSceneStateExecutionContext::GetStateIndex(const FSceneState & InState) const
```

AST · строки 773–779

```
775 Объявляет — TConstArrayView<FSceneState> StatesView = TemplateData->States;
776 Объявляет — const int32 Index = static_cast<int32>(&InState - StatesView.GetData());
777 Вызывает checkSlow(StatesView.IsValidIndex(Index) && Index >= 0 && Index <= TNumericLimits<uint16>::Max())
778 Возвращает static_cast<uint16>(Index)
```

<a id="sym-902063"></a>

## FSceneStateExecutionContext::GetStateMachineIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 781 · function

```
uint16 FSceneStateExecutionContext::GetStateMachineIndex(const FSceneStateMachine & InStateMachine) const
```

AST · строки 781–787

```
783 Объявляет — TConstArrayView<FSceneStateMachine> StateMachinesView = TemplateData->StateMachines;
784 Объявляет — const int32 Index = static_cast<int32>(&InStateMachine - StateMachinesView.GetData());
785 Вызывает checkSlow(StateMachinesView.IsValidIndex(Index) && Index >= 0 && Index <= TNumericLimits<uint16>::Max())
786 Возвращает static_cast<uint16>(Index)
```

<a id="sym-902064"></a>

## FSceneStateExecutionContext::GetTransitionIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 789 · function

```
uint16 FSceneStateExecutionContext::GetTransitionIndex(const FSceneStateTransition & InTransition) const
```

AST · строки 789–795

```
791 Объявляет — TConstArrayView<FSceneStateTransition> TransitionsView = TemplateData->Transitions;
792 Объявляет — const int32 Index = static_cast<int32>(&InTransition - TransitionsView.GetData());
793 Вызывает checkSlow(TransitionsView.IsValidIndex(Index) && Index >= 0 && Index <= TNumericLimits<uint16>::Max())
794 Возвращает static_cast<uint16>(Index)
```

<a id="sym-902065"></a>

## FSceneStateExecutionContext::GetConduitIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContext.cpp, строка 797 · function

```
uint16 FSceneStateExecutionContext::GetConduitIndex(const FSceneStateConduit & InConduit) const
```

AST · строки 797–803

```
799 Объявляет — TConstArrayView<FSceneStateConduit> ConduitsView = TemplateData->Conduits;
800 Объявляет — const int32 Index = static_cast<int32>(&InConduit - ConduitsView.GetData());
801 Вызывает checkSlow(ConduitsView.IsValidIndex(Index) && Index >= 0 && Index <= TNumericLimits<uint16>::Max())
802 Возвращает static_cast<uint16>(Index)
```

<a id="sym-902066"></a>

## UE::SceneState::FExecutionContextRegistry::RegisterContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.cpp, строка 10 · function

```
FExecutionContextHandle UE::SceneState::FExecutionContextRegistry::RegisterContext(const FSceneStateExecutionContext * InContext)
```

AST · строки 10–29

```
12 Вызывает check(InContext && !bIterating)
14 Вызывает UE_LOGF(LogSceneState, Verbose, "Registering Context [%p] '%ls'", InContext, *InContext->GetExecutionContextName())
16 Объявляет — FExecutionContextHandle Handle;
17 Записывает в Handle.Id значение NextHandleId++
20 Если (Handle.Id == 0)
22   Записывает в Handle.Id значение NextHandleId++
25 Объявляет — const int32 HandleIndex = Handles.Add(Handle);
26 Объявляет — const int32 ContextIndex = Contexts.Add(InContext);
27 Вызывает check(HandleIndex == ContextIndex)
28 Возвращает Handle
```

<a id="sym-902067"></a>

## UE::SceneState::FExecutionContextRegistry::UnregisterContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.cpp, строка 31 · function

```
void UE::SceneState::FExecutionContextRegistry::UnregisterContext(const FSceneStateExecutionContext * InContext)
```

AST · строки 31–41

```
33 Вызывает check(InContext && !bIterating)
35 Вызывает UE_LOGF(LogSceneState, Verbose, "Unregistering Context [%p]", InContext)
37 Объявляет — const int32 Index = Contexts.Find(InContext);
38 Вызывает check(Handles.IsValidIndex(Index))
39 Вызывает Contexts.RemoveAt(Index)
40 Вызывает Handles.RemoveAt(Index)
```

<a id="sym-902068"></a>

## UE::SceneState::FExecutionContextRegistry::FindContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.cpp, строка 43 · function

```
const FSceneStateExecutionContext * UE::SceneState::FExecutionContextRegistry::FindContext(FExecutionContextHandle InHandle) const
```

AST · строки 43–53

```
45 Объявляет — const int32 Index = Handles.Find(InHandle);
46 Если (Index != INDEX_NONE)
48   Объявляет — const FSceneStateExecutionContext* Context = Contexts[Index];
49   Вызывает check(Context)
50   Возвращает Context
52 Возвращает nullptr
```

<a id="sym-902069"></a>

## UE::SceneState::FExecutionContextRegistry::FindHandle

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.cpp, строка 55 · function

```
FExecutionContextHandle UE::SceneState::FExecutionContextRegistry::FindHandle(const FSceneStateExecutionContext & InContext) const
```

AST · строки 55–65

```
57 Объявляет — const int32 Index = Contexts.Find(&InContext);
58 Если (Index != INDEX_NONE)
60   Объявляет — FExecutionContextHandle Handle = Handles[Index];
61   Вызывает check(Handle.IsValid())
62   Возвращает Handle
64 Возвращает FExecutionContextHandle()
```

<a id="sym-902070"></a>

## UE::SceneState::FExecutionContextRegistry::ForEachExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.cpp, строка 68 · function

```
void UE::SceneState::FExecutionContextRegistry::ForEachExecutionContext(TFunctionRef<void (const FSceneStateExecutionContext &)> InFunctor)
```

AST · строки 68–77

```
70 Объявляет — TGuardValue IterationGuard(bIterating, true);
72 Перебор — for (const FSceneStateExecutionContext* Context : Contexts)
74   Вызывает check(Context)
75   Вызывает InFunctor(*Context)
```

<a id="sym-902071"></a>

## UE::SceneState::FExecutionContextRegistry::RegisterContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.h, строка 19 · prototype

```
FExecutionContextHandle UE::SceneState::FExecutionContextRegistry::RegisterContext(const FSceneStateExecutionContext * InContext)
```

[Разбор связанной реализации](symbols-0903.md#sym-902066)

Комментарий исходника

```
Called on Context setup to add the given context to the registry
```

<a id="sym-902072"></a>

## UE::SceneState::FExecutionContextRegistry::UnregisterContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.h, строка 22 · prototype

```
void UE::SceneState::FExecutionContextRegistry::UnregisterContext(const FSceneStateExecutionContext * InContext)
```

[Разбор связанной реализации](symbols-0903.md#sym-902067)

Комментарий исходника

```
Called on Context destructor to remove the given context from the registry
```

<a id="sym-902073"></a>

## UE::SceneState::FExecutionContextRegistry::FindContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.h, строка 25 · prototype

```
const FSceneStateExecutionContext * UE::SceneState::FExecutionContextRegistry::FindContext(FExecutionContextHandle InHandle) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902068)

Комментарий исходника

```
Retrieves the context mapped to a given handle
```

<a id="sym-902074"></a>

## UE::SceneState::FExecutionContextRegistry::FindHandle

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.h, строка 28 · prototype

```
FExecutionContextHandle UE::SceneState::FExecutionContextRegistry::FindHandle(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902069)

Комментарий исходника

```
Retrieves the handle mapped to the given context
```

<a id="sym-902075"></a>

## UE::SceneState::FExecutionContextRegistry::ForEachExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionContextRegistry.h, строка 32 · prototype

```
void UE::SceneState::FExecutionContextRegistry::ForEachExecutionContext(TFunctionRef<void (const FSceneStateExecutionContext &)> InFunctor)
```

[Разбор связанной реализации](symbols-0903.md#sym-902070)

Комментарий исходника

```
Iterates each registered execution context. Used only for editor debug visualization
```

<a id="sym-902076"></a>

## UE::SceneState::FExecutionScope::FExecutionScope

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionScope.cpp, строка 9 · function

```
UE::SceneState::FExecutionScope::FExecutionScope(const FSceneStateExecutionContext & InContext,const FSceneStateMachine & InStateMachine)
```

AST · строки 9–14

```
10 Инициализирует — : ExecutionContext(InContext)
12 Записывает в StateMachineIndex значение ExecutionContext.GetStateMachineIndex(InStateMachine)
13 Вызывает ExecutionContext.StateMachineExecutionStack.Push(StateMachineIndex)
```

<a id="sym-902077"></a>

## UE::SceneState::FExecutionScope::~FExecutionScope

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateExecutionScope.cpp, строка 16 · function

```
UE::SceneState::FExecutionScope::~FExecutionScope()
```

AST · строки 16–20

```
18 Объявляет — const uint16 RemovedElement = ExecutionContext.StateMachineExecutionStack.Pop(EAllowShrinking::No);
19 Вызывает ensureMsgf(RemovedElement == StateMachineIndex, TEXT("State Machine Execution Stack expected to pop %d but instead popped %d"), StateMachineIndex, RemovedElement)
```

<a id="sym-902078"></a>

## USceneStateGeneratedClass::USceneStateGeneratedClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 11 · function

```
USceneStateGeneratedClass::USceneStateGeneratedClass()
```

AST · строки 11–20

```
13 Ветка препроцессора — #if WITH_EDITOR
14   Если (!HasAnyFlags(RF_ClassDefaultObject))
16     Записывает в OnObjectsReinstancedHandle значение FCoreUObjectDelegates::OnObjectsReinstanced.AddUObject(this, &USceneStateGeneratedClass::OnObjectsReinstanced)
17     Записывает в OnStructsReinstancedHandle значение UE::StructUtils::Delegates::OnUserDefinedStructReinstanced.AddUObject(this, &USceneStateGeneratedClass::OnStructsReinstanced)
```

<a id="sym-902079"></a>

## USceneStateGeneratedClass::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 22 · function

```
void USceneStateGeneratedClass::Link(FArchive & Ar,bool bInRelinkExistingProperties)
```

AST · строки 22–26

```
24 Вызывает Super::Link(Ar, bInRelinkExistingProperties)
25 Вызывает LinkData()
```

<a id="sym-902080"></a>

## USceneStateGeneratedClass::PurgeClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 28 · function

```
void USceneStateGeneratedClass::PurgeClass(bool bInRecompilingOnLoad)
```

AST · строки 28–35

```
30 Вызывает Super::PurgeClass(bInRecompilingOnLoad)
31 Если (TemplateData)
33   Вызывает TemplateData->Reset()
```

<a id="sym-902081"></a>

## USceneStateGeneratedClass::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 37 · function

```
void USceneStateGeneratedClass::PostLoad()
```

AST · строки 37–42

```
39 Вызывает Super::PostLoad()
40 Вызывает LinkData()
41 Вызывает ResolveBindings()
```

<a id="sym-902082"></a>

## USceneStateGeneratedClass::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 44 · function

```
void USceneStateGeneratedClass::BeginDestroy()
```

Передаёт управление Super::BeginDestroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Super::BeginDestroy()
```

<a id="sym-902083"></a>

## USceneStateGeneratedClass::LinkData

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 49 · function

```
void USceneStateGeneratedClass::LinkData()
```

AST · строки 49–55

```
51 Если (TemplateData && IsFullClass())
53   Вызывает TemplateData->Link(this)
```

<a id="sym-902084"></a>

## USceneStateGeneratedClass::ResolveBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 57 · function

```
void USceneStateGeneratedClass::ResolveBindings()
```

AST · строки 57–63

```
59 Если (TemplateData && IsFullClass())
61   Вызывает TemplateData->ResolveBindings(this)
```

<a id="sym-902085"></a>

## USceneStateGeneratedClass::IsFullClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 65 · function

```
bool USceneStateGeneratedClass::IsFullClass() const
```

AST · строки 65–74

```
67 Ветка препроцессора — #if WITH_EDITOR
68   Объявляет — FNameBuilder ClassName(GetFName());
69   Объявляет — FStringView ClassNameView = ClassName.ToView();
70   Возвращает !ClassNameView.StartsWith(TEXT("SKEL_")) && !ClassNameView.StartsWith(TEXT("REINST_"))
71   Ветка препроцессора — #else
72     Возвращает true
```

<a id="sym-902086"></a>

## USceneStateGeneratedClass::OnObjectsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 77 · function

```
void USceneStateGeneratedClass::OnObjectsReinstanced(const TMap<UObject *,UObject * > & InReplacementMap)
```

AST · строки 77–83

```
79 Если (TemplateData && IsFullClass())
81   Вызывает TemplateData->OnObjectsReinstanced(this, InReplacementMap)
```

<a id="sym-902087"></a>

## USceneStateGeneratedClass::OnStructsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateGeneratedClass.cpp, строка 85 · function

```
void USceneStateGeneratedClass::OnStructsReinstanced(const UUserDefinedStruct & InStruct)
```

AST · строки 85–91

```
87 Если (TemplateData && IsFullClass())
89   Вызывает TemplateData->OnStructsReinstanced(this, InStruct)
```

<a id="sym-902088"></a>

## UE::SceneState::Private::GetNextInstanceId

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 9 · function

```
uint16 UE::SceneState::Private::GetNextInstanceId()
```

AST · строки 9–20

```
11 Объявляет — static uint16 Id = 0;
14 Объявляет — uint16 NewId = ++Id;
15 Если (NewId == 0)
17   Записывает в NewId значение ++Id
19 Возвращает NewId
```

<a id="sym-902089"></a>

## FSceneStateInstance::FSceneStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FSceneStateInstance::FSceneStateInstance()
```

AST · строки 25–28

```
26 Инициализирует — : InstanceId(UE::SceneState::Private::GetNextInstanceId())
27 Пустое тело функции.
```

<a id="sym-902090"></a>

## FSceneStateInstance::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 31 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FSceneStateInstance::Setup(const FSceneState & InState)
```

AST · строки 31–37

```
33 Объявляет — using namespace UE::SceneState;
34 Вызывает SetStatus(EExecutionStatus::NotStarted)
35 Записывает в Parameters значение InState.GetParameters()
36 Вызывает TaskStatuses.Init(EExecutionStatus::NotStarted, InState.GetTaskRange().Count)
```

<a id="sym-902091"></a>

## FSceneStateInstance::GetStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 39 · function

```
UE::SceneState::EExecutionStatus FSceneStateInstance::GetStatus() const
```

AST с фрагментами · строки 39–44

```
41 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Status;
43 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-902092"></a>

## FSceneStateInstance::SetStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 46 · function

```
void FSceneStateInstance::SetStatus(UE::SceneState::EExecutionStatus InStatus)
```

AST с фрагментами · строки 46–51

```
48 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Status = InStatus;
50 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-902093"></a>

## FSceneStateInstance::GetInstanceId

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 53 · function

```
uint16 FSceneStateInstance::GetInstanceId() const
```

AST · строки 53–56

```
55 Возвращает InstanceId
```

<a id="sym-902094"></a>

## FSceneStateInstance::GetParameters

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 58 · function

```
FInstancedPropertyBag & FSceneStateInstance::GetParameters()
```

Границы Ctags · строки 58–61

```
60 Возвращает Parameters
```

<a id="sym-902095"></a>

## FSceneStateInstance::GetTaskInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 63 · function

```
FInstancedStructContainer & FSceneStateInstance::GetTaskInstances()
```

Границы Ctags · строки 63–66

```
65 Возвращает TaskInstances
```

<a id="sym-902096"></a>

## FSceneStateInstance::GetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 68 · function

```
UE::SceneState::EExecutionStatus FSceneStateInstance::GetTaskStatus(uint16 InTaskRelativeIndex) const
```

AST · строки 68–75

```
70 Если (ensure(TaskStatuses.IsValidIndex(InTaskRelativeIndex)))
72   Возвращает TaskStatuses[InTaskRelativeIndex]
74 Возвращает UE::SceneState::EExecutionStatus::NotStarted
```

<a id="sym-902097"></a>

## FSceneStateInstance::SetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateInstance.cpp, строка 77 · function

```
void FSceneStateInstance::SetTaskStatus(uint16 InTaskRelativeIndex,UE::SceneState::EExecutionStatus InTaskStatus)
```

AST · строки 77–83

```
79 Если (ensure(TaskStatuses.IsValidIndex(InTaskRelativeIndex)))
81   Записывает в TaskStatuses[InTaskRelativeIndex] значение InTaskStatus
```

<a id="sym-902098"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneState,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-902099"></a>

## FSceneStateMachine::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 15 · function

```
void FSceneStateMachine::Setup(const FSceneStateExecutionContext & InContext) const
```

AST · строки 15–36

```
17 Объявляет — using namespace UE::SceneState;
19 Если (!IsValid())
21   Завершает вызов без значения
25 Объявляет — FSceneStateMachineInstance* Instance = InContext.FindOrAddStateMachineInstance(*this);
26 Если (!Instance || Instance->Status == EExecutionStatus::Running)
28   Завершает вызов без значения
31 Вызывает InContext.SetupFunctionInstances(BindingsBatch)
34 Записывает в Instance->ActiveIndex значение EntryIndex
35 Записывает в Instance->Parameters значение Parameters
```

<a id="sym-902100"></a>

## FSceneStateMachine::Start

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 38 · function

```
void FSceneStateMachine::Start(const FSceneStateExecutionContext & InContext) const
```

AST · строки 38–72

```
40 Объявляет — using namespace UE::SceneState;
42 Если (!IsValid())
44   Завершает вызов без значения
48 Объявляет — FSceneStateMachineInstance* Instance = InContext.FindStateMachineInstance(*this);
49 Если (!Instance || Instance->Status == EExecutionStatus::Running)
51   Завершает вызов без значения
54 Вызывает ApplyBindings(InContext, *Instance)
56 Объявляет — const FSceneState* ActiveState = InContext.GetActiveState(*this);
57 Если (!ActiveState)
59   Вызывает UE_LOGF(LogSceneState, Error, "State Machine could not run because the Active State (Index: %d) is invalid!", Instance->ActiveIndex)
60   Вызывает Stop(InContext)
61   Завершает вызов без значения
64 Записывает в Instance->Status значение EExecutionStatus::Running
67 Объявляет — const FExecutionScope ExecutionScope(InContext, *this);
68 Вызывает ActiveState->Enter(InContext)
71 Вызывает EvaluateStateTransitions(InContext, *Instance, *ActiveState)
```

<a id="sym-902101"></a>

## FSceneStateMachine::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 74 · function

```
void FSceneStateMachine::Tick(const FSceneStateExecutionContext & InContext,float InDeltaSeconds) const
```

AST · строки 74–103

```
76 Объявляет — using namespace UE::SceneState;
78 Если (!IsValid())
80   Завершает вызов без значения
83 Объявляет — FSceneStateMachineInstance* Instance = InContext.FindStateMachineInstance(*this);
84 Если (!Instance || Instance->Status != EExecutionStatus::Running)
86   Завершает вызов без значения
89 Объявляет — const FSceneState* ActiveState = InContext.GetActiveState(*this);
90 Если (!ActiveState)
92   Вызывает UE_LOGF(LogSceneState, Error, "State Machine could not run because the Active State (Index: %d) is invalid!", Instance->ActiveIndex)
93   Вызывает Stop(InContext)
94   Завершает вызов без значения
98 Объявляет — const FExecutionScope ExecutionScope(InContext, *this);
99 Вызывает ActiveState->Tick(InContext, InDeltaSeconds)
102 Вызывает EvaluateStateTransitions(InContext, *Instance, *ActiveState)
```

<a id="sym-902102"></a>

## FSceneStateMachine::Stop

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 105 · function

```
void FSceneStateMachine::Stop(const FSceneStateExecutionContext & InContext) const
```

AST · строки 105–126

```
107 Объявляет — using namespace UE::SceneState;
109 Если (!IsValid())
111   Завершает вызов без значения
114 Объявляет — FSceneStateMachineInstance* Instance = InContext.FindStateMachineInstance(*this);
115 Если (!Instance || Instance->Status != EExecutionStatus::Running)
117   Завершает вызов без значения
120 Записывает в Instance->Status значение EExecutionStatus::Finished
122 Вызывает StopActiveState(InContext, *Instance)
124 Вызывает InContext.RemoveFunctionInstances(BindingsBatch)
125 Вызывает InContext.RemoveStateMachineInstance(*this)
```

<a id="sym-902103"></a>

## FSceneStateMachine::EvaluateStateTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 128 · function

```
void FSceneStateMachine::EvaluateStateTransitions(const FSceneStateExecutionContext & InContext,FSceneStateMachineInstance & InInstance,const FSceneState & InActiveState) const
```

AST · строки 128–176

```
130 Объявляет — using namespace UE::SceneState;
132 Объявляет — const FSceneStateTransition* Transition;
134 Объявляет — const FTransitionEvaluationParams EvaluationParams { .ExecutionContext = InContext, .StateMachine = *this, .StateMachineInstance = InInstance, .SourceState = InActiveState };
142 Объявляет — const FExecutionScope ExecutionScope(InContext, *this);
143 Записывает в Transition значение EvaluateTransitions(InContext.GetTransitions(InActiveState), EvaluationParams)
146 Если (!Transition)
148   Завершает вызов без значения
151 Объявляет — const FSceneStateTransitionTarget TransitionTarget = Transition->GetTarget();
154 Вызывает check(TransitionTarget.Type != ESceneStateTransitionTargetType::Conduit)
156 Если (TransitionTarget.Type == ESceneStateTransitionTargetType::Exit)
158   Вызывает Stop(InContext)
159   Завершает вызов без значения
162 Вызывает check(TransitionTarget.Type == ESceneStateTransitionTargetType::State)
163 Вызывает StopActiveState(InContext, InInstance)
165 Записывает в InInstance.ActiveIndex значение TransitionTarget.Index
166 Объявляет — const FSceneState* NewActiveState = InContext.GetActiveState(*this);
167 Если (!NewActiveState)
169   Вызывает UE_LOGF(LogSceneState, Error, "State Machine did not transition to a new State! Transition State (Index: %d) is not a valid index!", TransitionTarget.Index)
170   Вызывает Stop(InContext)
171   Завершает вызов без значения
174 Объявляет — const FExecutionScope ExecutionScope(InContext, *this);
175 Вызывает NewActiveState->Enter(InContext)
```

<a id="sym-902104"></a>

## FSceneStateMachine::EvaluateTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 178 · function

```
const FSceneStateTransition * FSceneStateMachine::EvaluateTransitions(TConstArrayView<FSceneStateTransition> InTransitions,const UE::SceneState::FTransitionEvaluationParams & InEvaluationParams) const
```

AST · строки 178–207

```
183 Перебор — for (const FSceneStateTransition& Transition : InTransitions)
187   Объявляет — const FSceneStateTransitionTarget Target = Transition.GetTarget();
188   Если (Target.Type == ESceneStateTransitionTargetType::State && Target.Index == InEvaluationParams.StateMachineInstance.ActiveIndex)
190     Переходит к следующей итерации — continue;
194   Если (!Transition.Evaluate(InEvaluationParams))
196     Переходит к следующей итерации — continue;
200   Если (const FSceneStateTransition* TransitionResult = FollowTransition(Transition, InEvaluationParams))
202     Возвращает TransitionResult
206 Возвращает nullptr
```

<a id="sym-902105"></a>

## FSceneStateMachine::FollowTransition

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 209 · function

```
const FSceneStateTransition * FSceneStateMachine::FollowTransition(const FSceneStateTransition & InTransition,const UE::SceneState::FTransitionEvaluationParams & InEvaluationParams) const
```

AST · строки 209–229

```
211 Объявляет — const FSceneStateTransitionTarget TransitionTarget = InTransition.GetTarget();
214 Если (TransitionTarget.Type != ESceneStateTransitionTargetType::Conduit)
216   Возвращает &InTransition
220 Объявляет — const FSceneStateConduit* Conduit = InEvaluationParams.ExecutionContext.GetConduit(*this, TransitionTarget.Index);
221 Если (!Conduit || !Conduit->Evaluate(InEvaluationParams))
223   Возвращает nullptr
228 Возвращает EvaluateTransitions(InEvaluationParams.ExecutionContext.GetTransitions(*Conduit), InEvaluationParams)
```

<a id="sym-902106"></a>

## FSceneStateMachine::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 231 · function

```
bool FSceneStateMachine::ApplyBindings(const FSceneStateExecutionContext & InContext,FSceneStateMachineInstance & InStateMachineInstance) const
```

AST · строки 231–242

```
233 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneStateMachine_ApplyBindings)
235 Объявляет — const UE::SceneState::FApplyBatchParams ApplyBatchParams { .BindingsBatch = BindingsBatch.Get(), .TargetDataView = InStateMachineInstance.Parameters.GetMutableValue(), };
241 Возвращает ApplyBatch(InContext, ApplyBatchParams)
```

<a id="sym-902107"></a>

## FSceneStateMachine::StopActiveState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateMachine.cpp, строка 244 · function

```
void FSceneStateMachine::StopActiveState(const FSceneStateExecutionContext & InContext,FSceneStateMachineInstance & InInstance) const
```

AST · строки 244–251

```
246 Если (const FSceneState* ActiveState = InContext.GetActiveState(*this))
248   Объявляет — const UE::SceneState::FExecutionScope ExecutionScope(InContext, *this);
249   Вызывает ActiveState->Exit(InContext)
```

<a id="sym-902108"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneState)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-902109"></a>

## USceneStateObject::USceneStateObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 14 · function

```
USceneStateObject::USceneStateObject()
```

AST · строки 14–19

```
16 Записывает в ContextRegistry значение MakeShared<UE::SceneState::FExecutionContextRegistry>()
18 Записывает в EventStream значение CreateDefaultSubobject<USceneStateEventStream>(TEXT("EventStream"))
```

<a id="sym-902110"></a>

## USceneStateObject::GetContextName

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 21 · function

```
FString USceneStateObject::GetContextName() const
```

AST · строки 21–28

```
23 Если (USceneStatePlayer* Player = Cast<USceneStatePlayer>(GetOuter()))
25   Возвращает Player->GetContextName()
27 Возвращает FString()
```

<a id="sym-902111"></a>

## USceneStateObject::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 30 · function

```
UObject * USceneStateObject::GetContextObject() const
```

AST · строки 30–37

```
32 Если (USceneStatePlayer* Player = Cast<USceneStatePlayer>(GetOuter()))
34   Возвращает Player->GetContextObject()
36 Возвращает nullptr
```

<a id="sym-902112"></a>

## USceneStateObject::IsActive

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 39 · function

```
bool USceneStateObject::IsActive() const
```

AST · строки 39–47

```
41 Если (const FSceneState* RootState = GetRootState())
43   Объявляет — const FSceneStateInstance* RootStateInstance = RootExecutionContext.FindStateInstance(*RootState);
44   Возвращает RootStateInstance && RootStateInstance->GetStatus() == UE::SceneState::EExecutionStatus::Running
46 Возвращает false
```

<a id="sym-902113"></a>

## USceneStateObject::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 49 · function

```
void USceneStateObject::Setup()
```

AST · строки 49–65

```
51 Записывает в TemplateData значение nullptr
53 Если (const USceneStateGeneratedClass* GeneratedClass = Cast<USceneStateGeneratedClass>(GetClass()))
55   Записывает в TemplateData значение GeneratedClass->GetTemplateData()
58 Если (!TemplateData)
60   Вызывает UE_LOGF(LogSceneState, Warning, "[%ls] did not find a valid template data object. Scene State will not execute in this instance.", *GetFullName())
61   Завершает вызов без значения
64 Вызывает RootExecutionContext.Setup(this)
```

<a id="sym-902114"></a>

## USceneStateObject::Enter

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 67 · function

```
void USceneStateObject::Enter()
```

AST · строки 67–79

```
69 Если (const FSceneState* RootState = GetRootState())
71   Если (EventStream)
73     Вызывает EventStream->Register()
76   Вызывает ReceiveEnter()
77   Вызывает RootState->Enter(RootExecutionContext)
```

<a id="sym-902115"></a>

## USceneStateObject::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 81 · function

```
void USceneStateObject::Tick(float InDeltaSeconds)
```

AST · строки 81–88

```
83 Если (const FSceneState* RootState = GetRootState())
85   Вызывает ReceiveTick(InDeltaSeconds)
86   Вызывает RootState->Tick(RootExecutionContext, InDeltaSeconds)
```

<a id="sym-902116"></a>

## USceneStateObject::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 90 · function

```
void USceneStateObject::Exit()
```

AST · строки 90–109

```
92 Если (const FSceneState* RootState = GetRootState())
94   Вызывает ReceiveExit()
95   Вызывает RootState->Exit(RootExecutionContext)
98 Если (EventStream)
100   Вызывает EventStream->Unregister()
103 Записывает в TemplateData значение nullptr
104 Вызывает RootExecutionContext.Reset()
106 Ветка препроцессора — #if WITH_EDITOR
107   Вызывает SetDebugger(nullptr)
```

<a id="sym-902117"></a>

## USceneStateObject::GetContextRegistry

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 111 · function

```
TSharedRef<UE::SceneState::FExecutionContextRegistry> USceneStateObject::GetContextRegistry() const
```

Возвращает результат ContextRegistry.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает ContextRegistry.ToSharedRef()
```

<a id="sym-902118"></a>

## USceneStateObject::GetDebugger

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 117 · function

```
TSharedPtr<UE::SceneState::FDebugger> USceneStateObject::GetDebugger() const
```

Возвращает результат DebuggerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает DebuggerWeak.Pin()
```

<a id="sym-902119"></a>

## USceneStateObject::SetDebugger

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 122 · function

```
void USceneStateObject::SetDebugger(const TWeakPtr<UE::SceneState::FDebugger> & InDebuggerWeak)
```

AST · строки 122–134

```
124 Если (InDebuggerWeak == DebuggerWeak)
126   Завершает вызов без значения
129 Если (TSharedPtr<UE::SceneState::FDebugger> Debugger = GetDebugger())
131   Вызывает Debugger->Detach()
133 Записывает в DebuggerWeak значение InDebuggerWeak
```

<a id="sym-902120"></a>

## USceneStateObject::GetWorld

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 137 · function

```
UWorld * USceneStateObject::GetWorld() const
```

AST · строки 137–144

```
139 Если (UObject* Context = GetContextObject())
141   Возвращает Context->GetWorld()
143 Возвращает nullptr
```

<a id="sym-902121"></a>

## USceneStateObject::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 146 · function

```
void USceneStateObject::BeginDestroy()
```

AST · строки 146–151

```
148 Вызывает Super::BeginDestroy()
149 Записывает в TemplateData значение nullptr
150 Вызывает RootExecutionContext.Reset()
```

<a id="sym-902122"></a>

## USceneStateObject::GetRootState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateObject.cpp, строка 153 · function

```
const FSceneState * USceneStateObject::GetRootState() const
```

AST · строки 153–160

```
155 Если (TemplateData)
157   Возвращает TemplateData->GetRootState()
159 Возвращает nullptr
```

<a id="sym-902123"></a>

## USceneStatePlayer::SetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 9 · function

```
void USceneStatePlayer::SetSceneStateClass(TSubclassOf<USceneStateObject> InSceneStateClass)
```

AST · строки 9–42

```
12 Если (RootState && RootState->GetClass() == InSceneStateClass)
14   Вызывает ensure(SceneStateClass == RootState->GetClass())
15   Завершает вызов без значения
18 Объявляет — UObject* TempState = RootState;
20 Объявляет — bool bResult = UE::SceneState::ReplaceObject(TempState, this, InSceneStateClass, TEXT("RootState"), TEXT("SceneStatePlayer"), [](UObject* InOldObject) { if (USceneStateObject* OldSceneState = Cast<USceneStateObject>(InOldObject)) { OldSceneState->Exit(); } });
29 Если (bResult)
31   Записывает в RootState значение Cast<USceneStateObject>(TempState)
32   Если (RootState)
34     Записывает в SceneStateClass значение RootState->GetClass()
35     Вызывает Setup()
37   Иначе
39     Записывает в SceneStateClass значение nullptr
```

<a id="sym-902124"></a>

## USceneStatePlayer::SetSceneStateClass::__anone61722260102

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 22 · function

```
USceneStatePlayer::SetSceneStateClass::__anone61722260102(UObject* InOldObject)
```

Лямбда AST · строки 22–27

```
21 Захват лямбды — []
23 Если (USceneStateObject* OldSceneState = Cast<USceneStateObject>(InOldObject))
25   Вызывает OldSceneState->Exit()
```

<a id="sym-902125"></a>

## USceneStatePlayer::GetContextName

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 44 · function

```
FString USceneStatePlayer::GetContextName() const
```

AST · строки 44–52

```
46 Объявляет — FString ContextName;
47 Если (OnGetContextName(ContextName))
49   Возвращает ContextName
51 Возвращает GetName()
```

<a id="sym-902126"></a>

## USceneStatePlayer::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 54 · function

```
UObject * USceneStatePlayer::GetContextObject() const
```

AST · строки 54–62

```
56 Объявляет — UObject* ContextObject;
57 Если (OnGetContextObject(ContextObject))
59   Возвращает ContextObject
61 Возвращает GetOuter()
```

<a id="sym-902127"></a>

## USceneStatePlayer::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 64 · function

```
void USceneStatePlayer::Setup()
```

AST · строки 64–70

```
66 Если (RootState)
68   Вызывает RootState->Setup()
```

<a id="sym-902128"></a>

## USceneStatePlayer::Begin

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 72 · function

```
void USceneStatePlayer::Begin()
```

AST · строки 72–78

```
74 Если (RootState)
76   Вызывает RootState->Enter()
```

<a id="sym-902129"></a>

## USceneStatePlayer::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 80 · function

```
void USceneStatePlayer::Tick(float InDeltaTime)
```

AST · строки 80–86

```
82 Если (RootState)
84   Вызывает RootState->Tick(InDeltaTime)
```

<a id="sym-902130"></a>

## USceneStatePlayer::End

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 88 · function

```
void USceneStatePlayer::End()
```

AST · строки 88–94

```
90 Если (RootState)
92   Вызывает RootState->Exit()
```

<a id="sym-902131"></a>

## USceneStatePlayer::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePlayer.cpp, строка 97 · function

```
void USceneStatePlayer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 97–105

```
99 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
101 Если (InPropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(USceneStatePlayer, SceneStateClass))
103   Вызывает SetSceneStateClass(SceneStateClass)
```

<a id="sym-902132"></a>

## UE::SceneState::Private::ResolvePropertyInternal

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePropertyUtils.cpp, строка 15 · function

```
bool UE::SceneState::Private::ResolvePropertyInternal(const FSceneStateExecutionContext & InContext,const FSceneStatePropertyReference & InPropertyReference,FResolvePropertyResult & OutResult)
```

AST · строки 15–40

```
17 Объявляет — const FSceneStateBindingCollection& BindingCollection = InContext.GetBindingCollection();
19 Объявляет — const FSceneStateBindingResolvedReference* ResolvedReference = BindingCollection.FindResolvedReference(InPropertyReference);
20 Если (!ResolvedReference || !ResolvedReference->SourceLeafProperty)
22   Возвращает false
25 Объявляет — const FPropertyBindingDataView SourceDataView = InContext.FindDataView(ResolvedReference->SourceDataHandle);
26 Если (!SourceDataView.IsValid())
28   Возвращает false
31 Объявляет — uint8* const ValuePtr = BindingCollection.ResolveProperty(*ResolvedReference, SourceDataView);
32 Если (!ValuePtr)
34   Возвращает false
37 Записывает в OutResult.ValuePtr значение ValuePtr
38 Записывает в OutResult.ResolvedReference значение ResolvedReference
39 Возвращает true
```

<a id="sym-902133"></a>

## UE::SceneState::ResolveProperty

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStatePropertyUtils.cpp, строка 44 · function

```
bool UE::SceneState::ResolveProperty(const FSceneStateExecutionContext & InContext,const FSceneStatePropertyReference & InPropertyReference,FResolvePropertyResult & OutResult)
```

AST · строки 44–73

```
46 Объявляет — FResolvePropertyResult Result;
47 Если (!Private::ResolvePropertyInternal(InContext, InPropertyReference, Result))
49   Возвращает false
52 Объявляет — constexpr int32 MaxIterations = 100;
53 Объявляет — int32 IterationCount = 0;
56 Цикл с условием — while (IsPropertyReference(Result.ResolvedReference->SourceLeafProperty))
59   Если (!ensureMsgf(++IterationCount <= MaxIterations, TEXT("Resolve Property Reference failed as it hit the iteration limit. Could this be a reference loop?")))
61     Возвращает false
64   Объявляет — const FSceneStatePropertyReference& SourcePropertyReference = *reinterpret_cast<FSceneStatePropertyReference*>(Result.ValuePtr);
65   Если (!Private::ResolvePropertyInternal(InContext, SourcePropertyReference, Result))
67     Возвращает false
71 Записывает в OutResult значение MoveTemp(Result)
72 Возвращает true
```

<a id="sym-902134"></a>

## FSceneStateRange::MakeBeginEndRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateRange.cpp, строка 5 · function

```
FSceneStateRange FSceneStateRange::MakeBeginEndRange(uint16 InBegin,uint16 InEnd)
```

AST · строки 5–16

```
7 Если (InBegin == InvalidIndex || InEnd == InvalidIndex || InBegin >= InEnd)
9   Возвращает FSceneStateRange()
12 Объявляет — FSceneStateRange Range;
13 Записывает в Range.Index значение InBegin
14 Записывает в Range.Count значение InEnd - InBegin
15 Возвращает Range
```

<a id="sym-902135"></a>

## UE::SceneState::FReentryGuard::FReentryGuard

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateReentryGuard.cpp, строка 11 · function

```
UE::SceneState::FReentryGuard::FReentryGuard(const FReentryHandle & InCurrent,const FSceneStateExecutionContext & InContext)
```

AST · строки 11–23

```
12 Инициализирует — : Reference(InCurrent) , Original(InCurrent)
15 Ветка препроцессора — #if !NO_LOGGING
16   Если (IsReentry())
18     Вызывает UE_LOGF(LogSceneState, Error, "[%ls] Re-entry detected!", *InContext.GetExecutionContextName())
19     Вызывает FDebug::DumpStackTraceToLog(TEXT("=== FSceneStateReentryGuard::DumpStackTrace(): ==="), ELogVerbosity::Error)
22 Записывает в Reference.bValue значение true
```

<a id="sym-902136"></a>

## UE::SceneState::FReentryGuard::~FReentryGuard

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateReentryGuard.cpp, строка 25 · function

```
UE::SceneState::FReentryGuard::~FReentryGuard()
```

Выполняет присваивание Reference.bValue из Original.bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 25–28

```
27 Записывает в Reference.bValue значение Original.bValue
```

<a id="sym-902137"></a>

## UE::SceneState::FReentryGuard::IsReentry

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateReentryGuard.cpp, строка 30 · function

```
bool UE::SceneState::FReentryGuard::IsReentry() const
```

AST · строки 30–33

```
32 Возвращает Original.bValue
```

<a id="sym-902138"></a>

## USceneStateSchema::IsTaskStructAllowed

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateSchema.cpp, строка 7 · function

```
bool USceneStateSchema::IsTaskStructAllowed(TSubScriptStructOf<FSceneStateTask> InTaskStruct) const
```

Возвращает результат OnIsTaskStructAllowed с аргументами InTaskStruct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает OnIsTaskStructAllowed(InTaskStruct)
```

<a id="sym-902139"></a>

## USceneStateSchema::IsTaskAssetAllowed

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateSchema.cpp, строка 12 · function

```
bool USceneStateSchema::IsTaskAssetAllowed(const FAssetData & InTaskAsset) const
```

Возвращает результат OnIsTaskAssetAllowed с аргументами InTaskAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает OnIsTaskAssetAllowed(InTaskAsset)
```

<a id="sym-902140"></a>

## USceneStateSchema::GetContextObjectClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateSchema.cpp, строка 18 · function

```
TSubclassOf<UObject> USceneStateSchema::GetContextObjectClass() const
```

AST · строки 18–25

```
20 Если (!ContextObjectClass)
22   Записывает в ContextObjectClass значение OnGetContextObjectClass()
24 Возвращает ContextObjectClass
```

<a id="sym-902141"></a>

## USceneStateTemplateData::GetRootState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 14 · function

```
const FSceneState * USceneStateTemplateData::GetRootState() const
```

AST · строки 14–21

```
16 Если (States.IsValidIndex(RootStateIndex))
18   Возвращает &States[RootStateIndex]
20 Возвращает nullptr
```

<a id="sym-902142"></a>

## USceneStateTemplateData::FindStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 23 · function

```
const FSceneStateMachine * USceneStateTemplateData::FindStateMachine(const FGuid & InStateMachineId) const
```

AST · строки 23–31

```
25 Объявляет — const uint16* StateMachineIndex = StateMachineIdToIndex.Find(InStateMachineId);
26 Если (StateMachineIndex && StateMachines.IsValidIndex(*StateMachineIndex))
28   Возвращает &StateMachines[*StateMachineIndex]
30 Возвращает nullptr
```

<a id="sym-902143"></a>

## USceneStateTemplateData::FindDataStruct

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 33 · function

```
const UStruct * USceneStateTemplateData::FindDataStruct(const UClass * InOwnerClass,const FSceneStateBindingDataHandle & InDataHandle)
```

AST · строки 33–85

```
35 Объявляет — const uint16 DataIndex = InDataHandle.GetDataIndex();
36 Объявляет — const uint16 DataSubIndex = InDataHandle.GetDataSubIndex();
38 Если (InDataHandle.IsExternalDataType())
41   Возвращает nullptr
44 Объявляет — const ESceneStateDataType DataType = static_cast<ESceneStateDataType>(InDataHandle.GetDataType());
46 Выбор ветви — switch (DataType)
48   Ветка ESceneStateDataType::Root
49     Возвращает InOwnerClass
51   Ветка ESceneStateDataType::Task
52     Возвращает TaskInstances[DataIndex].GetScriptStruct()
54   Ветка ESceneStateDataType::EventHandler
55     Возвращает EventHandlers[DataIndex].GetEventSchemaHandle().GetEventStruct()
57   Ветка ESceneStateDataType::TaskExtension
58     Если (const FSceneStateTask* Task = Tasks[DataIndex].GetPtr<const FSceneStateTask>())
60       Если (const FSceneStateTaskBindingExtension* BindingExtension = Task->GetBindingExtension())
62         Объявляет — FStructView DataView;
63         Если (BindingExtension->FindDataByIndex(TaskInstances[DataIndex], DataSubIndex, DataView))
65           Возвращает DataView.GetScriptStruct()
69     Выходит из ближайшего цикла или switch — break;
71   Ветка ESceneStateDataType::Transition
72     Возвращает TransitionParameters[DataIndex].GetPropertyBagStruct()
74   Ветка ESceneStateDataType::StateMachine
75     Возвращает StateMachines[DataIndex].GetParametersStruct()
77   Ветка ESceneStateDataType::Function
78     Возвращает FunctionInstances[DataIndex].GetScriptStruct()
80   Ветка ESceneStateDataType::State
81     Возвращает States[DataIndex].GetParametersStruct()
84 Возвращает nullptr
```

<a id="sym-902144"></a>

## USceneStateTemplateData::ResolveBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 87 · function

```
void USceneStateTemplateData::ResolveBindings(const UClass * InOwnerClass)
```

AST · строки 87–103

```
89 Вызывает UE::SceneState::PatchBindingCollection( { .BindingCollection = BindingCollection, .FindDataStructFunctor = [This=this, InOwnerClass](const FSceneStateBindingDataHandle& InDataHandle)->const UStruct* { return This->FindDataStruct(InOwnerClass, InDataHandle); } })
99 Если (!BindingCollection.ResolvePaths())
101   Вызывает UE_LOGF(LogSceneState, Warning, "Failed to resolve bindings. Try compiling the template data again.")
```

<a id="sym-902145"></a>

## USceneStateTemplateData::ResolveBindings::__anonb2082a8f0102

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 93 · function

```
const UStruct * USceneStateTemplateData::ResolveBindings::__anonb2082a8f0102(const FSceneStateBindingDataHandle& InDataHandle)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [This=this, InOwnerClass]
94 Возвращает This->FindDataStruct(InOwnerClass, InDataHandle)
```

<a id="sym-902146"></a>

## USceneStateTemplateData::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 105 · function

```
void USceneStateTemplateData::Link(const UClass * InOwnerClass)
```

AST · строки 105–122

```
107 Перебор — for (TEnumerateRef<FSceneStateTransition> Transition : EnumerateRange(Transitions))
109   Если (TransitionLinks.IsValidIndex(Transition.GetIndex()))
111     Вызывает Transition->Link(TransitionLinks[Transition.GetIndex()], InOwnerClass)
115 Перебор — for (TEnumerateRef<FSceneStateConduit> Conduit : EnumerateRange(Conduits))
117   Если (ConduitLinks.IsValidIndex(Conduit.GetIndex()))
119     Вызывает Conduit->Link(ConduitLinks[Conduit.GetIndex()], InOwnerClass)
```

<a id="sym-902147"></a>

## USceneStateTemplateData::Reset

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 124 · function

```
void USceneStateTemplateData::Reset()
```

AST · строки 124–151

```
126 Вызывает Tasks.Reset()
127 Вызывает TaskPrerequisites.Reset()
128 Вызывает TaskInstances.Reset()
129 Вызывает Functions.Reset()
130 Вызывает FunctionInstances.Reset()
131 Вызывает States.Reset()
132 Вызывает Conduits.Reset()
133 Вызывает ConduitLinks.Reset()
134 Вызывает EventHandlers.Reset()
135 Вызывает Transitions.Reset()
136 Вызывает TransitionLinks.Reset()
137 Вызывает TransitionParameters.Reset()
138 Вызывает StateMachines.Reset()
139 Вызывает BindingCollection.Reset()
140 Вызывает StateMachineIdToIndex.Reset()
142 Ветка препроцессора — #if WITH_EDITOR
143   Вызывает TaskMetadata.Reset()
144   Вызывает FunctionMetadata.Reset()
145   Вызывает StateMetadata.Reset()
146   Вызывает TransitionMetadata.Reset()
147   Вызывает StateNodeToIndex.Reset()
148   Вызывает StateMachineGraphToIndex.Reset()
149   Вызывает TaskNodeToIndex.Reset()
```

<a id="sym-902148"></a>

## USceneStateTemplateData::FindStateFromNode

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 154 · function

```
const FSceneState * USceneStateTemplateData::FindStateFromNode(FObjectKey InStateNode) const
```

AST · строки 154–162

```
156 Объявляет — const uint16* StateIndex = StateNodeToIndex.Find(InStateNode);
157 Если (StateIndex && States.IsValidIndex(*StateIndex))
159   Возвращает &States[*StateIndex]
161 Возвращает nullptr
```

<a id="sym-902149"></a>

## USceneStateTemplateData::FindTaskFromNode

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 164 · function

```
const FSceneStateTask * USceneStateTemplateData::FindTaskFromNode(FObjectKey InTaskNode) const
```

AST · строки 164–172

```
166 Объявляет — const uint16* TaskIndex = TaskNodeToIndex.Find(InTaskNode);
167 Если (TaskIndex && Tasks.IsValidIndex(*TaskIndex))
169   Возвращает Tasks[*TaskIndex].GetPtr<const FSceneStateTask>()
171 Возвращает nullptr
```

<a id="sym-902150"></a>

## USceneStateTemplateData::ForEachStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 174 · function

```
void USceneStateTemplateData::ForEachStateInstance(const TSharedRef<UE::SceneState::FExecutionContextRegistry> & InContextRegistry,FObjectKey InStateNode,TFunctionRef<void (const FSceneStateInstance &)> InFunctor) const
```

AST · строки 174–176

```
175 Пустое тело функции.
```

<a id="sym-902151"></a>

## USceneStateTemplateData::ForEachTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 178 · function

```
void USceneStateTemplateData::ForEachTaskStatus(const TSharedRef<UE::SceneState::FExecutionContextRegistry> & InContextRegistry,uint16 InTaskIndex,TFunctionRef<void (UE::SceneState::EExecutionStatus)> InFunctor) const
```

AST · строки 178–195

```
180 Если (!Tasks.IsValidIndex(InTaskIndex))
182   Завершает вызов без значения
185 Объявляет — const FSceneStateTask& Task = Tasks[InTaskIndex].Get<const FSceneStateTask>();
186 Вызывает InContextRegistry->ForEachExecutionContext( [&Task, &InFunctor](const FSceneStateExecutionContext& InExecutionContext) { const TOptional<UE::SceneState::EExecutionStatus> TaskStatus = InExecutionContext.GetTaskStatus(Task); if (TaskStatus.IsSet()) { InFunctor(*TaskStatus); } })
```

<a id="sym-902152"></a>

## USceneStateTemplateData::ForEachTaskStatus::__anonb2082a8f0202

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 188 · function

```
USceneStateTemplateData::ForEachTaskStatus::__anonb2082a8f0202(const FSceneStateExecutionContext& InExecutionContext)
```

Лямбда AST · строки 188–194

```
187 Захват лямбды — [&Task, &InFunctor]
189 Объявляет — const TOptional<UE::SceneState::EExecutionStatus> TaskStatus = InExecutionContext.GetTaskStatus(Task);
190 Если (TaskStatus.IsSet())
192   Вызывает InFunctor(*TaskStatus)
```

<a id="sym-902153"></a>

## USceneStateTemplateData::ForEachTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 197 · function

```
void USceneStateTemplateData::ForEachTaskInstance(const TSharedRef<UE::SceneState::FExecutionContextRegistry> & InContextRegistry,FObjectKey InTaskNode,TFunctionRef<void (const FSceneStateTaskInstance &)> InFunctor) const
```

AST · строки 197–199

```
198 Пустое тело функции.
```

<a id="sym-902154"></a>

## USceneStateTemplateData::OnObjectsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 201 · function

```
void USceneStateTemplateData::OnObjectsReinstanced(const UClass * InOwnerClass,const TMap<UObject *,UObject * > & InReplacementMap)
```

AST · строки 201–225

```
203 Объявляет — TSet<const UStruct*> Structs;
204 Вызывает Structs.Reserve(InReplacementMap.Num())
206 Объявляет — bool bRequiresResolve = false;
208 Перебор — for (const TPair<UObject*, UObject*>& Pair : InReplacementMap)
210   Если (const UObject* Replacement = Pair.Value)
212     Если (Replacement->IsIn(InOwnerClass))
214       Записывает в bRequiresResolve значение true
215       Выходит из ближайшего цикла или switch — break;
217     Вызывает Structs.Add(Replacement->GetClass())
221 Если (bRequiresResolve || BindingCollection.ContainsAnyStruct(Structs))
223   Вызывает ResolveBindings(InOwnerClass)
```

<a id="sym-902155"></a>

## USceneStateTemplateData::OnStructsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateTemplateData.cpp, строка 227 · function

```
void USceneStateTemplateData::OnStructsReinstanced(const UClass * InOwnerClass,const UUserDefinedStruct & InStruct)
```

AST · строки 227–236

```
229 Объявляет — TSet<const UStruct*> Structs;
230 Вызывает Structs.Add(&InStruct)
232 Если (BindingCollection.ContainsAnyStruct(Structs))
234   Вызывает ResolveBindings(InOwnerClass)
```

<a id="sym-902156"></a>

## UE::SceneState::GetStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 22 · function

```
TArray<FStructView> UE::SceneState::GetStructViews(FInstancedStructContainer & InStructContainer,FSceneStateRange InRange)
```

AST · строки 22–47

```
24 Если (InRange.Count == 0)
26   Возвращает {}
29 Если (!InStructContainer.IsValidIndex(InRange.Index) || !InStructContainer.IsValidIndex(InRange.GetLastIndex()))
31   Вызывает UE_LOGF(LogSceneState, Error, "GetStructViews failed. Range [%d, %d] out of bounds. Struct Container Num: %d" , InRange.Index , InRange.GetLastIndex() , InStructContainer.Num())
35   Возвращает {}
38 Объявляет — TArray<FStructView> StructViews;
39 Вызывает StructViews.Reserve(InRange.Count)
41 Цикл — for (int32 Index = InRange.Index; Index <= InRange.GetLastIndex(); ++Index)
43   Вызывает StructViews.Add(InStructContainer[Index])
46 Возвращает StructViews
```

<a id="sym-902157"></a>

## UE::SceneState::GetStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 49 · function

```
TArray<FStructView> UE::SceneState::GetStructViews(FInstancedStructContainer & InStructContainer)
```

AST · строки 49–55

```
51 Объявляет — FSceneStateRange Range;
52 Записывает в Range.Index значение 0
53 Записывает в Range.Count значение InStructContainer.Num()
54 Возвращает GetStructViews(InStructContainer, Range)
```

<a id="sym-902158"></a>

## UE::SceneState::GetConstStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 57 · function

```
TArray<FConstStructView> UE::SceneState::GetConstStructViews(const FInstancedStructContainer & InStructContainer,FSceneStateRange InRange)
```

AST · строки 57–61

```
59 Объявляет — FInstancedStructContainer& StructContainer = const_cast<FInstancedStructContainer&>(InStructContainer);
60 Возвращает TArray<FConstStructView>(GetStructViews(StructContainer, InRange))
```

<a id="sym-902159"></a>

## UE::SceneState::GetConstStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 63 · function

```
TArray<FConstStructView> UE::SceneState::GetConstStructViews(const FInstancedStructContainer & InStructContainer)
```

AST · строки 63–69

```
65 Объявляет — FSceneStateRange Range;
66 Записывает в Range.Index значение 0
67 Записывает в Range.Count значение InStructContainer.Num()
68 Возвращает GetConstStructViews(InStructContainer, Range)
```

<a id="sym-902160"></a>

## UE::SceneState::IsValidRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 71 · function

```
bool UE::SceneState::IsValidRange(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd)
```

AST · строки 71–74

```
73 Возвращает InBegin.IsValid() && InEnd.IsValid() && InBegin.Get() < InEnd.Get()
```

<a id="sym-902161"></a>

## UE::SceneState::ApplyBatch

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 76 · function

```
bool UE::SceneState::ApplyBatch(const FSceneStateExecutionContext & InContext,const FApplyBatchParams & InParams)
```

AST · строки 76–114

```
78 Объявляет — const FPropertyBindingIndex16 BindingsBatch(InParams.BindingsBatch);
79 Если (!BindingsBatch.IsValid())
82   Возвращает false
85 Объявляет — const FSceneStateBindingCollection& BindingCollection = InContext.GetBindingCollection();
87 Объявляет — bool bResult = true;
89 Объявляет — const FPropertyBindingCopyInfoBatch& Batch = BindingCollection.GetBatch(BindingsBatch);
90 Вызывает check(InParams.TargetDataView.GetStruct() == Batch.TargetStruct.Get().Struct)
93 Если (UE::SceneState::IsValidRange(Batch.PropertyFunctionsBegin, Batch.PropertyFunctionsEnd))
95   Объявляет — const FSceneStateRange FunctionRange = FSceneStateRange::MakeBeginEndRange(Batch.PropertyFunctionsBegin.Get(), Batch.PropertyFunctionsEnd.Get());
97   Цикл — for (uint16 FunctionIndex = FunctionRange.Index; FunctionIndex <= FunctionRange.GetLastIndex(); ++FunctionIndex)
99     Если (const FSceneStateFunction* Function = InContext.FindFunction(FunctionIndex).GetPtr<const FSceneStateFunction>())
101       Объявляет — FStructView FunctionInstance = InContext.FindFunctionInstance(FunctionIndex);
102       Вызывает Function->Execute(InContext, FunctionInstance)
107 Перебор — for (const FPropertyBindingCopyInfo& Copy : BindingCollection.GetBatchCopies(Batch))
109   Объявляет — const FPropertyBindingDataView SourceView = InContext.FindDataView(Copy.SourceDataHandle.Get<FSceneStateBindingDataHandle>());
110   Обновляет bResult операцией &= с BindingCollection.CopyProperty(Copy, SourceView, InParams.TargetDataView)
113 Возвращает bResult
```

<a id="sym-902162"></a>

## UE::SceneState::ResolveVisitedPath

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 116 · function

```
void * UE::SceneState::ResolveVisitedPath(const UScriptStruct * InRootObject,void * InRootData,const FPropertyVisitorPath & InPath)
```

Возвращает результат PropertyVisitorHelpers::ResolveVisitedPath с аргументами InRootObject, InRootData, InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает PropertyVisitorHelpers::ResolveVisitedPath(InRootObject, InRootData, InPath)
```

<a id="sym-902163"></a>

## UE::SceneState::DiscardObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 121 · function

```
void UE::SceneState::DiscardObject(UObject * InObjectToDiscard)
```

AST · строки 121–130

```
123 Если (InObjectToDiscard)
125   Объявляет — UObject* NewOuter = GetTransientPackage();
126   Объявляет — FName UniqueName = MakeUniqueObjectName(NewOuter, InObjectToDiscard->GetClass(), *(TEXT("TRASH_") + InObjectToDiscard->GetName()));
127   Вызывает InObjectToDiscard->Rename(*UniqueName.ToString(), NewOuter, REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
128   Вызывает InObjectToDiscard->MarkAsGarbage()
```

<a id="sym-902164"></a>

## UE::SceneState::DiscardObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 132 · function

```
UObject * UE::SceneState::DiscardObject(UObject * InOuter,const TCHAR * InObjectName,TFunctionRef<void (UObject *)> InOnPreDiscardOldObject)
```

AST · строки 132–140

```
134 Если (UObject* OldObject = StaticFindObject(UObject::StaticClass(), InOuter, InObjectName))
136   Вызывает InOnPreDiscardOldObject(OldObject)
137   Вызывает DiscardObject(OldObject)
139 Возвращает nullptr
```

<a id="sym-902165"></a>

## UE::SceneState::ReplaceObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 142 · function

```
bool UE::SceneState::ReplaceObject(UObject * & InOutObject,UObject * InOuter,UClass * InClass,const TCHAR * InObjectName,const TCHAR * InContextName,TFunctionRef<void (UObject *)> InOnPreDiscardOldObject)
```

AST · строки 142–201

```
149 Если (!InOuter)
151   Вызывает UE_LOGF(LogSceneState, Error, "ReplaceObjectSafe did not take place (Context: %ls). Outer is invalid.", InContextName)
152   Возвращает false
155 Если (!InObjectName)
157   Вызывает UE_LOGF(LogSceneState, Error, "ReplaceObjectSafe did not take place (Context: %ls). Object Name is invalid.", InContextName)
158   Возвращает false
161 Если (InOutObject && InOutObject->GetName() != InObjectName)
163   Вызывает UE_LOGF(LogSceneState, Error, "ReplaceObjectSafe did not take place (Context: %ls). Object Name '%ls' does not match existing object name '%ls'." , InContextName , InObjectName , *InOutObject->GetName())
167   Возвращает false
170 Если (InOutObject && InClass && InOutObject->GetClass() == InClass)
172   Вызывает UE_LOGF(LogSceneState, Log, "ReplaceObjectSafe did not take place (Context: %ls). '%ls' (%p) as is already of class %ls." , InContextName , *InOutObject->GetName() , InOutObject , *InClass->GetName())
177   Возвращает false
180 Объявляет — EObjectFlags MaskedOuterFlags = InOuter->GetMaskedFlags(RF_PropagateToSubObjects);
182 Объявляет — UObject* OldObject = DiscardObject(InOuter, InObjectName, InOnPreDiscardOldObject);
184 Если (InClass)
186   Записывает в InOutObject значение NewObject<UObject>(InOuter, InClass, InObjectName, MaskedOuterFlags)
188   Если (OldObject && GEngine)
190     Объявляет — TMap<UObject*, UObject*> ReplacementMap;
191     Вызывает ReplacementMap.Add(OldObject, InOutObject)
192     Вызывает GEngine->NotifyToolsOfObjectReplacement(ReplacementMap)
195 Иначе
197   Записывает в InOutObject значение nullptr
200 Возвращает true
```

<a id="sym-902166"></a>

## UE::SceneState::Editor::StructHasMetaData

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 207 · function

```
bool UE::SceneState::Editor::StructHasMetaData(const UStruct * InStruct,FName InMetaData,bool bInIncludeSuperStructs)
```

AST · строки 207–210

```
209 Возвращает InStruct && StructHasAnyMetaData(InStruct, MakeArrayView(&InMetaData, 1), bInIncludeSuperStructs)
```

<a id="sym-902167"></a>

## UE::SceneState::Editor::StructHasAnyMetaData

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/SceneStateUtils.cpp, строка 212 · function

```
bool UE::SceneState::Editor::StructHasAnyMetaData(const UStruct * InStruct,TConstArrayView<FName> InMetaData,bool bInIncludeSuperStructs)
```

AST · строки 212–229

```
214 Цикл — for (const UStruct* Struct = InStruct; Struct; Struct = Struct->GetSuperStruct())
216   Перебор — for (const FName& MetaData : InMetaData)
218     Если (Struct->HasMetaData(MetaData))
220       Возвращает true
223   Если (!bInIncludeSuperStructs)
225     Возвращает false
228 Возвращает false
```

<a id="sym-902168"></a>

## USceneStateBlueprintableTask::GetRootState

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTask.cpp, строка 13 · function

```
USceneStateObject * USceneStateBlueprintableTask::GetRootState() const
```

AST · строки 13–16

```
15 Возвращает Cast<USceneStateObject>(GetOuter())
```

<a id="sym-902169"></a>

## USceneStateBlueprintableTask::GetExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTask.cpp, строка 18 · function

```
const FSceneStateExecutionContext & USceneStateBlueprintableTask::GetExecutionContext() const
```

Границы Ctags · строки 18–25

```
20 Если (const FSceneStateExecutionContext* ExecutionContext = TaskExecutionContext.GetExecutionContext())
22   Возвращает *ExecutionContext
24 Возвращает FSceneStateExecutionContext::InvalidContext
```

<a id="sym-902170"></a>

## USceneStateBlueprintableTask::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTask.cpp, строка 27 · function

```
UObject * USceneStateBlueprintableTask::GetContextObject() const
```

AST · строки 27–34

```
29 Если (USceneStateObject* RootState = GetRootState())
31   Возвращает RootState->GetContextObject()
33 Возвращает nullptr
```

<a id="sym-902171"></a>

## USceneStateBlueprintableTask::GetEventStream

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTask.cpp, строка 36 · function

```
USceneStateEventStream * USceneStateBlueprintableTask::GetEventStream() const
```

AST · строки 36–43

```
38 Если (USceneStateObject* RootState = GetRootState())
40   Возвращает RootState->GetEventStream()
42 Возвращает nullptr
```

<a id="sym-902172"></a>

## USceneStateBlueprintableTask::FinishTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTask.cpp, строка 45 · function

```
void USceneStateBlueprintableTask::FinishTask()
```

Передаёт управление TaskExecutionContext.FinishTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает TaskExecutionContext.FinishTask()
```

<a id="sym-902173"></a>

## USceneStateBlueprintableTask::FindEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTask.cpp, строка 50 · function

```
bool USceneStateBlueprintableTask::FindEventHandlerId(const FSceneStateEventSchemaHandle & InEventSchemaHandle,FGuid & OutHandlerId) const
```

AST · строки 50–76

```
52 Объявляет — const FSceneStateTask* Task = TaskExecutionContext.GetTask().GetPtr<const FSceneStateTask>();
53 Если (!Task || Task->GetParentStateIndex() == FSceneStateRange::InvalidIndex)
55   Возвращает false
58 Объявляет — const FSceneStateExecutionContext& ExecutionContext = GetExecutionContext();
60 Объявляет — const FSceneState* State = ExecutionContext.GetState(Task->GetParentStateIndex());
61 Если (!State)
63   Возвращает false
66 Перебор — for (const FSceneStateEventHandler& EventHandler : ExecutionContext.GetEventHandlers(*State))
68   Если (EventHandler.GetEventSchemaHandle() == InEventSchemaHandle)
70     Записывает в OutHandlerId значение EventHandler.GetHandlerId()
71     Возвращает true
75 Возвращает false
```

<a id="sym-902174"></a>

## USceneStateBlueprintableTask::GetWorld

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTask.cpp, строка 78 · function

```
UWorld * USceneStateBlueprintableTask::GetWorld() const
```

AST · строки 78–85

```
80 Если (UObject* Context = GetContextObject())
82   Возвращает Context->GetWorld()
84 Возвращает nullptr
```

<a id="sym-902175"></a>

## FSceneStateBlueprintableTaskWrapper::FSceneStateBlueprintableTaskWrapper

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 10 · function

```
FSceneStateBlueprintableTaskWrapper::FSceneStateBlueprintableTaskWrapper()
```

Передаёт управление SetFlags с аргументами ESceneStateTaskFlags::Ticks. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает SetFlags(ESceneStateTaskFlags::Ticks)
```

<a id="sym-902176"></a>

## FSceneStateBlueprintableTaskWrapper::SetTaskClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 15 · function

```
bool FSceneStateBlueprintableTaskWrapper::SetTaskClass(TSubclassOf<USceneStateBlueprintableTask> InTaskClass)
```

AST · строки 15–24

```
17 Если (TaskClass == InTaskClass)
19   Возвращает false
22 Записывает в TaskClass значение InTaskClass
23 Возвращает true
```

<a id="sym-902177"></a>

## FSceneStateBlueprintableTaskWrapper::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 27 · function

```
const UScriptStruct * FSceneStateBlueprintableTaskWrapper::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-902178"></a>

## FSceneStateBlueprintableTaskWrapper::OnBuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 32 · function

```
void FSceneStateBlueprintableTaskWrapper::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 32–39

```
34 Если (TaskClass)
36   Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
37   Записывает в Instance.Task значение NewObject<USceneStateBlueprintableTask>(InOuter, TaskClass)
```

<a id="sym-902179"></a>

## FSceneStateBlueprintableTaskWrapper::OnSetup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 42 · function

```
void FSceneStateBlueprintableTaskWrapper::OnSetup(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 42–49

```
44 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
45 Если (Instance.Task)
47   Записывает в Instance.Task->TaskExecutionContext значение UE::SceneState::FTaskExecutionContext(*this, InContext)
```

<a id="sym-902180"></a>

## FSceneStateBlueprintableTaskWrapper::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 51 · function

```
void FSceneStateBlueprintableTaskWrapper::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 51–58

```
53 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
54 Если (Instance.Task)
56   Вызывает Instance.Task->ReceiveStart()
```

<a id="sym-902181"></a>

## FSceneStateBlueprintableTaskWrapper::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 60 · function

```
void FSceneStateBlueprintableTaskWrapper::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

AST · строки 60–67

```
62 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
63 Если (Instance.Task)
65   Вызывает Instance.Task->ReceiveTick(InDeltaSeconds)
```

<a id="sym-902182"></a>

## FSceneStateBlueprintableTaskWrapper::OnStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateBlueprintableTaskWrapper.cpp, строка 69 · function

```
void FSceneStateBlueprintableTaskWrapper::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

AST · строки 69–77

```
71 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
72 Если (Instance.Task)
74   Вызывает Instance.Task->ReceiveStop(InStopReason)
75   Записывает в Instance.Task значение nullptr
```

<a id="sym-902183"></a>

## FSceneStateMachineTask::FSceneStateMachineTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 8 · function

```
FSceneStateMachineTask::FSceneStateMachineTask()
```

Передаёт управление SetFlags с аргументами ESceneStateTaskFlags::Ticks | ESceneStateTaskFlags::HasBindingExtension. Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает SetFlags(ESceneStateTaskFlags::Ticks | ESceneStateTaskFlags::HasBindingExtension)
```

<a id="sym-902184"></a>

## FSceneStateMachineTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 14 · function

```
const UScriptStruct * FSceneStateMachineTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-902185"></a>

## FSceneStateMachineTask::OnBuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 19 · function

```
void FSceneStateMachineTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 19–27

```
21 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
23 Объявляет — const FGuid OldParametersId = Instance.ParametersId;
24 Записывает в Instance.ParametersId значение FGuid::NewGuid()
26 Вызывает UE::SceneState::HandleStructIdChanged(*InOuter, OldParametersId, Instance.ParametersId)
```

<a id="sym-902186"></a>

## FSceneStateMachineTask::OnGetBindingExtension

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 30 · function

```
const FSceneStateTaskBindingExtension * FSceneStateMachineTask::OnGetBindingExtension() const
```

Применяет унарный оператор & к Binding и возвращает результат.

AST · строки 30–33

```
32 Возвращает &Binding
```

<a id="sym-902187"></a>

## FSceneStateMachineTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 35 · function

```
void FSceneStateMachineTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 35–63

```
37 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
39 Объявляет — const FSceneStateMachine* StateMachine = InContext.GetStateMachine(Instance.TargetId);
40 Если (!StateMachine)
42   Завершает вызов без значения
45 Вызывает Instance.ExecutionContext.Setup(InContext)
47 Вызывает StateMachine->Setup(Instance.ExecutionContext)
49 Объявляет — FSceneStateMachineInstance* StateMachineInstance = Instance.ExecutionContext.FindStateMachineInstance(*StateMachine);
50 Если (!StateMachineInstance)
52   Вызывает Finish(InContext, InTaskInstance)
53   Завершает вызов без значения
56 Записывает в StateMachineInstance->Parameters значение Instance.Parameters
57 Вызывает StateMachine->Start(Instance.ExecutionContext)
59 Если (IsStateMachineFinished(Instance.ExecutionContext, *StateMachine))
61   Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-902188"></a>

## FSceneStateMachineTask::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 65 · function

```
void FSceneStateMachineTask::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

AST · строки 65–84

```
67 Объявляет — const FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
69 Объявляет — const FSceneStateMachine* StateMachine = InContext.GetStateMachine(Instance.TargetId);
70 Если (!StateMachine)
73   Вызывает Finish(InContext, InTaskInstance)
74   Завершает вызов без значения
77 Вызывает StateMachine->Tick(Instance.ExecutionContext, InDeltaSeconds)
79 Если (IsStateMachineFinished(Instance.ExecutionContext, *StateMachine))
82   Вызывает Finish(InContext, InTaskInstance)
```

<a id="sym-902189"></a>

## FSceneStateMachineTask::OnStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 86 · function

```
void FSceneStateMachineTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

AST · строки 86–98

```
88 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
90 Объявляет — const FSceneStateMachine* StateMachine = InContext.GetStateMachine(Instance.TargetId);
91 Если (!StateMachine)
93   Завершает вызов без значения
96 Вызывает StateMachine->Stop(Instance.ExecutionContext)
97 Вызывает Instance.ExecutionContext.Reset()
```

<a id="sym-902190"></a>

## FSceneStateMachineTask::IsStateMachineFinished

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTask.cpp, строка 100 · function

```
bool FSceneStateMachineTask::IsStateMachineFinished(const FSceneStateExecutionContext & InContext,const FSceneStateMachine & InStateMachine) const
```

AST · строки 100–104

```
102 Объявляет — const FSceneStateMachineInstance* StateMachineInstance = InContext.FindStateMachineInstance(InStateMachine);
103 Возвращает !StateMachineInstance || StateMachineInstance->Status == UE::SceneState::EExecutionStatus::Finished
```

<a id="sym-902191"></a>

## FSceneStateMachineTaskBinding::VisitBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTaskBinding.cpp, строка 7 · function

```
void FSceneStateMachineTaskBinding::VisitBindingDescs(FStructView InTaskInstance,TFunctionRef<void (const UE::SceneState::FTaskBindingDesc &)> InFunctor) const
```

AST · строки 7–22

```
9 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
11 Если (Instance.Parameters.IsValid())
13   Объявляет — UE::SceneState::FTaskBindingDesc BindingDesc;
15   Записывает в BindingDesc.Id значение Instance.ParametersId
16   Записывает в BindingDesc.Name значение TEXT("State Machine Task Parameters")
17   Записывает в BindingDesc.DataView значение Instance.Parameters.GetMutableValue()
18   Записывает в BindingDesc.DataIndex значение PARAMETERS_DATA_INDEX
20   Вызывает InFunctor(BindingDesc)
```

<a id="sym-902192"></a>

## FSceneStateMachineTaskBinding::SetBindingBatch

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTaskBinding.cpp, строка 24 · function

```
void FSceneStateMachineTaskBinding::SetBindingBatch(uint16 InDataIndex,uint16 InBatchIndex)
```

AST · строки 24–30

```
26 Если (InDataIndex == PARAMETERS_DATA_INDEX)
28   Записывает в ParametersBatchIndex значение InBatchIndex
```

<a id="sym-902193"></a>

## FSceneStateMachineTaskBinding::FindDataById

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTaskBinding.cpp, строка 32 · function

```
bool FSceneStateMachineTaskBinding::FindDataById(FStructView InTaskInstance,const FGuid & InStructId,FStructView & OutDataView,uint16 & OutDataIndex) const
```

AST · строки 32–42

```
34 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
35 Если (Instance.ParametersId == InStructId && Instance.Parameters.IsValid())
37   Записывает в OutDataView значение Instance.Parameters.GetMutableValue()
38   Записывает в OutDataIndex значение PARAMETERS_DATA_INDEX
39   Возвращает true
41 Возвращает false
```

<a id="sym-902194"></a>

## FSceneStateMachineTaskBinding::FindDataByIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTaskBinding.cpp, строка 45 · function

```
bool FSceneStateMachineTaskBinding::FindDataByIndex(FStructView InTaskInstance,uint16 InDataIndex,FStructView & OutDataView) const
```

AST · строки 45–56

```
47 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
49 Если (InDataIndex == PARAMETERS_DATA_INDEX && Instance.Parameters.IsValid())
51   Записывает в OutDataView значение Instance.Parameters.GetMutableValue()
52   Возвращает true
55 Возвращает false
```

<a id="sym-902195"></a>

## FSceneStateMachineTaskBinding::VisitBindingBatches

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateMachineTaskBinding.cpp, строка 58 · function

```
void FSceneStateMachineTaskBinding::VisitBindingBatches(FStructView InTaskInstance,TFunctionRef<void (uint16,FStructView)> InFunctor) const
```

AST · строки 58–66

```
60 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
62 Если (Instance.Parameters.IsValid())
64   Вызывает InFunctor(ParametersBatchIndex, Instance.Parameters.GetMutableValue())
```

<a id="sym-902196"></a>

## FSceneStatePlayerTask::FSceneStatePlayerTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStatePlayerTask.cpp, строка 9 · function

```
FSceneStatePlayerTask::FSceneStatePlayerTask()
```

Передаёт управление SetFlags с аргументами ESceneStateTaskFlags::Ticks. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает SetFlags(ESceneStateTaskFlags::Ticks)
```

<a id="sym-902197"></a>

## FSceneStatePlayerTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStatePlayerTask.cpp, строка 15 · function

```
const UScriptStruct * FSceneStatePlayerTask::OnGetTaskInstanceType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-902198"></a>

## FSceneStatePlayerTask::OnBuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStatePlayerTask.cpp, строка 20 · function

```
void FSceneStatePlayerTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 20–24

```
22 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
23 Записывает в Instance.Player значение NewObject<USceneStatePlayer>(InOuter)
```

<a id="sym-902199"></a>

## FSceneStatePlayerTask::OnSetup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStatePlayerTask.cpp, строка 27 · function

```
void FSceneStatePlayerTask::OnSetup(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 27–34

```
29 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
30 Если (Instance.Player)
32   Вызывает Instance.Player->Setup()
```

<a id="sym-902200"></a>

## FSceneStatePlayerTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStatePlayerTask.cpp, строка 36 · function

```
void FSceneStatePlayerTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 36–43

```
38 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
39 Если (Instance.Player)
41   Вызывает Instance.Player->Begin()
```

<a id="sym-902201"></a>

## FSceneStatePlayerTask::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStatePlayerTask.cpp, строка 45 · function

```
void FSceneStatePlayerTask::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

AST · строки 45–52

```
47 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
48 Если (Instance.Player)
50   Вызывает Instance.Player->Tick(InDeltaSeconds)
```

<a id="sym-902202"></a>

## FSceneStatePlayerTask::OnStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStatePlayerTask.cpp, строка 54 · function

```
void FSceneStatePlayerTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

AST · строки 54–61

```
56 Объявляет — FInstanceDataType& Instance = InTaskInstance.Get<FInstanceDataType>();
57 Если (Instance.Player)
59   Вызывает Instance.Player->End()
```

<a id="sym-902203"></a>

## UE::SceneState::Private::GetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 13 · function

```
EExecutionStatus UE::SceneState::Private::GetTaskStatus(ESceneStateTaskStopReason InStopReason)
```

AST · строки 13–26

```
15 Выбор ветви — switch (InStopReason)
17   Ветка ESceneStateTaskStopReason::State
18     Возвращает EExecutionStatus::NotStarted
20   Ветка ESceneStateTaskStopReason::Finished
21     Возвращает EExecutionStatus::Finished
24 Вызывает checkNoEntry()
25 Возвращает EExecutionStatus::Finished
```

<a id="sym-902204"></a>

## FSceneStateTask::GetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 31 · function

```
const UScriptStruct * FSceneStateTask::GetTaskInstanceType() const
```

Возвращает результат OnGetTaskInstanceType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает OnGetTaskInstanceType()
```

<a id="sym-902205"></a>

## FSceneStateTask::SupportsSchema

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 36 · function

```
bool FSceneStateTask::SupportsSchema(const USceneStateSchema * InSchema) const
```

AST · строки 36–39

```
38 Возвращает InSchema && OnSupportsSchema(InSchema)
```

<a id="sym-902206"></a>

## FSceneStateTask::BuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 41 · function

```
void FSceneStateTask::BuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 41–47

```
43 Если (InTaskInstance.IsValid())
45   Вызывает OnBuildTaskInstance(InOuter, InTaskInstance)
```

<a id="sym-902207"></a>

## FSceneStateTask::PostEditChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 49 · function

```
void FSceneStateTask::PostEditChange(UE::SceneState::FTaskEditChange & InEditChange,FStructView InTaskInstance)
```

AST · строки 49–55

```
51 Если (InTaskInstance.IsValid())
53   Вызывает OnPostTaskEditChange(InEditChange, InTaskInstance)
```

<a id="sym-902208"></a>

## FSceneStateTask::GetBindingExtension

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 58 · function

```
const FSceneStateTaskBindingExtension * FSceneStateTask::GetBindingExtension() const
```

AST · строки 58–65

```
60 Если (EnumHasAllFlags(TaskFlags, ESceneStateTaskFlags::HasBindingExtension))
62   Возвращает OnGetBindingExtension()
64 Возвращает nullptr
```

<a id="sym-902209"></a>

## FSceneStateTask::FindTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 67 · function

```
FStructView FSceneStateTask::FindTaskInstance(const FSceneStateExecutionContext & InContext) const
```

AST · строки 67–71

```
69 Вызывает ensureAlwaysMsgf(false, TEXT("FSceneStateTask::FindTaskInstance is deprecated! Use the task instance provided by the virtual methods."))
70 Возвращает InContext.FindTaskInstance(*this)
```

<a id="sym-902210"></a>

## FSceneStateTask::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 73 · function

```
void FSceneStateTask::Setup(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 73–97

```
75 Объявляет — using namespace UE::SceneState;
77 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneState_OnSetup)
79 Если (!InTaskInstance.IsValid())
81   Завершает вызов без значения
84 Вызывает InContext.SetTaskStatus(*this, EExecutionStatus::NotStarted)
85 Вызывает InContext.SetupFunctionInstances(BindingsBatch)
87 Если (const FSceneStateTaskBindingExtension* BindingExtension = GetBindingExtension())
89   Вызывает BindingExtension->VisitBindingBatches(InTaskInstance, [&InContext](uint16 InBatchIndex, FStructView InTargetDataView) { InContext.SetupFunctionInstances(FPropertyBindingIndex16(InBatchIndex)); })
96 Вызывает OnSetup(InContext, InTaskInstance)
```

<a id="sym-902211"></a>

## FSceneStateTask::Setup::__anone931daa10102

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 91 · function

```
FSceneStateTask::Setup::__anone931daa10102(uint16 InBatchIndex, FStructView InTargetDataView)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [&InContext]
92 Вызывает InContext.SetupFunctionInstances(FPropertyBindingIndex16(InBatchIndex))
```

<a id="sym-902212"></a>

## FSceneStateTask::Start

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 99 · function

```
void FSceneStateTask::Start(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 99–114

```
101 Объявляет — using namespace UE::SceneState;
103 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneState_OnStart)
105 Если (!InTaskInstance.IsValid() || !IsTaskStatus(InContext, EExecutionStatus::NotStarted))
107   Завершает вызов без значения
110 Вызывает InContext.SetTaskStatus(*this, EExecutionStatus::Running)
112 Вызывает ApplyBindings(InContext, InTaskInstance)
113 Вызывает OnStart(InContext, InTaskInstance)
```

<a id="sym-902213"></a>

## FSceneStateTask::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 116 · function

```
void FSceneStateTask::Tick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

AST · строки 116–134

```
118 Объявляет — using namespace UE::SceneState;
121 Если (!EnumHasAnyFlags(TaskFlags, ESceneStateTaskFlags::Ticks))
123   Завершает вызов без значения
126 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneState_OnTick)
128 Если (!InTaskInstance.IsValid() || !IsTaskStatus(InContext, EExecutionStatus::Running))
130   Завершает вызов без значения
133 Вызывает OnTick(InContext, InTaskInstance, InDeltaSeconds)
```

<a id="sym-902214"></a>

## FSceneStateTask::Stop

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 136 · function

```
void FSceneStateTask::Stop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

AST · строки 136–164

```
138 Объявляет — using namespace UE::SceneState;
140 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneState_OnStop)
142 Если (!InTaskInstance.IsValid())
144   Завершает вызов без значения
147 Если (IsTaskStatus(InContext, EExecutionStatus::Running))
149   Вызывает OnStop(InContext, InTaskInstance, InStopReason)
152 Вызывает InContext.RemoveFunctionInstances(BindingsBatch)
154 Если (const FSceneStateTaskBindingExtension* BindingExtension = GetBindingExtension())
156   Вызывает BindingExtension->VisitBindingBatches(InTaskInstance, [&InContext](uint16 InBatchIndex, FStructView InTargetDataView) { InContext.RemoveFunctionInstances(FPropertyBindingIndex16(InBatchIndex)); })
163 Вызывает InContext.SetTaskStatus(*this, Private::GetTaskStatus(InStopReason))
```

<a id="sym-902215"></a>

## FSceneStateTask::Stop::__anone931daa10202

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 158 · function

```
FSceneStateTask::Stop::__anone931daa10202(uint16 InBatchIndex, FStructView InTargetDataView)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — [&InContext]
159 Вызывает InContext.RemoveFunctionInstances(FPropertyBindingIndex16(InBatchIndex))
```

<a id="sym-902216"></a>

## FSceneStateTask::Finish

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 166 · function

```
void FSceneStateTask::Finish(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

Передаёт управление Stop с аргументами InContext, InTaskInstance, ESceneStateTaskStopReason::Finished. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Stop(InContext, InTaskInstance, ESceneStateTaskStopReason::Finished)
```

<a id="sym-902217"></a>

## FSceneStateTask::SetFlags

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 171 · function

```
void FSceneStateTask::SetFlags(ESceneStateTaskFlags InFlags)
```

AST · строки 171–174

```
173 Обновляет TaskFlags операцией |= с InFlags
```

<a id="sym-902218"></a>

## FSceneStateTask::ClearFlags

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 176 · function

```
void FSceneStateTask::ClearFlags(ESceneStateTaskFlags InFlags)
```

AST · строки 176–179

```
178 Обновляет TaskFlags операцией &= с ~InFlags
```

<a id="sym-902219"></a>

## FSceneStateTask::IsTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 181 · function

```
bool FSceneStateTask::IsTaskStatus(const FSceneStateExecutionContext & InContext,UE::SceneState::EExecutionStatus InExpectedStatus) const
```

AST · строки 181–185

```
183 Объявляет — const TOptional<UE::SceneState::EExecutionStatus> TaskStatus = InContext.GetTaskStatus(*this);
184 Возвращает TaskStatus.IsSet() && *TaskStatus == InExpectedStatus
```

<a id="sym-902220"></a>

## FSceneStateTask::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 187 · function

```
bool FSceneStateTask::ApplyBindings(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 187–211

```
189 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneStateTask_ApplyBindings)
191 Объявляет — UE::SceneState::FApplyBatchParams ApplyBatchParams { .BindingsBatch = BindingsBatch.Get(), .TargetDataView = InTaskInstance };
197 Объявляет — bool bResult = ApplyBatch(InContext, ApplyBatchParams);
199 Если (const FSceneStateTaskBindingExtension* BindingExtension = GetBindingExtension())
201   Вызывает BindingExtension->VisitBindingBatches(InTaskInstance, [&bResult, &InContext, &ApplyBatchParams](uint16 InBatchIndex, FStructView InTargetDataView) { ApplyBatchParams.BindingsBatch = InBatchIndex; ApplyBatchParams.TargetDataView = InTargetDataView; bResult &= ApplyBatch(InContext, ApplyBatchParams); })
210 Возвращает bResult
```

<a id="sym-902221"></a>

## FSceneStateTask::ApplyBindings::__anone931daa10302

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTask.cpp, строка 203 · function

```
FSceneStateTask::ApplyBindings::__anone931daa10302(uint16 InBatchIndex, FStructView InTargetDataView)
```

Лямбда AST · строки 203–207

```
202 Захват лямбды — [&bResult, &InContext, &ApplyBatchParams]
204 Записывает в ApplyBatchParams.BindingsBatch значение InBatchIndex
205 Записывает в ApplyBatchParams.TargetDataView значение InTargetDataView
206 Обновляет bResult операцией &= с ApplyBatch(InContext, ApplyBatchParams)
```

<a id="sym-902222"></a>

## UE::SceneState::FTaskEditChange::FTaskEditChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskEditChange.cpp, строка 9 · function

```
UE::SceneState::FTaskEditChange::FTaskEditChange()
```

AST · строки 9–12

```
10 Инициализирует — : FPropertyChangedEvent(nullptr)
11 Пустое тело функции.
```

<a id="sym-902223"></a>

## UE::SceneState::FTaskEditChange::IsTaskChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskEditChange.cpp, строка 14 · function

```
bool UE::SceneState::FTaskEditChange::IsTaskChange() const
```

Результат определяет оператор == для левого операнда ChangedObject и правого операнда ETaskObjectType::Task.

AST · строки 14–17

```
16 Возвращает ChangedObject == ETaskObjectType::Task
```

<a id="sym-902224"></a>

## UE::SceneState::FTaskEditChange::IsTaskInstanceChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskEditChange.cpp, строка 19 · function

```
bool UE::SceneState::FTaskEditChange::IsTaskInstanceChange() const
```

Результат определяет оператор == для левого операнда ChangedObject и правого операнда ETaskObjectType::TaskInstance.

AST · строки 19–22

```
21 Возвращает ChangedObject == ETaskObjectType::TaskInstance
```

<a id="sym-902225"></a>

## UE::SceneState::Private::GetStateInstanceId

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 16 · function

```
uint16 UE::SceneState::Private::GetStateInstanceId(const FSceneStateTask & InTask,const FSceneStateExecutionContext & InContext)
```

AST · строки 16–23

```
18 Если (FSceneStateInstance* StateInstance = InContext.FindStateInstance(InTask.GetParentStateIndex()))
20   Возвращает StateInstance->GetInstanceId()
22 Возвращает 0
```

<a id="sym-902226"></a>

## UE::SceneState::Private::IsMatchingInstanceId

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 25 · function

```
bool UE::SceneState::Private::IsMatchingInstanceId(const FSceneStateExecutionContext & InContext,uint16 InParentStateIndex,uint16 InStateInstanceId)
```

AST · строки 25–32

```
27 Если (const FSceneStateInstance* StateInstance = InContext.FindStateInstance(InParentStateIndex))
29   Возвращает StateInstance->GetInstanceId() == InStateInstanceId
31 Возвращает false
```

<a id="sym-902227"></a>

## UE::SceneState::FTaskExecutionContext::FTaskExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 36 · function

```
UE::SceneState::FTaskExecutionContext::FTaskExecutionContext()
```

AST · строки 36–41

```
37 Инициализирует — : TaskIndex(FSceneStateRange::InvalidIndex) , StateIndex(FSceneStateRange::InvalidIndex) , StateInstanceId(0)
40 Пустое тело функции.
```

<a id="sym-902228"></a>

## UE::SceneState::FTaskExecutionContext::FTaskExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 43 · function

```
UE::SceneState::FTaskExecutionContext::FTaskExecutionContext(const FSceneStateTask & InTask,const FSceneStateExecutionContext & InContext)
```

AST · строки 43–50

```
44 Инициализирует — : ContextHandle(InContext.GetContextHandle()) , ContextRegistryWeak(InContext.GetContextRegistry()) , TaskIndex(InTask.GetTaskIndex()) , StateIndex(InTask.GetParentStateIndex()) , StateInstanceId(Private::GetStateInstanceId(InTask, InContext))
49 Пустое тело функции.
```

<a id="sym-902229"></a>

## UE::SceneState::FTaskExecutionContext::GetExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 52 · function

```
const FSceneStateExecutionContext * UE::SceneState::FTaskExecutionContext::GetExecutionContext() const
```

AST · строки 52–59

```
54 Если (const TSharedPtr<const FExecutionContextRegistry> ContextRegistry = ContextRegistryWeak.Pin())
56   Возвращает ContextRegistry->FindContext(ContextHandle)
58 Возвращает nullptr
```

<a id="sym-902230"></a>

## UE::SceneState::FTaskExecutionContext::GetTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 61 · function

```
FConstStructView UE::SceneState::FTaskExecutionContext::GetTask() const
```

AST · строки 61–72

```
63 Если (const FSceneStateExecutionContext* ExecutionContext = GetExecutionContext())
66   Если (Private::IsMatchingInstanceId(*ExecutionContext, StateIndex, StateInstanceId))
68     Возвращает ExecutionContext->FindTask(TaskIndex)
71 Возвращает FConstStructView()
```

<a id="sym-902231"></a>

## UE::SceneState::FTaskExecutionContext::GetTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 74 · function

```
FStructView UE::SceneState::FTaskExecutionContext::GetTaskInstance() const
```

AST · строки 74–87

```
76 Если (const FSceneStateExecutionContext* ExecutionContext = GetExecutionContext())
78   Объявляет — FStructView TaskInstance = ExecutionContext->FindTaskInstance(TaskIndex);
81   Если (Private::IsMatchingInstanceId(*ExecutionContext, StateIndex, StateInstanceId))
83     Возвращает TaskInstance
86 Возвращает FStructView()
```

<a id="sym-902232"></a>

## UE::SceneState::FTaskExecutionContext::FinishTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 89 · function

```
void UE::SceneState::FTaskExecutionContext::FinishTask() const
```

AST с фрагментами · строки 89–132

```
91 Объявляет — constexpr const TCHAR* BaseErrorMessage = TEXT("Failed to Finish Task.");
93 Объявляет — const FSceneStateExecutionContext* ExecutionContext = GetExecutionContext();
94 Если (!ExecutionContext)
96   Вызывает UE_LOGF(LogSceneState, Error, "[%ls] %ls Invalid Execution Context !" , *GetDebugString() , BaseErrorMessage)
102 Объявляет — const FSceneStateTask* Task = ExecutionContext->FindTask(TaskIndex).GetPtr<const FSceneStateTask>();
103 Если (!Task)
105   Вызывает UE_LOGF(LogSceneState, Error, "[%ls in Context '%ls'] %ls Task not found!" , *GetDebugString() , BaseErrorMessage , *ExecutionContext->GetExecutionContextName())
112 Объявляет — const FStructView TaskInstance = ExecutionContext->FindTaskInstance(TaskIndex);
113 Если (!TaskInstance.IsValid())
115   Вызывает UE_LOGF(LogSceneState, Error, "[%ls in Context '%ls'] %ls Task Instance not found!" , *GetDebugString() , *ExecutionContext->GetExecutionContextName() , BaseErrorMessage)
122 Если (!Private::IsMatchingInstanceId(*ExecutionContext, StateIndex, StateInstanceId))
124   Вызывает UE_LOGF(LogSceneState, Error, "[%ls in Context '%ls'] %ls Task Context outdated!" , *GetDebugString() , *ExecutionContext->GetExecutionContextName() , BaseErrorMessage)
131 Вызывает Task->Finish(*ExecutionContext, TaskInstance)
```

<a id="sym-902233"></a>

## UE::SceneState::FTaskExecutionContext::GetDebugString

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Tasks/SceneStateTaskExecutionContext.cpp, строка 134 · function

```
FString UE::SceneState::FTaskExecutionContext::GetDebugString() const
```

AST · строки 134–137

```
136 Возвращает FString::Printf(TEXT("Task Index: %d, State Instance Id: %u"), TaskIndex, StateInstanceId)
```

<a id="sym-902234"></a>

## FSceneStateTransition::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 17 · function

```
void FSceneStateTransition::Link(const FSceneStateTransitionLink & InTransitionLink,TNotNull<const UClass * > InOwnerClass)
```

AST · строки 17–38

```
19 Если (!InTransitionLink.ResultPropertyName.IsNone())
21   Записывает в ResultProperty значение CastField<FStructProperty>(InOwnerClass->FindPropertyByName(InTransitionLink.ResultPropertyName))
22   Вызывает check(ResultProperty)
24 Иначе
26   Записывает в ResultProperty значение nullptr
29 Если (!InTransitionLink.EventName.IsNone())
31   Записывает в EvaluationEvent значение InOwnerClass->FindFunctionByName(InTransitionLink.EventName)
32   Вызывает check(EvaluationEvent)
34 Иначе
36   Записывает в EvaluationEvent значение nullptr
```

<a id="sym-902235"></a>

## FSceneStateTransition::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 40 · function

```
void FSceneStateTransition::Setup(const FSceneStateExecutionContext & InContext) const
```

AST · строки 40–56

```
42 Объявляет — FSceneStateTransitionInstance* Instance = InContext.FindOrAddTransitionInstance(*this);
43 Если (!ensure(Instance))
45   Завершает вызов без значения
48 Вызывает InContext.SetupFunctionInstances(BindingsBatch)
49 Записывает в Instance->Parameters значение InContext.GetTemplateTransitionParameter(*this)
52 Если (const FSceneStateConduit* Conduit = FindConduitTarget(InContext))
54   Вызывает Conduit->Setup(InContext)
```

<a id="sym-902236"></a>

## FSceneStateTransition::Evaluate

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 58 · function

```
bool FSceneStateTransition::Evaluate(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

AST · строки 58–74

```
61 Если (!ContainsAllRequiredEvents(InParams))
63   Возвращает false
67 Если (EnumHasAnyFlags(EvaluationFlags, ESceneStateTransitionEvaluationFlags::WaitForTasksToFinish) && InParams.SourceState.HasPendingTasks(InParams.ExecutionContext))
70   Возвращает false
73 Возвращает ProcessEvaluationEvent(InParams)
```

<a id="sym-902237"></a>

## FSceneStateTransition::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 76 · function

```
void FSceneStateTransition::Exit(const FSceneStateExecutionContext & InContext) const
```

AST · строки 76–86

```
78 Вызывает InContext.RemoveTransitionInstance(*this)
79 Вызывает InContext.RemoveFunctionInstances(BindingsBatch)
82 Если (const FSceneStateConduit* Conduit = FindConduitTarget(InContext))
84   Вызывает Conduit->Exit(InContext)
```

<a id="sym-902238"></a>

## FSceneStateTransition::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 88 · function

```
bool FSceneStateTransition::ApplyBindings(const FSceneStateExecutionContext & InContext,FSceneStateTransitionInstance & InInstance) const
```

AST · строки 88–99

```
90 Вызывает QUICK_SCOPE_CYCLE_COUNTER(SceneStateTransition_ApplyBindings)
92 Объявляет — const UE::SceneState::FApplyBatchParams ApplyBatchParams { .BindingsBatch = BindingsBatch.Get(), .TargetDataView = InInstance.Parameters.GetMutableValue(), };
98 Возвращает ApplyBatch(InContext, ApplyBatchParams)
```

<a id="sym-902239"></a>

## FSceneStateTransition::ContainsAllRequiredEvents

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 101 · function

```
bool FSceneStateTransition::ContainsAllRequiredEvents(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

AST · строки 101–131

```
104 Если (Target.Type != ESceneStateTransitionTargetType::State)
106   Возвращает true
109 Объявляет — USceneStateEventStream* EventStream = InParams.ExecutionContext.GetEventStream();
110 Если (!EventStream)
112   Возвращает true
115 Объявляет — const FSceneState* TargetState = InParams.ExecutionContext.GetState(InParams.StateMachine, Target.Index);
116 Если (!TargetState)
118   Возвращает true
121 Перебор — for (const FSceneStateEventHandler& TargetEventHandler : InParams.ExecutionContext.GetEventHandlers(*TargetState))
124   Если (!EventStream->FindEventBySchema(TargetEventHandler.GetEventSchemaHandle()))
126     Возвращает false
130 Возвращает true
```

<a id="sym-902240"></a>

## FSceneStateTransition::ProcessEvaluationEvent

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 133 · function

```
bool FSceneStateTransition::ProcessEvaluationEvent(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

AST · строки 133–182

```
135 Если (EnumHasAllFlags(EvaluationFlags, ESceneStateTransitionEvaluationFlags::EvaluationEventAlwaysTrue))
137   Возвращает true
140 Если (!EvaluationEvent || !ResultProperty)
142   Возвращает false
145 Объявляет — void* FunctionParams = nullptr;
149 Если (EvaluationEvent->NumParms != 0)
151   Объявляет — FSceneStateTransitionInstance* Instance = InParams.ExecutionContext.FindOrAddTransitionInstance(*this);
152   Если (!ensureMsgf(Instance && Instance->Parameters.IsValid() , TEXT("Transition Instance Parameters is not valid. Transition evaluation event expects %d parameters.") , EvaluationEvent->NumParms))
156     Возвращает false
159   Если (!ensureMsgf(EvaluationEvent->NumParms == Instance->Parameters.GetNumPropertiesInBag() , TEXT("Unexpected parameter mismatch! Event Parameter Count: %d... Transition Parameter Count: %d") , EvaluationEvent->NumParms , Instance->Parameters.GetNumPropertiesInBag()))
164     Возвращает false
167   Вызывает ApplyBindings(InParams.ExecutionContext, *Instance)
168   Записывает в FunctionParams значение Instance->Parameters.GetMutableValue().GetMemory()
171 Объявляет — UObject* RootObject = InParams.ExecutionContext.GetRootObject();
172 Если (!ensure(RootObject))
174   Возвращает false
177 Вызывает RootObject->ProcessEvent(EvaluationEvent, FunctionParams)
179 Объявляет — const FSceneStateTransitionResult* Result = ResultProperty->ContainerPtrToValuePtr<FSceneStateTransitionResult>(RootObject);
180 Вызывает check(Result)
181 Возвращает Result->bCanTransition
```

<a id="sym-902241"></a>

## FSceneStateTransition::FindConduitTarget

Plugins/VirtualProduction/SceneState/Source/SceneState/Private/Transition/SceneStateTransition.cpp, строка 184 · function

```
const FSceneStateConduit * FSceneStateTransition::FindConduitTarget(const FSceneStateExecutionContext & InContext) const
```

AST · строки 184–205

```
186 Если (Target.Type != ESceneStateTransitionTargetType::Conduit)
189   Возвращает nullptr
192 Объявляет — const FSceneStateMachine* StateMachine = InContext.GetContextStateMachine();
193 Если (!ensureMsgf(StateMachine, TEXT("Unexpectedly found no context state machine. Is this being directly called outside of a State Machine?")))
195   Возвращает nullptr
198 Объявляет — const FSceneStateConduit* Conduit = InContext.GetConduit(*StateMachine, Target.Index);
199 Если (!ensureMsgf(Conduit, TEXT("Unable to find conduit at target index %d. State Machine Conduit count: %d"), Target.Index, StateMachine->GetConduitRange().Count))
201   Возвращает nullptr
204 Возвращает Conduit
```

<a id="sym-902242"></a>

## FSceneStateConduit::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Conduit/SceneStateConduit.h, строка 31 · prototype

```
void FSceneStateConduit::Link(const FSceneStateConduitLink & InConduitLink,TNotNull<const UClass * > InOwnerClass)
```

[Разбор связанной реализации](symbols-0902.md#sym-901955)

Комментарий исходника

```
Called when the Owner Class is linking to cache the Event function and Result property
```

<a id="sym-902243"></a>

## FSceneStateConduit::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Conduit/SceneStateConduit.h, строка 34 · prototype

```
void FSceneStateConduit::Setup(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901956)

Комментарий исходника

```
Called when a state that could evaluate this conduit has entered. Allocates and initializes the conduit instance
```

<a id="sym-902244"></a>

## FSceneStateConduit::Evaluate

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Conduit/SceneStateConduit.h, строка 37 · prototype

```
bool FSceneStateConduit::Evaluate(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901957)

Комментарий исходника

```
Called to evaluate this conduit. Returns true if the conduit should take place
```

<a id="sym-902245"></a>

## FSceneStateConduit::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Conduit/SceneStateConduit.h, строка 40 · prototype

```
void FSceneStateConduit::Exit(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901958)

Комментарий исходника

```
Called when the State has exited. Cleans up the conduit instance
```

<a id="sym-902246"></a>

## FSceneStateConduit::GetTransitionRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Conduit/SceneStateConduit.h, строка 42 · function

```
FSceneStateRange FSceneStateConduit::GetTransitionRange() const
```

AST · строки 42–45

```
44 Возвращает TransitionRange
```

<a id="sym-902247"></a>

## FSceneStateConduit::ProcessEvaluationEvent

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Conduit/SceneStateConduit.h, строка 49 · prototype

```
bool FSceneStateConduit::ProcessEvaluationEvent(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901959)

Комментарий исходника

```
Calls the evaluation event (can return early if optimized away via the evaluation flags)
```

<a id="sym-902248"></a>

## FSceneStateFunction::GetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Functions/SceneStateFunction.h, строка 52 · prototype

```
UE_API const UScriptStruct * FSceneStateFunction::GetFunctionDataType() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901980)

Комментарий исходника

```
Called in-editor to get the function data type
@return the function data struct type
```

<a id="sym-902249"></a>

## FSceneStateFunction::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Functions/SceneStateFunction.h, строка 56 · prototype

```
void FSceneStateFunction::Setup(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901981)

Комментарий исходника

```
Called when binding owners are setting up and allocating instance data
```

<a id="sym-902250"></a>

## FSceneStateFunction::Execute

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Functions/SceneStateFunction.h, строка 63 · prototype

```
void FSceneStateFunction::Execute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901982)

Комментарий исходника

```
Called right before evaluating bindings for the owner.
@param InContext reference to current execution context.
@param InFunctionInstance data view of the function instance data
```

<a id="sym-902251"></a>

## FSceneStateFunction::Cleanup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Functions/SceneStateFunction.h, строка 66 · prototype

```
void FSceneStateFunction::Cleanup(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901983)

Комментарий исходника

```
Called when binding owners are cleaning up their allocated instance data
```

<a id="sym-902252"></a>

## FSceneStateFunction::OnGetFunctionDataType

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Functions/SceneStateFunction.h, строка 71 · prototype

```
const UScriptStruct * FSceneStateFunction::OnGetFunctionDataType() const
```

Явное объявление · строки 71–71

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-902253"></a>

## FSceneStateFunction::OnExecute

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Functions/SceneStateFunction.h, строка 75 · function

```
void FSceneStateFunction::OnExecute(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-902254"></a>

## FSceneStateFunction::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Functions/SceneStateFunction.h, строка 81 · prototype

```
bool FSceneStateFunction::ApplyBindings(const FSceneStateExecutionContext & InContext,FStructView InFunctionInstance) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901984)

Комментарий исходника

```
Applies the bindings batch to the function instance
```

<a id="sym-902255"></a>

## ISceneStateSchemaProvider::GetSceneStateSchemaClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/ISceneStateSchemaProvider.h, строка 22 · prototype

```
TSubclassOf<USceneStateSchema> ISceneStateSchemaProvider::GetSceneStateSchemaClass() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-902256"></a>

## FSceneState::Enter

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 51 · prototype

```
UE_API void FSceneState::Enter(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901985)

Комментарий исходника

```
Called the state becomes the active state in its parent state machine
```

<a id="sym-902257"></a>

## FSceneState::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 54 · prototype

```
UE_API void FSceneState::Tick(const FSceneStateExecutionContext & InContext,float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901987)

Комментарий исходника

```
Called on every tick while the state is active
```

<a id="sym-902258"></a>

## FSceneState::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 57 · prototype

```
UE_API void FSceneState::Exit(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901989)

Комментарий исходника

```
Called when the state is no longer active in its parent state machine
```

<a id="sym-902259"></a>

## FSceneState::GetParameters

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 60 · prototype

```
const FInstancedPropertyBag & FSceneState::GetParameters() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901991)

Комментарий исходника

```
Get the template parameters of the state
```

<a id="sym-902260"></a>

## FSceneState::GetParametersStruct

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 63 · prototype

```
const UStruct * FSceneState::GetParametersStruct() const
```

[Разбор связанной реализации](symbols-0902.md#sym-901992)

Комментарий исходника

```
Get the template parameter struct
```

<a id="sym-902261"></a>

## FSceneState::GetTaskRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 65 · function

```
FSceneStateRange FSceneState::GetTaskRange() const
```

AST · строки 65–68

```
67 Возвращает TaskRange
```

<a id="sym-902262"></a>

## FSceneState::GetStateMachineRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 70 · function

```
FSceneStateRange FSceneState::GetStateMachineRange() const
```

AST · строки 70–73

```
72 Возвращает StateMachineRange
```

<a id="sym-902263"></a>

## FSceneState::GetTransitionRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 75 · function

```
FSceneStateRange FSceneState::GetTransitionRange() const
```

AST · строки 75–78

```
77 Возвращает TransitionRange
```

<a id="sym-902264"></a>

## FSceneState::GetEventHandlerRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 80 · function

```
FSceneStateRange FSceneState::GetEventHandlerRange() const
```

AST · строки 80–83

```
82 Возвращает EventHandlerRange
```

<a id="sym-902265"></a>

## FSceneState::UpdateActiveTasks

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 86 · prototype

```
void FSceneState::UpdateActiveTasks(const FSceneStateExecutionContext & InContext,FSceneStateInstance & InStateInstance) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901993)

Комментарий исходника

```
Starts pending tasks whose prerequisites are satisfied
```

<a id="sym-902266"></a>

## FSceneState::GetStateName

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 89 · prototype

```
FStringView FSceneState::GetStateName(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901995)

Комментарий исходника

```
Returns the State Name used for logging. Returns an empty string view if metadata is not available
```

<a id="sym-902267"></a>

## FSceneState::HasPendingTasks

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 92 · prototype

```
UE_API bool FSceneState::HasPendingTasks(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0902.md#sym-901996)

Комментарий исходника

```
Returns whether there's any Task pending to finish
```

<a id="sym-902268"></a>

## FSceneState::AllocateTaskInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 95 · prototype

```
UE_INTERNAL UE_API void FSceneState::AllocateTaskInstances(const FSceneStateExecutionContext & InContext,TConstArrayView<FConstStructView> InTemplateTaskInstances) const
```

Комментарий исходника

```
Called on start to create the required task instances that will run for this state
```

<a id="sym-902269"></a>

## FSceneState::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 99 · prototype

```
bool FSceneState::ApplyBindings(const FSceneStateExecutionContext & InContext,FSceneStateInstance & InStateInstance) const
```

[Разбор связанной реализации](symbols-0902.md#sym-902000)

Комментарий исходника

```
Applies Bindings to the given state instance
```

<a id="sym-902270"></a>

## FSceneState::InstanceTaskObjects

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 102 · prototype

```
UE_INTERNAL UE_API void FSceneState::InstanceTaskObjects(UObject * InOuter,TConstArrayView<FStructView> InTargets,TConstArrayView<FConstStructView> InSources,TFunctionRef<UObject * (FObjectDuplicationParameters &)> InDuplicationFunc) const
```

Комментарий исходника

```
Instances the instanced references in source data into the target data using the provided duplication functor
```

<a id="sym-902271"></a>

## FSceneState::CaptureEvents

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 108 · prototype

```
void FSceneState::CaptureEvents(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902003)

Комментарий исходника

```
Captures all the events of interest from the handlers this state owns
```

<a id="sym-902272"></a>

## FSceneState::ResetCapturedEvents

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneState.h, строка 111 · prototype

```
void FSceneState::ResetCapturedEvents(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902004)

Комментарий исходника

```
Removes all the event data that was captured by the handlers this state owns
```

<a id="sym-902273"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateEnums.h, строка 50 · prototype

```
ENUM_CLASS_FLAGS(ESceneStateTaskFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-902274"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateEnums.h, строка 90 · prototype

```
ENUM_CLASS_FLAGS(ESceneStateTransitionEvaluationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-902275"></a>

## FSceneStateExecutionContext::~FSceneStateExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 68 · prototype

```
UE_API FSceneStateExecutionContext::~FSceneStateExecutionContext()
```

[Разбор связанной реализации](symbols-0903.md#sym-902005)

<a id="sym-902276"></a>

## FSceneStateExecutionContext::GetContextRegistry

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 71 · prototype

```
TWeakPtr<const UE::SceneState::FExecutionContextRegistry> FSceneStateExecutionContext::GetContextRegistry() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902006)

Комментарий исходника

```
Gets the registry that this context is registered to
```

<a id="sym-902277"></a>

## FSceneStateExecutionContext::GetContextHandle

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 74 · prototype

```
UE::SceneState::FExecutionContextHandle FSceneStateExecutionContext::GetContextHandle() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902007)

Комментарий исходника

```
Gets the context handle for this execution context, if any
```

<a id="sym-902278"></a>

## FSceneStateExecutionContext::GetTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 76 · function

```
const USceneStateTemplateData * FSceneStateExecutionContext::GetTemplateData() const
```

AST · строки 76–79

```
78 Возвращает TemplateData
```

<a id="sym-902279"></a>

## FSceneStateExecutionContext::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 82 · prototype

```
const FSceneStateBindingCollection & FSceneStateExecutionContext::GetBindingCollection() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902008)

Комментарий исходника

```
Gets the binding collection owned by the template data
```

<a id="sym-902280"></a>

## FSceneStateExecutionContext::GetExecutionContextName

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 85 · prototype

```
UE_API const FString & FSceneStateExecutionContext::GetExecutionContextName() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902009)

Комментарий исходника

```
Returns the Player Debug Name for logging purposes
```

<a id="sym-902281"></a>

## FSceneStateExecutionContext::GetRootObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 88 · prototype

```
UE_API USceneStateObject * FSceneStateExecutionContext::GetRootObject() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902010)

Комментарий исходника

```
Retrieves the Root Object of this Execution
```

<a id="sym-902282"></a>

## FSceneStateExecutionContext::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 91 · prototype

```
UE_API UObject * FSceneStateExecutionContext::GetContextObject() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902011)

Комментарий исходника

```
Retrieves the Context Object for this Execution
```

<a id="sym-902283"></a>

## FSceneStateExecutionContext::GetEventStream

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 94 · prototype

```
UE_API USceneStateEventStream * FSceneStateExecutionContext::GetEventStream() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902012)

Комментарий исходника

```
Gets the Event Stream from the Root State if available
```

<a id="sym-902284"></a>

## FSceneStateExecutionContext::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 100 · prototype

```
UE_API void FSceneStateExecutionContext::Setup(const FSceneStateExecutionContext & InParentContext)
```

[Разбор связанной реализации](symbols-0903.md#sym-902013)

Комментарий исходника

```
Initialization for a context with a parent context.
@param InParentContext the parent of this execution context
```

<a id="sym-902285"></a>

## FSceneStateExecutionContext::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 107 · prototype

```
UE_API void FSceneStateExecutionContext::Setup(TNotNull<USceneStateObject * > InRootState)
```

[Разбор связанной реализации](symbols-0903.md#sym-902014)

Комментарий исходника

```
Initialization for the Context.
Through the given root state it pre-allocates the instance data that will be used
@param InRootState the parameters containing the template data and context for this execution
```

<a id="sym-902286"></a>

## FSceneStateExecutionContext::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 129 · prototype

```
UE_API void FSceneStateExecutionContext::Setup(const FSetupParams & InParams)
```

[Разбор связанной реализации](symbols-0903.md#sym-902015)

Комментарий исходника

```
Initialization for the Context.
Through the given root state it pre-allocates the instance data that will be used
@param InParams the parameters containing the template data and context for this execution
```

<a id="sym-902287"></a>

## FSceneStateExecutionContext::Reset

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 132 · prototype

```
UE_API void FSceneStateExecutionContext::Reset()
```

[Разбор связанной реализации](symbols-0903.md#sym-902016)

Комментарий исходника

```
Called when cleaning up the instances of this execution
```

<a id="sym-902288"></a>

## FSceneStateExecutionContext::FindDataView

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 135 · prototype

```
UE_API FPropertyBindingDataView FSceneStateExecutionContext::FindDataView(const FSceneStateBindingDataHandle & InDataHandle) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902017)

Комментарий исходника

```
Finds the data view that matches the given data handle
```

<a id="sym-902289"></a>

## FSceneStateExecutionContext::ResolveProperty

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 139 · function

```
T * FSceneStateExecutionContext::ResolveProperty(const FSceneStatePropertyReference & InPropertyReference) const
```

AST · строки 139–142

```
141 Возвращает UE::SceneState::ResolveProperty<T>(*this, InPropertyReference)
```

<a id="sym-902290"></a>

## FSceneStateExecutionContext::ForEachTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 145 · prototype

```
void FSceneStateExecutionContext::ForEachTask(const FSceneState & InState,TFunctionRef<UE::SceneState::EIterationResult (const FSceneStateTask &,uint16)> InCallable) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902018)

Комментарий исходника

```
Invokes a given callable for each task in the given state
```

<a id="sym-902291"></a>

## FSceneStateExecutionContext::GetTemplateTaskInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 148 · prototype

```
TArray<FConstStructView> FSceneStateExecutionContext::GetTemplateTaskInstances(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902019)

Комментарий исходника

```
Returns an array of const views of the Template Task Instances of the given State
```

<a id="sym-902292"></a>

## FSceneStateExecutionContext::GetTaskPrerequisites

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 151 · prototype

```
TConstArrayView<uint16> FSceneStateExecutionContext::GetTaskPrerequisites(const FSceneStateTask & InTask) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902020)

Комментарий исходника

```
Returns a sliced view of the prerequisite task indices for a given task, in relative index based on the owning state's task range
```

<a id="sym-902293"></a>

## FSceneStateExecutionContext::GetTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 154 · prototype

```
TConstArrayView<FSceneStateTransition> FSceneStateExecutionContext::GetTransitions(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902021)

Комментарий исходника

```
Returns a sliced view of all the Exit Transitions going out of the given State
```

<a id="sym-902294"></a>

## FSceneStateExecutionContext::GetTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 157 · prototype

```
TConstArrayView<FSceneStateTransition> FSceneStateExecutionContext::GetTransitions(const FSceneStateConduit & InConduit) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902022)

Комментарий исходника

```
Returns a sliced view of all the Exit Transitions going out of the given Conduit
```

<a id="sym-902295"></a>

## FSceneStateExecutionContext::GetTemplateTransitionParameter

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 160 · prototype

```
FInstancedPropertyBag FSceneStateExecutionContext::GetTemplateTransitionParameter(const FSceneStateTransition & InTransition) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902023)

Комментарий исходника

```
Gets the template transition parameter for the given transition
```

<a id="sym-902296"></a>

## FSceneStateExecutionContext::GetStateMachines

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 163 · prototype

```
TConstArrayView<FSceneStateMachine> FSceneStateExecutionContext::GetStateMachines(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902024)

Комментарий исходника

```
Returns a sliced view of all the Sub State Machines belonging to the given State
```

<a id="sym-902297"></a>

## FSceneStateExecutionContext::GetEventHandlers

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 166 · prototype

```
TConstArrayView<FSceneStateEventHandler> FSceneStateExecutionContext::GetEventHandlers(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902025)

Комментарий исходника

```
Returns a sliced view of all the Event Handlers in the given State
```

<a id="sym-902298"></a>

## FSceneStateExecutionContext::GetStateMetadata

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 170 · prototype

```
const FSceneStateMetadata * FSceneStateExecutionContext::GetStateMetadata(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902026)

Комментарий исходника

```
Returns the State Metadata of a given state
```

<a id="sym-902299"></a>

## FSceneStateExecutionContext::GetStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 174 · prototype

```
const FSceneStateMachine * FSceneStateExecutionContext::GetStateMachine(const FGuid & InStateMachineId) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902027)

Комментарий исходника

```
Returns the State Machine linked to the given id
```

<a id="sym-902300"></a>

## FSceneStateExecutionContext::GetStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 177 · prototype

```
const FSceneStateMachine * FSceneStateExecutionContext::GetStateMachine(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902028)

Комментарий исходника

```
Returns the State Machine at the given absolute index
```

<a id="sym-902301"></a>

## FSceneStateExecutionContext::GetContextStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 180 · prototype

```
const FSceneStateMachine * FSceneStateExecutionContext::GetContextStateMachine() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902029)

Комментарий исходника

```
Returns the most relevant State Machine in the current scope, if any
```

<a id="sym-902302"></a>

## FSceneStateExecutionContext::GetActiveState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 183 · prototype

```
const FSceneState * FSceneStateExecutionContext::GetActiveState(const FSceneStateMachine & InStateMachine) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902030)

Комментарий исходника

```
Returns the currently Active State within this context for the given State Machine
```

<a id="sym-902303"></a>

## FSceneStateExecutionContext::GetState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 186 · prototype

```
const FSceneState * FSceneStateExecutionContext::GetState(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902031)

Комментарий исходника

```
Returns the State at the given absolute index
```

<a id="sym-902304"></a>

## FSceneStateExecutionContext::GetEventHandler

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 189 · prototype

```
const FSceneStateEventHandler * FSceneStateExecutionContext::GetEventHandler(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902032)

Комментарий исходника

```
Returns the Event Handler at the given absolute Index
```

<a id="sym-902305"></a>

## FSceneStateExecutionContext::GetState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 192 · prototype

```
const FSceneState * FSceneStateExecutionContext::GetState(const FSceneStateMachine & InStateMachine,uint16 InRelativeIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902033)

Комментарий исходника

```
Returns the State at the given relative index for the given State Machine
```

<a id="sym-902306"></a>

## FSceneStateExecutionContext::GetConduit

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 195 · prototype

```
const FSceneStateConduit * FSceneStateExecutionContext::GetConduit(const FSceneStateMachine & InStateMachine,uint16 InRelativeIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902034)

Комментарий исходника

```
Returns the Conduit at the given relative index for the given State Machine
```

<a id="sym-902307"></a>

## FSceneStateExecutionContext::FindOrAddStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 198 · prototype

```
FSceneStateInstance & FSceneStateExecutionContext::FindOrAddStateInstance(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902035)

Комментарий исходника

```
Returns the State Instance of this context for the given state, adding a new one if it's not found
```

<a id="sym-902308"></a>

## FSceneStateExecutionContext::FindStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 201 · prototype

```
FSceneStateInstance * FSceneStateExecutionContext::FindStateInstance(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902036)

Комментарий исходника

```
Returns the existing State Instance of this context for the given state absolute index. Null if not found
```

<a id="sym-902309"></a>

## FSceneStateExecutionContext::FindStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 204 · prototype

```
FSceneStateInstance * FSceneStateExecutionContext::FindStateInstance(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902037)

Комментарий исходника

```
Returns the existing State Instance of this context for the given state. Null if not found
```

<a id="sym-902310"></a>

## FSceneStateExecutionContext::RemoveStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 207 · prototype

```
void FSceneStateExecutionContext::RemoveStateInstance(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902038)

Комментарий исходника

```
Removes the State Instance of this context for the given state
```

<a id="sym-902311"></a>

## FSceneStateExecutionContext::ForEachStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 210 · prototype

```
void FSceneStateExecutionContext::ForEachStateInstance(TFunctionRef<void (uint16,const FSceneStateInstance &)> InFunc) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902039)

Комментарий исходника

```
Iterates the active state instances of this context
```

<a id="sym-902312"></a>

## FSceneStateExecutionContext::FindTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 213 · prototype

```
FConstStructView FSceneStateExecutionContext::FindTask(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902040)

Комментарий исходника

```
Returns the Task of this context for the given task absolute index. Returns an invalid view if not found
```

<a id="sym-902313"></a>

## FSceneStateExecutionContext::FindTaskRelativeIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 216 · prototype

```
uint16 FSceneStateExecutionContext::FindTaskRelativeIndex(const FSceneStateTask & InTask) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902041)

Комментарий исходника

```
Gets the task index relative to the other tasks in the state
```

<a id="sym-902314"></a>

## FSceneStateExecutionContext::FindTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 219 · prototype

```
UE_INTERNAL UE_API FStructView FSceneStateExecutionContext::FindTaskInstance(const FSceneStateTask & InTask) const
```

Комментарий исходника

```
Returns the Task Instance of this context for the given task. Returns an invalid view if not found
```

<a id="sym-902315"></a>

## FSceneStateExecutionContext::FindTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 222 · prototype

```
FStructView FSceneStateExecutionContext::FindTaskInstance(uint16 InTaskAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902043)

Комментарий исходника

```
Returns the Task Instance of this context for the given task absolute index. Returns an invalid view if not found
```

<a id="sym-902316"></a>

## FSceneStateExecutionContext::GetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 225 · prototype

```
UE_INTERNAL UE_API TOptional<UE::SceneState::EExecutionStatus> FSceneStateExecutionContext::GetTaskStatus(const FSceneStateTask & InTask) const
```

Комментарий исходника

```
Returns the given task's execution status, or unset if task was not found
```

<a id="sym-902317"></a>

## FSceneStateExecutionContext::SetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 228 · prototype

```
void FSceneStateExecutionContext::SetTaskStatus(const FSceneStateTask & InTask,UE::SceneState::EExecutionStatus InStatus) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902045)

Комментарий исходника

```
Set the task status of this context for the given task
```

<a id="sym-902318"></a>

## FSceneStateExecutionContext::FindOrAddStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 231 · prototype

```
FSceneStateMachineInstance * FSceneStateExecutionContext::FindOrAddStateMachineInstance(const FSceneStateMachine & InStateMachine) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902046)

Комментарий исходника

```
Returns the State Machine Instance of this context for the given state machine, adding a new one if it's not found
```

<a id="sym-902319"></a>

## FSceneStateExecutionContext::FindStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 234 · prototype

```
FSceneStateMachineInstance * FSceneStateExecutionContext::FindStateMachineInstance(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902047)

Комментарий исходника

```
Returns the existing State Machine Instance of this context for the given state machine absolute index. Null if not found
```

<a id="sym-902320"></a>

## FSceneStateExecutionContext::FindStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 237 · prototype

```
FSceneStateMachineInstance * FSceneStateExecutionContext::FindStateMachineInstance(const FSceneStateMachine & InStateMachine) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902048)

Комментарий исходника

```
Returns the existing State Machine Instance of this context for the given state machine. Null if not found
```

<a id="sym-902321"></a>

## FSceneStateExecutionContext::RemoveStateMachineInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 240 · prototype

```
void FSceneStateExecutionContext::RemoveStateMachineInstance(const FSceneStateMachine & InStateMachine) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902049)

Комментарий исходника

```
Removes the State Machine Instance of this context for the given state machine
```

<a id="sym-902322"></a>

## FSceneStateExecutionContext::FindOrAddTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 243 · prototype

```
FSceneStateTransitionInstance * FSceneStateExecutionContext::FindOrAddTransitionInstance(const FSceneStateTransition & InTransition) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902050)

Комментарий исходника

```
Returns the transition instance of this context for the given transition, adding a new one if it's not found
```

<a id="sym-902323"></a>

## FSceneStateExecutionContext::FindTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 246 · prototype

```
FSceneStateTransitionInstance * FSceneStateExecutionContext::FindTransitionInstance(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902051)

Комментарий исходника

```
Returns the transition instance of this context for the given transition absolute index, or null if not found
```

<a id="sym-902324"></a>

## FSceneStateExecutionContext::FindTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 249 · prototype

```
FSceneStateTransitionInstance * FSceneStateExecutionContext::FindTransitionInstance(const FSceneStateTransition & InTransition) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902052)

Комментарий исходника

```
Returns the transition instance of this context for the given transition, or null if not found
```

<a id="sym-902325"></a>

## FSceneStateExecutionContext::RemoveTransitionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 252 · prototype

```
void FSceneStateExecutionContext::RemoveTransitionInstance(const FSceneStateTransition & InTransition) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902053)

Комментарий исходника

```
Removes the transition instance of this context for the given transition
```

<a id="sym-902326"></a>

## FSceneStateExecutionContext::FindOrAddConduitInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 255 · prototype

```
FSceneStateConduitInstance * FSceneStateExecutionContext::FindOrAddConduitInstance(const FSceneStateConduit & InConduit) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902054)

Комментарий исходника

```
Returns the conduit instance of this context for the given conduit, adding a new one if it's not found
```

<a id="sym-902327"></a>

## FSceneStateExecutionContext::RemoveConduitInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 258 · prototype

```
void FSceneStateExecutionContext::RemoveConduitInstance(const FSceneStateConduit & InConduit) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902055)

Комментарий исходника

```
Removes the conduit instance of this context for the given conduit
```

<a id="sym-902328"></a>

## FSceneStateExecutionContext::SetupFunctionInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 264 · prototype

```
bool FSceneStateExecutionContext::SetupFunctionInstances(FPropertyBindingIndex16 InBindingsBatch) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902056)

Комментарий исходника

```
Allocates the function instance data for a given binding batch
@return true if there were valid functions within the batch, false otherwise
```

<a id="sym-902329"></a>

## FSceneStateExecutionContext::RemoveFunctionInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 267 · prototype

```
void FSceneStateExecutionContext::RemoveFunctionInstances(FPropertyBindingIndex16 InBindingsBatch) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902057)

Комментарий исходника

```
Removes the function instance data for a given binding batch
```

<a id="sym-902330"></a>

## FSceneStateExecutionContext::FindFunction

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 270 · prototype

```
FConstStructView FSceneStateExecutionContext::FindFunction(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902058)

Комментарий исходника

```
Returns the function of this context for the given function absolute index. Returns an invalid view if not found
```

<a id="sym-902331"></a>

## FSceneStateExecutionContext::FindFunctionInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 273 · prototype

```
FStructView FSceneStateExecutionContext::FindFunctionInstance(uint16 InAbsoluteIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902059)

Комментарий исходника

```
Returns the function instance of this context for the given function absolute index. Returns an invalid view if not found
```

<a id="sym-902332"></a>

## FSceneStateExecutionContext::SetStateStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 276 · prototype

```
void FSceneStateExecutionContext::SetStateStatus(const FSceneState & InState,FSceneStateInstance & InStateInstance,UE::SceneState::EExecutionStatus InStatus) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902060)

Комментарий исходника

```
Called to set the status of the given state
```

<a id="sym-902333"></a>

## FSceneStateExecutionContext::FindParentContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 279 · prototype

```
const FSceneStateExecutionContext * FSceneStateExecutionContext::FindParentContext() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902061)

Комментарий исходника

```
Retrieves the parent execution context if existing. Can be null
```

<a id="sym-902334"></a>

## FSceneStateExecutionContext::GetStateIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 282 · prototype

```
uint16 FSceneStateExecutionContext::GetStateIndex(const FSceneState & InState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902062)

Комментарий исходника

```
Retrieves the Absolute Index of a State in the State array
```

<a id="sym-902335"></a>

## FSceneStateExecutionContext::GetStateMachineIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 285 · prototype

```
uint16 FSceneStateExecutionContext::GetStateMachineIndex(const FSceneStateMachine & InStateMachine) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902063)

Комментарий исходника

```
Retrieves the Absolute Index of a State Machine in the State Machine array
```

<a id="sym-902336"></a>

## FSceneStateExecutionContext::GetTransitionIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 288 · prototype

```
uint16 FSceneStateExecutionContext::GetTransitionIndex(const FSceneStateTransition & InTransition) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902064)

Комментарий исходника

```
Retrieves the Absolute Index of a Transition in the Transitions array
```

<a id="sym-902337"></a>

## FSceneStateExecutionContext::GetConduitIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContext.h, строка 291 · prototype

```
uint16 FSceneStateExecutionContext::GetConduitIndex(const FSceneStateConduit & InConduit) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902065)

Комментарий исходника

```
Retrieves the Absolute Index of a Conduit in the Conduits array
```

<a id="sym-902338"></a>

## UE::SceneState::FExecutionContextHandle::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContextHandle.h, строка 15 · function

```
bool UE::SceneState::FExecutionContextHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 15–18

```
17 Возвращает Id != 0
```

<a id="sym-902339"></a>

## UE::SceneState::FExecutionContextHandle::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContextHandle.h, строка 20 · function

```
bool UE::SceneState::FExecutionContextHandle::operator ==(FExecutionContextHandle InOtherHandle) const
```

Результат определяет оператор == для левого операнда Id и правого операнда InOtherHandle.Id.

AST · строки 20–23

```
22 Возвращает Id == InOtherHandle.Id
```

<a id="sym-902340"></a>

## UE::SceneState::GetTypeHash

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionContextHandle.h, строка 25 · function

```
uint32 UE::SceneState::GetTypeHash(FExecutionContextHandle InHandle)
```

AST · строки 25–28

```
27 Возвращает ::GetTypeHash(InHandle.Id)
```

<a id="sym-902341"></a>

## UE::SceneState::FExecutionScope::FExecutionScope

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionScope.h, строка 22 · prototype

```
UE::SceneState::FExecutionScope::FExecutionScope(const FSceneStateExecutionContext & InContext,const FSceneStateMachine & InStateMachine)
```

[Разбор связанной реализации](symbols-0903.md#sym-902076)

<a id="sym-902342"></a>

## UE::SceneState::FExecutionScope::~FExecutionScope

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateExecutionScope.h, строка 24 · prototype

```
UE::SceneState::FExecutionScope::~FExecutionScope()
```

[Разбор связанной реализации](symbols-0903.md#sym-902077)

<a id="sym-902343"></a>

## USceneStateGeneratedClass::USceneStateGeneratedClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 33 · prototype

```
UE_API USceneStateGeneratedClass::USceneStateGeneratedClass()
```

[Разбор связанной реализации](symbols-0903.md#sym-902078)

<a id="sym-902344"></a>

## USceneStateGeneratedClass::GetTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 35 · function

```
const USceneStateTemplateData * USceneStateGeneratedClass::GetTemplateData() const
```

AST · строки 35–38

```
37 Возвращает TemplateData
```

<a id="sym-902345"></a>

## USceneStateGeneratedClass::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 41 · prototype

```
UE_API void USceneStateGeneratedClass::Link(FArchive & Ar,bool bInRelinkExistingProperties)
```

[Разбор связанной реализации](symbols-0903.md#sym-902079)

Комментарий исходника

```
~ Begin UClass
```

<a id="sym-902346"></a>

## USceneStateGeneratedClass::PurgeClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 42 · prototype

```
UE_API void USceneStateGeneratedClass::PurgeClass(bool bInRecompilingOnLoad)
```

[Разбор связанной реализации](symbols-0903.md#sym-902080)

<a id="sym-902347"></a>

## USceneStateGeneratedClass::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 46 · prototype

```
UE_API void USceneStateGeneratedClass::PostLoad()
```

[Разбор связанной реализации](symbols-0903.md#sym-902081)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-902348"></a>

## USceneStateGeneratedClass::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 47 · prototype

```
UE_API void USceneStateGeneratedClass::BeginDestroy()
```

[Разбор связанной реализации](symbols-0903.md#sym-902082)

<a id="sym-902349"></a>

## USceneStateGeneratedClass::LinkData

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 52 · prototype

```
void USceneStateGeneratedClass::LinkData()
```

[Разбор связанной реализации](symbols-0903.md#sym-902083)

Комментарий исходника

```
Called to link the template data
```

<a id="sym-902350"></a>

## USceneStateGeneratedClass::ResolveBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 55 · prototype

```
UE_INTERNAL UE_API void USceneStateGeneratedClass::ResolveBindings()
```

Комментарий исходника

```
Called to resolve the template data bindings
```

<a id="sym-902351"></a>

## USceneStateGeneratedClass::IsFullClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 58 · prototype

```
UE_INTERNAL UE_API bool USceneStateGeneratedClass::IsFullClass() const
```

Комментарий исходника

```
Returns true if this class is a 'full' class (i.e. not a SKEL_ or REINST_ class)
```

<a id="sym-902352"></a>

## USceneStateGeneratedClass::OnObjectsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 61 · prototype

```
void USceneStateGeneratedClass::OnObjectsReinstanced(const TMap<UObject *,UObject * > & InReplacementMap)
```

[Разбор связанной реализации](symbols-0903.md#sym-902086)

<a id="sym-902353"></a>

## USceneStateGeneratedClass::OnStructsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateGeneratedClass.h, строка 62 · prototype

```
void USceneStateGeneratedClass::OnStructsReinstanced(const UUserDefinedStruct & InStruct)
```

[Разбор связанной реализации](symbols-0903.md#sym-902087)

<a id="sym-902354"></a>

## FSceneStateInstance::FSceneStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 21 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FSceneStateInstance::FSceneStateInstance()
```

[Разбор связанной реализации](symbols-0903.md#sym-902089)

<a id="sym-902355"></a>

## FSceneStateInstance::FSceneStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 22 · prototype

```
FSceneStateInstance::FSceneStateInstance(const FSceneStateInstance &)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-902356"></a>

## FSceneStateInstance::FSceneStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 23 · prototype

```
FSceneStateInstance::FSceneStateInstance(FSceneStateInstance &&)
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-902357"></a>

## FSceneStateInstance::operator =

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 24 · prototype

```
FSceneStateInstance & FSceneStateInstance::operator =(const FSceneStateInstance &)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-902358"></a>

## FSceneStateInstance::operator =

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 25 · prototype

```
FSceneStateInstance & FSceneStateInstance::operator =(FSceneStateInstance &&)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-902359"></a>

## FSceneStateInstance::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 29 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FSceneStateInstance::Setup(const FSceneState & InState)
```

[Разбор связанной реализации](symbols-0903.md#sym-902090)

Комментарий исходника

```
Called to setup the state instance for use
```

<a id="sym-902360"></a>

## FSceneStateInstance::GetStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 35 · prototype

```
UE_API UE::SceneState::EExecutionStatus FSceneStateInstance::GetStatus() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902091)

Комментарий исходника

```
Gets the execution status of the state instance
```

<a id="sym-902361"></a>

## FSceneStateInstance::SetStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 38 · prototype

```
void FSceneStateInstance::SetStatus(UE::SceneState::EExecutionStatus InStatus)
```

[Разбор связанной реализации](symbols-0903.md#sym-902092)

Комментарий исходника

```
Sets the execution status of the state instance
```

<a id="sym-902362"></a>

## FSceneStateInstance::GetInstanceId

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 45 · prototype

```
UE_INTERNAL UE_API uint16 FSceneStateInstance::GetInstanceId() const
```

Комментарий исходника

```
Get an identifier for this instance
```

<a id="sym-902363"></a>

## FSceneStateInstance::GetParameters

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 48 · prototype

```
FInstancedPropertyBag & FSceneStateInstance::GetParameters()
```

[Разбор связанной реализации](symbols-0903.md#sym-902094)

Комментарий исходника

```
Returns the state parameters
```

<a id="sym-902364"></a>

## FSceneStateInstance::GetTaskInstances

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 51 · prototype

```
FInstancedStructContainer & FSceneStateInstance::GetTaskInstances()
```

[Разбор связанной реализации](symbols-0903.md#sym-902095)

Комментарий исходника

```
Returns the instance data of the tasks owned by this state
```

<a id="sym-902365"></a>

## FSceneStateInstance::GetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 54 · prototype

```
UE::SceneState::EExecutionStatus FSceneStateInstance::GetTaskStatus(uint16 InTaskRelativeIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902096)

Комментарий исходника

```
Returns the status of the task at the given index
```

<a id="sym-902366"></a>

## FSceneStateInstance::SetTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateInstance.h, строка 57 · prototype

```
void FSceneStateInstance::SetTaskStatus(uint16 InTaskRelativeIndex,UE::SceneState::EExecutionStatus InTaskStatus)
```

[Разбор связанной реализации](symbols-0903.md#sym-902097)

Комментарий исходника

```
Sets the status of the task at the given index
```

<a id="sym-902367"></a>

## FSceneStateMachine::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 37 · function

```
bool FSceneStateMachine::IsValid() const
```

Результат определяет оператор < для левого операнда EntryIndex и правого операнда StateRange.Count.

AST · строки 37–40

```
39 Возвращает EntryIndex < StateRange.Count
```

<a id="sym-902368"></a>

## FSceneStateMachine::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 42 · prototype

```
void FSceneStateMachine::Setup(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902099)

<a id="sym-902369"></a>

## FSceneStateMachine::Start

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 44 · prototype

```
void FSceneStateMachine::Start(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902100)

<a id="sym-902370"></a>

## FSceneStateMachine::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 46 · prototype

```
void FSceneStateMachine::Tick(const FSceneStateExecutionContext & InContext,float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902101)

<a id="sym-902371"></a>

## FSceneStateMachine::Stop

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 48 · prototype

```
void FSceneStateMachine::Stop(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902102)

<a id="sym-902372"></a>

## FSceneStateMachine::GetStateRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 50 · function

```
FSceneStateRange FSceneStateMachine::GetStateRange() const
```

AST · строки 50–53

```
52 Возвращает StateRange
```

<a id="sym-902373"></a>

## FSceneStateMachine::GetConduitRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 55 · function

```
FSceneStateRange FSceneStateMachine::GetConduitRange() const
```

AST · строки 55–58

```
57 Возвращает ConduitRange
```

<a id="sym-902374"></a>

## FSceneStateMachine::GetEntryIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 60 · function

```
uint16 FSceneStateMachine::GetEntryIndex() const
```

AST · строки 60–63

```
62 Возвращает EntryIndex
```

<a id="sym-902375"></a>

## FSceneStateMachine::GetParametersStruct

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 65 · function

```
const UStruct * FSceneStateMachine::GetParametersStruct() const
```

Возвращает результат Parameters.GetPropertyBagStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Parameters.GetPropertyBagStruct()
```

<a id="sym-902376"></a>

## FSceneStateMachine::EvaluateStateTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 72 · prototype

```
void FSceneStateMachine::EvaluateStateTransitions(const FSceneStateExecutionContext & InContext,FSceneStateMachineInstance & InInstance,const FSceneState & InActiveState) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902103)

Комментарий исходника

```
Called to evaluate the exit transitions from the active state
```

<a id="sym-902377"></a>

## FSceneStateMachine::EvaluateTransitions

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 80 · prototype

```
const FSceneStateTransition * FSceneStateMachine::EvaluateTransitions(TConstArrayView<FSceneStateTransition> InTransitions,const UE::SceneState::FTransitionEvaluationParams & InEvaluationParams) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902104)

Комментарий исходника

```
Evaluates whether the current context has any exit transitions satisfied.
@param InTransitions the transitions to evaluate, already ordered from the highest priority to the lowest priority
@param InEvaluationParams the parameters to use when evaluating a transition
@return returns the highest priority transition satisfied, or null if no transitions were satisfied
```

<a id="sym-902378"></a>

## FSceneStateMachine::FollowTransition

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 88 · prototype

```
const FSceneStateTransition * FSceneStateMachine::FollowTransition(const FSceneStateTransition & InTransition,const UE::SceneState::FTransitionEvaluationParams & InEvaluationParams) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902105)

Комментарий исходника

```
Follows the transition and returns a valid transition that would lead to a state or exit.
@param InTransition the transition to follow
@param InEvaluationParams the parameters to use when evaluating a transition
@return returns the highest priority transition satisfied, or null if no transitions were satisfied
```

<a id="sym-902379"></a>

## FSceneStateMachine::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 91 · prototype

```
bool FSceneStateMachine::ApplyBindings(const FSceneStateExecutionContext & InContext,FSceneStateMachineInstance & InStateMachineInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902106)

Комментарий исходника

```
Applies Bindings to the given State Machine Instance
```

<a id="sym-902380"></a>

## FSceneStateMachine::StopActiveState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateMachine.h, строка 94 · prototype

```
void FSceneStateMachine::StopActiveState(const FSceneStateExecutionContext & InContext,FSceneStateMachineInstance & InInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902107)

Комментарий исходника

```
Stops the current active state and resets the active time to 0
```

<a id="sym-902381"></a>

## USceneStateObject::USceneStateObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 40 · prototype

```
UE_API USceneStateObject::USceneStateObject()
```

[Разбор связанной реализации](symbols-0903.md#sym-902109)

<a id="sym-902382"></a>

## USceneStateObject::GetContextName

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 43 · prototype

```
UE_API FString USceneStateObject::GetContextName() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902110)

Комментарий исходника

```
Gets the context name of the scene state player
```

<a id="sym-902383"></a>

## USceneStateObject::GetTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 45 · function

```
const USceneStateTemplateData * USceneStateObject::GetTemplateData() const
```

AST · строки 45–48

```
47 Возвращает TemplateData
```

<a id="sym-902384"></a>

## USceneStateObject::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 52 · prototype

```
UE_API UObject * USceneStateObject::GetContextObject() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902111)

Комментарий исходника

```
Gets the context object of the scene state player
```

<a id="sym-902385"></a>

## USceneStateObject::GetEventStream

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 55 · function

```
USceneStateEventStream * USceneStateObject::GetEventStream() const
```

AST · строки 55–58

```
57 Возвращает EventStream
```

<a id="sym-902386"></a>

## USceneStateObject::IsActive

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 62 · prototype

```
UE_API bool USceneStateObject::IsActive() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902112)

Комментарий исходника

```
Returns true if the object has an active root state
```

<a id="sym-902387"></a>

## USceneStateObject::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 65 · prototype

```
void USceneStateObject::Setup()
```

[Разбор связанной реализации](symbols-0903.md#sym-902113)

Комментарий исходника

```
Called by the scene state player to setup this object and the root execution context
```

<a id="sym-902388"></a>

## USceneStateObject::Enter

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 68 · prototype

```
void USceneStateObject::Enter()
```

[Разбор связанной реализации](symbols-0903.md#sym-902114)

Комментарий исходника

```
Called by the scene state player to start execution of the root state
```

<a id="sym-902389"></a>

## USceneStateObject::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 71 · prototype

```
void USceneStateObject::Tick(float InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0903.md#sym-902115)

Комментарий исходника

```
Called by the scene state player to start ticking the root state
```

<a id="sym-902390"></a>

## USceneStateObject::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 74 · prototype

```
void USceneStateObject::Exit()
```

[Разбор связанной реализации](symbols-0903.md#sym-902116)

Комментарий исходника

```
Called by the scene state player to stop the execution of the root state
```

<a id="sym-902391"></a>

## USceneStateObject::ReceiveEnter

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 77 · prototype

```
void USceneStateObject::ReceiveEnter()
```

Явное объявление · строки 77–77

```
77 Объявляет событие USceneStateObject::ReceiveEnter для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-902392"></a>

## USceneStateObject::ReceiveTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 80 · prototype

```
void USceneStateObject::ReceiveTick(float InDeltaSeconds)
```

Явное объявление · строки 80–80

```
80 Объявляет событие USceneStateObject::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-902393"></a>

## USceneStateObject::ReceiveExit

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 83 · prototype

```
void USceneStateObject::ReceiveExit()
```

Явное объявление · строки 83–83

```
83 Объявляет событие USceneStateObject::ReceiveExit для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-902394"></a>

## USceneStateObject::GetContextRegistry

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 86 · prototype

```
UE_API TSharedRef<UE::SceneState::FExecutionContextRegistry> USceneStateObject::GetContextRegistry() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902117)

Комментарий исходника

```
Gets the context registry owned by this object
```

<a id="sym-902395"></a>

## USceneStateObject::GetDebugger

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 90 · prototype

```
UE_INTERNAL UE_API TSharedPtr<UE::SceneState::FDebugger> USceneStateObject::GetDebugger() const
```

Комментарий исходника

```
Gets the currently attached debugger, if any
```

<a id="sym-902396"></a>

## USceneStateObject::SetDebugger

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 93 · prototype

```
void USceneStateObject::SetDebugger(const TWeakPtr<UE::SceneState::FDebugger> & InDebuggerWeak)
```

[Разбор связанной реализации](symbols-0903.md#sym-902119)

Комментарий исходника

```
Attaches a new debugger, detaching the old one if any
```

<a id="sym-902397"></a>

## USceneStateObject::GetWorld

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 97 · prototype

```
UE_API UWorld * USceneStateObject::GetWorld() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902120)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-902398"></a>

## USceneStateObject::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 98 · prototype

```
UE_API void USceneStateObject::BeginDestroy()
```

[Разбор связанной реализации](symbols-0903.md#sym-902121)

<a id="sym-902399"></a>

## USceneStateObject::GetRootState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateObject.h, строка 103 · prototype

```
const FSceneState * USceneStateObject::GetRootState() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902122)

Комментарий исходника

```
Resolves the root state from the template data, if any
```

<a id="sym-902400"></a>

## USceneStatePlayer::GetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 24 · function

```
TSubclassOf<USceneStateObject> USceneStatePlayer::GetSceneStateClass() const
```

AST · строки 24–27

```
26 Возвращает SceneStateClass
```

<a id="sym-902401"></a>

## USceneStatePlayer::SetSceneStateClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 30 · prototype

```
UE_API void USceneStatePlayer::SetSceneStateClass(TSubclassOf<USceneStateObject> InSceneStateClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902123)

Комментарий исходника

```
Sets the class of the root state object. Destroying the existing one
```

<a id="sym-902402"></a>

## USceneStatePlayer::GetSceneState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 32 · function

```
USceneStateObject * USceneStatePlayer::GetSceneState() const
```

AST · строки 32–35

```
34 Возвращает RootState
```

<a id="sym-902403"></a>

## USceneStatePlayer::GetContextName

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 38 · prototype

```
UE_API FString USceneStatePlayer::GetContextName() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902125)

Комментарий исходника

```
Returns the context name for this player, for debugging purposes
```

<a id="sym-902404"></a>

## USceneStatePlayer::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 41 · prototype

```
UE_API UObject * USceneStatePlayer::GetContextObject() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902126)

Комментарий исходника

```
Returns the context object for this player
```

<a id="sym-902405"></a>

## USceneStatePlayer::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 44 · prototype

```
UE_API void USceneStatePlayer::Setup()
```

[Разбор связанной реализации](symbols-0903.md#sym-902127)

Комментарий исходника

```
Should be called prior to the start of the execution
```

<a id="sym-902406"></a>

## USceneStatePlayer::Begin

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 47 · prototype

```
UE_API void USceneStatePlayer::Begin()
```

[Разбор связанной реализации](symbols-0903.md#sym-902128)

Комментарий исходника

```
Should be called to start the execution of the scene state object
```

<a id="sym-902407"></a>

## USceneStatePlayer::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 50 · prototype

```
UE_API void USceneStatePlayer::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0903.md#sym-902129)

Комментарий исходника

```
Should be called every tick during the execution of the scene state object
```

<a id="sym-902408"></a>

## USceneStatePlayer::End

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 53 · prototype

```
UE_API void USceneStatePlayer::End()
```

[Разбор связанной реализации](symbols-0903.md#sym-902130)

Комментарий исходника

```
Should be called to end the execution of the scene state object
```

<a id="sym-902409"></a>

## USceneStatePlayer::PostEditChangeProperty

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 57 · prototype

```
UE_API void USceneStatePlayer::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0903.md#sym-902131)

<a id="sym-902410"></a>

## USceneStatePlayer::GetSceneStateClassName

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 61 · function

```
FName USceneStatePlayer::GetSceneStateClassName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneStatePlayer, SceneStateClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает GET_MEMBER_NAME_CHECKED(USceneStatePlayer, SceneStateClass)
```

<a id="sym-902411"></a>

## USceneStatePlayer::GetRootStateName

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 66 · function

```
FName USceneStatePlayer::GetRootStateName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USceneStatePlayer, RootState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GET_MEMBER_NAME_CHECKED(USceneStatePlayer, RootState)
```

<a id="sym-902412"></a>

## USceneStatePlayer::OnGetContextName

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 73 · function

```
bool USceneStatePlayer::OnGetContextName(FString & OutContextName) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–76

```
75 Возвращает false
```

<a id="sym-902413"></a>

## USceneStatePlayer::OnGetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePlayer.h, строка 79 · function

```
bool USceneStatePlayer::OnGetContextObject(UObject * & OutContextObject) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-902414"></a>

## UE::SceneState::ResolveProperty

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePropertyUtils.h, строка 29 · prototype

```
UE_API bool UE::SceneState::ResolveProperty(const FSceneStateExecutionContext & InContext,const FSceneStatePropertyReference & InPropertyReference,FResolvePropertyResult & OutResult)
```

[Разбор связанной реализации](symbols-0903.md#sym-902133)

Комментарий исходника

```
Resolves the given reference and execution context to the value address of the property, and keeps iterating if the source is a property reference too.
@param InContext the execution context containing the binding collection and way to retrieve the data views
@param InPropertyReference the property reference to resolve access for
@param OutResult if successful, a result containing a valid resolved reference and a valid value address.
@return whether the operation succeeded
```

<a id="sym-902415"></a>

## UE::SceneState::ResolveProperty

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStatePropertyUtils.h, строка 32 · function

```
T * UE::SceneState::ResolveProperty(const FSceneStateExecutionContext & InContext,const FSceneStatePropertyReference & InPropertyReference)
```

AST · строки 32–40

```
34 Объявляет — FResolvePropertyResult Result;
35 Если (ResolveProperty(InContext, InPropertyReference, Result) && TDataTypeHelper<T>::IsValid(Result.ResolvedReference->SourceLeafProperty))
37   Возвращает reinterpret_cast<T*>(Result.ValuePtr)
39 Возвращает nullptr
```

<a id="sym-902416"></a>

## FSceneStateRange::MakeBeginEndRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateRange.h, строка 19 · prototype

```
UE_API FSceneStateRange FSceneStateRange::MakeBeginEndRange(uint16 InBegin,uint16 InEnd)
```

[Разбор связанной реализации](symbols-0903.md#sym-902134)

Комментарий исходника

```
Makes a range with the given begin and end range, where end is exclusive
```

<a id="sym-902417"></a>

## FSceneStateRange::GetLastIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateRange.h, строка 21 · function

```
uint16 FSceneStateRange::GetLastIndex() const
```

AST · строки 21–25

```
23 Вызывает checkSlow(IsValid())
24 Возвращает Index + Count - 1
```

<a id="sym-902418"></a>

## FSceneStateRange::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateRange.h, строка 27 · function

```
bool FSceneStateRange::IsValid() const
```

AST · строки 27–30

```
29 Возвращает Count > 0 && Index <= InvalidIndex - Count
```

<a id="sym-902419"></a>

## UE::SceneState::FReentryGuard::FReentryGuard

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateReentryGuard.h, строка 19 · prototype

```
UE::SceneState::FReentryGuard::FReentryGuard(const FReentryHandle & InCurrent,const FSceneStateExecutionContext & InContext)
```

[Разбор связанной реализации](symbols-0903.md#sym-902135)

<a id="sym-902420"></a>

## UE::SceneState::FReentryGuard::~FReentryGuard

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateReentryGuard.h, строка 21 · prototype

```
UE::SceneState::FReentryGuard::~FReentryGuard()
```

[Разбор связанной реализации](symbols-0903.md#sym-902136)

<a id="sym-902421"></a>

## UE::SceneState::FReentryGuard::IsReentry

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateReentryGuard.h, строка 23 · prototype

```
bool UE::SceneState::FReentryGuard::IsReentry() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902137)

<a id="sym-902422"></a>

## USceneStateSchema::IsTaskStructAllowed

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateSchema.h, строка 24 · prototype

```
UE_API bool USceneStateSchema::IsTaskStructAllowed(TSubScriptStructOf<FSceneStateTask> InTaskStruct) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902138)

Комментарий исходника

```
Determines whether the given task struct is allowed
```

<a id="sym-902423"></a>

## USceneStateSchema::IsTaskAssetAllowed

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateSchema.h, строка 27 · prototype

```
UE_API bool USceneStateSchema::IsTaskAssetAllowed(const FAssetData & InTaskAsset) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902139)

Комментарий исходника

```
Determines whether the given task asset (task blueprint) is allowed
```

<a id="sym-902424"></a>

## USceneStateSchema::GetContextObjectClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateSchema.h, строка 31 · prototype

```
UE_API TSubclassOf<UObject> USceneStateSchema::GetContextObjectClass() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902140)

Комментарий исходника

```
Return the context object class supported
```

<a id="sym-902425"></a>

## USceneStateSchema::OnIsTaskStructAllowed

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateSchema.h, строка 36 · function

```
bool USceneStateSchema::OnIsTaskStructAllowed(TSubScriptStructOf<FSceneStateTask> InTaskStruct) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-902426"></a>

## USceneStateSchema::OnIsTaskAssetAllowed

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateSchema.h, строка 42 · function

```
bool USceneStateSchema::OnIsTaskAssetAllowed(const FAssetData & InTaskAsset) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–45

```
44 Возвращает true
```

<a id="sym-902427"></a>

## USceneStateSchema::OnGetContextObjectClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateSchema.h, строка 49 · function

```
TSubclassOf<UObject> USceneStateSchema::OnGetContextObjectClass() const
```

AST · строки 49–52

```
51 Возвращает TSubclassOf<UObject>()
```

<a id="sym-902428"></a>

## USceneStateTemplateData::GetRootState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 51 · prototype

```
const FSceneState * USceneStateTemplateData::GetRootState() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902141)

Комментарий исходника

```
Gets the state that contains all top-level state machines
```

<a id="sym-902429"></a>

## USceneStateTemplateData::FindStateMachine

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 54 · prototype

```
const FSceneStateMachine * USceneStateTemplateData::FindStateMachine(const FGuid & InStateMachineId) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902142)

Комментарий исходника

```
Finds the state machine for a given state machine guid
```

<a id="sym-902430"></a>

## USceneStateTemplateData::FindDataStruct

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 57 · prototype

```
const UStruct * USceneStateTemplateData::FindDataStruct(const UClass * InOwnerClass,const FSceneStateBindingDataHandle & InDataHandle)
```

[Разбор связанной реализации](symbols-0903.md#sym-902143)

Комментарий исходника

```
Finds the struct type for the given data handle
```

<a id="sym-902431"></a>

## USceneStateTemplateData::ResolveBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 60 · prototype

```
void USceneStateTemplateData::ResolveBindings(const UClass * InOwnerClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902144)

Комментарий исходника

```
Patches bindings and resolves the binding paths for the owning binding collection
```

<a id="sym-902432"></a>

## USceneStateTemplateData::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 63 · prototype

```
void USceneStateTemplateData::Link(const UClass * InOwnerClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902146)

Комментарий исходника

```
Called at link time to cache the properties and functions to use (e.g. in transitions or conduits)
```

<a id="sym-902433"></a>

## USceneStateTemplateData::Reset

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 66 · prototype

```
UE_API void USceneStateTemplateData::Reset()
```

[Разбор связанной реализации](symbols-0903.md#sym-902147)

Комментарий исходника

```
Resets all the elements that get compiled for this generated class (e.g. Tasks, State Machines, etc)
```

<a id="sym-902434"></a>

## USceneStateTemplateData::FindStateFromNode

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 70 · prototype

```
UE_API const FSceneState * USceneStateTemplateData::FindStateFromNode(FObjectKey InStateNode) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902148)

Комментарий исходника

```
Finds the mapped compiled state for a given state node
```

<a id="sym-902435"></a>

## USceneStateTemplateData::FindTaskFromNode

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 73 · prototype

```
UE_API const FSceneStateTask * USceneStateTemplateData::FindTaskFromNode(FObjectKey InTaskNode) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902149)

Комментарий исходника

```
Finds the mapped compiled task for a given task node
```

<a id="sym-902436"></a>

## USceneStateTemplateData::ForEachStateInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 76 · prototype

```
UE_API void USceneStateTemplateData::ForEachStateInstance(const TSharedRef<UE::SceneState::FExecutionContextRegistry> & InContextRegistry,FObjectKey InStateNode,TFunctionRef<void (const FSceneStateInstance &)> InFunctor) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902150)

<a id="sym-902437"></a>

## USceneStateTemplateData::ForEachTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 86 · prototype

```
UE_INTERNAL UE_API void USceneStateTemplateData::ForEachTaskStatus(const TSharedRef<UE::SceneState::FExecutionContextRegistry> & InContextRegistry,uint16 InTaskIndex,TFunctionRef<void (UE::SceneState::EExecutionStatus)> InFunctor) const
```

Комментарий исходника

```
For a given root state and task index retrieves the mapped task status
@param InContextRegistry the registry containing all the execution contexts
@param InTaskIndex the task index to look for
@param InFunctor the functor to run for each task status
```

<a id="sym-902438"></a>

## USceneStateTemplateData::ForEachTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 91 · prototype

```
UE_API void USceneStateTemplateData::ForEachTaskInstance(const TSharedRef<UE::SceneState::FExecutionContextRegistry> & InContextRegistry,FObjectKey InTaskNode,TFunctionRef<void (const FSceneStateTaskInstance &)> InFunctor) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902153)

<a id="sym-902439"></a>

## USceneStateTemplateData::OnObjectsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 95 · prototype

```
void USceneStateTemplateData::OnObjectsReinstanced(const UClass * InOwnerClass,const TMap<UObject *,UObject * > & InReplacementMap)
```

[Разбор связанной реализации](symbols-0903.md#sym-902154)

<a id="sym-902440"></a>

## USceneStateTemplateData::OnStructsReinstanced

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateTemplateData.h, строка 96 · prototype

```
void USceneStateTemplateData::OnStructsReinstanced(const UClass * InOwnerClass,const UUserDefinedStruct & InStruct)
```

[Разбор связанной реализации](symbols-0903.md#sym-902155)

<a id="sym-902441"></a>

## UE::SceneState::ToAbsoluteIndexMap

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 31 · function

```
void UE::SceneState::ToAbsoluteIndexMap(TMap<InKeyType,InIndexType> & InOutMap,InIndexType InIndexOffset)
```

AST · строки 31–37

```
33 Перебор — for (TPair<InKeyType, InIndexType>& Pair : InOutMap)
35   Обновляет Pair.Value операцией += с InIndexOffset
```

<a id="sym-902442"></a>

## UE::SceneState::GetStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 39 · prototype

```
UE_API TArray<FStructView> UE::SceneState::GetStructViews(FInstancedStructContainer & InStructContainer,FSceneStateRange InRange)
```

[Разбор связанной реализации](symbols-0903.md#sym-902156)

<a id="sym-902443"></a>

## UE::SceneState::GetStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 41 · prototype

```
UE_API TArray<FStructView> UE::SceneState::GetStructViews(FInstancedStructContainer & InStructContainer)
```

[Разбор связанной реализации](symbols-0903.md#sym-902157)

<a id="sym-902444"></a>

## UE::SceneState::GetConstStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 43 · prototype

```
UE_API TArray<FConstStructView> UE::SceneState::GetConstStructViews(const FInstancedStructContainer & InStructContainer,FSceneStateRange InRange)
```

[Разбор связанной реализации](symbols-0903.md#sym-902158)

<a id="sym-902445"></a>

## UE::SceneState::GetConstStructViews

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 45 · prototype

```
UE_API TArray<FConstStructView> UE::SceneState::GetConstStructViews(const FInstancedStructContainer & InStructContainer)
```

[Разбор связанной реализации](symbols-0903.md#sym-902159)

<a id="sym-902446"></a>

## UE::SceneState::IsValidRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 48 · prototype

```
bool UE::SceneState::IsValidRange(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd)
```

[Разбор связанной реализации](symbols-0903.md#sym-902160)

Комментарий исходника

```
Determines whether the given begin and end forms a valid range
```

<a id="sym-902447"></a>

## UE::SceneState::ApplyBatch

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 58 · prototype

```
bool UE::SceneState::ApplyBatch(const FSceneStateExecutionContext & InContext,const FApplyBatchParams & InParams)
```

[Разбор связанной реализации](symbols-0903.md#sym-902161)

Комментарий исходника

```
Applies a given binding batch to a target view within an execution context
```

<a id="sym-902448"></a>

## UE::SceneState::ResolveVisitedPath

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 61 · prototype

```
UE_API void * UE::SceneState::ResolveVisitedPath(const UScriptStruct * InRootObject,void * InRootData,const FPropertyVisitorPath & InPath)
```

[Разбор связанной реализации](symbols-0903.md#sym-902162)

<a id="sym-902449"></a>

## UE::SceneState::DiscardObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 67 · prototype

```
UE_API void UE::SceneState::DiscardObject(UObject * InObjectToDiscard)
```

[Разбор связанной реализации](symbols-0903.md#sym-902163)

Комментарий исходника

```
Discards a given object by changing its outer to transient package and adding a prefix to it while also ensuring uniqueness
@param InObjectToDiscard the object to discard
```

<a id="sym-902450"></a>

## UE::SceneState::__anon9276cd330102

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 79 · function

```
UE::SceneState::__anon9276cd330102(UObject*)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Пустое тело функции.
```

<a id="sym-902451"></a>

## UE::SceneState::DiscardObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 77 · prototype

```
UE_API UObject * UE::SceneState::DiscardObject(UObject * InOuter,const TCHAR * InObjectName,TFunctionRef<void (UObject *)> InOnPreDiscardOldObject=[](UObject *){})
```

[Разбор связанной реализации](symbols-0903.md#sym-902164)

Комментарий исходника

```
Discards an object with a given name in the given outer,
by renaming the outer to the transient package and adding a prefix to it while also ensuring uniqueness
@param InOuter outer of the object. Must be valid.
@param InObjectName name to use. Must match InOutObject's name if not null
@param InOnPreDiscardOldObject callback for when the old object is about to be trashed
@return the object that was discarded, or null if none was found
```

<a id="sym-902452"></a>

## UE::SceneState::__anon9276cd330202

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 96 · function

```
UE::SceneState::__anon9276cd330202(UObject*)
```

Лямбда AST · строки 96–96

```
96 Захват лямбды — []
96 Пустое тело функции.
```

<a id="sym-902453"></a>

## UE::SceneState::ReplaceObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 91 · prototype

```
UE_API bool UE::SceneState::ReplaceObject(UObject * & InOutObject,UObject * InOuter,UClass * InClass,const TCHAR * InObjectName,const TCHAR * InContextName=nullptr,TFunctionRef<void (UObject *)> InOnPreDiscardOldObject=[](UObject *){})
```

[Разбор связанной реализации](symbols-0903.md#sym-902165)

Комментарий исходника

```
Replaces a given Object with a new object with the same name but different class
@param InOutObject object to replace. Can come in as null
@param InOuter outer of the object. Must be valid.
@param InClass new class of the new object that will replace the older one
@param InObjectName name to use. Must match InOutObject's name if not null
@param InContextName context for debugging purposes
@param InOnPreDiscardOldObject callback for when the old object is about to be trashed
@return true if the operation took place, false otherwise
```

<a id="sym-902454"></a>

## UE::SceneState::Editor::StructHasMetaData

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 102 · prototype

```
UE_API bool UE::SceneState::Editor::StructHasMetaData(const UStruct * InStruct,FName InMetaData,bool bInIncludeSuperStructs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902166)

Комментарий исходника

```
Returns true if the struct or its super structs contains the given metadata.
```

<a id="sym-902455"></a>

## UE::SceneState::Editor::StructHasAnyMetaData

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateUtils.h, строка 105 · prototype

```
UE_API bool UE::SceneState::Editor::StructHasAnyMetaData(const UStruct * InStruct,TConstArrayView<FName> InMetaData,bool bInIncludeSuperStructs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902167)

Комментарий исходника

```
Returns true if the struct or its super structs contains any of the given metadata.
```

<a id="sym-902456"></a>

## UE::SceneState::FVersion::FVersion

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/SceneStateVersion.h, строка 16 · prototype

```
UE::SceneState::FVersion::FVersion()
```

Явное объявление · строки 16–16

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-902457"></a>

## USceneStateBlueprintableTask::ReceiveStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 34 · prototype

```
void USceneStateBlueprintableTask::ReceiveStart()
```

Явное объявление · строки 34–34

```
34 Объявляет событие USceneStateBlueprintableTask::ReceiveStart для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-902458"></a>

## USceneStateBlueprintableTask::ReceiveTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 42 · prototype

```
void USceneStateBlueprintableTask::ReceiveTick(float InDeltaSeconds)
```

Явное объявление · строки 42–42

```
42 Объявляет событие USceneStateBlueprintableTask::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-902459"></a>

## USceneStateBlueprintableTask::ReceiveStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 46 · prototype

```
void USceneStateBlueprintableTask::ReceiveStop(ESceneStateTaskStopReason InStopReason)
```

Явное объявление · строки 46–46

```
46 Объявляет событие USceneStateBlueprintableTask::ReceiveStop для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-902460"></a>

## USceneStateBlueprintableTask::GetRootState

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 50 · prototype

```
USceneStateObject * USceneStateBlueprintableTask::GetRootState() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902168)

Комментарий исходника

```
Gets the scene state object that owns this blueprint task
```

<a id="sym-902461"></a>

## USceneStateBlueprintableTask::GetExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 53 · prototype

```
const FSceneStateExecutionContext & USceneStateBlueprintableTask::GetExecutionContext() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902169)

Комментарий исходника

```
Gets the execution context of the task
```

<a id="sym-902462"></a>

## USceneStateBlueprintableTask::GetContextObject

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 57 · prototype

```
UObject * USceneStateBlueprintableTask::GetContextObject() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902170)

Комментарий исходника

```
Gets the context object of the scene state object
```

<a id="sym-902463"></a>

## USceneStateBlueprintableTask::GetEventStream

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 61 · prototype

```
USceneStateEventStream * USceneStateBlueprintableTask::GetEventStream() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902171)

Комментарий исходника

```
Gets the scene state object's event stream
```

<a id="sym-902464"></a>

## USceneStateBlueprintableTask::FinishTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 65 · prototype

```
void USceneStateBlueprintableTask::FinishTask()
```

[Разбор связанной реализации](symbols-0903.md#sym-902172)

Комментарий исходника

```
Called to indicate the task has completed
```

<a id="sym-902465"></a>

## USceneStateBlueprintableTask::FindEventHandlerId

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 68 · prototype

```
bool USceneStateBlueprintableTask::FindEventHandlerId(const FSceneStateEventSchemaHandle & InEventSchemaHandle,FGuid & OutHandlerId) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902173)

Комментарий исходника

```
~ Begin ISceneStateEventHandlerProvider
```

<a id="sym-902466"></a>

## USceneStateBlueprintableTask::GetWorld

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTask.h, строка 72 · prototype

```
UWorld * USceneStateBlueprintableTask::GetWorld() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902174)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-902467"></a>

## FSceneStateBlueprintableTaskWrapper::FSceneStateBlueprintableTaskWrapper

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 37 · prototype

```
UE_API FSceneStateBlueprintableTaskWrapper::FSceneStateBlueprintableTaskWrapper()
```

[Разбор связанной реализации](symbols-0903.md#sym-902175)

<a id="sym-902468"></a>

## FSceneStateBlueprintableTaskWrapper::SetTaskClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 39 · prototype

```
UE_API bool FSceneStateBlueprintableTaskWrapper::SetTaskClass(TSubclassOf<USceneStateBlueprintableTask> InTaskClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902176)

<a id="sym-902469"></a>

## FSceneStateBlueprintableTaskWrapper::GetTaskClass

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 41 · function

```
TSubclassOf<USceneStateBlueprintableTask> FSceneStateBlueprintableTaskWrapper::GetTaskClass() const
```

AST · строки 41–44

```
43 Возвращает TaskClass
```

<a id="sym-902470"></a>

## FSceneStateBlueprintableTaskWrapper::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 49 · prototype

```
const UScriptStruct * FSceneStateBlueprintableTaskWrapper::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902177)

<a id="sym-902471"></a>

## FSceneStateBlueprintableTaskWrapper::OnBuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 50 · prototype

```
void FSceneStateBlueprintableTaskWrapper::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902178)

<a id="sym-902472"></a>

## FSceneStateBlueprintableTaskWrapper::OnSetup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 52 · prototype

```
void FSceneStateBlueprintableTaskWrapper::OnSetup(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902179)

<a id="sym-902473"></a>

## FSceneStateBlueprintableTaskWrapper::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 53 · prototype

```
void FSceneStateBlueprintableTaskWrapper::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902180)

<a id="sym-902474"></a>

## FSceneStateBlueprintableTaskWrapper::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 54 · prototype

```
void FSceneStateBlueprintableTaskWrapper::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902181)

<a id="sym-902475"></a>

## FSceneStateBlueprintableTaskWrapper::OnStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateBlueprintableTaskWrapper.h, строка 55 · prototype

```
void FSceneStateBlueprintableTaskWrapper::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902182)

<a id="sym-902476"></a>

## FSceneStateMachineTask::FSceneStateMachineTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 46 · prototype

```
FSceneStateMachineTask::FSceneStateMachineTask()
```

[Разбор связанной реализации](symbols-0903.md#sym-902183)

<a id="sym-902477"></a>

## FSceneStateMachineTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 51 · prototype

```
const UScriptStruct * FSceneStateMachineTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902184)

<a id="sym-902478"></a>

## FSceneStateMachineTask::OnBuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 52 · prototype

```
void FSceneStateMachineTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902185)

<a id="sym-902479"></a>

## FSceneStateMachineTask::OnGetBindingExtension

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 54 · prototype

```
const FSceneStateTaskBindingExtension * FSceneStateMachineTask::OnGetBindingExtension() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902186)

<a id="sym-902480"></a>

## FSceneStateMachineTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 55 · prototype

```
void FSceneStateMachineTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902187)

<a id="sym-902481"></a>

## FSceneStateMachineTask::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 56 · prototype

```
void FSceneStateMachineTask::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902188)

<a id="sym-902482"></a>

## FSceneStateMachineTask::OnStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 57 · prototype

```
void FSceneStateMachineTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902189)

<a id="sym-902483"></a>

## FSceneStateMachineTask::IsStateMachineFinished

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTask.h, строка 60 · prototype

```
bool FSceneStateMachineTask::IsStateMachineFinished(const FSceneStateExecutionContext & InContext,const FSceneStateMachine & InStateMachine) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902190)

<a id="sym-902484"></a>

## FSceneStateMachineTaskBinding::VisitBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTaskBinding.h, строка 27 · prototype

```
void FSceneStateMachineTaskBinding::VisitBindingDescs(FStructView InTaskInstance,TFunctionRef<void (const UE::SceneState::FTaskBindingDesc &)> InFunctor) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902191)

<a id="sym-902485"></a>

## FSceneStateMachineTaskBinding::SetBindingBatch

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTaskBinding.h, строка 28 · prototype

```
void FSceneStateMachineTaskBinding::SetBindingBatch(uint16 InDataIndex,uint16 InBatchIndex)
```

[Разбор связанной реализации](symbols-0903.md#sym-902192)

<a id="sym-902486"></a>

## FSceneStateMachineTaskBinding::FindDataById

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTaskBinding.h, строка 29 · prototype

```
bool FSceneStateMachineTaskBinding::FindDataById(FStructView InTaskInstance,const FGuid & InStructId,FStructView & OutDataView,uint16 & OutDataIndex) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902193)

<a id="sym-902487"></a>

## FSceneStateMachineTaskBinding::FindDataByIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTaskBinding.h, строка 31 · prototype

```
bool FSceneStateMachineTaskBinding::FindDataByIndex(FStructView InTaskInstance,uint16 InDataIndex,FStructView & OutDataView) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902194)

<a id="sym-902488"></a>

## FSceneStateMachineTaskBinding::VisitBindingBatches

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateMachineTaskBinding.h, строка 32 · prototype

```
void FSceneStateMachineTaskBinding::VisitBindingBatches(FStructView InTaskInstance,TFunctionRef<void (uint16,FStructView)> InFunctor) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902195)

<a id="sym-902489"></a>

## FSceneStatePlayerTask::FSceneStatePlayerTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStatePlayerTask.h, строка 29 · prototype

```
FSceneStatePlayerTask::FSceneStatePlayerTask()
```

[Разбор связанной реализации](symbols-0903.md#sym-902196)

<a id="sym-902490"></a>

## FSceneStatePlayerTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStatePlayerTask.h, строка 34 · prototype

```
const UScriptStruct * FSceneStatePlayerTask::OnGetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902197)

<a id="sym-902491"></a>

## FSceneStatePlayerTask::OnBuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStatePlayerTask.h, строка 35 · prototype

```
void FSceneStatePlayerTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902198)

<a id="sym-902492"></a>

## FSceneStatePlayerTask::OnSetup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStatePlayerTask.h, строка 37 · prototype

```
void FSceneStatePlayerTask::OnSetup(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902199)

<a id="sym-902493"></a>

## FSceneStatePlayerTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStatePlayerTask.h, строка 38 · prototype

```
void FSceneStatePlayerTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902200)

<a id="sym-902494"></a>

## FSceneStatePlayerTask::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStatePlayerTask.h, строка 39 · prototype

```
void FSceneStatePlayerTask::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902201)

<a id="sym-902495"></a>

## FSceneStatePlayerTask::OnStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStatePlayerTask.h, строка 40 · prototype

```
void FSceneStatePlayerTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902202)

<a id="sym-902496"></a>

## FSceneStateTask::~FSceneStateTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 43 · prototype

```
FSceneStateTask::~FSceneStateTask()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-902497"></a>

## FSceneStateTask::GetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 50 · prototype

```
UE_API const UScriptStruct * FSceneStateTask::GetTaskInstanceType() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902204)

Комментарий исходника

```
Called in-editor to get the task instance type
@return the task instance struct. Must derive from FSceneStateTaskInstance
```

<a id="sym-902498"></a>

## FSceneStateTask::SupportsSchema

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 56 · prototype

```
UE_API bool FSceneStateTask::SupportsSchema(const USceneStateSchema * InSchema) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902205)

Комментарий исходника

```
Determines whether the given schema is supported by this task 
This is called only when the task struct contains the 'WithSupportsSchema' metadata.
```

<a id="sym-902499"></a>

## FSceneStateTask::BuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 63 · prototype

```
UE_API void FSceneStateTask::BuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902206)

Комментарий исходника

```
Called to init properties (e.g. Guids) or instances objects within the task instance
@param InOuter the outer to use for instanced objects
@param InTaskInstance the task instance to build
```

<a id="sym-902500"></a>

## FSceneStateTask::PostEditChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 70 · prototype

```
UE_API void FSceneStateTask::PostEditChange(UE::SceneState::FTaskEditChange & InEditChange,FStructView InTaskInstance)
```

[Разбор связанной реализации](symbols-0903.md#sym-902207)

Комментарий исходника

```
Called when a property within a task or task instance has changed
@param InEditChange the edit change information (property changed event, outer)
@param InTaskInstance the task instance paired with the task
```

<a id="sym-902501"></a>

## FSceneStateTask::GetBindingExtension

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 74 · prototype

```
UE_API const FSceneStateTaskBindingExtension * FSceneStateTask::GetBindingExtension() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902208)

Комментарий исходника

```
Called to get the optional Binding Extension for a Task
```

<a id="sym-902502"></a>

## FSceneStateTask::FindTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 77 · prototype

```
UE_API FStructView FSceneStateTask::FindTaskInstance(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902209)

<a id="sym-902503"></a>

## FSceneStateTask::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 83 · prototype

```
UE_API void FSceneStateTask::Setup(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902210)

Комментарий исходника

```
Called when the State holding the Task first starts.
This is called for all tasks held by the state even if these tasks end up not running, or run at a later time.
```

<a id="sym-902504"></a>

## FSceneStateTask::Start

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 89 · prototype

```
UE_API void FSceneStateTask::Start(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902212)

Комментарий исходника

```
Called once the State processes that the Task has all its prerequisites met.
Applies and property bindings to the task and calls OnStart().
```

<a id="sym-902505"></a>

## FSceneStateTask::Tick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 95 · prototype

```
UE_API void FSceneStateTask::Tick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902213)

Комментарий исходника

```
Called by the State each Tick.
OnTick() gets called if the Task is running and set to Tickable (see TaskFlags)
```

<a id="sym-902506"></a>

## FSceneStateTask::Stop

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 101 · prototype

```
UE_API void FSceneStateTask::Stop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902214)

Комментарий исходника

```
Called to Stop the Task, because it either finished or was forcibly stopped by the state
@see ESceneStateTaskStopReason
```

<a id="sym-902507"></a>

## FSceneStateTask::Finish

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 104 · prototype

```
UE_API void FSceneStateTask::Finish(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902216)

Комментарий исходника

```
Calls Stop with stop reason being that the task has finished
```

<a id="sym-902508"></a>

## FSceneStateTask::GetParentStateIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 106 · function

```
uint16 FSceneStateTask::GetParentStateIndex() const
```

AST · строки 106–109

```
108 Возвращает ParentStateIndex
```

<a id="sym-902509"></a>

## FSceneStateTask::GetTaskIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 111 · function

```
uint16 FSceneStateTask::GetTaskIndex() const
```

AST · строки 111–114

```
113 Возвращает TaskIndex
```

<a id="sym-902510"></a>

## FSceneStateTask::GetPrerequisiteRange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 116 · function

```
FSceneStateRange FSceneStateTask::GetPrerequisiteRange() const
```

AST · строки 116–119

```
118 Возвращает PrerequisiteRange
```

<a id="sym-902511"></a>

## FSceneStateTask::SetFlags

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 122 · prototype

```
UE_API void FSceneStateTask::SetFlags(ESceneStateTaskFlags InFlags)
```

[Разбор связанной реализации](symbols-0903.md#sym-902217)

<a id="sym-902512"></a>

## FSceneStateTask::ClearFlags

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 124 · prototype

```
UE_API void FSceneStateTask::ClearFlags(ESceneStateTaskFlags InFlags)
```

[Разбор связанной реализации](symbols-0903.md#sym-902218)

<a id="sym-902513"></a>

## FSceneStateTask::OnGetTaskInstanceType

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 132 · function

```
const UScriptStruct * FSceneStateTask::OnGetTaskInstanceType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 132–135

```
134 Возвращает nullptr
```

<a id="sym-902514"></a>

## FSceneStateTask::OnSupportsSchema

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 141 · function

```
bool FSceneStateTask::OnSupportsSchema(TNotNull<const USceneStateSchema * > InSchema) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–144

```
143 Возвращает true
```

<a id="sym-902515"></a>

## FSceneStateTask::OnBuildTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 150 · function

```
void FSceneStateTask::OnBuildTaskInstance(UObject * InOuter,FStructView InTaskInstance) const
```

AST · строки 150–152

```
151 Пустое тело функции.
```

<a id="sym-902516"></a>

## FSceneStateTask::OnPostTaskEditChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 158 · function

```
void FSceneStateTask::OnPostTaskEditChange(UE::SceneState::FTaskEditChange & InEditChange,FStructView InTaskInstance)
```

AST · строки 158–160

```
159 Пустое тело функции.
```

<a id="sym-902517"></a>

## FSceneStateTask::OnPostEditChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 163 · function

```
void FSceneStateTask::OnPostEditChange(UE::SceneState::FTaskEditChange & InEditChange,FStructView InTaskInstance) const
```

AST · строки 163–165

```
164 Пустое тело функции.
```

<a id="sym-902518"></a>

## FSceneStateTask::OnGetBindingExtension

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 172 · function

```
const FSceneStateTaskBindingExtension * FSceneStateTask::OnGetBindingExtension() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 172–175

```
174 Возвращает nullptr
```

<a id="sym-902519"></a>

## FSceneStateTask::OnSetup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 181 · function

```
void FSceneStateTask::OnSetup(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 181–183

```
182 Пустое тело функции.
```

<a id="sym-902520"></a>

## FSceneStateTask::OnStart

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 186 · function

```
void FSceneStateTask::OnStart(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

AST · строки 186–188

```
187 Пустое тело функции.
```

<a id="sym-902521"></a>

## FSceneStateTask::OnTick

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 191 · function

```
void FSceneStateTask::OnTick(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,float InDeltaSeconds) const
```

AST · строки 191–193

```
192 Пустое тело функции.
```

<a id="sym-902522"></a>

## FSceneStateTask::OnStop

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 199 · function

```
void FSceneStateTask::OnStop(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance,ESceneStateTaskStopReason InStopReason) const
```

AST · строки 199–201

```
200 Пустое тело функции.
```

<a id="sym-902523"></a>

## FSceneStateTask::IsTaskStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 205 · prototype

```
bool FSceneStateTask::IsTaskStatus(const FSceneStateExecutionContext & InContext,UE::SceneState::EExecutionStatus InExpectedStatus) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902219)

Комментарий исходника

```
Returns true if the current task status on the given context matches the expected status
```

<a id="sym-902524"></a>

## FSceneStateTask::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTask.h, строка 208 · prototype

```
bool FSceneStateTask::ApplyBindings(const FSceneStateExecutionContext & InContext,FStructView InTaskInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902220)

Комментарий исходника

```
Applies Bindings to the given Task Instance
```

<a id="sym-902525"></a>

## FSceneStateTaskBindingExtension::VisitBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskBindingExtension.h, строка 48 · function

```
void FSceneStateTaskBindingExtension::VisitBindingDescs(FStructView InTaskInstance,TFunctionRef<void (const UE::SceneState::FTaskBindingDesc &)> InFunctor) const
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-902526"></a>

## FSceneStateTaskBindingExtension::SetBindingBatch

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskBindingExtension.h, строка 57 · function

```
void FSceneStateTaskBindingExtension::SetBindingBatch(uint16 InDataIndex,uint16 InBindingsBatchIndex)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-902527"></a>

## FSceneStateTaskBindingExtension::FindDataById

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskBindingExtension.h, строка 69 · function

```
bool FSceneStateTaskBindingExtension::FindDataById(FStructView InTaskInstance,const FGuid & InStructId,FStructView & OutDataView,uint16 & OutDataIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-902528"></a>

## FSceneStateTaskBindingExtension::FindDataByIndex

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskBindingExtension.h, строка 82 · function

```
bool FSceneStateTaskBindingExtension::FindDataByIndex(FStructView InTaskInstance,uint16 InDataIndex,FStructView & OutDataView) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-902529"></a>

## FSceneStateTaskBindingExtension::VisitBindingBatches

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskBindingExtension.h, строка 92 · function

```
void FSceneStateTaskBindingExtension::VisitBindingBatches(FStructView InTaskInstance,TFunctionRef<void (uint16,FStructView)> InFunctor) const
```

AST · строки 92–94

```
93 Пустое тело функции.
```

<a id="sym-902530"></a>

## UE::SceneState::FTaskEditChange::FTaskEditChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskEditChange.h, строка 18 · prototype

```
UE_API UE::SceneState::FTaskEditChange::FTaskEditChange()
```

[Разбор связанной реализации](symbols-0903.md#sym-902222)

<a id="sym-902531"></a>

## UE::SceneState::FTaskEditChange::IsTaskChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskEditChange.h, строка 21 · prototype

```
UE_API bool UE::SceneState::FTaskEditChange::IsTaskChange() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902223)

Комментарий исходника

```
Returns true if the FSceneStateTask changed
```

<a id="sym-902532"></a>

## UE::SceneState::FTaskEditChange::IsTaskInstanceChange

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskEditChange.h, строка 24 · prototype

```
UE_API bool UE::SceneState::FTaskEditChange::IsTaskInstanceChange() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902224)

Комментарий исходника

```
Returns true if the FSceneStateTaskInstance changed
```

<a id="sym-902533"></a>

## UE::SceneState::FTaskExecutionContext::FTaskExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskExecutionContext.h, строка 31 · prototype

```
UE_API UE::SceneState::FTaskExecutionContext::FTaskExecutionContext()
```

[Разбор связанной реализации](symbols-0903.md#sym-902227)

<a id="sym-902534"></a>

## UE::SceneState::FTaskExecutionContext::FTaskExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskExecutionContext.h, строка 33 · prototype

```
UE_API UE::SceneState::FTaskExecutionContext::FTaskExecutionContext(const FSceneStateTask & InTask,const FSceneStateExecutionContext & InContext)
```

[Разбор связанной реализации](symbols-0903.md#sym-902228)

<a id="sym-902535"></a>

## UE::SceneState::FTaskExecutionContext::GetExecutionContext

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskExecutionContext.h, строка 36 · prototype

```
UE_API const FSceneStateExecutionContext * UE::SceneState::FTaskExecutionContext::GetExecutionContext() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902229)

Комментарий исходника

```
Resolves the execution context if it still exists
```

<a id="sym-902536"></a>

## UE::SceneState::FTaskExecutionContext::GetTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskExecutionContext.h, строка 39 · prototype

```
UE_API FConstStructView UE::SceneState::FTaskExecutionContext::GetTask() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902230)

Комментарий исходника

```
Retrieves the FSceneStateTask view for this context, if the task instance this context got created for is still valid. An invalid view is returned otherwise
```

<a id="sym-902537"></a>

## UE::SceneState::FTaskExecutionContext::GetTaskInstance

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskExecutionContext.h, строка 42 · prototype

```
UE_API FStructView UE::SceneState::FTaskExecutionContext::GetTaskInstance() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902231)

Комментарий исходника

```
Retrieves the FSceneStateTaskInstance view for this context, if the task instance this context got created for is still valid. An invalid view is returned otherwise
```

<a id="sym-902538"></a>

## UE::SceneState::FTaskExecutionContext::FinishTask

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskExecutionContext.h, строка 45 · prototype

```
UE_API void UE::SceneState::FTaskExecutionContext::FinishTask() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902232)

Комментарий исходника

```
Helper function to Finish the Task / Task Instance for this context if these are still valid
```

<a id="sym-902539"></a>

## UE::SceneState::FTaskExecutionContext::GetDebugString

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskExecutionContext.h, строка 48 · prototype

```
FString UE::SceneState::FTaskExecutionContext::GetDebugString() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902233)

<a id="sym-902540"></a>

## FSceneStateTaskInstance::GetStatus

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Tasks/SceneStateTaskInstance.h, строка 15 · function

```
UE::SceneState::EExecutionStatus FSceneStateTaskInstance::GetStatus() const
```

AST · строки 15–18

```
17 Возвращает UE::SceneState::EExecutionStatus::NotStarted
```

<a id="sym-902541"></a>

## FSceneStateTransition::Link

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 45 · prototype

```
void FSceneStateTransition::Link(const FSceneStateTransitionLink & InTransitionLink,TNotNull<const UClass * > InOwnerClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902234)

Комментарий исходника

```
Called when the Owner Class is linking to cache the Event function and Result property
```

<a id="sym-902542"></a>

## FSceneStateTransition::Setup

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 48 · prototype

```
void FSceneStateTransition::Setup(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902235)

Комментарий исходника

```
Called when the State has entered. Allocates and initializes the transition instance
```

<a id="sym-902543"></a>

## FSceneStateTransition::Evaluate

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 51 · prototype

```
bool FSceneStateTransition::Evaluate(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902236)

Комментарий исходника

```
Called to evaluate this transition. Returns true if the transition should take place
```

<a id="sym-902544"></a>

## FSceneStateTransition::Exit

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 54 · prototype

```
void FSceneStateTransition::Exit(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902237)

Комментарий исходника

```
Called when the State has exited. Cleans up the transition instance
```

<a id="sym-902545"></a>

## FSceneStateTransition::GetTarget

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 56 · function

```
FSceneStateTransitionTarget FSceneStateTransition::GetTarget() const
```

AST · строки 56–59

```
58 Возвращает Target
```

<a id="sym-902546"></a>

## FSceneStateTransition::ApplyBindings

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 63 · prototype

```
bool FSceneStateTransition::ApplyBindings(const FSceneStateExecutionContext & InContext,FSceneStateTransitionInstance & InInstance) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902238)

Комментарий исходника

```
Called to apply the transition parameter bindings to be optionally used by the transition evaluation event
```

<a id="sym-902547"></a>

## FSceneStateTransition::ContainsAllRequiredEvents

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 66 · prototype

```
bool FSceneStateTransition::ContainsAllRequiredEvents(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902239)

Комментарий исходника

```
Evaluates whether all the target state's required events are present
```

<a id="sym-902548"></a>

## FSceneStateTransition::ProcessEvaluationEvent

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 69 · prototype

```
bool FSceneStateTransition::ProcessEvaluationEvent(const UE::SceneState::FTransitionEvaluationParams & InParams) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902240)

Комментарий исходника

```
Calls the evaluation event (can return early if optimized away via the evaluation flags)
```

<a id="sym-902549"></a>

## FSceneStateTransition::FindConduitTarget

Plugins/VirtualProduction/SceneState/Source/SceneState/Public/Transition/SceneStateTransition.h, строка 72 · prototype

```
const FSceneStateConduit * FSceneStateTransition::FindConduitTarget(const FSceneStateExecutionContext & InContext) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902241)

Комментарий исходника

```
If the transition target is a conduit, returns the pointer to such conduit
```

<a id="sym-902550"></a>

## FSceneStateBinding::GetSourceDataHandleStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBinding.cpp, строка 5 · function

```
FConstStructView FSceneStateBinding::GetSourceDataHandleStruct() const
```

Возвращает результат FConstStructView::Make с аргументами SourceDataHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5–8

```
7 Возвращает FConstStructView::Make(SourceDataHandle)
```

<a id="sym-902551"></a>

## FSceneStateBindingCollection::AddBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 10 · function

```
FPropertyBindingPath FSceneStateBindingCollection::AddBindingFunction(const UE::SceneState::FBindingFunctionInfo & InFunctionInfo,TConstArrayView<FPropertyBindingPathSegment> InSourcePathSegments,const FPropertyBindingPath & InTargetPath)
```

AST · строки 10–21

```
12 Объявляет — FInstancedStruct BindingFunction(FSceneStateBindingFunction::StaticStruct());
13 Вызывает BindingFunction.InitializeAs<FSceneStateBindingFunction>(InFunctionInfo)
15 Вызывает Super::RemoveBindings(InTargetPath, ESearchMode::Exact)
17 Объявляет — FPropertyBindingPath SourcePath = FPropertyBindingPath(BindingFunction.Get<FSceneStateBindingFunction>().FunctionId, InSourcePathSegments);
18 Вызывает Bindings.Emplace(MoveTemp(BindingFunction), SourcePath, InTargetPath)
20 Возвращает SourcePath
```

<a id="sym-902552"></a>

## FSceneStateBindingCollection::FindBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 24 · function

```
const FSceneStateBindingDesc * FSceneStateBindingCollection::FindBindingDesc(FSceneStateBindingDataHandle InDataHandle) const
```

AST · строки 24–31

```
26 Возвращает BindingDescs.FindByPredicate( [&InDataHandle](const FSceneStateBindingDesc& InDesc) { return InDesc.DataHandle == InDataHandle; })
```

<a id="sym-902553"></a>

## FSceneStateBindingCollection::FindBindingDesc::__anon31ca8c1b0102

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 28 · function

```
FSceneStateBindingCollection::FindBindingDesc::__anon31ca8c1b0102(const FSceneStateBindingDesc& InDesc)
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [&InDataHandle]
29 Возвращает InDesc.DataHandle == InDataHandle
```

<a id="sym-902554"></a>

## FSceneStateBindingCollection::FindResolvedReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 33 · function

```
const FSceneStateBindingResolvedReference * FSceneStateBindingCollection::FindResolvedReference(const FSceneStatePropertyReference & InPropertyReference) const
```

AST · строки 33–40

```
35 Если (ResolvedReferences.IsValidIndex(InPropertyReference.ReferenceIndex))
37   Возвращает &ResolvedReferences[InPropertyReference.ReferenceIndex]
39 Возвращает nullptr
```

<a id="sym-902555"></a>

## FSceneStateBindingCollection::ResolveProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 42 · function

```
uint8 * FSceneStateBindingCollection::ResolveProperty(const FSceneStateBindingResolvedReference & InResolvedReference,FPropertyBindingDataView InDataView) const
```

AST · строки 42–55

```
44 Если (!InDataView.IsValid())
46   Возвращает nullptr
49 Если (!ensure(InDataView.GetStruct() == InResolvedReference.SourceStructType))
51   Возвращает nullptr
54 Возвращает Super::GetAddress(InDataView, InResolvedReference.SourceIndirection, InResolvedReference.SourceLeafProperty)
```

<a id="sym-902556"></a>

## FSceneStateBindingCollection::AddBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 58 · function

```
FPropertyBindingBinding * FSceneStateBindingCollection::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 58–61

```
60 Возвращает &Bindings.Emplace_GetRef(InSourcePath, InTargetPath)
```

<a id="sym-902557"></a>

## FSceneStateBindingCollection::CopyBindingsInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 63 · function

```
void FSceneStateBindingCollection::CopyBindingsInternal(const FGuid InFromStructId,const FGuid InToStructId)
```

AST · строки 63–108

```
65 Операция — struct FFunctionBindingCopyInfo { UE::SceneState::FBindingFunctionInfo FunctionInfo; FPropertyBindingPath SourcePath; FPropertyBindingPath TargetPath; }
72 Объявляет — TArray<TTuple<FGuid, FGuid>, TInlineAllocator<8>> StructIds;
73 Вызывает StructIds.Emplace(InFromStructId, InToStructId)
76 Цикл — for (int32 Index = 0; Index < StructIds.Num(); ++Index)
78   Объявляет — const TTuple<FGuid, FGuid>& StructId = StructIds[Index];
80   Объявляет — TArray<FFunctionBindingCopyInfo, TInlineAllocator<8>> FunctionBindingsToCopy;
82   Вызывает CopyBindingsImplementation(StructId.Get<0>(), StructId.Get<1>(), [ToStructId = StructId.Get<1>(), &FunctionBindingsToCopy](const FPropertyBindingBinding& InBinding) { bool bCanCopyBinding = true; if (const FSceneStateBindingFunction* BindingFunction = InBinding.GetPropertyFunctionNode().GetPtr<const FSceneStateBindingFunction>()) { FFunctionBindingCopyInfo& CopyInfo = FunctionBindingsToCopy.AddDefaulted_GetRef(); CopyInfo.FunctionInfo.FunctionTemplate = BindingFunction->Function; CopyInfo.FunctionInfo.InstanceTemplate = BindingFunction->FunctionInstance; CopyInfo.SourcePath = InBinding.GetSourcePath(); CopyInfo.TargetPath = FPropertyBindingPath(ToStructId, InBinding.GetTargetPath().GetSegments()); bCanCopyBinding = false; } return bCanCopyBinding; })
100   Перебор — for (const FFunctionBindingCopyInfo& CopyInfo : FunctionBindingsToCopy)
102     Объявляет — const FGuid NewId = AddBindingFunction(CopyInfo.FunctionInfo, CopyInfo.SourcePath.GetSegments(), CopyInfo.TargetPath).GetStructID();
105     Вызывает StructIds.AddUnique(TTuple<FGuid, FGuid>{CopyInfo.SourcePath.GetStructID(), NewId})
```

<a id="sym-902558"></a>

## FSceneStateBindingCollection::CopyBindingsInternal::__anon31ca8c1b0202

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 84 · function

```
FSceneStateBindingCollection::CopyBindingsInternal::__anon31ca8c1b0202(const FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 84–97

```
83 Захват лямбды — [ToStructId = StructId.Get<1>(), &FunctionBindingsToCopy]
85 Объявляет — bool bCanCopyBinding = true;
86 Если (const FSceneStateBindingFunction* BindingFunction = InBinding.GetPropertyFunctionNode().GetPtr<const FSceneStateBindingFunction>())
88   Объявляет — FFunctionBindingCopyInfo& CopyInfo = FunctionBindingsToCopy.AddDefaulted_GetRef();
89   Записывает в CopyInfo.FunctionInfo.FunctionTemplate значение BindingFunction->Function
90   Записывает в CopyInfo.FunctionInfo.InstanceTemplate значение BindingFunction->FunctionInstance
91   Записывает в CopyInfo.SourcePath значение InBinding.GetSourcePath()
92   Записывает в CopyInfo.TargetPath значение FPropertyBindingPath(ToStructId, InBinding.GetTargetPath().GetSegments())
94   Записывает в bCanCopyBinding значение false
96 Возвращает bCanCopyBinding
```

<a id="sym-902559"></a>

## FSceneStateBindingCollection::RemoveBindingsInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 110 · function

```
void FSceneStateBindingCollection::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

Передаёт управление Bindings.RemoveAllSwap с аргументами InPredicate. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Bindings.RemoveAllSwap(InPredicate)
```

<a id="sym-902560"></a>

## FSceneStateBindingCollection::HasBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 115 · function

```
bool FSceneStateBindingCollection::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Возвращает результат Bindings.ContainsByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Bindings.ContainsByPredicate(InPredicate)
```

<a id="sym-902561"></a>

## FSceneStateBindingCollection::FindBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 120 · function

```
const FPropertyBindingBinding * FSceneStateBindingCollection::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

Возвращает результат Bindings.FindByPredicate с аргументами InPredicate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Bindings.FindByPredicate(InPredicate)
```

<a id="sym-902562"></a>

## FSceneStateBindingCollection::GetNumBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 126 · function

```
int32 FSceneStateBindingCollection::GetNumBindings() const
```

Возвращает результат Bindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Bindings.Num()
```

<a id="sym-902563"></a>

## FSceneStateBindingCollection::GetNumBindableStructDescriptors

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 131 · function

```
int32 FSceneStateBindingCollection::GetNumBindableStructDescriptors() const
```

Возвращает результат BindingDescs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает BindingDescs.Num()
```

<a id="sym-902564"></a>

## FSceneStateBindingCollection::GetBindableStructDescriptorFromHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 136 · function

```
const FPropertyBindingBindableStructDescriptor * FSceneStateBindingCollection::GetBindableStructDescriptorFromHandle(FConstStructView InSourceHandleView) const
```

AST · строки 136–139

```
138 Возвращает FindBindingDesc(InSourceHandleView.Get<const FSceneStateBindingDataHandle>())
```

<a id="sym-902565"></a>

## FSceneStateBindingCollection::ForEachBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 141 · function

```
void FSceneStateBindingCollection::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 141–147

```
143 Перебор — for (const FSceneStateBinding& Binding : Bindings)
145   Вызывает InFunction(Binding)
```

<a id="sym-902566"></a>

## FSceneStateBindingCollection::ForEachBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 149 · function

```
void FSceneStateBindingCollection::ForEachBinding(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 149–158

```
151 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("Begin and end indices are not valid!"))
153 Цикл — for (int32 BindingIndex = InBegin.Get(); BindingIndex < InEnd.Get(); ++BindingIndex)
155   Вызывает checkf(Bindings.IsValidIndex(BindingIndex), TEXT("Index %d out of bounds! Bindings Num: %d"), BindingIndex, Bindings.Num())
156   Вызывает InFunction(Bindings[BindingIndex], BindingIndex)
```

<a id="sym-902567"></a>

## FSceneStateBindingCollection::ForEachMutableBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 160 · function

```
void FSceneStateBindingCollection::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 160–166

```
162 Перебор — for (FSceneStateBinding& Binding : Bindings)
164   Вызывает InFunction(Binding)
```

<a id="sym-902568"></a>

## FSceneStateBindingCollection::VisitBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 168 · function

```
void FSceneStateBindingCollection::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 168–177

```
170 Перебор — for (const FSceneStateBinding& Binding : Bindings)
172   Если (InFunction(Binding) == EVisitResult::Break)
174     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-902569"></a>

## FSceneStateBindingCollection::VisitBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 179 · function

```
void FSceneStateBindingCollection::VisitBindings(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 179–192

```
182 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("Begin and end indices are not valid!"))
184 Цикл — for (int32 BindingIndex = InBegin.Get(); BindingIndex < InEnd.Get(); ++BindingIndex)
186   Вызывает checkf(Bindings.IsValidIndex(BindingIndex), TEXT("Index %d out of bounds! Bindings Num: %d"), BindingIndex, Bindings.Num())
187   Если (InFunction(Bindings[BindingIndex], BindingIndex) == EVisitResult::Break)
189     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-902570"></a>

## FSceneStateBindingCollection::VisitMutableBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 194 · function

```
void FSceneStateBindingCollection::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 194–203

```
196 Перебор — for (FSceneStateBinding& Binding : Bindings)
198   Если (InFunction(Binding) == EVisitResult::Break)
200     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-902571"></a>

## FSceneStateBindingCollection::OnReset

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 205 · function

```
void FSceneStateBindingCollection::OnReset()
```

AST · строки 205–209

```
207 Вызывает BindingDescs.Reset()
208 Вызывает Bindings.Reset()
```

<a id="sym-902572"></a>

## FSceneStateBindingCollection::VisitSourceStructDescriptorInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 211 · function

```
void FSceneStateBindingCollection::VisitSourceStructDescriptorInternal(TFunctionRef<EVisitResult (const FPropertyBindingBindableStructDescriptor &)> InFunction) const
```

AST · строки 211–220

```
213 Перебор — for (const FSceneStateBindingDesc& BindingDesc : BindingDescs)
215   Если (InFunction(BindingDesc) == EVisitResult::Break)
217     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-902573"></a>

## FSceneStateBindingCollection::OnResolvingPaths

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingCollection.cpp, строка 222 · function

```
bool FSceneStateBindingCollection::OnResolvingPaths()
```

AST · строки 222–254

```
225 Объявляет — bool bResult = true;
227 Вызывает ResolvedReferences.Reset(References.Num())
229 Перебор — for (const FSceneStateBindingReference& Reference : References)
233   Объявляет — FSceneStateBindingResolvedReference& ResolvedReference = ResolvedReferences.AddDefaulted_GetRef();
234   Записывает в ResolvedReference.SourceDataHandle значение Reference.SourceDataHandle
236   Объявляет — const FPropertyBindingBindableStructDescriptor* SourceDesc = FindBindingDesc(Reference.SourceDataHandle);
237   Если (!ensure(SourceDesc))
239     Переходит к следующей итерации — continue;
242   Записывает в ResolvedReference.SourceStructType значение SourceDesc->Struct
244   Объявляет — FPropertyBindingPathIndirection SourceLeafIndirection;
245   Если (!Super::ResolvePath(SourceDesc->Struct, Reference.SourcePropertyPath, ResolvedReference.SourceIndirection, SourceLeafIndirection))
247     Записывает в bResult значение false
250   Записывает в ResolvedReference.SourceLeafProperty значение SourceLeafIndirection.GetProperty()
253 Возвращает bResult
```

<a id="sym-902574"></a>

## FSceneStateBindingDataHandle::MakeExternalDataHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingDataHandle.cpp, строка 5 · function

```
FSceneStateBindingDataHandle FSceneStateBindingDataHandle::MakeExternalDataHandle(const FExternalData & InExternalData)
```

AST · строки 5–13

```
8 Объявляет — FSceneStateBindingDataHandle DataHandle;
9 Записывает в DataHandle.Type значение static_cast<uint16>(InExternalData.Type) << 8
10 Записывает в DataHandle.Index значение GetIndexSafeChecked(InExternalData.Index)
11 Записывает в DataHandle.SubIndex значение GetIndexSafeChecked(InExternalData.SubIndex)
12 Возвращает DataHandle
```

<a id="sym-902575"></a>

## FSceneStateBindingFunction::FSceneStateBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingFunction.cpp, строка 6 · function

```
FSceneStateBindingFunction::FSceneStateBindingFunction(const UE::SceneState::FBindingFunctionInfo & InFunctionInfo)
```

AST · строки 6–11

```
8 Записывает в FunctionId значение FGuid::NewGuid()
9 Записывает в Function значение InFunctionInfo.FunctionTemplate
10 Записывает в FunctionInstance значение InFunctionInfo.InstanceTemplate
```

<a id="sym-902576"></a>

## FSceneStateBindingFunction::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingFunction.cpp, строка 13 · function

```
bool FSceneStateBindingFunction::IsValid() const
```

AST · строки 13–16

```
15 Возвращает FunctionId.IsValid() && Function.IsValid() && FunctionInstance.IsValid()
```

<a id="sym-902577"></a>

## IMPLEMENT_MODULE

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,SceneStateBinding)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-902578"></a>

## UE::SceneState::HandleStructIdChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 13 · function

```
void UE::SceneState::HandleStructIdChanged(UObject & InObject,const FGuid & InOldStructId,const FGuid & InNewStructId)
```

AST · строки 13–63

```
16 Если (!InOldStructId.IsValid())
18   Завершает вызов без значения
21 Объявляет — IPropertyBindingBindingCollectionOwner* const BindingCollectionOwner = InObject.GetImplementingOuter<IPropertyBindingBindingCollectionOwner>();
22 Если (!BindingCollectionOwner)
24   Завершает вызов без значения
27 Объявляет — FPropertyBindingBindingCollection* const BindingCollection = BindingCollectionOwner->GetEditorPropertyBindings();
28 Если (!BindingCollection)
30   Завершает вызов без значения
35 Объявляет — FPropertyBindingDataView SourceDataView;
36 Если (BindingCollectionOwner->GetBindingDataViewByID(InOldStructId, SourceDataView))
38   Вызывает BindingCollection->CopyBindings(InOldStructId, InNewStructId)
39   Завершает вызов без значения
42 Объявляет — auto FixBindingPath = [&InOldStructId, &InNewStructId](FPropertyBindingPath& InBindingPath) { if (InBindingPath.GetStructID() == InOldStructId) { InBindingPath.SetStructID(InNewStructId); } };
52 Вызывает BindingCollection->ForEachMutableBinding( [&FixBindingPath](FPropertyBindingBinding& InBinding) { FixBindingPath(InBinding.GetMutableSourcePath()); FixBindingPath(InBinding.GetMutableTargetPath()); })
59 Объявляет — FStructIdChange Change;
60 Записывает в Change.BindingOwner значение Cast<UObject>(BindingCollectionOwner)
61 Вызывает Change.OldToNewStructIdMap.Add(InOldStructId, InNewStructId)
62 Вызывает OnStructIdChanged.Broadcast(Change)
```

<a id="sym-902579"></a>

## UE::SceneState::HandleStructIdChanged::__anon018d05800102

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 44 · function

```
UE::SceneState::HandleStructIdChanged::__anon018d05800102(FPropertyBindingPath& InBindingPath)
```

Лямбда AST · строки 44–49

```
43 Захват лямбды — [&InOldStructId, &InNewStructId]
45 Если (InBindingPath.GetStructID() == InOldStructId)
47   Вызывает InBindingPath.SetStructID(InNewStructId)
```

<a id="sym-902580"></a>

## UE::SceneState::HandleStructIdChanged::__anon018d05800202

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 54 · function

```
UE::SceneState::HandleStructIdChanged::__anon018d05800202(FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [&FixBindingPath]
55 Вызывает FixBindingPath(InBinding.GetMutableSourcePath())
56 Вызывает FixBindingPath(InBinding.GetMutableTargetPath())
```

<a id="sym-902581"></a>

## UE::SceneState::PatchBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 66 · function

```
void UE::SceneState::PatchBindingCollection(const FPatchBindingParams & InParams)
```

AST · строки 66–71

```
68 Вызывает PatchBindingDescs(InParams)
69 Вызывает PatchBindings(InParams)
70 Вызывает PatchCopyBatches(InParams)
```

<a id="sym-902582"></a>

## UE::SceneState::PatchBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 73 · function

```
void UE::SceneState::PatchBindingDescs(const FPatchBindingParams & InParams)
```

AST · строки 73–88

```
75 Перебор — for (FSceneStateBindingDesc& BindingDesc : InParams.BindingCollection.GetMutableBindingDescs())
77   Если (const UClass* SourceClass = Cast<UClass>(BindingDesc.Struct))
79     Записывает в BindingDesc.Struct значение SourceClass->GetAuthoritativeClass()
82   Если (const UStruct* DataStruct = InParams.FindDataStructFunctor(BindingDesc.DataHandle))
84     Вызывает ensure(!BindingDesc.Struct || DataStruct == BindingDesc.Struct)
85     Записывает в BindingDesc.Struct значение DataStruct
```

<a id="sym-902583"></a>

## UE::SceneState::PatchBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 90 · function

```
void UE::SceneState::PatchBindings(const FPatchBindingParams & InParams)
```

AST · строки 90–113

```
92 Объявляет — auto PatchBindingPaths = [&InParams](FSceneStateBindingDataHandle InDataHandle, FPropertyBindingPath& InPath) { for (FPropertyBindingPathSegment& Segment : InPath.GetMutableSegments()) { if (const UClass* InstanceStruct = Cast<UClass>(Segment.GetInstanceStruct())) { Segment.SetInstanceStruct(InstanceStruct->GetAuthoritativeClass()); } } if (const UStruct* SourceDataStruct = InParams.FindDataStructFunctor(InDataHandle)) { InPath.UpdateSegments(SourceDataStruct); } };
108 Перебор — for (FSceneStateBinding& Binding : InParams.BindingCollection.GetMutableBindings())
110   Вызывает PatchBindingPaths(Binding.SourceDataHandle, Binding.GetMutableSourcePath())
111   Вызывает PatchBindingPaths(Binding.TargetDataHandle, Binding.GetMutableTargetPath())
```

<a id="sym-902584"></a>

## UE::SceneState::PatchBindings::__anon018d05800302

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 93 · function

```
UE::SceneState::PatchBindings::__anon018d05800302(FSceneStateBindingDataHandle InDataHandle, FPropertyBindingPath& InPath)
```

Лямбда AST · строки 93–106

```
92 Захват лямбды — [&InParams]
94 Перебор — for (FPropertyBindingPathSegment& Segment : InPath.GetMutableSegments())
96   Если (const UClass* InstanceStruct = Cast<UClass>(Segment.GetInstanceStruct()))
98     Вызывает Segment.SetInstanceStruct(InstanceStruct->GetAuthoritativeClass())
102 Если (const UStruct* SourceDataStruct = InParams.FindDataStructFunctor(InDataHandle))
104   Вызывает InPath.UpdateSegments(SourceDataStruct)
```

<a id="sym-902585"></a>

## UE::SceneState::PatchCopyBatches

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBindingUtils.cpp, строка 115 · function

```
void UE::SceneState::PatchCopyBatches(const FPatchBindingParams & InParams)
```

AST · строки 115–133

```
117 Перебор — for (FPropertyBindingCopyInfoBatch& CopyBatch : InParams.BindingCollection.GetMutableCopyBatches())
119   Если (const UClass* TargetClass = Cast<UClass>(CopyBatch.TargetStruct.Get().Struct))
121     Записывает в CopyBatch.TargetStruct.GetMutable().Struct значение TargetClass->GetAuthoritativeClass()
124   Если (FSceneStateBindingDesc* TargetDesc = CopyBatch.TargetStruct.GetMutablePtr<FSceneStateBindingDesc>())
126     Если (const UStruct* DataStruct = InParams.FindDataStructFunctor(TargetDesc->DataHandle))
128       Вызывает ensure(!TargetDesc->Struct || DataStruct == TargetDesc->Struct)
129       Записывает в TargetDesc->Struct значение DataStruct
```

<a id="sym-902586"></a>

## FSceneStateBlueprintPropertyReference::BuildFromPinType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBlueprintPropertyReference.cpp, строка 11 · function

```
FSceneStateBlueprintPropertyReference FSceneStateBlueprintPropertyReference::BuildFromPinType(const FEdGraphPinType & InPinType)
```

AST · строки 11–113

```
13 Объявляет — FSceneStateBlueprintPropertyReference PropertyReference;
15 Выбор ветви — switch (InPinType.ContainerType)
17   Ветка EPinContainerType::Array
18     Записывает в PropertyReference.bIsReferenceToArray значение true
19     Выходит из ближайшего цикла или switch — break;
20   Ветка EPinContainerType::Set
21     Вызывает ensureMsgf(false, TEXT("Unsupported container type [Set]"))
22     Выходит из ближайшего цикла или switch — break;
23   Ветка EPinContainerType::Map
24     Вызывает ensureMsgf(false, TEXT("Unsupported container type [Map]"))
25     Выходит из ближайшего цикла или switch — break;
26   Ветка default
27     Выходит из ближайшего цикла или switch — break;
30 Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
32   Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Bool
34 Иначе
34   Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
36     Если (UEnum* Enum = Cast<UEnum>(InPinType.PinSubCategoryObject))
38       Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Enum
39       Записывает в PropertyReference.TypeObject значение InPinType.PinSubCategoryObject.Get()
41     Иначе
43       Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Byte
46   Иначе
46     Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Int)
48       Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Int32
50     Иначе
50       Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Int64)
52         Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Int64
54       Иначе
54         Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Real)
56           Если (InPinType.PinSubCategory == UEdGraphSchema_K2::PC_Float)
58             Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Float
60           Иначе
60             Если (InPinType.PinSubCategory == UEdGraphSchema_K2::PC_Double)
62               Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Double
65         Иначе
65           Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Name)
67             Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Name
69           Иначе
69             Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_String)
71               Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::String
73             Иначе
73               Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Text)
75                 Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Text
77               Иначе
77                 Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Enum)
79                   Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Enum
80                   Записывает в PropertyReference.TypeObject значение InPinType.PinSubCategoryObject.Get()
82                 Иначе
82                   Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
84                     Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Struct
85                     Записывает в PropertyReference.TypeObject значение InPinType.PinSubCategoryObject.Get()
87                   Иначе
87                     Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Object)
89                       Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Object
90                       Записывает в PropertyReference.TypeObject значение InPinType.PinSubCategoryObject.Get()
92                     Иначе
92                       Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject)
94                         Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::SoftObject
95                         Записывает в PropertyReference.TypeObject значение InPinType.PinSubCategoryObject.Get()
97                       Иначе
97                         Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_Class)
99                           Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::Class
100                           Записывает в PropertyReference.TypeObject значение InPinType.PinSubCategoryObject.Get()
102                         Иначе
102                           Если (InPinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass)
104                             Записывает в PropertyReference.ReferenceType значение ESceneStatePropertyReferenceType::SoftClass
105                             Записывает в PropertyReference.TypeObject значение InPinType.PinSubCategoryObject.Get()
107                           Иначе
109                             Вызывает ensureMsgf(false, TEXT("Unhandled pin category %s"), *InPinType.PinCategory.ToString())
112 Возвращает PropertyReference
```

<a id="sym-902587"></a>

## FSceneStateBlueprintPropertyReference::GetReferenceTypeMemberName

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBlueprintPropertyReference.cpp, строка 116 · function

```
FName FSceneStateBlueprintPropertyReference::GetReferenceTypeMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateBlueprintPropertyReference, ReferenceType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateBlueprintPropertyReference, ReferenceType)
```

<a id="sym-902588"></a>

## FSceneStateBlueprintPropertyReference::GetIsReferenceToArrayMemberName

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBlueprintPropertyReference.cpp, строка 121 · function

```
FName FSceneStateBlueprintPropertyReference::GetIsReferenceToArrayMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateBlueprintPropertyReference, bIsReferenceToArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateBlueprintPropertyReference, bIsReferenceToArray)
```

<a id="sym-902589"></a>

## FSceneStateBlueprintPropertyReference::GetTypeObjectMemberName

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStateBlueprintPropertyReference.cpp, строка 126 · function

```
FName FSceneStateBlueprintPropertyReference::GetTypeObjectMemberName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами FSceneStateBlueprintPropertyReference, TypeObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает GET_MEMBER_NAME_CHECKED(FSceneStateBlueprintPropertyReference, TypeObject)
```

<a id="sym-902590"></a>

## UE::SceneState::Private::GetReferenceTypeInfo

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 41 · function

```
FReferenceTypeInfo UE::SceneState::Private::GetReferenceTypeInfo(const FProperty * InReferenceProperty)
```

AST · строки 41–53

```
43 Вызывает check(IsPropertyReference(InReferenceProperty))
45 Объявляет — FString RefType = InReferenceProperty->GetMetaData(Metadata::RefType);
46 Вызывает RefType.RemoveSpacesInline()
48 Объявляет — FReferenceTypeInfo ReferenceTypeInfo;
49 Вызывает RefType.ParseIntoArray(ReferenceTypeInfo.Types, TEXT(","), /*bCullEmpty*/true)
50 Записывает в ReferenceTypeInfo.bIsRefToArray значение InReferenceProperty->HasMetaData(Metadata::IsRefToArray)
51 Записывает в ReferenceTypeInfo.bCanRefToArray значение InReferenceProperty->HasMetaData(Metadata::CanRefToArray)
52 Возвращает ReferenceTypeInfo
```

<a id="sym-902591"></a>

## UE::SceneState::Private::GetReferenceTypeInfo

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 55 · function

```
FReferenceTypeInfo UE::SceneState::Private::GetReferenceTypeInfo(const FSceneStateBlueprintPropertyReference & InPropertyReference)
```

AST · строки 55–88

```
57 Объявляет — const ESceneStatePropertyReferenceType ReferenceType = InPropertyReference.GetReferenceType();
58 Если (ReferenceType == ESceneStatePropertyReferenceType::None)
60   Возвращает FReferenceTypeInfo()
63 Объявляет — UEnum* const ReferenceTypeEnum = StaticEnum<ESceneStatePropertyReferenceType>();
64 Объявляет — const int32 NameIndex = ReferenceTypeEnum->GetIndexByValue(static_cast<int64>(InPropertyReference.GetReferenceType()));
66 Объявляет — FString RefType;
67 Если (ReferenceTypeEnum->HasMetaData(TEXT("ObjectRef"), NameIndex))
69   Объявляет — UObject* const TypeObject = InPropertyReference.GetTypeObject();
70   Записывает в RefType значение TypeObject ? TypeObject->GetPathName() : FString()
73 Иначе
75   Записывает в RefType значение ReferenceTypeEnum->GetMetaData(TEXT("RefType"), NameIndex)
78 Если (RefType.IsEmpty())
80   Возвращает FReferenceTypeInfo()
83 Объявляет — FReferenceTypeInfo ReferenceTypeInfo;
84 Вызывает ReferenceTypeInfo.Types.Add(MoveTemp(RefType))
85 Записывает в ReferenceTypeInfo.bIsRefToArray значение InPropertyReference.IsReferenceToArray()
86 Записывает в ReferenceTypeInfo.bCanRefToArray значение false
87 Возвращает ReferenceTypeInfo
```

<a id="sym-902592"></a>

## UE::SceneState::Private::ArePropertyReferenceCompatible

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 90 · function

```
bool UE::SceneState::Private::ArePropertyReferenceCompatible(const FProperty * InTargetReferenceProperty,const void * InTargetAddress,const FProperty * InSourceReferenceProperty,const void * InSourceAddress)
```

AST · строки 90–99

```
92 Вызывает check(IsPropertyReference(InSourceReferenceProperty) && IsPropertyReference(InTargetReferenceProperty))
94 Объявляет — const TArray<FEdGraphPinType, TInlineAllocator<1>> SourceRefPins = GetPropertyReferencePinTypes(InSourceReferenceProperty, InSourceAddress);
95 Объявляет — const TArray<FEdGraphPinType, TInlineAllocator<1>> TargetRefPins = GetPropertyReferencePinTypes(InTargetReferenceProperty, InTargetAddress);
98 Возвращает SourceRefPins == TargetRefPins
```

<a id="sym-902593"></a>

## UE::SceneState::Private::IsPropertyCompatible

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 101 · function

```
bool UE::SceneState::Private::IsPropertyCompatible(const FString & InTargetType,const FProperty * InTestProperty,bool bInIsTargetRefArray)
```

AST · строки 101–179

```
103 Объявляет — const FName TargetTypeName = *InTargetType;
105 Если (TargetTypeName == TYPE_Wildcard)
107   Возвращает true
109 Если (TargetTypeName == TYPE_AnyStruct)
111   Возвращает InTestProperty->IsA<FStructProperty>()
113 Если (TargetTypeName == TYPE_Bool)
115   Возвращает InTestProperty->IsA<FBoolProperty>()
117 Если (TargetTypeName == TYPE_Byte)
119   Возвращает InTestProperty->IsA<FByteProperty>()
121 Если (TargetTypeName == TYPE_Int32)
123   Возвращает InTestProperty->IsA<FIntProperty>()
125 Если (TargetTypeName == TYPE_Int64)
127   Возвращает InTestProperty->IsA<FInt64Property>()
129 Если (TargetTypeName == TYPE_Float)
131   Возвращает InTestProperty->IsA<FFloatProperty>()
133 Если (TargetTypeName == TYPE_Double)
135   Возвращает InTestProperty->IsA<FDoubleProperty>()
137 Если (TargetTypeName == TYPE_Name)
139   Возвращает InTestProperty->IsA<FNameProperty>()
141 Если (TargetTypeName == TYPE_String)
143   Возвращает InTestProperty->IsA<FStrProperty>()
145 Если (TargetTypeName == TYPE_Text)
147   Возвращает InTestProperty->IsA<FTextProperty>()
150 Объявляет — UField* TargetRefField = UClass::TryFindTypeSlow<UField>(InTargetType);
151 Если (!TargetRefField)
153   Записывает в TargetRefField значение LoadObject<UField>(nullptr, *InTargetType)
156 Если (const FStructProperty* TestStructProperty = CastField<FStructProperty>(InTestProperty))
158   Если (TestStructProperty->Struct && TestStructProperty->Struct->IsChildOf(Cast<UStruct>(TargetRefField)))
160     Возвращает true
163 Иначе
163   Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InTestProperty))
165     Если (ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(Cast<UClass>(TargetRefField)))
167       Возвращает true
170   Иначе
170     Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InTestProperty))
172       Если (EnumProperty->GetEnum() == TargetRefField)
174         Возвращает true
178 Возвращает false
```

<a id="sym-902594"></a>

## UE::SceneState::Private::GetTargetPinType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 182 · function

```
FEdGraphPinType UE::SceneState::Private::GetTargetPinType(const FString & InTargetType,EPinContainerType InContainerType)
```

AST · строки 182–275

```
184 Если (InTargetType.IsEmpty())
186   Возвращает FEdGraphPinType()
189 Объявляет — const FName TargetTypeName = *InTargetType;
191 Объявляет — FEdGraphPinType PinType;
192 Записывает в PinType.ContainerType значение InContainerType
194 Если (TargetTypeName == Private::TYPE_Wildcard)
196   Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
198 Иначе
198   Если (TargetTypeName == Private::TYPE_AnyStruct)
200     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Wildcard
202   Иначе
202     Если (TargetTypeName == Private::TYPE_Bool)
204       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
206     Иначе
206       Если (TargetTypeName == Private::TYPE_Byte)
208         Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
210       Иначе
210         Если (TargetTypeName == Private::TYPE_Int32)
212           Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int
214         Иначе
214           Если (TargetTypeName == Private::TYPE_Int64)
216             Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int64
218           Иначе
218             Если (TargetTypeName == Private::TYPE_Float)
220               Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
221               Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
223             Иначе
223               Если (TargetTypeName == Private::TYPE_Double)
225                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
226                 Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Double
228               Иначе
228                 Если (TargetTypeName == Private::TYPE_Name)
230                   Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
232                 Иначе
232                   Если (TargetTypeName == Private::TYPE_String)
234                     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_String
236                   Иначе
236                     Если (TargetTypeName == Private::TYPE_Text)
238                       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Text
240                     Иначе
242                       Объявляет — UField* TargetRefField = UClass::TryFindTypeSlow<UField>(InTargetType);
243                       Если (!TargetRefField)
245                         Записывает в TargetRefField значение LoadObject<UField>(nullptr, *InTargetType)
248                       Если (UScriptStruct* Struct = Cast<UScriptStruct>(TargetRefField))
250                         Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
251                         Записывает в PinType.PinSubCategoryObject значение Struct
253                       Иначе
253                         Если (UClass* ObjectClass = Cast<UClass>(TargetRefField))
255                           Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
256                           Записывает в PinType.PinSubCategoryObject значение ObjectClass
258                         Иначе
258                           Если (UEnum* Enum = Cast<UEnum>(TargetRefField))
260                             Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Enum
261                             Записывает в PinType.PinSubCategoryObject значение Enum
262                             Если (Enum->GetMaxEnumValue() <= static_cast<int64>(std::numeric_limits<uint8>::max()))
265                               Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
268                           Иначе
270                             Вызывает checkf(false, TEXT("Typename in meta-data (%s) is invalid"), *InTargetType)
274 Возвращает PinType
```

<a id="sym-902595"></a>

## UE::SceneState::Private::GetTargetPinTypes

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 278 · function

```
TArray<FEdGraphPinType,TInlineAllocator<1>> UE::SceneState::Private::GetTargetPinTypes(const FReferenceTypeInfo & InReferenceTypeInfo)
```

AST · строки 278–301

```
280 Объявляет — TArray<FEdGraphPinType, TInlineAllocator<1>> PinTypes;
281 Вызывает PinTypes.Reserve(InReferenceTypeInfo.Types.Num())
283 Объявляет — const EPinContainerType ContainerType = InReferenceTypeInfo.bIsRefToArray ? EPinContainerType::Array : EPinContainerType::None;
287 Перебор — for (const FString& TargetType : InReferenceTypeInfo.Types)
289   Объявляет — const FEdGraphPinType PinType = GetTargetPinType(TargetType, ContainerType);
290   Вызывает PinTypes.Add(PinType)
293   Если (!PinType.IsContainer() && InReferenceTypeInfo.bCanRefToArray)
295     Объявляет — FEdGraphPinType& ContainerPinType = PinTypes.Add_GetRef(PinType);
296     Записывает в ContainerPinType.ContainerType значение EPinContainerType::Array
300 Возвращает PinTypes
```

<a id="sym-902596"></a>

## UE::SceneState::IsPropertyReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 306 · function

```
bool UE::SceneState::IsPropertyReference(const FProperty * InProperty)
```

AST · строки 306–310

```
308 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty);
309 Возвращает StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf<FSceneStatePropertyReference>()
```

<a id="sym-902597"></a>

## UE::SceneState::IsPropertyReferenceCompatible

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 313 · function

```
bool UE::SceneState::IsPropertyReferenceCompatible(const FProperty * InReferenceProperty,const void * InReferenceAddress,const FProperty * InSourceProperty,const void * InSourceAddress)
```

AST · строки 313–363

```
315 Вызывает check(InReferenceProperty && InSourceProperty)
317 Если (!ensure(IsPropertyReference(InReferenceProperty)))
319   Возвращает false
322 Если (IsPropertyReference(InSourceProperty))
324   Возвращает Private::ArePropertyReferenceCompatible(InReferenceProperty, InReferenceAddress, InSourceProperty, InSourceAddress)
327 Объявляет — const FStructProperty* ReferenceStructProperty = CastFieldChecked<FStructProperty>(InReferenceProperty);
328 Вызывает check(ReferenceStructProperty->Struct)
330 Объявляет — Private::FReferenceTypeInfo ReferenceTypeInfo;
332 Если (ReferenceStructProperty->Struct->IsChildOf<FSceneStateBlueprintPropertyReference>())
334   Объявляет — const FSceneStateBlueprintPropertyReference& PropertyReference = *static_cast<const FSceneStateBlueprintPropertyReference*>(InReferenceAddress);
335   Записывает в ReferenceTypeInfo значение Private::GetReferenceTypeInfo(PropertyReference)
337 Иначе
339   Записывает в ReferenceTypeInfo значение Private::GetReferenceTypeInfo(InReferenceProperty)
342 Объявляет — const FProperty* TestProperty = InSourceProperty;
343 Если (ReferenceTypeInfo.bIsRefToArray || ReferenceTypeInfo.bCanRefToArray)
345   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(TestProperty))
347     Записывает в TestProperty значение ArrayProperty->Inner
349   Иначе
349     Если (!ReferenceTypeInfo.bCanRefToArray)
351       Возвращает false
355 Перебор — for (const FString& TargetType : ReferenceTypeInfo.Types)
357   Если (Private::IsPropertyCompatible(TargetType, TestProperty, ReferenceTypeInfo.bIsRefToArray))
359     Возвращает true
362 Возвращает false
```

<a id="sym-902598"></a>

## UE::SceneState::GetPropertyReferencePinType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 365 · function

```
FEdGraphPinType UE::SceneState::GetPropertyReferencePinType(const FProperty * InProperty,const void * InReferenceAddress)
```

AST · строки 365–371

```
367 Объявляет — const TArray<FEdGraphPinType, TInlineAllocator<1>> PropertyReferenceInfo = GetPropertyReferencePinTypes(InProperty, InReferenceAddress);
368 Возвращает !PropertyReferenceInfo.IsEmpty() ? PropertyReferenceInfo[0] : FEdGraphPinType()
```

<a id="sym-902599"></a>

## UE::SceneState::GetPropertyReferencePinTypes

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 373 · function

```
TArray<FEdGraphPinType,TInlineAllocator<1>> UE::SceneState::GetPropertyReferencePinTypes(const FSceneStateBlueprintPropertyReference & InPropertyReference)
```

AST · строки 373–376

```
375 Возвращает Private::GetTargetPinTypes(Private::GetReferenceTypeInfo(InPropertyReference))
```

<a id="sym-902600"></a>

## UE::SceneState::GetPropertyReferencePinTypes

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Private/SceneStatePropertyReferenceUtils.cpp, строка 378 · function

```
TArray<FEdGraphPinType,TInlineAllocator<1>> UE::SceneState::GetPropertyReferencePinTypes(const FProperty * InProperty,const void * InReferenceAddress)
```

AST · строки 378–395

```
380 Если (!ensure(InProperty) || !ensure(IsPropertyReference(InProperty)))
382   Возвращает {}
385 Объявляет — const FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(InProperty);
386 Вызывает check(StructProperty->Struct)
388 Если (StructProperty->Struct->IsChildOf<FSceneStateBlueprintPropertyReference>())
390   Объявляет — const FSceneStateBlueprintPropertyReference& BlueprintPropertyReference = *static_cast<const FSceneStateBlueprintPropertyReference*>(InReferenceAddress);
391   Возвращает GetPropertyReferencePinTypes(BlueprintPropertyReference)
394 Возвращает Private::GetTargetPinTypes(Private::GetReferenceTypeInfo(InProperty))
```

<a id="sym-902601"></a>

## FSceneStateBinding::GetSourceDataHandleStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBinding.h, строка 20 · prototype

```
UE_API FConstStructView FSceneStateBinding::GetSourceDataHandleStruct() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902550)

Комментарий исходника

```
~ Begin FPropertyBindingBinding
```

<a id="sym-902602"></a>

## FSceneStateBindingCollection::GetMutableBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 31 · function

```
TArrayView<FSceneStateBindingDesc> FSceneStateBindingCollection::GetMutableBindingDescs()
```

AST · строки 31–34

```
33 Возвращает BindingDescs
```

<a id="sym-902603"></a>

## FSceneStateBindingCollection::GetMutableBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 36 · function

```
TArrayView<FSceneStateBinding> FSceneStateBindingCollection::GetMutableBindings()
```

AST · строки 36–39

```
38 Возвращает Bindings
```

<a id="sym-902604"></a>

## FSceneStateBindingCollection::GetBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 41 · function

```
TConstArrayView<FSceneStateBinding> FSceneStateBindingCollection::GetBindings() const
```

AST · строки 41–44

```
43 Возвращает Bindings
```

<a id="sym-902605"></a>

## FSceneStateBindingCollection::AddBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 47 · prototype

```
UE_API FPropertyBindingPath FSceneStateBindingCollection::AddBindingFunction(const UE::SceneState::FBindingFunctionInfo & InFunctionInfo,TConstArrayView<FPropertyBindingPathSegment> InSourcePathSegments,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0903.md#sym-902551)

<a id="sym-902606"></a>

## FSceneStateBindingCollection::FindBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 51 · prototype

```
UE_API const FSceneStateBindingDesc * FSceneStateBindingCollection::FindBindingDesc(FSceneStateBindingDataHandle InDataHandle) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902552)

Комментарий исходника

```
Finds the binding desc matching the given data handle
```

<a id="sym-902607"></a>

## FSceneStateBindingCollection::FindResolvedReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 54 · prototype

```
UE_API const FSceneStateBindingResolvedReference * FSceneStateBindingCollection::FindResolvedReference(const FSceneStatePropertyReference & InPropertyReference) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902554)

Комментарий исходника

```
Retrieves the resolved reference for the given property reference
```

<a id="sym-902608"></a>

## FSceneStateBindingCollection::ResolveProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 61 · prototype

```
UE_API uint8 * FSceneStateBindingCollection::ResolveProperty(const FSceneStateBindingResolvedReference & InResolvedReference,FPropertyBindingDataView InDataView) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902555)

Комментарий исходника

```
Resolves the property access for the given reference and data view
@note This does not deal with recursive resolution (for cases where the reference is to another reference).
Prefer using UE::SceneState::ResolveProperty instead.
```

<a id="sym-902609"></a>

## FSceneStateBindingCollection::AddBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 65 · prototype

```
UE_API FPropertyBindingBinding * FSceneStateBindingCollection::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

[Разбор связанной реализации](symbols-0903.md#sym-902556)

<a id="sym-902610"></a>

## FSceneStateBindingCollection::CopyBindingsInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 66 · prototype

```
UE_API void FSceneStateBindingCollection::CopyBindingsInternal(const FGuid InFromStructId,const FGuid InToStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902557)

<a id="sym-902611"></a>

## FSceneStateBindingCollection::RemoveBindingsInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 67 · prototype

```
UE_API void FSceneStateBindingCollection::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

[Разбор связанной реализации](symbols-0903.md#sym-902559)

<a id="sym-902612"></a>

## FSceneStateBindingCollection::HasBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 68 · prototype

```
UE_API bool FSceneStateBindingCollection::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902560)

<a id="sym-902613"></a>

## FSceneStateBindingCollection::FindBindingInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 69 · prototype

```
UE_API const FPropertyBindingBinding * FSceneStateBindingCollection::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902561)

<a id="sym-902614"></a>

## FSceneStateBindingCollection::GetNumBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 71 · prototype

```
UE_API int32 FSceneStateBindingCollection::GetNumBindings() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902562)

<a id="sym-902615"></a>

## FSceneStateBindingCollection::GetNumBindableStructDescriptors

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 72 · prototype

```
UE_API int32 FSceneStateBindingCollection::GetNumBindableStructDescriptors() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902563)

<a id="sym-902616"></a>

## FSceneStateBindingCollection::GetBindableStructDescriptorFromHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 73 · prototype

```
UE_API const FPropertyBindingBindableStructDescriptor * FSceneStateBindingCollection::GetBindableStructDescriptorFromHandle(FConstStructView InSourceHandleView) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902564)

<a id="sym-902617"></a>

## FSceneStateBindingCollection::ForEachBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 74 · prototype

```
UE_API void FSceneStateBindingCollection::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902565)

<a id="sym-902618"></a>

## FSceneStateBindingCollection::ForEachBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 75 · prototype

```
UE_API void FSceneStateBindingCollection::ForEachBinding(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902566)

<a id="sym-902619"></a>

## FSceneStateBindingCollection::ForEachMutableBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 76 · prototype

```
UE_API void FSceneStateBindingCollection::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0903.md#sym-902567)

<a id="sym-902620"></a>

## FSceneStateBindingCollection::VisitBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 77 · prototype

```
UE_API void FSceneStateBindingCollection::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902568)

<a id="sym-902621"></a>

## FSceneStateBindingCollection::VisitBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 78 · prototype

```
UE_API void FSceneStateBindingCollection::VisitBindings(FPropertyBindingIndex16 InBegin,FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902569)

<a id="sym-902622"></a>

## FSceneStateBindingCollection::VisitMutableBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 79 · prototype

```
UE_API void FSceneStateBindingCollection::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

[Разбор связанной реализации](symbols-0903.md#sym-902570)

<a id="sym-902623"></a>

## FSceneStateBindingCollection::OnReset

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 80 · prototype

```
UE_API void FSceneStateBindingCollection::OnReset()
```

[Разбор связанной реализации](symbols-0903.md#sym-902571)

<a id="sym-902624"></a>

## FSceneStateBindingCollection::VisitSourceStructDescriptorInternal

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 81 · prototype

```
UE_API void FSceneStateBindingCollection::VisitSourceStructDescriptorInternal(TFunctionRef<EVisitResult (const FPropertyBindingBindableStructDescriptor &)> InFunction) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902572)

<a id="sym-902625"></a>

## FSceneStateBindingCollection::OnResolvingPaths

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollection.h, строка 82 · prototype

```
UE_API bool FSceneStateBindingCollection::OnResolvingPaths()
```

[Разбор связанной реализации](symbols-0903.md#sym-902573)

<a id="sym-902626"></a>

## ISceneStateBindingCollectionOwner::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollectionOwner.h, строка 30 · prototype

```
FSceneStateBindingCollection & ISceneStateBindingCollectionOwner::GetBindingCollection()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-902627"></a>

## ISceneStateBindingCollectionOwner::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollectionOwner.h, строка 33 · prototype

```
const FSceneStateBindingCollection & ISceneStateBindingCollectionOwner::GetBindingCollection() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-902628"></a>

## ISceneStateBindingCollectionOwner::ForEachBindableFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingCollectionOwner.h, строка 37 · prototype

```
bool ISceneStateBindingCollectionOwner::ForEachBindableFunction(TFunctionRef<bool (const FSceneStateBindingDesc &,const UE::SceneState::FBindingFunctionInfo &)> InFunc) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-902629"></a>

## FSceneStateBindingDataHandle::FSceneStateBindingDataHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 27 · prototype

```
FSceneStateBindingDataHandle::FSceneStateBindingDataHandle()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-902630"></a>

## FSceneStateBindingDataHandle::MakeExternalDataHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 35 · prototype

```
UE_API FSceneStateBindingDataHandle FSceneStateBindingDataHandle::MakeExternalDataHandle(const FExternalData & InExternalData)
```

[Разбор связанной реализации](symbols-0903.md#sym-902574)

<a id="sym-902631"></a>

## FSceneStateBindingDataHandle::FSceneStateBindingDataHandle

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 37 · function

```
FSceneStateBindingDataHandle::FSceneStateBindingDataHandle(ESceneStateDataType InDataType,int32 InDataIndex=INDEX_NONE,int32 InDataSubIndex=INDEX_NONE)
```

AST · строки 37–42

```
38 Инициализирует — : Type(static_cast<uint16>(InDataType)) , Index(GetIndexSafeChecked(InDataIndex)) , SubIndex(GetIndexSafeChecked(InDataSubIndex))
41 Пустое тело функции.
```

<a id="sym-902632"></a>

## FSceneStateBindingDataHandle::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 44 · function

```
bool FSceneStateBindingDataHandle::operator ==(const FSceneStateBindingDataHandle & InOther) const
```

AST · строки 44–47

```
46 Возвращает Type == InOther.Type && Index == InOther.Index && SubIndex == InOther.SubIndex
```

<a id="sym-902633"></a>

## FSceneStateBindingDataHandle::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 49 · function

```
bool FSceneStateBindingDataHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Type и правого операнда InvalidIndex.

AST · строки 49–52

```
51 Возвращает Type != InvalidIndex
```

<a id="sym-902634"></a>

## FSceneStateBindingDataHandle::IsExternalDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 54 · function

```
bool FSceneStateBindingDataHandle::IsExternalDataType() const
```

AST · строки 54–57

```
56 Возвращает Type > std::numeric_limits<uint8>::max()
```

<a id="sym-902635"></a>

## FSceneStateBindingDataHandle::IsDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 59 · function

```
bool FSceneStateBindingDataHandle::IsDataType(ESceneStateDataType InDataType) const
```

AST · строки 59–62

```
61 Возвращает Type == static_cast<uint16>(InDataType)
```

<a id="sym-902636"></a>

## FSceneStateBindingDataHandle::GetDataType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 64 · function

```
uint8 FSceneStateBindingDataHandle::GetDataType() const
```

AST · строки 64–69

```
66 Возвращает IsExternalDataType() ? static_cast<uint8>(Type >> 8) : static_cast<uint8>(Type)
```

<a id="sym-902637"></a>

## FSceneStateBindingDataHandle::GetDataIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 71 · function

```
uint16 FSceneStateBindingDataHandle::GetDataIndex() const
```

AST · строки 71–74

```
73 Возвращает Index
```

<a id="sym-902638"></a>

## FSceneStateBindingDataHandle::GetDataSubIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 76 · function

```
uint16 FSceneStateBindingDataHandle::GetDataSubIndex() const
```

AST · строки 76–79

```
78 Возвращает SubIndex
```

<a id="sym-902639"></a>

## FSceneStateBindingDataHandle::AsNumber

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 81 · function

```
uint64 FSceneStateBindingDataHandle::AsNumber() const
```

AST · строки 81–84

```
83 Возвращает static_cast<uint64>(Type) << 32 | static_cast<uint64>(Index) << 16 | static_cast<uint64>(SubIndex)
```

<a id="sym-902640"></a>

## GetTypeHash

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 86 · function

```
uint32 GetTypeHash(const FSceneStateBindingDataHandle & InDataHandle)
```

AST · строки 86–92

```
88 Объявляет — uint32 Hash = GetTypeHash(InDataHandle.Type);
89 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InDataHandle.Index))
90 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(InDataHandle.SubIndex))
91 Возвращает Hash
```

<a id="sym-902641"></a>

## FSceneStateBindingDataHandle::GetIndexSafeChecked

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDataHandle.h, строка 97 · function

```
uint16 FSceneStateBindingDataHandle::GetIndexSafeChecked(int32 InIndex)
```

AST · строки 97–101

```
99 Вызывает checkf(FMath::IsWithin(InIndex, uint16(0), InvalidIndex) || InIndex == INDEX_NONE, TEXT("Index %d out of bounds! Max: %d"), InIndex, InvalidIndex - 1)
100 Возвращает InIndex == INDEX_NONE ? InvalidIndex : static_cast<uint16>(InIndex)
```

<a id="sym-902642"></a>

## FSceneStateBindingDesc::FSceneStateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDesc.h, строка 14 · prototype

```
FSceneStateBindingDesc::FSceneStateBindingDesc()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-902643"></a>

## FSceneStateBindingDesc::FSceneStateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingDesc.h, строка 17 · function

```
FSceneStateBindingDesc::FSceneStateBindingDesc(const FName InName,const UStruct * InStruct,const FGuid InGuid,const FSceneStateBindingDataHandle & InDataHandle)
```

AST · строки 17–21

```
18 Инициализирует — : Super(InName, InStruct, InGuid) , DataHandle(InDataHandle)
20 Пустое тело функции.
```

<a id="sym-902644"></a>

## FSceneStateBindingFunction::FSceneStateBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingFunction.h, строка 33 · prototype

```
FSceneStateBindingFunction::FSceneStateBindingFunction()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-902645"></a>

## FSceneStateBindingFunction::FSceneStateBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingFunction.h, строка 37 · prototype

```
UE_API FSceneStateBindingFunction::FSceneStateBindingFunction(const UE::SceneState::FBindingFunctionInfo & InFunctionInfo)
```

[Разбор связанной реализации](symbols-0903.md#sym-902575)

Комментарий исходника

```
Initializes the binding function with the given function info
```

<a id="sym-902646"></a>

## FSceneStateBindingFunction::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingFunction.h, строка 40 · prototype

```
UE_API bool FSceneStateBindingFunction::IsValid() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902576)

Комментарий исходника

```
Returns whether this object has a valid function and function instance
```

<a id="sym-902647"></a>

## UE::SceneState::HandleStructIdChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingUtils.h, строка 26 · prototype

```
UE_API void UE::SceneState::HandleStructIdChanged(UObject & InObject,const FGuid & InOldStructId,const FGuid & InNewStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902578)

Комментарий исходника

```
Update the bindings of a source struct id into a target one.
It goes through the given object's outer chain to get to the binding collection owner to do this operation
@param InObject object to use to find the binding collection owner
@param InOldStructId the struct id to queue copy bindings from
@param InNewStructId the struct id to queue copy bindings to
```

<a id="sym-902648"></a>

## UE::SceneState::PatchBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingUtils.h, строка 37 · prototype

```
UE_API void UE::SceneState::PatchBindingCollection(const FPatchBindingParams & InParams)
```

[Разбор связанной реализации](symbols-0903.md#sym-902581)

Комментарий исходника

```
Patches invalidated structs (property bags, user defined structs, etc.) in the given binding collection
```

<a id="sym-902649"></a>

## UE::SceneState::PatchBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingUtils.h, строка 40 · prototype

```
void UE::SceneState::PatchBindingDescs(const FPatchBindingParams & InParams)
```

[Разбор связанной реализации](symbols-0903.md#sym-902582)

Комментарий исходника

```
Patches any invalidated structs (property bags, user defined structs, etc.) in the binding descs of the given binding collection
```

<a id="sym-902650"></a>

## UE::SceneState::PatchBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingUtils.h, строка 43 · prototype

```
void UE::SceneState::PatchBindings(const FPatchBindingParams & InParams)
```

[Разбор связанной реализации](symbols-0903.md#sym-902583)

Комментарий исходника

```
Patches any invalidated structs (property bags, user defined structs, etc.) in the bindings of the given binding collection
```

<a id="sym-902651"></a>

## UE::SceneState::PatchCopyBatches

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBindingUtils.h, строка 46 · prototype

```
void UE::SceneState::PatchCopyBatches(const FPatchBindingParams & InParams)
```

[Разбор связанной реализации](symbols-0903.md#sym-902585)

Комментарий исходника

```
Patches any invalidated structs (property bags, user defined structs, etc.) in the copy batches of the given binding collection
```

<a id="sym-902652"></a>

## FSceneStateBlueprintPropertyReference::BuildFromPinType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 43 · prototype

```
UE_API FSceneStateBlueprintPropertyReference FSceneStateBlueprintPropertyReference::BuildFromPinType(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0903.md#sym-902586)

Комментарий исходника

```
Builds a property reference instance based on the given pin type
```

<a id="sym-902653"></a>

## FSceneStateBlueprintPropertyReference::GetReferenceType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 47 · function

```
ESceneStatePropertyReferenceType FSceneStateBlueprintPropertyReference::GetReferenceType() const
```

AST · строки 47–50

```
49 Возвращает ReferenceType
```

<a id="sym-902654"></a>

## FSceneStateBlueprintPropertyReference::IsReferenceToArray

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 53 · function

```
bool FSceneStateBlueprintPropertyReference::IsReferenceToArray() const
```

AST · строки 53–56

```
55 Возвращает bIsReferenceToArray
```

<a id="sym-902655"></a>

## FSceneStateBlueprintPropertyReference::GetTypeObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 59 · function

```
UObject * FSceneStateBlueprintPropertyReference::GetTypeObject() const
```

AST · строки 59–62

```
61 Возвращает TypeObject
```

<a id="sym-902656"></a>

## FSceneStateBlueprintPropertyReference::operator ==

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 64 · function

```
bool FSceneStateBlueprintPropertyReference::operator ==(const FSceneStateBlueprintPropertyReference & InOther) const
```

AST · строки 64–69

```
66 Возвращает ReferenceType == InOther.ReferenceType && bIsReferenceToArray == InOther.bIsReferenceToArray && TypeObject == InOther.TypeObject
```

<a id="sym-902657"></a>

## FSceneStateBlueprintPropertyReference::GetReferenceTypeMemberName

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 72 · prototype

```
UE_API FName FSceneStateBlueprintPropertyReference::GetReferenceTypeMemberName()
```

[Разбор связанной реализации](symbols-0903.md#sym-902587)

Комментарий исходника

```
Get Property Member Name functions
```

<a id="sym-902658"></a>

## FSceneStateBlueprintPropertyReference::GetIsReferenceToArrayMemberName

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 73 · prototype

```
UE_API FName FSceneStateBlueprintPropertyReference::GetIsReferenceToArrayMemberName()
```

[Разбор связанной реализации](symbols-0903.md#sym-902588)

<a id="sym-902659"></a>

## FSceneStateBlueprintPropertyReference::GetTypeObjectMemberName

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStateBlueprintPropertyReference.h, строка 74 · prototype

```
UE_API FName FSceneStateBlueprintPropertyReference::GetTypeObjectMemberName()
```

[Разбор связанной реализации](symbols-0903.md#sym-902589)

<a id="sym-902660"></a>

## FSceneStatePropertyReference::IsValidIndex

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReference.h, строка 39 · function

```
bool FSceneStatePropertyReference::IsValidIndex() const
```

Результат определяет оператор != для левого операнда ReferenceIndex и правого операнда IndexCapacity.

AST · строки 39–42

```
41 Возвращает ReferenceIndex != IndexCapacity
```

<a id="sym-902661"></a>

## UE::SceneState::IsPropertyReference

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 19 · prototype

```
UE_API bool UE::SceneState::IsPropertyReference(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0903.md#sym-902596)

Комментарий исходника

```
Returns whether the given property is a struct property of struct FSceneStatePropertyReference
```

<a id="sym-902662"></a>

## UE::SceneState::IsPropertyReferenceCompatible

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 23 · prototype

```
UE_API bool UE::SceneState::IsPropertyReferenceCompatible(const FProperty * InReferenceProperty,const void * InReferenceAddress,const FProperty * InSourceProperty,const void * InSourceAddress)
```

[Разбор связанной реализации](symbols-0903.md#sym-902597)

Комментарий исходника

```
Returns whether a source property is compatible with the reference property
```

<a id="sym-902663"></a>

## UE::SceneState::GetPropertyReferencePinType

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 26 · prototype

```
UE_API FEdGraphPinType UE::SceneState::GetPropertyReferencePinType(const FProperty * InProperty,const void * InReferenceAddress)
```

[Разбор связанной реализации](symbols-0903.md#sym-902598)

Комментарий исходника

```
Returns the first graph pin type based on a given Property Reference property's meta-data
```

<a id="sym-902664"></a>

## UE::SceneState::GetPropertyReferencePinTypes

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 29 · prototype

```
UE_API TArray<FEdGraphPinType,TInlineAllocator<1>> UE::SceneState::GetPropertyReferencePinTypes(const FSceneStateBlueprintPropertyReference & InPropertyReference)
```

[Разбор связанной реализации](symbols-0903.md#sym-902599)

Комментарий исходника

```
Returns the graph pin type based on a given Property Reference
```

<a id="sym-902665"></a>

## UE::SceneState::GetPropertyReferencePinTypes

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 32 · prototype

```
UE_API TArray<FEdGraphPinType,TInlineAllocator<1>> UE::SceneState::GetPropertyReferencePinTypes(const FProperty * InProperty,const void * InReferenceAddress)
```

[Разбор связанной реализации](symbols-0903.md#sym-902600)

Комментарий исходника

```
Returns the graph pin types based on a given Property Reference property's meta-data
```

<a id="sym-902666"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 43 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-902667"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 52 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 52–55

```
54 Возвращает InProperty && InProperty->IsA<FBoolProperty>()
```

<a id="sym-902668"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 61 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 61–64

```
63 Возвращает InProperty && InProperty->IsA<FByteProperty>()
```

<a id="sym-902669"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 70 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 70–73

```
72 Возвращает InProperty && InProperty->IsA<FIntProperty>()
```

<a id="sym-902670"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 79 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 79–82

```
81 Возвращает InProperty && InProperty->IsA<FInt64Property>()
```

<a id="sym-902671"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 88 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 88–91

```
90 Возвращает InProperty && InProperty->IsA<FFloatProperty>()
```

<a id="sym-902672"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 97 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 97–100

```
99 Возвращает InProperty && InProperty->IsA<FDoubleProperty>()
```

<a id="sym-902673"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 106 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 106–109

```
108 Возвращает InProperty && InProperty->IsA<FNameProperty>()
```

<a id="sym-902674"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 115 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 115–118

```
117 Возвращает InProperty && InProperty->IsA<FStrProperty>()
```

<a id="sym-902675"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 124 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 124–127

```
126 Возвращает InProperty && InProperty->IsA<FTextProperty>()
```

<a id="sym-902676"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 133 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 133–137

```
135 Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(InProperty);
136 Возвращает ArrayProperty && TDataTypeHelper<typename InDataType::ElementType>::IsValid(*ArrayProperty->Inner)
```

<a id="sym-902677"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 143 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 143–147

```
145 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(InProperty);
146 Возвращает StructProperty && StructProperty->Struct && StructProperty->Struct->IsChildOf(TBaseStructure<InDataType>::Get())
```

<a id="sym-902678"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 153 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 153–157

```
155 Объявляет — const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(InProperty);
156 Возвращает ObjectProperty && ObjectProperty->PropertyClass && ObjectProperty->PropertyClass->IsChildOf(TRemovePointer<InDataType>::Type::StaticClass())
```

<a id="sym-902679"></a>

## UE::SceneState::TDataTypeHelper::IsValid

Plugins/VirtualProduction/SceneState/Source/SceneStateBinding/Public/SceneStatePropertyReferenceUtils.h, строка 163 · function

```
bool UE::SceneState::TDataTypeHelper::IsValid(const FProperty * InProperty)
```

AST · строки 163–167

```
165 Объявляет — const FEnumProperty* EnumProperty = CastField<FEnumProperty>(InProperty);
166 Возвращает EnumProperty && EnumProperty->GetEnum() == StaticEnum<InDataType>()
```

<a id="sym-902680"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::FBlueprintAction_Graph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/Actions/SceneStateBlueprintAction_Graph.cpp, строка 14 · function

```
UE::SceneState::Graph::FBlueprintAction_Graph::FBlueprintAction_Graph(const FArguments & InArgs)
```

AST · строки 14–34

```
16 Записывает в EdGraph значение InArgs.Graph
17 Записывает в GraphType значение InArgs.GraphType
18 Записывает в Grouping значение InArgs.Grouping
19 Записывает в SectionID значение InArgs.SectionID
20 Записывает в Icon значение InArgs.Icon
22 Если (EdGraph)
24   Записывает в FuncName значение EdGraph->GetFName()
26   Если (const UEdGraphSchema* Schema = EdGraph->GetSchema())
28     Объявляет — FGraphDisplayInfo DisplayInfo;
29     Вызывает Schema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
31     Вызывает UpdateSearchData(MoveTemp(DisplayInfo.DisplayName), MoveTemp(DisplayInfo.Tooltip), InArgs.Category, FText())
```

<a id="sym-902681"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::StaticGetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/Actions/SceneStateBlueprintAction_Graph.cpp, строка 36 · function

```
FName UE::SceneState::Graph::FBlueprintAction_Graph::StaticGetTypeId()
```

AST · строки 36–40

```
38 Объявляет — static FName Type = TEXT("UE::SceneState::Graph::FBlueprintAction_Graph");
39 Возвращает Type
```

<a id="sym-902682"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::GetPaletteIcon

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/Actions/SceneStateBlueprintAction_Graph.cpp, строка 42 · function

```
const FSlateBrush * UE::SceneState::Graph::FBlueprintAction_Graph::GetPaletteIcon() const
```

Возвращает результат Icon.GetIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает Icon.GetIcon()
```

<a id="sym-902683"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::GetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/Actions/SceneStateBlueprintAction_Graph.cpp, строка 47 · function

```
FName UE::SceneState::Graph::FBlueprintAction_Graph::GetTypeId() const
```

Возвращает результат StaticGetTypeId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает StaticGetTypeId()
```

<a id="sym-902684"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::MovePersistentItemToCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/Actions/SceneStateBlueprintAction_Graph.cpp, строка 52 · function

```
void UE::SceneState::Graph::FBlueprintAction_Graph::MovePersistentItemToCategory(const FText & InNewCategory)
```

AST · строки 52–66

```
54 Объявляет — USceneStateMachineGraph* const StateMachineGraph = Cast<USceneStateMachineGraph>(EdGraph);
57 Если (StateMachineGraph && GraphType == EEdGraphSchemaAction_K2Graph::Graph)
59   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(EdGraph);
61   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStateMachineGraphCategory", "Set Category"));
62   Вызывает StateMachineGraph->Modify()
63   Записывает в StateMachineGraph->Category значение InNewCategory
64   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-902685"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::GetReorderIndexInContainer

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/Actions/SceneStateBlueprintAction_Graph.cpp, строка 68 · function

```
int32 UE::SceneState::Graph::FBlueprintAction_Graph::GetReorderIndexInContainer() const
```

Возвращает результат FindIndexOfGraphInParent с аргументами EdGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает FindIndexOfGraphInParent(EdGraph)
```

<a id="sym-902686"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::ReorderToBeforeAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/Actions/SceneStateBlueprintAction_Graph.cpp, строка 73 · function

```
bool UE::SceneState::Graph::FBlueprintAction_Graph::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

AST · строки 73–96

```
75 Если (OtherAction->GetTypeId() != GetTypeId())
77   Возвращает false
80 Объявляет — const int32 CurrentIndex = GetReorderIndexInContainer();
81 Объявляет — const int32 TargetIndex = OtherAction->GetReorderIndexInContainer();
83 Если (CurrentIndex == INDEX_NONE || TargetIndex == INDEX_NONE || CurrentIndex == TargetIndex)
85   Возвращает false
88 Если (MoveGraph(EdGraph, TargetIndex))
91   Вызывает MovePersistentItemToCategory(OtherAction->GetCategory())
92   Возвращает true
95 Возвращает false
```

<a id="sym-902687"></a>

## USceneStateBlueprint::USceneStateBlueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 28 · function

```
USceneStateBlueprint::USceneStateBlueprint(const FObjectInitializer & InObjectInitializer)
```

AST · строки 28–45

```
29 Инициализирует — : Super(InObjectInitializer)
31 Записывает в RootId значение FGuid::NewGuid()
33 Записывает в OnRenameVariableReferencesHandle значение FBlueprintEditorUtils::OnRenameVariableReferencesEvent.AddUObject(this , &USceneStateBlueprint::OnRenameVariableReferences)
36 Записывает в OnGraphParametersChangedHandle значение USceneStateMachineGraph::OnParametersChanged().AddUObject(this , &USceneStateBlueprint::OnGraphParametersChanged)
39 Записывает в OnStateParametersChangedHandle значение USceneStateMachineStateNode::OnParametersChanged().AddUObject(this , &USceneStateBlueprint::OnStateParametersChanged)
42 Ветка препроцессора — #if WITH_EDITOR
43   Вызывает BindingCollection.SetBindingsOwner(this)
```

<a id="sym-902688"></a>

## USceneStateBlueprint::FindExtension

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 47 · function

```
UBlueprintExtension * USceneStateBlueprint::FindExtension(TSubclassOf<UBlueprintExtension> InClass) const
```

AST · строки 47–61

```
49 Объявляет — const TObjectPtr<UBlueprintExtension>* FoundExtension = GetExtensions().FindByPredicate( [InClass](UBlueprintExtension* InExtension) { return InExtension && InExtension->IsA(InClass); });
55 Если (FoundExtension)
57   Возвращает *FoundExtension
60 Возвращает nullptr
```

<a id="sym-902689"></a>

## USceneStateBlueprint::FindExtension::__anon061bdb230102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 51 · function

```
USceneStateBlueprint::FindExtension::__anon061bdb230102(UBlueprintExtension* InExtension)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [InClass]
52 Возвращает InExtension && InExtension->IsA(InClass)
```

<a id="sym-902690"></a>

## USceneStateBlueprint::CreateRootBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 63 · function

```
FSceneStateBindingDesc USceneStateBlueprint::CreateRootBinding() const
```

AST · строки 63–67

```
65 Объявляет — using namespace UE::SceneState::Graph;
66 Возвращает CreateBindingDesc(*this)
```

<a id="sym-902691"></a>

## USceneStateBlueprint::GetBindingStructs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 69 · function

```
void USceneStateBlueprint::GetBindingStructs(const FGetBindableStructsParams & InParams,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs) const
```

AST · строки 69–136

```
71 Объявляет — using namespace UE::SceneState::Graph;
73 Объявляет — auto GatherDefaultBindingDescs = [This=this, &InParams, &OutBindingDescs]() { if (InParams.bIncludeGlobalDescs) { GetGlobalBindingDescs(*This, InParams.TargetStructId, OutBindingDescs); } if (InParams.bIncludeFunctions) { GetFunctionBindingDescs(*This, InParams.TargetStructId, OutBindingDescs); } };
87 Если (USceneStateMachineGraph* SceneStateMachine = FindStateMachineMatchingId(*this, InParams.TargetStructId))
89   Вызывает GatherDefaultBindingDescs()
90   Вызывает GetStateMachineBindingDescs(*this, *SceneStateMachine, OutBindingDescs)
91   Завершает вызов без значения
95 Если (USceneStateMachineStateNode* StateNode = FindStateMatchingId(*this, InParams.TargetStructId))
97   Вызывает GatherDefaultBindingDescs()
98   Вызывает GetStateBindingDescs(StateNode, OutBindingDescs, FString())
99   Завершает вызов без значения
103 Если (USceneStateMachineTransitionNode* TransitionNode = FindTransitionMatchingId(*this, InParams.TargetStructId))
105   Вызывает GatherDefaultBindingDescs()
106   Вызывает GetTransitionBindingDescs(*this, *TransitionNode, OutBindingDescs)
107   Завершает вызов без значения
114 Если (const USceneStateMachineTaskNode* TargetTaskNode = FindTaskNodeContainingId(*this, InParams.TargetStructId))
116   Вызывает GatherDefaultBindingDescs()
117   Вызывает GetTaskBindingDescs(*this, *TargetTaskNode, OutBindingDescs)
118   Завершает вызов без значения
122 Объявляет — FGuid OwnerStructId;
123 Если (const FSceneStateBindingFunction* BindingFunction = FindBindingFunctionMatchingId(*this, InParams.TargetStructId, &OwnerStructId))
125   Вызывает GatherDefaultBindingDescs()
128   Объявляет — const FGetBindableStructsParams Params { .TargetStructId = OwnerStructId, .bIncludeGlobalDescs = false, .bIncludeFunctions = InParams.bIncludeFunctions, };
134   Вызывает GetBindingStructs(Params, OutBindingDescs)
```

<a id="sym-902692"></a>

## USceneStateBlueprint::GetBindingStructs::__anon061bdb230202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 75 · function

```
USceneStateBlueprint::GetBindingStructs::__anon061bdb230202()
```

Лямбда AST · строки 75–84

```
74 Захват лямбды — [This=this, &InParams, &OutBindingDescs]
76 Если (InParams.bIncludeGlobalDescs)
78   Вызывает GetGlobalBindingDescs(*This, InParams.TargetStructId, OutBindingDescs)
80 Если (InParams.bIncludeFunctions)
82   Вызывает GetFunctionBindingDescs(*This, InParams.TargetStructId, OutBindingDescs)
```

<a id="sym-902693"></a>

## USceneStateBlueprint::ForEachBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 138 · function

```
bool USceneStateBlueprint::ForEachBindingFunction(TFunctionRef<bool (const FSceneStateBindingFunction &,const FPropertyBindingBinding &)> InFunc) const
```

AST · строки 138–152

```
140 Перебор — for (const FPropertyBindingBinding& Binding : BindingCollection.GetBindings())
142   Объявляет — const FSceneStateBindingFunction* BindingFunction = Binding.GetPropertyFunctionNode().GetPtr<const FSceneStateBindingFunction>();
143   Если (BindingFunction && BindingFunction->IsValid())
145     Если (!InFunc(*BindingFunction, Binding))
147       Возвращает false
151 Возвращает true
```

<a id="sym-902694"></a>

## USceneStateBlueprint::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 154 · function

```
FSceneStateBindingCollection & USceneStateBlueprint::GetBindingCollection()
```

Границы Ctags · строки 154–157

```
156 Возвращает BindingCollection
```

<a id="sym-902695"></a>

## USceneStateBlueprint::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 159 · function

```
const FSceneStateBindingCollection & USceneStateBlueprint::GetBindingCollection() const
```

Границы Ctags · строки 159–162

```
161 Возвращает BindingCollection
```

<a id="sym-902696"></a>

## USceneStateBlueprint::ForEachBindableFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 164 · function

```
bool USceneStateBlueprint::ForEachBindableFunction(TFunctionRef<bool (const FSceneStateBindingDesc &,const UE::SceneState::FBindingFunctionInfo &)> InFunc) const
```

AST · строки 164–199

```
166 Объявляет — const FName MD_Category = TEXT("Category");
168 Объявляет — const FText Section = LOCTEXT("BindingFunctionsSectionLabel", "Functions");
171 Перебор — for (const UScriptStruct* Struct : TObjectRange<UScriptStruct>())
173   Если (!Struct->IsChildOf<FSceneStateFunction>() || Struct->HasMetaData(UE::SceneState::Editor::MD_Hidden))
175     Переходит к следующей итерации — continue;
178   Объявляет — const UScriptStruct* InstanceType = TInstancedStruct<FSceneStateFunction>(Struct).Get().GetFunctionDataType();
180   Объявляет — FSceneStateBindingDesc BindingDesc;
181   Записывает в BindingDesc.Struct значение InstanceType
182   Записывает в BindingDesc.Name значение *Struct->GetDisplayNameText().ToString()
183   Записывает в BindingDesc.ID значение FGuid::NewDeterministicGuid(Struct->GetStructPathName().ToString())
184   Записывает в BindingDesc.Section значение Section
185   Записывает в BindingDesc.Category значение Struct->GetMetaData(MD_Category)
186   Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::Function)
188   Объявляет — UE::SceneState::FBindingFunctionInfo FunctionInfo;
189   Записывает в FunctionInfo.FunctionTemplate значение FConstStructView(Struct)
190   Записывает в FunctionInfo.InstanceTemplate значение FConstStructView(InstanceType)
192   Если (!InFunc(BindingDesc, FunctionInfo))
194     Возвращает false
198 Возвращает true
```

<a id="sym-902697"></a>

## USceneStateBlueprint::GetBindableStructs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 201 · function

```
void USceneStateBlueprint::GetBindableStructs(const FGuid InTargetStructId,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

AST · строки 201–212

```
203 Объявляет — const FGetBindableStructsParams Params { .TargetStructId = InTargetStructId, .bIncludeFunctions = false, };
209 Объявляет — TArray<TInstancedStruct<FSceneStateBindingDesc>> BindingDescs;
210 Вызывает GetBindingStructs(Params, BindingDescs)
211 Вызывает OutStructDescs.Append(MoveTemp(BindingDescs))
```

<a id="sym-902698"></a>

## USceneStateBlueprint::GetBindableStructByID

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 214 · function

```
bool USceneStateBlueprint::GetBindableStructByID(const FGuid InStructId,TInstancedStruct<FPropertyBindingBindableStructDescriptor> & OutStructDesc) const
```

AST · строки 214–225

```
216 Объявляет — using namespace UE::SceneState::Graph;
218 Объявляет — TInstancedStruct<FSceneStateBindingDesc> BindingDesc;
219 Если (FindBindingDescById(*this, InStructId, BindingDesc))
221   Записывает в OutStructDesc значение MoveTemp(BindingDesc)
222   Возвращает true
224 Возвращает false
```

<a id="sym-902699"></a>

## USceneStateBlueprint::GetBindingDataViewByID

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 227 · function

```
bool USceneStateBlueprint::GetBindingDataViewByID(const FGuid InStructId,FPropertyBindingDataView & OutDataView) const
```

AST · строки 227–231

```
229 Объявляет — using namespace UE::SceneState::Graph;
230 Возвращает FindDataViewById(*this, InStructId, OutDataView)
```

<a id="sym-902700"></a>

## USceneStateBlueprint::GetEditorPropertyBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 233 · function

```
FPropertyBindingBindingCollection * USceneStateBlueprint::GetEditorPropertyBindings()
```

Применяет унарный оператор & к BindingCollection и возвращает результат.

AST · строки 233–236

```
235 Возвращает &BindingCollection
```

<a id="sym-902701"></a>

## USceneStateBlueprint::GetEditorPropertyBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 238 · function

```
const FPropertyBindingBindingCollection * USceneStateBlueprint::GetEditorPropertyBindings() const
```

Применяет унарный оператор & к BindingCollection и возвращает результат.

AST · строки 238–241

```
240 Возвращает &BindingCollection
```

<a id="sym-902702"></a>

## USceneStateBlueprint::CanCreateParameter

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 243 · function

```
bool USceneStateBlueprint::CanCreateParameter(const FGuid InStructId) const
```

AST · строки 243–249

```
245 Объявляет — using namespace UE::SceneState::Graph;
248 Возвращает InStructId == GetRootId() || FindStateMachineMatchingId(*this, InStructId) || FindStateMatchingId(*this, InStructId)
```

<a id="sym-902703"></a>

## USceneStateBlueprint::CreateParametersForStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 251 · function

```
void USceneStateBlueprint::CreateParametersForStruct(const FGuid InStructId,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

AST · строки 251–271

```
253 Объявляет — using namespace UE::SceneState::Graph;
255 Если (InStructId == GetRootId())
257   Вызывает CreateBlueprintVariables(this, InOutCreationDescs)
258   Завершает вызов без значения
261 Если (USceneStateMachineGraph* StateMachineGraph = FindStateMachineMatchingId(*this, InStructId))
263   Вызывает CreateUniquelyNamedPropertiesInPropertyBag(InOutCreationDescs, StateMachineGraph->Parameters)
264   Завершает вызов без значения
267 Если (USceneStateMachineStateNode* StateNode = FindStateMatchingId(*this, InStructId))
269   Вызывает CreateUniquelyNamedPropertiesInPropertyBag(InOutCreationDescs, StateNode->Parameters)
```

<a id="sym-902704"></a>

## USceneStateBlueprint::AppendBindablePropertyFunctionStructs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 273 · function

```
void USceneStateBlueprint::AppendBindablePropertyFunctionStructs(TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & InOutStructs) const
```

AST · строки 273–281

```
275 Вызывает ForEachBindableFunction( [&InOutStructs](const FSceneStateBindingDesc& InBindingDesc, const UE::SceneState::FBindingFunctionInfo& InFunctionInfo) { InOutStructs.Add(TInstancedStruct<FSceneStateBindingDesc>::Make(InBindingDesc)); return true; // continue })
```

<a id="sym-902705"></a>

## USceneStateBlueprint::AppendBindablePropertyFunctionStructs::__anon061bdb230302

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 277 · function

```
USceneStateBlueprint::AppendBindablePropertyFunctionStructs::__anon061bdb230302(const FSceneStateBindingDesc& InBindingDesc, const UE::SceneState::FBindingFunctionInfo& InFunctionInfo)
```

Лямбда AST · строки 277–280

```
276 Захват лямбды — [&InOutStructs]
278 Вызывает InOutStructs.Add(TInstancedStruct<FSceneStateBindingDesc>::Make(InBindingDesc))
279 Возвращает true
```

<a id="sym-902706"></a>

## USceneStateBlueprint::SetSceneStateSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 283 · function

```
void USceneStateBlueprint::SetSceneStateSchema(TSubclassOf<USceneStateSchema> InSchemaClass)
```

Выполняет присваивание SceneStateSchemaClass из InSchemaClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 283–286

```
285 Записывает в SceneStateSchemaClass значение InSchemaClass
```

<a id="sym-902707"></a>

## USceneStateBlueprint::GetSceneStateSchemaClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 288 · function

```
TSubclassOf<USceneStateSchema> USceneStateBlueprint::GetSceneStateSchemaClass() const
```

AST · строки 288–291

```
290 Возвращает SceneStateSchemaClass
```

<a id="sym-902708"></a>

## USceneStateBlueprint::SetObjectBeingDebugged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 293 · function

```
void USceneStateBlueprint::SetObjectBeingDebugged(UObject * InNewObject)
```

AST · строки 293–304

```
295 Объявляет — using namespace UE::SceneState;
297 Вызывает Super::SetObjectBeingDebugged(InNewObject)
299 Объявляет — Graph::FBlueprintDebugObjectChange Change;
300 Записывает в Change.Blueprint значение this
301 Записывает в Change.DebugObject значение CurrentObjectBeingDebugged.Get()
303 Вызывает Graph::OnBlueprintDebugObjectChanged.Broadcast(Change)
```

<a id="sym-902709"></a>

## USceneStateBlueprint::GetBlueprintClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 306 · function

```
UClass * USceneStateBlueprint::GetBlueprintClass() const
```

Возвращает результат USceneStateGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает USceneStateGeneratedClass::StaticClass()
```

<a id="sym-902710"></a>

## USceneStateBlueprint::GetReparentingRules

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 311 · function

```
void USceneStateBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

AST · строки 311–314

```
313 Вызывает OutAllowedChildrenOfClasses.Add(USceneStateGeneratedClass::StaticClass())
```

<a id="sym-902711"></a>

## USceneStateBlueprint::SupportedByDefaultBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 316 · function

```
bool USceneStateBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 316–319

```
318 Возвращает false
```

<a id="sym-902712"></a>

## USceneStateBlueprint::LoadModulesRequiredForCompilation

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 321 · function

```
void USceneStateBlueprint::LoadModulesRequiredForCompilation()
```

AST · строки 321–327

```
325 Объявляет — constexpr const TCHAR* SceneStateBlueprintEditorModule = TEXT("SceneStateBlueprintEditor");
326 Вызывает FModuleManager::Get().LoadModule(SceneStateBlueprintEditorModule)
```

<a id="sym-902713"></a>

## USceneStateBlueprint::IsValidForBytecodeOnlyRecompile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 329 · function

```
bool USceneStateBlueprint::IsValidForBytecodeOnlyRecompile() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 329–332

```
331 Возвращает false
```

<a id="sym-902714"></a>

## USceneStateBlueprint::Serialize

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 334 · function

```
void USceneStateBlueprint::Serialize(FArchive & Ar)
```

AST · строки 334–338

```
336 Вызывает Super::Serialize(Ar)
337 Вызывает Ar.UsingCustomVersion(UE::SceneState::FVersion::Guid)
```

<a id="sym-902715"></a>

## USceneStateBlueprint::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 340 · function

```
void USceneStateBlueprint::PostLoad()
```

AST · строки 340–357

```
342 Вызывает Super::PostLoad()
346 Если (GetLinkerCustomVersion(UE::SceneState::FVersion::Guid) < UE::SceneState::FVersion::Schema)
348   Если (UClass* const MotionDesignSchemaClass = FindObject<UClass>(nullptr, TEXT("/Script/AvalancheSceneState.AvaSceneStateSchema")))
350     Вызывает SetSceneStateSchema(MotionDesignSchemaClass)
352   Иначе
352     Если (UClass* const GameplaySchemaClass = FindObject<UClass>(nullptr, TEXT("/Script/SceneStateGameplay.SceneStateGameplaySchema")))
354       Вызывает SetSceneStateSchema(GameplaySchemaClass)
```

<a id="sym-902716"></a>

## USceneStateBlueprint::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 359 · function

```
void USceneStateBlueprint::BeginDestroy()
```

AST · строки 359–371

```
361 Вызывает Super::BeginDestroy()
363 Вызывает FBlueprintEditorUtils::OnRenameVariableReferencesEvent.Remove(OnRenameVariableReferencesHandle)
364 Вызывает OnRenameVariableReferencesHandle.Reset()
366 Вызывает USceneStateMachineGraph::OnParametersChanged().Remove(OnGraphParametersChangedHandle)
367 Вызывает OnGraphParametersChangedHandle.Reset()
369 Вызывает USceneStateMachineStateNode::OnParametersChanged().Remove(OnStateParametersChangedHandle)
370 Вызывает OnStateParametersChangedHandle.Reset()
```

<a id="sym-902717"></a>

## USceneStateBlueprint::OnRenameVariableReferences

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 373 · function

```
void USceneStateBlueprint::OnRenameVariableReferences(UBlueprint * InBlueprint,UClass * InVariableClass,const FName & InOldVariableName,const FName & InNewVariableName)
```

AST · строки 373–387

```
375 Если (InBlueprint != this)
377   Завершает вызов без значения
381 Вызывает BindingCollection.ForEachMutableBinding( [This=this, InOldVariableName, InNewVariableName](FPropertyBindingBinding& InBinding) { This->RenameVariableReferenceInPath(InBinding.GetMutableSourcePath(), InOldVariableName, InNewVariableName); This->RenameVariableReferenceInPath(InBinding.GetMutableTargetPath(), InOldVariableName, InNewVariableName); })
```

<a id="sym-902718"></a>

## USceneStateBlueprint::OnRenameVariableReferences::__anon061bdb230402

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 383 · function

```
USceneStateBlueprint::OnRenameVariableReferences::__anon061bdb230402(FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 383–386

```
382 Захват лямбды — [This=this, InOldVariableName, InNewVariableName]
384 Вызывает This->RenameVariableReferenceInPath(InBinding.GetMutableSourcePath(), InOldVariableName, InNewVariableName)
385 Вызывает This->RenameVariableReferenceInPath(InBinding.GetMutableTargetPath(), InOldVariableName, InNewVariableName)
```

<a id="sym-902719"></a>

## USceneStateBlueprint::RenameVariableReferenceInPath

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 389 · function

```
void USceneStateBlueprint::RenameVariableReferenceInPath(FPropertyBindingPath & InPath,FName InOldVariableName,FName InNewVariableName)
```

AST · строки 389–418

```
392 Если (InPath.GetStructID() != GetRootId())
394   Завершает вызов без значения
397 Объявляет — TArrayView<FPropertyBindingPathSegment> Segments = InPath.GetMutableSegments();
398 Если (Segments.IsEmpty())
400   Завершает вызов без значения
404 Объявляет — FPropertyBindingPathSegment& Segment = Segments[0];
406 Если (Segment.GetName() == InOldVariableName)
408   Объявляет — const FString OldPath = InPath.ToString();
410   Вызывает Segment.SetName(InNewVariableName)
412   Вызывает UE_LOGF(LogSceneStateBlueprint, Log, "Renamed blueprint variable binding segment '%ls' to '%ls'. (OldPath: %ls ---> New Path: %ls)" , *InOldVariableName.ToString() , *InNewVariableName.ToString() , *OldPath , *InPath.ToString())
```

<a id="sym-902720"></a>

## USceneStateBlueprint::OnGraphParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 420 · function

```
void USceneStateBlueprint::OnGraphParametersChanged(USceneStateMachineGraph * InGraph)
```

AST · строки 420–433

```
422 Если (!InGraph)
424   Завершает вызов без значения
427 Вызывает BindingCollection.ForEachMutableBinding( [This=this, InGraph](FPropertyBindingBinding& InBinding) { This->UpdateParametersBindings(InBinding.GetMutableSourcePath(), InGraph->ParametersId, InGraph->Parameters); This->UpdateParametersBindings(InBinding.GetMutableTargetPath(), InGraph->ParametersId, InGraph->Parameters); })
```

<a id="sym-902721"></a>

## USceneStateBlueprint::OnGraphParametersChanged::__anon061bdb230502

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 429 · function

```
USceneStateBlueprint::OnGraphParametersChanged::__anon061bdb230502(FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 429–432

```
428 Захват лямбды — [This=this, InGraph]
430 Вызывает This->UpdateParametersBindings(InBinding.GetMutableSourcePath(), InGraph->ParametersId, InGraph->Parameters)
431 Вызывает This->UpdateParametersBindings(InBinding.GetMutableTargetPath(), InGraph->ParametersId, InGraph->Parameters)
```

<a id="sym-902722"></a>

## USceneStateBlueprint::OnStateParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 435 · function

```
void USceneStateBlueprint::OnStateParametersChanged(USceneStateMachineStateNode * InStateNode)
```

AST · строки 435–448

```
437 Если (!InStateNode)
439   Завершает вызов без значения
442 Вызывает BindingCollection.ForEachMutableBinding( [This=this, InStateNode](FPropertyBindingBinding& InBinding) { This->UpdateParametersBindings(InBinding.GetMutableSourcePath(), InStateNode->ParametersId, InStateNode->Parameters); This->UpdateParametersBindings(InBinding.GetMutableTargetPath(), InStateNode->ParametersId, InStateNode->Parameters); })
```

<a id="sym-902723"></a>

## USceneStateBlueprint::OnStateParametersChanged::__anon061bdb230602

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 444 · function

```
USceneStateBlueprint::OnStateParametersChanged::__anon061bdb230602(FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 444–447

```
443 Захват лямбды — [This=this, InStateNode]
445 Вызывает This->UpdateParametersBindings(InBinding.GetMutableSourcePath(), InStateNode->ParametersId, InStateNode->Parameters)
446 Вызывает This->UpdateParametersBindings(InBinding.GetMutableTargetPath(), InStateNode->ParametersId, InStateNode->Parameters)
```

<a id="sym-902724"></a>

## USceneStateBlueprint::UpdateParametersBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprint.cpp, строка 450 · function

```
void USceneStateBlueprint::UpdateParametersBindings(FPropertyBindingPath & InPath,const FGuid & InParametersId,const FInstancedPropertyBag & InParameters)
```

AST · строки 450–488

```
453 Если (InPath.GetStructID() != InParametersId)
455   Завершает вызов без значения
458 Объявляет — TArrayView<FPropertyBindingPathSegment> Segments = InPath.GetMutableSegments();
459 Если (Segments.IsEmpty())
461   Завершает вызов без значения
465 Объявляет — FPropertyBindingPathSegment& Segment = Segments[0];
467 Если (const FPropertyBagPropertyDesc* Property = InParameters.FindPropertyDescByID(Segment.GetPropertyGuid()))
469   Объявляет — const FName SegmentName = Segment.GetName();
471   Если (SegmentName != Property->Name)
473     Если (GUndo)
475       Вызывает Modify()
478     Объявляет — const FString OldPath = InPath.ToString();
479     Вызывает Segment.SetName(Property->Name)
481     Вызывает UE_LOGF(LogSceneStateBlueprint, Log, "Renamed parameter variable binding segment '%ls' to '%ls'. (OldPath: %ls ---> New Path: %ls)" , *SegmentName.ToString() , *Property->Name.ToString() , *OldPath , *InPath.ToString())
```

<a id="sym-902725"></a>

## UE::SceneState::Graph::Private::GetParametersSectionLabel

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 27 · function

```
FText UE::SceneState::Graph::Private::GetParametersSectionLabel()
```

Возвращает результат LOCTEXT с аргументами "ParametersSectionLabel", "Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает LOCTEXT("ParametersSectionLabel", "Parameters")
```

<a id="sym-902726"></a>

## UE::SceneState::Graph::FindStateMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 34 · function

```
USceneStateMachineStateNode * UE::SceneState::Graph::FindStateMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

AST · строки 34–50

```
36 Объявляет — USceneStateMachineStateNode* FoundNode = nullptr;
38 Вызывает VisitNodes(InBlueprint.StateMachineGraphs, [&FoundNode, &InStructId](USceneStateMachineNode* InNode, EIterationResult& IterationResult) { USceneStateMachineStateNode* StateNode = Cast<USceneStateMachineStateNode>(InNode); if (StateNode && StateNode->ParametersId == InStructId) { FoundNode = StateNode; IterationResult = EIterationResult::Break; } })
49 Возвращает FoundNode
```

<a id="sym-902727"></a>

## UE::SceneState::Graph::FindStateMatchingId::__anon1a72d72f0102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 40 · function

```
UE::SceneState::Graph::FindStateMatchingId::__anon1a72d72f0102(USceneStateMachineNode* InNode, EIterationResult& IterationResult)
```

Лямбда AST · строки 40–47

```
39 Захват лямбды — [&FoundNode, &InStructId]
41 Объявляет — USceneStateMachineStateNode* StateNode = Cast<USceneStateMachineStateNode>(InNode);
42 Если (StateNode && StateNode->ParametersId == InStructId)
44   Записывает в FoundNode значение StateNode
45   Записывает в IterationResult значение EIterationResult::Break
```

<a id="sym-902728"></a>

## UE::SceneState::Graph::GetStateBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 52 · function

```
void UE::SceneState::Graph::GetStateBindingDescs(const USceneStateMachineStateNode * InStateNode,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs,FString InCategory)
```

AST · строки 52–99

```
54 Если (!InStateNode)
56   Завершает вызов без значения
59 Объявляет — const FText Section = LOCTEXT("EventsSectionLabel", "Events");
62 Перебор — for (const FSceneStateEventHandler& EventHandler : InStateNode->GetEventHandlers())
64   Объявляет — const USceneStateEventSchemaObject* EventSchema = EventHandler.GetEventSchemaHandle().GetEventSchema();
65   Если (EventSchema && EventSchema->Struct)
67     Объявляет — FSceneStateBindingDesc BindingDesc;
68     Записывает в BindingDesc.ID значение EventHandler.GetHandlerId()
69     Записывает в BindingDesc.Name значение EventSchema->Name
70     Записывает в BindingDesc.Struct значение EventSchema->Struct
71     Записывает в BindingDesc.Category значение InCategory
72     Записывает в BindingDesc.Section значение Section
74     Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(MoveTemp(BindingDesc)))
78 Объявляет — USceneStateMachineGraph* StateMachineGraph = Cast<USceneStateMachineGraph>(InStateNode->GetGraph());
79 Если (!StateMachineGraph)
81   Завершает вызов без значения
85 Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*StateMachineGraph)))
88 Если (InCategory.IsEmpty())
90   Обновляет InCategory операцией += с TEXT("|")
92 Обновляет InCategory операцией += с InStateNode->GetNodeName().ToString()
94 Если (USceneStateMachineStateNode* ParentStateNode = StateMachineGraph->GetParentStateNode())
96   Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*ParentStateNode)))
97   Вызывает GetStateBindingDescs(ParentStateNode, OutBindingDescs, InCategory)
```

<a id="sym-902729"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 101 · function

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateBlueprint & InBlueprint)
```

AST · строки 101–109

```
103 Объявляет — FSceneStateBindingDesc BindingDesc;
104 Записывает в BindingDesc.Name значение TEXT("Variables")
105 Записывает в BindingDesc.ID значение InBlueprint.GetRootId()
106 Записывает в BindingDesc.Struct значение InBlueprint.GeneratedClass
107 Записывает в BindingDesc.Section значение LOCTEXT("BlueprintSectionLabel", "Blueprint")
108 Возвращает BindingDesc
```

<a id="sym-902730"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 111 · function

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateMachineGraph & InGraph)
```

AST · строки 111–119

```
113 Объявляет — FSceneStateBindingDesc BindingDesc;
114 Записывает в BindingDesc.Name значение TEXT("State Machine Parameters")
115 Записывает в BindingDesc.ID значение InGraph.ParametersId
116 Записывает в BindingDesc.Struct значение InGraph.Parameters.GetPropertyBagStruct()
117 Записывает в BindingDesc.Section значение Private::GetParametersSectionLabel()
118 Возвращает BindingDesc
```

<a id="sym-902731"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 121 · function

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateMachineStateNode & InStateNode)
```

AST · строки 121–129

```
123 Объявляет — FSceneStateBindingDesc BindingDesc;
124 Записывает в BindingDesc.Name значение TEXT("State Parameters")
125 Записывает в BindingDesc.ID значение InStateNode.ParametersId
126 Записывает в BindingDesc.Struct значение InStateNode.Parameters.GetPropertyBagStruct()
127 Записывает в BindingDesc.Section значение Private::GetParametersSectionLabel()
128 Возвращает BindingDesc
```

<a id="sym-902732"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 131 · function

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateMachineTransitionNode & InTransitionNode)
```

AST · строки 131–139

```
133 Объявляет — FSceneStateBindingDesc BindingDesc;
134 Записывает в BindingDesc.Name значение TEXT("Transition Parameters")
135 Записывает в BindingDesc.ID значение InTransitionNode.GetParametersId()
136 Записывает в BindingDesc.Struct значение InTransitionNode.GetParameters().GetPropertyBagStruct()
137 Записывает в BindingDesc.Section значение Private::GetParametersSectionLabel()
138 Возвращает BindingDesc
```

<a id="sym-902733"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 141 · function

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const FSceneStateBindingFunction & InBindingFunctionChecked)
```

AST · строки 141–148

```
143 Объявляет — FSceneStateBindingDesc BindingDesc;
144 Записывает в BindingDesc.Struct значение InBindingFunctionChecked.FunctionInstance.GetScriptStruct()
145 Записывает в BindingDesc.Name значение *InBindingFunctionChecked.Function.GetScriptStruct()->GetDisplayNameText().ToString()
146 Записывает в BindingDesc.ID значение InBindingFunctionChecked.FunctionId
147 Возвращает BindingDesc
```

<a id="sym-902734"></a>

## UE::SceneState::Graph::GetGlobalBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 150 · function

```
void UE::SceneState::Graph::GetGlobalBindingDescs(const USceneStateBlueprint & InBlueprint,const FGuid & InTargetStructId,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

AST · строки 150–153

```
152 Вызывает OutBindingDescs.Add(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(InBlueprint)))
```

<a id="sym-902735"></a>

## UE::SceneState::Graph::GetFunctionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 155 · function

```
void UE::SceneState::Graph::GetFunctionBindingDescs(const USceneStateBlueprint & InBlueprint,const FGuid & InTargetStructId,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

AST · строки 155–170

```
157 Перебор — for (const FPropertyBindingBinding& Binding : InBlueprint.GetBindingCollection().GetBindings())
159   Если (Binding.GetTargetPath().GetStructID() != InTargetStructId)
161     Переходит к следующей итерации — continue;
164   Объявляет — const FSceneStateBindingFunction* BindingFunction = Binding.GetPropertyFunctionNode().GetPtr<const FSceneStateBindingFunction>();
165   Если (BindingFunction && BindingFunction->IsValid())
167     Вызывает OutBindingDescs.Add(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*BindingFunction)))
```

<a id="sym-902736"></a>

## UE::SceneState::Graph::FindStateMachineMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 172 · function

```
USceneStateMachineGraph * UE::SceneState::Graph::FindStateMachineMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

AST · строки 172–187

```
174 Объявляет — USceneStateMachineGraph* FoundGraph = nullptr;
176 Вызывает VisitGraphs(InBlueprint.StateMachineGraphs, [&FoundGraph, &InStructId](USceneStateMachineGraph* InGraph, EIterationResult& IterationResult) { if (InGraph->ParametersId == InStructId) { FoundGraph = InGraph; IterationResult = EIterationResult::Break; } })
186 Возвращает FoundGraph
```

<a id="sym-902737"></a>

## UE::SceneState::Graph::FindStateMachineMatchingId::__anon1a72d72f0202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 178 · function

```
UE::SceneState::Graph::FindStateMachineMatchingId::__anon1a72d72f0202(USceneStateMachineGraph* InGraph, EIterationResult& IterationResult)
```

Лямбда AST · строки 178–184

```
177 Захват лямбды — [&FoundGraph, &InStructId]
179 Если (InGraph->ParametersId == InStructId)
181   Записывает в FoundGraph значение InGraph
182   Записывает в IterationResult значение EIterationResult::Break
```

<a id="sym-902738"></a>

## UE::SceneState::Graph::GetStateMachineBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 189 · function

```
void UE::SceneState::Graph::GetStateMachineBindingDescs(const USceneStateBlueprint & InBlueprint,const USceneStateMachineGraph & InGraph,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

AST · строки 189–200

```
192 Объявляет — USceneStateMachineStateNode* ParentStateNode = InGraph.GetTypedOuter<USceneStateMachineStateNode>();
195 Если (ParentStateNode)
197   Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*ParentStateNode)))
198   Вызывает GetStateBindingDescs(ParentStateNode, OutBindingDescs, FString())
```

<a id="sym-902739"></a>

## UE::SceneState::Graph::FindTaskNodeContainingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 202 · function

```
USceneStateMachineTaskNode * UE::SceneState::Graph::FindTaskNodeContainingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

AST · строки 202–219

```
204 Объявляет — USceneStateMachineTaskNode* FoundNode = nullptr;
206 Вызывает VisitNodes(InBlueprint.StateMachineGraphs, [&FoundNode, &InStructId](USceneStateMachineNode* InNode, EIterationResult& IterationResult) { USceneStateMachineTaskNode* TaskNode = Cast<USceneStateMachineTaskNode>(InNode); FStructView DataView; if (TaskNode && TaskNode->FindDataViewById(InStructId, DataView)) { FoundNode = TaskNode; IterationResult = EIterationResult::Break; } })
218 Возвращает FoundNode
```

<a id="sym-902740"></a>

## UE::SceneState::Graph::FindTaskNodeContainingId::__anon1a72d72f0302

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 208 · function

```
UE::SceneState::Graph::FindTaskNodeContainingId::__anon1a72d72f0302(USceneStateMachineNode* InNode, EIterationResult& IterationResult)
```

Лямбда AST · строки 208–216

```
207 Захват лямбды — [&FoundNode, &InStructId]
209 Объявляет — USceneStateMachineTaskNode* TaskNode = Cast<USceneStateMachineTaskNode>(InNode);
210 Объявляет — FStructView DataView;
211 Если (TaskNode && TaskNode->FindDataViewById(InStructId, DataView))
213   Записывает в FoundNode значение TaskNode
214   Записывает в IterationResult значение EIterationResult::Break
```

<a id="sym-902741"></a>

## UE::SceneState::Graph::GetTaskBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 221 · function

```
void UE::SceneState::Graph::GetTaskBindingDescs(const USceneStateBlueprint & InBlueprint,const USceneStateMachineTaskNode & InTaskNode,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

AST · строки 221–243

```
224 Если (USceneStateMachineStateNode* const StateNode = USceneStateMachineGraphSchema::FindConnectedStateNode(&InTaskNode))
226   Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*StateNode)))
227   Вызывает GetStateBindingDescs(StateNode, OutBindingDescs, FString())
230 Иначе
230   Если (USceneStateMachineGraph* StateMachineGraph = Cast<USceneStateMachineGraph>(InTaskNode.GetGraph()))
233     Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*StateMachineGraph)))
236     Объявляет — USceneStateMachineStateNode* ParentStateNode = StateMachineGraph->GetTypedOuter<USceneStateMachineStateNode>();
237     Если (ParentStateNode)
239       Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*ParentStateNode)))
240       Вызывает GetStateBindingDescs(ParentStateNode, OutBindingDescs, FString())
```

<a id="sym-902742"></a>

## UE::SceneState::Graph::FindBindingFunctionMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 245 · function

```
const FSceneStateBindingFunction * UE::SceneState::Graph::FindBindingFunctionMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId,FGuid * OutOwnerStructId)
```

AST · строки 245–265

```
247 Объявляет — const FSceneStateBindingFunction* Result = nullptr;
249 Вызывает InBlueprint.ForEachBindingFunction( [&InStructId, &Result, OutOwnerStructId](const FSceneStateBindingFunction& InBindingFunction, const FPropertyBindingBinding& InBinding) { if (InBindingFunction.FunctionId == InStructId) { Result = &InBindingFunction; if (OutOwnerStructId) { *OutOwnerStructId = InBinding.GetTargetPath().GetStructID(); } return false; // break } return true; // continue })
264 Возвращает Result
```

<a id="sym-902743"></a>

## UE::SceneState::Graph::FindBindingFunctionMatchingId::__anon1a72d72f0402

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 251 · function

```
UE::SceneState::Graph::FindBindingFunctionMatchingId::__anon1a72d72f0402(const FSceneStateBindingFunction& InBindingFunction, const FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 251–262

```
250 Захват лямбды — [&InStructId, &Result, OutOwnerStructId]
252 Если (InBindingFunction.FunctionId == InStructId)
254   Записывает в Result значение &InBindingFunction
255   Если (OutOwnerStructId)
257     Записывает в *OutOwnerStructId значение InBinding.GetTargetPath().GetStructID()
259   Возвращает false
261 Возвращает true
```

<a id="sym-902744"></a>

## UE::SceneState::Graph::FindTransitionMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 267 · function

```
USceneStateMachineTransitionNode * UE::SceneState::Graph::FindTransitionMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

AST · строки 267–283

```
269 Объявляет — USceneStateMachineTransitionNode* FoundNode = nullptr;
271 Вызывает VisitNodes(InBlueprint.StateMachineGraphs, [&FoundNode, &InStructId](USceneStateMachineNode* InNode, EIterationResult& IterationResult) { USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(InNode); if (TransitionNode && TransitionNode->GetParametersId() == InStructId) { FoundNode = TransitionNode; IterationResult = EIterationResult::Break; } })
282 Возвращает FoundNode
```

<a id="sym-902745"></a>

## UE::SceneState::Graph::FindTransitionMatchingId::__anon1a72d72f0502

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 273 · function

```
UE::SceneState::Graph::FindTransitionMatchingId::__anon1a72d72f0502(USceneStateMachineNode* InNode, EIterationResult& IterationResult)
```

Лямбда AST · строки 273–280

```
272 Захват лямбды — [&FoundNode, &InStructId]
274 Объявляет — USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(InNode);
275 Если (TransitionNode && TransitionNode->GetParametersId() == InStructId)
277   Записывает в FoundNode значение TransitionNode
278   Записывает в IterationResult значение EIterationResult::Break
```

<a id="sym-902746"></a>

## UE::SceneState::Graph::GetTransitionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 285 · function

```
void UE::SceneState::Graph::GetTransitionBindingDescs(const USceneStateBlueprint & InBlueprint,const USceneStateMachineTransitionNode & InTransitionNode,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

AST · строки 285–301

```
288 Если (USceneStateMachineGraph* StateMachineGraph = Cast<USceneStateMachineGraph>(InTransitionNode.GetGraph()))
291   Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*StateMachineGraph)))
294   Объявляет — USceneStateMachineStateNode* ParentStateNode = StateMachineGraph->GetTypedOuter<USceneStateMachineStateNode>();
295   Если (ParentStateNode)
297     Вызывает OutBindingDescs.Emplace(TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*ParentStateNode)))
298     Вызывает GetStateBindingDescs(ParentStateNode, OutBindingDescs, FString())
```

<a id="sym-902747"></a>

## UE::SceneState::Graph::FindBindingDescById

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 303 · function

```
bool UE::SceneState::Graph::FindBindingDescById(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId,TInstancedStruct<FSceneStateBindingDesc> & OutBindingDesc)
```

AST · строки 303–419

```
305 Если (InStructId == InBlueprint.GetRootId())
307   Записывает в OutBindingDesc значение TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(InBlueprint))
308   Возвращает true
311 Операция — enum class EResult : uint8 { NotFound, FoundInvalid, FoundValid, }
317 Объявляет — EResult Result = EResult::NotFound;
319 Вызывает VisitGraphs(InBlueprint.StateMachineGraphs, [&InStructId, &OutBindingDesc, &Result](USceneStateMachineGraph* InGraph, EIterationResult& IterationResult) { if (InGraph->ParametersId == InStructId) { Result = EResult::FoundInvalid; IterationResult = EIterationResult::Break; FSceneStateBindingDesc BindingDesc = CreateBindingDesc(*InGraph); if (BindingDesc.Struct) { OutBindingDesc = TInstancedStruct<FSceneStateBindingDesc>::Make(MoveTemp(BindingDesc)); Result = EResult::FoundValid; } } })
337 Если (Result != EResult::NotFound)
339   Возвращает Result == EResult::FoundValid
342 Вызывает VisitNodes(InBlueprint.StateMachineGraphs, [&InStructId, &OutBindingDesc, &Result](USceneStateMachineNode* InNode, EIterationResult& IterationResult) { if (USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(InNode)) { if (TransitionNode->GetParametersId() == InStructId) { // Found but not yet valid. Result = EResult::FoundInvalid; IterationResult = EIterationResult::Break; FSceneStateBindingDesc BindingDesc = CreateBindingDesc(*TransitionNode); if (BindingDesc.Struct) { // Found valid binding OutBindingDesc = TInstancedStruct<FSceneStateBindingDesc>::Make(MoveTemp(BindingDesc)); Result = EResult::FoundValid; } } } else if (USceneStateMachineStateNode* StateNode = Cast<USceneStateMachineStateNode>(InNode)) { if (StateNode->ParametersId == InStructId) { // Found but not yet valid. Result = EResult::FoundInvalid; IterationResult = EIterationResult::Break; FSceneStateBindingDesc BindingDesc = CreateBindingDesc(*StateNode); if (BindingDesc.Struct) { // Found valid binding OutBindingDesc = TInstancedStruct<FSceneStateBindingDesc>::Make(MoveTemp(BindingDesc)); Result = EResult::FoundValid; } } else { for (const FSceneStateEventHandler& EventHandler : StateNode->GetEventHandlers()) { if (EventHandler.GetHandlerId() != InStructId) { continue; } const USceneStateEventSchemaObject* EventSchema = EventHandler.GetEventSchemaHandle().GetEventSchema(); if (EventSchema && EventSchema->Struct) { OutBindingDesc = TInstancedStruct<FSceneStateBindingDesc>::Make(); FSceneStateBindingDesc& StructDesc = OutBindingDesc.GetMutable(); StructDesc.ID = EventHandler.GetHandlerId(); StructDesc.Name = EventSchema->Name; StructDesc.Struct = EventSchema->Struct; IterationResult = EIterationResult::Break; Result = EResult::FoundValid; return; } } } } })
407 Если (Result != EResult::NotFound)
409   Возвращает Result == EResult::FoundValid
412 Если (const FSceneStateBindingFunction* BindingFunction = FindBindingFunctionMatchingId(InBlueprint, InStructId))
414   Записывает в OutBindingDesc значение TInstancedStruct<FSceneStateBindingDesc>::Make(CreateBindingDesc(*BindingFunction))
415   Возвращает true
418 Возвращает false
```

<a id="sym-902748"></a>

## UE::SceneState::Graph::FindBindingDescById::__anon1a72d72f0602

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 321 · function

```
UE::SceneState::Graph::FindBindingDescById::__anon1a72d72f0602(USceneStateMachineGraph* InGraph, EIterationResult& IterationResult)
```

Лямбда AST · строки 321–334

```
320 Захват лямбды — [&InStructId, &OutBindingDesc, &Result]
322 Если (InGraph->ParametersId == InStructId)
324   Записывает в Result значение EResult::FoundInvalid
325   Записывает в IterationResult значение EIterationResult::Break
327   Объявляет — FSceneStateBindingDesc BindingDesc = CreateBindingDesc(*InGraph);
328   Если (BindingDesc.Struct)
330     Записывает в OutBindingDesc значение TInstancedStruct<FSceneStateBindingDesc>::Make(MoveTemp(BindingDesc))
331     Записывает в Result значение EResult::FoundValid
```

<a id="sym-902749"></a>

## UE::SceneState::Graph::FindBindingDescById::__anon1a72d72f0702

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 344 · function

```
UE::SceneState::Graph::FindBindingDescById::__anon1a72d72f0702(USceneStateMachineNode* InNode, EIterationResult& IterationResult)
```

Лямбда AST · строки 344–404

```
343 Захват лямбды — [&InStructId, &OutBindingDesc, &Result]
345 Если (USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(InNode))
347   Если (TransitionNode->GetParametersId() == InStructId)
350     Записывает в Result значение EResult::FoundInvalid
351     Записывает в IterationResult значение EIterationResult::Break
353     Объявляет — FSceneStateBindingDesc BindingDesc = CreateBindingDesc(*TransitionNode);
354     Если (BindingDesc.Struct)
357       Записывает в OutBindingDesc значение TInstancedStruct<FSceneStateBindingDesc>::Make(MoveTemp(BindingDesc))
358       Записывает в Result значение EResult::FoundValid
362 Иначе
362   Если (USceneStateMachineStateNode* StateNode = Cast<USceneStateMachineStateNode>(InNode))
364     Если (StateNode->ParametersId == InStructId)
367       Записывает в Result значение EResult::FoundInvalid
368       Записывает в IterationResult значение EIterationResult::Break
370       Объявляет — FSceneStateBindingDesc BindingDesc = CreateBindingDesc(*StateNode);
371       Если (BindingDesc.Struct)
374         Записывает в OutBindingDesc значение TInstancedStruct<FSceneStateBindingDesc>::Make(MoveTemp(BindingDesc))
375         Записывает в Result значение EResult::FoundValid
378     Иначе
380       Перебор — for (const FSceneStateEventHandler& EventHandler : StateNode->GetEventHandlers())
382         Если (EventHandler.GetHandlerId() != InStructId)
384           Переходит к следующей итерации — continue;
387         Объявляет — const USceneStateEventSchemaObject* EventSchema = EventHandler.GetEventSchemaHandle().GetEventSchema();
388         Если (EventSchema && EventSchema->Struct)
390           Записывает в OutBindingDesc значение TInstancedStruct<FSceneStateBindingDesc>::Make()
392           Объявляет — FSceneStateBindingDesc& StructDesc = OutBindingDesc.GetMutable();
393           Записывает в StructDesc.ID значение EventHandler.GetHandlerId()
394           Записывает в StructDesc.Name значение EventSchema->Name
395           Записывает в StructDesc.Struct значение EventSchema->Struct
397           Записывает в IterationResult значение EIterationResult::Break
398           Записывает в Result значение EResult::FoundValid
399           Завершает вызов без значения
```

<a id="sym-902750"></a>

## UE::SceneState::Graph::FindDataViewById

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 421 · function

```
bool UE::SceneState::Graph::FindDataViewById(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId,FPropertyBindingDataView & OutDataView)
```

AST · строки 421–510

```
423 Если (InStructId == InBlueprint.GetRootId())
425   Записывает в OutDataView значение FPropertyBindingDataView(InBlueprint.GeneratedClass, InBlueprint.GeneratedClass->GetDefaultObject())
426   Возвращает true
429 Объявляет — bool bDataViewFound = false;
431 Вызывает VisitGraphs(InBlueprint.StateMachineGraphs, [&InStructId, &OutDataView, &bDataViewFound](USceneStateMachineGraph* InGraph, EIterationResult& IterationResult) { if (InGraph->ParametersId == InStructId) { OutDataView = InGraph->Parameters.GetMutableValue(); bDataViewFound = true; IterationResult = EIterationResult::Break; } })
443 Если (bDataViewFound)
445   Возвращает true
448 Вызывает VisitNodes(InBlueprint.StateMachineGraphs, [&InStructId, &OutDataView, &bDataViewFound](USceneStateMachineNode* InNode, EIterationResult& IterationResult) { USceneStateMachineTaskNode* TaskNode = Cast<USceneStateMachineTaskNode>(InNode); FStructView TaskInstanceDataView; if (TaskNode && TaskNode->FindDataViewById(InStructId, TaskInstanceDataView)) { OutDataView = TaskInstanceDataView; bDataViewFound = true; IterationResult = EIterationResult::Break; return; // stop execution } if (USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(InNode)) { if (TransitionNode->GetParametersId() == InStructId) { OutDataView = TransitionNode->GetParametersMutable().GetMutableValue(); bDataViewFound = true; IterationResult = EIterationResult::Break; } } // When finding the Data View for Blueprints, search all States for the Parameters or Event Handler matching the Struct Id else if (USceneStateMachineStateNode* StateNode = Cast<USceneStateMachineStateNode>(InNode)) { if (StateNode->ParametersId == InStructId) { OutDataView = StateNode->Parameters.GetMutableValue(); bDataViewFound = true; IterationResult = EIterationResult::Break; } else { for (const FSceneStateEventHandler& EventHandler : StateNode->GetEventHandlers()) { if (EventHandler.GetHandlerId() != InStructId) { continue; } OutDataView = EventHandler.GetEventSchemaHandle().GetDefaultDataView(); bDataViewFound = true; IterationResult = EIterationResult::Break; return; // stop execution } } } })
498 Если (bDataViewFound)
500   Возвращает true
503 Если (const FSceneStateBindingFunction* BindingFunction = FindBindingFunctionMatchingId(InBlueprint, InStructId))
505   Записывает в OutDataView значение BindingFunction->FunctionInstance
506   Возвращает true
509 Возвращает false
```

<a id="sym-902751"></a>

## UE::SceneState::Graph::FindDataViewById::__anon1a72d72f0802

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 433 · function

```
UE::SceneState::Graph::FindDataViewById::__anon1a72d72f0802(USceneStateMachineGraph* InGraph, EIterationResult& IterationResult)
```

Лямбда AST · строки 433–440

```
432 Захват лямбды — [&InStructId, &OutDataView, &bDataViewFound]
434 Если (InGraph->ParametersId == InStructId)
436   Записывает в OutDataView значение InGraph->Parameters.GetMutableValue()
437   Записывает в bDataViewFound значение true
438   Записывает в IterationResult значение EIterationResult::Break
```

<a id="sym-902752"></a>

## UE::SceneState::Graph::FindDataViewById::__anon1a72d72f0902

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.cpp, строка 450 · function

```
UE::SceneState::Graph::FindDataViewById::__anon1a72d72f0902(USceneStateMachineNode* InNode, EIterationResult& IterationResult)
```

Лямбда AST · строки 450–495

```
449 Захват лямбды — [&InStructId, &OutDataView, &bDataViewFound]
451 Объявляет — USceneStateMachineTaskNode* TaskNode = Cast<USceneStateMachineTaskNode>(InNode);
452 Объявляет — FStructView TaskInstanceDataView;
453 Если (TaskNode && TaskNode->FindDataViewById(InStructId, TaskInstanceDataView))
455   Записывает в OutDataView значение TaskInstanceDataView
456   Записывает в bDataViewFound значение true
457   Записывает в IterationResult значение EIterationResult::Break
458   Завершает вызов без значения
461 Если (USceneStateMachineTransitionNode* TransitionNode = Cast<USceneStateMachineTransitionNode>(InNode))
463   Если (TransitionNode->GetParametersId() == InStructId)
465     Записывает в OutDataView значение TransitionNode->GetParametersMutable().GetMutableValue()
466     Записывает в bDataViewFound значение true
467     Записывает в IterationResult значение EIterationResult::Break
471 Иначе
471   Если (USceneStateMachineStateNode* StateNode = Cast<USceneStateMachineStateNode>(InNode))
473     Если (StateNode->ParametersId == InStructId)
475       Записывает в OutDataView значение StateNode->Parameters.GetMutableValue()
476       Записывает в bDataViewFound значение true
477       Записывает в IterationResult значение EIterationResult::Break
479     Иначе
481       Перебор — for (const FSceneStateEventHandler& EventHandler : StateNode->GetEventHandlers())
483         Если (EventHandler.GetHandlerId() != InStructId)
485           Переходит к следующей итерации — continue;
488         Записывает в OutDataView значение EventHandler.GetEventSchemaHandle().GetDefaultDataView()
489         Записывает в bDataViewFound значение true
490         Записывает в IterationResult значение EIterationResult::Break
491         Завершает вызов без значения
```

<a id="sym-902753"></a>

## UE::SceneState::Graph::FindStateMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 28 · prototype

```
USceneStateMachineStateNode * UE::SceneState::Graph::FindStateMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902726)

Комментарий исходника

```
Finds the state node with id that matches the given struct id.
@param InBlueprint the blueprint to look into
@param InStructId the struct id to look for
@return the found state node matching the given struct id, or null if not found
```

<a id="sym-902754"></a>

## UE::SceneState::Graph::GetStateBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 36 · prototype

```
void UE::SceneState::Graph::GetStateBindingDescs(const USceneStateMachineStateNode * InStateNode,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs,FString InCategory)
```

[Разбор связанной реализации](symbols-0903.md#sym-902728)

Комментарий исходника

```
Gathers the Binding Descs for a State Node
@param InStateNode the state to find binding descs for
@param OutBindingDescs the returned binding descs
@param InCategory the category to append to the binding descs
```

<a id="sym-902755"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 39 · prototype

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateBlueprint & InBlueprint)
```

[Разбор связанной реализации](symbols-0903.md#sym-902729)

Комментарий исходника

```
Creates the Binding Struct Desc for the Variables in the given Blueprint
```

<a id="sym-902756"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 42 · prototype

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateMachineGraph & InGraph)
```

[Разбор связанной реализации](symbols-0903.md#sym-902730)

Комментарий исходника

```
Creates the Binding Struct Desc for the Parameters in the given State Machine Graph
```

<a id="sym-902757"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 45 · prototype

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateMachineStateNode & InStateNode)
```

[Разбор связанной реализации](symbols-0903.md#sym-902731)

Комментарий исходника

```
Creates the Binding Struct Desc for the Parameters in the given State Node
```

<a id="sym-902758"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 48 · prototype

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const USceneStateMachineTransitionNode & InTransitionNode)
```

[Разбор связанной реализации](symbols-0903.md#sym-902732)

Комментарий исходника

```
Creates the Binding Struct Desc for the Parameters in the given Transition Node
```

<a id="sym-902759"></a>

## UE::SceneState::Graph::CreateBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 51 · prototype

```
FSceneStateBindingDesc UE::SceneState::Graph::CreateBindingDesc(const FSceneStateBindingFunction & InBindingFunctionChecked)
```

[Разбор связанной реализации](symbols-0903.md#sym-902733)

Комментарий исходника

```
Creates the Binding Struct Desc for the given binding function
```

<a id="sym-902760"></a>

## UE::SceneState::Graph::GetGlobalBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 59 · prototype

```
void UE::SceneState::Graph::GetGlobalBindingDescs(const USceneStateBlueprint & InBlueprint,const FGuid & InTargetStructId,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902734)

Комментарий исходника

```
Gathers all the global binding descs. Here 'global' means within the scope of the blueprint.
@param InBlueprint the blueprint
@param InTargetStructId the struct to gather the binding descs for
@param OutBindingDescs all the binding descs that can be bound for the target struct
```

<a id="sym-902761"></a>

## UE::SceneState::Graph::GetFunctionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 67 · prototype

```
void UE::SceneState::Graph::GetFunctionBindingDescs(const USceneStateBlueprint & InBlueprint,const FGuid & InTargetStructId,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902735)

Комментарий исходника

```
Gathers all the binding descs for functions bound to the given struct id.
@param InBlueprint the blueprint
@param InTargetStructId the struct to gather the binding descs for
@param OutBindingDescs all the binding descs that are bound to the target struct
```

<a id="sym-902762"></a>

## UE::SceneState::Graph::FindStateMachineMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 75 · prototype

```
USceneStateMachineGraph * UE::SceneState::Graph::FindStateMachineMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902736)

Комментарий исходника

```
Finds the state machine graph with id that matches the given struct id.
@param InBlueprint the blueprint to look into
@param InStructId the struct id to look for
@return the found state machine graph matching the given struct id
```

<a id="sym-902763"></a>

## UE::SceneState::Graph::GetStateMachineBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 83 · prototype

```
void UE::SceneState::Graph::GetStateMachineBindingDescs(const USceneStateBlueprint & InBlueprint,const USceneStateMachineGraph & InGraph,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902738)

Комментарий исходника

```
Gathers all the binding descs for a given state machine graph
@param InBlueprint the blueprint containing the graph
@param InGraph the state machine graph
@param OutBindingDescs all the binding descs that can be bound for the state machine graph
```

<a id="sym-902764"></a>

## UE::SceneState::Graph::FindTaskNodeContainingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 91 · prototype

```
USceneStateMachineTaskNode * UE::SceneState::Graph::FindTaskNodeContainingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902739)

Комментарий исходника

```
Finds the Task node with Task that contains a given struct id.
@param InBlueprint the blueprint to look into
@param InStructId the struct id to look for
@return the found node containing the given struct id
```

<a id="sym-902765"></a>

## UE::SceneState::Graph::GetTaskBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 99 · prototype

```
void UE::SceneState::Graph::GetTaskBindingDescs(const USceneStateBlueprint & InBlueprint,const USceneStateMachineTaskNode & InTaskNode,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902741)

Комментарий исходника

```
Gathers all the binding descs for a given Task Node
@param InBlueprint the blueprint containing the task node
@param InTaskNode the task node
@param OutBindingDescs all the binding descs that can be bound for the task node
```

<a id="sym-902766"></a>

## UE::SceneState::Graph::FindBindingFunctionMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 108 · prototype

```
const FSceneStateBindingFunction * UE::SceneState::Graph::FindBindingFunctionMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId,FGuid * OutOwnerStructId=nullptr)
```

[Разбор связанной реализации](symbols-0903.md#sym-902742)

Комментарий исходника

```
Finds the binding function that matches the given struct id.
@param InBlueprint the blueprint to look into
@param InStructId the struct id to look for
@param OutOwnerStructId (optional) the found binding function's owner struct id
@return the found binding function matching the given struct id
```

<a id="sym-902767"></a>

## UE::SceneState::Graph::FindTransitionMatchingId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 116 · prototype

```
USceneStateMachineTransitionNode * UE::SceneState::Graph::FindTransitionMatchingId(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902744)

Комментарий исходника

```
Finds the transition node with id that matches the given struct id.
@param InBlueprint the blueprint to look into
@param InStructId the struct id to look for
@return the found transition node matching the given struct id
```

<a id="sym-902768"></a>

## UE::SceneState::Graph::GetTransitionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 124 · prototype

```
void UE::SceneState::Graph::GetTransitionBindingDescs(const USceneStateBlueprint & InBlueprint,const USceneStateMachineTransitionNode & InTransitionNode,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902746)

Комментарий исходника

```
Gathers all the binding descs for a given transition node
@param InBlueprint the blueprint containing the transition node
@param InTransitionNode the transition node
@param OutBindingDescs all the binding descs that can be bound for the task node
```

<a id="sym-902769"></a>

## UE::SceneState::Graph::FindBindingDescById

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 133 · prototype

```
bool UE::SceneState::Graph::FindBindingDescById(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId,TInstancedStruct<FSceneStateBindingDesc> & OutBindingDesc)
```

[Разбор связанной реализации](symbols-0903.md#sym-902747)

Комментарий исходника

```
Finds the binding desc matching the given id
@param InBlueprint the blueprint to look in
@param InStructId the id to match
@param OutBindingDesc the found binding desc
@return true if the binding desc was found, false otherwise
```

<a id="sym-902770"></a>

## UE::SceneState::Graph::FindDataViewById

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintBindingUtils.h, строка 142 · prototype

```
bool UE::SceneState::Graph::FindDataViewById(const USceneStateBlueprint & InBlueprint,const FGuid & InStructId,FPropertyBindingDataView & OutDataView)
```

[Разбор связанной реализации](symbols-0903.md#sym-902750)

Комментарий исходника

```
Finds the data view matching the given struct id
@param InBlueprint the blueprint to look in
@param InStructId the id to match
@param OutDataView the data view of the struct instance if found
@return true if the struct was found, false otherwise
```

<a id="sym-902771"></a>

## USceneStateBlueprintExtension::GetAllGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintExtension.cpp, строка 6 · function

```
void USceneStateBlueprintExtension::GetAllGraphs(TArray<UEdGraph * > & OutGraphs) const
```

AST · строки 6–12

```
8 Если (USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(GetOuter()))
10   Вызывает OutGraphs.Append(Blueprint->StateMachineGraphs)
```

<a id="sym-902772"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSceneStateBlueprint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-902773"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintModule.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogSceneStateBlueprint)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-902774"></a>

## UE::SceneState::Graph::Private::VisitNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.cpp, строка 20 · function

```
void UE::SceneState::Graph::Private::VisitNodes(TConstArrayView<UEdGraph * > InGraphs,TFunctionRef<void (USceneStateMachineNode *,EIterationResult &)> InFunc,EIterationResult & IterationResult)
```

AST · строки 20–51

```
22 Перебор — for (UEdGraph* Graph : InGraphs)
24   Если (!Graph)
26     Переходит к следующей итерации — continue;
29   Перебор — for (UEdGraphNode* Node : Graph->Nodes)
31     Если (USceneStateMachineNode* StateMachineNode = Cast<USceneStateMachineNode>(Node))
33       Записывает в IterationResult значение EIterationResult::Continue
34       Вызывает InFunc(StateMachineNode, IterationResult)
36       Если (IterationResult == EIterationResult::Break)
38         Завершает вызов без значения
41       Объявляет — TArray<UEdGraph*> BoundGraphs = StateMachineNode->GetSubGraphs();
42       Вызывает VisitNodes(BoundGraphs, InFunc, IterationResult)
44       Если (IterationResult == EIterationResult::Break)
46         Завершает вызов без значения
```

<a id="sym-902775"></a>

## UE::SceneState::Graph::Private::VisitGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.cpp, строка 53 · function

```
void UE::SceneState::Graph::Private::VisitGraphs(TConstArrayView<UEdGraph * > InGraphs,TFunctionRef<void (USceneStateMachineGraph *,EIterationResult &)> InFunc,EIterationResult & IterationResult)
```

AST · строки 53–85

```
55 Перебор — for (UEdGraph* Graph : InGraphs)
57   Объявляет — USceneStateMachineGraph* StateMachineGraph = Cast<USceneStateMachineGraph>(Graph);
58   Если (!StateMachineGraph)
60     Переходит к следующей итерации — continue;
63   Записывает в IterationResult значение EIterationResult::Continue
64   Вызывает InFunc(StateMachineGraph, IterationResult)
66   Если (IterationResult == EIterationResult::Break)
68     Завершает вызов без значения
71   Перебор — for (UEdGraphNode* Node : StateMachineGraph->Nodes)
73     Если (USceneStateMachineNode* StateMachineNode = Cast<USceneStateMachineNode>(Node))
75       Записывает в IterationResult значение EIterationResult::Continue
76       Вызывает VisitGraphs(StateMachineNode->GetSubGraphs(), InFunc, IterationResult)
78       Если (IterationResult == EIterationResult::Break)
80         Завершает вызов без значения
```

<a id="sym-902776"></a>

## UE::SceneState::Graph::VisitNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.cpp, строка 89 · function

```
void UE::SceneState::Graph::VisitNodes(TConstArrayView<UEdGraph * > InGraphs,TFunctionRef<void (USceneStateMachineNode *,EIterationResult &)> InFunc)
```

AST · строки 89–93

```
91 Объявляет — EIterationResult IterationResult = EIterationResult::Continue;
92 Вызывает Private::VisitNodes(InGraphs, InFunc, IterationResult)
```

<a id="sym-902777"></a>

## UE::SceneState::Graph::VisitGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.cpp, строка 95 · function

```
void UE::SceneState::Graph::VisitGraphs(TConstArrayView<UEdGraph * > InGraphs,TFunctionRef<void (USceneStateMachineGraph *,EIterationResult &)> InFunc)
```

AST · строки 95–99

```
97 Объявляет — EIterationResult IterationResult = EIterationResult::Continue;
98 Вызывает Private::VisitGraphs(InGraphs, InFunc, IterationResult)
```

<a id="sym-902778"></a>

## UE::SceneState::Graph::CreateBlueprintVariables

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.cpp, строка 101 · function

```
void UE::SceneState::Graph::CreateBlueprintVariables(USceneStateBlueprint * InBlueprint,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InPropertyCreationDescs)
```

AST · строки 101–137

```
103 Если (!InBlueprint)
105   Завершает вызов без значения
108 Перебор — for (UE::PropertyBinding::FPropertyCreationDescriptor& CreationDesc : InPropertyCreationDescs)
110   Объявляет — const FEdGraphPinType VariableType = UE::StructUtils::GetPropertyDescAsPin(CreationDesc.PropertyDesc);
111   Если (VariableType.PinCategory == NAME_None)
113     Переходит к следующей итерации — continue;
116   Объявляет — const FName MemberName = FBlueprintEditorUtils::FindUniqueKismetName(InBlueprint , CreationDesc.PropertyDesc.Name.ToString() , InBlueprint->SkeletonGeneratedClass);
120   Объявляет — FString DefaultValue;
121   Если (CreationDesc.SourceProperty && CreationDesc.SourceContainerAddress)
123     Объявляет — const FEdGraphPinType SourcePropertyType = GetPropertyDescAsPin(FPropertyBagPropertyDesc(CreationDesc.SourceProperty->GetFName(), CreationDesc.SourceProperty));
125     Если (SourcePropertyType == VariableType)
127       Объявляет — const void* SourceValue = CreationDesc.SourceProperty->ContainerPtrToValuePtr<void>(CreationDesc.SourceContainerAddress);
128       Вызывает CreationDesc.SourceProperty->ExportText_Direct(DefaultValue, SourceValue, SourceValue, nullptr, PPF_None)
132   Если (FBlueprintEditorUtils::AddMemberVariable(InBlueprint, MemberName, VariableType, DefaultValue))
134     Записывает в CreationDesc.PropertyDesc.Name значение MemberName
```

<a id="sym-902779"></a>

## UE::SceneState::Graph::FindIndexOfGraphInParent

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.cpp, строка 139 · function

```
int32 UE::SceneState::Graph::FindIndexOfGraphInParent(UEdGraph * InGraph)
```

AST · строки 139–151

```
141 Если (USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(InGraph)))
144   Объявляет — const int32 Index = Blueprint->StateMachineGraphs.IndexOfByKey(InGraph);
145   Если (Index != INDEX_NONE)
147     Возвращает Index
150 Возвращает FBlueprintEditorUtils::FindIndexOfGraphInParent(InGraph)
```

<a id="sym-902780"></a>

## UE::SceneState::Graph::MoveGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.cpp, строка 153 · function

```
bool UE::SceneState::Graph::MoveGraph(UEdGraph * InGraph,int32 InTargetIndex)
```

AST · строки 153–174

```
155 Объявляет — USceneStateBlueprint* Blueprint = Cast<USceneStateBlueprint>(FBlueprintEditorUtils::FindBlueprintForGraph(InGraph));
156 Если (!Blueprint)
158   Возвращает false
162 Объявляет — const int32 CurrentIndex = Blueprint->StateMachineGraphs.IndexOfByKey(InGraph);
163 Если (CurrentIndex != INDEX_NONE && CurrentIndex != InTargetIndex && Blueprint->StateMachineGraphs.IsValidIndex(InTargetIndex))
165   Вызывает Blueprint->Modify()
166   Вызывает Blueprint->StateMachineGraphs.Insert(InGraph, InTargetIndex)
167   Вызывает Blueprint->StateMachineGraphs.RemoveAt(CurrentIndex < InTargetIndex ? CurrentIndex : CurrentIndex + 1)
168   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
169   Возвращает true
173 Возвращает FBlueprintEditorUtils::MoveGraphBeforeOtherGraph(InGraph, InTargetIndex, /*bDontRecompile*/true)
```

<a id="sym-902781"></a>

## UE::SceneState::Graph::VisitNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.h, строка 32 · prototype

```
void UE::SceneState::Graph::VisitNodes(TConstArrayView<UEdGraph * > InGraphs,TFunctionRef<void (USceneStateMachineNode *,EIterationResult &)> InFunc)
```

[Разбор связанной реализации](symbols-0903.md#sym-902776)

Комментарий исходника

```
Visits all the Scene State Machine Nodes in the given Graphs recursively.
For each node it calls the passed in function
@param InGraphs the graphs to look into
@param InFunc the callable for each node, with option to break execution
```

<a id="sym-902782"></a>

## UE::SceneState::Graph::VisitGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.h, строка 40 · prototype

```
void UE::SceneState::Graph::VisitGraphs(TConstArrayView<UEdGraph * > InGraphs,TFunctionRef<void (USceneStateMachineGraph *,EIterationResult &)> InFunc)
```

[Разбор связанной реализации](symbols-0903.md#sym-902777)

Комментарий исходника

```
Visits all the Scene State Machine Graphs in the given Graphs recursively.
For each node it calls the passed in function
@param InGraphs the graphs to look into
@param InFunc the callable for each node, with option to break execution
```

<a id="sym-902783"></a>

## UE::SceneState::Graph::CreateBlueprintVariables

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.h, строка 47 · prototype

```
void UE::SceneState::Graph::CreateBlueprintVariables(USceneStateBlueprint * InBlueprint,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InPropertyCreationDescs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902778)

Комментарий исходника

```
Creates Blueprint Variables that match the given Creation Descs
@param InBlueprint the blueprint to add variables to
@param InPropertyCreationDescs describes property names, types, etc
```

<a id="sym-902784"></a>

## UE::SceneState::Graph::FindIndexOfGraphInParent

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.h, строка 50 · prototype

```
int32 UE::SceneState::Graph::FindIndexOfGraphInParent(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0903.md#sym-902779)

Комментарий исходника

```
Finds the index of the specified graph in the parent (if it is not reorderable, then we will return INDEX_NONE)
```

<a id="sym-902785"></a>

## UE::SceneState::Graph::MoveGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateBlueprintUtils.h, строка 53 · prototype

```
bool UE::SceneState::Graph::MoveGraph(UEdGraph * InGraph,int32 InTargetIndex)
```

[Разбор связанной реализации](symbols-0903.md#sym-902780)

Комментарий исходника

```
Reorders the specified graph to be at the given target index in the parent
```

<a id="sym-902786"></a>

## USceneStateTaskBlueprint::GetBlueprintClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateTaskBlueprint.cpp, строка 6 · function

```
UClass * USceneStateTaskBlueprint::GetBlueprintClass() const
```

Возвращает результат USceneStateTaskGeneratedClass::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 6–9

```
8 Возвращает USceneStateTaskGeneratedClass::StaticClass()
```

<a id="sym-902787"></a>

## USceneStateTaskBlueprint::GetReparentingRules

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateTaskBlueprint.cpp, строка 11 · function

```
void USceneStateTaskBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

AST · строки 11–14

```
13 Вызывает OutAllowedChildrenOfClasses.Add(USceneStateTaskGeneratedClass::StaticClass())
```

<a id="sym-902788"></a>

## USceneStateTaskBlueprint::SupportedByDefaultBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Private/SceneStateTaskBlueprint.cpp, строка 16 · function

```
bool USceneStateTaskBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-902789"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::FBlueprintAction_Graph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 15 · prototype

```
UE::SceneState::Graph::FBlueprintAction_Graph::FBlueprintAction_Graph()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-902790"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::FBlueprintAction_Graph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 26 · prototype

```
UE_API UE::SceneState::Graph::FBlueprintAction_Graph::FBlueprintAction_Graph(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902680)

<a id="sym-902791"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::StaticGetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 28 · prototype

```
UE_API FName UE::SceneState::Graph::FBlueprintAction_Graph::StaticGetTypeId()
```

[Разбор связанной реализации](symbols-0903.md#sym-902681)

<a id="sym-902792"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::GetPaletteIcon

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 31 · prototype

```
UE_API const FSlateBrush * UE::SceneState::Graph::FBlueprintAction_Graph::GetPaletteIcon() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902682)

Комментарий исходника

```
~ Begin FEdGraphSchemaAction
```

<a id="sym-902793"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::GetTypeId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 32 · prototype

```
UE_API FName UE::SceneState::Graph::FBlueprintAction_Graph::GetTypeId() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902683)

<a id="sym-902794"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::MovePersistentItemToCategory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 33 · prototype

```
UE_API void UE::SceneState::Graph::FBlueprintAction_Graph::MovePersistentItemToCategory(const FText & InNewCategory)
```

[Разбор связанной реализации](symbols-0903.md#sym-902684)

<a id="sym-902795"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::GetReorderIndexInContainer

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 34 · prototype

```
UE_API int32 UE::SceneState::Graph::FBlueprintAction_Graph::GetReorderIndexInContainer() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902685)

<a id="sym-902796"></a>

## UE::SceneState::Graph::FBlueprintAction_Graph::ReorderToBeforeAction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/Actions/SceneStateBlueprintAction_Graph.h, строка 35 · prototype

```
UE_API bool UE::SceneState::Graph::FBlueprintAction_Graph::ReorderToBeforeAction(TSharedRef<FEdGraphSchemaAction> OtherAction)
```

[Разбор связанной реализации](symbols-0903.md#sym-902686)

<a id="sym-902797"></a>

## USceneStateBlueprint::USceneStateBlueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 23 · prototype

```
UE_API USceneStateBlueprint::USceneStateBlueprint(const FObjectInitializer & InObjectInitializer)
```

[Разбор связанной реализации](symbols-0903.md#sym-902687)

<a id="sym-902798"></a>

## USceneStateBlueprint::GetRootId

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 25 · function

```
const FGuid & USceneStateBlueprint::GetRootId() const
```

Границы Ctags · строки 25–28

```
27 Возвращает RootId
```

<a id="sym-902799"></a>

## USceneStateBlueprint::FindExtension

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 31 · function

```
T * USceneStateBlueprint::FindExtension() const
```

AST · строки 31–34

```
33 Возвращает Cast<T>(FindExtension(T::StaticClass()))
```

<a id="sym-902800"></a>

## USceneStateBlueprint::FindExtension

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 36 · prototype

```
UE_API UBlueprintExtension * USceneStateBlueprint::FindExtension(TSubclassOf<UBlueprintExtension> InClass) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902688)

<a id="sym-902801"></a>

## USceneStateBlueprint::CreateRootBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 38 · prototype

```
UE_API FSceneStateBindingDesc USceneStateBlueprint::CreateRootBinding() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902690)

<a id="sym-902802"></a>

## USceneStateBlueprint::GetBindingStructs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 50 · prototype

```
UE_API void USceneStateBlueprint::GetBindingStructs(const FGetBindableStructsParams & InParams,TArray<TInstancedStruct<FSceneStateBindingDesc>> & OutBindingDescs) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902691)

Комментарий исходника

```
Gathers the binding structs for a given struct id.
```

<a id="sym-902803"></a>

## USceneStateBlueprint::ForEachBindingFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 53 · prototype

```
bool USceneStateBlueprint::ForEachBindingFunction(TFunctionRef<bool (const FSceneStateBindingFunction &,const FPropertyBindingBinding &)> InFunc) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902693)

Комментарий исходника

```
Iterates all functions found within the bindings
```

<a id="sym-902804"></a>

## USceneStateBlueprint::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 56 · prototype

```
UE_API FSceneStateBindingCollection & USceneStateBlueprint::GetBindingCollection()
```

[Разбор связанной реализации](symbols-0903.md#sym-902694)

Комментарий исходника

```
~ Begin ISceneStateBindingCollectionOwner
```

<a id="sym-902805"></a>

## USceneStateBlueprint::GetBindingCollection

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 57 · prototype

```
UE_API const FSceneStateBindingCollection & USceneStateBlueprint::GetBindingCollection() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902695)

<a id="sym-902806"></a>

## USceneStateBlueprint::ForEachBindableFunction

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 58 · prototype

```
UE_API bool USceneStateBlueprint::ForEachBindableFunction(TFunctionRef<bool (const FSceneStateBindingDesc &,const UE::SceneState::FBindingFunctionInfo &)> InFunc) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902696)

<a id="sym-902807"></a>

## USceneStateBlueprint::GetBindableStructs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 62 · prototype

```
UE_API void USceneStateBlueprint::GetBindableStructs(const FGuid InTargetStructId,TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & OutStructDescs) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902697)

Комментарий исходника

```
~ Begin IPropertyBindingBindingCollectionOwner
```

<a id="sym-902808"></a>

## USceneStateBlueprint::GetBindableStructByID

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 63 · prototype

```
UE_API bool USceneStateBlueprint::GetBindableStructByID(const FGuid InStructId,TInstancedStruct<FPropertyBindingBindableStructDescriptor> & OutStructDesc) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902698)

<a id="sym-902809"></a>

## USceneStateBlueprint::GetBindingDataViewByID

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 64 · prototype

```
UE_API bool USceneStateBlueprint::GetBindingDataViewByID(const FGuid InStructId,FPropertyBindingDataView & OutDataView) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902699)

<a id="sym-902810"></a>

## USceneStateBlueprint::GetEditorPropertyBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 65 · prototype

```
UE_API FPropertyBindingBindingCollection * USceneStateBlueprint::GetEditorPropertyBindings()
```

[Разбор связанной реализации](symbols-0903.md#sym-902700)

<a id="sym-902811"></a>

## USceneStateBlueprint::GetEditorPropertyBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 66 · prototype

```
UE_API const FPropertyBindingBindingCollection * USceneStateBlueprint::GetEditorPropertyBindings() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902701)

<a id="sym-902812"></a>

## USceneStateBlueprint::CanCreateParameter

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 67 · prototype

```
UE_API bool USceneStateBlueprint::CanCreateParameter(const FGuid InStructId) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902702)

<a id="sym-902813"></a>

## USceneStateBlueprint::CreateParametersForStruct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 68 · prototype

```
UE_API void USceneStateBlueprint::CreateParametersForStruct(const FGuid InStructId,TArrayView<UE::PropertyBinding::FPropertyCreationDescriptor> InOutCreationDescs)
```

[Разбор связанной реализации](symbols-0903.md#sym-902703)

<a id="sym-902814"></a>

## USceneStateBlueprint::AppendBindablePropertyFunctionStructs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 69 · prototype

```
UE_API void USceneStateBlueprint::AppendBindablePropertyFunctionStructs(TArray<TInstancedStruct<FPropertyBindingBindableStructDescriptor>> & InOutStructs) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902704)

<a id="sym-902815"></a>

## USceneStateBlueprint::SetSceneStateSchema

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 73 · prototype

```
UE_API void USceneStateBlueprint::SetSceneStateSchema(TSubclassOf<USceneStateSchema> InSchemaClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902706)

Комментарий исходника

```
Sets the scene state schema to use for this blueprint
```

<a id="sym-902816"></a>

## USceneStateBlueprint::GetSceneStateSchemaClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 76 · prototype

```
UE_API TSubclassOf<USceneStateSchema> USceneStateBlueprint::GetSceneStateSchemaClass() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902707)

Комментарий исходника

```
~ Begin ISceneStateSchemaProvider
```

<a id="sym-902817"></a>

## USceneStateBlueprint::SetObjectBeingDebugged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 80 · prototype

```
UE_API void USceneStateBlueprint::SetObjectBeingDebugged(UObject * InNewObject)
```

[Разбор связанной реализации](symbols-0903.md#sym-902708)

Комментарий исходника

```
~ Begin UBlueprint
```

<a id="sym-902818"></a>

## USceneStateBlueprint::GetBlueprintClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 81 · prototype

```
UE_API UClass * USceneStateBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902709)

<a id="sym-902819"></a>

## USceneStateBlueprint::GetReparentingRules

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 82 · prototype

```
UE_API void USceneStateBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902710)

<a id="sym-902820"></a>

## USceneStateBlueprint::SupportedByDefaultBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 83 · prototype

```
UE_API bool USceneStateBlueprint::SupportedByDefaultBlueprintFactory() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902711)

<a id="sym-902821"></a>

## USceneStateBlueprint::LoadModulesRequiredForCompilation

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 84 · prototype

```
UE_API void USceneStateBlueprint::LoadModulesRequiredForCompilation()
```

[Разбор связанной реализации](symbols-0903.md#sym-902712)

<a id="sym-902822"></a>

## USceneStateBlueprint::IsValidForBytecodeOnlyRecompile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 85 · prototype

```
UE_API bool USceneStateBlueprint::IsValidForBytecodeOnlyRecompile() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902713)

<a id="sym-902823"></a>

## USceneStateBlueprint::Serialize

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 89 · prototype

```
UE_API void USceneStateBlueprint::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0903.md#sym-902714)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-902824"></a>

## USceneStateBlueprint::PostLoad

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 90 · prototype

```
UE_API void USceneStateBlueprint::PostLoad()
```

[Разбор связанной реализации](symbols-0903.md#sym-902715)

<a id="sym-902825"></a>

## USceneStateBlueprint::BeginDestroy

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 91 · prototype

```
UE_API void USceneStateBlueprint::BeginDestroy()
```

[Разбор связанной реализации](symbols-0903.md#sym-902716)

<a id="sym-902826"></a>

## USceneStateBlueprint::OnRenameVariableReferences

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 104 · prototype

```
void USceneStateBlueprint::OnRenameVariableReferences(UBlueprint * InBlueprint,UClass * InVariableClass,const FName & InOldVariableName,const FName & InNewVariableName)
```

[Разбор связанной реализации](symbols-0903.md#sym-902717)

Комментарий исходника

```
Called when a blueprint variable has been renamed. Used to fix the bindings to the variable being renamed to use the new name
```

<a id="sym-902827"></a>

## USceneStateBlueprint::RenameVariableReferenceInPath

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 107 · prototype

```
void USceneStateBlueprint::RenameVariableReferenceInPath(FPropertyBindingPath & InPath,FName InOldVariableName,FName InNewVariableName)
```

[Разбор связанной реализации](symbols-0903.md#sym-902719)

Комментарий исходника

```
Called when a blueprint variable has been renamed. Used to fix the path to the variable being renamed to use the new name
```

<a id="sym-902828"></a>

## USceneStateBlueprint::OnGraphParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 110 · prototype

```
void USceneStateBlueprint::OnGraphParametersChanged(USceneStateMachineGraph * InGraph)
```

[Разбор связанной реализации](symbols-0903.md#sym-902720)

Комментарий исходника

```
Called when a state machine graph's parameters have changed
```

<a id="sym-902829"></a>

## USceneStateBlueprint::OnStateParametersChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 113 · prototype

```
void USceneStateBlueprint::OnStateParametersChanged(USceneStateMachineStateNode * InStateNode)
```

[Разбор связанной реализации](symbols-0903.md#sym-902722)

Комментарий исходника

```
Called when a state's parameters have changed
```

<a id="sym-902830"></a>

## USceneStateBlueprint::UpdateParametersBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprint.h, строка 116 · prototype

```
void USceneStateBlueprint::UpdateParametersBindings(FPropertyBindingPath & InPath,const FGuid & InParametersId,const FInstancedPropertyBag & InParameters)
```

[Разбор связанной реализации](symbols-0903.md#sym-902724)

Комментарий исходника

```
Called when parameters have changed. Used to fix the path to parameters that have possibly been renamed
```

<a id="sym-902831"></a>

## USceneStateBlueprintExtension::GetAllGraphs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateBlueprintExtension.h, строка 14 · prototype

```
void USceneStateBlueprintExtension::GetAllGraphs(TArray<UEdGraph * > & OutGraphs) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902771)

Комментарий исходника

```
~ Begin UBlueprintExtension
```

<a id="sym-902832"></a>

## USceneStateTaskBlueprint::GetBlueprintClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateTaskBlueprint.h, строка 14 · prototype

```
UClass * USceneStateTaskBlueprint::GetBlueprintClass() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902786)

Комментарий исходника

```
~ Begin UBlueprint
```

<a id="sym-902833"></a>

## USceneStateTaskBlueprint::GetReparentingRules

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateTaskBlueprint.h, строка 15 · prototype

```
void USceneStateTaskBlueprint::GetReparentingRules(TSet<const UClass * > & OutAllowedChildrenOfClasses,TSet<const UClass * > & OutDisallowedChildrenOfClasses) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902787)

<a id="sym-902834"></a>

## USceneStateTaskBlueprint::SupportedByDefaultBlueprintFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprint/Public/SceneStateTaskBlueprint.h, строка 16 · prototype

```
bool USceneStateTaskBlueprint::SupportedByDefaultBlueprintFactory() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902788)

<a id="sym-902835"></a>

## UE::SceneState::Editor::FAppModes::Blueprint

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AppModes/SceneStateAppModes.cpp, строка 12 · prototype

```
const FName UE::SceneState::Editor::FAppModes::Blueprint(FBlueprintEditorApplicationModes::StandardBlueprintEditorMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-902836"></a>

## UE::SceneState::Editor::FAppModes::GetAppModeDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AppModes/SceneStateAppModes.cpp, строка 14 · function

```
FText UE::SceneState::Editor::FAppModes::GetAppModeDisplayName(FName InAppMode)
```

AST · строки 14–22

```
16 Если (InAppMode == Blueprint)
18   Возвращает LOCTEXT("Blueprint", "Blueprint")
21 Возвращает FText::GetEmpty()
```

<a id="sym-902837"></a>

## UE::SceneState::Editor::FAppModes::GetAppModeDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AppModes/SceneStateAppModes.h, строка 19 · prototype

```
FText UE::SceneState::Editor::FAppModes::GetAppModeDisplayName(FName InAppMode)
```

[Разбор связанной реализации](symbols-0903.md#sym-902836)

Комментарий исходника

```
Retrieves the display name for a given app mode
```

<a id="sym-902838"></a>

## UE::SceneState::Editor::FBlueprintAppMode::FBlueprintAppMode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AppModes/SceneStateBlueprintEditorMode.cpp, строка 15 · function

```
UE::SceneState::Editor::FBlueprintAppMode::FBlueprintAppMode(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

AST · строки 15–105

```
16 Инициализирует — : FBlueprintEditorApplicationMode(InBlueprintEditor, FAppModes::Blueprint, &FAppModes::GetAppModeDisplayName)
18 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_SceneStateBlueprintEditor_V0_1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.15f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.40f) ->AddTab(FStateMachineTabFactory::TabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.60f) ->AddTab(FBlueprintEditorTabs::MyBlueprintID, ETabState::OpenedTab) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.40f) ->AddTab(FDebugViewTabFactory::TabId, ETabState::ClosedTab) ) ->SetSizeCoefficient(0.60f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.60f) ->AddTab("Document", ETabState::ClosedTab) ) ) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FBlueprintEditorTabs::DetailsID, ETabState::OpenedTab) ->AddTab(FBlueprintEditorTabs::PaletteID, ETabState::ClosedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.35f) ->AddTab(FDebugControlsTabFactory::TabId, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.30f) ->AddTab(FBlueprintEditorTabs::CompilerResultsID, ETabState::OpenedTab) ->AddTab(FBlueprintEditorTabs::FindResultsID, ETabState::ClosedTab) ->AddTab(FBlueprintEditorTabs::BookmarksID, ETabState::ClosedTab) ) ) ) )
91 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShared<FStateMachineTabFactory>(InBlueprintEditor))
92 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShared<FDebugControlsTabFactory>(InBlueprintEditor))
93 Вызывает BlueprintEditorTabFactories.RegisterFactory(MakeShared<FDebugViewTabFactory>(InBlueprintEditor))
95 Если (UToolMenu* Toolbar = InBlueprintEditor->RegisterModeToolbarIfUnregistered(GetModeName()))
97   Объявляет — TSharedPtr<FBlueprintEditorToolbar> ToolbarBuilder = InBlueprintEditor->GetToolbarBuilder();
98   Вызывает check(ToolbarBuilder.IsValid())
100   Вызывает ToolbarBuilder->AddCompileToolbar(Toolbar)
101   Вызывает ToolbarBuilder->AddScriptingToolbar(Toolbar)
102   Вызывает ToolbarBuilder->AddBlueprintGlobalOptionsToolbar(Toolbar, /*bRegisterViewport*/false)
103   Вызывает ToolbarBuilder->AddDebuggingToolbar(Toolbar)
```

<a id="sym-902839"></a>

## UE::SceneState::Editor::FBlueprintAppMode::FBlueprintAppMode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AppModes/SceneStateBlueprintEditorMode.h, строка 19 · prototype

```
UE::SceneState::Editor::FBlueprintAppMode::FBlueprintAppMode(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0903.md#sym-902838)

<a id="sym-902840"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.cpp, строка 11 · function

```
FText UAssetDefinition_SceneStateBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Scene State Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("AssetDisplayName", "Scene State Blueprint")
```

<a id="sym-902841"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetColor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.cpp, строка 16 · function

```
FLinearColor UAssetDefinition_SceneStateBlueprint::GetAssetColor() const
```

AST · строки 16–19

```
18 Возвращает FLinearColor(FColor(155, 17, 30))
```

<a id="sym-902842"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.cpp, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SceneStateBlueprint::GetAssetClass() const
```

Возвращает результат USceneStateBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает USceneStateBlueprint::StaticClass()
```

<a id="sym-902843"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.cpp, строка 26 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SceneStateBlueprint::GetAssetCategories() const
```

Возвращает результат MakeArrayView с аргументами &EAssetCategoryPaths::Blueprint, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает MakeArrayView(&EAssetCategoryPaths::Blueprint, 1)
```

<a id="sym-902844"></a>

## UAssetDefinition_SceneStateBlueprint::OpenAssets

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.cpp, строка 31 · function

```
EAssetCommandResult UAssetDefinition_SceneStateBlueprint::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 31–56

```
33 Перебор — for (USceneStateBlueprint* Blueprint : InOpenArgs.LoadObjects<USceneStateBlueprint>())
35   Объявляет — bool bShouldOpen = true;
37   Если (!Blueprint->SkeletonGeneratedClass || !Blueprint->GeneratedClass)
39     Записывает в bShouldOpen значение EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("InvalidBlueprintClassPrompt", "Blueprint could not be loaded because it derives from an invalid class.\n" "Check to make sure the parent class for this blueprint hasn't been removed!\n" "Do you want to continue (it can crash the editor)?"))
46   Если (bShouldOpen)
48     Объявляет — using namespace UE::SceneState::Editor;
50     Объявляет — TSharedRef<FSceneStateBlueprintEditor> BlueprintEditor = MakeShared<FSceneStateBlueprintEditor>();
51     Вызывает BlueprintEditor->Init(Blueprint, InOpenArgs)
55 Возвращает EAssetCommandResult::Handled
```

<a id="sym-902845"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.h, строка 15 · prototype

```
FText UAssetDefinition_SceneStateBlueprint::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902840)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-902846"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetColor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_SceneStateBlueprint::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902841)

<a id="sym-902847"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_SceneStateBlueprint::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902842)

<a id="sym-902848"></a>

## UAssetDefinition_SceneStateBlueprint::GetAssetCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SceneStateBlueprint::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902843)

<a id="sym-902849"></a>

## UAssetDefinition_SceneStateBlueprint::OpenAssets

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateBlueprint.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_SceneStateBlueprint::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902844)

<a id="sym-902850"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.cpp, строка 13 · function

```
FText UAssetDefinition_SceneStateTaskBlueprint::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "AssetDisplayName", "Scene State Task Blueprint". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает LOCTEXT("AssetDisplayName", "Scene State Task Blueprint")
```

<a id="sym-902851"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetColor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.cpp, строка 18 · function

```
FLinearColor UAssetDefinition_SceneStateTaskBlueprint::GetAssetColor() const
```

AST · строки 18–21

```
20 Возвращает FLinearColor(FColor(15, 82, 186))
```

<a id="sym-902852"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.cpp, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_SceneStateTaskBlueprint::GetAssetClass() const
```

Возвращает результат USceneStateTaskBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает USceneStateTaskBlueprint::StaticClass()
```

<a id="sym-902853"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.cpp, строка 28 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SceneStateTaskBlueprint::GetAssetCategories() const
```

Возвращает результат MakeArrayView с аргументами &EAssetCategoryPaths::Blueprint, 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MakeArrayView(&EAssetCategoryPaths::Blueprint, 1)
```

<a id="sym-902854"></a>

## UAssetDefinition_SceneStateTaskBlueprint::OpenAssets

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.cpp, строка 33 · function

```
EAssetCommandResult UAssetDefinition_SceneStateTaskBlueprint::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

AST · строки 33–60

```
35 Объявляет — FBlueprintEditorModule& BlueprintEditorModule = FModuleManager::LoadModuleChecked<FBlueprintEditorModule>("Kismet");
37 Перебор — for (USceneStateTaskBlueprint* Blueprint : InOpenArgs.LoadObjects<USceneStateTaskBlueprint>())
39   Объявляет — bool bShouldOpen = true;
41   Если (!Blueprint->SkeletonGeneratedClass || !Blueprint->GeneratedClass)
43     Записывает в bShouldOpen значение EAppReturnType::Yes == FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("InvalidBlueprintClassPrompt", "Blueprint could not be loaded because it derives from an invalid class.\n" "Check to make sure the parent class for this blueprint hasn't been removed!\n" "Do you want to continue (it can crash the editor)?"))
50   Если (bShouldOpen)
52     Объявляет — using namespace UE::SceneState::Editor;
54     Объявляет — TSharedRef<FSceneStateTaskBlueprintEditor> BlueprintEditor = MakeShared<FSceneStateTaskBlueprintEditor>();
55     Вызывает BlueprintEditor->Init(Blueprint, InOpenArgs)
59 Возвращает EAssetCommandResult::Handled
```

<a id="sym-902855"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetDisplayName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.h, строка 15 · prototype

```
FText UAssetDefinition_SceneStateTaskBlueprint::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902850)

Комментарий исходника

```
~ Begin UAssetDefinition
```

<a id="sym-902856"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetColor

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.h, строка 16 · prototype

```
FLinearColor UAssetDefinition_SceneStateTaskBlueprint::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902851)

<a id="sym-902857"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.h, строка 17 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_SceneStateTaskBlueprint::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902852)

<a id="sym-902858"></a>

## UAssetDefinition_SceneStateTaskBlueprint::GetAssetCategories

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.h, строка 18 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_SceneStateTaskBlueprint::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902853)

<a id="sym-902859"></a>

## UAssetDefinition_SceneStateTaskBlueprint::OpenAssets

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/AssetDefinition_SceneStateTaskBlueprint.h, строка 19 · prototype

```
EAssetCommandResult UAssetDefinition_SceneStateTaskBlueprint::OpenAssets(const FAssetOpenArgs & InOpenArgs) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902854)

<a id="sym-902860"></a>

## UE::SceneState::Editor::Private::IsStructPropertyOfType

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 27 · function

```
bool UE::SceneState::Editor::Private::IsStructPropertyOfType(const UStruct * InStruct,const FSceneStateBindingDesc & InBindingDesc,const FPropertyBindingPath & InBindingPath)
```

AST · строки 27–40

```
29 Объявляет — TArray<FPropertyBindingPathIndirection> Indirections;
30 Если (InBindingPath.ResolveIndirections(InBindingDesc.Struct, Indirections) && !Indirections.IsEmpty())
32   Объявляет — const FProperty* TargetProperty = Indirections.Last().GetProperty();
33   Вызывает check(TargetProperty)
34   Если (const FStructProperty* TargetStructProperty = CastField<FStructProperty>(TargetProperty))
36     Возвращает TargetStructProperty->Struct->IsChildOf(InStruct)
39 Возвращает false
```

<a id="sym-902861"></a>

## UE::SceneState::Editor::Private::GetBindingBatchingType

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 48 · function

```
EDataAccessType UE::SceneState::Editor::Private::GetBindingBatchingType(const FSceneStateBindingCollection & InBindingCollection,const FSceneStateBinding & InBinding)
```

AST · строки 48–59

```
50 Если (const FSceneStateBindingDesc* TargetDesc = InBindingCollection.FindBindingDesc(InBinding.TargetDataHandle))
52   Если (IsStructPropertyOfType(FSceneStatePropertyReference::StaticStruct(), *TargetDesc, InBinding.GetTargetPath()))
54     Возвращает EDataAccessType::Reference
56   Возвращает EDataAccessType::Copy
58 Возвращает EDataAccessType::None
```

<a id="sym-902862"></a>

## UE::SceneState::Editor::FBindingCompiler::FBindingCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 63 · function

```
UE::SceneState::Editor::FBindingCompiler::FBindingCompiler(FBlueprintCompilerContext & InContext,TNotNull<USceneStateBlueprint * > InBlueprint,TNotNull<USceneStateTemplateData * > InTemplateData)
```

AST · строки 63–69

```
64 Инициализирует — : Context(InContext) , Blueprint(InBlueprint) , TemplateData(InTemplateData) , BindingFunctionCompiler(InTemplateData)
68 Пустое тело функции.
```

<a id="sym-902863"></a>

## UE::SceneState::Editor::FBindingCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 71 · function

```
void UE::SceneState::Editor::FBindingCompiler::Compile()
```

AST · строки 71–99

```
74 Объявляет — const int32 BindingDescInitialCount = 1 + TemplateData->Tasks.Num() + TemplateData->EventHandlers.Num() + TemplateData->TransitionParameters.Num();
77 Записывает в TemplateData->BindingCollection.Bindings значение Blueprint->BindingCollection.Bindings
78 Вызывает TemplateData->BindingCollection.BindingDescs.Empty(BindingDescInitialCount)
80 Вызывает ValidBindingMap.Reserve(BindingDescInitialCount)
82 Вызывает BindingFunctionCompiler.Compile()
84 Вызывает AddRootBindingDesc()
85 Вызывает AddStateBindingDescs()
86 Вызывает AddStateMachineBindingDescs()
87 Вызывает AddTransitionBindingDescs()
88 Вызывает AddTaskBindingDescs()
89 Вызывает AddEventHandlerBindingDescs()
90 Вызывает AddFunctionBindingDescs()
92 Вызывает RemoveInvalidBindings()
94 Вызывает ResolveBindingDataHandles()
96 Вызывает GroupBindings()
97 Вызывает CompileCopies()
98 Вызывает CompileReferences()
```

<a id="sym-902864"></a>

## UE::SceneState::Editor::FBindingCompiler::AddBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 101 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddBindingDesc(FSceneStateBindingDesc && InBindingDesc,FPropertyBindingDataView InDataView)
```

AST · строки 101–109

```
103 Вызывает TemplateDataViewMap.Add(InBindingDesc.DataHandle, InDataView)
106 Вызывает ValidBindingMap.Add(InBindingDesc.ID, InDataView)
108 Вызывает TemplateData->BindingCollection.BindingDescs.Add(MoveTemp(InBindingDesc))
```

<a id="sym-902865"></a>

## UE::SceneState::Editor::FBindingCompiler::AddRootBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 111 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddRootBindingDesc()
```

AST · строки 111–121

```
113 Объявляет — FSceneStateBindingDesc BindingDesc = Blueprint->CreateRootBinding();
116 Записывает в BindingDesc.Struct значение Context.GetGeneratedClass()
117 Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::Root)
120 Вызывает AddBindingDesc(MoveTemp(BindingDesc), FPropertyBindingDataView(Blueprint->GeneratedClass->GetDefaultObject()))
```

<a id="sym-902866"></a>

## UE::SceneState::Editor::FBindingCompiler::AddStateBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 123 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddStateBindingDescs()
```

AST · строки 123–143

```
125 Перебор — for (const TPair<FGuid, uint16>& Pair : TemplateData->StateParameterIdToIndex)
127   Объявляет — const uint16 StateIndex = Pair.Value;
129   Объявляет — FSceneState& State = TemplateData->States[StateIndex];
130   Если (!State.Parameters.IsValid())
132     Переходит к следующей итерации — continue;
135   Объявляет — FSceneStateBindingDesc BindingDesc;
136   Записывает в BindingDesc.ID значение Pair.Key
137   Записывает в BindingDesc.Name значение FName("StateParameters", StateIndex)
138   Записывает в BindingDesc.Struct значение State.Parameters.GetPropertyBagStruct()
139   Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::State, StateIndex)
141   Вызывает AddBindingDesc(MoveTemp(BindingDesc), State.Parameters.GetMutableValue())
```

<a id="sym-902867"></a>

## UE::SceneState::Editor::FBindingCompiler::AddStateMachineBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 145 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddStateMachineBindingDescs()
```

AST · строки 145–165

```
147 Перебор — for (const TPair<FGuid, uint16>& Pair : TemplateData->StateMachineIdToIndex)
149   Объявляет — const uint16 StateMachineIndex = Pair.Value;
151   Объявляет — FSceneStateMachine& StateMachine = TemplateData->StateMachines[StateMachineIndex];
152   Если (!StateMachine.Parameters.IsValid())
154     Переходит к следующей итерации — continue;
157   Объявляет — FSceneStateBindingDesc BindingDesc;
158   Записывает в BindingDesc.ID значение Pair.Key
159   Записывает в BindingDesc.Name значение FName("StateMachineParameters", StateMachineIndex)
160   Записывает в BindingDesc.Struct значение StateMachine.Parameters.GetPropertyBagStruct()
161   Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::StateMachine, StateMachineIndex)
163   Вызывает AddBindingDesc(MoveTemp(BindingDesc), StateMachine.Parameters.GetMutableValue())
```

<a id="sym-902868"></a>

## UE::SceneState::Editor::FBindingCompiler::AddTransitionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 167 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddTransitionBindingDescs()
```

AST · строки 167–183

```
169 Перебор — for (TPair<uint16, FInstancedPropertyBag>& Pair : TemplateData->TransitionParameters)
171   Объявляет — const uint16 TransitionIndex = Pair.Key;
173   Объявляет — const FSceneStateTransitionMetadata& TransitionMetadata = TemplateData->TransitionMetadata[TransitionIndex];
175   Объявляет — FSceneStateBindingDesc BindingDesc;
176   Записывает в BindingDesc.ID значение TransitionMetadata.ParametersId
177   Записывает в BindingDesc.Name значение FName("TransitionParameters", TransitionIndex)
178   Записывает в BindingDesc.Struct значение Pair.Value.GetPropertyBagStruct()
179   Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::Transition, TransitionIndex)
181   Вызывает AddBindingDesc(MoveTemp(BindingDesc), Pair.Value.GetMutableValue())
```

<a id="sym-902869"></a>

## UE::SceneState::Editor::FBindingCompiler::AddTaskBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 185 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddTaskBindingDescs()
```

AST · строки 185–231

```
187 Вызывает check(TemplateData->Tasks.Num() == TemplateData->TaskMetadata.Num())
189 Объявляет — TArray<FSceneStateBindingDesc>& BindingDescs = TemplateData->BindingCollection.BindingDescs;
191 Цикл — for (int32 TaskIndex = 0; TaskIndex < TemplateData->Tasks.Num(); ++TaskIndex)
193   Объявляет — const FSceneStateTask& Task = TemplateData->Tasks[TaskIndex].Get<FSceneStateTask>();
194   Объявляет — const FSceneStateTaskMetadata& TaskMetadata = TemplateData->TaskMetadata[TaskIndex];
195   Объявляет — const FStructView TaskInstance = TemplateData->TaskInstances[TaskIndex];
199   Объявляет — FSceneStateBindingDesc BindingDesc;
200   Записывает в BindingDesc.ID значение TaskMetadata.TaskId
201   Записывает в BindingDesc.Name значение FName("Task", TaskIndex)
202   Записывает в BindingDesc.Struct значение TaskInstance.GetScriptStruct()
203   Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::Task, TaskIndex)
205   Вызывает AddBindingDesc(MoveTemp(BindingDesc), TaskInstance)
208   Объявляет — const FSceneStateTaskBindingExtension* BindingExtension = Task.GetBindingExtension();
209   Если (!BindingExtension)
211     Переходит к следующей итерации — continue;
214   Объявляет — TSet<uint16> DataIndices;
215   Вызывает BindingExtension->VisitBindingDescs(TaskInstance, [&BindingDescs, TaskIndex, &DataIndices, This = this](const FTaskBindingDesc& InBindingDesc) { bool bAlreadyInSet = false; DataIndices.Add(InBindingDesc.DataIndex, &bAlreadyInSet); checkf(!bAlreadyInSet, TEXT("Data Index already being used by another Desc in this Task!")); FSceneStateBindingDesc BindingDesc; BindingDesc.ID = InBindingDesc.Id; BindingDesc.Name = InBindingDesc.Name; BindingDesc.Struct = InBindingDesc.DataView.GetStruct(); BindingDesc.DataHandle = FSceneStateBindingDataHandle(ESceneStateDataType::TaskExtension, TaskIndex, InBindingDesc.DataIndex); This->AddBindingDesc(MoveTemp(BindingDesc), InBindingDesc.DataView); })
```

<a id="sym-902870"></a>

## UE::SceneState::Editor::FBindingCompiler::AddTaskBindingDescs::__anon47f777950102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 217 · function

```
UE::SceneState::Editor::FBindingCompiler::AddTaskBindingDescs::__anon47f777950102(const FTaskBindingDesc& InBindingDesc)
```

Лямбда AST · строки 217–229

```
216 Захват лямбды — [&BindingDescs, TaskIndex, &DataIndices, This = this]
218 Объявляет — bool bAlreadyInSet = false;
219 Вызывает DataIndices.Add(InBindingDesc.DataIndex, &bAlreadyInSet)
220 Вызывает checkf(!bAlreadyInSet, TEXT("Data Index already being used by another Desc in this Task!"))
222 Объявляет — FSceneStateBindingDesc BindingDesc;
223 Записывает в BindingDesc.ID значение InBindingDesc.Id
224 Записывает в BindingDesc.Name значение InBindingDesc.Name
225 Записывает в BindingDesc.Struct значение InBindingDesc.DataView.GetStruct()
226 Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::TaskExtension, TaskIndex, InBindingDesc.DataIndex)
228 Вызывает This->AddBindingDesc(MoveTemp(BindingDesc), InBindingDesc.DataView)
```

<a id="sym-902871"></a>

## UE::SceneState::Editor::FBindingCompiler::AddEventHandlerBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 233 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddEventHandlerBindingDescs()
```

AST · строки 233–255

```
235 Цикл — for (int32 EventHandlerIndex = 0; EventHandlerIndex < TemplateData->EventHandlers.Num(); ++EventHandlerIndex)
237   Объявляет — const FSceneStateEventHandler& EventHandler = TemplateData->EventHandlers[EventHandlerIndex];
239   Объявляет — const USceneStateEventSchemaObject* EventSchema = EventHandler.GetEventSchemaHandle().GetEventSchema();
242   Если (!EventSchema || !EventSchema->Struct)
244     Переходит к следующей итерации — continue;
247   Объявляет — FSceneStateBindingDesc BindingDesc;
248   Записывает в BindingDesc.ID значение EventHandler.GetHandlerId()
249   Записывает в BindingDesc.Name значение EventSchema->Name
250   Записывает в BindingDesc.Struct значение EventSchema->Struct
251   Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::EventHandler, EventHandlerIndex)
253   Вызывает AddBindingDesc(MoveTemp(BindingDesc), FPropertyBindingDataView(EventSchema->Struct, const_cast<uint8*>(EventSchema->Struct->GetDefaultInstance())))
```

<a id="sym-902872"></a>

## UE::SceneState::Editor::FBindingCompiler::AddFunctionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 257 · function

```
void UE::SceneState::Editor::FBindingCompiler::AddFunctionBindingDescs()
```

AST · строки 257–275

```
259 Вызывает check(TemplateData->Functions.Num() == TemplateData->FunctionMetadata.Num() && TemplateData->Functions.Num() == TemplateData->FunctionInstances.Num())
262 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < TemplateData->Functions.Num(); ++FunctionIndex)
264   Объявляет — const FStructView FunctionInstance = TemplateData->FunctionInstances[FunctionIndex];
265   Объявляет — const FSceneStateFunctionMetadata& FunctionMetadata = TemplateData->FunctionMetadata[FunctionIndex];
267   Объявляет — FSceneStateBindingDesc BindingDesc;
268   Записывает в BindingDesc.ID значение FunctionMetadata.FunctionId
269   Записывает в BindingDesc.Name значение FName(TEXT("Function"), FunctionIndex)
270   Записывает в BindingDesc.Struct значение FunctionInstance.GetScriptStruct()
271   Записывает в BindingDesc.DataHandle значение FSceneStateBindingDataHandle(ESceneStateDataType::Function, FunctionIndex)
273   Вызывает AddBindingDesc(MoveTemp(BindingDesc), FunctionInstance)
```

<a id="sym-902873"></a>

## UE::SceneState::Editor::FBindingCompiler::ValidateBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 277 · function

```
bool UE::SceneState::Editor::FBindingCompiler::ValidateBinding(const FSceneStateBinding & InBinding) const
```

AST · строки 277–329

```
279 Объявляет — const USceneStateBlueprint::FGetBindableStructsParams Params { .TargetStructId = InBinding.GetTargetPath().GetStructID(), .bIncludeFunctions = true, };
287 Объявляет — TArray<TInstancedStruct<FSceneStateBindingDesc>> AccessibleStructs;
288 Вызывает Blueprint->GetBindingStructs(Params, AccessibleStructs)
290 Объявляет — const FGuid& SourceStructId = InBinding.GetSourcePath().GetStructID();
291 Объявляет — const bool bSourceAccessible = AccessibleStructs.ContainsByPredicate( [&SourceStructId](TConstStructView<FPropertyBindingBindableStructDescriptor> InBindableStruct) { return InBindableStruct.Get().ID == SourceStructId; });
297 Если (!bSourceAccessible)
299   Объявляет — const FText ErrorMessageFormat = FText::Format(LOCTEXT("InaccessibleSourceError" , "Source '{0}' cannot be bound to target '{1}' because it's inaccessible (in another scope)") , FText::FromString(InBinding.GetSourcePath().ToString()) , FText::FromString(InBinding.GetTargetPath().ToString()));
304   Вызывает Context.MessageLog.Error(*ErrorMessageFormat.ToString())
305   Возвращает false
308 Если (!InBinding.SourceDataHandle.IsValid())
310   Объявляет — const FText ErrorMessageFormat = FText::Format(LOCTEXT("InvalidSourceHandleError" , "Source '{0}' data handle was not found") , FText::FromString(InBinding.GetSourcePath().ToString()));
314   Вызывает Context.MessageLog.Error(*ErrorMessageFormat.ToString())
315   Возвращает false
318 Если (!InBinding.TargetDataHandle.IsValid())
320   Объявляет — const FText ErrorMessageFormat = FText::Format(LOCTEXT("InvalidTargetHandleError" , "Target '{0}' data handle was not found") , FText::FromString(InBinding.GetTargetPath().ToString()));
324   Вызывает Context.MessageLog.Error(*ErrorMessageFormat.ToString())
325   Возвращает false
328 Возвращает true
```

<a id="sym-902874"></a>

## UE::SceneState::Editor::FBindingCompiler::ValidateBinding::__anon47f777950202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 293 · function

```
UE::SceneState::Editor::FBindingCompiler::ValidateBinding::__anon47f777950202(TConstStructView<FPropertyBindingBindableStructDescriptor> InBindableStruct)
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [&SourceStructId]
294 Возвращает InBindableStruct.Get().ID == SourceStructId
```

<a id="sym-902875"></a>

## UE::SceneState::Editor::FBindingCompiler::ResolveBindingDataHandles

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 331 · function

```
void UE::SceneState::Editor::FBindingCompiler::ResolveBindingDataHandles()
```

AST · строки 331–344

```
333 Цикл — for (TArray<FSceneStateBinding>::TIterator Iter(TemplateData->BindingCollection.Bindings); Iter; ++Iter)
335   Объявляет — FSceneStateBinding& Binding = *Iter;
336   Записывает в Binding.SourceDataHandle значение GetDataHandleById(Binding.GetSourcePath().GetStructID())
337   Записывает в Binding.TargetDataHandle значение GetDataHandleById(Binding.GetTargetPath().GetStructID())
339   Если (!ValidateBinding(Binding))
341     Вызывает Iter.RemoveCurrentSwap()
```

<a id="sym-902876"></a>

## UE::SceneState::Editor::FBindingCompiler::RemoveInvalidBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 346 · function

```
void UE::SceneState::Editor::FBindingCompiler::RemoveInvalidBindings()
```

AST · строки 346–351

```
349 Вызывает Blueprint->BindingCollection.RemoveInvalidBindings(ValidBindingMap)
350 Вызывает TemplateData->BindingCollection.RemoveInvalidBindings(ValidBindingMap)
```

<a id="sym-902877"></a>

## UE::SceneState::Editor::FBindingCompiler::GroupBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 353 · function

```
void UE::SceneState::Editor::FBindingCompiler::GroupBindings()
```

AST · строки 353–397

```
355 Объявляет — FSceneStateBindingCollection& BindingCollection = TemplateData->BindingCollection;
358 Вызывает BindingCollection.Bindings.StableSort( [&BindingCollection](const FSceneStateBinding& InLeft, const FSceneStateBinding& InRight) { const EDataAccessType LeftBatchingType = Private::GetBindingBatchingType(BindingCollection, InLeft); const EDataAccessType RightBatchingType = Private::GetBindingBatchingType(BindingCollection, InRight); if (LeftBatchingType != RightBatchingType) { return LeftBatchingType < RightBatchingType; } return InLeft.TargetDataHandle.AsNumber() < InRight.TargetDataHandle.AsNumber(); })
372 Вызывает BatchRangeMap.Reset()
375 Объявляет — TOptional<EDataAccessType> LatestBatchingType;
377 Перебор — for (TConstEnumerateRef<FSceneStateBinding> Binding : EnumerateRange(BindingCollection.Bindings))
379   Объявляет — const EDataAccessType BatchingType = Private::GetBindingBatchingType(BindingCollection, *Binding);
380   Если (LatestBatchingType.IsSet() && BatchingType == *LatestBatchingType)
383     Операция — ++BatchRangeMap[*LatestBatchingType].Count
385   Иначе
387     Записывает в LatestBatchingType значение BatchingType
390     Вызывает ensure(!BatchRangeMap.Contains(BatchingType))
392     Объявляет — FBatchRange& BatchRange = BatchRangeMap.Add(BatchingType);
393     Записывает в BatchRange.Index значение Binding.GetIndex()
394     Записывает в BatchRange.Count значение 1
```

<a id="sym-902878"></a>

## UE::SceneState::Editor::FBindingCompiler::GroupBindings::__anon47f777950302

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 360 · function

```
UE::SceneState::Editor::FBindingCompiler::GroupBindings::__anon47f777950302(const FSceneStateBinding& InLeft, const FSceneStateBinding& InRight)
```

Лямбда AST · строки 360–370

```
359 Захват лямбды — [&BindingCollection]
361 Объявляет — const EDataAccessType LeftBatchingType = Private::GetBindingBatchingType(BindingCollection, InLeft);
362 Объявляет — const EDataAccessType RightBatchingType = Private::GetBindingBatchingType(BindingCollection, InRight);
364 Если (LeftBatchingType != RightBatchingType)
366   Возвращает LeftBatchingType < RightBatchingType
369 Возвращает InLeft.TargetDataHandle.AsNumber() < InRight.TargetDataHandle.AsNumber()
```

<a id="sym-902879"></a>

## UE::SceneState::Editor::FBindingCompiler::CompileCopies

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 399 · function

```
void UE::SceneState::Editor::FBindingCompiler::CompileCopies()
```

AST · строки 399–445

```
401 Объявляет — const FBatchRange* CopyRange = BatchRangeMap.Find(EDataAccessType::Copy);
402 Если (!CopyRange)
404   Завершает вызов без значения
407 Объявляет — TConstArrayView<FSceneStateBinding> CopyBindings = MakeArrayView(TemplateData->BindingCollection.Bindings).Slice(CopyRange->Index, CopyRange->Count);
410 Цикл — for (int32 BindingIndex = 0; BindingIndex < CopyBindings.Num();)
412   Объявляет — const FSceneStateBinding& CopyBinding = CopyBindings[BindingIndex];
414   Объявляет — const FSceneStateBindingDesc* TargetDesc = TemplateData->BindingCollection.FindBindingDesc(CopyBinding.TargetDataHandle);
415   Если (!ensure(TargetDesc))
417     Операция — ++BindingIndex
418     Переходит к следующей итерации — continue;
421   Объявляет — const FPropertyBindingIndex16 BatchBindings(TemplateData->BindingCollection.GetNumCopyBatches());
423   Объявляет — FPropertyBindingCopyInfoBatch& CopyBatch = TemplateData->BindingCollection.AddCopyBatch();
424   Записывает в CopyBatch.TargetStruct значение TInstancedStruct<FSceneStateBindingDesc>::Make(*TargetDesc)
425   Записывает в CopyBatch.BindingsBegin значение FPropertyBindingIndex16(BindingIndex)
428   Цикл — for (; BindingIndex < CopyBindings.Num() && CopyBindings[BindingIndex].TargetDataHandle == CopyBinding.TargetDataHandle; ++BindingIndex)
433   Записывает в CopyBatch.BindingsEnd значение FPropertyBindingIndex16(BindingIndex)
436   Объявляет — const FSceneStateRange FunctionRange = BindingFunctionCompiler.GetFunctionRange(TargetDesc->ID);
437   Если (FunctionRange.IsValid())
439     Записывает в CopyBatch.PropertyFunctionsBegin значение FPropertyBindingIndex16(FunctionRange.Index)
440     Записывает в CopyBatch.PropertyFunctionsEnd значение FPropertyBindingIndex16(FunctionRange.Index + FunctionRange.Count)
443   Вызывает OnBindingsBatchCompiled(BatchBindings, CopyBinding.TargetDataHandle)
```

<a id="sym-902880"></a>

## UE::SceneState::Editor::FBindingCompiler::CompileReferences

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 447 · function

```
void UE::SceneState::Editor::FBindingCompiler::CompileReferences()
```

AST · строки 447–506

```
449 Объявляет — const FBatchRange* ReferenceRange = BatchRangeMap.Find(EDataAccessType::Reference);
450 Если (!ReferenceRange)
452   Завершает вызов без значения
455 Если (ReferenceRange->Count > FSceneStatePropertyReference::IndexCapacity)
457   Объявляет — const FText ErrorMessageFormat = FText::Format(LOCTEXT("MaxReferenceCountReached" , "Reference range {0} has more entries than the allowed number {1}") , FText::AsNumber(ReferenceRange->Count) , FText::AsNumber(FSceneStatePropertyReference::IndexCapacity));
462   Вызывает Context.MessageLog.Error(*ErrorMessageFormat.ToString())
463   Завершает вызов без значения
466 Объявляет — TConstArrayView<FSceneStateBinding> ReferenceBindings = MakeArrayView(TemplateData->BindingCollection.Bindings).Slice(ReferenceRange->Index, ReferenceRange->Count);
468 Вызывает TemplateData->BindingCollection.References.Empty(ReferenceBindings.Num())
470 Объявляет — TArray<FPropertyBindingPathIndirection> TargetIndirections;
471 Объявляет — FString ErrorMessage;
473 Перебор — for (const FSceneStateBinding& ReferenceBinding : ReferenceBindings)
475   Объявляет — const FPropertyBindingDataView* TemplateDataView = TemplateDataViewMap.Find(ReferenceBinding.TargetDataHandle);
476   Если (!TemplateDataView)
478     Объявляет — const FText ErrorMessageFormat = FText::Format(LOCTEXT("FailedResolvingTargetDataView", "Error finding target data view for binding {0}") , FText::FromString(ReferenceBinding.ToString()));
481     Вызывает Context.MessageLog.Error(*ErrorMessageFormat.ToString())
482     Переходит к следующей итерации — continue;
485   Вызывает TargetIndirections.Reset()
486   Если (!ReferenceBinding.GetTargetPath().ResolveIndirectionsWithValue(*TemplateDataView, TargetIndirections, &ErrorMessage))
488     Объявляет — const FText ErrorMessageFormat = FText::Format(LOCTEXT("FailedResolvingReferenceIndirection" , "Error resolving path in {0} ({1}): {2}") , FText::FromString(GetNameSafe(TemplateDataView->GetStruct())) , FText::FromString(ReferenceBinding.ToString()) , FText::FromString(ErrorMessage));
494     Вызывает Context.MessageLog.Error(*ErrorMessageFormat.ToString())
495     Переходит к следующей итерации — continue;
498   Объявляет — FSceneStatePropertyReference* PropertyReference = static_cast<FSceneStatePropertyReference*>(const_cast<void*>(TargetIndirections.Last().GetPropertyAddress()));
499   Вызывает check(PropertyReference)
500   Записывает в PropertyReference->ReferenceIndex значение TemplateData->BindingCollection.References.AddDefaulted()
502   Объявляет — FSceneStateBindingReference& Reference = TemplateData->BindingCollection.References[PropertyReference->ReferenceIndex];
503   Записывает в Reference.SourcePropertyPath значение ReferenceBinding.GetSourcePath()
504   Записывает в Reference.SourceDataHandle значение ReferenceBinding.SourceDataHandle
```

<a id="sym-902881"></a>

## UE::SceneState::Editor::FBindingCompiler::OnBindingsBatchCompiled

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 508 · function

```
void UE::SceneState::Editor::FBindingCompiler::OnBindingsBatchCompiled(FPropertyBindingIndex16 InBindingsBatch,const FSceneStateBindingDataHandle & InTargetDataHandle)
```

AST · строки 508–554

```
511 Вызывает check(!InTargetDataHandle.IsExternalDataType())
513 Объявляет — const ESceneStateDataType DataType = static_cast<ESceneStateDataType>(InTargetDataHandle.GetDataType());
514 Объявляет — const uint16 DataIndex = InTargetDataHandle.GetDataIndex();
516 Если (DataType == ESceneStateDataType::Task)
518   Объявляет — FSceneStateTask& Task = TemplateData->Tasks[DataIndex].Get<FSceneStateTask>();
519   Записывает в Task.BindingsBatch значение InBindingsBatch
521 Иначе
521   Если (DataType == ESceneStateDataType::TaskExtension)
523     Объявляет — FSceneStateTask& Task = TemplateData->Tasks[DataIndex].Get<FSceneStateTask>();
525     Объявляет — FSceneStateTaskBindingExtension* BindingExtension = const_cast<FSceneStateTaskBindingExtension*>(Task.GetBindingExtension());
526     Вызывает check(BindingExtension)
527     Вызывает BindingExtension->SetBindingBatch(InTargetDataHandle.GetDataSubIndex(), InBindingsBatch.Get())
529   Иначе
529     Если (DataType == ESceneStateDataType::StateMachine)
531       Объявляет — FSceneStateMachine& StateMachine = TemplateData->StateMachines[DataIndex];
532       Записывает в StateMachine.BindingsBatch значение InBindingsBatch
534     Иначе
534       Если (DataType == ESceneStateDataType::Transition)
536         Объявляет — FSceneStateTransition& Transition = TemplateData->Transitions[DataIndex];
537         Записывает в Transition.BindingsBatch значение InBindingsBatch
539       Иначе
539         Если (DataType == ESceneStateDataType::Function)
541           Объявляет — FSceneStateFunction& Function = TemplateData->Functions[DataIndex].Get<FSceneStateFunction>();
542           Записывает в Function.BindingsBatch значение InBindingsBatch
544         Иначе
544           Если (DataType == ESceneStateDataType::State)
546             Объявляет — FSceneState& State = TemplateData->States[DataIndex];
547             Записывает в State.BindingsBatch значение InBindingsBatch
549           Иначе
552             Вызывает checkNoEntry()
```

<a id="sym-902882"></a>

## UE::SceneState::Editor::FBindingCompiler::GetDataHandleById

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.cpp, строка 556 · function

```
FSceneStateBindingDataHandle UE::SceneState::Editor::FBindingCompiler::GetDataHandleById(const FGuid & InStructId)
```

AST · строки 556–634

```
558 Если (Blueprint->GetRootId() == InStructId)
560   Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::Root)
564 Цикл — for (int32 TaskIndex = 0; TaskIndex < TemplateData->TaskMetadata.Num(); ++TaskIndex)
566   Объявляет — const FSceneStateTaskMetadata& TaskMetadata = TemplateData->TaskMetadata[TaskIndex];
567   Если (TaskMetadata.TaskId == InStructId)
569     Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::Task, TaskIndex)
574 Если (const uint16* StateMachineIndex = TemplateData->StateMachineIdToIndex.Find(InStructId))
576   Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::StateMachine, *StateMachineIndex)
580 Перебор — for (const TPair<uint16, FInstancedPropertyBag>& Pair : TemplateData->TransitionParameters)
582   Объявляет — const uint16 TransitionIndex = Pair.Key;
584   Объявляет — const FSceneStateTransitionMetadata& TransitionMetadata = TemplateData->TransitionMetadata[TransitionIndex];
585   Если (TransitionMetadata.ParametersId == InStructId)
587     Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::Transition, TransitionIndex)
592 Цикл — for (int32 EventHandlerIndex = 0; EventHandlerIndex < TemplateData->EventHandlers.Num(); ++EventHandlerIndex)
594   Объявляет — const FSceneStateEventHandler& EventHandler = TemplateData->EventHandlers[EventHandlerIndex];
595   Если (EventHandler.GetHandlerId() == InStructId)
597     Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::EventHandler, EventHandlerIndex)
602 Цикл — for (int32 TaskIndex = 0; TaskIndex < TemplateData->Tasks.Num(); ++TaskIndex)
604   Объявляет — const FSceneStateTask& Task = TemplateData->Tasks[TaskIndex].Get<const FSceneStateTask>();
605   Объявляет — const FStructView TaskInstance = TemplateData->TaskInstances[TaskIndex];
607   Объявляет — FStructView DataView;
608   Объявляет — uint16 DataIndex;
610   Объявляет — const FSceneStateTaskBindingExtension* BindingExtension = Task.GetBindingExtension();
611   Если (BindingExtension && BindingExtension->FindDataById(TaskInstance, InStructId, DataView, DataIndex))
613     Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::TaskExtension, TaskIndex, DataIndex)
618 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < TemplateData->Functions.Num(); ++FunctionIndex)
620   Объявляет — const FSceneStateFunctionMetadata& FunctionMetadata = TemplateData->FunctionMetadata[FunctionIndex];
621   Если (FunctionMetadata.FunctionId == InStructId)
623     Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::Function, FunctionIndex)
628 Если (const uint16* StateIndex = TemplateData->StateParameterIdToIndex.Find(InStructId))
630   Возвращает FSceneStateBindingDataHandle(ESceneStateDataType::State, *StateIndex)
633 Возвращает FSceneStateBindingDataHandle()
```

<a id="sym-902883"></a>

## UE::SceneState::Editor::FBindingCompiler::FBindingCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 36 · prototype

```
UE::SceneState::Editor::FBindingCompiler::FBindingCompiler(FBlueprintCompilerContext & InContext,TNotNull<USceneStateBlueprint * > InBlueprint,TNotNull<USceneStateTemplateData * > InTemplateData)
```

[Разбор связанной реализации](symbols-0903.md#sym-902862)

<a id="sym-902884"></a>

## UE::SceneState::Editor::FBindingCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 38 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::Compile()
```

[Разбор связанной реализации](symbols-0903.md#sym-902863)

<a id="sym-902885"></a>

## UE::SceneState::Editor::FBindingCompiler::AddBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 41 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddBindingDesc(FSceneStateBindingDesc && InBindingDesc,FPropertyBindingDataView InDataView)
```

[Разбор связанной реализации](symbols-0903.md#sym-902864)

<a id="sym-902886"></a>

## UE::SceneState::Editor::FBindingCompiler::AddRootBindingDesc

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 43 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddRootBindingDesc()
```

[Разбор связанной реализации](symbols-0903.md#sym-902865)

<a id="sym-902887"></a>

## UE::SceneState::Editor::FBindingCompiler::AddStateBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 44 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddStateBindingDescs()
```

[Разбор связанной реализации](symbols-0903.md#sym-902866)

<a id="sym-902888"></a>

## UE::SceneState::Editor::FBindingCompiler::AddStateMachineBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 45 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddStateMachineBindingDescs()
```

[Разбор связанной реализации](symbols-0903.md#sym-902867)

<a id="sym-902889"></a>

## UE::SceneState::Editor::FBindingCompiler::AddTransitionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 46 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddTransitionBindingDescs()
```

[Разбор связанной реализации](symbols-0903.md#sym-902868)

<a id="sym-902890"></a>

## UE::SceneState::Editor::FBindingCompiler::AddTaskBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 47 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddTaskBindingDescs()
```

[Разбор связанной реализации](symbols-0903.md#sym-902869)

<a id="sym-902891"></a>

## UE::SceneState::Editor::FBindingCompiler::AddEventHandlerBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 48 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddEventHandlerBindingDescs()
```

[Разбор связанной реализации](symbols-0903.md#sym-902871)

<a id="sym-902892"></a>

## UE::SceneState::Editor::FBindingCompiler::AddFunctionBindingDescs

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 49 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::AddFunctionBindingDescs()
```

[Разбор связанной реализации](symbols-0903.md#sym-902872)

<a id="sym-902893"></a>

## UE::SceneState::Editor::FBindingCompiler::ValidateBinding

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 51 · prototype

```
bool UE::SceneState::Editor::FBindingCompiler::ValidateBinding(const FSceneStateBinding & InBinding) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902873)

<a id="sym-902894"></a>

## UE::SceneState::Editor::FBindingCompiler::ResolveBindingDataHandles

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 53 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::ResolveBindingDataHandles()
```

[Разбор связанной реализации](symbols-0903.md#sym-902875)

<a id="sym-902895"></a>

## UE::SceneState::Editor::FBindingCompiler::RemoveInvalidBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 54 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::RemoveInvalidBindings()
```

[Разбор связанной реализации](symbols-0903.md#sym-902876)

<a id="sym-902896"></a>

## UE::SceneState::Editor::FBindingCompiler::GroupBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 56 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::GroupBindings()
```

[Разбор связанной реализации](symbols-0903.md#sym-902877)

<a id="sym-902897"></a>

## UE::SceneState::Editor::FBindingCompiler::CompileCopies

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 57 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::CompileCopies()
```

[Разбор связанной реализации](symbols-0903.md#sym-902879)

<a id="sym-902898"></a>

## UE::SceneState::Editor::FBindingCompiler::CompileReferences

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 58 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::CompileReferences()
```

[Разбор связанной реализации](symbols-0903.md#sym-902880)

<a id="sym-902899"></a>

## UE::SceneState::Editor::FBindingCompiler::OnBindingsBatchCompiled

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 60 · prototype

```
void UE::SceneState::Editor::FBindingCompiler::OnBindingsBatchCompiled(FPropertyBindingIndex16 InBindingsBatch,const FSceneStateBindingDataHandle & InTargetDataHandle)
```

[Разбор связанной реализации](symbols-0903.md#sym-902881)

<a id="sym-902900"></a>

## UE::SceneState::Editor::FBindingCompiler::GetDataHandleById

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingCompiler.h, строка 62 · prototype

```
FSceneStateBindingDataHandle UE::SceneState::Editor::FBindingCompiler::GetDataHandleById(const FGuid & InStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902882)

<a id="sym-902901"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 12 · function

```
void UE::SceneState::Editor::FBindingFunctionCompiler::Compile()
```

AST · строки 12–19

```
14 Вызывает FunctionRangeMap.Reset()
16 Вызывает CompileStateMachineFunctions()
17 Вызывает CompileTransitionFunctions()
18 Вызывает CompileTaskFunctions()
```

<a id="sym-902902"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::GetFunctionRange

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 21 · function

```
FSceneStateRange UE::SceneState::Editor::FBindingFunctionCompiler::GetFunctionRange(const FGuid & InTargetStructId) const
```

Возвращает результат FunctionRangeMap.FindRef с аргументами InTargetStructId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FunctionRangeMap.FindRef(InTargetStructId)
```

<a id="sym-902903"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 26 · function

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileFunctions(const FGuid & InTargetStructId)
```

AST · строки 26–83

```
28 Если (!InTargetStructId.IsValid())
30   Завершает вызов без значения
34 Если (!ensure(!FunctionRangeMap.Contains(InTargetStructId)))
36   Завершает вызов без значения
38 Вызывает FunctionRangeMap.Add(InTargetStructId)
40 Объявляет — const FSceneStateBindingCollection& BindingCollection = TemplateData->BindingCollection;
42 Объявляет — TArray<FConstStructView> Functions;
43 Объявляет — TArray<FConstStructView> FunctionInstances;
44 Объявляет — TArray<FSceneStateFunctionMetadata> FunctionMetadata;
46 Вызывает BindingCollection.ForEachBinding( [This=this, &Functions, &FunctionInstances, &FunctionMetadata, &InTargetStructId](const FPropertyBindingBinding& InBinding) { // Skip bindings that don't have a valid source or don't match the target struct id if (!InBinding.GetSourcePath().GetStructID().IsValid() || InBinding.GetTargetPath().GetStructID() != InTargetStructId) { return; } if (const FSceneStateBindingFunction* BindingFunction = InBinding.GetPropertyFunctionNode().GetPtr<const FSceneStateBindingFunction>()) { Functions.Add(BindingFunction->Function); FunctionInstances.Add(BindingFunction->FunctionInstance); FSceneStateFunctionMetadata& Metadata = FunctionMetadata.AddDefaulted_GetRef(); Metadata.FunctionId = BindingFunction->FunctionId; // Compile the functions that target this binding function This->CompileFunctions(BindingFunction->FunctionId); } })
68 Вызывает check(Functions.Num() == FunctionInstances.Num() && Functions.Num() == FunctionMetadata.Num())
70 Если (Functions.IsEmpty())
72   Вызывает FunctionRangeMap.Remove(InTargetStructId)
73   Завершает вызов без значения
76 Объявляет — FSceneStateRange& FunctionRange = FunctionRangeMap[InTargetStructId];
77 Записывает в FunctionRange.Index значение TemplateData->Functions.Num()
78 Записывает в FunctionRange.Count значение Functions.Num()
80 Вызывает TemplateData->Functions.Append(Functions)
81 Вызывает TemplateData->FunctionInstances.Append(FunctionInstances)
82 Вызывает TemplateData->FunctionMetadata.Append(MoveTemp(FunctionMetadata))
```

<a id="sym-902904"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileFunctions::__anon32828bbb0102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 48 · function

```
UE::SceneState::Editor::FBindingFunctionCompiler::CompileFunctions::__anon32828bbb0102(const FPropertyBindingBinding& InBinding)
```

Лямбда AST · строки 48–66

```
47 Захват лямбды — [This=this, &Functions, &FunctionInstances, &FunctionMetadata, &InTargetStructId]
50 Если (!InBinding.GetSourcePath().GetStructID().IsValid() || InBinding.GetTargetPath().GetStructID() != InTargetStructId)
52   Завершает вызов без значения
55 Если (const FSceneStateBindingFunction* BindingFunction = InBinding.GetPropertyFunctionNode().GetPtr<const FSceneStateBindingFunction>())
57   Вызывает Functions.Add(BindingFunction->Function)
58   Вызывает FunctionInstances.Add(BindingFunction->FunctionInstance)
60   Объявляет — FSceneStateFunctionMetadata& Metadata = FunctionMetadata.AddDefaulted_GetRef();
61   Записывает в Metadata.FunctionId значение BindingFunction->FunctionId
64   Вызывает This->CompileFunctions(BindingFunction->FunctionId)
```

<a id="sym-902905"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileStateMachineFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 85 · function

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileStateMachineFunctions()
```

AST · строки 85–91

```
87 Перебор — for (const TPair<FGuid, uint16>& Pair : TemplateData->StateMachineIdToIndex)
89   Вызывает CompileFunctions(Pair.Key)
```

<a id="sym-902906"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileTransitionFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 93 · function

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileTransitionFunctions()
```

AST · строки 93–100

```
95 Перебор — for (const TPair<uint16, FInstancedPropertyBag>& Pair : TemplateData->TransitionParameters)
97   Объявляет — const FSceneStateTransitionMetadata& TransitionMetadata = TemplateData->TransitionMetadata[Pair.Key];
98   Вызывает CompileFunctions(TransitionMetadata.ParametersId)
```

<a id="sym-902907"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileTaskFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 102 · function

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileTaskFunctions()
```

AST · строки 102–123

```
104 Вызывает check(TemplateData->Tasks.Num() == TemplateData->TaskMetadata.Num())
106 Цикл — for (int32 TaskIndex = 0; TaskIndex < TemplateData->Tasks.Num(); ++TaskIndex)
108   Объявляет — const FSceneStateTaskMetadata& TaskMetadata = TemplateData->TaskMetadata[TaskIndex];
109   Вызывает CompileFunctions(TaskMetadata.TaskId)
111   Объявляет — const FSceneStateTask& Task = TemplateData->Tasks[TaskIndex].Get<const FSceneStateTask>();
112   Объявляет — const FStructView TaskInstance = TemplateData->TaskInstances[TaskIndex];
114   Если (const FSceneStateTaskBindingExtension* BindingExtension = Task.GetBindingExtension())
116     Вызывает BindingExtension->VisitBindingDescs(TaskInstance, [This=this](const FTaskBindingDesc& InBindingDesc) { This->CompileFunctions(InBindingDesc.Id); })
```

<a id="sym-902908"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileTaskFunctions::__anon32828bbb0202

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.cpp, строка 118 · function

```
UE::SceneState::Editor::FBindingFunctionCompiler::CompileTaskFunctions::__anon32828bbb0202(const FTaskBindingDesc& InBindingDesc)
```

Лямбда AST · строки 118–120

```
117 Захват лямбды — [This=this]
119 Вызывает This->CompileFunctions(InBindingDesc.Id)
```

<a id="sym-902909"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::FBindingFunctionCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.h, строка 17 · function

```
UE::SceneState::Editor::FBindingFunctionCompiler::FBindingFunctionCompiler(TNotNull<USceneStateTemplateData * > InTemplateData)
```

AST · строки 17–20

```
18 Инициализирует — : TemplateData(InTemplateData)
19 Пустое тело функции.
```

<a id="sym-902910"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.h, строка 23 · prototype

```
void UE::SceneState::Editor::FBindingFunctionCompiler::Compile()
```

[Разбор связанной реализации](symbols-0903.md#sym-902901)

Комментарий исходника

```
Compiles all the functions in all the bindings meant to have functions (Tasks, State Machines, Transitions)
```

<a id="sym-902911"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::GetFunctionRange

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.h, строка 26 · prototype

```
FSceneStateRange UE::SceneState::Editor::FBindingFunctionCompiler::GetFunctionRange(const FGuid & InTargetStructId) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902902)

Комментарий исходника

```
Gets the range of the compiled functions that are bound to the target struct id
```

<a id="sym-902912"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.h, строка 30 · prototype

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileFunctions(const FGuid & InTargetStructId)
```

[Разбор связанной реализации](symbols-0903.md#sym-902903)

Комментарий исходника

```
Compiles the functions found in all the bindings pointing towards target struct id
```

<a id="sym-902913"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileTaskFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.h, строка 33 · prototype

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileTaskFunctions()
```

[Разбор связанной реализации](symbols-0903.md#sym-902907)

Комментарий исходника

```
Compiles the functions for all the compiled tasks
```

<a id="sym-902914"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileStateMachineFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.h, строка 36 · prototype

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileStateMachineFunctions()
```

[Разбор связанной реализации](symbols-0903.md#sym-902905)

Комментарий исходника

```
Compiles the functions for all the compiled state machines
```

<a id="sym-902915"></a>

## UE::SceneState::Editor::FBindingFunctionCompiler::CompileTransitionFunctions

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBindingFunctionCompiler.h, строка 39 · prototype

```
void UE::SceneState::Editor::FBindingFunctionCompiler::CompileTransitionFunctions()
```

[Разбор связанной реализации](symbols-0903.md#sym-902906)

Комментарий исходника

```
Compiles the functions for all the compiled transitions
```

<a id="sym-902916"></a>

## UE::SceneState::Editor::Private::TrashObject

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 24 · function

```
void UE::SceneState::Editor::Private::TrashObject(UObject * InObject,FName InBaseName,bool bInClearFlags,bool bInRecompilingOnLoad)
```

AST · строки 24–45

```
27 Вызывает FLinkerLoad::InvalidateExport(InObject)
28 Вызывает InObject->SetFlags(RF_Transient)
29 Если (bInClearFlags)
31   Вызывает InObject->ClearFlags(RF_Public | RF_Standalone | RF_ArchetypeObject)
34 Объявляет — ERenameFlags RenameFlags = REN_DontCreateRedirectors | REN_NonTransactional | REN_DoNotDirty;
35 Объявляет — UPackage* const TransientPackage = GetTransientPackage();
36 Если (InBaseName.IsNone())
38   Вызывает InObject->Rename(nullptr, TransientPackage, RenameFlags)
40 Иначе
42   Объявляет — FName UniqueName = MakeUniqueObjectName(TransientPackage, InObject->GetClass(), InBaseName);
43   Вызывает InObject->Rename(*UniqueName.ToString(), TransientPackage, RenameFlags)
```

<a id="sym-902917"></a>

## UE::SceneState::Editor::Private::GetStateMachines

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 47 · function

```
TArray<USceneStateMachineGraph * > UE::SceneState::Editor::Private::GetStateMachines(TConstArrayView<UEdGraph * > InStateMachineGraphs)
```

AST · строки 47–61

```
49 Объявляет — TArray<USceneStateMachineGraph*> StateMachineGraphs;
50 Вызывает StateMachineGraphs.Reserve(InStateMachineGraphs.Num())
52 Перебор — for (UEdGraph* Graph : InStateMachineGraphs)
54   Если (USceneStateMachineGraph* StateMachineGraph = Cast<USceneStateMachineGraph>(Graph))
56     Вызывает StateMachineGraphs.Add(StateMachineGraph)
60 Возвращает StateMachineGraphs
```

<a id="sym-902918"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::FBlueprintCompilerContext

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 65 · function

```
UE::SceneState::Editor::FBlueprintCompilerContext::FBlueprintCompilerContext(USceneStateBlueprint * InBlueprint,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

AST · строки 65–68

```
66 Инициализирует — : FKismetCompilerContext(InBlueprint, InMessageLog, InCompilerOptions)
67 Пустое тело функции.
```

<a id="sym-902919"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::GetGeneratedClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 70 · function

```
const UClass * UE::SceneState::Editor::FBlueprintCompilerContext::GetGeneratedClass() const
```

AST · строки 70–73

```
72 Возвращает NewGeneratedClass
```

<a id="sym-902920"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::SpawnNewClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 75 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::SpawnNewClass(const FString & InNewClassName)
```

AST · строки 75–92

```
77 Вызывает check(Blueprint)
78 Записывает в NewGeneratedClass значение FindObject<USceneStateGeneratedClass>(Blueprint->GetPackage(), *InNewClassName)
80 Если (!NewGeneratedClass)
82   Записывает в NewGeneratedClass значение NewObject<USceneStateGeneratedClass>(Blueprint->GetPackage(), *InNewClassName, RF_Public | RF_Transactional)
84 Иначе
87   Записывает в NewGeneratedClass->ClassGeneratedBy значение Blueprint
88   Вызывает FBlueprintCompileReinstancer::Create(NewGeneratedClass)
91 Записывает в NewClass значение NewGeneratedClass
```

<a id="sym-902921"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::OnNewClassSet

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 94 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * InClassToUse)
```

AST · строки 94–97

```
96 Записывает в NewGeneratedClass значение CastChecked<USceneStateGeneratedClass>(InClassToUse)
```

<a id="sym-902922"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::EnsureProperGeneratedClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 99 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::EnsureProperGeneratedClass(UClass * & InOutTargetClass)
```

AST · строки 99–107

```
101 Если (InOutTargetClass && !InOutTargetClass->UObject::IsA<USceneStateGeneratedClass>())
103   Вызывает check(Blueprint)
104   Вызывает FKismetCompilerUtilities::ConsignToOblivion(InOutTargetClass, Blueprint->bIsRegeneratingOnLoad)
105   Записывает в InOutTargetClass значение nullptr
```

<a id="sym-902923"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 109 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & OutSubObjectsToSave,UBlueprintGeneratedClass * InClassToClean)
```

AST · строки 109–117

```
111 Вызывает FKismetCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(OutSubObjectsToSave, InClassToClean)
114 Вызывает check(InClassToClean == NewClass)
116 Записывает в NewGeneratedClass значение CastChecked<USceneStateGeneratedClass>(NewClass)
```

<a id="sym-902924"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::MergeUbergraphPagesIn

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 119 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::MergeUbergraphPagesIn(UEdGraph * InUbergraph)
```

AST · строки 119–191

```
121 Вызывает FKismetCompilerContext::MergeUbergraphPagesIn(InUbergraph)
123 Объявляет — USceneStateBlueprint* SceneStateBlueprint = CastChecked<USceneStateBlueprint>(Blueprint);
125 Вызывает RecreateTemplateData()
126 Вызывает check(NewGeneratedClass->TemplateData)
129 Объявляет — TArray<FSceneStateMachine> StateMachines;
130 Вызывает StateMachines.Reserve(SceneStateBlueprint->StateMachineGraphs.Num())
132 Объявляет — TMap<FGuid, uint16> StateMachineIdToIndex;
133 Вызывает StateMachineIdToIndex.Reserve(SceneStateBlueprint->StateMachineGraphs.Num())
135 Объявляет — TMap<FObjectKey, uint16> StateMachineGraphToIndex;
136 Вызывает StateMachineGraphToIndex.Reserve(SceneStateBlueprint->StateMachineGraphs.Num())
138 Объявляет — const int32 RootStateIndex = NewGeneratedClass->TemplateData->States.AddDefaulted();
139 Объявляет — const int32 RootStateMetadataIndex = NewGeneratedClass->TemplateData->StateMetadata.AddDefaulted();
141 Вызывает check(RootStateIndex == RootStateMetadataIndex)
144 Объявляет — TArray<USceneStateMachineGraph*> StateMachineGraphs = Private::GetStateMachines(SceneStateBlueprint->StateMachineGraphs);
145 Вызывает StateMachineGraphs.StableSort( [](const USceneStateMachineGraph& InGraphA, const USceneStateMachineGraph& InGraphB) { return InGraphA.RunMode < InGraphB.RunMode; })
151 Объявляет — uint16 AutoRunCount = 0;
152 Перебор — for (USceneStateMachineGraph* StateMachineGraph : StateMachineGraphs)
154   Объявляет — FStateMachineCompiler StateMachineCompiler(StateMachineGraph, *this);
155   Объявляет — FSceneStateMachine NewStateMachine = StateMachineCompiler.Compile();
156   Если (!NewStateMachine.IsValid())
158     Переходит к следующей итерации — continue;
161   Объявляет — const int32 StateMachineIndex = StateMachines.Emplace(MoveTemp(NewStateMachine));
163   Вызывает StateMachineIdToIndex.Emplace(StateMachineGraph->ParametersId, StateMachineIndex)
164   Вызывает StateMachineGraphToIndex.Emplace(StateMachineGraph, StateMachineIndex)
166   Если (StateMachineGraph->RunMode == ESceneStateMachineRunMode::Auto)
168     Операция — ++AutoRunCount
172 Записывает в NewGeneratedClass->TemplateData->RootStateIndex значение RootStateIndex
175 Объявляет — FSceneState& RootState = NewGeneratedClass->TemplateData->States[RootStateIndex];
176 Записывает в RootState.StateMachineRange.Index значение NewGeneratedClass->TemplateData->StateMachines.Num()
177 Записывает в RootState.StateMachineRange.Count значение AutoRunCount
179 Вызывает NewGeneratedClass->TemplateData->StateMachines.Append(MoveTemp(StateMachines))
182 Вызывает ToAbsoluteIndexMap(StateMachineIdToIndex, RootState.StateMachineRange.Index)
183 Вызывает NewGeneratedClass->TemplateData->StateMachineIdToIndex.Append(MoveTemp(StateMachineIdToIndex))
186 Вызывает ToAbsoluteIndexMap(StateMachineGraphToIndex, RootState.StateMachineRange.Index)
187 Вызывает NewGeneratedClass->TemplateData->StateMachineGraphToIndex.Append(MoveTemp(StateMachineGraphToIndex))
189 Вызывает UpdateTaskIndices()
190 Вызывает SetCompiledIndices()
```

<a id="sym-902925"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::MergeUbergraphPagesIn::__anonaef253940102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 147 · function

```
UE::SceneState::Editor::FBlueprintCompilerContext::MergeUbergraphPagesIn::__anonaef253940102(const USceneStateMachineGraph& InGraphA, const USceneStateMachineGraph& InGraphB)
```

Лямбда AST · строки 147–149

```
146 Захват лямбды — []
148 Возвращает InGraphA.RunMode < InGraphB.RunMode
```

<a id="sym-902926"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::FinishCompilingClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 193 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::FinishCompilingClass(UClass * InClass)
```

AST · строки 193–200

```
195 Вызывает FKismetCompilerContext::FinishCompilingClass(InClass)
196 Если (NewGeneratedClass->IsFullClass())
198   Вызывает CompileBindings()
```

<a id="sym-902927"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::OnPostCDOCompiled

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 202 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & InContext)
```

AST · строки 202–206

```
204 Вызывает FKismetCompilerContext::OnPostCDOCompiled(InContext)
205 Вызывает NewGeneratedClass->ResolveBindings()
```

<a id="sym-902928"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::GetTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 208 · function

```
USceneStateTemplateData * UE::SceneState::Editor::FBlueprintCompilerContext::GetTemplateData()
```

AST · строки 208–211

```
210 Возвращает NewGeneratedClass->TemplateData
```

<a id="sym-902929"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::CompileTransitionGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 213 · function

```
FTransitionGraphCompileResult UE::SceneState::Editor::FBlueprintCompilerContext::CompileTransitionGraph(USceneStateTransitionGraph * InTransitionGraph)
```

AST · строки 213–229

```
215 Объявляет — FTransitionGraphCompiler TransitionCompiler(*this, InTransitionGraph);
217 Объявляет — const ETransitionGraphCompileReturnCode ReturnCode = TransitionCompiler.Compile();
219 Объявляет — FTransitionGraphCompileResult CompileResult;
220 Записывает в CompileResult.ReturnCode значение ReturnCode
222 Если (ReturnCode == ETransitionGraphCompileReturnCode::Success)
224   Записывает в CompileResult.EventName значение TransitionCompiler.GetCustomEventName()
225   Записывает в CompileResult.ResultPropertyName значение TransitionCompiler.GetResultPropertyName()
228 Возвращает CompileResult
```

<a id="sym-902930"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::RecreateTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 231 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::RecreateTemplateData()
```

AST · строки 231–240

```
233 Объявляет — const TCHAR* TemplateDataName = TEXT("SceneStateTemplateData");
236 Вызывает DiscardObject(NewGeneratedClass->TemplateData)
237 Вызывает DiscardObject(NewGeneratedClass, TemplateDataName)
239 Записывает в NewGeneratedClass->TemplateData значение NewObject<USceneStateTemplateData>(NewGeneratedClass, TemplateDataName, RF_Public)
```

<a id="sym-902931"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::UpdateTaskIndices

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 242 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::UpdateTaskIndices()
```

AST · строки 242–264

```
244 Вызывает check(NewGeneratedClass->TemplateData)
246 Объявляет — TConstArrayView<FSceneState> States = NewGeneratedClass->TemplateData->States;
247 Объявляет — FInstancedStructContainer& Tasks = NewGeneratedClass->TemplateData->Tasks;
249 Цикл — for (int32 StateIndex = 0; StateIndex < States.Num(); ++StateIndex)
251   Объявляет — const FSceneStateRange TaskRange = States[StateIndex].GetTaskRange();
252   Если (!TaskRange.IsValid() || !Tasks.IsValidIndex(TaskRange.Index) || !Tasks.IsValidIndex(TaskRange.GetLastIndex()))
254     Переходит к следующей итерации — continue;
257   Цикл — for (int32 TaskIndex = TaskRange.Index; TaskIndex <= TaskRange.GetLastIndex(); ++TaskIndex)
259     Объявляет — FSceneStateTask& Task = Tasks[TaskIndex].Get<FSceneStateTask>();
260     Записывает в Task.TaskIndex значение TaskIndex
261     Записывает в Task.ParentStateIndex значение StateIndex
```

<a id="sym-902932"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::SetCompiledIndices

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 266 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::SetCompiledIndices()
```

AST · строки 266–287

```
268 Вызывает check(NewGeneratedClass->TemplateData)
270 Перебор — for (TPair<FObjectKey, uint16>& Pair : NewGeneratedClass->TemplateData->StateNodeToIndex)
272   Объявляет — USceneStateMachineStateNode* const StateNode = CastChecked<USceneStateMachineStateNode>(Pair.Key.ResolveObjectPtr());
273   Вызывает StateNode->SetCompiledIndex(Pair.Value)
276 Перебор — for (TPair<FObjectKey, uint16>& Pair : NewGeneratedClass->TemplateData->StateMachineGraphToIndex)
278   Объявляет — USceneStateMachineGraph* const StateMachineGraph = CastChecked<USceneStateMachineGraph>(Pair.Key.ResolveObjectPtr());
279   Вызывает StateMachineGraph->SetCompiledIndex(Pair.Value)
282 Перебор — for (TPair<FObjectKey, uint16>& Pair : NewGeneratedClass->TemplateData->TaskNodeToIndex)
284   Объявляет — USceneStateMachineTaskNode* const TaskNode = CastChecked<USceneStateMachineTaskNode>(Pair.Key.ResolveObjectPtr());
285   Вызывает TaskNode->SetCompiledIndex(Pair.Value)
```

<a id="sym-902933"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::CompileBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.cpp, строка 289 · function

```
void UE::SceneState::Editor::FBlueprintCompilerContext::CompileBindings()
```

AST · строки 289–293

```
291 Объявляет — FBindingCompiler BindingCompiler(*this, CastChecked<USceneStateBlueprint>(Blueprint), NewGeneratedClass->TemplateData);
292 Вызывает BindingCompiler.Compile()
```

<a id="sym-902934"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::FBlueprintCompilerContext

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 19 · prototype

```
UE::SceneState::Editor::FBlueprintCompilerContext::FBlueprintCompilerContext(USceneStateBlueprint * InBlueprint,FCompilerResultsLog & InMessageLog,const FKismetCompilerOptions & InCompilerOptions)
```

[Разбор связанной реализации](symbols-0903.md#sym-902918)

<a id="sym-902935"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::GetGeneratedClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 22 · prototype

```
const UClass * UE::SceneState::Editor::FBlueprintCompilerContext::GetGeneratedClass() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902919)

Комментарий исходника

```
Returns the new generated class for this compilation
```

<a id="sym-902936"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::SpawnNewClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 26 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::SpawnNewClass(const FString & InNewClassName)
```

[Разбор связанной реализации](symbols-0903.md#sym-902920)

Комментарий исходника

```
~ Begin FKismetCompilerContext
```

<a id="sym-902937"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::OnNewClassSet

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 27 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::OnNewClassSet(UBlueprintGeneratedClass * InClassToUse)
```

[Разбор связанной реализации](symbols-0903.md#sym-902921)

<a id="sym-902938"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::EnsureProperGeneratedClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 28 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::EnsureProperGeneratedClass(UClass * & InOutTargetClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902922)

<a id="sym-902939"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 29 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::SaveSubObjectsFromCleanAndSanitizeClass(FSubobjectCollection & OutSubObjectsToSave,UBlueprintGeneratedClass * InClassToClean)
```

[Разбор связанной реализации](symbols-0903.md#sym-902923)

<a id="sym-902940"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::MergeUbergraphPagesIn

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 30 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::MergeUbergraphPagesIn(UEdGraph * InUbergraph)
```

[Разбор связанной реализации](symbols-0903.md#sym-902924)

<a id="sym-902941"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::FinishCompilingClass

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 31 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::FinishCompilingClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0903.md#sym-902926)

<a id="sym-902942"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::OnPostCDOCompiled

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 32 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::OnPostCDOCompiled(const UObject::FPostCDOCompiledContext & InContext)
```

[Разбор связанной реализации](symbols-0903.md#sym-902927)

<a id="sym-902943"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::GetTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 36 · prototype

```
USceneStateTemplateData * UE::SceneState::Editor::FBlueprintCompilerContext::GetTemplateData()
```

[Разбор связанной реализации](symbols-0903.md#sym-902928)

Комментарий исходника

```
~ Begin ISceneStateMachineCompilerContext
```

<a id="sym-902944"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::CompileTransitionGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 37 · prototype

```
FTransitionGraphCompileResult UE::SceneState::Editor::FBlueprintCompilerContext::CompileTransitionGraph(USceneStateTransitionGraph * InTransitionGraph)
```

[Разбор связанной реализации](symbols-0903.md#sym-902929)

<a id="sym-902945"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::RecreateTemplateData

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 41 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::RecreateTemplateData()
```

[Разбор связанной реализации](symbols-0903.md#sym-902930)

Комментарий исходника

```
Recreates the template data owned by the generated class
```

<a id="sym-902946"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::UpdateTaskIndices

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 44 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::UpdateTaskIndices()
```

[Разбор связанной реализации](symbols-0903.md#sym-902931)

Комментарий исходника

```
Sets the Task Index and Parent State Index of each Task
```

<a id="sym-902947"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::SetCompiledIndices

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 47 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::SetCompiledIndices()
```

[Разбор связанной реализации](symbols-0903.md#sym-902932)

Комментарий исходника

```
Sets the indices of each mapped type (State, StateMachine, Task) to their editor node for debugging
```

<a id="sym-902948"></a>

## UE::SceneState::Editor::FBlueprintCompilerContext::CompileBindings

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateBlueprintCompilerContext.h, строка 49 · prototype

```
void UE::SceneState::Editor::FBlueprintCompilerContext::CompileBindings()
```

[Разбор связанной реализации](symbols-0903.md#sym-902933)

<a id="sym-902949"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::FTransitionGraphCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 19 · function

```
UE::SceneState::Editor::FTransitionGraphCompiler::FTransitionGraphCompiler(FBlueprintCompilerContext & InCompilerContext,USceneStateTransitionGraph * InOriginalGraph)
```

AST · строки 19–24

```
20 Инициализирует — : Context(InCompilerContext) , OriginalGraph(InOriginalGraph)
23 Вызывает check(OriginalGraph)
```

<a id="sym-902950"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 26 · function

```
ETransitionGraphCompileReturnCode UE::SceneState::Editor::FTransitionGraphCompiler::Compile()
```

AST · строки 26–54

```
29 Объявляет — bool bFixedResult;
30 Если (CanSkipCompilation(bFixedResult))
32   Возвращает bFixedResult ? ETransitionGraphCompileReturnCode::SkippedAlwaysTrue : ETransitionGraphCompileReturnCode::SkippedAlwaysFalse
38 Вызывает CloneTransitionGraph()
39 Вызывает check(ClonedGraph && ResultNode)
42 Если (!CreateTransitionResultProperty())
44   Возвращает ETransitionGraphCompileReturnCode::Failed
48 Вызывает CreateTransitionEvaluationEvent()
49 Вызывает check(!CustomEventName.IsNone())
52 Вызывает ResultNode->DestroyNode()
53 Возвращает ETransitionGraphCompileReturnCode::Success
```

<a id="sym-902951"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::GetCustomEventName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 56 · function

```
FName UE::SceneState::Editor::FTransitionGraphCompiler::GetCustomEventName() const
```

AST · строки 56–59

```
58 Возвращает CustomEventName
```

<a id="sym-902952"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::GetResultPropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 61 · function

```
FName UE::SceneState::Editor::FTransitionGraphCompiler::GetResultPropertyName() const
```

AST · строки 61–64

```
63 Возвращает ResultProperty ? ResultProperty->GetFName() : NAME_None
```

<a id="sym-902953"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CanSkipCompilation

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 66 · function

```
bool UE::SceneState::Editor::FTransitionGraphCompiler::CanSkipCompilation(bool & OutResult) const
```

AST · строки 66–82

```
68 Вызывает check(OriginalGraph->ResultNode)
70 Объявляет — UEdGraphPin* Result = OriginalGraph->ResultNode->FindPin(GET_MEMBER_NAME_CHECKED(FSceneStateTransitionResult, bCanTransition));
71 Если (!Result)
73   Возвращает false
76 Если (Result->LinkedTo.IsEmpty())
78   Вызывает LexFromString(OutResult, Result->DefaultValue)
79   Возвращает true
81 Возвращает false
```

<a id="sym-902954"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CloneTransitionGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 84 · function

```
void UE::SceneState::Editor::FTransitionGraphCompiler::CloneTransitionGraph()
```

AST · строки 84–112

```
86 Вызывает check(OriginalGraph->ResultNode)
91 Записывает в ClonedGraph значение CastChecked<USceneStateTransitionGraph>(FEdGraphUtilities::CloneGraph(OriginalGraph , Context.ConsolidatedEventGraph , &Context.MessageLog , /*bCloningForCompile*/true))
96 Вызывает Context.MessageLog.NotifyIntermediateObjectCreation(ClonedGraph, OriginalGraph)
99 Вызывает DiscoverResultNode()
100 Вызывает check(ResultNode)
102 Вызывает DiscoverParametersNodes()
104 Вызывает Context.ExpansionStep(ClonedGraph, /*bAllowUbergraphExpansions*/false)
105 Вызывает Context.ValidateGraphIsWellFormed(ClonedGraph)
108 Объявляет — const bool bIsLoading = (Context.Blueprint && Context.Blueprint->bIsRegeneratingOnLoad) || IsAsyncLoading();
109 Объявляет — const bool bIsCompiling = Context.Blueprint && Context.Blueprint->bBeingCompiled;
111 Вызывает ClonedGraph->MoveNodesToAnotherGraph(Context.ConsolidatedEventGraph, bIsLoading, bIsCompiling)
111 Операция — ;
```

<a id="sym-902955"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverResultNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 114 · function

```
void UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverResultNode()
```

AST · строки 114–129

```
116 Объявляет — UObject* SourceResultNode = Context.MessageLog.FindSourceObject(OriginalGraph->ResultNode);
118 Перебор — for (UEdGraphNode* ClonedNode : ClonedGraph->Nodes)
120   Если (USceneStateTransitionResultNode* ResultNodeCandidate = Cast<USceneStateTransitionResultNode>(ClonedNode))
122     Если (Context.MessageLog.FindSourceObject(ResultNodeCandidate) == SourceResultNode)
124       Записывает в ResultNode значение ResultNodeCandidate
125       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-902956"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverParametersNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 131 · function

```
void UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverParametersNodes()
```

AST · строки 131–142

```
133 Вызывает ParametersNodes.Reset()
135 Перебор — for (UEdGraphNode* ClonedNode : ClonedGraph->Nodes)
137   Если (USceneStateTransitionParametersNode* ParametersNode = Cast<USceneStateTransitionParametersNode>(ClonedNode))
139     Вызывает ParametersNodes.Add(ParametersNode)
```

<a id="sym-902957"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionResultProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 144 · function

```
bool UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionResultProperty()
```

AST · строки 144–160

```
146 Объявляет — const FName NodeVariableName = *Context.ClassScopeNetNameMap.MakeValidName(ResultNode);
148 Объявляет — FEdGraphPinType NodeVariableType;
149 Записывает в NodeVariableType.PinCategory значение UEdGraphSchema_K2::PC_Struct
150 Записывает в NodeVariableType.PinSubCategoryObject значение FSceneStateTransitionResult::StaticStruct()
152 Записывает в ResultProperty значение CastField<FStructProperty>(Context.CreateVariable(NodeVariableName, NodeVariableType))
153 Если (!ResultProperty)
155   Вызывает Context.MessageLog.Error(TEXT("Internal Compiler Error: Failed to create result property for @@"), ResultNode)
156   Возвращает false
159 Возвращает true
```

<a id="sym-902958"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionEvaluationEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 162 · function

```
void UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionEvaluationEvent()
```

AST · строки 162–225

```
164 Объявляет — const FName ResultPropertyName = ResultProperty->GetFName();
167 Записывает в CustomEventName значение *FString::Printf(TEXT("Get_%s_%s_%s") , *ResultPropertyName.ToString() , *ResultNode->GetName() , *ResultNode->NodeGuid.ToString())
173 Объявляет — UEdGraphPin* ExecutionChain = nullptr;
175 Объявляет — auto ChainNode = [Schema = Context.Schema, &ExecutionChain](UEdGraphNode* InNode) { if (ExecutionChain) { UEdGraphPin* InputPin = Schema->FindExecutionPin(*InNode, EGPD_Input); ExecutionChain->MakeLinkTo(InputPin); } ExecutionChain = Schema->FindExecutionPin(*InNode, EGPD_Output); };
186 Объявляет — UK2Node_CustomEvent* CustomEventNode = CreateCustomEventNode();
187 Вызывает ChainNode(CustomEventNode)
190 Объявляет — UK2Node_StructMemberSet* SetResultNode = Context.SpawnIntermediateNode<UK2Node_StructMemberSet>(ResultNode, Context.ConsolidatedEventGraph);
192 Вызывает SetResultNode->VariableReference.SetSelfMember(ResultPropertyName)
193 Записывает в SetResultNode->StructType значение ResultProperty->Struct
194 Вызывает SetResultNode->AllocateExecPins()
197 Объявляет — FOptionalPinManager OptionalPinManager;
198 Вызывает OptionalPinManager.RebuildPropertyList(SetResultNode->ShowPinForProperties, SetResultNode->StructType)
199 Вызывает OptionalPinManager.CreateVisiblePins(SetResultNode->ShowPinForProperties, SetResultNode->StructType, EGPD_Input, SetResultNode)
202 Перебор — for (UEdGraphPin* TargetPin : SetResultNode->Pins)
205   Если (!TargetPin || TargetPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec)
207     Переходит к следующей итерации — continue;
210   Перебор — for (UEdGraphPin* SourcePin : ResultNode->Pins)
212     Если (SourcePin && TargetPin->PinName == SourcePin->PinName)
214       Вызывает check(SourcePin->Direction == EGPD_Input)
215       Вызывает TargetPin->CopyPersistentDataFromOldPin(*SourcePin)
216       Вызывает Context.MessageLog.NotifyIntermediatePinCreation(TargetPin, SourcePin)
217       Выходит из ближайшего цикла или switch — break;
222 Вызывает SetResultNode->ReconstructNode()
224 Вызывает ChainNode(SetResultNode)
```

<a id="sym-902959"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionEvaluationEvent::__anon244cdf970102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 176 · function

```
UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionEvaluationEvent::__anon244cdf970102(UEdGraphNode* InNode)
```

Лямбда AST · строки 176–183

```
175 Захват лямбды — [Schema = Context.Schema, &ExecutionChain]
177 Если (ExecutionChain)
179   Объявляет — UEdGraphPin* InputPin = Schema->FindExecutionPin(*InNode, EGPD_Input);
180   Вызывает ExecutionChain->MakeLinkTo(InputPin)
182 Записывает в ExecutionChain значение Schema->FindExecutionPin(*InNode, EGPD_Output)
```

<a id="sym-902960"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CreateCustomEventNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 227 · function

```
UK2Node_CustomEvent * UE::SceneState::Editor::FTransitionGraphCompiler::CreateCustomEventNode()
```

AST · строки 227–266

```
229 Объявляет — UK2Node_CustomEvent* CustomEventNode = Context.SpawnIntermediateNode<UK2Node_CustomEvent>(ResultNode, Context.ConsolidatedEventGraph);
230 Записывает в CustomEventNode->bInternalEvent значение true
231 Записывает в CustomEventNode->CustomFunctionName значение CustomEventName
234 Если (ParametersNodes.IsEmpty())
236   Вызывает CustomEventNode->AllocateDefaultPins()
237   Возвращает CustomEventNode
240 Объявляет — USceneStateMachineTransitionNode* TransitionNode = OriginalGraph->GetTypedOuter<USceneStateMachineTransitionNode>();
241 Если (!TransitionNode)
243   Вызывает CustomEventNode->AllocateDefaultPins()
244   Возвращает CustomEventNode
247 Объявляет — const UPropertyBag* PropertyBag = TransitionNode->GetParameters().GetPropertyBagStruct();
248 Если (!PropertyBag)
250   Вызывает CustomEventNode->AllocateDefaultPins()
251   Возвращает CustomEventNode
254 Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = PropertyBag->GetPropertyDescs();
255 Вызывает CustomEventNode->UserDefinedPins.Empty(PropertyDescs.Num())
257 Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : PropertyDescs)
259   Объявляет — const FEdGraphPinType PinType = UE::SceneState::Graph::GetPropertyDescAsPin(PropertyDesc);
260   Вызывает CustomEventNode->CreateUserDefinedPin(PropertyDesc.Name, PinType, EGPD_Output, /*bUseUniqueName*/false)
263 Вызывает CustomEventNode->AllocateDefaultPins()
264 Вызывает LinkParametersNodes(CustomEventNode)
265 Возвращает CustomEventNode
```

<a id="sym-902961"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::LinkParametersNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.cpp, строка 268 · function

```
void UE::SceneState::Editor::FTransitionGraphCompiler::LinkParametersNodes(UK2Node_CustomEvent * InCustomEvent)
```

AST · строки 268–285

```
270 Перебор — for (USceneStateTransitionParametersNode* ParametersNode : ParametersNodes)
272   Перебор — for (UEdGraphPin* SourcePin : ParametersNode->Pins)
274     Если (SourcePin)
276       Если (UEdGraphPin* IntermediatePin = InCustomEvent->FindPin(SourcePin->PinName))
278         Вызывает Context.MovePinLinksToIntermediate(*SourcePin, *IntermediatePin)
282   Вызывает ParametersNode->BreakAllNodeLinks()
283   Вызывает ParametersNode->DestroyNode()
```

<a id="sym-902962"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::FTransitionGraphCompiler

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 28 · prototype

```
UE::SceneState::Editor::FTransitionGraphCompiler::FTransitionGraphCompiler(FBlueprintCompilerContext & InCompilerContext,USceneStateTransitionGraph * InOriginalGraph)
```

[Разбор связанной реализации](symbols-0903.md#sym-902949)

<a id="sym-902963"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::Compile

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 30 · prototype

```
ETransitionGraphCompileReturnCode UE::SceneState::Editor::FTransitionGraphCompiler::Compile()
```

[Разбор связанной реализации](symbols-0903.md#sym-902950)

<a id="sym-902964"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::GetCustomEventName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 33 · prototype

```
FName UE::SceneState::Editor::FTransitionGraphCompiler::GetCustomEventName() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902951)

Комментарий исходника

```
Returns the name of the compiled event to call, if compilation succeeded
```

<a id="sym-902965"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::GetResultPropertyName

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 36 · prototype

```
FName UE::SceneState::Editor::FTransitionGraphCompiler::GetResultPropertyName() const
```

[Разбор связанной реализации](symbols-0903.md#sym-902952)

Комментарий исходника

```
Returns the name of the compiled result property set by the compiled event, if compilation succeeded
```

<a id="sym-902966"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CanSkipCompilation

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 44 · prototype

```
bool UE::SceneState::Editor::FTransitionGraphCompiler::CanSkipCompilation(bool & OutResult) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902953)

Комментарий исходника

```
Evaluates whether the transition graph can be skipped entirely if it always returns true or false
@param OutResult the result that the transition will always evaluate to. Only correctly set if this function returns true
@return true if the transition always evaluates to a fixed value
```

<a id="sym-902967"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CloneTransitionGraph

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 47 · prototype

```
void UE::SceneState::Editor::FTransitionGraphCompiler::CloneTransitionGraph()
```

[Разбор связанной реализации](symbols-0903.md#sym-902954)

Комментарий исходника

```
Copies the transition graph and moves the cloned nodes to the consolidated graph
```

<a id="sym-902968"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverResultNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 50 · prototype

```
void UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverResultNode()
```

[Разбор связанной реализации](symbols-0903.md#sym-902955)

Комментарий исходника

```
Finds the result node from the cloned graph (prior to the nodes moving to the consolidated graph)
```

<a id="sym-902969"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverParametersNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 53 · prototype

```
void UE::SceneState::Editor::FTransitionGraphCompiler::DiscoverParametersNodes()
```

[Разбор связанной реализации](symbols-0903.md#sym-902956)

Комментарий исходника

```
Finds all the parameters nodes from the cloned graph (prior to the nodes moving to the consolidated graph)
```

<a id="sym-902970"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionResultProperty

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 56 · prototype

```
bool UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionResultProperty()
```

[Разбор связанной реализации](symbols-0903.md#sym-902957)

Комментарий исходника

```
Creates the transition result property to set for the custom event
```

<a id="sym-902971"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionEvaluationEvent

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 59 · prototype

```
void UE::SceneState::Editor::FTransitionGraphCompiler::CreateTransitionEvaluationEvent()
```

[Разбор связанной реализации](symbols-0903.md#sym-902958)

Комментарий исходника

```
Creates and chains the nodes for evaluation (custom event, set result variable value , etc)
```

<a id="sym-902972"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::CreateCustomEventNode

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 62 · prototype

```
UK2Node_CustomEvent * UE::SceneState::Editor::FTransitionGraphCompiler::CreateCustomEventNode()
```

[Разбор связанной реализации](symbols-0903.md#sym-902960)

Комментарий исходника

```
Creates the custom event node of the Evaluation Event
```

<a id="sym-902973"></a>

## UE::SceneState::Editor::FTransitionGraphCompiler::LinkParametersNodes

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/Compiler/SceneStateTransitionGraphCompiler.h, строка 65 · prototype

```
void UE::SceneState::Editor::FTransitionGraphCompiler::LinkParametersNodes(UK2Node_CustomEvent * InCustomEvent)
```

[Разбор связанной реализации](symbols-0903.md#sym-902961)

Комментарий исходника

```
Links all the found parameter nodes to the pins (i.e. params) of the custom event
```

<a id="sym-902974"></a>

## UE::SceneState::Editor::SDebugControls::Construct

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 25 · function

```
void UE::SceneState::Editor::SDebugControls::Construct(const FArguments & InArgs,const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor)
```

AST · строки 25–53

```
27 Записывает в BlueprintEditorWeak значение InBlueprintEditor
29 Записывает в OnBlueprintDebugObjectChangedHandle значение Graph::OnBlueprintDebugObjectChanged.AddSP(this, &SDebugControls::OnBlueprintDebugObjectChanged)
31 Записывает в DebugControlsTool значение MakeShared<FDebugControlsTool>(InBlueprintEditor)
32 Вызывает DebugControlsTool->Initialize()
34 Записывает в DebugControlsDetailsView значение CreateDebugControlsDetailsView(InBlueprintEditor)
35 Вызывает DebugControlsDetailsView->SetObject(DebugControlsTool->GetDebugControlsObject())
37 Записывает в DebuggedObjectDetailsView значение CreateDebuggedObjectDetailsView(InBlueprintEditor)
39 Записывает в ContentWidget значение CreateContentWidget()
40 Записывает в PlaceholderWidget значение CreatePlaceholderWidget()
42 Операция — ChildSlot [ SAssignNew(WidgetContainer, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) .Padding(0) [ PlaceholderWidget.ToSharedRef() ] ]
52 Вызывает Refresh()
```

<a id="sym-902975"></a>

## UE::SceneState::Editor::SDebugControls::~SDebugControls

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 55 · function

```
UE::SceneState::Editor::SDebugControls::~SDebugControls()
```

AST · строки 55–59

```
57 Вызывает Graph::OnBlueprintDebugObjectChanged.Remove(OnBlueprintDebugObjectChangedHandle)
58 Вызывает OnBlueprintDebugObjectChangedHandle.Reset()
```

<a id="sym-902976"></a>

## UE::SceneState::Editor::SDebugControls::Refresh

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 61 · function

```
void UE::SceneState::Editor::SDebugControls::Refresh()
```

AST · строки 61–65

```
63 Объявляет — USceneStateObject* const DebuggedObject = DebugControlsTool->GetDebuggedObject();
64 Вызывает DebuggedObjectDetailsView->SetObject(DebuggedObject)
```

<a id="sym-902977"></a>

## UE::SceneState::Editor::SDebugControls::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 67 · function

```
void UE::SceneState::Editor::SDebugControls::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 67–80

```
69 Вызывает SCompoundWidget::Tick(InAllottedGeometry, InCurrentTime, InDeltaTime)
70 Вызывает DebugControlsTool->Tick(InDeltaTime)
72 Если (DebugControlsTool->IsAvailable())
74   Вызывает WidgetContainer->SetContent(ContentWidget.ToSharedRef())
76 Иначе
78   Вызывает WidgetContainer->SetContent(PlaceholderWidget.ToSharedRef())
```

<a id="sym-902978"></a>

## UE::SceneState::Editor::SDebugControls::CreateContentWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 82 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SDebugControls::CreateContentWidget()
```

AST · строки 82–101

```
84 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ CreateDebugControlsToolbar(DebugControlsTool->GetCommandList()) ] + SVerticalBox::Slot() .AutoHeight() [ DebugControlsDetailsView.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.f) .Padding(0, 5, 0, 0) [ DebuggedObjectDetailsView.ToSharedRef() ]
```

<a id="sym-902979"></a>

## UE::SceneState::Editor::SDebugControls::CreatePlaceholderWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 103 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::SDebugControls::CreatePlaceholderWidget()
```

AST · строки 103–114

```
105 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Top) .Padding(2, 24, 2, 2) [ SNew(STextBlock) .Text(LOCTEXT("PlaceholderTitle", "Select an actively playing debug object")) .Font(IDetailLayoutBuilder::GetDetailFontItalic()) ]
```

<a id="sym-902980"></a>

## UE::SceneState::Editor::SDebugControls::CreateDebugControlsDetailsView

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 116 · function

```
TSharedRef<IDetailsView> UE::SceneState::Editor::SDebugControls::CreateDebugControlsDetailsView(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor) const
```

AST · строки 116–135

```
118 Объявляет — FDetailsViewArgs DetailsViewArgs;
119 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
120 Записывает в DetailsViewArgs.HostCommandList значение InBlueprintEditor->GetToolkitCommands()
121 Записывает в DetailsViewArgs.HostTabManager значение InBlueprintEditor->GetTabManager()
122 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
123 Записывает в DetailsViewArgs.bAllowSearch значение false
124 Записывает в DetailsViewArgs.bShowOptions значение false
125 Записывает в DetailsViewArgs.bShowSectionSelector значение false
127 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
129 Объявляет — TSharedRef<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
131 Вызывает DetailsView->RegisterInstancedCustomPropertyLayout(USceneStateDebugControlsObject::StaticClass() , FOnGetDetailCustomizationInstance::CreateStatic(&FDebugControlsObjectDetails::MakeInstance))
134 Возвращает DetailsView
```

<a id="sym-902981"></a>

## UE::SceneState::Editor::SDebugControls::CreateDebuggedObjectDetailsView

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 137 · function

```
TSharedRef<IDetailsView> UE::SceneState::Editor::SDebugControls::CreateDebuggedObjectDetailsView(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor) const
```

AST · строки 137–150

```
139 Объявляет — FDetailsViewArgs DetailsViewArgs;
140 Записывает в DetailsViewArgs.DefaultsOnlyVisibility значение EEditDefaultsOnlyNodeVisibility::Hide
141 Записывает в DetailsViewArgs.HostCommandList значение InBlueprintEditor->GetToolkitCommands()
142 Записывает в DetailsViewArgs.HostTabManager значение InBlueprintEditor->GetTabManager()
143 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
144 Записывает в DetailsViewArgs.bAllowSearch значение true
145 Записывает в DetailsViewArgs.bShowOptions значение true
146 Записывает в DetailsViewArgs.bShowSectionSelector значение true
148 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
149 Возвращает PropertyEditorModule.CreateDetailView(DetailsViewArgs)
```

<a id="sym-902982"></a>

## UE::SceneState::Editor::SDebugControls::OnBlueprintDebugObjectChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.cpp, строка 152 · function

```
void UE::SceneState::Editor::SDebugControls::OnBlueprintDebugObjectChanged(const Graph::FBlueprintDebugObjectChange & InChange)
```

AST · строки 152–159

```
154 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> BlueprintEditor = BlueprintEditorWeak.Pin();
155 Если (BlueprintEditor.IsValid() && BlueprintEditor->GetBlueprintObj() == InChange.Blueprint)
157   Вызывает Refresh()
```

<a id="sym-902983"></a>

## UE::SceneState::Editor::SDebugControls::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 35 · function

```
UE::SceneState::Editor::SDebugControls::SLATE_BEGIN_ARGS(SDebugControls)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-902984"></a>

## UE::SceneState::Editor::SDebugControls::SLATE_END_ARGS

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 36 · prototype

```
UE::SceneState::Editor::SDebugControls::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-902985"></a>

## UE::SceneState::Editor::SDebugControls::Refresh

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 43 · prototype

```
void UE::SceneState::Editor::SDebugControls::Refresh()
```

[Разбор связанной реализации](symbols-0903.md#sym-902976)

Комментарий исходника

```
Updates to the latest blueprint's object being debugged
```

<a id="sym-902986"></a>

## UE::SceneState::Editor::SDebugControls::Tick

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 46 · prototype

```
void UE::SceneState::Editor::SDebugControls::Tick(const FGeometry & InAllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0903.md#sym-902977)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-902987"></a>

## UE::SceneState::Editor::SDebugControls::CreateContentWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 51 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SDebugControls::CreateContentWidget()
```

[Разбор связанной реализации](symbols-0903.md#sym-902978)

Комментарий исходника

```
Creates the widget to display when the tool is available
```

<a id="sym-902988"></a>

## UE::SceneState::Editor::SDebugControls::CreatePlaceholderWidget

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 54 · prototype

```
TSharedRef<SWidget> UE::SceneState::Editor::SDebugControls::CreatePlaceholderWidget()
```

[Разбор связанной реализации](symbols-0903.md#sym-902979)

Комментарий исходника

```
Creates the widget to display when the tool is not available
```

<a id="sym-902989"></a>

## UE::SceneState::Editor::SDebugControls::CreateDebugControlsDetailsView

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 57 · prototype

```
TSharedRef<IDetailsView> UE::SceneState::Editor::SDebugControls::CreateDebugControlsDetailsView(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902980)

Комментарий исходника

```
Creates a new details view for debug controls
```

<a id="sym-902990"></a>

## UE::SceneState::Editor::SDebugControls::CreateDebuggedObjectDetailsView

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 60 · prototype

```
TSharedRef<IDetailsView> UE::SceneState::Editor::SDebugControls::CreateDebuggedObjectDetailsView(const TSharedRef<FSceneStateBlueprintEditor> & InBlueprintEditor) const
```

[Разбор связанной реализации](symbols-0903.md#sym-902981)

Комментарий исходника

```
Creates a new details view for debugged object
```

<a id="sym-902991"></a>

## UE::SceneState::Editor::SDebugControls::OnBlueprintDebugObjectChanged

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SSceneStateDebugControls.h, строка 63 · prototype

```
void UE::SceneState::Editor::SDebugControls::OnBlueprintDebugObjectChanged(const Graph::FBlueprintDebugObjectChange & InChange)
```

[Разбор связанной реализации](symbols-0903.md#sym-902982)

Комментарий исходника

```
Called when the blueprint debug object has changed
```

<a id="sym-902992"></a>

## UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsObjectDetails.cpp, строка 20 · function

```
void UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 20–24

```
22 Записывает в DebugControls значение InDetailBuilder.GetObjectsOfTypeBeingCustomized<USceneStateDebugControlsObject>()
23 Вызывает CustomizeEventDetails(InDetailBuilder)
```

<a id="sym-902993"></a>

## UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeEventDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsObjectDetails.cpp, строка 26 · function

```
void UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeEventDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 26–66

```
28 Объявляет — TSharedRef<IPropertyHandle> EventsHandle = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USceneStateDebugControlsObject, Events));
29 Вызывает EventsHandle->MarkHiddenByCustomization()
31 Объявляет — IDetailCategoryBuilder& EventsCategory = InDetailBuilder.EditCategory(TEXT("Events"));
33 Объявляет — TSharedRef<SWidget> HeaderContentWidget = SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(EventsCategory.GetDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ EventsHandle->CreateDefaultPropertyButtonWidgets() ];
50 Вызывает EventsCategory.HeaderContent(HeaderContentWidget, /*bWholeRowContent*/true)
52 Объявляет — TSharedRef<FDetailArrayBuilder> EventsArrayBuilder = MakeShared<FDetailArrayBuilder>(EventsHandle , /*GenerateHeader*/false , /*DisplayResetToDefault*/false , /*bDisplayElementNum*/false);
57 Объявляет — TWeakPtr<IPropertyUtilities> PropertyUtilitiesWeak = InDetailBuilder.GetPropertyUtilities();
59 Вызывает EventsArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda( [PropertyUtilitiesWeak](TSharedRef<IPropertyHandle> InPropertyHandle, int32 InArrayIndex, IDetailChildrenBuilder& InChildrenBuilder) { InChildrenBuilder.AddProperty(InPropertyHandle); }))
65 Вызывает EventsCategory.AddCustomBuilder(EventsArrayBuilder)
```

<a id="sym-902994"></a>

## UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeEventDetails::__anon402c63f70102

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsObjectDetails.cpp, строка 61 · function

```
UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeEventDetails::__anon402c63f70102(TSharedRef<IPropertyHandle> InPropertyHandle, int32 InArrayIndex, IDetailChildrenBuilder& InChildrenBuilder)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [PropertyUtilitiesWeak]
62 Вызывает InChildrenBuilder.AddProperty(InPropertyHandle)
```

<a id="sym-902995"></a>

## UE::SceneState::Editor::FDebugControlsObjectDetails::MakeInstance

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsObjectDetails.h, строка 22 · function

```
TSharedRef<IDetailCustomization> UE::SceneState::Editor::FDebugControlsObjectDetails::MakeInstance()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FDebugControlsObjectDetails>()
```

<a id="sym-902996"></a>

## UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsObjectDetails.h, строка 28 · prototype

```
void UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0903.md#sym-902992)

Комментарий исходника

```
~ Begin IDetailCustomization
```

<a id="sym-902997"></a>

## UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeEventDetails

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsObjectDetails.h, строка 32 · prototype

```
void UE::SceneState::Editor::FDebugControlsObjectDetails::CustomizeEventDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0903.md#sym-902993)

<a id="sym-902998"></a>

## UE::SceneState::Editor::FDebugControlsTabFactory::FDebugControlsTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTabFactory.cpp, строка 15 · function

```
UE::SceneState::Editor::FDebugControlsTabFactory::FDebugControlsTabFactory(const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

AST · строки 15–23

```
16 Инициализирует — : FTabFactory(TabId, InEditor)
18 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Debug")
19 Записывает в TabLabel значение LOCTEXT("TabLabel", "Debug Controls")
20 Записывает в ViewMenuTooltip значение LOCTEXT("ViewMenuTooltip", "Debug Controls")
21 Записывает в ViewMenuDescription значение LOCTEXT("ViewMenuDescription", "Debug Controls")
22 Записывает в bIsSingleton значение true
```

<a id="sym-902999"></a>

## UE::SceneState::Editor::FDebugControlsTabFactory::CreateTabBody

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTabFactory.cpp, строка 25 · function

```
TSharedRef<SWidget> UE::SceneState::Editor::FDebugControlsTabFactory::CreateTabBody(const FWorkflowTabSpawnInfo & InInfo) const
```

AST · строки 25–33

```
27 Объявляет — TSharedPtr<FSceneStateBlueprintEditor> Editor = GetEditor();
28 Если (!Editor.IsValid())
30   Возвращает SNullWidget::NullWidget
32 Возвращает SNew(SDebugControls, Editor.ToSharedRef())
```

<a id="sym-903000"></a>

## UE::SceneState::Editor::FDebugControlsTabFactory::FDebugControlsTabFactory

Plugins/VirtualProduction/SceneState/Source/SceneStateBlueprintEditor/Private/DebugControls/SceneStateDebugControlsTabFactory.h, строка 15 · prototype

```
UE::SceneState::Editor::FDebugControlsTabFactory::FDebugControlsTabFactory(const TSharedRef<FSceneStateBlueprintEditor> & InEditor)
```

[Разбор связанной реализации](symbols-0903.md#sym-902998)

