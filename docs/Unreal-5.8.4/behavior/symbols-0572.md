# Записи 571001–572000

[По модулям](README.md) · [Предыдущий том](symbols-0571.md) · [Следующий том](symbols-0573.md)

<a id="sym-571001"></a>

## FPCGGraphExecutionInspection::WasNodeExecuted

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 167 · function

```
bool FPCGGraphExecutionInspection::WasNodeExecuted(const UPCGNode * InNode,const FPCGStack & Stack) const
```

AST · строки 167–175

```
169 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksInWhichNodeExecutedLock);
170 Объявляет — const TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>* FoundNotifications = NodeToStacksInWhichNodeExecuted.Find(InNode);
173 Объявляет — FPCGGraphExecutionInspection::FNodeExecutedNotificationData NotificationStub(Stack, PCGUtils::FCallTime());
174 Возвращает FoundNotifications && FoundNotifications->Contains(NotificationStub)
```

<a id="sym-571002"></a>

## FPCGGraphExecutionInspection::StoreInspectionData

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 179 · function

```
void FPCGGraphExecutionInspection::StoreInspectionData(const FPCGStack * InStack,const UPCGNode * InNode,const PCGUtils::FCallTime * InTimer,const FPCGDataCollection & InInputData,const FPCGDataCollection & InOutputData,bool bUsedCache)
```

AST с фрагментами · строки 179–284

```
181 Если (!InNode || !ensure(InStack))
183   Завершает вызов без значения
187 Ветка препроцессора — #if !WITH_EDITOR
188   Если (PCGProfilingLog::IsEnabled())
191     Вызывает NotifyNodeExecuted(InNode, InStack, InTimer, bUsedCache)
194   Ветка препроцессора — #if WITH_EDITOR
195     Если (!InOutputData.TaggedData.IsEmpty())
197       Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksThatProducedDataLock);
199       Вызывает NodeToStacksThatProducedData.FindOrAdd(InNode).Add(*InStack)
201     Иначе
203       Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksThatProducedDataLock);
205       Если (TSet<FPCGStack>* Stacks = NodeToStacksThatProducedData.Find(InNode))
207         Вызывает Stacks->Remove(*InStack)
212     Если (IsInspecting() || (InNode->GetSettingsInterface() && (InNode->GetSettingsInterface()->IsTemporaryManualEditingEnabled() || InNode->GetSettingsInterface()->IsMarkedForManualEditing())))
214       Вызывает InInputData.MarkUsage(EPCGDataUsage::ComponentInspectionData)
215       Вызывает InOutputData.MarkUsage(EPCGDataUsage::ComponentInspectionData)
217       Объявляет — auto StorePinInspectionDataFromNode = [](const FPCGStack* InStack, const TArray<TObjectPtr<UPCGPin>>& InPins, const FPCGDataCollection& InData, TMap<FPCGStack, TSharedPtr<FPCGDataCollection>>& InOutInspectionCache) { for (const UPCGPin* Pin : InPins) { FPCGStack Stack = *InStack; // Append the Node and Pin to the current Stack to uniquely identify each DataCollection TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFramesMutable(); StackFrames.Emplace(Pin); FPCGDataCollection PinDataCollection; InData.GetInputsAndCrcsByPin(Pin->Properties.Label, PinDataCollection.TaggedData, PinDataCollection.DataCrcs); // Implementation note: since static subgraphs actually are visited twice and the second time the input doesn't match the input pins, we don't clear the data. if (!PinDataCollection.TaggedData.IsEmpty()) { if (TSharedPtr<FPCGDataCollection>* CollectionInCache = InOutInspectionCache.Find(Stack)) { *(*CollectionInCache) += PinDataCollection; } else { InOutInspectionCache.Add(Stack, MakeShared<FPCGDataCollection>(MoveTemp(PinDataCollection))); } } } };
245       Объявляет — auto StorePinInspectionData = [InStack, InNode, &StorePinInspectionDataFromNode](const TArray<TObjectPtr<UPCGPin>>& InPins, const FPCGDataCollection& InData, TMap<FPCGStack, TSharedPtr<FPCGDataCollection>>& InOutInspectionCache) { FPCGStack Stack = *InStack; // Append the Node (here) and Pin (in call) to the current Stack to uniquely identify each DataCollection TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFramesMutable(); StackFrames.Reserve(StackFrames.Num() + 2); StackFrames.Emplace(InNode); StorePinInspectionDataFromNode(&Stack, InPins, InData, InOutInspectionCache); };
260       Объявляет — FGCScopeGuard GCGuard;
261       Объявляет — PCG::TUniqueScopeLock WriteLock(InspectionCacheLock);
265       Если (InNode->GetSettings()->IsA<UPCGGraphInputOutputSettings>() && InStack->GetStackFrames().Num() > 2)
270         Объявляет — FPCGStack StackToSubgraphNode = *InStack;
271         Объявляет — TArray<FPCGStackFrame>& StackFrames = StackToSubgraphNode.GetStackFramesMutable();
272         Вызывает StackFrames.Pop()
274         Если (const UPCGSubgraphNode* Node = StackFrames.Last().GetObject_NoGuard<UPCGSubgraphNode>())
276           Вызывает StorePinInspectionDataFromNode(&StackToSubgraphNode, Node->GetInputPins(), InInputData, InspectionCache)
280       Вызывает StorePinInspectionData(InNode->GetInputPins(), InInputData, InspectionCache)
281       Вызывает StorePinInspectionData(InNode->GetOutputPins(), InOutputData, InspectionCache)
```

<a id="sym-571003"></a>

## FPCGGraphExecutionInspection::StoreInspectionData::__anon8158b41f0102

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 218 · function

```
FPCGGraphExecutionInspection::StoreInspectionData::__anon8158b41f0102(const FPCGStack* InStack, const TArray<TObjectPtr<UPCGPin>>& InPins, const FPCGDataCollection& InData, TMap<FPCGStack, TSharedPtr<FPCGDataCollection>>& InOutInspectionCache)
```

Лямбда AST · строки 218–243

```
217 Захват лямбды — []
219 Перебор — for (const UPCGPin* Pin : InPins)
221   Объявляет — FPCGStack Stack = *InStack;
224   Объявляет — TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFramesMutable();
225   Вызывает StackFrames.Emplace(Pin)
227   Объявляет — FPCGDataCollection PinDataCollection;
228   Вызывает InData.GetInputsAndCrcsByPin(Pin->Properties.Label, PinDataCollection.TaggedData, PinDataCollection.DataCrcs)
231   Если (!PinDataCollection.TaggedData.IsEmpty())
233     Если (TSharedPtr<FPCGDataCollection>* CollectionInCache = InOutInspectionCache.Find(Stack))
235       Обновляет *(*CollectionInCache) операцией += с PinDataCollection
237     Иначе
239       Вызывает InOutInspectionCache.Add(Stack, MakeShared<FPCGDataCollection>(MoveTemp(PinDataCollection)))
```

<a id="sym-571004"></a>

## FPCGGraphExecutionInspection::StoreInspectionData::__anon8158b41f0202

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 246 · function

```
FPCGGraphExecutionInspection::StoreInspectionData::__anon8158b41f0202(const TArray<TObjectPtr<UPCGPin>>& InPins, const FPCGDataCollection& InData, TMap<FPCGStack, TSharedPtr<FPCGDataCollection>>& InOutInspectionCache)
```

Лямбда AST · строки 246–255

```
245 Захват лямбды — [InStack, InNode, &StorePinInspectionDataFromNode]
247 Объявляет — FPCGStack Stack = *InStack;
250 Объявляет — TArray<FPCGStackFrame>& StackFrames = Stack.GetStackFramesMutable();
251 Вызывает StackFrames.Reserve(StackFrames.Num() + 2)
252 Вызывает StackFrames.Emplace(InNode)
254 Вызывает StorePinInspectionDataFromNode(&Stack, InPins, InData, InOutInspectionCache)
```

<a id="sym-571005"></a>

## FPCGGraphExecutionInspection::InspectData

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 288 · function

```
bool FPCGGraphExecutionInspection::InspectData(const FPCGStack & InStack,TFunctionRef<void (const FPCGDataCollection &)> InspectFunc) const
```

AST · строки 288–301

```
290 Объявляет — PCG::TSharedScopeLock ReadLock(InspectionCacheLock);
291 Если (const TSharedPtr<FPCGDataCollection>* DataPtr = InspectionCache.Find(InStack))
293   Если (const FPCGDataCollection* Data = DataPtr->Get())
295     Вызывает InspectFunc(*Data)
296     Возвращает true
300 Возвращает false
```

<a id="sym-571006"></a>

## FPCGGraphExecutionInspection::GetInspectionDataPtr

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 303 · function

```
TSharedPtr<FPCGInspectionData> FPCGGraphExecutionInspection::GetInspectionDataPtr(const FPCGStack & InStack) const
```

AST · строки 303–316

```
305 Объявляет — TSharedPtr<FPCGInspectionData> InspectionDataPtr;
307 Объявляет — PCG::TSharedScopeLock ReadLock(InspectionCacheLock);
308 Если (const TSharedPtr<FPCGDataCollection>* DataPtr = InspectionCache.Find(InStack); DataPtr && DataPtr->IsValid())
311   Записывает в InspectionDataPtr значение MakeShared<FPCGInspectionData>()
312   Записывает в InspectionDataPtr->Data значение *DataPtr
315 Возвращает InspectionDataPtr
```

<a id="sym-571007"></a>

## FPCGGraphExecutionInspection::ClearInspectionData

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 318 · function

```
void FPCGGraphExecutionInspection::ClearInspectionData(bool bClearPerNodeExecutionData)
```

AST · строки 318–361

```
321 Объявляет — PCG::TUniqueScopeLock WriteLock(InspectionCacheLock);
323 Перебор — for (TPair<FPCGStack, TSharedPtr<FPCGDataCollection>>& Entry : InspectionCache)
325   Вызывает Entry.Value->ClearUsage(EPCGDataUsage::ComponentInspectionData)
328 Вызывает InspectionCache.Reset()
331 Если (bClearPerNodeExecutionData)
334   Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksThatProducedDataLock);
335   Вызывает NodeToStacksThatProducedData.Reset()
338   Вызывает ClearExecutedNodeData()
341   Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStackToInactivePinMaskLock);
342   Вызывает NodeToStackToInactivePinMask.Reset()
346   Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksTriggeringGPUTransfersLock);
347   Вызывает NodeToStacksTriggeringGPUUploads.Reset()
348   Вызывает NodeToStacksTriggeringGPUReadbacks.Reset()
352   Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksWithOverridesAppliedLock);
353   Вызывает NodeToStacksWithOverridesApplied.Reset()
357   Объявляет — PCG::TUniqueScopeLock WriteLock(ResolvedDeltasLock);
358   Вызывает ResolvedDeltas.Reset()
```

<a id="sym-571008"></a>

## FPCGGraphExecutionInspection::HasNodeProducedData

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 363 · function

```
bool FPCGGraphExecutionInspection::HasNodeProducedData(const UPCGNode * InNode,const FPCGStack & Stack) const
```

AST · строки 363–370

```
365 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksThatProducedDataLock);
367 Объявляет — const TSet<FPCGStack>* StacksThatProducedData = NodeToStacksThatProducedData.Find(InNode);
369 Возвращает StacksThatProducedData && StacksThatProducedData->Contains(Stack)
```

<a id="sym-571009"></a>

## FPCGGraphExecutionInspection::NotifyGPUToCPUReadback

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 372 · function

```
void FPCGGraphExecutionInspection::NotifyGPUToCPUReadback(const UPCGNode * InNode,const FPCGStack * InStack) const
```

AST · строки 372–381

```
374 Если (!ensure(InNode) || !ensure(InStack))
376   Завершает вызов без значения
379 Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksTriggeringGPUTransfersLock);
380 Вызывает NodeToStacksTriggeringGPUReadbacks.FindOrAdd(InNode).Add(*InStack)
```

<a id="sym-571010"></a>

## FPCGGraphExecutionInspection::NotifyCPUToGPUUpload

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 383 · function

```
void FPCGGraphExecutionInspection::NotifyCPUToGPUUpload(const UPCGNode * InNode,const FPCGStack * InStack) const
```

AST · строки 383–392

```
385 Если (!ensure(InNode) || !ensure(InStack))
387   Завершает вызов без значения
390 Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksTriggeringGPUTransfersLock);
391 Вызывает NodeToStacksTriggeringGPUUploads.FindOrAdd(InNode).Add(*InStack)
```

<a id="sym-571011"></a>

## FPCGGraphExecutionInspection::DidNodeTriggerGPUToCPUReadback

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 394 · function

```
bool FPCGGraphExecutionInspection::DidNodeTriggerGPUToCPUReadback(const UPCGNode * InNode,const FPCGStack & Stack) const
```

AST · строки 394–399

```
396 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksTriggeringGPUTransfersLock);
397 Объявляет — const TSet<FPCGStack>* FoundStacks = NodeToStacksTriggeringGPUReadbacks.Find(InNode);
398 Возвращает FoundStacks && FoundStacks->Contains(Stack)
```

<a id="sym-571012"></a>

## FPCGGraphExecutionInspection::DidNodeTriggerCPUToGPUUpload

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 401 · function

```
bool FPCGGraphExecutionInspection::DidNodeTriggerCPUToGPUUpload(const UPCGNode * InNode,const FPCGStack & Stack) const
```

AST · строки 401–406

```
403 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksTriggeringGPUTransfersLock);
404 Объявляет — const TSet<FPCGStack>* FoundStacks = NodeToStacksTriggeringGPUUploads.Find(InNode);
405 Возвращает FoundStacks && FoundStacks->Contains(Stack)
```

<a id="sym-571013"></a>

## FPCGGraphExecutionInspection::NotifyDataOverridesApplied

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 408 · function

```
void FPCGGraphExecutionInspection::NotifyDataOverridesApplied(const UPCGNode * InNode,const FPCGStack * InStack) const
```

AST · строки 408–417

```
410 Если (!ensure(InNode) || !ensure(InStack))
412   Завершает вызов без значения
415 Объявляет — PCG::TUniqueScopeLock WriteLock(NodeToStacksWithOverridesAppliedLock);
416 Вызывает NodeToStacksWithOverridesApplied.FindOrAdd(InNode).Add(*InStack)
```

<a id="sym-571014"></a>

## FPCGGraphExecutionInspection::NodeAppliedDataOverrides

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 419 · function

```
bool FPCGGraphExecutionInspection::NodeAppliedDataOverrides(const UPCGNode * InNode,const FPCGStack & Stack) const
```

AST · строки 419–424

```
421 Объявляет — PCG::TSharedScopeLock ReadLock(NodeToStacksWithOverridesAppliedLock);
422 Объявляет — const TSet<FPCGStack>* FoundStacks = NodeToStacksWithOverridesApplied.Find(InNode);
423 Возвращает FoundStacks && FoundStacks->Contains(Stack)
```

<a id="sym-571015"></a>

## FPCGGraphExecutionInspection::NotifyDeltasResolved

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 426 · function

```
void FPCGGraphExecutionInspection::NotifyDeltasResolved(const FPCGSourceDataStorageKey & InStorageKey,TArray<FPCGDeltaKey> && InResolvedDeltas) const
```

AST · строки 426–430

```
428 Объявляет — PCG::TUniqueScopeLock WriteLock(ResolvedDeltasLock);
429 Вызывает ResolvedDeltas.Add(InStorageKey, MoveTemp(InResolvedDeltas))
```

<a id="sym-571016"></a>

## FPCGGraphExecutionInspection::IsDeltaResolved

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 432 · function

```
bool FPCGGraphExecutionInspection::IsDeltaResolved(const FPCGSourceDataStorageKey & InStorageKey,const FPCGDeltaKey & InDeltaKey) const
```

AST · строки 432–437

```
434 Объявляет — PCG::TSharedScopeLock ReadLock(ResolvedDeltasLock);
435 Объявляет — const TArray<FPCGDeltaKey>* Resolved = ResolvedDeltas.Find(InStorageKey);
436 Возвращает Resolved && Resolved->Contains(InDeltaKey)
```

<a id="sym-571017"></a>

## FPCGGraphExecutionInspection::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionInspection.cpp, строка 439 · function

```
void FPCGGraphExecutionInspection::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 439–446

```
441 Объявляет — PCG::TSharedScopeLock ReadLock(InspectionCacheLock);
442 Перебор — for (auto& Pair : InspectionCache)
444   Вызывает Pair.Value->AddReferences(Collector)
```

<a id="sym-571018"></a>

## IPCGGraphExecutionSourceProvider::BroadcastExecutionSourcesChanged

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionRegistry.cpp, строка 8 · function

```
void IPCGGraphExecutionSourceProvider::BroadcastExecutionSourcesChanged()
```

AST · строки 8–14

```
10 Если (FPCGModule* PCGModule = FPCGModule::GetPCGModule())
12   Вызывает PCGModule->GetGraphExecutionRegistry().BroadcastGraphExecutionSourcesChanged()
```

<a id="sym-571019"></a>

## FPCGGraphExecutionRegistry::GatherExecutionSources

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionRegistry.cpp, строка 16 · function

```
TArray<FPCGGraphExecutionSourceDescriptor> FPCGGraphExecutionRegistry::GatherExecutionSources() const
```

AST · строки 16–25

```
18 Объявляет — TArray<FPCGGraphExecutionSourceDescriptor> ExecutionSources;
19 Перебор — for (TSharedRef<IPCGGraphExecutionSourceProvider> Provider : RegisteredExecutionSourceProviders)
21   Вызывает ExecutionSources.Append(Provider->GatherExecutionSources())
24 Возвращает ExecutionSources
```

<a id="sym-571020"></a>

## FPCGGraphExecutionRegistry::Shutdown

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionRegistry.cpp, строка 27 · function

```
void FPCGGraphExecutionRegistry::Shutdown()
```

Передаёт управление RegisteredExecutionSourceProviders.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает RegisteredExecutionSourceProviders.Empty()
```

<a id="sym-571021"></a>

## FPCGGraphExecutionRegistry::RegisterExecutionSourceProvider

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionRegistry.cpp, строка 32 · function

```
FPCGGraphExecutionSourceProviderHandle FPCGGraphExecutionRegistry::RegisterExecutionSourceProvider(TSharedRef<IPCGGraphExecutionSourceProvider> Provider)
```

AST · строки 32–39

```
34 Вызывает check(Provider->Handle == INDEX_NONE)
35 Объявляет — const FPCGGraphExecutionSourceProviderHandle ProviderHandle = NextHandle++;
36 Записывает в Provider->Handle значение ProviderHandle
37 Вызывает RegisteredExecutionSourceProviders.Add(MoveTemp(Provider))
38 Возвращает ProviderHandle
```

<a id="sym-571022"></a>

## FPCGGraphExecutionRegistry::UnregisterExecutionSourceProvider

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionRegistry.cpp, строка 41 · function

```
void FPCGGraphExecutionRegistry::UnregisterExecutionSourceProvider(FPCGGraphExecutionSourceProviderHandle Handle)
```

AST · строки 41–49

```
43 Объявляет — const int32 ProviderIndex = RegisteredExecutionSourceProviders.IndexOfByPredicate([Handle](const TSharedRef<IPCGGraphExecutionSourceProvider>& Provider) { return Provider->Handle == Handle; });
44 Если (ProviderIndex != INDEX_NONE)
46   Записывает в RegisteredExecutionSourceProviders[ProviderIndex]->Handle значение INDEX_NONE
47   Вызывает RegisteredExecutionSourceProviders.RemoveAtSwap(ProviderIndex)
```

<a id="sym-571023"></a>

## FPCGGraphExecutionRegistry::UnregisterExecutionSourceProvider::__anona511671c0102

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionRegistry.cpp, строка 43 · function

```
FPCGGraphExecutionRegistry::UnregisterExecutionSourceProvider::__anona511671c0102(const TSharedRef<IPCGGraphExecutionSourceProvider>& Provider)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [Handle]
43 Возвращает Provider->Handle == Handle
```

<a id="sym-571024"></a>

## IPCGGraphExecutionState::AddToManagedResources

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 19 · function

```
void IPCGGraphExecutionState::AddToManagedResources(UPCGManagedResource * InResource)
```

AST · строки 19–23

```
21 Вызывает ensure(false)
22 Вызывает UE_LOGF(LogPCG, Error, "Use FPCGManagedResourceContainerHelper with GetManagedResourceContainer instead.")
```

<a id="sym-571025"></a>

## IPCGGraphExecutionState::GetSubsystem

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 25 · function

```
IPCGBaseSubsystem * IPCGGraphExecutionState::GetSubsystem() const
```

AST · строки 25–39

```
27 Объявляет — IPCGBaseSubsystem* Subsystem = nullptr;
29 Если (UWorld* World = GetWorld())
31   Записывает в Subsystem значение UPCGSubsystem::GetInstance(World)
33 Иначе
35   Записывает в Subsystem значение UPCGEngineSubsystem::Get()
38 Возвращает Subsystem
```

<a id="sym-571026"></a>

## IPCGGraphExecutionState::GetGridDescriptor

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 41 · function

```
FPCGGridDescriptor IPCGGraphExecutionState::GetGridDescriptor(uint32 InGridSize) const
```

AST · строки 41–47

```
43 Возвращает FPCGGridDescriptor() .SetGridSize(InGridSize) .SetIs2DGrid(Use2DGrid()) .SetIsRuntime(IsManagedByRuntimeGenSystem())
```

<a id="sym-571027"></a>

## IPCGGraphExecutionState::GetGenerationRadii

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 49 · function

```
const FPCGRuntimeGenerationRadii & IPCGGraphExecutionState::GetGenerationRadii() const
```

Границы Ctags · строки 49–53

```
51 Объявляет — static const FPCGRuntimeGenerationRadii DefaultGenerationRadii;
52 Возвращает DefaultGenerationRadii
```

<a id="sym-571028"></a>

## IPCGGraphExecutionState::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 57 · function

```
FPCGDynamicTrackingPriority IPCGGraphExecutionState::GetDynamicTrackingPriority() const
```

AST · строки 57–61

```
59 Вызывает ensureMsgf(false, TEXT("Please implement IPCGGraphExecutionState::GetDynamicTrackingPriority"))
60 Возвращает FPCGDynamicTrackingPriority()
```

<a id="sym-571029"></a>

## IPCGGraphExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 66 · function

```
const PCGUtils::FExtraCapture & IPCGGraphExecutionState::GetExtraCapture() const
```

Границы Ctags · строки 66–71

```
68 Вызывает ensureMsgf(false, TEXT("PCG: GetExtraCapture() must now be overridden outside WITH_EDITOR when !UE_BUILD_SHIPPING as it is required for in-build profiling."))
69 Объявляет — static PCGUtils::FExtraCapture FallbackCaptureObject;
70 Возвращает FallbackCaptureObject
```

<a id="sym-571030"></a>

## IPCGGraphExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 74 · function

```
PCGUtils::FExtraCapture & IPCGGraphExecutionState::GetExtraCapture()
```

Границы Ctags · строки 74–79

```
76 Вызывает ensureMsgf(false, TEXT("PCG: GetExtraCapture() must now be overridden outside WITH_EDITOR when !UE_BUILD_SHIPPING as it is required for in-build profiling."))
77 Объявляет — static PCGUtils::FExtraCapture FallbackCaptureObject;
78 Возвращает FallbackCaptureObject
```

<a id="sym-571031"></a>

## IPCGGraphExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 82 · function

```
const FPCGGraphExecutionInspection & IPCGGraphExecutionState::GetInspection() const
```

Границы Ctags · строки 82–87

```
84 Вызывает ensureMsgf(false, TEXT("PCG: GetInspection() must now be overridden outside WITH_EDITOR when !UE_BUILD_SHIPPING as it is required for in-build profiling."))
85 Объявляет — static FPCGGraphExecutionInspection FallbackInspectionObject;
86 Возвращает FallbackInspectionObject
```

<a id="sym-571032"></a>

## IPCGGraphExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 90 · function

```
FPCGGraphExecutionInspection & IPCGGraphExecutionState::GetInspection()
```

Границы Ctags · строки 90–95

```
92 Вызывает ensureMsgf(false, TEXT("PCG: GetInspection() must now be overridden outside WITH_EDITOR when !UE_BUILD_SHIPPING as it is required for in-build profiling."))
93 Объявляет — static FPCGGraphExecutionInspection FallbackInspectionObject;
94 Возвращает FallbackInspectionObject
```

<a id="sym-571033"></a>

## UPCGGraphExecutionSource::UPCGGraphExecutionSource

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 101 · function

```
UPCGGraphExecutionSource::UPCGGraphExecutionSource(const FObjectInitializer & ObjectInitializer)
```

AST · строки 101–104

```
102 Инициализирует — : Super(ObjectInitializer)
103 Пустое тело функции.
```

<a id="sym-571034"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 108 · function

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(const TSoftObjectPtr<UObject> & InSoftObjectPtr)
```

AST · строки 108–111

```
109 Инициализирует — : SoftObjectPtr(InSoftObjectPtr)
110 Пустое тело функции.
```

<a id="sym-571035"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 113 · function

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(IPCGGraphExecutionSource * InSource)
```

AST · строки 113–116

```
114 Инициализирует — : SoftObjectPtr(Cast<UObject>(InSource))
115 Пустое тело функции.
```

<a id="sym-571036"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 118 · function

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(const IPCGGraphExecutionSource * InSource)
```

AST · строки 118–121

```
119 Инициализирует — : FPCGSoftGraphExecutionSource(const_cast<IPCGGraphExecutionSource*>(InSource))
120 Пустое тело функции.
```

<a id="sym-571037"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 123 · function

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(const FPCGSoftGraphExecutionSource & Other)
```

Выполняет присваивание SoftObjectPtr из Other.SoftObjectPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в SoftObjectPtr значение Other.SoftObjectPtr
```

<a id="sym-571038"></a>

## FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 128 · function

```
FPCGSoftGraphExecutionSource::FPCGSoftGraphExecutionSource(FPCGSoftGraphExecutionSource && Other)
```

AST · строки 128–131

```
130 Записывает в SoftObjectPtr значение std::move(Other.SoftObjectPtr)
```

<a id="sym-571039"></a>

## FPCGSoftGraphExecutionSource::operator =

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 133 · function

```
FPCGSoftGraphExecutionSource & FPCGSoftGraphExecutionSource::operator =(const FPCGSoftGraphExecutionSource & Other)
```

Границы Ctags · строки 133–139

```
135 Вызывает Reset()
137 Записывает в SoftObjectPtr значение Other.SoftObjectPtr
138 Возвращает *this
```

<a id="sym-571040"></a>

## FPCGSoftGraphExecutionSource::operator =

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 141 · function

```
FPCGSoftGraphExecutionSource & FPCGSoftGraphExecutionSource::operator =(FPCGSoftGraphExecutionSource && Other)
```

Границы Ctags · строки 141–147

```
143 Вызывает Reset()
145 Записывает в SoftObjectPtr значение std::move(Other.SoftObjectPtr)
146 Возвращает *this
```

<a id="sym-571041"></a>

## FPCGSoftGraphExecutionSource::operator =

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 149 · function

```
FPCGSoftGraphExecutionSource & FPCGSoftGraphExecutionSource::operator =(const IPCGGraphExecutionSource * InSource)
```

Границы Ctags · строки 149–155

```
151 Вызывает Reset()
153 Записывает в *this значение FPCGSoftGraphExecutionSource(InSource)
154 Возвращает *this
```

<a id="sym-571042"></a>

## FPCGSoftGraphExecutionSource::Get

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 157 · function

```
IPCGGraphExecutionSource * FPCGSoftGraphExecutionSource::Get() const
```

AST · строки 157–181

```
159 Если (!CachedWeakPtr.IsValid())
161   Объявляет — FGCScopeGuard ScopeGuard;
163   Объявляет — UObject* Object = SoftObjectPtr.Get();
164   Если (!Object || !Object->Implements<UPCGGraphExecutionSource>())
166     Возвращает nullptr
169   Объявляет — IPCGGraphExecutionSource* InterfacePtr = CastChecked<IPCGGraphExecutionSource>(Object);
172   Объявляет — PCG::TScopeLock ScopeLock(Lock);
173   Если (!CachedWeakPtr.IsValid())
175     Записывает в CachedWeakPtr значение CastChecked<IPCGGraphExecutionSource>(Object)
180 Возвращает CachedWeakPtr.Get()
```

<a id="sym-571043"></a>

## FPCGSoftGraphExecutionSource::GetObject

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 183 · function

```
UObject * FPCGSoftGraphExecutionSource::GetObject() const
```

Возвращает результат SoftObjectPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает SoftObjectPtr.Get()
```

<a id="sym-571044"></a>

## FPCGSoftGraphExecutionSource::Reset

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 188 · function

```
void FPCGSoftGraphExecutionSource::Reset()
```

AST · строки 188–196

```
190 Записывает в SoftObjectPtr значение nullptr
191 Если (CachedWeakPtr.IsValid())
193   Объявляет — PCG::TScopeLock ScopeLock(Lock);
194   Вызывает CachedWeakPtr.Reset()
```

<a id="sym-571045"></a>

## FPCGSoftGraphExecutionSource::operator ==

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 198 · function

```
bool FPCGSoftGraphExecutionSource::operator ==(const FPCGSoftGraphExecutionSource & Other) const
```

Результат определяет оператор == для левого операнда Other.SoftObjectPtr и правого операнда SoftObjectPtr.

AST · строки 198–201

```
200 Возвращает Other.SoftObjectPtr == SoftObjectPtr
```

<a id="sym-571046"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 203 · function

```
int32 GetTypeHash(const FPCGSoftGraphExecutionSource & This)
```

Возвращает результат GetTypeHash с аргументами This.SoftObjectPtr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает GetTypeHash(This.SoftObjectPtr)
```

<a id="sym-571047"></a>

## PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::FPCGExecutionSourceTransactionAnnotation

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 216 · prototype

```
PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::FPCGExecutionSourceTransactionAnnotation()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-571048"></a>

## PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::FPCGExecutionSourceTransactionAnnotation

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 217 · function

```
PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::FPCGExecutionSourceTransactionAnnotation(const FPCGSourceDataContainer & InSnapshot)
```

AST · строки 217–217

```
217 Инициализирует — : Snapshot(InSnapshot)
217 Пустое тело функции.
```

<a id="sym-571049"></a>

## PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 219 · function

```
void PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Snapshot.AddStructReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает Snapshot.AddStructReferencedObjects(Collector)
```

<a id="sym-571050"></a>

## PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::Serialize

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 224 · function

```
void PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::Serialize(FArchive & Ar)
```

Передаёт управление Snapshot.Serialize с аргументами Ar. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает Snapshot.Serialize(Ar)
```

<a id="sym-571051"></a>

## PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::GetSnapshot

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 229 · function

```
const FPCGSourceDataContainer & PCG::Transaction::FPCGExecutionSourceTransactionAnnotation::GetSnapshot() const
```

Границы Ctags · строки 229–229

```
229 Возвращает Snapshot
```

<a id="sym-571052"></a>

## PCG::Transaction::CreateAnnotation

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 235 · function

```
TSharedPtr<ITransactionObjectAnnotation> PCG::Transaction::CreateAnnotation()
```

AST · строки 235–238

```
237 Возвращает MakeShared<FPCGExecutionSourceTransactionAnnotation>()
```

<a id="sym-571053"></a>

## PCG::Transaction::CreateAnnotation

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 240 · function

```
TSharedPtr<ITransactionObjectAnnotation> PCG::Transaction::CreateAnnotation(const IPCGGraphExecutionSource & Source)
```

AST · строки 240–249

```
242 Объявляет — const FPCGSourceDataContainer* Container = Source.GetExecutionState().GetSourceDataContainer();
243 Если (!Container)
245   Возвращает nullptr
248 Возвращает MakeShared<FPCGExecutionSourceTransactionAnnotation>(*Container)
```

<a id="sym-571054"></a>

## PCG::Transaction::RestoreFromAnnotation

Plugins/PCG/Source/PCG/Private/PCGGraphExecutionStateInterface.cpp, строка 251 · function

```
void PCG::Transaction::RestoreFromAnnotation(IPCGGraphExecutionSource & Source,const TSharedPtr<ITransactionObjectAnnotation> & Annotation)
```

AST · строки 251–263

```
253 Объявляет — const TSharedPtr<FPCGExecutionSourceTransactionAnnotation> PCGAnnotation = StaticCastSharedPtr<FPCGExecutionSourceTransactionAnnotation>(Annotation);
254 Если (!PCGAnnotation)
256   Завершает вызов без значения
259 Если (FPCGSourceDataContainer* Container = Source.GetExecutionState().GetSourceDataContainer())
261   Записывает в *Container значение PCGAnnotation->GetSnapshot()
```

<a id="sym-571055"></a>

## PCGInputOutputPrivate::FLabelAndTooltip::FLabelAndTooltip

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 18 · function

```
PCGInputOutputPrivate::FLabelAndTooltip::FLabelAndTooltip(FName InLabel,FText InTooltip=FText::GetEmpty ())
```

AST · строки 18–21

```
19 Инициализирует — : Label(InLabel), Tooltip(InTooltip)
20 Пустое тело функции.
```

<a id="sym-571056"></a>

## PCGInputOutputPrivate::GetStaticInLabels

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 27 · function

```
TArray<FLabelAndTooltip> & PCGInputOutputPrivate::GetStaticInLabels()
```

Границы Ctags · строки 27–38

```
29 Объявляет — static TArray<FLabelAndTooltip> StaticInLabels = { { PCGPinConstants::DefaultInputLabel, LOCTEXT("InputOutputInPinTooltip", "Default input pin.") } };
37 Возвращает StaticInLabels
```

<a id="sym-571057"></a>

## PCGInputOutputPrivate::GetStaticOutLabels

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 40 · function

```
TArray<FLabelAndTooltip> & PCGInputOutputPrivate::GetStaticOutLabels()
```

Границы Ctags · строки 40–50

```
42 Объявляет — static TArray<FLabelAndTooltip> StaticOutLabels = { { PCGPinConstants::DefaultOutputLabel } };
49 Возвращает StaticOutLabels
```

<a id="sym-571058"></a>

## FPCGInputOutputElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 53 · function

```
bool FPCGInputOutputElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 53–58

```
56 Записывает в Context->OutputData значение Context->InputData
57 Возвращает true
```

<a id="sym-571059"></a>

## FPCGInputOutputElement::SupportsGPUResidentData

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 60 · function

```
bool FPCGInputOutputElement::SupportsGPUResidentData(FPCGContext * InContext) const
```

AST · строки 60–80

```
62 Вызывает check(InContext)
64 Объявляет — const UPCGGraphInputOutputSettings* Settings = InContext->GetOriginalSettings<UPCGGraphInputOutputSettings>();
65 Объявляет — const FPCGStack* Stack = InContext->GetStack();
66 Если (!Settings || !ensure(Stack))
68   Возвращает false
71 Если (Settings->IsInput())
73   Возвращает true
75 Иначе
78   Возвращает !Stack->IsCurrentFrameInRootGraph()
```

<a id="sym-571060"></a>

## UPCGGraphInputOutputSettings::PostLoad

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 82 · function

```
void UPCGGraphInputOutputSettings::PostLoad()
```

AST · строки 82–101

```
84 Вызывает Super::PostLoad()
86 Если (!PinLabels_DEPRECATED.IsEmpty())
88   Перебор — for (const FName& PinLabel : PinLabels_DEPRECATED)
90     Вызывает Pins.Emplace(PinLabel)
93   Вызывает PinLabels_DEPRECATED.Reset()
96 Если (!CustomPins_DEPRECATED.IsEmpty())
98   Вызывает Pins.Append(CustomPins_DEPRECATED)
99   Вызывает CustomPins_DEPRECATED.Empty()
```

<a id="sym-571061"></a>

## UPCGGraphInputOutputSettings::SetInput

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 103 · function

```
void UPCGGraphInputOutputSettings::SetInput(bool bInIsInput)
```

AST · строки 103–123

```
105 Записывает в bIsInput значение bInIsInput
107 Если (!bHasAddedDefaultPin)
109   Записывает в bHasAddedDefaultPin значение true
111   Если (Pins.IsEmpty())
113     Объявляет — const EPCGDataType DefaultPinDataType = bIsInput ? EPCGDataType::Spatial : EPCGDataType::Any;
114     Объявляет — const TArray<PCGInputOutputPrivate::FLabelAndTooltip>& StaticLabels = bIsInput ? PCGInputOutputPrivate::GetStaticInLabels() : PCGInputOutputPrivate::GetStaticOutLabels();
116     Вызывает Algo::Transform(StaticLabels, Pins, [DefaultPinDataType](const PCGInputOutputPrivate::FLabelAndTooltip& InLabelAndTooltip) { FPCGPinProperties Res = FPCGPinProperties(InLabelAndTooltip.Label, DefaultPinDataType, /*bMultiConnections=*/true, /*bMultiData=*/true, InLabelAndTooltip.Tooltip); Res.SetAdvancedPin(); return Res; })
```

<a id="sym-571062"></a>

## UPCGGraphInputOutputSettings::SetInput::__anond5c025cf0102

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 116 · function

```
UPCGGraphInputOutputSettings::SetInput::__anond5c025cf0102(const PCGInputOutputPrivate::FLabelAndTooltip& InLabelAndTooltip)
```

Лямбда AST · строки 116–120

```
116 Захват лямбды — [DefaultPinDataType]
117 Объявляет — FPCGPinProperties Res = FPCGPinProperties(InLabelAndTooltip.Label, DefaultPinDataType, /*bMultiConnections=*/true, /*bMultiData=*/true, InLabelAndTooltip.Tooltip);
118 Вызывает Res.SetAdvancedPin()
119 Возвращает Res
```

<a id="sym-571063"></a>

## UPCGGraphInputOutputSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 126 · function

```
void UPCGGraphInputOutputSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST · строки 126–156

```
128 Если (DataVersion < FPCGCustomVersion::UpdateInputOutputNodesDefaults)
131   Вызывает check(Pins.Num() > 0)
134   Объявляет — TArray<FPCGPinProperties> DeprecatedPropertiesToAdd;
135   Объявляет — TArray<TObjectPtr<UPCGPin>>& PreviousPins = (bIsInput ? OutputPins : InputPins);
137   Перебор — for (UPCGPin* PreviousPin : PreviousPins)
139     Если (!PreviousPin || !PreviousPin->IsConnected())
141       Переходит к следующей итерации — continue;
145     Если (!Pins.FindByPredicate([PreviousPin](const FPCGPinProperties& PinProperty) { return PinProperty.Label == PreviousPin->Properties.Label; }))
147       Вызывает DeprecatedPropertiesToAdd.Add(PreviousPin->Properties)
151   Если (!DeprecatedPropertiesToAdd.IsEmpty())
153     Вызывает Pins.Insert(MoveTemp(DeprecatedPropertiesToAdd), 1)
```

<a id="sym-571064"></a>

## UPCGGraphInputOutputSettings::ApplyDeprecationBeforeUpdatePins::__anond5c025cf0202

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 145 · function

```
UPCGGraphInputOutputSettings::ApplyDeprecationBeforeUpdatePins::__anond5c025cf0202(const FPCGPinProperties& PinProperty)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — [PreviousPin]
145 Возвращает PinProperty.Label == PreviousPin->Properties.Label
```

<a id="sym-571065"></a>

## UPCGGraphInputOutputSettings::DefaultPinProperties

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 159 · function

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::DefaultPinProperties(bool bInvisiblePin) const
```

AST · строки 159–174

```
162 Объявляет — TArray<FPCGPinProperties> PinProperties;
163 Объявляет — const EPCGDataType DefaultPinDataType = bIsInput ? EPCGDataType::Spatial : EPCGDataType::Any;
164 Объявляет — const TArray<PCGInputOutputPrivate::FLabelAndTooltip>& StaticLabels = bIsInput ? PCGInputOutputPrivate::GetStaticInLabels() : PCGInputOutputPrivate::GetStaticOutLabels();
166 Вызывает Algo::Transform(StaticLabels, PinProperties, [bInvisiblePin, DefaultPinDataType](const PCGInputOutputPrivate::FLabelAndTooltip& InLabelAndTooltip) { FPCGPinProperties Res = FPCGPinProperties(InLabelAndTooltip.Label, DefaultPinDataType, /*bMultiConnections=*/true, /*bMultiData=*/true, InLabelAndTooltip.Tooltip); Res.bInvisiblePin = bInvisiblePin; Res.SetAdvancedPin(); return Res; })
173 Возвращает PinProperties
```

<a id="sym-571066"></a>

## UPCGGraphInputOutputSettings::DefaultPinProperties::__anond5c025cf0302

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 166 · function

```
UPCGGraphInputOutputSettings::DefaultPinProperties::__anond5c025cf0302(const PCGInputOutputPrivate::FLabelAndTooltip& InLabelAndTooltip)
```

Лямбда AST · строки 166–171

```
166 Захват лямбды — [bInvisiblePin, DefaultPinDataType]
167 Объявляет — FPCGPinProperties Res = FPCGPinProperties(InLabelAndTooltip.Label, DefaultPinDataType, /*bMultiConnections=*/true, /*bMultiData=*/true, InLabelAndTooltip.Tooltip);
168 Записывает в Res.bInvisiblePin значение bInvisiblePin
169 Вызывает Res.SetAdvancedPin()
170 Возвращает Res
```

<a id="sym-571067"></a>

## UPCGGraphInputOutputSettings::DefaultInputPinProperties

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 176 · function

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::DefaultInputPinProperties() const
```

Возвращает результат DefaultPinProperties с аргументами /*bInvisiblePin=*/bIsInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает DefaultPinProperties(/*bInvisiblePin=*/bIsInput)
```

<a id="sym-571068"></a>

## UPCGGraphInputOutputSettings::DefaultOutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 181 · function

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::DefaultOutputPinProperties() const
```

Возвращает результат DefaultPinProperties с аргументами /*bInvisiblePin=*/!bIsInput. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает DefaultPinProperties(/*bInvisiblePin=*/!bIsInput)
```

<a id="sym-571069"></a>

## UPCGGraphInputOutputSettings::AddPin

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 186 · function

```
const FPCGPinProperties & UPCGGraphInputOutputSettings::AddPin(const FPCGPinProperties & NewPinProperties)
```

Границы Ctags · строки 186–192

```
188 Вызывает Modify()
189 Объявляет — int32 Index = Pins.Add(NewPinProperties);
190 Вызывает FixPinProperties()
191 Возвращает Pins[Index]
```

<a id="sym-571070"></a>

## UPCGGraphInputOutputSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 195 · function

```
void UPCGGraphInputOutputSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 195–217

```
197 Если (PropertyChangedEvent.Property)
200   Объявляет — bool bLabelChanged = PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGGraphInputOutputSettings, Pins);
202   Если (!bLabelChanged)
205     Записывает в bLabelChanged значение PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGGraphInputOutputSettings, Pins) && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, Label)
210   Если (bLabelChanged)
212     Вызывает FixPinProperties()
216 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-571071"></a>

## UPCGGraphInputOutputSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 219 · function

```
EPCGChangeType UPCGGraphInputOutputSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 219–245

```
221 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(PropertyChangedEvent);
223 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
224 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.GetMemberPropertyName();
226 Если (bIsInput)
229   Если (PropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInputOutputSettings, Pins) || (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInputOutputSettings, Pins) && PropertyName == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, PinStatus)))
233     Обновляет ChangeType операцией |= с EPCGChangeType::Structural
238 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UPCGGraphInputOutputSettings, Pins) && PropertyName == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, Label))
241   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
244 Возвращает ChangeType
```

<a id="sym-571072"></a>

## UPCGGraphInputOutputSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 248 · function

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::InputPinProperties() const
```

AST · строки 248–264

```
250 Если (bIsInput)
252   Объявляет — TArray<FPCGPinProperties> InvisiblePins = Pins;
253   Перебор — for (FPCGPinProperties& Pin : InvisiblePins)
255     Записывает в Pin.bInvisiblePin значение true
258   Возвращает InvisiblePins
260 Иначе
262   Возвращает Pins
```

<a id="sym-571073"></a>

## UPCGGraphInputOutputSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 266 · function

```
TArray<FPCGPinProperties> UPCGGraphInputOutputSettings::OutputPinProperties() const
```

AST · строки 266–282

```
268 Если (bIsInput)
270   Возвращает Pins
272 Иначе
274   Объявляет — TArray<FPCGPinProperties> InvisiblePins = Pins;
275   Перебор — for (FPCGPinProperties& Pin : InvisiblePins)
277     Записывает в Pin.bInvisiblePin значение true
280   Возвращает InvisiblePins
```

<a id="sym-571074"></a>

## UPCGGraphInputOutputSettings::FixPinProperties

Plugins/PCG/Source/PCG/Private/PCGInputOutputSettings.cpp, строка 284 · function

```
void UPCGGraphInputOutputSettings::FixPinProperties()
```

AST · строки 284–325

```
287 Если (Pins.IsEmpty())
289   Завершает вызов без значения
292 Объявляет — TSet<FName> AllLabels;
293 Объявляет — bool bWasModified = false;
295 Перебор — for (FPCGPinProperties& PinProperties : Pins)
298   Если (PinProperties.Label == NAME_None)
300     Если (!bWasModified)
302       Записывает в bWasModified значение true
303       Вызывает Modify()
306     Записывает в PinProperties.Label значение PCGInputOutputConstants::DefaultNewCustomPinName
309   Объявляет — uint32 Count = 1;
310   Объявляет — FString OriginalLabel = PinProperties.Label.ToString();
312   Цикл с условием — while (AllLabels.Contains(PinProperties.Label))
314     Если (!bWasModified)
316       Записывает в bWasModified значение true
317       Вызывает Modify()
320     Записывает в PinProperties.Label значение FName(FString::Printf(TEXT("%s%d"), *OriginalLabel, Count++))
323   Вызывает AllLabels.Emplace(PinProperties.Label)
```

<a id="sym-571075"></a>

## FPCGMoveResourceParams::Accepts

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 37 · function

```
bool FPCGMoveResourceParams::Accepts(const UObject * InObject) const
```

AST · строки 37–66

```
39 Если (!InObject)
41   Возвращает false
43 Иначе
43   Если (RequiredTags.IsEmpty() && ExcludedTags.IsEmpty())
45     Возвращает true
47   Иначе
47     Если (const AActor* Actor = Cast<AActor>(InObject))
49       Объявляет — auto TestActorTags = [Actor](FName Tag) { return Actor->Tags.Contains(Tag); };
51       Возвращает (RequiredTags.IsEmpty() || Algo::AllOf(RequiredTags, TestActorTags)) && (ExcludedTags.IsEmpty() || Algo::NoneOf(ExcludedTags, TestActorTags))
54     Иначе
54       Если (const UActorComponent* Component = Cast<UActorComponent>(InObject))
56         Объявляет — auto TestComponentTags = [Component](FName Tag) { return Component->ComponentHasTag(Tag); };
58         Возвращает (RequiredTags.IsEmpty() || Algo::AllOf(RequiredTags, TestComponentTags)) && (ExcludedTags.IsEmpty() || Algo::NoneOf(ExcludedTags, TestComponentTags))
61       Иначе
64         Возвращает true
```

<a id="sym-571076"></a>

## FPCGMoveResourceParams::Accepts::__anon7e99c6120102

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 49 · function

```
FPCGMoveResourceParams::Accepts::__anon7e99c6120102(FName Tag)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — [Actor]
49 Возвращает Actor->Tags.Contains(Tag)
```

<a id="sym-571077"></a>

## FPCGMoveResourceParams::Accepts::__anon7e99c6120202

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 56 · function

```
FPCGMoveResourceParams::Accepts::__anon7e99c6120202(FName Tag)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — [Component]
56 Возвращает Component->ComponentHasTag(Tag)
```

<a id="sym-571078"></a>

## FPCGMoveResourceParams::Accepts

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 68 · function

```
bool FPCGMoveResourceParams::Accepts(const FPCGTaggedData & InData) const
```

AST · строки 68–85

```
70 Если (!InData.Data)
72   Возвращает false
74 Иначе
74   Если (RequiredTags.IsEmpty() && ExcludedTags.IsEmpty())
76     Возвращает true
78   Иначе
80     Объявляет — auto TestDataTags = [&InData](FName Tag) { return InData.Tags.Contains(Tag.ToString()); };
82     Возвращает (RequiredTags.IsEmpty() || Algo::AllOf(RequiredTags, TestDataTags)) && (ExcludedTags.IsEmpty() || Algo::NoneOf(ExcludedTags, TestDataTags))
```

<a id="sym-571079"></a>

## FPCGMoveResourceParams::Accepts::__anon7e99c6120302

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 80 · function

```
FPCGMoveResourceParams::Accepts::__anon7e99c6120302(FName Tag)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — [&InData]
80 Возвращает InData.Tags.Contains(Tag.ToString())
```

<a id="sym-571080"></a>

## UPCGManagedResource::PostApplyToComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 87 · function

```
void UPCGManagedResource::PostApplyToComponent()
```

AST · строки 87–92

```
88 Пустое тело функции.
```

<a id="sym-571081"></a>

## UPCGManagedResource::Release

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 95 · function

```
bool UPCGManagedResource::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> &)
```

AST · строки 95–99

```
97 Записывает в bIsMarkedUnused значение true
98 Возвращает bHardRelease
```

<a id="sym-571082"></a>

## UPCGManagedResource::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 101 · function

```
bool UPCGManagedResource::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 101–110

```
103 Если (bIsMarkedUnused)
105   Вызывает Release(true, OutActorsToDelete)
106   Возвращает true
109 Возвращает false
```

<a id="sym-571083"></a>

## UPCGManagedResource::CanBeUsed

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 112 · function

```
bool UPCGManagedResource::CanBeUsed() const
```

AST · строки 112–119

```
114 Ветка препроцессора — #if WITH_EDITOR
115   Возвращает !bMarkedTransientOnLoad
116   Ветка препроцессора — #else
117     Возвращает true
```

<a id="sym-571084"></a>

## UPCGManagedResource::MarkAsUsed

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 121 · function

```
void UPCGManagedResource::MarkAsUsed()
```

AST · строки 121–126

```
123 Вызывает ensure(CanBeUsed())
124 Записывает в bIsMarkedUnused значение false
125 Записывает в Crc значение FPCGCrc()
```

<a id="sym-571085"></a>

## UPCGManagedResource::DebugForcePurgeAllResourcesOnGenerate

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 128 · function

```
bool UPCGManagedResource::DebugForcePurgeAllResourcesOnGenerate()
```

Возвращает результат CVarForceReleaseResourcesOnGenerate.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–131

```
130 Возвращает CVarForceReleaseResourcesOnGenerate.GetValueOnAnyThread()
```

<a id="sym-571086"></a>

## UPCGManagedResource::ChangeTransientState

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 134 · function

```
void UPCGManagedResource::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 134–143

```
137 Вызывает ensure(!bMarkedTransientOnLoad || NewEditingMode != EPCGEditorDirtyMode::Preview)
140 Записывает в bMarkedTransientOnLoad значение false
142 Записывает в bIsPreview значение (NewEditingMode == EPCGEditorDirtyMode::Preview)
```

<a id="sym-571087"></a>

## UPCGManagedResource::MoveResourceToNewActor

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 146 · function

```
bool UPCGManagedResource::MoveResourceToNewActor(AActor * NewActor,const AActor * ExpectedPreviousOwner)
```

AST с фрагментами · строки 146–151

```
148 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MoveResourceToNewActor(NewActor);
150 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571088"></a>

## UPCGManagedResource::MoveResource

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 153 · function

```
bool UPCGManagedResource::MoveResource(const FPCGMoveResourceParams & Params)
```

AST с фрагментами · строки 153–158

```
155 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return MoveResourceToNewActor(Params.GetTarget<AActor>(), Params.GetExpectedPreviousOwner<AActor>());
157 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571089"></a>

## FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 160 · function

```
FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope()
```

AST · строки 160–165

```
162 Ветка препроцессора — #if WITH_EDITOR
163   Записывает в bShouldLoadActors значение ensure(!IsGarbageCollecting()) && CVarLoadManagedActorsForCleanup.GetValueOnAnyThread()
```

<a id="sym-571090"></a>

## FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 167 · function

```
FPCGManagedActorLoadingScope::FPCGManagedActorLoadingScope(bool bInShouldLoadActors)
```

AST · строки 167–172

```
169 Ветка препроцессора — #if WITH_EDITOR
170   Записывает в bShouldLoadActors значение ensure(!IsGarbageCollecting()) && bInShouldLoadActors
```

<a id="sym-571091"></a>

## FPCGManagedActorLoadingScope::AddResources

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 174 · function

```
void FPCGManagedActorLoadingScope::AddResources(IPCGGraphExecutionSource * InExecutionSource,const TArray<UPCGManagedResource * > & InManagedResources)
```

AST · строки 174–208

```
176 Ветка препроцессора — #if WITH_EDITOR
177   Если (!bShouldLoadActors)
179     Завершает вызов без значения
182   Если (!InExecutionSource || !InExecutionSource->GetExecutionState().GetWorld() || InExecutionSource->GetExecutionState().GetWorld()->IsGameWorld())
184     Завершает вызов без значения
188   Объявляет — UWorldPartition* WorldPartition = FWorldPartitionHelpers::GetWorldPartition(InExecutionSource->GetExecutionState().GetWorld());
189   Если (!WorldPartition)
191     Завершает вызов без значения
194   Перебор — for (UPCGManagedResource* ManagedResource : InManagedResources)
196     Если (UPCGManagedActors* ManagedActors = Cast<UPCGManagedActors>(ManagedResource))
198       Перебор — for (const TSoftObjectPtr<AActor>& ManagedActor : ManagedActors->GetConstGeneratedActors())
200         Если (const FWorldPartitionActorDescInstance* ActorDescInstance = WorldPartition->GetActorDescInstanceByPath(ManagedActor.ToSoftObjectPath()))
202           Вызывает LoadedActors.Add(FWorldPartitionReference(WorldPartition, ActorDescInstance->GetGuid()))
```

<a id="sym-571092"></a>

## UPCGManagedActors::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 211 · function

```
void UPCGManagedActors::PostEditImport()
```

AST · строки 211–217

```
215 Вызывает Super::PostEditImport()
216 Вызывает GeneratedActorsArray.Reset()
```

<a id="sym-571093"></a>

## UPCGManagedActors::PostLoad

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 219 · function

```
void UPCGManagedActors::PostLoad()
```

AST с фрагментами · строки 219–232

```
221 Вызывает Super::PostLoad()
223 Ветка препроцессора — #if WITH_EDITOR
224   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (!GeneratedActors.IsEmpty())
227   Записывает в GeneratedActorsArray значение GeneratedActors.Array()
228   Вызывает GeneratedActors.Reset()
230   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571094"></a>

## UPCGManagedActors::Release

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 234 · function

```
bool UPCGManagedActors::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST с фрагментами · строки 234–308

```
236 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGManagedActors::Release)
238 Объявляет — const bool bShouldDeleteActors = bHardRelease || !bSupportsReset;
240 Если (!Super::Release(bShouldDeleteActors, OutActorsToDelete))
242   Вызывает PCGGeneratedResourcesLogging::LogManagedActorsRelease(this, GeneratedActorsArray, bHardRelease, /*bOnlyMarkedForCleanup=*/true)
245   Перебор — for (TSoftObjectPtr<AActor> GeneratedActor : GeneratedActorsArray)
247     Если (GeneratedActor.IsValid())
249       Вызывает GeneratedActor->Tags.Add(PCGHelpers::MarkedForCleanupPCGTag)
253   Возвращает false
256 Ветка препроцессора — #if WITH_EDITOR
257   Если (bMarkedTransientOnLoad)
260     Перебор — for (TSoftObjectPtr<AActor> GeneratedActor : GeneratedActorsArray)
263       Если (AActor* Actor = GeneratedActor.Get())
265         Вызывает Actor->SetIsTemporarilyHiddenInEditor(true)
266         Вызывает Actor->SetHidden(true)
267         Вызывает Actor->SetActorEnableCollision(false)
268         Записывает в Actor->bIgnoreInPIE значение true
272   Фрагмент с неоднозначным синтаксисом — else
275 Вызывает OutActorsToDelete.Append(GeneratedActorsArray)
278 Вызывает PCGGeneratedResourcesLogging::LogManagedActorsRelease(this, GeneratedActorsArray, bHardRelease, /*bOnlyMarkedForCleanup=*/false)
281 Объявляет — TInlineComponentArray<UPCGComponent*, 1> ComponentsToCleanup;
283 Перебор — for (TSoftObjectPtr<AActor> GeneratedActor : GeneratedActorsArray)
285   Если (GeneratedActor.IsValid())
287     Вызывает GeneratedActor.Get()->GetComponents(ComponentsToCleanup)
289     Перебор — for (UPCGComponent* Component : ComponentsToCleanup)
293       Вызывает Component->CleanupLocalImmediate(/*bRemoveComponents=*/bHardRelease)
296     Вызывает ComponentsToCleanup.Reset()
300 Ветка препроцессора — #if WITH_EDITOR
301   Если (!bMarkedTransientOnLoad)
301     Операция — 
304 Вызывает GeneratedActorsArray.Reset()
307 Возвращает true
```

<a id="sym-571095"></a>

## UPCGManagedActors::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 310 · function

```
bool UPCGManagedActors::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 310–313

```
312 Возвращает Super::ReleaseIfUnused(OutActorsToDelete) || GeneratedActorsArray.IsEmpty()
```

<a id="sym-571096"></a>

## UPCGManagedActors::MoveResourceToNewActor

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 315 · function

```
bool UPCGManagedActors::MoveResourceToNewActor(AActor * NewActor)
```

AST · строки 315–323

```
317 Объявляет — FPCGMoveResourceParams Params { .Target = NewActor };
322 Возвращает MoveResource(Params)
```

<a id="sym-571097"></a>

## UPCGManagedActors::MoveResource

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 325 · function

```
bool UPCGManagedActors::MoveResource(const FPCGMoveResourceParams & Params)
```

AST · строки 325–355

```
327 Объявляет — AActor* TargetActor = Params.GetTarget<AActor>();
328 Вызывает check(TargetActor)
329 Объявляет — bool bMovedResource = false;
331 Цикл — for(int ActorIndex = GeneratedActorsArray.Num() - 1; ActorIndex >=0; --ActorIndex)
333   Объявляет — TSoftObjectPtr<AActor> Actor = GeneratedActorsArray[ActorIndex];
335   Если (!Actor.IsValid() || !Params.Accepts(Actor.Get()))
337     Переходит к следующей итерации — continue;
340   Записывает в bMovedResource значение true
342   Объявляет — const bool bWasAttached = (Actor->GetAttachParentActor() != nullptr);
344   Если (bWasAttached)
346     Вызывает Actor->DetachFromActor(FDetachmentTransformRules::KeepWorldTransform)
347     Вызывает Actor->SetOwner(nullptr)
348     Вызывает Actor->AttachToActor(TargetActor, FAttachmentTransformRules::KeepWorldTransform)
351   Вызывает GeneratedActorsArray.RemoveAtSwap(ActorIndex)
354 Возвращает bMovedResource
```

<a id="sym-571098"></a>

## UPCGManagedActors::MarkAsUsed

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 357 · function

```
void UPCGManagedActors::MarkAsUsed()
```

AST · строки 357–362

```
359 Вызывает Super::MarkAsUsed()
361 Вызывает ensure(0)
```

<a id="sym-571099"></a>

## UPCGManagedActors::MarkAsReused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 364 · function

```
void UPCGManagedActors::MarkAsReused()
```

AST · строки 364–375

```
366 Вызывает Super::MarkAsReused()
368 Перебор — for (TSoftObjectPtr<AActor> GeneratedActor : GeneratedActorsArray)
370   Если (GeneratedActor.IsValid())
372     Вызывает GeneratedActor->Tags.Remove(PCGHelpers::MarkedForCleanupPCGTag)
```

<a id="sym-571100"></a>

## UPCGManagedActors::IsManaging

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 377 · function

```
bool UPCGManagedActors::IsManaging(const UObject * InObject) const
```

AST · строки 377–389

```
379 Если (!InObject || !InObject->IsA<AActor>())
381   Возвращает false
384 Возвращает Algo::AnyOf(GeneratedActorsArray, [InObject](const TSoftObjectPtr<AActor>& SoftGeneratedActor) { const AActor* GeneratedActor = SoftGeneratedActor.Get(); return GeneratedActor && GeneratedActor == InObject; })
```

<a id="sym-571101"></a>

## UPCGManagedActors::IsManaging::__anon7e99c6120402

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 385 · function

```
UPCGManagedActors::IsManaging::__anon7e99c6120402(const TSoftObjectPtr<AActor>& SoftGeneratedActor)
```

Лямбда AST · строки 385–388

```
384 Захват лямбды — [InObject]
386 Объявляет — const AActor* GeneratedActor = SoftGeneratedActor.Get();
387 Возвращает GeneratedActor && GeneratedActor == InObject
```

<a id="sym-571102"></a>

## UPCGManagedActors::ChangeTransientState

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 392 · function

```
void UPCGManagedActors::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 392–472

```
394 Объявляет — const bool bNowTransient = (NewEditingMode == EPCGEditorDirtyMode::Preview);
396 Перебор — for (TSoftObjectPtr<AActor> GeneratedActorPtr : GeneratedActorsArray)
399   Если (AActor* GeneratedActor = GeneratedActorPtr.Get())
401     Объявляет — const bool bWasTransient = GeneratedActor->HasAnyFlags(RF_Transient);
403     Если (bNowTransient != bWasTransient)
405       Объявляет — UPackage* CurrentPackage = GeneratedActor->GetExternalPackage();
406       Если (bNowTransient)
408         Вызывает GeneratedActor->SetFlags(RF_Transient)
409         Если (CurrentPackage)
411           Вызывает CurrentPackage->SetDirtyFlag(true)
415           Вызывает GeneratedActor->SetPackageExternal(/*bExternal=*/false, /*bShouldDirty=*/false)
417           Объявляет — UPackage* PreviewPackage = UPCGActorHelpers::CreatePreviewPackage(GeneratedActor->GetLevel(), GeneratedActor->GetName());
418           Вызывает ensure(PreviewPackage)
421           Вызывает GeneratedActor->SetPackageExternal(/*bExternal=*/true, /*bShouldDirty=*/false, PreviewPackage)
424       Иначе
426         Вызывает GeneratedActor->ClearFlags(RF_Transient)
427         Если (CurrentPackage)
431           Вызывает GeneratedActor->SetPackageExternal(/*bExternal=*/false, /*bShouldDirty=*/false)
434           Вызывает GeneratedActor->SetPackageExternal(/*bExternal=*/true, /*bShouldDirty=*/false)
441     Объявляет — TInlineComponentArray<UPCGComponent*, 4> PCGComponents;
442     Вызывает GeneratedActor->GetComponents(PCGComponents)
444     Перебор — for (UPCGComponent* PCGComponent : PCGComponents)
446       Вызывает PCGComponent->SetEditingMode(/*CurrentEditingMode=*/NewEditingMode, /*SerializedEditingMode=*/NewEditingMode)
447       Вызывает PCGComponent->ChangeTransientState(NewEditingMode)
451     Если (bNowTransient != bWasTransient)
453       Если (!bNowTransient)
455         Вызывает ForEachObjectWithOuter(GeneratedActor, [bNowTransient](UObject* Object) { if (bNowTransient) { Object->SetFlags(RF_Transient); } else { Object->ClearFlags(RF_Transient); } })
471 Вызывает Super::ChangeTransientState(NewEditingMode)
```

<a id="sym-571103"></a>

## UPCGManagedActors::ChangeTransientState::__anon7e99c6120502

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 456 · function

```
UPCGManagedActors::ChangeTransientState::__anon7e99c6120502(UObject* Object)
```

Лямбда AST · строки 456–465

```
455 Захват лямбды — [bNowTransient]
457 Если (bNowTransient)
459   Вызывает Object->SetFlags(RF_Transient)
461 Иначе
463   Вызывает Object->ClearFlags(RF_Transient)
```

<a id="sym-571104"></a>

## UPCGManagedComponentBase::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 475 · function

```
void UPCGManagedComponentBase::PostEditImport()
```

AST · строки 475–514

```
477 Вызывает Super::PostEditImport()
480 Объявляет — UPCGComponent* OwningComponent = Cast<UPCGComponent>(GetOuter());
481 Объявляет — AActor* Actor = OwningComponent ? OwningComponent->GetOwner() : nullptr;
483 Если (!Actor)
486   Вызывает ForgetComponents()
488 Иначе
488   Если (GetComponentsCount() > 0)
490     Объявляет — TInlineComponentArray<UActorComponent*, 64> ActorComponents;
491     Вызывает Actor->GetComponents(ActorComponents)
493     Объявляет — TArrayView<TSoftObjectPtr<UActorComponent>> GeneratedComponents = GetComponentsArray();
494     Цикл — for (int ComponentIndex = GeneratedComponents.Num() - 1; ComponentIndex >= 0; --ComponentIndex)
496       Объявляет — TSoftObjectPtr<UActorComponent> GeneratedComponent = GeneratedComponents[ComponentIndex];
499       Если (GeneratedComponent.IsNull())
501         Переходит к следующей итерации — continue;
505       Если (UActorComponent* GeneratedComponentPtr = GeneratedComponent.Get(); GeneratedComponentPtr && ActorComponents.Contains(GeneratedComponentPtr))
507         Переходит к следующей итерации — continue;
511       Вызывает ForgetComponent(ComponentIndex)
```

<a id="sym-571105"></a>

## UPCGManagedComponentBase::HideComponents

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 517 · function

```
void UPCGManagedComponentBase::HideComponents()
```

AST · строки 517–524

```
519 Объявляет — const int32 ComponentCount = GetComponentsCount();
520 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentCount; ++ComponentIndex)
522   Вызывает HideComponent(ComponentIndex)
```

<a id="sym-571106"></a>

## UPCGManagedComponentBase::HideComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 526 · function

```
void UPCGManagedComponentBase::HideComponent(int32 ComponentIndex)
```

Передаёт управление HideComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 526–530

```
529 Вызывает HideComponent()
```

<a id="sym-571107"></a>

## UPCGManagedComponent::HideComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 532 · function

```
void UPCGManagedComponent::HideComponent()
```

AST · строки 532–547

```
534 Если (GeneratedComponent.IsValid())
536   Вызывает GeneratedComponent->UnregisterComponent()
539   Если (bMarkedTransientOnLoad)
541     Если (USceneComponent* SceneComponent = Cast<USceneComponent>(GeneratedComponent.Get()))
543       Записывает в SceneComponent->bHiddenInGame значение true
```

<a id="sym-571108"></a>

## UPCGManagedComponentList::HideComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 549 · function

```
void UPCGManagedComponentList::HideComponent(int32 ComponentIndex)
```

AST · строки 549–564

```
551 Если (GeneratedComponents[ComponentIndex].IsValid())
553   Вызывает GeneratedComponents[ComponentIndex]->UnregisterComponent()
556   Если (bMarkedTransientOnLoad)
558     Если (USceneComponent* SceneComponent = Cast<USceneComponent>(GeneratedComponents[ComponentIndex].Get()))
560       Записывает в SceneComponent->bHiddenInGame значение true
```

<a id="sym-571109"></a>

## UPCGManagedComponentBase::ForgetComponents

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 567 · function

```
void UPCGManagedComponentBase::ForgetComponents()
```

AST · строки 567–574

```
569 Объявляет — const int32 ComponentCount = GetComponentsCount();
570 Цикл — for (int32 ComponentIndex = ComponentCount - 1; ComponentIndex >= 0; --ComponentIndex)
572   Вызывает ForgetComponent(ComponentIndex)
```

<a id="sym-571110"></a>

## UPCGManagedComponentBase::ForgetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 576 · function

```
void UPCGManagedComponentBase::ForgetComponent(int32 ComponentIndex)
```

Передаёт управление ForgetComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 576–580

```
579 Вызывает ForgetComponent()
```

<a id="sym-571111"></a>

## UPCGManagedComponentList::ForgetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 582 · function

```
void UPCGManagedComponentList::ForgetComponent(int32 ComponentIndex)
```

Передаёт управление GeneratedComponents.RemoveAtSwap с аргументами ComponentIndex. Сам вызов записан как отдельная инструкция.

AST · строки 582–585

```
584 Вызывает GeneratedComponents.RemoveAtSwap(ComponentIndex)
```

<a id="sym-571112"></a>

## UPCGManagedComponentBase::ResetComponents

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 587 · function

```
void UPCGManagedComponentBase::ResetComponents()
```

AST · строки 587–594

```
589 Объявляет — const int32 ComponentCount = GetComponentsCount();
590 Цикл — for (int32 ComponentIndex = 0; ComponentIndex < ComponentCount; ++ComponentIndex)
592   Вызывает ResetComponent(ComponentIndex)
```

<a id="sym-571113"></a>

## UPCGManagedComponentBase::ResetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 596 · function

```
void UPCGManagedComponentBase::ResetComponent(int32 ComponentIndex)
```

Передаёт управление ResetComponent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 596–600

```
599 Вызывает ResetComponent()
```

<a id="sym-571114"></a>

## UPCGManagedComponent::Release

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 602 · function

```
bool UPCGManagedComponent::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> &)
```

AST с фрагментами · строки 602–648

```
604 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGManagedComponent::Release)
606 Объявляет — const bool bSupportsComponentReset = SupportsComponentReset();
607 Объявляет — bool bDeleteComponent = bHardRelease || !bSupportsComponentReset;
609 Если (GeneratedComponent.IsValid())
611   Ветка препроцессора — #if WITH_EDITOR
612     Если (bMarkedTransientOnLoad)
614       Вызывает PCGGeneratedResourcesLogging::LogManagedComponentHidden(this)
616       Вызывает HideComponent()
617       Записывает в bIsMarkedUnused значение true
619     Фрагмент с неоднозначным синтаксисом — else
622   Если (bDeleteComponent)
624     Вызывает PCGGeneratedResourcesLogging::LogManagedResourceHardRelease(this)
626     Вызывает GeneratedComponent->DestroyComponent()
627     Вызывает ForgetComponent()
629   Иначе
631     Вызывает PCGGeneratedResourcesLogging::LogManagedResourceSoftRelease(this)
634     Записывает в bIsMarkedUnused значение true
635     Вызывает GeneratedComponent->ComponentTags.Add(PCGHelpers::MarkedForCleanupPCGTag)
639 Иначе
641   Вызывает PCGGeneratedResourcesLogging::LogManagedComponentDeleteNull(this)
644   Записывает в bDeleteComponent значение true
647 Возвращает bDeleteComponent
```

<a id="sym-571115"></a>

## UPCGManagedComponentList::Release

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 650 · function

```
bool UPCGManagedComponentList::Release(bool bHardRelease,TSet<TSoftObjectPtr<AActor>> &)
```

AST с фрагментами · строки 650–705

```
652 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGManagedComponentList::Release)
654 Объявляет — const bool bSupportsComponentReset = SupportsComponentReset();
655 Объявляет — bool bDeleteComponent = bHardRelease || !bSupportsComponentReset;
658 Цикл — for (int32 ComponentIndex = GeneratedComponents.Num() - 1; ComponentIndex >= 0; --ComponentIndex)
660   Если (!GeneratedComponents[ComponentIndex].IsValid())
662     Вызывает GeneratedComponents.RemoveAtSwap(ComponentIndex)
667 Если (GeneratedComponents.IsEmpty())
669   Возвращает true
672 Ветка препроцессора — #if WITH_EDITOR
673   Если (bMarkedTransientOnLoad)
675     Вызывает PCGGeneratedResourcesLogging::LogManagedComponentHidden(this)
676     Вызывает HideComponents()
677     Записывает в bIsMarkedUnused значение true
679   Фрагмент с неоднозначным синтаксисом — else
682 Если (bDeleteComponent)
684   Вызывает PCGGeneratedResourcesLogging::LogManagedResourceHardRelease(this)
685   Перебор — for (TSoftObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
687     Вызывает GeneratedComponent->DestroyComponent()
690   Вызывает ForgetComponents()
692 Иначе
694   Вызывает PCGGeneratedResourcesLogging::LogManagedResourceSoftRelease(this)
695   Записывает в bIsMarkedUnused значение true
697   Перебор — for (TSoftObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
699     Вызывает GeneratedComponent->ComponentTags.Add(PCGHelpers::MarkedForCleanupPCGTag)
704 Возвращает bDeleteComponent
```

<a id="sym-571116"></a>

## UPCGManagedComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 707 · function

```
bool UPCGManagedComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 707–710

```
709 Возвращает Super::ReleaseIfUnused(OutActorsToDelete) || !GeneratedComponent.IsValid()
```

<a id="sym-571117"></a>

## UPCGManagedComponentList::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 712 · function

```
bool UPCGManagedComponentList::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 712–730

```
714 Если (Super::ReleaseIfUnused(OutActorsToDelete))
716   Возвращает true
720 Цикл — for (int32 ComponentIndex = GeneratedComponents.Num() - 1; ComponentIndex >= 0; --ComponentIndex)
722   Если (!GeneratedComponents[ComponentIndex].IsValid())
724     Вызывает GeneratedComponents.RemoveAtSwap(ComponentIndex)
729 Возвращает GeneratedComponents.IsEmpty()
```

<a id="sym-571118"></a>

## UPCGManagedComponentBase::MoveResourceToNewActor

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 732 · function

```
bool UPCGManagedComponentBase::MoveResourceToNewActor(AActor * NewActor,const AActor * ExpectedPreviousOwner)
```

AST · строки 732–741

```
734 Объявляет — FPCGMoveResourceParams Params { .Target = NewActor, .ExpectedPreviousOwner = ExpectedPreviousOwner };
740 Возвращает MoveResource(Params)
```

<a id="sym-571119"></a>

## UPCGManagedComponentBase::MoveResource

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 743 · function

```
bool UPCGManagedComponentBase::MoveResource(const FPCGMoveResourceParams & Params)
```

AST · строки 743–801

```
745 Объявляет — AActor* TargetActor = Params.GetTarget<AActor>();
746 Вызывает check(TargetActor)
748 Объявляет — bool bMovedResources = false;
750 Объявляет — TArrayView<TSoftObjectPtr<UActorComponent>> GeneratedComponents = GetComponentsArray();
751 Цикл — for (int32 ComponentIndex = GeneratedComponents.Num() - 1; ComponentIndex >= 0; --ComponentIndex)
753   Объявляет — TSoftObjectPtr<UActorComponent> GeneratedComponent = GeneratedComponents[ComponentIndex];
755   Если (!GeneratedComponent.IsValid() || !Params.Accepts(GeneratedComponent.Get()))
757     Переходит к следующей итерации — continue;
760   Объявляет — TObjectPtr<AActor> OldOwner = GeneratedComponent->GetOwner();
761   Вызывает check(OldOwner)
764   Если (!Params.ExpectedPreviousOwner || OldOwner == Params.ExpectedPreviousOwner)
766     Объявляет — bool bDetached = false;
767     Объявляет — bool bAttached = false;
769     Вызывает GeneratedComponent->UnregisterComponent()
772     Вызывает GeneratedComponent->Rename(nullptr, TargetActor)
775     Если (TObjectPtr<USceneComponent> GeneratedSceneComponent = Cast<USceneComponent>(GeneratedComponent.Get()))
777       Вызывает GeneratedSceneComponent->DetachFromComponent(FDetachmentTransformRules::KeepWorldTransform)
778       Записывает в bDetached значение true
779       Записывает в bAttached значение GeneratedSceneComponent->AttachToComponent(TargetActor->GetRootComponent(), FAttachmentTransformRules::KeepWorldTransform)
783     Если (!bAttached)
785       Если (!bDetached)
787         Вызывает OldOwner->RemoveInstanceComponent(GeneratedComponent.Get())
790       Вызывает TargetActor->AddInstanceComponent(GeneratedComponent.Get())
793     Вызывает GeneratedComponent->RegisterComponent()
796   Вызывает ForgetComponent(ComponentIndex)
797   Записывает в bMovedResources значение true
800 Возвращает bMovedResources
```

<a id="sym-571120"></a>

## UPCGManagedComponentBase::IsManaging

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 803 · function

```
bool UPCGManagedComponentBase::IsManaging(const UObject * InObject) const
```

AST · строки 803–816

```
805 Если (!InObject || !InObject->IsA<UActorComponent>())
807   Возвращает false
811 Возвращает Algo::AnyOf(const_cast<UPCGManagedComponentBase*>(this)->GetComponentsArray(), [InObject](const TSoftObjectPtr<UActorComponent>& SoftActorComponent) { const UActorComponent* ActorComponent = SoftActorComponent.Get(); return ActorComponent && ActorComponent == InObject; })
```

<a id="sym-571121"></a>

## UPCGManagedComponentBase::IsManaging::__anon7e99c6120602

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 812 · function

```
UPCGManagedComponentBase::IsManaging::__anon7e99c6120602(const TSoftObjectPtr<UActorComponent>& SoftActorComponent)
```

Лямбда AST · строки 812–815

```
811 Захват лямбды — [InObject]
813 Объявляет — const UActorComponent* ActorComponent = SoftActorComponent.Get();
814 Возвращает ActorComponent && ActorComponent == InObject
```

<a id="sym-571122"></a>

## UPCGManagedComponentBase::MarkAsUsed

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 818 · function

```
void UPCGManagedComponentBase::MarkAsUsed()
```

AST · строки 818–842

```
820 Если (!bIsMarkedUnused)
822   Завершает вызов без значения
825 Вызывает Super::MarkAsUsed()
828 Вызывает check(SupportsComponentReset())
830 Вызывает ResetComponents()
832 Объявляет — TArrayView<TSoftObjectPtr<UActorComponent>> GeneratedComponents = GetComponentsArray();
833 Перебор — for (TSoftObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
835   Если (GeneratedComponent.Get())
838     Вызывает GeneratedComponent->ComponentTags.Reset()
839     Вызывает GeneratedComponent->ComponentTags.Add(PCGHelpers::DefaultPCGTag)
```

<a id="sym-571123"></a>

## UPCGManagedComponentBase::MarkAsReused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 844 · function

```
void UPCGManagedComponentBase::MarkAsReused()
```

AST · строки 844–856

```
846 Вызывает Super::MarkAsReused()
848 Объявляет — TArrayView<TSoftObjectPtr<UActorComponent>> GeneratedComponents = GetComponentsArray();
849 Перебор — for (TSoftObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
851   Если (GeneratedComponent.Get())
853     Вызывает GeneratedComponent->ComponentTags.Remove(PCGHelpers::MarkedForCleanupPCGTag)
```

<a id="sym-571124"></a>

## UPCGManagedComponentBase::SetupGeneratedComponentFromBP

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 858 · function

```
void UPCGManagedComponentBase::SetupGeneratedComponentFromBP(TSoftObjectPtr<UActorComponent> InGeneratedComponent)
```

AST · строки 858–875

```
863 Если (UActorComponent* Component = InGeneratedComponent.Get())
865   Если (AActor* ComponentOwner = Component->GetOwner())
867     Если (Component->CreationMethod == EComponentCreationMethod::UserConstructionScript)
869       Вызывает ComponentOwner->RemoveOwnedComponent(Component)
870       Записывает в Component->CreationMethod значение EComponentCreationMethod::Instance
871       Вызывает ComponentOwner->AddOwnedComponent(Component)
```

<a id="sym-571125"></a>

## UPCGManagedComponent::SetGeneratedComponentFromBP

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 877 · function

```
void UPCGManagedComponent::SetGeneratedComponentFromBP(TSoftObjectPtr<UActorComponent> InGeneratedComponent)
```

AST · строки 877–881

```
879 Записывает в GeneratedComponent значение InGeneratedComponent
880 Вызывает SetupGeneratedComponentFromBP(InGeneratedComponent)
```

<a id="sym-571126"></a>

## UPCGManagedComponentList::SetGeneratedComponentsFromBP

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 883 · function

```
void UPCGManagedComponentList::SetGeneratedComponentsFromBP(const TArray<TSoftObjectPtr<UActorComponent>> & InGeneratedComponents)
```

AST · строки 883–891

```
885 Записывает в GeneratedComponents значение InGeneratedComponents
887 Перебор — for (TSoftObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
889   Вызывает SetupGeneratedComponentFromBP(GeneratedComponent)
```

<a id="sym-571127"></a>

## UPCGManagedComponentDefaultList::AddGeneratedComponentsFromBP

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 893 · function

```
void UPCGManagedComponentDefaultList::AddGeneratedComponentsFromBP(const TArray<TSoftObjectPtr<UActorComponent>> & InGeneratedComponents)
```

AST · строки 893–901

```
895 Вызывает GeneratedComponents.Append(InGeneratedComponents)
897 Перебор — for (TSoftObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
899   Вызывает SetupGeneratedComponentFromBP(GeneratedComponent)
```

<a id="sym-571128"></a>

## UPCGManagedComponentBase::ChangeTransientState

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 904 · function

```
void UPCGManagedComponentBase::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 904–944

```
906 Объявляет — const bool bNowTransient = (NewEditingMode == EPCGEditorDirtyMode::Preview);
908 Объявляет — TArrayView<TSoftObjectPtr<UActorComponent>> GeneratedComponents = GetComponentsArray();
909 Перебор — for (TSoftObjectPtr<UActorComponent> GeneratedComponent : GeneratedComponents)
911   Если (GeneratedComponent.Get())
913     Объявляет — const bool bWasTransient = GeneratedComponent->HasAnyFlags(RF_Transient);
915     Если (bWasTransient != bNowTransient)
917       Если (bNowTransient)
919         Вызывает GeneratedComponent->SetFlags(RF_Transient)
921       Иначе
923         Вызывает GeneratedComponent->ClearFlags(RF_Transient)
926       Вызывает ForEachObjectWithOuter(GeneratedComponent.Get(), [bNowTransient](UObject* Object) { if (bNowTransient) { Object->SetFlags(RF_Transient); } else { Object->ClearFlags(RF_Transient); } })
938       Вызывает GeneratedComponent->MarkPackageDirty()
943 Вызывает Super::ChangeTransientState(NewEditingMode)
```

<a id="sym-571129"></a>

## UPCGManagedComponentBase::ChangeTransientState::__anon7e99c6120702

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 927 · function

```
UPCGManagedComponentBase::ChangeTransientState::__anon7e99c6120702(UObject* Object)
```

Лямбда AST · строки 927–936

```
926 Захват лямбды — [bNowTransient]
928 Если (bNowTransient)
930   Вызывает Object->SetFlags(RF_Transient)
932 Иначе
934   Вызывает Object->ClearFlags(RF_Transient)
```

<a id="sym-571130"></a>

## UPCGManagedISMComponent::PostLoad

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 947 · function

```
void UPCGManagedISMComponent::PostLoad()
```

AST · строки 947–953

```
949 Вызывает Super::PostLoad()
952 Вызывает GetComponent()
```

<a id="sym-571131"></a>

## UPCGManagedISMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 955 · function

```
void UPCGManagedISMComponent::SetDescriptor(const FISMComponentDescriptor & InDescriptor)
```

AST · строки 955–959

```
957 Записывает в bHasDescriptor значение true
958 Записывает в Descriptor значение InDescriptor
```

<a id="sym-571132"></a>

## UPCGManagedISMComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 961 · function

```
bool UPCGManagedISMComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 961–977

```
963 Если (Super::ReleaseIfUnused(OutActorsToDelete) || !GetComponent())
965   Возвращает true
967 Иначе
967   Если (GetComponent()->GetInstanceCount() == 0)
969     Вызывает GeneratedComponent->DestroyComponent()
970     Вызывает ForgetComponent()
971     Возвращает true
973   Иначе
975     Возвращает false
```

<a id="sym-571133"></a>

## UPCGManagedISMComponent::ResetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 979 · function

```
void UPCGManagedISMComponent::ResetComponent()
```

AST · строки 979–988

```
981 Записывает в DataCrc значение FPCGCrc()
983 Если (UInstancedStaticMeshComponent* ISMC = GetComponent())
985   Вызывает ISMC->ClearInstances()
986   Вызывает ISMC->UpdateBounds()
```

<a id="sym-571134"></a>

## UPCGManagedISMComponent::MarkAsUsed

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 990 · function

```
void UPCGManagedISMComponent::MarkAsUsed()
```

AST · строки 990–1031

```
992 Объявляет — const bool bWasMarkedUnused = bIsMarkedUnused;
993 Вызывает Super::MarkAsUsed()
995 Если (!bWasMarkedUnused)
997   Завершает вызов без значения
1000 Записывает в DataCrc значение FPCGCrc()
1001 Записывает в DataCrcReuseCount значение INDEX_NONE
1002 Записывает в CrcReuseCount значение INDEX_NONE
1004 Если (UInstancedStaticMeshComponent* ISMC = GetComponent())
1006   Объявляет — const bool bHasPreviousRootLocation = bHasRootLocation;
1009   Если (USceneComponent* RootComponent = ISMC->GetAttachmentRoot())
1011     Записывает в bHasRootLocation значение true
1012     Записывает в RootLocation значение RootComponent->GetComponentLocation()
1014   Иначе
1016     Записывает в bHasRootLocation значение false
1017     Записывает в RootLocation значение FVector::ZeroVector
1021   Объявляет — const FTransform NewComponentWorldTransform(FQuat::Identity, RootLocation, FVector::OneVector);
1023   Если (bHasPreviousRootLocation != bHasRootLocation || !ISMC->GetComponentTransform().Equals(NewComponentWorldTransform, UE_DOUBLE_SMALL_NUMBER))
1026     Вызывает ISMC->UnregisterComponent()
1027     Вызывает ISMC->SetWorldTransform(NewComponentWorldTransform)
1028     Вызывает ISMC->RegisterComponent()
```

<a id="sym-571135"></a>

## UPCGManagedISMComponent::MarkAsReused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1033 · function

```
void UPCGManagedISMComponent::MarkAsReused()
```

AST · строки 1033–1064

```
1035 Вызывает Super::MarkAsReused()
1037 Записывает в CrcReuseCount значение INDEX_NONE
1038 Записывает в DataCrcReuseCount значение INDEX_NONE
1040 Если (UInstancedStaticMeshComponent* ISMC = GetComponent())
1043   Объявляет — FVector TentativeRootLocation = RootLocation;
1045   Если (!bHasRootLocation)
1047     Если (USceneComponent* RootComponent = ISMC->GetAttachmentRoot())
1049       Записывает в TentativeRootLocation значение RootComponent->GetComponentLocation()
1054   Объявляет — const FTransform NewComponentWorldTransform(FQuat::Identity, TentativeRootLocation, FVector::OneVector);
1056   Если (!ISMC->GetComponentTransform().Equals(NewComponentWorldTransform, UE_DOUBLE_SMALL_NUMBER))
1059     Вызывает ISMC->UnregisterComponent()
1060     Вызывает ISMC->SetWorldTransform(NewComponentWorldTransform)
1061     Вызывает ISMC->RegisterComponent()
```

<a id="sym-571136"></a>

## UPCGManagedISMComponent::SetRootLocation

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1066 · function

```
void UPCGManagedISMComponent::SetRootLocation(const FVector & InRootLocation)
```

AST · строки 1066–1070

```
1068 Записывает в bHasRootLocation значение true
1069 Записывает в RootLocation значение InRootLocation
```

<a id="sym-571137"></a>

## UPCGManagedISMComponent::GetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1072 · function

```
UInstancedStaticMeshComponent * UPCGManagedISMComponent::GetComponent() const
```

AST · строки 1072–1076

```
1074 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGManagedISMComponent::GetComponent)
1075 Возвращает Cast<UInstancedStaticMeshComponent>(GeneratedComponent.Get())
```

<a id="sym-571138"></a>

## UPCGManagedISMComponent::SetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1078 · function

```
void UPCGManagedISMComponent::SetComponent(UInstancedStaticMeshComponent * InComponent)
```

Выполняет присваивание GeneratedComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1078–1081

```
1080 Записывает в GeneratedComponent значение InComponent
```

<a id="sym-571139"></a>

## UPCGManagedISKMComponent::PostLoad

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1083 · function

```
void UPCGManagedISKMComponent::PostLoad()
```

AST · строки 1083–1100

```
1085 Вызывает Super::PostLoad()
1087 Если (!bHasDescriptor)
1089   Если (UInstancedSkinnedMeshComponent* ISKMC = GetComponent())
1091     Объявляет — FSkinnedMeshComponentDescriptor NewDescriptor;
1092     Вызывает NewDescriptor.InitFrom(ISKMC)
1094     Вызывает SetDescriptor(NewDescriptor)
1099 Вызывает GetComponent()
```

<a id="sym-571140"></a>

## UPCGManagedISKMComponent::SetDescriptor

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1102 · function

```
void UPCGManagedISKMComponent::SetDescriptor(const FSkinnedMeshComponentDescriptor & InDescriptor)
```

AST · строки 1102–1106

```
1104 Записывает в bHasDescriptor значение true
1105 Записывает в Descriptor значение InDescriptor
```

<a id="sym-571141"></a>

## UPCGManagedISKMComponent::ReleaseIfUnused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1108 · function

```
bool UPCGManagedISKMComponent::ReleaseIfUnused(TSet<TSoftObjectPtr<AActor>> & OutActorsToDelete)
```

AST · строки 1108–1124

```
1110 Если (Super::ReleaseIfUnused(OutActorsToDelete) || !GetComponent())
1112   Возвращает true
1114 Иначе
1114   Если (GetComponent()->GetInstanceCount() == 0)
1116     Вызывает GeneratedComponent->DestroyComponent()
1117     Вызывает ForgetComponent()
1118     Возвращает true
1120   Иначе
1122     Возвращает false
```

<a id="sym-571142"></a>

## UPCGManagedISKMComponent::ResetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1126 · function

```
void UPCGManagedISKMComponent::ResetComponent()
```

AST · строки 1126–1133

```
1128 Если (UInstancedSkinnedMeshComponent* ISKMC = GetComponent())
1130   Вызывает ISKMC->ClearInstances()
1131   Вызывает ISKMC->UpdateBounds()
```

<a id="sym-571143"></a>

## UPCGManagedISKMComponent::MarkAsUsed

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1135 · function

```
void UPCGManagedISKMComponent::MarkAsUsed()
```

AST · строки 1135–1172

```
1137 Объявляет — const bool bWasMarkedUnused = bIsMarkedUnused;
1138 Вызывает Super::MarkAsUsed()
1140 Если (!bWasMarkedUnused)
1142   Завершает вызов без значения
1145 Если (UInstancedSkinnedMeshComponent* ISKMC = GetComponent())
1147   Объявляет — const bool bHasPreviousRootLocation = bHasRootLocation;
1150   Если (USceneComponent* RootComponent = ISKMC->GetAttachmentRoot())
1152     Записывает в bHasRootLocation значение true
1153     Записывает в RootLocation значение RootComponent->GetComponentLocation()
1155   Иначе
1157     Записывает в bHasRootLocation значение false
1158     Записывает в RootLocation значение FVector::ZeroVector
1162   Объявляет — const FTransform NewComponentWorldTransform(FQuat::Identity, RootLocation, FVector::OneVector);
1164   Если (bHasPreviousRootLocation != bHasRootLocation || !ISKMC->GetComponentTransform().Equals(NewComponentWorldTransform, UE_DOUBLE_SMALL_NUMBER))
1167     Вызывает ISKMC->UnregisterComponent()
1168     Вызывает ISKMC->SetWorldTransform(NewComponentWorldTransform)
1169     Вызывает ISKMC->RegisterComponent()
```

<a id="sym-571144"></a>

## UPCGManagedISKMComponent::MarkAsReused

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1174 · function

```
void UPCGManagedISKMComponent::MarkAsReused()
```

AST · строки 1174–1202

```
1176 Вызывает Super::MarkAsReused()
1178 Если (UInstancedSkinnedMeshComponent* ISKMC = GetComponent())
1181   Объявляет — FVector TentativeRootLocation = RootLocation;
1183   Если (!bHasRootLocation)
1185     Если (USceneComponent* RootComponent = ISKMC->GetAttachmentRoot())
1187       Записывает в TentativeRootLocation значение RootComponent->GetComponentLocation()
1192   Объявляет — const FTransform NewComponentWorldTransform(FQuat::Identity, TentativeRootLocation, FVector::OneVector);
1194   Если (!ISKMC->GetComponentTransform().Equals(NewComponentWorldTransform, UE_DOUBLE_SMALL_NUMBER))
1197     Вызывает ISKMC->UnregisterComponent()
1198     Вызывает ISKMC->SetWorldTransform(NewComponentWorldTransform)
1199     Вызывает ISKMC->RegisterComponent()
```

<a id="sym-571145"></a>

## UPCGManagedISKMComponent::SetRootLocation

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1204 · function

```
void UPCGManagedISKMComponent::SetRootLocation(const FVector & InRootLocation)
```

AST · строки 1204–1208

```
1206 Записывает в bHasRootLocation значение true
1207 Записывает в RootLocation значение InRootLocation
```

<a id="sym-571146"></a>

## UPCGManagedISKMComponent::GetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1210 · function

```
UInstancedSkinnedMeshComponent * UPCGManagedISKMComponent::GetComponent() const
```

AST · строки 1210–1214

```
1212 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGManagedISKMComponent::GetComponent)
1213 Возвращает Cast<UInstancedSkinnedMeshComponent>(GeneratedComponent.Get())
```

<a id="sym-571147"></a>

## UPCGManagedISKMComponent::SetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1216 · function

```
void UPCGManagedISKMComponent::SetComponent(UInstancedSkinnedMeshComponent * InComponent)
```

Выполняет присваивание GeneratedComponent из InComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1216–1219

```
1218 Записывает в GeneratedComponent значение InComponent
```

<a id="sym-571148"></a>

## UPCGManagedSplineMeshComponent::PostLoad

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1221 · function

```
void UPCGManagedSplineMeshComponent::PostLoad()
```

AST · строки 1221–1227

```
1223 Вызывает Super::PostLoad()
1226 Вызывает CacheAndGetComponent()
```

<a id="sym-571149"></a>

## UPCGManagedSplineMeshComponent::ForgetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1229 · function

```
void UPCGManagedSplineMeshComponent::ForgetComponent()
```

AST · строки 1229–1233

```
1231 Вызывает Super::ForgetComponent()
1232 Вызывает CachedGeneratedComponent.Reset()
```

<a id="sym-571150"></a>

## UPCGManagedSplineMeshComponent::GetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1235 · function

```
USplineMeshComponent * UPCGManagedSplineMeshComponent::GetComponent() const
```

AST · строки 1235–1248

```
1239 Объявляет — PCG::TSharedScopeLock ReadLock(CachedLock);
1240 Если (USplineMeshComponent* GeneratedComponentPtr = CachedGeneratedComponent.Get())
1242   Возвращает GeneratedComponentPtr
1247 Возвращает CacheAndGetComponent()
```

<a id="sym-571151"></a>

## UPCGManagedSplineMeshComponent::SetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1250 · function

```
void UPCGManagedSplineMeshComponent::SetComponent(USplineMeshComponent * InComponent)
```

AST · строки 1250–1254

```
1252 Записывает в GeneratedComponent значение InComponent
1253 Записывает в CachedGeneratedComponent значение InComponent
```

<a id="sym-571152"></a>

## UPCGManagedSplineMeshComponent::CacheAndGetComponent

Plugins/PCG/Source/PCG/Private/PCGManagedResource.cpp, строка 1256 · function

```
USplineMeshComponent * UPCGManagedSplineMeshComponent::CacheAndGetComponent() const
```

AST · строки 1256–1267

```
1258 Объявляет — PCG::TUniqueScopeLock WriteLock(CachedLock);
1259 Объявляет — USplineMeshComponent* GeneratedComponentPtr = CachedGeneratedComponent.Get();
1260 Если (!GeneratedComponentPtr)
1262   Записывает в GeneratedComponentPtr значение Cast<USplineMeshComponent>(GeneratedComponent.Get())
1263   Записывает в CachedGeneratedComponent значение GeneratedComponentPtr
1266 Возвращает GeneratedComponentPtr
```

<a id="sym-571153"></a>

## FPCGManagedResourceContainerHelper::ForgetAll

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 18 · function

```
void FPCGManagedResourceContainerHelper::ForgetAll()
```

AST · строки 18–32

```
20 Вызывает check(IsValid())
21 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
23 Перебор — for (TObjectPtr<UPCGManagedResource>& ManagedResource : Container->GeneratedResources)
25   Если (UPCGManagedResource* ValidManagedResource = GetValid(ManagedResource))
27     Вызывает ValidManagedResource->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
31 Вызывает Container->GeneratedResources.Empty()
```

<a id="sym-571154"></a>

## FPCGManagedResourceContainerHelper::AddManagedResource

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 34 · function

```
void FPCGManagedResourceContainerHelper::AddManagedResource(UPCGManagedResource * InManagedResource)
```

AST · строки 34–39

```
36 Вызывает check(IsValid())
38 Вызывает AddManagedResourceInternal(InManagedResource, Owner->GetExecutionState().GetManagedResourceContainerLock())
```

<a id="sym-571155"></a>

## FPCGManagedResourceContainerHelper::AddManagedResourceNoLock

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 41 · function

```
void FPCGManagedResourceContainerHelper::AddManagedResourceNoLock(UPCGManagedResource * InManagedResource)
```

Передаёт управление AddManagedResourceInternal с аргументами InManagedResource, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает AddManagedResourceInternal(InManagedResource, nullptr)
```

<a id="sym-571156"></a>

## FPCGManagedResourceContainerHelper::AddManagedResourceInternal

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 46 · function

```
void FPCGManagedResourceContainerHelper::AddManagedResourceInternal(UPCGManagedResource * InManagedResource,FTransactionallySafeCriticalSection * InLock)
```

AST · строки 46–58

```
48 Вызывает check(IsValid())
50 Вызывает PCGGeneratedResourcesLogging::LogAddToManagedResources(Owner, InManagedResource)
51 Если (InManagedResource)
53   Объявляет — PCG::TScopeLock ResourcesLock(InLock);
54   Вызывает ensure(!Container->bAreResourcesInaccessible)
55   Вызывает Container->GeneratedResources.Add(InManagedResource)
56   Вызывает Owner->GetExecutionState().OnManagedResourceAdded(InManagedResource)
```

<a id="sym-571157"></a>

## FPCGManagedResourceContainerHelper::RemoveManagedResourceAtNoLock

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 60 · function

```
void FPCGManagedResourceContainerHelper::RemoveManagedResourceAtNoLock(int32 ResourceIndex)
```

AST · строки 60–64

```
62 Вызывает check(IsValid())
63 Вызывает Container->GeneratedResources.RemoveAtSwap(ResourceIndex)
```

<a id="sym-571158"></a>

## FPCGManagedResourceContainerHelper::RemoveManagedResourceNoLock

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 65 · function

```
void FPCGManagedResourceContainerHelper::RemoveManagedResourceNoLock(UPCGManagedResource * InManagedResource)
```

AST · строки 65–69

```
67 Вызывает check(IsValid())
68 Вызывает Container->GeneratedResources.Remove(InManagedResource)
```

<a id="sym-571159"></a>

## FPCGManagedResourceContainerHelper::SetManagedResources

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 71 · function

```
void FPCGManagedResourceContainerHelper::SetManagedResources(TArray<TObjectPtr<UPCGManagedResource>> InManagedResources)
```

AST · строки 71–91

```
73 Вызывает check(IsValid())
74 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
79 Вызывает ensure(Container->GeneratedResources.IsEmpty())
81 Записывает в Container->GeneratedResources значение MoveTemp(InManagedResources)
84 Цикл — for (int32 ResourceIndex = Container->GeneratedResources.Num() - 1; ResourceIndex >= 0; --ResourceIndex)
86   Если (!Container->GeneratedResources[ResourceIndex])
88     Вызывает Container->GeneratedResources.RemoveAtSwap(ResourceIndex)
```

<a id="sym-571160"></a>

## FPCGManagedResourceConstContainerHelper::GetManagedResourcesCopy

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 93 · function

```
TArray<TObjectPtr<UPCGManagedResource>> FPCGManagedResourceConstContainerHelper::GetManagedResourcesCopy() const
```

AST · строки 93–104

```
95 Вызывает check(IsValid())
96 Объявляет — TArray<TObjectPtr<UPCGManagedResource>> ManagedResourcesCopy;
99 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
100 Записывает в ManagedResourcesCopy значение Container->GeneratedResources
103 Возвращает ManagedResourcesCopy
```

<a id="sym-571161"></a>

## FPCGManagedResourceContainerHelper::CleanupUnusedManagedResources

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 106 · function

```
void FPCGManagedResourceContainerHelper::CleanupUnusedManagedResources()
```

AST · строки 106–146

```
108 Вызывает check(IsValid())
109 Вызывает PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResources(Owner, Container->GeneratedResources)
111 Объявляет — TSet<TSoftObjectPtr<AActor>> ActorsToDelete;
114 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
115 Вызывает ensure(!Container->bAreResourcesInaccessible)
116 Цикл — for (int32 ResourceIndex = Container->GeneratedResources.Num() - 1; ResourceIndex >= 0; --ResourceIndex)
118   Объявляет — UPCGManagedResource* Resource = GetValid(Container->GeneratedResources[ResourceIndex]);
120   Вызывает PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesResource(Owner, Resource)
122   Если (!Resource)
124     Вызывает UE_LOGF(LogPCG, Error, "[UPCGComponent::CleanupUnusedManagedResources] Null generated resource encountered on execution source \"%ls\".", *Owner->GetExecutionState().GetDebugName())
127   Если (!Resource || Resource->ReleaseIfUnused(ActorsToDelete))
129     Ветка препроцессора — #if WITH_EDITOR
130       Если (Resource && !Resource->IsMarkedTransientOnLoad())
132         Вызывает Resource->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
135     Вызывает Container->GeneratedResources.RemoveAtSwap(ResourceIndex)
140 Если (ActorsToDelete.Num() > 0)
142   Вызывает UPCGActorHelpers::DeleteActors(Owner->GetExecutionState().GetWorld(), ActorsToDelete.Array())
145 Вызывает PCGGeneratedResourcesLogging::LogCleanupUnusedManagedResourcesFinished(Owner, Container->GeneratedResources)
```

<a id="sym-571162"></a>

## FPCGManagedResourceContainerHelper::Cleanup

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 148 · function

```
void FPCGManagedResourceContainerHelper::Cleanup(bool bReleaseManagedResources)
```

AST · строки 148–184

```
150 Вызывает check(IsValid())
152 Объявляет — TSet<TSoftObjectPtr<AActor>> ActorsToDelete;
153 Объявляет — FPCGManagedActorLoadingScope Scope;
155 Если (!bReleaseManagedResources && UPCGManagedResource::DebugForcePurgeAllResourcesOnGenerate())
157   Записывает в bReleaseManagedResources значение true
160 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
161 Вызывает ensure(!Container->bAreResourcesInaccessible)
162 Вызывает Scope.AddResources(Owner, Container->GeneratedResources)
163 Цикл — for (int32 ResourceIndex = Container->GeneratedResources.Num() - 1; ResourceIndex >= 0; --ResourceIndex)
166   Объявляет — UPCGManagedResource* Resource = Container->GeneratedResources[ResourceIndex];
168   Вызывает PCGGeneratedResourcesLogging::LogCleanupLocalImmediateResource(Owner, Resource)
170   Если (!Resource || Resource->Release(bReleaseManagedResources, ActorsToDelete))
172     Ветка препроцессора — #if WITH_EDITOR
173       Если (Resource && !Resource->IsMarkedTransientOnLoad())
175         Вызывает Resource->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
179     Вызывает Container->GeneratedResources.RemoveAt(ResourceIndex)
183 Вызывает UPCGActorHelpers::DeleteActors(Owner->GetExecutionState().GetWorld(), ActorsToDelete.Array())
```

<a id="sym-571163"></a>

## FPCGManagedResourceContainerHelper::ForEachManagedResource

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 186 · function

```
void FPCGManagedResourceContainerHelper::ForEachManagedResource(TFunctionRef<void (UPCGManagedResource *)> InFunction)
```

AST · строки 186–199

```
188 Вызывает check(IsValid())
190 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
191 Вызывает ensure(!Container->bAreResourcesInaccessible)
192 Перебор — for (TObjectPtr<UPCGManagedResource>& ManagedResource : Container->GeneratedResources)
194   Если (ManagedResource)
196     Вызывает InFunction(ManagedResource)
```

<a id="sym-571164"></a>

## FPCGManagedResourceConstContainerHelper::ForEachConstManagedResource

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 201 · function

```
void FPCGManagedResourceConstContainerHelper::ForEachConstManagedResource(TFunctionRef<void (const UPCGManagedResource *)> InFunction) const
```

AST · строки 201–214

```
203 Вызывает check(IsValid())
205 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
206 Вызывает ensure(!Container->bAreResourcesInaccessible)
207 Перебор — for (const TObjectPtr<UPCGManagedResource>& ManagedResource : Container->GeneratedResources)
209   Если (ManagedResource)
211     Вызывает InFunction(ManagedResource)
```

<a id="sym-571165"></a>

## FPCGManagedResourceConstContainerHelper::IsAnyObjectManagedByResource

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 216 · function

```
bool FPCGManagedResourceConstContainerHelper::IsAnyObjectManagedByResource(const TArrayView<const UObject * > InObjects) const
```

AST · строки 216–246

```
218 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGManagedResourceContainerHelper::IsAnyObjectManagedByResource)
220 Вызывает check(IsValid())
222 Если (!ensure(!Container->bAreResourcesInaccessible))
224   Возвращает false
227 Объявляет — bool bIsManagedByResource = false;
228 Вызывает ForEachConstManagedResource([&bIsManagedByResource, &InObjects](const UPCGManagedResource* ManagedResource) { if (bIsManagedByResource || !ManagedResource) { return; } for (const UObject* Object : InObjects) { if (ManagedResource->IsManaging(Object)) { bIsManagedByResource = true; break; } } })
245 Возвращает bIsManagedByResource
```

<a id="sym-571166"></a>

## FPCGManagedResourceConstContainerHelper::IsAnyObjectManagedByResource::__anon54cbd7750102

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 229 · function

```
FPCGManagedResourceConstContainerHelper::IsAnyObjectManagedByResource::__anon54cbd7750102(const UPCGManagedResource* ManagedResource)
```

Лямбда AST · строки 229–243

```
228 Захват лямбды — [&bIsManagedByResource, &InObjects]
230 Если (bIsManagedByResource || !ManagedResource)
232   Завершает вызов без значения
235 Перебор — for (const UObject* Object : InObjects)
237   Если (ManagedResource->IsManaging(Object))
239     Записывает в bIsManagedByResource значение true
240     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-571167"></a>

## FPCGManagedResourceContainerHelper::MarkResourcesAsTransientOnLoad

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 250 · function

```
void FPCGManagedResourceContainerHelper::MarkResourcesAsTransientOnLoad()
```

AST · строки 250–263

```
252 Вызывает check(IsValid())
254 Перебор — for (TObjectPtr<UPCGManagedResource>& GeneratedResource : Container->GeneratedResources)
256   Если (GeneratedResource)
258     Вызывает GeneratedResource->MarkTransientOnLoad()
262 Записывает в Container->LoadedPreviewResources значение Container->GeneratedResources
```

<a id="sym-571168"></a>

## FPCGManagedResourceContainerHelper::ChangeTransientState

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 265 · function

```
bool FPCGManagedResourceContainerHelper::ChangeTransientState(EPCGEditorDirtyMode NewEditingMode)
```

AST · строки 265–298

```
267 Вызывает check(IsValid())
269 Объявляет — bool bShouldMarkDirty = false;
271 Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
272 Вызывает ensure(!Container->bAreResourcesInaccessible)
274 Перебор — for (TObjectPtr<UPCGManagedResource>& GeneratedResource : Container->GeneratedResources)
276   Если (GeneratedResource)
280     Если (NewEditingMode == EPCGEditorDirtyMode::Preview && GeneratedResource->IsMarkedTransientOnLoad())
282       Переходит к следующей итерации — continue;
285     Вызывает GeneratedResource->ChangeTransientState(NewEditingMode)
286     Записывает в bShouldMarkDirty значение true
292 Если (NewEditingMode != EPCGEditorDirtyMode::Preview)
294   Обновляет bShouldMarkDirty операцией |= с DeletePreviewResources()
297 Возвращает bShouldMarkDirty
```

<a id="sym-571169"></a>

## FPCGManagedResourceContainerHelper::DeletePreviewResources

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 300 · function

```
bool FPCGManagedResourceContainerHelper::DeletePreviewResources()
```

AST · строки 300–330

```
302 Вызывает check(IsValid())
304 Объявляет — bool bResourceWasReleased = false;
306 Объявляет — TSet<TSoftObjectPtr<AActor>> ActorsToDelete;
308 Перебор — for (TObjectPtr<UPCGManagedResource> ResourceToRelease : Container->LoadedPreviewResources)
310   Если (!Container->GeneratedResources.Contains(ResourceToRelease))
313     Вызывает ResourceToRelease->ChangeTransientState(EPCGEditorDirtyMode::Normal)
314     Вызывает ResourceToRelease->Release(/*bHardRelease=*/true, ActorsToDelete)
315     Записывает в bResourceWasReleased значение true
319   Вызывает ensure(!ResourceToRelease->IsMarkedTransientOnLoad())
322 Вызывает Container->LoadedPreviewResources.Empty()
324 Если (!ActorsToDelete.IsEmpty())
326   Вызывает UPCGActorHelpers::DeleteActors(Owner->GetExecutionState().GetWorld(), ActorsToDelete.Array())
329 Возвращает bResourceWasReleased
```

<a id="sym-571170"></a>

## FPCGManagedResourceContainerHelper::BeginPreviewSave

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 332 · function

```
void FPCGManagedResourceContainerHelper::BeginPreviewSave(TArray<TObjectPtr<UPCGManagedResource>> & OutGeneratedCopy)
```

AST · строки 332–338

```
334 Вызывает check(IsValid())
336 Записывает в OutGeneratedCopy значение Container->GeneratedResources
337 Записывает в Container->GeneratedResources значение Container->LoadedPreviewResources
```

<a id="sym-571171"></a>

## FPCGManagedResourceContainerHelper::EndPreviewSave

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 340 · function

```
void FPCGManagedResourceContainerHelper::EndPreviewSave(const TArray<TObjectPtr<UPCGManagedResource>> & InGeneratedCopy)
```

AST · строки 340–345

```
342 Вызывает check(IsValid())
344 Записывает в Container->GeneratedResources значение InGeneratedCopy
```

<a id="sym-571172"></a>

## FPCGManagedResourceContainerHelper::EndPlay

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 349 · function

```
void FPCGManagedResourceContainerHelper::EndPlay()
```

AST · строки 349–379

```
351 Вызывает check(IsValid())
353 Если (ensure(!Container->bAreResourcesInaccessible))
355   Объявляет — PCG::TScopeLock ResourcesLock(Owner->GetExecutionState().GetManagedResourceContainerLock());
357   Цикл — for (int32 ResourceIndex = Container->GeneratedResources.Num() - 1; ResourceIndex >= 0; --ResourceIndex)
359     Если (!Container->GeneratedResources[ResourceIndex])
362       Вызывает Container->GeneratedResources.RemoveAtSwap(ResourceIndex)
364     Иначе
364       Если (Container->GeneratedResources[ResourceIndex]->ReleaseOnTeardown())
366         Если (Container->GeneratedResources[ResourceIndex])
368           Объявляет — TSet<TSoftObjectPtr<AActor>> ActorsToDelete;
369           Вызывает Container->GeneratedResources[ResourceIndex]->Release(/*bHardRelease=*/true, ActorsToDelete)
372           Вызывает ensure(ActorsToDelete.IsEmpty())
375         Вызывает Container->GeneratedResources.RemoveAtSwap(ResourceIndex)
```

<a id="sym-571173"></a>

## FPCGManagedResourceContainerHelper::CreateCleanupTask

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 381 · function

```
TSharedPtr<FPCGManagedResourceContainerHelper::FCleanupTask> FPCGManagedResourceContainerHelper::CreateCleanupTask()
```

AST · строки 381–389

```
383 Вызывает check(IsValid())
385 Объявляет — TSharedPtr<FCleanupTask> CleanupTask = MakeShared<FCleanupTask>();
386 Записывает в CleanupTask->WeakExecutionSource значение Owner
388 Возвращает CleanupTask
```

<a id="sym-571174"></a>

## FPCGManagedResourceContainerHelper::FCleanupTask::Abort

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 391 · function

```
void FPCGManagedResourceContainerHelper::FCleanupTask::Abort()
```

Границы Ctags · строки 391–405

```
394 Если (!WeakExecutionSource.IsValid())
396   Завершает вызов без значения
399 Объявляет — FPCGManagedResourceContainer* ManagedResourceContainer = WeakExecutionSource->GetExecutionState().GetManagedResourceContainer();
400 Если (ManagedResourceContainer)
402   Объявляет — PCG::TScopeLock ContainerLock(WeakExecutionSource->GetExecutionState().GetManagedResourceContainerLock());
403   Записывает в ManagedResourceContainer->bAreResourcesInaccessible значение false
```

<a id="sym-571175"></a>

## FPCGManagedResourceContainerHelper::FCleanupTask::Execute

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 407 · function

```
bool FPCGManagedResourceContainerHelper::FCleanupTask::Execute(bool bReleaseManagedResources)
```

Границы Ctags · строки 407–545

```
409 Объявляет — IPCGGraphExecutionSource* ExecutionSource = WeakExecutionSource.Get();
410 Если (!ExecutionSource)
412   Возвращает true
415 Объявляет — FPCGManagedResourceContainer* ManagedResourceContainer = ExecutionSource->GetExecutionState().GetManagedResourceContainer();
416 Если (!ManagedResourceContainer)
418   Возвращает true
421 Объявляет — PCG::TScopeLock ContainerLock(ExecutionSource->GetExecutionState().GetManagedResourceContainerLock());
424 Если (bIsFirstIteration)
426   Вызывает ensure(!ManagedResourceContainer->bAreResourcesInaccessible)
427   Записывает в ManagedResourceContainer->bAreResourcesInaccessible значение true
428   Записывает в ResourceIndex значение ManagedResourceContainer->GeneratedResources.Num() - 1
429   Записывает в bIsFirstIteration значение false
430   Вызывает AddResources(WeakExecutionSource.Get(), ManagedResourceContainer->GeneratedResources)
434 Если (ResourceIndex >= 0)
436   Объявляет — UPCGManagedResource* Resource = ManagedResourceContainer->GeneratedResources[ResourceIndex];
438   Если (!Resource)
440     Вызывает UE_LOGF(LogPCG, Error, "[FPCGManagedResourceContainerHelper::FCleanupTask::Execute] Null generated resource encountered on execution source \"%ls\".", *ExecutionSource->GetExecutionState().GetDebugName())
443   Вызывает PCGGeneratedResourcesLogging::LogCreateCleanupTaskResource(WeakExecutionSource.Get(), Resource)
445   Если (!Resource || Resource->Release(bReleaseManagedResources, ActorsToDelete))
447     Ветка препроцессора — #if WITH_EDITOR
448       Если (Resource && !Resource->IsMarkedTransientOnLoad())
450         Вызывает Resource->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
454     Вызывает ManagedResourceContainer->GeneratedResources.RemoveAtSwap(ResourceIndex)
457   Операция — ResourceIndex--
460   Возвращает false
462 Иначе
464   Записывает в ManagedResourceContainer->bAreResourcesInaccessible значение false
467 Объявляет — TSet<FName> DeletedActorFolders;
469 Если (UWorld* World = ExecutionSource->GetExecutionState().GetWorld())
471   Объявляет — const TArray<TSoftObjectPtr<AActor>> ActorsToDeleteSoft = ActorsToDelete.Array();
473   Ветка препроцессора — #if WITH_EDITOR
474     Перебор — for (const TSoftObjectPtr<AActor>& Actor : ActorsToDelete)
476       Если (Actor.IsValid())
478         Объявляет — FName ActorFolderPath = Actor->GetFolderPath();
479         Если (ActorFolderPath != NAME_None)
481           Вызывает DeletedActorFolders.Add(ActorFolderPath)
487   Вызывает UPCGActorHelpers::DeleteActors(World, ActorsToDeleteSoft)
490 Ветка препроцессора — #if WITH_EDITOR
491   Если (UWorld* ThisWorld = ExecutionSource->GetExecutionState().GetWorld(); ThisWorld && GEditor)
493     Перебор — for (FName FolderPath : DeletedActorFolders)
495       Объявляет — FFolder GeneratedFolder(FFolder::GetWorldRootFolder(ThisWorld).GetRootObject(), FolderPath);
496       Объявляет — const bool bFolderExists = GeneratedFolder.IsValid() && FActorFolders::Get().ContainsFolder(*ThisWorld, GeneratedFolder);
497       Объявляет — bool bFoundActors = false;
499       Если (bFolderExists)
501         Объявляет — TSet<FName> Folders{ GeneratedFolder.GetPath() };
502         Вызывает FActorFolders::ForEachActorInFolders(*ThisWorld, Folders, [&bFoundActors](AActor* InActor) { if (InActor) { bFoundActors = true; return false; } else { return true; } })
516       Если (bFolderExists && !bFoundActors)
519         Объявляет — TArray<FFolder> SubfoldersToDelete;
520         Вызывает FActorFolders::Get().ForEachFolder(*ThisWorld, [&GeneratedFolder, &SubfoldersToDelete](const FFolder& InFolder) { if (InFolder.IsChildOf(GeneratedFolder)) { SubfoldersToDelete.Add(InFolder); } return true; })
530         Перебор — for (const FFolder& FolderToDelete : SubfoldersToDelete)
532           Вызывает FActorFolders::Get().DeleteFolder(*ThisWorld, FolderToDelete)
536         Вызывает FActorFolders::Get().DeleteFolder(*ThisWorld, GeneratedFolder)
542 Вызывает PCGGeneratedResourcesLogging::LogCreateCleanupTaskFinished(ExecutionSource, &ManagedResourceContainer->GeneratedResources)
544 Возвращает true
```

<a id="sym-571176"></a>

## FPCGManagedResourceContainerHelper::FCleanupTask::Execute::__anon54cbd7750202

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 503 · function

```
FPCGManagedResourceContainerHelper::FCleanupTask::Execute::__anon54cbd7750202(AActor* InActor)
```

Лямбда AST · строки 503–513

```
502 Захват лямбды — [&bFoundActors]
504 Если (InActor)
506   Записывает в bFoundActors значение true
507   Возвращает false
509 Иначе
511   Возвращает true
```

<a id="sym-571177"></a>

## FPCGManagedResourceContainerHelper::FCleanupTask::Execute::__anon54cbd7750302

Plugins/PCG/Source/PCG/Private/PCGManagedResourceContainer.cpp, строка 521 · function

```
FPCGManagedResourceContainerHelper::FCleanupTask::Execute::__anon54cbd7750302(const FFolder& InFolder)
```

Лямбда AST · строки 521–528

```
520 Захват лямбды — [&GeneratedFolder, &SubfoldersToDelete]
522 Если (InFolder.IsChildOf(GeneratedFolder))
524   Вызывает SubfoldersToDelete.Add(InFolder)
527 Возвращает true
```

<a id="sym-571178"></a>

## LLM_DEFINE_TAG

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 43 · prototype

```
LLM_DEFINE_TAG(PCG)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-571179"></a>

## PCGModule::FPCGGraphExecutionSourceProvider::FPCGGraphExecutionSourceProvider

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 61 · function

```
PCGModule::FPCGGraphExecutionSourceProvider::FPCGGraphExecutionSourceProvider()
```

AST · строки 61–69

```
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (GEngine)
66     Вызывает GEngine->OnLevelActorDeleted().AddRaw(this, &FPCGGraphExecutionSourceProvider::OnLevelActorDeleted)
```

<a id="sym-571180"></a>

## PCGModule::FPCGGraphExecutionSourceProvider::~FPCGGraphExecutionSourceProvider

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 71 · function

```
PCGModule::FPCGGraphExecutionSourceProvider::~FPCGGraphExecutionSourceProvider()
```

AST · строки 71–79

```
73 Ветка препроцессора — #if WITH_EDITOR
74   Если (GEngine)
76     Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
```

<a id="sym-571181"></a>

## PCGModule::FPCGGraphExecutionSourceProvider::GatherExecutionSources

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 81 · function

```
TArray<FPCGGraphExecutionSourceDescriptor> PCGModule::FPCGGraphExecutionSourceProvider::GatherExecutionSources() const
```

AST · строки 81–121

```
83 Объявляет — const TStaticArray<const UClass*, 3> ClassToGather = { UPCGComponent::StaticClass(), UPCGDefaultExecutionSource::StaticClass(), UPCGRuntimeGenExecutionSource::StaticClass() };
90 Объявляет — TArray<UObject*> PCGSources;
92 Перебор — for (const UClass* Class : ClassToGather)
94   Вызывает GetObjectsOfClass(Class, PCGSources, /*bIncludeDerivedClasses=*/true)
97 Объявляет — TArray<FPCGGraphExecutionSourceDescriptor> ExecutionSources;
99 Перебор — for (UObject* PCGSource : PCGSources)
101   Объявляет — IPCGGraphExecutionSource* ExecutionSource = CastChecked<IPCGGraphExecutionSource>(PCGSource, ECastCheckedType::NullAllowed);
103   Объявляет — bool bIsValid = IsValid(PCGSource) && ExecutionSource->GetExecutionState().GetGraph();
105   Если (UPCGComponent* Component = Cast<UPCGComponent>(ExecutionSource))
107     Обновляет bIsValid операцией &= с Component->IsRegistered()
110   Если (bIsValid)
112     Объявляет — FPCGGraphExecutionSourceDescriptor Descriptor = { /*ExecutionSource=*/ ExecutionSource};
113     Ветка препроцессора — #if WITH_EDITOR
114       Записывает в Descriptor.bShowInDebugger значение true
116     Вызывает ExecutionSources.Add(MoveTemp(Descriptor))
120 Возвращает ExecutionSources
```

<a id="sym-571182"></a>

## PCGModule::FPCGGraphExecutionSourceProvider::OnLevelActorDeleted

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 125 · function

```
void PCGModule::FPCGGraphExecutionSourceProvider::OnLevelActorDeleted(AActor * InActor)
```

Передаёт управление BroadcastExecutionSourcesChanged без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает BroadcastExecutionSourcesChanged()
```

<a id="sym-571183"></a>

## FPCGModule::GetPCGModuleChecked

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 137 · function

```
FPCGModule & FPCGModule::GetPCGModuleChecked()
```

Границы Ctags · строки 137–141

```
139 Вызывает check(PCGModule::PCGModulePtr)
140 Возвращает *PCGModule::PCGModulePtr
```

<a id="sym-571184"></a>

## FPCGModule::GetPCGModule

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 143 · function

```
FPCGModule * FPCGModule::GetPCGModule()
```

AST · строки 143–146

```
145 Возвращает PCGModule::PCGModulePtr
```

<a id="sym-571185"></a>

## FPCGModule::GetConstDataTypeRegistry

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 148 · function

```
const FPCGDataTypeRegistry & FPCGModule::GetConstDataTypeRegistry()
```

Границы Ctags · строки 148–152

```
150 Вызывает checkf(IsPCGModuleLoaded(), TEXT("%s"), PCGModule::DataTypeRegistryError)
151 Возвращает GetPCGModuleChecked().DataTypeRegistry
```

<a id="sym-571186"></a>

## FPCGModule::GetMutableDataTypeRegistry

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 154 · function

```
FPCGDataTypeRegistry & FPCGModule::GetMutableDataTypeRegistry()
```

Границы Ctags · строки 154–158

```
156 Вызывает checkf(IsPCGModuleLoaded(), TEXT("%s"), PCGModule::DataTypeRegistryError)
157 Возвращает GetPCGModuleChecked().DataTypeRegistry
```

<a id="sym-571187"></a>

## FPCGModule::IsPCGModuleLoaded

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 160 · function

```
bool FPCGModule::IsPCGModuleLoaded()
```

Результат определяет оператор != для левого операнда PCGModule::PCGModulePtr и правого операнда nullptr.

AST · строки 160–163

```
162 Возвращает PCGModule::PCGModulePtr != nullptr
```

<a id="sym-571188"></a>

## FPCGModule::StartupModule

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 165 · function

```
void FPCGModule::StartupModule()
```

AST · строки 165–227

```
167 Вызывает LLM_SCOPE_BYTAG(PCG)
170 Вызывает check(!PCGModule::PCGModulePtr)
171 Записывает в PCGModule::PCGModulePtr значение this
173 Ветка препроцессора — #if WITH_EDITOR
174   Вызывает PCGDeterminismTests::FNativeTestRegistry::Create()
176   Вызывает RegisterNativeElementDeterminismTests()
178   Вызывает FEngineShowFlags::RegisterCustomShowFlag(PCGEngineShowFlags::Debug, /*DefaultEnabled=*/true, EShowFlagGroup::SFG_Developer, LOCTEXT("ShowFlagDisplayName", "PCG Debug"))
180   Объявляет — const FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("PCG"))->GetBaseDir(), TEXT("Shaders"));
181   Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/PCG"), PluginShaderDir)
183   Вызывает LoadAdditionalKernelSources()
187 Вызывает AttributeAccessorFactory.RegisterDefaultMethods()
188 Вызывает AttributeAccessorFactory.RegisterMethods<UPCGBasePointData>(UPCGBasePointData::GetPointAccessorMethods())
190 Вызывает AttributeAccessorFactory.RegisterMethods<UPCGPointData>(UPCGPointData::GetPointAccessorMethods())
191 Вызывает AttributeAccessorFactory.RegisterMethods<UPCGPolygon2DData>(UPCGPolygon2DData::GetPolygon2DAccessorMethods())
192 Вызывает AttributeAccessorFactory.RegisterMethods<UPCGSplineData>(UPCGSplineData::GetSplineAccessorMethods())
194 Вызывает DataViewRegistry.RegisterPropertySelector(UPCGData::StaticClass(), MakeUnique<FPCGDataViewPropertySelector>())
195 Вызывает DataViewRegistry.RegisterPropertySelector(UPCGBasePointData::StaticClass(), MakeUnique<FPCGDataViewBasePointDataPropertySelector>())
196 Вызывает DataViewRegistry.RegisterPropertySelector(UPCGSplineData::StaticClass(), MakeUnique<FPCGDataViewSplinePropertySelector>())
198 Вызывает DataViewRegistry.RegisterConverter(UPCGParamData::StaticClass(), UPCGDataViewJsonConverter::StaticClass())
199 Вызывает DataViewRegistry.RegisterConverter(UPCGSpatialData::StaticClass(), UPCGDataViewJsonConverter::StaticClass())
200 Вызывает DataViewRegistry.RegisterConverter(UPCGData::StaticClass(), UPCGDataViewCSVConverter::StaticClass())
202 Вызывает ChangeTrackingRegistry.RegisterGetExecutionSourcesFromSelectionKey(AActor::StaticClass(), FPCGGetExecutionSourcesFromSelectionKey::CreateStatic(&UPCGActorHelpers::GetExecutionSourcesFromSelectionKey))
204 Вызывает PhysicsRegistry.RegisterHitResultFilter(PCGModule::PCGHitResultFilter_PrimitiveComponent, FPCGFilterHitResult::CreateStatic(&PCGWorldQueryHelpers::FilterRayHitResult))
205 Вызывает PhysicsRegistry.RegisterOverlapResultFilter(PCGModule::PCGOverlapResultFilter_PrimitiveComponent, FPCGFilterOverlapResult::CreateStatic(&PCGWorldQueryHelpers::FilterOverlapResult))
206 Вызывает PhysicsRegistry.RegisterApplyHitResultAttributes(PCGModule::PCGApplyHitResultAttributes_PrimitiveComponent, FPCGApplyHitResultAttributes::CreateStatic(&PCGWorldQueryHelpers::ApplyHitResultAttributes))
208 Ветка препроцессора — #if WITH_EDITOR
209   Вызывает ObjectHashFactory.RegisterObjectHashContextFactory(UPCGGraphInterface::StaticClass(), FPCGOnCreateObjectHashContext::CreateStatic(&FPCGGraphHashContext::MakeInstance))
210   Вызывает ObjectHashFactory.RegisterObjectHashContextFactory(UPCGSettingsInterface::StaticClass(), FPCGOnCreateObjectHashContext::CreateStatic(&FPCGSettingsHashContext::MakeInstance))
214 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FPCGModule::PreExit)
217 Если (IPluginManager::Get().GetLastCompletedLoadingPhase() >= ELoadingPhase::PostEngineInit)
219   Вызывает OnPostInitEngine()
221 Иначе
223   Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FPCGModule::OnPostInitEngine)
226 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FPCGModule::Tick))
```

<a id="sym-571189"></a>

## FPCGModule::ShutdownModule

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 229 · function

```
void FPCGModule::ShutdownModule()
```

AST · строки 229–243

```
232 Если (!IsEngineExitRequested())
234   Вызывает PreExit()
237 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
239 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
240 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
242 Записывает в PCGModule::PCGModulePtr значение nullptr
```

<a id="sym-571190"></a>

## FPCGModule::PreExit

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 245 · function

```
void FPCGModule::PreExit()
```

AST · строки 245–277

```
247 Вызывает DataViewRegistry.UnregisterConverter(UPCGData::StaticClass(), UPCGDataViewCSVConverter::StaticClass())
248 Вызывает DataViewRegistry.UnregisterConverter(UPCGSpatialData::StaticClass(), UPCGDataViewJsonConverter::StaticClass())
249 Вызывает DataViewRegistry.UnregisterConverter(UPCGParamData::StaticClass(), UPCGDataViewJsonConverter::StaticClass())
251 Вызывает DataViewRegistry.UnregisterPropertySelector(UPCGSplineData::StaticClass())
252 Вызывает DataViewRegistry.UnregisterPropertySelector(UPCGBasePointData::StaticClass())
253 Вызывает DataViewRegistry.UnregisterPropertySelector(UPCGData::StaticClass())
256 Вызывает AttributeAccessorFactory.UnregisterMethods<UPCGSplineData>()
257 Вызывает AttributeAccessorFactory.UnregisterMethods<UPCGPolygon2DData>()
258 Вызывает AttributeAccessorFactory.UnregisterMethods<UPCGPointData>()
259 Вызывает AttributeAccessorFactory.UnregisterMethods<UPCGBasePointData>()
260 Вызывает AttributeAccessorFactory.UnregisterDefaultMethods()
262 Вызывает DataTypeRegistry.Shutdown()
264 Вызывает GraphExecutionRegistry.Shutdown()
266 Вызывает ChangeTrackingRegistry.UnregisterGetExecutionSourcesFromSelectionKey(AActor::StaticClass())
268 Вызывает PhysicsRegistry.UnregisterHitResultFilter(PCGModule::PCGHitResultFilter_PrimitiveComponent)
269 Вызывает PhysicsRegistry.UnregisterOverlapResultFilter(PCGModule::PCGOverlapResultFilter_PrimitiveComponent)
270 Вызывает PhysicsRegistry.UnregisterApplyHitResultAttributes(PCGModule::PCGApplyHitResultAttributes_PrimitiveComponent)
272 Ветка препроцессора — #if WITH_EDITOR
273   Вызывает DeregisterNativeElementDeterminismTests()
275   Вызывает PCGDeterminismTests::FNativeTestRegistry::Destroy()
```

<a id="sym-571191"></a>

## FPCGModule::OnPostInitEngine

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 279 · function

```
void FPCGModule::OnPostInitEngine()
```

AST · строки 279–285

```
281 Вызывает LLM_SCOPE_BYTAG(PCG)
282 Вызывает DataTypeRegistry.RegisterKnownTypes()
284 Вызывает GraphExecutionRegistry.RegisterExecutionSourceProvider(MakeShared<PCGModule::FPCGGraphExecutionSourceProvider>())
```

<a id="sym-571192"></a>

## FPCGModule::ExecuteNextTick

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 287 · function

```
void FPCGModule::ExecuteNextTick(TFunction<void ()> TickFunction)
```

AST · строки 287–291

```
289 Объявляет — PCG::TScopeLock Lock(ExecuteNextTickLock);
290 Вызывает ExecuteNextTicks.Add(TickFunction)
```

<a id="sym-571193"></a>

## FPCGModule::Tick

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 293 · function

```
bool FPCGModule::Tick(float DeltaTime)
```

AST · строки 293–310

```
295 Вызывает LLM_SCOPE_BYTAG(PCG)
297 Объявляет — TArray<TFunction<void()>> LocalExecuteNextTicks;
300 Объявляет — PCG::TScopeLock Lock(ExecuteNextTickLock);
301 Записывает в LocalExecuteNextTicks значение MoveTemp(ExecuteNextTicks)
304 Перебор — for (TFunction<void()>& LocalExecuteNextTick : LocalExecuteNextTicks)
306   Вызывает LocalExecuteNextTick()
309 Возвращает true
```

<a id="sym-571194"></a>

## FPCGModule::LoadAdditionalKernelSources

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 314 · function

```
void FPCGModule::LoadAdditionalKernelSources()
```

AST · строки 314–329

```
316 Объявляет — auto LoadSources = [](TConstArrayView<FSoftObjectPath> SourcePaths) { for (const FSoftObjectPath& SourcePath : SourcePaths) { if (!ensure(SourcePath.TryLoad())) { UE_LOGF(LogPCG, Error, "Failed to load compute source asset '%ls'.", *SourcePath.ToString()); } } };
328 Вызывает LoadSources(PCGComputeKernel::GetDefaultAdditionalSourcePaths())
```

<a id="sym-571195"></a>

## FPCGModule::LoadAdditionalKernelSources::__anon5997a4a30102

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 317 · function

```
FPCGModule::LoadAdditionalKernelSources::__anon5997a4a30102(TConstArrayView<FSoftObjectPath> SourcePaths)
```

Лямбда AST · строки 317–325

```
316 Захват лямбды — []
318 Перебор — for (const FSoftObjectPath& SourcePath : SourcePaths)
320   Если (!ensure(SourcePath.TryLoad()))
322     Вызывает UE_LOGF(LogPCG, Error, "Failed to load compute source asset '%ls'.", *SourcePath.ToString())
```

<a id="sym-571196"></a>

## FPCGModule::RegisterNativeElementDeterminismTests

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 331 · function

```
void FPCGModule::RegisterNativeElementDeterminismTests()
```

AST · строки 331–335

```
333 Вызывает PCGDeterminismTests::FNativeTestRegistry::RegisterTestFunction(UPCGDifferenceSettings::StaticClass(), PCGDeterminismTests::DifferenceElement::RunTestSuite)
```

<a id="sym-571197"></a>

## FPCGModule::DeregisterNativeElementDeterminismTests

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 337 · function

```
void FPCGModule::DeregisterNativeElementDeterminismTests()
```

AST · строки 337–340

```
339 Вызывает PCGDeterminismTests::FNativeTestRegistry::DeregisterTestFunction(UPCGDifferenceSettings::StaticClass())
```

<a id="sym-571198"></a>

## FPCGModule::SetCPUOnlyExecution

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 342 · function

```
void FPCGModule::SetCPUOnlyExecution(bool bEnabled)
```

AST · строки 342–345

```
344 Записывает в FPCGModule::GetPCGModuleChecked().bIsCPUOnlyExecution значение bEnabled
```

<a id="sym-571199"></a>

## FPCGModule::IsCPUOnlyExecution

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 347 · function

```
bool FPCGModule::IsCPUOnlyExecution()
```

AST · строки 347–350

```
349 Возвращает FPCGModule::GetPCGModuleChecked().bIsCPUOnlyExecution
```

<a id="sym-571200"></a>

## FPCGModule::SetEditorOnlyGeneration

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 352 · function

```
void FPCGModule::SetEditorOnlyGeneration(bool bEnabled)
```

AST · строки 352–355

```
354 Записывает в FPCGModule::GetPCGModuleChecked().bIsEditorOnlyGeneration значение bEnabled
```

<a id="sym-571201"></a>

## FPCGModule::IsEditorOnlyGeneration

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 357 · function

```
bool FPCGModule::IsEditorOnlyGeneration()
```

AST · строки 357–360

```
359 Возвращает FPCGModule::GetPCGModuleChecked().bIsEditorOnlyGeneration
```

<a id="sym-571202"></a>

## IMPLEMENT_MODULE

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 363 · prototype

```
IMPLEMENT_MODULE(FPCGModule,PCG)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-571203"></a>

## DEFINE_LOG_CATEGORY

Plugins/PCG/Source/PCG/Private/PCGModule.cpp, строка 365 · prototype

```
DEFINE_LOG_CATEGORY(LogPCG)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-571204"></a>

## PCGNodeHelpers::GetGraphCacheDebugInfo

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 27 · function

```
void PCGNodeHelpers::GetGraphCacheDebugInfo(const UPCGNode * InNode,bool & bOutDebuggingEnabled,uint32 & OutNumCacheEntries)
```

AST · строки 27–38

```
29 Объявляет — UWorld* World = GEditor ? (GEditor->PlayWorld ? GEditor->PlayWorld.Get() : GEditor->GetEditorWorldContext().World()) : nullptr;
30 Объявляет — UPCGSubsystem* Subsystem = UPCGSubsystem::GetInstance(World);
31 Записывает в bOutDebuggingEnabled значение Subsystem && Subsystem->IsGraphCacheDebuggingEnabled()
33 Если (bOutDebuggingEnabled)
35   Объявляет — IPCGElement* Element = (InNode && InNode->GetSettings()) ? InNode->GetSettings()->GetElement().Get() : nullptr;
36   Записывает в OutNumCacheEntries значение Element ? Subsystem->GetGraphCacheEntryCount(Element) : 0
```

<a id="sym-571205"></a>

## UPCGNode::UPCGNode

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 42 · function

```
UPCGNode::UPCGNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–46

```
43 Инициализирует — : Super(ObjectInitializer)
45 Записывает в SettingsInterface значение ObjectInitializer.CreateOptionalDefaultSubobject<UPCGTrivialSettings>(this, TEXT("DefaultNodeSettings"))
```

<a id="sym-571206"></a>

## UPCGNode::PostLoad

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 48 · function

```
void UPCGNode::PostLoad()
```

AST · строки 48–83

```
50 Вызывает Super::PostLoad()
52 Ветка препроцессора — #if WITH_EDITOR
53   Если (DefaultSettings_DEPRECATED)
55     Записывает в SettingsInterface значение DefaultSettings_DEPRECATED
56     Записывает в DefaultSettings_DEPRECATED значение nullptr
59   Если (SettingsInterface)
61     Вызывает SettingsInterface->OnSettingsChangedDelegate.AddUObject(this, &UPCGNode::OnSettingsChanged)
62     Вызывает SettingsInterface->ConditionalPostLoad()
66   Если (HasAllFlags(RF_Transactional) == false)
68     Вызывает SetFlags(RF_Transactional)
71   Перебор — for (UPCGPin* InputPin : InputPins)
73     Вызывает check(InputPin)
74     Вызывает InputPin->ConditionalPostLoad()
77   Перебор — for (UPCGPin* OutputPin : OutputPins)
79     Вызывает check(OutputPin)
80     Вызывает OutputPin->ConditionalPostLoad()
```

<a id="sym-571207"></a>

## UPCGNode::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 86 · function

```
void UPCGNode::ApplyDeprecationBeforeUpdatePins()
```

AST · строки 86–126

```
88 Если (UPCGSettings* Settings = GetSettings())
90   Объявляет — const int VersionBefore = Settings->DataVersion;
93   Вызывает Settings->ApplyDeprecationBeforeUpdatePins(this, InputPins, OutputPins)
99   Объявляет — auto UpdatePinTypes = [](const TArray<FPCGPinProperties>& PinProperties, UPCGPin* Pin) { if (const FPCGPinProperties* MatchingProperties = PinProperties.FindByPredicate([Pin](const FPCGPinProperties& Prop) { return Prop.Label == Pin->Properties.Label; })) { if (!(Pin->Properties == *MatchingProperties)) { Pin->Modify(); Pin->Properties = *MatchingProperties; Pin->bPropertiesHaveChangedOnDeprecation = true; } } };
112   Перебор — for (UPCGPin* InputPin : InputPins)
114     Вызывает UpdatePinTypes(Settings->AllInputPinProperties(), InputPin)
117   Перебор — for (UPCGPin* OutputPin : OutputPins)
119     Вызывает UpdatePinTypes(Settings->AllOutputPinProperties(), OutputPin)
124   Вызывает ensure(VersionBefore == Settings->DataVersion)
```

<a id="sym-571208"></a>

## UPCGNode::ApplyDeprecationBeforeUpdatePins::__anonb71f96630102

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 100 · function

```
UPCGNode::ApplyDeprecationBeforeUpdatePins::__anonb71f96630102(const TArray<FPCGPinProperties>& PinProperties, UPCGPin* Pin)
```

Лямбда AST · строки 100–110

```
99 Захват лямбды — []
101 Если (const FPCGPinProperties* MatchingProperties = PinProperties.FindByPredicate([Pin](const FPCGPinProperties& Prop) { return Prop.Label == Pin->Properties.Label; }))
103   Если (!(Pin->Properties == *MatchingProperties))
105     Вызывает Pin->Modify()
106     Записывает в Pin->Properties значение *MatchingProperties
107     Записывает в Pin->bPropertiesHaveChangedOnDeprecation значение true
```

<a id="sym-571209"></a>

## UPCGNode::ApplyDeprecationBeforeUpdatePins::__anonb71f96630102::__anonb71f96630202

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 101 · function

```
UPCGNode::ApplyDeprecationBeforeUpdatePins::__anonb71f96630102::__anonb71f96630202(const FPCGPinProperties& Prop)
```

Лямбда AST · строки 101–101

```
101 Захват лямбды — [Pin]
101 Возвращает Prop.Label == Pin->Properties.Label
```

<a id="sym-571210"></a>

## UPCGNode::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 128 · function

```
void UPCGNode::ApplyDeprecation()
```

AST · строки 128–206

```
130 Объявляет — UPCGPin* DefaultOutputPin = OutputPins.IsEmpty() ? nullptr : OutputPins[0];
131 Перебор — for (const TObjectPtr<UPCGNode>& OutboundNode : OutboundNodes_DEPRECATED)
133   Объявляет — UPCGPin* OtherNodeInputPin = OutboundNode->InputPins.IsEmpty() ? nullptr : OutboundNode->InputPins[0];
135   Если (DefaultOutputPin && OtherNodeInputPin)
137     Вызывает DefaultOutputPin->AddEdgeTo(OtherNodeInputPin)
139   Иначе
141     Вызывает UE_LOGF(LogPCG, Error, "Unable to apply deprecation on outbound nodes")
144 Вызывает OutboundNodes_DEPRECATED.Reset()
148 Вызывает InboundEdges_DEPRECATED.Reset()
150 Перебор — for (UPCGEdge* OutboundEdge : OutboundEdges_DEPRECATED)
152   Вызывает check(OutboundEdge->InboundNode_DEPRECATED == this)
153   Вызывает check(OutboundEdge->OutboundNode_DEPRECATED)
155   Объявляет — UPCGPin* OutputPin = nullptr;
156   Если (OutboundEdge->InboundLabel_DEPRECATED == NAME_None)
158     Записывает в OutputPin значение OutputPins.IsEmpty() ? nullptr : OutputPins[0]
160   Иначе
162     Записывает в OutputPin значение GetOutputPin(OutboundEdge->InboundLabel_DEPRECATED)
165   Если (!OutputPin)
167     Вызывает UE_LOGF(LogPCG, Error, "Unable to apply deprecation on outbound edge on node '%ls' - can't find output pin '%ls'", *GetFName().ToString(), *OutboundEdge->InboundLabel_DEPRECATED.ToString())
168     Переходит к следующей итерации — continue;
171   Объявляет — UPCGNode* OtherNode = OutboundEdge->OutboundNode_DEPRECATED;
172   Если (!OtherNode)
174     Вызывает UE_LOGF(LogPCG, Error, "Unable to apply deprecation on outbound edge on node '%ls' - can't find other node", *GetFName().ToString())
175     Переходит к следующей итерации — continue;
178   Объявляет — UPCGPin* OtherNodeInputPin = nullptr;
179   Если (OutboundEdge->OutboundLabel_DEPRECATED == NAME_None)
181     Записывает в OtherNodeInputPin значение OtherNode->InputPins.IsEmpty() ? nullptr : OtherNode->InputPins[0]
183   Иначе
185     Записывает в OtherNodeInputPin значение OtherNode->GetInputPin(OutboundEdge->OutboundLabel_DEPRECATED)
188   Если (OtherNodeInputPin)
190     Вызывает OutputPin->AddEdgeTo(OtherNodeInputPin)
192   Иначе
194     Вызывает UE_LOGF(LogPCG, Error, "Unable to apply deprecation on outbound edge on node %ls output pin %ls - can't find node %ls input pin %ls", *GetFName().ToString(), *OutboundEdge->InboundLabel_DEPRECATED.ToString(), *OtherNode->GetFName().ToString(), *OutboundEdge->OutboundLabel_DEPRECATED.ToString())
197 Вызывает OutboundEdges_DEPRECATED.Reset()
199 Если (UPCGSettings* Settings = GetSettings())
201   Вызывает Settings->ApplyDeprecation(this)
204   Вызывает ensure(Settings->DataVersion == FPCGCustomVersion::LatestVersion)
```

<a id="sym-571211"></a>

## UPCGNode::ApplyStructuralDeprecation

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 208 · function

```
void UPCGNode::ApplyStructuralDeprecation()
```

AST · строки 208–214

```
210 Если (UPCGSettings* Settings = GetSettings())
212   Вызывает Settings->ApplyStructuralDeprecation(this)
```

<a id="sym-571212"></a>

## UPCGNode::RebuildAfterPaste

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 216 · function

```
void UPCGNode::RebuildAfterPaste()
```

AST · строки 216–239

```
222 Объявляет — TArray<UObject*> Objects;
223 Вызывает GetObjectsWithOuter(this, Objects, EGetObjectsFlags::None, RF_NoFlags, EInternalObjectFlags::Garbage)
225 Перебор — for (UObject* Object : Objects)
227   Если (UPCGSettingsInterface* OuteredSettingsInterface = Cast<UPCGSettingsInterface>(Object); OuteredSettingsInterface && SettingsInterface != OuteredSettingsInterface)
229     Вызывает OuteredSettingsInterface->OnSettingsChangedDelegate.RemoveAll(this)
230     Вызывает OuteredSettingsInterface->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
231     Вызывает OuteredSettingsInterface->MarkAsGarbage()
235 Если (SettingsInterface)
237   Вызывает SettingsInterface->OnSettingsChangedDelegate.AddUObject(this, &UPCGNode::OnSettingsChanged)
```

<a id="sym-571213"></a>

## UPCGNode::PreEditUndo

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 244 · function

```
void UPCGNode::PreEditUndo()
```

AST · строки 244–258

```
246 Если (SettingsInterface)
248   Вызывает SettingsInterface->OnSettingsChangedDelegate.RemoveAll(this)
251 Объявляет — UObject* Outer = GetOuter();
252 Если (UPCGGraph* PCGGraph = Cast<UPCGGraph>(Outer))
254   Вызывает PCGGraph->PreNodeUndo(this)
257 Вызывает Super::PreEditUndo()
```

<a id="sym-571214"></a>

## UPCGNode::PostEditUndo

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 260 · function

```
void UPCGNode::PostEditUndo()
```

AST · строки 260–274

```
262 Вызывает Super::PostEditUndo()
264 Если (SettingsInterface)
266   Вызывает SettingsInterface->OnSettingsChangedDelegate.AddUObject(this, &UPCGNode::OnSettingsChanged)
269 Объявляет — UObject* Outer = GetOuter();
270 Если (UPCGGraph* PCGGraph = Cast<UPCGGraph>(Outer))
272   Вызывает PCGGraph->PostNodeUndo(this)
```

<a id="sym-571215"></a>

## UPCGNode::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 277 · function

```
void UPCGNode::BeginDestroy()
```

AST · строки 277–287

```
279 Ветка препроцессора — #if WITH_EDITOR
280   Если (SettingsInterface)
282     Вызывает SettingsInterface->OnSettingsChangedDelegate.RemoveAll(this)
286 Вызывает Super::BeginDestroy()
```

<a id="sym-571216"></a>

## UPCGNode::GetGraph

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 289 · function

```
UPCGGraph * UPCGNode::GetGraph() const
```

AST · строки 289–292

```
291 Возвращает Cast<UPCGGraph>(GetOuter())
```

<a id="sym-571217"></a>

## UPCGNode::AddEdgeTo

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 294 · function

```
UPCGNode * UPCGNode::AddEdgeTo(FName FromPinLabel,UPCGNode * To,FName ToPinLabel)
```

AST · строки 294–304

```
296 Если (UPCGGraph* Graph = GetGraph())
298   Возвращает Graph->AddEdge(this, FromPinLabel, To, ToPinLabel)
300 Иначе
302   Возвращает nullptr
```

<a id="sym-571218"></a>

## UPCGNode::RemoveEdgeTo

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 306 · function

```
bool UPCGNode::RemoveEdgeTo(FName FromPinLabel,UPCGNode * To,FName ToPinLabel)
```

AST · строки 306–316

```
308 Если (UPCGGraph* Graph = GetGraph())
310   Возвращает Graph->RemoveEdge(this, FromPinLabel, To, ToPinLabel)
312 Иначе
314   Возвращает false
```

<a id="sym-571219"></a>

## UPCGNode::GetNodeTitle

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 318 · function

```
FText UPCGNode::GetNodeTitle(EPCGNodeTitleType TitleType) const
```

AST · строки 318–415

```
321 Объявляет — constexpr int NodeTitleMaxLen = 45;
324 Объявляет — auto ClipRightSide = [NodeTitleMaxLen](FString& InOutTitle, int MaxLen) { if (InOutTitle.Len() > MaxLen) { InOutTitle = InOutTitle.Left(MaxLen - 3) + TEXT("..."); } };
333 Объявляет — auto ClipLeftSide = [NodeTitleMaxLen](FString& InOutTitle, int MaxLen) { if (InOutTitle.Len() > MaxLen) { InOutTitle = TEXT("...") + InOutTitle.Right(MaxLen - 3); } };
341 Объявляет — const bool bFlipTitleLines = HasFlippedTitleLines();
342 Объявляет — const bool bIsTitleAuthored = HasAuthoredTitle();
344 Объявляет — FString GeneratedTitle = GetGeneratedTitleLine().ToString();
345 Объявляет — const bool bHasMultipleTitleLines = !GeneratedTitle.IsEmpty();
347 Объявляет — FString PrimaryTitleLine;
351 Если (!bHasMultipleTitleLines || !bFlipTitleLines || bIsTitleAuthored)
353   Записывает в PrimaryTitleLine значение GetAuthoredTitleLine().ToString()
354   Вызывает ClipRightSide(PrimaryTitleLine, NodeTitleMaxLen)
356 Иначе
358   Записывает в PrimaryTitleLine значение GeneratedTitle
361   Вызывает ClipLeftSide(PrimaryTitleLine, NodeTitleMaxLen)
365 Если (TitleType == EPCGNodeTitleType::FullTitle)
367   Объявляет — FString SecondaryTitleLine;
369   Если (bHasMultipleTitleLines)
372     Если (!bFlipTitleLines)
374       Записывает в SecondaryTitleLine значение GeneratedTitle
377       Вызывает ClipLeftSide(SecondaryTitleLine, NodeTitleMaxLen)
380     Иначе
380       Если (!bIsTitleAuthored)
382         Записывает в SecondaryTitleLine значение GetDefaultTitle().ToString()
383         Вызывает ClipRightSide(SecondaryTitleLine, NodeTitleMaxLen)
386       Иначе
388         Объявляет — const FString DefaultTitle = GetDefaultTitle().ToString();
391         Вызывает ClipLeftSide(GeneratedTitle, NodeTitleMaxLen - (DefaultTitle.Len() + 3))
392         Записывает в SecondaryTitleLine значение DefaultTitle + TEXT(" - ") + GeneratedTitle
397   Ветка препроцессора — #if WITH_EDITOR
398     Объявляет — bool bDebuggingEnabled = false;
399     Объявляет — uint32 NumCacheEntries = 0;
400     Вызывает PCGNodeHelpers::GetGraphCacheDebugInfo(this, bDebuggingEnabled, NumCacheEntries)
402     Если (bDebuggingEnabled)
404       Обновляет SecondaryTitleLine операцией += с FString::Format(TEXT(" [{0}]"), { NumCacheEntries })
408   Если (!SecondaryTitleLine.IsEmpty())
410     Возвращает FText::Format(FText::FromString("{0}\r\n{1}"), FText::FromString(PrimaryTitleLine), FText::FromString(SecondaryTitleLine))
414 Возвращает FText::FromString(PrimaryTitleLine)
```

<a id="sym-571220"></a>

## UPCGNode::GetNodeTitle::__anonb71f96630302

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 325 · function

```
UPCGNode::GetNodeTitle::__anonb71f96630302(FString& InOutTitle, int MaxLen)
```

Лямбда AST · строки 325–330

```
324 Захват лямбды — [NodeTitleMaxLen]
326 Если (InOutTitle.Len() > MaxLen)
328   Записывает в InOutTitle значение InOutTitle.Left(MaxLen - 3) + TEXT("...")
```

<a id="sym-571221"></a>

## UPCGNode::GetNodeTitle::__anonb71f96630402

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 334 · function

```
UPCGNode::GetNodeTitle::__anonb71f96630402(FString& InOutTitle, int MaxLen)
```

Лямбда AST · строки 334–339

```
333 Захват лямбды — [NodeTitleMaxLen]
335 Если (InOutTitle.Len() > MaxLen)
337   Записывает в InOutTitle значение TEXT("...") + InOutTitle.Right(MaxLen - 3)
```

<a id="sym-571222"></a>

## UPCGNode::GetDefaultTitle

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 417 · function

```
FText UPCGNode::GetDefaultTitle() const
```

AST · строки 417–427

```
419 Ветка препроцессора — #if WITH_EDITOR
420   Если (UPCGSettings* Settings = GetSettings())
422     Возвращает Settings->GetDefaultNodeTitle()
426 Возвращает NSLOCTEXT("PCGNode", "NodeTitle", "Unnamed Node")
```

<a id="sym-571223"></a>

## UPCGNode::GetAuthoredTitleLine

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 429 · function

```
FText UPCGNode::GetAuthoredTitleLine() const
```

AST · строки 429–439

```
431 Если (NodeTitle != NAME_None)
433   Возвращает FText::FromString(FName::NameToDisplayString(NodeTitle.ToString(), false))
435 Иначе
437   Возвращает GetDefaultTitle()
```

<a id="sym-571224"></a>

## UPCGNode::HasFlippedTitleLines

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 441 · function

```
bool UPCGNode::HasFlippedTitleLines() const
```

AST · строки 441–445

```
443 Объявляет — const UPCGSettings* Settings = GetSettings();
444 Возвращает Settings && Settings->HasFlippedTitleLines()
```

<a id="sym-571225"></a>

## UPCGNode::GetGeneratedTitleLine

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 447 · function

```
FText UPCGNode::GetGeneratedTitleLine() const
```

AST · строки 447–459

```
449 Если (UPCGSettings* Settings = GetSettings())
451   Объявляет — const FString AdditionalInformation = Settings->GetAdditionalTitleInformation();
452   Если (!AdditionalInformation.IsEmpty())
454     Возвращает FText::FromString(AdditionalInformation)
458 Возвращает FText::GetEmpty()
```

<a id="sym-571226"></a>

## UPCGNode::GetNodeTooltipText

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 462 · function

```
FText UPCGNode::GetNodeTooltipText() const
```

AST · строки 462–472

```
464 Если (UPCGSettings* Settings = GetSettings())
466   Возвращает Settings->GetNodeTooltipText()
468 Иначе
470   Возвращает FText::GetEmpty()
```

<a id="sym-571227"></a>

## UPCGNode::SetNodeTitle

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 474 · function

```
bool UPCGNode::SetNodeTitle(FName NewTitle,bool bApplySanitization)
```

AST · строки 474–505

```
476 Если (NewTitle == NodeTitle)
478   Возвращает false
481 Если (bApplySanitization)
484   Если (const UPCGGraph* Graph = GetGraph())
486     Вызывает Graph->SanitizeNodeTitle(NewTitle, this)
489   Если (const UPCGSettings* Settings = GetSettings())
491     Вызывает Settings->SanitizeNodeTitle(NewTitle)
496 Если (NewTitle == NodeTitle)
498   Возвращает false
501 Вызывает Modify()
502 Записывает в NodeTitle значение NewTitle
504 Возвращает true
```

<a id="sym-571228"></a>

## UPCGNode::IsInstance

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 508 · function

```
bool UPCGNode::IsInstance() const
```

AST · строки 508–511

```
510 Возвращает SettingsInterface && SettingsInterface->IsInstance()
```

<a id="sym-571229"></a>

## UPCGNode::InputPinProperties

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 513 · function

```
TArray<FPCGPinProperties> UPCGNode::InputPinProperties() const
```

AST · строки 513–518

```
515 Объявляет — TArray<FPCGPinProperties> PinProperties;
516 Вызывает Algo::Transform(InputPins, PinProperties, [](const UPCGPin* InputPin) { return InputPin->Properties; })
517 Возвращает PinProperties
```

<a id="sym-571230"></a>

## UPCGNode::InputPinProperties::__anonb71f96630502

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 516 · function

```
UPCGNode::InputPinProperties::__anonb71f96630502(const UPCGPin* InputPin)
```

Лямбда AST · строки 516–516

```
516 Захват лямбды — []
516 Возвращает InputPin->Properties
```

<a id="sym-571231"></a>

## UPCGNode::OutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 520 · function

```
TArray<FPCGPinProperties> UPCGNode::OutputPinProperties() const
```

AST · строки 520–525

```
522 Объявляет — TArray<FPCGPinProperties> PinProperties;
523 Вызывает Algo::Transform(OutputPins, PinProperties, [](const UPCGPin* OutputPin) { return OutputPin->Properties; })
524 Возвращает PinProperties
```

<a id="sym-571232"></a>

## UPCGNode::OutputPinProperties::__anonb71f96630602

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 523 · function

```
UPCGNode::OutputPinProperties::__anonb71f96630602(const UPCGPin* OutputPin)
```

Лямбда AST · строки 523–523

```
523 Захват лямбды — []
523 Возвращает OutputPin->Properties
```

<a id="sym-571233"></a>

## UPCGNode::GetInputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 527 · function

```
UPCGPin * UPCGNode::GetInputPin(const FName & Label)
```

AST · строки 527–538

```
529 Перебор — for (UPCGPin* InputPin : InputPins)
531   Если (InputPin->Properties.Label == Label)
533     Возвращает InputPin
537 Возвращает nullptr
```

<a id="sym-571234"></a>

## UPCGNode::GetInputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 540 · function

```
const UPCGPin * UPCGNode::GetInputPin(const FName & Label) const
```

AST · строки 540–551

```
542 Перебор — for (const UPCGPin* InputPin : InputPins)
544   Если (InputPin->Properties.Label == Label)
546     Возвращает InputPin
550 Возвращает nullptr
```

<a id="sym-571235"></a>

## UPCGNode::GetOutputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 553 · function

```
UPCGPin * UPCGNode::GetOutputPin(const FName & Label)
```

AST · строки 553–564

```
555 Перебор — for (UPCGPin* OutputPin : OutputPins)
557   Если (OutputPin->Properties.Label == Label)
559     Возвращает OutputPin
563 Возвращает nullptr
```

<a id="sym-571236"></a>

## UPCGNode::GetOutputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 566 · function

```
const UPCGPin * UPCGNode::GetOutputPin(const FName & Label) const
```

AST · строки 566–577

```
568 Перебор — for (const UPCGPin* OutputPin : OutputPins)
570   Если (OutputPin->Properties.Label == Label)
572     Возвращает OutputPin
576 Возвращает nullptr
```

<a id="sym-571237"></a>

## UPCGNode::IsInputPinConnected

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 579 · function

```
bool UPCGNode::IsInputPinConnected(const FName & Label) const
```

AST · строки 579–589

```
581 Если (const UPCGPin* InputPin = GetInputPin(Label))
583   Возвращает InputPin->IsConnected()
585 Иначе
587   Возвращает false
```

<a id="sym-571238"></a>

## UPCGNode::IsOutputPinConnected

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 591 · function

```
bool UPCGNode::IsOutputPinConnected(const FName & Label) const
```

AST · строки 591–601

```
593 Если (const UPCGPin* OutputPin = GetOutputPin(Label))
595   Возвращает OutputPin->IsConnected()
597 Иначе
599   Возвращает false
```

<a id="sym-571239"></a>

## UPCGNode::RenameInputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 603 · function

```
void UPCGNode::RenameInputPin(const FName & InOldLabel,const FName & InNewLabel,bool bInBroadcastUpdate)
```

AST · строки 603–617

```
605 Если (UPCGPin* Pin = GetInputPin(InOldLabel))
607   Вызывает Pin->Modify()
608   Записывает в Pin->Properties.Label значение InNewLabel
610   Ветка препроцессора — #if WITH_EDITOR
611     Если (bInBroadcastUpdate)
613       Вызывает OnNodeChangedDelegate.Broadcast(this, EPCGChangeType::Node)
```

<a id="sym-571240"></a>

## UPCGNode::RenameOutputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 619 · function

```
void UPCGNode::RenameOutputPin(const FName & InOldLabel,const FName & InNewLabel,bool bInBroadcastUpdate)
```

AST · строки 619–633

```
621 Если (UPCGPin* Pin = GetOutputPin(InOldLabel))
623   Вызывает Pin->Modify()
624   Записывает в Pin->Properties.Label значение InNewLabel
626   Ветка препроцессора — #if WITH_EDITOR
627     Если (bInBroadcastUpdate)
629       Вызывает OnNodeChangedDelegate.Broadcast(this, EPCGChangeType::Node)
```

<a id="sym-571241"></a>

## UPCGNode::HasInboundEdges

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 635 · function

```
bool UPCGNode::HasInboundEdges() const
```

AST · строки 635–649

```
637 Перебор — for (const UPCGPin* InputPin : InputPins)
639   Перебор — for (const UPCGEdge* InboundEdge : InputPin->Edges)
641     Если (InboundEdge && InboundEdge->IsValid())
643       Возвращает true
648 Возвращает false
```

<a id="sym-571242"></a>

## UPCGNode::GetInboundEdgesNum

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 651 · function

```
int32 UPCGNode::GetInboundEdgesNum() const
```

AST · строки 651–662

```
653 Объявляет — int32 NumInboundEdges = 0;
655 Перебор — for (const UPCGPin* InputPin : InputPins)
657   Вызывает check(InputPin)
658   Обновляет NumInboundEdges операцией += с InputPin->EdgeCount()
661 Возвращает NumInboundEdges
```

<a id="sym-571243"></a>

## UPCGNode::GetPassThroughInputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 664 · function

```
const UPCGPin * UPCGNode::GetPassThroughInputPin() const
```

AST · строки 664–704

```
666 Объявляет — const UPCGPin* PassThroughOutput = GetPassThroughOutputPin();
667 Если (!PassThroughOutput)
669   Возвращает nullptr
672 Объявляет — const TArray<TObjectPtr<UPCGPin>>& AllInputPins = GetInputPins();
673 Если (AllInputPins.IsEmpty())
675   Возвращает nullptr
678 Объявляет — const UPCGSettings* Settings = GetSettings();
679 Если (!Settings)
681   Возвращает nullptr
685 Объявляет — auto FindFirstPassThrough = [Settings](const TObjectPtr<UPCGPin>& InPin) { return Settings->DoesPinSupportPassThrough(InPin); };
686 Если (const TObjectPtr<UPCGPin>* FirstPassThroughPin = Algo::FindByPredicate(AllInputPins, FindFirstPassThrough))
689   Объявляет — const FPCGDataTypeIdentifier InputType = FirstPassThroughPin->Get()->GetCurrentTypesID();
690   Объявляет — const FPCGDataTypeIdentifier OutputType = PassThroughOutput->GetCurrentTypesID();
697   Если (!!(InputType & OutputType))
699     Возвращает FirstPassThroughPin->Get()
703 Возвращает nullptr
```

<a id="sym-571244"></a>

## UPCGNode::GetPassThroughInputPin::__anonb71f96630702

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 685 · function

```
UPCGNode::GetPassThroughInputPin::__anonb71f96630702(const TObjectPtr<UPCGPin>& InPin)
```

Лямбда AST · строки 685–685

```
685 Захват лямбды — [Settings]
685 Возвращает Settings->DoesPinSupportPassThrough(InPin)
```

<a id="sym-571245"></a>

## UPCGNode::GetPassThroughOutputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 706 · function

```
const UPCGPin * UPCGNode::GetPassThroughOutputPin() const
```

AST · строки 706–710

```
708 Объявляет — const int32 PrimaryOutputPinIndex = 0;
709 Возвращает GetOutputPins().Num() > PrimaryOutputPinIndex ? GetOutputPins()[PrimaryOutputPinIndex] : nullptr
```

<a id="sym-571246"></a>

## UPCGNode::IsInputPinRequiredByExecution

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 712 · function

```
bool UPCGNode::IsInputPinRequiredByExecution(const UPCGPin * InPin) const
```

AST · строки 712–716

```
714 Объявляет — const UPCGSettings* Settings = GetSettings();
715 Возвращает !Settings || Settings->IsInputPinRequiredByExecution(InPin)
```

<a id="sym-571247"></a>

## UPCGNode::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 718 · function

```
bool UPCGNode::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

AST · строки 718–737

```
720 Вызывает check(InPin)
722 Объявляет — UPCGSettings* Settings = GetSettings();
723 Если (!Settings)
726   Возвращает true
730 Если (!Settings->bEnabled)
732   Возвращает InPin == GetPassThroughInputPin()
736 Возвращает Settings->IsPinUsedByNodeExecution(InPin)
```

<a id="sym-571248"></a>

## UPCGNode::IsEdgeUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 739 · function

```
bool UPCGNode::IsEdgeUsedByNodeExecution(const UPCGEdge * InEdge) const
```

AST · строки 739–782

```
741 Вызывает check(InEdge)
744 Объявляет — const UPCGPin* Pin = nullptr;
745 Если (InEdge->InputPin->Node == this)
747   Записывает в Pin значение InEdge->InputPin
749 Иначе
749   Если (InEdge->OutputPin->Node == this)
751     Записывает в Pin значение InEdge->OutputPin
754 Если (!ensure(Pin))
757   Возвращает true
760 Объявляет — UPCGSettings* Settings = GetSettings();
761 Если (!Settings)
764   Возвращает true
768 Если (!Settings->bEnabled)
771   Объявляет — const bool bConnectedToPassThrough = (Pin == GetPassThroughInputPin());
772   Объявляет — const bool bMustBeFirstEdge = Settings->OnlyPassThroughOneEdgeWhenDisabled();
773   Объявляет — const bool bIsFirstEdge = Pin->Edges.Num() > 0 && Pin->Edges[0] == InEdge;
774   Если (!bConnectedToPassThrough || (bMustBeFirstEdge && !bIsFirstEdge))
776     Возвращает false
781 Возвращает Settings->IsPinUsedByNodeExecution(Pin)
```

<a id="sym-571249"></a>

## UPCGNode::GetFirstConnectedInputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 784 · function

```
const UPCGPin * UPCGNode::GetFirstConnectedInputPin() const
```

AST · строки 784–795

```
786 Перебор — for (const UPCGPin* InputPin : InputPins)
788   Если (InputPin && InputPin->EdgeCount() > 0)
790     Возвращает InputPin
794 Возвращает nullptr
```

<a id="sym-571250"></a>

## UPCGNode::GetFirstConnectedOutputPin

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 797 · function

```
const UPCGPin * UPCGNode::GetFirstConnectedOutputPin() const
```

AST · строки 797–808

```
799 Перебор — for (const UPCGPin* OutputPin : OutputPins)
801   Если (OutputPin && OutputPin->EdgeCount() > 0)
803     Возвращает OutputPin
807 Возвращает nullptr
```

<a id="sym-571251"></a>

## UPCGNode::SetSettingsInterface

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 810 · function

```
void UPCGNode::SetSettingsInterface(UPCGSettingsInterface * InSettingsInterface,bool bUpdatePins)
```

AST · строки 810–844

```
812 Объявляет — const bool bDifferentInterface = (SettingsInterface.Get() != InSettingsInterface);
813 Если (bDifferentInterface && SettingsInterface)
815   Ветка препроцессора — #if WITH_EDITOR
816     Вызывает SettingsInterface->OnSettingsChangedDelegate.RemoveAll(this)
821   Если (ensure(SettingsInterface->GetOuter() == this))
823     Ветка препроцессора — #if WITH_EDITOR
824       Вызывает SettingsInterface->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
826     Вызывает SettingsInterface->MarkAsGarbage()
830 Записывает в SettingsInterface значение InSettingsInterface
832 Ветка препроцессора — #if WITH_EDITOR
833   Если (bDifferentInterface && SettingsInterface)
835     Вызывает check(SettingsInterface->GetSettings())
836     Вызывает SettingsInterface->OnSettingsChangedDelegate.AddUObject(this, &UPCGNode::OnSettingsChanged)
840 Если (bUpdatePins)
842   Вызывает UpdatePins()
```

<a id="sym-571252"></a>

## UPCGNode::GetSettings

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 846 · function

```
UPCGSettings * UPCGNode::GetSettings() const
```

AST · строки 846–856

```
848 Если (SettingsInterface)
850   Возвращает SettingsInterface->GetSettings()
852 Иначе
854   Возвращает nullptr
```

<a id="sym-571253"></a>

## UPCGNode::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 859 · function

```
void UPCGNode::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 859–867

```
861 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
863 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGNode, NodeTitle))
865   Вызывает OnNodeChangedDelegate.Broadcast(this, EPCGChangeType::Cosmetic)
```

<a id="sym-571254"></a>

## UPCGNode::OnSettingsChanged

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 869 · function

```
void UPCGNode::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

AST · строки 869–882

```
871 Если (InSettings == GetSettings())
873   Объявляет — EPCGChangeType PinChangeType = ChangeType | UpdatePins();
874   Если (InSettings->HasDynamicPins())
877     Обновляет PinChangeType операцией |= с EPCGChangeType::Node
880   Вызывает OnNodeChangedDelegate.Broadcast(this, PinChangeType)
```

<a id="sym-571255"></a>

## UPCGNode::TransferEditorProperties

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 884 · function

```
void UPCGNode::TransferEditorProperties(UPCGNode * OtherNode) const
```

AST · строки 884–891

```
886 Записывает в OtherNode->PositionX значение PositionX
887 Записывает в OtherNode->PositionY значение PositionY
888 Записывает в OtherNode->bCommentBubblePinned значение bCommentBubblePinned
889 Записывает в OtherNode->bCommentBubbleVisible значение bCommentBubbleVisible
890 Записывает в OtherNode->NodeComment значение NodeComment
```

<a id="sym-571256"></a>

## UPCGNode::UpdateAfterSettingsChangeDuringCreation

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 895 · function

```
void UPCGNode::UpdateAfterSettingsChangeDuringCreation()
```

Передаёт управление UpdatePins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 895–898

```
897 Вызывает UpdatePins()
```

<a id="sym-571257"></a>

## UPCGNode::UpdatePins

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 900 · function

```
EPCGChangeType UPCGNode::UpdatePins(bool bQuiet)
```

AST · строки 900–903

```
902 Возвращает UpdatePins([](UPCGNode* Node){ return NewObject<UPCGPin>(Node); }, bQuiet)
```

<a id="sym-571258"></a>

## UPCGNode::UpdatePins::__anonb71f96630802

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 902 · function

```
UPCGNode::UpdatePins::__anonb71f96630802(UPCGNode* Node)
```

Лямбда AST · строки 902–902

```
902 Захват лямбды — []
902 Возвращает NewObject<UPCGPin>(Node)
```

<a id="sym-571259"></a>

## UPCGNode::CreateDefaultPins

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 905 · function

```
void UPCGNode::CreateDefaultPins(TFunctionRef<UPCGPin * (UPCGNode *)> PinAllocator)
```

AST · строки 905–922

```
907 Объявляет — auto CreatePins = [this, &PinAllocator](TArray<UPCGPin*>& Pins, const TArray<FPCGPinProperties>& PinProperties) { for (const FPCGPinProperties& Properties : PinProperties) { UPCGPin* NewPin = PinAllocator(this); NewPin->Node = this; NewPin->Properties = Properties; Pins.Add(NewPin); }; };
918 Объявляет — UPCGSettings* Settings = GetSettings();
919 Вызывает check(Settings)
920 Вызывает CreatePins(MutableView(InputPins), Settings->DefaultInputPinProperties())
921 Вызывает CreatePins(MutableView(OutputPins), Settings->DefaultOutputPinProperties())
```

<a id="sym-571260"></a>

## UPCGNode::CreateDefaultPins::__anonb71f96630902

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 908 · function

```
UPCGNode::CreateDefaultPins::__anonb71f96630902(TArray<UPCGPin*>& Pins, const TArray<FPCGPinProperties>& PinProperties)
```

Лямбда AST · строки 908–916

```
907 Захват лямбды — [this, &PinAllocator]
909 Перебор — for (const FPCGPinProperties& Properties : PinProperties)
911   Объявляет — UPCGPin* NewPin = PinAllocator(this);
912   Записывает в NewPin->Node значение this
913   Записывает в NewPin->Properties значение Properties
914   Вызывает Pins.Add(NewPin)
915 Операция — ;
```

<a id="sym-571261"></a>

## UPCGNode::UpdatePins

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 924 · function

```
EPCGChangeType UPCGNode::UpdatePins(TFunctionRef<UPCGPin * (UPCGNode *)> PinAllocator,bool bQuiet)
```

AST с фрагментами · строки 924–1214

```
926 Объявляет — TSet<UPCGNode*> TouchedNodes;
927 Объявляет — const UPCGSettings* Settings = GetSettings();
929 Если (!Settings)
931   Объявляет — bool bChanged = !InputPins.IsEmpty() || !OutputPins.IsEmpty();
933   Если (bChanged)
935     Вызывает Modify()
939   Перебор — for (UPCGPin* Pin : InputPins)
941     Если (Pin)
943       Вызывает Pin->BreakAllEdges(&TouchedNodes)
947   Перебор — for (UPCGPin* Pin : OutputPins)
949     Если (Pin)
951       Вызывает Pin->BreakAllEdges(&TouchedNodes)
955   Вызывает InputPins.Reset()
956   Вызывает OutputPins.Reset()
957   Возвращает EPCGChangeType::Edge | EPCGChangeType::Node
960 Вызывает UE_LOG_CONTEXT("PCGNode", FSoftObjectPath(Settings))
962 Объявляет — const FName SettingsName = Settings->GetFName();
963 Объявляет — const FString GraphPath = GetGraph() ? FSoftObjectPath(GetGraph()).ToString() : TEXT("Unknown");
965 Объявляет — TArray<FPCGPinProperties> InboundPinProperties = Settings->AllInputPinProperties();
966 Объявляет — TArray<FPCGPinProperties> OutboundPinProperties = Settings->AllOutputPinProperties();
968 Объявляет — auto RemoveDuplicates = [this, &GraphPath](TArray<FPCGPinProperties>& Properties) { for (int32 i = Properties.Num() - 2; i >= 0; --i) { for (int32 j = i + 1; j < Properties.Num(); ++j) { if (Properties[i].Label == Properties[j].Label) { UE_LOGF(LogPCG, Warning, "UpdatePins: Pin properties from the settings on node '%ls' in graph '%ls' contained a duplicate pin '%ls', removing this pin properties.", *GetName(), *GraphPath, *Properties[i].Label.ToString()); // Remove but preserve order Properties.RemoveAt(j); break; } } } };
986 Вызывает RemoveDuplicates(InboundPinProperties)
987 Вызывает RemoveDuplicates(OutboundPinProperties)
989 Объявляет — auto UpdatePins = [this, &PinAllocator, &TouchedNodes, &SettingsName, bQuiet, &GraphPath](TArray<UPCGPin*>& Pins, const TArray<FPCGPinProperties>& PinProperties) { bool bAppliedEdgeChanges = false; bool bChangedPins = false; bool bChangedTooltips = false; // Find unmatched pins vs. properties on a name basis TArray<UPCGPin*> UnmatchedPins; for (UPCGPin* Pin : Pins) { if (const FPCGPinProperties* MatchingProperties = PinProperties.FindByPredicate([Pin](const FPCGPinProperties& Prop) { return Prop.Label == Pin->Properties.Label; })) { if (!(Pin->Properties == *MatchingProperties)) { Pin->Modify(); Pin->Properties = *MatchingProperties; FString Reason{}; if (Pin->BreakAllIncompatibleEdges(&TouchedNodes, !bQuiet ? &Reason : nullptr)) { bAppliedEdgeChanges = true; if (!bQuiet) { UE_LOGF(LogPCG, Warning, "[%ls - %ls] UpdatePins: %ls", *GraphPath, *SettingsName.ToString(), *Reason); } } bChangedPins = true; } #if WITH_EDITOR else if (Pin->Properties.Tooltip.CompareTo(MatchingProperties->Tooltip)) { Pin->Properties.Tooltip = MatchingProperties->Tooltip; bChangedTooltips = true; } #endif // WITH_EDITOR // Make sure that if the pin type changed in the ApplyDeprecationBeforeUpdatePins to break incompatible edges. if (Pin->bPropertiesHaveChangedOnDeprecation) { FString Reason{}; if (Pin->BreakAllIncompatibleEdges(&TouchedNodes, !bQuiet ? &Reason : nullptr)) { bAppliedEdgeChanges = true; if (!bQuiet) { UE_LOGF(LogPCG, Warning, "[%ls-%ls] UpdatePins: %ls", *GraphPath, *SettingsName.ToString(), *Reason); } } Pin->bPropertiesHaveChangedOnDeprecation = false; } } else { UnmatchedPins.Add(Pin); } } // Find unmatched properties vs pins on a name basis TArray<FPCGPinProperties> UnmatchedProperties; for (const FPCGPinProperties& Properties : PinProperties) { if (!Pins.FindByPredicate([&Properties](const UPCGPin* Pin) { return Pin->Properties.Label == Properties.Label; })) { UnmatchedProperties.Add(Properties); } } bool bWasModified = false; const bool bUpdateUnmatchedPin = UnmatchedPins.Num() == 1 && UnmatchedProperties.Num() == 1; if (bUpdateUnmatchedPin) { const FName PreviousName = UnmatchedPins[0]->Properties.Label; const FName NewName = UnmatchedProperties[0].Label; UnmatchedPins[0]->Modify(); UnmatchedPins[0]->Properties = UnmatchedProperties[0]; FString Reason{}; if (UnmatchedPins[0]->BreakAllIncompatibleEdges(&TouchedNodes, !bQuiet ? &Reason : nullptr)) { bAppliedEdgeChanges = true; if (!bQuiet) { UE_LOGF(LogPCG, Warning, "[%ls-%ls] UpdatePins: Pin %ls was matched and renamed to %ls\n%ls", *GraphPath, *SettingsName.ToString(), *PreviousName.ToString(), *NewName.ToString(), *Reason); } } bChangedPins = true; } else { // Verification that we don't have 2 pins with the same name // If so, mark them to be removed. TSet<FName> AllPinNames; TArray<UPCGPin*> DuplicatedNamePins; for (UPCGPin* Pin : Pins) { if (AllPinNames.Contains(Pin->Properties.Label)) { DuplicatedNamePins.Add(Pin); } AllPinNames.Add(Pin->Properties.Label); } if(!UnmatchedPins.IsEmpty() || !UnmatchedProperties.IsEmpty() || !DuplicatedNamePins.IsEmpty()) { bWasModified = true; Modify(); bChangedPins = true; } auto RemovePins = [&Pins, &AllPinNames, &bAppliedEdgeChanges, &TouchedNodes, bQuiet, &SettingsName, &GraphPath](TArray<UPCGPin*>& PinsToRemove, bool bRemoveFromAllNames, bool bWarn) { for (int32 RemovedPinIndex = PinsToRemove.Num() - 1; RemovedPinIndex >= 0; --RemovedPinIndex) { const int32 PinIndex = Pins.IndexOfByKey(PinsToRemove[RemovedPinIndex]); if (PinIndex >= 0) { if (bRemoveFromAllNames) { AllPinNames.Remove(Pins[PinIndex]->Properties.Label); } TSet<UPCGPin*> OtherPinsTouched{}; if (Pins[PinIndex]->BreakAllEdges(&TouchedNodes, !bQuiet ? &OtherPinsTouched : nullptr)) { bAppliedEdgeChanges = true; if (bWarn && !bQuiet) { TStringBuilder<512> WarnMessage; WarnMessage += FString::Printf(TEXT("[%s-%s] UpdatePins: Pin %s does not exist anymore.\n"), *GraphPath, *SettingsName.ToString(), *Pins[PinIndex]->Properties.Label.ToString()); WarnMessage += TEXT("List of broken edges:\n"); for (const UPCGPin* OtherPin : OtherPinsTouched) { if (!OtherPin) { continue; } const FName OtherPinLabel = OtherPin->Properties.Label; const UPCGSettings* OtherSettings = OtherPin->Node ? OtherPin->Node->GetSettings() : nullptr; const FName OtherSettingsName = OtherSettings ? OtherSettings->GetFName() : "Unknown"; WarnMessage += FString::Printf(TEXT(" - %s:%s"), *OtherSettingsName.ToString(), *OtherPinLabel.ToString()); } UE_LOGF(LogPCG, Warning, "%ls", WarnMessage.ToString()); } } Pins.RemoveAt(PinIndex); } } }; RemovePins(UnmatchedPins, /*bRemoveFromAllNames=*/true, /*bWarn=*/true); RemovePins(DuplicatedNamePins, /*bRemoveFromAllNames=*/false, /*bWarn=*/false); // Add new pins for (const FPCGPinProperties& UnmatchedProperty : UnmatchedProperties) { if (ensure(!AllPinNames.Contains(UnmatchedProperty.Label))) { AllPinNames.Add(UnmatchedProperty.Label); const int32 InsertIndex = FMath::Min(PinProperties.IndexOfByKey(UnmatchedProperty), Pins.Num()); UPCGPin* NewPin = PinAllocator(this); NewPin->Modify(); NewPin->Node = this; NewPin->Properties = UnmatchedProperty; Pins.Insert(NewPin, InsertIndex); } } } // Final pass, to check the order. We re-order if the order is not the same in PinProperties and Pins, without breaking the edges. // Also, at this point, we should have the same number of items in the pins and in the pin properties check(Pins.Num() == PinProperties.Num()); for (int32 i = 0; i < PinProperties.Num(); ++i) { const FPCGPinProperties& CurrentPinProperties = PinProperties[i]; int32 AssociatedPinPindex = Pins.IndexOfByPredicate([&CurrentPinProperties](const UPCGPin* Pin) -> bool { return Pin->Properties.Label == CurrentPinProperties.Label; }); if (i != AssociatedPinPindex) { if (!bWasModified) { bWasModified = true; Modify(); } bChangedPins = true; Pins.Swap(i, AssociatedPinPindex); } } return (bAppliedEdgeChanges ? EPCGChangeType::Edge : EPCGChangeType::None) | (bChangedPins ? EPCGChangeType::Node : EPCGChangeType::None) | (bChangedTooltips ? EPCGChangeType::Cosmetic : EPCGChangeType::None); };
1198 Объявляет — EPCGChangeType ChangeType = EPCGChangeType::None;
1199 Обновляет ChangeType операцией |= с UpdatePins(MutableView(InputPins), InboundPinProperties)
1200 Обновляет ChangeType операцией |= с UpdatePins(MutableView(OutputPins), OutboundPinProperties)
1202 Ветка препроцессора — #if WITH_EDITOR
1203   Перебор — for (UPCGNode* Node : TouchedNodes)
1205     Если (Node)
1208       Вызывает Node->OnNodeChangedDelegate.Broadcast(Node, (Node == this) ? ChangeType : EPCGChangeType::Node)
1213 Возвращает ChangeType
```

<a id="sym-571262"></a>

## UPCGNode::UpdatePins::__anonb71f96630a02

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 969 · function

```
UPCGNode::UpdatePins::__anonb71f96630a02(TArray<FPCGPinProperties>& Properties)
```

Лямбда AST · строки 969–985

```
968 Захват лямбды — [this, &GraphPath]
970 Цикл — for (int32 i = Properties.Num() - 2; i >= 0; --i)
972   Цикл — for (int32 j = i + 1; j < Properties.Num(); ++j)
974     Если (Properties[i].Label == Properties[j].Label)
976       Вызывает UE_LOGF(LogPCG, Warning, "UpdatePins: Pin properties from the settings on node '%ls' in graph '%ls' contained a duplicate pin '%ls', removing this pin properties.", *GetName(), *GraphPath, *Properties[i].Label.ToString())
980       Вызывает Properties.RemoveAt(j)
981       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-571263"></a>

## UPCGNode::UpdatePins::__anonb71f96630b02

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 990 · function

```
UPCGNode::UpdatePins::__anonb71f96630b02(TArray<UPCGPin*>& Pins, const TArray<FPCGPinProperties>& PinProperties)
```

Лямбда AST с фрагментами · строки 990–1196

```
989 Захват лямбды — [this, &PinAllocator, &TouchedNodes, &SettingsName, bQuiet, &GraphPath]
991 Объявляет — bool bAppliedEdgeChanges = false;
992 Объявляет — bool bChangedPins = false;
993 Объявляет — bool bChangedTooltips = false;
996 Объявляет — TArray<UPCGPin*> UnmatchedPins;
997 Перебор — for (UPCGPin* Pin : Pins)
999   Если (const FPCGPinProperties* MatchingProperties = PinProperties.FindByPredicate([Pin](const FPCGPinProperties& Prop) { return Prop.Label == Pin->Properties.Label; }))
1001     Если (!(Pin->Properties == *MatchingProperties))
1003       Вызывает Pin->Modify()
1004       Записывает в Pin->Properties значение *MatchingProperties
1006       Объявляет — FString Reason{};
1008       Если (Pin->BreakAllIncompatibleEdges(&TouchedNodes, !bQuiet ? &Reason : nullptr))
1010         Записывает в bAppliedEdgeChanges значение true
1011         Если (!bQuiet)
1013           Вызывает UE_LOGF(LogPCG, Warning, "[%ls - %ls] UpdatePins: %ls", *GraphPath, *SettingsName.ToString(), *Reason)
1017       Записывает в bChangedPins значение true
1019     Ветка препроцессора — #if WITH_EDITOR
1020       Объявляет — else if (Pin->Properties.Tooltip.CompareTo(MatchingProperties->Tooltip))
1022       Записывает в Pin->Properties.Tooltip значение MatchingProperties->Tooltip
1023       Записывает в bChangedTooltips значение true
1028     Если (Pin->bPropertiesHaveChangedOnDeprecation)
1030       Объявляет — FString Reason{};
1032       Если (Pin->BreakAllIncompatibleEdges(&TouchedNodes, !bQuiet ? &Reason : nullptr))
1034         Записывает в bAppliedEdgeChanges значение true
1035         Если (!bQuiet)
1037           Вызывает UE_LOGF(LogPCG, Warning, "[%ls-%ls] UpdatePins: %ls", *GraphPath, *SettingsName.ToString(), *Reason)
1041       Записывает в Pin->bPropertiesHaveChangedOnDeprecation значение false
1044   Иначе
1046     Вызывает UnmatchedPins.Add(Pin)
1051 Объявляет — TArray<FPCGPinProperties> UnmatchedProperties;
1052 Перебор — for (const FPCGPinProperties& Properties : PinProperties)
1054   Если (!Pins.FindByPredicate([&Properties](const UPCGPin* Pin) { return Pin->Properties.Label == Properties.Label; }))
1056     Вызывает UnmatchedProperties.Add(Properties)
1060 Объявляет — bool bWasModified = false;
1061 Объявляет — const bool bUpdateUnmatchedPin = UnmatchedPins.Num() == 1 && UnmatchedProperties.Num() == 1;
1062 Если (bUpdateUnmatchedPin)
1064   Объявляет — const FName PreviousName = UnmatchedPins[0]->Properties.Label;
1065   Объявляет — const FName NewName = UnmatchedProperties[0].Label;
1067   Вызывает UnmatchedPins[0]->Modify()
1068   Записывает в UnmatchedPins[0]->Properties значение UnmatchedProperties[0]
1070   Объявляет — FString Reason{};
1072   Если (UnmatchedPins[0]->BreakAllIncompatibleEdges(&TouchedNodes, !bQuiet ? &Reason : nullptr))
1074     Записывает в bAppliedEdgeChanges значение true
1075     Если (!bQuiet)
1077       Вызывает UE_LOGF(LogPCG, Warning, "[%ls-%ls] UpdatePins: Pin %ls was matched and renamed to %ls\n%ls", *GraphPath, *SettingsName.ToString(), *PreviousName.ToString(), *NewName.ToString(), *Reason)
1081   Записывает в bChangedPins значение true
1083 Иначе
1087   Объявляет — TSet<FName> AllPinNames;
1088   Объявляет — TArray<UPCGPin*> DuplicatedNamePins;
1090   Перебор — for (UPCGPin* Pin : Pins)
1092     Если (AllPinNames.Contains(Pin->Properties.Label))
1094       Вызывает DuplicatedNamePins.Add(Pin)
1097     Вызывает AllPinNames.Add(Pin->Properties.Label)
1100   Если (!UnmatchedPins.IsEmpty() || !UnmatchedProperties.IsEmpty() || !DuplicatedNamePins.IsEmpty())
1102     Записывает в bWasModified значение true
1103     Вызывает Modify()
1104     Записывает в bChangedPins значение true
1107   Объявляет — auto RemovePins = [&Pins, &AllPinNames, &bAppliedEdgeChanges, &TouchedNodes, bQuiet, &SettingsName, &GraphPath](TArray<UPCGPin*>& PinsToRemove, bool bRemoveFromAllNames, bool bWarn) { for (int32 RemovedPinIndex = PinsToRemove.Num() - 1; RemovedPinIndex >= 0; --RemovedPinIndex) { const int32 PinIndex = Pins.IndexOfByKey(PinsToRemove[RemovedPinIndex]); if (PinIndex >= 0) { if (bRemoveFromAllNames) { AllPinNames.Remove(Pins[PinIndex]->Properties.Label); } TSet<UPCGPin*> OtherPinsTouched{}; if (Pins[PinIndex]->BreakAllEdges(&TouchedNodes, !bQuiet ? &OtherPinsTouched : nullptr)) { bAppliedEdgeChanges = true; if (bWarn && !bQuiet) { TStringBuilder<512> WarnMessage; WarnMessage += FString::Printf(TEXT("[%s-%s] UpdatePins: Pin %s does not exist anymore.\n"), *GraphPath, *SettingsName.ToString(), *Pins[PinIndex]->Properties.Label.ToString()); WarnMessage += TEXT("List of broken edges:\n"); for (const UPCGPin* OtherPin : OtherPinsTouched) { if (!OtherPin) { continue; } const FName OtherPinLabel = OtherPin->Properties.Label; const UPCGSettings* OtherSettings = OtherPin->Node ? OtherPin->Node->GetSettings() : nullptr; const FName OtherSettingsName = OtherSettings ? OtherSettings->GetFName() : "Unknown"; WarnMessage += FString::Printf(TEXT(" - %s:%s"), *OtherSettingsName.ToString(), *OtherPinLabel.ToString()); } UE_LOGF(LogPCG, Warning, "%ls", WarnMessage.ToString()); } } Pins.RemoveAt(PinIndex); } } };
1153   Вызывает RemovePins(UnmatchedPins, /*bRemoveFromAllNames=*/true, /*bWarn=*/true)
1154   Вызывает RemovePins(DuplicatedNamePins, /*bRemoveFromAllNames=*/false, /*bWarn=*/false)
1157   Перебор — for (const FPCGPinProperties& UnmatchedProperty : UnmatchedProperties)
1159     Если (ensure(!AllPinNames.Contains(UnmatchedProperty.Label)))
1161       Вызывает AllPinNames.Add(UnmatchedProperty.Label)
1163       Объявляет — const int32 InsertIndex = FMath::Min(PinProperties.IndexOfByKey(UnmatchedProperty), Pins.Num());
1164       Объявляет — UPCGPin* NewPin = PinAllocator(this);
1165       Вызывает NewPin->Modify()
1166       Записывает в NewPin->Node значение this
1167       Записывает в NewPin->Properties значение UnmatchedProperty
1168       Вызывает Pins.Insert(NewPin, InsertIndex)
1175 Вызывает check(Pins.Num() == PinProperties.Num())
1176 Цикл — for (int32 i = 0; i < PinProperties.Num(); ++i)
1178   Объявляет — const FPCGPinProperties& CurrentPinProperties = PinProperties[i];
1179   Объявляет — int32 AssociatedPinPindex = Pins.IndexOfByPredicate([&CurrentPinProperties](const UPCGPin* Pin) -> bool { return Pin->Properties.Label == CurrentPinProperties.Label; });
1180   Если (i != AssociatedPinPindex)
1182     Если (!bWasModified)
1184       Записывает в bWasModified значение true
1185       Вызывает Modify()
1188     Записывает в bChangedPins значение true
1189     Вызывает Pins.Swap(i, AssociatedPinPindex)
1193 Возвращает (bAppliedEdgeChanges ? EPCGChangeType::Edge : EPCGChangeType::None) | (bChangedPins ? EPCGChangeType::Node : EPCGChangeType::None) | (bChangedTooltips ? EPCGChangeType::Cosmetic : EPCGChangeType::None)
```

<a id="sym-571264"></a>

## UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630c02

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 999 · function

```
UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630c02(const FPCGPinProperties& Prop)
```

Лямбда AST · строки 999–999

```
999 Захват лямбды — [Pin]
999 Возвращает Prop.Label == Pin->Properties.Label
```

<a id="sym-571265"></a>

## UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630d02

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 1054 · function

```
UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630d02(const UPCGPin* Pin)
```

Лямбда AST · строки 1054–1054

```
1054 Захват лямбды — [&Properties]
1054 Возвращает Pin->Properties.Label == Properties.Label
```

<a id="sym-571266"></a>

## UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630e02

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 1108 · function

```
UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630e02(TArray<UPCGPin*>& PinsToRemove, bool bRemoveFromAllNames, bool bWarn)
```

Лямбда AST · строки 1108–1151

```
1107 Захват лямбды — [&Pins, &AllPinNames, &bAppliedEdgeChanges, &TouchedNodes, bQuiet, &SettingsName, &GraphPath]
1109 Цикл — for (int32 RemovedPinIndex = PinsToRemove.Num() - 1; RemovedPinIndex >= 0; --RemovedPinIndex)
1111   Объявляет — const int32 PinIndex = Pins.IndexOfByKey(PinsToRemove[RemovedPinIndex]);
1112   Если (PinIndex >= 0)
1114     Если (bRemoveFromAllNames)
1116       Вызывает AllPinNames.Remove(Pins[PinIndex]->Properties.Label)
1119     Объявляет — TSet<UPCGPin*> OtherPinsTouched{};
1121     Если (Pins[PinIndex]->BreakAllEdges(&TouchedNodes, !bQuiet ? &OtherPinsTouched : nullptr))
1123       Записывает в bAppliedEdgeChanges значение true
1125       Если (bWarn && !bQuiet)
1127         Объявляет — TStringBuilder<512> WarnMessage;
1128         Обновляет WarnMessage операцией += с FString::Printf(TEXT("[%s-%s] UpdatePins: Pin %s does not exist anymore.\n"), *GraphPath, *SettingsName.ToString(), *Pins[PinIndex]->Properties.Label.ToString())
1129         Обновляет WarnMessage операцией += с TEXT("List of broken edges:\n")
1130         Перебор — for (const UPCGPin* OtherPin : OtherPinsTouched)
1132           Если (!OtherPin)
1134             Переходит к следующей итерации — continue;
1137           Объявляет — const FName OtherPinLabel = OtherPin->Properties.Label;
1138           Объявляет — const UPCGSettings* OtherSettings = OtherPin->Node ? OtherPin->Node->GetSettings() : nullptr;
1139           Объявляет — const FName OtherSettingsName = OtherSettings ? OtherSettings->GetFName() : "Unknown";
1141           Обновляет WarnMessage операцией += с FString::Printf(TEXT(" - %s:%s"), *OtherSettingsName.ToString(), *OtherPinLabel.ToString())
1144         Вызывает UE_LOGF(LogPCG, Warning, "%ls", WarnMessage.ToString())
1148     Вызывает Pins.RemoveAt(PinIndex)
```

<a id="sym-571267"></a>

## UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630f02

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 1179 · function

```
bool UPCGNode::UpdatePins::__anonb71f96630b02::__anonb71f96630f02(const UPCGPin* Pin)
```

Лямбда AST · строки 1179–1179

```
1179 Захват лямбды — [&CurrentPinProperties]
1179 Возвращает Pin->Properties.Label == CurrentPinProperties.Label
```

<a id="sym-571268"></a>

## UPCGNode::PropagateDynamicPinTypes

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 1216 · function

```
EPCGChangeType UPCGNode::PropagateDynamicPinTypes(TSet<UPCGNode * > & TouchedNodes,const UPCGNode * FromNode)
```

AST · строки 1216–1265

```
1223 Объявляет — EPCGChangeType ChangeType = EPCGChangeType::None;
1224 Объявляет — const UPCGSettings* Settings = GetSettings();
1225 Если (!Settings || !Settings->HasDynamicPins())
1227   Возвращает ChangeType
1230 Обновляет ChangeType операцией |= с UpdatePins()
1233 Вызывает TouchedNodes.Add(this)
1235 Объявляет — TArray<UPCGNode*, TInlineAllocator<8>> OtherNodesPropagatedTo;
1237 Перебор — for (UPCGPin* OutputPin : OutputPins)
1239   Перебор — for (UPCGEdge* Edge : OutputPin->Edges)
1241     Объявляет — const UPCGPin* OtherPin = Edge->GetOtherPin(OutputPin);
1242     Если (!OtherPin)
1244       Переходит к следующей итерации — continue;
1247     Объявляет — UPCGNode* OtherNode = OtherPin->Node;
1248     Если (!OtherNode || OtherNode == FromNode || OtherNodesPropagatedTo.Contains(OtherNode))
1250       Переходит к следующей итерации — continue;
1253     Объявляет — const UPCGSettings* OtherSettings = OtherNode->GetSettings();
1254     Если (!OtherSettings || !OtherSettings->HasDynamicPins())
1256       Переходит к следующей итерации — continue;
1259     Вызывает OtherNodesPropagatedTo.Add(OtherNode)
1260     Обновляет ChangeType операцией |= с OtherNode->PropagateDynamicPinTypes(TouchedNodes, this)
1264 Возвращает ChangeType
```

<a id="sym-571269"></a>

## UPCGNode::GetNodePosition

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 1269 · function

```
void UPCGNode::GetNodePosition(int32 & OutPositionX,int32 & OutPositionY) const
```

AST · строки 1269–1273

```
1271 Записывает в OutPositionX значение PositionX
1272 Записывает в OutPositionY значение PositionY
```

<a id="sym-571270"></a>

## UPCGNode::SetNodePosition

Plugins/PCG/Source/PCG/Private/PCGNode.cpp, строка 1275 · function

```
void UPCGNode::SetNodePosition(int32 InPositionX,int32 InPositionY)
```

AST · строки 1275–1279

```
1277 Записывает в PositionX значение InPositionX
1278 Записывает в PositionY значение InPositionY
```

<a id="sym-571271"></a>

## PCG_DEFINE_TYPE_INFO

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 18 · function

```
PCG_DEFINE_TYPE_INFO(FPCGDataTypeInfoParam,UPCGParamData)
```

Границы Ctags · строки 18–43

```
23 Если (HasValidSubtype(InType) && HasValidSubtype(OutType))
25   Если (!PCG::Private::IsBroadcastableOrConstructible(static_cast<uint16>(InType.CustomSubtype), static_cast<uint16>(OutType.CustomSubtype)))
27     Если (OptionalOutCompatibilityMessage)
29       Записывает в *OptionalOutCompatibilityMessage значение FText::Format(LOCTEXT("IncompatibleSubtypes", "Input pin type '{0}' is not a compatible with type '{1}'"), PCG::Private::GetTypeNameText(static_cast<uint16>(InType.CustomSubtype)), PCG::Private::GetTypeNameText(static_cast<uint16>(OutType.CustomSubtype)))
32     Возвращает EPCGDataTypeCompatibilityResult::TypeCompatibleSubtypeNotCompatible
34   Иначе
36     Возвращает EPCGDataTypeCompatibilityResult::Compatible
39 Иначе
41   Возвращает EPCGDataTypeCompatibilityResult::Compatible
```

<a id="sym-571272"></a>

## FPCGDataTypeInfoParam::SupportsConversionTo

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 45 · function

```
bool FPCGDataTypeInfoParam::SupportsConversionTo(const FPCGDataTypeIdentifier & ThisType,const FPCGDataTypeIdentifier & OutputType,TSubclassOf<UPCGSettings> * OptionalOutConversionSettings,FText * OptionalOutCompatibilityMessage) const
```

AST · строки 45–61

```
48 Если (OutputType.IsSameType(EPCGDataType::Point))
50   Если (OptionalOutConversionSettings)
52     Записывает в *OptionalOutConversionSettings значение UPCGConvertToPointDataSettings::StaticClass()
55   Возвращает true
57 Иначе
59   Возвращает FPCGDataTypeInfo::SupportsConversionTo(ThisType, OutputType, OptionalOutConversionSettings, OptionalOutCompatibilityMessage)
```

<a id="sym-571273"></a>

## FPCGDataTypeInfoParam::GetSubtypeTooltip

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 64 · function

```
TOptional<FText> FPCGDataTypeInfoParam::GetSubtypeTooltip(const FPCGDataTypeIdentifier & ThisType) const
```

AST · строки 64–74

```
66 Если (HasValidSubtype(ThisType))
68   Возвращает PCG::Private::GetTypeNameText(static_cast<uint16>(ThisType.CustomSubtype))
70 Иначе
72   Возвращает LOCTEXT("NoTypeParam", "Any")
```

<a id="sym-571274"></a>

## FPCGDataTypeInfoParam::HasValidSubtype

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 77 · function

```
bool FPCGDataTypeInfoParam::HasValidSubtype(const FPCGDataTypeIdentifier & Id)
```

AST · строки 77–80

```
79 Возвращает !Id.IsComposition() && Id.GetId() == AsId() && Id.CustomSubtype >= 0 && Id.CustomSubtype < static_cast<int32>(EPCGMetadataTypes::Count)
```

<a id="sym-571275"></a>

## UPCGParamData::UPCGParamData

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 82 · function

```
UPCGParamData::UPCGParamData(const FObjectInitializer & ObjectInitializer)
```

AST · строки 82–90

```
83 Инициализирует — : Super(ObjectInitializer)
85 Записывает в Metadata значение ObjectInitializer.CreateDefaultSubobject<UPCGMetadata>(this, TEXT("Metadata"))
86 Перебор — for (const FPCGMetadataDomainID& MetadataLevel : UPCGParamData::GetAllSupportedMetadataDomainIDs())
88   Вызывает Metadata->SetupDomain(MetadataLevel, MetadataLevel == UPCGParamData::GetDefaultMetadataDomainID())
```

<a id="sym-571276"></a>

## UPCGParamData::AddToCrc

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 92 · function

```
void UPCGParamData::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 92–103

```
94 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
96 Объявляет — FString ClassName = StaticClass()->GetPathName();
97 Операция — Ar << ClassName
99 Если (Metadata)
101   Вызывает Metadata->AddToCrc(Ar, bFullDataCrc)
```

<a id="sym-571277"></a>

## UPCGParamData::FindMetadataKey

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 105 · function

```
int64 UPCGParamData::FindMetadataKey(const FName & InName) const
```

AST · строки 105–115

```
107 Если (const PCGMetadataEntryKey* FoundKey = NameMap.Find(InName))
109   Возвращает *FoundKey
111 Иначе
113   Возвращает PCGInvalidEntryKey
```

<a id="sym-571278"></a>

## UPCGParamData::FindOrAddMetadataKey

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 117 · function

```
int64 UPCGParamData::FindOrAddMetadataKey(const FName & InName)
```

AST · строки 117–130

```
119 Если (const PCGMetadataEntryKey* FoundKey = NameMap.Find(InName))
121   Возвращает *FoundKey
123 Иначе
125   Вызывает check(Metadata)
126   Объявляет — PCGMetadataEntryKey NewKey = Metadata->AddEntry();
127   Вызывает NameMap.Add(InName, NewKey)
128   Возвращает NewKey
```

<a id="sym-571279"></a>

## UPCGParamData::K2_FilterParamsByName

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 132 · function

```
UPCGParamData * UPCGParamData::K2_FilterParamsByName(const FName & InName) const
```

AST · строки 132–135

```
134 Возвращает FilterParamsByName(UPCGBlueprintBaseElement::ResolveContext(), InName)
```

<a id="sym-571280"></a>

## UPCGParamData::FilterParamsByName

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 137 · function

```
UPCGParamData * UPCGParamData::FilterParamsByName(FPCGContext * Context,const FName & InName) const
```

AST · строки 137–149

```
139 Объявляет — PCGMetadataEntryKey EntryKey = FindMetadataKey(InName);
140 Объявляет — UPCGParamData* NewParams = FilterParamsByKey(Context, EntryKey);
142 Если (EntryKey != PCGInvalidEntryKey)
145   Вызывает NewParams->NameMap.Add(InName, 0)
148 Возвращает NewParams
```

<a id="sym-571281"></a>

## UPCGParamData::K2_FilterParamsByKey

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 151 · function

```
UPCGParamData * UPCGParamData::K2_FilterParamsByKey(int64 InKey) const
```

AST · строки 151–154

```
153 Возвращает FilterParamsByKey(UPCGBlueprintBaseElement::ResolveContext(), InKey)
```

<a id="sym-571282"></a>

## UPCGParamData::FilterParamsByKey

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 156 · function

```
UPCGParamData * UPCGParamData::FilterParamsByKey(FPCGContext * Context,int64 InKey) const
```

AST · строки 156–173

```
158 Объявляет — UPCGParamData* NewParams = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
162 Вызывает check(NewParams && NewParams->Metadata)
164 Вызывает NewParams->Metadata->AddAttributes(Metadata)
166 Если (InKey != PCGInvalidEntryKey)
168   Объявляет — PCGMetadataEntryKey OutKey = PCGInvalidEntryKey;
169   Вызывает NewParams->Metadata->SetAttributes(InKey, Metadata, OutKey)
172 Возвращает NewParams
```

<a id="sym-571283"></a>

## UPCGParamData::HasCachedLastSelector

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 175 · function

```
bool UPCGParamData::HasCachedLastSelector() const
```

AST · строки 175–178

```
177 Возвращает bHasCachedLastSelector || (Metadata && Metadata->GetAttributeCount() > 0)
```

<a id="sym-571284"></a>

## UPCGParamData::GetCachedLastSelector

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 180 · function

```
FPCGAttributePropertyInputSelector UPCGParamData::GetCachedLastSelector() const
```

AST · строки 180–196

```
182 Если (bHasCachedLastSelector)
184   Возвращает CachedLastSelector
187 Объявляет — FPCGAttributePropertyInputSelector TempSelector{};
190 Если (Metadata && Metadata->GetAttributeCount() > 0)
192   Вызывает TempSelector.SetAttributeName(Metadata->GetLatestAttributeNameOrNone())
195 Возвращает TempSelector
```

<a id="sym-571285"></a>

## UPCGParamData::SetLastSelector

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 198 · function

```
void UPCGParamData::SetLastSelector(const FPCGAttributePropertySelector & InSelector)
```

AST · строки 198–212

```
201 Если (InSelector.GetSelection() != EPCGAttributePropertySelection::Attribute || InSelector.GetAttributeName() == PCGMetadataAttributeConstants::LastAttributeName || InSelector.GetAttributeName() == PCGMetadataAttributeConstants::LastCreatedAttributeName || InSelector.GetAttributeName() == PCGMetadataAttributeConstants::SourceAttributeName || InSelector.GetAttributeName() == PCGMetadataAttributeConstants::SourceNameAttributeName)
207   Завершает вызов без значения
210 Записывает в bHasCachedLastSelector значение true
211 Вызывает CachedLastSelector.ImportFromOtherSelector(InSelector)
```

<a id="sym-571286"></a>

## UPCGParamData::DuplicateData

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 214 · function

```
UPCGParamData * UPCGParamData::DuplicateData(FPCGContext * Context,bool bInitializeMetadata) const
```

AST · строки 214–224

```
216 Объявляет — UPCGParamData* NewParamData = FPCGContext::NewObject_AnyThread<UPCGParamData>(Context);
217 Если (bInitializeMetadata)
219   Вызывает check(NewParamData && NewParamData->Metadata)
220   Вызывает NewParamData->Metadata->InitializeAsCopy(FPCGMetadataInitializeParams(Metadata))
223 Возвращает NewParamData
```

<a id="sym-571287"></a>

## UPCGParamData::GetMetadataDomainIDFromSelector

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 226 · function

```
FPCGMetadataDomainID UPCGParamData::GetMetadataDomainIDFromSelector(const FPCGAttributePropertySelector & InSelector) const
```

AST · строки 226–237

```
228 Объявляет — const FName DomainName = InSelector.GetDomainName();
229 Если (DomainName == PCGParamDataConstants::ElementsDomainName)
231   Возвращает PCGMetadataDomainID::Elements
233 Иначе
235   Возвращает Super::GetMetadataDomainIDFromSelector(InSelector)
```

<a id="sym-571288"></a>

## UPCGParamData::MetadataDomainSupportsParenting

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 239 · function

```
bool UPCGParamData::MetadataDomainSupportsParenting(const FPCGMetadataDomainID & InDomainID) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 239–243

```
242 Возвращает false
```

<a id="sym-571289"></a>

## UPCGParamData::SetDomainFromDomainID

Plugins/PCG/Source/PCG/Private/PCGParamData.cpp, строка 245 · function

```
bool UPCGParamData::SetDomainFromDomainID(const FPCGMetadataDomainID & InDomainID,FPCGAttributePropertySelector & InOutSelector) const
```

AST · строки 245–256

```
247 Если (InDomainID == PCGMetadataDomainID::Elements)
249   Вызывает InOutSelector.SetDomainName(PCGParamDataConstants::ElementsDomainName, /*bResetExtraNames=*/false)
250   Возвращает true
252 Иначе
254   Возвращает Super::SetDomainFromDomainID(InDomainID, InOutSelector)
```

<a id="sym-571290"></a>

## PCGPinPropertiesHelpers::GetDefaultPinExtraIcon

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 19 · function

```
bool PCGPinPropertiesHelpers::GetDefaultPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip)
```

AST · строки 19–22

```
21 Возвращает InPin && PCGPinPropertiesHelpers::GetDefaultPinExtraIcon(InPin->Properties, OutExtraIcon, OutTooltip)
```

<a id="sym-571291"></a>

## PCGPinPropertiesHelpers::GetDefaultPinExtraIcon

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 24 · function

```
bool PCGPinPropertiesHelpers::GetDefaultPinExtraIcon(const FPCGPinProperties & InPinProperties,FName & OutExtraIcon,FText & OutTooltip)
```

AST · строки 24–40

```
26 Если (InPinProperties.Usage == EPCGPinUsage::Loop)
28   Записывает в OutTooltip значение NSLOCTEXT("PCGPins", "LoopTooltip", "Loop pin, data collection will be split to one data per execution.")
29   Записывает в OutExtraIcon значение PCGPinConstants::Icons::LoopPinIcon
30   Возвращает true
32 Иначе
32   Если (InPinProperties.Usage == EPCGPinUsage::Feedback)
34     Записывает в OutTooltip значение NSLOCTEXT("PCGPins", "FeedbackTooltip", "Feedback pin, will daisy-chain results from graph entry or previous loop iteration.")
35     Записывает в OutExtraIcon значение PCGPinConstants::Icons::FeedbackPinIcon
36     Возвращает true
39 Возвращает false
```

<a id="sym-571292"></a>

## FPCGPinProperties::FPCGPinProperties

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 44 · function

```
FPCGPinProperties::FPCGPinProperties()
```

AST · строки 44–47

```
46 Записывает в AllowedTypes значение FPCGDataTypeIdentifier{EPCGDataType::Any}
```

<a id="sym-571293"></a>

## FPCGPinProperties::FPCGPinProperties

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 49 · function

```
FPCGPinProperties::FPCGPinProperties(const FName & InLabel,FPCGDataTypeIdentifier InAllowedTypes,bool bInAllowMultipleConnections,bool bInAllowMultipleData,const FText & InTooltip)
```

AST · строки 49–56

```
50 Инициализирует — : Label(InLabel), AllowedTypes(MoveTemp(InAllowedTypes)), bAllowMultipleData(bInAllowMultipleData) #if WITH_EDITORONLY_DATA , Tooltip(InTooltip)
55 Вызывает SetAllowMultipleConnections(bInAllowMultipleConnections)
```

<a id="sym-571294"></a>

## FPCGPinProperties::SetAllowMultipleConnections

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 58 · function

```
void FPCGPinProperties::SetAllowMultipleConnections(bool bInAllowMultipleConnectons)
```

AST · строки 58–69

```
60 Если (bInAllowMultipleConnectons)
62   Записывает в bAllowMultipleConnections значение true
63   Записывает в bAllowMultipleData значение true
65 Иначе
67   Записывает в bAllowMultipleConnections значение false
```

<a id="sym-571295"></a>

## FPCGPinProperties::operator ==

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 71 · function

```
bool FPCGPinProperties::operator ==(const FPCGPinProperties & Other) const
```

AST · строки 71–80

```
73 Возвращает Label == Other.Label && AllowedTypes == Other.AllowedTypes && bAllowMultipleConnections == Other.bAllowMultipleConnections && bAllowMultipleData == Other.bAllowMultipleData && Usage == Other.Usage && PinStatus == Other.PinStatus && bInvisiblePin == Other.bInvisiblePin
```

<a id="sym-571296"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 82 · function

```
uint32 GetTypeHash(const FPCGPinProperties & Value)
```

AST · строки 82–93

```
84 Объявляет — uint32 Hash = GetTypeHash(Value.Label);
85 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Value.AllowedTypes))
86 Записывает в Hash значение HashCombine(Hash, Value.bAllowMultipleConnections)
87 Записывает в Hash значение HashCombine(Hash, Value.bAllowMultipleData)
88 Записывает в Hash значение HashCombine(Hash, static_cast<uint32>(Value.Usage))
89 Записывает в Hash значение HashCombine(Hash, static_cast<uint32>(Value.PinStatus))
90 Записывает в Hash значение HashCombine(Hash, Value.bInvisiblePin)
92 Возвращает Hash
```

<a id="sym-571297"></a>

## FPCGPinProperties::PostSerialize

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 95 · function

```
void FPCGPinProperties::PostSerialize(const FArchive & Ar)
```

AST · строки 95–108

```
97 Ветка препроцессора — #if WITH_EDITOR
98   Если (Ar.IsLoading() && Ar.IsPersistent() && !Ar.HasAnyPortFlags(PPF_Duplicate | PPF_DuplicateForPIE))
100     Если (bAdvancedPin_DEPRECATED)
102       Записывает в PinStatus значение EPCGPinStatus::Advanced
105     Записывает в bAdvancedPin_DEPRECATED значение false
```

<a id="sym-571298"></a>

## FPCGPinProperties::CanEditChange

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 111 · function

```
bool FPCGPinProperties::CanEditChange(const FEditPropertyChain & PropertyChain) const
```

AST · строки 111–126

```
113 Если (FProperty* Property = PropertyChain.GetActiveNode()->GetValue())
115   Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, bAllowMultipleData))
117     Возвращает bAllowEditMultipleData
119   Иначе
119     Если (Property->GetFName() == GET_MEMBER_NAME_CHECKED(FPCGPinProperties, bAllowMultipleConnections))
121       Возвращает bAllowMultipleData && bAllowEditMultipleConnections
125 Возвращает true
```

<a id="sym-571299"></a>

## UPCGPin::UPCGPin

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 129 · function

```
UPCGPin::UPCGPin(const FObjectInitializer & ObjectInitializer)
```

AST · строки 129–133

```
130 Инициализирует — : Super(ObjectInitializer)
132 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-571300"></a>

## UPCGPin::PostLoad

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 135 · function

```
void UPCGPin::PostLoad()
```

AST · строки 135–144

```
137 Вызывает Super::PostLoad()
139 Если (Label_DEPRECATED != NAME_None)
141   Записывает в Properties значение FPCGPinProperties(Label_DEPRECATED)
142   Записывает в Label_DEPRECATED значение NAME_None
```

<a id="sym-571301"></a>

## UPCGPin::GetTooltip

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 146 · function

```
FText UPCGPin::GetTooltip() const
```

AST · строки 146–153

```
148 Ветка препроцессора — #if WITH_EDITOR
149   Возвращает Properties.Tooltip
150   Ветка препроцессора — #else
151     Возвращает FText::GetEmpty()
```

<a id="sym-571302"></a>

## UPCGPin::SetTooltip

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 155 · function

```
void UPCGPin::SetTooltip(const FText & InTooltip)
```

AST · строки 155–160

```
157 Ветка препроцессора — #if WITH_EDITOR
158   Записывает в Properties.Tooltip значение InTooltip
```

<a id="sym-571303"></a>

## UPCGPin::AddEdgeTo

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 162 · function

```
bool UPCGPin::AddEdgeTo(UPCGPin * OtherPin,TSet<UPCGNode * > * InTouchedNodes)
```

AST · строки 162–204

```
164 Если (!OtherPin)
166   Возвращает false
169 Перебор — for (UPCGEdge* Edge : Edges)
171   Если (Edge->GetOtherPin(this) == OtherPin)
173     Возвращает false
178 Объявляет — const bool bThisPinIsUpstream = IsOutputPin();
179 Объявляет — const bool bOtherPinIsUpstream = OtherPin->IsOutputPin();
182 Если (!ensure(bThisPinIsUpstream != bOtherPinIsUpstream))
184   Возвращает false
187 Вызывает Modify()
188 Вызывает OtherPin->Modify()
190 Объявляет — UPCGEdge* NewEdge = Edges.Add_GetRef(NewObject<UPCGEdge>(this));
191 Вызывает OtherPin->Edges.Add(NewEdge)
193 Вызывает NewEdge->Modify()
194 Записывает в NewEdge->InputPin значение bThisPinIsUpstream ? this : OtherPin
195 Записывает в NewEdge->OutputPin значение bThisPinIsUpstream ? OtherPin : this
197 Если (InTouchedNodes)
199   Вызывает InTouchedNodes->Add(Node)
200   Вызывает InTouchedNodes->Add(OtherPin->Node)
203 Возвращает true
```

<a id="sym-571304"></a>

## UPCGPin::BreakEdgeTo

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 206 · function

```
bool UPCGPin::BreakEdgeTo(UPCGPin * OtherPin,TSet<UPCGNode * > * InTouchedNodes)
```

AST · строки 206–238

```
208 Если (!OtherPin)
210   Возвращает false
213 Перебор — for (UPCGEdge* Edge : Edges)
215   Если (Edge->GetOtherPin(this) == OtherPin)
217     Вызывает Modify()
218     Вызывает OtherPin->Modify()
220     Вызывает ensure(OtherPin->Edges.Remove(Edge))
221     Вызывает Edges.Remove(Edge)
224     Вызывает FLinkerLoad::InvalidateExport(Edge)
225     Вызывает Edge->Rename(/*NewName=*/nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
227     Если (InTouchedNodes)
229       Вызывает InTouchedNodes->Add(Node)
230       Вызывает InTouchedNodes->Add(OtherPin->Node)
233     Возвращает true
237 Возвращает false
```

<a id="sym-571305"></a>

## UPCGPin::BreakAllEdges

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 240 · function

```
bool UPCGPin::BreakAllEdges(TSet<UPCGNode * > * InTouchedNodes,TSet<UPCGPin * > * OptionalOtherPinsTouched)
```

AST · строки 240–281

```
242 Объявляет — bool bChanged = false;
244 Если (!Edges.IsEmpty())
246   Если (InTouchedNodes)
248     Вызывает InTouchedNodes->Add(Node)
251   Вызывает Modify()
254 Перебор — for (UPCGEdge* Edge : Edges)
256   Если (UPCGPin* OtherPin = Edge->GetOtherPin(this))
258     Вызывает OtherPin->Modify()
259     Вызывает ensure(OtherPin->Edges.Remove(Edge))
262     Вызывает FLinkerLoad::InvalidateExport(Edge)
263     Вызывает Edge->Rename(/*NewName=*/nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
264     Записывает в bChanged значение true
266     Если (InTouchedNodes)
268       Вызывает InTouchedNodes->Add(OtherPin->Node)
271     Если (OptionalOtherPinsTouched)
273       Вызывает OptionalOtherPinsTouched->Add(OtherPin)
278 Вызывает Edges.Reset()
280 Возвращает bChanged
```

<a id="sym-571306"></a>

## UPCGPin::BreakAllIncompatibleEdges

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 283 · function

```
bool UPCGPin::BreakAllIncompatibleEdges(TSet<UPCGNode * > * InTouchedNodes,FString * OptionalReason)
```

AST · строки 283–369

```
285 Объявляет — bool bChanged = false;
286 Объявляет — bool bHasAValidEdge = false;
288 Объявляет — auto AppendReason = [OptionalReason](FString InReason) { if (!OptionalReason) { return; } if (OptionalReason->IsEmpty()) { *OptionalReason = MoveTemp(InReason); } else { *OptionalReason = FString::Printf(TEXT("%s\n%s"), **OptionalReason, *InReason); } };
305 Объявляет — const FName ThisPinName = Properties.Label;
307 Цикл — for (int32 EdgeIndex = Edges.Num() - 1; EdgeIndex >= 0; --EdgeIndex)
309   Объявляет — UPCGEdge* Edge = Edges[EdgeIndex];
310   Объявляет — UPCGPin* OtherPin = Edge->GetOtherPin(this);
312   Объявляет — const UPCGNode* OtherNode = OtherPin ? Cast<const UPCGNode>(OtherPin->GetOuter()) : nullptr;
313   Объявляет — const FName OtherNodeName = OtherNode ? OtherNode->GetFName() : FName("Unknown");
314   Объявляет — const FName OtherPinName = OtherPin ? OtherPin->Properties.Label : FName("Unknown");
316   Объявляет — bool bRemoveEdge = (!AllowsMultipleConnections() && bHasAValidEdge);
317   Если (bRemoveEdge && OptionalReason)
319     Вызывает AppendReason(FString::Printf(TEXT("Breaking edge between %s on node %s and %s because the pin does not support multi connection."), *OtherPinName.ToString(), *OtherNodeName.ToString(), *ThisPinName.ToString()))
326   Объявляет — const EPCGDataTypeCompatibilityResult Compatibility = GetCompatibilityWithOtherPin(OtherPin);
327   Если (!PCGDataTypeCompatibilityResult::IsValid(Compatibility) && Compatibility != EPCGDataTypeCompatibilityResult::TypeCompatibleSubtypeNotCompatible)
329     Если (OptionalReason)
331       Вызывает AppendReason(FString::Printf(TEXT("Breaking edge between %s on node %s and %s because the pin types are not compatible."), *OtherPinName.ToString(), *OtherNodeName.ToString(), *ThisPinName.ToString()))
337     Записывает в bRemoveEdge значение true
340   Если (bRemoveEdge)
342     Вызывает Modify()
343     Вызывает Edges.RemoveAtSwap(EdgeIndex)
345     Если (InTouchedNodes)
347       Вызывает InTouchedNodes->Add(Node)
350     Если (OtherPin)
352       Вызывает OtherPin->Modify()
353       Вызывает ensure(OtherPin->Edges.Remove(Edge))
354       Записывает в bChanged значение true
356       Если (InTouchedNodes)
358         Вызывает InTouchedNodes->Add(OtherPin->Node)
362   Иначе
364     Записывает в bHasAValidEdge значение true
368 Возвращает bChanged
```

<a id="sym-571307"></a>

## UPCGPin::BreakAllIncompatibleEdges::__anon4c4858a40102

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 289 · function

```
UPCGPin::BreakAllIncompatibleEdges::__anon4c4858a40102(FString InReason)
```

Лямбда AST · строки 289–303

```
288 Захват лямбды — [OptionalReason]
290 Если (!OptionalReason)
292   Завершает вызов без значения
295 Если (OptionalReason->IsEmpty())
297   Записывает в *OptionalReason значение MoveTemp(InReason)
299 Иначе
301   Записывает в *OptionalReason значение FString::Printf(TEXT("%s\n%s"), **OptionalReason, *InReason)
```

<a id="sym-571308"></a>

## UPCGPin::IsConnected

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 371 · function

```
bool UPCGPin::IsConnected() const
```

AST · строки 371–382

```
373 Перебор — for (const UPCGEdge* Edge : Edges)
375   Если (Edge && Edge->IsValid())
377     Возвращает true
381 Возвращает false
```

<a id="sym-571309"></a>

## UPCGPin::IsOutputPin

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 384 · function

```
bool UPCGPin::IsOutputPin() const
```

AST · строки 384–388

```
386 Вызывает check(Node)
387 Возвращает Node->GetOutputPin(Properties.Label) == this
```

<a id="sym-571310"></a>

## UPCGPin::EdgeCount

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 390 · function

```
int32 UPCGPin::EdgeCount() const
```

AST · строки 390–402

```
392 Объявляет — int32 EdgeNum = 0;
393 Перебор — for (const UPCGEdge* Edge : Edges)
395   Если (Edge && Edge->IsValid())
397     Операция — ++EdgeNum
401 Возвращает EdgeNum
```

<a id="sym-571311"></a>

## UPCGPin::GetCurrentTypes

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 404 · function

```
EPCGDataType UPCGPin::GetCurrentTypes() const
```

AST с фрагментами · строки 404–409

```
406 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetCurrentTypesID();
408 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571312"></a>

## UPCGPin::GetCurrentTypesID

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 411 · function

```
FPCGDataTypeIdentifier UPCGPin::GetCurrentTypesID() const
```

AST · строки 411–416

```
413 Вызывает check(Node)
414 Объявляет — const UPCGSettings* Settings = Node->GetSettings();
415 Возвращает Settings ? Settings->GetCurrentPinTypesID(this) : Properties.AllowedTypes
```

<a id="sym-571313"></a>

## UPCGPin::IsCompatible

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 418 · function

```
bool UPCGPin::IsCompatible(const UPCGPin * OtherPin) const
```

AST · строки 418–422

```
420 Объявляет — const EPCGDataTypeCompatibilityResult Compatibility = GetCompatibilityWithOtherPin(OtherPin);
421 Возвращает PCGDataTypeCompatibilityResult::IsValid(Compatibility)
```

<a id="sym-571314"></a>

## UPCGPin::GetCompatibilityWithOtherPin

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 424 · function

```
EPCGDataTypeCompatibilityResult UPCGPin::GetCompatibilityWithOtherPin(const UPCGPin * OtherPin,FText * OptionalOutCompatibilityMessage) const
```

AST · строки 424–436

```
426 Объявляет — const bool bThisIsOutputPin = IsOutputPin();
427 Если (!OtherPin || bThisIsOutputPin == OtherPin->IsOutputPin())
429   Возвращает EPCGDataTypeCompatibilityResult::NotCompatible
432 Объявляет — const UPCGPin* UpstreamPin = bThisIsOutputPin ? this : OtherPin;
433 Объявляет — const UPCGPin* DownstreamPin = bThisIsOutputPin ? OtherPin : this;
435 Возвращает FPCGModule::GetConstDataTypeRegistry().IsCompatible(UpstreamPin->GetCurrentTypesID(), DownstreamPin->Properties.AllowedTypes, OptionalOutCompatibilityMessage)
```

<a id="sym-571315"></a>

## UPCGPin::IsDownstreamPinTypeCompatible

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 438 · function

```
bool UPCGPin::IsDownstreamPinTypeCompatible(const EPCGDataType UpstreamTypes) const
```

AST · строки 438–442

```
440 Объявляет — const EPCGDataTypeCompatibilityResult Compatibility = FPCGModule::GetConstDataTypeRegistry().IsCompatible(FPCGDataTypeIdentifier{UpstreamTypes}, Properties.AllowedTypes);
441 Возвращает PCGDataTypeCompatibilityResult::IsValid(Compatibility)
```

<a id="sym-571316"></a>

## UPCGPin::AllowsMultipleConnections

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 444 · function

```
bool UPCGPin::AllowsMultipleConnections() const
```

AST · строки 444–448

```
447 Возвращает IsOutputPin() || Properties.AllowsMultipleConnections()
```

<a id="sym-571317"></a>

## UPCGPin::AllowsMultipleData

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 450 · function

```
bool UPCGPin::AllowsMultipleData() const
```

AST · строки 450–453

```
452 Возвращает Properties.bAllowMultipleData
```

<a id="sym-571318"></a>

## UPCGPin::CanConnect

Plugins/PCG/Source/PCG/Private/PCGPin.cpp, строка 455 · function

```
bool UPCGPin::CanConnect(const UPCGPin * OtherPin) const
```

AST · строки 455–458

```
457 Возвращает OtherPin && (Edges.IsEmpty() || AllowsMultipleConnections())
```

<a id="sym-571319"></a>

## ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 28 · prototype

```
ENUM_CLASS_FLAGS(EPCGPointSerializeFields)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-571320"></a>

## FPCGPoint::FPCGPoint

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 30 · function

```
FPCGPoint::FPCGPoint(const FTransform & InTransform,float InDensity,int32 InSeed)
```

AST · строки 30–35

```
31 Инициализирует — : Transform(InTransform) , Density(InDensity) , Seed(InSeed)
34 Пустое тело функции.
```

<a id="sym-571321"></a>

## FPCGPoint::Serialize

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 37 · function

```
bool FPCGPoint::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 37–132

```
39 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
43 Вызывает UnderlyingArchive.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
46 Если (UnderlyingArchive.CustomVer(FFortniteReleaseBranchCustomObjectVersion::GUID) < FFortniteReleaseBranchCustomObjectVersion::PCGPointStructuredSerializer)
48   Возвращает false
51 Объявляет — const FPCGPoint Default;
52 Объявляет — EPCGPointSerializeFields SerializeMask = EPCGPointSerializeFields::None;
53 Если (!UnderlyingArchive.IsLoading())
55   Если (Density != Default.Density)
57     Вызывает EnumAddFlags(SerializeMask, EPCGPointSerializeFields::Density)
60   Если (BoundsMin != Default.BoundsMin)
62     Вызывает EnumAddFlags(SerializeMask, EPCGPointSerializeFields::BoundsMin)
65   Если (BoundsMax != Default.BoundsMax)
67     Вызывает EnumAddFlags(SerializeMask, EPCGPointSerializeFields::BoundsMax)
70   Если (Color != Default.Color)
72     Вызывает EnumAddFlags(SerializeMask, EPCGPointSerializeFields::Color)
75   Если (Steepness != Default.Steepness)
77     Вызывает EnumAddFlags(SerializeMask, EPCGPointSerializeFields::Steepness)
80   Если (Seed != Default.Seed)
82     Вызывает EnumAddFlags(SerializeMask, EPCGPointSerializeFields::Seed)
85   Если (MetadataEntry != Default.MetadataEntry)
87     Вызывает EnumAddFlags(SerializeMask, EPCGPointSerializeFields::MetadataEntry)
91 Объявляет — FStructuredArchive::FRecord Record = Slot.EnterRecord();
93 Операция — Record << SA_VALUE(TEXT("SerializeMask"), SerializeMask)
94 Операция — Record << SA_VALUE(TEXT("Transform"), Transform)
96 Если (EnumHasAnyFlags(SerializeMask, EPCGPointSerializeFields::Density))
98   Операция — Record << SA_VALUE(TEXT("Density"), Density)
101 Если (EnumHasAnyFlags(SerializeMask, EPCGPointSerializeFields::BoundsMin))
103   Операция — Record << SA_VALUE(TEXT("BoundsMin"), BoundsMin)
106 Если (EnumHasAnyFlags(SerializeMask, EPCGPointSerializeFields::BoundsMax))
108   Операция — Record << SA_VALUE(TEXT("BoundsMax"), BoundsMax)
111 Если (EnumHasAnyFlags(SerializeMask, EPCGPointSerializeFields::Color))
113   Операция — Record << SA_VALUE(TEXT("Color"), Color)
116 Если (EnumHasAnyFlags(SerializeMask, EPCGPointSerializeFields::Steepness))
118   Операция — Record << SA_VALUE(TEXT("Steepness"), Steepness)
121 Если (EnumHasAnyFlags(SerializeMask, EPCGPointSerializeFields::Seed))
123   Операция — Record << SA_VALUE(TEXT("Seed"), Seed)
126 Если (EnumHasAnyFlags(SerializeMask, EPCGPointSerializeFields::MetadataEntry))
128   Операция — Record << SA_VALUE(TEXT("MetadataEntry"), MetadataEntry)
131 Возвращает true
```

<a id="sym-571322"></a>

## FPCGPoint::HasCustomPropertyGetterSetter

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 134 · function

```
bool FPCGPoint::HasCustomPropertyGetterSetter(FName Name)
```

Возвращает результат PCGPointCustomPropertyNames::IsCustomPropertyName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает PCGPointCustomPropertyNames::IsCustomPropertyName(Name)
```

<a id="sym-571323"></a>

## FPCGPoint::CreateCustomPropertyAccessor

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 139 · function

```
TUniquePtr<IPCGAttributeAccessor> FPCGPoint::CreateCustomPropertyAccessor(FName Name)
```

AST · строки 139–190

```
141 Если (Name == PCGPointCustomPropertyNames::ExtentsName)
143   Возвращает MakeUnique<FPCGCustomPointAccessor<FVector>>( [](const FPCGPoint& Point, void* OutValue) { *reinterpret_cast<FVector*>(OutValue) = Point.GetExtents(); return true; }, [](FPCGPoint& Point, const void* InValue) { Point.SetExtents(*reinterpret_cast<const FVector*>(InValue)); return true; } )
148 Иначе
148   Если (Name == PCGPointCustomPropertyNames::LocalCenterName)
150     Возвращает MakeUnique<FPCGCustomPointAccessor<FVector>>( [](const FPCGPoint& Point, void* OutValue) { *reinterpret_cast<FVector*>(OutValue) = Point.GetLocalCenter(); return true; }, [](FPCGPoint& Point, const void* InValue) { Point.SetLocalCenter(*reinterpret_cast<const FVector*>(InValue)); return true; } )
155   Иначе
155     Если (Name == PCGPointCustomPropertyNames::PositionName)
157       Возвращает MakeUnique<FPCGCustomPointAccessor<FVector>>( [](const FPCGPoint& Point, void* OutValue) { *reinterpret_cast<FVector*>(OutValue) = Point.Transform.GetLocation(); return true; }, [](FPCGPoint& Point, const void* InValue) { Point.Transform.SetLocation(*reinterpret_cast<const FVector*>(InValue)); return true; } )
162     Иначе
162       Если (Name == PCGPointCustomPropertyNames::RotationName)
164         Возвращает MakeUnique<FPCGCustomPointAccessor<FQuat>>( [](const FPCGPoint& Point, void* OutValue) { *reinterpret_cast<FQuat*>(OutValue) = Point.Transform.GetRotation(); return true; }, [](FPCGPoint& Point, const void* InValue) { Point.Transform.SetRotation(*reinterpret_cast<const FQuat*>(InValue)); return true; } )
169       Иначе
169         Если (Name == PCGPointCustomPropertyNames::ScaleName)
171           Возвращает MakeUnique<FPCGCustomPointAccessor<FVector>>( [](const FPCGPoint& Point, void* OutValue) { *reinterpret_cast<FVector*>(OutValue) = Point.Transform.GetScale3D(); return true; }, [](FPCGPoint& Point, const void* InValue) { Point.Transform.SetScale3D(*reinterpret_cast<const FVector*>(InValue)); return true; } )
176         Иначе
176           Если (Name == PCGPointCustomPropertyNames::LocalSizeName)
178             Возвращает MakeUnique<FPCGCustomPointAccessor<FVector>>( [](const FPCGPoint& Point, void* OutValue) { *reinterpret_cast<FVector*>(OutValue) = Point.GetLocalSize(); return true; } )
182           Иначе
182             Если (Name == PCGPointCustomPropertyNames::ScaledLocalSizeName)
184               Возвращает MakeUnique<FPCGCustomPointAccessor<FVector>>( [](const FPCGPoint& Point, void* OutValue) { *reinterpret_cast<FVector*>(OutValue) = Point.GetScaledLocalSize(); return true; } )
189 Возвращает TUniquePtr<IPCGAttributeAccessor>()
```

<a id="sym-571324"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870102

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 144 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870102(const FPCGPoint& Point, void* OutValue)
```

Лямбда AST · строки 144–144

```
144 Захват лямбды — []
144 Записывает в *reinterpret_cast<FVector*>(OutValue) значение Point.GetExtents()
144 Возвращает true
```

<a id="sym-571325"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870202

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 145 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870202(FPCGPoint& Point, const void* InValue)
```

Лямбда AST · строки 145–145

```
145 Захват лямбды — []
145 Вызывает Point.SetExtents(*reinterpret_cast<const FVector*>(InValue))
145 Возвращает true
```

<a id="sym-571326"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870302

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 151 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870302(const FPCGPoint& Point, void* OutValue)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Записывает в *reinterpret_cast<FVector*>(OutValue) значение Point.GetLocalCenter()
151 Возвращает true
```

<a id="sym-571327"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870402

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 152 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870402(FPCGPoint& Point, const void* InValue)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — []
152 Вызывает Point.SetLocalCenter(*reinterpret_cast<const FVector*>(InValue))
152 Возвращает true
```

<a id="sym-571328"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870502

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 158 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870502(const FPCGPoint& Point, void* OutValue)
```

Лямбда AST · строки 158–158

```
158 Захват лямбды — []
158 Записывает в *reinterpret_cast<FVector*>(OutValue) значение Point.Transform.GetLocation()
158 Возвращает true
```

<a id="sym-571329"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870602

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 159 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870602(FPCGPoint& Point, const void* InValue)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Вызывает Point.Transform.SetLocation(*reinterpret_cast<const FVector*>(InValue))
159 Возвращает true
```

<a id="sym-571330"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870702

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 165 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870702(const FPCGPoint& Point, void* OutValue)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Записывает в *reinterpret_cast<FQuat*>(OutValue) значение Point.Transform.GetRotation()
165 Возвращает true
```

<a id="sym-571331"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870802

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 166 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870802(FPCGPoint& Point, const void* InValue)
```

Лямбда AST · строки 166–166

```
166 Захват лямбды — []
166 Вызывает Point.Transform.SetRotation(*reinterpret_cast<const FQuat*>(InValue))
166 Возвращает true
```

<a id="sym-571332"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870902

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 172 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870902(const FPCGPoint& Point, void* OutValue)
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Записывает в *reinterpret_cast<FVector*>(OutValue) значение Point.Transform.GetScale3D()
172 Возвращает true
```

<a id="sym-571333"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870a02

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 173 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870a02(FPCGPoint& Point, const void* InValue)
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — []
173 Вызывает Point.Transform.SetScale3D(*reinterpret_cast<const FVector*>(InValue))
173 Возвращает true
```

<a id="sym-571334"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870b02

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 179 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870b02(const FPCGPoint& Point, void* OutValue)
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — []
179 Записывает в *reinterpret_cast<FVector*>(OutValue) значение Point.GetLocalSize()
179 Возвращает true
```

<a id="sym-571335"></a>

## FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870c02

Plugins/PCG/Source/PCG/Private/PCGPoint.cpp, строка 185 · function

```
FPCGPoint::CreateCustomPropertyAccessor::__anon1ec24e870c02(const FPCGPoint& Point, void* OutValue)
```

Лямбда AST · строки 185–185

```
185 Захват лямбды — []
185 Записывает в *reinterpret_cast<FVector*>(OutValue) значение Point.GetScaledLocalSize()
185 Возвращает true
```

<a id="sym-571336"></a>

## FPCGPointArray::FPCGPointArray

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 9 · function

```
FPCGPointArray::FPCGPointArray()
```

AST · строки 9–20

```
11 Объявляет — FPCGPoint DefaultPoint;
12 Вызывает Transform.SetValue(DefaultPoint.Transform)
13 Вызывает Density.SetValue(DefaultPoint.Density)
14 Вызывает BoundsMin.SetValue(DefaultPoint.BoundsMin)
15 Вызывает BoundsMax.SetValue(DefaultPoint.BoundsMax)
16 Вызывает Color.SetValue(DefaultPoint.Color)
17 Вызывает Steepness.SetValue(DefaultPoint.Steepness)
18 Вызывает Seed.SetValue(DefaultPoint.Seed)
19 Вызывает MetadataEntry.SetValue(DefaultPoint.MetadataEntry)
```

<a id="sym-571337"></a>

## FPCGPointArray::SetNumPoints

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 22 · function

```
void FPCGPointArray::SetNumPoints(int32 InNumPoints,bool bInitializeValues)
```

AST · строки 22–36

```
24 Записывает в NumPoints значение InNumPoints
25 Записывает в bInitializedValues значение bInitializeValues
28 Вызывает Transform.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
29 Вызывает Density.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
30 Вызывает BoundsMin.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
31 Вызывает BoundsMax.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
32 Вызывает Color.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
33 Вызывает Steepness.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
34 Вызывает Seed.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
35 Вызывает MetadataEntry.SetNum(NumPoints, /*bAllocate=*/false, bInitializedValues)
```

<a id="sym-571338"></a>

## FPCGPointArray::RemoveAt

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 38 · function

```
void FPCGPointArray::RemoveAt(int32 Index)
```

AST · строки 38–58

```
40 Если (Index >= 0 && Index < NumPoints)
42   Обновляет NumPoints операцией -= с 1
44   Вызывает Transform.RemoveAt(Index)
45   Вызывает Density.RemoveAt(Index)
46   Вызывает BoundsMin.RemoveAt(Index)
47   Вызывает BoundsMax.RemoveAt(Index)
48   Вызывает Color.RemoveAt(Index)
49   Вызывает Steepness.RemoveAt(Index)
50   Вызывает Seed.RemoveAt(Index)
51   Вызывает MetadataEntry.RemoveAt(Index)
53   Если (NumPoints == 1)
55     Записывает в bInitializedValues значение false
```

<a id="sym-571339"></a>

## FPCGPointArray::Allocate

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 60 · function

```
void FPCGPointArray::Allocate(EPCGPointNativeProperties InProperties)
```

AST · строки 60–101

```
62 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Transform))
64   Вызывает Transform.Allocate(bInitializedValues)
67 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Density))
69   Вызывает Density.Allocate(bInitializedValues)
72 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::BoundsMin))
74   Вызывает BoundsMin.Allocate(bInitializedValues)
77 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::BoundsMax))
79   Вызывает BoundsMax.Allocate(bInitializedValues)
82 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Color))
84   Вызывает Color.Allocate(bInitializedValues)
87 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Steepness))
89   Вызывает Steepness.Allocate(bInitializedValues)
92 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Seed))
94   Вызывает Seed.Allocate(bInitializedValues)
97 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::MetadataEntry))
99   Вызывает MetadataEntry.Allocate(bInitializedValues)
```

<a id="sym-571340"></a>

## FPCGPointArray::Free

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 103 · function

```
void FPCGPointArray::Free(EPCGPointNativeProperties InProperties)
```

AST · строки 103–144

```
105 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Transform))
107   Вызывает Transform.Free()
110 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Density))
112   Вызывает Density.Free()
115 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::BoundsMin))
117   Вызывает BoundsMin.Free()
120 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::BoundsMax))
122   Вызывает BoundsMax.Free()
125 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Color))
127   Вызывает Color.Free()
130 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Steepness))
132   Вызывает Steepness.Free()
135 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::Seed))
137   Вызывает Seed.Free()
140 Если (EnumHasAnyFlags(InProperties, EPCGPointNativeProperties::MetadataEntry))
142   Вызывает MetadataEntry.Free()
```

<a id="sym-571341"></a>

## FPCGPointArray::MoveRange

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 146 · function

```
void FPCGPointArray::MoveRange(int32 RangeStartIndex,int32 MoveToIndex,int32 NumElements)
```

AST · строки 146–159

```
148 Если (RangeStartIndex != MoveToIndex && NumElements > 0)
150   Вызывает Transform.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
151   Вызывает Density.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
152   Вызывает BoundsMin.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
153   Вызывает BoundsMax.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
154   Вызывает Color.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
155   Вызывает Steepness.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
156   Вызывает Seed.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
157   Вызывает MetadataEntry.MoveRange(RangeStartIndex, MoveToIndex, NumElements)
```

<a id="sym-571342"></a>

## FPCGPointArray::GetTransformCopy

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 161 · function

```
TArray<FTransform> FPCGPointArray::GetTransformCopy() const
```

Возвращает результат Transform.GetCopy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает Transform.GetCopy()
```

<a id="sym-571343"></a>

## FPCGPointArray::Serialize

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 166 · function

```
bool FPCGPointArray::Serialize(FArchive & Ar)
```

AST · строки 166–181

```
168 Вызывает LLM_SCOPE_BYTAG(PCG)
170 Операция — Ar << NumPoints
171 Вызывает Transform.Serialize(Ar)
172 Вызывает Density.Serialize(Ar)
173 Вызывает BoundsMin.Serialize(Ar)
174 Вызывает BoundsMax.Serialize(Ar)
175 Вызывает Color.Serialize(Ar)
176 Вызывает Steepness.Serialize(Ar)
177 Вызывает Seed.Serialize(Ar)
178 Вызывает MetadataEntry.Serialize(Ar)
180 Возвращает true
```

<a id="sym-571344"></a>

## FPCGPointArray::CopyPropertiesTo

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 183 · function

```
void FPCGPointArray::CopyPropertiesTo(FPCGPointArray & OutPointArray,int32 StartReadIndex,int32 StartWriteIndex,int32 Count,EPCGPointNativeProperties Properties) const
```

AST · строки 183–224

```
185 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Transform))
187   Вызывает Transform.CopyTo(OutPointArray.Transform, StartReadIndex, StartWriteIndex, Count)
190 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Density))
192   Вызывает Density.CopyTo(OutPointArray.Density, StartReadIndex, StartWriteIndex, Count)
195 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::BoundsMin))
197   Вызывает BoundsMin.CopyTo(OutPointArray.BoundsMin, StartReadIndex, StartWriteIndex, Count)
200 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::BoundsMax))
202   Вызывает BoundsMax.CopyTo(OutPointArray.BoundsMax, StartReadIndex, StartWriteIndex, Count)
205 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Color))
207   Вызывает Color.CopyTo(OutPointArray.Color, StartReadIndex, StartWriteIndex, Count)
210 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Steepness))
212   Вызывает Steepness.CopyTo(OutPointArray.Steepness, StartReadIndex, StartWriteIndex, Count)
215 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::Seed))
217   Вызывает Seed.CopyTo(OutPointArray.Seed, StartReadIndex, StartWriteIndex, Count)
220 Если (EnumHasAllFlags(Properties, EPCGPointNativeProperties::MetadataEntry))
222   Вызывает MetadataEntry.CopyTo(OutPointArray.MetadataEntry, StartReadIndex, StartWriteIndex, Count)
```

<a id="sym-571345"></a>

## FPCGPointArray::GetAllocatedProperties

Plugins/PCG/Source/PCG/Private/PCGPointArray.cpp, строка 226 · function

```
EPCGPointNativeProperties FPCGPointArray::GetAllocatedProperties() const
```

AST · строки 226–271

```
228 Объявляет — EPCGPointNativeProperties AllocatedProperties = EPCGPointNativeProperties::None;
230 Если (Transform.IsAllocated())
232   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::Transform
235 Если (Density.IsAllocated())
237   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::Density
240 Если (BoundsMin.IsAllocated())
242   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::BoundsMin
245 Если (BoundsMax.IsAllocated())
247   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::BoundsMax
250 Если (Color.IsAllocated())
252   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::Color
255 Если (Steepness.IsAllocated())
257   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::Steepness
260 Если (Seed.IsAllocated())
262   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::Seed
265 Если (MetadataEntry.IsAllocated())
267   Обновляет AllocatedProperties операцией |= с EPCGPointNativeProperties::MetadataEntry
270 Возвращает AllocatedProperties
```

<a id="sym-571346"></a>

## PCGProfilingLog::GetNodeName

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 28 · function

```
FString PCGProfilingLog::GetNodeName(const UPCGNode * InNode)
```

AST · строки 28–65

```
30 Если (!InNode)
32   Возвращает TEXT("<unknown>")
36 Если (InNode->HasAuthoredTitle())
38   Возвращает InNode->GetAuthoredTitleLine().ToString()
42 Объявляет — FText GeneratedTitle = InNode->GetGeneratedTitleLine();
43 Если (!GeneratedTitle.IsEmpty())
45   Возвращает GeneratedTitle.ToString()
49 Объявляет — const UPCGSettings* Settings = InNode->GetSettings();
50 Если (!Settings)
52   Возвращает TEXT("<unknown>")
55 Объявляет — FString Name = Settings->GetClass()->GetName();
56 Если (Name.StartsWith(TEXT("PCG")))
58   Записывает в Name значение Name.Mid(3)
60 Если (Name.EndsWith(TEXT("Settings")))
62   Записывает в Name значение Name.LeftChop(8)
64 Возвращает Name
```

<a id="sym-571347"></a>

## PCGProfilingLog::LogRow

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 67 · function

```
void PCGProfilingLog::LogRow(const FString & IndentedName,const PCGUtils::FCallTime & Timer,int32 CallCount)
```

AST · строки 67–78

```
69 Объявляет — const double PrepMs = Timer.PrepareDataTime * 1000.0;
70 Объявляет — const double ExecMs = Timer.ExecutionTime * 1000.0;
71 Объявляет — const double PostMs = Timer.PostExecuteTime * 1000.0;
72 Объявляет — const double GpuMs = Timer.GPUTime.Get(0.0) * 1000.0;
73 Объявляет — const double CpuMB = Timer.OutputCPUMemorySize.Get(0) / (1024.0 * 1024.0);
74 Объявляет — const double GpuMB = Timer.OutputGPUMemorySize.Get(0) / (1024.0 * 1024.0);
76 Объявляет — const FString DisplayName = IndentedName.Len() > 40 ? IndentedName.Left(37) + TEXT("...") : IndentedName;
77 Вызывает UE_LOGF(LogPCG, Log, "  %-40ls  %6d  %13.3f  %13.3f  %13.3f  %9.3f  %13.3f  %13.3f", *DisplayName, CallCount, PrepMs, ExecMs, PostMs, GpuMs, CpuMB, GpuMB)
```

<a id="sym-571348"></a>

## PCGProfilingLog::IsEnabled

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 81 · function

```
bool PCGProfilingLog::IsEnabled()
```

AST · строки 81–84

```
83 Возвращает bLogProfilingData
```

<a id="sym-571349"></a>

## PCGProfilingLog::LogProfilingData

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 86 · function

```
void PCGProfilingLog::LogProfilingData(IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InStatus)
```

AST · строки 86–247

```
88 Вызывает check(IsInGameThread())
90 Если (InStatus == EPCGGenerationStatus::Aborted || !InExecutionSource)
92   Завершает вызов без значения
95 Объявляет — IPCGGraphExecutionState& State = InExecutionSource->GetExecutionState();
96 Объявляет — FPCGGraphExecutionInspection& Inspection = State.GetInspection();
97 Объявляет — TMap<TObjectKey<const UPCGNode>, TSet<FPCGGraphExecutionInspection::FNodeExecutedNotificationData>> ExecutedStacks = Inspection.GetExecutedNodeStacks();
99 Если (ExecutedStacks.IsEmpty())
101   Завершает вызов без значения
105 Операция — struct FNodeStats { PCGUtils::FCallTime Timer; int32 CallCount = 0; }
111 Объявляет — TMap<TObjectKey<const UPCGNode>, FNodeStats> Timers;
113 Перебор — for (const auto& [NodeKey, Executions] : ExecutedStacks)
115   Объявляет — FNodeStats& Stats = Timers.FindOrAdd(NodeKey);
116   Обновляет Stats.CallCount операцией += с Executions.Num()
118   Перебор — for (const FPCGGraphExecutionInspection::FNodeExecutedNotificationData& Exec : Executions)
120     Обновляет Stats.Timer.PrepareDataTime операцией += с Exec.Timer.PrepareDataTime
121     Обновляет Stats.Timer.ExecutionTime операцией += с Exec.Timer.ExecutionTime
122     Обновляет Stats.Timer.PostExecuteTime операцией += с Exec.Timer.PostExecuteTime
123     Если (Exec.Timer.GPUTime.IsSet())
125       Записывает в Stats.Timer.GPUTime значение Stats.Timer.GPUTime.Get(0.0) + Exec.Timer.GPUTime.GetValue()
127     Если (Exec.Timer.OutputCPUMemorySize.IsSet())
129       Записывает в Stats.Timer.OutputCPUMemorySize значение Stats.Timer.OutputCPUMemorySize.Get(0) + Exec.Timer.OutputCPUMemorySize.GetValue()
131     Если (Exec.Timer.OutputGPUMemorySize.IsSet())
133       Записывает в Stats.Timer.OutputGPUMemorySize значение Stats.Timer.OutputGPUMemorySize.Get(0) + Exec.Timer.OutputGPUMemorySize.GetValue()
138 Ветка препроцессора — #if !WITH_EDITOR
140   Вызывает Inspection.ClearExecutedNodeData()
143 Операция — struct FRow { FString Name; const UPCGNode* Node = nullptr; PCGUtils::FCallTime Timer; int32 CallCount = 0; double TotalMs() const { return (Timer.PrepareDataTime + Timer.ExecutionTime + Timer.PostExecuteTime + Timer.GPUTime.Get(0.0)) * 1000.0; } }
156 Объявляет — TArray<FRow> Rows;
157 Вызывает Rows.Reserve(Timers.Num())
158 Перебор — for (const auto& Pair : Timers)
160   Объявляет — const UPCGNode* Node = Pair.Key.ResolveObjectPtr();
161   Вызывает Rows.Add({ .Name = PCGProfilingLog::GetNodeName(Node), .Node = Node, .Timer = Pair.Value.Timer, .CallCount = Pair.Value.CallCount })
165 Объявляет — TMap<UPCGGraph*, TArray<int32>> RowsByGraph;
166 Цикл — for (int32 i = 0; i < Rows.Num(); ++i)
168   Объявляет — UPCGGraph* Graph = Rows[i].Node ? Rows[i].Node->GetGraph() : nullptr;
169   Вызывает RowsByGraph.FindOrAdd(Graph).Add(i)
171 Перебор — for (auto& Pair : RowsByGraph)
173   Вызывает Pair.Value.Sort([&Rows](int32 A, int32 B) { return Rows[A].TotalMs() > Rows[B].TotalMs(); })
176 Объявляет — UPCGGraph* RootGraph = State.GetGraph();
177 Объявляет — const FString SourceName = State.GetDebugName();
178 Объявляет — const FString GraphName = RootGraph ? RootGraph->GetName() : FString(TEXT("<unknown>"));
179 Объявляет — const uint32 GridSize = State.GetGenerationGridSize();
180 Объявляет — const FString GridStr = (GridSize != 0) ? FString::Printf(TEXT(" Grid: %u"), GridSize) : FString();
183 Объявляет — const int32 TableWidth = 136;
184 Объявляет — const FString Sep = FString(TEXT("  ")) + FString::ChrN(TableWidth - 2, '-');
185 Объявляет — const int32 TitleStart = TableWidth / 5;
186 Объявляет — const FString TitleContent = FString::Printf(TEXT(" %ls [%ls]%ls "), *SourceName, *GraphName, *GridStr);
187 Объявляет — const FString TitleLine = FString(TEXT("  ")) + FString::ChrN(TitleStart - 2, '-') + TitleContent + FString::ChrN(FMath::Max(0, TableWidth - TitleStart - TitleContent.Len()), '-');
189 Вызывает UE_LOG(LogPCG, Log, TEXT(" "))
190 Вызывает UE_LOGF(LogPCG, Log, "%ls", *TitleLine)
191 Вызывает UE_LOGF(LogPCG, Log, "  %-40s  %6s  %13s  %13s  %13s  %9s  %13s  %13s", "Node", "Calls", "CPU Prep (ms)", "CPU Exec (ms)", "CPU Post (ms)", "GPU (ms)", "CPU data (MB)", "GPU data (MB)")
192 Вызывает UE_LOGF(LogPCG, Log, "%ls", *Sep)
195 Объявляет — TSet<UPCGGraph*> PrintedGraphs;
196 Объявляет — TFunction<void(UPCGGraph*, int32)> LogGraph;
197 Записывает в LogGraph значение [&](UPCGGraph* Graph, int32 Depth) { if (!Graph || PrintedGraphs.Contains(Graph)) { return; } PrintedGraphs.Add(Graph); const FString Indent = FString::ChrN(Depth * 2, ' '); if (const TArray<int32>* Indices = RowsByGraph.Find(Graph)) { for (int32 Idx : *Indices) { const FRow& Row = Rows[Idx]; PCGProfilingLog::LogRow(Indent + Row.Name, Row.Timer, Row.CallCount); } } // Walk the graph's node list to find subgraph calls and recurse in graph-order. Graph->ForEachNode([&](UPCGNode* Node) -> bool { if (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node)) { UPCGGraph* ChildGraph = SubgraphNode->GetSubgraph().Get(); if (ChildGraph && RowsByGraph.Contains(ChildGraph) && !PrintedGraphs.Contains(ChildGraph)) { const FString NodeLabel = PCGProfilingLog::GetNodeName(Node); UE_LOGF(LogPCG, Log, "  %ls[%ls (Graph: %ls)]", *Indent, *NodeLabel, *ChildGraph->GetName()); LogGraph(ChildGraph, Depth + 1); } } return true; }); }
234 Вызывает LogGraph(RootGraph, 0)
237 Перебор — for (auto& Pair : RowsByGraph)
239   Если (Pair.Key && !PrintedGraphs.Contains(Pair.Key))
241     Вызывает UE_LOGF(LogPCG, Log, "  [Graph: %ls]", *Pair.Key->GetName())
242     Вызывает LogGraph(Pair.Key, 1)
246 Вызывает UE_LOGF(LogPCG, Log, "%ls", *Sep)
```

<a id="sym-571350"></a>

## PCGProfilingLog::LogProfilingData::FRow::TotalMs

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 150 · function

```
double PCGProfilingLog::LogProfilingData::FRow::TotalMs() const
```

AST · строки 150–153

```
152 Возвращает (Timer.PrepareDataTime + Timer.ExecutionTime + Timer.PostExecuteTime + Timer.GPUTime.Get(0.0)) * 1000.0
```

<a id="sym-571351"></a>

## PCGProfilingLog::LogProfilingData::__anon200383890102

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 173 · function

```
PCGProfilingLog::LogProfilingData::__anon200383890102(int32 A, int32 B)
```

Лямбда AST · строки 173–173

```
173 Захват лямбды — [&Rows]
173 Возвращает Rows[A].TotalMs() > Rows[B].TotalMs()
```

<a id="sym-571352"></a>

## PCGProfilingLog::LogProfilingData::__anon200383890202

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 198 · function

```
PCGProfilingLog::LogProfilingData::__anon200383890202(UPCGGraph* Graph, int32 Depth)
```

Лямбда AST · строки 198–232

```
197 Захват лямбды — [&]
199 Если (!Graph || PrintedGraphs.Contains(Graph))
201   Завершает вызов без значения
204 Вызывает PrintedGraphs.Add(Graph)
206 Объявляет — const FString Indent = FString::ChrN(Depth * 2, ' ');
208 Если (const TArray<int32>* Indices = RowsByGraph.Find(Graph))
210   Перебор — for (int32 Idx : *Indices)
212     Объявляет — const FRow& Row = Rows[Idx];
213     Вызывает PCGProfilingLog::LogRow(Indent + Row.Name, Row.Timer, Row.CallCount)
218 Вызывает Graph->ForEachNode([&](UPCGNode* Node) -> bool { if (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node)) { UPCGGraph* ChildGraph = SubgraphNode->GetSubgraph().Get(); if (ChildGraph && RowsByGraph.Contains(ChildGraph) && !PrintedGraphs.Contains(ChildGraph)) { const FString NodeLabel = PCGProfilingLog::GetNodeName(Node); UE_LOGF(LogPCG, Log, "  %ls[%ls (Graph: %ls)]", *Indent, *NodeLabel, *ChildGraph->GetName()); LogGraph(ChildGraph, Depth + 1); } } return true; })
```

<a id="sym-571353"></a>

## PCGProfilingLog::LogProfilingData::__anon200383890202::__anon200383890302

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.cpp, строка 219 · function

```
bool PCGProfilingLog::LogProfilingData::__anon200383890202::__anon200383890302(UPCGNode* Node)
```

Лямбда AST · строки 219–231

```
218 Захват лямбды — [&]
220 Если (const UPCGBaseSubgraphNode* SubgraphNode = Cast<UPCGBaseSubgraphNode>(Node))
222   Объявляет — UPCGGraph* ChildGraph = SubgraphNode->GetSubgraph().Get();
223   Если (ChildGraph && RowsByGraph.Contains(ChildGraph) && !PrintedGraphs.Contains(ChildGraph))
225     Объявляет — const FString NodeLabel = PCGProfilingLog::GetNodeName(Node);
226     Вызывает UE_LOGF(LogPCG, Log, "  %ls[%ls (Graph: %ls)]", *Indent, *NodeLabel, *ChildGraph->GetName())
227     Вызывает LogGraph(ChildGraph, Depth + 1)
230 Возвращает true
```

<a id="sym-571354"></a>

## PCGProfilingLog::IsEnabled

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.h, строка 14 · prototype

```
bool PCGProfilingLog::IsEnabled()
```

[Разбор связанной реализации](symbols-0572.md#sym-571348)

<a id="sym-571355"></a>

## PCGProfilingLog::LogProfilingData

Plugins/PCG/Source/PCG/Private/PCGProfilingLog.h, строка 17 · prototype

```
void PCGProfilingLog::LogProfilingData(IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InStatus)
```

[Разбор связанной реализации](symbols-0572.md#sym-571349)

Комментарий исходника

```
Emits a per-node timing table to the output log when logging is enabled.
```

<a id="sym-571356"></a>

## FPCGSettingsObjectCrc::PCGCrc

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 61 · function

```
FPCGCrc FPCGSettingsObjectCrc::PCGCrc(const UPCGSettings * PCGSettings)
```

AST · строки 61–73

```
64 Объявляет — const UPCGSettings* OriginalSettings = PCGSettings->OriginalSettings ? PCGSettings->OriginalSettings : PCGSettings;
67 Объявляет — const bool bSkipUID = !OriginalSettings->GetPackage()->HasAnyPackageFlags(PKG_TransientFlags) && OriginalSettings->GetPackage() != GetTransientPackage();
68 Объявляет — const uint32 SettingsPathOrUIDCrc = bSkipUID ? FCrc::StrCrc32(*OriginalSettings->GetPathName()) : FCrc::TypeCrc32(OriginalSettings->GetStableUID());
70 Объявляет — FPCGSettingsObjectCrc Ar(PCGSettings);
71 Объявляет — uint32 ArCrc = Ar.Crc32(const_cast<UPCGSettings*>(PCGSettings), SettingsPathOrUIDCrc);
72 Возвращает FPCGCrc(ArCrc)
```

<a id="sym-571357"></a>

## FPCGSettingsObjectCrc::ShouldSkipProperty

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 76 · function

```
bool FPCGSettingsObjectCrc::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 76–86

```
79 Если (InProperty && InProperty->HasAnyPropertyFlags(CPF_Transient))
81   Возвращает true
84 Объявляет — static FPCGSettingsHashPolicy Policy;
85 Возвращает !Policy.ShouldHashProperty(PCGSettings, InProperty)
```

<a id="sym-571358"></a>

## FPCGSettingsObjectCrc::FPCGSettingsObjectCrc

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 90 · function

```
FPCGSettingsObjectCrc::FPCGSettingsObjectCrc(const UPCGSettings * InPCGSettings)
```

AST · строки 90–93

```
91 Инициализирует — : PCGSettings(InPCGSettings)
92 Пустое тело функции.
```

<a id="sym-571359"></a>

## FPCGNodeThumbnailProxy::FromAssetPath

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 99 · function

```
FPCGNodeThumbnailProxy FPCGNodeThumbnailProxy::FromAssetPath(const FSoftObjectPath & InAssetPath)
```

AST · строки 99–102

```
101 Возвращает FPCGNodeThumbnailProxy{FTextureType{TInPlaceType<FSoftObjectPath>(), InAssetPath}}
```

<a id="sym-571360"></a>

## FPCGNodeThumbnailProxy::FromTexture

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 104 · function

```
FPCGNodeThumbnailProxy FPCGNodeThumbnailProxy::FromTexture(const UTexture * InTexture)
```

AST · строки 104–107

```
106 Возвращает FPCGNodeThumbnailProxy{FTextureType{TInPlaceType<const UTexture*>(), InTexture}}
```

<a id="sym-571361"></a>

## FPCGSettingsOverridableParam::GetPropertyPath

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 110 · function

```
FString FPCGSettingsOverridableParam::GetPropertyPath() const
```

AST · строки 110–113

```
112 Возвращает FString::JoinBy(PropertiesNames, PCGSettings::PropertyPathSeparator, [](const FName InName) { return InName.ToString(); })
```

<a id="sym-571362"></a>

## FPCGSettingsOverridableParam::GetPropertyPath::__anon504ef4ce0102

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 112 · function

```
FPCGSettingsOverridableParam::GetPropertyPath::__anon504ef4ce0102(const FName InName)
```

Лямбда AST · строки 112–112

```
112 Захват лямбды — []
112 Возвращает InName.ToString()
```

<a id="sym-571363"></a>

## FPCGSettingsOverridableParam::IsHardReferenceOverride

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 115 · function

```
bool FPCGSettingsOverridableParam::IsHardReferenceOverride() const
```

AST · строки 115–118

```
117 Возвращает !Properties.IsEmpty() && CastField<const FObjectProperty>(Properties.Last())
```

<a id="sym-571364"></a>

## FPCGSettingsOverridableParam::GenerateAllPossibleAliases

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 120 · function

```
TArray<FName> FPCGSettingsOverridableParam::GenerateAllPossibleAliases() const
```

AST · строки 120–186

```
122 Если (Properties.IsEmpty() || !HasAliases())
124   Возвращает TArray<FName>{}
127 Объявляет — auto ConcatenateNames = [](const FName& Name1, const FName& Name2) -> FName { return FName(FString::Printf(TEXT("%s/%s"), *Name1.ToString(), *Name2.ToString())); };
133 Объявляет — TArray<FName> Result;
134 Цикл — for (int32 i = 0; i < Properties.Num(); ++i)
136   Объявляет — const FPCGPropertyAliases* It = MapOfAliases.Find(i);
137   Объявляет — const TArray<FName>* CurrentAliases = It ? &It->Aliases : nullptr;
138   Объявляет — const FProperty* CurrentProperty = Properties[i];
139   Объявляет — const FName PropertyName = CurrentProperty ? CurrentProperty->GetFName() : NAME_None;
142   Если (!CurrentAliases || CurrentAliases->IsEmpty())
144     Если (Result.IsEmpty())
146       Вызывает Result.Add(PropertyName)
148     Иначе
150       Перебор — for (FName& Alias : Result)
152         Записывает в Alias значение ConcatenateNames(Alias, PropertyName)
156   Иначе
156     Если (Result.IsEmpty())
158       Если (CurrentAliases)
160         Записывает в Result значение *CurrentAliases
164       Вызывает Result.Add(PropertyName)
166     Иначе
168       Объявляет — TArray<FName> Temp;
169       Вызывает Temp.Reserve(Result.Num() * CurrentAliases->Num())
170       Перебор — for (const FName& Alias : Result)
172         Перебор — for (const FName& OtherAlias : *CurrentAliases)
174           Вызывает Temp.Add(ConcatenateNames(Alias, OtherAlias))
178         Вызывает Temp.Add(ConcatenateNames(Alias, PropertyName))
181       Записывает в Result значение std::move(Temp)
185 Возвращает Result
```

<a id="sym-571365"></a>

## FPCGSettingsOverridableParam::GenerateAllPossibleAliases::__anon504ef4ce0202

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 128 · function

```
FName FPCGSettingsOverridableParam::GenerateAllPossibleAliases::__anon504ef4ce0202(const FName& Name1, const FName& Name2)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает FName(FString::Printf(TEXT("%s/%s"), *Name1.ToString(), *Name2.ToString()))
```

<a id="sym-571366"></a>

## FPCGSettingsOverridableParam::GetDisplayPropertyPath

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 189 · function

```
FString FPCGSettingsOverridableParam::GetDisplayPropertyPath() const
```

AST · строки 189–192

```
191 Возвращает GetDisplayPropertyPathText().ToString()
```

<a id="sym-571367"></a>

## FPCGSettingsOverridableParam::GetDisplayPropertyPathText

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 194 · function

```
FText FPCGSettingsOverridableParam::GetDisplayPropertyPathText() const
```

AST · строки 194–206

```
196 Если (bHasNameClash)
198   Объявляет — TArray<FText> PropertyNames;
199   Вызывает Algo::Transform(Properties, PropertyNames, [](const FProperty* InProperty) { return InProperty ? InProperty->GetDisplayNameText() : FText(); })
200   Возвращает FText::Join(FText::FromString(PCGSettings::PropertyPathSeparator), PropertyNames)
202 Иначе
204   Возвращает !Properties.IsEmpty() && Properties.Last() ? Properties.Last()->GetDisplayNameText() : FText()
```

<a id="sym-571368"></a>

## FPCGSettingsOverridableParam::GetDisplayPropertyPathText::__anon504ef4ce0302

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 199 · function

```
FPCGSettingsOverridableParam::GetDisplayPropertyPathText::__anon504ef4ce0302(const FProperty* InProperty)
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — []
199 Возвращает InProperty ? InProperty->GetDisplayNameText() : FText()
```

<a id="sym-571369"></a>

## UPCGSettingsInterface::IsInstance

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 209 · function

```
bool UPCGSettingsInterface::IsInstance() const
```

AST · строки 209–212

```
211 Возвращает this != GetSettings()
```

<a id="sym-571370"></a>

## UPCGSettingsInterface::SetEnabled

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 214 · function

```
void UPCGSettingsInterface::SetEnabled(bool bInEnabled)
```

AST · строки 214–230

```
216 Если (bEnabled != bInEnabled)
218   Записывает в bEnabled значение bInEnabled
220   Если (UPCGSettings* Settings = GetSettings())
222     Вызывает Settings->CacheCrc()
224     Ветка препроцессора — #if WITH_EDITOR
225       Объявляет — const EPCGChangeType ChangeType = Settings->GetChangeTypeForProperty(GET_MEMBER_NAME_CHECKED(UPCGSettingsInterface, bEnabled));
226       Вызывает OnSettingsChangedDelegate.Broadcast(Settings, ChangeType)
```

<a id="sym-571371"></a>

## UPCGSettingsInterface::SetDebugged

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 232 · function

```
bool UPCGSettingsInterface::SetDebugged(bool bInDebugged)
```

AST · строки 232–251

```
234 Если (bDebug == bInDebugged)
236   Возвращает false
239 Вызывает Modify(/*bAlwaysMarkDirty=*/false)
240 Записывает в bDebug значение bInDebugged
242 Ветка препроцессора — #if WITH_EDITOR
243   Если (UPCGSettings* Settings = GetSettings())
245     Объявляет — const EPCGChangeType ChangeType = Settings->GetChangeTypeForProperty(GET_MEMBER_NAME_CHECKED(UPCGSettingsInterface, bDebug));
246     Вызывает OnSettingsChangedDelegate.Broadcast(Settings, ChangeType)
250 Возвращает true
```

<a id="sym-571372"></a>

## UPCGSettingsInterface::SetTemporaryManualEditingEnabled

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 254 · function

```
void UPCGSettingsInterface::SetTemporaryManualEditingEnabled(const bool bInEnabled)
```

Выполняет присваивание bTemporaryManualEditingEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в bTemporaryManualEditingEnabled значение bInEnabled
```

<a id="sym-571373"></a>

## UPCGSettingsInterface::SetMarkedForManualEditing

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 259 · function

```
void UPCGSettingsInterface::SetMarkedForManualEditing(const bool bInMarked)
```

Выполняет присваивание bMarkedForManualEditing из bInMarked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в bMarkedForManualEditing значение bInMarked
```

<a id="sym-571374"></a>

## UPCGSettings::GetTypeNameHash

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 265 · function

```
uint32 UPCGSettings::GetTypeNameHash() const
```

AST · строки 265–268

```
267 Возвращает GetTypeHash(GetClass()->GetName())
```

<a id="sym-571375"></a>

## UPCGSettings::operator ==

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 270 · function

```
bool UPCGSettings::operator ==(const UPCGSettings & Other) const
```

AST · строки 270–280

```
272 Если (this == &Other)
274   Возвращает true
276 Иначе
278   Возвращает FPCGSettingsObjectCrc::PCGCrc(this) == FPCGSettingsObjectCrc::PCGCrc(&Other)
```

<a id="sym-571376"></a>

## UPCGSettings::ApplyDeprecation

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 283 · function

```
void UPCGSettings::ApplyDeprecation(UPCGNode * InOutNode)
```

AST · строки 283–321

```
287 Если (DataVersion < FPCGCustomVersion::UpdateAttributePropertyInputSelector)
289   Объявляет — auto Recurse = [this](UStruct* InStructClass, void* InContainer) { auto RecurseImpl = [this](UStruct* InStructClass, void* InContainer, auto Callback) -> void { for (TFieldIterator<FStructProperty> It(InStructClass, EFieldIterationFlags::IncludeSuper); It; ++It) { const FStructProperty* Property = CastField<FStructProperty>(*It); if (!Property) { continue; } // If it is an Input Selector, apply deprecation if (Property->Struct == FPCGAttributePropertyInputSelector::StaticStruct()) { Property->ContainerPtrToValuePtr<FPCGAttributePropertyInputSelector>(InContainer)->ApplyDeprecation(DataVersion); } else { // Otherwise, go deeper. Callback(Property->Struct.Get(), Property->ContainerPtrToValuePtr<void>(InContainer), Callback); } } }; RecurseImpl(InStructClass, InContainer, RecurseImpl); };
317   Вызывает Recurse(GetClass(), this)
320 Записывает в DataVersion значение FPCGCustomVersion::LatestVersion
```

<a id="sym-571377"></a>

## UPCGSettings::ApplyDeprecation::__anon504ef4ce0402

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 290 · function

```
UPCGSettings::ApplyDeprecation::__anon504ef4ce0402(UStruct* InStructClass, void* InContainer)
```

Лямбда AST · строки 290–315

```
289 Захват лямбды — [this]
291 Объявляет — auto RecurseImpl = [this](UStruct* InStructClass, void* InContainer, auto Callback) -> void { for (TFieldIterator<FStructProperty> It(InStructClass, EFieldIterationFlags::IncludeSuper); It; ++It) { const FStructProperty* Property = CastField<FStructProperty>(*It); if (!Property) { continue; } // If it is an Input Selector, apply deprecation if (Property->Struct == FPCGAttributePropertyInputSelector::StaticStruct()) { Property->ContainerPtrToValuePtr<FPCGAttributePropertyInputSelector>(InContainer)->ApplyDeprecation(DataVersion); } else { // Otherwise, go deeper. Callback(Property->Struct.Get(), Property->ContainerPtrToValuePtr<void>(InContainer), Callback); } } };
314 Вызывает RecurseImpl(InStructClass, InContainer, RecurseImpl)
```

<a id="sym-571378"></a>

## UPCGSettings::ApplyDeprecation::__anon504ef4ce0402::__anon504ef4ce0502

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 292 · function

```
void UPCGSettings::ApplyDeprecation::__anon504ef4ce0402::__anon504ef4ce0502(UStruct* InStructClass, void* InContainer, auto Callback)
```

Лямбда AST · строки 292–312

```
291 Захват лямбды — [this]
293 Цикл — for (TFieldIterator<FStructProperty> It(InStructClass, EFieldIterationFlags::IncludeSuper); It; ++It)
295   Объявляет — const FStructProperty* Property = CastField<FStructProperty>(*It);
296   Если (!Property)
298     Переходит к следующей итерации — continue;
302   Если (Property->Struct == FPCGAttributePropertyInputSelector::StaticStruct())
304     Вызывает Property->ContainerPtrToValuePtr<FPCGAttributePropertyInputSelector>(InContainer)->ApplyDeprecation(DataVersion)
306   Иначе
309     Вызывает Callback(Property->Struct.Get(), Property->ContainerPtrToValuePtr<void>(InContainer), Callback)
```

<a id="sym-571379"></a>

## UPCGSettings::GetPinExtraIcon

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 323 · function

```
bool UPCGSettings::GetPinExtraIcon(const UPCGPin * InPin,FName & OutExtraIcon,FText & OutTooltip) const
```

Возвращает результат PCGPinPropertiesHelpers::GetDefaultPinExtraIcon с аргументами InPin, OutExtraIcon, OutTooltip. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 323–326

```
325 Возвращает PCGPinPropertiesHelpers::GetDefaultPinExtraIcon(InPin, OutExtraIcon, OutTooltip)
```

<a id="sym-571380"></a>

## UPCGSettings::PostEditUndo

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 328 · function

```
void UPCGSettings::PostEditUndo()
```

AST · строки 328–338

```
332 Вызывает InitializeCachedOverridableParams()
335 Записывает в OverriddenSettingsPropertyBag значение nullptr
337 Вызывает Super::PostEditUndo()
```

<a id="sym-571381"></a>

## UPCGSettings::BuildCachedPins

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 340 · function

```
FPCGAssetCachedPins UPCGSettings::BuildCachedPins() const
```

AST · строки 340–348

```
342 Объявляет — FPCGAssetCachedPins Pins;
343 Записывает в Pins.bHasCachedPins значение true
344 Записывает в Pins.InputPins значение InputPinProperties()
345 Записывает в Pins.OutputPins значение OutputPinProperties()
347 Возвращает Pins
```

<a id="sym-571382"></a>

## UPCGSettings::PreSave

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 350 · function

```
void UPCGSettings::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 350–356

```
352 Вызывает Super::PreSave(ObjectSaveContext)
355 Записывает в CachedPins значение IsAsset() ? BuildCachedPins() : FPCGAssetCachedPins()
```

<a id="sym-571383"></a>

## UPCGSettings::AddToCrc

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 359 · function

```
void UPCGSettings::AddToCrc(FArchiveCrc32 & Ar,bool bFullDataCrc) const
```

AST · строки 359–365

```
361 Вызывает Super::AddToCrc(Ar, bFullDataCrc)
364 Вызывает AddUIDToCrc(Ar)
```

<a id="sym-571384"></a>

## UPCGSettings::PostLoad

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 367 · function

```
void UPCGSettings::PostLoad()
```

AST · строки 367–397

```
369 Вызывает Super::PostLoad()
373 Ветка препроцессора — #if WITH_EDITOR
374   Вызывает InitializeCachedOverridableParams(/*bReset=*/true)
375   Ветка препроцессора — #else
376     Вызывает InitializeCachedOverridableParams(/*bReset=*/false)
380 Записывает в OverriddenSettingsPropertyBag значение nullptr
382 Ветка препроцессора — #if WITH_EDITOR
383   Если (ExecutionMode_DEPRECATED != EPCGSettingsExecutionMode::Enabled)
385     Записывает в bEnabled значение ExecutionMode_DEPRECATED != EPCGSettingsExecutionMode::Disabled
386     Записывает в bDebug значение ExecutionMode_DEPRECATED == EPCGSettingsExecutionMode::Debug
387     Записывает в ExecutionMode_DEPRECATED значение EPCGSettingsExecutionMode::Enabled
390   Если (FPCGModule::IsCPUOnlyExecution())
392     Записывает в bExecuteOnGPU значение false
396 Вызывает CacheCrc()
```

<a id="sym-571385"></a>

## UPCGSettings::PostInitProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 399 · function

```
void UPCGSettings::PostInitProperties()
```

AST · строки 399–421

```
401 Вызывает Super::PostInitProperties()
403 Ветка препроцессора — #if WITH_EDITOR
404   Вызывает InitializeCachedOverridableParams()
405   Вызывает OnSettingsChangedDelegate.AddUObject(this, &UPCGSettings::OnSettingsChanged)
409 Записывает в OverriddenSettingsPropertyBag значение nullptr
415 Если (PCGHelpers::IsNewObjectAndNotDefault(this, /*bCheckHierarchy=*/true))
417   Записывает в Seed значение GetTypeNameHash()
420 Вызывает CacheCrc()
```

<a id="sym-571386"></a>

## UPCGSettings::Serialize

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 423 · function

```
void UPCGSettings::Serialize(FArchive & Ar)
```

AST · строки 423–460

```
425 Вызывает LLM_SCOPE_BYTAG(PCG)
426 Вызывает Super::Serialize(Ar)
428 Вызывает Ar.UsingCustomVersion(FPCGCustomVersion::GUID)
429 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
430 Вызывает Ar.UsingCustomVersion(FFortniteReleaseBranchCustomObjectVersion::GUID)
431 Вызывает Ar.UsingCustomVersion(FUE5ReleaseStreamObjectVersion::GUID)
433 Ветка препроцессора — #if WITH_EDITOR
434   Если (Ar.IsLoading())
438     Записывает в DataVersion значение Ar.CustomVer(FPCGCustomVersion::GUID)
444 Объявляет — const FGuid UserDataGuid = GetUserCustomVersionGuid();
445 Объявляет — const bool bUsingCustomUserVersion = UserDataGuid != FGuid();
447 Если (bUsingCustomUserVersion)
449   Вызывает Ar.UsingCustomVersion(UserDataGuid)
451   Ветка препроцессора — #if WITH_EDITOR
452     Если (Ar.IsLoading())
456       Записывает в UserDataVersion значение Ar.CustomVer(UserDataGuid)
```

<a id="sym-571387"></a>

## UPCGSettings::PostSaveRoot

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 462 · function

```
void UPCGSettings::PostSaveRoot(FObjectPostSaveRootContext ObjectSaveContext)
```

AST · строки 462–471

```
464 Вызывает Super::PostSaveRoot(ObjectSaveContext)
466 Ветка препроцессора — #if WITH_EDITOR
469   Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Structural)
```

<a id="sym-571388"></a>

## UPCGSettings::GetJumpTargetForDoubleClick

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 474 · function

```
UObject * UPCGSettings::GetJumpTargetForDoubleClick() const
```

AST · строки 474–477

```
476 Возвращает const_cast<UObject*>(Cast<UObject>(this))
```

<a id="sym-571389"></a>

## UPCGSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 480 · function

```
TArray<FPCGPinProperties> UPCGSettings::InputPinProperties() const
```

AST · строки 480–487

```
482 Объявляет — TArray<FPCGPinProperties> PinProperties;
483 Объявляет — FPCGPinProperties& InputPinProperty = PinProperties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Any);
484 Вызывает InputPinProperty.SetRequiredPin()
486 Возвращает PinProperties
```

<a id="sym-571390"></a>

## UPCGSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 489 · function

```
TArray<FPCGPinProperties> UPCGSettings::OutputPinProperties() const
```

AST · строки 489–496

```
491 Объявляет — TArray<FPCGPinProperties> PinProperties;
493 Вызывает PinProperties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Spatial)
495 Возвращает PinProperties
```

<a id="sym-571391"></a>

## UPCGSettings::HasOverridableParam

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 498 · function

```
bool UPCGSettings::HasOverridableParam(FName InParamName) const
```

AST · строки 498–504

```
500 Возвращает CachedOverridableParams.FindByPredicate([InParamName](const FPCGSettingsOverridableParam& ParamToCheck) { return !ParamToCheck.PropertiesNames.IsEmpty() && ParamToCheck.PropertiesNames.Last() == InParamName; }) != nullptr
```

<a id="sym-571392"></a>

## UPCGSettings::HasOverridableParam::__anon504ef4ce0602

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 501 · function

```
UPCGSettings::HasOverridableParam::__anon504ef4ce0602(const FPCGSettingsOverridableParam& ParamToCheck)
```

Лямбда AST · строки 501–503

```
500 Захват лямбды — [InParamName]
502 Возвращает !ParamToCheck.PropertiesNames.IsEmpty() && ParamToCheck.PropertiesNames.Last() == InParamName
```

<a id="sym-571393"></a>

## UPCGSettings::CreateEmptyPropertyBagInstance

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 506 · function

```
FInstancedPropertyBag UPCGSettings::CreateEmptyPropertyBagInstance() const
```

AST · строки 506–520

```
508 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSettings::CreateEmptyPropertyBagInstance)
511 Если (!OverriddenSettingsPropertyBag)
513   Вызывает const_cast<UPCGSettings*>(this)->InitializeOverriddenSettingsPropertyBag()
516 Объявляет — FInstancedPropertyBag Instance;
517 Вызывает Instance.InitializeFromBagStruct(OverriddenSettingsPropertyBag)
519 Возвращает Instance
```

<a id="sym-571394"></a>

## UPCGSettings::AddExecutionDependencyPin

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 522 · function

```
void UPCGSettings::AddExecutionDependencyPin(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 522–533

```
524 Если (HasExecutionDependencyPin())
526   Объявляет — FPCGPinProperties& DepPin = OutPins.Emplace_GetRef(PCGPinConstants::DefaultExecutionDependencyLabel, EPCGDataType::Any, /*bInAllowMultipleConnections=*/true, /*bAllowMultipleData=*/true);
527   Ветка препроцессора — #if WITH_EDITOR
528     Записывает в DepPin.Tooltip значение PCGPinConstants::Tooltips::ExecutionDependencyTooltip
530   Записывает в DepPin.Usage значение EPCGPinUsage::DependencyOnly
531   Записывает в DepPin.PinStatus значение bExecutionDependencyRequired ? EPCGPinStatus::Required : EPCGPinStatus::Advanced
```

<a id="sym-571395"></a>

## UPCGSettings::FillOverridableParamsPins

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 535 · function

```
void UPCGSettings::FillOverridableParamsPins(TArray<FPCGPinProperties> & OutPins) const
```

AST · строки 535–636

```
537 Если (!HasOverridableParams())
539   Завершает вызов без значения
543 Объявляет — TMap<FName, FPCGDataTypeIdentifier> InputPinsLabelsAndTypes;
545 Перебор — for (const FPCGPinProperties& InputPinProperties : OutPins)
547   Вызывает InputPinsLabelsAndTypes.Emplace(InputPinProperties.Label, InputPinProperties.AllowedTypes)
551 Объявляет — FString GraphName;
552 Объявляет — FString NodeName;
554 Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
556   Записывает в NodeName значение ((Node->NodeTitle != NAME_None) ? Node->NodeTitle : Node->GetFName()).ToString()
558   Если (Node->GetGraph())
560     Записывает в GraphName значение Node->GetGraph()->GetName()
563 Иначе
565   Записывает в NodeName значение GetName()
570 Объявляет — const FPCGDataTypeIdentifier* PinType = InputPinsLabelsAndTypes.Find(PCGPinConstants::DefaultParamsLabel);
571 Если (PinType)
573   Если (*PinType != EPCGDataType::Param)
575     Объявляет — const FString ParamsName = PCGPinConstants::DefaultParamsLabel.ToString();
576     Вызывает UE_LOGF(LogPCG, Error, "[%ls-%ls] While adding pin '%ls', another pin '%ls' was found with invalid type (type must be Attribute Set). " "Rename or remove this pin to allow an override pin to be added automatically.", *GraphName, *NodeName, *ParamsName, *ParamsName)
581 Иначе
583   Объявляет — FPCGPinProperties& ParamPin = OutPins.Emplace_GetRef(PCGPinConstants::DefaultParamsLabel, EPCGDataType::Param, /*bInAllowMultipleConnections=*/ true, /*bAllowMultipleData=*/ true);
584   Записывает в ParamPin.AllowedTypes.CustomSubtype значение static_cast<int32>(EPCGMetadataTypes::Unknown)
585   Вызывает ParamPin.SetOverrideOrUserParamPin()
587   Ветка препроцессора — #if WITH_EDITOR
588     Записывает в ParamPin.Tooltip значение LOCTEXT("GlobalParamPinTooltipV2", "Attribute Set containing multiple parameters to override. Names must match perfectly.")
592 Вызывает InputPinsLabelsAndTypes.Emplace(PCGPinConstants::DefaultParamsLabel, EPCGDataType::Param)
594 Перебор — for (const FPCGSettingsOverridableParam& OverridableParam : OverridableParams())
596   Если (InputPinsLabelsAndTypes.Contains(OverridableParam.Label))
598     Если (PCGSettings::CVarWarnOverridePinsCollideWithInputPins.GetValueOnAnyThread())
600       Объявляет — const FString ParamsName = OverridableParam.Label.ToString();
601       Вызывает UE_LOGF(LogPCG, Warning, "[%ls-%ls] While automatically adding override pins, an existing pin was found with conflicting name '%ls'. " "Rename or remove this pin to allow the automatic override pin to be added. Automatic override pin '%ls' skipped.", *GraphName, *NodeName, *ParamsName, *ParamsName)
605     Переходит к следующей итерации — continue;
608   Вызывает InputPinsLabelsAndTypes.Emplace(OverridableParam.Label, EPCGDataType::Param)
610   Объявляет — FPCGPinProperties& ParamPin = OutPins.Emplace_GetRef(OverridableParam.Label, EPCGDataType::Param, /*bInAllowMultipleConnections=*/ false, /*bAllowMultipleData=*/ false);
611   Вызывает ParamPin.SetOverrideOrUserParamPin()
612   Ветка препроцессора — #if WITH_EDITOR
613     Записывает в ParamPin.AllowedTypes.CustomSubtype значение static_cast<int32>(OverridableParam.UnderlyingType)
615     Если (!OverridableParam.Properties.IsEmpty())
617       Объявляет — const FProperty* Property = OverridableParam.Properties.Last();
618       Вызывает check(Property)
619       Объявляет — static FName TooltipMetadata("Tooltip");
620       Объявляет — FString Tooltip;
621       Если (const FString* TooltipPtr = Property->FindMetaData(TooltipMetadata))
623         Записывает в Tooltip значение *TooltipPtr + TEXT("\n")
626       Объявляет — const FText ContainerInfo = OverridableParam.NumContainers > 0 ? LOCTEXT("ContainerTooltip", " This is an array.") : FText{};
628       Записывает в ParamPin.Tooltip значение FText::Format(LOCTEXT("OverridableParamPinTooltip", "{0}Attribute type is \"{1}\" and its exact name is \"{2}\".{3}"), FText::FromString(Tooltip), FText::FromString(Property->GetCPPType()), FText::FromString(OverridableParam.GetPropertyPath()), ContainerInfo)
```

<a id="sym-571396"></a>

## UPCGSettings::AllInputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 638 · function

```
TArray<FPCGPinProperties> UPCGSettings::AllInputPinProperties() const
```

AST · строки 638–644

```
640 Объявляет — TArray<FPCGPinProperties> InputPins = InputPinProperties();
641 Вызывает AddExecutionDependencyPin(InputPins)
642 Вызывает FillOverridableParamsPins(InputPins)
643 Возвращает InputPins
```

<a id="sym-571397"></a>

## UPCGSettings::GetTypeUnionOfIncidentEdges

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 646 · function

```
EPCGDataType UPCGSettings::GetTypeUnionOfIncidentEdges(const FName & PinLabel) const
```

AST с фрагментами · строки 646–651

```
648 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetTypeUnionIDOfIncidentEdges(PinLabel);
650 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571398"></a>

## UPCGSettings::GetTypeUnionIDOfIncidentEdges

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 653 · function

```
FPCGDataTypeIdentifier UPCGSettings::GetTypeUnionIDOfIncidentEdges(const FName & PinLabel) const
```

Возвращает результат GetTypeUnionIDOfAllIncidentEdges с аргументами {PinLabel}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–656

```
655 Возвращает GetTypeUnionIDOfAllIncidentEdges({PinLabel})
```

<a id="sym-571399"></a>

## UPCGSettings::GetTypeUnionIDOfAllIncidentEdges

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 658 · function

```
FPCGDataTypeIdentifier UPCGSettings::GetTypeUnionIDOfAllIncidentEdges(TConstArrayView<FName> PinLabels) const
```

AST · строки 658–681

```
660 Объявляет — TArray<FPCGDataTypeIdentifier, TInlineAllocator<32>> AllTypes;
661 Объявляет — PCGSettingsHelpers::FPinTypeScopeHelper PinTypeHelper;
663 Перебор — for (const FName PinLabel : PinLabels)
665   Объявляет — const UPCGNode* Node = Cast<UPCGNode>(GetOuter());
666   Объявляет — const UPCGPin* Pin = Node ? Node->GetInputPin(PinLabel) : nullptr;
667   Если (Pin && Pin->EdgeCount() > 0)
669     Перебор — for (const UPCGEdge* Edge : Pin->Edges)
671       Объявляет — const UPCGPin* OtherOutputPin = Edge ? Edge->GetOtherPin(Pin) : nullptr;
672       Если (OtherOutputPin)
674         Вызывает AllTypes.AddUnique(PinTypeHelper.GetCurrentPinTypeID(OtherOutputPin))
680 Возвращает FPCGModule::GetConstDataTypeRegistry().GetIdentifiersUnion(AllTypes)
```

<a id="sym-571400"></a>

## UPCGSettings::AllOutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 683 · function

```
TArray<FPCGPinProperties> UPCGSettings::AllOutputPinProperties() const
```

Возвращает результат OutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 683–686

```
685 Возвращает OutputPinProperties()
```

<a id="sym-571401"></a>

## UPCGSettings::DefaultInputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 688 · function

```
TArray<FPCGPinProperties> UPCGSettings::DefaultInputPinProperties() const
```

Возвращает результат InputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает InputPinProperties()
```

<a id="sym-571402"></a>

## UPCGSettings::DefaultOutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 693 · function

```
TArray<FPCGPinProperties> UPCGSettings::DefaultOutputPinProperties() const
```

Возвращает результат OutputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 693–696

```
695 Возвращает OutputPinProperties()
```

<a id="sym-571403"></a>

## UPCGSettings::OnOverrideSettingsDuplicated

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 698 · function

```
void UPCGSettings::OnOverrideSettingsDuplicated(bool bSkippedPostLoad)
```

Передаёт управление OnOverrideSettingsDuplicatedInternal с аргументами bSkippedPostLoad. Сам вызов записан как отдельная инструкция.

AST · строки 698–701

```
700 Вызывает OnOverrideSettingsDuplicatedInternal(bSkippedPostLoad)
```

<a id="sym-571404"></a>

## UPCGSettings::GetElement

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 703 · function

```
FPCGElementPtr UPCGSettings::GetElement() const
```

AST · строки 703–716

```
705 Если (!CachedElement)
707   Объявляет — PCG::TScopeLock ScopeLock(CacheLock);
709   Если (!CachedElement)
711     Записывает в CachedElement значение CreateElement()
715 Возвращает CachedElement
```

<a id="sym-571405"></a>

## UPCGSettings::CreateNode

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 718 · function

```
UPCGNode * UPCGSettings::CreateNode() const
```

AST · строки 718–721

```
720 Возвращает NewObject<UPCGNode>()
```

<a id="sym-571406"></a>

## UPCGSettings::GetSeed

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 723 · function

```
int UPCGSettings::GetSeed(const IPCGGraphExecutionSource * InExecutionSource) const
```

AST · строки 723–726

```
725 Возвращает !UseSeed() ? PCGValueConstants::DefaultSeed : (InExecutionSource ? PCGHelpers::ComputeSeed(Seed, InExecutionSource->GetExecutionState().GetSeed()) : Seed)
```

<a id="sym-571407"></a>

## UPCGSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 729 · function

```
void UPCGSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 729–758

```
731 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
733 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Interactive)
735   Завершает вызов без значения
738 Если (PropertyChangedEvent.Property && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGSettings, CachedOverridableParams)))
741   Вызывает InitializeCachedOverridableParams(/*bReset=*/true)
744 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
745 Если (PropertyName != GET_MEMBER_NAME_CHECKED(UPCGSettings, DeterminismSettings))
748   Объявляет — EPCGChangeType ChangeType = EPCGChangeType::Cosmetic | EPCGChangeType::Settings | EPCGChangeType::Structural | EPCGChangeType::GenerationGrid;
749   Если (PropertyName != NAME_None)
751     Записывает в ChangeType значение GetChangeTypeForProperty(PropertyChangedEvent)
754   Вызывает OnSettingsChangedDelegate.Broadcast(this, ChangeType)
757 Вызывает CacheCrc()
```

<a id="sym-571408"></a>

## UPCGSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 760 · function

```
EPCGChangeType UPCGSettings::GetChangeTypeForProperty(FPropertyChangedEvent & PropertyChangedEvent) const
```

AST · строки 760–763

```
762 Возвращает GetChangeTypeForProperty(PropertyChangedEvent.GetPropertyName())
```

<a id="sym-571409"></a>

## UPCGSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 765 · function

```
EPCGChangeType UPCGSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST с фрагментами · строки 765–786

```
767 Объявляет — EPCGChangeType ChangeType = EPCGChangeType::Settings;
769 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSettings, bExecuteOnGPU) || InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSettings, bExecutionDependencyRequired))
772   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
775 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ChangeType |= IsStructuralProperty(InPropertyName) ? EPCGChangeType::Structural : EPCGChangeType::None;
777 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Changes to GPU nodes can deeply affect the compiled compute graph so trigger recompiles on any non-trivial changes. if (ChangeType != EPCGChangeType::Cosmetic && ShouldExecuteOnGPU())
782 Обновляет ChangeType операцией |= с EPCGChangeType::Structural
785 Возвращает ChangeType
```

<a id="sym-571410"></a>

## UPCGSettings::DirtyCache

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 788 · function

```
void UPCGSettings::DirtyCache()
```

AST · строки 788–805

```
790 Если (GEditor)
792   Если (GEditor->PlayWorld)
794     Если (UPCGSubsystem* PCGPIESubsystem = UPCGSubsystem::GetInstance(GEditor->PlayWorld.Get()))
796       Вызывает PCGPIESubsystem->CleanFromCache(GetElement().Get(), this)
800   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World()))
802     Вызывает PCGSubsystem->CleanFromCache(GetElement().Get(), this)
```

<a id="sym-571411"></a>

## UPCGSettings::CanEditChange

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 807 · function

```
bool UPCGSettings::CanEditChange(const FEditPropertyChain & InPropertyChain) const
```

AST · строки 807–833

```
810 Объявляет — FProperty* Property = InPropertyChain.GetActiveNode() ? InPropertyChain.GetActiveNode()->GetValue() : nullptr;
812 Объявляет — FProperty* MemberProperty = InPropertyChain.GetActiveMemberNode() ? InPropertyChain.GetActiveMemberNode()->GetValue() : nullptr;
815 Если (!Property || !MemberProperty || !Super::CanEditChange(InPropertyChain))
817   Возвращает false
821 Объявляет — const bool bIsOverridable = MemberProperty->HasMetaData(PCGObjectMetadata::Overridable) || MemberProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPU) || MemberProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPUWithReadback);
825 Если (!bIsOverridable || Property->HasMetaData(PCGObjectMetadata::NotOverridable))
827   Возвращает true
832 Возвращает !IsPropertyOverriddenByPin(Property)
```

<a id="sym-571412"></a>

## UPCGSettings::CanEditChange

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 835 · function

```
bool UPCGSettings::CanEditChange(const FProperty * InProperty) const
```

AST · строки 835–846

```
837 Если (!Super::CanEditChange(InProperty))
838   Возвращает false
840 Если (InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGSettings, Seed))
842   Возвращает UseSeed()
845 Возвращает true
```

<a id="sym-571413"></a>

## UPCGSettings::PostPaste

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 848 · function

```
void UPCGSettings::PostPaste()
```

AST · строки 848–856

```
852 Вызывает InitializeCachedOverridableParams(/*bReset=*/true)
855 Записывает в OverriddenSettingsPropertyBag значение nullptr
```

<a id="sym-571414"></a>

## UPCGSettings::CanUseExecutionDependencyPinForCulling

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 858 · function

```
bool UPCGSettings::CanUseExecutionDependencyPinForCulling() const
```

Возвращает результат HasExecutionDependencyPin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 858–861

```
860 Возвращает HasExecutionDependencyPin()
```

<a id="sym-571415"></a>

## UPCGSettings::CanUserEditTitle

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 863 · function

```
bool UPCGSettings::CanUserEditTitle() const
```

AST · строки 863–866

```
865 Возвращает !ShouldDrawNodeCompact()
```

<a id="sym-571416"></a>

## UPCGSettings::ApplyDeprecationBeforeUpdatePins

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 868 · function

```
void UPCGSettings::ApplyDeprecationBeforeUpdatePins(UPCGNode * InOutNode,TArray<TObjectPtr<UPCGPin>> & InputPins,TArray<TObjectPtr<UPCGPin>> & OutputPins)
```

AST · строки 868–894

```
870 Вызывает check(InOutNode)
872 Если (DataVersion < FPCGCustomVersion::AddParamPinToOverridableNodes)
874   Вызывает PCGSettingsHelpers::DeprecationBreakOutParamsToNewPin(InOutNode, InputPins, OutputPins)
877 Если (DataVersion < FPCGCustomVersion::RenameDefaultParamsToOverride)
879   Вызывает InOutNode->RenameInputPin(PCGPinConstants::Private::OldDefaultParamsLabel, PCGPinConstants::DefaultParamsLabel)
884 Перебор — for (const FPCGSettingsOverridableParam& Param : CachedOverridableParams)
886   Если (const FPCGPropertyAliases* OldLabels = Param.MapOfAliases.Find(PCGSettings::DeprecationAliasIndex))
888     Перебор — for (const FName& OldLabel : OldLabels->Aliases)
890       Вызывает InOutNode->RenameInputPin(OldLabel, Param.Label)
```

<a id="sym-571417"></a>

## UPCGSettings::ApplyStructuralDeprecation

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 896 · function

```
void UPCGSettings::ApplyStructuralDeprecation(UPCGNode * InOutNode)
```

AST · строки 896–974

```
898 Если (!InOutNode)
900   Завершает вызов без значения
907 Если (DataVersion < FPCGCustomVersion::GetPCGComponentDataMustOverlapSourceComponentByDefault && !TagsAppliedOnOutput_DEPRECATED.IsEmpty())
909   Объявляет — UPCGGraph* PCGGraph = InOutNode->GetGraph();
910   Вызывает check(PCGGraph)
912   Объявляет — const FString TagsToAdd = FString::Join(TagsAppliedOnOutput_DEPRECATED, TEXT(","));
913   Объявляет — bool bAddedAddTagNodes = false;
915   Объявляет — const TArray<TObjectPtr<UPCGPin>> OutputPins = InOutNode->GetOutputPins();
917   Перебор — for (TObjectPtr<UPCGPin> OutputPin : OutputPins)
919     Вызывает check(OutputPin)
920     Объявляет — const int32 OutputEdgeCount = OutputPin->EdgeCount();
922     Если (OutputEdgeCount == 0)
924       Переходит к следующей итерации — continue;
928     Объявляет — UPCGAddTagSettings* AddTagSettings = nullptr;
929     Объявляет — UPCGNode* AddTagNode = PCGGraph->AddNodeOfType(AddTagSettings);
930     Вызывает check(AddTagNode && AddTagSettings)
932     Записывает в AddTagSettings->bEnabled значение InOutNode->GetSettings()->bEnabled
933     Записывает в AddTagSettings->TagsToAdd значение TagsToAdd
935     Объявляет — UPCGPin* AddTagInputPin = AddTagNode->GetInputPins()[0];
936     Объявляет — UPCGPin* AddTagOutputPin = AddTagNode->GetOutputPins()[0];
938     Объявляет — int32 SumSourceNodesPositionX = 0;
939     Объявляет — int32 SumSourceNodesPositionY = 0;
940     Цикл с условием — while (!OutputPin->Edges.IsEmpty())
942       Объявляет — UPCGPin* DownstreamPin = OutputPin->Edges[0]->OutputPin;
943       Вызывает check(DownstreamPin)
945       Объявляет — int32 NodePositionX, NodePositionY;
946       Вызывает DownstreamPin->Node->GetNodePosition(NodePositionX, NodePositionY)
947       Обновляет SumSourceNodesPositionX операцией += с NodePositionX
948       Обновляет SumSourceNodesPositionY операцией += с NodePositionY
950       Вызывает check(DownstreamPin->Node)
951       Вызывает OutputPin->BreakEdgeTo(DownstreamPin)
952       Вызывает AddTagOutputPin->AddEdgeTo(DownstreamPin)
956     Объявляет — int32 NodePositionX, NodePositionY;
957     Вызывает InOutNode->GetNodePosition(NodePositionX, NodePositionY)
958     Объявляет — const int32 SourceNodeLocalPositionMeanX = SumSourceNodesPositionX / OutputEdgeCount;
959     Объявляет — const int32 SourceNodeLocalPositionMeanY = SumSourceNodesPositionY / OutputEdgeCount;
961     Вызывает AddTagNode->SetNodePosition((NodePositionX + SourceNodeLocalPositionMeanX) / 2, (NodePositionY + SourceNodeLocalPositionMeanY) / 2)
962     Записывает в AddTagNode->NodeComment значение LOCTEXT("DeprecationAddTagNodeCreated", "Node added to replicate deprecated behavior of the Add Tags To Output functionality.").ToString()
963     Записывает в AddTagNode->bCommentBubbleVisible значение 1
965     Вызывает OutputPin->AddEdgeTo(AddTagInputPin)
966     Записывает в bAddedAddTagNodes значение true
969   Если (bAddedAddTagNodes)
971     Вызывает UE_LOGF(LogPCG, Log, "Tags applied to output detected. One or more 'Add Tags' node was created automatically to repliecate the previous behavior.")
```

<a id="sym-571418"></a>

## UPCGSettings::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 977 · function

```
bool UPCGSettings::IsPropertyOverriddenByPin(const FProperty * InProperty) const
```

AST · строки 977–1003

```
979 Если (!InProperty)
981   Возвращает false
984 Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
986   Объявляет — const FPCGSettingsOverridableParam* Param = OverridableParams().FindByPredicate([InProperty](const FPCGSettingsOverridableParam& ParamToCheck) { // In OverridableParam, the array of properties is the chain of properties from the Settings class to the wanted param. // Therefore the property we are editing would match the latest property of the array. return !ParamToCheck.Properties.IsEmpty() && ParamToCheck.Properties.Last() == InProperty; });
993   Если (Param)
995     Если (const UPCGPin* Pin = Node->GetInputPin(Param->Label))
997       Возвращает Pin->IsConnected()
1002 Возвращает false
```

<a id="sym-571419"></a>

## UPCGSettings::IsPropertyOverriddenByPin::__anon504ef4ce0702

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 987 · function

```
UPCGSettings::IsPropertyOverriddenByPin::__anon504ef4ce0702(const FPCGSettingsOverridableParam& ParamToCheck)
```

Лямбда AST · строки 987–991

```
986 Захват лямбды — [InProperty]
990 Возвращает !ParamToCheck.Properties.IsEmpty() && ParamToCheck.Properties.Last() == InProperty
```

<a id="sym-571420"></a>

## UPCGSettings::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1005 · function

```
bool UPCGSettings::IsPropertyOverriddenByPin(const FName PropertyName) const
```

AST · строки 1005–1008

```
1007 Возвращает IsPropertyOverriddenByPin(TArrayView<const FName>(&PropertyName, 1))
```

<a id="sym-571421"></a>

## UPCGSettings::IsPropertyOverriddenByPin

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1010 · function

```
bool UPCGSettings::IsPropertyOverriddenByPin(const TArrayView<const FName> & PropertyNameChain) const
```

AST · строки 1010–1033

```
1012 Если (PropertyNameChain.IsEmpty())
1014   Возвращает false
1017 Если (const UPCGNode* Node = Cast<UPCGNode>(GetOuter()))
1019   Объявляет — const FPCGSettingsOverridableParam* Param = OverridableParams().FindByPredicate([&PropertyNameChain](const FPCGSettingsOverridableParam& ParamToCheck) { return ParamToCheck.PropertiesNames == PropertyNameChain; });
1024   Если (Param)
1026     Если (const UPCGPin* Pin = Node->GetInputPin(Param->Label))
1028       Возвращает Pin->IsConnected()
1032 Возвращает false
```

<a id="sym-571422"></a>

## UPCGSettings::IsPropertyOverriddenByPin::__anon504ef4ce0802

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1020 · function

```
UPCGSettings::IsPropertyOverriddenByPin::__anon504ef4ce0802(const FPCGSettingsOverridableParam& ParamToCheck)
```

Лямбда AST · строки 1020–1022

```
1019 Захват лямбды — [&PropertyNameChain]
1021 Возвращает ParamToCheck.PropertiesNames == PropertyNameChain
```

<a id="sym-571423"></a>

## UPCGSettings::IsPinUsedByNodeExecution

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1035 · function

```
bool UPCGSettings::IsPinUsedByNodeExecution(const UPCGPin * InPin) const
```

AST · строки 1035–1054

```
1037 Ветка препроцессора — #if WITH_EDITOR
1038   Если (InPin && ShouldExecuteOnGPU())
1040     Объявляет — auto MatchesPinLabel = [PinLabel = InPin->Properties.Label](const FPCGSettingsOverridableParam& OverridableParam) { return OverridableParam.Label == PinLabel; };
1042     Объявляет — const FPCGSettingsOverridableParam* Param = OverridableParams().FindByPredicate(MatchesPinLabel);
1046     Если ((Param && !Param->bSupportsGPU) || InPin->Properties.Label == PCGPinConstants::DefaultParamsLabel)
1048       Возвращает false
1053 Возвращает true
```

<a id="sym-571424"></a>

## UPCGSettings::IsPinUsedByNodeExecution::__anon504ef4ce0902

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1040 · function

```
UPCGSettings::IsPinUsedByNodeExecution::__anon504ef4ce0902(const FPCGSettingsOverridableParam& OverridableParam)
```

Лямбда AST · строки 1040–1040

```
1040 Захват лямбды — [PinLabel = InPin->Properties.Label]
1040 Возвращает OverridableParam.Label == PinLabel
```

<a id="sym-571425"></a>

## UPCGSettings::DoesPinSupportPassThrough

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1056 · function

```
bool UPCGSettings::DoesPinSupportPassThrough(UPCGPin * InPin) const
```

AST · строки 1056–1059

```
1058 Возвращает InPin && !InPin->Properties.IsAdvancedPin()
```

<a id="sym-571426"></a>

## UPCGSettings::GetCurrentPinTypes

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1062 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EPCGDataType UPCGSettings::GetCurrentPinTypes(const UPCGPin * InPin) const
```

AST · строки 1062–1065

```
1064 Возвращает EPCGDataType::DeprecationSentinel
```

<a id="sym-571427"></a>

## UPCGSettings::GetCurrentPinTypesID

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1068 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FPCGDataTypeIdentifier UPCGSettings::GetCurrentPinTypesID(const UPCGPin * InPin) const
```

AST с фрагментами · строки 1068–1100

```
1075 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const EPCGDataType LegacyResult = GetCurrentPinTypes(InPin);
1077 Если (LegacyResult != EPCGDataType::DeprecationSentinel)
1079   Вызывает UE_LOGF(LogPCG, Warning, "Class '%ls' implements `GetCurrentPinTypes` and not `GetCurrentPinTypesID`. Needs to be updated.", *GetClass()->GetName())
1080   Возвращает LegacyResult
1082 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // @todo_pcg: investigate the nodes that still rely on this fallback (i.e. CustomHLSL kernels) and migrate them to IPCGDynamicPinsProvider. // IPCGDynamicPinsProvider implementers store explicit pin types in their containers, so use the declared type directly. // Other HasDynamicPins() nodes need their output type inferred from the first input pin's incident edges. if (HasDynamicPins() && InPin->IsOutputPin() && !GetClass()->ImplementsInterface(UPCGDynamicPinsProvider::StaticClass()))
1089 Объявляет — const UPCGNode* Node = Cast<const UPCGNode>(GetOuter());
1090 Объявляет — const UPCGPin* FirstPin = Node && !Node->GetInputPins().IsEmpty() ? Node->GetInputPins()[0] : nullptr;
1092 Если (FirstPin != nullptr && !FirstPin->Properties.IsAdvancedPin() && !FirstPin->Properties.IsDatalessPin())
1094   Объявляет — const FPCGDataTypeIdentifier InputTypeUnion = GetTypeUnionIDOfIncidentEdges(FirstPin->Properties.Label);
1095   Возвращает InputTypeUnion.IsValid() ? InputTypeUnion : InPin->Properties.AllowedTypes
1099 Возвращает InPin->Properties.AllowedTypes
```

<a id="sym-571428"></a>

## UPCGSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1103 · function

```
TArray<FPCGSettingsOverridableParam> UPCGSettings::GatherOverridableParams() const
```

AST · строки 1103–1138

```
1105 Объявляет — PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig Config;
1106 Записывает в Config.bExtractArrays значение true
1107 Записывает в Config.MaxContainersNum значение 1
1108 Записывает в Config.bUseSeed значение UseSeed()
1110 Записывает в Config.ShouldKeepPropertyFunc значение [](const FProperty* InProperty, int32 Depth) -> bool { check(InProperty); if (InProperty->HasMetaData(PCGObjectMetadata::Overridable) || InProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPU) || InProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPUWithReadback)) { // All properties explicitly marked "Overridable" are overridable return true; } else if (InProperty->HasMetaData(PCGObjectMetadata::NotOverridable)) { // All properties explicitly marked "Not Overridable" are not overridable return false; } else if (!InProperty->HasAnyPropertyFlags(CPF_Edit)) { // Then for recursive structs, make sure to not take properties that are not editable. return false; } else { // If we have none of that, we only allow overrides for nested properties. return Depth > 0; } }
1137 Возвращает PCGSettingsHelpers::GetAllOverridableParams(GetClass(), Config)
```

<a id="sym-571429"></a>

## UPCGSettings::GatherOverridableParams::__anon504ef4ce0a02

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1111 · function

```
bool UPCGSettings::GatherOverridableParams::__anon504ef4ce0a02(const FProperty* InProperty, int32 Depth)
```

Лямбда AST · строки 1111–1135

```
1110 Захват лямбды — []
1112 Вызывает check(InProperty)
1113 Если (InProperty->HasMetaData(PCGObjectMetadata::Overridable) || InProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPU) || InProperty->HasMetaData(PCGObjectMetadata::OverridableCPUAndGPUWithReadback))
1118   Возвращает true
1120 Иначе
1120   Если (InProperty->HasMetaData(PCGObjectMetadata::NotOverridable))
1123     Возвращает false
1125   Иначе
1125     Если (!InProperty->HasAnyPropertyFlags(CPF_Edit))
1128       Возвращает false
1130     Иначе
1133       Возвращает Depth > 0
```

<a id="sym-571430"></a>

## UPCGSettings::CreateKernels

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1140 · function

```
void UPCGSettings::CreateKernels(FPCGGPUCompilationContext & InOutContext,UObject * InObjectOuter,TArray<UPCGComputeKernel * > & OutKernels,TArray<FPCGKernelEdge> & OutEdges) const
```

AST · строки 1140–1143

```
1142 Вызывает CreateKernels(InOutContext, InObjectOuter, GetTypedOuter<UPCGNode>(), OutKernels, OutEdges)
```

<a id="sym-571431"></a>

## UPCGSettings::DisplayExecuteOnGPUSettingCondition

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1145 · function

```
bool UPCGSettings::DisplayExecuteOnGPUSettingCondition() const
```

AST · строки 1145–1153

```
1147 Если (FPCGModule::IsCPUOnlyExecution())
1149   Возвращает false
1152 Возвращает DisplayExecuteOnGPUSetting()
```

<a id="sym-571432"></a>

## UPCGSettings::IsGPUFriendly

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1155 · function

```
bool UPCGSettings::IsGPUFriendly(const FPCGPreConfiguredSettingsInfo * PreconfiguredInfo) const
```

AST · строки 1155–1158

```
1157 Возвращает DisplayExecuteOnGPUSetting() || GetType() == EPCGSettingsType::GPU
```

<a id="sym-571433"></a>

## UPCGSettings::ShouldExecuteOnGPU

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1161 · function

```
bool UPCGSettings::ShouldExecuteOnGPU() const
```

AST · строки 1161–1171

```
1163 Ветка препроцессора — #if WITH_EDITOR
1164   Если (FPCGModule::IsCPUOnlyExecution())
1166     Возвращает false
1170 Возвращает bExecuteOnGPU
```

<a id="sym-571434"></a>

## UPCGSettings::InitializeCachedOverridableParams

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1173 · function

```
void UPCGSettings::InitializeCachedOverridableParams(bool bReset)
```

AST · строки 1173–1334

```
1176 Если (HasAnyFlags(RF_ClassDefaultObject))
1178   Завершает вызов без значения
1181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSettings::InitializeCachedOverridableParams)
1183 Ветка препроцессора — #if WITH_EDITOR
1184   Если (CachedOverridableParams.IsEmpty() || bReset)
1190     Объявляет — TMap<FString, FName> PropertyPathToLabel;
1191     Объявляет — TSet<FName> PreUpdatedLabels;
1192     Если (!CachedOverridableParams.IsEmpty())
1194       Перебор — for (const FPCGSettingsOverridableParam& Param : CachedOverridableParams)
1196         Если (Param.PropertiesNames.IsEmpty())
1198           Переходит к следующей итерации — continue;
1201         Вызывает PropertyPathToLabel.Emplace(Param.GetPropertyPath(), Param.Label)
1202         Вызывает PreUpdatedLabels.Add(Param.Label)
1206     Записывает в CachedOverridableParams значение GatherOverridableParams()
1208     Если (!PropertyPathToLabel.IsEmpty())
1210       Перебор — for (FPCGSettingsOverridableParam& Param : CachedOverridableParams)
1212         Если (Param.PropertiesNames.IsEmpty())
1214           Переходит к следующей итерации — continue;
1217         Объявляет — const FString Path = Param.GetPropertyPath();
1218         Если (FName* OldLabel = PropertyPathToLabel.Find(Path))
1220           Если (*OldLabel != Param.Label)
1222             Вызывает Param.MapOfAliases.FindOrAdd(PCGSettings::DeprecationAliasIndex).Aliases.Emplace(*OldLabel)
1223             Переходит к следующей итерации — continue;
1227         Перебор — for (const FName Alias : Param.GenerateAllPossibleAliases())
1229           Если (PreUpdatedLabels.Contains(Alias))
1231             Вызывает Param.MapOfAliases.FindOrAdd(PCGSettings::DeprecationAliasIndex).Aliases.Emplace(Alias)
1232             Выходит из ближайшего цикла или switch — break;
1241 Записывает в bHasAnyOverridableHardReferences значение false
1243 Цикл — for (int32 i = 0; i < CachedOverridableParams.Num(); ++i)
1245   Объявляет — FPCGSettingsOverridableParam& Param = CachedOverridableParams[i];
1247   Если (Param.PropertiesNames.IsEmpty())
1249     Вызывает UE_LOGF(LogPCG, Error, "[InitializeCachedOverridableParams] %ls one param is missing its property names, we cannot use this one as overridable param", *GetName())
1250     Вызывает CachedOverridableParams.RemoveAt(i--)
1251     Переходит к следующей итерации — continue;
1255   Если (!Param.PropertyClass)
1257     Вызывает FixingOverridableParamPropertyClass(Param)
1259     Если (!Param.PropertyClass)
1261       Вызывает UE_LOGF(LogPCG, Error, "[InitializeCachedOverridableParams] %ls one param is missing its property class, we cannot use this one as overridable param", *GetName())
1262       Вызывает CachedOverridableParams.RemoveAt(i--)
1263       Переходит к следующей итерации — continue;
1267   Вызывает Param.Properties.Reset(Param.PropertiesNames.Num())
1270   Если (Param.NumContainers > 1)
1272     Вызывает CachedOverridableParams.RemoveAt(i--)
1273     Переходит к следующей итерации — continue;
1277   Объявляет — const FProperty* CurrentProperty = PCGPropertyHelpers::FindPropertyByName(Param.PropertyClass, Param.PropertiesNames[0]);
1278   Если (!CurrentProperty)
1280     Вызывает CachedOverridableParams.RemoveAt(i--)
1281     Переходит к следующей итерации — continue;
1284   Цикл — for (int32 j = 0; j < Param.PropertiesNames.Num(); ++j)
1287     Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentProperty))
1289       Вызывает Param.Properties.Add(CurrentProperty)
1290       Записывает в CurrentProperty значение ArrayProperty->Inner
1292     Иначе
1292       Если (const FSetProperty* SetProperty = CastField<FSetProperty>(CurrentProperty))
1294         Вызывает Param.Properties.Add(CurrentProperty)
1295         Записывает в CurrentProperty значение SetProperty->ElementProp
1299     Объявляет — const UStruct* UnderlyingStruct = nullptr;
1300     Если (const FStructProperty* StructProperty = CastField<FStructProperty>(CurrentProperty))
1302       Записывает в UnderlyingStruct значение StructProperty->Struct
1304     Иначе
1304       Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(CurrentProperty))
1306         Записывает в UnderlyingStruct значение ObjectProperty->PropertyClass
1309     Если (UnderlyingStruct && j < Param.PropertiesNames.Num() - 1)
1311       Вызывает Param.Properties.Add(CurrentProperty)
1312       Записывает в CurrentProperty значение PCGPropertyHelpers::FindPropertyByName(UnderlyingStruct, Param.PropertiesNames[j + 1])
1313       Вызывает check(CurrentProperty)
1315     Иначе
1315       Если (j == Param.PropertiesNames.Num() - 1)
1318         Вызывает Param.Properties.Add(CurrentProperty)
1320       Иначе
1323         Вызывает Param.Properties.Empty()
1324         Выходит из ближайшего цикла или switch — break;
1329   Если (Param.IsHardReferenceOverride())
1331     Записывает в bHasAnyOverridableHardReferences значение true
```

<a id="sym-571435"></a>

## UPCGSettings::InitializeOverriddenSettingsPropertyBag

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1336 · function

```
void UPCGSettings::InitializeOverriddenSettingsPropertyBag()
```

AST · строки 1336–1357

```
1338 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSettings::InitializeOverriddenSettingsPropertyBag)
1339 Вызывает check(IsInGameThread())
1341 Объявляет — const UClass* BaseClass = UPCGSettings::StaticClass();
1342 Объявляет — const UClass* SettingsClass = GetClass();
1344 Объявляет — TArray<FPropertyBagPropertyDesc> Descriptors;
1346 Цикл — for (TFieldIterator<FProperty> It(SettingsClass); It; ++It)
1350   Если (It->GetOwnerClass()->IsChildOf(BaseClass) && It->GetOwnerClass() != BaseClass)
1352     Вызывает Descriptors.Emplace(It->GetFName(), *It)
1356 Записывает в OverriddenSettingsPropertyBag значение UPropertyBag::GetOrCreateFromDescs(Descriptors)
```

<a id="sym-571436"></a>

## UPCGSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1359 · function

```
void UPCGSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

AST · строки 1359–1370

```
1361 Если (!GetClass() || Param.PropertiesNames.IsEmpty())
1363   Завершает вызов без значения
1366 Если (GetClass()->FindPropertyByName(Param.PropertiesNames[0]) != nullptr)
1368   Записывает в Param.PropertyClass значение GetClass()
```

<a id="sym-571437"></a>

## UPCGSettings::GetCachedCrc

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1373 · function

```
const FPCGCrc & UPCGSettings::GetCachedCrc() const
```

Границы Ctags · строки 1373–1377

```
1375 Объявляет — static FPCGCrc InvalidCrc;
1376 Возвращает InvalidCrc
```

<a id="sym-571438"></a>

## UPCGSettings::GetSettingsCrc

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1379 · function

```
FPCGCrc UPCGSettings::GetSettingsCrc() const
```

AST · строки 1379–1391

```
1381 Ветка препроцессора — #if WITH_EDITOR
1382   Если (!CachedCrc.IsValid())
1384     Вызывает const_cast<UPCGSettings*>(this)->CacheCrc()
1386   Возвращает CachedCrc
1387   Ветка препроцессора — #else
1389     Возвращает FPCGSettingsObjectCrc::PCGCrc(this)
```

<a id="sym-571439"></a>

## UPCGSettings::CacheCrc

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1393 · function

```
void UPCGSettings::CacheCrc()
```

AST · строки 1393–1398

```
1395 Ветка препроцессора — #if WITH_EDITOR
1396   Записывает в CachedCrc значение FPCGSettingsObjectCrc::PCGCrc(this)
```

<a id="sym-571440"></a>

## UPCGSettings::OnSettingsChanged

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1401 · function

```
void UPCGSettings::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

AST · строки 1401–1408

```
1403 Если (ensure(InSettings == this) && EnumHasAnyFlags(ChangeType, EPCGChangeType::Settings))
1406   Записывает в CachedCrc значение FPCGCrc()
```

<a id="sym-571441"></a>

## UPCGSettings::DefaultPointInputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1411 · function

```
TArray<FPCGPinProperties> UPCGSettings::DefaultPointInputPinProperties() const
```

AST · строки 1411–1417

```
1413 Объявляет — TArray<FPCGPinProperties> Properties;
1414 Объявляет — FPCGPinProperties& InputPinProperty = Properties.Emplace_GetRef(PCGPinConstants::DefaultInputLabel, EPCGDataType::Point);
1415 Вызывает InputPinProperty.SetRequiredPin()
1416 Возвращает Properties
```

<a id="sym-571442"></a>

## UPCGSettings::DefaultPointOutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1419 · function

```
TArray<FPCGPinProperties> UPCGSettings::DefaultPointOutputPinProperties() const
```

AST · строки 1419–1424

```
1421 Объявляет — TArray<FPCGPinProperties> Properties;
1422 Вызывает Properties.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Point)
1423 Возвращает Properties
```

<a id="sym-571443"></a>

## UPCGSettingsInstance::PostLoad

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1426 · function

```
void UPCGSettingsInstance::PostLoad()
```

AST · строки 1426–1433

```
1428 Вызывает Super::PostLoad()
1430 Ветка препроцессора — #if WITH_EDITOR
1431   Вызывает PostSettingsChanged()
```

<a id="sym-571444"></a>

## UPCGSettingsInstance::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1435 · function

```
void UPCGSettingsInstance::BeginDestroy()
```

AST · строки 1435–1445

```
1437 Ветка препроцессора — #if WITH_EDITOR
1438   Если (Settings)
1440     Вызывает Settings->OnSettingsChangedDelegate.RemoveAll(this)
1444 Вызывает Super::BeginDestroy()
```

<a id="sym-571445"></a>

## UPCGSettingsInstance::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1447 · function

```
void UPCGSettingsInstance::PostEditImport()
```

AST · строки 1447–1454

```
1449 Вызывает Super::PostEditImport()
1451 Ветка препроцессора — #if WITH_EDITOR
1452   Вызывает PostSettingsChanged()
```

<a id="sym-571446"></a>

## UPCGSettingsInstance::SetSettings

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1456 · function

```
void UPCGSettingsInstance::SetSettings(UPCGSettings * InSettings)
```

AST · строки 1456–1470

```
1458 Ветка препроцессора — #if WITH_EDITOR
1459   Если (Settings)
1461     Вызывает Settings->OnSettingsChangedDelegate.RemoveAll(this)
1465 Записывает в Settings значение InSettings
1467 Ветка препроцессора — #if WITH_EDITOR
1468   Вызывает PostSettingsChanged()
```

<a id="sym-571447"></a>

## UPCGSettingsInstance::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1473 · function

```
void UPCGSettingsInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 1473–1479

```
1475 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
1478 Вызывает OnSettingsChangedDelegate.Broadcast(Settings, EPCGChangeType::Settings)
```

<a id="sym-571448"></a>

## UPCGSettingsInstance::OnSettingsChanged

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1481 · function

```
void UPCGSettingsInstance::OnSettingsChanged(UPCGSettings * InSettings,EPCGChangeType ChangeType)
```

AST · строки 1481–1487

```
1483 Если (InSettings == Settings)
1485   Вызывает OnSettingsChangedDelegate.Broadcast(InSettings, ChangeType)
```

<a id="sym-571449"></a>

## UPCGSettingsInstance::PostSettingsChanged

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1489 · function

```
void UPCGSettingsInstance::PostSettingsChanged()
```

AST · строки 1489–1498

```
1491 Записывает в OriginalSettings значение Settings
1493 Если (Settings)
1495   Вызывает Settings->OnSettingsChangedDelegate.AddUObject(this, &UPCGSettingsInstance::OnSettingsChanged)
1496   Вызывает Settings->ConditionalPostLoad()
```

<a id="sym-571450"></a>

## UPCGTrivialSettings::UPCGTrivialSettings

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1501 · function

```
UPCGTrivialSettings::UPCGTrivialSettings()
```

AST · строки 1501–1506

```
1503 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1504   Записывает в bExposeToLibrary значение false
```

<a id="sym-571451"></a>

## UPCGTrivialSettings::CreateElement

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1508 · function

```
FPCGElementPtr UPCGTrivialSettings::CreateElement() const
```

AST · строки 1508–1511

```
1510 Возвращает MakeShared<FPCGTrivialElement>()
```

<a id="sym-571452"></a>

## FPCGTrivialElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/PCGSettings.cpp, строка 1513 · function

```
bool FPCGTrivialElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 1513–1518

```
1516 Записывает в Context->OutputData значение Context->InputData
1517 Возвращает true
```

<a id="sym-571453"></a>

## UPCGSettingsWithDynamicInputs::InputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 12 · function

```
TArray<FPCGPinProperties> UPCGSettingsWithDynamicInputs::InputPinProperties() const
```

AST · строки 12–17

```
14 Объявляет — TArray<FPCGPinProperties> ConcatenatedProperties(StaticInputPinProperties());
15 Вызывает ConcatenatedProperties.Append(DynamicInputPinProperties)
16 Возвращает ConcatenatedProperties
```

<a id="sym-571454"></a>

## UPCGSettingsWithDynamicInputs::OnUserAddDynamicInputPin

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 20 · function

```
void UPCGSettingsWithDynamicInputs::OnUserAddDynamicInputPin()
```

Передаёт управление AddDefaultDynamicInputPin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает AddDefaultDynamicInputPin()
```

<a id="sym-571455"></a>

## UPCGSettingsWithDynamicInputs::CanUserRemoveDynamicInputPin

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 25 · function

```
bool UPCGSettingsWithDynamicInputs::CanUserRemoveDynamicInputPin(int32 PinIndex)
```

AST · строки 25–29

```
27 Объявляет — const int32 Index = PinIndex - GetStaticInputPinNum();
28 Возвращает (Index >= 0 && Index < DynamicInputPinProperties.Num())
```

<a id="sym-571456"></a>

## UPCGSettingsWithDynamicInputs::OnUserRemoveDynamicInputPin

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 31 · function

```
void UPCGSettingsWithDynamicInputs::OnUserRemoveDynamicInputPin(UPCGNode * InOutNode,int32 PinIndex)
```

AST · строки 31–56

```
33 Объявляет — const int32 Index = PinIndex - GetStaticInputPinNum();
34 Вызывает check(InOutNode && Index >= 0 && Index < DynamicInputPinProperties.Num())
37 Объявляет — UPCGPin* RemovedPin = InOutNode->GetInputPin(DynamicInputPinProperties[Index].Label);
38 Вызывает check(RemovedPin)
39 Объявляет — const bool bEdgeRemoved = RemovedPin->BreakAllEdges();
42 Вызывает InOutNode->RenameInputPin(RemovedPin->Properties.Label, NAME_Error, /*bBroadcastUpdate=*/false)
45 Цикл — for (int I = Index + 1; I < DynamicInputPinProperties.Num(); ++I)
47   Объявляет — const FName NewLabel = FName(GetDynamicInputPinsBaseLabel().ToString() + FString::FromInt(I + 1));
48   Вызывает InOutNode->RenameInputPin(DynamicInputPinProperties[I].Label, NewLabel, /*bBroadcastUpdate=*/false)
49   Записывает в DynamicInputPinProperties[I].Label значение NewLabel
52 Вызывает DynamicInputPinProperties.RemoveAt(Index)
54 Объявляет — const EPCGChangeType ChangeType = EPCGChangeType::Node | EPCGChangeType::Settings | (bEdgeRemoved ? EPCGChangeType::Edge : EPCGChangeType::None);
55 Вызывает OnSettingsChangedDelegate.Broadcast(this, ChangeType)
```

<a id="sym-571457"></a>

## UPCGSettingsWithDynamicInputs::GetStaticInputPinNum

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 58 · function

```
int32 UPCGSettingsWithDynamicInputs::GetStaticInputPinNum() const
```

AST · строки 58–61

```
60 Возвращает StaticInputPinProperties().Num()
```

<a id="sym-571458"></a>

## UPCGSettingsWithDynamicInputs::AddDynamicInputPin

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 63 · function

```
void UPCGSettingsWithDynamicInputs::AddDynamicInputPin(FPCGPinProperties && CustomProperties)
```

AST · строки 63–70

```
65 Если (CustomPropertiesAreValid(CustomProperties))
67   Вызывает DynamicInputPinProperties.Emplace(std::forward<FPCGPinProperties>(CustomProperties))
68   Вызывает OnSettingsChangedDelegate.Broadcast(this, EPCGChangeType::Node | EPCGChangeType::Settings)
```

<a id="sym-571459"></a>

## UPCGSettingsWithDynamicInputs::GetNodeDefinedPinLabels

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 73 · function

```
TArray<FName> UPCGSettingsWithDynamicInputs::GetNodeDefinedPinLabels() const
```

AST · строки 73–82

```
75 Объявляет — const TArray<FPCGPinProperties> PinProperties = InputPinProperties();
77 Объявляет — TArray<FName> Labels;
78 Вызывает Labels.Reserve(PinProperties.Num())
79 Вызывает Algo::Transform(PinProperties, Labels, [](const FPCGPinProperties& Properties) { return Properties.Label; })
81 Возвращает Labels
```

<a id="sym-571460"></a>

## UPCGSettingsWithDynamicInputs::GetNodeDefinedPinLabels::__anon26be36b20102

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 79 · function

```
UPCGSettingsWithDynamicInputs::GetNodeDefinedPinLabels::__anon26be36b20102(const FPCGPinProperties& Properties)
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — []
79 Возвращает Properties.Label
```

<a id="sym-571461"></a>

## UPCGSettingsWithDynamicInputs::StaticInputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSettingsWithDynamicInputs.cpp, строка 84 · function

```
TArray<FPCGPinProperties> UPCGSettingsWithDynamicInputs::StaticInputPinProperties() const
```

Возвращает результат Super::InputPinProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает Super::InputPinProperties()
```

<a id="sym-571462"></a>

## PCGSubgraphSettings::RemoveAdvancedAndInvisibleOnConnectedPins

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 28 · function

```
void PCGSubgraphSettings::RemoveAdvancedAndInvisibleOnConnectedPins(const UPCGGraph * Subgraph,TArray<FPCGPinProperties> & InOutPinProperties,const bool bIsInput)
```

AST · строки 28–46

```
30 Объявляет — const UPCGNode* SubgraphNode = bIsInput ? Subgraph->GetInputNode() : Subgraph->GetOutputNode();
31 Вызывает check(SubgraphNode)
33 Перебор — for (FPCGPinProperties& PinProperties : InOutPinProperties)
35   Объявляет — const UPCGPin* Pin = bIsInput ? SubgraphNode->GetOutputPin(PinProperties.Label) : SubgraphNode->GetInputPin(PinProperties.Label);
36   Если (ensure(Pin))
38     Записывает в PinProperties.bInvisiblePin значение false
40     Если (Pin->IsConnected() && PinProperties.IsAdvancedPin())
42       Вызывает PinProperties.SetNormalPin()
```

<a id="sym-571463"></a>

## UPCGBaseSubgraphSettings::SetupCallbacks

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 50 · function

```
void UPCGBaseSubgraphSettings::SetupCallbacks()
```

AST · строки 50–63

```
52 Если (FPCGContext::IsInitializingSettings())
54   Завершает вызов без значения
57 Объявляет — UPCGGraphInterface* Subgraph = GetSubgraphInterface();
59 Если (Subgraph && !Subgraph->OnGraphChangedDelegate.IsBoundToObject(this))
61   Вызывает Subgraph->OnGraphChangedDelegate.AddUObject(this, &UPCGBaseSubgraphSettings::OnSubgraphChanged)
```

<a id="sym-571464"></a>

## UPCGBaseSubgraphSettings::TeardownCallbacks

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 65 · function

```
void UPCGBaseSubgraphSettings::TeardownCallbacks()
```

AST · строки 65–76

```
67 Если (FPCGContext::IsInitializingSettings())
69   Завершает вызов без значения
72 Если (UPCGGraphInterface* Subgraph = GetSubgraphInterface())
74   Вызывает Subgraph->OnGraphChangedDelegate.RemoveAll(this)
```

<a id="sym-571465"></a>

## UPCGBaseSubgraphSettings::GetSubgraph

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 79 · function

```
UPCGGraph * UPCGBaseSubgraphSettings::GetSubgraph() const
```

AST · строки 79–83

```
81 Объявляет — UPCGGraphInterface* SubgraphInterface = GetSubgraphInterface();
82 Возвращает SubgraphInterface ? SubgraphInterface->GetGraph() : nullptr
```

<a id="sym-571466"></a>

## UPCGBaseSubgraphSettings::PostInitProperties

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 85 · function

```
void UPCGBaseSubgraphSettings::PostInitProperties()
```

AST · строки 85–92

```
87 Вызывает Super::PostInitProperties()
89 Ветка препроцессора — #if WITH_EDITOR
90   Вызывает SetupCallbacks()
```

<a id="sym-571467"></a>

## UPCGBaseSubgraphSettings::PostLoad

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 94 · function

```
void UPCGBaseSubgraphSettings::PostLoad()
```

AST · строки 94–101

```
96 Вызывает Super::PostLoad()
98 Ветка препроцессора — #if WITH_EDITOR
99   Вызывает SetupCallbacks()
```

<a id="sym-571468"></a>

## UPCGBaseSubgraphSettings::PostDuplicate

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 103 · function

```
void UPCGBaseSubgraphSettings::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 103–110

```
105 Вызывает Super::PostDuplicate(bDuplicateForPIE)
107 Ветка препроцессора — #if WITH_EDITOR
108   Вызывает SetupCallbacks()
```

<a id="sym-571469"></a>

## UPCGBaseSubgraphSettings::PostEditImport

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 112 · function

```
void UPCGBaseSubgraphSettings::PostEditImport()
```

AST · строки 112–119

```
114 Вызывает Super::PostEditImport()
116 Ветка препроцессора — #if WITH_EDITOR
117   Вызывает SetupCallbacks()
```

<a id="sym-571470"></a>

## UPCGBaseSubgraphSettings::SetSubgraph

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 121 · function

```
void UPCGBaseSubgraphSettings::SetSubgraph(UPCGGraphInterface * InGraph)
```

Передаёт управление SetSubgraphInternal с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает SetSubgraphInternal(InGraph)
```

<a id="sym-571471"></a>

## UPCGBaseSubgraphSettings::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 126 · function

```
void UPCGBaseSubgraphSettings::BeginDestroy()
```

AST · строки 126–133

```
128 Ветка препроцессора — #if WITH_EDITOR
129   Вызывает TeardownCallbacks()
132 Вызывает Super::BeginDestroy()
```

<a id="sym-571472"></a>

## UPCGBaseSubgraphSettings::PreEditUndo

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 136 · function

```
void UPCGBaseSubgraphSettings::PreEditUndo()
```

AST · строки 136–141

```
138 Вызывает Super::PreEditUndo()
140 Вызывает TeardownCallbacks()
```

<a id="sym-571473"></a>

## UPCGBaseSubgraphSettings::PostEditUndo

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 143 · function

```
void UPCGBaseSubgraphSettings::PostEditUndo()
```

AST · строки 143–148

```
145 Вызывает Super::PostEditUndo()
147 Вызывает SetupCallbacks()
```

<a id="sym-571474"></a>

## UPCGBaseSubgraphSettings::PreEditChange

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 150 · function

```
void UPCGBaseSubgraphSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 150–158

```
152 Если (PropertyAboutToChange && !!(GetChangeTypeForProperty(PropertyAboutToChange->GetFName()) & EPCGChangeType::Structural))
154   Вызывает TeardownCallbacks()
157 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-571475"></a>

## UPCGBaseSubgraphSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 160 · function

```
void UPCGBaseSubgraphSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 160–168

```
162 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
164 Если (PropertyChangedEvent.Property && !!(GetChangeTypeForProperty(PropertyChangedEvent.Property->GetFName()) & EPCGChangeType::Structural))
166   Вызывает SetupCallbacks()
```

<a id="sym-571476"></a>

## UPCGBaseSubgraphSettings::GetStaticTrackedKeys

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 170 · function

```
void UPCGBaseSubgraphSettings::GetStaticTrackedKeys(FPCGSelectionKeyToSettingsMap & OutKeysToSettings,TArray<TObjectPtr<const UPCGGraph>> & VisitedGraphs) const
```

AST · строки 170–176

```
172 Если (UPCGGraph* Subgraph = GetSubgraph())
174   Вызывает Subgraph->GetTrackedSelectionKeysToSettings(OutKeysToSettings, VisitedGraphs)
```

<a id="sym-571477"></a>

## UPCGBaseSubgraphSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 178 · function

```
EPCGChangeType UPCGBaseSubgraphSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 178–188

```
180 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName) | EPCGChangeType::Cosmetic;
182 Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSettingsInterface, bEnabled))
184   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
187 Возвращает ChangeType
```

<a id="sym-571478"></a>

## UPCGBaseSubgraphSettings::OnSubgraphChanged

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 190 · function

```
void UPCGBaseSubgraphSettings::OnSubgraphChanged(UPCGGraphInterface * InGraph,EPCGChangeType ChangeType)
```

AST · строки 190–205

```
192 Если (InGraph == GetSubgraphInterface())
195   Если (ChangeType != EPCGChangeType::Cosmetic)
197     Обновляет ChangeType операцией |= с EPCGChangeType::Settings
201   Вызывает InitializeCachedOverridableParams(/*bReset=*/true)
203   Вызывает OnSettingsChangedDelegate.Broadcast(this, ChangeType)
```

<a id="sym-571479"></a>

## UPCGBaseSubgraphSettings::InputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 208 · function

```
TArray<FPCGPinProperties> UPCGBaseSubgraphSettings::InputPinProperties() const
```

AST · строки 208–230

```
210 Объявляет — TArray<FPCGPinProperties> InputPins;
211 Если (UPCGGraph* Subgraph = GetSubgraph())
213   Записывает в InputPins значение Subgraph->GetInputNode()->InputPinProperties()
214   Вызывает PCGSubgraphSettings::RemoveAdvancedAndInvisibleOnConnectedPins(Subgraph, InputPins, /*bIsInput=*/true)
216 Иначе
218   Записывает в InputPins значение Super::InputPinProperties()
220   Перебор — for (FPCGPinProperties& PinProperties : InputPins)
222     Если (PinProperties.IsRequiredPin())
224       Вызывает PinProperties.SetNormalPin()
229 Возвращает InputPins
```

<a id="sym-571480"></a>

## UPCGBaseSubgraphSettings::OutputPinProperties

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 232 · function

```
TArray<FPCGPinProperties> UPCGBaseSubgraphSettings::OutputPinProperties() const
```

AST · строки 232–247

```
234 Если (UPCGGraph* Subgraph = GetSubgraph())
236   Объявляет — TArray<FPCGPinProperties> OutputPins = Subgraph->GetOutputNode()->OutputPinProperties();
237   Вызывает PCGSubgraphSettings::RemoveAdvancedAndInvisibleOnConnectedPins(Subgraph, OutputPins, /*bIsInput=*/false)
238   Возвращает OutputPins
240 Иначе
243   Объявляет — TArray<FPCGPinProperties> OutputPins;
244   Вызывает OutputPins.Emplace(PCGPinConstants::DefaultOutputLabel, EPCGDataType::Any)
245   Возвращает OutputPins
```

<a id="sym-571481"></a>

## UPCGBaseSubgraphSettings::FixingOverridableParamPropertyClass

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 249 · function

```
void UPCGBaseSubgraphSettings::FixingOverridableParamPropertyClass(FPCGSettingsOverridableParam & Param) const
```

AST · строки 249–271

```
251 Объявляет — bool bFound = false;
252 Объявляет — const UPCGGraph* PCGGraph = GetSubgraph();
254 Если (PCGGraph && !Param.PropertiesNames.IsEmpty())
256   Если (const FInstancedPropertyBag* UserParameterStruct = PCGGraph->GetUserParametersStruct())
258     Объявляет — const UScriptStruct* ScriptStruct = UserParameterStruct->GetPropertyBagStruct();
259     Если (ScriptStruct && ScriptStruct->FindPropertyByName(Param.PropertiesNames[0]))
261       Записывает в Param.PropertyClass значение ScriptStruct
262       Записывает в bFound значение true
267 Если (!bFound)
269   Вызывает Super::FixingOverridableParamPropertyClass(Param)
```

<a id="sym-571482"></a>

## UPCGBaseSubgraphSettings::GatherOverridableParams

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 274 · function

```
TArray<FPCGSettingsOverridableParam> UPCGBaseSubgraphSettings::GatherOverridableParams() const
```

AST · строки 274–330

```
276 Объявляет — TArray<FPCGSettingsOverridableParam> OverridableParams = Super::GatherOverridableParams();
278 Объявляет — const UPCGGraph* PCGGraph = GetSubgraph();
279 Если (PCGGraph)
281   Если (const FInstancedPropertyBag* UserParameterStruct = PCGGraph->GetUserParametersStruct())
283     Если (const UPropertyBag* ScriptStruct = UserParameterStruct->GetPropertyBagStruct())
285       Объявляет — PCGSettingsHelpers::FPCGGetAllOverridableParamsConfig Config;
286       Записывает в Config.bExcludeSuperProperties значение true
287       Записывает в Config.ShouldKeepPropertyFunc значение [](const FProperty* InProperty, int32) { return InProperty && !InProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance); }
288       Записывает в Config.bExtractArrays значение true
289       Записывает в Config.MaxContainersNum значение 1
291       Объявляет — TArray<FPCGSettingsOverridableParam> ParamsFromGraph = PCGSettingsHelpers::GetAllOverridableParams(ScriptStruct, Config);
294       Если (UHierarchyRoot* HierarchyRoot = Cast<UHierarchyRoot>(PCGGraph->GetUserParameterHierarchyRoot()); HierarchyRoot && !ParamsFromGraph.IsEmpty())
296         Объявляет — TArray<FHierarchyElementIdentity> PropsIds;
297         Вызывает PropsIds.Reserve(ParamsFromGraph.Num())
299         Перебор — for(const FPCGSettingsOverridableParam& Param : ParamsFromGraph)
301           Объявляет — const FPropertyBagPropertyDesc* PropDesc = ScriptStruct->FindPropertyDescByProperty(Param.Properties.Last());
302           Вызывает PropsIds.Add(PropDesc ? FHierarchyElementIdentity({ PropDesc->ID }, {}) : FHierarchyElementIdentity())
306         Объявляет — TArray<UHierarchyItem*> AllItems;
307         Вызывает HierarchyRoot->GetChildrenOfType<UHierarchyItem>(AllItems, /*bRecursive=*/true)
309         Перебор — for (UHierarchyItem* Item : AllItems)
311           Вызывает check(Item)
312           Объявляет — FHierarchyElementIdentity ItemIdentity = Item->GetPersistentIdentity();
313           Объявляет — const int32 PropIndex = PropsIds.IndexOfByKey(ItemIdentity);
314           Если (PropIndex != INDEX_NONE)
316             Вызывает OverridableParams.Add(MoveTemp(ParamsFromGraph[PropIndex]))
317             Вызывает ParamsFromGraph.RemoveAtSwap(PropIndex)
318             Вызывает PropsIds.RemoveAtSwap(PropIndex)
324       Вызывает OverridableParams.Append(ParamsFromGraph)
329 Возвращает OverridableParams
```

<a id="sym-571483"></a>

## UPCGBaseSubgraphSettings::GatherOverridableParams::__anonecdd1db90102

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 287 · function

```
UPCGBaseSubgraphSettings::GatherOverridableParams::__anonecdd1db90102(const FProperty* InProperty, int32)
```

Лямбда AST · строки 287–287

```
287 Захват лямбды — []
287 Возвращает InProperty && !InProperty->HasAnyPropertyFlags(CPF_DisableEditOnInstance)
```

<a id="sym-571484"></a>

## UPCGSubgraphSettings::UPCGSubgraphSettings

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 333 · function

```
UPCGSubgraphSettings::UPCGSubgraphSettings(const FObjectInitializer & InObjectInitializer)
```

AST · строки 333–337

```
334 Инициализирует — : Super(InObjectInitializer)
336 Записывает в SubgraphInstance значение InObjectInitializer.CreateDefaultSubobject<UPCGGraphInstance>(this, TEXT("PCGSubgraphInstance"))
```

<a id="sym-571485"></a>

## UPCGSubgraphSettings::CreateNode

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 339 · function

```
UPCGNode * UPCGSubgraphSettings::CreateNode() const
```

AST · строки 339–342

```
341 Возвращает NewObject<UPCGSubgraphNode>()
```

<a id="sym-571486"></a>

## UPCGSubgraphSettings::GetAdditionalTitleInformation

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 344 · function

```
FString UPCGSubgraphSettings::GetAdditionalTitleInformation() const
```

AST · строки 344–368

```
346 Ветка препроцессора — #if WITH_EDITOR
347   Если (IsPropertyOverriddenByPin(GET_MEMBER_NAME_CHECKED(UPCGSubgraphSettings, SubgraphOverride)))
350     Возвращает FString()
353   Объявляет — TOptional<FText> OverrideTitle = SubgraphInstance->GetTitleOverride();
354   Если (OverrideTitle.IsSet())
356     Возвращает OverrideTitle.GetValue().ToString()
360 Если (UPCGGraph* TargetSubgraph = GetSubgraph())
362   Возвращает TargetSubgraph->GetDisplayName().ToString()
364 Иначе
366   Возвращает LOCTEXT("NodeTitleExtendedInvalidSubgraph", "Missing Subgraph").ToString()
```

<a id="sym-571487"></a>

## UPCGSubgraphSettings::SetSubgraphInternal

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 370 · function

```
void UPCGSubgraphSettings::SetSubgraphInternal(UPCGGraphInterface * InGraph)
```

Передаёт управление SubgraphInstance->SetGraph с аргументами InGraph. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает SubgraphInstance->SetGraph(InGraph)
```

<a id="sym-571488"></a>

## UPCGSubgraphSettings::SubgraphAssetFilter

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 375 · function

```
bool UPCGSubgraphSettings::SubgraphAssetFilter(const FAssetData & AssetData) const
```

AST · строки 375–424

```
377 Ветка препроцессора — #if WITH_EDITOR
379   Объявляет — UPCGGraph* Graph = GetOuter() ? Cast<UPCGGraph>(GetOuter()->GetOuter()) : nullptr;
381   Если (!Graph || !Graph->GraphCustomization.FiltersSubgraphs())
383     Возвращает false
386   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
388   Объявляет — auto AssetTest = [Graph, &AssetRegistryModule](const FAssetData& AssetData) -> bool { FSoftObjectPath PathToTest; if (AssetData.IsInstanceOf<UPCGGraphInstance>()) { PathToTest = FSoftObjectPath(AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph))); } else { PathToTest = AssetData.GetSoftObjectPath(); } // Check if this is accepted by the filter, or recurse a level otherwise if (Graph->GraphCustomization.FilterSubgraph(PathToTest)) { // Get parent path and recurse FAssetData CurrentAsset = AssetData; if (AssetData.IsInstanceOf<UPCGGraphInstance>()) { CurrentAsset = AssetRegistryModule.Get().GetAssetByObjectPath(PathToTest); } // Refused by the filter return true; } else { // Accepted by the filter return false; } };
420   Возвращает AssetTest(AssetData)
421   Ветка препроцессора — #else
422     Возвращает false
```

<a id="sym-571489"></a>

## UPCGSubgraphSettings::SubgraphAssetFilter::__anonecdd1db90202

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 389 · function

```
bool UPCGSubgraphSettings::SubgraphAssetFilter::__anonecdd1db90202(const FAssetData& AssetData)
```

Лямбда AST · строки 389–418

```
388 Захват лямбды — [Graph, &AssetRegistryModule]
390 Объявляет — FSoftObjectPath PathToTest;
391 Если (AssetData.IsInstanceOf<UPCGGraphInstance>())
393   Записывает в PathToTest значение FSoftObjectPath(AssetData.GetTagValueRef<FString>(GET_MEMBER_NAME_CHECKED(UPCGGraphInstance, Graph)))
395 Иначе
397   Записывает в PathToTest значение AssetData.GetSoftObjectPath()
401 Если (Graph->GraphCustomization.FilterSubgraph(PathToTest))
404   Объявляет — FAssetData CurrentAsset = AssetData;
405   Если (AssetData.IsInstanceOf<UPCGGraphInstance>())
407     Записывает в CurrentAsset значение AssetRegistryModule.Get().GetAssetByObjectPath(PathToTest)
411   Возвращает true
413 Иначе
416   Возвращает false
```

<a id="sym-571490"></a>

## UPCGSubgraphSettings::PostLoad

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 426 · function

```
void UPCGSubgraphSettings::PostLoad()
```

AST · строки 426–437

```
428 Ветка препроцессора — #if WITH_EDITOR
429   Если (Subgraph_DEPRECATED)
431     Вызывает SubgraphInstance->SetGraph(Subgraph_DEPRECATED)
432     Записывает в Subgraph_DEPRECATED значение nullptr
436 Вызывает Super::PostLoad()
```

<a id="sym-571491"></a>

## UPCGSubgraphSettings::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 440 · function

```
void UPCGSubgraphSettings::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 440–449

```
442 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPCGSubgraphSettings, SubgraphInstance))
445   Вызывает InitializeCachedOverridableParams(/*bReset=*/true)
448 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-571492"></a>

## UPCGSubgraphSettings::GetNodeTitleColor

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 451 · function

```
FLinearColor UPCGSubgraphSettings::GetNodeTitleColor() const
```

AST · строки 451–463

```
453 Если (!IsSubgraphOverridden())
455   Объявляет — TOptional<FLinearColor> OverrideColor = SubgraphInstance->GetColorOverride();
456   Если (OverrideColor.IsSet())
458     Возвращает OverrideColor.GetValue()
462 Возвращает Super::GetNodeTitleColor()
```

<a id="sym-571493"></a>

## UPCGSubgraphSettings::GetJumpTargetForDoubleClick

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 467 · function

```
UObject * UPCGSubgraphSettings::GetJumpTargetForDoubleClick() const
```

AST · строки 467–472

```
471 Возвращает Cast<UObject>(GetSubgraph())
```

<a id="sym-571494"></a>

## UPCGSubgraphSettings::GetChangeTypeForProperty

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 474 · function

```
EPCGChangeType UPCGSubgraphSettings::GetChangeTypeForProperty(const FName & InPropertyName) const
```

AST · строки 474–485

```
476 Объявляет — EPCGChangeType ChangeType = Super::GetChangeTypeForProperty(InPropertyName);
479 Если ((InPropertyName == NAME_None) || (InPropertyName == GET_MEMBER_NAME_CHECKED(UPCGSubgraphSettings, SubgraphInstance)))
481   Обновляет ChangeType операцией |= с EPCGChangeType::Structural
484 Возвращает ChangeType
```

<a id="sym-571495"></a>

## UPCGSubgraphSettings::CreateElement

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 488 · function

```
FPCGElementPtr UPCGSubgraphSettings::CreateElement() const
```

AST · строки 488–491

```
490 Возвращает MakeShared<FPCGSubgraphElement>()
```

<a id="sym-571496"></a>

## UPCGSubgraphSettings::GetSubgraphInterface

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 493 · function

```
UPCGGraphInterface * UPCGSubgraphSettings::GetSubgraphInterface() const
```

AST · строки 493–498

```
497 Возвращает SubgraphOverride ? SubgraphOverride.Get() : SubgraphInstance.Get()
```

<a id="sym-571497"></a>

## UPCGSubgraphSettings::IsDynamicGraph

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 500 · function

```
bool UPCGSubgraphSettings::IsDynamicGraph() const
```

Возвращает результат IsSubgraphOverridden без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает IsSubgraphOverridden()
```

<a id="sym-571498"></a>

## UPCGSubgraphSettings::IsSubgraphOverridden

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 505 · function

```
bool UPCGSubgraphSettings::IsSubgraphOverridden() const
```

AST · строки 505–536

```
507 Объявляет — UPCGNode* Node = Cast<UPCGNode>(GetOuter());
509 Если (!Node && OriginalSettings)
511   Записывает в Node значение Cast<UPCGNode>(OriginalSettings->GetOuter())
515 Если (!Node)
517   Возвращает false
520 Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(UPCGSubgraphSettings, SubgraphOverride);
522 Объявляет — const FPCGSettingsOverridableParam* Param = CachedOverridableParams.FindByPredicate([PropertyName](const FPCGSettingsOverridableParam& ParamToCheck) { return !ParamToCheck.PropertiesNames.IsEmpty() && ParamToCheck.PropertiesNames.Last() == PropertyName; });
527 Если (Param)
529   Если (const UPCGPin* Pin = Node->GetInputPin(Param->Label))
531     Возвращает Pin->IsConnected()
535 Возвращает false
```

<a id="sym-571499"></a>

## UPCGSubgraphSettings::IsSubgraphOverridden::__anonecdd1db90302

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 523 · function

```
UPCGSubgraphSettings::IsSubgraphOverridden::__anonecdd1db90302(const FPCGSettingsOverridableParam& ParamToCheck)
```

Лямбда AST · строки 523–525

```
522 Захват лямбды — [PropertyName]
524 Возвращает !ParamToCheck.PropertiesNames.IsEmpty() && ParamToCheck.PropertiesNames.Last() == PropertyName
```

<a id="sym-571500"></a>

## UPCGBaseSubgraphNode::GetSubgraph

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 538 · function

```
TObjectPtr<UPCGGraph> UPCGBaseSubgraphNode::GetSubgraph() const
```

AST · строки 538–542

```
540 Объявляет — UPCGGraphInterface* SubgraphInterface = GetSubgraphInterface();
541 Возвращает SubgraphInterface ? SubgraphInterface->GetGraph() : nullptr
```

<a id="sym-571501"></a>

## UPCGSubgraphNode::GetSubgraphInterface

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 544 · function

```
TObjectPtr<UPCGGraphInterface> UPCGSubgraphNode::GetSubgraphInterface() const
```

AST · строки 544–548

```
546 Объявляет — TObjectPtr<UPCGBaseSubgraphSettings> Settings = Cast<UPCGBaseSubgraphSettings>(GetSettings());
547 Возвращает Settings ? Settings->GetSubgraphInterface() : nullptr
```

<a id="sym-571502"></a>

## FPCGSubgraphContext::GetExternalStructContainerForOverridableParam

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 550 · function

```
FStructView FPCGSubgraphContext::GetExternalStructContainerForOverridableParam(const FPCGSettingsOverridableParam & InParam)
```

AST · строки 550–565

```
552 Объявляет — const UPCGBaseSubgraphSettings* Settings = GetInputSettings<UPCGBaseSubgraphSettings>();
553 Вызывает check(Settings)
554 Объявляет — const UPCGGraphInterface* Graph = Settings->GetSubgraphInterface();
555 Объявляет — const FInstancedPropertyBag* UserParameters = Graph ? Graph->GetUserParametersStruct() : nullptr;
557 Если (UserParameters && !InParam.PropertiesNames.IsEmpty() && UserParameters->FindPropertyDescByName(InParam.PropertiesNames[0]) && GraphInstanceParametersOverride.IsValid())
559   Возвращает GraphInstanceParametersOverride
561 Иначе
563   Возвращает nullptr
```

<a id="sym-571503"></a>

## FPCGSubgraphContext::InitializeUserParametersStruct

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 567 · function

```
void FPCGSubgraphContext::InitializeUserParametersStruct()
```

AST · строки 567–641

```
570 Вызывает GraphInstanceParametersOverride.Reset()
575 Объявляет — const UPCGBaseSubgraphSettings* Settings = GetInputSettings<UPCGBaseSubgraphSettings>();
576 Вызывает check(Settings)
578 Объявляет — const UClass* SettingsClass = Settings->GetClass();
579 Вызывает check(SettingsClass)
581 Объявляет — const TArray<FPCGSettingsOverridableParam>& OverridableParams = Settings->OverridableParams();
583 Объявляет — const UPCGGraphInterface* Graph = Settings->GetSubgraphInterface();
584 Объявляет — const FInstancedPropertyBag* UserParameters = Graph ? Graph->GetUserParametersStruct() : nullptr;
585 Объявляет — FConstStructView UserParametersView = UserParameters ? UserParameters->GetValue() : FConstStructView{};
587 Если (!OverridableParams.IsEmpty() && UserParameters)
591   Объявляет — const UPCGGraphInstance* OriginalGraphInstance = Cast<UPCGGraphInstance>(Settings->GetOriginalSubgraphInterface());
592   Если (OriginalGraphInstance && Graph != OriginalGraphInstance && !OriginalGraphInstance->ParametersOverrides.PropertiesIDsOverridden.IsEmpty())
595     Объявляет — FInstancedPropertyBag TempGraphInstanceParametersOverride = *UserParameters;
596     Объявляет — TArray<FName> PropertyNames;
597     Вызывает PropertyNames.Reserve(OriginalGraphInstance->ParametersOverrides.PropertiesIDsOverridden.Num())
598     Объявляет — const UPropertyBag* OriginalBag = OriginalGraphInstance->ParametersOverrides.Parameters.GetPropertyBagStruct();
599     Если (ensure(OriginalBag))
601       Вызывает Algo::Transform(OriginalGraphInstance->ParametersOverrides.PropertiesIDsOverridden, PropertyNames, [OriginalBag](const FGuid& InId) -> FName { // If the property is overridden the desc must exist. const FPropertyBagPropertyDesc* Desc = OriginalBag->FindPropertyDescByID(InId); return ensure(Desc) ? Desc->Name : NAME_None; })
609       Вызывает TempGraphInstanceParametersOverride.CopyMatchingValuesByName(OriginalGraphInstance->ParametersOverrides.Parameters, MakeConstArrayView(PropertyNames))
610       Записывает в GraphInstanceParametersOverride значение TempGraphInstanceParametersOverride.Detach()
613     Завершает вызов без значения
617   Объявляет — bool bHasParamConnected = !InputData.GetParamsByPin(PCGPinConstants::DefaultParamsLabel).IsEmpty();
619   Объявляет — int32 Index = 0;
620   Цикл с условием — while (!bHasParamConnected && Index < OverridableParams.Num())
624     Объявляет — const FName PropertyName = OverridableParams[Index].PropertiesNames.IsEmpty() ? NAME_None : OverridableParams[Index].PropertiesNames[0];
625     Объявляет — const FName Label = OverridableParams[Index].Label;
626     Операция — ++Index
628     Если (PropertyName != NAME_None && SettingsClass->FindPropertyByName(PropertyName))
630       Переходит к следующей итерации — continue;
633     Обновляет bHasParamConnected операцией |= с !InputData.GetParamsByPin(Label).IsEmpty()
636   Если (bHasParamConnected)
638     Записывает в GraphInstanceParametersOverride значение FInstancedStruct(UserParametersView)
```

<a id="sym-571504"></a>

## FPCGSubgraphContext::InitializeUserParametersStruct::__anonecdd1db90402

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 603 · function

```
FName FPCGSubgraphContext::InitializeUserParametersStruct::__anonecdd1db90402(const FGuid& InId)
```

Лямбда AST · строки 603–607

```
602 Захват лямбды — [OriginalBag]
605 Объявляет — const FPropertyBagPropertyDesc* Desc = OriginalBag->FindPropertyDescByID(InId);
606 Возвращает ensure(Desc) ? Desc->Name : NAME_None
```

<a id="sym-571505"></a>

## FPCGSubgraphContext::UpdateOverridesWithOverriddenGraph

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 643 · function

```
void FPCGSubgraphContext::UpdateOverridesWithOverriddenGraph()
```

AST · строки 643–683

```
650 Вызывает InitializeUserParametersStruct()
651 Если (GraphInstanceParametersOverride.IsValid())
656   Объявляет — const UPCGSubgraphSettings* SubgraphSettings = GetInputSettings<UPCGSubgraphSettings>();
657   Объявляет — const bool bHasSubgraphOverride = SubgraphSettings && SubgraphSettings->SubgraphOverride;
658   Объявляет — const UPCGGraph* RootSubgraph = SubgraphSettings && SubgraphSettings->SubgraphInstance ? SubgraphSettings->SubgraphInstance->GetGraph() : nullptr;
659   Объявляет — const bool bHasDifferentSubgraphOverride = bHasSubgraphOverride && SubgraphSettings->SubgraphOverride->GetGraph() != RootSubgraph;
661   Если (bHasDifferentSubgraphOverride && Node && Node->IsInputPinConnected(PCGPinConstants::DefaultParamsLabel))
663     Объявляет — const TArray<FPCGTaggedData> OverrideData = InputData.GetParamsByPin(PCGPinConstants::DefaultParamsLabel);
664     Если (OverrideData.Num() > 1)
666       Вызывает PCGLog::InputOutput::LogFirstInputOnlyWarning(PCGPinConstants::DefaultParamsLabel, this)
669     Если (!OverrideData.IsEmpty())
671       Объявляет — void* ParametersPtr = GraphInstanceParametersOverride.GetMutableMemory();
672       Вызывает PCGPropertyHelpers::ExtractAttributeSetToContainers( CastChecked<UPCGParamData>(OverrideData[0].Data), GraphInstanceParametersOverride.GetScriptStruct(), MakeArrayView<void*>(&ParametersPtr, 1), /*OptionalNameMapping=*/nullptr, this)
681   Вызывает OverrideSettings()
```

<a id="sym-571506"></a>

## FPCGSubgraphContext::AddToReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 685 · function

```
void FPCGSubgraphContext::AddToReferencedObjects(const FPCGDataCollection & InDataCollection)
```

AST · строки 685–694

```
687 Перебор — for (const FPCGTaggedData& TaggedData : InDataCollection.TaggedData)
689   Если (TaggedData.Data)
691     Вызывает ReferencedObjects.Add(TaggedData.Data)
```

<a id="sym-571507"></a>

## FPCGSubgraphContext::AddExtraStructReferencedObjects

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 696 · function

```
void FPCGSubgraphContext::AddExtraStructReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами ReferencedObjects. Сам вызов записан как отдельная инструкция.

AST · строки 696–699

```
698 Вызывает Collector.AddReferencedObjects(ReferencedObjects)
```

<a id="sym-571508"></a>

## FPCGSubgraphElement::Initialize

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 701 · function

```
FPCGContext * FPCGSubgraphElement::Initialize(const FPCGInitializeElementParams & InParams)
```

AST · строки 701–708

```
703 Объявляет — FPCGSubgraphContext* Context = new FPCGSubgraphContext();
704 Вызывает Context->InitFromParams(InParams)
705 Вызывает Context->InitializeUserParametersStruct()
707 Возвращает Context
```

<a id="sym-571509"></a>

## FPCGSubgraphElement::PrepareSubgraphData

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 710 · function

```
void FPCGSubgraphElement::PrepareSubgraphData(const UPCGBaseSubgraphSettings * Settings,FPCGSubgraphContext * Context,const FPCGDataCollection & InputData,FPCGDataCollection & OutputData) const
```

AST · строки 710–742

```
713 Если (Settings->HasOverridableParams())
715   Вызывает OutputData.TaggedData.Reserve(InputData.TaggedData.Num())
716   Объявляет — const TArray<FPCGPinProperties> InputPins = Settings->DefaultInputPinProperties();
718   Перебор — for (const FPCGTaggedData& Input : InputData.TaggedData)
720     Если (!Input.Data)
722       Переходит к следующей итерации — continue;
726     Если (!Input.Data->IsA<UPCGParamData>() || Algo::FindByPredicate(InputPins, [Pin = Input.Pin](const FPCGPinProperties& PinProperty) { return PinProperty.Label == Pin; }))
728       Вызывает OutputData.TaggedData.Add(Input)
732 Иначе
734   Записывает в OutputData значение InputData
738 Вызывает OutputData.TaggedData.RemoveAllSwap([](const FPCGTaggedData& OutData) { return Cast<UPCGUserParametersData>(OutData.Data); })
```

<a id="sym-571510"></a>

## FPCGSubgraphElement::PrepareSubgraphData::__anonecdd1db90502

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 726 · function

```
FPCGSubgraphElement::PrepareSubgraphData::__anonecdd1db90502(const FPCGPinProperties& PinProperty)
```

Лямбда AST · строки 726–726

```
726 Захват лямбды — [Pin = Input.Pin]
726 Возвращает PinProperty.Label == Pin
```

<a id="sym-571511"></a>

## FPCGSubgraphElement::PrepareSubgraphData::__anonecdd1db90602

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 738 · function

```
FPCGSubgraphElement::PrepareSubgraphData::__anonecdd1db90602(const FPCGTaggedData& OutData)
```

Лямбда AST · строки 738–738

```
738 Захват лямбды — []
738 Возвращает Cast<UPCGUserParametersData>(OutData.Data)
```

<a id="sym-571512"></a>

## FPCGSubgraphElement::PrepareSubgraphUserParameters

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 744 · function

```
void FPCGSubgraphElement::PrepareSubgraphUserParameters(const UPCGBaseSubgraphSettings * Settings,FPCGSubgraphContext * Context,FPCGDataCollection & OutputData) const
```

AST · строки 744–783

```
749 Если (const UPCGGraphInterface* SubgraphInterface = Settings->GetSubgraphInterface())
751   Объявляет — UPCGUserParametersData* UserParamData = FPCGContext::NewObject_AnyThread<UPCGUserParametersData>(Context);
753   Если (Context->GraphInstanceParametersOverride.IsValid())
755     Записывает в UserParamData->UserParameters значение std::move(Context->GraphInstanceParametersOverride)
757   Иначе
757     Если (const FInstancedPropertyBag* InstancedPropertyBag = SubgraphInterface->GetUserParametersStruct())
759       Записывает в UserParamData->UserParameters значение InstancedPropertyBag->GetValue()
763   Объявляет — TArray<FPCGTaggedData> UpstreamUserParameterData = Context->InputData.GetTaggedTypedInputs<UPCGUserParametersData>(PCG::Private::UserParameterTagData);
764   Если (!UpstreamUserParameterData.IsEmpty())
766     Ветка препроцессора — #if WITH_EDITOR
768       Вызывает ensure(UpstreamUserParameterData.Num() == 1)
771     Если (UPCGUserParametersData* UpstreamData = Cast<UPCGUserParametersData>(const_cast<UPCGData*>(UpstreamUserParameterData[0].Data.Get())))
773       Записывает в UserParamData->UpstreamData значение UpstreamData
777   Объявляет — FPCGTaggedData& TaggedData = OutputData.TaggedData.Emplace_GetRef();
778   Записывает в TaggedData.Data значение UserParamData
779   Вызывает TaggedData.Tags.Add(PCG::Private::UserParameterTagData)
781   Записывает в TaggedData.bPinlessData значение true
```

<a id="sym-571513"></a>

## FPCGSubgraphElement::IsPassthrough

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 785 · function

```
bool FPCGSubgraphElement::IsPassthrough(const UPCGSettings * InSettings) const
```

AST · строки 785–789

```
787 Объявляет — const UPCGBaseSubgraphSettings* Settings = Cast<UPCGBaseSubgraphSettings>(InSettings);
788 Возвращает (!Settings || (Settings->bEnabled && Settings->GetSubgraph()))
```

<a id="sym-571514"></a>

## FPCGSubgraphElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 791 · function

```
bool FPCGSubgraphElement::ExecuteInternal(FPCGContext * InContext) const
```

AST · строки 791–940

```
793 Объявляет — FPCGSubgraphContext* Context = static_cast<FPCGSubgraphContext*>(InContext);
795 Объявляет — const UPCGBaseSubgraphSettings* Settings = Context->GetInputSettings<UPCGBaseSubgraphSettings>();
796 Вызывает check(Settings)
798 Объявляет — bool bIsDynamic = Settings->IsDynamicGraph();
800 Ветка препроцессора — #if WITH_EDITOR
801   Обновляет bIsDynamic операцией |= с PCGSystemSwitches::CVarForceDynamicGraphDispatch.GetValueOnAnyThread()
804 Если (bIsDynamic && !Context->bScheduledSubgraph && Settings->GetSubgraphOverride())
806   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubgraphElement::ExecuteInternal::DynamicTrackingAndOverrides)
808   Ветка препроцессора — #if WITH_EDITOR
809     Вызывает FPCGDynamicTrackingHelper::AddSingleDynamicTrackingKey(Context, FPCGSelectionKey::CreateFromPath(Settings->GetSubgraphOverride()), /*bIsCulled=*/false)
811     Если (InContext && InContext->ExecutionSource.IsValid())
813       Если (const UPCGGraph* Graph = Settings->GetSubgraphOverride()->GetGraph())
815         Вызывает InContext->ExecutionSource->GetExecutionState().RegisterDynamicTracking(Graph->GetTrackedSelectionKeysToSettings())
820   Вызывает Context->UpdateOverridesWithOverriddenGraph()
823 Объявляет — UPCGGraph* Subgraph = Settings->GetSubgraph();
828 Объявляет — bool bIsRecursive = false;
829 Если (Subgraph)
831   Если (const FPCGStack* Stack = Context->GetStack())
833     Записывает в bIsRecursive значение (bIsDynamic && Stack->HasObject(Subgraph)) || Subgraph->Contains(Stack->GetGraphForCurrentFrame())
835   Иначе
835     Если (Context->ExecutionSource.Get())
837       Объявляет — const UPCGGraph* CurrentSourceGraph = Context->ExecutionSource->GetExecutionState().GetGraph();
838       Записывает в bIsRecursive значение (Subgraph == CurrentSourceGraph || Subgraph->Contains(CurrentSourceGraph))
842 Если (bIsDynamic || bIsRecursive)
844   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGSubgraphElement::Execute)
846   Если (!Context->bScheduledSubgraph)
848     Если (Subgraph)
852       Объявляет — FPCGDataCollection PreSubgraphInputData;
853       Вызывает PrepareSubgraphUserParameters(Settings, Context, PreSubgraphInputData)
854       Вызывает Context->AddToReferencedObjects(PreSubgraphInputData)
856       Объявляет — FPCGDataCollection SubgraphInputData;
857       Вызывает PrepareSubgraphData(Settings, Context, Context->InputData, SubgraphInputData)
858       Вызывает Context->AddToReferencedObjects(SubgraphInputData)
861       Если (bIsRecursive && SubgraphInputData.TaggedData.IsEmpty())
863         Возвращает true
867       Объявляет — const FPCGStack* Stack = Context->GetStack();
868       Объявляет — FPCGStack InvocationStack = ensure(Stack) ? *Stack : FPCGStack();
869       Вызывает InvocationStack.GetStackFramesMutable().Emplace(Context->Node)
870       Вызывает InvocationStack.GetStackFramesMutable().Emplace(INDEX_NONE)
873       Объявляет — FPCGTaskId SubgraphTaskId = Context->ScheduleGraph(FPCGScheduleGraphParams( Subgraph, Context->ExecutionSource.Get(), MakeShared<FPCGInputForwardingElement>(PreSubgraphInputData), MakeShared<FPCGInputForwardingElement>(SubgraphInputData), /*Dependencies=*/{}, &InvocationStack, /*bAllowHierarchicalGeneration=*/false));
882       Если (SubgraphTaskId != InvalidPCGTaskId)
884         Вызывает Context->SubgraphTaskIds.Add(SubgraphTaskId)
885         Записывает в Context->bScheduledSubgraph значение true
886         Записывает в Context->bIsPaused значение true
887         Вызывает Context->DynamicDependencies.Add(SubgraphTaskId)
888         Возвращает false
890       Иначе
893         Записывает в Context->OutputData.bCancelExecution значение true
894         Возвращает true
897     Иначе
897       Если (!Subgraph)
900         Записывает в Context->OutputData.TaggedData значение Context->InputData.GetInputsByPin(PCGPinConstants::DefaultInputLabel)
901         Возвращает true
903       Иначе
906         Записывает в Context->OutputData.bCancelExecution значение true
907         Возвращает true
910   Иначе
910     Если (Context->bIsPaused)
913       Возвращает false
915     Иначе
919       Если (Context->SubgraphTaskIds.Num() > 0)
924         Вызывает ensure(Context->SubgraphTaskIds.Num() == 1)
925         Если (Context->GetOutputData(Context->SubgraphTaskIds[0], Context->OutputData))
927           Вызывает Context->ClearOutputData(Context->SubgraphTaskIds[0])
931       Возвращает true
934 Иначе
937   Вызывает PrepareSubgraphUserParameters(Settings, Context, Context->OutputData)
938   Возвращает true
```

<a id="sym-571515"></a>

## FPCGInputForwardingElement::FPCGInputForwardingElement

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 942 · function

```
FPCGInputForwardingElement::FPCGInputForwardingElement(const FPCGDataCollection & InputToForward)
```

AST · строки 942–945

```
943 Инициализирует — : Input(InputToForward)
944 Пустое тело функции.
```

<a id="sym-571516"></a>

## FPCGInputForwardingElement::ExecuteInternal

Plugins/PCG/Source/PCG/Private/PCGSubgraph.cpp, строка 947 · function

```
bool FPCGInputForwardingElement::ExecuteInternal(FPCGContext * Context) const
```

AST · строки 947–951

```
949 Записывает в Context->OutputData значение Input
950 Возвращает true
```

<a id="sym-571517"></a>

## PCGTrackingManager::IsValidOriginalExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 51 · function

```
bool PCGTrackingManager::IsValidOriginalExecutionSource(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 51–69

```
53 Объявляет — const UObject* ExecutionSourceObject = Cast<UObject>(InExecutionSource);
56 Если (!IsValid(ExecutionSourceObject) || ExecutionSourceObject->IsTemplate() || InExecutionSource->GetExecutionState().IsLocalSource())
58   Возвращает false
61 Иначе
61   Если (const UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource))
63     Возвращает PCGComponent->GetOwner() && !PCGComponent->GetOwner()->IsA<APCGPartitionActor>()
65   Иначе
67     Возвращает true
```

<a id="sym-571518"></a>

## PCGTrackingManager::IsValidExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 71 · function

```
bool PCGTrackingManager::IsValidExecutionSource(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 71–89

```
73 Объявляет — const UObject* ExecutionSourceObject = Cast<UObject>(InExecutionSource);
76 Если (!IsValid(ExecutionSourceObject) || ExecutionSourceObject->IsTemplate())
78   Возвращает false
81 Иначе
81   Если (const UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource))
83     Возвращает PCGComponent->GetOwner() != nullptr
85   Иначе
87     Возвращает true
```

<a id="sym-571519"></a>

## FPCGTrackingManager::FPCGTrackingManager

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 92 · function

```
FPCGTrackingManager::FPCGTrackingManager(UPCGSubsystem * InPCGSubsystem)
```

AST · строки 92–102

```
93 Инициализирует — : PCGSubsystem(InPCGSubsystem)
95 Вызывает check(PCGSubsystem)
99 Объявляет — constexpr FVector::FReal OctreeExtent = 200000;
100 Вызывает PartitionedOctree.Reset(FVector::ZeroVector, OctreeExtent)
101 Вызывает NonPartitionedOctree.Reset(FVector::ZeroVector, OctreeExtent)
```

<a id="sym-571520"></a>

## FPCGTrackingManager::Initialize

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 104 · function

```
void FPCGTrackingManager::Initialize()
```

AST · строки 104–113

```
106 Ветка препроцессора — #if WITH_EDITOR
107   Вызывает BuildPartitionActorRecords()
108   Вызывает RegisterDelegates()
110   Записывает в ChangeTrackers значение FPCGModule::GetPCGModuleChecked().GetConstChangeTrackingRegistry().CreateChangeTrackers(this)
111   Записывает в ChangeHandlers значение FPCGModule::GetPCGModuleChecked().GetConstChangeTrackingRegistry().CreateChangeHandlers(this)
```

<a id="sym-571521"></a>

## FPCGTrackingManager::Deinitialize

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 115 · function

```
void FPCGTrackingManager::Deinitialize()
```

AST · строки 115–123

```
117 Ветка препроцессора — #if WITH_EDITOR
118   Вызывает UnregisterDelegates()
120   Вызывает ChangeTrackers.Empty()
121   Вызывает ChangeHandlers.Empty()
```

<a id="sym-571522"></a>

## FPCGTrackingManager::Tick

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 125 · function

```
void FPCGTrackingManager::Tick()
```

AST · строки 125–169

```
127 Ветка препроцессора — #if WITH_EDITOR
130   Объявляет — TSet<TWeakObjectPtr<UPCGComponent>> ComponentsToUnregister;
131   Объявляет — TSet<TWeakObjectPtr<UPCGComponent>> ComponentsToRegister;
133   Объявляет — PCG::TScopeLock Lock(DelayedComponentsRegistrationLock);
134   Записывает в ComponentsToUnregister значение MoveTemp(DelayedComponentsToUnregister)
135   Записывает в ComponentsToRegister значение MoveTemp(DelayedComponentsToRegister)
138   Вызывает Algo::ForEach(ComponentsToRegister, [this](TWeakObjectPtr<UPCGComponent> WeakComponent) { if(UPCGComponent* Component = WeakComponent.Get()) { RegisterOrUpdateExecutionSource(Component, Component->bGenerated, /*bForce=*/true); } })
151   Вызывает Algo::ForEach(ComponentsToUnregister, [this](TWeakObjectPtr<UPCGComponent> WeakComponent) { if (UPCGComponent* Component = WeakComponent.GetEvenIfUnreachable(); WeakComponent.IsValid(/*bEvenIfPendingKill=*/true) && Component) { UnregisterExecutionSource(Component, /*bForce=*/true); } })
159   Перебор — for (TUniquePtr<IPCGChangeTracker>& ChangeTracker : ChangeTrackers)
161     Вызывает ChangeTracker->Tick()
164   Если (PCGTrackingManager::CVarDisablePCGDataInterdependencyOptimization.GetValueOnAnyThread() && !ExecutionSourcesToDependencyMap.IsEmpty())
166     Вызывает ExecutionSourcesToDependencyMap.Empty()
```

<a id="sym-571523"></a>

## FPCGTrackingManager::Tick::__anon62f4fbcb0102

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 139 · function

```
FPCGTrackingManager::Tick::__anon62f4fbcb0102(TWeakObjectPtr<UPCGComponent> WeakComponent)
```

Лямбда AST · строки 139–144

```
138 Захват лямбды — [this]
140 Если (UPCGComponent* Component = WeakComponent.Get())
142   Вызывает RegisterOrUpdateExecutionSource(Component, Component->bGenerated, /*bForce=*/true)
```

<a id="sym-571524"></a>

## FPCGTrackingManager::Tick::__anon62f4fbcb0202

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 152 · function

```
FPCGTrackingManager::Tick::__anon62f4fbcb0202(TWeakObjectPtr<UPCGComponent> WeakComponent)
```

Лямбда AST · строки 152–157

```
151 Захват лямбды — [this]
153 Если (UPCGComponent* Component = WeakComponent.GetEvenIfUnreachable(); WeakComponent.IsValid(/*bEvenIfPendingKill=*/true) && Component)
155   Вызывает UnregisterExecutionSource(Component, /*bForce=*/true)
```

<a id="sym-571525"></a>

## FPCGTrackingManager::GetWorld

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 171 · function

```
UWorld * FPCGTrackingManager::GetWorld() const
```

Возвращает результат PCGSubsystem->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает PCGSubsystem->GetWorld()
```

<a id="sym-571526"></a>

## FPCGTrackingManager::DispatchToRegisteredLocalComponents

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 176 · function

```
TArray<FPCGTaskId> FPCGTrackingManager::DispatchToRegisteredLocalComponents(UPCGComponent * OriginalComponent,const TFunctionRef<FPCGTaskId (UPCGComponent *,const TArray<FPCGTaskId> &)> & InFunc) const
```

AST · строки 176–194

```
178 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::DispatchToRegisteredLocalComponents)
179 Если (!ensure(OriginalComponent))
181   Возвращает {}
185 Объявляет — PCG::TSharedScopeLock ReadLock(ComponentToPartitionActorsMapLock);
186 Объявляет — const TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = ComponentToPartitionActorsMap.Find(OriginalComponent);
188 Если (!PartitionActorsPtr)
190   Возвращает TArray<FPCGTaskId>()
193 Возвращает DispatchToLocalComponents(OriginalComponent, *PartitionActorsPtr, InFunc)
```

<a id="sym-571527"></a>

## FPCGTrackingManager::DispatchToLocalComponents

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 196 · function

```
TArray<FPCGTaskId> FPCGTrackingManager::DispatchToLocalComponents(UPCGComponent * OriginalComponent,const TSet<TObjectPtr<APCGPartitionActor>> & PartitionActors,const TFunctionRef<FPCGTaskId (UPCGComponent *,const TArray<FPCGTaskId> &)> & InFunc) const
```

AST с фрагментами · строки 196–248

```
198 Объявляет — TArray<FPCGTaskId> TaskIds;
200 Объявляет — auto DispatchLambda = [this, OriginalComponent, &InFunc, &TaskIds](const TObjectPtr<APCGPartitionActor>& PartitionActor) { if (PartitionActor) { if (UPCGComponent* LocalComponent = PartitionActor->GetLocalComponent(OriginalComponent)) { // Add check to avoid infinite loop if (ensure(!LocalComponent->IsPartitioned())) { FPCGTaskId LocalTask = InvalidPCGTaskId; #if WITH_EDITOR if (bChainedDispatchToLocalComponents && TaskIds.Num() > 0) { LocalTask = InFunc(LocalComponent, { TaskIds.Last() }); } else #endif // WITH_EDITOR { LocalTask = InFunc(LocalComponent, { }); } if (LocalTask != InvalidPCGTaskId) { TaskIds.Add(LocalTask); } } } } };
230 Ветка препроцессора — #if WITH_EDITOR
231   Если (bChainedDispatchToLocalComponents)
233     Объявляет — TArray<TObjectPtr<APCGPartitionActor>> SortedPartitionActors = PartitionActors.Array();
234     Вызывает SortedPartitionActors.Remove(nullptr)
235     Вызывает SortedPartitionActors.Sort([](const APCGPartitionActor& ActorA, const APCGPartitionActor& ActorB) { return ActorA.GetPathName() < ActorB.GetPathName(); })
239     Вызывает Algo::ForEach(SortedPartitionActors, DispatchLambda)
241   Фрагмент с неоднозначным синтаксисом — else
244 Вызывает Algo::ForEach(PartitionActors, DispatchLambda)
247 Возвращает TaskIds
```

<a id="sym-571528"></a>

## FPCGTrackingManager::DispatchToLocalComponents::__anon62f4fbcb0302

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 201 · function

```
FPCGTrackingManager::DispatchToLocalComponents::__anon62f4fbcb0302(const TObjectPtr<APCGPartitionActor>& PartitionActor)
```

Лямбда AST с фрагментами · строки 201–228

```
200 Захват лямбды — [this, OriginalComponent, &InFunc, &TaskIds]
202 Если (PartitionActor)
204   Если (UPCGComponent* LocalComponent = PartitionActor->GetLocalComponent(OriginalComponent))
207     Если (ensure(!LocalComponent->IsPartitioned()))
209       Объявляет — FPCGTaskId LocalTask = InvalidPCGTaskId;
210       Ветка препроцессора — #if WITH_EDITOR
211         Если (bChainedDispatchToLocalComponents && TaskIds.Num() > 0)
213           Записывает в LocalTask значение InFunc(LocalComponent, { TaskIds.Last() })
215         Фрагмент с неоднозначным синтаксисом — else
218       Записывает в LocalTask значение InFunc(LocalComponent, { })
221       Если (LocalTask != InvalidPCGTaskId)
223         Вызывает TaskIds.Add(LocalTask)
```

<a id="sym-571529"></a>

## FPCGTrackingManager::DispatchToLocalComponents::__anon62f4fbcb0402

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 236 · function

```
FPCGTrackingManager::DispatchToLocalComponents::__anon62f4fbcb0402(const APCGPartitionActor& ActorA, const APCGPartitionActor& ActorB)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — []
237 Возвращает ActorA.GetPathName() < ActorB.GetPathName()
```

<a id="sym-571530"></a>

## FPCGTrackingManager::RegisterOrUpdateExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 250 · function

```
bool FPCGTrackingManager::RegisterOrUpdateExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bDoPartitionMapping)
```

Возвращает результат RegisterOrUpdateExecutionSource с аргументами InExecutionSource, bDoPartitionMapping, /*bForce=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает RegisterOrUpdateExecutionSource(InExecutionSource, bDoPartitionMapping, /*bForce=*/false)
```

<a id="sym-571531"></a>

## FPCGTrackingManager::RegisterOrUpdateExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 255 · function

```
bool FPCGTrackingManager::RegisterOrUpdateExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bDoPartitionMapping,bool bForce)
```

AST · строки 255–327

```
257 Вызывает check(InExecutionSource)
259 Если (!PCGTrackingManager::IsValidOriginalExecutionSource(InExecutionSource))
261   Возвращает false
265 Если (!InExecutionSource->GetExecutionState().GetBounds().IsValid)
267   Вызывает UE_LOGF(LogPCG, Error, "[RegisterOrUpdateExecutionSource] Component has invalid bounds, not registered nor updated.")
268   Возвращает false
272 Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource);
273 Ветка препроцессора — #if WITH_EDITOR
274   Если (PCGComponent)
276     Объявляет — PCG::TScopeLock Lock(DelayedComponentsRegistrationLock);
278     Вызывает DelayedComponentsToUnregister.Remove(PCGComponent)
279     Вызывает DelayedComponentsToRegister.Remove(PCGComponent)
284     Если (!bForce && GetWorld()->bIsRunningConstructionScript && PCGComponent->IsCreatedByConstructionScript())
286       Вызывает DelayedComponentsToRegister.Add(PCGComponent)
287       Возвращает true
292 Объявляет — const bool bWasAlreadyRegistered = IsExecutionSourceRegistered(InExecutionSource);
295 Объявляет — const bool bIsPartitioned = InExecutionSource->GetExecutionState().IsPartitioned();
296 Если (bIsPartitioned && NonPartitionedOctree.Contains(InExecutionSource))
298   Вызывает UnregisterNonPartitionedExecutionSource(InExecutionSource)
300 Иначе
300   Если (!bIsPartitioned && PartitionedOctree.Contains(InExecutionSource))
302     Вызывает UnregisterPartitionedExecutionSource(InExecutionSource)
305 Вызывает PCGSubsystem->OnOriginalExecutionSourceRegistered(InExecutionSource)
308 Объявляет — bool bHasChanged = false;
309 Если (bIsPartitioned)
311   Записывает в bHasChanged значение RegisterOrUpdatePartitionedExecutionSource(InExecutionSource, bDoPartitionMapping)
313 Иначе
315   Записывает в bHasChanged значение RegisterOrUpdateNonPartitionedExecutionSource(InExecutionSource)
318 Ветка препроцессора — #if WITH_EDITOR
320   Если (!bWasAlreadyRegistered && bHasChanged)
322     Вызывает RegisterTracking(InExecutionSource)
326 Возвращает bHasChanged
```

<a id="sym-571532"></a>

## FPCGTrackingManager::RegisterOrUpdatePartitionedExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 329 · function

```
bool FPCGTrackingManager::RegisterOrUpdatePartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bDoActorMapping)
```

AST · строки 329–378

```
331 Объявляет — FBox Bounds(EForceInit::ForceInit);
332 Объявляет — bool bExecutionSourceHasChanged = false;
333 Объявляет — bool bExecutionSourceWasAdded = false;
335 Вызывает PartitionedOctree.AddOrUpdateExecutionSource(InExecutionSource, Bounds, bExecutionSourceHasChanged, bExecutionSourceWasAdded)
338 Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource);
339 Если (!PCGComponent)
341   Возвращает bExecutionSourceHasChanged
344 Ветка препроцессора — #if WITH_EDITOR
346   Если ((bExecutionSourceHasChanged || bExecutionSourceWasAdded) && !InExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
348     Объявляет — bool bHasUnbounded = false;
349     Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
350     Вызывает ensure(PCGHelpers::GetGenerationGridSizes(InExecutionSource->GetExecutionState().GetGraph(), PCGSubsystem->GetPCGWorldActor(), GridSizes, bHasUnbounded))
351     Вызывает PCGSubsystem->CreatePartitionActorsWithinBounds(PCGComponent, Bounds, GridSizes)
356 Если (bDoActorMapping)
358   Если (bExecutionSourceHasChanged)
360     Вызывает UpdateMappingPCGComponentPartitionActor(PCGComponent)
363 Иначе
365   Если (!bExecutionSourceWasAdded)
368     Вызывает DeleteMappingPCGComponentPartitionActor(PCGComponent)
370   Иначе
373     Вызывает UpdateMappingPCGComponentPartitionActor(PCGComponent, /*bChangeGraphInstances=*/false)
377 Возвращает bExecutionSourceHasChanged
```

<a id="sym-571533"></a>

## FPCGTrackingManager::RegisterOrUpdateNonPartitionedExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 380 · function

```
bool FPCGTrackingManager::RegisterOrUpdateNonPartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 380–389

```
382 Объявляет — FBox Bounds(EForceInit::ForceInit);
383 Объявляет — bool bExecutionSourceHasChanged = false;
384 Объявляет — bool bExecutionSourceWasAdded = false;
386 Вызывает NonPartitionedOctree.AddOrUpdateExecutionSource(InExecutionSource, Bounds, bExecutionSourceHasChanged, bExecutionSourceWasAdded)
388 Возвращает bExecutionSourceHasChanged
```

<a id="sym-571534"></a>

## FPCGTrackingManager::RemapExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 391 · function

```
bool FPCGTrackingManager::RemapExecutionSource(const IPCGGraphExecutionSource * InOldExecutionSource,IPCGGraphExecutionSource * InNewExecutionSource,bool bDoPartitionMapping)
```

AST · строки 391–463

```
393 Вызывает check(InOldExecutionSource && InNewExecutionSource)
395 Объявляет — bool bBoundsChanged = false;
397 Если (InOldExecutionSource->GetExecutionState().IsPartitioned())
399   Если (!PartitionedOctree.RemapExecutionSource(InOldExecutionSource, InNewExecutionSource, bBoundsChanged))
401     Возвращает false
404 Иначе
406   Если (!NonPartitionedOctree.RemapExecutionSource(InOldExecutionSource, InNewExecutionSource, bBoundsChanged))
408     Возвращает false
413 Объявляет — const UPCGComponent* OldComponent = Cast<UPCGComponent>(InOldExecutionSource);
414 Объявляет — UPCGComponent* NewComponent = Cast<UPCGComponent>(InNewExecutionSource);
416 Если (OldComponent && NewComponent)
418   Ветка препроцессора — #if WITH_EDITOR
423     Объявляет — PCG::TScopeLock Lock(DelayedComponentsRegistrationLock);
424     Вызывает DelayedComponentsToUnregister.Remove(OldComponent)
429   Объявляет — auto RemapPreviousInstances = [OldComponent, NewComponent](TMap<const UPCGComponent*, TSet<TObjectPtr<APCGPartitionActor>>>& Map, PCG::FSharedLock& Lock) { PCG::TUniqueScopeLock WriteLock(Lock); if (TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = Map.Find(OldComponent)) { TSet<TObjectPtr<APCGPartitionActor>> PartitionActorsToRemap = MoveTemp(*PartitionActorsPtr); Map.Remove(OldComponent); for (APCGPartitionActor* Actor : PartitionActorsToRemap) { Actor->RemapGraphInstance(OldComponent, NewComponent); } Map.Add(NewComponent, MoveTemp(PartitionActorsToRemap)); } };
447   Вызывает RemapPreviousInstances(ComponentToPartitionActorsMap, ComponentToPartitionActorsMapLock)
450   Если (bBoundsChanged && NewComponent->IsPartitioned() && bDoPartitionMapping)
452     Вызывает UpdateMappingPCGComponentPartitionActor(NewComponent)
456 Ветка препроцессора — #if WITH_EDITOR
457   Вызывает RemapTracking(InOldExecutionSource, InNewExecutionSource)
460 Вызывает PCGSubsystem->OnOriginalExecutionSourceReplaced(InOldExecutionSource, InNewExecutionSource)
462 Возвращает true
```

<a id="sym-571535"></a>

## FPCGTrackingManager::RemapExecutionSource::__anon62f4fbcb0502

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 430 · function

```
FPCGTrackingManager::RemapExecutionSource::__anon62f4fbcb0502(TMap<const UPCGComponent*, TSet<TObjectPtr<APCGPartitionActor>>>& Map, PCG::FSharedLock& Lock)
```

Лямбда AST · строки 430–445

```
429 Захват лямбды — [OldComponent, NewComponent]
431 Объявляет — PCG::TUniqueScopeLock WriteLock(Lock);
433 Если (TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = Map.Find(OldComponent))
435   Объявляет — TSet<TObjectPtr<APCGPartitionActor>> PartitionActorsToRemap = MoveTemp(*PartitionActorsPtr);
436   Вызывает Map.Remove(OldComponent)
438   Перебор — for (APCGPartitionActor* Actor : PartitionActorsToRemap)
440     Вызывает Actor->RemapGraphInstance(OldComponent, NewComponent)
443   Вызывает Map.Add(NewComponent, MoveTemp(PartitionActorsToRemap))
```

<a id="sym-571536"></a>

## FPCGTrackingManager::UnregisterExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 465 · function

```
void FPCGTrackingManager::UnregisterExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bForce)
```

AST · строки 465–502

```
467 Если (!InExecutionSource)
469   Завершает вызов без значения
472 Ветка препроцессора — #if WITH_EDITOR
473   Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource);
475   Если (PCGComponent)
477     Объявляет — PCG::TScopeLock Lock(DelayedComponentsRegistrationLock);
478     Вызывает DelayedComponentsToRegister.Remove(PCGComponent)
479     Вызывает DelayedComponentsToUnregister.Remove(PCGComponent)
482   Если ((PartitionedOctree.Contains(InExecutionSource) || NonPartitionedOctree.Contains(InExecutionSource)))
489     Если (!bForce && PCGComponent && PCGComponent->IsCreatedByConstructionScript())
491       Объявляет — PCG::TScopeLock Lock(DelayedComponentsRegistrationLock);
492       Вызывает DelayedComponentsToUnregister.Add(PCGComponent)
493       Завершает вызов без значения
496     Вызывает UnregisterTracking(InExecutionSource)
500 Вызывает UnregisterPartitionedExecutionSource(InExecutionSource)
501 Вызывает UnregisterNonPartitionedExecutionSource(InExecutionSource)
```

<a id="sym-571537"></a>

## FPCGTrackingManager::UnregisterPartitionedExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 504 · function

```
void FPCGTrackingManager::UnregisterPartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST с фрагментами · строки 504–541

```
506 Вызывает PCGSubsystem->OnOriginalExecutionSourceUnregistered(InExecutionSource)
508 Если (!PartitionedOctree.RemoveExecutionSource(InExecutionSource) || InExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
510   Завершает вызов без значения
514 Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource))
518   Объявляет — TSet<TObjectPtr<APCGPartitionActor>> PartitionActorsToCleanUp;
520   Объявляет — PCG::TUniqueScopeLock WriteLock(ComponentToPartitionActorsMapLock);
521   Объявляет — TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = ComponentToPartitionActorsMap.Find(PCGComponent);
523   Если (PartitionActorsPtr)
525     Записывает в PartitionActorsToCleanUp значение MoveTemp(*PartitionActorsPtr)
526     Вызывает ComponentToPartitionActorsMap.Remove(PCGComponent)
530   Ветка препроцессора — #if WITH_EDITOR
532     Если (!PCGComponent->bUnregisteredThroughLoading)
532       Операция — 
535   Перебор — for (APCGPartitionActor* Actor : PartitionActorsToCleanUp)
537     Вызывает Actor->RemoveGraphInstance(PCGComponent)
```

<a id="sym-571538"></a>

## FPCGTrackingManager::UnregisterNonPartitionedExecutionSource

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 543 · function

```
void FPCGTrackingManager::UnregisterNonPartitionedExecutionSource(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 543–548

```
545 Вызывает PCGSubsystem->OnOriginalExecutionSourceUnregistered(InExecutionSource)
547 Вызывает NonPartitionedOctree.RemoveExecutionSource(InExecutionSource)
```

<a id="sym-571539"></a>

## FPCGTrackingManager::ForAllIntersectingPartitionedExecutionSources

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 550 · function

```
void FPCGTrackingManager::ForAllIntersectingPartitionedExecutionSources(const FBoxCenterAndExtent & InBounds,TFunctionRef<void (IPCGGraphExecutionSource *)> InFunc) const
```

AST · строки 550–556

```
552 Вызывает PartitionedOctree.FindElementsWithBoundsTest(InBounds, [&InFunc](const FPCGExecutionSourceRef& ExecutionSourceRef) { InFunc(ExecutionSourceRef.GetExecutionSource()); })
```

<a id="sym-571540"></a>

## FPCGTrackingManager::ForAllIntersectingPartitionedExecutionSources::__anon62f4fbcb0602

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 553 · function

```
FPCGTrackingManager::ForAllIntersectingPartitionedExecutionSources::__anon62f4fbcb0602(const FPCGExecutionSourceRef& ExecutionSourceRef)
```

Лямбда AST · строки 553–555

```
552 Захват лямбды — [&InFunc]
554 Вызывает InFunc(ExecutionSourceRef.GetExecutionSource())
```

<a id="sym-571541"></a>

## FPCGTrackingManager::ForAllOriginalExecutionSources

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 558 · function

```
void FPCGTrackingManager::ForAllOriginalExecutionSources(TFunctionRef<void (IPCGGraphExecutionSource *)> InFunc)
```

AST · строки 558–569

```
560 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : PartitionedOctree.GetAllExecutionSources())
562   Вызывает InFunc(ExecutionSource)
565 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : NonPartitionedOctree.GetAllExecutionSources())
567   Вызывает InFunc(ExecutionSource)
```

<a id="sym-571542"></a>

## FPCGTrackingManager::GetAllIntersectingExecutionSources

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 571 · function

```
TArray<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllIntersectingExecutionSources(const FBoxCenterAndExtent & InBounds) const
```

AST · строки 571–583

```
573 Объявляет — TArray<IPCGGraphExecutionSource*> Result;
574 Объявляет — auto AddToResult = [&Result](const FPCGExecutionSourceRef& ExecutionSourceRef) { Result.Add(ExecutionSourceRef.GetExecutionSource()); };
579 Вызывает PartitionedOctree.FindElementsWithBoundsTest(InBounds, AddToResult)
580 Вызывает NonPartitionedOctree.FindElementsWithBoundsTest(InBounds, AddToResult)
582 Возвращает Result
```

<a id="sym-571543"></a>

## FPCGTrackingManager::GetAllIntersectingExecutionSources::__anon62f4fbcb0702

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 575 · function

```
FPCGTrackingManager::GetAllIntersectingExecutionSources::__anon62f4fbcb0702(const FPCGExecutionSourceRef& ExecutionSourceRef)
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [&Result]
576 Вызывает Result.Add(ExecutionSourceRef.GetExecutionSource())
```

<a id="sym-571544"></a>

## FPCGTrackingManager::RegisterPartitionActor

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 585 · function

```
void FPCGTrackingManager::RegisterPartitionActor(APCGPartitionActor * InActor)
```

AST с фрагментами · строки 585–688

```
587 Вызывает check(InActor)
589 Ветка препроцессора — #if WITH_EDITOR
590   Если (InActor->IsInvalidForPCG())
593     Завершает вызов без значения
597 Объявляет — const FPCGGridDescriptor PartitionActorDescriptor = InActor->GetGridDescriptor();
599 Ветка препроцессора — #if WITH_EDITOR
601   Если (InvalidPartitionActors.Contains(InActor->GetActorGuid()))
603     Вызывает InActor->SetInvalidForPCG()
604     Вызывает UE_LOGF(LogPCG, Warning, "[RegisterPartitionActor] Invalid PCG Partiton Actor '%ls' (%ls). Please delete actor to remove warning.", *InActor->GetName(), *InActor->GetPackage()->GetName())
605     Завершает вызов без значения
607   Иначе
607     Если (FGuid* FoundGuid = PartitionActorRecords.Find({ PartitionActorDescriptor, InActor->GetGridCoord()}); FoundGuid && *FoundGuid != InActor->GetActorGuid())
609       Вызывает InActor->SetInvalidForPCG()
610       Вызывает UE_LOGF(LogPCG, Warning, "[RegisterPartitionActor] Duplicate PCG Partition Actor '%ls' (%ls). Please delete actor to remove warning.", *InActor->GetName(), *InActor->GetPackage()->GetName())
611       Завершает вызов без значения
614 Объявляет — const FIntVector GridCoord = InActor->GetGridCoord();
616 Вызывает check(PartitionActorDescriptor.GetGridSize() > 0)
619 Объявляет — PCG::TUniqueScopeLock WriteLock(PartitionActorsMapLock);
621 Объявляет — TMap<FIntVector, TObjectPtr<APCGPartitionActor>>& PartitionActorsMapGrid = PartitionActorsMap.FindOrAdd(PartitionActorDescriptor);
622 Если (PartitionActorsMapGrid.Contains(GridCoord))
624   Завершает вызов без значения
627 Вызывает PartitionActorsMapGrid.Add(GridCoord, InActor)
630 Объявляет — APCGWorldActor* WorldActor = PCGSubsystem->GetPCGWorldActorForPartitionActor(InActor);
631 Если (!ensureMsgf(WorldActor, TEXT("When registering %s (Level: %s), the PCG World Actor does not exist in the world of the subsystem nor the partition actor level.\n" "This is ill-formed, make sure the PCG World Actor exists if you use PCG Partition actors."), *InActor->GetName(), InActor->GetLevel() ? *InActor->GetLevel()->GetName() : TEXT("Unknown")))
635   Завершает вызов без значения
638 Ветка препроцессора — #if WITH_EDITOR
639   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Handle move of the Use2DGrid flag for old partition actors that haven't been resaved InActor->UpdateUse2DGridIfNeeded(WorldActor->bUse2DGrid);
642   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
646 Если (!PartitionActorDescriptor.IsRuntime())
648   Объявляет — PCG::TUniqueScopeLock WriteLock(ComponentToPartitionActorsMapLock);
649   Вызывает ForAllIntersectingPartitionedExecutionSources(FBoxCenterAndExtent(InActor->GetFixedBounds()), [this, InActor, WorldActor, PartitionActorDescriptor](IPCGGraphExecutionSource* ExecutionSource) { // For each component, do the mapping if the component is generated or if the Partition Actor already has a local component // Partition Actors could have a local component while the original doesn't have a mapping if for instance a cleanup/save on the original component happened // while not saving the Partition Actors if (UPCGComponent* PCGComponent = Cast<UPCGComponent>(ExecutionSource)) { FPCGGridDescriptor ComponentGridDescriptor = PCGComponent->GetGridDescriptor(InActor->GetPCGGridSize()); if (ComponentGridDescriptor == PartitionActorDescriptor) { if (PCGComponent->bGenerated || (InActor->GetLocalComponent(PCGComponent) != nullptr)) { bool bHasUnbounded = false; PCGHiGenGrid::FSizeArray GridSizes; ensure(PCGHelpers::GetGenerationGridSizes(PCGComponent->GetGraph(), WorldActor, GridSizes, bHasUnbounded)); if (GridSizes.Contains(PartitionActorDescriptor.GetGridSize())) { // In editor we might load/create partition actors while the component is registering. Because of that, // the mapping might not already exists, even if the component is marked generated. // Make sure that this condition is only checked when we are in an editor world. const UWorld* World = GetWorld(); if ((World && World->IsGameWorld()) || !UE::GetIsEditorLoadingPackage()) { InActor->AddGraphInstance(PCGComponent); } // Either we already had a local component or one was just added if (InActor->GetLocalComponent(PCGComponent)) { // Add mapping ComponentToPartitionActorsMap.FindOrAdd(PCGComponent).Add(InActor); } } } } } })
```

<a id="sym-571545"></a>

## FPCGTrackingManager::RegisterPartitionActor::__anon62f4fbcb0802

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 650 · function

```
FPCGTrackingManager::RegisterPartitionActor::__anon62f4fbcb0802(IPCGGraphExecutionSource* ExecutionSource)
```

Лямбда AST · строки 650–686

```
649 Захват лямбды — [this, InActor, WorldActor, PartitionActorDescriptor]
654 Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(ExecutionSource))
656   Объявляет — FPCGGridDescriptor ComponentGridDescriptor = PCGComponent->GetGridDescriptor(InActor->GetPCGGridSize());
657   Если (ComponentGridDescriptor == PartitionActorDescriptor)
659     Если (PCGComponent->bGenerated || (InActor->GetLocalComponent(PCGComponent) != nullptr))
661       Объявляет — bool bHasUnbounded = false;
662       Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
663       Вызывает ensure(PCGHelpers::GetGenerationGridSizes(PCGComponent->GetGraph(), WorldActor, GridSizes, bHasUnbounded))
665       Если (GridSizes.Contains(PartitionActorDescriptor.GetGridSize()))
670         Объявляет — const UWorld* World = GetWorld();
671         Если ((World && World->IsGameWorld()) || !UE::GetIsEditorLoadingPackage())
673           Вызывает InActor->AddGraphInstance(PCGComponent)
677         Если (InActor->GetLocalComponent(PCGComponent))
680           Вызывает ComponentToPartitionActorsMap.FindOrAdd(PCGComponent).Add(InActor)
```

<a id="sym-571546"></a>

## FPCGTrackingManager::UnregisterPartitionActor

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 690 · function

```
void FPCGTrackingManager::UnregisterPartitionActor(APCGPartitionActor * Actor)
```

AST · строки 690–731

```
692 Вызывает check(Actor)
694 Ветка препроцессора — #if WITH_EDITOR
696   Если (Actor->IsInvalidForPCG())
698     Завершает вызов без значения
702 Объявляет — const FIntVector GridCoord = Actor->GetGridCoord();
703 Объявляет — const FPCGGridDescriptor GridDescriptor = Actor->GetGridDescriptor();
704 Если (!ensure(GridDescriptor.GetGridSize() > 0))
706   Завершает вызов без значения
709 Если (TMap<FIntVector, TObjectPtr<APCGPartitionActor>>* PartitionActorsMapGrid = PartitionActorsMap.Find(GridDescriptor))
711   Объявляет — PCG::TUniqueScopeLock WriteLock(PartitionActorsMapLock);
712   Вызывает PartitionActorsMapGrid->Remove(GridCoord)
716 Если (!GridDescriptor.IsRuntime())
718   Объявляет — PCG::TUniqueScopeLock WriteLock(ComponentToPartitionActorsMapLock);
719   Вызывает ForAllIntersectingPartitionedExecutionSources(FBoxCenterAndExtent(Actor->GetFixedBounds()), [this, Actor](IPCGGraphExecutionSource* ExecutionSource) { if(UPCGComponent* PCGComponent = Cast<UPCGComponent>(ExecutionSource)) { TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = ComponentToPartitionActorsMap.Find(PCGComponent); if (PartitionActorsPtr) { PartitionActorsPtr->Remove(Actor); } } })
```

<a id="sym-571547"></a>

## FPCGTrackingManager::UnregisterPartitionActor::__anon62f4fbcb0902

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 720 · function

```
FPCGTrackingManager::UnregisterPartitionActor::__anon62f4fbcb0902(IPCGGraphExecutionSource* ExecutionSource)
```

Лямбда AST · строки 720–729

```
719 Захват лямбды — [this, Actor]
721 Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(ExecutionSource))
723   Объявляет — TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = ComponentToPartitionActorsMap.Find(PCGComponent);
724   Если (PartitionActorsPtr)
726     Вызывает PartitionActorsPtr->Remove(Actor)
```

<a id="sym-571548"></a>

## FPCGTrackingManager::ForAllIntersectingPartitionActors

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 733 · function

```
void FPCGTrackingManager::ForAllIntersectingPartitionActors(const FBox & InBounds,TFunctionRef<void (APCGPartitionActor *)> InFunc) const
```

AST · строки 733–796

```
735 Если (!InBounds.IsValid)
737   Завершает вызов без значения
740 Объявляет — const bool bInBoundsAreEmpty = FMath::IsNearlyZero(InBounds.GetVolume());
742 Объявляет — auto ForAllIntersectingPartitionActorsOfGridSize = [InFunc, &InBounds, this, bInBoundsAreEmpty](const FPCGGridDescriptor& GridDescriptor) { PCG::TSharedScopeLock ReadLock(PartitionActorsMapLock); const TMap<FIntVector, TObjectPtr<APCGPartitionActor>>* PartitionActorsMapGrid = PartitionActorsMap.Find(GridDescriptor); if (!PartitionActorsMapGrid || PartitionActorsMapGrid->IsEmpty()) { return; } const FIntVector MinCellCoords = UPCGActorHelpers::GetCellCoord(InBounds.Min, GridDescriptor.GetGridSize(), GridDescriptor.Is2DGrid()); const FIntVector MaxCellCoords = UPCGActorHelpers::GetCellCoord(InBounds.Max, GridDescriptor.GetGridSize(), GridDescriptor.Is2DGrid()); for (int32 z = MinCellCoords.Z; z <= MaxCellCoords.Z; z++) { for (int32 y = MinCellCoords.Y; y <= MaxCellCoords.Y; y++) { for (int32 x = MinCellCoords.X; x <= MaxCellCoords.X; x++) { FIntVector CellCoords(x, y, z); if (const TObjectPtr<APCGPartitionActor>* ActorPtr = PartitionActorsMapGrid->Find(CellCoords)) { if (APCGPartitionActor* Actor = ActorPtr->Get()) { const FBox ActorBounds = Actor->GetFixedBounds(); // Exclude any surrounding cells which are touching this cell but not meaningfully overlapping, only if the InBounds are // not "empty" (volume > 0). If the InBounds are "empty" (just a single point), the overlap will always be zero, // so just do an intersection check. const bool bShouldProcess = bInBoundsAreEmpty ? ActorBounds.Intersect(InBounds) : !FMath::IsNearlyZero(Actor->GetFixedBounds().Overlap(InBounds).GetVolume()); if (bShouldProcess) { InFunc(Actor); } } } } } } };
785 Объявляет — TArray<FPCGGridDescriptor> GridDescriptors;
787 Объявляет — PCG::TSharedScopeLock ReadLock(PartitionActorsMapLock);
789 Вызывает PartitionActorsMap.GenerateKeyArray(GridDescriptors)
792 Перебор — for (const FPCGGridDescriptor& GridDescriptor : GridDescriptors)
794   Вызывает ForAllIntersectingPartitionActorsOfGridSize(GridDescriptor)
```

<a id="sym-571549"></a>

## FPCGTrackingManager::ForAllIntersectingPartitionActors::__anon62f4fbcb0a02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 743 · function

```
FPCGTrackingManager::ForAllIntersectingPartitionActors::__anon62f4fbcb0a02(const FPCGGridDescriptor& GridDescriptor)
```

Лямбда AST · строки 743–783

```
742 Захват лямбды — [InFunc, &InBounds, this, bInBoundsAreEmpty]
744 Объявляет — PCG::TSharedScopeLock ReadLock(PartitionActorsMapLock);
746 Объявляет — const TMap<FIntVector, TObjectPtr<APCGPartitionActor>>* PartitionActorsMapGrid = PartitionActorsMap.Find(GridDescriptor);
747 Если (!PartitionActorsMapGrid || PartitionActorsMapGrid->IsEmpty())
749   Завершает вызов без значения
752 Объявляет — const FIntVector MinCellCoords = UPCGActorHelpers::GetCellCoord(InBounds.Min, GridDescriptor.GetGridSize(), GridDescriptor.Is2DGrid());
753 Объявляет — const FIntVector MaxCellCoords = UPCGActorHelpers::GetCellCoord(InBounds.Max, GridDescriptor.GetGridSize(), GridDescriptor.Is2DGrid());
755 Цикл — for (int32 z = MinCellCoords.Z; z <= MaxCellCoords.Z; z++)
757   Цикл — for (int32 y = MinCellCoords.Y; y <= MaxCellCoords.Y; y++)
759     Цикл — for (int32 x = MinCellCoords.X; x <= MaxCellCoords.X; x++)
761       Объявляет — FIntVector CellCoords(x, y, z);
762       Если (const TObjectPtr<APCGPartitionActor>* ActorPtr = PartitionActorsMapGrid->Find(CellCoords))
764         Если (APCGPartitionActor* Actor = ActorPtr->Get())
766           Объявляет — const FBox ActorBounds = Actor->GetFixedBounds();
770           Объявляет — const bool bShouldProcess = bInBoundsAreEmpty ? ActorBounds.Intersect(InBounds) : !FMath::IsNearlyZero(Actor->GetFixedBounds().Overlap(InBounds).GetVolume());
774           Если (bShouldProcess)
776             Вызывает InFunc(Actor)
```

<a id="sym-571550"></a>

## FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 798 · function

```
void FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor(UPCGComponent * InComponent,bool bInChangeGraphInstances)
```

AST · строки 798–891

```
800 Если (!PCGSubsystem->IsInitialized())
802   Завершает вызов без значения
805 Вызывает check(InComponent)
808 Объявляет — const bool bChangeGraphInstances = bInChangeGraphInstances && !UE::GetIsEditorLoadingPackage();
810 Если (!InComponent->GetGraph())
812   Завершает вызов без значения
816 Объявляет — FBox Bounds = PartitionedOctree.GetBounds(InComponent);
818 Если (!Bounds.IsValid)
820   Завершает вызов без значения
823 Если (const APCGWorldActor* WorldActor = PCGSubsystem->GetPCGWorldActor())
825   Объявляет — bool bHasUnbounded = false;
826   Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
827   Вызывает ensure(PCGHelpers::GetGenerationGridSizes(InComponent->GetGraph(), WorldActor, GridSizes, bHasUnbounded))
829   Объявляет — TSet<FPCGGridDescriptor> GridDescriptors;
830   Вызывает Algo::Transform(GridSizes, GridDescriptors, [InComponent](uint32 GridSize) { return InComponent->GetGridDescriptor(GridSize); })
835   Объявляет — auto UpdateMapping = [this, InComponent, &Bounds, WorldActor, &GridDescriptors, bChangeGraphInstances]() { TSet<TObjectPtr<APCGPartitionActor>> RemovedActors; { PCG::TUniqueScopeLock WriteLock(ComponentToPartitionActorsMapLock); TSet<TObjectPtr<APCGPartitionActor>>& PartitionActors = ComponentToPartitionActorsMap.FindOrAdd(InComponent); TSet<TObjectPtr<APCGPartitionActor>> NewMapping; ForAllIntersectingPartitionActors(Bounds, [&NewMapping, InComponent, WorldActor, &GridDescriptors, bChangeGraphInstances](APCGPartitionActor* Actor) { if (!Actor) { return; } // Only add a graph instance to partition actors with compatible Grid Descriptors if (GridDescriptors.Contains(Actor->GetGridDescriptor())) { if (bChangeGraphInstances) { Actor->AddGraphInstance(InComponent); } // Either we already had a local component or one was just added if (Actor->GetLocalComponent(InComponent)) { NewMapping.Add(Actor); } } }); // Find the ones that were removed RemovedActors = PartitionActors.Difference(NewMapping); PartitionActors = MoveTemp(NewMapping); } // Here we can only remove graph instances if bChangeGraphInstances, which means in some edge cases // we might have Partition Actors that have a PCG Component which is no longer linked to the original component. // Those need to be manually cleaned up if (bChangeGraphInstances) { // No need to be locked to do this. for (APCGPartitionActor* RemovedActor : RemovedActors) { if (RemovedActor) { RemovedActor->RemoveGraphInstance(InComponent); } } } };
889   Вызывает UpdateMapping()
```

<a id="sym-571551"></a>

## FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor::__anon62f4fbcb0b02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 831 · function

```
FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor::__anon62f4fbcb0b02(uint32 GridSize)
```

Лямбда AST · строки 831–833

```
830 Захват лямбды — [InComponent]
832 Возвращает InComponent->GetGridDescriptor(GridSize)
```

<a id="sym-571552"></a>

## FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor::__anon62f4fbcb0c02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 836 · function

```
FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor::__anon62f4fbcb0c02()
```

Лямбда AST · строки 836–887

```
835 Захват лямбды — [this, InComponent, &Bounds, WorldActor, &GridDescriptors, bChangeGraphInstances]
837 Объявляет — TSet<TObjectPtr<APCGPartitionActor>> RemovedActors;
840 Объявляет — PCG::TUniqueScopeLock WriteLock(ComponentToPartitionActorsMapLock);
841 Объявляет — TSet<TObjectPtr<APCGPartitionActor>>& PartitionActors = ComponentToPartitionActorsMap.FindOrAdd(InComponent);
843 Объявляет — TSet<TObjectPtr<APCGPartitionActor>> NewMapping;
844 Вызывает ForAllIntersectingPartitionActors(Bounds, [&NewMapping, InComponent, WorldActor, &GridDescriptors, bChangeGraphInstances](APCGPartitionActor* Actor) { if (!Actor) { return; } // Only add a graph instance to partition actors with compatible Grid Descriptors if (GridDescriptors.Contains(Actor->GetGridDescriptor())) { if (bChangeGraphInstances) { Actor->AddGraphInstance(InComponent); } // Either we already had a local component or one was just added if (Actor->GetLocalComponent(InComponent)) { NewMapping.Add(Actor); } } })
868 Записывает в RemovedActors значение PartitionActors.Difference(NewMapping)
870 Записывает в PartitionActors значение MoveTemp(NewMapping)
876 Если (bChangeGraphInstances)
879   Перебор — for (APCGPartitionActor* RemovedActor : RemovedActors)
881     Если (RemovedActor)
883       Вызывает RemovedActor->RemoveGraphInstance(InComponent)
```

<a id="sym-571553"></a>

## FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor::__anon62f4fbcb0c02::__anon62f4fbcb0d02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 845 · function

```
FPCGTrackingManager::UpdateMappingPCGComponentPartitionActor::__anon62f4fbcb0c02::__anon62f4fbcb0d02(APCGPartitionActor* Actor)
```

Лямбда AST · строки 845–865

```
844 Захват лямбды — [&NewMapping, InComponent, WorldActor, &GridDescriptors, bChangeGraphInstances]
846 Если (!Actor)
848   Завершает вызов без значения
852 Если (GridDescriptors.Contains(Actor->GetGridDescriptor()))
854   Если (bChangeGraphInstances)
856     Вызывает Actor->AddGraphInstance(InComponent)
860   Если (Actor->GetLocalComponent(InComponent))
862     Вызывает NewMapping.Add(Actor)
```

<a id="sym-571554"></a>

## FPCGTrackingManager::GetPCGComponentPartitionActorMappings

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 893 · function

```
TSet<TObjectPtr<APCGPartitionActor>> FPCGTrackingManager::GetPCGComponentPartitionActorMappings(UPCGComponent * InComponent) const
```

AST · строки 893–901

```
895 Если (const TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = ComponentToPartitionActorsMap.Find(InComponent))
897   Возвращает *PartitionActorsPtr
900 Возвращает TSet<TObjectPtr<APCGPartitionActor>>()
```

<a id="sym-571555"></a>

## FPCGTrackingManager::DeleteMappingPCGComponentPartitionActor

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 903 · function

```
void FPCGTrackingManager::DeleteMappingPCGComponentPartitionActor(UPCGComponent * InComponent)
```

AST · строки 903–928

```
905 Вызывает check(InComponent)
907 Если (!InComponent->IsPartitioned())
909   Завершает вызов без значения
912 Объявляет — auto DeleteMapping = [this, InComponent](TMap<const UPCGComponent*, TSet<TObjectPtr<APCGPartitionActor>>>& Map, PCG::FSharedLock& Lock) { PCG::TUniqueScopeLock WriteLock(Lock); if (TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = Map.Find(InComponent)) { for (APCGPartitionActor* Actor : *PartitionActorsPtr) { Actor->RemoveGraphInstance(InComponent); } PartitionActorsPtr->Empty(); } };
927 Вызывает DeleteMapping(ComponentToPartitionActorsMap, ComponentToPartitionActorsMapLock)
```

<a id="sym-571556"></a>

## FPCGTrackingManager::DeleteMappingPCGComponentPartitionActor::__anon62f4fbcb0e02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 913 · function

```
FPCGTrackingManager::DeleteMappingPCGComponentPartitionActor::__anon62f4fbcb0e02(TMap<const UPCGComponent*, TSet<TObjectPtr<APCGPartitionActor>>>& Map, PCG::FSharedLock& Lock)
```

Лямбда AST · строки 913–925

```
912 Захват лямбды — [this, InComponent]
914 Объявляет — PCG::TUniqueScopeLock WriteLock(Lock);
916 Если (TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = Map.Find(InComponent))
918   Перебор — for (APCGPartitionActor* Actor : *PartitionActorsPtr)
920     Вызывает Actor->RemoveGraphInstance(InComponent)
923   Вызывает PartitionActorsPtr->Empty()
```

<a id="sym-571557"></a>

## FPCGTrackingManager::IsExecutionSourceRegistered

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 930 · function

```
bool FPCGTrackingManager::IsExecutionSourceRegistered(const IPCGGraphExecutionSource * InExecutionSource) const
```

AST · строки 930–933

```
932 Возвращает PartitionedOctree.Contains(InExecutionSource) || NonPartitionedOctree.Contains(InExecutionSource)
```

<a id="sym-571558"></a>

## FPCGTrackingManager::AnyRuntimeGenExecutionSourcesExist

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 935 · function

```
bool FPCGTrackingManager::AnyRuntimeGenExecutionSourcesExist() const
```

AST · строки 935–954

```
937 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : PartitionedOctree.GetAllExecutionSources())
939   Если (ExecutionSource && ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
941     Возвращает true
945 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : NonPartitionedOctree.GetAllExecutionSources())
947   Если (ExecutionSource && ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
949     Возвращает true
953 Возвращает false
```

<a id="sym-571559"></a>

## FPCGTrackingManager::GetAllRegisteredPartitionedExecutionSources

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 956 · function

```
TSet<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllRegisteredPartitionedExecutionSources() const
```

Возвращает результат PartitionedOctree.GetAllExecutionSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 956–959

```
958 Возвращает PartitionedOctree.GetAllExecutionSources()
```

<a id="sym-571560"></a>

## FPCGTrackingManager::GetAllRegisteredNonPartitionedExecutionSources

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 961 · function

```
TSet<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllRegisteredNonPartitionedExecutionSources() const
```

Возвращает результат NonPartitionedOctree.GetAllExecutionSources без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–964

```
963 Возвращает NonPartitionedOctree.GetAllExecutionSources()
```

<a id="sym-571561"></a>

## FPCGTrackingManager::GetAllRegisteredExecutionSources

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 966 · function

```
TSet<IPCGGraphExecutionSource * > FPCGTrackingManager::GetAllRegisteredExecutionSources() const
```

AST · строки 966–971

```
968 Объявляет — TSet<IPCGGraphExecutionSource*> Res = GetAllRegisteredPartitionedExecutionSources();
969 Вызывает Res.Append(GetAllRegisteredNonPartitionedExecutionSources())
970 Возвращает Res
```

<a id="sym-571562"></a>

## FPCGTrackingManager::GetLocalComponent

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 973 · function

```
UPCGComponent * FPCGTrackingManager::GetLocalComponent(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords,const UPCGComponent * InOriginalComponent) const
```

AST · строки 973–987

```
975 Объявляет — PCG::TSharedScopeLock ReadLock(PartitionActorsMapLock);
977 Если (const TMap<FIntVector, TObjectPtr<APCGPartitionActor>>* PartitionActorsOnGrid = PartitionActorsMap.Find(GridDescriptor))
979   Объявляет — const TObjectPtr<APCGPartitionActor>* PartitionActor = PartitionActorsOnGrid->Find(CellCoords);
980   Если (PartitionActor && *PartitionActor)
982     Возвращает (*PartitionActor)->GetLocalComponent(InOriginalComponent)
986 Возвращает nullptr
```

<a id="sym-571563"></a>

## FPCGTrackingManager::GetPartitionActor

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 989 · function

```
APCGPartitionActor * FPCGTrackingManager::GetPartitionActor(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords) const
```

AST · строки 989–1000

```
991 Объявляет — PCG::TSharedScopeLock ReadLock(PartitionActorsMapLock);
993 Если (const TMap<FIntVector, TObjectPtr<APCGPartitionActor>>* PartitionActorsOnGrid = PartitionActorsMap.Find(GridDescriptor))
995   Объявляет — const TObjectPtr<APCGPartitionActor>* PartitionActor = PartitionActorsOnGrid->Find(CellCoords);
996   Возвращает PartitionActor ? *PartitionActor : nullptr
999 Возвращает nullptr
```

<a id="sym-571564"></a>

## FPCGTrackingManager::DoesPartitionActorRecordExist

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1003 · function

```
bool FPCGTrackingManager::DoesPartitionActorRecordExist(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords) const
```

AST · строки 1003–1012

```
1006 Если (PartitionActorRecords.Contains({ GridDescriptor, GridCoords }))
1008   Возвращает true
1011 Возвращает false
```

<a id="sym-571565"></a>

## FPCGTrackingManager::RegisterTracking

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1014 · function

```
void FPCGTrackingManager::RegisterTracking(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 1014–1028

```
1016 Если (!PCGTrackingManager::IsValidOriginalExecutionSource(InExecutionSource))
1018   Завершает вызов без значения
1021 Объявляет — UWorld* World = GetWorld();
1022 Вызывает check(World)
1025 Вызывает AlwaysTrackedKeysToExecutionSourcesMap.FindOrAdd(FPCGSelectionKey(EPCGActorFilter::Self)).Add(InExecutionSource)
1027 Вызывает UpdateTracking(InExecutionSource)
```

<a id="sym-571566"></a>

## FPCGTrackingManager::UpdateTracking

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1030 · function

```
void FPCGTrackingManager::UpdateTracking(IPCGGraphExecutionSource * InExecutionSource,const TArray<FPCGSelectionKey> * ChangedKeys)
```

AST · строки 1030–1083

```
1032 Если (!PCGTrackingManager::IsValidOriginalExecutionSource(InExecutionSource))
1034   Завершает вызов без значения
1037 Объявляет — UWorld* World = GetWorld();
1038 Вызывает check(World)
1041 Объявляет — TArray<FPCGSelectionKey> AllKeys;
1042 Если (ChangedKeys == nullptr)
1044   Записывает в AllKeys значение InExecutionSource->GetExecutionState().GatherTrackingKeys()
1045   Записывает в ChangedKeys значение &AllKeys
1048 Вызывает check(ChangedKeys)
1050 Объявляет — auto RemoveFromMap = [InExecutionSource](TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap, const FPCGSelectionKey& InKey) { if (TSet<IPCGGraphExecutionSource*>* ExecutionSources = InMap.Find(InKey)) { ExecutionSources->Remove(InExecutionSource); if (ExecutionSources->IsEmpty()) { InMap.Remove(InKey); } } };
1062 Перебор — for (const FPCGSelectionKey& Key : *ChangedKeys)
1065   Объявляет — bool bShouldBeCulled = false;
1066   Если (!InExecutionSource->GetExecutionState().IsKeyTrackedAndCulled(Key, bShouldBeCulled))
1069     Вызывает RemoveFromMap(CulledTrackedKeysToExecutionSourcesMap, Key)
1070     Вызывает RemoveFromMap(AlwaysTrackedKeysToExecutionSourcesMap, Key)
1072   Иначе
1072     Если (bShouldBeCulled)
1074       Вызывает RemoveFromMap(AlwaysTrackedKeysToExecutionSourcesMap, Key)
1075       Вызывает CulledTrackedKeysToExecutionSourcesMap.FindOrAdd(Key).Add(InExecutionSource)
1077     Иначе
1079       Вызывает RemoveFromMap(CulledTrackedKeysToExecutionSourcesMap, Key)
1080       Вызывает AlwaysTrackedKeysToExecutionSourcesMap.FindOrAdd(Key).Add(InExecutionSource)
```

<a id="sym-571567"></a>

## FPCGTrackingManager::UpdateTracking::__anon62f4fbcb0f02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1051 · function

```
FPCGTrackingManager::UpdateTracking::__anon62f4fbcb0f02(TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap, const FPCGSelectionKey& InKey)
```

Лямбда AST · строки 1051–1060

```
1050 Захват лямбды — [InExecutionSource]
1052 Если (TSet<IPCGGraphExecutionSource*>* ExecutionSources = InMap.Find(InKey))
1054   Вызывает ExecutionSources->Remove(InExecutionSource)
1055   Если (ExecutionSources->IsEmpty())
1057     Вызывает InMap.Remove(InKey)
```

<a id="sym-571568"></a>

## FPCGTrackingManager::RemapTracking

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1085 · function

```
void FPCGTrackingManager::RemapTracking(const IPCGGraphExecutionSource * InOldExecutionSource,IPCGGraphExecutionSource * InNewExecutionSource)
```

AST · строки 1085–1110

```
1087 Объявляет — const FObjectKey OldKey = Cast<UObject>(InOldExecutionSource);
1088 Объявляет — const FObjectKey NewKey = Cast<UObject>(InNewExecutionSource);
1091 Если (ExecutionSourcesToDependencyMap.Contains(OldKey))
1093   Объявляет — TArray<FObjectKey> Temp;
1094   Вызывает ExecutionSourcesToDependencyMap.RemoveAndCopyValue(OldKey, Temp)
1095   Вызывает ExecutionSourcesToDependencyMap.Emplace(NewKey, std::move(Temp))
1099 Перебор — for (TPair<FObjectKey, TArray<FObjectKey>>& It : ExecutionSourcesToDependencyMap)
1101   Вызывает It.Value.RemoveSwap(OldKey)
1105 Объявляет — const bool bFoundExecutionSource = UnregisterTracking(InOldExecutionSource);
1106 Если (bFoundExecutionSource)
1108   Вызывает RegisterTracking(InNewExecutionSource)
```

<a id="sym-571569"></a>

## FPCGTrackingManager::UnregisterTracking

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1112 · function

```
bool FPCGTrackingManager::UnregisterTracking(const IPCGGraphExecutionSource * InExecutionSource,const TSet<FPCGSelectionKey> * OptionalKeysToUntrack)
```

AST · строки 1112–1173

```
1114 Если (!InExecutionSource)
1116   Возвращает false
1119 Объявляет — bool bExecutionSourceFound = false;
1121 Объявляет — TSet<FPCGSelectionKey> KeysToRemove;
1122 Объявляет — auto RemoveAllFromMap = [InExecutionSource, &KeysToRemove, &bExecutionSourceFound](TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap) { for (auto& It : InMap) { if (It.Value.Remove(InExecutionSource) > 0) { bExecutionSourceFound = true; if (It.Value.IsEmpty()) { KeysToRemove.Add(It.Key); } } } };
1137 Объявляет — auto RemoveKeysFromMap = [InExecutionSource, &KeysToRemove, &bExecutionSourceFound](TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap, const TSet<FPCGSelectionKey>& SetToIterateOn) { for (const FPCGSelectionKey& KeyIt : SetToIterateOn) { if (TSet<IPCGGraphExecutionSource*>* ExecutionSourceSetPtr = InMap.Find(KeyIt)) { if (ExecutionSourceSetPtr->Remove(InExecutionSource) > 0) { bExecutionSourceFound = true; if (ExecutionSourceSetPtr->IsEmpty()) { KeysToRemove.Add(KeyIt); } } } } };
1155 Если (OptionalKeysToUntrack)
1157   Вызывает RemoveKeysFromMap(CulledTrackedKeysToExecutionSourcesMap, *OptionalKeysToUntrack)
1158   Вызывает RemoveKeysFromMap(AlwaysTrackedKeysToExecutionSourcesMap, *OptionalKeysToUntrack)
1160 Иначе
1162   Вызывает RemoveAllFromMap(CulledTrackedKeysToExecutionSourcesMap)
1163   Вызывает RemoveAllFromMap(AlwaysTrackedKeysToExecutionSourcesMap)
1166 Перебор — for (const FPCGSelectionKey& Key : KeysToRemove)
1168   Вызывает CulledTrackedKeysToExecutionSourcesMap.Remove(Key)
1169   Вызывает AlwaysTrackedKeysToExecutionSourcesMap.Remove(Key)
1172 Возвращает bExecutionSourceFound
```

<a id="sym-571570"></a>

## FPCGTrackingManager::UnregisterTracking::__anon62f4fbcb1002

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1123 · function

```
FPCGTrackingManager::UnregisterTracking::__anon62f4fbcb1002(TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap)
```

Лямбда AST · строки 1123–1135

```
1122 Захват лямбды — [InExecutionSource, &KeysToRemove, &bExecutionSourceFound]
1124 Перебор — for (auto& It : InMap)
1126   Если (It.Value.Remove(InExecutionSource) > 0)
1128     Записывает в bExecutionSourceFound значение true
1129     Если (It.Value.IsEmpty())
1131       Вызывает KeysToRemove.Add(It.Key)
```

<a id="sym-571571"></a>

## FPCGTrackingManager::UnregisterTracking::__anon62f4fbcb1102

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1138 · function

```
FPCGTrackingManager::UnregisterTracking::__anon62f4fbcb1102(TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap, const TSet<FPCGSelectionKey>& SetToIterateOn)
```

Лямбда AST · строки 1138–1153

```
1137 Захват лямбды — [InExecutionSource, &KeysToRemove, &bExecutionSourceFound]
1139 Перебор — for (const FPCGSelectionKey& KeyIt : SetToIterateOn)
1141   Если (TSet<IPCGGraphExecutionSource*>* ExecutionSourceSetPtr = InMap.Find(KeyIt))
1143     Если (ExecutionSourceSetPtr->Remove(InExecutionSource) > 0)
1145       Записывает в bExecutionSourceFound значение true
1146       Если (ExecutionSourceSetPtr->IsEmpty())
1148         Вызывает KeysToRemove.Add(KeyIt)
```

<a id="sym-571572"></a>

## FPCGTrackingManager::UnregisterTracking

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1175 · function

```
bool FPCGTrackingManager::UnregisterTracking(const IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 1175–1183

```
1177 Если (!InExecutionSource)
1179   Возвращает false
1182 Возвращает UnregisterTracking(InExecutionSource, nullptr)
```

<a id="sym-571573"></a>

## FPCGTrackingManager::IsKeyTracked

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1185 · function

```
bool FPCGTrackingManager::IsKeyTracked(const FPCGSelectionKey & InKey) const
```

AST · строки 1185–1188

```
1187 Возвращает CulledTrackedKeysToExecutionSourcesMap.Contains(InKey) || AlwaysTrackedKeysToExecutionSourcesMap.Contains(InKey)
```

<a id="sym-571574"></a>

## FPCGTrackingManager::ForEachTrackedKey

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1190 · function

```
void FPCGTrackingManager::ForEachTrackedKey(TFunctionRef<bool (const FPCGSelectionKey &,const TSet<IPCGGraphExecutionSource * > &)> InCallback) const
```

AST · строки 1190–1207

```
1192 Перебор — for (const auto& KeyValuePair : CulledTrackedKeysToExecutionSourcesMap)
1194   Если (!InCallback(KeyValuePair.Key, KeyValuePair.Value))
1196     Завершает вызов без значения
1200 Перебор — for (const auto& KeyValuePair : AlwaysTrackedKeysToExecutionSourcesMap)
1202   Если (!InCallback(KeyValuePair.Key, KeyValuePair.Value))
1204     Завершает вызов без значения
```

<a id="sym-571575"></a>

## FPCGTrackingManager::ResetPartitionActorsMap

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1209 · function

```
void FPCGTrackingManager::ResetPartitionActorsMap()
```

AST · строки 1209–1213

```
1211 Объявляет — PCG::TUniqueScopeLock WriteLock(PartitionActorsMapLock);
1212 Вызывает PartitionActorsMap.Empty()
```

<a id="sym-571576"></a>

## FPCGTrackingManager::RemoveExecutionSourceDependency

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1215 · function

```
bool FPCGTrackingManager::RemoveExecutionSourceDependency(const IPCGGraphExecutionSource * InOriginatingExecutionSource,const IPCGGraphExecutionSource * InDependentExecutionSource)
```

AST · строки 1215–1237

```
1217 Объявляет — const UObject* OriginatingObject = Cast<UObject>(InOriginatingExecutionSource);
1218 Объявляет — const UObject* DependentObject = Cast<UObject>(InDependentExecutionSource);
1219 Если (OriginatingObject && DependentObject)
1221   Если (TArray<FObjectKey>* Dependencies = ExecutionSourcesToDependencyMap.Find(DependentObject))
1223     Вызывает Dependencies->RemoveSwap(OriginatingObject)
1224     Если (Dependencies->IsEmpty())
1226       Вызывает ExecutionSourcesToDependencyMap.Remove(DependentObject)
1227       Возвращает true
1229     Иначе
1231       Возвращает false
1236 Возвращает true
```

<a id="sym-571577"></a>

## FPCGTrackingManager::IsTracking

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1239 · function

```
bool FPCGTrackingManager::IsTracking() const
```

AST · строки 1239–1247

```
1241 Если (IsRunningCommandlet())
1243   Возвращает false
1246 Возвращает !CulledTrackedKeysToExecutionSourcesMap.IsEmpty() || !AlwaysTrackedKeysToExecutionSourcesMap.IsEmpty()
```

<a id="sym-571578"></a>

## FPCGTrackingManager::RegisterDelegates

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1249 · function

```
void FPCGTrackingManager::RegisterDelegates()
```

AST · строки 1249–1263

```
1251 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FPCGTrackingManager::OnObjectPropertyChanged)
1252 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddRaw(this, &FPCGTrackingManager::OnPackageReloaded)
1254 Объявляет — UWorld* World = GetWorld();
1255 Вызывает check(World)
1258 Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
1260   Вызывает WorldPartition->OnActorDescInstanceAddedEvent.AddRaw(this, &FPCGTrackingManager::OnActorDescInstanceAdded)
1261   Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.AddRaw(this, &FPCGTrackingManager::OnActorDescInstanceRemoved)
```

<a id="sym-571579"></a>

## FPCGTrackingManager::UnregisterDelegates

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1265 · function

```
void FPCGTrackingManager::UnregisterDelegates()
```

AST · строки 1265–1281

```
1267 Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
1268 Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
1269 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
1270 Вызывает FCoreUObjectDelegates::OnObjectModified.RemoveAll(this)
1271 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
1273 Объявляет — UWorld* World = GetWorld();
1274 Вызывает check(World)
1276 Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
1278   Вызывает WorldPartition->OnActorDescInstanceAddedEvent.RemoveAll(this)
1279   Вызывает WorldPartition->OnActorDescInstanceRemovedEvent.RemoveAll(this)
```

<a id="sym-571580"></a>

## FPCGTrackingManager::OnPackageReloaded

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1283 · function

```
void FPCGTrackingManager::OnPackageReloaded(const EPackageReloadPhase InPackageReloadPhase,FPackageReloadedEvent * InPackageReloadedEvent)
```

AST · строки 1283–1328

```
1285 Если (InPackageReloadPhase == EPackageReloadPhase::PrePackageFixup)
1287   Перебор — for (const auto& RepointedObjectPair : InPackageReloadedEvent->GetRepointedObjects())
1289     Если (RepointedObjectPair.Key && RepointedObjectPair.Key->IsAsset() && RepointedObjectPair.Key->IsA<UPCGGraphInterface>())
1291       Вызывает ForEachObjectOfClass(UPCGGraphInstance::StaticClass(), [OldGraphInterface = RepointedObjectPair.Key](UObject* InObj) { if (UPCGGraphInstance* GraphInstance = Cast<UPCGGraphInstance>(InObj); GraphInstance && GraphInstance->Graph == OldGraphInterface) { GraphInstance->TeardownCallbacks(); } })
1301 Иначе
1301   Если (InPackageReloadPhase == EPackageReloadPhase::PostPackageFixup)
1303     Объявляет — TSet<UPCGGraphInstance*> GraphInstancesToRefresh;
1305     Перебор — for (const auto& RepointedObjectPair : InPackageReloadedEvent->GetRepointedObjects())
1307       Если (RepointedObjectPair.Value && RepointedObjectPair.Value->IsAsset() && RepointedObjectPair.Value->IsA<UPCGGraphInterface>())
1309         Вызывает ForEachObjectOfClass(UPCGGraphInstance::StaticClass(), [&GraphInstancesToRefresh, NewGraphInterface = RepointedObjectPair.Value](UObject* InObj) { if (UPCGGraphInstance* GraphInstance = Cast<UPCGGraphInstance>(InObj); GraphInstance && GraphInstance->Graph == NewGraphInterface) { GraphInstancesToRefresh.Add(GraphInstance); } })
1319     Перебор — for (UPCGGraphInstance* GraphInstance : GraphInstancesToRefresh)
1321       Если (GraphInstance)
1323         Вызывает GraphInstance->SetupCallbacks()
1324         Вызывает GraphInstance->OnGraphParametersChanged(EPCGGraphParameterEvent::GraphChanged, NAME_None)
```

<a id="sym-571581"></a>

## FPCGTrackingManager::OnPackageReloaded::__anon62f4fbcb1202

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1292 · function

```
FPCGTrackingManager::OnPackageReloaded::__anon62f4fbcb1202(UObject* InObj)
```

Лямбда AST · строки 1292–1297

```
1291 Захват лямбды — [OldGraphInterface = RepointedObjectPair.Key]
1293 Если (UPCGGraphInstance* GraphInstance = Cast<UPCGGraphInstance>(InObj); GraphInstance && GraphInstance->Graph == OldGraphInterface)
1295   Вызывает GraphInstance->TeardownCallbacks()
```

<a id="sym-571582"></a>

## FPCGTrackingManager::OnPackageReloaded::__anon62f4fbcb1302

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1310 · function

```
FPCGTrackingManager::OnPackageReloaded::__anon62f4fbcb1302(UObject* InObj)
```

Лямбда AST · строки 1310–1315

```
1309 Захват лямбды — [&GraphInstancesToRefresh, NewGraphInterface = RepointedObjectPair.Value]
1311 Если (UPCGGraphInstance* GraphInstance = Cast<UPCGGraphInstance>(InObj); GraphInstance && GraphInstance->Graph == NewGraphInterface)
1313   Вызывает GraphInstancesToRefresh.Add(GraphInstance)
```

<a id="sym-571583"></a>

## FPCGTrackingManager::OnActorDescInstanceAdded

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1330 · function

```
void FPCGTrackingManager::OnActorDescInstanceAdded(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 1330–1341

```
1332 Если (InActorDescInstance->GetActorNativeClass()->IsChildOf(APCGPartitionActor::StaticClass()))
1334   Объявляет — const FPCGPartitionActorDesc* ActorDesc = static_cast<const FPCGPartitionActorDesc*>(InActorDescInstance->GetActorDesc());
1335   Объявляет — FPCGGridCellDescriptor PartitionActorRecord = { ActorDesc->GetGridDescriptor(InActorDescInstance), FIntVector3(ActorDesc->GridIndexX, ActorDesc->GridIndexY, ActorDesc->GridIndexZ)};
1336   Если (!PartitionActorRecords.Contains(PartitionActorRecord))
1338     Вызывает PartitionActorRecords.Add(MoveTemp(PartitionActorRecord), ActorDesc->GetGuid())
```

<a id="sym-571584"></a>

## FPCGTrackingManager::OnActorDescInstanceRemoved

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1343 · function

```
void FPCGTrackingManager::OnActorDescInstanceRemoved(FWorldPartitionActorDescInstance * InActorDescInstance)
```

AST · строки 1343–1354

```
1345 Если (InActorDescInstance->GetActorNativeClass()->IsChildOf(APCGPartitionActor::StaticClass()))
1347   Объявляет — const FPCGPartitionActorDesc* ActorDesc = static_cast<const FPCGPartitionActorDesc*>(InActorDescInstance->GetActorDesc());
1348   Объявляет — FPCGGridCellDescriptor PartitionActorRecord = { ActorDesc->GetGridDescriptor(InActorDescInstance), FIntVector3(ActorDesc->GridIndexX, ActorDesc->GridIndexY, ActorDesc->GridIndexZ)};
1349   Если (FGuid* FoundGuid = PartitionActorRecords.Find(PartitionActorRecord); FoundGuid && *FoundGuid == InActorDescInstance->GetGuid())
1351     Вызывает PartitionActorRecords.Remove(PartitionActorRecord)
```

<a id="sym-571585"></a>

## FPCGTrackingManager::BuildPartitionActorRecords

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1356 · function

```
void FPCGTrackingManager::BuildPartitionActorRecords(APCGWorldActor * PCGWorldActor,UWorldPartition * WorldPartition,TMap<FPCGGridCellDescriptor,FGuid> & OutPartitionActorRecords,TSet<FGuid> & OutInvalidPartitionActors)
```

AST с фрагментами · строки 1356–1389

```
1358 Вызывает check(WorldPartition)
1360 Вызывает FWorldPartitionHelpers::ForEachActorDescInstance<APCGPartitionActor>(WorldPartition, [PCGWorldActor, &OutPartitionActorRecords, &OutInvalidPartitionActors](const FWorldPartitionActorDescInstance* InActorDescInstance) { const FPCGPartitionActorDesc* ActorDesc = static_cast<const FPCGPartitionActorDesc*>(InActorDescInstance->GetActorDesc()); // Fixup data if (ActorDesc->bRequiresUse2DGridFixup && PCGWorldActor) { FPCGPartitionActorDesc* NonConstActorDesc = const_cast<FPCGPartitionActorDesc*>(ActorDesc); PRAGMA_DISABLE_DEPRECATION_WARNINGS NonConstActorDesc->bUse2DGrid = PCGWorldActor->bUse2DGrid; PRAGMA_ENABLE_DEPRECATION_WARNINGS NonConstActorDesc->bRequiresUse2DGridFixup = false; } // Add to invalid list if we couldn't properly fixup or if it was already marked invalid if (ActorDesc->bInvalid) { OutInvalidPartitionActors.Add(ActorDesc->GetGuid()); } else // Add to existing valid PCG Partition actors { FPCGGridCellDescriptor PartitionActorRecord = { ActorDesc->GetGridDescriptor(InActorDescInstance), FIntVector3(ActorDesc->GridIndexX, ActorDesc->GridIndexY, ActorDesc->GridIndexZ)}; if (!OutPartitionActorRecords.Contains(PartitionActorRecord)) { OutPartitionActorRecords.Add(MoveTemp(PartitionActorRecord), ActorDesc->GetGuid()); } } return true; })
```

<a id="sym-571586"></a>

## FPCGTrackingManager::BuildPartitionActorRecords::__anon62f4fbcb1402

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1361 · function

```
FPCGTrackingManager::BuildPartitionActorRecords::__anon62f4fbcb1402(const FWorldPartitionActorDescInstance* InActorDescInstance)
```

Лямбда AST с фрагментами · строки 1361–1388

```
1360 Захват лямбды — [PCGWorldActor, &OutPartitionActorRecords, &OutInvalidPartitionActors]
1362 Объявляет — const FPCGPartitionActorDesc* ActorDesc = static_cast<const FPCGPartitionActorDesc*>(InActorDescInstance->GetActorDesc());
1365 Если (ActorDesc->bRequiresUse2DGridFixup && PCGWorldActor)
1367   Объявляет — FPCGPartitionActorDesc* NonConstActorDesc = const_cast<FPCGPartitionActorDesc*>(ActorDesc);
1368   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS NonConstActorDesc->bUse2DGrid = PCGWorldActor->bUse2DGrid;
1370   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NonConstActorDesc->bRequiresUse2DGridFixup = false;
1375 Если (ActorDesc->bInvalid)
1377   Вызывает OutInvalidPartitionActors.Add(ActorDesc->GetGuid())
1379 Иначе
1381   Объявляет — FPCGGridCellDescriptor PartitionActorRecord = { ActorDesc->GetGridDescriptor(InActorDescInstance), FIntVector3(ActorDesc->GridIndexX, ActorDesc->GridIndexY, ActorDesc->GridIndexZ)};
1382   Если (!OutPartitionActorRecords.Contains(PartitionActorRecord))
1384     Вызывает OutPartitionActorRecords.Add(MoveTemp(PartitionActorRecord), ActorDesc->GetGuid())
1387 Возвращает true
```

<a id="sym-571587"></a>

## FPCGTrackingManager::BuildPartitionActorRecords

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1391 · function

```
void FPCGTrackingManager::BuildPartitionActorRecords()
```

AST · строки 1391–1402

```
1393 Объявляет — UWorld* World = GetWorld();
1394 Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
1396   Объявляет — APCGWorldActor* PCGWorldActor = PCGSubsystem->FindPCGWorldActor();
1398   Вызывает InvalidPartitionActors.Empty()
1399   Вызывает PartitionActorRecords.Empty()
1400   Вызывает BuildPartitionActorRecords(PCGWorldActor, WorldPartition, PartitionActorRecords, InvalidPartitionActors)
```

<a id="sym-571588"></a>

## FPCGTrackingManager::OnObjectPropertyChanged

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1404 · function

```
void FPCGTrackingManager::OnObjectPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 1404–1438

```
1406 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnObjectPropertyChanged)
1409 Если (!IsTracking())
1411   Завершает вызов без значения
1415 Перебор — for (TUniquePtr<IPCGChangeTracker>& ChangeTracker : ChangeTrackers)
1417   Если (ChangeTracker->OnObjectPropertyChanged(InObject, InEvent))
1419     Завершает вызов без значения
1424 Объявляет — const bool bEventIsEmpty = (InEvent.Property == nullptr) && (InEvent.ChangeType == EPropertyChangeType::Unspecified);
1425 Объявляет — const bool bIsTextureCompilationResult = bEventIsEmpty && InObject && InObject->IsA<UTexture>() && FTextureCompilingManager::Get().IsCompilingTexture(Cast<UTexture>(InObject));
1429 Объявляет — const bool bIsStaticMeshCompilationResult = bEventIsEmpty && InObject && InObject->IsA<UStaticMesh>() && FStaticMeshCompilingManager::Get().GetNumRemainingMeshes() > 0;
1432 Если (bIsTextureCompilationResult || bIsStaticMeshCompilationResult)
1434   Завершает вызов без значения
1437 Вызывает OnObjectChanged(InObject, PCGTrackingManager::ObjectChanged, /*InOriginatingChangeObject=*/ InObject)
```

<a id="sym-571589"></a>

## FPCGTrackingManager::OnObjectChanged

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1440 · function

```
void FPCGTrackingManager::OnObjectChanged(const UObject * InObject,const FPCGTrackingChangeID & InChangeID,const UObject * InOriginatingChangeObject)
```

AST · строки 1440–1466

```
1442 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnObjectChanged)
1445 Если (!InObject || !IsTracking())
1447   Завершает вызов без значения
1452 Объявляет — static const TArray<const UClass*> ExcludedClasses = { UPCGComponent::StaticClass() };
1457 Если (Algo::AnyOf(ExcludedClasses, [InObject](const UClass* Class) -> bool { return InObject->IsA(Class); }))
1459   Завершает вызов без значения
1462 Объявляет — const bool bNoRefreshOwner = InChangeID == PCGTrackingManager::ExecutionSourceGenerated;
1464 Объявляет — FPCGSelectionKey SelectionKey = FPCGSelectionKey::CreateFromObjectPtr(InObject);
1465 Вызывает OnSelectionKeyChanged(SelectionKey, InOriginatingChangeObject, {}, bNoRefreshOwner, {FBox(EForceInit::ForceInit)})
```

<a id="sym-571590"></a>

## FPCGTrackingManager::OnObjectChanged::__anon62f4fbcb1502

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1457 · function

```
bool FPCGTrackingManager::OnObjectChanged::__anon62f4fbcb1502(const UClass* Class)
```

Лямбда AST · строки 1457–1457

```
1457 Захват лямбды — [InObject]
1457 Возвращает InObject->IsA(Class)
```

<a id="sym-571591"></a>

## FPCGTrackingManager::NotifyObjectChanged

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1468 · function

```
void FPCGTrackingManager::NotifyObjectChanged(const UObject * InObject,const FPCGTrackingChangeID & InChangeID,const UObject * InOriginatingChangeObject)
```

AST · строки 1468–1479

```
1470 Перебор — for (TUniquePtr<IPCGChangeTracker>& ChangeTracker : ChangeTrackers)
1472   Если (ChangeTracker->OnNotifyObjectChanged(InObject, InChangeID, InOriginatingChangeObject))
1474     Завершает вызов без значения
1478 Вызывает OnObjectChanged(InObject, InChangeID, InOriginatingChangeObject)
```

<a id="sym-571592"></a>

## FPCGTrackingManager::OnSelectionKeyChanged

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1481 · function

```
void FPCGTrackingManager::OnSelectionKeyChanged(const FPCGSelectionKey & InSelectionKey)
```

AST · строки 1481–1487

```
1483 Объявляет — const UObject* OriginatingObject = InSelectionKey.GetObjectFromPath();
1484 Вызывает check(OriginatingObject)
1486 Вызывает OnSelectionKeyChanged(InSelectionKey, OriginatingObject, {}, /*bInNoRefreshOwner=*/false, { FBox(EForceInit::ForceInit) })
```

<a id="sym-571593"></a>

## FPCGTrackingManager::OnSelectionKeyChanged

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1489 · function

```
void FPCGTrackingManager::OnSelectionKeyChanged(const FPCGSelectionKey & InSelectionKey,const UObject * InOriginatingChangeObject,TArrayView<const FBox> InBounds)
```

AST · строки 1489–1495

```
1491 Объявляет — const UObject* ChangedObject = InSelectionKey.GetObjectFromPath();
1492 Вызывает ensure(ChangedObject)
1494 Вызывает OnSelectionKeyChanged(InSelectionKey, InOriginatingChangeObject, {}, /*bInNoRefreshOwner=*/false, InBounds)
```

<a id="sym-571594"></a>

## FPCGTrackingManager::OnSelectionKeyChanged

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1497 · function

```
void FPCGTrackingManager::OnSelectionKeyChanged(const FPCGSelectionKey & InSelectionKey,const UObject * InOriginatingChangeObject,const TSet<FName> & InRemovedTags,bool bInNoRefreshOwner,TArrayView<const FBox> InBounds)
```

AST · строки 1497–1616

```
1499 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnSelectionKeyChanged)
1502 Объявляет — TSet<IPCGGraphExecutionSource*> CulledTrackedExecutionSources;
1503 Объявляет — TSet<IPCGGraphExecutionSource*> AlwaysTrackedExecutionSources;
1505 Объявляет — FPCGSelectionKey InOriginatingSelectionKey = FPCGSelectionKey::CreateFromObjectPtr(InOriginatingChangeObject);
1506 Записывает в InOriginatingSelectionKey.OptionalBounds значение InBounds
1508 Объявляет — TSharedRef<IPCGChangeHandler::FPCGChangeHandlerChange> Change = MakeShared<IPCGChangeHandler::FPCGChangeHandlerChange>();
1509 Записывает в Change->ChangedObject значение InSelectionKey.GetObjectFromPath()
1510 Записывает в Change->OriginatingChangeObject значение InOriginatingChangeObject
1511 Записывает в Change->bNoRefreshOwner значение bInNoRefreshOwner
1513 Объявляет — auto Gather = [InSelectionKey, InOriginatingSelectionKey, &InRemovedTags, &Change](const TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap, TSet<IPCGGraphExecutionSource*>& OutSet) { for (const auto& [SelectionKey, ExecutionSource] : InMap) { if (SelectionKey.IsMatching(InSelectionKey, InRemovedTags, ExecutionSource, &OutSet) || SelectionKey.IsMatching(InOriginatingSelectionKey, InRemovedTags, ExecutionSource, &OutSet)) { Change->MatchedKeys.Add(SelectionKey); } } };
1524 Вызывает Gather(CulledTrackedKeysToExecutionSourcesMap, CulledTrackedExecutionSources)
1525 Вызывает Gather(AlwaysTrackedKeysToExecutionSourcesMap, AlwaysTrackedExecutionSources)
1528 Если (CulledTrackedExecutionSources.IsEmpty() && AlwaysTrackedExecutionSources.IsEmpty())
1530   Завершает вызов без значения
1534 Перебор — for (TUniquePtr<IPCGChangeHandler>& Handler : ChangeHandlers)
1537   Вызывает Handler->BeginChangeHandling(Change)
1541 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnObjectChanged::AlwaysTrackedUpdate)
1543 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : AlwaysTrackedExecutionSources)
1545   Перебор — for (TUniquePtr<IPCGChangeHandler>& Handler : ChangeHandlers)
1547     Вызывает Handler->HandleChange(ExecutionSource)
1552 Если (!CulledTrackedExecutionSources.IsEmpty())
1557   Объявляет — auto UpdateNonPartitioned = [this, CulledTrackedExecutionSources, InOriginatingChangeObject](const FPCGExecutionSourceRef& ExecutionSourceRef, const FBox& InBounds) -> void { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnObjectChanged::UpdateNonPartitioned); IPCGGraphExecutionSource* ExecutionSource = ExecutionSourceRef.GetExecutionSource(); if (!CulledTrackedExecutionSources.Contains(ExecutionSource)) { return; } for (TUniquePtr<IPCGChangeHandler>& Handler : ChangeHandlers) { Handler->HandleBoundedChange(ExecutionSource, ExecutionSourceRef.Bounds.GetBox(), InBounds); } };
1576   Объявляет — auto UpdatePartitioned = [this, CulledTrackedExecutionSources, InOriginatingChangeObject](const FPCGExecutionSourceRef& ExecutionSourceRef, const FBox& InBounds) -> void { TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnObjectChanged::UpdatePartitioned); IPCGGraphExecutionSource* ExecutionSource = ExecutionSourceRef.GetExecutionSource(); if (!CulledTrackedExecutionSources.Contains(ExecutionSource)) { return; } for (TUniquePtr<IPCGChangeHandler>& Handler : ChangeHandlers) { Handler->HandleBoundedChange(ExecutionSource, ExecutionSourceRef.Bounds.GetBox(), InBounds); } };
1594   Перебор — for (const FBox& Bounds : InBounds)
1596     Вызывает NonPartitionedOctree.FindElementsWithBoundsTest(Bounds, [&Bounds, &UpdateNonPartitioned](const FPCGExecutionSourceRef& ExecutionSourceRef) { UpdateNonPartitioned(ExecutionSourceRef, Bounds); })
1597     Вызывает PartitionedOctree.FindElementsWithBoundsTest(Bounds, [&Bounds, &UpdatePartitioned](const FPCGExecutionSourceRef& ExecutionSourceRef) { UpdatePartitioned(ExecutionSourceRef, Bounds); })
1602 Объявляет — bool bSkipRefresh = false;
1603 Перебор — for (TUniquePtr<IPCGChangeTracker>& ChangeTracker : ChangeTrackers)
1605   Если (ChangeTracker->ShouldSkipRefresh(Change->ChangedObject))
1607     Записывает в bSkipRefresh значение true
1608     Выходит из ближайшего цикла или switch — break;
1612 Перебор — for (TUniquePtr<IPCGChangeHandler>& Handler : ChangeHandlers)
1614   Вызывает Handler->EndChangeHandling(bSkipRefresh)
```

<a id="sym-571595"></a>

## FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1602

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1514 · function

```
FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1602(const TMap<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& InMap, TSet<IPCGGraphExecutionSource*>& OutSet)
```

Лямбда AST · строки 1514–1522

```
1513 Захват лямбды — [InSelectionKey, InOriginatingSelectionKey, &InRemovedTags, &Change]
1515 Перебор — for (const auto& [SelectionKey, ExecutionSource] : InMap)
1517   Если (SelectionKey.IsMatching(InSelectionKey, InRemovedTags, ExecutionSource, &OutSet) || SelectionKey.IsMatching(InOriginatingSelectionKey, InRemovedTags, ExecutionSource, &OutSet))
1519     Вызывает Change->MatchedKeys.Add(SelectionKey)
```

<a id="sym-571596"></a>

## FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1702

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1558 · function

```
void FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1702(const FPCGExecutionSourceRef& ExecutionSourceRef, const FBox& InBounds)
```

Лямбда AST · строки 1558–1572

```
1557 Захват лямбды — [this, CulledTrackedExecutionSources, InOriginatingChangeObject]
1559 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnObjectChanged::UpdateNonPartitioned)
1561 Объявляет — IPCGGraphExecutionSource* ExecutionSource = ExecutionSourceRef.GetExecutionSource();
1563 Если (!CulledTrackedExecutionSources.Contains(ExecutionSource))
1565   Завершает вызов без значения
1568 Перебор — for (TUniquePtr<IPCGChangeHandler>& Handler : ChangeHandlers)
1570   Вызывает Handler->HandleBoundedChange(ExecutionSource, ExecutionSourceRef.Bounds.GetBox(), InBounds)
```

<a id="sym-571597"></a>

## FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1802

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1577 · function

```
void FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1802(const FPCGExecutionSourceRef& ExecutionSourceRef, const FBox& InBounds)
```

Лямбда AST · строки 1577–1591

```
1576 Захват лямбды — [this, CulledTrackedExecutionSources, InOriginatingChangeObject]
1578 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnObjectChanged::UpdatePartitioned)
1580 Объявляет — IPCGGraphExecutionSource* ExecutionSource = ExecutionSourceRef.GetExecutionSource();
1582 Если (!CulledTrackedExecutionSources.Contains(ExecutionSource))
1584   Завершает вызов без значения
1587 Перебор — for (TUniquePtr<IPCGChangeHandler>& Handler : ChangeHandlers)
1589   Вызывает Handler->HandleBoundedChange(ExecutionSource, ExecutionSourceRef.Bounds.GetBox(), InBounds)
```

<a id="sym-571598"></a>

## FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1902

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1596 · function

```
FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1902(const FPCGExecutionSourceRef& ExecutionSourceRef)
```

Лямбда AST · строки 1596–1596

```
1596 Захват лямбды — [&Bounds, &UpdateNonPartitioned]
1596 Вызывает UpdateNonPartitioned(ExecutionSourceRef, Bounds)
```

<a id="sym-571599"></a>

## FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1a02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1597 · function

```
FPCGTrackingManager::OnSelectionKeyChanged::__anon62f4fbcb1a02(const FPCGExecutionSourceRef& ExecutionSourceRef)
```

Лямбда AST · строки 1597–1597

```
1597 Захват лямбды — [&Bounds, &UpdatePartitioned]
1597 Вызывает UpdatePartitioned(ExecutionSourceRef, Bounds)
```

<a id="sym-571600"></a>

## FPCGTrackingManager::OnPCGGraphStartsGenerating

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1618 · function

```
void FPCGTrackingManager::OnPCGGraphStartsGenerating(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 1618–1705

```
1620 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGTrackingManager::OnPCGGraphStartsGenerating)
1622 Если (!PCGTrackingManager::IsValidExecutionSource(InExecutionSource) || PCGTrackingManager::CVarDisablePCGDataInterdependencyOptimization.GetValueOnAnyThread())
1624   Завершает вызов без значения
1628 Объявляет — UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource);
1629 Если (!PCGComponent)
1631   Завершает вызов без значения
1638 Объявляет — TSet<IPCGGraphExecutionSource*> TrackedExecutionSources;
1639 Объявляет — TSet<FName> RemovedTags;
1641 Объявляет — const FBox ExecutionSourceBounds = InExecutionSource->GetExecutionState().GetBounds();
1643 Объявляет — auto IsKeyTrackingPCGData = [](const FPCGSelectionKey& InKey) { return InKey.OptionalExtraDependency && InKey.OptionalExtraDependency->IsChildOf(UPCGComponent::StaticClass()); };
1645 Объявляет — AActor* Actor = PCGComponent->GetOwner();
1646 Объявляет — const FPCGSelectionKey ActorKey = FPCGSelectionKey::CreateFromObjectPtr(Actor);
1648 Перебор — for (TPair<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& It : CulledTrackedKeysToExecutionSourcesMap)
1650   Если (!IsKeyTrackingPCGData(It.Key))
1652     Переходит к следующей итерации — continue;
1655   Объявляет — TSet<IPCGGraphExecutionSource*> TempTrackedExecutionSources;
1656   Вызывает It.Key.IsMatching(ActorKey, RemovedTags, It.Value, &TempTrackedExecutionSources)
1659   Перебор — for (IPCGGraphExecutionSource* TrackedExecutionSource : TempTrackedExecutionSources)
1661     Если (UPCGComponent* TrackedComponent = Cast<UPCGComponent>(TrackedExecutionSource))
1663       Если (ensure(TrackedExecutionSource) && TrackedComponent->GetOwner() && PCGHelpers::GetActorBounds(TrackedComponent->GetOwner(), /*bIgnorePCGCreatedComponents=*/false).Intersect(ExecutionSourceBounds))
1665         Вызывает TrackedExecutionSources.Add(TrackedExecutionSource)
1671 Перебор — for (TPair<FPCGSelectionKey, TSet<IPCGGraphExecutionSource*>>& It : AlwaysTrackedKeysToExecutionSourcesMap)
1673   Если (!IsKeyTrackingPCGData(It.Key))
1675     Переходит к следующей итерации — continue;
1678   Вызывает It.Key.IsMatching(ActorKey, RemovedTags, It.Value, &TrackedExecutionSources)
1681 Если (UObject* InExecutionSourceObject = Cast<UObject>(InExecutionSource); ensure(InExecutionSource))
1683   Перебор — for (IPCGGraphExecutionSource* TrackedExecutionSource : TrackedExecutionSources)
1686     Если (!TrackedExecutionSource || TrackedExecutionSource == InExecutionSource)
1688       Переходит к следующей итерации — continue;
1691     Объявляет — UPCGComponent* TrackedComponent = Cast<UPCGComponent>(TrackedExecutionSource);
1693     Если (TrackedComponent && TrackedComponent->IsIgnoringChangeOrigin(Actor))
1695       Переходит к следующей итерации — continue;
1698     Если (UObject* ExecutionSourceObject = Cast<UObject>(TrackedExecutionSource); ensure(ExecutionSourceObject))
1700       Объявляет — TArray<FObjectKey>& CurrentDependencies = ExecutionSourcesToDependencyMap.FindOrAdd(ExecutionSourceObject);
1701       Вызывает CurrentDependencies.AddUnique(InExecutionSourceObject)
```

<a id="sym-571601"></a>

## FPCGTrackingManager::OnPCGGraphStartsGenerating::__anon62f4fbcb1b02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1643 · function

```
FPCGTrackingManager::OnPCGGraphStartsGenerating::__anon62f4fbcb1b02(const FPCGSelectionKey& InKey)
```

Лямбда AST · строки 1643–1643

```
1643 Захват лямбды — []
1643 Возвращает InKey.OptionalExtraDependency && InKey.OptionalExtraDependency->IsChildOf(UPCGComponent::StaticClass())
```

<a id="sym-571602"></a>

## FPCGTrackingManager::OnPCGGraphCancelled

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1707 · function

```
void FPCGTrackingManager::OnPCGGraphCancelled(IPCGGraphExecutionSource * InExecutionSource)
```

AST · строки 1707–1728

```
1709 Если (!InExecutionSource)
1711   Завершает вызов без значения
1714 Если (UObject* InExecutionSourceObject = Cast<UObject>(InExecutionSource); ensure(InExecutionSourceObject))
1716   Объявляет — TArray<FObjectKey> Keys;
1717   Вызывает ExecutionSourcesToDependencyMap.GetKeys(Keys)
1718   Перебор — for (const FObjectKey& Key : Keys)
1720     Объявляет — TArray<FObjectKey>& Value = ExecutionSourcesToDependencyMap[Key];
1721     Вызывает Value.Remove(InExecutionSourceObject)
1722     Если (Value.IsEmpty())
1724       Вызывает ExecutionSourcesToDependencyMap.Remove(Key)
```

<a id="sym-571603"></a>

## FPCGTrackingManager::OnPCGGraphGeneratedOrCleaned

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1730 · function

```
void FPCGTrackingManager::OnPCGGraphGeneratedOrCleaned(IPCGGraphExecutionSource * InExecutionSource,TOptional<FBox> OptionalExecutionBounds)
```

AST · строки 1730–1750

```
1732 Если (!PCGTrackingManager::IsValidExecutionSource(InExecutionSource))
1734   Завершает вызов без значения
1737 Объявляет — const UObject* ChangedObject = Cast<UObject>(InExecutionSource);
1740 Объявляет — const UObject* ChangedRoot = ChangedObject;
1741 Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(InExecutionSource))
1743   Записывает в ChangedRoot значение PCGComponent->GetOwner()
1746 Объявляет — FPCGSelectionKey SelectionKey = FPCGSelectionKey::CreateFromObjectPtr(ChangedRoot);
1748 Объявляет — const FBox Bounds = OptionalExecutionBounds ? *OptionalExecutionBounds : InExecutionSource->GetExecutionState().GetTotalBounds();
1749 Вызывает OnSelectionKeyChanged(SelectionKey, ChangedObject, /*InRemoveTags=*/{}, /*bNoRefreshOwner=*/true, { Bounds })
```

<a id="sym-571604"></a>

## FPCGTrackingManager::ClearCacheForKeys

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1752 · function

```
bool FPCGTrackingManager::ClearCacheForKeys(TArrayView<FPCGSelectionKey> InKeys,const IPCGGraphExecutionSource * InExecutionSource,const bool bIntersect,const UObject * InOriginatingChange) const
```

AST · строки 1752–1784

```
1754 Вызывает check(InExecutionSource)
1756 Объявляет — bool bShouldDirty = false;
1758 Объявляет — auto ClearCache = [this, InOriginatingChange, bIntersect, &bShouldDirty](const FPCGSelectionKey& Key, const FPCGSettingsAndCulling& SettingsAndCulling) { if (!SettingsAndCulling.Key.IsValid() || (SettingsAndCulling.Value && !bIntersect)) { return; } // todo_pcg: validate if this is needed for all execution source types // Extra care if the change originates from a PCGComponent. Only dirty if we are tracking a PCG component. if (InOriginatingChange && InOriginatingChange->IsA<UPCGComponent>() && (!Key.OptionalExtraDependency || !Key.OptionalExtraDependency->IsChildOf(UPCGComponent::StaticClass()))) { return; } bShouldDirty = true; const UPCGSettings* Settings = SettingsAndCulling.Key.Get(); PCGSubsystem->CleanFromCache(Settings->GetElement().Get(), Settings); };
1778 Перебор — for (const FPCGSelectionKey& Key : InKeys)
1780   Вызывает InExecutionSource->GetExecutionState().ForEachSettingTrackingKey(Key, ClearCache)
1783 Возвращает bShouldDirty
```

<a id="sym-571605"></a>

## FPCGTrackingManager::ClearCacheForKeys::__anon62f4fbcb1c02

Plugins/PCG/Source/PCG/Private/PCGTrackingManager.cpp, строка 1759 · function

```
FPCGTrackingManager::ClearCacheForKeys::__anon62f4fbcb1c02(const FPCGSelectionKey& Key, const FPCGSettingsAndCulling& SettingsAndCulling)
```

Лямбда AST · строки 1759–1776

```
1758 Захват лямбды — [this, InOriginatingChange, bIntersect, &bShouldDirty]
1760 Если (!SettingsAndCulling.Key.IsValid() || (SettingsAndCulling.Value && !bIntersect))
1762   Завершает вызов без значения
1767 Если (InOriginatingChange && InOriginatingChange->IsA<UPCGComponent>() && (!Key.OptionalExtraDependency || !Key.OptionalExtraDependency->IsChildOf(UPCGComponent::StaticClass())))
1770   Завершает вызов без значения
1773 Записывает в bShouldDirty значение true
1774 Объявляет — const UPCGSettings* Settings = SettingsAndCulling.Key.Get();
1775 Вызывает PCGSubsystem->CleanFromCache(Settings->GetElement().Get(), Settings)
```

<a id="sym-571606"></a>

## APCGVolume::APCGVolume

Plugins/PCG/Source/PCG/Private/PCGVolume.cpp, строка 12 · function

```
APCGVolume::APCGVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–26

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в PCGComponent значение ObjectInitializer.CreateDefaultSubobject<UPCGComponent>(this, TEXT("PCG Component"))
17 Если (PCGHelpers::IsNewObjectAndNotDefault(this, /*bCheckHierarchy=*/true))
19   Если (UBrushComponent* MyBrushComponent = GetBrushComponent())
21     Вызывает MyBrushComponent->SetCollisionObjectType(ECC_WorldStatic)
22     Вызывает MyBrushComponent->SetCollisionResponseToAllChannels(ECR_Ignore)
23     Вызывает MyBrushComponent->SetGenerateOverlapEvents(false)
```

<a id="sym-571607"></a>

## APCGVolume::GetReferencedContentObjects

Plugins/PCG/Source/PCG/Private/PCGVolume.cpp, строка 29 · function

```
bool APCGVolume::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 29–41

```
31 Вызывает Super::GetReferencedContentObjects(Objects)
33 Если (PCGComponent)
35   Если (UPCGGraph* PCGGraph = PCGComponent->GetGraph())
37     Вызывает Objects.Add(PCGGraph)
40 Возвращает true
```

<a id="sym-571608"></a>

## FPCGPartitionActorRecord::operator ==

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 37 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FPCGPartitionActorRecord::operator ==(const FPCGPartitionActorRecord & InOther) const
```

AST · строки 37–40

```
39 Возвращает GridGuid == InOther.GridGuid && GridSize == InOther.GridSize && GridCoords == InOther.GridCoords
```

<a id="sym-571609"></a>

## GetTypeHash

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 42 · function

```
uint32 GetTypeHash(const FPCGPartitionActorRecord & In)
```

AST · строки 42–47

```
44 Объявляет — uint32 HashResult = HashCombine(GetTypeHash(In.GridGuid), GetTypeHash(In.GridSize));
45 Записывает в HashResult значение HashCombine(HashResult, GetTypeHash(In.GridCoords))
46 Возвращает HashResult
```

<a id="sym-571610"></a>

## APCGWorldActor::APCGWorldActor

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 50 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS APCGWorldActor::APCGWorldActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–60

```
51 Инициализирует — : Super(ObjectInitializer)
53 Ветка препроцессора — #if WITH_EDITOR
54   Записывает в bIsSpatiallyLoaded значение false
55   Записывает в bDefaultOutlinerExpansionState значение false
58 Записывает в PartitionGridSize значение DefaultPartitionGridSize
59 Записывает в LandscapeCacheObject значение ObjectInitializer.CreateDefaultSubobject<UPCGLandscapeCache>(this, TEXT("LandscapeCache"))
```

<a id="sym-571611"></a>

## APCGWorldActor::IsEditorOnly

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 63 · function

```
bool APCGWorldActor::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–68

```
67 Возвращает false
```

<a id="sym-571612"></a>

## APCGWorldActor::PostLoad

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 70 · function

```
void APCGWorldActor::PostLoad()
```

AST · строки 70–83

```
72 Вызывает Super::PostLoad()
76 Записывает в bIsEditorOnlyActor значение false
78 Если (PCGWorldActor::CVarForceLandscapeCacheToNeverSerialize.GetValueOnAnyThread())
81   Записывает в LandscapeCacheObject->SerializationMode значение EPCGLandscapeCacheSerializationMode::NeverSerialize
```

<a id="sym-571613"></a>

## APCGWorldActor::CanEditChange

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 85 · function

```
bool APCGWorldActor::CanEditChange(const FProperty * InProperty) const
```

AST · строки 85–98

```
87 Если (!Super::CanEditChange(InProperty))
89   Возвращает false
92 Если (InProperty && InProperty->GetFName() == GET_MEMBER_NAME_CHECKED(AActor, bIsEditorOnlyActor))
94   Возвращает false
97 Возвращает true
```

<a id="sym-571614"></a>

## APCGWorldActor::BeginCacheForCookedPlatformData

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 100 · function

```
void APCGWorldActor::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

AST · строки 100–169

```
102 Вызывает Super::BeginCacheForCookedPlatformData(TargetPlatform)
103 Вызывает check(LandscapeCacheObject)
105 Объявляет — UWorld* World = GetWorld();
106 Если (!World)
108   Завершает вызов без значения
111 Если (LandscapeCacheObject->SerializationMode == EPCGLandscapeCacheSerializationMode::SerializeOnlyAtCook)
115   Объявляет — TSet<FWorldPartitionReference> ActorRefs;
116   Объявляет — TArray<ALandscapeProxy*> ProxiesToRegisterAndUnregister;
118   Если (UWorldPartition* WorldPartition = World->GetWorldPartition())
120     Вызывает FWorldPartitionHelpers::ForEachActorDescInstance<ALandscapeProxy>(WorldPartition, [WorldPartition, &ActorRefs](const FWorldPartitionActorDescInstance* ActorDescInstance) { check(ActorDescInstance); // Create WP references only for actors that aren't currently loaded, otherwise we might end up unloading them
				// if their actor desc ref count isn't setup properly if (!ActorDescInstance->GetActor()) { ActorRefs.Add(FWorldPartitionReference(WorldPartition, ActorDescInstance->GetGuid())); } return true; })
132   Иначе
136     Вызывает ForEachObjectWithOuter(GetWorld(), [&ProxiesToRegisterAndUnregister](UObject* Object) { if (ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Object)) { bool bHasUnregisteredComponents = false; LandscapeProxy->ForEachComponent(/*bIncludeFromChildActors=*/false, [&bHasUnregisteredComponents](const UActorComponent* Component) { if (Component && !Component->IsRegistered()) { bHasUnregisteredComponents = true; } }); if (bHasUnregisteredComponents) { ProxiesToRegisterAndUnregister.Add(LandscapeProxy); } } })
156     Перебор — for (ALandscapeProxy* ProxyToRegister : ProxiesToRegisterAndUnregister)
158       Вызывает ProxyToRegister->RegisterAllComponents()
162   Вызывает LandscapeCacheObject->PrimeCache()
164   Перебор — for (ALandscapeProxy* ProxyToUnregister : ProxiesToRegisterAndUnregister)
166     Вызывает ProxyToUnregister->UnregisterAllComponents()
```

<a id="sym-571615"></a>

## APCGWorldActor::BeginCacheForCookedPlatformData::__anonc032de7e0102

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 121 · function

```
APCGWorldActor::BeginCacheForCookedPlatformData::__anonc032de7e0102(const FWorldPartitionActorDescInstance* ActorDescInstance)
```

Лямбда AST · строки 121–130

```
120 Захват лямбды — [WorldPartition, &ActorRefs]
122 Вызывает check(ActorDescInstance)
125 Если (!ActorDescInstance->GetActor())
127   Вызывает ActorRefs.Add(FWorldPartitionReference(WorldPartition, ActorDescInstance->GetGuid()))
129 Возвращает true
```

<a id="sym-571616"></a>

## APCGWorldActor::BeginCacheForCookedPlatformData::__anonc032de7e0202

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 137 · function

```
APCGWorldActor::BeginCacheForCookedPlatformData::__anonc032de7e0202(UObject* Object)
```

Лямбда AST · строки 137–154

```
136 Захват лямбды — [&ProxiesToRegisterAndUnregister]
138 Если (ALandscapeProxy* LandscapeProxy = Cast<ALandscapeProxy>(Object))
140   Объявляет — bool bHasUnregisteredComponents = false;
141   Вызывает LandscapeProxy->ForEachComponent(/*bIncludeFromChildActors=*/false, [&bHasUnregisteredComponents](const UActorComponent* Component) { if (Component && !Component->IsRegistered()) { bHasUnregisteredComponents = true; } })
149   Если (bHasUnregisteredComponents)
151     Вызывает ProxiesToRegisterAndUnregister.Add(LandscapeProxy)
```

<a id="sym-571617"></a>

## APCGWorldActor::BeginCacheForCookedPlatformData::__anonc032de7e0202::__anonc032de7e0302

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 142 · function

```
APCGWorldActor::BeginCacheForCookedPlatformData::__anonc032de7e0202::__anonc032de7e0302(const UActorComponent* Component)
```

Лямбда AST · строки 142–147

```
141 Захват лямбды — [&bHasUnregisteredComponents]
143 Если (Component && !Component->IsRegistered())
145   Записывает в bHasUnregisteredComponents значение true
```

<a id="sym-571618"></a>

## APCGWorldActor::PostInitProperties

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 172 · function

```
void APCGWorldActor::PostInitProperties()
```

AST · строки 172–185

```
174 Вызывает Super::PostInitProperties()
176 Если (!HasAnyFlags(RF_ClassDefaultObject))
```

<a id="sym-571619"></a>

## APCGWorldActor::BeginPlay

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 187 · function

```
void APCGWorldActor::BeginPlay()
```

AST · строки 187–191

```
189 Вызывает Super::BeginPlay()
190 Вызывает RegisterToSubsystem()
```

<a id="sym-571620"></a>

## APCGWorldActor::EndPlay

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 193 · function

```
void APCGWorldActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 193–197

```
195 Вызывает UnregisterFromSubsystem()
196 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-571621"></a>

## APCGWorldActor::MergeFrom

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 199 · function

```
void APCGWorldActor::MergeFrom(APCGWorldActor * OtherWorldActor)
```

AST · строки 199–205

```
201 Вызывает check(OtherWorldActor && this != OtherWorldActor)
204 Вызывает LandscapeCacheObject->TakeOwnership(OtherWorldActor->LandscapeCacheObject)
```

<a id="sym-571622"></a>

## APCGWorldActor::CreatePCGWorldActor

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 208 · function

```
APCGWorldActor * APCGWorldActor::CreatePCGWorldActor(UWorld * InWorld)
```

AST · строки 208–229

```
210 Объявляет — APCGWorldActor* PCGActor = nullptr;
212 Если (InWorld)
214   Объявляет — FActorSpawnParameters SpawnParams;
215   Записывает в SpawnParams.OverrideLevel значение InWorld->PersistentLevel
218   Обновляет SpawnParams.ObjectFlags операцией &= с ~RF_Transactional
219   Записывает в PCGActor значение InWorld->SpawnActor<APCGWorldActor>(SpawnParams)
221   Если (PCGActor)
223     Вызывает PCGActor->SetFlags(RF_Transactional)
224     Вызывает PCGActor->RegisterToSubsystem()
228 Возвращает PCGActor
```

<a id="sym-571623"></a>

## APCGWorldActor::RegisterToSubsystem

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 232 · function

```
void APCGWorldActor::RegisterToSubsystem()
```

AST · строки 232–238

```
234 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GetWorld()))
236   Вызывает PCGSubsystem->RegisterPCGWorldActor(this)
```

<a id="sym-571624"></a>

## APCGWorldActor::UnregisterFromSubsystem

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 240 · function

```
void APCGWorldActor::UnregisterFromSubsystem()
```

AST · строки 240–246

```
242 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(GetWorld()))
244   Вызывает PCGSubsystem->UnregisterPCGWorldActor(this)
```

<a id="sym-571625"></a>

## APCGWorldActor::OnPartitionGridSizeChanged

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 249 · function

```
void APCGWorldActor::OnPartitionGridSizeChanged()
```

AST · строки 249–317

```
251 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(APCGWorldActor::OnPartitionGridSizeChanged)
254 Записывает в PartitionGridSize значение FMath::Clamp(PartitionGridSize, static_cast<uint32>(EPCGHiGenGrid::GridMin) * 100u, static_cast<uint32>(EPCGHiGenGrid::GridMax) * 100u)
256 Объявляет — UWorld* World = GetWorld();
257 Если (!World)
259   Завершает вызов без значения
262 Объявляет — UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetInstance(World);
263 Объявляет — ULevel* Level = World->GetCurrentLevel();
264 Если (!PCGSubsystem || !Level)
266   Завершает вызов без значения
269 Объявляет — bool bAllSafeToDelete = true;
271 Объявляет — auto AddPartitionComponentAndCheckIfSafeToDelete = [&bAllSafeToDelete](AActor* Actor) -> bool { TObjectPtr<APCGPartitionActor> PartitionActor = CastChecked<APCGPartitionActor>(Actor); if (!PartitionActor->IsSafeForDeletion()) { bAllSafeToDelete = false; return true; } return true; };
284 Вызывает UPCGActorHelpers::ForEachActorInLevel<APCGPartitionActor>(Level, AddPartitionComponentAndCheckIfSafeToDelete)
288 Если (!bAllSafeToDelete)
290   Вызывает UE_LOGF(LogPCG, Error, "Trying to change the partition grid size while there are partitioned PCGComponents that are refreshing. We cannot stop the refresh for now, so we abort there. You should delete your partition actors manually and regenerate when the refresh is done")
291   Завершает вызов без значения
295 Объявляет — const bool bWasSelected = IsSelected();
298 Вызывает PCGSubsystem->DeleteSerializedPartitionActors(/*bDeleteOnlyUnused=*/false)
301 Если (bWasSelected && !IsSelected())
303   Вызывает GEditor->SelectActor(this, /*bSelected=*/ true, /*bNotify=*/ true)
308 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : PCGSubsystem->GetAllRegisteredPartitionedExecutionSources())
311   Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(ExecutionSource))
313     Вызывает PCGComponent->DirtyGenerated()
314     Вызывает PCGComponent->Refresh(EPCGChangeType::GenerationGrid, /*bCancelExistingRefresh=*/true)
```

<a id="sym-571626"></a>

## APCGWorldActor::OnPartitionGridSizeChanged::__anonc032de7e0402

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 272 · function

```
bool APCGWorldActor::OnPartitionGridSizeChanged::__anonc032de7e0402(AActor* Actor)
```

Лямбда AST · строки 272–282

```
271 Захват лямбды — [&bAllSafeToDelete]
273 Объявляет — TObjectPtr<APCGPartitionActor> PartitionActor = CastChecked<APCGPartitionActor>(Actor);
275 Если (!PartitionActor->IsSafeForDeletion())
277   Записывает в bAllSafeToDelete значение false
278   Возвращает true
281 Возвращает true
```

<a id="sym-571627"></a>

## APCGWorldActor::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 319 · function

```
void APCGWorldActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 319–327

```
321 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
323 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(APCGWorldActor, PartitionGridSize) && !(PropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive))
325   Вызывает OnPartitionGridSizeChanged()
```

<a id="sym-571628"></a>

## APCGWorldActor::BeginDestroy

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 330 · function

```
void APCGWorldActor::BeginDestroy()
```

AST · строки 330–334

```
332 Вызывает UnregisterFromSubsystem()
333 Вызывает Super::BeginDestroy()
```

<a id="sym-571629"></a>

## APCGWorldActor::Serialize

Plugins/PCG/Source/PCG/Private/PCGWorldActor.cpp, строка 336 · function

```
void APCGWorldActor::Serialize(FArchive & Archive)
```

AST с фрагментами · строки 336–349

```
338 Вызывает Archive.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
340 Если (Archive.IsLoading() && Archive.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::PCGDeprecateWorldPartitionGenerationSources)
342   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Default value is now 'false' but when loading older data set default back to 'true' (previous default) bEnableWorldPartitionGenerationSources = true;
345   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
348 Вызывает Super::Serialize(Archive)
```

<a id="sym-571630"></a>

## PCGPhysicsRegistry::CallFunc

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 8 · function

```
bool PCGPhysicsRegistry::CallFunc(const TMap<FGuid,DelegateType> & InFuncs,const ParamType & InParams,bool bDefaultReturnValue)
```

AST · строки 8–20

```
10 Перебор — for (const auto& [FuncID, Func] : InFuncs)
12   Объявляет — bool bReturnValue = bDefaultReturnValue;
13   Если (Func.IsBound() && Func.Execute(InParams, bReturnValue))
15     Возвращает bReturnValue
19 Возвращает bDefaultReturnValue
```

<a id="sym-571631"></a>

## FPCGPhysicsRegistry::RegisterHitResultFilter

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 23 · function

```
void FPCGPhysicsRegistry::RegisterHitResultFilter(const FGuid & InID,FPCGFilterHitResult InFilter)
```

AST · строки 23–27

```
25 Вызывает check(!HitResultFilters.Contains(InID))
26 Вызывает HitResultFilters.Add(InID, MoveTemp(InFilter))
```

<a id="sym-571632"></a>

## FPCGPhysicsRegistry::UnregisterHitResultFilter

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 29 · function

```
void FPCGPhysicsRegistry::UnregisterHitResultFilter(const FGuid & InID)
```

Передаёт управление HitResultFilters.Remove с аргументами InID. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает HitResultFilters.Remove(InID)
```

<a id="sym-571633"></a>

## FPCGPhysicsRegistry::RegisterOverlapResultFilter

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 34 · function

```
void FPCGPhysicsRegistry::RegisterOverlapResultFilter(const FGuid & InID,FPCGFilterOverlapResult InFilter)
```

AST · строки 34–38

```
36 Вызывает check(!OverlapResultFilters.Contains(InID))
37 Вызывает OverlapResultFilters.Add(InID, MoveTemp(InFilter))
```

<a id="sym-571634"></a>

## FPCGPhysicsRegistry::UnregisterOverlapResultFilter

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 40 · function

```
void FPCGPhysicsRegistry::UnregisterOverlapResultFilter(const FGuid & InID)
```

Передаёт управление OverlapResultFilters.Remove с аргументами InID. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает OverlapResultFilters.Remove(InID)
```

<a id="sym-571635"></a>

## FPCGPhysicsRegistry::RegisterApplyHitResultAttributes

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 45 · function

```
void FPCGPhysicsRegistry::RegisterApplyHitResultAttributes(const FGuid & InID,FPCGApplyHitResultAttributes InApplyHitResultAttributes)
```

AST · строки 45–49

```
47 Вызывает check(!ApplyHitResultAttributesFuncs.Contains(InID))
48 Вызывает ApplyHitResultAttributesFuncs.Add(InID, MoveTemp(InApplyHitResultAttributes))
```

<a id="sym-571636"></a>

## FPCGPhysicsRegistry::UnregisterApplyHitResultAttributes

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 51 · function

```
void FPCGPhysicsRegistry::UnregisterApplyHitResultAttributes(const FGuid & InID)
```

Передаёт управление ApplyHitResultAttributesFuncs.Remove с аргументами InID. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает ApplyHitResultAttributesFuncs.Remove(InID)
```

<a id="sym-571637"></a>

## FPCGPhysicsRegistry::FilterOverlapResult

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 56 · function

```
bool FPCGPhysicsRegistry::FilterOverlapResult(const FPCGFilterOverlapResultParams & InParams) const
```

Возвращает результат PCGPhysicsRegistry::CallFunc с аргументами OverlapResultFilters, InParams, /*bDefaultReturnValue=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает PCGPhysicsRegistry::CallFunc(OverlapResultFilters, InParams, /*bDefaultReturnValue=*/false)
```

<a id="sym-571638"></a>

## FPCGPhysicsRegistry::FilterHitResult

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 61 · function

```
bool FPCGPhysicsRegistry::FilterHitResult(const FPCGFilterHitResultParams & InParams) const
```

Возвращает результат PCGPhysicsRegistry::CallFunc с аргументами HitResultFilters, InParams, /*bDefaultReturnValue=*/false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает PCGPhysicsRegistry::CallFunc(HitResultFilters, InParams, /*bDefaultReturnValue=*/false)
```

<a id="sym-571639"></a>

## FPCGPhysicsRegistry::ApplyHitResultAttributes

Plugins/PCG/Source/PCG/Private/Physics/PCGPhysicsRegistry.cpp, строка 66 · function

```
bool FPCGPhysicsRegistry::ApplyHitResultAttributes(const FPCGApplyHitResultAttributesParams & InParams) const
```

Возвращает результат PCGPhysicsRegistry::CallFunc с аргументами ApplyHitResultAttributesFuncs, InParams, /*bDefaultReturnValue*/true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает PCGPhysicsRegistry::CallFunc(ApplyHitResultAttributesFuncs, InParams, /*bDefaultReturnValue*/true)
```

<a id="sym-571640"></a>

## AreVectorsEquivalent

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceBase.cpp, строка 9 · function

```
bool AreVectorsEquivalent(const TOptional<FVector> & InA,const TOptional<FVector> & InB)
```

AST · строки 9–18

```
11 Если (InA.IsSet() != InB.IsSet())
13   Возвращает false
17 Возвращает !InA.IsSet() || InA.GetValue().Equals(InB.GetValue())
```

<a id="sym-571641"></a>

## AreConvexVolumesEquivalent

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceBase.cpp, строка 20 · function

```
bool AreConvexVolumesEquivalent(const TOptional<FConvexVolume> & InA,const TOptional<FConvexVolume> & InB)
```

AST · строки 20–49

```
22 Если (InA.IsSet() != InB.IsSet())
24   Возвращает false
27 Если (!InA.IsSet())
30   Возвращает true
33 Если (InA->Planes.Num() != InB->Planes.Num())
35   Возвращает false
40 Цикл — for (int Index = 0; Index < InA->Planes.Num(); ++Index)
42   Если (!InA->Planes[Index].Equals(InB->Planes[Index]))
44     Возвращает false
48 Возвращает true
```

<a id="sym-571642"></a>

## IPCGGenSourceBase::Tick

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceBase.cpp, строка 51 · function

```
void IPCGGenSourceBase::Tick(const FPCGRuntimeGenContext & InContext)
```

AST с фрагментами · строки 51–57

```
54 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Tick();
56 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571643"></a>

## IPCGGenSourceBase::IsEquivalent

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceBase.cpp, строка 59 · function

```
bool IPCGGenSourceBase::IsEquivalent(IPCGGenSourceBase * InOther,const FPCGRuntimeGenContext & InContext) const
```

AST · строки 59–93

```
61 Если (this == InOther)
63   Возвращает true
66 Если (!AreVectorsEquivalent(GetPosition(), InOther->GetPosition()) || !AreVectorsEquivalent(GetDirection(), InOther->GetDirection()) // Always include for now, used for priority calculation || IsLocal() != InOther->IsLocal())
70   Возвращает false
73 Если (InContext.bAnySourcesUseFrustumCulling)
75   Если (InContext.bAnySourcesUse2DGrids)
77     Если (!AreConvexVolumesEquivalent(GetViewFrustum(/*bIs2DGrid=*/true), InOther->GetViewFrustum(/*bIs2DGrid=*/true)))
79       Возвращает false
83   Если (InContext.bAnySourcesUse3DGrids)
85     Если (!AreConvexVolumesEquivalent(GetViewFrustum(/*bIs2DGrid=*/false), InOther->GetViewFrustum(/*bIs2DGrid=*/false)))
87       Возвращает false
92 Возвращает true
```

<a id="sym-571644"></a>

## UPCGGenSourceComponent::~UPCGGenSourceComponent

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 16 · function

```
UPCGGenSourceComponent::~UPCGGenSourceComponent()
```

AST · строки 16–29

```
18 Ветка препроцессора — #if WITH_EDITOR
21   Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
23     Если (FPCGGenSourceManager* GenSourceManager = PCGSubsystem->GetGenSourceManager())
25       Вызывает GenSourceManager->UnregisterGenSource(this)
```

<a id="sym-571645"></a>

## UPCGGenSourceComponent::BeginPlay

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 31 · function

```
void UPCGGenSourceComponent::BeginPlay()
```

AST · строки 31–47

```
33 Вызывает Super::BeginPlay()
35 Ветка препроцессора — #if WITH_EDITOR
37   Если (GetOwner() && GetOwner()->bIsEditorPreviewActor)
39     Завершает вызов без значения
43 Если (FPCGGenSourceManager* GenSourceManager = GetGenSourceManager())
45   Вызывает GenSourceManager->RegisterGenSource(this)
```

<a id="sym-571646"></a>

## UPCGGenSourceComponent::EndPlay

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 49 · function

```
void UPCGGenSourceComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 49–59

```
53 Если (FPCGGenSourceManager* GenSourceManager = GetGenSourceManager())
55   Вызывает GenSourceManager->UnregisterGenSource(this)
58 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-571647"></a>

## UPCGGenSourceComponent::OnRegister

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 61 · function

```
void UPCGGenSourceComponent::OnRegister()
```

AST · строки 61–84

```
63 Вызывает Super::OnRegister()
65 Ветка препроцессора — #if WITH_EDITOR
67   Если (GetOwner() && GetOwner()->bIsEditorPreviewActor)
69     Завершает вызов без значения
72   Если (UWorld* World = GetWorld())
75     Если (!World->bIsRunningConstructionScript)
77       Если (FPCGGenSourceManager* GenSourceManager = GetGenSourceManager())
79         Вызывает GenSourceManager->RegisterGenSource(this)
```

<a id="sym-571648"></a>

## UPCGGenSourceComponent::OnUnregister

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 86 · function

```
void UPCGGenSourceComponent::OnUnregister()
```

AST · строки 86–103

```
88 Вызывает Super::OnUnregister()
90 Ветка препроцессора — #if WITH_EDITOR
92   Если (GetOwner() && GetOwner()->bIsEditorPreviewActor)
94     Завершает вызов без значения
97   Если (FPCGGenSourceManager* GenSourceManager = GetGenSourceManager())
99     Вызывает GenSourceManager->UnregisterGenSource(this)
```

<a id="sym-571649"></a>

## UPCGGenSourceComponent::OnComponentCreated

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 105 · function

```
void UPCGGenSourceComponent::OnComponentCreated()
```

AST · строки 105–113

```
107 Вызывает Super::OnComponentCreated()
109 Если (FPCGGenSourceManager* GenSourceManager = GetGenSourceManager())
111   Вызывает GenSourceManager->RegisterGenSource(this)
```

<a id="sym-571650"></a>

## UPCGGenSourceComponent::OnComponentDestroyed

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 115 · function

```
void UPCGGenSourceComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 115–123

```
117 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
119 Если (FPCGGenSourceManager* GenSourceManager = GetGenSourceManager())
121   Вызывает GenSourceManager->UnregisterGenSource(this)
```

<a id="sym-571651"></a>

## UPCGGenSourceComponent::GetPosition

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 125 · function

```
TOptional<FVector> UPCGGenSourceComponent::GetPosition() const
```

AST · строки 125–133

```
127 Если (AActor* Actor = GetOwner())
129   Возвращает Actor->GetActorLocation()
132 Возвращает TOptional<FVector>()
```

<a id="sym-571652"></a>

## UPCGGenSourceComponent::GetDirection

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 135 · function

```
TOptional<FVector> UPCGGenSourceComponent::GetDirection() const
```

AST · строки 135–143

```
137 Если (AActor* Actor = GetOwner())
139   Возвращает Actor->GetActorForwardVector()
142 Возвращает TOptional<FVector>()
```

<a id="sym-571653"></a>

## UPCGGenSourceComponent::GetGenSourceManager

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceComponent.cpp, строка 145 · function

```
FPCGGenSourceManager * UPCGGenSourceComponent::GetGenSourceManager() const
```

AST · строки 145–156

```
147 Если (AActor* Actor = GetOwner())
149   Если (UPCGSubsystem* Subsystem = UPCGSubsystem::GetInstance(Actor->GetWorld()))
151     Возвращает Subsystem->GetGenSourceManager()
155 Возвращает nullptr
```

<a id="sym-571654"></a>

## UPCGGenSourceEditorCamera::Tick

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceEditorCamera.cpp, строка 15 · function

```
void UPCGGenSourceEditorCamera::Tick(const FPCGRuntimeGenContext & InContext)
```

AST · строки 15–43

```
17 Ветка препроцессора — #if WITH_EDITOR
18   Записывает в ViewFrustum значение TOptional<FConvexVolume>()
20   Если (InContext.bAnySourcesUseFrustumCulling && EditorViewportClient)
22     Объявляет — const UWorld* World = EditorViewportClient->GetWorld();
23     Объявляет — const FViewport* Viewport = EditorViewportClient->Viewport;
25     Если (World && Viewport)
27       Объявляет — FSceneViewFamilyContext ViewFamily(FSceneViewFamily::ConstructionValues( Viewport, World->Scene, EditorViewportClient->EngineShowFlags) .SetRealtimeUpdate(EditorViewportClient->IsRealtime()));
33       Если (FSceneView* SceneView = EditorViewportClient->CalcSceneView(&ViewFamily))
35         Объявляет — FConvexVolume ConvexVolume;
36         Вызывает GetViewFrustumBounds(ConvexVolume, SceneView->ViewMatrices.GetWorldToClip(), /*bUseNearPlane=*/true, /*bUseFarPlane=*/true)
38         Записывает в ViewFrustum значение ConvexVolume
```

<a id="sym-571655"></a>

## UPCGGenSourceEditorCamera::GetPosition

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceEditorCamera.cpp, строка 45 · function

```
TOptional<FVector> UPCGGenSourceEditorCamera::GetPosition() const
```

AST · строки 45–55

```
47 Ветка препроцессора — #if WITH_EDITOR
48   Если (EditorViewportClient)
50     Возвращает EditorViewportClient->GetViewLocation()
54 Возвращает TOptional<FVector>()
```

<a id="sym-571656"></a>

## UPCGGenSourceEditorCamera::GetDirection

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceEditorCamera.cpp, строка 57 · function

```
TOptional<FVector> UPCGGenSourceEditorCamera::GetDirection() const
```

AST · строки 57–67

```
59 Ветка препроцессора — #if WITH_EDITOR
60   Если (EditorViewportClient)
62     Возвращает EditorViewportClient->GetViewRotation().Vector()
66 Возвращает TOptional<FVector>()
```

<a id="sym-571657"></a>

## UPCGGenSourceEditorCamera::GetViewFrustum

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceEditorCamera.cpp, строка 69 · function

```
TOptional<FConvexVolume> UPCGGenSourceEditorCamera::GetViewFrustum(bool bIs2DGrid) const
```

AST · строки 69–76

```
71 Ветка препроцессора — #if WITH_EDITOR
72   Возвращает ViewFrustum
73   Ветка препроцессора — #else
74     Возвращает TOptional<FConvexVolume>()
```

<a id="sym-571658"></a>

## UPCGGenSourcePlayer::Tick

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourcePlayer.cpp, строка 15 · function

```
void UPCGGenSourcePlayer::Tick(const FPCGRuntimeGenContext & InContext)
```

AST · строки 15–50

```
17 Записывает в ViewFrustum значение TOptional<FConvexVolume>()
19 Объявляет — const ULocalPlayer* LocalPlayer = PlayerController.IsValid() ? PlayerController->GetLocalPlayer() : nullptr;
21 Если (LocalPlayer)
23   Если (InContext.bAnySourcesUseFrustumCulling)
25     Если (LocalPlayer->ViewportClient)
27       Объявляет — FSceneViewProjectionData ProjectionData;
29       Если (LocalPlayer->GetProjectionData(LocalPlayer->ViewportClient->Viewport, ProjectionData))
31         Объявляет — FConvexVolume ConvexVolume;
32         Вызывает GetViewFrustumBounds(ConvexVolume, ProjectionData.ComputeViewProjectionMatrix(), /*bUseNearPlane=*/true, /*bUseFarPlane=*/true)
34         Записывает в ViewFrustum значение ConvexVolume
39   Объявляет — FVector CameraLocation;
40   Объявляет — FRotator CameraRotation;
41   Вызывает PlayerController->GetPlayerViewPoint(CameraLocation, CameraRotation)
42   Записывает в CachedPosition значение CameraLocation
43   Записывает в CachedDirection значение CameraRotation.Vector()
45 Иначе
47   Вызывает CachedPosition.Reset()
48   Вызывает CachedDirection.Reset()
```

<a id="sym-571659"></a>

## UPCGGenSourcePlayer::GetPosition

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourcePlayer.cpp, строка 52 · function

```
TOptional<FVector> UPCGGenSourcePlayer::GetPosition() const
```

AST · строки 52–55

```
54 Возвращает CachedPosition
```

<a id="sym-571660"></a>

## UPCGGenSourcePlayer::GetDirection

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourcePlayer.cpp, строка 57 · function

```
TOptional<FVector> UPCGGenSourcePlayer::GetDirection() const
```

AST · строки 57–60

```
59 Возвращает CachedDirection
```

<a id="sym-571661"></a>

## UPCGGenSourcePlayer::SetPlayerController

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourcePlayer.cpp, строка 62 · function

```
void UPCGGenSourcePlayer::SetPlayerController(const APlayerController * InPlayerController)
```

Выполняет присваивание PlayerController из InPlayerController. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в PlayerController значение InPlayerController
```

<a id="sym-571662"></a>

## UPCGGenSourcePlayer::IsLocal

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourcePlayer.cpp, строка 67 · function

```
bool UPCGGenSourcePlayer::IsLocal() const
```

AST · строки 67–77

```
69 Если (const APlayerController* PlayerControllerPtr = PlayerController.Get())
71   Возвращает PlayerControllerPtr->IsLocalController()
73 Иначе
75   Возвращает false
```

<a id="sym-571663"></a>

## UPCGGenSourceWPStreamingSource::GetPosition

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceWPStreamingSource.cpp, строка 9 · function

```
TOptional<FVector> UPCGGenSourceWPStreamingSource::GetPosition() const
```

AST · строки 9–12

```
11 Возвращает StreamingSource ? StreamingSource->Location : TOptional<FVector>()
```

<a id="sym-571664"></a>

## UPCGGenSourceWPStreamingSource::GetDirection

Plugins/PCG/Source/PCG/Private/RuntimeGen/GenSources/PCGGenSourceWPStreamingSource.cpp, строка 14 · function

```
TOptional<FVector> UPCGGenSourceWPStreamingSource::GetDirection() const
```

AST · строки 14–17

```
16 Возвращает StreamingSource ? StreamingSource->Rotation.Vector() : TOptional<FVector>()
```

<a id="sym-571665"></a>

## FPCGGenSourceManager::FPCGGenSourceManager

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 42 · function

```
FPCGGenSourceManager::FPCGGenSourceManager(const FPCGRuntimeGenContext & InContext)
```

AST · строки 42–48

```
43 Инициализирует — : Context(InContext)
45 Ветка препроцессора — #if WITH_EDITOR
46   Записывает в EditorCameraGenSource значение NewObject<UPCGGenSourceEditorCamera>()
```

<a id="sym-571666"></a>

## FPCGGenSourceManager::~FPCGGenSourceManager

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 50 · function

```
FPCGGenSourceManager::~FPCGGenSourceManager()
```

AST · строки 50–54

```
52 Вызывает FGameModeEvents::GameModePostLoginEvent.RemoveAll(this)
53 Вызывает FGameModeEvents::GameModeLogoutEvent.RemoveAll(this)
```

<a id="sym-571667"></a>

## FPCGGenSourceManager::GetAllGenSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 56 · function

```
TSet<IPCGGenSourceBase * > FPCGGenSourceManager::GetAllGenSources(const APCGWorldActor * InPCGWorldActor)
```

AST · строки 56–114

```
58 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGenSourceManager::GetAllGenSources)
60 Если (bDirty)
62   Вызывает UpdatePerTickGenSources(InPCGWorldActor)
65 Объявляет — TSet<IPCGGenSourceBase*> AllGenSources;
66 Вызывает AllGenSources.Reserve(RegisteredGenSources.Num() + RegisteredNamedGenSources.Num())
68 Перебор — for (TScriptInterface<IPCGGenSourceBase> GenSource : RegisteredGenSources)
70   Если (GenSource)
72     Если (bDirty)
74       Вызывает GenSource->Tick(Context)
77     Вызывает AllGenSources.Add(GenSource.GetInterface())
81 Перебор — for (const TPair<FName, TScriptInterface<IPCGGenSourceBase>>& NamedGenSource : RegisteredNamedGenSources)
83   Если (NamedGenSource.Value)
85     Если (bDirty)
87       Вызывает NamedGenSource.Value->Tick(Context)
90     Вызывает AllGenSources.Add(NamedGenSource.Value.GetInterface())
95 Вызывает GatherWorldPartitionGenSources(AllGenSources)
97 Ветка препроцессора — #if WITH_EDITOR
99   Если (EditorCameraGenSource && EditorCameraGenSource->EditorViewportClient)
101     Если (bDirty)
103       Вызывает EditorCameraGenSource->Tick(Context)
106     Вызывает AllGenSources.Add(EditorCameraGenSource)
111 Записывает в bDirty значение false
113 Возвращает AllGenSources
```

<a id="sym-571668"></a>

## FPCGGenSourceManager::GetUniqueGenSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 116 · function

```
void FPCGGenSourceManager::GetUniqueGenSources(const FPCGRuntimeGenContext & InContext,TSet<IPCGGenSourceBase * > & OutUniqueGenSources)
```

AST · строки 116–129

```
118 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGGenSourceManager::GetUniqueGenSources)
120 Объявляет — TSet<IPCGGenSourceBase*> AllGenSources = GetAllGenSources(InContext.PCGWorldActor);
122 Перебор — for (IPCGGenSourceBase* GenSource : AllGenSources)
124   Если (GenSource->GetPosition().IsSet() && Algo::NoneOf(OutUniqueGenSources, [&InContext, GenSource](const IPCGGenSourceBase* InAddedGenSource) { return InAddedGenSource && InAddedGenSource->IsEquivalent(GenSource, InContext); }))
126     Вызывает OutUniqueGenSources.Add(GenSource)
```

<a id="sym-571669"></a>

## FPCGGenSourceManager::GetUniqueGenSources::__anond18f72500102

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 124 · function

```
FPCGGenSourceManager::GetUniqueGenSources::__anond18f72500102(const IPCGGenSourceBase* InAddedGenSource)
```

Лямбда AST · строки 124–124

```
124 Захват лямбды — [&InContext, GenSource]
124 Возвращает InAddedGenSource && InAddedGenSource->IsEquivalent(GenSource, InContext)
```

<a id="sym-571670"></a>

## FPCGGenSourceManager::RegisterGenSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 131 · function

```
bool FPCGGenSourceManager::RegisterGenSource(IPCGGenSourceBase * InGenSource,FName InGenSourceName)
```

AST · строки 131–158

```
133 Если (UPCGGenSourceComponent* GenSourceComponent = Cast<UPCGGenSourceComponent>(InGenSource))
135   Если (GenSourceComponent->GetWorld() != Context.World)
137     Возвращает false
141 Объявляет — TScriptInterface<IPCGGenSourceBase> InterfacePtr(Cast<UObject>(InGenSource));
142 Если (InGenSourceName == NAME_None)
144   Возвращает RegisteredGenSources.Add(InterfacePtr).IsValidId()
146 Иначе
148   Если (RegisteredNamedGenSources.Find(InGenSourceName))
150     Возвращает false
152   Иначе
154     Вызывает RegisteredNamedGenSources.Add(InGenSourceName, InterfacePtr)
155     Возвращает true
```

<a id="sym-571671"></a>

## FPCGGenSourceManager::UnregisterGenSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 160 · function

```
bool FPCGGenSourceManager::UnregisterGenSource(const IPCGGenSourceBase * InGenSource)
```

AST · строки 160–187

```
162 Если (const UPCGGenSourceComponent* GenSourceComponent = Cast<UPCGGenSourceComponent>(InGenSource))
164   Если (GenSourceComponent->GetWorld() != Context.World)
166     Возвращает false
172 Объявляет — TScriptInterface<IPCGGenSourceBase> InterfacePtr(Cast<UObject>(const_cast<IPCGGenSourceBase*>(InGenSource)));
173 Если (RegisteredGenSources.Remove(InterfacePtr) > 0)
175   Возвращает true
177 Иначе
179   Если (const FName* GenSourceNamePtr = RegisteredNamedGenSources.FindKey(InterfacePtr))
181     Объявляет — FName GenSourceName = *GenSourceNamePtr;
182     Возвращает UnregisterGenSource(GenSourceName)
186 Возвращает false
```

<a id="sym-571672"></a>

## FPCGGenSourceManager::UnregisterGenSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 189 · function

```
bool FPCGGenSourceManager::UnregisterGenSource(FName InGenSourceName)
```

AST · строки 189–193

```
192 Возвращает RegisteredNamedGenSources.Remove(InGenSourceName) > 0
```

<a id="sym-571673"></a>

## FPCGGenSourceManager::UpdatePerTickGenSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 195 · function

```
void FPCGGenSourceManager::UpdatePerTickGenSources(const APCGWorldActor * InPCGWorldActor)
```

AST · строки 195–269

```
198 Объявляет — TSet<APlayerController*> CurrentControllers;
200 Объявляет — const bool bIsServer = PCGHelpers::IsListenServer(Context.World) || PCGHelpers::IsDedicatedServer(Context.World);
201 Объявляет — const int32 ServerMode = PCGGenSourceManager::CVarServerRuntimeGenerationMode.GetValueOnAnyThread();
203 Если (InPCGWorldActor->bTreatPlayerControllersAsGenerationSources && (!bIsServer || ServerMode > 0))
206   Цикл — for (auto It = Context.World->GetPlayerControllerIterator(); It; ++It)
208     Объявляет — APlayerController* PlayerController = It->Get();
209     Если (!PlayerController)
211       Переходит к следующей итерации — continue;
214     Если (bIsServer && ServerMode == static_cast<std::underlying_type_t<PCGGenSourceManager::EPCGServerMode>>(PCGGenSourceManager::EPCGServerMode::Local) && !PlayerController->IsLocalController())
216       Переходит к следующей итерации — continue;
219     Вызывает CurrentControllers.Add(PlayerController)
221     Если (TScriptInterface<IPCGGenSourceBase>* FoundSource = RegisteredNamedGenSources.Find(PlayerController->GetFName()))
224       Если (UPCGGenSourcePlayer* SourcePlayer = Cast<UPCGGenSourcePlayer>(FoundSource->GetInterface()))
226         Вызывает SourcePlayer->SetPlayerController(PlayerController)
229     Иначе
231       Объявляет — UPCGGenSourcePlayer* GenSource = NewObject<UPCGGenSourcePlayer>();
232       Вызывает GenSource->SetPlayerController(PlayerController)
233       Вызывает RegisterGenSource(GenSource, PlayerController->GetFName())
239 Цикл — for (TMap<FName, TScriptInterface<IPCGGenSourceBase>>::TIterator It = RegisteredNamedGenSources.CreateIterator(); It; ++It)
241   Объявляет — const UPCGGenSourcePlayer* SourcePlayer = Cast<UPCGGenSourcePlayer>(It.Value().GetInterface());
242   Если (SourcePlayer && !CurrentControllers.Contains(SourcePlayer->GetPlayerController().Get()))
244     Вызывает It.RemoveCurrent()
249 Вызывает UpdateWorldPartitionGenSources(InPCGWorldActor)
251 Ветка препроцессора — #if WITH_EDITOR
252   Записывает в EditorCameraGenSource->EditorViewportClient значение nullptr
255   Если (IPCGEditorModule::ShouldTreatViewportAsGenerationSource(InPCGWorldActor) && !Context.World->IsGameWorld() && GEditor)
257     Если (FViewport* Viewport = GEditor->GetActiveViewport())
259       Если (FEditorViewportClient* ViewportClient = static_cast<FEditorViewportClient*>(Viewport->GetClient()))
261         Если (ViewportClient->IsVisible())
263           Записывает в EditorCameraGenSource->EditorViewportClient значение ViewportClient
```

<a id="sym-571674"></a>

## FPCGGenSourceManager::GatherWorldPartitionGenSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 271 · function

```
void FPCGGenSourceManager::GatherWorldPartitionGenSources(TSet<IPCGGenSourceBase * > & OutGenSources) const
```

AST с фрагментами · строки 271–287

```
273 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
286 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571675"></a>

## FPCGGenSourceManager::UpdateWorldPartitionGenSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 289 · function

```
void FPCGGenSourceManager::UpdateWorldPartitionGenSources(const APCGWorldActor * InPCGWorldActor)
```

AST с фрагментами · строки 289–335

```
291 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Deprecated : UPCGGenSourceComponent should be used instead // Start by updating, adding and removing WP generation sources if it's needed. // Note: GetStreamingSources only works in GameWorld, so StreamingSources do not act as generation sources in editor. const TArray<FWorldPartitionStreamingSource>* WPStreamingSources = nullptr;
297 Если (InPCGWorldActor->bEnableWorldPartitionGenerationSources && InPCGWorldActor->GetWorld() && InPCGWorldActor->GetWorld()->GetWorldPartition())
302   Если (!bLoggedWorldPartitionGenSourceWarning && InPCGWorldActor->GetWorld()->IsGameWorld())
304     Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] APCGWorldActor::bEnableWorldPartitionGenerationSources is deprecated and will be removed. You can disable this property to remove the warning. By default, player controllers act as generation sources and you can use UPCGGenSourceComponent to provide custom generation sources.")
305     Записывает в bLoggedWorldPartitionGenSourceWarning значение true
308   Записывает в WPStreamingSources значение &InPCGWorldActor->GetWorld()->GetWorldPartition()->GetStreamingSources()
311 Объявляет — const int NumWPStreamingSources = WPStreamingSources ? WPStreamingSources->Num() : 0;
312 Объявляет — const int NumWPGenerationSources = WorldPartitionGenSources.Num();
313 Объявляет — const int NumGenerationSourcesToUpdate = FMath::Min(NumWPStreamingSources, NumWPGenerationSources);
314 Объявляет — const int NumGenerationSourcesToRemove = FMath::Max(0, NumWPGenerationSources - NumWPStreamingSources);
315 Объявляет — const int NumGenerationSourcesToAdd = FMath::Max(0, NumWPStreamingSources - NumWPGenerationSources);
316 Вызывает check((NumGenerationSourcesToRemove == 0 && NumGenerationSourcesToAdd == 0) || ((NumGenerationSourcesToRemove > 0) != (NumGenerationSourcesToAdd > 0)))
318 Цикл — for (int I = 0; I < NumGenerationSourcesToAdd; ++I)
320   Объявляет — UPCGGenSourceWPStreamingSource* GenSource = WorldPartitionGenSources.Add_GetRef(NewObject<UPCGGenSourceWPStreamingSource>());
323 Вызывает check((NumGenerationSourcesToUpdate + NumGenerationSourcesToAdd == 0) || WPStreamingSources)
325 Если (WPStreamingSources)
327   Цикл — for (int I = 0; I < NumGenerationSourcesToUpdate + NumGenerationSourcesToAdd; ++I)
329     Записывает в WorldPartitionGenSources[I]->StreamingSource значение &(*WPStreamingSources)[I]
333 Вызывает WorldPartitionGenSources.SetNum(NumGenerationSourcesToUpdate + NumGenerationSourcesToAdd)
334 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-571676"></a>

## FPCGGenSourceManager::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 337 · function

```
void FPCGGenSourceManager::AddReferencedObjects(FReferenceCollector & Collector)
```

AST с фрагментами · строки 337–356

```
339 Ветка препроцессора — #if WITH_EDITOR
340   Вызывает Collector.AddReferencedObject(EditorCameraGenSource)
343 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Collector.AddReferencedObjects(WorldPartitionGenSources);
345 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (TScriptInterface<IPCGGenSourceBase>& GenSource : RegisteredGenSources)
349 Вызывает GenSource.AddReferencedObjects(Collector)
352 Перебор — for (auto& KeyValuePair : RegisteredNamedGenSources)
354   Вызывает KeyValuePair.Value.AddReferencedObjects(Collector)
```

<a id="sym-571677"></a>

## FPCGGenSourceManager::FPCGGenSourceManager

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGGenSourceManager.cpp, строка 359 · function

```
FPCGGenSourceManager::FPCGGenSourceManager(const UWorld * InWorld)
```

AST · строки 359–363

```
360 Инициализирует — : Context(FallBackContext) , FallBackContext(FPCGRuntimeGenContext{ .World = const_cast<UWorld*>(InWorld), .bAnyRuntimeGenSourcesExist = true, .bAnySourcesUseFrustumCulling = true, .bAnySourcesUse2DGrids = true, .bAnySourcesUse3DGrids = true })
362 Пустое тело функции.
```

<a id="sym-571678"></a>

## PCGRuntimeGenChangeDetection::FDetector::FCachedState::UpdateFromInputs

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenChangeDetection.cpp, строка 19 · function

```
void PCGRuntimeGenChangeDetection::FDetector::FCachedState::UpdateFromInputs(const FDetectionInputs & InInputs)
```

Границы Ctags · строки 19–33

```
21 Записывает в GenSourcePosition значение InInputs.GetGenSource()->GetPosition()
23 Если (InInputs.UseGenSourceDirection())
25   Записывает в GenSourceDirection значение InInputs.GetGenSource()->GetDirection()
27 Иначе
29   Вызывает GenSourceDirection.Reset()
32 Записывает в GenerationRadiusMultiplier значение InInputs.GetGenerationRadiusMultiplier()
```

<a id="sym-571679"></a>

## PCGRuntimeGenChangeDetection::FDetector::FCachedState::ShouldScanCells

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenChangeDetection.cpp, строка 35 · function

```
bool PCGRuntimeGenChangeDetection::FDetector::FCachedState::ShouldScanCells(const FDetectionInputs & InInputs) const
```

Границы Ctags · строки 35–82

```
37 Если (TOptional<FVector> NewPosition = InInputs.GetGenSource()->GetPosition())
39   Если (!GenSourcePosition)
42     Возвращает true
46   Объявляет — const float MaxPositionDelta = (InInputs.GetMinGridSize() == PCGHiGenGrid::UnboundedGridSize()) ? CVarMaxPositionDeltaUnbounded.GetValueOnGameThread() : (CVarMaxPositionDeltaGridProportion.GetValueOnGameThread() * static_cast<float>(InInputs.GetMinGridSize()));
50   Если (FVector::DistSquared(*GenSourcePosition, *NewPosition) > MaxPositionDelta * MaxPositionDelta)
52     Возвращает true
56 Если (InInputs.UseGenSourceDirection())
58   Если (TOptional<FVector> NewDirection = InInputs.GetGenSource()->GetDirection())
60     Если (!GenSourceDirection)
63       Возвращает true
68     Объявляет — const double MinDotProduct = 0.997;
69     Если (FVector::DotProduct(*GenSourceDirection, *NewDirection) < MinDotProduct)
71       Возвращает true
74   Иначе
74     Если (GenSourceDirection)
77       Возвращает true
81 Возвращает false
```

<a id="sym-571680"></a>

## PCGRuntimeGenChangeDetection::FDetector::PreTick

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenChangeDetection.cpp, строка 84 · function

```
void PCGRuntimeGenChangeDetection::FDetector::PreTick()
```

Передаёт управление StateCache.GetKeys с аргументами InputsPendingDeletion. Сам вызов записан как отдельная инструкция.

AST · строки 84–88

```
87 Вызывает StateCache.GetKeys(InputsPendingDeletion)
```

<a id="sym-571681"></a>

## PCGRuntimeGenChangeDetection::FDetector::PostTick

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenChangeDetection.cpp, строка 90 · function

```
void PCGRuntimeGenChangeDetection::FDetector::PostTick()
```

AST · строки 90–99

```
93 Перебор — for (const FDetectionInputs& DetectionInput : InputsPendingDeletion)
95   Вызывает StateCache.Remove(DetectionInput)
98 Вызывает InputsPendingDeletion.Reset()
```

<a id="sym-571682"></a>

## PCGRuntimeGenChangeDetection::FDetector::IsCellScanRequired

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenChangeDetection.cpp, строка 101 · function

```
bool PCGRuntimeGenChangeDetection::FDetector::IsCellScanRequired(const FDetectionInputs & InInputs)
```

AST · строки 101–108

```
104 Вызывает InputsPendingDeletion.Remove(InInputs)
107 Возвращает StateCache.FindOrAdd(InInputs).ShouldScanCells(InInputs)
```

<a id="sym-571683"></a>

## PCGRuntimeGenChangeDetection::FDetector::OnCellsScanned

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenChangeDetection.cpp, строка 110 · function

```
void PCGRuntimeGenChangeDetection::FDetector::OnCellsScanned(const FDetectionInputs & InInputs)
```

AST · строки 110–114

```
113 Вызывает StateCache.FindOrAdd(InInputs).UpdateFromInputs(InInputs)
```

<a id="sym-571684"></a>

## PCGRuntimeGenChangeDetection::FDetector::FlushCachedState

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenChangeDetection.cpp, строка 116 · function

```
void PCGRuntimeGenChangeDetection::FDetector::FlushCachedState(const IPCGGraphExecutionSource * InOptionalOriginalExecutionSource)
```

AST · строки 116–140

```
118 Если (InOptionalOriginalExecutionSource)
120   Объявляет — TArray<FDetectionInputs, TInlineAllocator<32>> KeysToRemove;
122   Перебор — for (const TPair<FDetectionInputs, FCachedState>& Entry : StateCache)
124     Объявляет — const IPCGGraphExecutionSource* ExecutionSource = Entry.Key.GetOriginalExecutionSource();
125     Если (!ExecutionSource || ExecutionSource == InOptionalOriginalExecutionSource)
127       Вызывает KeysToRemove.Add(Entry.Key)
131   Перебор — for (const FDetectionInputs& Key : KeysToRemove)
133     Вызывает StateCache.Remove(Key)
136 Иначе
138   Вызывает StateCache.Empty()
```

<a id="sym-571685"></a>

## UPCGRuntimeGenExecutionSource::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 17 · function

```
void UPCGRuntimeGenExecutionSource::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 17–26

```
19 Вызывает Super::AddReferencedObjects(InThis, Collector)
21 Объявляет — UPCGRuntimeGenExecutionSource* This = CastChecked<UPCGRuntimeGenExecutionSource>(InThis);
23 Ветка препроцессора — #if WITH_EDITOR
24   Вызывает This->ExecutionInspection.AddReferencedObjects(Collector)
```

<a id="sym-571686"></a>

## UPCGRuntimeGenExecutionSource::UPCGRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 28 · function

```
UPCGRuntimeGenExecutionSource::UPCGRuntimeGenExecutionSource(const FObjectInitializer & InObjectInitializer)
```

AST · строки 28–32

```
29 Инициализирует — : Super(InObjectInitializer)
31 Вызывает ExecutionState.SetSource(this)
```

<a id="sym-571687"></a>

## UPCGRuntimeGenExecutionSource::Register

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 34 · function

```
void UPCGRuntimeGenExecutionSource::Register(IPCGGraphExecutionSource * InOwningSource)
```

AST · строки 34–45

```
36 Записывает в OriginalSource значение this
37 Записывает в GridSize значение PCGHiGenGrid::UnboundedGridSize()
39 Вызывает SetOwningSource(InOwningSource)
41 Если (UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(ExecutionState.GetSubsystem()))
43   Вызывает Subsystem->RegisterOrUpdateExecutionSource(this, /*bDoPartitionMapping=*/false)
```

<a id="sym-571688"></a>

## UPCGRuntimeGenExecutionSource::Unregister

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 47 · function

```
void UPCGRuntimeGenExecutionSource::Unregister()
```

AST · строки 47–53

```
49 Если (UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(ExecutionState.GetSubsystem()))
51   Вызывает Subsystem->UnregisterExecutionSource(this)
```

<a id="sym-571689"></a>

## UPCGRuntimeGenExecutionSource::SetOwningSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 55 · function

```
void UPCGRuntimeGenExecutionSource::SetOwningSource(IPCGGraphExecutionSource * InOwningSource)
```

AST · строки 55–79

```
57 Вызывает check(InOwningSource)
59 Если (IsLocalSource())
61   Завершает вызов без значения
64 Записывает в OwningSource значение InOwningSource
66 Ветка препроцессора — #if WITH_EDITOR
67   Вызывает UpdateTrackingCache()
70 Перебор — for (UPCGRuntimeGenExecutionSource* LocalSource : LocalSources)
72   Если (!ensure(LocalSource))
74     Переходит к следующей итерации — continue;
77   Записывает в LocalSource->OwningSource значение OwningSource
```

<a id="sym-571690"></a>

## UPCGRuntimeGenExecutionSource::GetSelfData

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 81 · function

```
UPCGData * UPCGRuntimeGenExecutionSource::GetSelfData() const
```

AST · строки 81–84

```
83 Возвращает SelfData
```

<a id="sym-571691"></a>

## UPCGRuntimeGenExecutionSource::GetSeed

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 86 · function

```
int32 UPCGRuntimeGenExecutionSource::GetSeed() const
```

AST · строки 86–90

```
88 Вызывает check(OwningSource)
89 Возвращает OwningSource->GetExecutionState().GetSeed()
```

<a id="sym-571692"></a>

## UPCGRuntimeGenExecutionSource::GetDebugName

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 92 · function

```
FString UPCGRuntimeGenExecutionSource::GetDebugName() const
```

AST · строки 92–114

```
94 Если (!IsLocalSource())
96   Вызывает check(OwningSource)
97   Возвращает OwningSource->GetExecutionState().GetDebugName()
100 Объявляет — TStringBuilderWithBuffer<TCHAR, 1024> StringBuilder;
102 Обновляет StringBuilder операцией += с FString::Printf(TEXT("PCGRuntimeGenExecutionSource_%d_"), GridSize)
104 Если (Use2DGrid())
106   Обновляет StringBuilder операцией += с FString::Printf(TEXT("%d_%d"), GridCoords.X, GridCoords.Y)
108 Иначе
110   Обновляет StringBuilder операцией += с FString::Printf(TEXT("%d_%d_%d"), GridCoords.X, GridCoords.Y, GridCoords.Z)
113 Возвращает StringBuilder.ToString()
```

<a id="sym-571693"></a>

## UPCGRuntimeGenExecutionSource::GetWorld

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 116 · function

```
UWorld * UPCGRuntimeGenExecutionSource::GetWorld() const
```

AST · строки 116–120

```
118 Вызывает check(OwningSource)
119 Возвращает OwningSource->GetExecutionState().GetWorld()
```

<a id="sym-571694"></a>

## UPCGRuntimeGenExecutionSource::GetTarget

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 122 · function

```
UObject * UPCGRuntimeGenExecutionSource::GetTarget() const
```

AST · строки 122–128

```
124 Вызывает check(OwningSource)
127 Возвращает IsLocalSource() ? nullptr : OwningSource->GetExecutionState().GetTarget()
```

<a id="sym-571695"></a>

## UPCGRuntimeGenExecutionSource::IsActive

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 130 · function

```
bool UPCGRuntimeGenExecutionSource::IsActive() const
```

AST · строки 130–134

```
132 Вызывает check(OwningSource)
133 Возвращает OwningSource->GetExecutionState().IsActive()
```

<a id="sym-571696"></a>

## UPCGRuntimeGenExecutionSource::HasAuthority

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 136 · function

```
bool UPCGRuntimeGenExecutionSource::HasAuthority() const
```

AST · строки 136–140

```
138 Вызывает check(OwningSource)
139 Возвращает OwningSource->GetExecutionState().HasAuthority()
```

<a id="sym-571697"></a>

## UPCGRuntimeGenExecutionSource::GetTransform

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 142 · function

```
FTransform UPCGRuntimeGenExecutionSource::GetTransform() const
```

AST · строки 142–145

```
144 Возвращает IsLocalSource() ? FTransform(FQuat::Identity, (FVector(GridCoords) + FVector(0.5)) * GetGenerationGridSize(), FVector::OneVector) : GetOriginalTransform()
```

<a id="sym-571698"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalTransform

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 147 · function

```
FTransform UPCGRuntimeGenExecutionSource::GetOriginalTransform() const
```

AST · строки 147–151

```
149 Вызывает check(OwningSource)
150 Возвращает OwningSource->GetExecutionState().GetOriginalTransform()
```

<a id="sym-571699"></a>

## UPCGRuntimeGenExecutionSource::GetBoundsInternal

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 153 · function

```
FBox UPCGRuntimeGenExecutionSource::GetBoundsInternal() const
```

AST · строки 153–174

```
155 Если (IsLocalSource())
157   Объявляет — const FVector Center = GetTransform().GetLocation();
158   Объявляет — const FVector::FReal HalfGridSize = GridSize / 2.0;
160   Объявляет — FVector Extent(HalfGridSize, HalfGridSize, HalfGridSize);
163   Если (Use2DGrid())
165     Записывает в Extent.Z значение HALF_WORLD_MAX1
168   Возвращает FBox(Center - Extent, Center + Extent).Overlap(GetOriginalBoundsInternal())
170 Иначе
172   Возвращает GetOriginalBoundsInternal()
```

<a id="sym-571700"></a>

## UPCGRuntimeGenExecutionSource::GetBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 176 · function

```
FBox UPCGRuntimeGenExecutionSource::GetBounds() const
```

AST · строки 176–179

```
178 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::Bounds, [this]() { return GetBoundsInternal(); })
```

<a id="sym-571701"></a>

## UPCGRuntimeGenExecutionSource::GetBounds::__anon08f7130d0102

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 178 · function

```
UPCGRuntimeGenExecutionSource::GetBounds::__anon08f7130d0102()
```

Лямбда AST · строки 178–178

```
178 Захват лямбды — [this]
178 Возвращает GetBoundsInternal()
```

<a id="sym-571702"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalBoundsInternal

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 181 · function

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalBoundsInternal() const
```

AST · строки 181–185

```
183 Вызывает check(OwningSource)
184 Возвращает OwningSource->GetExecutionState().GetOriginalBounds()
```

<a id="sym-571703"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 187 · function

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalBounds() const
```

AST · строки 187–190

```
189 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::OriginalBounds, [this]() { return GetOriginalBoundsInternal(); })
```

<a id="sym-571704"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalBounds::__anon08f7130d0202

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 189 · function

```
UPCGRuntimeGenExecutionSource::GetOriginalBounds::__anon08f7130d0202()
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — [this]
189 Возвращает GetOriginalBoundsInternal()
```

<a id="sym-571705"></a>

## UPCGRuntimeGenExecutionSource::GetLocalSpaceBoundsInternal

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 192 · function

```
FBox UPCGRuntimeGenExecutionSource::GetLocalSpaceBoundsInternal() const
```

AST · строки 192–203

```
194 Если (IsLocalSource())
196   Объявляет — const FBox Bounds = GetBounds();
197   Возвращает Bounds.MoveTo(FVector::ZeroVector)
199 Иначе
201   Возвращает GetOriginalLocalSpaceBoundsInternal()
```

<a id="sym-571706"></a>

## UPCGRuntimeGenExecutionSource::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 205 · function

```
FBox UPCGRuntimeGenExecutionSource::GetLocalSpaceBounds() const
```

AST · строки 205–208

```
207 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::LocalSpaceBounds, [this]() { return GetLocalSpaceBoundsInternal(); })
```

<a id="sym-571707"></a>

## UPCGRuntimeGenExecutionSource::GetLocalSpaceBounds::__anon08f7130d0302

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 207 · function

```
UPCGRuntimeGenExecutionSource::GetLocalSpaceBounds::__anon08f7130d0302()
```

Лямбда AST · строки 207–207

```
207 Захват лямбды — [this]
207 Возвращает GetLocalSpaceBoundsInternal()
```

<a id="sym-571708"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBoundsInternal

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 210 · function

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBoundsInternal() const
```

AST · строки 210–214

```
212 Вызывает check(OwningSource)
213 Возвращает OwningSource->GetExecutionState().GetOriginalLocalSpaceBounds()
```

<a id="sym-571709"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 216 · function

```
FBox UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBounds() const
```

AST · строки 216–219

```
218 Возвращает UPCGSubsystem::GetOrCreateExecutionCacheValue(this, PCGPerExecutionCacheGuids::OriginalLocalSpaceBounds, [this]() { return GetOriginalLocalSpaceBoundsInternal(); })
```

<a id="sym-571710"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBounds::__anon08f7130d0402

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 218 · function

```
UPCGRuntimeGenExecutionSource::GetOriginalLocalSpaceBounds::__anon08f7130d0402()
```

Лямбда AST · строки 218–218

```
218 Захват лямбды — [this]
218 Возвращает GetOriginalLocalSpaceBoundsInternal()
```

<a id="sym-571711"></a>

## UPCGRuntimeGenExecutionSource::GetGraph

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 221 · function

```
UPCGGraph * UPCGRuntimeGenExecutionSource::GetGraph() const
```

AST · строки 221–225

```
223 Вызывает check(OwningSource)
224 Возвращает OwningSource->GetExecutionState().GetGraph()
```

<a id="sym-571712"></a>

## UPCGRuntimeGenExecutionSource::GetGraphInstance

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 227 · function

```
UPCGGraphInstance * UPCGRuntimeGenExecutionSource::GetGraphInstance() const
```

AST · строки 227–231

```
229 Вызывает check(OwningSource)
230 Возвращает OwningSource->GetExecutionState().GetGraphInstance()
```

<a id="sym-571713"></a>

## UPCGRuntimeGenExecutionSource::Cancel

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 233 · function

```
void UPCGRuntimeGenExecutionSource::Cancel()
```

AST · строки 233–239

```
235 Если (GenerationTaskId != InvalidPCGTaskId && ExecutionState.GetSubsystem())
237   Вызывает ExecutionState.GetSubsystem()->CancelGeneration(this)
```

<a id="sym-571714"></a>

## UPCGRuntimeGenExecutionSource::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 241 · function

```
void UPCGRuntimeGenExecutionSource::OnGraphExecutionAborted(bool bQuiet,bool bCleanupUnusedResources)
```

AST · строки 241–257

```
243 Записывает в GenerationTaskId значение InvalidPCGTaskId
245 Если (bCleanupUnusedResources)
247   Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
248   Вызывает ContainerHelper.CleanupUnusedManagedResources()
251 Ветка препроцессора — #if PCG_PROFILING_ENABLED
252   Если (IPCGBaseSubsystem* Subsystem = GetExecutionState().GetSubsystem())
254     Вызывает Subsystem->OnPCGSourceGenerationDone(this, EPCGGenerationStatus::Aborted)
```

<a id="sym-571715"></a>

## UPCGRuntimeGenExecutionSource::IsGenerating

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 259 · function

```
bool UPCGRuntimeGenExecutionSource::IsGenerating() const
```

Результат определяет оператор != для левого операнда GenerationTaskId и правого операнда InvalidPCGTaskId.

AST · строки 259–262

```
261 Возвращает GenerationTaskId != InvalidPCGTaskId
```

<a id="sym-571716"></a>

## UPCGRuntimeGenExecutionSource::IsGenerated

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 264 · function

```
bool UPCGRuntimeGenExecutionSource::IsGenerated() const
```

AST · строки 264–267

```
266 Возвращает bGenerated
```

<a id="sym-571717"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationTaskId

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 269 · function

```
FPCGTaskId UPCGRuntimeGenExecutionSource::GetGenerationTaskId() const
```

AST · строки 269–272

```
271 Возвращает GenerationTaskId
```

<a id="sym-571718"></a>

## UPCGRuntimeGenExecutionSource::Generate

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 274 · function

```
FPCGTaskId UPCGRuntimeGenExecutionSource::Generate(const IPCGGraphExecutionState::FGenerateParams & InGenerateParams)
```

AST · строки 274–315

```
276 Вызывает ClearPerPinGeneratedOutput()
278 Если (UPCGSubsystem* Subsystem = Cast<UPCGSubsystem>(ExecutionState.GetSubsystem()))
280   Объявляет — const FPCGTaskId NewGenerationTaskId = Subsystem->ScheduleGraph(this, InGenerateParams.Dependencies);
282   Если (NewGenerationTaskId != InvalidPCGTaskId)
284     Объявляет — auto PostProcessTask = [WeakThis = TWeakObjectPtr<UPCGRuntimeGenExecutionSource>(this)]() { UPCGRuntimeGenExecutionSource* This = WeakThis.Get(); if (!IsValid(This)) { return true; } PCGGraphExecutionLogging::LogPostProcessGraph(This); This->bGenerated = true; This->GenerationTaskId = InvalidPCGTaskId; #if PCG_PROFILING_ENABLED if (IPCGBaseSubsystem* Subsystem = This->GetExecutionState().GetSubsystem()) { Subsystem->OnPCGSourceGenerationDone(This, EPCGGenerationStatus::Completed); } #endif // PCG_PROFILING_ENABLED return true; };
309     Записывает в GenerationTaskId значение Subsystem->ScheduleGeneric(PostProcessTask, this, /*Dependencies=*/{ NewGenerationTaskId })
310     Возвращает GenerationTaskId
314 Возвращает InvalidPCGTaskId
```

<a id="sym-571719"></a>

## UPCGRuntimeGenExecutionSource::Generate::__anon08f7130d0502

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 285 · function

```
UPCGRuntimeGenExecutionSource::Generate::__anon08f7130d0502()
```

Лямбда AST · строки 285–306

```
284 Захват лямбды — [WeakThis = TWeakObjectPtr<UPCGRuntimeGenExecutionSource>(this)]
286 Объявляет — UPCGRuntimeGenExecutionSource* This = WeakThis.Get();
288 Если (!IsValid(This))
290   Возвращает true
293 Вызывает PCGGraphExecutionLogging::LogPostProcessGraph(This)
295 Записывает в This->bGenerated значение true
296 Записывает в This->GenerationTaskId значение InvalidPCGTaskId
298 Ветка препроцессора — #if PCG_PROFILING_ENABLED
299   Если (IPCGBaseSubsystem* Subsystem = This->GetExecutionState().GetSubsystem())
301     Вызывает Subsystem->OnPCGSourceGenerationDone(This, EPCGGenerationStatus::Completed)
305 Возвращает true
```

<a id="sym-571720"></a>

## UPCGRuntimeGenExecutionSource::Cleanup

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 317 · function

```
FPCGTaskId UPCGRuntimeGenExecutionSource::Cleanup(const IPCGGraphExecutionState::FCleanupParams & InCleanupParams)
```

AST · строки 317–355

```
319 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGRuntimeGenExecutionSource::Cleanup)
322 Если (!InCleanupParams.bImmediate)
324   Возвращает InvalidPCGTaskId
327 Объявляет — FPCGManagedResourceContainerHelper ContainerHelper(this);
328 Вызывает PCGGeneratedResourcesLogging::LogCleanupLocalImmediate(this, InCleanupParams.bReleaseManagedResources, ContainerHelper.GetManagedResourcesCopy())
330 Вызывает Cancel()
332 Вызывает ContainerHelper.Cleanup(InCleanupParams.bReleaseManagedResources)
334 Если (InCleanupParams.bReleaseManagedResources)
336   Записывает в bGenerated значение false
338   Вызывает ClearPerPinGeneratedOutput()
341 Если (!IsLocalSource() && InCleanupParams.bCleanupLocalSources)
343   Перебор — for (UPCGRuntimeGenExecutionSource* LocalSource : LocalSources)
345     Если (LocalSource)
347       Вызывает LocalSource->GetExecutionState().Cleanup(InCleanupParams)
352 Вызывает PCGGeneratedResourcesLogging::LogCleanupLocalImmediateFinished(this, ContainerHelper.GetManagedResourcesCopy())
354 Возвращает InvalidPCGTaskId
```

<a id="sym-571721"></a>

## UPCGRuntimeGenExecutionSource::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 357 · function

```
void UPCGRuntimeGenExecutionSource::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData)
```

AST · строки 357–382

```
359 Объявляет — UE::TWriteScopeLock ScopedWriteLock(PerPinGeneratedOutputLock);
361 Вызывает InData.MarkUsage(EPCGDataUsage::ComponentPerPinOutputData)
363 Объявляет — FPCGDataCollection* FoundExistingData = PerPinGeneratedOutput.Find(InResourceKey);
366 Если (FoundExistingData)
368   Перебор — for (const FPCGTaggedData& ExistingData : FoundExistingData->TaggedData)
370     Если (ExistingData.Data && !InData.TaggedData.FindByPredicate([&ExistingData](const FPCGTaggedData& NewData) { return ExistingData.Data == NewData.Data; }))
372       Вызывает ExistingData.Data->ClearUsage(EPCGDataUsage::ComponentPerPinOutputData)
376   Записывает в *FoundExistingData значение InData
378 Иначе
380   Вызывает PerPinGeneratedOutput.Add(InResourceKey, InData)
```

<a id="sym-571722"></a>

## UPCGRuntimeGenExecutionSource::StoreOutputDataForPin::__anon08f7130d0602

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 370 · function

```
UPCGRuntimeGenExecutionSource::StoreOutputDataForPin::__anon08f7130d0602(const FPCGTaggedData& NewData)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — [&ExistingData]
370 Возвращает ExistingData.Data == NewData.Data
```

<a id="sym-571723"></a>

## UPCGRuntimeGenExecutionSource::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 384 · function

```
const FPCGDataCollection * UPCGRuntimeGenExecutionSource::RetrieveOutputDataForPin(const FString & InResourceKey) const
```

AST · строки 384–388

```
386 Объявляет — UE::TReadScopeLock ScopedReadLock(PerPinGeneratedOutputLock);
387 Возвращает PerPinGeneratedOutput.Find(InResourceKey)
```

<a id="sym-571724"></a>

## UPCGRuntimeGenExecutionSource::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 390 · function

```
FPCGManagedResourceContainer * UPCGRuntimeGenExecutionSource::GetManagedResourceContainer()
```

Применяет унарный оператор & к ManagedResourceContainer и возвращает результат.

AST · строки 390–393

```
392 Возвращает &ManagedResourceContainer
```

<a id="sym-571725"></a>

## UPCGRuntimeGenExecutionSource::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 395 · function

```
FTransactionallySafeCriticalSection * UPCGRuntimeGenExecutionSource::GetManagedResourceContainerLock()
```

Применяет унарный оператор & к ManagedResourcesLock и возвращает результат.

AST · строки 395–398

```
397 Возвращает &ManagedResourcesLock
```

<a id="sym-571726"></a>

## UPCGRuntimeGenExecutionSource::ExecutePreGraph

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 400 · function

```
void UPCGRuntimeGenExecutionSource::ExecutePreGraph(FPCGContext * InContext)
```

AST · строки 400–407

```
402 Вызывает CreateSelfData()
403 Вызывает GetBounds()
404 Вызывает GetOriginalBounds()
405 Вызывает GetLocalSpaceBounds()
406 Вызывает GetOriginalLocalSpaceBounds()
```

<a id="sym-571727"></a>

## UPCGRuntimeGenExecutionSource::GetExtraCapture

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 410 · function

```
const PCGUtils::FExtraCapture & UPCGRuntimeGenExecutionSource::GetExtraCapture() const
```

Границы Ctags · строки 410–413

```
412 Возвращает ExtraCapture
```

<a id="sym-571728"></a>

## UPCGRuntimeGenExecutionSource::GetExtraCapture

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 415 · function

```
PCGUtils::FExtraCapture & UPCGRuntimeGenExecutionSource::GetExtraCapture()
```

Границы Ctags · строки 415–418

```
417 Возвращает ExtraCapture
```

<a id="sym-571729"></a>

## UPCGRuntimeGenExecutionSource::GetInspection

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 420 · function

```
const FPCGGraphExecutionInspection & UPCGRuntimeGenExecutionSource::GetInspection() const
```

Границы Ctags · строки 420–423

```
422 Возвращает ExecutionInspection
```

<a id="sym-571730"></a>

## UPCGRuntimeGenExecutionSource::GetInspection

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 425 · function

```
FPCGGraphExecutionInspection & UPCGRuntimeGenExecutionSource::GetInspection()
```

Границы Ctags · строки 425–428

```
427 Возвращает ExecutionInspection
```

<a id="sym-571731"></a>

## UPCGRuntimeGenExecutionSource::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 432 · function

```
FPCGDynamicTrackingPriority UPCGRuntimeGenExecutionSource::GetDynamicTrackingPriority() const
```

Возвращает результат FPCGDynamicTrackingPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает FPCGDynamicTrackingPriority()
```

<a id="sym-571732"></a>

## UPCGRuntimeGenExecutionSource::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 437 · function

```
void UPCGRuntimeGenExecutionSource::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

Передаёт управление ChangeTracker.RegisterDynamicTracking с аргументами InSettings, InDynamicKeysAndCulling. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает ChangeTracker.RegisterDynamicTracking(InSettings, InDynamicKeysAndCulling)
```

<a id="sym-571733"></a>

## UPCGRuntimeGenExecutionSource::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 442 · function

```
void UPCGRuntimeGenExecutionSource::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

Передаёт управление ChangeTracker.RegisterDynamicTracking с аргументами InKeysToSettings. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает ChangeTracker.RegisterDynamicTracking(InKeysToSettings)
```

<a id="sym-571734"></a>

## UPCGRuntimeGenExecutionSource::GatherTrackingKeys

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 447 · function

```
TArray<FPCGSelectionKey> UPCGRuntimeGenExecutionSource::GatherTrackingKeys() const
```

Возвращает результат ChangeTracker.GatherTrackingKeys без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает ChangeTracker.GatherTrackingKeys()
```

<a id="sym-571735"></a>

## UPCGRuntimeGenExecutionSource::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 452 · function

```
bool UPCGRuntimeGenExecutionSource::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

Возвращает результат ChangeTracker.IsKeyTrackedAndCulled с аргументами Key, bOutIsCulled. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает ChangeTracker.IsKeyTrackedAndCulled(Key, bOutIsCulled)
```

<a id="sym-571736"></a>

## UPCGRuntimeGenExecutionSource::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 457 · function

```
void UPCGRuntimeGenExecutionSource::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

Передаёт управление ChangeTracker.ForEachSettingTrackingKey с аргументами InKey, InCallback. Сам вызов записан как отдельная инструкция.

AST · строки 457–460

```
459 Вызывает ChangeTracker.ForEachSettingTrackingKey(InKey, InCallback)
```

<a id="sym-571737"></a>

## UPCGRuntimeGenExecutionSource::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 462 · function

```
void UPCGRuntimeGenExecutionSource::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceDynamicTrackingKeys)
```

Передаёт управление ChangeTracker.AddLocalSourceDynamicTrackingKeys с аргументами LocalSourceDynamicTrackingKeys. Сам вызов записан как отдельная инструкция.

AST · строки 462–465

```
464 Вызывает ChangeTracker.AddLocalSourceDynamicTrackingKeys(LocalSourceDynamicTrackingKeys)
```

<a id="sym-571738"></a>

## UPCGRuntimeGenExecutionSource::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 467 · function

```
void UPCGRuntimeGenExecutionSource::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & LocalSourceCurrentExecutionTrackingSettings)
```

Передаёт управление ChangeTracker.AddLocalSourceCurrentTrackingKeys с аргументами LocalSourceCurrentExecutionTrackingKeys, LocalSourceCurrentExecutionTrackingSettings. Сам вызов записан как отдельная инструкция.

AST · строки 467–470

```
469 Вызывает ChangeTracker.AddLocalSourceCurrentTrackingKeys(LocalSourceCurrentExecutionTrackingKeys, LocalSourceCurrentExecutionTrackingSettings)
```

<a id="sym-571739"></a>

## UPCGRuntimeGenExecutionSource::IsRefreshInProgress

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 472 · function

```
bool UPCGRuntimeGenExecutionSource::IsRefreshInProgress() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 472–475

```
474 Возвращает false
```

<a id="sym-571740"></a>

## UPCGRuntimeGenExecutionSource::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 477 · function

```
bool UPCGRuntimeGenExecutionSource::WasGeneratedThisSession() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 477–481

```
480 Возвращает true
```

<a id="sym-571741"></a>

## UPCGRuntimeGenExecutionSource::GetOriginalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 484 · function

```
IPCGGraphExecutionSource * UPCGRuntimeGenExecutionSource::GetOriginalSource() const
```

AST · строки 484–487

```
486 Возвращает const_cast<UPCGRuntimeGenExecutionSource*>(OriginalSource)
```

<a id="sym-571742"></a>

## UPCGRuntimeGenExecutionSource::GetLocalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 489 · function

```
IPCGGraphExecutionSource * UPCGRuntimeGenExecutionSource::GetLocalSource(const FPCGGridDescriptor & InGridDescriptor,const FIntVector & InGridCoords) const
```

AST · строки 489–503

```
491 Объявляет — const uint32 LocalGridSize = InGridDescriptor.GetGridSize();
494 Перебор — for (UPCGRuntimeGenExecutionSource* LocalSource : OriginalSource->LocalSources)
496   Если (LocalSource && LocalSource->GetGenerationGridSize() == LocalGridSize && LocalSource->GridCoords == InGridCoords)
498     Возвращает LocalSource
502 Возвращает nullptr
```

<a id="sym-571743"></a>

## UPCGRuntimeGenExecutionSource::IsPartitioned

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 505 · function

```
bool UPCGRuntimeGenExecutionSource::IsPartitioned() const
```

AST · строки 505–509

```
507 Вызывает check(OwningSource)
508 Возвращает OwningSource->GetExecutionState().IsPartitioned()
```

<a id="sym-571744"></a>

## UPCGRuntimeGenExecutionSource::IsLocalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 511 · function

```
bool UPCGRuntimeGenExecutionSource::IsLocalSource() const
```

Результат определяет оператор != для левого операнда this и правого операнда OriginalSource.

AST · строки 511–514

```
513 Возвращает this != OriginalSource
```

<a id="sym-571745"></a>

## UPCGRuntimeGenExecutionSource::Use2DGrid

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 516 · function

```
bool UPCGRuntimeGenExecutionSource::Use2DGrid() const
```

AST · строки 516–520

```
518 Вызывает check(OwningSource)
519 Возвращает OwningSource->GetExecutionState().Use2DGrid()
```

<a id="sym-571746"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationGridSize

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 523 · function

```
uint32 UPCGRuntimeGenExecutionSource::GetGenerationGridSize() const
```

AST · строки 523–526

```
525 Возвращает (IsPartitioned() || IsLocalSource()) ? GridSize : PCGHiGenGrid::UninitializedGridSize()
```

<a id="sym-571747"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationGridCoords

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 528 · function

```
FIntVector UPCGRuntimeGenExecutionSource::GetGenerationGridCoords() const
```

AST · строки 528–531

```
530 Возвращает GridCoords
```

<a id="sym-571748"></a>

## UPCGRuntimeGenExecutionSource::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 533 · function

```
bool UPCGRuntimeGenExecutionSource::IsManagedByRuntimeGenSystem() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 533–536

```
535 Возвращает true
```

<a id="sym-571749"></a>

## UPCGRuntimeGenExecutionSource::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 538 · function

```
const UPCGSchedulingPolicyBase * UPCGRuntimeGenExecutionSource::GetRuntimeGenSchedulingPolicy() const
```

AST · строки 538–542

```
540 Вызывает check(OwningSource)
541 Возвращает OwningSource->GetExecutionState().GetRuntimeGenSchedulingPolicy()
```

<a id="sym-571750"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationRadii

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 544 · function

```
const FPCGRuntimeGenerationRadii & UPCGRuntimeGenExecutionSource::GetGenerationRadii() const
```

Границы Ctags · строки 544–550

```
546 Вызывает check(OwningSource)
548 Объявляет — static const FPCGRuntimeGenerationRadii DefaultGenerationRadii;
549 Возвращает OwningSource->GetExecutionState().GetGenerationRadii()
```

<a id="sym-571751"></a>

## UPCGRuntimeGenExecutionSource::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 552 · function

```
double UPCGRuntimeGenExecutionSource::GetGenerationRadiusFromGrid(uint32 InGrid) const
```

AST · строки 552–556

```
554 Вызывает check(OwningSource)
555 Возвращает OwningSource->GetExecutionState().GetGenerationRadiusFromGrid(InGrid)
```

<a id="sym-571752"></a>

## UPCGRuntimeGenExecutionSource::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 558 · function

```
double UPCGRuntimeGenExecutionSource::GetCleanupRadiusFromGrid(uint32 InGrid) const
```

AST · строки 558–562

```
560 Вызывает check(OwningSource)
561 Возвращает OwningSource->GetExecutionState().GetCleanupRadiusFromGrid(InGrid)
```

<a id="sym-571753"></a>

## UPCGRuntimeGenExecutionSource::CreateLocalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 564 · function

```
UPCGRuntimeGenExecutionSource * UPCGRuntimeGenExecutionSource::CreateLocalSource(uint32 InGridSize,const FIntVector & InGridCoords)
```

AST · строки 564–582

```
566 Вызывает check(IsInGameThread())
568 Если (IsLocalSource() || !IsPartitioned())
570   Возвращает nullptr
573 Объявляет — UPCGRuntimeGenExecutionSource* LocalSource = NewObject<UPCGRuntimeGenExecutionSource>();
574 Записывает в LocalSource->OwningSource значение OwningSource
575 Записывает в LocalSource->OriginalSource значение this
576 Записывает в LocalSource->GridSize значение InGridSize
577 Записывает в LocalSource->GridCoords значение InGridCoords
579 Вызывает LocalSources.Add(LocalSource)
581 Возвращает LocalSource
```

<a id="sym-571754"></a>

## UPCGRuntimeGenExecutionSource::DestroyLocalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 584 · function

```
void UPCGRuntimeGenExecutionSource::DestroyLocalSource(UPCGRuntimeGenExecutionSource * InLocalSource)
```

AST · строки 584–597

```
586 Если (InLocalSource)
588   Объявляет — IPCGGraphExecutionState::FCleanupParams CleanupParams;
589   Записывает в CleanupParams.bImmediate значение true
591   Вызывает InLocalSource->GetExecutionState().Cleanup(CleanupParams)
592   Вызывает InLocalSource->Unregister()
593   Вызывает InLocalSource->MarkAsGarbage()
596 Вызывает LocalSources.Remove(InLocalSource)
```

<a id="sym-571755"></a>

## UPCGRuntimeGenExecutionSource::GetOwningSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 599 · function

```
IPCGGraphExecutionSource * UPCGRuntimeGenExecutionSource::GetOwningSource()
```

AST · строки 599–602

```
601 Возвращает OwningSource
```

<a id="sym-571756"></a>

## UPCGRuntimeGenExecutionSource::ClearPerPinGeneratedOutput

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 604 · function

```
void UPCGRuntimeGenExecutionSource::ClearPerPinGeneratedOutput()
```

AST · строки 604–614

```
606 Объявляет — UE::TWriteScopeLock ScopedWriteLock(PerPinGeneratedOutputLock);
608 Перебор — for (TPair<FString, FPCGDataCollection>& Entry : PerPinGeneratedOutput)
610   Вызывает Entry.Value.ClearUsage(EPCGDataUsage::ComponentPerPinOutputData)
613 Вызывает PerPinGeneratedOutput.Reset()
```

<a id="sym-571757"></a>

## UPCGRuntimeGenExecutionSource::CreateSelfData

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 616 · function

```
void UPCGRuntimeGenExecutionSource::CreateSelfData()
```

AST · строки 616–624

```
618 Вызывает check(IsInGameThread())
620 Объявляет — UPCGVolumeData* VolumeData = NewObject<UPCGVolumeData>();
621 Вызывает VolumeData->Initialize(GetBounds())
623 Записывает в SelfData значение VolumeData
```

<a id="sym-571758"></a>

## UPCGRuntimeGenExecutionSource::UpdateTrackingCache

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionSource.cpp, строка 627 · function

```
bool UPCGRuntimeGenExecutionSource::UpdateTrackingCache(TArray<FPCGSelectionKey> * InOptionalChangedKeys)
```

AST · строки 627–630

```
629 Возвращает ChangeTracker.UpdateTrackingCache(GetGraph(), InOptionalChangedKeys)
```

<a id="sym-571759"></a>

## FPCGRuntimeGenExecutionState::GetSelfData

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 7 · function

```
UPCGData * FPCGRuntimeGenExecutionState::GetSelfData() const
```

AST · строки 7–11

```
9 Вызывает check(Source)
10 Возвращает Source->GetSelfData()
```

<a id="sym-571760"></a>

## FPCGRuntimeGenExecutionState::GetSeed

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 13 · function

```
int32 FPCGRuntimeGenExecutionState::GetSeed() const
```

AST · строки 13–17

```
15 Вызывает check(Source)
16 Возвращает Source->GetSeed()
```

<a id="sym-571761"></a>

## FPCGRuntimeGenExecutionState::GetDebugName

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 19 · function

```
FString FPCGRuntimeGenExecutionState::GetDebugName() const
```

AST · строки 19–23

```
21 Вызывает check(Source)
22 Возвращает Source->GetDebugName()
```

<a id="sym-571762"></a>

## FPCGRuntimeGenExecutionState::GetWorld

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 25 · function

```
UWorld * FPCGRuntimeGenExecutionState::GetWorld() const
```

AST · строки 25–29

```
27 Вызывает check(Source)
28 Возвращает Source->GetWorld()
```

<a id="sym-571763"></a>

## FPCGRuntimeGenExecutionState::GetTarget

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 31 · function

```
UObject * FPCGRuntimeGenExecutionState::GetTarget() const
```

AST · строки 31–35

```
33 Вызывает check(Source)
34 Возвращает Source->GetTarget()
```

<a id="sym-571764"></a>

## FPCGRuntimeGenExecutionState::IsActive

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 37 · function

```
bool FPCGRuntimeGenExecutionState::IsActive() const
```

AST · строки 37–41

```
39 Вызывает check(Source)
40 Возвращает Source->IsActive()
```

<a id="sym-571765"></a>

## FPCGRuntimeGenExecutionState::HasAuthority

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 43 · function

```
bool FPCGRuntimeGenExecutionState::HasAuthority() const
```

AST · строки 43–47

```
45 Вызывает check(Source)
46 Возвращает Source->HasAuthority()
```

<a id="sym-571766"></a>

## FPCGRuntimeGenExecutionState::GetTransform

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 49 · function

```
FTransform FPCGRuntimeGenExecutionState::GetTransform() const
```

AST · строки 49–53

```
51 Вызывает check(Source)
52 Возвращает Source->GetTransform()
```

<a id="sym-571767"></a>

## FPCGRuntimeGenExecutionState::GetOriginalTransform

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 55 · function

```
FTransform FPCGRuntimeGenExecutionState::GetOriginalTransform() const
```

AST · строки 55–59

```
57 Вызывает check(Source)
58 Возвращает Source->GetOriginalTransform()
```

<a id="sym-571768"></a>

## FPCGRuntimeGenExecutionState::GetBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 61 · function

```
FBox FPCGRuntimeGenExecutionState::GetBounds() const
```

AST · строки 61–65

```
63 Вызывает check(Source)
64 Возвращает Source->GetBounds()
```

<a id="sym-571769"></a>

## FPCGRuntimeGenExecutionState::GetOriginalBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 67 · function

```
FBox FPCGRuntimeGenExecutionState::GetOriginalBounds() const
```

AST · строки 67–71

```
69 Вызывает check(Source)
70 Возвращает Source->GetOriginalBounds()
```

<a id="sym-571770"></a>

## FPCGRuntimeGenExecutionState::GetLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 73 · function

```
FBox FPCGRuntimeGenExecutionState::GetLocalSpaceBounds() const
```

AST · строки 73–77

```
75 Вызывает check(Source)
76 Возвращает Source->GetLocalSpaceBounds()
```

<a id="sym-571771"></a>

## FPCGRuntimeGenExecutionState::GetOriginalLocalSpaceBounds

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 79 · function

```
FBox FPCGRuntimeGenExecutionState::GetOriginalLocalSpaceBounds() const
```

AST · строки 79–83

```
81 Вызывает check(Source)
82 Возвращает Source->GetOriginalLocalSpaceBounds()
```

<a id="sym-571772"></a>

## FPCGRuntimeGenExecutionState::GetGraph

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 85 · function

```
UPCGGraph * FPCGRuntimeGenExecutionState::GetGraph() const
```

AST · строки 85–89

```
87 Вызывает check(Source)
88 Возвращает Source->GetGraph()
```

<a id="sym-571773"></a>

## FPCGRuntimeGenExecutionState::GetGraphInstance

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 91 · function

```
UPCGGraphInstance * FPCGRuntimeGenExecutionState::GetGraphInstance() const
```

AST · строки 91–95

```
93 Вызывает check(Source)
94 Возвращает Source->GetGraphInstance()
```

<a id="sym-571774"></a>

## FPCGRuntimeGenExecutionState::Cancel

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 97 · function

```
void FPCGRuntimeGenExecutionState::Cancel()
```

AST · строки 97–101

```
99 Вызывает check(Source)
100 Вызывает Source->Cancel()
```

<a id="sym-571775"></a>

## FPCGRuntimeGenExecutionState::OnGraphExecutionAborted

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 103 · function

```
void FPCGRuntimeGenExecutionState::OnGraphExecutionAborted(bool bQuiet,bool bCleanupUnusedResources)
```

AST · строки 103–107

```
105 Вызывает check(Source)
106 Вызывает Source->OnGraphExecutionAborted(bQuiet, bCleanupUnusedResources)
```

<a id="sym-571776"></a>

## FPCGRuntimeGenExecutionState::IsGenerating

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 109 · function

```
bool FPCGRuntimeGenExecutionState::IsGenerating() const
```

AST · строки 109–113

```
111 Вызывает check(Source)
112 Возвращает Source->IsGenerating()
```

<a id="sym-571777"></a>

## FPCGRuntimeGenExecutionState::IsGenerated

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 115 · function

```
bool FPCGRuntimeGenExecutionState::IsGenerated() const
```

AST · строки 115–119

```
117 Вызывает check(Source)
118 Возвращает Source->IsGenerated()
```

<a id="sym-571778"></a>

## FPCGRuntimeGenExecutionState::GetGenerationTaskId

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 121 · function

```
FPCGTaskId FPCGRuntimeGenExecutionState::GetGenerationTaskId() const
```

AST · строки 121–125

```
123 Вызывает check(Source)
124 Возвращает Source->GetGenerationTaskId()
```

<a id="sym-571779"></a>

## FPCGRuntimeGenExecutionState::Generate

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 127 · function

```
FPCGTaskId FPCGRuntimeGenExecutionState::Generate(const FGenerateParams & InGenerateParams)
```

AST · строки 127–131

```
129 Вызывает check(Source)
130 Возвращает Source->Generate(InGenerateParams)
```

<a id="sym-571780"></a>

## FPCGRuntimeGenExecutionState::Cleanup

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 133 · function

```
FPCGTaskId FPCGRuntimeGenExecutionState::Cleanup(const FCleanupParams & InCleanupParams)
```

AST · строки 133–137

```
135 Вызывает check(Source)
136 Возвращает Source->Cleanup(InCleanupParams)
```

<a id="sym-571781"></a>

## FPCGRuntimeGenExecutionState::StoreOutputDataForPin

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 139 · function

```
void FPCGRuntimeGenExecutionState::StoreOutputDataForPin(const FString & InResourceKey,const FPCGDataCollection & InData) const
```

AST · строки 139–143

```
141 Вызывает check(Source)
142 Вызывает Source->StoreOutputDataForPin(InResourceKey, InData)
```

<a id="sym-571782"></a>

## FPCGRuntimeGenExecutionState::RetrieveOutputDataForPin

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 145 · function

```
const FPCGDataCollection * FPCGRuntimeGenExecutionState::RetrieveOutputDataForPin(const FString & InResourceKey) const
```

AST · строки 145–149

```
147 Вызывает check(Source)
148 Возвращает Source->RetrieveOutputDataForPin(InResourceKey)
```

<a id="sym-571783"></a>

## FPCGRuntimeGenExecutionState::GetManagedResourceContainer

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 151 · function

```
FPCGManagedResourceContainer * FPCGRuntimeGenExecutionState::GetManagedResourceContainer()
```

AST · строки 151–155

```
153 Вызывает check(Source)
154 Возвращает Source->GetManagedResourceContainer()
```

<a id="sym-571784"></a>

## FPCGRuntimeGenExecutionState::GetManagedResourceContainerLock

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 157 · function

```
FTransactionallySafeCriticalSection * FPCGRuntimeGenExecutionState::GetManagedResourceContainerLock()
```

AST · строки 157–161

```
159 Вызывает check(Source)
160 Возвращает Source->GetManagedResourceContainerLock()
```

<a id="sym-571785"></a>

## FPCGRuntimeGenExecutionState::ExecutePreGraph

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 163 · function

```
void FPCGRuntimeGenExecutionState::ExecutePreGraph(FPCGContext * InContext)
```

AST · строки 163–167

```
165 Вызывает check(Source)
166 Вызывает Source->ExecutePreGraph(InContext)
```

<a id="sym-571786"></a>

## FPCGRuntimeGenExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 170 · function

```
const PCGUtils::FExtraCapture & FPCGRuntimeGenExecutionState::GetExtraCapture() const
```

Границы Ctags · строки 170–174

```
172 Вызывает check(Source)
173 Возвращает Source->GetExtraCapture()
```

<a id="sym-571787"></a>

## FPCGRuntimeGenExecutionState::GetExtraCapture

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 176 · function

```
PCGUtils::FExtraCapture & FPCGRuntimeGenExecutionState::GetExtraCapture()
```

Границы Ctags · строки 176–180

```
178 Вызывает check(Source)
179 Возвращает Source->GetExtraCapture()
```

<a id="sym-571788"></a>

## FPCGRuntimeGenExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 182 · function

```
const FPCGGraphExecutionInspection & FPCGRuntimeGenExecutionState::GetInspection() const
```

Границы Ctags · строки 182–186

```
184 Вызывает check(Source)
185 Возвращает Source->GetInspection()
```

<a id="sym-571789"></a>

## FPCGRuntimeGenExecutionState::GetInspection

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 188 · function

```
FPCGGraphExecutionInspection & FPCGRuntimeGenExecutionState::GetInspection()
```

Границы Ctags · строки 188–192

```
190 Вызывает check(Source)
191 Возвращает Source->GetInspection()
```

<a id="sym-571790"></a>

## FPCGRuntimeGenExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 196 · function

```
void FPCGRuntimeGenExecutionState::RegisterDynamicTracking(const UPCGSettings * InSettings,const TArrayView<TPair<FPCGSelectionKey,bool>> & InDynamicKeysAndCulling)
```

AST · строки 196–200

```
198 Вызывает check(Source)
199 Вызывает Source->RegisterDynamicTracking(InSettings, InDynamicKeysAndCulling)
```

<a id="sym-571791"></a>

## FPCGRuntimeGenExecutionState::GetDynamicTrackingPriority

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 202 · function

```
FPCGDynamicTrackingPriority FPCGRuntimeGenExecutionState::GetDynamicTrackingPriority() const
```

AST · строки 202–206

```
204 Вызывает check(Source)
205 Возвращает Source->GetDynamicTrackingPriority()
```

<a id="sym-571792"></a>

## FPCGRuntimeGenExecutionState::RegisterDynamicTracking

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 208 · function

```
void FPCGRuntimeGenExecutionState::RegisterDynamicTracking(const FPCGSelectionKeyToSettingsMap & InKeysToSettings)
```

AST · строки 208–212

```
210 Вызывает check(Source)
211 Вызывает Source->RegisterDynamicTracking(InKeysToSettings)
```

<a id="sym-571793"></a>

## FPCGRuntimeGenExecutionState::GatherTrackingKeys

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 214 · function

```
TArray<FPCGSelectionKey> FPCGRuntimeGenExecutionState::GatherTrackingKeys() const
```

AST · строки 214–218

```
216 Вызывает check(Source)
217 Возвращает Source->GatherTrackingKeys()
```

<a id="sym-571794"></a>

## FPCGRuntimeGenExecutionState::IsKeyTrackedAndCulled

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 220 · function

```
bool FPCGRuntimeGenExecutionState::IsKeyTrackedAndCulled(const FPCGSelectionKey & Key,bool & bOutIsCulled) const
```

AST · строки 220–224

```
222 Вызывает check(Source)
223 Возвращает Source->IsKeyTrackedAndCulled(Key, bOutIsCulled)
```

<a id="sym-571795"></a>

## FPCGRuntimeGenExecutionState::ForEachSettingTrackingKey

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 226 · function

```
void FPCGRuntimeGenExecutionState::ForEachSettingTrackingKey(const FPCGSelectionKey & InKey,const TFunctionRef<void (const FPCGSelectionKey &,const FPCGSettingsAndCulling &)> InCallback) const
```

AST · строки 226–230

```
228 Вызывает check(Source)
229 Вызывает Source->ForEachSettingTrackingKey(InKey, InCallback)
```

<a id="sym-571796"></a>

## FPCGRuntimeGenExecutionState::AddLocalSourceDynamicTrackingKeys

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 232 · function

```
void FPCGRuntimeGenExecutionState::AddLocalSourceDynamicTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceDynamicTrackingKeys)
```

AST · строки 232–236

```
234 Вызывает check(Source)
235 Вызывает Source->AddLocalSourceDynamicTrackingKeys(LocalSourceDynamicTrackingKeys)
```

<a id="sym-571797"></a>

## FPCGRuntimeGenExecutionState::AddLocalSourceCurrentTrackingKeys

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 238 · function

```
void FPCGRuntimeGenExecutionState::AddLocalSourceCurrentTrackingKeys(const FPCGSelectionKeyToSettingsMap & LocalSourceCurrentExecutionTrackingKeys,const TSet<const UPCGSettings * > & LocalSourceCurrentExecutionTrackingSettings)
```

AST · строки 238–242

```
240 Вызывает check(Source)
241 Вызывает Source->AddLocalSourceCurrentTrackingKeys(LocalSourceCurrentExecutionTrackingKeys, LocalSourceCurrentExecutionTrackingSettings)
```

<a id="sym-571798"></a>

## FPCGRuntimeGenExecutionState::IsRefreshInProgress

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 244 · function

```
bool FPCGRuntimeGenExecutionState::IsRefreshInProgress() const
```

AST · строки 244–248

```
246 Вызывает check(Source)
247 Возвращает Source->IsRefreshInProgress()
```

<a id="sym-571799"></a>

## FPCGRuntimeGenExecutionState::WasGeneratedThisSession

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 250 · function

```
bool FPCGRuntimeGenExecutionState::WasGeneratedThisSession() const
```

AST · строки 250–254

```
252 Вызывает check(Source)
253 Возвращает Source->WasGeneratedThisSession()
```

<a id="sym-571800"></a>

## FPCGRuntimeGenExecutionState::GetOriginalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 257 · function

```
IPCGGraphExecutionSource * FPCGRuntimeGenExecutionState::GetOriginalSource() const
```

AST · строки 257–261

```
259 Вызывает check(Source)
260 Возвращает Source->GetOriginalSource()
```

<a id="sym-571801"></a>

## FPCGRuntimeGenExecutionState::GetLocalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 263 · function

```
IPCGGraphExecutionSource * FPCGRuntimeGenExecutionState::GetLocalSource(const FPCGGridDescriptor & GridDescriptor,const FIntVector & CellCoords) const
```

AST · строки 263–267

```
265 Вызывает check(Source)
266 Возвращает Source->GetLocalSource(GridDescriptor, CellCoords)
```

<a id="sym-571802"></a>

## FPCGRuntimeGenExecutionState::IsPartitioned

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 269 · function

```
bool FPCGRuntimeGenExecutionState::IsPartitioned() const
```

AST · строки 269–273

```
271 Вызывает check(Source)
272 Возвращает Source->IsPartitioned()
```

<a id="sym-571803"></a>

## FPCGRuntimeGenExecutionState::IsLocalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 275 · function

```
bool FPCGRuntimeGenExecutionState::IsLocalSource() const
```

AST · строки 275–279

```
277 Вызывает check(Source)
278 Возвращает Source->IsLocalSource()
```

<a id="sym-571804"></a>

## FPCGRuntimeGenExecutionState::Use2DGrid

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 281 · function

```
bool FPCGRuntimeGenExecutionState::Use2DGrid() const
```

AST · строки 281–285

```
283 Вызывает check(Source)
284 Возвращает Source->Use2DGrid()
```

<a id="sym-571805"></a>

## FPCGRuntimeGenExecutionState::GetGenerationGridSize

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 288 · function

```
uint32 FPCGRuntimeGenExecutionState::GetGenerationGridSize() const
```

AST · строки 288–292

```
290 Вызывает check(Source)
291 Возвращает Source->GetGenerationGridSize()
```

<a id="sym-571806"></a>

## FPCGRuntimeGenExecutionState::GetGenerationGridCoords

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 294 · function

```
FIntVector FPCGRuntimeGenExecutionState::GetGenerationGridCoords() const
```

AST · строки 294–298

```
296 Вызывает check(Source)
297 Возвращает Source->GetGenerationGridCoords()
```

<a id="sym-571807"></a>

## FPCGRuntimeGenExecutionState::IsManagedByRuntimeGenSystem

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 300 · function

```
bool FPCGRuntimeGenExecutionState::IsManagedByRuntimeGenSystem() const
```

AST · строки 300–304

```
302 Вызывает check(Source)
303 Возвращает Source->IsManagedByRuntimeGenSystem()
```

<a id="sym-571808"></a>

## FPCGRuntimeGenExecutionState::GetRuntimeGenSchedulingPolicy

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 306 · function

```
const UPCGSchedulingPolicyBase * FPCGRuntimeGenExecutionState::GetRuntimeGenSchedulingPolicy() const
```

AST · строки 306–310

```
308 Вызывает check(Source)
309 Возвращает Source->GetRuntimeGenSchedulingPolicy()
```

<a id="sym-571809"></a>

## FPCGRuntimeGenExecutionState::GetGenerationRadii

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 312 · function

```
const FPCGRuntimeGenerationRadii & FPCGRuntimeGenExecutionState::GetGenerationRadii() const
```

Границы Ctags · строки 312–316

```
314 Вызывает check(Source)
315 Возвращает Source->GetGenerationRadii()
```

<a id="sym-571810"></a>

## FPCGRuntimeGenExecutionState::GetGenerationRadiusFromGrid

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 318 · function

```
double FPCGRuntimeGenExecutionState::GetGenerationRadiusFromGrid(uint32 InGrid) const
```

AST · строки 318–322

```
320 Вызывает check(Source)
321 Возвращает Source->GetGenerationRadiusFromGrid(InGrid)
```

<a id="sym-571811"></a>

## FPCGRuntimeGenExecutionState::GetCleanupRadiusFromGrid

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 324 · function

```
double FPCGRuntimeGenExecutionState::GetCleanupRadiusFromGrid(uint32 InGrid) const
```

AST · строки 324–328

```
326 Вызывает check(Source)
327 Возвращает Source->GetCleanupRadiusFromGrid(InGrid)
```

<a id="sym-571812"></a>

## FPCGRuntimeGenExecutionState::SetSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenExecutionState.cpp, строка 330 · function

```
void FPCGRuntimeGenExecutionState::SetSource(UPCGRuntimeGenExecutionSource * InSource)
```

Выполняет присваивание Source из InSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в Source значение InSource
```

<a id="sym-571813"></a>

## PCGRuntimeGenSchedulerHelpers::__anon57f0f3a70102

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 96 · function

```
PCGRuntimeGenSchedulerHelpers::__anon57f0f3a70102()
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — []
97 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
99   Вызывает PCGSubsystem->GetRuntimeGenScheduler()->FlushAllGeneratedActors()
```

<a id="sym-571814"></a>

## PCGRuntimeGenSchedulerHelpers::__anon57f0f3a70202

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 108 · function

```
PCGRuntimeGenSchedulerHelpers::__anon57f0f3a70202(IConsoleVariable*)
```

Лямбда AST · строки 108–113

```
107 Захват лямбды — []
109 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
111   Вызывает PCGSubsystem->GetRuntimeGenScheduler()->FlushAllGeneratedActors()
```

<a id="sym-571815"></a>

## PCGRuntimeGenSchedulerHelpers::FStatsOverlay::BeginTick

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 149 · function

```
void PCGRuntimeGenSchedulerHelpers::FStatsOverlay::BeginTick()
```

AST · строки 149–154

```
151 Записывает в *this значение {}
153 Записывает в TickStartTime значение FPlatformTime::Seconds()
```

<a id="sym-571816"></a>

## PCGRuntimeGenSchedulerHelpers::FStatsOverlay::EndTick

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 156 · function

```
void PCGRuntimeGenSchedulerHelpers::FStatsOverlay::EndTick(const FPCGRuntimeGenScheduler & InRuntimeGenScheduler,const TSet<IPCGGenSourceBase * > & InGenSources)
```

AST с фрагментами · строки 156–206

```
158 Если (CVarEnableDebugOverlay.GetValueOnGameThread())
160   Объявляет — const double ElapsedMs = (FPlatformTime::Seconds() - TickStartTime) * 1000.0;
162   Объявляет — TStringBuilder<0> GenSourceStringBuilder;
163   Перебор — for (const IPCGGenSourceBase* GenSource : InGenSources)
165     Если (GenSource)
167       Объявляет — const TOptional<FVector> Position = GenSource->GetPosition();
168       Объявляет — const TOptional<FVector> Direction = GenSource->GetDirection();
170       Вызывает GenSourceStringBuilder.Appendf(TEXT("        [%s] Position: %s Direction: %s\n"), *GenSource->GetDebugName(), Position ? *Position->ToString() : TEXT("UNSET"), Direction ? *Direction->ToString() : TEXT("UNSET"))
175     Иначе
177       Вызывает GenSourceStringBuilder.Append(TEXT("        NULL SOURCE\n"))
181   Вызывает GEngine->AddOnScreenDebugMessage( /*Key=*/-1, /*TimeToDisplay=*/0.0f, FColor::Yellow, FString::Printf( TEXT("PCG Runtime Generation%s\n") TEXT("    Tick time: %.3fms\n") TEXT("        Generate Calls: %d\n") TEXT("        Cleanup Calls: %d\n") TEXT("        Grid Cell Scans: %d\n") TEXT("    Num Generating Components: %d / %d\n") TEXT("    PA Pool: %d / %d available\n") TEXT("    VT Preloads: %d\n") TEXT("    Unique generation sources:\n%s"), PCGHelpers::IsServer(InRuntimeGenScheduler.Context.World) ? TEXT(" (Server)") : TEXT(""), ElapsedMs, GenerateCallCounter, CleanupCallCounter, GridCellScanCounter, NumGeneratingComponents, FMath::Max(1, CVarNumGeneratingComponentsAtSameTime.GetValueOnGameThread()), InRuntimeGenScheduler.PartitionActorPool.Num(), InRuntimeGenScheduler.PartitionActorPoolSize, VTPreloadCounter, *GenSourceStringBuilder) )
```

<a id="sym-571817"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridDescriptor

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 221 · function

```
FPCGGridDescriptor FPCGRuntimeGenScheduler::FGridGenerationKey::GetGridDescriptor() const
```

Границы Ctags · строки 221–224

```
223 Возвращает FPCGGridDescriptor().SetGridSize(GetGridSize()).SetIsRuntime(true).SetIs2DGrid(Use2DGrid())
```

<a id="sym-571818"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponent

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 227 · function

```
UPCGComponent * FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponent() const
```

Границы Ctags · строки 227–230

```
229 Возвращает Cast<UPCGComponent>(GetOriginalSource())
```

<a id="sym-571819"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponentEvenIfGarbage

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 233 · function

```
UPCGComponent * FPCGRuntimeGenScheduler::FGridGenerationKey::GetOriginalComponentEvenIfGarbage() const
```

Границы Ctags · строки 233–236

```
235 Возвращает Cast<UPCGComponent>(GetOriginalSourceEvenIfGarbage())
```

<a id="sym-571820"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::SetOriginalComponent

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 239 · function

```
void FPCGRuntimeGenScheduler::FGridGenerationKey::SetOriginalComponent(UPCGComponent * InComponent)
```

Передаёт управление SetOriginalSource с аргументами InComponent. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 239–242

```
241 Вызывает SetOriginalSource(InComponent)
```

<a id="sym-571821"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedLocalComponent

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 245 · function

```
IPCGGraphExecutionSource * FPCGRuntimeGenScheduler::FGridGenerationKey::GetCachedLocalComponent() const
```

Возвращает результат GetCachedLocalSource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 245–248

```
247 Возвращает GetCachedLocalSource()
```

<a id="sym-571822"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::SetCachedLocalComponent

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 251 · function

```
void FPCGRuntimeGenScheduler::FGridGenerationKey::SetCachedLocalComponent(IPCGGraphExecutionSource * InLocalComponent) const
```

Передаёт управление SetCachedLocalSource с аргументами InLocalComponent. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 251–254

```
253 Вызывает SetCachedLocalSource(InLocalComponent)
```

<a id="sym-571823"></a>

## FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 256 · function

```
FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler(UWorld * InWorld,FPCGTrackingManager * InTrackingManager)
```

AST · строки 256–313

```
258 Вызывает check(InWorld && InTrackingManager)
260 Записывает в Context.World значение InWorld
262 Записывает в Subsystem значение UPCGSubsystem::GetInstance(Context.World)
263 Записывает в WorldPartitionSubsystem значение Context.World ? UWorld::GetSubsystem<UWorldPartitionSubsystem>(Context.World) : nullptr
265 Записывает в TrackingManager значение InTrackingManager
266 Записывает в GenSourceManager значение new FPCGGenSourceManager(Context)
267 Записывает в bPoolingWasEnabledLastFrame значение PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnablePooling.GetValueOnAnyThread()
268 Записывает в BasePoolSizeLastFrame значение PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationBasePoolSize.GetValueOnAnyThread()
269 Записывает в FramesUntilGeneration значение PCGRuntimeGenSchedulerHelpers::CVarFramesBeforeFirstGenerate.GetValueOnGameThread()
271 Вызывает RefreshContext()
273 Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.AddRaw(this, &FPCGRuntimeGenScheduler::OnLevelStreamingStateChanged)
274 Вызывает FNetworkReplayDelegates::OnPreScrub.AddRaw(this, &FPCGRuntimeGenScheduler::OnNetworkReplayScrub)
275 Вызывает FNetworkReplayDelegates::OnReplayScrubComplete.AddRaw(this, &FPCGRuntimeGenScheduler::OnNetworkReplayScrubComplete)
277 Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
278   Записывает в CVarRefreshSink значение MakeUnique<FAutoConsoleVariableSink>(FConsoleCommandDelegate::CreateRaw(this, &FPCGRuntimeGenScheduler::OnCVarSinkFired))
281 Ветка препроцессора — #if WITH_EDITOR
285   Объявляет — TArray<APCGPartitionActor*> ExistingPoolPartitionActors;
286   Объявляет — int32 NumPartitionActors = 0;
288   Вызывает UPCGActorHelpers::ForEachActorInLevel<APCGPartitionActor>(Context.World->PersistentLevel, [&NumPartitionActors, &ExistingPoolPartitionActors](AActor* InActor) { if (APCGPartitionActor* InPartitionActor = Cast<APCGPartitionActor>(InActor); InPartitionActor && InPartitionActor->HasAnyFlags(RF_Transient) && InPartitionActor->IsRuntimeGenerated()) { NumPartitionActors++; if (InPartitionActor->GetPCGGridSize() > 0) { InPartitionActor->RegisterPCG(); } else { ExistingPoolPartitionActors.Add(InPartitionActor); } } return true; })
306   Если (NumPartitionActors > 0)
308     Вызывает check(PartitionActorPool.IsEmpty())
309     Вызывает PartitionActorPool.Append(ExistingPoolPartitionActors)
310     Записывает в PartitionActorPoolSize значение NumPartitionActors
```

<a id="sym-571824"></a>

## FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler::__anon57f0f3a70302

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 289 · function

```
FPCGRuntimeGenScheduler::FPCGRuntimeGenScheduler::__anon57f0f3a70302(AActor* InActor)
```

Лямбда AST · строки 289–304

```
288 Захват лямбды — [&NumPartitionActors, &ExistingPoolPartitionActors]
290 Если (APCGPartitionActor* InPartitionActor = Cast<APCGPartitionActor>(InActor); InPartitionActor && InPartitionActor->HasAnyFlags(RF_Transient) && InPartitionActor->IsRuntimeGenerated())
292   Операция — NumPartitionActors++
294   Если (InPartitionActor->GetPCGGridSize() > 0)
296     Вызывает InPartitionActor->RegisterPCG()
298   Иначе
300     Вызывает ExistingPoolPartitionActors.Add(InPartitionActor)
303 Возвращает true
```

<a id="sym-571825"></a>

## FPCGRuntimeGenScheduler::~FPCGRuntimeGenScheduler

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 315 · function

```
FPCGRuntimeGenScheduler::~FPCGRuntimeGenScheduler()
```

AST · строки 315–330

```
317 Ветка препроцессора — #if WITH_EDITOR || !UE_BUILD_SHIPPING
318   Если (CVarRefreshSink)
320     Вызывает IConsoleManager::Get().UnregisterConsoleVariableSink_Handle(CVarRefreshSink->Handle)
324 Операция — delete GenSourceManager
325 Записывает в GenSourceManager значение nullptr
327 Вызывает FLevelStreamingDelegates::OnLevelStreamingStateChanged.RemoveAll(this)
328 Вызывает FNetworkReplayDelegates::OnPreScrub.RemoveAll(this)
329 Вызывает FNetworkReplayDelegates::OnReplayScrubComplete.RemoveAll(this)
```

<a id="sym-571826"></a>

## FPCGRuntimeGenScheduler::Tick

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 332 · function

```
void FPCGRuntimeGenScheduler::Tick(APCGWorldActor * InPCGWorldActor,double InDeltaTime,double InEndTime)
```

AST · строки 332–430

```
334 Вызывает check(InPCGWorldActor && GenSourceManager)
338 Если (!ShouldTick(InDeltaTime))
340   Завершает вызов без значения
343 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::Tick)
345 Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
346   Вызывает PCGRuntimeGenSchedulerHelpers::Stats.BeginTick()
349 Вызывает TickCVars(InPCGWorldActor)
351 Записывает в Context.PCGWorldActor значение InPCGWorldActor
354 Вызывает GenSources.Empty(GenSources.Num())
355 Если (Context.bAnyRuntimeGenSourcesExist)
357   Вызывает GenSourceManager->Tick()
358   Вызывает GenSourceManager->GetUniqueGenSources(Context, GenSources)
361 Если (!CachedPrimingInfos.IsEmpty() && !GenSources.IsEmpty() && PCGRuntimeGenSchedulerHelpers::CVarEnableVirtualTexturePriming.GetValueOnGameThread())
365   Вызывает TickRequestVirtualTexturePriming(GenSources)
369 Если (!GenSources.IsEmpty() || !GeneratedSources.IsEmpty())
371   Если (PartitionActorPoolSize == 0 && PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnablePooling.GetValueOnAnyThread())
373     Вызывает AddPartitionActorPoolCount(PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationBasePoolSize.GetValueOnAnyThread())
379 Если (FramesUntilGeneration > 0)
381   Операция — --FramesUntilGeneration
382   Завершает вызов без значения
385 Вызывает CleanupDelayedRefreshSources()
389 Если (!GenSources.IsEmpty())
391   Объявляет — FTickQueueSourcesForGenerationInputs Inputs;
392   Записывает в Inputs.GenSources значение &GenSources
393   Записывает в Inputs.PCGWorldActor значение InPCGWorldActor
394   Записывает в Inputs.AllPartitionedExecutionSources значение TrackingManager->GetAllRegisteredPartitionedExecutionSources()
395   Записывает в Inputs.AllNonPartitionedExecutionSources значение TrackingManager->GetAllRegisteredNonPartitionedExecutionSources()
396   Записывает в Inputs.GeneratedSources значение &GeneratedSources
398   Вызывает ChangeDetector.PreTick()
399   Вызывает TickQueueSourcesForGeneration(Inputs, SourcesToGenerate)
400   Вызывает ChangeDetector.PostTick()
405 Если (!GeneratedSources.IsEmpty() && (GenSources.IsEmpty() || bCleanupScanRequired || !IsChangeDetectionEnabled()))
407   Вызывает TickCleanup(GenSources, InPCGWorldActor, InEndTime)
411 Если (!SourcesToGenerate.IsEmpty())
414   Вызывает SourcesToGenerate.ValueSort([](double PrioA, double PrioB)->bool { return PrioA > PrioB; })
418   Вызывает TickScheduleGeneration(SourcesToGenerate)
420   Если (!SourcesToGenerate.IsEmpty())
423     Записывает в TimeToNextTick значение 0.0
427 Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
428   Вызывает PCGRuntimeGenSchedulerHelpers::Stats.EndTick(*this, GenSources)
```

<a id="sym-571827"></a>

## FPCGRuntimeGenScheduler::Tick::__anon57f0f3a70402

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 414 · function

```
bool FPCGRuntimeGenScheduler::Tick::__anon57f0f3a70402(double PrioA, double PrioB)
```

Лямбда AST · строки 414–414

```
414 Захват лямбды — []
414 Возвращает PrioA > PrioB
```

<a id="sym-571828"></a>

## FPCGRuntimeGenScheduler::ShouldTick

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 432 · function

```
bool FPCGRuntimeGenScheduler::ShouldTick(double InDeltaTime)
```

AST · строки 432–524

```
434 Вызывает check(Context.World)
436 Если (!PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnable.GetValueOnGameThread())
438   Возвращает false
441 Если (bSuspendedForReplayScrub)
443   Возвращает false
446 Обновляет TimeToNextTick операцией -= с InDeltaTime
447 Если (TimeToNextTick > 0.0)
449   Возвращает false
451 Записывает в TimeToNextTick значение PCGRuntimeGenSchedulerHelpers::GTimeBetweenTicks
454 Если (PCGHelpers::IsRuntimeOrPIE() && !Context.World->IsGameWorld())
456   Возвращает false
459 Ветка препроцессора — #if WITH_EDITOR
462   Если (!Context.World->IsGameWorld())
464     Объявляет — FViewport* ActiveViewport = GEditor ? GEditor->GetActiveViewport() : nullptr;
467     Объявляет — FEditorViewportClient* ViewportClient = nullptr;
468     Если (ActiveViewport && GEditor)
470       Перебор — for (FEditorViewportClient* Candidate : GEditor->GetAllViewportClients())
472         Если (Candidate && Candidate->Viewport == ActiveViewport)
474           Записывает в ViewportClient значение Candidate
475           Выходит из ближайшего цикла или switch — break;
480     Если (!ViewportClient || !ViewportClient->IsVisible())
482       Возвращает false
487 Если (bContextDirty)
489   Вызывает RefreshContext()
493 Если (!Context.bAnyRuntimeGenSourcesExist && GeneratedSources.IsEmpty() && GeneratedSourcesToRemove.IsEmpty())
495   Возвращает false
499 Если (!bNonSpatialCellFinishedStreaming)
501   Если (WorldPartitionSubsystem && PCGRuntimeGenSchedulerHelpers::CVarEnableWorldStreamingQueries.GetValueOnGameThread())
503     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IsNonSpatialWorldStreamingComplete)
505     Объявляет — FWorldPartitionStreamingQuerySource NonSpatialStreamingQuerySource;
506     Записывает в NonSpatialStreamingQuerySource.bSpatialQuery значение false
508     Записывает в bNonSpatialCellFinishedStreaming значение WorldPartitionSubsystem->IsStreamingCompleted(EWorldPartitionRuntimeCellState::Activated, { NonSpatialStreamingQuerySource }, /*bExactState*/false)
510     Если (!bNonSpatialCellFinishedStreaming)
512       Вызывает UE_LOGF(LogPCG, Verbose, "Holding back tick of Runtime Gen Scheduler because the world is not yet loaded.")
513       Возвращает false
516   Иначе
519     Записывает в bNonSpatialCellFinishedStreaming значение true
523 Возвращает true
```

<a id="sym-571829"></a>

## FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 526 · function

```
void FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration(const FTickQueueSourcesForGenerationInputs & Inputs,TMap<FGridGenerationKey,double> & OutSourcesToGenerate)
```

AST · строки 526–992

```
530 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration)
532 Вызывает check(Inputs.PCGWorldActor && Inputs.GenSources)
537 Объявляет — auto AddSourceToGenerate = [&OutSourcesToGenerate](FGridGenerationKey& InKey, const IPCGGenSourceBase* InGenSource, const UPCGSchedulingPolicyBase* InPolicy, const FBox& InSourceBounds, bool bInUse2DGrid) { const double PolicyPriority = InPolicy ? InPolicy->CalculatePriority(InGenSource, InSourceBounds, bInUse2DGrid) : 0.0; double Priority = FMath::Clamp(PolicyPriority, 0.0, 1.0); if (PolicyPriority != Priority) { UE_LOGF(LogPCG, Warning, "Priority from runtime generation policy (%lf) outside [0.0, 1.0] range, clamped.", PolicyPriority); } // Generate largest grid to smallest (and unbounded is larger than any grid). const uint32 GridSize = InKey.GetGridSize(); Priority += GridSize; double* ExistingPriority = OutSourcesToGenerate.Find(InKey); if (!ExistingPriority) { OutSourcesToGenerate.Add(InKey, Priority); } else if (Priority > *ExistingPriority) { // If this generation source prioritizes this grid cell higher, then bump the priority. *ExistingPriority = Priority; } };
563 Объявляет — TArray<FWorldPartitionStreamingQuerySource> StreamingQuerySources;
564 Вызывает StreamingQuerySources.Reserve(1)
566 Объявляет — bool bCheckStreaming = false;
568 Если (WorldPartitionSubsystem && PCGRuntimeGenSchedulerHelpers::CVarEnableWorldStreamingQueries.GetValueOnGameThread())
570   Объявляет — FWorldPartitionStreamingQuerySource& QuerySource = StreamingQuerySources.Emplace_GetRef();
571   Записывает в QuerySource.bSpatialQuery значение true
572   Записывает в QuerySource.bUseGridLoadingRange значение false
573   Записывает в QuerySource.bDataLayersOnly значение false
574   Записывает в bCheckStreaming значение true
577 Объявляет — auto IsWorldStreamingComplete = [WorldPartitionSubsystem=WorldPartitionSubsystem, &StreamingQuerySources, &CachedStreamingQueryResults=CachedStreamingQueryResults](const FVector& InLocation, float InGridSize, const TSet<FName>& InTargetGrids, uint64 InTargetGridsHash) { FStreamingCompleteQueryKey Key{ InLocation, InGridSize, InTargetGridsHash }; if (bool* FoundResult = CachedStreamingQueryResults.Find(Key)) { return *FoundResult; } TRACE_CPUPROFILER_EVENT_SCOPE(IsWorldStreamingComplete); // @todo_pcg: We should be querying a box instead of a radius. As is, this will miss corners, but maybe this is preferable to // dilating the streaming query radius to circumscribe the volume, which could induce significantly more generation latency. StreamingQuerySources[0].Radius = InGridSize / 2.0f; StreamingQuerySources[0].Location = InLocation; StreamingQuerySources[0].TargetGrids = InTargetGrids; const bool bIsLoaded = WorldPartitionSubsystem->IsStreamingCompleted(EWorldPartitionRuntimeCellState::Activated, StreamingQuerySources, /*bExactState*/ false); CachedStreamingQueryResults.Add(Key, bIsLoaded); if (!bIsLoaded) { UE_LOGF(LogPCG, Verbose, "Holding back generation of cell at (%.2f, %.2f, %.2f), grid size %f, due to world not loaded.", InLocation.X, InLocation.Y, InLocation.Z, InGridSize); } return bIsLoaded; };
606 Объявляет — const bool bDoChangeDetection = IsChangeDetectionEnabled();
607 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
608   Объявляет — const bool bDebugDrawGenerationSources = PCGSystemSwitches::CVarPCGDebugDrawGeneratedCells.GetValueOnGameThread();
612 Перебор — for (IPCGGraphExecutionSource* OriginalExecutionSource : Inputs.AllPartitionedExecutionSources)
614   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::CollectPartitionedSources)
616   Если (!OriginalExecutionSource)
618     Переходит к следующей итерации — continue;
622   Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(OriginalExecutionSource); OriginalComponent && OriginalComponent->UseActorComponentlessGeneration())
624     Переходит к следующей итерации — continue;
627   Объявляет — const IPCGGraphExecutionState& OriginalExecutionState = OriginalExecutionSource->GetExecutionState();
629   Если (!OriginalExecutionState.GetGraph() || !OriginalExecutionState.IsActive())
631     Переходит к следующей итерации — continue;
634   Объявляет — const UPCGSchedulingPolicyBase* Policy = OriginalExecutionState.GetRuntimeGenSchedulingPolicy();
638   Если (OriginalExecutionState.IsManagedByRuntimeGenSystem() && ensure(Policy))
641     Объявляет — const TSet<FName>& PolicyTargetGrids = Policy->GetWorldPartitionTargetGrids();
642     Объявляет — const uint64 PolicyTargetGridsHash = Policy->GetWorldPartitionTargetGridsHash();
644     Объявляет — bool bHasUnbounded = false;
645     Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
646     Вызывает PCGHelpers::GetGenerationGridSizes(OriginalExecutionState.GetGraph(), Inputs.PCGWorldActor, GridSizes, bHasUnbounded)
648     Если (GridSizes.IsEmpty() && !bHasUnbounded)
650       Переходит к следующей итерации — continue;
654     Объявляет — PCGHiGenGrid::FSizeArray WorldStreamingQueryGridSizes;
656     Если (bCheckStreaming)
658       Вызывает WorldStreamingQueryGridSizes.SetNumUninitialized(GridSizes.Num())
660       Цикл — for (int GridIndex = 0; GridIndex < GridSizes.Num(); ++GridIndex)
662         Записывает в WorldStreamingQueryGridSizes[GridIndex] значение PCGHiGenGrid::UninitializedGridSize()
664         Объявляет — PCGHiGenGrid::FSizeArray ParentGridsDescending;
665         Вызывает OriginalExecutionState.GetGraph()->GetParentGridSizes(GridSizes[GridIndex], ParentGridsDescending)
666         Перебор — for (uint32 ParentGridSize : ParentGridsDescending)
668           Если (Policy->DoesGridDependOnWorldStreaming(ParentGridSize) && ensure(ParentGridSize > GridSizes[GridIndex]))
670             Записывает в WorldStreamingQueryGridSizes[GridIndex] значение ParentGridSize
671             Выходит из ближайшего цикла или switch — break;
675         Если (WorldStreamingQueryGridSizes[GridIndex] == PCGHiGenGrid::UninitializedGridSize() && Policy->DoesGridDependOnWorldStreaming(GridSizes[GridIndex]))
677           Записывает в WorldStreamingQueryGridSizes[GridIndex] значение GridSizes[GridIndex]
681     Иначе
683       Вызывает WorldStreamingQueryGridSizes.SetNumZeroed(GridSizes.Num())
686     Объявляет — const uint32 MaxGrid = bHasUnbounded ? PCGHiGenGrid::UnboundedGridSize() : GridSizes[0];
687     Объявляет — const double MaxGenerationRadius = OriginalExecutionState.GetGenerationRadiusFromGrid(MaxGrid);
689     Перебор — for (const IPCGGenSourceBase* GenSource : *Inputs.GenSources)
691       Объявляет — const PCGRuntimeGenChangeDetection::FDetectionInputs ChangeDetectionInputs = { OriginalExecutionSource, GenSource, OriginalExecutionState.GetGenerationRadii(), PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationRadiusMultiplier.GetValueOnGameThread(), Policy->CullsBasedOnDirection(), GridSizes.IsEmpty() ? PCGHiGenGrid::UnboundedGridSize() : GridSizes.Last(), };
701       Если (bDoChangeDetection && !ChangeDetector.IsCellScanRequired(ChangeDetectionInputs))
703         Переходит к следующей итерации — continue;
707       Записывает в bCleanupScanRequired значение true
709       Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
710         Операция — ++PCGRuntimeGenSchedulerHelpers::Stats.GridCellScanCounter
713       Объявляет — const TOptional<FVector> GenSourcePositionOptional = GenSource->GetPosition();
714       Если (!GenSourcePositionOptional.IsSet())
716         Переходит к следующей итерации — continue;
719       Объявляет — const FVector GenSourcePosition = GenSourcePositionOptional.GetValue();
721       Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
722         Если (bDebugDrawGenerationSources)
724           Если (const UObject* GenSourceObject = Cast<UObject>(GenSource))
726             Объявляет — TOptional<FVector> Direction = GenSource->GetDirection();
728             Вызывает DrawDebugString(Context.World, Direction ? (GenSourcePosition + 100.0f * Direction.GetValue()) : GenSourcePosition, GenSourceObject->GetName(), /*TestBaseActor=*/nullptr, FColor::Red, /*Duration=*/0.0f)
731           Перебор — for (uint32 GridSize : GridSizes)
733             Вызывает ensure(PCGHiGenGrid::IsValidGridSize(GridSize))
735             Объявляет — const double GenerationRadius = OriginalExecutionState.GetGenerationRadiusFromGrid(GridSize);
737             Вызывает DrawDebugSphere(Context.World, GenSourcePosition, GenerationRadius, 64, FColor::Red, /*bPersistentLines=*/false, /*LifeTime=*/0.0f)
742       Объявляет — const FBox OriginalSourceBounds = OriginalExecutionState.GetBounds();
743       Объявляет — const bool bIs2DGrid = OriginalExecutionState.Use2DGrid();
745       Объявляет — FVector ModifiedGenSourcePosition = GenSourcePosition;
746       Если (bIs2DGrid)
748         Записывает в ModifiedGenSourcePosition.Z значение OriginalSourceBounds.Min.Z
751       Объявляет — const double DistanceSquared = OriginalSourceBounds.ComputeSquaredDistanceToPoint(ModifiedGenSourcePosition);
754       Если (DistanceSquared > MaxGenerationRadius * MaxGenerationRadius)
756         Если (bDoChangeDetection)
758           Вызывает ChangeDetector.OnCellsScanned(ChangeDetectionInputs)
761         Переходит к следующей итерации — continue;
764       Если (bHasUnbounded)
767         Если (bCheckStreaming && Policy->DoesGridDependOnWorldStreaming(PCGHiGenGrid::UnboundedGridSize()))
769           Объявляет — const FVector StreamingLocation = OriginalSourceBounds.GetCenter();
770           Объявляет — const FVector StreamingSize = OriginalSourceBounds.GetSize();
772           Если (!IsWorldStreamingComplete(StreamingLocation, FMath::Max(StreamingSize.X, StreamingSize.Y), PolicyTargetGrids, PolicyTargetGridsHash))
774             Вызывает UE_LOGF(LogPCG, VeryVerbose, "Partitioned original component '%ls' rejected as world is not fully loaded.", *OriginalExecutionState.GetDebugName())
775             Переходит к следующей итерации — continue;
780         Объявляет — FGridGenerationKey Key(PCGHiGenGrid::UnboundedGridSize(), FIntVector(0), OriginalExecutionSource);
781         Если (!Inputs.GeneratedSources->Contains(Key) && (!Policy || Policy->ShouldGenerate(GenSource, OriginalSourceBounds, bIs2DGrid)))
784           Вызывает check(Key.GetGridDescriptor().Is2DGrid() == bIs2DGrid)
785           Вызывает AddSourceToGenerate(Key, GenSource, Policy, OriginalSourceBounds, bIs2DGrid)
789       Объявляет — bool bAnyCellGenerationBlockedByStreaming = false;
793       Цикл — for (int GridIndex = 0; GridIndex < GridSizes.Num(); ++GridIndex)
795         Объявляет — const uint32 GridSize = GridSizes[GridIndex];
797         Объявляет — const FIntVector GenSourceGridPosition = UPCGActorHelpers::GetCellCoord(GenSourcePosition, GridSize, bIs2DGrid);
798         Объявляет — const double GenerationRadius = OriginalExecutionState.GetGenerationRadiusFromGrid(GridSize);
799         Объявляет — const int32 GridRadius = FMath::CeilToInt32(GenerationRadius / GridSize);
800         Объявляет — const int32 VerticalGridRadius = bIs2DGrid ? 0 : GridRadius;
802         Объявляет — const double HalfGridSize = GridSize / 2.0f;
803         Объявляет — FVector HalfExtent(HalfGridSize, HalfGridSize, HalfGridSize);
805         Если (bIs2DGrid)
808           Записывает в HalfExtent.Z значение HALF_WORLD_MAX1
812         Цикл — for (int32 Z = GenSourceGridPosition.Z - VerticalGridRadius; Z <= GenSourceGridPosition.Z + VerticalGridRadius; ++Z)
814           Цикл — for (int32 Y = GenSourceGridPosition.Y - GridRadius; Y <= GenSourceGridPosition.Y + GridRadius; ++Y)
816             Цикл — for (int32 X = GenSourceGridPosition.X - GridRadius; X <= GenSourceGridPosition.X + GridRadius; ++X)
818               Объявляет — FIntVector GridCoords(X, Y, Z);
819               Объявляет — FGridGenerationKey Key(GridSize, GridCoords, OriginalExecutionSource);
822               Если (Inputs.GeneratedSources->Find({ GridSize, GridCoords, OriginalExecutionSource }))
824                 Переходит к следующей итерации — continue;
827               Объявляет — const FVector Center = FVector(GridCoords.X + 0.5, GridCoords.Y + 0.5, GridCoords.Z + 0.5) * GridSize;
828               Объявляет — const FBox CellBounds(Center - HalfExtent, Center + HalfExtent);
831               Объявляет — const FBox IntersectedBounds = OriginalSourceBounds.Overlap(CellBounds);
832               Если (!IntersectedBounds.IsValid || IntersectedBounds.GetVolume() <= UE_DOUBLE_SMALL_NUMBER)
834                 Переходит к следующей итерации — continue;
837               Если (Key.GetGridDescriptor().Is2DGrid())
839                 Записывает в ModifiedGenSourcePosition.Z значение IntersectedBounds.Min.Z
844               Объявляет — const double LocalDistanceSquared = IntersectedBounds.ComputeSquaredDistanceToPoint(ModifiedGenSourcePosition);
845               Если (LocalDistanceSquared <= GenerationRadius * GenerationRadius && Policy->ShouldGenerate(GenSource, IntersectedBounds, Key.GetGridDescriptor().Is2DGrid()))
848                 Объявляет — bool bStreamingComplete = true;
850                 Если (WorldStreamingQueryGridSizes[GridIndex] == GridSize)
852                   Записывает в bStreamingComplete значение IsWorldStreamingComplete(Center, GridSize, PolicyTargetGrids, PolicyTargetGridsHash)
854                   Если (!bStreamingComplete)
856                     Вызывает UE_LOGF(LogPCG, VeryVerbose, "Cell %u (%d, %d, %d) rejected as world is not fully loaded.", GridSize, GridCoords.X, GridCoords.Y, GridCoords.Z)
860                 Иначе
860                   Если (WorldStreamingQueryGridSizes[GridIndex] != PCGHiGenGrid::UninitializedGridSize())
863                     Объявляет — const uint32 ParentGridSize = WorldStreamingQueryGridSizes[GridIndex];
864                     Объявляет — const FVector ParentCenter = UPCGActorHelpers::GetCellCenter(Center, ParentGridSize, Key.GetGridDescriptor().Is2DGrid());
866                     Записывает в bStreamingComplete значение IsWorldStreamingComplete(ParentCenter, ParentGridSize, PolicyTargetGrids, PolicyTargetGridsHash)
868                     Если (!bStreamingComplete)
870                       Вызывает UE_LOGF(LogPCG, VeryVerbose, "Cell %u (%d, %d, %d) rejected as parent on grid size %u is not fully loaded.", GridSize, GridCoords.X, GridCoords.Y, GridCoords.Z, ParentGridSize)
875                 Если (bStreamingComplete)
877                   Вызывает AddSourceToGenerate(Key, GenSource, Policy, IntersectedBounds, Key.GetGridDescriptor().Is2DGrid())
879                 Иначе
881                   Записывает в bAnyCellGenerationBlockedByStreaming значение true
892       Если (bDoChangeDetection && !bAnyCellGenerationBlockedByStreaming)
894         Вызывает ChangeDetector.OnCellsScanned(ChangeDetectionInputs)
901 Перебор — for (IPCGGraphExecutionSource* OriginalExecutionSource : Inputs.AllNonPartitionedExecutionSources)
903   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::CollectNonPartitionedSources)
905   Если (!OriginalExecutionSource)
907     Переходит к следующей итерации — continue;
911   Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(OriginalExecutionSource); OriginalComponent && OriginalComponent->UseActorComponentlessGeneration())
913     Переходит к следующей итерации — continue;
916   Объявляет — const IPCGGraphExecutionState& OriginalExecutionState = OriginalExecutionSource->GetExecutionState();
918   Если (!OriginalExecutionState.GetGraph() || !OriginalExecutionState.IsActive())
920     Переходит к следующей итерации — continue;
926   Если (Inputs.GeneratedSources->Contains({ PCGHiGenGrid::UnboundedGridSize(), FIntVector(0), OriginalExecutionSource }))
929     Записывает в bCleanupScanRequired значение true
931     Переходит к следующей итерации — continue;
934   Объявляет — const UPCGSchedulingPolicyBase* Policy = OriginalExecutionState.GetRuntimeGenSchedulingPolicy();
937   Если (OriginalExecutionState.IsManagedByRuntimeGenSystem() && ensure(Policy))
940     Записывает в bCleanupScanRequired значение true
942     Объявляет — const FBox OriginalSourceBounds = OriginalExecutionState.GetBounds();
945     Если (bCheckStreaming && Policy->DoesGridDependOnWorldStreaming(PCGHiGenGrid::UnboundedGridSize()))
947       Объявляет — const TSet<FName>& PolicyTargetGrids = Policy->GetWorldPartitionTargetGrids();
948       Объявляет — const uint64 PolicyTargetGridsHash = Policy->GetWorldPartitionTargetGridsHash();
950       Объявляет — const FVector StreamingLocation = OriginalSourceBounds.GetCenter();
951       Объявляет — const FVector StreamingSize = OriginalSourceBounds.GetSize();
953       Если (!IsWorldStreamingComplete(StreamingLocation, FMath::Max(StreamingSize.X, StreamingSize.Y), PolicyTargetGrids, PolicyTargetGridsHash))
955         Вызывает UE_LOGF(LogPCG, VeryVerbose, "Non-partitioned original component '%ls' rejected as world is not fully loaded.", *OriginalExecutionState.GetDebugName())
956         Переходит к следующей итерации — continue;
961     Объявляет — const double MaxGenerationRadius = OriginalExecutionState.GetGenerationRadiusFromGrid(PCGHiGenGrid::UnboundedGridSize());
963     Перебор — for (const IPCGGenSourceBase* GenSource : *Inputs.GenSources)
965       Объявляет — const TOptional<FVector> GenSourcePositionOptional = GenSource->GetPosition();
966       Если (!GenSourcePositionOptional.IsSet())
968         Переходит к следующей итерации — continue;
971       Объявляет — const FVector GenSourcePosition = GenSourcePositionOptional.GetValue();
973       Объявляет — FVector ModifiedGenSourcePosition = GenSourcePosition;
974       Если (OriginalExecutionState.Use2DGrid())
976         Записывает в ModifiedGenSourcePosition.Z значение OriginalSourceBounds.Min.Z
979       Объявляет — const double DistanceSquared = OriginalSourceBounds.ComputeSquaredDistanceToPoint(ModifiedGenSourcePosition);
982       Если (DistanceSquared <= MaxGenerationRadius * MaxGenerationRadius && (!Policy || Policy->ShouldGenerate(GenSource, OriginalSourceBounds, /*bUse2DGrid=*/false)))
986         Объявляет — FGridGenerationKey Key(PCGHiGenGrid::UnboundedGridSize(), FIntVector(0), OriginalExecutionSource);
987         Вызывает AddSourceToGenerate(Key, GenSource, Policy, OriginalSourceBounds, /*bUse2DGrid=*/false)
```

<a id="sym-571830"></a>

## FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration::__anon57f0f3a70502

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 538 · function

```
FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration::__anon57f0f3a70502(FGridGenerationKey& InKey, const IPCGGenSourceBase* InGenSource, const UPCGSchedulingPolicyBase* InPolicy, const FBox& InSourceBounds, bool bInUse2DGrid)
```

Лямбда AST · строки 538–560

```
537 Захват лямбды — [&OutSourcesToGenerate]
539 Объявляет — const double PolicyPriority = InPolicy ? InPolicy->CalculatePriority(InGenSource, InSourceBounds, bInUse2DGrid) : 0.0;
540 Объявляет — double Priority = FMath::Clamp(PolicyPriority, 0.0, 1.0);
541 Если (PolicyPriority != Priority)
543   Вызывает UE_LOGF(LogPCG, Warning, "Priority from runtime generation policy (%lf) outside [0.0, 1.0] range, clamped.", PolicyPriority)
547 Объявляет — const uint32 GridSize = InKey.GetGridSize();
548 Обновляет Priority операцией += с GridSize
550 Объявляет — double* ExistingPriority = OutSourcesToGenerate.Find(InKey);
551 Если (!ExistingPriority)
553   Вызывает OutSourcesToGenerate.Add(InKey, Priority)
555 Иначе
555   Если (Priority > *ExistingPriority)
558     Записывает в *ExistingPriority значение Priority
```

<a id="sym-571831"></a>

## FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration::__anon57f0f3a70602

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 578 · function

```
FPCGRuntimeGenScheduler::TickQueueSourcesForGeneration::__anon57f0f3a70602(const FVector& InLocation, float InGridSize, const TSet<FName>& InTargetGrids, uint64 InTargetGridsHash)
```

Лямбда AST · строки 578–604

```
577 Захват лямбды — [WorldPartitionSubsystem=WorldPartitionSubsystem, &StreamingQuerySources, &CachedStreamingQueryResults=CachedStreamingQueryResults]
579 Объявляет — FStreamingCompleteQueryKey Key{ InLocation, InGridSize, InTargetGridsHash };
581 Если (bool* FoundResult = CachedStreamingQueryResults.Find(Key))
583   Возвращает *FoundResult
586 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IsWorldStreamingComplete)
590 Записывает в StreamingQuerySources[0].Radius значение InGridSize / 2.0f
591 Записывает в StreamingQuerySources[0].Location значение InLocation
592 Записывает в StreamingQuerySources[0].TargetGrids значение InTargetGrids
594 Объявляет — const bool bIsLoaded = WorldPartitionSubsystem->IsStreamingCompleted(EWorldPartitionRuntimeCellState::Activated, StreamingQuerySources, /*bExactState*/ false);
596 Вызывает CachedStreamingQueryResults.Add(Key, bIsLoaded)
598 Если (!bIsLoaded)
600   Вызывает UE_LOGF(LogPCG, Verbose, "Holding back generation of cell at (%.2f, %.2f, %.2f), grid size %f, due to world not loaded.", InLocation.X, InLocation.Y, InLocation.Z, InGridSize)
603 Возвращает bIsLoaded
```

<a id="sym-571832"></a>

## FPCGRuntimeGenScheduler::TickCleanup

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 994 · function

```
void FPCGRuntimeGenScheduler::TickCleanup(const TSet<IPCGGenSourceBase * > & InGenSources,const APCGWorldActor * InPCGWorldActor,double InEndTime)
```

AST · строки 994–1179

```
996 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::TickCleanup)
998 Вызывает check(InPCGWorldActor)
1000 Объявляет — auto CheckIfAllGenSourcesWantToCleanup = [&InGenSources](const UPCGSchedulingPolicyBase* Policy, const FPCGGridDescriptor& GridDescriptor, const FBox& GridBounds, const double& CleanupRadiusSquared) { bool bAllGenSourcesWantToCleanup = true; for (const IPCGGenSourceBase* GenSource : InGenSources) { if (!ensure(GenSource)) { continue; } const TOptional<FVector> GenSourcePositionOptional = GenSource->GetPosition(); if (!GenSourcePositionOptional.IsSet()) { continue; } FVector GenSourcePosition = GenSourcePositionOptional.GetValue(); // Only consider 2D distance when using a 2D grid. if (GridDescriptor.Is2DGrid()) { GenSourcePosition.Z = GridBounds.Min.Z; } const double SquaredDistToGenSource = GridBounds.ComputeSquaredDistanceToPoint(GenSourcePosition); // If the distance to the gen source is greater than the cleanup radius, it means this generation source votes for the execution source to be cleaned up. // Otherwise, the gen source might still vote for culling regardless. if (SquaredDistToGenSource <= CleanupRadiusSquared && (!Policy || !Policy->ShouldCull(GenSource, GridBounds, GridDescriptor.Is2DGrid()))) { bAllGenSourcesWantToCleanup = false; break; } } return bAllGenSourcesWantToCleanup; };
1040 Объявляет — TArray<FGridGenerationKey> GeneratedSourcesArray = GeneratedSources.Array();
1041 Объявляет — const int32 NumGeneratedSources = GeneratedSourcesArray.Num();
1044 Операция — using ExecutionSourceToClean = TTuple<FGridGenerationKey, IPCGGraphExecutionSource*>;
1045 Объявляет — TArray<ExecutionSourceToClean, TInlineAllocator<256>> SourcesToClean;
1046 Объявляет — TArray<FGridGenerationKey, TInlineAllocator<16>> InvalidKeys;
1048 Вызывает SourcesToClean.SetNumUninitialized(NumGeneratedSources)
1049 Вызывает InvalidKeys.SetNumUninitialized(NumGeneratedSources)
1051 Объявляет — std::atomic<int> SourcesToCleanCounter = 0;
1052 Объявляет — std::atomic<int> InvalidKeysCounter = 0;
1054 Вызывает ParallelFor( TEXT("CleanupLoop"), NumGeneratedSources, /*MinBatchSize*/6, // Optimal value found in testing. [this, &GeneratedSourcesArray, &SourcesToClean, &InvalidKeys, &SourcesToCleanCounter, &InvalidKeysCounter, &CheckIfAllGenSourcesWantToCleanup](int32 Index) { TRACE_CPUPROFILER_EVENT_SCOPE(SelectSourceForCleanup); LLM_SCOPE_BYTAG(PCG); const FGridGenerationKey& GenerationKey = GeneratedSourcesArray[Index]; if (!GenerationKey.IsValid()) { const int WriteIndex = InvalidKeysCounter.fetch_add(1); InvalidKeys[WriteIndex] = GenerationKey; return; } const FPCGGridDescriptor GridDescriptor = GenerationKey.GetGridDescriptor(); const FIntVector& GridCoords = GenerationKey.GetGridCoords(); IPCGGraphExecutionSource* OriginalSource = GenerationKey.GetOriginalSource(); check(OriginalSource); const UPCGSchedulingPolicyBase* Policy = OriginalSource->GetExecutionState().GetRuntimeGenSchedulingPolicy(); ensure(Policy); const double CleanupRadius = OriginalSource->GetExecutionState().GetCleanupRadiusFromGrid(GridDescriptor.GetGridSize()); const double CleanupRadiusSquared = CleanupRadius * CleanupRadius; // If the Grid is unbounded, we have a non-partitioned or unbounded execution source. if (GridDescriptor.IsUnboundedGrid()) { if (!OriginalSource->GetExecutionState().IsActive()) { const int WriteIndex = SourcesToCleanCounter.fetch_add(1); SourcesToClean[WriteIndex] = { GenerationKey, OriginalSource }; return; } // If the component is still generated while in actor-componentless mode, clean up! if (UPCGComponent* PCGComponent = Cast<UPCGComponent>(OriginalSource); PCGComponent && PCGComponent->UseActorComponentlessGeneration()) { const int WriteIndex = SourcesToCleanCounter.fetch_add(1); SourcesToClean[WriteIndex] = { GenerationKey, OriginalSource }; return; } const FBox GridBounds = GenerationKey.GetCachedBounds().IsSet() ? GenerationKey.GetCachedBounds().GetValue() : OriginalSource->GetExecutionState().GetBounds(); // Only clean up if all generation sources agreed to clean up. if (CheckIfAllGenSourcesWantToCleanup(Policy, GridDescriptor, GridBounds, CleanupRadiusSquared)) { const int WriteIndex = SourcesToCleanCounter.fetch_add(1); SourcesToClean[WriteIndex] = { GenerationKey, OriginalSource }; return; } } // Otherwise, we have a local execution source. else { IPCGGraphExecutionSource* LocalSource = GenerationKey.GetCachedLocalSource(); if (!LocalSource) { LocalSource = OriginalSource->GetExecutionState().GetLocalSource(GridDescriptor, GridCoords); } if (!LocalSource || !OriginalSource->GetExecutionState().IsActive()) { const int WriteIndex = SourcesToCleanCounter.fetch_add(1); SourcesToClean[WriteIndex] = { GenerationKey, LocalSource }; return; } // If the component is still generated while in actor-componentless mode, clean up! if (UPCGComponent* PCGComponent = Cast<UPCGComponent>(OriginalSource); PCGComponent && PCGComponent->UseActorComponentlessGeneration()) { const int WriteIndex = SourcesToCleanCounter.fetch_add(1); SourcesToClean[WriteIndex] = { GenerationKey, LocalSource }; return; } const FBox GridBounds = GenerationKey.GetCachedBounds().IsSet() ? GenerationKey.GetCachedBounds().GetValue() : LocalSource->GetExecutionState().GetBounds(); // Only clean up if all generation sources agreed to clean up. if (CheckIfAllGenSourcesWantToCleanup(Policy, GridDescriptor, GridBounds, CleanupRadiusSquared)) { const int WriteIndex = SourcesToCleanCounter.fetch_add(1); SourcesToClean[WriteIndex] = { GenerationKey, LocalSource }; return; } } })
1148 Объявляет — const int NumInvalidKeys = InvalidKeysCounter.load();
1149 Объявляет — const int NumSourcesToClean = SourcesToCleanCounter.load();
1151 Цикл — for (int I = 0; I < NumInvalidKeys; ++I)
1153   Вызывает GeneratedSources.Remove(InvalidKeys[I])
1156 Объявляет — int CleanupIndex = 0;
1157 Цикл — for (; CleanupIndex < NumSourcesToClean; ++CleanupIndex)
1159   Объявляет — const ExecutionSourceToClean& SourceToClean = SourcesToClean[CleanupIndex];
1160   Вызывает CleanupSource(SourceToClean.Get<0>(), SourceToClean.Get<1>())
1162   Если (FPlatformTime::Seconds() >= InEndTime)
1164     Вызывает UE_LOGF(LogPCG, Verbose, "FPCGRuntimeGenScheduler: Time budget exceeded, aborted after cleaning up %d / %d components", (CleanupIndex + 1), NumSourcesToClean)
1165     Выходит из ближайшего цикла или switch — break;
1169 Если (CleanupIndex == NumSourcesToClean)
1172   Записывает в bCleanupScanRequired значение false
1174 Иначе
1177   Записывает в TimeToNextTick значение 0.0
```

<a id="sym-571833"></a>

## FPCGRuntimeGenScheduler::TickCleanup::__anon57f0f3a70702

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1001 · function

```
FPCGRuntimeGenScheduler::TickCleanup::__anon57f0f3a70702(const UPCGSchedulingPolicyBase* Policy, const FPCGGridDescriptor& GridDescriptor, const FBox& GridBounds, const double& CleanupRadiusSquared)
```

Лямбда AST · строки 1001–1038

```
1000 Захват лямбды — [&InGenSources]
1002 Объявляет — bool bAllGenSourcesWantToCleanup = true;
1004 Перебор — for (const IPCGGenSourceBase* GenSource : InGenSources)
1006   Если (!ensure(GenSource))
1008     Переходит к следующей итерации — continue;
1011   Объявляет — const TOptional<FVector> GenSourcePositionOptional = GenSource->GetPosition();
1012   Если (!GenSourcePositionOptional.IsSet())
1014     Переходит к следующей итерации — continue;
1017   Объявляет — FVector GenSourcePosition = GenSourcePositionOptional.GetValue();
1020   Если (GridDescriptor.Is2DGrid())
1022     Записывает в GenSourcePosition.Z значение GridBounds.Min.Z
1025   Объявляет — const double SquaredDistToGenSource = GridBounds.ComputeSquaredDistanceToPoint(GenSourcePosition);
1029   Если (SquaredDistToGenSource <= CleanupRadiusSquared && (!Policy || !Policy->ShouldCull(GenSource, GridBounds, GridDescriptor.Is2DGrid())))
1032     Записывает в bAllGenSourcesWantToCleanup значение false
1033     Выходит из ближайшего цикла или switch — break;
1037 Возвращает bAllGenSourcesWantToCleanup
```

<a id="sym-571834"></a>

## FPCGRuntimeGenScheduler::TickCleanup::__anon57f0f3a70802

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1059 · function

```
FPCGRuntimeGenScheduler::TickCleanup::__anon57f0f3a70802(int32 Index)
```

Лямбда AST · строки 1059–1146

```
1058 Захват лямбды — [this, &GeneratedSourcesArray, &SourcesToClean, &InvalidKeys, &SourcesToCleanCounter, &InvalidKeysCounter, &CheckIfAllGenSourcesWantToCleanup]
1060 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SelectSourceForCleanup)
1061 Вызывает LLM_SCOPE_BYTAG(PCG)
1063 Объявляет — const FGridGenerationKey& GenerationKey = GeneratedSourcesArray[Index];
1065 Если (!GenerationKey.IsValid())
1067   Объявляет — const int WriteIndex = InvalidKeysCounter.fetch_add(1);
1068   Записывает в InvalidKeys[WriteIndex] значение GenerationKey
1069   Завершает вызов без значения
1072 Объявляет — const FPCGGridDescriptor GridDescriptor = GenerationKey.GetGridDescriptor();
1073 Объявляет — const FIntVector& GridCoords = GenerationKey.GetGridCoords();
1074 Объявляет — IPCGGraphExecutionSource* OriginalSource = GenerationKey.GetOriginalSource();
1075 Вызывает check(OriginalSource)
1077 Объявляет — const UPCGSchedulingPolicyBase* Policy = OriginalSource->GetExecutionState().GetRuntimeGenSchedulingPolicy();
1078 Вызывает ensure(Policy)
1080 Объявляет — const double CleanupRadius = OriginalSource->GetExecutionState().GetCleanupRadiusFromGrid(GridDescriptor.GetGridSize());
1081 Объявляет — const double CleanupRadiusSquared = CleanupRadius * CleanupRadius;
1084 Если (GridDescriptor.IsUnboundedGrid())
1086   Если (!OriginalSource->GetExecutionState().IsActive())
1088     Объявляет — const int WriteIndex = SourcesToCleanCounter.fetch_add(1);
1089     Записывает в SourcesToClean[WriteIndex] значение { GenerationKey, OriginalSource }
1090     Завершает вызов без значения
1094   Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(OriginalSource); PCGComponent && PCGComponent->UseActorComponentlessGeneration())
1096     Объявляет — const int WriteIndex = SourcesToCleanCounter.fetch_add(1);
1097     Записывает в SourcesToClean[WriteIndex] значение { GenerationKey, OriginalSource }
1098     Завершает вызов без значения
1101   Объявляет — const FBox GridBounds = GenerationKey.GetCachedBounds().IsSet() ? GenerationKey.GetCachedBounds().GetValue() : OriginalSource->GetExecutionState().GetBounds();
1104   Если (CheckIfAllGenSourcesWantToCleanup(Policy, GridDescriptor, GridBounds, CleanupRadiusSquared))
1106     Объявляет — const int WriteIndex = SourcesToCleanCounter.fetch_add(1);
1107     Записывает в SourcesToClean[WriteIndex] значение { GenerationKey, OriginalSource }
1108     Завершает вызов без значения
1112 Иначе
1114   Объявляет — IPCGGraphExecutionSource* LocalSource = GenerationKey.GetCachedLocalSource();
1116   Если (!LocalSource)
1118     Записывает в LocalSource значение OriginalSource->GetExecutionState().GetLocalSource(GridDescriptor, GridCoords)
1121   Если (!LocalSource || !OriginalSource->GetExecutionState().IsActive())
1123     Объявляет — const int WriteIndex = SourcesToCleanCounter.fetch_add(1);
1124     Записывает в SourcesToClean[WriteIndex] значение { GenerationKey, LocalSource }
1125     Завершает вызов без значения
1129   Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(OriginalSource); PCGComponent && PCGComponent->UseActorComponentlessGeneration())
1131     Объявляет — const int WriteIndex = SourcesToCleanCounter.fetch_add(1);
1132     Записывает в SourcesToClean[WriteIndex] значение { GenerationKey, LocalSource }
1133     Завершает вызов без значения
1136   Объявляет — const FBox GridBounds = GenerationKey.GetCachedBounds().IsSet() ? GenerationKey.GetCachedBounds().GetValue() : LocalSource->GetExecutionState().GetBounds();
1139   Если (CheckIfAllGenSourcesWantToCleanup(Policy, GridDescriptor, GridBounds, CleanupRadiusSquared))
1141     Объявляет — const int WriteIndex = SourcesToCleanCounter.fetch_add(1);
1142     Записывает в SourcesToClean[WriteIndex] значение { GenerationKey, LocalSource }
1143     Завершает вызов без значения
```

<a id="sym-571835"></a>

## FPCGRuntimeGenScheduler::TickScheduleGeneration

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1181 · function

```
void FPCGRuntimeGenScheduler::TickScheduleGeneration(TMap<FGridGenerationKey,double> & InOutSourcesToGenerate)
```

AST · строки 1181–1402

```
1183 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::TickScheduleGeneration)
1185 Вызывает check(Subsystem && TrackingManager)
1188 Объявляет — int NumGenerating = 0;
1191 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::TickScheduleGeneration::CountingCurrentlyGenerating)
1192 Перебор — for (const FGridGenerationKey& Key : GeneratedSources)
1194   Если (!Key.IsValid())
1196     Переходит к следующей итерации — continue;
1199   Объявляет — const IPCGGraphExecutionSource* ExecutionSource = (Key.GetGridDescriptor().GetGridSize() == PCGHiGenGrid::UnboundedGridSize()) ? Key.GetOriginalSource() : Key.GetCachedLocalSource();
1201   Если (ExecutionSource && ExecutionSource->GetExecutionState().IsGenerating())
1203     Операция — ++NumGenerating
1208 Объявляет — const int MaxNumGenerating = FMath::Max(1, PCGRuntimeGenSchedulerHelpers::CVarNumGeneratingComponentsAtSameTime.GetValueOnAnyThread());
1209 Объявляет — const int GeneratingCapacity = FMath::Max(0, MaxNumGenerating - NumGenerating);
1211 Если (GeneratingCapacity == 0)
1214   Завершает вызов без значения
1217 Вызывает GeneratedSources.Reserve(GeneratedSources.Num() + InOutSourcesToGenerate.Num())
1220 Объявляет — TMap<FGridGenerationKey, double> MissedSources;
1221 Вызывает MissedSources.Reserve(FMath::Max(0, InOutSourcesToGenerate.Num() - GeneratingCapacity))
1223 Цикл — for (auto It = InOutSourcesToGenerate.CreateConstIterator(); It; ++It)
1225   Если (NumGenerating >= MaxNumGenerating)
1228     Цикл — for (; It; ++It)
1230       Вызывает MissedSources.Add(*It)
1233     Выходит из ближайшего цикла или switch — break;
1236   Объявляет — const FGridGenerationKey& Key = It.Key();
1237   Объявляет — const double Priority = It.Value();
1239   Объявляет — const FPCGGridDescriptor GridDescriptor = Key.GetGridDescriptor();
1241   Объявляет — const FIntVector GridCoords = Key.GetGridCoords();
1242   Объявляет — IPCGGraphExecutionSource* OriginalSource = Key.GetOriginalSource();
1243   Если (!OriginalSource)
1245     Вызывает UE_LOGF(LogPCG, Verbose, "TickScheduleGeneration: Invalid original component in an InOutSourcesToGenerate entry, generation will be skipped.")
1246     Переходит к следующей итерации — continue;
1249   Объявляет — IPCGGraphExecutionState& OriginalExecutionState = OriginalSource->GetExecutionState();
1252   Если (GridDescriptor.IsUnboundedGrid())
1254     Если (!OriginalExecutionState.IsGenerating())
1256       Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1258         Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] GENERATE: '%ls' (priority %lf)", *OriginalExecutionState.GetDebugName(), Priority)
1261       Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
1262         Операция — ++PCGRuntimeGenSchedulerHelpers::Stats.GenerateCallCounter
1265       Объявляет — IPCGGraphExecutionState::FGenerateParams GenerateParams { .bEvenIfAlreadyGenerated = true, .bGenerateLocalSources = false };
1271       Вызывает OriginalSource->GetExecutionState().Generate(GenerateParams)
1275   Иначе
1277     Объявляет — IPCGGraphExecutionSource* LocalSource = OriginalExecutionState.GetLocalSource(GridDescriptor, GridCoords);
1279     Если (!LocalSource)
1282       Если (UPCGRuntimeGenExecutionSource* OriginalRuntimeGenSource = Cast<UPCGRuntimeGenExecutionSource>(OriginalSource))
1284         Записывает в LocalSource значение OriginalRuntimeGenSource->CreateLocalSource(GridDescriptor.GetGridSize(), GridCoords)
1286       Иначе
1286         Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(OriginalSource))
1289           Объявляет — TObjectPtr<APCGPartitionActor> PartitionActor = LocalSource ? LocalSource->GetExecutionState().GetTypedTarget<APCGPartitionActor>() : nullptr;
1291           Если (!LocalSource || !ensure(PartitionActor))
1294             Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnablePooling.GetValueOnAnyThread())
1297               Записывает в PartitionActor значение GetPartitionActorFromPool(GridDescriptor, GridCoords)
1299               Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1301                 Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] UNPOOL PARTITION ACTOR: '%ls' (priority %lf, %d remaining out of %d)", *APCGPartitionActor::GetPCGPartitionActorName(GridDescriptor, GridCoords), Priority, PartitionActorPool.Num(), PartitionActorPoolSize)
1308             Иначе
1310               Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1312                 Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] CREATE PARTITION ACTOR: '%ls' (priority %lf)", *APCGPartitionActor::GetPCGPartitionActorName(GridDescriptor, GridCoords), Priority)
1318               Записывает в PartitionActor значение Subsystem->FindOrCreatePCGPartitionActor( GridDescriptor, GridCoords, /*bCanCreateActor=*/true, PCGRuntimeGenSchedulerHelpers::CVarHideActorsFromOutliner.GetValueOnAnyThread())
1325             Если (!ensure(PartitionActor))
1327               Переходит к следующей итерации — continue;
1332             Объявляет — PCG::TUniqueScopeLock WriteLock(TrackingManager->ComponentToPartitionActorsMapLock);
1333             Объявляет — TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = TrackingManager->ComponentToPartitionActorsMap.Find(OriginalComponent);
1335             Если (!PartitionActorsPtr)
1337               Записывает в PartitionActorsPtr значение &TrackingManager->ComponentToPartitionActorsMap.Emplace(OriginalComponent)
1342             Записывает в OriginalSourceBeingRegistered значение OriginalComponent
1344             Вызывает PartitionActor->AddGraphInstance(OriginalComponent)
1346             Записывает в OriginalSourceBeingRegistered значение nullptr
1348             Вызывает PartitionActorsPtr->Add(PartitionActor)
1352             Записывает в LocalSource значение PartitionActor->GetLocalComponent(OriginalComponent)
1357     Если (ensure(LocalSource) && !LocalSource->GetExecutionState().IsGenerating())
1359       Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1361         Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] GENERATE: '%ls' (priority %lf)", *LocalSource->GetExecutionState().GetDebugName(), Priority)
1366       Объявляет — TArray<FPCGTaskId> Dependencies;
1367       Если (OriginalExecutionState.IsGenerating() && OriginalExecutionState.GetGraph() && OriginalExecutionState.GetGraph()->IsHierarchicalGenerationEnabled())
1369         Объявляет — const FPCGTaskId TaskId = OriginalExecutionState.GetGenerationTaskId();
1371         Если (TaskId != InvalidPCGTaskId)
1373           Вызывает Dependencies.Add(TaskId)
1377       Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
1378         Операция — ++PCGRuntimeGenSchedulerHelpers::Stats.GenerateCallCounter
1382       Объявляет — IPCGGraphExecutionState::FGenerateParams GenerateParams;
1383       Записывает в GenerateParams.bEvenIfAlreadyGenerated значение true
1384       Записывает в GenerateParams.Dependencies значение MoveTemp(Dependencies)
1386       Вызывает LocalSource->GetExecutionState().Generate(GenerateParams)
1388       Вызывает Key.SetCachedLocalSource(LocalSource)
1392   Вызывает GeneratedSources.Add(Key)
1393   Операция — ++NumGenerating
1397 Записывает в InOutSourcesToGenerate значение MoveTemp(MissedSources)
1399 Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
1400   Записывает в PCGRuntimeGenSchedulerHelpers::Stats.NumGeneratingComponents значение NumGenerating
```

<a id="sym-571836"></a>

## FPCGRuntimeGenScheduler::TickRequestVirtualTexturePriming

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1404 · function

```
void FPCGRuntimeGenScheduler::TickRequestVirtualTexturePriming(const TSet<IPCGGenSourceBase * > & InGenSources)
```

AST · строки 1404–1533

```
1406 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::TickRequestVirtualTexturePriming)
1408 Объявляет — TMap<TSoftObjectPtr<URuntimeVirtualTexture>, TArray<URuntimeVirtualTextureComponent*>> VirtualTextureToComponents;
1411 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FindVirtualTextureComponents)
1414 Объявляет — TArray<UObject*> FoundComponents;
1415 Вызывает GetObjectsOfClass(URuntimeVirtualTextureComponent::StaticClass(), FoundComponents, /*bIncludeDerivedClasses=*/false, RF_ClassDefaultObject, EInternalObjectFlags::Garbage)
1417 Перебор — for (UObject* FoundComponent : FoundComponents)
1419   Если (FoundComponent && FoundComponent->GetWorld() == Context.World)
1421     Объявляет — URuntimeVirtualTextureComponent* VirtualTextureComponent = Cast<URuntimeVirtualTextureComponent>(FoundComponent);
1422     Объявляет — URuntimeVirtualTexture* VirtualTexture = VirtualTextureComponent ? VirtualTextureComponent->GetVirtualTexture() : nullptr;
1424     Если (VirtualTexture)
1426       Объявляет — TArray<URuntimeVirtualTextureComponent*>& VirtualTextureComponents = VirtualTextureToComponents.FindOrAdd(VirtualTexture);
1427       Вызывает VirtualTextureComponents.Add(VirtualTextureComponent)
1433 Если (VirtualTextureToComponents.IsEmpty())
1435   Завершает вызов без значения
1439 Цикл — for (auto It = CachedPrimingInfos.CreateIterator(); It; ++It)
1441   Если (!It.Key().ResolveObjectPtr())
1443     Вызывает It.RemoveCurrent()
1447 Перебор — for (const auto& [OriginalComponentKey, PrimingInfos] : CachedPrimingInfos)
1449   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestVirtualTexturePrimingForComponent)
1451   Объявляет — const UPCGComponent* OriginalComponent = OriginalComponentKey.ResolveObjectPtr();
1452   Вызывает check(OriginalComponent)
1453   Объявляет — const UPCGGraph* Graph = OriginalComponent->GetGraph();
1455   Объявляет — const FBox OriginalComponentBounds = OriginalComponent->GetGridBounds();
1457   Перебор — for (const FPCGVirtualTexturePrimingInfo& PrimingInfo : PrimingInfos)
1459     Если (!PrimingInfo.VirtualTexture || PrimingInfo.WorldTexelSize < PCGRuntimeGenSchedulerConstants::MinWorldVirtualTextureTexelSize)
1461       Переходит к следующей итерации — continue;
1464     Объявляет — TArray<URuntimeVirtualTextureComponent*>* VirtualTextureComponents = VirtualTextureToComponents.Find(PrimingInfo.VirtualTexture);
1466     Если (!VirtualTextureComponents)
1468       Переходит к следующей итерации — continue;
1471     Перебор — for (URuntimeVirtualTextureComponent* VirtualTextureComponent : *VirtualTextureComponents)
1473       Вызывает check(VirtualTextureComponent)
1475       Объявляет — const uint32 GridSize = PCGHiGenGrid::GridToGridSize(PrimingInfo.Grid) * (Graph ? Graph->GetGridSizeMultiplier() : 1.0);
1477       Объявляет — const double PrimingRadius = OriginalComponent->GetGenerationRadiusFromGrid(GridSize) + GridSize;
1479       Перебор — for (const IPCGGenSourceBase* GenSource : InGenSources)
1481         Объявляет — const TOptional<FVector> GenSourcePositionOptional = GenSource->GetPosition();
1483         Если (!GenSourcePositionOptional.IsSet())
1485           Переходит к следующей итерации — continue;
1488         Объявляет — FVector GenSourcePosition = GenSourcePositionOptional.GetValue();
1490         Если (OriginalComponent->Use2DGrid())
1492           Записывает в GenSourcePosition.Z значение OriginalComponentBounds.GetCenter().Z
1495         Объявляет — const FSphere PrimingBounds = FSphere(GenSourcePosition, PrimingRadius);
1497         Если (OriginalComponentBounds.Intersect(FBox(PrimingBounds)))
1499           Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RequestVirtualTexturePreload)
1501           Объявляет — const double BoundsMaxExtent = FMath::Max(VirtualTextureComponent->Bounds.BoxExtent.X, VirtualTextureComponent->Bounds.BoxExtent.Y);
1502           Объявляет — const int32 VirtualTextureSizeTexels = FMath::Max(1, PrimingInfo.VirtualTexture->GetSize());
1503           Объявляет — const int32 SizeTexelsLog2 = FMath::FloorLog2(VirtualTextureSizeTexels);
1504           Объявляет — const int32 RequestedNumTexels = FMath::Max(1, BoundsMaxExtent / PrimingInfo.WorldTexelSize);
1505           Объявляет — const int32 RequestedTexelsLog2 = FMath::FloorLog2(RequestedNumTexels);
1506           Объявляет — const int32 MipLevel = FMath::Max(0, SizeTexelsLog2 - RequestedTexelsLog2);
1508           Вызывает VirtualTextureComponent->RequestPreload(PrimingBounds, MipLevel)
1510           Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
1511             Операция — ++PCGRuntimeGenSchedulerHelpers::Stats.VTPreloadCounter
1514           Если (PCGRuntimeGenSchedulerHelpers::CVarDebugDrawTexturePrimingBounds.GetValueOnAnyThread())
1516             Вызывает check(Context.World)
1518             Вызывает DrawDebugCylinder( Context.World, FVector(GenSourcePosition.X, GenSourcePosition.Y, OriginalComponentBounds.Min.Z), FVector(GenSourcePosition.X, GenSourcePosition.Y, OriginalComponentBounds.Max.Z), /*Radius=*/PrimingBounds.W, /*Segments=*/8, /*Color=*/FColor::Red, /*bPersistentLines=*/false, /*LifeTime=*/0.02f)
```

<a id="sym-571837"></a>

## FPCGRuntimeGenScheduler::TickCVars

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1535 · function

```
void FPCGRuntimeGenScheduler::TickCVars(const APCGWorldActor * InPCGWorldActor)
```

AST · строки 1535–1581

```
1537 Если (bActorFlushRequested && Subsystem && Subsystem->GetPCGWorldActor())
1539   Вызывает CleanupLocalSources(Subsystem->GetPCGWorldActor())
1540   Вызывает ResetPartitionActorPoolToSize(PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationBasePoolSize.GetValueOnAnyThread())
1542 Записывает в bActorFlushRequested значение false
1545 Объявляет — const bool bPoolingEnabled = PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnablePooling.GetValueOnAnyThread();
1547 Если (bPoolingWasEnabledLastFrame && !bPoolingEnabled)
1549   Вызывает CleanupLocalSources(InPCGWorldActor)
1550   Вызывает ResetPartitionActorPoolToSize(/*NewPoolSize=*/0)
1553 Записывает в bPoolingWasEnabledLastFrame значение bPoolingEnabled
1556 Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnablePooling.GetValueOnAnyThread())
1559   Объявляет — const uint32 BasePoolSize = FMath::Max(1, PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationBasePoolSize.GetValueOnAnyThread());
1561   Если (BasePoolSizeLastFrame != BasePoolSize)
1563     Записывает в BasePoolSizeLastFrame значение BasePoolSize
1565     Вызывает CleanupLocalSources(InPCGWorldActor)
1566     Вызывает ResetPartitionActorPoolToSize(BasePoolSize)
1570 Ветка препроцессора — #if WITH_EDITOR
1571   Объявляет — const bool bTreatEditorViewportAsGenSource = IPCGEditorModule::ShouldTreatViewportAsGenerationSource(InPCGWorldActor);
1573   Если (bTreatEditorViewportAsGenSource != bTreatEditorViewportAsGenSourcePreviousFrame && Context.World && Context.World->IsEditorWorld())
1575     Вызывает UE_LOGF(LogPCG, Verbose, "Flushed change detection status after bTreatEditorViewportAsGenerationSource value change.")
1576     Вызывает ChangeDetector.FlushCachedState()
1579   Записывает в bTreatEditorViewportAsGenSourcePreviousFrame значение bTreatEditorViewportAsGenSource
```

<a id="sym-571838"></a>

## FPCGRuntimeGenScheduler::OnOriginalComponentRegistered

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1583 · function

```
void FPCGRuntimeGenScheduler::OnOriginalComponentRegistered(UPCGComponent * InOriginalComponent)
```

AST · строки 1583–1607

```
1586 Если (!InOriginalComponent || !InOriginalComponent->IsManagedByRuntimeGenSystem() || InOriginalComponent->IsLocalComponent())
1588   Завершает вызов без значения
1592 Вызывает PCGRayTracingUVCache::RequestEnable_GameThread(Context.World ? Context.World->Scene : nullptr)
1595 Записывает в bContextDirty значение true
1597 Записывает в TimeToNextTick значение 0.0f
1599 Ветка препроцессора — #if WITH_EDITOR
1600   Вызывает RegisterGraphParameterChangedEvent(InOriginalComponent)
1603 Вызывает CacheVirtualTexturePrimingInfos(InOriginalComponent)
1606 Вызывает RegisterOriginalRuntimeGenExecutionSource(InOriginalComponent)
```

<a id="sym-571839"></a>

## FPCGRuntimeGenScheduler::OnOriginalComponentUnregistered

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1609 · function

```
void FPCGRuntimeGenScheduler::OnOriginalComponentUnregistered(UPCGComponent * InOriginalComponent)
```

AST · строки 1609–1671

```
1611 Если (!InOriginalComponent || InOriginalComponent->IsLocalComponent())
1613   Завершает вызов без значения
1617 Записывает в bContextDirty значение true
1619 Записывает в TimeToNextTick значение 0.0f
1622 Записывает в bCleanupScanRequired значение true
1624 Ветка препроцессора — #if WITH_EDITOR
1625   Вызывает UnregisterGraphParameterChangedEvent(InOriginalComponent)
1628 Вызывает CachedPrimingInfos.Remove(InOriginalComponent)
1631 Объявляет — TSet<FGridGenerationKey> KeysToCleanup;
1632 Перебор — for (FGridGenerationKey GenerationKey : GeneratedSources)
1634   Если (GenerationKey.GetOriginalSource() == InOriginalComponent)
1636     Вызывает KeysToCleanup.Add(GenerationKey)
1640 Объявляет — TArray<FGridGenerationKey, TInlineAllocator<16>> InvalidKeys;
1642 Перебор — for (const FGridGenerationKey& GenerationKey : KeysToCleanup)
1644   Если (!GenerationKey.IsValid())
1646     Вызывает InvalidKeys.Add(GenerationKey)
1647     Переходит к следующей итерации — continue;
1650   Объявляет — const FPCGGridDescriptor GridDescriptor = GenerationKey.GetGridDescriptor();
1651   Объявляет — const bool bIsOriginalSource = GridDescriptor.GetGridSize() == PCGHiGenGrid::UnboundedGridSize();
1654   Объявляет — IPCGGraphExecutionSource* SourceToCleanup = bIsOriginalSource ? InOriginalComponent : InOriginalComponent->GetExecutionState().GetLocalSource(GridDescriptor, GenerationKey.GetGridCoords());
1657   Если (SourceToCleanup)
1659     Вызывает CleanupSource(GenerationKey, SourceToCleanup)
1663 Перебор — for (const FGridGenerationKey& InvalidKey : InvalidKeys)
1665   Вызывает GeneratedSources.Remove(InvalidKey)
1668 Вызывает CleanupRemainingSources(InOriginalComponent)
1670 Вызывает UnregisterOriginalRuntimeGenExecutionSource(InOriginalComponent)
```

<a id="sym-571840"></a>

## FPCGRuntimeGenScheduler::OnOriginalComponentReplaced

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1673 · function

```
void FPCGRuntimeGenScheduler::OnOriginalComponentReplaced(const UPCGComponent * InOldComponent,UPCGComponent * InNewComponent)
```

AST · строки 1673–1707

```
1675 Если (!InOldComponent || !InNewComponent)
1677   Завершает вызов без значения
1680 Перебор — for (FGridGenerationKey& GenerationKey : GeneratedSources)
1682   Если (GenerationKey.GetOriginalSourceEvenIfGarbage() == InOldComponent)
1684     Вызывает GenerationKey.SetOriginalSource(InNewComponent)
1688 Объявляет — TObjectPtr<UPCGRuntimeGenExecutionSource> OriginalExecutionSource = nullptr;
1689 Если (OriginalExecutionSources.RemoveAndCopyValue(InOldComponent, OriginalExecutionSource))
1691   Вызывает OriginalExecutionSources.Add(InNewComponent, OriginalExecutionSource)
1694   Вызывает OriginalExecutionSource->SetOwningSource(InNewComponent)
1697 Объявляет — TArray<FPCGVirtualTexturePrimingInfo> PrimingInfos;
1698 Если (CachedPrimingInfos.RemoveAndCopyValue(InOldComponent, PrimingInfos))
1700   Вызывает CachedPrimingInfos.Add(InNewComponent, PrimingInfos)
1703 Ветка препроцессора — #if WITH_EDITOR
1704   Вызывает UnregisterGraphParameterChangedEvent(InOldComponent)
1705   Вызывает RegisterGraphParameterChangedEvent(InNewComponent)
```

<a id="sym-571841"></a>

## FPCGRuntimeGenScheduler::OnObjectsReplaced

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1710 · function

```
void FPCGRuntimeGenScheduler::OnObjectsReplaced(const TMap<UObject *,UObject * > & InOldToNewInstances)
```

AST · строки 1710–1720

```
1712 Перебор — for (const TPair<UObject*, UObject*>& OldToNew : InOldToNewInstances)
1714   Объявляет — UPCGComponent* OldComponent = Cast<UPCGComponent>(OldToNew.Key);
1715   Объявляет — UPCGComponent* NewComponent = Cast<UPCGComponent>(OldToNew.Value);
1718   Вызывает OnOriginalComponentReplaced(OldComponent, NewComponent)
```

<a id="sym-571842"></a>

## FPCGRuntimeGenScheduler::FGridGenerationKey::FGridGenerationKey

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1723 · function

```
FPCGRuntimeGenScheduler::FGridGenerationKey::FGridGenerationKey(uint32 InGridSize,const FIntVector & InGridCoords,IPCGGraphExecutionSource * InOriginalSource,IPCGGraphExecutionSource * InLocalSource)
```

Границы Ctags · строки 1723–1745

```
1729 Записывает в bUse2DGrid значение InOriginalSource ? InOriginalSource->GetExecutionState().Use2DGrid() : true
1731 Если (InGridSize == PCGHiGenGrid::UnboundedGridSize())
1733   Объявляет — const AActor* Owner = InOriginalSource ? InOriginalSource->GetExecutionState().GetTypedTarget<AActor>() : nullptr;
1734   Объявляет — const USceneComponent* RootComponent = Owner ? Owner->GetRootComponent() : nullptr;
1736   Если (RootComponent && RootComponent->GetMobility() != EComponentMobility::Movable)
1738     Записывает в CachedBounds значение InOriginalSource->GetExecutionState().GetBounds()
1741 Иначе
1741   Если (InLocalSource)
1743     Записывает в CachedBounds значение InLocalSource->GetExecutionState().GetBounds()
```

<a id="sym-571843"></a>

## FPCGRuntimeGenScheduler::CleanupRemainingSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1747 · function

```
void FPCGRuntimeGenScheduler::CleanupRemainingSources(IPCGGraphExecutionSource * InOriginalSource)
```

AST · строки 1747–1763

```
1752 Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(InOriginalSource); OriginalComponent && InOriginalSource->GetExecutionState().IsManagedByRuntimeGenSystem())
1754   Объявляет — TSet<TObjectPtr<APCGPartitionActor>> PartitionActors = TrackingManager->GetPCGComponentPartitionActorMappings(OriginalComponent);
1755   Перебор — for (TObjectPtr<APCGPartitionActor> PartitionActor : PartitionActors)
1757     Если (IPCGGraphExecutionSource* ComponentToCleanup = PartitionActor->GetLocalComponent(OriginalComponent))
1759       Вызывает CleanupLocalSource(PartitionActor, ComponentToCleanup)
```

<a id="sym-571844"></a>

## FPCGRuntimeGenScheduler::CleanupLocalSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1765 · function

```
void FPCGRuntimeGenScheduler::CleanupLocalSources(const APCGWorldActor * InPCGWorldActor)
```

AST · строки 1765–1817

```
1767 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::CleanupLocalSources)
1769 Вызывает check(InPCGWorldActor)
1772 Операция — using ExecutionSourceToClean = TTuple<FGridGenerationKey, IPCGGraphExecutionSource*>;
1773 Объявляет — TArray<ExecutionSourceToClean, TInlineAllocator<16>> SourcesToClean;
1775 Объявляет — TSet<IPCGGraphExecutionSource*> OriginalSources;
1776 Вызывает OriginalSources.Reserve(16)
1778 Объявляет — TArray<FGridGenerationKey, TInlineAllocator<16>> InvalidKeys;
1781 Перебор — for (const FGridGenerationKey& GenerationKey : GeneratedSources)
1783   Если (!GenerationKey.IsValid())
1785     Вызывает InvalidKeys.Add(GenerationKey)
1786     Переходит к следующей итерации — continue;
1789   Объявляет — const FPCGGridDescriptor GridDescriptor = GenerationKey.GetGridDescriptor();
1790   Объявляет — const FIntVector& GridCoords = GenerationKey.GetGridCoords();
1791   Объявляет — IPCGGraphExecutionSource* OriginalSource = GenerationKey.GetOriginalSource();
1792   Вызывает check(OriginalSource)
1793   Вызывает OriginalSources.Add(OriginalSource)
1796   Если (!GridDescriptor.IsUnboundedGrid())
1798     Объявляет — IPCGGraphExecutionSource* LocalSource = OriginalSource->GetExecutionState().GetLocalSource(GridDescriptor, GridCoords);
1799     Вызывает SourcesToClean.Add({ GenerationKey, LocalSource })
1803 Перебор — for (const FGridGenerationKey& InvalidKey : InvalidKeys)
1805   Вызывает GeneratedSources.Remove(InvalidKey)
1808 Перебор — for (const ExecutionSourceToClean& SourceToClean : SourcesToClean)
1810   Вызывает CleanupSource(SourceToClean.Get<0>(), SourceToClean.Get<1>())
1813 Перебор — for (IPCGGraphExecutionSource* OriginalSource : OriginalSources)
1815   Вызывает CleanupRemainingSources(OriginalSource)
```

<a id="sym-571845"></a>

## FPCGRuntimeGenScheduler::OnLevelStreamingStateChanged

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1819 · function

```
void FPCGRuntimeGenScheduler::OnLevelStreamingStateChanged(UWorld * InWorld,const ULevelStreaming * InLevelStreaming,ULevel * InLevelIfLoaded,ELevelStreamingState InPreviousState,ELevelStreamingState InNewState)
```

AST · строки 1819–1826

```
1821 Если (Context.World == InWorld && (InPreviousState == ELevelStreamingState::LoadedVisible || InNewState == ELevelStreamingState::LoadedVisible))
1824   Вызывает CachedStreamingQueryResults.Empty(CachedStreamingQueryResults.Num())
```

<a id="sym-571846"></a>

## FPCGRuntimeGenScheduler::OnNetworkReplayScrub

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1828 · function

```
void FPCGRuntimeGenScheduler::OnNetworkReplayScrub(UWorld * InWorld)
```

AST · строки 1828–1852

```
1830 Если (Context.World != InWorld || !Subsystem)
1832   Завершает вызов без значения
1835 Записывает в bSuspendedForReplayScrub значение true
1837 Вызывает UE_LOGF(LogPCG, Verbose, "RuntimeGen scheduler suspended for network replay scrub.")
1841 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : Subsystem->GetAllRegisteredExecutionSources())
1843   Если (ExecutionSource && ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
1845     Вызывает Subsystem->OnOriginalExecutionSourceUnregistered(ExecutionSource)
1851 Вызывает ResetPartitionActorPoolToSize(0)
```

<a id="sym-571847"></a>

## FPCGRuntimeGenScheduler::OnNetworkReplayScrubComplete

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1854 · function

```
void FPCGRuntimeGenScheduler::OnNetworkReplayScrubComplete(UWorld * InWorld)
```

AST · строки 1854–1862

```
1856 Если (Context.World == InWorld)
1858   Записывает в bSuspendedForReplayScrub значение false
1860   Вызывает UE_LOGF(LogPCG, Verbose, "RuntimeGen scheduler resumed after network replay scrub.")
```

<a id="sym-571848"></a>

## FPCGRuntimeGenScheduler::CleanupLocalSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1864 · function

```
void FPCGRuntimeGenScheduler::CleanupLocalSource(APCGPartitionActor * InPartitionActor,IPCGGraphExecutionSource * InLocalSource)
```

AST · строки 1864–1936

```
1866 Если (InLocalSource && InLocalSource->GetExecutionState().IsLocalSource())
1868   Объявляет — IPCGGraphExecutionState& ExecutionState = InLocalSource->GetExecutionState();
1870   Если (IPCGGraphExecutionSource* OriginalExecutionSource = ExecutionState.GetOriginalSource())
1872     Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1874       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] CLEANUP: '%ls'", *ExecutionState.GetDebugName())
1877     Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
1878       Операция — ++PCGRuntimeGenSchedulerHelpers::Stats.CleanupCallCounter
1882     Если (UPCGRuntimeGenExecutionSource* RuntimeExecutionSource = Cast<UPCGRuntimeGenExecutionSource>(OriginalExecutionSource))
1884       Вызывает ensure(!InPartitionActor)
1885       Вызывает RuntimeExecutionSource->DestroyLocalSource(Cast<UPCGRuntimeGenExecutionSource>(InLocalSource))
1887     Иначе
1887       Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(OriginalExecutionSource); InPartitionActor && ensure(OriginalComponent))
1890         Вызывает InPartitionActor->RemoveGraphInstance(OriginalComponent)
1893         Объявляет — PCG::TUniqueScopeLock WriteLock(TrackingManager->ComponentToPartitionActorsMapLock);
1894         Объявляет — TSet<TObjectPtr<APCGPartitionActor>>* PartitionActorsPtr = TrackingManager->ComponentToPartitionActorsMap.Find(OriginalComponent);
1896         Если (PartitionActorsPtr)
1898           Вызывает PartitionActorsPtr->Remove(InPartitionActor)
1900           Если (PartitionActorsPtr->IsEmpty())
1902             Вызывает TrackingManager->ComponentToPartitionActorsMap.Remove(OriginalComponent)
1910 Если (InPartitionActor && !InPartitionActor->HasLocalPCGComponents())
1912   Вызывает InPartitionActor->UnregisterPCG()
1914   Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnablePooling.GetValueOnAnyThread())
1916     Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1918       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] RETURNING PARTITION ACTOR TO POOL: '%ls' (%d remaining out of %d)", *InPartitionActor->GetActorNameOrLabel(), PartitionActorPool.Num() + 1, PartitionActorPoolSize)
1921     Ветка препроцессора — #if WITH_EDITOR
1922       Вызывает InPartitionActor->SetActorLabel(*PCGRuntimeGenSchedulerConstants::PooledPartitionActorName)
1924     Вызывает PartitionActorPool.Push(InPartitionActor)
1926   Иначе
1928     Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1930       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] DESTROY PARTITION ACTOR: '%ls'", *InPartitionActor->GetActorNameOrLabel())
1933     Вызывает Context.World->DestroyActor(InPartitionActor)
```

<a id="sym-571849"></a>

## FPCGRuntimeGenScheduler::CleanupSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1938 · function

```
void FPCGRuntimeGenScheduler::CleanupSource(const FGridGenerationKey & GenerationKey,IPCGGraphExecutionSource * InGeneratedSource)
```

AST · строки 1938–1995

```
1940 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::CleanupSource)
1942 Вызывает check(TrackingManager)
1944 Объявляет — const FPCGGridDescriptor GridDescriptor = GenerationKey.GetGridDescriptor();
1945 Объявляет — const FIntVector GridCoords = GenerationKey.GetGridCoords();
1947 Объявляет — APCGPartitionActor* PartitionActor = nullptr;
1949 Если (!InGeneratedSource)
1951   Вызывает UE_LOGF(LogPCG, Warning, "Runtime generated component could not be recovered on grid %d at (%d, %d, %d). It has been lost or destroyed.", GridDescriptor.GetGridSize(), GridCoords.X, GridCoords.Y, GridCoords.Z)
1954   Записывает в PartitionActor значение TrackingManager->GetPartitionActor(GridDescriptor, GridCoords)
1956 Иначе
1958   Записывает в PartitionActor значение InGeneratedSource->GetExecutionState().GetTypedTarget<APCGPartitionActor>()
1960   Если (GridDescriptor.IsUnboundedGrid())
1962     Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
1964       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] CLEANUP: '%ls'", *InGeneratedSource->GetExecutionState().GetDebugName())
1968     Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(InGeneratedSource))
1970       Если (TObjectPtr<UPCGRuntimeGenExecutionSource> FoundOriginalSource = GetOriginalRuntimeGenExecutionSource(OriginalComponent))
1972         Записывает в InGeneratedSource значение FoundOriginalSource
1976     Ветка препроцессора — #if PCG_RGS_ONSCREENDEBUGMESSAGES
1977       Операция — ++PCGRuntimeGenSchedulerHelpers::Stats.CleanupCallCounter
1980     Объявляет — IPCGGraphExecutionState::FCleanupParams CleanupParams;
1981     Записывает в CleanupParams.bCleanupLocalSources значение false
1982     Записывает в CleanupParams.bReleaseManagedResources значение true
1983     Записывает в CleanupParams.bImmediate значение true
1985     Вызывает InGeneratedSource->GetExecutionState().Cleanup(CleanupParams)
1989 Если (PartitionActor || (InGeneratedSource && InGeneratedSource->GetExecutionState().IsLocalSource()))
1991   Вызывает CleanupLocalSource(PartitionActor, InGeneratedSource)
1994 Вызывает GeneratedSources.Remove(GenerationKey)
```

<a id="sym-571850"></a>

## FPCGRuntimeGenScheduler::CleanupDelayedRefreshSources

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 1997 · function

```
void FPCGRuntimeGenScheduler::CleanupDelayedRefreshSources()
```

AST · строки 1997–2052

```
1999 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::CleanupDelayedRefreshSources)
2002 Объявляет — TSet<FGridGenerationKey> SourcesToRemoveLocal = MoveTemp(GeneratedSourcesToRemove);
2006 Перебор — for (const FGridGenerationKey& GenerationKey : SourcesToRemoveLocal)
2008   Если (!GenerationKey.IsValid())
2010     Переходит к следующей итерации — continue;
2013   Объявляет — const FPCGGridDescriptor GridDescriptor = GenerationKey.GetGridDescriptor();
2014   Объявляет — IPCGGraphExecutionSource* OriginalSource = GenerationKey.GetOriginalSource();
2015   Объявляет — const FIntVector& GridCoords = GenerationKey.GetGridCoords();
2018   Если (GridDescriptor.IsUnboundedGrid())
2020     Если (OriginalSource && !OriginalSource->GetExecutionState().IsActive())
2022       Вызывает CleanupSource(GenerationKey, OriginalSource)
2025     Переходит к следующей итерации — continue;
2028   Объявляет — IPCGGraphExecutionSource* LocalSource = OriginalSource ? OriginalSource->GetExecutionState().GetLocalSource(GridDescriptor, GridCoords) : nullptr;
2030   Если (LocalSource)
2032     Объявляет — const FBox OriginalBounds = OriginalSource->GetExecutionState().GetBounds();
2033     Объявляет — const FBox LocalBounds = LocalSource->GetExecutionState().GetBounds();
2035     Если (!OriginalBounds.Intersect(LocalBounds) || !OriginalSource->GetExecutionState().IsActive())
2037       Вызывает CleanupSource(GenerationKey, LocalSource)
2040   Иначе
2043     Вызывает CleanupSource(GenerationKey, /*LocalSource=*/nullptr)
2048 Если (!SourcesToRemoveLocal.IsEmpty())
2050   Записывает в GeneratedSources значение GeneratedSources.Difference(SourcesToRemoveLocal)
```

<a id="sym-571851"></a>

## FPCGRuntimeGenScheduler::RefreshExecutionSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2054 · function

```
void FPCGRuntimeGenScheduler::RefreshExecutionSource(IPCGGraphExecutionSource * InExecutionSource,bool bRemovePartitionActors)
```

AST · строки 2054–2282

```
2056 Если (!InExecutionSource || !ensure(IsInGameThread()))
2058   Завершает вызов без значения
2061 Объявляет — IPCGGraphExecutionState& ExecutionState = InExecutionSource->GetExecutionState();
2062 Объявляет — IPCGGraphExecutionSource* OriginalSource = ExecutionState.GetOriginalSource();
2063 Объявляет — UPCGComponent* OriginalComponent = Cast<UPCGComponent>(OriginalSource);
2066 Если (TObjectPtr<UPCGRuntimeGenExecutionSource> FoundOriginalSource = GetOriginalRuntimeGenExecutionSource(OriginalComponent))
2068   Записывает в OriginalSource значение FoundOriginalSource
2069   Записывает в OriginalComponent значение Cast<UPCGComponent>(FoundOriginalSource->GetOwningSource())
2072   Вызывает FoundOriginalSource->SetOwningSource(OriginalComponent)
2074 Иначе
2074   Если (UPCGRuntimeGenExecutionSource* OriginalRuntimeGenSource = Cast<UPCGRuntimeGenExecutionSource>(OriginalSource))
2076     Записывает в OriginalComponent значение Cast<UPCGComponent>(OriginalRuntimeGenSource->GetOwningSource())
2079 Если (!OriginalSource || !OriginalComponent)
2081   Завершает вызов без значения
2087 Если (OriginalComponent == OriginalSourceBeingRegistered)
2089   Завершает вызов без значения
2092 Объявляет — const bool bUseActorComponentlessGeneration = OriginalComponent->UseActorComponentlessGeneration();
2093 Объявляет — const bool bHasExistingRuntimeGenExecutionSource = OriginalExecutionSources.Contains(OriginalComponent);
2095 Если (bUseActorComponentlessGeneration != bHasExistingRuntimeGenExecutionSource)
2098   Записывает в bRemovePartitionActors значение true
2102 Вызывает ChangeDetector.FlushCachedState(OriginalSource)
2104 Записывает в TimeToNextTick значение 0.0
2106 Объявляет — const bool bLoggingEnabled = PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread();
2109 Если (ExecutionState.IsGenerating())
2111   Вызывает ExecutionState.Cancel()
2114 Объявляет — IPCGGraphExecutionState& OriginalExecutionState = OriginalSource->GetExecutionState();
2116 Если (!bRemovePartitionActors)
2122   Если (ExecutionState.IsLocalSource())
2124     Если (bLoggingEnabled)
2126       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] SHALLOW REFRESH LOCAL COMPONENT: '%ls'", *ExecutionState.GetDebugName())
2129     Вызывает GeneratedSourcesToRemove.Emplace({ ExecutionState.GetGenerationGridSize(), ExecutionState.GetGenerationGridCoords(), OriginalSource, InExecutionSource })
2131     Объявляет — IPCGGraphExecutionState::FCleanupParams CleanupParams;
2132     Записывает в CleanupParams.bReleaseManagedResources значение false
2133     Записывает в CleanupParams.bImmediate значение true
2135     Вызывает ExecutionState.Cleanup(CleanupParams)
2137   Иначе
2140     Вызывает GeneratedSourcesToRemove.Emplace({ PCGHiGenGrid::UnboundedGridSize(), FIntVector(0), OriginalSource })
2143     Перебор — for (const FGridGenerationKey& Key : GeneratedSources)
2145       Если (Key.GetOriginalSource() == OriginalSource && !GeneratedSourcesToRemove.Contains(Key))
2147         Если (IPCGGraphExecutionSource* LocalSource = OriginalExecutionState.GetLocalSource(Key.GetGridDescriptor(), Key.GetGridCoords()))
2149           Объявляет — IPCGGraphExecutionState& LocalExecutionState = LocalSource->GetExecutionState();
2151           Если (bLoggingEnabled)
2153             Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] SHALLOW REFRESH LOCAL COMPONENT: '%ls'", *LocalExecutionState.GetDebugName())
2156           Объявляет — IPCGGraphExecutionState::FCleanupParams CleanupParams;
2157           Записывает в CleanupParams.bReleaseManagedResources значение false
2158           Записывает в CleanupParams.bImmediate значение true
2160           Вызывает LocalExecutionState.Cleanup(CleanupParams)
2163           Если (UPCGComponent* PCGComponent = Cast<UPCGComponent>(LocalSource))
2165             Вызывает PCGComponent->SetPropertiesFromOriginal(OriginalComponent)
2169         Вызывает GeneratedSourcesToRemove.Add(Key)
2173     Если (bLoggingEnabled)
2175       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] SHALLOW REFRESH COMPONENT: '%ls' PARTITIONED: %d", *OriginalExecutionState.GetDebugName(), OriginalExecutionState.IsPartitioned() ? 1 : 0)
2180     Объявляет — IPCGGraphExecutionState::FCleanupParams CleanupParams;
2181     Записывает в CleanupParams.bReleaseManagedResources значение false
2182     Записывает в CleanupParams.bImmediate значение true
2184     Вызывает OriginalExecutionState.Cleanup(CleanupParams)
2187 Иначе
2191   Объявляет — auto RefreshLocalSource = [this, OriginalSource, bLoggingEnabled](IPCGGraphExecutionSource* LocalSource) { check(LocalSource); IPCGGraphExecutionState& LocalExecutionState = LocalSource->GetExecutionState(); // Find the specific generation key for this execution source, if it exists, cleanup and generate. FGridGenerationKey LocalSourceKey(LocalExecutionState.GetGenerationGridSize(), LocalExecutionState.GetGenerationGridCoords(), OriginalSource, LocalSource); if (GeneratedSources.Find(LocalSourceKey)) { if (bLoggingEnabled) { UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] DEEP REFRESH LOCAL COMPONENT: '%ls'", *LocalExecutionState.GetDebugName()); } CleanupSource(LocalSourceKey, LocalSource); } };
2211   Если (ExecutionState.IsLocalSource())
2213     Вызывает RefreshLocalSource(InExecutionSource)
2215   Иначе
2217     Объявляет — TArray<FGridGenerationKey> GenerationKeys;
2219     Перебор — for (FGridGenerationKey GenerationKey : GeneratedSources)
2221       Если (GenerationKey.GetOriginalSource() == OriginalSource)
2223         Вызывает GenerationKeys.Add(GenerationKey)
2228     Перебор — for (FGridGenerationKey GenerationKey : GenerationKeys)
2230       Объявляет — const FPCGGridDescriptor GridDescriptor = GenerationKey.GetGridDescriptor();
2233       Если (GridDescriptor.IsUnboundedGrid())
2235         Если (bLoggingEnabled)
2237           Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] DEEP REFRESH COMPONENT: '%ls' PARTITIONED: %d", *OriginalExecutionState.GetDebugName(), OriginalExecutionState.IsPartitioned() ? 1 : 0)
2242         Вызывает CleanupSource(GenerationKey, OriginalSource)
2245       Иначе
2247         Объявляет — const FIntVector GridCoords = GenerationKey.GetGridCoords();
2249         Если (IPCGGraphExecutionSource* LocalSource = OriginalExecutionState.GetLocalSource(GridDescriptor, GridCoords))
2251           Вызывает RefreshLocalSource(LocalSource)
2253         Иначе
2256           Вызывает CleanupSource(GenerationKey, nullptr)
2264 Если (!ExecutionState.IsLocalSource() && bUseActorComponentlessGeneration != bHasExistingRuntimeGenExecutionSource)
2266   Если (bUseActorComponentlessGeneration)
2268     Вызывает RegisterOriginalRuntimeGenExecutionSource(OriginalComponent)
2270   Иначе
2272     Вызывает UnregisterOriginalRuntimeGenExecutionSource(OriginalComponent)
2276 Если (!ExecutionState.IsLocalSource())
2279   Записывает в bContextDirty значение true
2280   Записывает в bCleanupScanRequired значение true
```

<a id="sym-571852"></a>

## FPCGRuntimeGenScheduler::RefreshExecutionSource::__anon57f0f3a70902

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2192 · function

```
FPCGRuntimeGenScheduler::RefreshExecutionSource::__anon57f0f3a70902(IPCGGraphExecutionSource* LocalSource)
```

Лямбда AST · строки 2192–2209

```
2191 Захват лямбды — [this, OriginalSource, bLoggingEnabled]
2193 Вызывает check(LocalSource)
2195 Объявляет — IPCGGraphExecutionState& LocalExecutionState = LocalSource->GetExecutionState();
2198 Объявляет — FGridGenerationKey LocalSourceKey(LocalExecutionState.GetGenerationGridSize(), LocalExecutionState.GetGenerationGridCoords(), OriginalSource, LocalSource);
2200 Если (GeneratedSources.Find(LocalSourceKey))
2202   Если (bLoggingEnabled)
2204     Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] DEEP REFRESH LOCAL COMPONENT: '%ls'", *LocalExecutionState.GetDebugName())
2207   Вызывает CleanupSource(LocalSourceKey, LocalSource)
```

<a id="sym-571853"></a>

## FPCGRuntimeGenScheduler::GetPartitionActorFromPool

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2284 · function

```
APCGPartitionActor * FPCGRuntimeGenScheduler::GetPartitionActorFromPool(const FPCGGridDescriptor & GridDescriptor,const FIntVector & GridCoords)
```

AST · строки 2284–2339

```
2286 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::GetPartitionActorFromPool)
2288 Вызывает check(TrackingManager)
2290 Если (!Context.World)
2292   Вызывает UE_LOGF(LogPCG, Error, "[GetPartitionActorFromPool] World is null.")
2293   Возвращает nullptr
2297 Если (APCGPartitionActor* ExistingActor = TrackingManager->GetPartitionActor(GridDescriptor, GridCoords))
2299   Возвращает ExistingActor
2303 Если (PartitionActorPool.IsEmpty())
2306   Объявляет — const uint32 CurrentPoolSize = FMath::Max(1, PartitionActorPoolSize > 0 ? PartitionActorPoolSize : PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationBasePoolSize.GetValueOnAnyThread());
2308   Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
2310     Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] INCREASING TRANSIENT PARTITION ACTOR POOL SIZE BY (%d)", CurrentPoolSize)
2314   Вызывает AddPartitionActorPoolCount(CurrentPoolSize)
2317 Вызывает check(!PartitionActorPool.IsEmpty())
2318 Объявляет — APCGPartitionActor* PartitionActor = PartitionActorPool.Pop();
2320 Ветка препроцессора — #if WITH_EDITOR
2321   Объявляет — const FName ActorName = *APCGPartitionActor::GetPCGPartitionActorName(GridDescriptor, GridCoords);
2322   Вызывает PartitionActor->SetActorLabel(ActorName.ToString())
2325 Объявляет — const FVector CellCenter(FVector(GridCoords.X + 0.5, GridCoords.Y + 0.5, GridCoords.Z + 0.5) * GridDescriptor.GetGridSize());
2326 Если (!PartitionActor->Teleport(CellCenter))
2328   Вызывает UE_LOGF(LogPCG, Error, "[RUNTIMEGEN] Could not set the location of RuntimeGen partition actor '%ls'.", *PartitionActor->GetActorNameOrLabel())
2331 Ветка препроцессора — #if WITH_EDITOR
2332   Вызывает PartitionActor->SetLockLocation(true)
2336 Вызывает PartitionActor->PostCreation(GridDescriptor)
2338 Возвращает PartitionActor
```

<a id="sym-571854"></a>

## FPCGRuntimeGenScheduler::AddPartitionActorPoolCount

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2341 · function

```
void FPCGRuntimeGenScheduler::AddPartitionActorPoolCount(int32 Count)
```

AST · строки 2341–2371

```
2343 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGRuntimeGenScheduler::AddPartitionActorPoolCount)
2345 Обновляет PartitionActorPoolSize операцией += с Count
2347 Объявляет — FActorSpawnParameters SpawnParams;
2348 Ветка препроцессора — #if WITH_EDITOR
2350   Записывает в SpawnParams.bHideFromSceneOutliner значение PCGRuntimeGenSchedulerHelpers::CVarHideActorsFromOutliner.GetValueOnAnyThread()
2353 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
2354 Обновляет SpawnParams.ObjectFlags операцией &= с ~RF_Transactional
2357 Записывает в SpawnParams.OverrideLevel значение Context.World->PersistentLevel
2360 Цикл — for (int32 I = 0; I < Count; ++I)
2363   Объявляет — APCGPartitionActor* NewActor = Context.World->SpawnActor<APCGPartitionActor>(SpawnParams);
2364   Вызывает check(NewActor)
2365   Вызывает NewActor->SetToRuntimeGenerated()
2366   Вызывает PartitionActorPool.Add(NewActor)
2367   Ветка препроцессора — #if WITH_EDITOR
2368     Вызывает NewActor->SetActorLabel(PCGRuntimeGenSchedulerConstants::PooledPartitionActorName)
```

<a id="sym-571855"></a>

## FPCGRuntimeGenScheduler::ResetPartitionActorPoolToSize

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2373 · function

```
void FPCGRuntimeGenScheduler::ResetPartitionActorPoolToSize(uint32 NewPoolSize)
```

AST · строки 2373–2383

```
2375 Перебор — for (APCGPartitionActor* PartitionActor : PartitionActorPool)
2377   Вызывает Context.World->DestroyActor(PartitionActor)
2380 Вызывает PartitionActorPool.Empty()
2381 Записывает в PartitionActorPoolSize значение 0
2382 Вызывает AddPartitionActorPoolCount(NewPoolSize)
```

<a id="sym-571856"></a>

## FPCGRuntimeGenScheduler::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2385 · function

```
void FPCGRuntimeGenScheduler::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 2385–2400

```
2387 Если (GenSourceManager)
2389   Вызывает GenSourceManager->AddReferencedObjects(Collector)
2393 Вызывает Collector.AddReferencedObjects(PartitionActorPool)
2396 Перебор — for (auto& [OriginalComponent, ExecutionSource] : OriginalExecutionSources)
2398   Вызывает Collector.AddReferencedObject(ExecutionSource)
```

<a id="sym-571857"></a>

## FPCGRuntimeGenScheduler::CacheVirtualTexturePrimingInfos

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2402 · function

```
void FPCGRuntimeGenScheduler::CacheVirtualTexturePrimingInfos(UPCGComponent * InOriginalComponent)
```

AST · строки 2402–2434

```
2404 Вызывает CachedPrimingInfos.Remove(InOriginalComponent)
2406 Объявляет — const UPCGGraphInstance* Graph = InOriginalComponent ? InOriginalComponent->GetGraphInstance() : nullptr;
2407 Объявляет — const FInstancedPropertyBag* UserParametersStruct = Graph ? Graph->GetUserParametersStruct() : nullptr;
2408 Объявляет — const UPropertyBag* PropertyBag = UserParametersStruct ? UserParametersStruct->GetPropertyBagStruct() : nullptr;
2410 Если (!PropertyBag)
2412   Завершает вызов без значения
2415 Объявляет — TArray<FPCGVirtualTexturePrimingInfo> PrimingInfos;
2417 Перебор — for (const FPropertyBagPropertyDesc& PropertyDesc : PropertyBag->GetPropertyDescs())
2419   Если (PropertyDesc.ValueType == EPropertyBagPropertyType::Struct && PropertyDesc.ValueTypeObject == TBaseStructure<FPCGVirtualTexturePrimingInfo>::Get())
2421     Объявляет — TValueOrError<FPCGVirtualTexturePrimingInfo*, EPropertyBagResult> Property = UserParametersStruct->GetValueStruct<FPCGVirtualTexturePrimingInfo>(PropertyDesc);
2423     Если (Property.HasValue() && Property.GetValue() && !Property.GetValue()->VirtualTexture.IsNull())
2425       Вызывает PrimingInfos.Add(*Property.GetValue())
2430 Если (!PrimingInfos.IsEmpty())
2432   Вызывает CachedPrimingInfos.Add(InOriginalComponent, MoveTemp(PrimingInfos))
```

<a id="sym-571858"></a>

## FPCGRuntimeGenScheduler::RefreshContext

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2436 · function

```
void FPCGRuntimeGenScheduler::RefreshContext()
```

AST · строки 2436–2484

```
2438 Объявляет — const bool bAnyRuntimeGenSourcesBefore = Context.bAnyRuntimeGenSourcesExist;
2440 Записывает в Context.bAnySourcesUse2DGrids значение false
2441 Записывает в Context.bAnySourcesUse3DGrids значение false
2442 Записывает в Context.bAnySourcesUseFrustumCulling значение false
2443 Записывает в Context.bAnyRuntimeGenSourcesExist значение false
2445 Объявляет — auto ProcessExecutionSources = [&ContextInner=Context](const TSet<IPCGGraphExecutionSource*>& InExecutionSources) { for (IPCGGraphExecutionSource* ExecutionSource : InExecutionSources) { if (ExecutionSource && ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem()) { ContextInner.bAnyRuntimeGenSourcesExist = true; const bool bUses2DGrid = ExecutionSource->GetExecutionState().Use2DGrid(); ContextInner.bAnySourcesUse2DGrids |= bUses2DGrid; ContextInner.bAnySourcesUse3DGrids |= !bUses2DGrid; if (const UPCGSchedulingPolicyBase* Policy = ExecutionSource->GetExecutionState().GetRuntimeGenSchedulingPolicy()) { ContextInner.bAnySourcesUseFrustumCulling |= Policy->CullsBasedOnDirection(); } } } };
2465 Вызывает ProcessExecutionSources(TrackingManager->GetAllRegisteredNonPartitionedExecutionSources())
2466 Вызывает ProcessExecutionSources(TrackingManager->GetAllRegisteredPartitionedExecutionSources())
2468 Если (PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableDebugging.GetValueOnAnyThread())
2470   Если (bAnyRuntimeGenSourcesBefore != Context.bAnyRuntimeGenSourcesExist)
2472     Если (Context.bAnyRuntimeGenSourcesExist)
2474       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] THERE ARE NOW RUNTIME EXECUTION SOURCES IN THE LEVEL. SCHEDULER WILL BEGIN TICKING.")
2476     Иначе
2478       Вызывает UE_LOGF(LogPCG, Warning, "[RUNTIMEGEN] THERE ARE NO MORE RUNTIME EXECUTION SOURCES. SCHEDULER WILL ONLY TICK TO CLEANUP.")
2483 Записывает в bContextDirty значение false
```

<a id="sym-571859"></a>

## FPCGRuntimeGenScheduler::RefreshContext::__anon57f0f3a70a02

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2446 · function

```
FPCGRuntimeGenScheduler::RefreshContext::__anon57f0f3a70a02(const TSet<IPCGGraphExecutionSource*>& InExecutionSources)
```

Лямбда AST · строки 2446–2463

```
2445 Захват лямбды — [&ContextInner=Context]
2447 Перебор — for (IPCGGraphExecutionSource* ExecutionSource : InExecutionSources)
2449   Если (ExecutionSource && ExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
2451     Записывает в ContextInner.bAnyRuntimeGenSourcesExist значение true
2453     Объявляет — const bool bUses2DGrid = ExecutionSource->GetExecutionState().Use2DGrid();
2454     Обновляет ContextInner.bAnySourcesUse2DGrids операцией |= с bUses2DGrid
2455     Обновляет ContextInner.bAnySourcesUse3DGrids операцией |= с !bUses2DGrid
2457     Если (const UPCGSchedulingPolicyBase* Policy = ExecutionSource->GetExecutionState().GetRuntimeGenSchedulingPolicy())
2459       Обновляет ContextInner.bAnySourcesUseFrustumCulling операцией |= с Policy->CullsBasedOnDirection()
```

<a id="sym-571860"></a>

## FPCGRuntimeGenScheduler::IsChangeDetectionEnabled

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2486 · function

```
bool FPCGRuntimeGenScheduler::IsChangeDetectionEnabled() const
```

Возвращает результат PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableChangeDetection.GetValueOnGameThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2486–2489

```
2488 Возвращает PCGRuntimeGenSchedulerHelpers::CVarRuntimeGenerationEnableChangeDetection.GetValueOnGameThread()
```

<a id="sym-571861"></a>

## FPCGRuntimeGenScheduler::RegisterOriginalRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2491 · function

```
void FPCGRuntimeGenScheduler::RegisterOriginalRuntimeGenExecutionSource(UPCGComponent * InOriginalComponent)
```

AST · строки 2491–2509

```
2493 Если (InOriginalComponent && InOriginalComponent->UseActorComponentlessGeneration())
2495   Если (TObjectPtr<UPCGRuntimeGenExecutionSource> FoundOriginalSource = GetOriginalRuntimeGenExecutionSource(InOriginalComponent))
2498     Вызывает FoundOriginalSource->SetOwningSource(InOriginalComponent)
2500   Иначе
2503     Объявляет — UPCGRuntimeGenExecutionSource* NewSource = NewObject<UPCGRuntimeGenExecutionSource>();
2504     Вызывает NewSource->Register(InOriginalComponent)
2506     Вызывает OriginalExecutionSources.Add(InOriginalComponent, NewSource)
```

<a id="sym-571862"></a>

## FPCGRuntimeGenScheduler::UnregisterOriginalRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2511 · function

```
void FPCGRuntimeGenScheduler::UnregisterOriginalRuntimeGenExecutionSource(UPCGComponent * InOriginalComponent)
```

AST · строки 2511–2529

```
2513 Если (TObjectPtr<UPCGRuntimeGenExecutionSource>* FoundRuntimeGenSource = OriginalExecutionSources.Find(InOriginalComponent))
2515   Если (*FoundRuntimeGenSource)
2517     Объявляет — IPCGGraphExecutionState::FCleanupParams CleanupParams;
2518     Записывает в CleanupParams.bCleanupLocalSources значение true
2519     Записывает в CleanupParams.bReleaseManagedResources значение true
2520     Записывает в CleanupParams.bImmediate значение true
2522     Вызывает (*FoundRuntimeGenSource)->Cleanup(CleanupParams)
2523     Вызывает (*FoundRuntimeGenSource)->Unregister()
2524     Вызывает (*FoundRuntimeGenSource)->MarkAsGarbage()
2527   Вызывает OriginalExecutionSources.Remove(InOriginalComponent)
```

<a id="sym-571863"></a>

## FPCGRuntimeGenScheduler::GetOriginalRuntimeGenExecutionSource

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2531 · function

```
UPCGRuntimeGenExecutionSource * FPCGRuntimeGenScheduler::GetOriginalRuntimeGenExecutionSource(UPCGComponent * InOriginalComponent)
```

AST · строки 2531–2539

```
2533 Если (TObjectPtr<UPCGRuntimeGenExecutionSource>* FoundOriginalSource = OriginalExecutionSources.Find(InOriginalComponent); FoundOriginalSource)
2535   Возвращает *FoundOriginalSource
2538 Возвращает nullptr
```

<a id="sym-571864"></a>

## FPCGRuntimeGenScheduler::RegisterGraphParameterChangedEvent

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2542 · function

```
void FPCGRuntimeGenScheduler::RegisterGraphParameterChangedEvent(const UPCGComponent * InOriginalComponent)
```

AST · строки 2542–2553

```
2544 Если (UPCGGraph* Graph = InOriginalComponent ? InOriginalComponent->GetGraph() : nullptr)
2546   Объявляет — FDelegateHandle* FoundDelegateHandle = GraphParamChangedEventHandles.Find(InOriginalComponent);
2548   Если (!FoundDelegateHandle)
2550     Вызывает GraphParamChangedEventHandles.Add(InOriginalComponent, Graph->OnGraphParametersChangedDelegate.AddRaw(this, &FPCGRuntimeGenScheduler::OnGraphParametersChanged))
```

<a id="sym-571865"></a>

## FPCGRuntimeGenScheduler::UnregisterGraphParameterChangedEvent

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2555 · function

```
void FPCGRuntimeGenScheduler::UnregisterGraphParameterChangedEvent(const UPCGComponent * InOriginalComponent)
```

AST · строки 2555–2566

```
2557 Объявляет — FDelegateHandle DelegateHandle;
2559 Если (GraphParamChangedEventHandles.RemoveAndCopyValue(InOriginalComponent, DelegateHandle))
2561   Если (UPCGGraph* Graph = InOriginalComponent ? InOriginalComponent->GetGraph() : nullptr)
2563     Вызывает Graph->OnGraphParametersChangedDelegate.Remove(DelegateHandle)
```

<a id="sym-571866"></a>

## FPCGRuntimeGenScheduler::OnGraphParametersChanged

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2568 · function

```
void FPCGRuntimeGenScheduler::OnGraphParametersChanged(UPCGGraphInterface * InGraph,EPCGGraphParameterEvent InChangeType,FName InChangedPropertyName)
```

AST · строки 2568–2610

```
2570 Объявляет — TArray<UPCGComponent*> OriginalComponents;
2572 Объявляет — TSet<IPCGGraphExecutionSource*> PartitionedExecutionSources = TrackingManager->GetAllRegisteredPartitionedExecutionSources();
2573 Объявляет — TSet<IPCGGraphExecutionSource*> NonPartitionedExecutionSources = TrackingManager->GetAllRegisteredNonPartitionedExecutionSources();
2575 Вызывает OriginalComponents.Reserve(PartitionedExecutionSources.Num() + NonPartitionedExecutionSources.Num())
2577 Объявляет — auto ShouldCachePrimingInfosForComponent = [InGraph](const UPCGComponent* OriginalComponent) { return OriginalComponent->bActivated && OriginalComponent->IsManagedByRuntimeGenSystem() && OriginalComponent->GetGraph() == InGraph; };
2583 Перебор — for (IPCGGraphExecutionSource* OriginalSource : PartitionedExecutionSources)
2585   Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(OriginalSource))
2587     Если (ShouldCachePrimingInfosForComponent(OriginalComponent))
2589       Вызывает OriginalComponents.Add(OriginalComponent)
2595 Перебор — for (IPCGGraphExecutionSource* OriginalSource : NonPartitionedExecutionSources)
2597   Если (UPCGComponent* OriginalComponent = Cast<UPCGComponent>(OriginalSource))
2599     Если (ShouldCachePrimingInfosForComponent(OriginalComponent))
2601       Вызывает OriginalComponents.Add(OriginalComponent)
2606 Перебор — for (UPCGComponent* Component : OriginalComponents)
2608   Вызывает CacheVirtualTexturePrimingInfos(Component)
```

<a id="sym-571867"></a>

## FPCGRuntimeGenScheduler::OnGraphParametersChanged::__anon57f0f3a70b02

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2578 · function

```
FPCGRuntimeGenScheduler::OnGraphParametersChanged::__anon57f0f3a70b02(const UPCGComponent* OriginalComponent)
```

Лямбда AST · строки 2578–2580

```
2577 Захват лямбды — [InGraph]
2579 Возвращает OriginalComponent->bActivated && OriginalComponent->IsManagedByRuntimeGenSystem() && OriginalComponent->GetGraph() == InGraph
```

<a id="sym-571868"></a>

## FPCGRuntimeGenScheduler::OnCVarSinkFired

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2614 · function

```
void FPCGRuntimeGenScheduler::OnCVarSinkFired()
```

AST · строки 2614–2687

```
2616 Вызывает check(IsInGameThread())
2618 Если (!TrackingManager)
2620   Завершает вызов без значения
2624 Объявляет — TMap<FString, TArray<IPCGGraphExecutionSource*>> CVarToSources;
2626 Объявляет — auto GatherSources = [&](const TSet<IPCGGraphExecutionSource*>& Sources) { for (IPCGGraphExecutionSource* Source : Sources) { const UPCGGraph* Graph = Source ? Source->GetExecutionState().GetGraph() : nullptr; if (!Graph || Graph->ConsoleVariablesTriggeringRefresh.IsEmpty()) { continue; } for (const FString& CVarName : Graph->ConsoleVariablesTriggeringRefresh) { CVarToSources.FindOrAdd(CVarName).Add(Source); } } };
2643 Вызывает GatherSources(TrackingManager->GetAllRegisteredPartitionedExecutionSources())
2644 Вызывает GatherSources(TrackingManager->GetAllRegisteredNonPartitionedExecutionSources())
2647 Если (CVarToSources.IsEmpty())
2649   Вызывает WatchedCVarLastValues.Empty()
2650   Завершает вызов без значения
2654 Объявляет — TSet<IPCGGraphExecutionSource*> SourcesToRefresh;
2656 Перебор — for (auto& [CVarName, Sources] : CVarToSources)
2658   Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(*CVarName);
2659   Если (!CVar)
2661     Переходит к следующей итерации — continue;
2664   Объявляет — const FString CurrentValue = CVar->GetString();
2665   Объявляет — FString& CachedValue = WatchedCVarLastValues.FindOrAdd(CVarName);
2667   Если (CachedValue != CurrentValue)
2669     Записывает в CachedValue значение CurrentValue
2670     Вызывает SourcesToRefresh.Append(Sources)
2675 Цикл — for (auto It = WatchedCVarLastValues.CreateIterator(); It; ++It)
2677   Если (!CVarToSources.Contains(It->Key))
2679     Вызывает It.RemoveCurrent()
2683 Перебор — for (IPCGGraphExecutionSource* Source : SourcesToRefresh)
2685   Вызывает RefreshExecutionSource(Source, /*bRemovePartitionActors=*/true)
```

<a id="sym-571869"></a>

## FPCGRuntimeGenScheduler::OnCVarSinkFired::__anon57f0f3a70c02

Plugins/PCG/Source/PCG/Private/RuntimeGen/PCGRuntimeGenScheduler.cpp, строка 2627 · function

```
FPCGRuntimeGenScheduler::OnCVarSinkFired::__anon57f0f3a70c02(const TSet<IPCGGraphExecutionSource*>& Sources)
```

Лямбда AST · строки 2627–2641

```
2626 Захват лямбды — [&]
2628 Перебор — for (IPCGGraphExecutionSource* Source : Sources)
2630   Объявляет — const UPCGGraph* Graph = Source ? Source->GetExecutionState().GetGraph() : nullptr;
2631   Если (!Graph || Graph->ConsoleVariablesTriggeringRefresh.IsEmpty())
2633     Переходит к следующей итерации — continue;
2636   Перебор — for (const FString& CVarName : Graph->ConsoleVariablesTriggeringRefresh)
2638     Вызывает CVarToSources.FindOrAdd(CVarName).Add(Source)
```

<a id="sym-571870"></a>

## UPCGSchedulingPolicyBase::PostLoad

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.cpp, строка 13 · function

```
void UPCGSchedulingPolicyBase::PostLoad()
```

AST · строки 13–17

```
15 Вызывает Super::PostLoad()
16 Вызывает UpdateWorldPartitionTargetGridsHash()
```

<a id="sym-571871"></a>

## UPCGSchedulingPolicyBase::PostEditChangeProperty

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.cpp, строка 20 · function

```
void UPCGSchedulingPolicyBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 20–28

```
22 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
24 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UPCGSchedulingPolicyBase, WorldPartitionTargetGrids))
26   Вызывает UpdateWorldPartitionTargetGridsHash()
```

<a id="sym-571872"></a>

## UPCGSchedulingPolicyBase::UpdateWorldPartitionTargetGridsHash

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.cpp, строка 31 · function

```
void UPCGSchedulingPolicyBase::UpdateWorldPartitionTargetGridsHash()
```

AST · строки 31–50

```
33 Если (WorldPartitionTargetGrids.IsEmpty())
35   Записывает в WorldPartitionTargetGridsHash значение 0
36   Завершает вызов без значения
41 Объявляет — TArray<uint64, TInlineAllocator<8>> Packed;
42 Вызывает Packed.Reserve(WorldPartitionTargetGrids.Num())
43 Перебор — for (const FName& Name : WorldPartitionTargetGrids)
45   Вызывает Packed.Add(Name.ToUnstableInt())
47 Вызывает Packed.Sort()
49 Записывает в WorldPartitionTargetGridsHash значение FXxHash64::HashBuffer(Packed.GetData(), Packed.Num() * sizeof(uint64)).Hash
```

<a id="sym-571873"></a>

## UPCGSchedulingPolicyBase::IsEquivalent

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyBase.cpp, строка 52 · function

```
bool UPCGSchedulingPolicyBase::IsEquivalent(const UPCGSchedulingPolicyBase * OtherSchedulingPolicy) const
```

AST · строки 52–97

```
54 Если (this == OtherSchedulingPolicy)
56   Возвращает true
59 Если (!OtherSchedulingPolicy)
61   Возвращает false
64 Если (GridStreamingDependencyMode != OtherSchedulingPolicy->GridStreamingDependencyMode)
66   Возвращает false
70 Если (GridsDependentOnWorldStreaming.Num() != OtherSchedulingPolicy->GridsDependentOnWorldStreaming.Num())
72   Возвращает false
75 Перебор — for (EPCGHiGenGrid Grid : GridsDependentOnWorldStreaming)
77   Если (!OtherSchedulingPolicy->GridsDependentOnWorldStreaming.Contains(Grid))
79     Возвращает false
83 Если (WorldPartitionTargetGrids.Num() != OtherSchedulingPolicy->WorldPartitionTargetGrids.Num())
85   Возвращает false
88 Перебор — for (const FName& GridName : WorldPartitionTargetGrids)
90   Если (!OtherSchedulingPolicy->WorldPartitionTargetGrids.Contains(GridName))
92     Возвращает false
96 Возвращает true
```

<a id="sym-571874"></a>

## UPCGSchedulingPolicyDistanceAndDirection::CalculatePriority

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.cpp, строка 12 · function

```
double UPCGSchedulingPolicyDistanceAndDirection::CalculatePriority(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

AST · строки 12–75

```
14 Вызывает check(InGenSource)
16 Объявляет — double Priority = 0.0;
17 Объявляет — double MaxPriority = 0.0;
19 Если (bUseDistance || bUseDirection)
21   Объявляет — TOptional<FVector> GenSourcePositionOptional = InGenSource->GetPosition();
23   Если (ensure(GenSourcePositionOptional.IsSet()))
25     Объявляет — FVector GenSourcePosition = GenSourcePositionOptional.GetValue();
26     Если (bUse2DGrid)
28       Записывает в GenSourcePosition.Z значение 0.0
31     Объявляет — const FVector GenSourceToComponent = GenerationBounds.GetClosestPointTo(GenSourcePosition) - GenSourcePosition;
33     Если (GenSourceToComponent.IsNearlyZero())
36       Возвращает 1.0
39     Если (bUseDistance)
42       Объявляет — const double GridSize = FMath::Max(GenerationBounds.GetSize().X, GenerationBounds.GetSize().Y);
43       Объявляет — const double DistInCells = GenSourceToComponent.Length() / GridSize;
45       Объявляет — const double DistPriority = 1.0 / FMath::Max(DistInCells, 1.0);
47       Обновляет Priority операцией += с DistPriority
48       Обновляет MaxPriority операцией += с 1.0
51     Если (bUseDirection)
53       Объявляет — TOptional<FVector> GenSourceDirectionOptional = InGenSource->GetDirection();
55       Если ((GenSourceDirectionOptional.IsSet()))
58         Объявляет — const double DirectionDotProd = FVector::DotProduct(GenSourceToComponent.GetSafeNormal(), GenSourceDirectionOptional.GetValue());
59         Обновляет Priority операцией += с DirectionWeight * FMath::Lerp(0.5, 1.0, DirectionDotProd)
60         Обновляет MaxPriority операцией += с DirectionWeight
67 Если (MaxPriority > 0.0)
69   Обновляет Priority операцией /= с MaxPriority
72 Вызывает ensure(Priority >= 0.0 && Priority <= 1.0)
74 Возвращает Priority
```

<a id="sym-571875"></a>

## UPCGSchedulingPolicyDistanceAndDirection::ShouldGenerate

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.cpp, строка 77 · function

```
bool UPCGSchedulingPolicyDistanceAndDirection::ShouldGenerate(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

AST · строки 77–105

```
80 Объявляет — const bool bIsLocal = InGenSource->IsLocal();
81 Если ((NetworkMode == EPCGSchedulingPolicyNetworkMode::Client && !bIsLocal) || (NetworkMode == EPCGSchedulingPolicyNetworkMode::Server && bIsLocal))
83   Возвращает false
86 Если (!bUseFrustumCulling)
88   Возвращает true
91 Объявляет — const TOptional<FConvexVolume> ViewFrustumOptional = InGenSource->GetViewFrustum(bUse2DGrid);
93 Если (!ViewFrustumOptional.IsSet())
95   Возвращает true
98 Объявляет — FVector Center, Extents;
99 Вызывает GenerationBounds.GetCenterAndExtents(Center, Extents)
103 Объявляет — const FConvexVolume ViewFrustum = ViewFrustumOptional.GetValue();
104 Возвращает ViewFrustum.IntersectBox(Center, Extents * GenerateBoundsModifier)
```

<a id="sym-571876"></a>

## UPCGSchedulingPolicyDistanceAndDirection::ShouldCull

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.cpp, строка 107 · function

```
bool UPCGSchedulingPolicyDistanceAndDirection::ShouldCull(const IPCGGenSourceBase * InGenSource,const FBox & GenerationBounds,bool bUse2DGrid) const
```

AST · строки 107–137

```
110 Объявляет — const bool bIsLocal = InGenSource->IsLocal();
111 Если ((NetworkMode == EPCGSchedulingPolicyNetworkMode::Client && !bIsLocal) || (NetworkMode == EPCGSchedulingPolicyNetworkMode::Server && bIsLocal))
113   Возвращает true
116 Если (!bUseFrustumCulling)
119   Возвращает false
122 Объявляет — const TOptional<FConvexVolume> ViewFrustumOptional = InGenSource->GetViewFrustum(bUse2DGrid);
124 Если (!ViewFrustumOptional.IsSet())
126   Возвращает false
129 Объявляет — FVector Center, Extents;
130 Вызывает GenerationBounds.GetCenterAndExtents(Center, Extents)
133 Объявляет — const FConvexVolume ViewFrustum = ViewFrustumOptional.GetValue();
135 Объявляет — const float CleanupModifier = FMath::Max(GenerateBoundsModifier + 0.1, CleanupBoundsModifier);
136 Возвращает !ViewFrustum.IntersectBox(Center, Extents * CleanupModifier)
```

<a id="sym-571877"></a>

## UPCGSchedulingPolicyDistanceAndDirection::IsEquivalent

Plugins/PCG/Source/PCG/Private/RuntimeGen/SchedulingPolicies/PCGSchedulingPolicyDistanceAndDirection.cpp, строка 139 · function

```
bool UPCGSchedulingPolicyDistanceAndDirection::IsEquivalent(const UPCGSchedulingPolicyBase * OtherSchedulingPolicy) const
```

AST · строки 139–163

```
141 Если (this == OtherSchedulingPolicy)
143   Возвращает true
146 Если (!Super::IsEquivalent(OtherSchedulingPolicy))
148   Возвращает false
151 Если (const UPCGSchedulingPolicyDistanceAndDirection* Other = Cast<UPCGSchedulingPolicyDistanceAndDirection>(OtherSchedulingPolicy))
153   Возвращает bUseDistance == Other->bUseDistance && bUseDirection == Other->bUseDirection && DirectionWeight == Other->DirectionWeight && bUseFrustumCulling == Other->bUseFrustumCulling && GenerateBoundsModifier == Other->GenerateBoundsModifier && CleanupBoundsModifier == Other->CleanupBoundsModifier && NetworkMode == Other->NetworkMode
162 Возвращает false
```

<a id="sym-571878"></a>

## PCGSpatialAlgo::AStar::FNode::FNode

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 12 · function

```
PCGSpatialAlgo::AStar::FNode::FNode(const FPointDescription * InPointDescription,const int32 InPreviousNodeIndex,const double InLocalCost,const double InEstimatedGoalCost)
```

AST · строки 12–17

```
13 Инициализирует — : PointDescription(InPointDescription) , PreviousNodeIndex(InPreviousNodeIndex) , LocalCost(InLocalCost) , EstimatedGoalCost(InEstimatedGoalCost)
17 Пустое тело функции.
```

<a id="sym-571879"></a>

## PCGSpatialAlgo::AStar::FNode::GetLocation

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 19 · function

```
const FVector & PCGSpatialAlgo::AStar::FNode::GetLocation() const
```

Возвращает результат PointDescription->GetLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 19–22

```
21 Возвращает PointDescription->GetLocation()
```

<a id="sym-571880"></a>

## PCGSpatialAlgo::AStar::FSearchState::FSearchState

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 52 · function

```
PCGSpatialAlgo::AStar::FSearchState::FSearchState()
```

AST · строки 52–54

```
52 Инициализирует — : InternalSearchData{MakeUnique<FInternalSearchData>()}
54 Пустое тело функции.
```

<a id="sym-571881"></a>

## PCGSpatialAlgo::AStar::FSearchState::~FSearchState

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 56 · prototype

```
PCGSpatialAlgo::AStar::FSearchState::~FSearchState()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-571882"></a>

## PCGSpatialAlgo::AStar::Helpers::CompareNodes

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 60 · function

```
bool PCGSpatialAlgo::AStar::Helpers::CompareNodes(const FNode & Node1,const FNode & Node2)
```

Результат определяет оператор < для левого операнда Node1.EstimatedGoalCost и правого операнда Node2.EstimatedGoalCost.

AST · строки 60–63

```
62 Возвращает Node1.EstimatedGoalCost < Node2.EstimatedGoalCost
```

<a id="sym-571883"></a>

## PCGSpatialAlgo::AStar::Helpers::BuildFinalPath

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 65 · function

```
void PCGSpatialAlgo::AStar::Helpers::BuildFinalPath(const FSearchState & SearchState,const FNode & FinalNode,const bool bCopyOriginatingPoints,TArray<FPointDescription> & OutPath)
```

AST · строки 65–82

```
67 Вызывает check(&FinalNode)
69 Вызывает OutPath.Reset()
71 Объявляет — const FNode* Node = &FinalNode;
72 Тело цикла — do // Build path from the goal backwards.
74   Вызывает OutPath.Emplace(*Node->PointDescription)
76   Записывает в Node значение Node->PreviousNodeIndex != INDEX_NONE ? &SearchState.InternalSearchData->NodeList[Node->PreviousNodeIndex] : nullptr
72 Условие продолжения — (Node)
81 Вызывает Algo::Reverse(OutPath)
```

<a id="sym-571884"></a>

## PCGSpatialAlgo::AStar::Helpers::GetNearestGoalToLocation

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 84 · function

```
TTuple<int32,double> PCGSpatialAlgo::AStar::Helpers::GetNearestGoalToLocation(const FSearchState & SearchState,const FPointDescription & FromPosition)
```

AST · строки 84–104

```
86 Вызывает check(SearchState.InternalSearchData->InternalGoalPointsDescriptions.Num() > 0)
88 Объявляет — double MinCostToGoal = std::numeric_limits<double>::max();
89 Объявляет — int32 CurrentGoalIndex = INDEX_NONE;
90 Цикл — for (int32 GoalIndex = 0; GoalIndex < SearchState.InternalSearchData->InternalGoalPointsDescriptions.Num(); ++GoalIndex)
92   Объявляет — const FPointDescription& CurGoal = SearchState.InternalSearchData->InternalGoalPointsDescriptions[GoalIndex];
93   Объявляет — const double CurDistToGoalSqr = FVector::DistSquared(FromPosition.GetLocation(), CurGoal.GetLocation());
94   Объявляет — const double CurCostToGoal = SearchState.CostFunction(FromPosition, CurDistToGoalSqr, CurGoal);
95   Если (CurCostToGoal < MinCostToGoal)
97     Записывает в MinCostToGoal значение CurCostToGoal
98     Записывает в CurrentGoalIndex значение GoalIndex
101 Вызывает check(CurrentGoalIndex != INDEX_NONE)
103 Возвращает MakeTuple(CurrentGoalIndex, MinCostToGoal)
```

<a id="sym-571885"></a>

## PCGSpatialAlgo::AStar::Cost::CalculateCost_EuclideanDistance

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 109 · function

```
double PCGSpatialAlgo::AStar::Cost::CalculateCost_EuclideanDistance(const FPointDescription & PreviousNodePoint,const double DistanceToPreviousNodeSquared,const FPointDescription & CurrentPoint)
```

Возвращает результат FMath::Sqrt с аргументами DistanceToPreviousNodeSquared. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FMath::Sqrt(DistanceToPreviousNodeSquared)
```

<a id="sym-571886"></a>

## PCGSpatialAlgo::AStar::Heuristic::CalculateHeuristic_EuclideanDistance

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 118 · function

```
double PCGSpatialAlgo::AStar::Heuristic::CalculateHeuristic_EuclideanDistance(const FVector & CurrentLocation,const FVector & GoalLocation)
```

Возвращает результат FVector::Dist с аргументами CurrentLocation, GoalLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FVector::Dist(CurrentLocation, GoalLocation)
```

<a id="sym-571887"></a>

## PCGSpatialAlgo::AStar::Initialize

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 126 · function

```
void PCGSpatialAlgo::AStar::Initialize(const FPCGPointInputRange & StartPoint,const FPCGPointInputRange & GoalPoints,FSearchState & OutSearchState)
```

AST · строки 126–155

```
128 Записывает в OutSearchState.GoalPoints значение GoalPoints
129 Записывает в OutSearchState.InternalSearchData->InternalStartPointDescription значение FPointDescription{StartPoint,0}
131 Вызывает OutSearchState.InternalSearchData->NodeList.Reset()
132 Вызывает OutSearchState.InternalSearchData->NodeList.Emplace(&OutSearchState.InternalSearchData->InternalStartPointDescription, /*InParent=*/INDEX_NONE, /*InCost=*/0.0, /*HeuristicCost=*/0.0)
133 Вызывает OutSearchState.InternalSearchData->OpenIndexList.Reset()
135 Вызывает OutSearchState.InternalSearchData->OpenIndexList.Add(0)
136 Вызывает OutSearchState.InternalSearchData->ClosedIndexList.Reset()
137 Вызывает OutSearchState.InternalSearchData->PointDescriptionToNodeIndexMap.Reset()
140 Объявляет — int32 OrigNumPoint = OutSearchState.OriginatingPointData->GetNumPoints();
141 Вызывает OutSearchState.InternalSearchData->InternalOriginatingPointsDescriptions.Empty()
142 Вызывает OutSearchState.InternalSearchData->InternalOriginatingPointsDescriptions.Reserve(OrigNumPoint)
143 Цикл — for (int32 Index = 0; Index < OrigNumPoint; ++Index)
145   Вызывает OutSearchState.InternalSearchData->InternalOriginatingPointsDescriptions.Emplace(FPointDescription{{OutSearchState.OriginatingPointData, 0, OrigNumPoint}, Index})
148 Объявляет — int32 GoalNumPoint = OutSearchState.GoalPoints.RangeSize;
149 Вызывает OutSearchState.InternalSearchData->InternalGoalPointsDescriptions.Empty()
150 Вызывает OutSearchState.InternalSearchData->InternalGoalPointsDescriptions.Reserve(GoalNumPoint)
151 Цикл — for (int32 Index = 0; Index < GoalNumPoint; ++Index)
153   Вызывает OutSearchState.InternalSearchData->InternalGoalPointsDescriptions.Emplace(FPointDescription{OutSearchState.GoalPoints, Index})
```

<a id="sym-571888"></a>

## PCGSpatialAlgo::AStar::ExecuteSearchIteration

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 158 · function

```
ESearchResult PCGSpatialAlgo::AStar::ExecuteSearchIteration(const FSearchSettings & SearchSettings,FSearchState & SearchState,TArray<FPointDescription> & OutPath)
```

AST · строки 158–297

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGPathfindingElement::Algorithm::ExecuteSearchIteration)
161 Вызывает check(SearchState.OriginatingPointData)
164 Если ((SearchState.GoalPoints.RangeSize==0) || !ensure(!SearchState.InternalSearchData->OpenIndexList.IsEmpty()))
166   Возвращает ESearchResult::Invalid
169 Объявляет — FSearchState::FInternalSearchData::FNodeList& NodeList = SearchState.InternalSearchData->NodeList;
171 Объявляет — auto HeapPredicate = [&SearchState](int32 Index1, int32 Index2) { return Helpers::CompareNodes(SearchState.InternalSearchData->NodeList[Index1], SearchState.InternalSearchData->NodeList[Index2]); };
174 Объявляет — int32 CurrentNodeIndex;
175 Вызывает SearchState.InternalSearchData->OpenIndexList.HeapPop(CurrentNodeIndex, HeapPredicate, EAllowShrinking::No)
177 Объявляет — TTuple<int32, double> GoalInfo = Helpers::GetNearestGoalToLocation(SearchState, *NodeList[CurrentNodeIndex].PointDescription);
178 Объявляет — const int32 CurrentGoalIndex = (GoalInfo.Get<0>());
179 Объявляет — const double MinDistanceToGoal = GoalInfo.Get<1>();
180 Объявляет — const FVector& CurrentGoal = SearchState.InternalSearchData->InternalGoalPointsDescriptions[CurrentGoalIndex].GetLocation();
182 Объявляет — auto PerPointProcessing = [&NodeList, CurrentNodeIndex, &CurrentGoal, &HeapPredicate, &SearchSettings, &SearchState](const FPointDescription* PointDescription, const double DistanceToPointSquared) { const bool bTrackedPoint = SearchState.InternalSearchData->PointDescriptionToNodeIndexMap.Contains(PointDescription); // Node has already been ruled out. if (bTrackedPoint && SearchState.InternalSearchData->ClosedIndexList.Contains(SearchState.InternalSearchData->PointDescriptionToNodeIndexMap[PointDescription])) { return; } const double TentativeNewLocalCost = NodeList[CurrentNodeIndex].LocalCost + SearchState.CostFunction(*NodeList[CurrentNodeIndex].PointDescription, DistanceToPointSquared, *PointDescription); // Blocked paths don't need expansion here, and serve no purpose at this point (at least from that direction) from being visited. if (TentativeNewLocalCost == std::numeric_limits<double>::max()) { return; } /** Implementation Note: If there are multiple goals, a heuristic to a specific goal is not valid. The goal * can not be changed during the pathfinding process, as neighbor evaluation is tied to the heuristic to the * current goal at any point. Nodes may be ruled out and added to the Closed List */ auto GetHeuristicCost = [&SearchSettings, &SearchState](const FVector& CurrentPoint, const FVector& GoalPoint) -> double { return (SearchState.GoalPoints.RangeSize > 1) ? 0.0 : SearchSettings.HeuristicWeight * SearchState.HeuristicFunction(CurrentPoint, GoalPoint); }; // Not tracking this point yet--add it to the node list and map it. if (!bTrackedPoint) { const double HeuristicCost = GetHeuristicCost(PointDescription->GetLocation(), CurrentGoal); NodeList.Emplace(PointDescription, CurrentNodeIndex, TentativeNewLocalCost, TentativeNewLocalCost + HeuristicCost); const int32 NewNodeIndex = NodeList.Num() - 1; SearchState.InternalSearchData->OpenIndexList.HeapPush(NewNodeIndex, HeapPredicate); SearchState.InternalSearchData->PointDescriptionToNodeIndexMap.Emplace(PointDescription, NewNodeIndex); return; } // Check if the path to this neighbor is a better path than its current one. If so, update accordingly. const int32 NeighborIndex = SearchState.InternalSearchData->PointDescriptionToNodeIndexMap[PointDescription]; FNode& Neighbor = SearchState.InternalSearchData->NodeList[NeighborIndex]; if (TentativeNewLocalCost < Neighbor.LocalCost) { const int32 CurrentOpenListIndex = SearchState.InternalSearchData->OpenIndexList.Find(NeighborIndex); check(CurrentOpenListIndex != INDEX_NONE); // The priority may have changed, so remove the index and add it again. SearchState.InternalSearchData->OpenIndexList.HeapRemoveAt(CurrentOpenListIndex, HeapPredicate, EAllowShrinking::No); const double HeuristicCost = GetHeuristicCost(PointDescription->GetLocation(), CurrentGoal); Neighbor.PreviousNodeIndex = CurrentNodeIndex; Neighbor.LocalCost = TentativeNewLocalCost; Neighbor.EstimatedGoalCost = TentativeNewLocalCost + HeuristicCost; SearchState.InternalSearchData->OpenIndexList.HeapPush(NeighborIndex, HeapPredicate); } };
242 Если (FMath::IsNearlyZero(MinDistanceToGoal))
244   Вызывает Helpers::BuildFinalPath(SearchState, SearchState.InternalSearchData->NodeList[CurrentNodeIndex], SearchSettings.bCopyOriginatingPoints, OutPath)
245   Возвращает ESearchResult::Complete
248 Иначе
248   Если (MinDistanceToGoal <= SearchSettings.SearchDistance)
250     Вызывает PerPointProcessing(&SearchState.InternalSearchData->InternalGoalPointsDescriptions[CurrentGoalIndex], MinDistanceToGoal*MinDistanceToGoal)
254 Вызывает UPCGOctreeQueries::ForEachPointInsideSphere( SearchState.OriginatingPointData, NodeList[CurrentNodeIndex].GetLocation(), SearchSettings.SearchDistance, [&PerPointProcessing, &OriginatingPointsDescriptions=SearchState.InternalSearchData->InternalOriginatingPointsDescriptions](const UPCGBasePointData* BasePointData, int32 PointIndex, const double DistanceToPointSquared) { PerPointProcessing(&(OriginatingPointsDescriptions[PointIndex]), DistanceToPointSquared); })
264 Вызывает SearchState.InternalSearchData->ClosedIndexList.Add(CurrentNodeIndex)
267 Если (SearchState.InternalSearchData->OpenIndexList.IsEmpty())
269   Вызывает OutPath.Reset()
271   Если (SearchSettings.bAcceptPartialPath)
274     Объявляет — int32 ClosestNodeIndex = INDEX_NONE;
275     Объявляет — double ClosestDistance = std::numeric_limits<double>::max();
276     Перебор — for (const int32 NodeIndex : SearchState.InternalSearchData->ClosedIndexList)
278       Объявляет — TTuple<int32, double> ClosestGoalInfo = Helpers::GetNearestGoalToLocation(SearchState, *SearchState.InternalSearchData->NodeList[NodeIndex].PointDescription);
279       Объявляет — const double CurGoalDistance = ClosestGoalInfo.Get<1>();
280       Если (CurGoalDistance < ClosestDistance)
282         Записывает в ClosestDistance значение CurGoalDistance
283         Записывает в ClosestNodeIndex значение NodeIndex
287     Вызывает Helpers::BuildFinalPath(SearchState, SearchState.InternalSearchData->NodeList[ClosestNodeIndex], SearchSettings.bCopyOriginatingPoints, OutPath)
288     Возвращает ESearchResult::Partial
290   Иначе
292     Возвращает ESearchResult::Invalid
296 Возвращает ESearchResult::Processing
```

<a id="sym-571889"></a>

## PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780102

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 171 · function

```
PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780102(int32 Index1, int32 Index2)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — [&SearchState]
171 Возвращает Helpers::CompareNodes(SearchState.InternalSearchData->NodeList[Index1], SearchState.InternalSearchData->NodeList[Index2])
```

<a id="sym-571890"></a>

## PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780202

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 183 · function

```
PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780202(const FPointDescription* PointDescription, const double DistanceToPointSquared)
```

Лямбда AST · строки 183–239

```
182 Захват лямбды — [&NodeList, CurrentNodeIndex, &CurrentGoal, &HeapPredicate, &SearchSettings, &SearchState]
184 Объявляет — const bool bTrackedPoint = SearchState.InternalSearchData->PointDescriptionToNodeIndexMap.Contains(PointDescription);
186 Если (bTrackedPoint && SearchState.InternalSearchData->ClosedIndexList.Contains(SearchState.InternalSearchData->PointDescriptionToNodeIndexMap[PointDescription]))
188   Завершает вызов без значения
191 Объявляет — const double TentativeNewLocalCost = NodeList[CurrentNodeIndex].LocalCost + SearchState.CostFunction(*NodeList[CurrentNodeIndex].PointDescription, DistanceToPointSquared, *PointDescription);
194 Если (TentativeNewLocalCost == std::numeric_limits<double>::max())
196   Завершает вызов без значения
203 Объявляет — auto GetHeuristicCost = [&SearchSettings, &SearchState](const FVector& CurrentPoint, const FVector& GoalPoint) -> double { return (SearchState.GoalPoints.RangeSize > 1) ? 0.0 : SearchSettings.HeuristicWeight * SearchState.HeuristicFunction(CurrentPoint, GoalPoint); };
209 Если (!bTrackedPoint)
211   Объявляет — const double HeuristicCost = GetHeuristicCost(PointDescription->GetLocation(), CurrentGoal);
212   Вызывает NodeList.Emplace(PointDescription, CurrentNodeIndex, TentativeNewLocalCost, TentativeNewLocalCost + HeuristicCost)
214   Объявляет — const int32 NewNodeIndex = NodeList.Num() - 1;
215   Вызывает SearchState.InternalSearchData->OpenIndexList.HeapPush(NewNodeIndex, HeapPredicate)
216   Вызывает SearchState.InternalSearchData->PointDescriptionToNodeIndexMap.Emplace(PointDescription, NewNodeIndex)
218   Завершает вызов без значения
222 Объявляет — const int32 NeighborIndex = SearchState.InternalSearchData->PointDescriptionToNodeIndexMap[PointDescription];
223 Объявляет — FNode& Neighbor = SearchState.InternalSearchData->NodeList[NeighborIndex];
224 Если (TentativeNewLocalCost < Neighbor.LocalCost)
226   Объявляет — const int32 CurrentOpenListIndex = SearchState.InternalSearchData->OpenIndexList.Find(NeighborIndex);
227   Вызывает check(CurrentOpenListIndex != INDEX_NONE)
230   Вызывает SearchState.InternalSearchData->OpenIndexList.HeapRemoveAt(CurrentOpenListIndex, HeapPredicate, EAllowShrinking::No)
232   Объявляет — const double HeuristicCost = GetHeuristicCost(PointDescription->GetLocation(), CurrentGoal);
233   Записывает в Neighbor.PreviousNodeIndex значение CurrentNodeIndex
234   Записывает в Neighbor.LocalCost значение TentativeNewLocalCost
235   Записывает в Neighbor.EstimatedGoalCost значение TentativeNewLocalCost + HeuristicCost
237   Вызывает SearchState.InternalSearchData->OpenIndexList.HeapPush(NeighborIndex, HeapPredicate)
```

<a id="sym-571891"></a>

## PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780202::__anonc88b71780302

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 204 · function

```
double PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780202::__anonc88b71780302(const FVector& CurrentPoint, const FVector& GoalPoint)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [&SearchSettings, &SearchState]
205 Возвращает (SearchState.GoalPoints.RangeSize > 1) ? 0.0 : SearchSettings.HeuristicWeight * SearchState.HeuristicFunction(CurrentPoint, GoalPoint)
```

<a id="sym-571892"></a>

## PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780402

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGAStar.cpp, строка 259 · function

```
PCGSpatialAlgo::AStar::ExecuteSearchIteration::__anonc88b71780402(const UPCGBasePointData* BasePointData, int32 PointIndex, const double DistanceToPointSquared)
```

Лямбда AST · строки 259–261

```
258 Захват лямбды — [&PerPointProcessing, &OriginatingPointsDescriptions=SearchState.InternalSearchData->InternalOriginatingPointsDescriptions]
260 Вызывает PerPointProcessing(&(OriginatingPointsDescriptions[PointIndex]), DistanceToPointSquared)
```

<a id="sym-571893"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::ENUM_CLASS_FLAGS

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 35 · prototype

```
PCGSpatialAlgo::MarchingSquaresAlgo::ENUM_CLASS_FLAGS(Edge)
```

[Одноимённые определения макроса](macros.md#macro-508)

Комментарий исходника

```
Define it as flags so that we can use it as a bitfield for masking seen edges.
```

<a id="sym-571894"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::Params::SplitIndex

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 42 · function

```
void PCGSpatialAlgo::MarchingSquaresAlgo::Params::SplitIndex(int32 Index,int32 & OutX,int32 & OutY) const
```

AST · строки 42–46

```
44 Записывает в OutX значение Index / (CellCountY - 1)
45 Записывает в OutY значение Index % (CellCountY - 1)
```

<a id="sym-571895"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::Params::GetNextIndex

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 52 · function

```
int32 PCGSpatialAlgo::MarchingSquaresAlgo::Params::GetNextIndex(int32 X,int32 Y,Edge EdgeId) const
```

AST · строки 52–81

```
54 Выбор ветви — switch (EdgeId)
56   Ветка Edge::Id_0
57     Операция — --X
58     Выходит из ближайшего цикла или switch — break;
59   Ветка Edge::Id_1
60     Операция — ++Y
61     Выходит из ближайшего цикла или switch — break;
62   Ветка Edge::Id_2
63     Операция — ++X
64     Выходит из ближайшего цикла или switch — break;
65   Ветка Edge::Id_3
66     Операция — --Y
67     Выходит из ближайшего цикла или switch — break;
68   Ветка default
69     Вызывает checkNoEntry()
70     Возвращает INDEX_NONE
73 Если (X < 0 || X >= (CellCountX - 1) || Y < 0 || Y >= (CellCountY - 1))
75   Возвращает INDEX_NONE
77 Иначе
79   Возвращает X * (CellCountY - 1) + Y
```

<a id="sym-571896"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::GetNextEdge

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 85 · function

```
Edge PCGSpatialAlgo::MarchingSquaresAlgo::GetNextEdge(Edge EdgeId)
```

AST · строки 85–102

```
88 Выбор ветви — switch (EdgeId)
90   Ветка Edge::Id_0
91     Возвращает Edge::Id_2
92   Ветка Edge::Id_1
93     Возвращает Edge::Id_3
94   Ветка Edge::Id_2
95     Возвращает Edge::Id_0
96   Ветка Edge::Id_3
97     Возвращает Edge::Id_1
98   Ветка default
99     Вызывает checkNoEntry()
100     Возвращает Edge::Invalid
```

<a id="sym-571897"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::GetEdgeId

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 108 · function

```
Edge PCGSpatialAlgo::MarchingSquaresAlgo::GetEdgeId(uint8 Type,Edge InputEdge)
```

AST · строки 108–164

```
110 Выбор ветви — switch (Type)
112   Ветка 1
113   Ветка 14
114     Возвращает InputEdge == Edge::Id_2 ? Edge::Id_3 : Edge::Id_2
115   Ветка 2
116   Ветка 13
117     Возвращает InputEdge == Edge::Id_1 ? Edge::Id_2 : Edge::Id_1
118   Ветка 3
119   Ветка 12
120     Возвращает InputEdge == Edge::Id_1 ? Edge::Id_3 : Edge::Id_1
121   Ветка 4
122   Ветка 11
123     Возвращает InputEdge == Edge::Id_0 ? Edge::Id_1 : Edge::Id_0
124   Ветка 5
126     Выбор ветви — switch (InputEdge)
128       Ветка Edge::Id_1
129         Возвращает Edge::Id_2
130       Ветка Edge::Id_2
131         Возвращает Edge::Id_1
132       Ветка Edge::Id_3
133         Возвращает Edge::Id_0
134       Ветка Edge::Id_0
135       Ветка default
136         Возвращает Edge::Id_3
139   Ветка 6
140   Ветка 9
141     Возвращает InputEdge == Edge::Id_0 ? Edge::Id_2 : Edge::Id_0
142   Ветка 7
143   Ветка 8
144     Возвращает InputEdge == Edge::Id_3 ? Edge::Id_0 : Edge::Id_3
145   Ветка 10
147     Выбор ветви — switch (InputEdge)
149       Ветка Edge::Id_1
150         Возвращает Edge::Id_0
151       Ветка Edge::Id_2
152         Возвращает Edge::Id_3
153       Ветка Edge::Id_3
154         Возвращает Edge::Id_2
155       Ветка Edge::Id_0
156       Ветка default
157         Возвращает Edge::Id_1
160   Ветка default
161     Вызывает checkNoEntry()
162     Возвращает Edge::Invalid
```

<a id="sym-571898"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::GetStartingEdges

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 171 · function

```
TTuple<Edge,Edge> PCGSpatialAlgo::MarchingSquaresAlgo::GetStartingEdges(uint8 InType,Edge InEdgeMask)
```

AST · строки 171–190

```
174 Если (InType == 5)
176   Возвращает EnumHasAnyFlags(InEdgeMask, Edge::Id_0) ? TTuple<Edge, Edge>{ Edge::Id_3, Edge::Id_0 } : TTuple<Edge, Edge>{ Edge::Id_1, Edge::Id_2 }
178 Иначе
178   Если (InType == 10)
180     Возвращает EnumHasAnyFlags(InEdgeMask, Edge::Id_0) ? TTuple<Edge, Edge>{ Edge::Id_0, Edge::Id_1 } : TTuple<Edge, Edge>{ Edge::Id_2, Edge::Id_3 }
182   Иначе
185     Объявляет — const Edge FirstEdge = GetEdgeId(InType, Edge::Invalid);
186     Объявляет — const Edge SecondEdge = GetEdgeId(InType, FirstEdge);
188     Возвращает InType >= 8 ? TTuple<Edge, Edge>{ FirstEdge, SecondEdge } : TTuple<Edge, Edge>{ SecondEdge, FirstEdge }
```

<a id="sym-571899"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::GetEdgeCoordinate

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 197 · function

```
FVector2D PCGSpatialAlgo::MarchingSquaresAlgo::GetEdgeCoordinate(int32 X,int32 Y,Edge EdgeId,const double & Isovalue,TFunctionRef<double (int32,int32)> ValueQuery,bool bUseLinearInterpolation)
```

AST · строки 197–260

```
199 Объявляет — FVector2D Result(X, Y);
201 Объявляет — double Ratio = 0.5;
202 Если (bUseLinearInterpolation)
204   Объявляет — double Value1{};
205   Объявляет — double Value2{};
206   Выбор ветви — switch (EdgeId)
208     Ветка Edge::Id_0
209       Записывает в Value1 значение ValueQuery(X, Y)
210       Записывает в Value2 значение ValueQuery(X, Y + 1)
211       Выходит из ближайшего цикла или switch — break;
212     Ветка Edge::Id_1
213       Записывает в Value1 значение ValueQuery(X, Y + 1)
214       Записывает в Value2 значение ValueQuery(X + 1, Y + 1)
215       Выходит из ближайшего цикла или switch — break;
216     Ветка Edge::Id_2
217       Записывает в Value1 значение ValueQuery(X + 1, Y)
218       Записывает в Value2 значение ValueQuery(X + 1, Y + 1)
219       Выходит из ближайшего цикла или switch — break;
220     Ветка Edge::Id_3
221       Записывает в Value1 значение ValueQuery(X, Y)
222       Записывает в Value2 значение ValueQuery(X + 1, Y)
223       Выходит из ближайшего цикла или switch — break;
224     Ветка default
225       Вызывает checkNoEntry()
226       Выходит из ближайшего цикла или switch — break;
230   Если (!FMath::IsNearlyEqual(Value1, Value2))
232     Записывает в Ratio значение (Isovalue - Value1) / (Value2 - Value1)
236 Вызывает check(Ratio >= 0.0 && Ratio <= 1.0)
238 Выбор ветви — switch (EdgeId)
240   Ветка Edge::Id_0
241     Обновляет Result.Y операцией += с Ratio
242     Выходит из ближайшего цикла или switch — break;
243   Ветка Edge::Id_1
244     Обновляет Result.Y операцией += с 1
245     Обновляет Result.X операцией += с Ratio
246     Выходит из ближайшего цикла или switch — break;
247   Ветка Edge::Id_2
248     Обновляет Result.X операцией += с 1
249     Обновляет Result.Y операцией += с Ratio
250     Выходит из ближайшего цикла или switch — break;
251   Ветка Edge::Id_3
252     Обновляет Result.X операцией += с Ratio
253     Выходит из ближайшего цикла или switch — break;
254   Ветка default
255     Вызывает checkNoEntry()
256     Выходит из ближайшего цикла или switch — break;
259 Возвращает Result
```

<a id="sym-571900"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::Marching

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 274 · function

```
void PCGSpatialAlgo::MarchingSquaresAlgo::Marching(MarchingArgs & Args,int32 StartingIndex,Edge StartingEdgeId)
```

AST · строки 274–333

```
276 Объявляет — auto MarkEdgeSeenAndRemove = [&Candidates = Args.Candidates](int32 Index, Edge EdgeId) { check(Candidates.Contains(Index)); EnumRemoveFlags(Candidates[Index], EdgeId); // If we have seen all the edges, remove it. if (!Candidates[Index]) { Candidates.Remove(Index); } };
289 Объявляет — int32 Index = StartingIndex;
290 Объявляет — Edge EdgeId = StartingEdgeId;
292 Вызывает check(Args.CurrentLine)
294 Цикл с условием — while (true)
296   Объявляет — Edge NextEdgeId = GetEdgeId(Args.Types[Index], EdgeId);
298   Объявляет — int32 X, Y;
299   Вызывает Args.IndexParams.SplitIndex(Index, X, Y)
301   Вызывает Args.CurrentLine->Add(GetEdgeCoordinate(X, Y, NextEdgeId, Args.Isovalue, Args.ValueQuery, Args.bUseLinearInterpolation))
303   Вызывает MarkEdgeSeenAndRemove(Index, NextEdgeId)
305   Объявляет — const int32 NextIndex = Args.IndexParams.GetNextIndex(X, Y, NextEdgeId);
306   Если (NextIndex == INDEX_NONE || !Args.Candidates.Contains(NextIndex))
309     Завершает вызов без значения
312   Записывает в NextEdgeId значение GetNextEdge(NextEdgeId)
315   Если (!EnumHasAnyFlags(Args.Candidates[NextIndex], NextEdgeId))
317     Выходит из ближайшего цикла или switch — break;
321   Вызывает MarkEdgeSeenAndRemove(NextIndex, NextEdgeId)
324   Если (!Args.Candidates.Contains(NextIndex))
326     Выходит из ближайшего цикла или switch — break;
330   Записывает в Index значение NextIndex
331   Записывает в EdgeId значение NextEdgeId
```

<a id="sym-571901"></a>

## PCGSpatialAlgo::MarchingSquaresAlgo::Marching::__anon85b3d18a0102

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 277 · function

```
PCGSpatialAlgo::MarchingSquaresAlgo::Marching::__anon85b3d18a0102(int32 Index, Edge EdgeId)
```

Лямбда AST · строки 277–287

```
276 Захват лямбды — [&Candidates = Args.Candidates]
278 Вызывает check(Candidates.Contains(Index))
280 Вызывает EnumRemoveFlags(Candidates[Index], EdgeId)
283 Если (!Candidates[Index])
285   Вызывает Candidates.Remove(Index)
```

<a id="sym-571902"></a>

## PCGSpatialAlgo::MarchingSquares

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGMarchingSquares.cpp, строка 337 · function

```
TArray<PCGSpatialAlgo::FPCGMarchingSquareResult> PCGSpatialAlgo::MarchingSquares(const int32 CellCountX,const int32 CellCountY,const double Isovalue,TFunctionRef<double (int32 X,int32 Y)> ValueQuery,bool bUseLinearInterpolation)
```

AST · строки 337–450

```
339 Если (CellCountX < 1 || CellCountY < 1)
341   Возвращает {}
344 Операция — using Edge = MarchingSquaresAlgo::Edge;
346 Объявляет — MarchingSquaresAlgo::Params Params{ CellCountX, CellCountY };
350 Объявляет — TArray<uint8> Types;
351 Вызывает Types.SetNumUninitialized((Params.CellCountX - 1) * (Params.CellCountY - 1))
356 Объявляет — TMap<int32, Edge> Candidates;
359 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMarchingSquares::GatheringCandidates)
361 Цикл — for (int32 X = 0; X < Params.CellCountX - 1; ++X)
363   Цикл — for (int32 Y = 0; Y < Params.CellCountY - 1; ++Y)
365     Объявляет — const int32 Index = X * (Params.CellCountY - 1) + Y;
366     Объявляет — uint8& CurrentType = Types[Index];
367     Записывает в CurrentType значение 0
371     Если (ValueQuery(X, Y) >= Isovalue)
371       Обновляет CurrentType операцией |= с (1 << 3)
372     Если (ValueQuery(X, Y + 1) >= Isovalue)
372       Обновляет CurrentType операцией |= с (1 << 2)
373     Если (ValueQuery(X + 1, Y + 1) >= Isovalue)
373       Обновляет CurrentType операцией |= с (1 << 1)
374     Если (ValueQuery(X + 1, Y) >= Isovalue)
374       Обновляет CurrentType операцией |= с (1 << 0)
377     Если (CurrentType == 0 || CurrentType == 15)
379       Переходит к следующей итерации — continue;
382     Если (CurrentType == 5 || CurrentType == 10)
385       Вызывает Candidates.Add(Index, Edge::AllEdges)
387     Иначе
391       Объявляет — const Edge FirstEdge = MarchingSquaresAlgo::GetEdgeId(CurrentType, Edge::Invalid);
392       Объявляет — const Edge SecondEdge = MarchingSquaresAlgo::GetEdgeId(CurrentType, FirstEdge);
393       Вызывает check(FirstEdge != Edge::Invalid && SecondEdge != Edge::Invalid)
395       Вызывает Candidates.Emplace(Index, FirstEdge | SecondEdge)
405 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPCGMarchingSquares::ReconnectTheDots)
407 Объявляет — TArray<FPCGMarchingSquareResult> FinalResult;
408 Цикл с условием — while (!Candidates.IsEmpty())
410   Объявляет — int32 StartingIndex = Candidates.FindArbitraryElement()->Key;
411   Объявляет — Edge StartingEdgeMask = Candidates.FindArbitraryElement()->Value;
412   Вызывает check(!!StartingEdgeMask)
414   Объявляет — TArray<FVector2D> Head;
415   Объявляет — TArray<FVector2D> Tail;
417   Объявляет — const TTuple<Edge, Edge> StartingEdges = MarchingSquaresAlgo::GetStartingEdges(Types[StartingIndex], StartingEdgeMask);
419   Объявляет — const Edge FirstEdgeId = StartingEdges.Get<0>();
420   Объявляет — const Edge SecondEdgeId = StartingEdges.Get<1>();
422   Объявляет — MarchingSquaresAlgo::MarchingArgs Args{ Types, Candidates, Params, Isovalue, ValueQuery, bUseLinearInterpolation };
425   Записывает в Args.CurrentLine значение &Head
426   Вызывает MarchingSquaresAlgo::Marching(Args, StartingIndex, FirstEdgeId)
429   Объявляет — const bool bIsClosed = !Candidates.Contains(StartingIndex) || !EnumHasAnyFlags(Candidates[StartingIndex], FirstEdgeId);
430   Если (bIsClosed)
433     Вызывает FinalResult.Add_GetRef({ std::move(Head), true }).LinkedGridCoordinates.Pop()
435   Иначе
438     Записывает в Args.CurrentLine значение &Tail
439     Вызывает MarchingSquaresAlgo::Marching(Args, StartingIndex, SecondEdgeId)
442     Вызывает Algo::Reverse(Tail)
444     Вызывает Tail.Append(std::move(Head))
445     Вызывает FinalResult.Add({ std::move(Tail), false })
449 Возвращает FinalResult
```

<a id="sym-571903"></a>

## PCGOctreeQueries::GetPointIndexInSphereUnderCondition

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 11 · function

```
const int32 PCGOctreeQueries::GetPointIndexInSphereUnderCondition(const UPCGBasePointData * InPointData,const FVector & InCenter,const double InSearchDistance,const double InStartingDistance,Func Condition)
```

AST · строки 11–32

```
13 Если (!InPointData)
15   Возвращает INDEX_NONE
18 Объявляет — int32 ChosenPointIndex = INDEX_NONE;
19 Объявляет — const double SearchDistance = FMath::Max(InSearchDistance, 0.0);
21 Объявляет — double ChosenPointDistance = InStartingDistance;
22 Вызывает UPCGOctreeQueries::ForEachPointInsideSphere(InPointData, InCenter, SearchDistance, [&ChosenPointDistance, &ChosenPointIndex, Condition = std::move(Condition)](const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance) { if (Condition(ChosenPointDistance, BasePointData, PointIndex, SquaredDistance)) { ChosenPointDistance = SquaredDistance; ChosenPointIndex = PointIndex; } })
31 Возвращает ChosenPointIndex
```

<a id="sym-571904"></a>

## PCGOctreeQueries::GetPointIndexInSphereUnderCondition::__anon50d775dd0102

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 23 · function

```
PCGOctreeQueries::GetPointIndexInSphereUnderCondition::__anon50d775dd0102(const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance)
```

Лямбда AST · строки 23–29

```
22 Захват лямбды — [&ChosenPointDistance, &ChosenPointIndex, Condition = std::move(Condition)]
24 Если (Condition(ChosenPointDistance, BasePointData, PointIndex, SquaredDistance))
26   Записывает в ChosenPointDistance значение SquaredDistance
27   Записывает в ChosenPointIndex значение PointIndex
```

<a id="sym-571905"></a>

## UPCGOctreeQueries::GetPointsInsideBounds

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 35 · function

```
TArray<FPCGPoint> UPCGOctreeQueries::GetPointsInsideBounds(const UPCGPointData * InPointData,const FBox & InBounds)
```

AST · строки 35–54

```
37 Если (!InPointData)
39   Возвращает {}
42 Объявляет — TArray<FPCGPoint> Result;
43 Объявляет — const TArray<FPCGPoint>& Points = InPointData->GetPoints();
45 Вызывает InPointData->GetPointOctree().FindElementsWithBoundsTest(InBounds, [&Points, &Result](const PCGPointOctree::FPointRef& PointRef) { if (Points.IsValidIndex(PointRef.Index)) { Result.Add(Points[PointRef.Index]); } })
53 Возвращает Result
```

<a id="sym-571906"></a>

## UPCGOctreeQueries::GetPointsInsideBounds::__anon50d775dd0202

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 46 · function

```
UPCGOctreeQueries::GetPointsInsideBounds::__anon50d775dd0202(const PCGPointOctree::FPointRef& PointRef)
```

Лямбда AST · строки 46–51

```
45 Захват лямбды — [&Points, &Result]
47 Если (Points.IsValidIndex(PointRef.Index))
49   Вызывает Result.Add(Points[PointRef.Index])
```

<a id="sym-571907"></a>

## UPCGOctreeQueries::GetPointsInsideSphere

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 56 · function

```
TArray<FPCGPoint> UPCGOctreeQueries::GetPointsInsideSphere(const UPCGPointData * InPointData,const FVector & InCenter,const double InRadius)
```

AST · строки 56–70

```
58 Если (!InPointData)
60   Возвращает {}
63 Объявляет — TArray<FPCGPoint> Result;
64 Вызывает ForEachPointInsideSphere(InPointData, InCenter, InRadius, [&Result](const FPCGPoint& Point, double) { Result.Add(Point); })
69 Возвращает Result
```

<a id="sym-571908"></a>

## UPCGOctreeQueries::GetPointsInsideSphere::__anon50d775dd0302

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 65 · function

```
UPCGOctreeQueries::GetPointsInsideSphere::__anon50d775dd0302(const FPCGPoint& Point, double)
```

Лямбда AST · строки 65–67

```
64 Захват лямбды — [&Result]
66 Вызывает Result.Add(Point)
```

<a id="sym-571909"></a>

## UPCGOctreeQueries::GetClosestPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 72 · function

```
void UPCGOctreeQueries::GetClosestPoint(const UPCGPointData * InPointData,const FVector & InCenter,const bool bInDiscardCenter,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance)
```

AST · строки 72–80

```
74 Записывает в bOutFound значение false
75 Если (const FPCGPoint* ClosestPoint = GetClosestPoint(InPointData, InCenter, bInDiscardCenter, InSearchDistance))
77   Записывает в bOutFound значение true
78   Записывает в OutPoint значение *ClosestPoint
```

<a id="sym-571910"></a>

## UPCGOctreeQueries::GetClosestPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 82 · function

```
const FPCGPoint * UPCGOctreeQueries::GetClosestPoint(const UPCGPointData * InPointData,const FVector & InCenter,const bool bInDiscardCenter,const double InSearchDistance)
```

AST · строки 82–86

```
84 Объявляет — const int32 PointIndex = GetClosestPointIndex(InPointData, InCenter, bInDiscardCenter, InSearchDistance);
85 Возвращает PointIndex != INDEX_NONE ? &InPointData->GetPoints()[PointIndex] : nullptr
```

<a id="sym-571911"></a>

## UPCGOctreeQueries::GetClosestPointIndex

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 88 · function

```
int32 UPCGOctreeQueries::GetClosestPointIndex(const UPCGBasePointData * InPointData,const FVector & InCenter,const bool bInDiscardCenter,const double InSearchDistance)
```

AST · строки 88–95

```
90 Возвращает PCGOctreeQueries::GetPointIndexInSphereUnderCondition(InPointData, InCenter, InSearchDistance, std::numeric_limits<double>::max(), [bInDiscardCenter](double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance) { return SquaredDistance <= ChosenPointDistance && (!bInDiscardCenter || SquaredDistance > UE_DOUBLE_SMALL_NUMBER); })
```

<a id="sym-571912"></a>

## UPCGOctreeQueries::GetClosestPointIndex::__anon50d775dd0402

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 92 · function

```
UPCGOctreeQueries::GetClosestPointIndex::__anon50d775dd0402(double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [bInDiscardCenter]
93 Возвращает SquaredDistance <= ChosenPointDistance && (!bInDiscardCenter || SquaredDistance > UE_DOUBLE_SMALL_NUMBER)
```

<a id="sym-571913"></a>

## UPCGOctreeQueries::GetClosestPointFromOtherPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 97 · function

```
void UPCGOctreeQueries::GetClosestPointFromOtherPoint(const UPCGPointData * InPointData,const int32 InPointIndex,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance)
```

AST · строки 97–115

```
99 Записывает в bOutFound значение false
100 Если (!InPointData)
102   Завершает вызов без значения
105 Если (!InPointData->GetPoints().IsValidIndex(InPointIndex))
107   Завершает вызов без значения
110 Если (const FPCGPoint* ClosestPoint = GetClosestPointFromOtherPoint(InPointData, InPointData->GetPoints()[InPointIndex], InSearchDistance))
112   Записывает в bOutFound значение true
113   Записывает в OutPoint значение *ClosestPoint
```

<a id="sym-571914"></a>

## UPCGOctreeQueries::GetClosestPointFromOtherPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 117 · function

```
const FPCGPoint * UPCGOctreeQueries::GetClosestPointFromOtherPoint(const UPCGPointData * InPointData,const FPCGPoint & InPoint,const double InSearchDistance)
```

AST · строки 117–126

```
119 Объявляет — const int32 PointIndex = PCGOctreeQueries::GetPointIndexInSphereUnderCondition(InPointData, InPoint.Transform.GetLocation(), InSearchDistance, std::numeric_limits<double>::max(), [&InPoint](double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance) { const UPCGPointData* PointData = CastChecked<UPCGPointData>(BasePointData); return SquaredDistance <= ChosenPointDistance && &InPoint != &PointData->GetPoints()[PointIndex]; });
125 Возвращает PointIndex != INDEX_NONE ? &InPointData->GetPoints()[PointIndex] : nullptr
```

<a id="sym-571915"></a>

## UPCGOctreeQueries::GetClosestPointFromOtherPoint::__anon50d775dd0502

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 121 · function

```
UPCGOctreeQueries::GetClosestPointFromOtherPoint::__anon50d775dd0502(double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [&InPoint]
122 Объявляет — const UPCGPointData* PointData = CastChecked<UPCGPointData>(BasePointData);
123 Возвращает SquaredDistance <= ChosenPointDistance && &InPoint != &PointData->GetPoints()[PointIndex]
```

<a id="sym-571916"></a>

## UPCGOctreeQueries::GetClosestPointIndexFromOtherPointIndex

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 128 · function

```
int32 UPCGOctreeQueries::GetClosestPointIndexFromOtherPointIndex(const UPCGBasePointData * InPointData,int32 OtherPointIndex,const double InSearchDistance)
```

AST · строки 128–142

```
130 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = InPointData->GetConstTransformValueRange();
131 Если (!TransformRange.IsValidIndex(OtherPointIndex))
133   Возвращает INDEX_NONE
136 Объявляет — const int32 PointIndex = PCGOctreeQueries::GetPointIndexInSphereUnderCondition(InPointData, TransformRange[OtherPointIndex].GetLocation(), InSearchDistance, std::numeric_limits<double>::max(), [OtherPointIndex](double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance) { return SquaredDistance <= ChosenPointDistance && PointIndex != OtherPointIndex; });
141 Возвращает PointIndex
```

<a id="sym-571917"></a>

## UPCGOctreeQueries::GetClosestPointIndexFromOtherPointIndex::__anon50d775dd0602

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 138 · function

```
UPCGOctreeQueries::GetClosestPointIndexFromOtherPointIndex::__anon50d775dd0602(double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [OtherPointIndex]
139 Возвращает SquaredDistance <= ChosenPointDistance && PointIndex != OtherPointIndex
```

<a id="sym-571918"></a>

## UPCGOctreeQueries::GetFarthestPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 144 · function

```
void UPCGOctreeQueries::GetFarthestPoint(const UPCGPointData * InPointData,const FVector & InCenter,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance)
```

AST · строки 144–152

```
146 Записывает в bOutFound значение false
147 Если (const FPCGPoint* FarthestPoint = GetFarthestPoint(InPointData, InCenter, InSearchDistance))
149   Записывает в bOutFound значение true
150   Записывает в OutPoint значение *FarthestPoint
```

<a id="sym-571919"></a>

## UPCGOctreeQueries::GetFarthestPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 154 · function

```
const FPCGPoint * UPCGOctreeQueries::GetFarthestPoint(const UPCGPointData * InPointData,const FVector & InCenter,const double InSearchDistance)
```

AST · строки 154–158

```
156 Объявляет — const int32 PointIndex = GetFarthestPointIndex(InPointData, InCenter, InSearchDistance);
157 Возвращает PointIndex != INDEX_NONE ? &InPointData->GetPoints()[PointIndex] : nullptr
```

<a id="sym-571920"></a>

## UPCGOctreeQueries::GetFarthestPointIndex

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 160 · function

```
int32 UPCGOctreeQueries::GetFarthestPointIndex(const UPCGBasePointData * InPointData,const FVector & InCenter,const double InSearchDistance)
```

AST · строки 160–167

```
162 Возвращает PCGOctreeQueries::GetPointIndexInSphereUnderCondition(InPointData, InCenter, InSearchDistance, std::numeric_limits<double>::min(), [](double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance) { return SquaredDistance >= ChosenPointDistance; })
```

<a id="sym-571921"></a>

## UPCGOctreeQueries::GetFarthestPointIndex::__anon50d775dd0702

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 164 · function

```
UPCGOctreeQueries::GetFarthestPointIndex::__anon50d775dd0702(double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance)
```

Лямбда AST · строки 164–166

```
163 Захват лямбды — []
165 Возвращает SquaredDistance >= ChosenPointDistance
```

<a id="sym-571922"></a>

## UPCGOctreeQueries::GetFarthestPointFromOtherPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 169 · function

```
void UPCGOctreeQueries::GetFarthestPointFromOtherPoint(const UPCGPointData * InPointData,const int32 InPointIndex,bool & bOutFound,FPCGPoint & OutPoint,const double InSearchDistance)
```

AST · строки 169–187

```
171 Записывает в bOutFound значение false
172 Если (!InPointData)
174   Завершает вызов без значения
177 Если (!InPointData->GetPoints().IsValidIndex(InPointIndex))
179   Завершает вызов без значения
182 Если (const FPCGPoint* ClosestPoint = GetFarthestPointFromOtherPoint(InPointData, InPointData->GetPoints()[InPointIndex], InSearchDistance))
184   Записывает в bOutFound значение true
185   Записывает в OutPoint значение *ClosestPoint
```

<a id="sym-571923"></a>

## UPCGOctreeQueries::GetFarthestPointFromOtherPoint

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 189 · function

```
const FPCGPoint * UPCGOctreeQueries::GetFarthestPointFromOtherPoint(const UPCGPointData * InPointData,const FPCGPoint & InPoint,const double InSearchDistance)
```

AST · строки 189–198

```
191 Объявляет — const int32 PointIndex = PCGOctreeQueries::GetPointIndexInSphereUnderCondition(InPointData, InPoint.Transform.GetLocation(), InSearchDistance, std::numeric_limits<double>::min(), [&InPoint](double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance) { const UPCGPointData* PointData = CastChecked<UPCGPointData>(BasePointData); return SquaredDistance >= ChosenPointDistance && &InPoint != &PointData->GetPoints()[PointIndex]; });
197 Возвращает PointIndex != INDEX_NONE ? &InPointData->GetPoints()[PointIndex] : nullptr
```

<a id="sym-571924"></a>

## UPCGOctreeQueries::GetFarthestPointFromOtherPoint::__anon50d775dd0802

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 193 · function

```
UPCGOctreeQueries::GetFarthestPointFromOtherPoint::__anon50d775dd0802(double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance)
```

Лямбда AST · строки 193–196

```
192 Захват лямбды — [&InPoint]
194 Объявляет — const UPCGPointData* PointData = CastChecked<UPCGPointData>(BasePointData);
195 Возвращает SquaredDistance >= ChosenPointDistance && &InPoint != &PointData->GetPoints()[PointIndex]
```

<a id="sym-571925"></a>

## UPCGOctreeQueries::GetFarthestPointIndexFromOtherPointIndex

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 200 · function

```
int32 UPCGOctreeQueries::GetFarthestPointIndexFromOtherPointIndex(const UPCGBasePointData * InPointData,int32 OtherPointIndex,const double InSearchDistance)
```

AST · строки 200–214

```
202 Объявляет — const TConstPCGValueRange<FTransform> TransformRange = InPointData->GetConstTransformValueRange();
203 Если (!TransformRange.IsValidIndex(OtherPointIndex))
205   Возвращает INDEX_NONE
208 Объявляет — const int32 PointIndex = PCGOctreeQueries::GetPointIndexInSphereUnderCondition(InPointData, TransformRange[OtherPointIndex].GetLocation(), InSearchDistance, std::numeric_limits<double>::min(), [OtherPointIndex](double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance) { return SquaredDistance >= ChosenPointDistance && PointIndex != OtherPointIndex; });
213 Возвращает PointIndex
```

<a id="sym-571926"></a>

## UPCGOctreeQueries::GetFarthestPointIndexFromOtherPointIndex::__anon50d775dd0902

Plugins/PCG/Source/PCG/Private/SpatialAlgo/PCGOctreeQueries.cpp, строка 210 · function

```
UPCGOctreeQueries::GetFarthestPointIndexFromOtherPointIndex::__anon50d775dd0902(double ChosenPointDistance, const UPCGBasePointData* BasePointData, int32 PointIndex, double SquaredDistance)
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [OtherPointIndex]
211 Возвращает SquaredDistance >= ChosenPointDistance && PointIndex != OtherPointIndex
```

<a id="sym-571927"></a>

## IPCGBaseSubsystem::InitializeBaseSubsystem

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 29 · function

```
void IPCGBaseSubsystem::InitializeBaseSubsystem()
```

AST · строки 29–37

```
31 Вызывает check(!GraphExecutor)
32 Записывает в GraphExecutor значение MakeShared<FPCGGraphExecutor>(GetSubsystemWorld())
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает FPCGModule::GetPCGModuleChecked().OnGraphChanged().AddRaw(this, &IPCGBaseSubsystem::NotifyGraphChanged)
```

<a id="sym-571928"></a>

## IPCGBaseSubsystem::DeinitializeBaseSubsystem

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 39 · function

```
void IPCGBaseSubsystem::DeinitializeBaseSubsystem()
```

AST · строки 39–46

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Вызывает FPCGModule::GetPCGModuleChecked().OnGraphChanged().RemoveAll(this)
45 Записывает в GraphExecutor значение nullptr
```

<a id="sym-571929"></a>

## IPCGBaseSubsystem::OnScheduleGraph

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 49 · function

```
void IPCGBaseSubsystem::OnScheduleGraph(const FPCGStackContext & StackContext)
```

AST · строки 49–52

```
50 Пустое тело функции.
```

<a id="sym-571930"></a>

## IPCGBaseSubsystem::GetCacheInternal

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 55 · function

```
FPCGPerExecutionCache * IPCGBaseSubsystem::GetCacheInternal() const
```

AST · строки 55–58

```
57 Возвращает GraphExecutor ? &GraphExecutor->PerExecutionCache : nullptr
```

<a id="sym-571931"></a>

## IPCGBaseSubsystem::ScheduleGraph

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 60 · function

```
FPCGTaskId IPCGBaseSubsystem::ScheduleGraph(const FPCGScheduleGraphParams & InParams)
```

AST · строки 60–70

```
62 Если (InParams.ExecutionSource)
64   Возвращает GraphExecutor->ScheduleGraph(InParams)
66 Иначе
68   Возвращает InvalidPCGTaskId
```

<a id="sym-571932"></a>

## IPCGBaseSubsystem::ScheduleGeneric

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 72 · function

```
FPCGTaskId IPCGBaseSubsystem::ScheduleGeneric(const FPCGScheduleGenericParams & InParams)
```

AST · строки 72–76

```
74 Вызывает check(GraphExecutor)
75 Возвращает GraphExecutor->ScheduleGeneric(InParams)
```

<a id="sym-571933"></a>

## IPCGBaseSubsystem::CancelGeneration

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 78 · function

```
void IPCGBaseSubsystem::CancelGeneration(IPCGGraphExecutionSource * Source)
```

Передаёт управление CancelGeneration с аргументами Source, /*bCleanupUnusedResources=*/true. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает CancelGeneration(Source, /*bCleanupUnusedResources=*/true)
```

<a id="sym-571934"></a>

## IPCGBaseSubsystem::GetTickEndTime

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 83 · function

```
double IPCGBaseSubsystem::GetTickEndTime() const
```

AST · строки 83–92

```
85 Если (GraphExecutor)
87   Возвращает FPlatformTime::Seconds() + GraphExecutor->GetTickBudgetInSeconds()
91 Возвращает FPlatformTime::Seconds()
```

<a id="sym-571935"></a>

## IPCGBaseSubsystem::Tick

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 94 · function

```
double IPCGBaseSubsystem::Tick()
```

AST · строки 94–105

```
96 Объявляет — double EndTime = GetTickEndTime();
99 Если (GraphExecutor)
101   Вызывает GraphExecutor->Execute(EndTime)
104 Возвращает EndTime
```

<a id="sym-571936"></a>

## IPCGBaseSubsystem::CancelGeneration

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 107 · function

```
void IPCGBaseSubsystem::CancelGeneration(IPCGGraphExecutionSource * Source,bool bCleanupUnusedResources)
```

AST · строки 107–125

```
109 Вызывает check(GraphExecutor && IsInGameThread())
110 Если (!Source || !Source->GetExecutionState().IsGenerating())
112   Завершает вызов без значения
115 Вызывает CancelGenerationInternal(Source, bCleanupUnusedResources)
117 Объявляет — TArray<IPCGGraphExecutionSource*> CancelledExecutionSources = GraphExecutor->Cancel(Source);
118 Перебор — for (IPCGGraphExecutionSource* CancelledExecutionSource : CancelledExecutionSources)
120   Если (CancelledExecutionSource)
122     Вызывает CancelledExecutionSource->GetExecutionState().OnGraphExecutionAborted(/*bQuiet=*/true, bCleanupUnusedResources)
```

<a id="sym-571937"></a>

## IPCGBaseSubsystem::CancelGeneration

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 127 · function

```
void IPCGBaseSubsystem::CancelGeneration(UPCGGraph * Graph)
```

AST · строки 127–144

```
129 Вызывает check(GraphExecutor)
131 Если (!Graph)
133   Завершает вызов без значения
136 Объявляет — TArray<IPCGGraphExecutionSource*> CancelledExecutionSources = GraphExecutor->Cancel(Graph);
137 Перебор — for (IPCGGraphExecutionSource* CancelledExecutionSource : CancelledExecutionSources)
139   Если (ensure(CancelledExecutionSource))
141     Вызывает CancelledExecutionSource->GetExecutionState().OnGraphExecutionAborted(/*bQuiet=*/true)
```

<a id="sym-571938"></a>

## IPCGBaseSubsystem::CancelAllGeneration

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 146 · function

```
void IPCGBaseSubsystem::CancelAllGeneration()
```

AST · строки 146–158

```
148 Вызывает check(GraphExecutor)
150 Объявляет — TArray<IPCGGraphExecutionSource*> CancelledExecutionSources = GraphExecutor->CancelAll();
151 Перебор — for (IPCGGraphExecutionSource* CancelledExecutionSource : CancelledExecutionSources)
153   Если (ensure(CancelledExecutionSource))
155     Вызывает CancelledExecutionSource->GetExecutionState().OnGraphExecutionAborted(/*bQuiet=*/true)
```

<a id="sym-571939"></a>

## IPCGBaseSubsystem::IsGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 160 · function

```
bool IPCGBaseSubsystem::IsGraphCurrentlyExecuting(UPCGGraph * Graph)
```

AST · строки 160–170

```
162 Вызывает check(GraphExecutor)
164 Если (!Graph)
166   Возвращает false
169 Возвращает GraphExecutor->IsGraphCurrentlyExecuting(Graph)
```

<a id="sym-571940"></a>

## IPCGBaseSubsystem::IsAnyGraphCurrentlyExecuting

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 172 · function

```
bool IPCGBaseSubsystem::IsAnyGraphCurrentlyExecuting() const
```

AST · строки 172–175

```
174 Возвращает GraphExecutor && GraphExecutor->IsAnyGraphCurrentlyExecuting()
```

<a id="sym-571941"></a>

## IPCGBaseSubsystem::IsGraphCacheDebuggingEnabled

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 177 · function

```
bool IPCGBaseSubsystem::IsGraphCacheDebuggingEnabled() const
```

AST · строки 177–180

```
179 Возвращает GraphExecutor && GraphExecutor->IsGraphCacheDebuggingEnabled()
```

<a id="sym-571942"></a>

## IPCGBaseSubsystem::GetGraphCompiler

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 182 · function

```
FPCGGraphCompiler * IPCGBaseSubsystem::GetGraphCompiler()
```

AST · строки 182–185

```
184 Возвращает GraphExecutor ? GraphExecutor->GetCompiler() : nullptr
```

<a id="sym-571943"></a>

## IPCGBaseSubsystem::GetComputeGraph

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 188 · function

```
UPCGComputeGraph * IPCGBaseSubsystem::GetComputeGraph(const UPCGGraph * InGraph,uint32 GridSize,uint32 ComputeGraphIndex)
```

AST · строки 188–196

```
190 Если (FPCGGraphCompiler* GraphCompiler = GetGraphCompiler())
192   Возвращает GraphCompiler->GetComputeGraph(InGraph, GridSize, ComputeGraphIndex)
195 Возвращает nullptr
```

<a id="sym-571944"></a>

## IPCGBaseSubsystem::GetOutputData

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 198 · function

```
bool IPCGBaseSubsystem::GetOutputData(FPCGTaskId TaskId,FPCGDataCollection & OutData)
```

AST · строки 198–202

```
200 Вызывает check(GraphExecutor)
201 Возвращает GraphExecutor->GetOutputData(TaskId, OutData)
```

<a id="sym-571945"></a>

## IPCGBaseSubsystem::ClearOutputData

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 204 · function

```
void IPCGBaseSubsystem::ClearOutputData(FPCGTaskId TaskId)
```

AST · строки 204–208

```
206 Вызывает check(GraphExecutor)
207 Вызывает GraphExecutor->ClearOutputData(TaskId)
```

<a id="sym-571946"></a>

## IPCGBaseSubsystem::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 211 · function

```
void IPCGBaseSubsystem::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 211–217

```
213 Перебор — for (FGraphExecution& GraphExecution : GraphExecutions)
215   Вызывает Collector.AddReferencedObject(GraphExecution.ExecutionSource)
```

<a id="sym-571947"></a>

## IPCGBaseSubsystem::NotifyGraphChanged

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 219 · function

```
void IPCGBaseSubsystem::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

AST · строки 219–225

```
221 Если (GraphExecutor)
223   Вызывает GraphExecutor->NotifyGraphChanged(InGraph, ChangeType)
```

<a id="sym-571948"></a>

## IPCGBaseSubsystem::CleanFromCache

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 227 · function

```
void IPCGBaseSubsystem::CleanFromCache(const IPCGElement * InElement,const UPCGSettings * InSettings)
```

AST · строки 227–233

```
229 Если (GraphExecutor)
231   Вызывает GraphExecutor->GetCache().CleanFromCache(InElement, InSettings)
```

<a id="sym-571949"></a>

## IPCGBaseSubsystem::GetStackContext

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 235 · function

```
bool IPCGBaseSubsystem::GetStackContext(UPCGGraph * InGraph,uint32 InGridSize,bool bIsPartitioned,FPCGStackContext & OutStackContext)
```

AST · строки 235–272

```
237 Если (!InGraph)
239   Возвращает false
243 Если (bIsPartitioned)
246   Если (InGraph->IsHierarchicalGenerationEnabled())
248     Объявляет — PCGHiGenGrid::FSizeArray GridSizes;
249     Объявляет — bool bHasUnbounded = false;
250     Вызывает InGraph->GetGridSizes(GridSizes, bHasUnbounded)
252     Если (!bHasUnbounded)
254       Возвращает false
257   Иначе
259     Возвращает false
263 Если (FPCGGraphCompiler* GraphCompiler = GetGraphCompiler())
265   Вызывает GraphCompiler->GetCompiledTasks(InGraph, InGridSize, OutStackContext, /*bIsTopGraph=*/false)
266   Возвращает true
268 Иначе
270   Возвращает false
```

<a id="sym-571950"></a>

## IPCGBaseSubsystem::GetStackContext

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 274 · function

```
bool IPCGBaseSubsystem::GetStackContext(const IPCGGraphExecutionSource * InSource,FPCGStackContext & OutStackContext)
```

AST · строки 274–279

```
276 Объявляет — const uint32 GridSize = InSource && InSource->GetExecutionState().IsLocalSource() ? InSource->GetExecutionState().GetGenerationGridSize() : PCGHiGenGrid::UnboundedGridSize();
278 Возвращает InSource && GetStackContext(InSource->GetExecutionState().GetGraph(),GridSize, InSource->GetExecutionState().IsPartitioned(), OutStackContext)
```

<a id="sym-571951"></a>

## IPCGBaseSubsystem::GetGraphCacheEntryCount

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 281 · function

```
uint32 IPCGBaseSubsystem::GetGraphCacheEntryCount(IPCGElement * InElement) const
```

AST · строки 281–284

```
283 Возвращает GraphExecutor ? GraphExecutor->GetGraphCacheEntryCount(InElement) : 0
```

<a id="sym-571952"></a>

## IPCGBaseSubsystem::OnPCGSourceGenerationDone

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 288 · function

```
void IPCGBaseSubsystem::OnPCGSourceGenerationDone(IPCGGraphExecutionSource * InExecutionSource,EPCGGenerationStatus InStatus)
```

AST · строки 288–329

```
290 Если (PCGProfilingLog::IsEnabled())
292   Вызывает PCGProfilingLog::LogProfilingData(InExecutionSource, InStatus)
295 Ветка препроцессора — #if WITH_EDITOR
296   Вызывает check(IsInGameThread())
297   Вызывает OnPCGSourceGenerationDoneDelegate.Broadcast(this, InExecutionSource, InStatus)
299   Объявляет — UPCGDefaultExecutionSource* ExecutionSource = Cast<UPCGDefaultExecutionSource>(InExecutionSource);
300   Если (!ExecutionSource)
302     Завершает вызов без значения
305   Объявляет — const int32 Index = GraphExecutions.IndexOfByPredicate([ExecutionSource](const FGraphExecution& GraphExecution) { return ExecutionSource == GraphExecution.ExecutionSource.Get(); });
307   Если (Index != INDEX_NONE)
309     Объявляет — FGraphExecution& GraphExecution = GraphExecutions[Index];
310     Вызывает GraphExecution.GenerationCallback.Broadcast(this, ExecutionSource, InStatus)
311     Вызывает GraphExecutions.RemoveAtSwap(Index)
313     Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
315       Вызывает PCGEditorModule->ClearExecutionMetadata(ExecutionSource)
319     Объявляет — FPCGManagedResourceContainerHelper ManagedResourceContainerHelper(ExecutionSource);
320     Если (ManagedResourceContainerHelper.IsValid())
322       Вызывает ManagedResourceContainerHelper.ForgetAll()
326     Вызывает ExecutionSource->MarkAsGarbage()
```

<a id="sym-571953"></a>

## IPCGBaseSubsystem::OnPCGSourceGenerationDone::__anon798126e10102

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 305 · function

```
IPCGBaseSubsystem::OnPCGSourceGenerationDone::__anon798126e10102(const FGraphExecution& GraphExecution)
```

Лямбда AST · строки 305–305

```
305 Захват лямбды — [ExecutionSource]
305 Возвращает ExecutionSource == GraphExecution.ExecutionSource.Get()
```

<a id="sym-571954"></a>

## IPCGBaseSubsystem::SetDisableClearResults

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 333 · function

```
void IPCGBaseSubsystem::SetDisableClearResults(bool bInDisableClearResults)
```

AST · строки 333–339

```
335 Если (GraphExecutor)
337   Вызывает GraphExecutor->SetDisableClearResults(bInDisableClearResults)
```

<a id="sym-571955"></a>

## IPCGBaseSubsystem::GetCache

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 343 · function

```
IPCGGraphCache * IPCGBaseSubsystem::GetCache()
```

AST · строки 343–346

```
345 Возвращает GraphExecutor ? &(GraphExecutor->GetCache()) : nullptr
```

<a id="sym-571956"></a>

## IPCGBaseSubsystem::FlushCache

Plugins/PCG/Source/PCG/Private/Subsystems/IPCGBaseSubsystem.cpp, строка 348 · function

```
void IPCGBaseSubsystem::FlushCache()
```

AST · строки 348–372

```
350 Если (GraphExecutor && GraphExecutor->GetCompiler())
352   Вызывает GraphExecutor->GetCache().ClearCache()
353   Вызывает GraphExecutor->GetCompiler()->ClearCache()
356 Ветка препроцессора — #if WITH_EDITOR
361   Объявляет — const UWorld* World = GetSubsystemWorld();
362   Объявляет — const bool bIsRunningConstructionScript = GIsReconstructingBlueprintInstances || (World && World->bIsRunningConstructionScript);
363   Если (GEngine && bIsRunningConstructionScript)
365     Вызывает GEngine->ForceGarbageCollection(/*bPerformFullPurge=*/true)
367   Иначе
367     Если (!bIsRunningConstructionScript && (!World || !World->IsGameWorld()))
369       Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS, /*bPerformFullPurge=*/true)
```

<a id="sym-571957"></a>

## UPCGEngineSubsystem::Get

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 15 · function

```
UPCGEngineSubsystem * UPCGEngineSubsystem::Get()
```

AST · строки 15–18

```
17 Возвращает GEngine ? GEngine->GetEngineSubsystem<UPCGEngineSubsystem>() : nullptr
```

<a id="sym-571958"></a>

## UPCGEngineSubsystem::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 22 · function

```
void UPCGEngineSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 22–29

```
24 Вызывает Super::AddReferencedObjects(InThis, Collector)
26 Объявляет — UPCGEngineSubsystem* This = Cast<UPCGEngineSubsystem>(InThis);
27 Вызывает check(This)
28 Вызывает This->IPCGBaseSubsystem::AddReferencedObjects(Collector)
```

<a id="sym-571959"></a>

## UPCGEngineSubsystem::Initialize

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 31 · function

```
void UPCGEngineSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 31–42

```
33 Вызывает Super::Initialize(Collection)
34 Вызывает IPCGBaseSubsystem::InitializeBaseSubsystem()
38 Если (GraphExecutor)
40   Записывает в GraphExecutor->bIsStandaloneGraphExecutor значение true
```

<a id="sym-571960"></a>

## UPCGEngineSubsystem::Deinitialize

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 44 · function

```
void UPCGEngineSubsystem::Deinitialize()
```

AST · строки 44–48

```
46 Вызывает IPCGBaseSubsystem::DeinitializeBaseSubsystem()
47 Вызывает Super::Deinitialize()
```

<a id="sym-571961"></a>

## UPCGEngineSubsystem::NotifyGraphChanged

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 50 · function

```
void UPCGEngineSubsystem::NotifyGraphChanged(UPCGGraph * InGraph,EPCGChangeType ChangeType)
```

AST · строки 50–58

```
52 Если (IPCGEditorModule* PCGEditorModule = IPCGEditorModule::Get())
54   Вызывает PCGEditorModule->NotifyGraphChanged(InGraph, ChangeType)
57 Вызывает IPCGBaseSubsystem::NotifyGraphChanged(InGraph, ChangeType)
```

<a id="sym-571962"></a>

## UPCGEngineSubsystem::GenerateGraph

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 60 · function

```
void UPCGEngineSubsystem::GenerateGraph(const FPCGGenerateGraphParams & InParams)
```

AST · строки 60–77

```
62 Если (!InParams.Graph)
64   Вызывает UE_LOGF(LogPCG, Error, "GenerateGraph called without valid graph")
65   Вызывает InParams.GenerationCallback.ExecuteIfBound(nullptr, EPCGGenerationStatus::Aborted)
66   Завершает вызов без значения
69 Если (!InParams.Graph->IsStandaloneGraph())
71   Вызывает UE_LOGF(LogPCG, Error, "GenerateGraph called with non standalone graph")
72   Вызывает InParams.GenerationCallback.ExecuteIfBound(nullptr, EPCGGenerationStatus::Aborted)
73   Завершает вызов без значения
76 Вызывает IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>({ InParams.Graph, InParams.Seed, /*bFireAndForget=*/true, InParams.GenerationCallback })
```

<a id="sym-571963"></a>

## UPCGEngineSubsystem::CreateExecutionSource

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 80 · function

```
UPCGDefaultExecutionSource * UPCGEngineSubsystem::CreateExecutionSource(const FPCGDefaultExecutionSourceParams & InParams)
```

AST · строки 80–83

```
82 Возвращает IPCGBaseSubsystem::CreateExecutionSource<UPCGDefaultExecutionSource>(InParams)
```

<a id="sym-571964"></a>

## UPCGEngineSubsystem::Tick

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 87 · function

```
void UPCGEngineSubsystem::Tick(float DeltaTime)
```

Передаёт управление IPCGBaseSubsystem::Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает IPCGBaseSubsystem::Tick()
```

<a id="sym-571965"></a>

## UPCGEngineSubsystem::GetTickableTickType

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 92 · function

```
ETickableTickType UPCGEngineSubsystem::GetTickableTickType() const
```

AST · строки 92–99

```
94 Ветка препроцессора — #if WITH_EDITOR
95   Возвращает IsTemplate() ? ETickableTickType::Never : ETickableTickType::Always
96   Ветка препроцессора — #else
97     Возвращает ETickableTickType::Never
```

<a id="sym-571966"></a>

## UPCGEngineSubsystem::GetStatId

Plugins/PCG/Source/PCG/Private/Subsystems/PCGEngineSubsystem.cpp, строка 101 · function

```
TStatId UPCGEngineSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FPCGEngineSubsystemTickFunction, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FPCGEngineSubsystemTickFunction, STATGROUP_Tickables)
```

<a id="sym-571967"></a>

## PCGSubsystemConsole::__anon90b9407d0102

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 53 · function

```
PCGSubsystemConsole::__anon90b9407d0102()
```

Лямбда AST · строки 53–58

```
52 Захват лямбды — []
54 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
56   Вызывает PCGSubsystem->FlushCache()
```

<a id="sym-571968"></a>

## PCGSubsystemConsole::__anon90b9407d0202

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 69 · function

```
PCGSubsystemConsole::__anon90b9407d0202(IConsoleVariable* CVar)
```

Лямбда AST · строки 69–74

```
68 Захват лямбды — []
70 Если (UPCGSubsystem* Subsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
72   Вызывает Subsystem->OnPCGQualityLevelChanged()
```

<a id="sym-571969"></a>

## PCGSubsystemConsole::__anon90b9407d0302

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 81 · function

```
PCGSubsystemConsole::__anon90b9407d0302()
```

Лямбда AST · строки 81–86

```
80 Захват лямбды — []
82 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
84   Вызывает PCGSubsystem->RefreshAllRuntimeGenExecutionSources(EPCGChangeType::GenerationGrid)
```

<a id="sym-571970"></a>

## PCGSubsystemConsole::__anon90b9407d0402

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 93 · function

```
PCGSubsystemConsole::__anon90b9407d0402()
```

Лямбда AST · строки 93–98

```
92 Захват лямбды — []
94 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
96   Вызывает PCGSubsystem->BuildLandscapeCache()
```

<a id="sym-571971"></a>

## PCGSubsystemConsole::__anon90b9407d0502

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 104 · function

```
PCGSubsystemConsole::__anon90b9407d0502()
```

Лямбда AST · строки 104–109

```
103 Захват лямбды — []
105 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
107   Вызывает PCGSubsystem->ClearLandscapeCache()
```

<a id="sym-571972"></a>

## PCGSubsystemConsole::__anon90b9407d0602

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 120 · function

```
PCGSubsystemConsole::__anon90b9407d0602()
```

Лямбда AST · строки 120–125

```
119 Захват лямбды — []
121 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
123   Вызывает PCGSubsystem->DestroyCurrentPCGWorldActor()
```

<a id="sym-571973"></a>

## PCGSubsystemConsole::__anon90b9407d0702

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 131 · function

```
PCGSubsystemConsole::__anon90b9407d0702()
```

Лямбда AST · строки 131–136

```
130 Захват лямбды — []
132 Если (UPCGSubsystem* PCGSubsystem = UPCGSubsystem::GetSubsystemForCurrentWorld())
134   Вызывает PCGSubsystem->DestroyAllPCGWorldActors()
```

<a id="sym-571974"></a>

## FPCGPartitionActorLoaderAdapter::FPCGPartitionActorLoaderAdapter

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 146 · function

```
FPCGPartitionActorLoaderAdapter::FPCGPartitionActorLoaderAdapter(UWorld * InWorld,const FBox & InBoundingBox,const FString & InLabel)
```

AST · строки 146–148

```
147 Инициализирует — : FLoaderAdapterShape(InWorld, InBoundingBox, InLabel)
148 Пустое тело функции.
```

<a id="sym-571975"></a>

## FPCGPartitionActorLoaderAdapter::PassActorDescFilter

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 150 · function

```
bool FPCGPartitionActorLoaderAdapter::PassActorDescFilter(const FWorldPartitionHandle & Actor) const
```

AST · строки 150–153

```
152 Возвращает FLoaderAdapterShape::PassActorDescFilter(Actor) && Actor->GetActorNativeClass() && Actor->GetActorNativeClass()->IsChildOf<APCGPartitionActor>()
```

<a id="sym-571976"></a>

## UPCGSubsystem::UPCGSubsystem

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 157 · function

```
UPCGSubsystem::UPCGSubsystem()
```

AST · строки 157–162

```
158 Инициализирует — : UTickableWorldSubsystem() , IPCGBaseSubsystem() , TrackingManager(new FPCGTrackingManager(this))
161 Пустое тело функции.
```

<a id="sym-571977"></a>

## UPCGSubsystem::AddReferencedObjects

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 164 · function

```
void UPCGSubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 164–177

```
166 Вызывает Super::AddReferencedObjects(InThis, Collector)
168 Объявляет — UPCGSubsystem* PCGSubsystem = CastChecked<UPCGSubsystem>(InThis);
169 Ветка препроцессора — #if WITH_EDITOR
170   Вызывает PCGSubsystem->IPCGBaseSubsystem::AddReferencedObjects(Collector)
173 Если (FPCGRuntimeGenScheduler* RuntimeGenScheduler = PCGSubsystem->GetRuntimeGenScheduler())
175   Вызывает RuntimeGenScheduler->AddReferencedObjects(Collector)
```

<a id="sym-571978"></a>

## UPCGSubsystem::GetSubsystemForCurrentWorld

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 179 · function

```
UPCGSubsystem * UPCGSubsystem::GetSubsystemForCurrentWorld()
```

AST с фрагментами · строки 179–203

```
181 Объявляет — UWorld* World = nullptr;
183 Ветка препроцессора — #if WITH_EDITOR
184   Если (GEditor)
186     Если (GEditor->PlayWorld)
188       Записывает в World значение GEditor->PlayWorld
190     Иначе
192       Записывает в World значение GEditor->GetEditorWorldContext().World()
195   Фрагмент с неоднозначным синтаксисом — else
197 Если (GEngine)
199   Записывает в World значение GEngine->GetCurrentPlayWorld()
202 Возвращает UPCGSubsystem::GetInstance(World)
```

<a id="sym-571979"></a>

## UPCGSubsystem::Deinitialize

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 205 · function

```
void UPCGSubsystem::Deinitialize()
```

AST · строки 205–246

```
209 Вызывает IPCGBaseSubsystem::DeinitializeBaseSubsystem()
211 Операция — delete RuntimeGenScheduler
212 Записывает в RuntimeGenScheduler значение nullptr
214 Записывает в PCGWorldActor значение nullptr
215 Записывает в bHasTickedOnce значение false
217 Вызывает TrackingManager->Deinitialize()
219 Вызывает Scalability::OnScalabilitySettingsChanged.RemoveAll(this)
220 Вызывает FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextDestroyed().RemoveAll(this)
222 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
224   Вызывает GEngine->GameViewport->Viewport->ViewportResizedEvent.RemoveAll(this)
227 Ветка препроцессора — #if WITH_EDITOR
228   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
230   Если (GEditor)
232     Вызывает GEditor->OnPreviewShaderPlatformChanged().RemoveAll(this)
235   Если (UWorld* World = GetWorld(); World && !World->IsGameWorld())
238     Вызывает OnLevelRemovedFromWorld(World->PersistentLevel, World)
240     Вызывает FWorldDelegates::LevelAddedToWorld.RemoveAll(this)
241     Вызывает FWorldDelegates::LevelRemovedFromWorld.RemoveAll(this)
245 Вызывает Super::Deinitialize()
```

<a id="sym-571980"></a>

## UPCGSubsystem::PostInitialize

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 248 · function

```
void UPCGSubsystem::PostInitialize()
```

AST · строки 248–302

```
250 Вызывает Super::PostInitialize()
252 Вызывает LLM_SCOPE_BYTAG(PCG)
255 Если (!PCGWorldActor)
257   Если (UWorld* World = GetWorld())
259     Вызывает UPCGActorHelpers::ForEachActorInLevel<APCGWorldActor>(World->PersistentLevel, [this](AActor* InActor) { PCGWorldActor = Cast<APCGWorldActor>(InActor); return PCGWorldActor == nullptr; })
267 Вызывает TrackingManager->Initialize()
269 Вызывает IPCGBaseSubsystem::InitializeBaseSubsystem()
272 Вызывает check(!RuntimeGenScheduler)
273 Записывает в RuntimeGenScheduler значение new FPCGRuntimeGenScheduler(GetWorld(), TrackingManager.Get())
275 Ветка препроцессора — #if WITH_EDITOR
276   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UPCGSubsystem::OnObjectsReplaced)
278   Если (GEditor)
280     Вызывает GEditor->OnPreviewShaderPlatformChanged().AddUObject(this, &UPCGSubsystem::OnPreviewPlatformChanged)
283   Если (UWorld* World = GetWorld(); World && !World->IsGameWorld())
286     Вызывает OnLevelAddedToWorld(World->PersistentLevel, World)
289     Вызывает FWorldDelegates::LevelAddedToWorld.AddUObject(this, &UPCGSubsystem::OnLevelAddedToWorld)
290     Вызывает FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &UPCGSubsystem::OnLevelRemovedFromWorld)
294 Вызывает FGlobalComponentReregisterContext::OnGlobalComponentReregisterContextDestroyed().AddUObject(this, &UPCGSubsystem::OnGlobalComponentReregisterContextDestroyed)
296 Вызывает Scalability::OnScalabilitySettingsChanged.AddUObject(this, &UPCGSubsystem::OnScalabilitySettingsChanged)
298 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
300   Вызывает GEngine->GameViewport->Viewport->ViewportResizedEvent.AddUObject(this, &UPCGSubsystem::OnViewportResized)
```

<a id="sym-571981"></a>

## UPCGSubsystem::PostInitialize::__anon90b9407d0802

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 260 · function

```
UPCGSubsystem::PostInitialize::__anon90b9407d0802(AActor* InActor)
```

Лямбда AST · строки 260–263

```
259 Захват лямбды — [this]
261 Записывает в PCGWorldActor значение Cast<APCGWorldActor>(InActor)
262 Возвращает PCGWorldActor == nullptr
```

<a id="sym-571982"></a>

## UPCGSubsystem::GetInstance

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 304 · function

```
UPCGSubsystem * UPCGSubsystem::GetInstance(UWorld * World)
```

AST · строки 304–315

```
306 Если (World)
308   Объявляет — UPCGSubsystem* Subsystem = World->GetSubsystem<UPCGSubsystem>();
309   Возвращает (Subsystem && Subsystem->IsInitialized()) ? Subsystem : nullptr
311 Иначе
313   Возвращает nullptr
```

<a id="sym-571983"></a>

## UPCGSubsystem::RegisterBeginTickAction

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 317 · function

```
void UPCGSubsystem::RegisterBeginTickAction(FTickAction && Action)
```

Передаёт управление BeginTickActions.Emplace с аргументами Action. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает BeginTickActions.Emplace(Action)
```

<a id="sym-571984"></a>

## UPCGSubsystem::GetActiveEditorInstance

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 323 · function

```
UPCGSubsystem * UPCGSubsystem::GetActiveEditorInstance()
```

AST · строки 323–331

```
325 Если (GEditor)
327   Возвращает GEditor->PlayWorld ? UPCGSubsystem::GetInstance(GEditor->PlayWorld.Get()) : UPCGSubsystem::GetInstance(GEditor->GetEditorWorldContext().World())
330 Возвращает nullptr
```

<a id="sym-571985"></a>

## UPCGSubsystem::SetConstructionScriptSourceComponent

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 333 · function

```
void UPCGSubsystem::SetConstructionScriptSourceComponent(UPCGComponent * InComponent)
```

AST · строки 333–342

```
335 Если (InComponent)
337   Если (AActor* Owner = InComponent->GetOwner())
339     Вызывает PerActorConstructionScriptSourceComponents.FindOrAdd(Owner).Add(InComponent->GetFName(), InComponent)
```

<a id="sym-571986"></a>

## UPCGSubsystem::RemoveAndCopyConstructionScriptSourceComponent

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 344 · function

```
bool UPCGSubsystem::RemoveAndCopyConstructionScriptSourceComponent(AActor * InComponentOwner,FName InComponentName,UPCGComponent * & OutSourceComponent)
```

AST · строки 344–361

```
346 Записывает в OutSourceComponent значение nullptr
347 Если (FConstructionScriptSourceComponents* Found = PerActorConstructionScriptSourceComponents.Find(InComponentOwner))
349   Объявляет — TObjectKey<UPCGComponent> FoundComponent;
350   Если (Found->RemoveAndCopyValue(InComponentName, FoundComponent))
352     Записывает в OutSourceComponent значение FoundComponent.ResolveObjectPtrEvenIfGarbage()
353     Если (Found->IsEmpty())
355       Вызывает PerActorConstructionScriptSourceComponents.Remove(InComponentOwner)
360 Возвращает OutSourceComponent != nullptr
```

<a id="sym-571987"></a>

## UPCGSubsystem::Tick

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 364 · function

```
void UPCGSubsystem::Tick(float DeltaSeconds)
```

AST · строки 364–429

```
366 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UPCGSubsystem::Tick)
367 Вызывает LLM_SCOPE_BYTAG(PCG)
370 Если (AutoRTFM::IsTransactional())
372   Вызывает AutoRTFM::OnCommit([WeakThis = TWeakObjectPtr(this), DeltaSeconds]() { if (WeakThis.IsValid()) { WeakThis->Tick(DeltaSeconds); } })
380   Завершает вызов без значения
384 Если (bDirtyRuntimeGenExecutionSources)
386   Вызывает RefreshAllRuntimeGenExecutionSources(DirtyRuntimeGenChangeType, DirtyRuntimeGenReason)
388   Записывает в bDirtyRuntimeGenExecutionSources значение false
389   Записывает в DirtyRuntimeGenChangeType значение EPCGChangeType::None
390   Записывает в DirtyRuntimeGenReason значение ERuntimeGenRefreshReason::None
393 Вызывает Super::Tick(DeltaSeconds)
395 Вызывает ExecuteBeginTickActions()
397 Ветка препроцессора — #if WITH_EDITOR
398   Вызывает PerActorConstructionScriptSourceComponents.Empty()
401 Если (!bHasTickedOnce)
403   Ветка препроцессора — #if WITH_EDITOR
404     Если (PCGSubsystemConsole::CVarRebuildLandscapeOnPIE.GetValueOnAnyThread() && PCGHelpers::IsRuntimeOrPIE())
406       Вызывает BuildLandscapeCache(/*bQuiet=*/true, /*bForceBuild=*/false)
410   Записывает в bHasTickedOnce значение true
415 Если (PCGWorldActor && GetLandscapeCache())
417   Вызывает GetLandscapeCache()->Tick(DeltaSeconds)
421 Объявляет — const double EndTime = IPCGBaseSubsystem::Tick();
423 Вызывает TrackingManager->Tick()
425 Если (PCGWorldActor)
427   Вызывает RuntimeGenScheduler->Tick(PCGWorldActor, DeltaSeconds, EndTime)
```

<a id="sym-571988"></a>

## UPCGSubsystem::Tick::__anon90b9407d0902

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 373 · function

```
UPCGSubsystem::Tick::__anon90b9407d0902()
```

Лямбда AST · строки 373–378

```
372 Захват лямбды — [WeakThis = TWeakObjectPtr(this), DeltaSeconds]
374 Если (WeakThis.IsValid())
376   Вызывает WeakThis->Tick(DeltaSeconds)
```

<a id="sym-571989"></a>

## UPCGSubsystem::GetPCGWorldActor

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 431 · function

```
APCGWorldActor * UPCGSubsystem::GetPCGWorldActor()
```

AST · строки 431–446

```
433 Ветка препроцессора — #if WITH_EDITOR
434   Если (!PCGWorldActor && !PCGHelpers::IsRuntimeOrPIE())
436     Объявляет — PCG::TScopeLock Lock(PCGWorldActorLock);
438     Если (!PCGWorldActor)
440       Записывает в PCGWorldActor значение APCGWorldActor::CreatePCGWorldActor(GetWorld())
445 Возвращает PCGWorldActor
```

<a id="sym-571990"></a>

## UPCGSubsystem::GetPCGWorldActorForPartitionActor

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 448 · function

```
APCGWorldActor * UPCGSubsystem::GetPCGWorldActorForPartitionActor(APCGPartitionActor * InActor)
```

AST · строки 448–473

```
450 Объявляет — APCGWorldActor* FoundWorldActor = GetPCGWorldActor();
451 Если (FoundWorldActor)
453   Возвращает FoundWorldActor
458 Если (ensure(PCGHelpers::IsRuntimeOrPIE()) && ensure(InActor))
460   Вызывает UPCGActorHelpers::ForEachActorInLevel<APCGWorldActor>(InActor->GetLevel(), [this](AActor* InActor) { PCG::TScopeLock Lock(PCGWorldActorLock); if (!PCGWorldActor) { PCGWorldActor = Cast<APCGWorldActor>(InActor); } return PCGWorldActor == nullptr; })
472 Возвращает PCGWorldActor
```

<a id="sym-571991"></a>

## UPCGSubsystem::GetPCGWorldActorForPartitionActor::__anon90b9407d0a02

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 461 · function

```
UPCGSubsystem::GetPCGWorldActorForPartitionActor::__anon90b9407d0a02(AActor* InActor)
```

Лямбда AST · строки 461–469

```
460 Захват лямбды — [this]
462 Объявляет — PCG::TScopeLock Lock(PCGWorldActorLock);
463 Если (!PCGWorldActor)
465   Записывает в PCGWorldActor значение Cast<APCGWorldActor>(InActor)
468 Возвращает PCGWorldActor == nullptr
```

<a id="sym-571992"></a>

## UPCGSubsystem::FindPCGWorldActor

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 475 · function

```
APCGWorldActor * UPCGSubsystem::FindPCGWorldActor()
```

AST · строки 475–478

```
477 Возвращает PCGWorldActor
```

<a id="sym-571993"></a>

## UPCGSubsystem::GetPCGQualityLevel

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 480 · function

```
int32 UPCGSubsystem::GetPCGQualityLevel()
```

Возвращает результат PCGSubsystemConsole::CVarPCGQuality.GetValueOnAnyThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает PCGSubsystemConsole::CVarPCGQuality.GetValueOnAnyThread()
```

<a id="sym-571994"></a>

## UPCGSubsystem::OnPCGQualityLevelChanged

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 485 · function

```
void UPCGSubsystem::OnPCGQualityLevelChanged()
```

AST · строки 485–502

```
487 Ветка препроцессора — #if WITH_EDITOR
489   Вызывает TrackingManager->ForAllOriginalExecutionSources([](IPCGGraphExecutionSource* InExecutionSource) { if (InExecutionSource && InExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem()) { if (UPCGGraph* Graph = InExecutionSource->GetExecutionState().GetGraph()) { Graph->OnPCGQualityLevelChanged(); } } })
501 Вызывает RefreshAllRuntimeGenExecutionSources(EPCGChangeType::GenerationGrid, ERuntimeGenRefreshReason::QualitySettings)
```

<a id="sym-571995"></a>

## UPCGSubsystem::OnPCGQualityLevelChanged::__anon90b9407d0b02

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 490 · function

```
UPCGSubsystem::OnPCGQualityLevelChanged::__anon90b9407d0b02(IPCGGraphExecutionSource* InExecutionSource)
```

Лямбда AST · строки 490–498

```
489 Захват лямбды — []
491 Если (InExecutionSource && InExecutionSource->GetExecutionState().IsManagedByRuntimeGenSystem())
493   Если (UPCGGraph* Graph = InExecutionSource->GetExecutionState().GetGraph())
495     Вызывает Graph->OnPCGQualityLevelChanged()
```

<a id="sym-571996"></a>

## UPCGSubsystem::OnScalabilitySettingsChanged

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 504 · function

```
void UPCGSubsystem::OnScalabilitySettingsChanged(const Scalability::FQualityLevels & QualityLevels)
```

Передаёт управление RefreshAllRuntimeGenExecutionSources с аргументами EPCGChangeType::GenerationGrid, ERuntimeGenRefreshReason::QualitySettings. Сам вызов записан как отдельная инструкция.

AST · строки 504–507

```
506 Вызывает RefreshAllRuntimeGenExecutionSources(EPCGChangeType::GenerationGrid, ERuntimeGenRefreshReason::QualitySettings)
```

<a id="sym-571997"></a>

## UPCGSubsystem::DestroyCurrentPCGWorldActor

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 510 · function

```
void UPCGSubsystem::DestroyCurrentPCGWorldActor()
```

AST · строки 510–518

```
512 Если (PCGWorldActor)
514   Объявляет — PCG::TScopeLock Lock(PCGWorldActorLock);
515   Вызывает PCGWorldActor->Destroy()
516   Записывает в PCGWorldActor значение nullptr
```

<a id="sym-571998"></a>

## UPCGSubsystem::DestroyAllPCGWorldActors

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 520 · function

```
void UPCGSubsystem::DestroyAllPCGWorldActors()
```

AST · строки 520–545

```
523 Вызывает DeleteSerializedPartitionActors(/*bOnlyDeleteUnused=*/false)
526 Вызывает DestroyCurrentPCGWorldActor()
529 Объявляет — TArray<APCGWorldActor*> ActorsToDestroy;
530 Вызывает ForEachObjectWithOuter(GetWorld(), [&ActorsToDestroy](UObject* Object) { if (APCGWorldActor* WorldActor = Cast<APCGWorldActor>(Object)) { if (IsValid(WorldActor)) { ActorsToDestroy.Add(WorldActor); } } })
541 Перебор — for (APCGWorldActor* ActorToDestroy : ActorsToDestroy)
543   Вызывает ActorToDestroy->Destroy()
```

<a id="sym-571999"></a>

## UPCGSubsystem::DestroyAllPCGWorldActors::__anon90b9407d0c02

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 531 · function

```
UPCGSubsystem::DestroyAllPCGWorldActors::__anon90b9407d0c02(UObject* Object)
```

Лямбда AST · строки 531–539

```
530 Захват лямбды — [&ActorsToDestroy]
532 Если (APCGWorldActor* WorldActor = Cast<APCGWorldActor>(Object))
534   Если (IsValid(WorldActor))
536     Вызывает ActorsToDestroy.Add(WorldActor)
```

<a id="sym-572000"></a>

## UPCGSubsystem::GetOrCreateDebugActor

Plugins/PCG/Source/PCG/Private/Subsystems/PCGSubsystem.cpp, строка 547 · function

```
AActor * UPCGSubsystem::GetOrCreateDebugActor()
```

AST · строки 547–561

```
549 Если (!DebugActor.IsValid())
551   Объявляет — FActorSpawnParameters SpawnParams;
552   Записывает в SpawnParams.bCreateActorPackage значение false
553   Записывает в SpawnParams.bHideFromSceneOutliner значение true
554   Записывает в SpawnParams.Name значение TEXT("PCG_Debug")
555   Записывает в SpawnParams.ObjectFlags значение RF_Transient
556   Объявляет — UPCGActorHelpers::FSpawnDefaultActorParams Params(GetWorld(), AActor::StaticClass(), FTransform::Identity, SpawnParams);
557   Записывает в DebugActor значение UPCGActorHelpers::SpawnDefaultActor(Params)
560 Возвращает DebugActor.Get()
```

