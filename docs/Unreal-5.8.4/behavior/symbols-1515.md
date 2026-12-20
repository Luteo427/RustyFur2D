# Записи 1514001–1515000

[По модулям](README.md) · [Предыдущий том](symbols-1514.md) · [Следующий том](symbols-1516.md)

<a id="sym-1514001"></a>

## UE::RHI::CopySharedMips_AssumeSRVMaskState

Source/Runtime/RHI/Private/RHI.cpp, строка 2164 · function

```
void UE::RHI::CopySharedMips_AssumeSRVMaskState(FRHICommandList & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture)
```

AST · строки 2164–2187

```
2168 Объявляет — FRHITransitionInfo TransitionsBefore[] = { FRHITransitionInfo(SrcTexture, ERHIAccess::SRVMask, ERHIAccess::CopySrc), FRHITransitionInfo(DstTexture, ERHIAccess::SRVMask, ERHIAccess::CopyDest) };
2173 Вызывает RHICmdList.Transition(MakeArrayView(TransitionsBefore, UE_ARRAY_COUNT(TransitionsBefore)))
2176 Вызывает CopySharedMips(RHICmdList, SrcTexture, DstTexture)
2180 Объявляет — FRHITransitionInfo TransitionsAfter[] = { FRHITransitionInfo(SrcTexture, ERHIAccess::CopySrc, ERHIAccess::SRVMask), FRHITransitionInfo(DstTexture, ERHIAccess::CopyDest, ERHIAccess::SRVMask) };
2185 Вызывает RHICmdList.Transition(MakeArrayView(TransitionsAfter, UE_ARRAY_COUNT(TransitionsAfter)))
```

<a id="sym-1514002"></a>

## FRHIBreadcrumbAllocator::~FRHIBreadcrumbAllocator

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 14 · function

```
FRHIBreadcrumbAllocator::~FRHIBreadcrumbAllocator()
```

AST · строки 14–48

```
24 Если (DestructionDepth > 2)
26   Если (PendingDestruction.IsEmpty())
28     Записывает в PendingDestruction значение MoveTemp(Parents)
30   Иначе
32     Перебор — for (TSharedRef<FRHIBreadcrumbAllocator>& Item : Parents)
34       Вызывает PendingDestruction.Emplace(Item)
38 Иначе
40   Объявляет — TGuardValue Guard(DestructionDepth, DestructionDepth + 1);
41   Вызывает Parents.Reset()
43   Цикл с условием — while (PendingDestruction.Num())
45     Объявляет — FRHIBreadcrumbAllocatorArray ToDelete = MoveTemp(PendingDestruction);
```

<a id="sym-1514003"></a>

## FRHIBreadcrumbNode::FRHIBreadcrumbNode

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 51 · function

```
FRHIBreadcrumbNode::FRHIBreadcrumbNode(FRHIBreadcrumbData const & Data)
```

AST · строки 51–53

```
52 Инициализирует — : Data(Data)
53 Пустое тело функции.
```

<a id="sym-1514004"></a>

## __anona319fbb20102

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 56 · function

```
__anona319fbb20102()
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — []
57 Объявляет — using namespace UE::RHI::Breadcrumbs::Private;
58 Объявляет — static TRHIBreadcrumbDesc<0> StaticData(FRHIBreadcrumbData(TEXT("Sentinel"), __FILE__, __LINE__), nullptr);
59 Объявляет — static TRHIBreadcrumb<TRHIBreadcrumbDesc<0>> SentinelNode(StaticData);
60 Возвращает &SentinelNode
```

<a id="sym-1514005"></a>

## FRHIBreadcrumbNode::GetLevel

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 65 · function

```
uint32 FRHIBreadcrumbNode::GetLevel(FRHIBreadcrumbNode const * Node)
```

AST · строки 65–74

```
67 Объявляет — uint32 Result = 0;
68 Цикл с условием — while (Node)
70   Записывает в Node значение Node->GetParent()
71   Операция — Result++
73 Возвращает Result
```

<a id="sym-1514006"></a>

## FRHIBreadcrumbNode::GetNonNullRoot

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 76 · function

```
FRHIBreadcrumbNode const * FRHIBreadcrumbNode::GetNonNullRoot(FRHIBreadcrumbNode const * Node)
```

AST · строки 76–89

```
78 Если (Node == nullptr || Node == Sentinel)
80   Возвращает nullptr
83 Цикл с условием — while (Node->GetParent() != nullptr && Node->GetParent() != Sentinel)
85   Записывает в Node значение Node->GetParent()
88 Возвращает Node
```

<a id="sym-1514007"></a>

## FRHIBreadcrumbNode::FindCommonAncestor

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 91 · function

```
FRHIBreadcrumbNode const * FRHIBreadcrumbNode::FindCommonAncestor(FRHIBreadcrumbNode const * Node0,FRHIBreadcrumbNode const * Node1)
```

AST · строки 91–115

```
93 Объявляет — uint32 Level0 = GetLevel(Node0);
94 Объявляет — uint32 Level1 = GetLevel(Node1);
96 Цикл с условием — while (Level1 > Level0)
98   Записывает в Node1 значение Node1->GetParent()
99   Операция — Level1--
102 Цикл с условием — while (Level0 > Level1)
104   Записывает в Node0 значение Node0->GetParent()
105   Операция — Level0--
108 Цикл с условием — while (Node0 != Node1)
110   Записывает в Node0 значение Node0->GetParent()
111   Записывает в Node1 значение Node1->GetParent()
114 Возвращает Node0
```

<a id="sym-1514008"></a>

## FRHIBreadcrumbNode::GetFullPath

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 117 · function

```
FString FRHIBreadcrumbNode::GetFullPath() const
```

AST · строки 117–138

```
119 Объявляет — FString Result;
120 Объявляет — FRHIBreadcrumb::FBuffer Buffer;
122 Объявляет — auto Recurse = [&Result, &Buffer, this](auto& Recurse, FRHIBreadcrumbNode const* Current) -> void { if (!Current || Current == Sentinel) return; Recurse(Recurse, Current->Parent); Result += Current->GetTCHAR(Buffer); if (Current != this) { Result += TEXT("/"); } };
135 Вызывает Recurse(Recurse, this)
137 Возвращает Result
```

<a id="sym-1514009"></a>

## FRHIBreadcrumbNode::GetFullPath::__anona319fbb20202

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 123 · function

```
void FRHIBreadcrumbNode::GetFullPath::__anona319fbb20202(auto& Recurse, FRHIBreadcrumbNode const* Current)
```

Лямбда AST · строки 123–134

```
122 Захват лямбды — [&Result, &Buffer, this]
124 Если (!Current || Current == Sentinel)
125   Завершает вызов без значения
127 Вызывает Recurse(Recurse, Current->Parent)
129 Обновляет Result операцией += с Current->GetTCHAR(Buffer)
130 Если (Current != this)
132   Обновляет Result операцией += с TEXT("/")
```

<a id="sym-1514010"></a>

## FRHIBreadcrumbNode::WriteCrashData

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 142 · function

```
void FRHIBreadcrumbNode::WriteCrashData(struct FCrashContextExtendedWriter & Writer,const TCHAR * ThreadName) const
```

AST · строки 142–160

```
144 Объявляет — TCHAR String[4096];
145 Объявляет — size_t Length = FCString::Snprintf(String, UE_ARRAY_COUNT(String), TEXT("Breadcrumbs '%s'\n"), ThreadName);
147 Объявляет — FRHIBreadcrumb::FBuffer Buffer;
148 Цикл — for (FRHIBreadcrumbNode const* Breadcrumb = this; Breadcrumb && Length < UE_ARRAY_COUNT(String); Breadcrumb = Breadcrumb->Parent)
150   Объявляет — TCHAR const* Str = Breadcrumb->GetTCHAR(Buffer);
151   Обновляет Length операцией += с FCString::Snprintf(&String[Length], UE_ARRAY_COUNT(String) - Length, TEXT(" - %s\n"), Str)
154 Объявляет — static int32 ReportID = 0;
155 Объявляет — TCHAR ReportName[128];
156 Вызывает FCString::Snprintf(ReportName, UE_ARRAY_COUNT(ReportName), TEXT("Breadcrumbs_%s_%d"), ThreadName, ReportID++)
158 Вызывает Writer.AddString(ReportName, String)
159 Вызывает UE_LOGF(LogRHI, Error, "%ls", String)
```

<a id="sym-1514011"></a>

## FRHIBreadcrumbState::DumpActiveBreadcrumbs

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 162 · function

```
void FRHIBreadcrumbState::DumpActiveBreadcrumbs(TMap<FQueueID,TArray<FRHIBreadcrumbRange>> const & QueueRanges,EVerbosity Verbosity) const
```

AST · строки 162–386

```
164 Объявляет — FRHIBreadcrumb::FBuffer Buffer;
165 Объявляет — FGPUBreadcrumbCrashData CrashData(TEXT("RHI"));
167 Объявляет — FString Tree;
168 Перебор — for (auto const& [QueueID, Ranges] : QueueRanges)
170   Объявляет — auto const& Data = Devices[QueueID.DeviceIndex].Pipelines[QueueID.Pipeline];
172   Обновляет Tree операцией += с FString::Printf(TEXT("\r\n\r\n\tDevice %d, Pipeline %s: (In: 0x%08x, Out: 0x%08x)") , QueueID.DeviceIndex , *GetRHIPipelineName(QueueID.Pipeline) , Data.MarkerIn , Data.MarkerOut )
182   Объявляет — TMap<FRHIBreadcrumbNode*, FRHIBreadcrumbNode*> ForwardMap;
183   Перебор — for (FRHIBreadcrumbRange const& Range : Ranges)
185     Объявляет — FRHIBreadcrumbNode** Next = nullptr;
186     Перебор — for (FRHIBreadcrumbNode* Node : Range.Enumerate(QueueID.Pipeline))
188       Вызывает check(Node && Node != FRHIBreadcrumbNode::Sentinel)
190       Если (Next)
192         Вызывает check(*Next == nullptr || *Next == Node)
193         Записывает в *Next значение Node
196       Записывает в Next значение &ForwardMap.FindOrAdd(Node)
201   Объявляет — FRHIBreadcrumbNode* EndNode = nullptr;
202   Объявляет — TMap<FRHIBreadcrumbNode*, FRHIBreadcrumbNode*> ReverseMap;
203   Перебор — for (auto const& Pair : ForwardMap)
205     Если (Pair.Value == nullptr)
207       Вызывает check(!EndNode)
208       Записывает в EndNode значение Pair.Key
210     Иначе
212       Объявляет — FRHIBreadcrumbNode*& Prev = ReverseMap.FindOrAdd(Pair.Value);
213       Вызывает check(Prev == nullptr)
214       Записывает в Prev значение Pair.Key
218   Если (!EndNode)
220     Обновляет Tree операцией += с TEXT("\r\n\t\tNo breadcrumb nodes found for this queue.")
222   Иначе
225     Объявляет — FRHIBreadcrumbNode* First = EndNode;
226     Цикл с условием — while (FRHIBreadcrumbNode* const* Prev = ReverseMap.Find(First))
228       Записывает в First значение *Prev
231     Объявляет — FRHIBreadcrumbRange SearchRange = { First, EndNode };
232     Объявляет — FRHIBreadcrumbRange ActiveRange = SearchRange;
234     Операция — using EState = FGPUBreadcrumbCrashData::EState;
235     Объявляет — EState State = EState::Finished;
237     Объявляет — TMap<FRHIBreadcrumbNode*, EState> NodeStates;
238     Перебор — for (FRHIBreadcrumbNode* Node : SearchRange.Enumerate(QueueID.Pipeline))
241       Цикл — for (FRHIBreadcrumbNode* Current = Node; Current; Current = Current->GetParent())
243         Записывает в NodeStates.FindOrAdd(Current) значение EState::Finished
247       Если (Node->ID == Data.MarkerOut)
249         Вызывает check(ActiveRange.First == SearchRange.First)
250         Записывает в ActiveRange.First значение Node
254       Если (Node->ID == Data.MarkerIn)
256         Вызывает check(ActiveRange.Last == SearchRange.Last)
257         Записывает в ActiveRange.Last значение Node
261     Объявляет — bool bNextIsNotStarted = false;
262     Перебор — for (FRHIBreadcrumbNode* Node : SearchRange.Enumerate(QueueID.Pipeline))
264       Если (Node == ActiveRange.First)
266         Вызывает check(State == EState::Finished)
267         Записывает в State значение EState::Active
270       Если (Node == ActiveRange.Last)
272         Вызывает check(State == EState::Active)
273         Записывает в bNextIsNotStarted значение true
275       Иначе
275         Если (bNextIsNotStarted)
277           Вызывает check(State == EState::Active)
278           Записывает в State значение EState::NotStarted
279           Записывает в bNextIsNotStarted значение false
282       Выбор ветви — switch (State)
284         Ветка EState::Active
286           Цикл — for (FRHIBreadcrumbNode* Current = Node; Current; Current = Current->GetParent())
288             Объявляет — EState& NodeState = NodeStates.FindChecked(Current);
289             Если (NodeState == EState::Active)
290               Выходит из ближайшего цикла или switch — break;
292             Записывает в NodeState значение EState::Active
294           Выходит из ближайшего цикла или switch — break;
296         Ветка EState::NotStarted
298           Цикл — for (FRHIBreadcrumbNode* Current = Node; Current; Current = Current->GetParent())
300             Объявляет — EState& NodeState = NodeStates.FindChecked(Current);
301             Если (NodeState == EState::NotStarted || NodeState == EState::Active)
302               Выходит из ближайшего цикла или switch — break;
304             Записывает в NodeState значение EState::NotStarted
306           Выходит из ближайшего цикла или switch — break;
311     Объявляет — FGPUBreadcrumbCrashData::FSerializer CrashSerializer;
312     Объявляет — int32 LastLevel = 0;
314     Объявляет — auto WriteNode = [&](FRHIBreadcrumbNode* Node) { int32 Level = FRHIBreadcrumbNode::GetLevel(Node); FString Tabs; for (int32 Index = 0; Index < Level - 1; ++Index) { Tabs += TEXT("\t"); } TCHAR const* Name = Node->GetTCHAR(Buffer); EState NodeState = NodeStates.FindChecked(Node); TCHAR const* StateStr; switch (NodeState) { default: checkNoEntry(); [[fallthrough]]; case EState::NotStarted: StateStr = TEXT("Not Started"); break; case EState::Active : StateStr = TEXT("     Active"); break; case EState::Finished : StateStr = TEXT("   Finished"); break; } Tree += FString::Printf(TEXT("\r\n\t\t(ID: 0x%08x) [%s]\t%s%s"), Node->ID, StateStr, *Tabs, Name); while (LastLevel >= Level) { CrashSerializer.EndNode(); --LastLevel; } CrashSerializer.BeginNode(Name, NodeState); LastLevel = Level; };
348     Объявляет — auto Recurse = [&](FRHIBreadcrumbNode* Current, auto& Recurse) -> void { if (!Current) return; Recurse(Current->GetParent(), Recurse); WriteNode(Current); };
356     Вызывает Recurse(SearchRange.First->GetParent(), Recurse)
359     Перебор — for (FRHIBreadcrumbNode* Node : SearchRange.Enumerate(QueueID.Pipeline))
361       Вызывает WriteNode(Node)
364     Цикл с условием — while (LastLevel)
366       Вызывает CrashSerializer.EndNode()
367       Операция — --LastLevel
370     Вызывает CrashData.Queues.Add(FString::Printf(TEXT("%s Queue %d"), *GetRHIPipelineName(QueueID.Pipeline), QueueID.DeviceIndex), CrashSerializer.GetResult())
374 Если (CrashData.Queues.Num())
376   Вызывает FGenericCrashContext::SetGPUBreadcrumbs(MoveTemp(CrashData))
379 Выбор ветви — switch (Verbosity)
381   Ветка EVerbosity::Log
381     Вызывает UE_LOGF(LogRHI, Log , "Active GPU breadcrumbs:%ls\r\n", *Tree)
381     Выходит из ближайшего цикла или switch — break;
382   Ветка EVerbosity::Warning
382     Вызывает UE_LOGF(LogRHI, Warning, "Active GPU breadcrumbs:%ls\r\n", *Tree)
382     Выходит из ближайшего цикла или switch — break;
383   Ветка EVerbosity::Error
383     Вызывает UE_LOGF(LogRHI, Error , "Active GPU breadcrumbs:%ls\r\n", *Tree)
383     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1514012"></a>

## FRHIBreadcrumbState::DumpActiveBreadcrumbs::__anona319fbb20302

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 315 · function

```
FRHIBreadcrumbState::DumpActiveBreadcrumbs::__anona319fbb20302(FRHIBreadcrumbNode* Node)
```

Лямбда AST · строки 315–345

```
314 Захват лямбды — [&]
316 Объявляет — int32 Level = FRHIBreadcrumbNode::GetLevel(Node);
318 Объявляет — FString Tabs;
319 Цикл — for (int32 Index = 0; Index < Level - 1; ++Index)
321   Обновляет Tabs операцией += с TEXT("\t")
323 Объявляет — TCHAR const* Name = Node->GetTCHAR(Buffer);
324 Объявляет — EState NodeState = NodeStates.FindChecked(Node);
326 Объявляет — TCHAR const* StateStr;
327 Выбор ветви — switch (NodeState)
329   Ветка default
329     Вызывает checkNoEntry()
329     Операция — [[fallthrough]];
330   Ветка EState::NotStarted
330     Записывает в StateStr значение TEXT("Not Started")
330     Выходит из ближайшего цикла или switch — break;
331   Ветка EState::Active
331     Записывает в StateStr значение TEXT("     Active")
331     Выходит из ближайшего цикла или switch — break;
332   Ветка EState::Finished
332     Записывает в StateStr значение TEXT("   Finished")
332     Выходит из ближайшего цикла или switch — break;
335 Обновляет Tree операцией += с FString::Printf(TEXT("\r\n\t\t(ID: 0x%08x) [%s]\t%s%s"), Node->ID, StateStr, *Tabs, Name)
337 Цикл с условием — while (LastLevel >= Level)
339   Вызывает CrashSerializer.EndNode()
340   Операция — --LastLevel
343 Вызывает CrashSerializer.BeginNode(Name, NodeState)
344 Записывает в LastLevel значение Level
```

<a id="sym-1514013"></a>

## FRHIBreadcrumbState::DumpActiveBreadcrumbs::__anona319fbb20402

Source/Runtime/RHI/Private/RHIBreadcrumbs.cpp, строка 349 · function

```
void FRHIBreadcrumbState::DumpActiveBreadcrumbs::__anona319fbb20402(FRHIBreadcrumbNode* Current, auto& Recurse)
```

Лямбда AST · строки 349–355

```
348 Захват лямбды — [&]
350 Если (!Current)
351   Завершает вызов без значения
353 Вызывает Recurse(Current->GetParent(), Recurse)
354 Вызывает WriteNode(Current)
```

<a id="sym-1514014"></a>

## FRHIBufferInitializer::FRHIBufferInitializer

Source/Runtime/RHI/Private/RHIBufferInitializer.cpp, строка 6 · function

```
FRHIBufferInitializer::FRHIBufferInitializer(FRHICommandListBase & RHICmdList,FRHIBuffer * InBuffer,void * InWritableData,uint64 InWritableSize,FRHIBufferInitializer::FFinalizeCallback && InFinalizeCallback)
```

AST · строки 6–15

```
7 Инициализирует — : FinalizeCallback(Forward<FFinalizeCallback>(InFinalizeCallback)) , CommandList(&RHICmdList) , Buffer(InBuffer) , WritableData(InWritableData) , WritableSize(InWritableSize)
13 Вызывает check(InBuffer != nullptr)
14 Вызывает RHICmdList.AddPendingBufferUpload(InBuffer)
```

<a id="sym-1514015"></a>

## FRHIBufferInitializer::Finalize

Source/Runtime/RHI/Private/RHIBufferInitializer.cpp, строка 17 · function

```
FBufferRHIRef FRHIBufferInitializer::Finalize()
```

AST · строки 17–32

```
19 Объявляет — FBufferRHIRef Result;
20 Если (FinalizeCallback)
22   Вызывает check(Buffer != nullptr)
24   Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*CommandList);
25   Записывает в Result значение FinalizeCallback(*CommandList)
27   Вызывает RemovePendingBufferUpload()
29   Вызывает Reset()
31 Возвращает Result
```

<a id="sym-1514016"></a>

## FRHIBufferInitializer::RemovePendingBufferUpload

Source/Runtime/RHI/Private/RHIBufferInitializer.cpp, строка 34 · function

```
void FRHIBufferInitializer::RemovePendingBufferUpload()
```

Передаёт управление CommandList->RemovePendingBufferUpload с аргументами Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает CommandList->RemovePendingBufferUpload(Buffer)
```

<a id="sym-1514017"></a>

## FScopedUniformBufferStaticBindings::OnScopeEnter

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 41 · function

```
void FScopedUniformBufferStaticBindings::OnScopeEnter()
```

AST · строки 41–45

```
43 Вызывает checkf(!bScopedUniformBufferStaticBindingsRecursionGuard, TEXT("Uniform buffer global binding scope has been called recursively!"))
44 Записывает в bScopedUniformBufferStaticBindingsRecursionGuard значение true
```

<a id="sym-1514018"></a>

## FScopedUniformBufferStaticBindings::OnScopeExit

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 46 · function

```
void FScopedUniformBufferStaticBindings::OnScopeExit()
```

Выполняет присваивание bScopedUniformBufferStaticBindingsRecursionGuard из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 46–49

```
48 Записывает в bScopedUniformBufferStaticBindingsRecursionGuard значение false
```

<a id="sym-1514019"></a>

## FRHICOMMAND_MACRO

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 132 · function

```
FRHICOMMAND_MACRO(FRHICommandRHIThreadFence)
```

AST с фрагментами · строки 132–147

```
134 Объявляет — FGraphEventRef Fence;
135 Вложенное определение — FORCEINLINE_DEBUGGABLE FRHICommandRHIThreadFence(FGraphEventRef const& Fence)
139 Вложенное определение — void Execute(FRHICommandListBase&)
```

<a id="sym-1514020"></a>

## FRHICommandListBase::FRHICommandListBase

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 149 · function

```
FRHICommandListBase::FRHICommandListBase(FRHIGPUMask InGPUMask,bool bImmediate)
```

AST · строки 149–151

```
150 Инициализирует — : FRHICommandListBase(FPersistentState(InGPUMask, bImmediate))
151 Пустое тело функции.
```

<a id="sym-1514021"></a>

## FRHICommandListBase::FRHICommandListBase

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 153 · function

```
FRHICommandListBase::FRHICommandListBase(FPersistentState const & InPersistentState)
```

AST · строки 153–160

```
154 Инициализирует — : DispatchEvent(FGraphEvent::CreateGraphEvent()) , PersistentState(InPersistentState)
157 Вызывает DispatchEvent->SetDebugName(TEXT("FRHICommandListBase::DispatchEvent"))
158 Записывает в CommandLink значение &Root
159 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::CommandListCreated(*this, InPersistentState.bImmediate))
```

<a id="sym-1514022"></a>

## FRHICommandListBase::~FRHICommandListBase

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 162 · function

```
FRHICommandListBase::~FRHICommandListBase()
```

AST · строки 162–179

```
167 Ветка препроцессора — #if DO_CHECK && (!UE_BUILD_SHIPPING && !UE_BUILD_TEST)
169   Вызывает checkf(!HasCommands() || IsExecuting(), TEXT("FRHICommandListBase has been deleted while it still contained commands. The command list was not submitted."))
171   Перебор — for (void* Data : PersistentState.QueryBatchData_Occlusion)
173     Вызывает check(Data == nullptr)
178 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::CommandListDestroyed(*this))
```

<a id="sym-1514023"></a>

## FRHICommandListBase::InsertParallelRenderPass_Base

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 181 · function

```
void FRHICommandListBase::InsertParallelRenderPass_Base(TSharedPtr<FRHIParallelRenderPassInfo> const & InInfo,TArray<FRHISubCommandList * > && SubCommandLists)
```

AST · строки 181–233

```
183 Объявляет — ERHIPipeline CurrentPipelines = ActivePipelines;
185 Объявляет — bool bRequiresWait = GRHIGlobals.ParallelRenderPasses.ParentWaitForChildTranslate || GRHIGlobals.ParallelRenderPasses.ChildWaitForParentBegin;
188 Если (bRequiresWait)
190   Записывает в ParallelRenderPassBegin значение InInfo
193 Вызывает EnqueueLambda([InInfo](FRHICommandListBase& ExecutingCmdList) { ExecutingCmdList.GetContext().RHIBeginParallelRenderPass(InInfo, InInfo->PassName); })
198 Вызывает FinishRecording()
202 Объявляет — FRHICommandListBase* HeapCmdList = new FRHICommandListBase(MoveTemp(*this));
204 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::CommandListDetach(*this, *HeapCmdList, false))
206 Вызывает (this)->~FRHICommandListBase()
207 Операция — new (this) FRHICommandListBase(HeapCmdList->PersistentState)
209 Вызывает AttachedCmdLists.Add(HeapCmdList)
213 Перебор — for (FRHISubCommandList* SubCmdList : SubCommandLists)
216   Вызывает check(SubCmdList->SubRenderPassInfo == InInfo)
217   Вызывает AttachedCmdLists.Add(SubCmdList)
221 Вызывает ActivatePipelines(CurrentPipelines)
224 Если (bRequiresWait)
226   Записывает в ParallelRenderPassEnd значение InInfo
229 Вызывает EnqueueLambda([](FRHICommandListBase& ExecutingCmdList) { ExecutingCmdList.GetContext().RHIEndParallelRenderPass(); })
```

<a id="sym-1514024"></a>

## FRHICommandListBase::InsertParallelRenderPass_Base::__anonb5d717e30102

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 194 · function

```
FRHICommandListBase::InsertParallelRenderPass_Base::__anonb5d717e30102(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 194–196

```
193 Захват лямбды — [InInfo]
195 Вызывает ExecutingCmdList.GetContext().RHIBeginParallelRenderPass(InInfo, InInfo->PassName)
```

<a id="sym-1514025"></a>

## FRHICommandListBase::InsertParallelRenderPass_Base::__anonb5d717e30202

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 230 · function

```
FRHICommandListBase::InsertParallelRenderPass_Base::__anonb5d717e30202(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — []
231 Вызывает ExecutingCmdList.GetContext().RHIEndParallelRenderPass()
```

<a id="sym-1514026"></a>

## FRHICommandListBase::GetUsedMemory

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 235 · function

```
const int32 FRHICommandListBase::GetUsedMemory() const
```

Возвращает результат MemManager.GetByteCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает MemManager.GetByteCount()
```

<a id="sym-1514027"></a>

## FRHICommandListBase::AddDispatchPrerequisite

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 240 · function

```
void FRHICommandListBase::AddDispatchPrerequisite(const FGraphEventRef & Prereq)
```

AST · строки 240–256

```
243 Ветка препроцессора — #if PLATFORM_ANDROID || PLATFORM_MAC
244   Вызывает DispatchEvent->DontCompleteUntil(Prereq)
245   Ветка препроцессора — #else
248     Вызывает EnqueueLambda(TEXT("AddDispatchPrerequisite"), [Prereq = Prereq](FRHICommandListBase& ExecutingCmdList) { if (!Prereq->IsComplete()) { Prereq->Wait(); } })
```

<a id="sym-1514028"></a>

## FRHICommandListBase::FinishRecording

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 258 · function

```
void FRHICommandListBase::FinishRecording()
```

AST · строки 258–303

```
260 Вызывает checkf(IsImmediate() || PersistentState.CurrentFenceScope == nullptr, TEXT("Finished recording with an open RHI fence scope."))
262 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::CommandListFinishRecording(*this, bUsesLockFence))
264 Если (PersistentState.CurrentFenceScope && PersistentState.CurrentFenceScope->bFenceRequested)
266   Записывает в PersistentState.CurrentFenceScope->bFenceRequested значение false
267   Вызывает RHIThreadFence(true)
270 Если (PendingBufferUploads.Num() > 0)
272   Объявляет — TStringBuilder<0> BufferList;
274   Перебор — for (const FRHIBuffer* Buffer : PendingBufferUploads)
276     Если (BufferList.Len() > 0)
278       Вызывает BufferList.Append(TEXT(", "))
280     Вызывает BufferList.Append(Buffer->GetName().ToString())
283   Вызывает UE_LOGF(LogRHI, Fatal, "Detected pending buffer uploads on RHICmdList submission: %ls", BufferList.ToString())
285 Если (PendingTextureUploads.Num() > 0)
287   Объявляет — TStringBuilder<0> TextureList;
289   Перебор — for (const FRHITexture* Texture : PendingTextureUploads)
291     Если (TextureList.Len() > 0)
293       Вызывает TextureList.Append(TEXT(", "))
295     Вызывает TextureList.Append(Texture->GetName().ToString())
298   Вызывает UE_LOGF(LogRHI, Fatal, "Detected pending texture uploads on RHICmdList submission: %ls", TextureList.ToString())
302 Вызывает DispatchEvent->DispatchSubsequents()
```

<a id="sym-1514029"></a>

## FRHICommandListBase::AttachBreadcrumbSubTree

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 306 · function

```
void FRHICommandListBase::AttachBreadcrumbSubTree(FRHIBreadcrumbAllocator & Allocator,FRHIBreadcrumbList & Nodes)
```

AST · строки 306–325

```
308 Перебор — for (FRHIBreadcrumbNode* Node : Nodes.IterateAndUnlink())
310   Вызывает checkf(Node->Allocator == &Allocator, TEXT("All the nodes in a subtree must come from the same breadcrumb allocator."))
311   Если (Node->GetParent() == FRHIBreadcrumbNode::Sentinel)
313     Вызывает Node->SetParent(GetCurrentBreadcrumbRef())
318 Если (BreadcrumbAllocator.Get() != &Allocator)
320   Вызывает check(!BreadcrumbAllocator.IsValid() || BreadcrumbAllocatorRefs.Contains(BreadcrumbAllocator.Get()))
322   Записывает в BreadcrumbAllocator значение Allocator.AsShared()
323   Вызывает BreadcrumbAllocatorRefs.AddUnique(BreadcrumbAllocator.Get())
```

<a id="sym-1514030"></a>

## FRHICommandListBase::ActivatePipelines

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 328 · function

```
void FRHICommandListBase::ActivatePipelines(ERHIPipeline Pipelines)
```

AST с фрагментами · строки 328–507

```
330 Ветка препроцессора — #if DO_CHECK
331   Вызывает checkf(IsTopOfPipe() || Bypass(), TEXT("Cannot be called from the bottom of pipe."))
332   Вызывает checkf(Pipelines == ERHIPipeline::None || EnumHasAllFlags(AllowedPipelines, Pipelines), TEXT("At least one of the specified pipelinea are not allowed on this RHI command list."))
335 Если (ActivePipelines == Pipelines)
338   Завершает вызов без значения
341 Записывает в ActivePipelines значение Pipelines
343 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
344   Объявляет — FActivatePipelineCommand* Command = nullptr;
345   Объявляет — FActivatePipelineCommand LocalFixup;
347   Если (ActivePipelines != ERHIPipeline::None)
349     Записывает в LocalFixup.Target значение CPUBreadcrumbState.Current
350     Записывает в LocalFixup.Pipelines значение ActivePipelines
352     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ActivePipelines))
354       Вызывает GPUBreadcrumbState[Pipeline].Latest.Reset()
357     Если (IsTopOfPipe())
359       Записывает в Command значение new (Alloc<FActivatePipelineCommand>()) FActivatePipelineCommand(LocalFixup)
362       Если (!ActivatePipelineCommands.First)
362         Записывает в ActivatePipelineCommands.First значение Command
363       Если ( ActivatePipelineCommands.Prev )
363         Записывает в ActivatePipelineCommands.Prev->Next значение Command
364       Записывает в ActivatePipelineCommands.Prev значение Command
366     Иначе
368       Записывает в Command значение &LocalFixup
373 Вызывает EnqueueLambda([ NewPipelines = ActivePipelines, bSinglePipeline = IsSingleRHIPipeline(ActivePipelines) #if WITH_RHI_BREADCRUMBS , Command #endif ](FRHICommandListBase& ExecutingCmdList) { ExecutingCmdList.ActivePipelines = NewPipelines; if (!bSinglePipeline) { // Graphics/compute context handling is disabled in multi-pipe/none-pipe mode. ExecutingCmdList.GraphicsContext = nullptr; ExecutingCmdList.ComputeContext = nullptr; } IF_RENDER_TRACING_ENABLED(RenderTracing::ActivatePipelines(ExecutingCmdList, static_cast<uint8>(NewPipelines))); // // Grab the appropriate command contexts from the RHI if we don't already have them.
		//
		for (ERHIPipeline Pipeline : MakeFlagsRange(NewPipelines))
		{
			IRHIComputeContext*& Context = ExecutingCmdList.Contexts[Pipeline];

			switch (Pipeline)
			{
			default:
				checkNoEntry();
				break;

			case ERHIPipeline::Graphics:
			{
				if (!Context)
				{
					if (ExecutingCmdList.IsSubCommandList())
					{
						if (GRHIGlobals.ParallelRenderPasses.UsesCustomContexts)
						{
							Context = GDynamicRHI->RHIGetParallelCommandContext(*ExecutingCmdList.SubRenderPassInfo);
						}
						else
						{
							// Platform does not implement RHIGetParallelCommandContext. Use a regular context and begin/end the render pass directly.
							IRHICommandContext* GraphicsContext = static_cast<IRHICommandContext*>(GDynamicRHI->RHIGetCommandContext(ERHIPipeline::Graphics));
							GraphicsContext->RHIBeginRenderPass(*ExecutingCmdList.SubRenderPassInfo, ExecutingCmdList.SubRenderPassInfo->PassName);

							Context = GraphicsContext;
						}
					}
					else
					{
						// Need to handle the "immediate" context separately.
						Context = ExecutingCmdList.AllowParallelTranslate()
							? GDynamicRHI->RHIGetCommandContext(Pipeline)
							: GDynamicRHI->RHIGetDefaultContext();
					}
					IF_RENDER_TRACING_ENABLED(RenderTracing::SetTranslateContext(ExecutingCmdList, Context, static_cast<uint8>(Pipeline)));
				}

				if (bSinglePipeline)
				{
					ExecutingCmdList.GraphicsContext = static_cast<IRHICommandContext*>(Context);
					ExecutingCmdList.ComputeContext = Context;
				}
			}
			break;

			case ERHIPipeline::AsyncCompute:
			{
				checkf(!ExecutingCmdList.IsSubCommandList(), TEXT("Sub command lists are only allowed to use the graphics pipe."));

				if (!Context)
				{
					Context = GDynamicRHI->RHIGetCommandContext(Pipeline);
					check(Context);
					IF_RENDER_TRACING_ENABLED(RenderTracing::SetTranslateContext(ExecutingCmdList, Context, static_cast<uint8>(Pipeline)));
				}

				if (bSinglePipeline)
				{
					ExecutingCmdList.GraphicsContext = nullptr;
					ExecutingCmdList.ComputeContext = Context;
				}
			}
			break;
			}

			// (Re-)apply the current GPU mask.
			Context->RHISetGPUMask(ExecutingCmdList.PersistentState.CurrentGPUMask);
			Context->SetExecutingCommandList(&ExecutingCmdList);

#if WITH_RHI_BREADCRUMBS
			FRHIBreadcrumbNode* Target = Command->Target;
			check(EnumHasAllFlags(Command->Pipelines, Pipeline));
			check(Target != FRHIBreadcrumbNode::Sentinel);

			FRHIBreadcrumbNode*& Current = ExecutingCmdList.GPUBreadcrumbState[Pipeline].Current;
			check(Current != FRHIBreadcrumbNode::Sentinel);

			if (Current != Target)
			{
				//
				// The breadcrumb currently at the top of the new context's GPU stack is not the same as the current breadcrumb on the CPU stack. // This happens when we switch to a new pipeline after pushing breadcrumbs on a different one. // // Fix up the breadcrumbs by pushing/popping the difference (i.e. pop down to the common ancestor, then push up to the current GPU breadcrumb). // Use the RHI begin/end command directly to ensure breadcrumbs get appended to the GPU pipeline ranges etc. // FRHIBreadcrumbNode const* CommonAncestor = FRHIBreadcrumbNode::FindCommonAncestor(Current, Target); while (Current != CommonAncestor) { FRHIComputeCommandList::Get(ExecutingCmdList).EndBreadcrumbGPU(Current, Pipeline); } auto Recurse = [CommonAncestor, &ExecutingCmdList, Pipeline](FRHIBreadcrumbNode* Current, auto& Recurse) -> void { if (Current == CommonAncestor) return; Recurse(Current->GetParent(), Recurse); FRHIComputeCommandList::Get(ExecutingCmdList).BeginBreadcrumbGPU(Current, Pipeline); }; Recurse(Target, Recurse); check(Target == Current); } ExecutingCmdList.GPUBreadcrumbState[Pipeline].Latest = Current; #endif } })
```

<a id="sym-1514031"></a>

## FRHICommandListBase::ActivatePipelines::__anonb5d717e30302

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 380 · function

```
FRHICommandListBase::ActivatePipelines::__anonb5d717e30302(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 380–506

```
373 Захват лямбды — [ NewPipelines = ActivePipelines, bSinglePipeline = IsSingleRHIPipeline(ActivePipelines) #if WITH_RHI_BREADCRUMBS , Command #endif ]
381 Записывает в ExecutingCmdList.ActivePipelines значение NewPipelines
383 Если (!bSinglePipeline)
386   Записывает в ExecutingCmdList.GraphicsContext значение nullptr
387   Записывает в ExecutingCmdList.ComputeContext значение nullptr
390 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::ActivatePipelines(ExecutingCmdList, static_cast<uint8>(NewPipelines)))
395 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(NewPipelines))
397   Объявляет — IRHIComputeContext*& Context = ExecutingCmdList.Contexts[Pipeline];
399   Выбор ветви — switch (Pipeline)
401     Ветка default
402       Вызывает checkNoEntry()
403       Выходит из ближайшего цикла или switch — break;
405     Ветка ERHIPipeline::Graphics
407       Если (!Context)
409         Если (ExecutingCmdList.IsSubCommandList())
411           Если (GRHIGlobals.ParallelRenderPasses.UsesCustomContexts)
413             Записывает в Context значение GDynamicRHI->RHIGetParallelCommandContext(*ExecutingCmdList.SubRenderPassInfo)
415           Иначе
418             Объявляет — IRHICommandContext* GraphicsContext = static_cast<IRHICommandContext*>(GDynamicRHI->RHIGetCommandContext(ERHIPipeline::Graphics));
419             Вызывает GraphicsContext->RHIBeginRenderPass(*ExecutingCmdList.SubRenderPassInfo, ExecutingCmdList.SubRenderPassInfo->PassName)
421             Записывает в Context значение GraphicsContext
424         Иначе
427           Записывает в Context значение ExecutingCmdList.AllowParallelTranslate() ? GDynamicRHI->RHIGetCommandContext(Pipeline) : GDynamicRHI->RHIGetDefaultContext()
431         Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::SetTranslateContext(ExecutingCmdList, Context, static_cast<uint8>(Pipeline)))
434       Если (bSinglePipeline)
436         Записывает в ExecutingCmdList.GraphicsContext значение static_cast<IRHICommandContext*>(Context)
437         Записывает в ExecutingCmdList.ComputeContext значение Context
440       Выходит из ближайшего цикла или switch — break;
442     Ветка ERHIPipeline::AsyncCompute
444       Вызывает checkf(!ExecutingCmdList.IsSubCommandList(), TEXT("Sub command lists are only allowed to use the graphics pipe."))
446       Если (!Context)
448         Записывает в Context значение GDynamicRHI->RHIGetCommandContext(Pipeline)
449         Вызывает check(Context)
450         Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::SetTranslateContext(ExecutingCmdList, Context, static_cast<uint8>(Pipeline)))
453       Если (bSinglePipeline)
455         Записывает в ExecutingCmdList.GraphicsContext значение nullptr
456         Записывает в ExecutingCmdList.ComputeContext значение Context
459       Выходит из ближайшего цикла или switch — break;
463   Вызывает Context->RHISetGPUMask(ExecutingCmdList.PersistentState.CurrentGPUMask)
464   Вызывает Context->SetExecutingCommandList(&ExecutingCmdList)
466   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
467     Объявляет — FRHIBreadcrumbNode* Target = Command->Target;
468     Вызывает check(EnumHasAllFlags(Command->Pipelines, Pipeline))
469     Вызывает check(Target != FRHIBreadcrumbNode::Sentinel)
471     Объявляет — FRHIBreadcrumbNode*& Current = ExecutingCmdList.GPUBreadcrumbState[Pipeline].Current;
472     Вызывает check(Current != FRHIBreadcrumbNode::Sentinel)
474     Если (Current != Target)
484       Объявляет — FRHIBreadcrumbNode const* CommonAncestor = FRHIBreadcrumbNode::FindCommonAncestor(Current, Target);
485       Цикл с условием — while (Current != CommonAncestor)
487         Вызывает FRHIComputeCommandList::Get(ExecutingCmdList).EndBreadcrumbGPU(Current, Pipeline)
490       Объявляет — auto Recurse = [CommonAncestor, &ExecutingCmdList, Pipeline](FRHIBreadcrumbNode* Current, auto& Recurse) -> void { if (Current == CommonAncestor) return; Recurse(Current->GetParent(), Recurse); FRHIComputeCommandList::Get(ExecutingCmdList).BeginBreadcrumbGPU(Current, Pipeline); };
498       Вызывает Recurse(Target, Recurse)
500       Вызывает check(Target == Current)
503     Записывает в ExecutingCmdList.GPUBreadcrumbState[Pipeline].Latest значение Current
```

<a id="sym-1514032"></a>

## FRHICommandListBase::ActivatePipelines::__anonb5d717e30302::__anonb5d717e30402

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 491 · function

```
void FRHICommandListBase::ActivatePipelines::__anonb5d717e30302::__anonb5d717e30402(FRHIBreadcrumbNode* Current, auto& Recurse)
```

Лямбда AST · строки 491–497

```
490 Захват лямбды — [CommonAncestor, &ExecutingCmdList, Pipeline]
492 Если (Current == CommonAncestor)
493   Завершает вызов без значения
495 Вызывает Recurse(Current->GetParent(), Recurse)
496 Вызывает FRHIComputeCommandList::Get(ExecutingCmdList).BeginBreadcrumbGPU(Current, Pipeline)
```

<a id="sym-1514033"></a>

## FRHICommandListBase::SwitchPipeline

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 509 · function

```
ERHIPipeline FRHICommandListBase::SwitchPipeline(ERHIPipeline Pipeline)
```

AST · строки 509–515

```
511 Вызывает checkf(Pipeline == ERHIPipeline::None || FMath::IsPowerOfTwo(std::underlying_type_t<ERHIPipeline>(Pipeline)), TEXT("Only one pipeline may be active at a time."))
512 Объявляет — ERHIPipeline Original = ActivePipelines;
513 Вызывает ActivatePipelines(Pipeline)
514 Возвращает Original
```

<a id="sym-1514034"></a>

## FRHICommandListBase::Execute

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 517 · function

```
void FRHICommandListBase::Execute()
```

AST · строки 517–548

```
519 Вызывает check(!IsExecuting())
520 Записывает в bExecuting значение true
522 Записывает в PersistentState.CurrentGPUMask значение PersistentState.InitialGPUMask
524 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS && WITH_ADDITIONAL_CRASH_CONTEXTS
525   Объявляет — FScopedAdditionalCrashContextProvider CrashContext( [ this, ThreadName = IsInRHIThread() ? TEXT("RHIThread") : IsInActualRenderingThread() ? TEXT("RenderingThread") : IsInGameThread() ? TEXT("GameThread") : TEXT("Parallel") ](FCrashContextExtendedWriter& Writer) { if (PersistentState.LocalBreadcrumb) { PersistentState.LocalBreadcrumb->WriteCrashData(Writer, ThreadName); } });
542 Объявляет — FRHICommandListIterator Iter(*this);
543 Цикл с условием — while (Iter.HasCommandsLeft())
545   Объявляет — FRHICommandBase* Cmd = Iter.NextCommand();
546   Вызывает Cmd->ExecuteAndDestruct(*this)
```

<a id="sym-1514035"></a>

## FRHICommandListBase::Execute::__anonb5d717e30502

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 534 · function

```
FRHICommandListBase::Execute::__anonb5d717e30502(FCrashContextExtendedWriter& Writer)
```

Лямбда AST · строки 534–539

```
526 Захват лямбды — [ this, ThreadName = IsInRHIThread() ? TEXT("RHIThread") : IsInActualRenderingThread() ? TEXT("RenderingThread") : IsInGameThread() ? TEXT("GameThread") : TEXT("Parallel") ]
535 Если (PersistentState.LocalBreadcrumb)
537   Вызывает PersistentState.LocalBreadcrumb->WriteCrashData(Writer, ThreadName)
```

<a id="sym-1514036"></a>

## FRHICommandListExecutor::FTaskPipe::FTask::FTask

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 563 · function

```
FRHICommandListExecutor::FTaskPipe::FTask::FTask(ENamedThreads::Type NamedThread,FGraphEventArray && Prereqs,FFunc && Lambda)
```

AST · строки 563–575

```
564 Инициализирует — : Lambda (MoveTemp(Lambda)) , Prereqs (MoveTemp(Prereqs)) , LogicalThread(NamedThread) , ActualThread (NamedThread)
569 Если (GIsRunningRHIInTaskThread_InternalUseOnly && NamedThread == ENamedThreads::RHIThread)
573   Записывает в ActualThread значение ENamedThreads::AnyHiPriThreadNormalTask
```

<a id="sym-1514037"></a>

## FRHICommandListExecutor::FTaskPipe::FTask::Release

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 577 · function

```
void FRHICommandListExecutor::FTaskPipe::FTask::Release()
```

AST · строки 577–583

```
579 Если (RefCount.fetch_sub(1) == 1)
581   Операция — delete this
```

<a id="sym-1514038"></a>

## FRHICommandListExecutor::FTaskPipe::FTask::ExtendTask

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 585 · function

```
void FRHICommandListExecutor::FTaskPipe::FTask::ExtendTask(FGraphEventArray && NewPrereqs,FFunc && NewLambda)
```

AST · строки 585–592

```
587 Вызывает check(!bExtended)
588 Записывает в Prereqs значение MoveTemp(NewPrereqs)
589 Записывает в Lambda значение MoveTemp(NewLambda)
591 Записывает в bExtended значение true
```

<a id="sym-1514039"></a>

## FRHICommandListExecutor::FTaskPipe::FTask::operator new

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 597 · function

```
void * FRHICommandListExecutor::FTaskPipe::FTask::operator new(size_t Size)
```

AST · строки 597–607

```
599 Вызывает check(Size == sizeof(FTask))
601 Объявляет — void* Memory = MemoryPool.Pop();
602 Если (!Memory)
604   Записывает в Memory значение FMemory::Malloc(sizeof(FTask), alignof(FTask))
606 Возвращает Memory
```

<a id="sym-1514040"></a>

## FRHICommandListExecutor::FTaskPipe::FTask::operator delete

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 609 · function

```
void FRHICommandListExecutor::FTaskPipe::FTask::operator delete(void * Pointer)
```

Передаёт управление MemoryPool.Push с аргументами Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает MemoryPool.Push(Pointer)
```

<a id="sym-1514041"></a>

## FRHICommandListExecutor::FTaskPipe::LaunchTask

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 617 · function

```
FGraphEventRef FRHICommandListExecutor::FTaskPipe::LaunchTask(FTask * Task) const
```

Границы Ctags · строки 617–633

```
621 Объявляет — FGraphEventArray Prereqs = MoveTemp(Task->Prereqs);
623 Возвращает FFunctionGraphTask::CreateAndDispatchWhenReady( [this, Task](ENamedThreads::Type NamedThread, FGraphEventRef const& CurrentEvent) mutable { check(NamedThread == Task->ActualThread); Execute(Task, CurrentEvent); } , QUICK_USE_CYCLE_STAT(RHITaskPipe, STATGROUP_TaskGraphTasks) , &Prereqs , Task->ActualThread )
```

<a id="sym-1514042"></a>

## FRHICommandListExecutor::FTaskPipe::LaunchTask::__anonb5d717e30602

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 625 · function

```
FRHICommandListExecutor::FTaskPipe::LaunchTask::__anonb5d717e30602(ENamedThreads::Type NamedThread, FGraphEventRef const& CurrentEvent)
```

Лямбда AST · строки 625–628

```
624 Захват лямбды — [this, Task]
626 Вызывает check(NamedThread == Task->ActualThread)
627 Вызывает Execute(Task, CurrentEvent)
```

<a id="sym-1514043"></a>

## FRHICommandListExecutor::FTaskPipe::Enqueue

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 635 · function

```
void FRHICommandListExecutor::FTaskPipe::Enqueue(ENamedThreads::Type NamedThread,FGraphEventArray && Prereqs,FTaskPipe::FFunc && Lambda)
```

Границы Ctags · строки 635–673

```
637 Если (LastThread != NamedThread)
640   Вызывает Close()
641   Записывает в LastThread значение NamedThread
644 Объявляет — FTask* Existing = Current;
645 Записывает в Current значение new FTask(NamedThread, MoveTemp(Prereqs), MoveTemp(Lambda))
648 Если (Existing)
650   Объявляет — FTask* Expected = nullptr;
651   Если (Existing->Next.compare_exchange_strong(Expected, Current))
654     Вызывает check(Expected == nullptr)
655     Вызывает Existing->Release()
657     Завершает вызов без значения
659   Иначе
661     Вызывает check(Expected == Existing)
662     Вызывает Existing->Release()
666 Если (LastEvent)
668   Вызывает Current->Prereqs.Add(LastEvent)
672 Записывает в LastEvent значение LaunchTask(Current)
```

<a id="sym-1514044"></a>

## FRHICommandListExecutor::FTaskPipe::Close

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 675 · function

```
FGraphEventRef FRHICommandListExecutor::FTaskPipe::Close()
```

Границы Ctags · строки 675–687

```
679 Если (Current)
681   Вызывает Current->Release()
682   Записывает в Current значение nullptr
686 Возвращает LastEvent
```

<a id="sym-1514045"></a>

## FRHICommandListExecutor::FTaskPipe::Execute

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 689 · function

```
void FRHICommandListExecutor::FTaskPipe::Execute(FTask * Task,FGraphEventRef const & CurrentEvent) const
```

Границы Ctags · строки 689–774

```
691 Операция — struct FParallelThreadScope { FTaskTagScope TaskTag; FParallelThreadScope() : TaskTag(ETaskTag::EParallelRhiThread) {} }
699 Операция — struct FRHIThreadScope { // This lock is used to implement StallRHIThread() FScopeLock StallCSLock; TOptional<FTaskTagScope> TaskTag; // Task threads acting as the RHI thread must take ownership of the RHI before calling platform APIs. TOptional<FScopedRHIThreadOwnership> ThreadOwnershipScope; FRHIThreadScope() : StallCSLock(&GRHIThreadOnTasksCritical) { if (GIsRunningRHIInTaskThread_InternalUseOnly) { // Task threads must take ownership of the RHI before calling platform APIs. TaskTag.Emplace(ETaskTag::ERhiThread); ThreadOwnershipScope.Emplace(true); } } }
721 Объявляет — TVariant<FEmptyVariantState, FParallelThreadScope, FRHIThreadScope> ThreadScope;
722 Если (Task->LogicalThread == ENamedThreads::RHIThread)
724   Вызывает ThreadScope.Emplace<FRHIThreadScope>()
726 Иначе
726   Если (Task->LogicalThread != ENamedThreads::GetRenderThread_Local())
728     Вызывает ThreadScope.Emplace<FParallelThreadScope>()
731 Операция — Restart: // Prereqs will be empty if we used the TaskGraph to await them. if (Task->Prereqs.Num()) { // We'll only get here for chained tasks that haven't been processed by the TaskGraph. for (FGraphEventRef& Event : Task->Prereqs) { if (Event && !Event->IsComplete()) { // There is at least one unresolved prerequisite. // Break from the loop and add a new task to continue once the prereqs are resolved. FGraphEventRef NewEvent = LaunchTask(Task); // Extend the lifetime of the current task event. CurrentEvent->DontCompleteUntil(NewEvent); return; } } }
752 Записывает в Task->bExtended значение false
753 Вызывает Task->Lambda(*Task)
755 Если (Task->bExtended)
757   Переходит к метке — goto Restart;
761 Объявляет — FTask* Expected = nullptr;
762 Объявляет — bool bClosed = Task->Next.compare_exchange_strong(Expected, Task);
763 Вызывает Task->Release()
765 Если (!bClosed)
768   Вызывает check(Expected != nullptr && Expected != Task)
769   Записывает в Task значение Expected
772   Переходит к метке — goto Restart;
```

<a id="sym-1514046"></a>

## FRHICommandListExecutor::FTaskPipe::Execute::FParallelThreadScope::FParallelThreadScope

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 694 · function

```
FRHICommandListExecutor::FTaskPipe::Execute::FParallelThreadScope::FParallelThreadScope()
```

AST · строки 694–696

```
695 Инициализирует — : TaskTag(ETaskTag::EParallelRhiThread)
696 Пустое тело функции.
```

<a id="sym-1514047"></a>

## FRHICommandListExecutor::FTaskPipe::Execute::FRHIThreadScope::FRHIThreadScope

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 709 · function

```
FRHICommandListExecutor::FTaskPipe::Execute::FRHIThreadScope::FRHIThreadScope()
```

AST · строки 709–718

```
710 Инициализирует — : StallCSLock(&GRHIThreadOnTasksCritical)
712 Если (GIsRunningRHIInTaskThread_InternalUseOnly)
715   Вызывает TaskTag.Emplace(ETaskTag::ERhiThread)
716   Вызывает ThreadOwnershipScope.Emplace(true)
```

<a id="sym-1514048"></a>

## FRHICommandListExecutor::AllowParallel

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 776 · function

```
bool FRHICommandListExecutor::AllowParallel() const
```

AST · строки 776–779

```
778 Возвращает !Bypass() && IsRunningRHIInSeparateThread()
```

<a id="sym-1514049"></a>

## FRHICommandListExecutor::AddNextDispatchPrerequisite

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 781 · function

```
void FRHICommandListExecutor::AddNextDispatchPrerequisite(FGraphEventRef Prereq)
```

AST · строки 781–785

```
783 Вызывает check(IsInRenderingThread())
784 Вызывает NextDispatchTaskPrerequisites.Add(MoveTemp(Prereq))
```

<a id="sym-1514050"></a>

## FRHICommandListExecutor::EnqueueDispatchTask

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 787 · function

```
void FRHICommandListExecutor::EnqueueDispatchTask(FGraphEventArray && Prereqs,FTaskPipe::FFunc && Lambda)
```

AST · строки 787–799

```
789 Вызывает check(IsInRenderingThread())
791 Объявляет — ENamedThreads::Type NamedThread = !AllowParallel() ? ENamedThreads::GetRenderThread_Local() : ENamedThreads::AnyHiPriThreadHiPriTask;
796 Вызывает NextDispatchTaskPrerequisites.Append(MoveTemp(Prereqs))
798 Вызывает DispatchPipe.Enqueue(NamedThread, MoveTemp(NextDispatchTaskPrerequisites), MoveTemp(Lambda))
```

<a id="sym-1514051"></a>

## FRHICommandListExecutor::FTranslateState::EnqueueTranslateTask

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 801 · function

```
FRHICommandListExecutor::FTaskPipe * FRHICommandListExecutor::FTranslateState::EnqueueTranslateTask(FGraphEventArray && Prereqs,FTaskPipe::FFunc && Lambda)
```

Границы Ctags · строки 801–825

```
805 Объявляет — ENamedThreads::Type NamedThread = ENamedThreads::AnyHiPriThreadHiPriTask;
806 Объявляет — FTaskPipe* Pipe = &TranslatePipe;
808 Если (!GRHICommandList.AllowParallel())
810   Записывает в NamedThread значение ENamedThreads::GetRenderThread_Local()
811   Записывает в Pipe значение bAllowParallelTranslate ? &GRHICommandList.SingleTranslatePipe : &GRHICommandList.SubmitPipe
815 Иначе
815   Если (!bParallel)
817     Записывает в NamedThread значение ENamedThreads::RHIThread
818     Записывает в Pipe значение bAllowParallelTranslate ? &GRHICommandList.SingleTranslatePipe : &GRHICommandList.SubmitPipe
823 Вызывает Pipe->Enqueue(NamedThread, MoveTemp(Prereqs), MoveTemp(Lambda))
824 Возвращает Pipe
```

<a id="sym-1514052"></a>

## FRHICommandListExecutor::EnqueueSubmitTask

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 827 · function

```
void FRHICommandListExecutor::EnqueueSubmitTask(FGraphEventArray && Prereqs,FTaskPipe::FFunc && Lambda)
```

AST · строки 827–836

```
831 Объявляет — ENamedThreads::Type NamedThread = !AllowParallel() ? ENamedThreads::GetRenderThread_Local() : ENamedThreads::RHIThread;
835 Вызывает SubmitPipe.Enqueue(NamedThread, MoveTemp(Prereqs), MoveTemp(Lambda))
```

<a id="sym-1514053"></a>

## FRHICommandListExecutor::FTranslateState::FTranslateState

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 842 · function

```
FRHICommandListExecutor::FTranslateState::FTranslateState(const FSubmitState & SubmitState,FRHICommandListBase * FirstCmdList)
```

Границы Ctags · строки 842–847

```
846 Пустое тело функции.
```

<a id="sym-1514054"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_ProcessCommandList

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 849 · function

```
void FRHICommandListExecutor::FSubmitState::Dispatch_ProcessCommandList(FRHICommandListBase * CmdList)
```

Границы Ctags · строки 849–969

```
851 Вызывает SCOPED_NAMED_EVENT(RHI_Dispatch, FColor::Yellow)
853 Вызывает check(CmdList->DispatchEvent->IsComplete())
854 Вызывает Dispatch_PrepareBreadcrumbs(CmdList)
856 Записывает в CmdList->bAllowParallelTranslate значение bAllowParallelTranslate
863 Если (TranslateJobs.Current)
865   Объявляет — bool bShouldSplitParallel = bAllowSingleParallelCombine ? TranslateJobs.Current->bParallel && !CmdList->AllowParallelTranslate() // Only start a new translate job if we were parallel, but the new command list requires single thread. : TranslateJobs.Current->bParallel != CmdList->AllowParallelTranslate();
869   Объявляет — bool bShouldSplitForThreshold = MaxCommandsPerTranslate < 0 ? true : MaxCommandsPerTranslate == 0 ? false : (TranslateJobs.Current->NumCommands + CmdList->NumCommands) > uint32(MaxCommandsPerTranslate);
873   Объявляет — bool bShouldSplitForParentChild = CmdList->IsSubCommandList() != TranslateJobs.Current->bUsingSubCmdLists;
875   Если (bShouldSplitParallel || bShouldSplitForThreshold || bShouldSplitForParentChild)
881     Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::SplitTranslateJob(TranslateJobs.Current, *CmdList, bShouldSplitParallel, bShouldSplitForThreshold, bShouldSplitForParentChild))
883     Объявляет — bool bAddChildWait = TranslateJobs.Current->bUsingSubCmdLists && GRHIGlobals.ParallelRenderPasses.ParentWaitForChildTranslate;
884     Объявляет — bool bAddParentWait = !TranslateJobs.Current->bUsingSubCmdLists && CmdList->IsSubCommandList() && GRHIGlobals.ParallelRenderPasses.ChildWaitForParentBegin;
886     Объявляет — FGraphEventRef Event = Dispatch_CloseTranslateChain(false, 0);
887     Если (bAddChildWait)
889       Вызывает ChildGraphEvents.Add(Event)
891     Иначе
891       Если (bAddParentWait)
893         Записывает в BeginGraphEvent значение Event
902 Если (!TranslateJobs.Current)
904   Записывает в TranslateJobs.Current значение TranslateJobs.All.Emplace_GetRef(MakeUnique<FTranslateState>(*this, CmdList)).Get()
907 Вызывает check(TranslateJobs.Current->bShouldFinalize)
908 Записывает в TranslateJobs.Current->bShouldFinalize значение !(GRHIGlobals.ParallelRenderPasses.ParentWaitForChildTranslate && CmdList->ParallelRenderPassBegin.IsValid())
909 Обновляет TranslateJobs.Current->NumCommands операцией += с CmdList->NumCommands
912 Объявляет — FGraphEventArray Prereqs;
913 Если (!CmdList->AllowParallelTranslate())
916   Записывает в Prereqs значение MoveTemp(TranslateJobs.Events)
920 Если (CmdList->ParallelRenderPassEnd.IsValid())
922   Если (GRHIGlobals.ParallelRenderPasses.ParentWaitForChildTranslate)
924     Записывает в Prereqs значение TranslateJobs.Events
926     Вызывает Prereqs.Add(BeginGraphEvent)
927     Вызывает Prereqs.Append(ChildGraphEvents)
930   Вызывает ChildGraphEvents.Empty()
931   Записывает в BeginGraphEvent значение nullptr
933 Иначе
933   Если (CmdList->IsSubCommandList() && GRHIGlobals.ParallelRenderPasses.ChildWaitForParentBegin)
936     Записывает в Prereqs значение TranslateJobs.Events
937     Вызывает Prereqs.Add(BeginGraphEvent)
941 Вызывает Prereqs.Add(GRHICommandList.LastMutate)
943 Если (CmdList->LastLockFenceCommand)
945   Вызывает check(CmdList->LastLockFenceCommand->Fence)
946   Записывает в GRHICommandList.LastMutate значение CmdList->LastLockFenceCommand->Fence
949 Если (!GRHIGlobals.SupportsConcurrentTranslateAndSubmit)
959   Вызывает Prereqs.Add(GRHICommandList.LastClose)
962 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::DispatchCommandList(TranslateJobs.Current, *CmdList))
964 Вызывает TranslateJobs.Current->EnqueueTranslateTask(MoveTemp(Prereqs), [TranslateJob = TranslateJobs.Current, CmdList](FTaskPipe::ITask&) { TranslateJob->Translate_ExecuteCommandList(CmdList); })
```

<a id="sym-1514055"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_ProcessCommandList::__anonb5d717e30702

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 966 · function

```
FRHICommandListExecutor::FSubmitState::Dispatch_ProcessCommandList::__anonb5d717e30702(FTaskPipe::ITask&)
```

Лямбда AST · строки 966–968

```
965 Захват лямбды — [TranslateJob = TranslateJobs.Current, CmdList]
967 Вызывает TranslateJob->Translate_ExecuteCommandList(CmdList)
```

<a id="sym-1514056"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 971 · function

```
FGraphEventRef FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain(bool bLastChainInSubmission,uint32 RTSubmissionID)
```

Границы Ctags · строки 971–1063

```
974 Объявляет — FTaskPipe* TranslatePipe = TranslateJobs.Current->EnqueueTranslateTask({}, [Job = TranslateJobs.Current](FTaskPipe::ITask&) { Job->Translate_CloseChain(); });
980 Объявляет — FGraphEventRef TranslateEvent {};
981 Если (TranslatePipe == &GRHICommandList.SubmitPipe)
986 Иначе
990   Записывает в TranslateEvent значение TranslatePipe->Close()
992   Записывает в TranslateJobs.Current->TranslateEvent значение TranslateEvent
993   Вызывает TranslateJobs.Events.Add(TranslateEvent)
998 Объявляет — bool bStartTask = false;
999 Если (!TranslateJobs.First)
1001   Вызывает check(!TranslateJobs.Previous)
1002   Записывает в TranslateJobs.First значение TranslateJobs.Current
1003   Записывает в bStartTask значение true
1005 Иначе
1007   Вызывает check(TranslateJobs.Previous)
1010   Объявляет — FTranslateState* Expected = nullptr;
1011   Если (TranslateJobs.Previous->Next.compare_exchange_strong(Expected, TranslateJobs.Current))
1014     Вызывает check(Expected == nullptr)
1016   Иначе
1022     Вызывает check(Expected == TranslateJobs.Previous)
1024     Записывает в TranslateJobs.First значение TranslateJobs.Current
1025     Записывает в bStartTask значение true
1029 Ветка препроцессора — #if UE_RENDER_TRACING_ENABLED
1033   Объявляет — uint64 TracingSubmissionID = !bLastChainInSubmission ? static_cast<uint64>(reinterpret_cast<uintptr_t>(TranslateJobs.Current)) : (static_cast<uint64>(RTSubmissionID) << 32) | 0x01;
1036   Ветка препроцессора — #else
1037     Объявляет — uint64 TracingSubmissionID = 0;
1040 Записывает в TranslateJobs.Previous значение TranslateJobs.Current
1041 Записывает в TranslateJobs.Current значение nullptr
1050 Если (bBatchSubmissions ? bLastChainInSubmission : bStartTask)
1052   Вызывает check(TranslateJobs.First)
1055   Вызывает GRHICommandList.EnqueueSubmitTask({ TranslateEvent }, [this, FirstJob = TranslateJobs.First, TracingSubmissionID](FTaskPipe::ITask& Task) { Submit_SubmitToGPU(FirstJob, Task, TracingSubmissionID); })
1062 Возвращает TranslateEvent
```

<a id="sym-1514057"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain::__anonb5d717e30802

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 976 · function

```
FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain::__anonb5d717e30802(FTaskPipe::ITask&)
```

Лямбда AST · строки 976–978

```
975 Захват лямбды — [Job = TranslateJobs.Current]
977 Вызывает Job->Translate_CloseChain()
```

<a id="sym-1514058"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain::__anonb5d717e30902

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1057 · function

```
FRHICommandListExecutor::FSubmitState::Dispatch_CloseTranslateChain::__anonb5d717e30902(FTaskPipe::ITask& Task)
```

Лямбда AST · строки 1057–1059

```
1056 Захват лямбды — [this, FirstJob = TranslateJobs.First, TracingSubmissionID]
1058 Вызывает Submit_SubmitToGPU(FirstJob, Task, TracingSubmissionID)
```

<a id="sym-1514059"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_CloseSubmission

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1065 · function

```
void FRHICommandListExecutor::FSubmitState::Dispatch_CloseSubmission(TOptional<int64> LocalStatsFrame,uint32 RTSubmissionID)
```

Границы Ctags · строки 1065–1091

```
1067 Вызывает SCOPED_NAMED_EVENT(RHI_Dispatch_CloseSubmission, FColor::Purple)
1070 Вызывает Dispatch_CloseTranslateChain(true, RTSubmissionID)
1073 Объявляет — FSubmitState::FCloseArgs CloseArgs;
1074 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1075   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1077     Записывает в CloseArgs.GPUBreadcrumbs[Pipeline] значение GRHICommandList.Breadcrumbs.GPU[Pipeline].Current
1080 Ветка препроцессора — #if STATS
1081   Записывает в CloseArgs.StatsFrame значение LocalStatsFrame
1084 Записывает в GRHICommandList.LastClose значение CompletionEvent
1086 Вызывает GRHICommandList.EnqueueSubmitTask({}, [this, CloseArgs](FTaskPipe::ITask&) mutable { Submit_Close(CloseArgs); })
```

<a id="sym-1514060"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_CloseSubmission::__anonb5d717e30a02

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1088 · function

```
FRHICommandListExecutor::FSubmitState::Dispatch_CloseSubmission::__anonb5d717e30a02(FTaskPipe::ITask&)
```

Лямбда AST · строки 1088–1090

```
1087 Захват лямбды — [this, CloseArgs]
1089 Вызывает Submit_Close(CloseArgs)
```

<a id="sym-1514061"></a>

## FRHICommandListExecutor::FSubmitState::Dispatch_PrepareBreadcrumbs

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1093 · function

```
void FRHICommandListExecutor::FSubmitState::Dispatch_PrepareBreadcrumbs(FRHICommandListBase * CmdList)
```

Границы Ctags · строки 1093–1178

```
1095 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1096   Записывает в CmdList->CPUBreadcrumbState.bEmitBreadcrumbs значение bEmitBreadcrumbs
1099   Перебор — for (FRHIBreadcrumbNode* Node : CmdList->CPUBreadcrumbState.UnknownParentList.IterateAndUnlink())
1101     Вызывает check(Node->GetParent() == FRHIBreadcrumbNode::Sentinel)
1102     Вызывает Node->SetParent(GRHICommandList.Breadcrumbs.CPU.Current)
1106   Объявляет — FRHIBreadcrumbNode* CPUFirst = GRHICommandList.Breadcrumbs.CPU.Current;
1107   Вызывает check(CPUFirst != FRHIBreadcrumbNode::Sentinel)
1108   Если (CPUFirst)
1110     Вызывает CmdList->BreadcrumbAllocatorRefs.AddUnique(CPUFirst->Allocator)
1113   Объявляет — TRHIPipelineArray<FRHIBreadcrumbNode*> GPUFirst;
1114   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1116     Объявляет — FRHIBreadcrumbNode* Node = GRHICommandList.Breadcrumbs.GPU[Pipeline].Current;
1117     Вызывает check(Node != FRHIBreadcrumbNode::Sentinel)
1119     Записывает в GPUFirst[Pipeline] значение Node
1121     Если (Node)
1123       Вызывает CmdList->BreadcrumbAllocatorRefs.AddUnique(Node->Allocator)
1128   Цикл — for (FRHICommandListBase::FActivatePipelineCommand* Command = CmdList->ActivatePipelineCommands.First; Command; Command = Command->Next)
1130     Если (Command->Target == FRHIBreadcrumbNode::Sentinel)
1132       Записывает в Command->Target значение GRHICommandList.Breadcrumbs.CPU.Current
1134     Иначе
1136       Записывает в GRHICommandList.Breadcrumbs.CPU.Current значение Command->Target
1139     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(Command->Pipelines))
1141       Записывает в GRHICommandList.Breadcrumbs.GPU[Pipeline].Current значение GRHICommandList.Breadcrumbs.CPU.Current
1145   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1147     Если (CmdList->GPUBreadcrumbState[Pipeline].Latest.IsSet())
1150       Объявляет — FRHIBreadcrumbNode* Node = CmdList->GPUBreadcrumbState[Pipeline].Latest.GetValue();
1151       Если (Node != FRHIBreadcrumbNode::Sentinel)
1153         Записывает в GRHICommandList.Breadcrumbs.GPU[Pipeline].Current значение Node
1155       Иначе
1157         Записывает в GRHICommandList.Breadcrumbs.GPU[Pipeline].Current значение GPUFirst[Pipeline]
1162     Записывает в CmdList->GPUBreadcrumbState[Pipeline].Current значение GPUFirst[Pipeline]
1165   Если (CmdList->CPUBreadcrumbState.Current != FRHIBreadcrumbNode::Sentinel)
1167     Записывает в GRHICommandList.Breadcrumbs.CPU.Current значение CmdList->CPUBreadcrumbState.Current
1169   Иначе
1171     Записывает в GRHICommandList.Breadcrumbs.CPU.Current значение CPUFirst
1175   Записывает в CmdList->CPUBreadcrumbState.Current значение CPUFirst
1176   Записывает в CmdList->PersistentState.LocalBreadcrumb значение CPUFirst
```

<a id="sym-1514062"></a>

## FRHICommandListExecutor::FTranslateState::Translate_ExecuteCommandList

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1184 · function

```
void FRHICommandListExecutor::FTranslateState::Translate_ExecuteCommandList(FRHICommandListBase * CmdList)
```

Границы Ctags · строки 1184–1273

```
1186 Вызывает SCOPED_NAMED_EVENT(RHI_Translate, FColor::Orange)
1188 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::BeginTranslateCommandList(this, *CmdList))
1190 Если (CmdList->ParallelRenderPassEnd)
1194   Ветка препроцессора — #if DO_CHECK
1195     Вызывает check(!CmdList->UploadContext)
1196     Перебор — for (auto const& Context : CmdList->Contexts)
1198       Вызывает check(!Context)
1202   Записывает в CmdList->Contexts значение CmdList->ParallelRenderPassEnd->Contexts
1203   Записывает в CmdList->UploadContext значение CmdList->ParallelRenderPassEnd->UploadContext
1205 Иначе
1208   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1210     Если (!CmdList->Contexts[Pipeline])
1212       Записывает в CmdList->Contexts[Pipeline] значение PipelineStates[Pipeline].Context
1216   Если (!CmdList->UploadContext)
1218     Записывает в CmdList->UploadContext значение UploadContext
1222 Записывает в CmdList->ActivePipelines значение ERHIPipeline::None
1224 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1226   Вызывает FRHIBreadcrumbNode::WalkIn(CmdList->CPUBreadcrumbState.Current)
1231 Вызывает CmdList->Execute()
1233 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1235   Вызывает FRHIBreadcrumbNode::WalkOut(CmdList->CPUBreadcrumbState.Current)
1239 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1241   Объявляет — auto& TranslateContext = PipelineStates[Pipeline].Context;
1242   Вызывает check(!TranslateContext || TranslateContext == CmdList->Contexts[Pipeline])
1244   Если (!TranslateContext)
1246     Записывает в TranslateContext значение CmdList->Contexts[Pipeline]
1249   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1251     Объявляет — auto& CmdListState = CmdList->GPUBreadcrumbState[Pipeline];
1252     Объявляет — auto& TranslateState = PipelineStates[Pipeline];
1253     Вызывает TranslateState.Range.InsertAfter(CmdListState.Range, TranslateState.Range.Last, Pipeline)
1257 Записывает в UploadContext значение CmdList->UploadContext
1259 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1260   Вызывает BreadcrumbAllocatorRefs.Append(MoveTemp(CmdList->BreadcrumbAllocatorRefs))
1263 Если (CmdList->ParallelRenderPassBegin && !bShouldFinalize)
1266   Записывает в CmdList->ParallelRenderPassBegin->UploadContext значение CmdList->UploadContext
1267   Записывает в CmdList->ParallelRenderPassBegin->Contexts значение CmdList->Contexts
1270 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::EndTranslateCommandList(*CmdList))
1272 Операция — delete CmdList
```

<a id="sym-1514063"></a>

## FRHICommandListExecutor::FTranslateState::Translate_CloseChain

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1275 · function

```
void FRHICommandListExecutor::FTranslateState::Translate_CloseChain()
```

Границы Ctags · строки 1275–1301

```
1277 Вызывает SCOPED_NAMED_EVENT(RHI_CloseChain, FColor::Magenta)
1279 Объявляет — FDynamicRHI::FRHICloseTranslateChainArgs CloseChainArgs;
1280 Записывает в CloseChainArgs.UploadContext значение UploadContext
1281 Записывает в CloseChainArgs.bShouldFinalize значение bShouldFinalize
1283 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1285   Объявляет — FPipelineState& State = PipelineStates[Pipeline];
1286   Записывает в CloseChainArgs.Contexts[Pipeline] значение State.Context
1288   Если (bUsingSubCmdLists && Pipeline == ERHIPipeline::Graphics && !GRHIGlobals.ParallelRenderPasses.UsesCustomContexts)
1290     Вызывает check(bShouldFinalize)
1291     Вызывает static_cast<IRHICommandContext*>(State.Context)->RHIEndRenderPass()
1295 Если (GDynamicRHI)
1297   Записывает в FinalizedCommandLists значение GDynamicRHI->RHICloseTranslateChain(MoveTemp(CloseChainArgs))
1299   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::FinalizeTranslateJob(this, bParallel, bUsingSubCmdLists))
```

<a id="sym-1514064"></a>

## FRHICommandListExecutor::FSubmitState::Submit_SubmitToGPU

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1307 · function

```
void FRHICommandListExecutor::FSubmitState::Submit_SubmitToGPU(FTranslateState * First,FTaskPipe::ITask & Task,uint64 TracingSubmissionID)
```

Границы Ctags · строки 1307–1412

```
1309 Вызывает SCOPED_NAMED_EVENT(RHI_SubmitToGPU, FColor::Purple)
1313 Объявляет — TArray<IRHIPlatformCommandList*> CommandLists;
1315 Ветка препроцессора — #if UE_RENDER_TRACING_ENABLED
1316   Объявляет — TArray<void*, TInlineAllocator<32>> TranslateJobIDs;
1319 Объявляет — FTranslateState* Current = First;
1320 Цикл с условием — while (true)
1322   Если (Current->TranslateEvent && !Current->TranslateEvent->IsComplete())
1326     Вызывает Task.ExtendTask({ Current->TranslateEvent },[this, First = Current](FTaskPipe::ITask& Task) { SCOPED_NAMED_EVENT(RHI_ExtendedSubmit, FColor::Orange); // We can compute this value even when tracing is disabled since it's free. uint64 TracingSubmissionID = static_cast<uint64>(reinterpret_cast<uintptr_t>(First)); Submit_SubmitToGPU(First, Task, TracingSubmissionID); })
1333     Выходит из ближайшего цикла или switch — break;
1337   Если (Current->FinalizedCommandLists.UploadCommandList)
1339     Вызывает CommandLists.Add(Current->FinalizedCommandLists.UploadCommandList)
1343   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1345     Если (IRHIPlatformCommandList* CommandList = Current->FinalizedCommandLists.CommandLists[Pipeline])
1347       Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1348         Объявляет — FRHIBreadcrumbRange& BreadcrumbRange = Current->PipelineStates[Pipeline].Range;
1349         Записывает в CommandList->BreadcrumbAllocators значение Current->BreadcrumbAllocatorRefs
1351         Объявляет — auto& Allocators = CommandList->BreadcrumbAllocators;
1353         Объявляет — auto& GlobalLast = GRHICommandList.Breadcrumbs.GPU[Pipeline].Last;
1355         Если (GlobalLast)
1357           Объявляет — FRHIBreadcrumbNode*& GlobalNext = GlobalLast->GetNextPtr(Pipeline);
1358           Вызывает check(!GlobalNext)
1359           Записывает в GlobalNext значение BreadcrumbRange.First
1362         Объявляет — FRHIBreadcrumbRange Range{};
1363         Записывает в Range.First значение GlobalLast ? GlobalLast.Get() : BreadcrumbRange.First
1364         Если (Range.First)
1364           Вызывает Allocators.AddUnique(Range.First->Allocator)
1367         Если (BreadcrumbRange.Last)
1369           Записывает в GlobalLast значение BreadcrumbRange.Last
1372         Записывает в Range.Last значение GlobalLast ? GlobalLast.Get() : Range.First
1373         Если (Range.Last)
1373           Вызывает Allocators.AddUnique(Range.Last->Allocator)
1375         Записывает в CommandList->BreadcrumbRange значение Range
1378       Вызывает CommandLists.Add(CommandList)
1382   Ветка препроцессора — #if UE_RENDER_TRACING_ENABLED
1383     Вызывает TranslateJobIDs.Add(Current)
1388   Объявляет — FTranslateState* Expected = nullptr;
1389   Если (Current->Next.compare_exchange_strong(Expected, Current))
1392     Выходит из ближайшего цикла или switch — break;
1395   Записывает в Current значение Expected
1398 Ветка препроцессора — #if UE_RENDER_TRACING_ENABLED
1399   Если (!TranslateJobIDs.IsEmpty())
1401     Вызывает RenderTracing::SubmitTranslateJobs(TranslateJobIDs, TracingSubmissionID)
1408 Если (GDynamicRHI)
1410   Вызывает GDynamicRHI->RHISubmitCommandLists({ MoveTemp(CommandLists) })
```

<a id="sym-1514065"></a>

## FRHICommandListExecutor::FSubmitState::Submit_SubmitToGPU::__anonb5d717e30b02

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1327 · function

```
FRHICommandListExecutor::FSubmitState::Submit_SubmitToGPU::__anonb5d717e30b02(FTaskPipe::ITask& Task)
```

Лямбда AST · строки 1327–1332

```
1326 Захват лямбды — [this, First = Current]
1328 Вызывает SCOPED_NAMED_EVENT(RHI_ExtendedSubmit, FColor::Orange)
1330 Объявляет — uint64 TracingSubmissionID = static_cast<uint64>(reinterpret_cast<uintptr_t>(First));
1331 Вызывает Submit_SubmitToGPU(First, Task, TracingSubmissionID)
```

<a id="sym-1514066"></a>

## FRHICommandListExecutor::FSubmitState::Submit_Close

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1414 · function

```
void FRHICommandListExecutor::FSubmitState::Submit_Close(const FCloseArgs & Args)
```

Границы Ctags с фрагментами · строки 1414–1464

```
1416 Вызывает SCOPED_NAMED_EVENT(RHI_SubmitClose, FColor::Red)
1419 Вызывает SCOPED_NAMED_EVENT(DeleteRHIResources, FColor::Red)
1420 Цикл с условием — while (true)
1423   Если (EnumHasAllFlags(SubmitFlags, ERHISubmitFlags::FlushRHIThread | ERHISubmitFlags::DeleteResources))
1425     Вызывает FRHIResource::GatherResourcesToDelete(ResourcesToDelete, bIncludeExtendedLifetimeResources)
1428   Если (!ResourcesToDelete.IsEmpty())
1430     Вызывает FRHIResource::DeleteResources(ResourcesToDelete)
1431     Вызывает ResourcesToDelete.Reset()
1433   Иначе
1435     Выходит из ближайшего цикла или switch — break;
1440 Если (GDynamicRHI && EnumHasAllFlags(SubmitFlags, ERHISubmitFlags::DeleteResources))
1442   Вызывает GDynamicRHI->RHIProcessDeleteQueue()
1445 Если (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::EndFrame))
1447   Объявляет — FRHIEndFrameArgs EndFrameArgs { .FrameNumber = GRHICommandList.FrameNumber++, #if WITH_RHI_BREADCRUMBS .GPUBreadcrumbs = Args.GPUBreadcrumbs, #endif #if STATS .StatsFrame = Args.StatsFrame, #endif .bProfileNextFrame = EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::ProfileNextFrame) };
1459   Вызывает GDynamicRHI->RHIEndFrame(EndFrameArgs)
1462 Вызывает CompletionEvent->DispatchSubsequents()
1463 Операция — delete this
```

<a id="sym-1514067"></a>

## FRHICommandListExecutor::Submit

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1470 · function

```
FGraphEventRef FRHICommandListExecutor::Submit(TConstArrayView<FRHICommandListBase * > AdditionalCommandLists,ERHISubmitFlags SubmitFlags)
```

Границы Ctags · строки 1470–1687

```
1472 Вызывает check(IsInRenderingThread())
1473 Вызывает SCOPED_NAMED_EVENT(RHICmdList_Submit, FColor::Green)
1475 Если (Bypass())
1479   Вызывает EnumAddFlags(SubmitFlags, ERHISubmitFlags::SubmitToGPU)
1484 Объявляет — FRHICommandListBase* ImmCmdList;
1486 Вызывает SCOPE_CYCLE_COUNTER(STAT_ImmedCmdListExecuteTime)
1487 Вызывает INC_MEMORY_STAT_BY(STAT_ImmedCmdListMemory, CommandListImmediate.GetUsedMemory())
1488 Вызывает INC_DWORD_STAT_BY(STAT_ImmedCmdListCount, CommandListImmediate.NumCommands)
1490 Объявляет — FRHIGPUMask Temp = CommandListImmediate.PersistentState.CurrentGPUMask;
1493 Записывает в ImmCmdList значение new FRHICommandListBase(MoveTemp(static_cast<FRHICommandListBase&>(CommandListImmediate)))
1495 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::CommandListDetach(CommandListImmediate, *ImmCmdList, true))
1501 Вызывает static_cast<FRHICommandListBase&>(CommandListImmediate).~FRHICommandListBase()
1502 Операция — new (&CommandListImmediate) FRHICommandListBase(ImmCmdList->PersistentState)
1507 Записывает в CommandListImmediate.PersistentState.InitialGPUMask значение Temp
1509 Вызывает ImmCmdList->FinishRecording()
1512 Объявляет — TArray<FRHICommandListBase*> AllCmdLists;
1513 Объявляет — auto ConsumeCmdList = [&](auto& Recurse, FRHICommandListBase* CmdList) -> void { for (FRHICommandListBase* AttachedCmdList : CmdList->AttachedCmdLists) { Recurse(Recurse, AttachedCmdList); } AllCmdLists.Add(CmdList); };
1523 Вызывает ConsumeCmdList(ConsumeCmdList, ImmCmdList)
1524 Перебор — for (FRHICommandListBase* CmdList : AdditionalCommandLists)
1526   Вызывает ConsumeCmdList(ConsumeCmdList, CmdList)
1529 Ветка препроцессора — #if UE_RENDER_TRACING_ENABLED
1530   Объявляет — const uint32 RTSubmissionID = RenderTracing::SubmitCommandLists(AllCmdLists, SubmitFlags);
1531   Ветка препроцессора — #else
1532     Объявляет — const uint32 RTSubmissionID = 0;
1550 Если (!SubmitState)
1552   Записывает в SubmitState значение new FSubmitState()
1553   Объявляет — FGraphEventRef NewCompletionEvent = FGraphEvent::CreateGraphEvent();
1554   Вызывает NewCompletionEvent->SetDebugName(TEXT("FRHICommandListExecutor::Submit::CompletionEvent"))
1556   Если (CompletionEvent)
1558     Вызывает NewCompletionEvent->DontCompleteUntil(CompletionEvent)
1561   Записывает в CompletionEvent значение NewCompletionEvent
1562   Записывает в SubmitState->CompletionEvent значение CompletionEvent
1564   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1565     Записывает в SubmitState->bEmitBreadcrumbs значение bEmitBreadcrumbs
1569   Если (GRHISupportsParallelRHIExecute && CVarRHICmdParallelTranslateEnable.GetValueOnRenderThread())
1571     Записывает в SubmitState->MaxCommandsPerTranslate значение CVarRHICmdParallelTranslateMaxCommandsPerTranslate.GetValueOnRenderThread()
1572     Записывает в SubmitState->bAllowSingleParallelCombine значение CVarRHICmdParallelTranslateCombineSingleAndParallel.GetValueOnRenderThread()
1573     Записывает в SubmitState->bAllowParallelTranslate значение true
1574     Записывает в SubmitState->bBatchSubmissions значение CVarRHICmdParallelTranslateBatchSubmissions.GetValueOnRenderThread()
1576   Иначе
1581     Записывает в SubmitState->MaxCommandsPerTranslate значение 0
1582     Записывает в SubmitState->bAllowSingleParallelCombine значение true
1583     Записывает в SubmitState->bAllowParallelTranslate значение false
1584     Записывает в SubmitState->bBatchSubmissions значение true
1588 Если (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::SubmitToGPU))
1590   Объявляет — extern int32 GRHIResourceLifetimeRefCount;
1591   Записывает в SubmitState->bIncludeExtendedLifetimeResources значение GRHIResourceLifetimeRefCount == 0
1592   Записывает в SubmitState->SubmitFlags значение SubmitFlags
1594   Если (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::DeleteResources))
1597     Если (!EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::FlushRHIThread))
1599       Вызывает FRHIResource::GatherResourcesToDelete(SubmitState->ResourcesToDelete, SubmitState->bIncludeExtendedLifetimeResources)
1605 Перебор — for (FRHICommandListBase* CmdList : AllCmdLists)
1610   Вызывает WaitOutstandingTasks.Add(CmdList->DispatchEvent)
1612   Объявляет — FGraphEventArray Prereqs;
1613   Вызывает Prereqs.Add(CmdList->DispatchEvent)
1615   Вызывает EnqueueDispatchTask(MoveTemp(Prereqs), [State = SubmitState, CmdList](FTaskPipe::ITask&) { State->Dispatch_ProcessCommandList(CmdList); } )
1623 Если (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::SubmitToGPU))
1625   Объявляет — TOptional<int64> LocalStatsFrame;
1626   Ветка препроцессора — #if STATS
1627     Если (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::EndFrame))
1629       Записывает в LocalStatsFrame значение UE::Stats::FStats::StatsFrameRT
1630       Вызывает UE::Stats::FStats::StatsFrameRT.Reset()
1634   Вызывает EnqueueDispatchTask({}, [this, State = SubmitState, LocalStatsFrame, RTSubmissionID](FTaskPipe::ITask&) { SCOPED_NAMED_EVENT(RHI_FinalizeSubmission, FColor::Yellow); State->Dispatch_CloseSubmission(LocalStatsFrame, RTSubmissionID); })
1641   Записывает в SubmitState значение nullptr
1645 Объявляет — bool bWaitForCompletion = (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::FlushRHIThread)) || (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::SubmitToGPU) && !AllowParallel());
1649 Если (bWaitForCompletion)
1651   Вызывает SCOPED_NAMED_EVENT(RHICmdList_FlushRHIThread, FColor::Red)
1654   Если (CompletionEvent && !CompletionEvent->IsComplete())
1656     Вызывает CSV_SCOPED_TIMING_STAT(RHITFlushes, FlushRHIThreadTotal)
1657     Вызывает SCOPE_CYCLE_COUNTER(STAT_ExplicitWaitRHIThread)
1659     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(CompletionEvent, ENamedThreads::GetRenderThread_Local())
1663   Вызывает WaitForTasks()
1666 Ветка препроцессора — #if CAN_TOGGLE_COMMAND_LIST_BYPASS
1667   Если (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::EnableBypass | ERHISubmitFlags::DisableBypass))
1669     Вызывает checkf(EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::FlushRHIThread), TEXT("Must flush the RHI thread when toggling Bypass."))
1671     Записывает в bLatchedBypass значение EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::EnableBypass)
1675 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1676   Если (EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::EnableDrawEvents | ERHISubmitFlags::DisableDrawEvents))
1678     Вызывает checkf(EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::FlushRHIThread), TEXT("Must flush the RHI thread when toggling draw events."))
1679     Вызывает checkf(Breadcrumbs.CPU.Current == nullptr, TEXT("Draw events can only be toggled where there are no breadcrumbs on the stack"))
1681     Записывает в bEmitBreadcrumbs значение EnumHasAnyFlags(SubmitFlags, ERHISubmitFlags::EnableDrawEvents)
1685 Вызывает CommandListImmediate.InitializeImmediateContexts()
1686 Возвращает CompletionEvent
```

<a id="sym-1514068"></a>

## FRHICommandListExecutor::Submit::__anonb5d717e30c02

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1514 · function

```
void FRHICommandListExecutor::Submit::__anonb5d717e30c02(auto& Recurse, FRHICommandListBase* CmdList)
```

Лямбда AST · строки 1514–1521

```
1513 Захват лямбды — [&]
1515 Перебор — for (FRHICommandListBase* AttachedCmdList : CmdList->AttachedCmdLists)
1517   Вызывает Recurse(Recurse, AttachedCmdList)
1520 Вызывает AllCmdLists.Add(CmdList)
```

<a id="sym-1514069"></a>

## FRHICommandListExecutor::Submit::__anonb5d717e30d02

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1617 · function

```
FRHICommandListExecutor::Submit::__anonb5d717e30d02(FTaskPipe::ITask&)
```

Лямбда AST · строки 1617–1619

```
1616 Захват лямбды — [State = SubmitState, CmdList]
1618 Вызывает State->Dispatch_ProcessCommandList(CmdList)
```

<a id="sym-1514070"></a>

## FRHICommandListExecutor::Submit::__anonb5d717e30e02

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1636 · function

```
FRHICommandListExecutor::Submit::__anonb5d717e30e02(FTaskPipe::ITask&)
```

Лямбда AST · строки 1636–1639

```
1635 Захват лямбды — [this, State = SubmitState, LocalStatsFrame, RTSubmissionID]
1637 Вызывает SCOPED_NAMED_EVENT(RHI_FinalizeSubmission, FColor::Yellow)
1638 Вызывает State->Dispatch_CloseSubmission(LocalStatsFrame, RTSubmissionID)
```

<a id="sym-1514071"></a>

## FRHICommandListImmediate::InitializeImmediateContexts

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1689 · function

```
void FRHICommandListImmediate::InitializeImmediateContexts()
```

AST · строки 1689–1714

```
1691 Вызывает check(Contexts[ERHIPipeline::Graphics ] == nullptr)
1692 Вызывает check(Contexts[ERHIPipeline::AsyncCompute] == nullptr)
1694 Если (Bypass())
1696   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1697     Записывает в CPUBreadcrumbState.Current значение GRHICommandList.Breadcrumbs.CPU.Current
1698     Записывает в CPUBreadcrumbState.bEmitBreadcrumbs значение GRHICommandList.bEmitBreadcrumbs
1699     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
1701       Записывает в GPUBreadcrumbState[Pipeline].Current значение GRHICommandList.Breadcrumbs.GPU[Pipeline].Current
1702       Записывает в GPUBreadcrumbState[Pipeline].Latest значение GRHICommandList.Breadcrumbs.GPU[Pipeline].Current
1709 Если (GDynamicRHI)
1712   Вызывает SwitchPipeline(ERHIPipeline::Graphics)
```

<a id="sym-1514072"></a>

## FRHICommandListImmediate::ImmediateFlush

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1716 · function

```
void FRHICommandListImmediate::ImmediateFlush(EImmediateFlushType::Type FlushType,ERHISubmitFlags SubmitFlags)
```

AST · строки 1716–1738

```
1718 Если (FlushType == EImmediateFlushType::WaitForOutstandingTasksOnly)
1720   Вызывает GRHICommandList.WaitForTasks()
1722 Иначе
1724   Если (FlushType >= EImmediateFlushType::FlushRHIThread)
1726     Вызывает EnumAddFlags(SubmitFlags, ERHISubmitFlags::FlushRHIThread)
1729   Если (FlushType >= EImmediateFlushType::FlushRHIThreadFlushResources)
1731     Вызывает EnumAddFlags(SubmitFlags, ERHISubmitFlags::DeleteResources)
1734   Вызывает EnumAddFlags(SubmitFlags, ERHISubmitFlags::SubmitToGPU)
1736   Вызывает GRHICommandList.Submit({}, SubmitFlags)
```

<a id="sym-1514073"></a>

## FRHICommandListImmediate::QueueAsyncCommandListSubmit

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1741 · function

```
void FRHICommandListImmediate::QueueAsyncCommandListSubmit(TArrayView<FQueuedCommandList> CommandLists,ETranslatePriority,int32)
```

AST · строки 1741–1751

```
1743 Объявляет — TArray<FRHICommandListBase*> BaseCmdLists;
1744 Вызывает BaseCmdLists.Reserve(CommandLists.Num())
1745 Перебор — for (auto& CmdList : CommandLists)
1747   Вызывает BaseCmdLists.Add(CmdList.CmdList)
1750 Вызывает GRHICommandList.Submit(BaseCmdLists, ERHISubmitFlags::None)
```

<a id="sym-1514074"></a>

## FRHICommandListBase::RHIThreadFence

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1753 · function

```
FGraphEventRef FRHICommandListBase::RHIThreadFence(bool bSetLockFence)
```

AST · строки 1753–1790

```
1755 Вызывает checkf(IsTopOfPipe() || Bypass(), TEXT("RHI thread fences only work when recording RHI commands (or in bypass mode)."))
1757 Если (PersistentState.CurrentFenceScope && bSetLockFence)
1759   Записывает в PersistentState.CurrentFenceScope->bFenceRequested значение true
1760   Возвращает nullptr
1763 Обновляет bUsesLockFence операцией |= с bSetLockFence
1765 Если (IsRunningRHIInSeparateThread())
1767   Объявляет — FGraphEventRef Fence = nullptr;
1768   Если (bSetLockFence && LastLockFenceCommand)
1771     Записывает в Fence значение MoveTemp(LastLockFenceCommand->Fence)
1773   Иначе
1775     Записывает в Fence значение FGraphEvent::CreateGraphEvent()
1776     Вызывает Fence->SetDebugName(TEXT("FRHICommandListBase::RHIThreadFence"))
1779   Объявляет — FRHICommandRHIThreadFence* Cmd = ALLOC_COMMAND(FRHICommandRHIThreadFence)(Fence);
1781   Если (bSetLockFence)
1783     Записывает в LastLockFenceCommand значение Cmd
1786   Возвращает Fence
1789 Возвращает nullptr
```

<a id="sym-1514075"></a>

## FRHICommandListBase::UpdateAllocationTags

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1793 · function

```
void FRHICommandListBase::UpdateAllocationTags(FRHIBuffer * Buffer)
```

AST · строки 1793–1818

```
1795 Объявляет — bool bNeedsUpdateAllocationTags = false;
1796 Вызывает LLM_IF_ENABLED(bNeedsUpdateAllocationTags=true)
1798 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
1799   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(MemAllocChannel))
1801     Записывает в bNeedsUpdateAllocationTags значение true
1805 Если (!bNeedsUpdateAllocationTags)
1807   Завершает вызов без значения
1810 Объявляет — UE::FInheritedContextBase ThreadContext;
1811 Вызывает ThreadContext.CaptureInheritedContext()
1813 Вызывает EnqueueLambda(TEXT("UpdateAllocationTags"), [Buffer, ThreadContext = MoveTemp(ThreadContext)](FRHICommandListBase& ThisRHICmdList) mutable { UE::FInheritedContextScope InheritedContextScope = ThreadContext.RestoreInheritedContext(); GDynamicRHI->RHIUpdateAllocationTags(ThisRHICmdList, Buffer); })
```

<a id="sym-1514076"></a>

## FRHICommandListBase::UpdateAllocationTags::__anonb5d717e30f02

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1814 · function

```
FRHICommandListBase::UpdateAllocationTags::__anonb5d717e30f02(FRHICommandListBase& ThisRHICmdList)
```

Лямбда AST · строки 1814–1817

```
1813 Захват лямбды — [Buffer, ThreadContext = MoveTemp(ThreadContext)]
1815 Объявляет — UE::FInheritedContextScope InheritedContextScope = ThreadContext.RestoreInheritedContext();
1816 Вызывает GDynamicRHI->RHIUpdateAllocationTags(ThisRHICmdList, Buffer)
```

<a id="sym-1514077"></a>

## FRHICommandList_RecursiveHazardous::FRHICommandList_RecursiveHazardous

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1821 · function

```
FRHICommandList_RecursiveHazardous::FRHICommandList_RecursiveHazardous(IRHICommandContext * Context)
```

AST · строки 1821–1837

```
1822 Инициализирует — : FRHICommandList(Context->RHIGetGPUMask())
1824 Записывает в ActivePipelines значение ERHIPipeline::Graphics
1825 Ветка препроцессора — #if DO_CHECK
1826   Записывает в AllowedPipelines значение ActivePipelines
1831 Записывает в GraphicsContext значение static_cast<IRHICommandContext*>(&Context->GetHighestLevelContext())
1832 Записывает в ComputeContext значение GraphicsContext
1834 Записывает в Contexts[ERHIPipeline::Graphics] значение GraphicsContext
1836 Записывает в PersistentState.bRecursive значение true
```

<a id="sym-1514078"></a>

## FRHICommandList_RecursiveHazardous::~FRHICommandList_RecursiveHazardous

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1839 · function

```
FRHICommandList_RecursiveHazardous::~FRHICommandList_RecursiveHazardous()
```

AST · строки 1839–1848

```
1842 Вызывает FinishRecording()
1844 Если (HasCommands())
1846   Вызывает Execute()
```

<a id="sym-1514079"></a>

## FRHIComputeCommandList_RecursiveHazardous::FRHIComputeCommandList_RecursiveHazardous

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1850 · function

```
FRHIComputeCommandList_RecursiveHazardous::FRHIComputeCommandList_RecursiveHazardous(IRHIComputeContext * Context)
```

AST · строки 1850–1866

```
1851 Инициализирует — : FRHIComputeCommandList(Context->RHIGetGPUMask())
1853 Записывает в ActivePipelines значение Context->GetPipeline()
1854 Вызывает check(IsSingleRHIPipeline(ActivePipelines))
1855 Ветка препроцессора — #if DO_CHECK
1856   Записывает в AllowedPipelines значение ActivePipelines
1861 Записывает в GraphicsContext значение nullptr
1862 Записывает в ComputeContext значение &Context->GetHighestLevelContext()
1863 Записывает в Contexts[ActivePipelines] значение ComputeContext
1865 Записывает в PersistentState.bRecursive значение true
```

<a id="sym-1514080"></a>

## FRHIComputeCommandList_RecursiveHazardous::~FRHIComputeCommandList_RecursiveHazardous

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1868 · function

```
FRHIComputeCommandList_RecursiveHazardous::~FRHIComputeCommandList_RecursiveHazardous()
```

AST · строки 1868–1877

```
1871 Вызывает FinishRecording()
1873 Если (HasCommands())
1875   Вызывает Execute()
```

<a id="sym-1514081"></a>

## FRHICommandListExecutor::LatchBypass

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1879 · function

```
void FRHICommandListExecutor::LatchBypass()
```

AST · строки 1879–1932

```
1881 Объявляет — ERHISubmitFlags SubmitFlags = ERHISubmitFlags::None;
1883 Ветка препроцессора — #if CAN_TOGGLE_COMMAND_LIST_BYPASS
1884   Вызывает UE_CALL_ONCE([]() { if (FParse::Param(FCommandLine::Get(), TEXT("forcerhibypass")) && CVarRHICmdBypass.GetValueOnRenderThread() == 0) { CVarRHICmdBypass->Set(1, ECVF_SetByCommandline); } else if (FParse::Param(FCommandLine::Get(), TEXT("parallelrendering")) && CVarRHICmdBypass.GetValueOnRenderThread() >= 1) { CVarRHICmdBypass->Set(0, ECVF_SetByCommandline); } })
1897   Объявляет — bool bNewBypass = (IsInGameThread() || (CVarRHICmdBypass.GetValueOnAnyThread() >= 1)) && !IsRunningRHIInSeparateThread();
1898   Если (bLatchedBypass != bNewBypass)
1900     Обновляет SubmitFlags операцией |= с bNewBypass ? ERHISubmitFlags::EnableBypass : ERHISubmitFlags::DisableBypass
1907 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1909   Объявляет — bool bNewValue = GetEmitDrawEvents();
1910   Если (bEmitBreadcrumbs != bNewValue)
1912     Обновляет SubmitFlags операцией |= с bNewValue ? ERHISubmitFlags::EnableDrawEvents : ERHISubmitFlags::DisableDrawEvents
1919 Если (SubmitFlags != ERHISubmitFlags::None)
1921   Вызывает CommandListImmediate.ImmediateFlush(EImmediateFlushType::FlushRHIThread, SubmitFlags)
1924 Если (bLatchedBypass || (!GSupportsParallelRenderingTasksWithSeparateRHIThread && IsRunningRHIInSeparateThread()))
1926   Записывает в bLatchedUseParallelAlgorithms значение false
1928 Иначе
1930   Записывает в bLatchedUseParallelAlgorithms значение FApp::ShouldUseThreadingForPerformance()
```

<a id="sym-1514082"></a>

## FRHICommandListExecutor::LatchBypass::__anonb5d717e31002

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1885 · function

```
FRHICommandListExecutor::LatchBypass::__anonb5d717e31002()
```

Лямбда AST · строки 1885–1894

```
1884 Захват лямбды — []
1886 Если (FParse::Param(FCommandLine::Get(), TEXT("forcerhibypass")) && CVarRHICmdBypass.GetValueOnRenderThread() == 0)
1888   Вызывает CVarRHICmdBypass->Set(1, ECVF_SetByCommandline)
1890 Иначе
1890   Если (FParse::Param(FCommandLine::Get(), TEXT("parallelrendering")) && CVarRHICmdBypass.GetValueOnRenderThread() >= 1)
1892     Вызывает CVarRHICmdBypass->Set(0, ECVF_SetByCommandline)
```

<a id="sym-1514083"></a>

## FRHICommandListExecutor::AreRHITasksActive

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1934 · function

```
bool FRHICommandListExecutor::AreRHITasksActive()
```

AST · строки 1934–1938

```
1936 Вызывает check(IsInRenderingThread())
1937 Возвращает GRHICommandList.CompletionEvent && !GRHICommandList.CompletionEvent->IsComplete()
```

<a id="sym-1514084"></a>

## FRHICommandListExecutor::WaitOnRHIThreadFence

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1940 · function

```
void FRHICommandListExecutor::WaitOnRHIThreadFence(FGraphEventRef & Fence)
```

AST · строки 1940–1963

```
1942 Вызывает check(IsInRenderingThread())
1945 Объявляет — UE::Stats::FThreadIdleStats::FScopeNonCriticalPath NonCriticalPathScope;
1947 Если (Fence.GetReference() && !Fence->IsComplete())
1950   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WaitOnRHIThreadFence_Dispatch)
1951   Вызывает GetImmediateCommandList().ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
1953   Вызывает check(IsRunningRHIInSeparateThread())
1954   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_WaitOnRHIThreadFence_Wait)
1955   Объявляет — ENamedThreads::Type RenderThread_Local = ENamedThreads::GetRenderThread_Local();
1956   Если (FTaskGraphInterface::Get().IsThreadProcessingTasks(RenderThread_Local))
1959     Вызывает UE_LOGF(LogRHI, Fatal, "Deadlock in WaitOnRHIThreadFence.")
1961   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(Fence, RenderThread_Local)
```

<a id="sym-1514085"></a>

## FRHICommandListExecutor::WaitForTasks

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1965 · function

```
void FRHICommandListExecutor::WaitForTasks(FGraphEventArray & OutstandingTasks)
```

AST · строки 1965–1991

```
1967 Вызывает check(IsInRenderingThread())
1969 Если (OutstandingTasks.Num())
1971   Объявляет — bool bAny = false;
1972   Цикл — for (int32 Index = 0; Index < OutstandingTasks.Num(); Index++)
1974     Если (!OutstandingTasks[Index]->IsComplete())
1976       Записывает в bAny значение true
1977       Выходит из ближайшего цикла или switch — break;
1981   Если (bAny)
1983     Вызывает SCOPE_CYCLE_COUNTER(STAT_ExplicitWait)
1984     Объявляет — ENamedThreads::Type RenderThread_Local = ENamedThreads::GetRenderThread_Local();
1985     Вызывает check(!FTaskGraphInterface::Get().IsThreadProcessingTasks(RenderThread_Local))
1986     Вызывает FTaskGraphInterface::Get().WaitUntilTasksComplete(OutstandingTasks, RenderThread_Local)
1989   Вызывает OutstandingTasks.Reset()
```

<a id="sym-1514086"></a>

## FRHICommandListImmediate::IsStalled

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1993 · function

```
bool FRHICommandListImmediate::IsStalled()
```

AST · строки 1993–1996

```
1995 Возвращает GRHIThreadStallRequestCount.load() > 0
```

<a id="sym-1514087"></a>

## FRHICommandListImmediate::StallRHIThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 1998 · function

```
bool FRHICommandListImmediate::StallRHIThread()
```

AST · строки 1998–2038

```
2000 Вызывает check(IsInRenderingThread() && IsRunningRHIInSeparateThread())
2002 Если (GRHIThreadStallRequestCount.load() > 0)
2004   Возвращает false
2007 Если (!FRHICommandListExecutor::AreRHITasksActive())
2009   Возвращает false
2012 Вызывает CSV_SCOPED_TIMING_STAT(RHITStalls, Total)
2013 Вызывает SCOPED_NAMED_EVENT(StallRHIThread, FColor::Red)
2015 Объявляет — const int32 OldStallCount = GRHIThreadStallRequestCount.fetch_add(1);
2016 Если (OldStallCount > 0)
2018   Возвращает true
2021 Вызывает SCOPE_CYCLE_COUNTER(STAT_SpinWaitRHIThreadStall)
2024 Вызывает SCOPED_NAMED_EVENT(RHIThreadLock_Wait, FColor::Red)
2025 Ветка препроцессора — #if PLATFORM_USES_UNFAIR_LOCKS
2028   Цикл с условием — while (!GRHIThreadOnTasksCritical.TryLock())
2030     Вызывает FPlatformProcess::YieldThread()
2032   Ветка препроцессора — #else
2033     Вызывает GRHIThreadOnTasksCritical.Lock()
2037 Возвращает true
```

<a id="sym-1514088"></a>

## FRHICommandListImmediate::UnStallRHIThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2040 · function

```
void FRHICommandListImmediate::UnStallRHIThread()
```

AST · строки 2040–2049

```
2042 Вызывает check(IsInRenderingThread() && IsRunningRHIInSeparateThread())
2043 Объявляет — const int32 NewStallCount = GRHIThreadStallRequestCount.fetch_sub(1) - 1;
2044 Вызывает check(NewStallCount >= 0)
2045 Если (NewStallCount == 0)
2047   Вызывает GRHIThreadOnTasksCritical.Unlock()
```

<a id="sym-1514089"></a>

## FRHICommandListImmediate::EndDrawingViewport

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2051 · function

```
void FRHICommandListImmediate::EndDrawingViewport(FRHIViewport * Viewport,const FRHIPresentArgs & InPresentArgs)
```

AST · строки 2051–2059

```
2053 Вызывает RHI_BREADCRUMB_EVENT(*this, "EndDrawingViewport")
2055 Вызывает GDynamicRHI->RHIEndDrawingViewport(*this, Viewport, InPresentArgs)
2058 Вызывает ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
```

<a id="sym-1514090"></a>

## FRHICommandListImmediate::EndFrame

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2061 · function

```
void FRHICommandListImmediate::EndFrame()
```

AST · строки 2061–2065

```
2063 Вызывает check(IsInRenderingThread())
2064 Вызывает GDynamicRHI->RHIEndFrame_RenderThread(*this)
```

<a id="sym-1514091"></a>

## FRHICommandListImmediate::AsyncReallocateTexture2D

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2067 · function

```
FTextureRHIRef FRHICommandListImmediate::AsyncReallocateTexture2D(FRHITexture * OldTexture,int32 NewMipCount,int32 NewSizeX,int32 NewSizeY,FThreadSafeCounter * RequestStatus)
```

AST · строки 2067–2126

```
2069 Вызывает LLM_SCOPE(ELLMTag::Textures)
2070 Вызывает RHI_BREADCRUMB_EVENT_F(*this, "AsyncReallocateTexture2D", "AsyncReallocateTexture2D - %s", RHI_BREADCRUMB_FIELD("Texture Name", OldTexture->GetName()))
2072 Объявляет — FRHIScopedGPUMask MaskScope(*this, FRHIGPUMask::All());
2074 Объявляет — ERHIPipeline OriginalPipeline = GetPipeline();
2075 Если (OriginalPipeline != ERHIPipeline::Graphics)
2077   Вызывает SwitchPipeline(ERHIPipeline::Graphics)
2080 Объявляет — FRHITextureDesc NewDesc = OldTexture->GetDesc();
2081 Записывает в NewDesc.Extent значение FIntPoint(NewSizeX, NewSizeY)
2082 Записывает в NewDesc.NumMips значение NewMipCount
2084 Объявляет — FString DebugName = OldTexture->GetName().ToString();
2086 Объявляет — FRHITextureCreateDesc CreateDesc( NewDesc, ERHIAccess::CopyDest, *DebugName );
2091 Вызывает CreateDesc.SetOwnerName(OldTexture->GetOwnerName())
2093 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
2094 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
2095 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
2097 Объявляет — FTextureRHIRef NewTexture = CreateTexture(CreateDesc);
2100 Объявляет — FRHITransitionInfo TransitionsBefore[] = { FRHITransitionInfo(OldTexture, ERHIAccess::Unknown, ERHIAccess::CopySrc) };
2104 Вызывает Transition(MakeArrayView(TransitionsBefore, UE_ARRAY_COUNT(TransitionsBefore)))
2106 Вызывает UE::RHI::CopySharedMips(*this, OldTexture, NewTexture)
2108 Объявляет — FRHITransitionInfo TransitionsAfter[] = { FRHITransitionInfo(OldTexture, ERHIAccess::CopySrc, ERHIAccess::SRVMask), FRHITransitionInfo(NewTexture, ERHIAccess::CopyDest, RHIGetDefaultResourceState(NewDesc.Flags, false)) };
2113 Вызывает Transition(MakeArrayView(TransitionsAfter, UE_ARRAY_COUNT(TransitionsAfter)))
2115 Если (OriginalPipeline != ERHIPipeline::Graphics)
2117   Вызывает SwitchPipeline(OriginalPipeline)
2120 Вызывает EnqueueLambda([RequestStatus](FRHICommandListImmediate&) { RequestStatus->Decrement(); })
2125 Возвращает NewTexture
```

<a id="sym-1514092"></a>

## FRHICommandListImmediate::AsyncReallocateTexture2D::__anonb5d717e31102

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2121 · function

```
FRHICommandListImmediate::AsyncReallocateTexture2D::__anonb5d717e31102(FRHICommandListImmediate&)
```

Лямбда AST · строки 2121–2123

```
2120 Захват лямбды — [RequestStatus]
2122 Вызывает RequestStatus->Decrement()
```

<a id="sym-1514093"></a>

## FRHIComputeCommandList::Transition

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2128 · function

```
void FRHIComputeCommandList::Transition(TArrayView<const FRHITransitionInfo> Infos,ERHITransitionCreateFlags CreateFlags)
```

AST · строки 2128–2132

```
2130 Вызывает TransitionInternal(Infos, CreateFlags)
2131 Вызывает SetTrackedAccess(Infos, GetPipelines())
```

<a id="sym-1514094"></a>

## FRHIComputeCommandList::Transition

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2134 · function

```
void FRHIComputeCommandList::Transition(TArrayView<const FRHITransitionInfo> Infos,ERHIPipeline SrcPipelines,ERHIPipeline DstPipelines,ERHITransitionCreateFlags TransitionCreateFlags)
```

AST · строки 2134–2168

```
2136 Ветка препроцессора — #if DO_CHECK
2137   Перебор — for (const FRHITransitionInfo& Info : Infos)
2139     Вызывает checkf(Info.IsWholeResource(), TEXT("Only whole resource transitions are allowed in FRHIComputeCommandList::Transition."))
2143 Если (!GSupportsEfficientAsyncCompute)
2145   Записывает в SrcPipelines значение ERHIPipeline::Graphics
2146   Записывает в DstPipelines значение ERHIPipeline::Graphics
2149 Объявляет — const FRHITransition* Transition = RHICreateTransition({ SrcPipelines, DstPipelines, TransitionCreateFlags, Infos });
2151 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(SrcPipelines))
2153   Объявляет — FRHICommandListScopedPipeline Scope(*this, Pipeline);
2154   Вызывает BeginTransition(Transition)
2157 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(DstPipelines))
2159   Объявляет — FRHICommandListScopedPipeline Scope(*this, Pipeline);
2160   Вызывает EndTransition(Transition)
2165 Объявляет — FRHICommandListScopedPipeline Scope(*this, DstPipelines == ERHIPipeline::AsyncCompute ? ERHIPipeline::AsyncCompute : ERHIPipeline::Graphics);
2166 Вызывает SetTrackedAccess(Infos, DstPipelines)
```

<a id="sym-1514095"></a>

## FRHIComputeCommandList::BuildAccelerationStructure

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2170 · function

```
void FRHIComputeCommandList::BuildAccelerationStructure(FRHIRayTracingGeometry * Geometry)
```

AST · строки 2170–2185

```
2172 Объявляет — FRayTracingGeometryBuildParams Params;
2173 Записывает в Params.Geometry значение Geometry
2174 Записывает в Params.BuildMode значение EAccelerationStructureBuildMode::Build
2176 Объявляет — FRHIBufferRange ScratchBufferRange{};
2178 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("RHIScratchBuffer"), Geometry->GetSizeInfo().BuildScratchSize, 0, EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::RayTracingScratch) .SetInitialState(ERHIAccess::UAVCompute);
2182 Записывает в ScratchBufferRange.Buffer значение CreateBuffer(CreateDesc)
2184 Вызывает BuildAccelerationStructures(MakeArrayView(&Params, 1), ScratchBufferRange)
```

<a id="sym-1514096"></a>

## FRHIComputeCommandList::BuildAccelerationStructures

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2187 · function

```
void FRHIComputeCommandList::BuildAccelerationStructures(TConstArrayView<FRayTracingGeometryBuildParams> Params)
```

AST · строки 2187–2241

```
2190 Объявляет — const uint64 MaxScratchMemorySize = FMath::Min(uint32(CVarRHICmdMaxAccelerationStructureBuildScratchSize.GetValueOnRenderThread()), 2147483647u);
2191 Объявляет — const uint32 ParamTotalCount = Params.Num();
2193 Объявляет — uint64 TotalScratchMemorySize = 0;
2194 Объявляет — uint64 LargestScratchMemorySize = 0;
2195 Перебор — for (const FRayTracingGeometryBuildParams& P : Params)
2197   Объявляет — const uint64 ScratchBufferRequiredSize = P.BuildMode == EAccelerationStructureBuildMode::Update ? P.Geometry->GetSizeInfo().UpdateScratchSize : P.Geometry->GetSizeInfo().BuildScratchSize;
2198   Обновляет TotalScratchMemorySize операцией += с ScratchBufferRequiredSize
2199   Записывает в LargestScratchMemorySize значение FMath::Max(ScratchBufferRequiredSize, LargestScratchMemorySize)
2202 Объявляет — const uint64 TotalRequiredScratchMemorySize = FMath::Max(LargestScratchMemorySize, FMath::Min(MaxScratchMemorySize, TotalScratchMemorySize));
2204 Объявляет — FRHIBufferRange ScratchBufferRange{};
2205 Вызывает check(uint32(TotalRequiredScratchMemorySize) == TotalRequiredScratchMemorySize)
2206 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("RHIScratchBuffer"), TotalRequiredScratchMemorySize, 0, EBufferUsageFlags::StructuredBuffer | EBufferUsageFlags::RayTracingScratch) .SetInitialState(ERHIAccess::UAVCompute);
2209 Записывает в ScratchBufferRange.Buffer значение CreateBuffer(CreateDesc)
2211 Объявляет — uint32 ParamIt = 0;
2212 Цикл с условием — while (ParamIt < ParamTotalCount)
2214   Объявляет — uint32 ParamBegin = ParamIt;
2215   Объявляет — uint32 ParamCount = 0;
2218   Объявляет — uint64 RequiredScratchMemorySize = 0;
2219   Цикл — for (; ParamIt < ParamTotalCount; ++ParamIt)
2221     Объявляет — const FRayTracingGeometryBuildParams& P = Params[ParamIt];
2222     Объявляет — uint64 ScratchBufferRequiredSize = P.BuildMode == EAccelerationStructureBuildMode::Update ? P.Geometry->GetSizeInfo().UpdateScratchSize : P.Geometry->GetSizeInfo().BuildScratchSize;
2223     Если (ScratchBufferRequiredSize + RequiredScratchMemorySize <= TotalRequiredScratchMemorySize)
2225       Обновляет RequiredScratchMemorySize операцией += с ScratchBufferRequiredSize
2226       Операция — ParamCount++
2228     Иначе
2230       Выходит из ближайшего цикла или switch — break;
2235   Если (ParamCount > 0)
2237     Объявляет — TConstArrayView<FRayTracingGeometryBuildParams> EffectiveParams = MakeConstArrayView<FRayTracingGeometryBuildParams>(&Params[ParamBegin], ParamCount);
2238     Вызывает BuildAccelerationStructures(EffectiveParams, ScratchBufferRange)
```

<a id="sym-1514097"></a>

## FDynamicRHI::RHILockBuffer

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2245 · function

```
void * FDynamicRHI::RHILockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 2245–2278

```
2247 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_LockBuffer)
2249 Объявляет — void* Result;
2250 Если (RHICmdList.IsTopOfPipe())
2252   Объявляет — bool bBuffer = CVarRHICmdBufferWriteLocks.GetValueOnRenderThread() > 0;
2253   Если (!bBuffer || LockMode == RLM_ReadOnly)
2255     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_LockBuffer_FlushAndLock)
2256     Вызывает CSV_SCOPED_TIMING_STAT(RHITFlushes, LockBuffer_BottomOfPipe)
2258     Объявляет — FRHICommandListScopedFlushAndExecute Flush(RHICmdList.GetAsImmediate());
2259     Записывает в Result значение GDynamicRHI->LockBuffer_BottomOfPipe(RHICmdList, Buffer, Offset, SizeRHI, LockMode)
2261   Иначе
2263     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_LockBuffer_Malloc)
2264     Записывает в Result значение FMemory::Malloc(SizeRHI, 16)
2269   Вызывает GLockTracker.Lock(Buffer, Result, Offset, SizeRHI, LockMode)
2271 Иначе
2273   Записывает в Result значение GDynamicRHI->LockBuffer_BottomOfPipe(RHICmdList, Buffer, Offset, SizeRHI, LockMode)
2276 Вызывает check(Result)
2277 Возвращает Result
```

<a id="sym-1514098"></a>

## FDynamicRHI::RHIUnlockBuffer

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2280 · function

```
void FDynamicRHI::RHIUnlockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 2280–2319

```
2282 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_UnlockBuffer_RenderThread)
2284 Если (RHICmdList.IsTopOfPipe())
2286   Объявляет — FLockTracker::FLockParams Params = GLockTracker.Unlock(Buffer);
2288   Объявляет — bool bBuffer = CVarRHICmdBufferWriteLocks.GetValueOnRenderThread() > 0;
2289   Если (!bBuffer || Params.LockMode == RLM_ReadOnly)
2291     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_UnlockBuffer_FlushAndUnlock)
2292     Вызывает CSV_SCOPED_TIMING_STAT(RHITFlushes, UnlockBuffer_BottomOfPipe)
2294     Объявляет — FRHICommandListScopedFlushAndExecute Flush(RHICmdList.GetAsImmediate());
2295     Вызывает GDynamicRHI->UnlockBuffer_BottomOfPipe(RHICmdList, Buffer)
2297   Иначе
2299     Вызывает RHICmdList.EnqueueLambda(TEXT("RHIUnlockBuffer"), [Buffer, Params](FRHICommandListBase& InRHICmdList) { QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateBuffer_Execute); void* Data = GDynamicRHI->LockBuffer_BottomOfPipe(InRHICmdList, Buffer, Params.Offset, Params.BufferSize, Params.LockMode); { // If we spend a long time doing this memcpy, it means we got freshly allocated memory from the OS that has never been // initialized and is causing pagefault to bring zeroed pages into our process. TRACE_CPUPROFILER_EVENT_SCOPE(RHIUnlockBuffer_Memcpy); FMemory::Memcpy(Data, Params.Buffer, Params.BufferSize); } FMemory::Free(Params.Buffer); GDynamicRHI->UnlockBuffer_BottomOfPipe(InRHICmdList, Buffer); })
2312     Вызывает RHICmdList.RHIThreadFence(true)
2315 Иначе
2317   Вызывает GDynamicRHI->UnlockBuffer_BottomOfPipe(RHICmdList, Buffer)
```

<a id="sym-1514099"></a>

## FDynamicRHI::RHIUnlockBuffer::__anonb5d717e31202

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2300 · function

```
FDynamicRHI::RHIUnlockBuffer::__anonb5d717e31202(FRHICommandListBase& InRHICmdList)
```

Лямбда AST · строки 2300–2311

```
2299 Захват лямбды — [Buffer, Params]
2301 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateBuffer_Execute)
2302 Объявляет — void* Data = GDynamicRHI->LockBuffer_BottomOfPipe(InRHICmdList, Buffer, Params.Offset, Params.BufferSize, Params.LockMode);
2306 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIUnlockBuffer_Memcpy)
2307 Вызывает FMemory::Memcpy(Data, Params.Buffer, Params.BufferSize)
2309 Вызывает FMemory::Free(Params.Buffer)
2310 Вызывает GDynamicRHI->UnlockBuffer_BottomOfPipe(InRHICmdList, Buffer)
```

<a id="sym-1514100"></a>

## FDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2321 · function

```
void FDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * Fence)
```

AST · строки 2321–2329

```
2323 Если (RHICmdList.Bypass())
2325   Вызывает RHICmdList.GetComputeContext().RHIWriteGPUFence(Fence)
2326   Завершает вызов без значения
2328 Вызывает ALLOC_COMMAND_CL(RHICmdList, FRHICommandWriteGPUFence)(Fence)
```

<a id="sym-1514101"></a>

## FDynamicRHI::RHIBeginRenderQuery_TopOfPipe

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2331 · function

```
void FDynamicRHI::RHIBeginRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQueryRHI)
```

AST · строки 2331–2339

```
2333 Если (RHICmdList.Bypass())
2335   Вызывает RHICmdList.GetContext().RHIBeginRenderQuery(RenderQueryRHI)
2336   Завершает вызов без значения
2338 Вызывает ALLOC_COMMAND_CL(RHICmdList, FRHICommandBeginRenderQuery)(RenderQueryRHI)
```

<a id="sym-1514102"></a>

## FDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2341 · function

```
void FDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQueryRHI)
```

AST · строки 2341–2349

```
2343 Если (RHICmdList.Bypass())
2345   Вызывает RHICmdList.GetContext().RHIEndRenderQuery(RenderQueryRHI)
2346   Завершает вызов без значения
2348 Вызывает ALLOC_COMMAND_CL(RHICmdList, FRHICommandEndRenderQuery)(RenderQueryRHI)
```

<a id="sym-1514103"></a>

## FDynamicRHI::RHILockStagingBuffer

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2352 · function

```
void * FDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

AST · строки 2352–2357

```
2354 Вызывает check(false)
2355 Возвращает nullptr
```

<a id="sym-1514104"></a>

## FDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2358 · function

```
void FDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 2358–2362

```
2360 Вызывает check(false)
```

<a id="sym-1514105"></a>

## FDynamicRHI::LockStagingBuffer_RenderThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2364 · function

```
void * FDynamicRHI::LockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

AST · строки 2364–2384

```
2366 Вызывает check(IsInRenderingThread())
2367 Если (!Fence || !Fence->Poll() || Fence->NumPendingWriteCommands.GetValue() != 0)
2369   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_LockStagingBuffer_Flush)
2370   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
2373 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_LockStagingBuffer_RenderThread)
2374 Если (GRHISupportsMultithreading)
2376   Возвращает GDynamicRHI->RHILockStagingBuffer(StagingBuffer, Fence, Offset, SizeRHI)
2378 Иначе
2380   Объявляет — FScopedRHIThreadStaller StallRHIThread(RHICmdList);
2381   Возвращает GDynamicRHI->RHILockStagingBuffer(StagingBuffer, Fence, Offset, SizeRHI)
```

<a id="sym-1514106"></a>

## FDynamicRHI::UnlockStagingBuffer_RenderThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2386 · function

```
void FDynamicRHI::UnlockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer)
```

AST · строки 2386–2399

```
2388 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_UnlockStagingBuffer_RenderThread)
2389 Вызывает check(IsInRenderingThread())
2390 Если (GRHISupportsMultithreading)
2392   Вызывает GDynamicRHI->RHIUnlockStagingBuffer(StagingBuffer)
2394 Иначе
2396   Объявляет — FScopedRHIThreadStaller StallRHIThread(RHICmdList);
2397   Вызывает GDynamicRHI->RHIUnlockStagingBuffer(StagingBuffer)
```

<a id="sym-1514107"></a>

## FDynamicRHI::RHIBeginUpdateTexture3D

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2401 · function

```
FUpdateTexture3DData FDynamicRHI::RHIBeginUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion)
```

AST · строки 2401–2413

```
2403 Вызывает check(IsInParallelRenderingThread())
2405 Объявляет — const int32 FormatSize = PixelFormatBlockBytes[Texture->GetFormat()];
2406 Объявляет — const int32 RowPitch = UpdateRegion.Width * FormatSize;
2407 Объявляет — const int32 DepthPitch = UpdateRegion.Width * UpdateRegion.Height * FormatSize;
2409 Объявляет — SIZE_T MemorySize = static_cast<SIZE_T>(DepthPitch) * UpdateRegion.Depth;
2410 Объявляет — uint8* Data = (uint8*)FMemory::Malloc(MemorySize);
2412 Возвращает FUpdateTexture3DData(Texture, MipIndex, UpdateRegion, RowPitch, DepthPitch, Data, MemorySize, GFrameNumberRenderThread)
```

<a id="sym-1514108"></a>

## FDynamicRHI::RHIEndUpdateTexture3D

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2415 · function

```
void FDynamicRHI::RHIEndUpdateTexture3D(FRHICommandListBase & RHICmdList,FUpdateTexture3DData & UpdateData)
```

AST · строки 2415–2422

```
2417 Вызывает check(IsInParallelRenderingThread())
2418 Вызывает check(GFrameNumberRenderThread == UpdateData.FrameNumber)
2419 Вызывает GDynamicRHI->RHIUpdateTexture3D(RHICmdList, UpdateData.Texture, UpdateData.MipIndex, UpdateData.UpdateRegion, UpdateData.RowPitch, UpdateData.DepthPitch, UpdateData.Data)
2420 Вызывает FMemory::Free(UpdateData.Data)
2421 Записывает в UpdateData.Data значение nullptr
```

<a id="sym-1514109"></a>

## FDynamicRHI::RHIEndMultiUpdateTexture3D

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2424 · function

```
void FDynamicRHI::RHIEndMultiUpdateTexture3D(FRHICommandListBase & RHICmdList,TArray<FUpdateTexture3DData> & UpdateDataArray)
```

AST · строки 2424–2430

```
2426 Цикл — for (int32 Idx = 0; Idx < UpdateDataArray.Num(); ++Idx)
2428   Вызывает GDynamicRHI->RHIEndUpdateTexture3D(RHICmdList, UpdateDataArray[Idx])
```

<a id="sym-1514110"></a>

## FDynamicRHI::RHIMapStagingSurface_RenderThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2432 · function

```
void FDynamicRHI::RHIMapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight)
```

AST · строки 2432–2451

```
2434 Если (Fence == nullptr || !Fence->Poll() || Fence->NumPendingWriteCommands.GetValue() != 0)
2436   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_MapStagingSurface_Flush)
2437   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
2440 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_MapStagingSurface_RenderThread)
2441 Если (GRHISupportsMultithreading)
2443   Вызывает GDynamicRHI->RHIMapStagingSurface(Texture, Fence, OutData, OutWidth, OutHeight, GPUIndex != INDEX_NONE ? GPUIndex : RHICmdList.GetGPUMask().ToIndex())
2445 Иначе
2447   Объявляет — FScopedRHIThreadStaller StallRHIThread(RHICmdList);
2448   Вызывает GDynamicRHI->RHIMapStagingSurface(Texture, Fence, OutData, OutWidth, OutHeight, GPUIndex != INDEX_NONE ? GPUIndex : RHICmdList.GetGPUMask().ToIndex())
```

<a id="sym-1514111"></a>

## FDynamicRHI::RHIUnmapStagingSurface_RenderThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2453 · function

```
void FDynamicRHI::RHIUnmapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex)
```

AST · строки 2453–2464

```
2455 Если (GRHISupportsMultithreading)
2457   Вызывает GDynamicRHI->RHIUnmapStagingSurface(Texture, GPUIndex != INDEX_NONE ? GPUIndex : RHICmdList.GetGPUMask().ToIndex())
2459 Иначе
2461   Объявляет — FScopedRHIThreadStaller StallRHIThread(RHICmdList);
2462   Вызывает GDynamicRHI->RHIUnmapStagingSurface(Texture, GPUIndex != INDEX_NONE ? GPUIndex : RHICmdList.GetGPUMask().ToIndex())
```

<a id="sym-1514112"></a>

## FDynamicRHI::RHIReadSurfaceFloatData_RenderThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2466 · function

```
void FDynamicRHI::RHIReadSurfaceFloatData_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 2466–2472

```
2468 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_ReadSurfaceFloatData_Flush)
2469 Вызывает CSV_SCOPED_TIMING_STAT(RHITFlushes, RHIReadSurfaceFloatData_RenderThread)
2470 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
2471 Вызывает GDynamicRHI->RHIReadSurfaceFloatData(Texture, Rect, OutData, CubeFace, ArrayIndex, MipIndex)
```

<a id="sym-1514113"></a>

## FDynamicRHI::RHIReadSurfaceFloatData_RenderThread

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2474 · function

```
void FDynamicRHI::RHIReadSurfaceFloatData_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags Flags)
```

AST · строки 2474–2480

```
2476 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_RHIMETHOD_ReadSurfaceFloatData_Flush)
2477 Вызывает CSV_SCOPED_TIMING_STAT(RHITFlushes, RHIReadSurfaceFloatData_RenderThread)
2478 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
2479 Вызывает GDynamicRHI->RHIReadSurfaceFloatData(Texture, Rect, OutData, Flags)
```

<a id="sym-1514114"></a>

## FRHICommandListBase::UpdateTextureReference

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2482 · function

```
void FRHICommandListBase::UpdateTextureReference(FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

AST · строки 2482–2490

```
2484 Если (TextureRef == nullptr)
2486   Завершает вызов без значения
2489 Вызывает GDynamicRHI->RHIUpdateTextureReference(*this, TextureRef, NewTexture)
```

<a id="sym-1514115"></a>

## FRHICommandListExecutor::CleanupGraphEvents

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2492 · function

```
void FRHICommandListExecutor::CleanupGraphEvents()
```

AST · строки 2492–2505

```
2494 Вызывает check(!SubmitState)
2496 Вызывает WaitOutstandingTasks.Reset()
2498 Вызывает LastMutate.SafeRelease()
2499 Вызывает LastClose.SafeRelease()
2500 Вызывает CompletionEvent.SafeRelease()
2502 Вызывает DispatchPipe.CleanupGraphEvents()
2503 Вызывает SingleTranslatePipe.CleanupGraphEvents()
2504 Вызывает SubmitPipe.CleanupGraphEvents()
```

<a id="sym-1514116"></a>

## FRHICommandListBase::InvalidBufferFatalError

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2507 · function

```
void FRHICommandListBase::InvalidBufferFatalError(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 2507–2514

```
2509 Вызывает UE_LOGF(LogRHI, Fatal, "Attempt to create zero-sized buffer '%ls', owner '%ls', usage 0x%x, stride %u.", CreateDesc.DebugName ? CreateDesc.DebugName : TEXT("(nullptr)"), *CreateDesc.OwnerName.ToString(), static_cast<uint32>(CreateDesc.Usage), CreateDesc.Stride )
```

<a id="sym-1514117"></a>

## FRHICommandListBase::TransitionInternal

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2516 · function

```
void FRHICommandListBase::TransitionInternal(TConstArrayView<FRHITransitionInfo> Infos,ERHITransitionCreateFlags CreateFlags)
```

AST · строки 2516–2541

```
2518 Объявляет — const ERHIPipeline Pipeline = GetPipeline();
2519 Обновляет CreateFlags операцией |= с ERHITransitionCreateFlags::NoSplit
2521 Если (Bypass())
2524   Объявляет — FMemStack& MemStack = FMemStack::Get();
2525   Объявляет — FMemMark Mark(MemStack);
2526   Объявляет — FRHITransition* Transition = new (MemStack.Alloc(FRHITransition::GetTotalAllocationSize(), FRHITransition::GetAlignment())) FRHITransition(Pipeline, Pipeline, CreateFlags);
2527   Вызывает GDynamicRHI->RHICreateTransition(Transition, FRHITransitionCreateInfo(Pipeline, Pipeline, CreateFlags | ERHITransitionCreateFlags::NoSplit, Infos))
2529   Вызывает GetComputeContext().RHIBeginTransitions(MakeArrayView((const FRHITransition**)&Transition, 1))
2530   Вызывает GetComputeContext().RHIEndTransitions(MakeArrayView((const FRHITransition**)&Transition, 1))
2533   Вызывает GDynamicRHI->RHIReleaseTransition(Transition)
2534   Вызывает Transition->~FRHITransition()
2536 Иначе
2538   Объявляет — FRHITransition* Transition = RHICreateTransition(FRHITransitionCreateInfo(Pipeline, Pipeline, CreateFlags, Infos));
2539   Вызывает ALLOC_COMMAND(FRHICommandResourceTransition)(Transition)
```

<a id="sym-1514118"></a>

## UE::RHI::ConvertRayTracingShaderBindings

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2543 · function

```
FRayTracingShaderBindings UE::RHI::ConvertRayTracingShaderBindings(const FRHIBatchedShaderParameters & BatchedParameters)
```

Границы Ctags · строки 2543–2597

```
2545 Объявляет — FRayTracingShaderBindings Result;
2547 Ветка препроцессора — #if RHI_RAYTRACING
2550   Объявляет — TArrayView<FRHITexture*> Textures = Result.Textures;
2551   Объявляет — TArrayView<FRHIShaderResourceView*> SRVs = Result.SRVs;
2552   Объявляет — TArrayView<FRHIUniformBuffer*> UniformBuffers = Result.UniformBuffers;
2553   Объявляет — TArrayView<FRHISamplerState*> Samplers = Result.Samplers;
2554   Объявляет — TArrayView<FRHIUnorderedAccessView*> UAVs = Result.UAVs;
2556   Вызывает checkf(BatchedParameters.Parameters.IsEmpty(), TEXT("FRHIShaderParameter is not supported by FRayTracingShaderBindings"))
2560   Перебор — for (const FRHIShaderParameterResource& It : BatchedParameters.ResourceParameters)
2562     Операция — using EType = FRHIShaderParameterResource::EType;
2563     Выбор ветви — switch (It.Type)
2565       Ветка EType::Texture
2566         Записывает в Textures[It.Index] значение static_cast<FRHITexture*>(It.Resource)
2567         Выходит из ближайшего цикла или switch — break;
2568       Ветка EType::ResourceView
2569         Записывает в SRVs[It.Index] значение static_cast<FRHIShaderResourceView*>(It.Resource)
2570         Выходит из ближайшего цикла или switch — break;
2571       Ветка EType::UnorderedAccessView
2572         Записывает в UAVs[It.Index] значение static_cast<FRHIUnorderedAccessView*>(It.Resource)
2573         Выходит из ближайшего цикла или switch — break;
2574       Ветка EType::Sampler
2575         Записывает в Samplers[It.Index] значение static_cast<FRHISamplerState*>(It.Resource)
2576         Выходит из ближайшего цикла или switch — break;
2577       Ветка EType::UniformBuffer
2578         Записывает в UniformBuffers[It.Index] значение static_cast<FRHIUniformBuffer*>(It.Resource)
2579         Выходит из ближайшего цикла или switch — break;
2580       Ветка EType::ResourceCollection
2581         Вызывает checkNoEntry()
2582         Выходит из ближайшего цикла или switch — break;
2583       Ветка default
2584         Вызывает checkNoEntry()
2588   Записывает в Result.BindlessParameters значение BatchedParameters.BindlessParameters
2590   Ветка препроцессора — #else // // RHI_RAYTRACING
2592     Вызывает checkNoEntry()
2596 Возвращает Result
```

<a id="sym-1514119"></a>

## FRHIComputeCommandList::RayTraceDispatch

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2599 · function

```
void FRHIComputeCommandList::RayTraceDispatch(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,FRHIBatchedShaderParameters & GlobalResourceBindings,uint32 Width,uint32 Height)
```

AST · строки 2599–2618

```
2606 Ветка препроцессора — #if RHI_RAYTRACING
2608   Объявляет — FRayTracingShaderBindings LegacyBindings = UE::RHI::ConvertRayTracingShaderBindings(GlobalResourceBindings);
2609   Вызывает RayTraceDispatch(Pipeline, RayGenShader, SBT, LegacyBindings, Width, Height)
2611   Ветка препроцессора — #else // RHI_RAYTRACING
2613     Вызывает checkNoEntry()
2617 Вызывает GlobalResourceBindings.Reset()
```

<a id="sym-1514120"></a>

## FRHIComputeCommandList::RayTraceDispatchIndirect

Source/Runtime/RHI/Private/RHICommandList.cpp, строка 2620 · function

```
void FRHIComputeCommandList::RayTraceDispatchIndirect(FRayTracingPipelineState * Pipeline,FRHIRayTracingShader * RayGenShader,FRHIShaderBindingTable * SBT,FRHIBatchedShaderParameters & GlobalResourceBindings,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 2620–2639

```
2627 Ветка препроцессора — #if RHI_RAYTRACING
2629   Объявляет — FRayTracingShaderBindings LegacyBindings = UE::RHI::ConvertRayTracingShaderBindings(GlobalResourceBindings);
2630   Вызывает RayTraceDispatchIndirect(Pipeline, RayGenShader, SBT, LegacyBindings, ArgumentBuffer, ArgumentOffset)
2632   Ветка препроцессора — #else // RHI_RAYTRACING
2634     Вызывает checkNoEntry()
2638 Вызывает GlobalResourceBindings.Reset()
```

<a id="sym-1514121"></a>

## RHIGenerateCrossGPUPreTransferFences

Source/Runtime/RHI/Private/RHIContext.cpp, строка 9 · function

```
void RHIGenerateCrossGPUPreTransferFences(const TArrayView<const FTransferResourceParams> Params,TArray<FCrossGPUTransferFence * > & OutPreTransfer)
```

AST · строки 9–49

```
12 Объявляет — uint32 DestGPUMasks[MAX_NUM_GPUS];
13 Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
15   Записывает в DestGPUMasks[GPUIndex] значение 0
18 Перебор — for (const FTransferResourceParams& Param : Params)
20   Вызывает check(Param.SrcGPUIndex != Param.DestGPUIndex && Param.SrcGPUIndex < GNumExplicitGPUsForRendering&& Param.DestGPUIndex < GNumExplicitGPUsForRendering)
21   Обновляет DestGPUMasks[Param.SrcGPUIndex] операцией |= с 1u << Param.DestGPUIndex
25 Объявляет — uint32 NumFences = 0;
26 Цикл — for (uint32 GPUIndex = 0; GPUIndex < GNumExplicitGPUsForRendering; GPUIndex++)
28   Обновляет NumFences операцией += с FMath::CountBits(DestGPUMasks[GPUIndex])
30 Вызывает OutPreTransfer.SetNumUninitialized(NumFences)
33 Объявляет — uint32 FenceIndex = 0;
34 Цикл — for (uint32 SrcGPUIndex = 0; SrcGPUIndex < GNumExplicitGPUsForRendering; SrcGPUIndex++)
36   Объявляет — uint32 DestGPUMask = DestGPUMasks[SrcGPUIndex];
37   Цикл — for (uint32 DestGPUIndex = FMath::CountTrailingZeros(DestGPUMask); DestGPUMask; DestGPUIndex = FMath::CountTrailingZeros(DestGPUMask))
39     Объявляет — FCrossGPUTransferFence* TransferSyncPoint = RHICreateCrossGPUTransferFence();
40     Записывает в TransferSyncPoint->SignalGPUIndex значение DestGPUIndex
41     Записывает в TransferSyncPoint->WaitGPUIndex значение SrcGPUIndex
43     Записывает в OutPreTransfer[FenceIndex] значение TransferSyncPoint
44     Операция — FenceIndex++
46     Обновляет DestGPUMask операцией &= с ~(1u << DestGPUIndex)
```

<a id="sym-1514122"></a>

## FUniformBufferStaticBindings::FUniformBufferStaticBindings

Source/Runtime/RHI/Private/RHIContext.cpp, строка 51 · function

```
FUniformBufferStaticBindings::FUniformBufferStaticBindings(const FRHIShaderBindingLayout * InShaderBindingLayout)
```

AST · строки 51–54

```
51 Инициализирует — : ShaderBindingLayout(InShaderBindingLayout)
53 Вызывает UniformBuffers.SetNum(ShaderBindingLayout ? ShaderBindingLayout->GetNumUniformBufferEntries() : 0)
```

<a id="sym-1514123"></a>

## FUniformBufferStaticBindings::AddUniformBuffer

Source/Runtime/RHI/Private/RHIContext.cpp, строка 56 · function

```
void FUniformBufferStaticBindings::AddUniformBuffer(FRHIUniformBuffer * UniformBuffer)
```

AST · строки 56–84

```
58 Вызывает checkf(UniformBuffer, TEXT("Attemped to assign a null uniform buffer to the global uniform buffer bindings."))
59 Объявляет — const FRHIUniformBufferLayout& Layout = UniformBuffer->GetLayout();
62 Если (ShaderBindingLayout)
64   Объявляет — const FRHIUniformBufferShaderBindingLayout* UniformBufferEntry = ShaderBindingLayout->FindEntry(Layout.Name);
65   Вызывает checkf(UniformBufferEntry, TEXT("Attempted to set a static uniform buffer %s which is not defined in the ShaderBindingLayout provided."), *Layout.GetDebugName())
66   Записывает в UniformBuffers[UniformBufferEntry->CBVResourceIndex] значение UniformBuffer
68 Иначе
70   Объявляет — const FUniformBufferStaticSlot Slot = Layout.StaticSlot;
71   Вызывает checkf(IsUniformBufferStaticSlotValid(Slot), TEXT("Attempted to set a global uniform buffer %s with an invalid slot."), *Layout.GetDebugName())
73   Ветка препроцессора — #if VALIDATE_UNIFORM_BUFFER_STATIC_BINDINGS
74     Если (int32 SlotIndex = Slots.Find(Slot); SlotIndex != INDEX_NONE)
76       Вызывает checkf(UniformBuffers[SlotIndex] == UniformBuffer, TEXT("Uniform Buffer %s was added multiple times to the binding array but with different values."), *Layout.GetDebugName())
80   Вызывает Slots.Add(Slot)
81   Вызывает UniformBuffers.Add(UniformBuffer)
82   Записывает в SlotCount значение FMath::Max(SlotCount, Slot + 1)
```

<a id="sym-1514124"></a>

## FUniformBufferStaticBindings::Bind

Source/Runtime/RHI/Private/RHIContext.cpp, строка 86 · function

```
void FUniformBufferStaticBindings::Bind(TArray<FRHIUniformBuffer * > & Bindings) const
```

AST · строки 86–108

```
88 Вызывает Bindings.Reset()
90 Если (ShaderBindingLayout)
92   Вызывает Bindings.SetNumZeroed(UniformBuffers.Num())
94   Цикл — for (int32 Index = 0; Index < UniformBuffers.Num(); ++Index)
96     Записывает в Bindings[Index] значение UniformBuffers[Index]
99 Иначе
101   Вызывает Bindings.SetNumZeroed(SlotCount)
103   Цикл — for (int32 Index = 0; Index < UniformBuffers.Num(); ++Index)
105     Записывает в Bindings[Slots[Index]] значение UniformBuffers[Index]
```

<a id="sym-1514125"></a>

## IRHICommandContextPSOFallback::SetGraphicsPipelineStateFromInitializer

Source/Runtime/RHI/Private/RHIContext.cpp, строка 110 · function

```
void IRHICommandContextPSOFallback::SetGraphicsPipelineStateFromInitializer(const FGraphicsPipelineStateInitializer & PsoInit,uint32 StencilRef,bool bApplyAdditionalState)
```

AST с фрагментами · строки 110–143

```
112 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS && PLATFORM_USE_FALLBACK_PSO
113   Если (PsoInit.BoundShaderState.GetMeshShader())
115     Вызывает RHISetBoundShaderState( RHICreateBoundShaderState( PsoInit.BoundShaderState.GetAmplificationShader(), PsoInit.BoundShaderState.GetMeshShader(), PsoInit.BoundShaderState.GetPixelShader() ).GetReference() )
123   Фрагмент с неоднозначным синтаксисом — else
126 Вызывает RHISetBoundShaderState( RHICreateBoundShaderState( PsoInit.BoundShaderState.VertexDeclarationRHI, PsoInit.BoundShaderState.VertexShaderRHI, PsoInit.BoundShaderState.PixelShaderRHI, PsoInit.BoundShaderState.GetGeometryShader() ).GetReference() )
136 Вызывает RHISetDepthStencilState(PsoInit.DepthStencilState, StencilRef)
137 Вызывает RHISetRasterizerState(PsoInit.RasterizerState)
138 Вызывает RHISetBlendState(PsoInit.BlendState, FLinearColor(1.0f, 1.0f, 1.0f))
139 Если (GSupportsDepthBoundsTest)
141   Вызывает RHIEnableDepthBoundsTest(PsoInit.bDepthBounds)
```

<a id="sym-1514126"></a>

## FRHIDescriptorRange::FRHIDescriptorRange

Source/Runtime/RHI/Private/RHIDescriptorRange.cpp, строка 5 · function

```
FRHIDescriptorRange::FRHIDescriptorRange(const FRHIDescriptorRangeDesc & InDesc,TConstArrayView<FRHIDescriptorResource> InResources)
```

AST · строки 5–15

```
6 Инициализирует — : FRHIResource(RRT_DescriptorRange) , Desc(InDesc)
9 Вызывает Resources.SetNum(InDesc.Count)
10 Вызывает ResourceTypes.SetNum(InDesc.Count)
11 Цикл — for (int32 Index = 0; Index < InResources.Num(); Index++)
13   Вызывает UpdateResource(Index, InResources[Index])
```

<a id="sym-1514127"></a>

## FRHIDescriptorRange::~FRHIDescriptorRange

Source/Runtime/RHI/Private/RHIDescriptorRange.cpp, строка 17 · function

```
FRHIDescriptorRange::~FRHIDescriptorRange()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1514128"></a>

## FRHIDescriptorRange::UpdateResource

Source/Runtime/RHI/Private/RHIDescriptorRange.cpp, строка 21 · function

```
void FRHIDescriptorRange::UpdateResource(int32 Index,FRHIDescriptorResource InResource)
```

AST · строки 21–28

```
23 Если (Index >= 0 && Index < Resources.Num())
25   Записывает в Resources[Index] значение InResource.Resource
26   Записывает в ResourceTypes[Index] значение InResource.Type
```

<a id="sym-1514129"></a>

## FRHIDescriptorRange::UpdateResources

Source/Runtime/RHI/Private/RHIDescriptorRange.cpp, строка 30 · function

```
void FRHIDescriptorRange::UpdateResources(int32 StartIndex,TConstArrayView<FRHIDescriptorResource> InResources)
```

AST · строки 30–36

```
32 Цикл — for (int32 NewResourceIndex = 0; NewResourceIndex < InResources.Num(); NewResourceIndex++)
34   Вызывает UpdateResource(StartIndex + NewResourceIndex, InResources[NewResourceIndex])
```

<a id="sym-1514130"></a>

## FGenericRHIStagingBuffer::Lock

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 15 · function

```
void * FGenericRHIStagingBuffer::Lock(uint32 InOffset,uint32 NumBytes)
```

AST · строки 15–21

```
17 Вызывает check(ShadowBuffer)
18 Вызывает check(!bIsLocked)
19 Записывает в bIsLocked значение true
20 Возвращает reinterpret_cast<void*>(reinterpret_cast<uint8*>(FRHICommandListImmediate::Get().LockBuffer(ShadowBuffer, InOffset, NumBytes, RLM_ReadOnly)) + Offset)
```

<a id="sym-1514131"></a>

## FGenericRHIStagingBuffer::Unlock

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 23 · function

```
void FGenericRHIStagingBuffer::Unlock()
```

AST · строки 23–28

```
25 Вызывает check(bIsLocked)
26 Вызывает FRHICommandListImmediate::Get().UnlockBuffer(ShadowBuffer)
27 Записывает в bIsLocked значение false
```

<a id="sym-1514132"></a>

## FRHIGPUBufferReadback::FRHIGPUBufferReadback

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 34 · function

```
FRHIGPUBufferReadback::FRHIGPUBufferReadback(FName RequestName)
```

AST · строки 34–36

```
34 Инициализирует — : FRHIGPUMemoryReadback(RequestName)
35 Пустое тело функции.
```

<a id="sym-1514133"></a>

## FRHIGPUBufferReadback::EnqueueCopy

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 38 · function

```
void FRHIGPUBufferReadback::EnqueueCopy(FRHICommandList & RHICmdList,FRHIBuffer * SourceBuffer,uint32 NumBytes)
```

AST · строки 38–55

```
40 Вызывает Fence->Clear()
41 Записывает в LastCopyGPUMask значение RHICmdList.GetGPUMask()
43 Перебор — for (uint32 GPUIndex : LastCopyGPUMask)
45   Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::FromIndex(GPUIndex))
47   Если (!DestinationStagingBuffers[GPUIndex])
49     Записывает в DestinationStagingBuffers[GPUIndex] значение RHICreateStagingBuffer()
52   Вызывает RHICmdList.CopyToStagingBuffer(SourceBuffer, DestinationStagingBuffers[GPUIndex], 0, NumBytes ? NumBytes : SourceBuffer->GetSize())
53   Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-1514134"></a>

## FRHIGPUBufferReadback::Lock

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 57 · function

```
void * FRHIGPUBufferReadback::Lock(uint32 NumBytes)
```

AST · строки 57–74

```
62 Объявляет — uint32 GPUIndex = LastCopyGPUMask.GetFirstIndex();
64 Если (DestinationStagingBuffers[GPUIndex])
66   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
67   Записывает в LastLockGPUIndex значение GPUIndex
68   Возвращает RHICmdList.LockStagingBuffer(DestinationStagingBuffers[GPUIndex], Fence.GetReference(), 0, NumBytes)
70 Иначе
72   Возвращает nullptr
```

<a id="sym-1514135"></a>

## FRHIGPUBufferReadback::Unlock

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 76 · function

```
void FRHIGPUBufferReadback::Unlock()
```

AST · строки 76–81

```
78 Вызывает ensure(DestinationStagingBuffers[LastLockGPUIndex])
79 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
80 Вызывает RHICmdList.UnlockStagingBuffer(DestinationStagingBuffers[LastLockGPUIndex])
```

<a id="sym-1514136"></a>

## FRHIGPUBufferReadback::GetGPUSizeBytes

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 83 · function

```
uint64 FRHIGPUBufferReadback::GetGPUSizeBytes() const
```

AST · строки 83–94

```
85 Объявляет — uint64 TotalSize = 0;
86 Цикл — for (uint32 BufferIndex = 0; BufferIndex < UE_ARRAY_COUNT(DestinationStagingBuffers); BufferIndex++)
88   Если (DestinationStagingBuffers[BufferIndex].IsValid())
90     Обновляет TotalSize операцией += с DestinationStagingBuffers[BufferIndex]->GetGPUSizeBytes()
93 Возвращает TotalSize
```

<a id="sym-1514137"></a>

## FRHIGPUTextureReadback::FRHIGPUTextureReadback

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 101 · function

```
FRHIGPUTextureReadback::FRHIGPUTextureReadback(FName RequestName)
```

AST · строки 101–103

```
101 Инициализирует — : FRHIGPUMemoryReadback(RequestName)
102 Пустое тело функции.
```

<a id="sym-1514138"></a>

## FRHIGPUTextureReadback::EnqueueCopy

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 105 · function

```
void FRHIGPUTextureReadback::EnqueueCopy(FRHICommandList & RHICmdList,FRHITexture * SourceTexture,const FIntVector & SourcePosition,uint32 SourceSlice,const FIntVector & Size)
```

AST · строки 105–209

```
107 Вызывает Fence->Clear()
108 Записывает в LastCopyGPUMask значение RHICmdList.GetGPUMask()
110 Если (SourceTexture)
112   Вызывает check(!SourceTexture->IsMultisampled())
114   Перебор — for (uint32 GPUIndex : LastCopyGPUMask)
116     Вызывает SCOPED_GPU_MASK(RHICmdList, FRHIGPUMask::FromIndex(GPUIndex))
119     Объявляет — bool bNeedTextureCreation = true;
121     Если (DestinationStagingTextures[GPUIndex])
123       Если (GRHIGlobals.SupportLinearTextureVolumeFormat)
125         Записывает в bNeedTextureCreation значение DestinationStagingTextures[GPUIndex]->GetDesc().Dimension != SourceTexture->GetDesc().Dimension
127       Иначе
130         Записывает в bNeedTextureCreation значение false
134     Если (bNeedTextureCreation)
136       Объявляет — FIntVector StagingTextureSize;
139       Если (Size.X > 0 && Size.Y > 0)
141         Записывает в StagingTextureSize значение Size
143       Иначе
145         Записывает в StagingTextureSize значение SourceTexture->GetSizeXYZ()
148       Объявляет — FString FenceName = Fence->GetFName().ToString();
150       Объявляет — FRHITextureCreateDesc Desc = FRHITextureCreateDesc(SourceTexture->GetDesc(), ERHIAccess::CopyDest, *FenceName) .SetExtent(StagingTextureSize.X, StagingTextureSize.Y) .SetFlags(ETextureCreateFlags::CPUReadback | ETextureCreateFlags::HideInVisualizeTexture);
154       Если (GRHIGlobals.SupportLinearTextureVolumeFormat)
156         Выбор ветви — switch (Desc.Dimension)
158           Ветка ETextureDimension::Texture2DArray
159           Ветка ETextureDimension::TextureCubeArray
160             Вызывает ensureMsgf(Size.Z <= 1, TEXT("Readback for texture arrays supports only one slice at a time. Texture Name: %s, SourcePosition: (%d, %d, %d), SourceSlice: %u, Size: (%d, %d, %d)."), *SourceTexture->GetName().ToString(), SourcePosition.X, SourcePosition.Y, SourcePosition.Z, SourceSlice, Size.X, Size.Y, Size.Z)
162             Вызывает Desc.SetArraySize(1)
163             Выходит из ближайшего цикла или switch — break;
164           Ветка ETextureDimension::Texture3D
165             Вызывает Desc.SetDepth(StagingTextureSize.Z)
166             Выходит из ближайшего цикла или switch — break;
169       Иначе
171         Вызывает ensureMsgf(Size.Z <= 1, TEXT("Readback for texture arrays/volume texture supports only one slice at a time. Texture Name: %s, SourcePosition: (%d, %d, %d), SourceSlice: %u, Size: (%d, %d, %d)."), *SourceTexture->GetName().ToString(), SourcePosition.X, SourcePosition.Y, SourcePosition.Z, SourceSlice, Size.X, Size.Y, Size.Z)
175         Вызывает Desc.SetArraySize(1)
176         Вызывает Desc.SetDepth(1)
177         Вызывает Desc.SetDimension(ETextureDimension::Texture2D)
180       Записывает в DestinationStagingTextures[GPUIndex] значение RHICmdList.CreateTexture(Desc)
182     Иначе
184       Вызывает RHICmdList.Transition(FRHITransitionInfo(DestinationStagingTextures[GPUIndex], ERHIAccess::CPURead, ERHIAccess::CopyDest))
187     Объявляет — FRHICopyTextureInfo CopyInfo;
190     Если (SourcePosition.X >= 0 && SourcePosition.Y >= 0)
192       Записывает в CopyInfo.SourcePosition значение SourcePosition
195     Если (Size.X > 0 && Size.Y > 0)
197       Записывает в CopyInfo.Size значение Size
200     Записывает в CopyInfo.SourceSliceIndex значение SourceSlice
201     Записывает в CopyInfo.DestSliceIndex значение 0
202     Записывает в CopyInfo.NumSlices значение 1
204     Вызывает RHICmdList.CopyTexture(SourceTexture, DestinationStagingTextures[GPUIndex], CopyInfo)
205     Вызывает RHICmdList.Transition(FRHITransitionInfo(DestinationStagingTextures[GPUIndex], ERHIAccess::CopyDest, ERHIAccess::CPURead))
206     Вызывает RHICmdList.WriteGPUFence(Fence)
```

<a id="sym-1514139"></a>

## FRHIGPUTextureReadback::Lock

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 211 · function

```
void * FRHIGPUTextureReadback::Lock(int32 & OutRowPitchInPixels,int32 * OutBufferHeight)
```

AST · строки 211–241

```
213 Объявляет — uint32 GPUIndex = LastCopyGPUMask.GetFirstIndex();
215 Если (DestinationStagingTextures[GPUIndex])
217   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
219   Записывает в LastLockGPUIndex значение GPUIndex
221   Объявляет — void* ResultsBuffer = nullptr;
222   Объявляет — int32 BufferWidth = 0, BufferHeight = 0;
223   Вызывает RHICmdList.MapStagingSurface(DestinationStagingTextures[GPUIndex], Fence.GetReference(), ResultsBuffer, BufferWidth, BufferHeight, LastLockGPUIndex)
225   Если (OutBufferHeight)
227     Записывает в *OutBufferHeight значение BufferHeight
230   Записывает в OutRowPitchInPixels значение BufferWidth
232   Возвращает ResultsBuffer
235 Записывает в OutRowPitchInPixels значение 0
236 Если (OutBufferHeight)
238   Записывает в *OutBufferHeight значение 0
240 Возвращает nullptr
```

<a id="sym-1514140"></a>

## FRHIGPUTextureReadback::Unlock

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 243 · function

```
void FRHIGPUTextureReadback::Unlock()
```

AST · строки 243–249

```
245 Вызывает ensure(DestinationStagingTextures[LastLockGPUIndex])
247 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
248 Вызывает RHICmdList.UnmapStagingSurface(DestinationStagingTextures[LastLockGPUIndex], LastLockGPUIndex)
```

<a id="sym-1514141"></a>

## FRHIGPUTextureReadback::GetGPUSizeBytes

Source/Runtime/RHI/Private/RHIGPUReadback.cpp, строка 251 · function

```
uint64 FRHIGPUTextureReadback::GetGPUSizeBytes() const
```

AST · строки 251–262

```
253 Объявляет — uint64 TotalSize = 0;
254 Цикл — for (uint32 TextureIndex = 0; TextureIndex < UE_ARRAY_COUNT(DestinationStagingTextures); TextureIndex++)
256   Если (DestinationStagingTextures[TextureIndex].IsValid())
258     Обновляет TotalSize операцией += с DestinationStagingTextures[TextureIndex]->GetDesc().CalcMemorySizeEstimate()
261 Возвращает TotalSize
```

<a id="sym-1514142"></a>

## FRHIGlobals::FRHIGlobals

Source/Runtime/RHI/Private/RHIGlobals.cpp, строка 55 · function

```
FRHIGlobals::FRHIGlobals()
```

AST · строки 55–63

```
57 Вызывает FMemory::Memcpy(DefaultMSAASampleOffsets, GDefaultMSAASampleOffsets, sizeof(GDefaultMSAASampleOffsets))
59 Перебор — for (EShaderPlatform& Platform : ShaderPlatformForFeatureLevel)
61   Записывает в Platform значение SP_NumPlatforms
```

<a id="sym-1514143"></a>

## FRHIGlobals::~FRHIGlobals

Source/Runtime/RHI/Private/RHIGlobals.cpp, строка 65 · prototype

```
FRHIGlobals::~FRHIGlobals()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514144"></a>

## FRHILockTracker::RaiseMismatchError

Source/Runtime/RHI/Private/RHILockTracker.cpp, строка 8 · function

```
void FRHILockTracker::RaiseMismatchError()
```

Передаёт управление UE_LOGF с аргументами LogRHI, Fatal, "Mismatched RHI buffer locks.". Сам вызов записан как отдельная инструкция.

AST · строки 8–11

```
10 Вызывает UE_LOGF(LogRHI, Fatal, "Mismatched RHI buffer locks.")
```

<a id="sym-1514145"></a>

## FRHIResourceCollection::FRHIResourceCollection

Source/Runtime/RHI/Private/RHIResourceCollection.cpp, строка 6 · function

```
FRHIResourceCollection::FRHIResourceCollection(TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

AST · строки 6–17

```
7 Инициализирует — : FRHIResource(RRT_ResourceCollection) , Members(InMembers)
10 Перебор — for (const FRHIResourceCollectionMember& Member : Members)
12   Если (Member.Resource)
14     Вызывает Member.Resource->AddRef()
```

<a id="sym-1514146"></a>

## FRHIResourceCollection::~FRHIResourceCollection

Source/Runtime/RHI/Private/RHIResourceCollection.cpp, строка 19 · function

```
FRHIResourceCollection::~FRHIResourceCollection()
```

AST · строки 19–28

```
21 Перебор — for (const FRHIResourceCollectionMember& Member : Members)
23   Если (Member.Resource)
25     Вызывает Member.Resource->Release()
```

<a id="sym-1514147"></a>

## FRHIResourceCollection::UpdateMember

Source/Runtime/RHI/Private/RHIResourceCollection.cpp, строка 30 · function

```
void FRHIResourceCollection::UpdateMember(int32 Index,FRHIResourceCollectionMember InMember)
```

AST · строки 30–50

```
32 Если (Index >= 0 && Index < Members.Num())
34   Объявляет — FRHIResourceCollectionMember& ExistingMember = Members[Index];
35   Если (ExistingMember.Resource != InMember.Resource)
37     Если (InMember.Resource)
39       Вызывает InMember.Resource->AddRef()
42     Если (ExistingMember.Resource)
44       Вызывает ExistingMember.Resource->Release()
47     Записывает в ExistingMember значение InMember
```

<a id="sym-1514148"></a>

## FRHIResourceCollection::UpdateMembers

Source/Runtime/RHI/Private/RHIResourceCollection.cpp, строка 52 · function

```
void FRHIResourceCollection::UpdateMembers(int32 StartIndex,TConstArrayView<FRHIResourceCollectionMember> NewMembers)
```

AST · строки 52–58

```
54 Цикл — for (int32 NewMemberIndex = 0; NewMemberIndex < NewMembers.Num(); NewMemberIndex++)
56   Вызывает UpdateMember(StartIndex + NewMemberIndex, NewMembers[NewMemberIndex])
```

<a id="sym-1514149"></a>

## FRHIResourceCollection::GetBindlessHandle

Source/Runtime/RHI/Private/RHIResourceCollection.cpp, строка 60 · function

```
FRHIDescriptorHandle FRHIResourceCollection::GetBindlessHandle() const
```

Возвращает результат FRHIDescriptorHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1514150"></a>

## FRHIResource::FRHIResource

Source/Runtime/RHI/Private/RHIResources.cpp, строка 20 · function

```
FRHIResource::FRHIResource(ERHIResourceType InResourceType)
```

AST · строки 20–31

```
21 Инициализирует — : ResourceType(InResourceType) , bCommitted(true) , bAllowExtendLifetime(true) #if RHI_ENABLE_RESOURCE_INFO , bBeingTracked(false)
28 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
29   Вызывает BeginTrackingResource(this)
```

<a id="sym-1514151"></a>

## FRHIResource::~FRHIResource

Source/Runtime/RHI/Private/RHIResources.cpp, строка 33 · function

```
FRHIResource::~FRHIResource()
```

AST · строки 33–44

```
35 Ветка препроцессора — #if DO_CHECK
36   Вызывает check(IsEngineExitRequested() || CurrentlyDeleting == this)
37   Вызывает check(AtomicFlags.GetNumRefs(std::memory_order_relaxed) == 0)
38   Записывает в CurrentlyDeleting значение nullptr
41 Ветка препроцессора — #if RHI_ENABLE_RESOURCE_INFO
42   Вызывает EndTrackingResource(this)
```

<a id="sym-1514152"></a>

## FRHIResource::MarkForDelete

Source/Runtime/RHI/Private/RHIResources.cpp, строка 46 · function

```
void FRHIResource::MarkForDelete() const
```

AST · строки 46–59

```
48 Если (!AtomicFlags.MarkForDelete(std::memory_order_release))
50   Если (bAllowExtendLifetime)
52     Вызывает PendingDeletesWithLifetimeExtension.ProduceItem(const_cast<FRHIResource*>(this))
54   Иначе
56     Вызывает PendingDeletes.ProduceItem(const_cast<FRHIResource*>(this))
```

<a id="sym-1514153"></a>

## FRHIResource::DeleteResources

Source/Runtime/RHI/Private/RHIResources.cpp, строка 61 · function

```
void FRHIResource::DeleteResources(TArray<FRHIResource * > const & Resources)
```

AST · строки 61–77

```
63 Перебор — for (FRHIResource* Resource : Resources)
65   Если (Resource->AtomicFlags.Deleting())
67     Ветка препроцессора — #if DO_CHECK
68       Записывает в CurrentlyDeleting значение Resource
70     Операция — delete Resource
72     Ветка препроцессора — #if DO_CHECK
73       Вызывает check(CurrentlyDeleting == nullptr)
```

<a id="sym-1514154"></a>

## RHIResourceLifetimeAddRef

Source/Runtime/RHI/Private/RHIResources.cpp, строка 83 · function

```
void RHIResourceLifetimeAddRef(int32 NumRefs)
```

AST · строки 83–87

```
85 Вызывает check(IsInRenderingThread())
86 Обновляет GRHIResourceLifetimeRefCount операцией += с NumRefs
```

<a id="sym-1514155"></a>

## RHIResourceLifetimeReleaseRef

Source/Runtime/RHI/Private/RHIResources.cpp, строка 89 · function

```
void RHIResourceLifetimeReleaseRef(FRHICommandListImmediate & RHICmdList,int32 NumRefs)
```

AST · строки 89–100

```
91 Вызывает check(IsInRenderingThread())
93 Объявляет — int32 RefCount = GRHIResourceLifetimeRefCount -= NumRefs;
94 Вызывает check(RefCount >= 0)
96 Если (!RefCount)
98   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread, ERHISubmitFlags::DeleteResources)
```

<a id="sym-1514156"></a>

## FRHIResource::GatherResourcesToDelete

Source/Runtime/RHI/Private/RHIResources.cpp, строка 102 · function

```
void FRHIResource::GatherResourcesToDelete(TArray<FRHIResource * > & OutResources,bool bIncludeExtendedLifetimeResources)
```

AST · строки 102–117

```
104 Вызывает SCOPE_CYCLE_COUNTER(STAT_GatherDeletedResources)
105 Если (bIncludeExtendedLifetimeResources)
107   Вызывает PendingDeletesWithLifetimeExtension.ConsumeAllLifo([&OutResources](FRHIResource* Resource) { OutResources.Emplace(Resource); })
113 Вызывает PendingDeletes.ConsumeAllLifo([&OutResources](FRHIResource* Resource) { OutResources.Emplace(Resource); })
```

<a id="sym-1514157"></a>

## FRHIResource::GatherResourcesToDelete::__anoncd61f8830102

Source/Runtime/RHI/Private/RHIResources.cpp, строка 108 · function

```
FRHIResource::GatherResourcesToDelete::__anoncd61f8830102(FRHIResource* Resource)
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [&OutResources]
109 Вызывает OutResources.Emplace(Resource)
```

<a id="sym-1514158"></a>

## FRHIResource::GatherResourcesToDelete::__anoncd61f8830202

Source/Runtime/RHI/Private/RHIResources.cpp, строка 114 · function

```
FRHIResource::GatherResourcesToDelete::__anoncd61f8830202(FRHIResource* Resource)
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [&OutResources]
115 Вызывает OutResources.Emplace(Resource)
```

<a id="sym-1514159"></a>

## FRHIBuffer::FRHIBuffer

Source/Runtime/RHI/Private/RHIResources.cpp, строка 119 · function

```
FRHIBuffer::FRHIBuffer(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 119–126

```
120 Инициализирует — : FRHIViewableResource(RRT_Buffer, CreateDesc.InitialState, CreateDesc.DebugName, CreateDesc.OwnerName) #if ENABLE_RHI_VALIDATION , RHIValidation::FBufferResource(CreateDesc) #endif , Desc(CreateDesc)
125 Пустое тело функции.
```

<a id="sym-1514160"></a>

## FRHITexture::FRHITexture

Source/Runtime/RHI/Private/RHIResources.cpp, строка 128 · function

```
FRHITexture::FRHITexture(const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 128–135

```
129 Инициализирует — : FRHIViewableResource(RRT_Texture, CreateDesc.InitialState, CreateDesc.DebugName, CreateDesc.OwnerName) #if ENABLE_RHI_VALIDATION , RHIValidation::FTextureResource(CreateDesc) #endif , TextureDesc(CreateDesc)
134 Пустое тело функции.
```

<a id="sym-1514161"></a>

## FRHITexture::FRHITexture

Source/Runtime/RHI/Private/RHIResources.cpp, строка 137 · function

```
FRHITexture::FRHITexture(ERHIResourceType InResourceType)
```

AST · строки 137–141

```
138 Инициализирует — : FRHIViewableResource(InResourceType, ERHIAccess::Unknown, nullptr, NAME_None)
140 Вызывает check(InResourceType == RRT_TextureReference)
```

<a id="sym-1514162"></a>

## FRHITexture::SetName

Source/Runtime/RHI/Private/RHIResources.cpp, строка 143 · function

```
void FRHITexture::SetName(FName InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в Name значение InName
```

<a id="sym-1514163"></a>

## FRHIViewDesc::GetBufferTypeString

Source/Runtime/RHI/Private/RHIResources.cpp, строка 148 · function

```
const TCHAR * FRHIViewDesc::GetBufferTypeString(FRHIViewDesc::EBufferType BufferType)
```

AST · строки 148–160

```
150 Выбор ветви — switch (BufferType)
152   Ветка FRHIViewDesc::EBufferType::Unknown
152     Возвращает TEXT("Unknown")
153   Ветка FRHIViewDesc::EBufferType::Typed
153     Возвращает TEXT("Typed")
154   Ветка FRHIViewDesc::EBufferType::Structured
154     Возвращает TEXT("Structured")
155   Ветка FRHIViewDesc::EBufferType::AccelerationStructure
155     Возвращает TEXT("AccelerationStructure")
156   Ветка FRHIViewDesc::EBufferType::Raw
156     Возвращает TEXT("Raw")
157   Ветка default
157     Вызывает checkf(false, TEXT("Missing FRHIViewDesc::EBufferType %d"), int32{EnumToUnderlyingType(BufferType)})
159 Возвращает TEXT("")
```

<a id="sym-1514164"></a>

## FRHIViewDesc::GetTextureDimensionString

Source/Runtime/RHI/Private/RHIResources.cpp, строка 162 · function

```
const TCHAR * FRHIViewDesc::GetTextureDimensionString(FRHIViewDesc::EDimension Dimension)
```

AST · строки 162–175

```
164 Выбор ветви — switch (Dimension)
166   Ветка EDimension::Texture2D
166     Возвращает TEXT("Texture2D")
167   Ветка EDimension::Texture2DArray
167     Возвращает TEXT("Texture2DArray")
168   Ветка EDimension::Texture3D
168     Возвращает TEXT("Texture3D")
169   Ветка EDimension::TextureCube
169     Возвращает TEXT("TextureCube")
170   Ветка EDimension::TextureCubeArray
170     Возвращает TEXT("TextureCubeArray")
171   Ветка default
171     Вызывает checkf(false, TEXT("Missing FRHIViewDesc::EDimension %d"), int32{EnumToUnderlyingType(Dimension)})
174 Возвращает TEXT("")
```

<a id="sym-1514165"></a>

## FRHIViewDesc::FBuffer::GetViewInfo

Source/Runtime/RHI/Private/RHIResources.cpp, строка 176 · function

```
FRHIViewDesc::FBuffer::FViewInfo FRHIViewDesc::FBuffer::GetViewInfo(FRHIBuffer * TargetBuffer) const
```

Границы Ctags с фрагментами · строки 176–271

```
178 Вызывает check(TargetBuffer)
179 Вызывает checkf(BufferType != EBufferType::Unknown, TEXT("A buffer type must be specified when creating a buffer view. Use SetType() or SetTypeFromBuffer()."))
181 Объявляет — FRHIBufferDesc const& Desc = TargetBuffer->GetDesc();
182 Если (Desc.IsNull())
184   Объявляет — FViewInfo Info = {};
185   Записывает в Info.bNullView значение true
186   Возвращает Info
189 Объявляет — FViewInfo Info = {};
190 Записывает в Info.BufferType значение BufferType
191 Записывает в Info.Format значение Format
194 Выбор ветви — switch (Info.BufferType)
196   Ветка default
197     Вызывает checkNoEntry()
198     Операция — [[fallthrough]];
200   Ветка EBufferType::Typed
201     Вызывает checkf(!EnumHasAnyFlags(Desc.Usage, BUF_StructuredBuffer | BUF_AccelerationStructure), TEXT("Cannot create typed views of structured buffers, or ray tracing acceleration structures."))
202     Вызывает checkf(Format != PF_Unknown, TEXT("Format cannot be unknown for typed buffers."))
203     Вызывает checkf(Stride == 0, TEXT("Do not specify a stride for typed buffer views."))
204     Вызывает checkf((OffsetInBytes % RHIGetMinimumAlignmentForBufferBackedSRV(Info.Format)) == 0, TEXT("Buffer OffsetInBytes (%d) must be a multiple of the minimum alignment (%" UINT64_FMT ") supported by the RHI for format (%d: %s)."), OffsetInBytes, RHIGetMinimumAlignmentForBufferBackedSRV(Info.Format), Info.Format, GPixelFormats[Info.Format].Name )
212     Записывает в Info.StrideInBytes значение GPixelFormats[Info.Format].BlockBytes
213     Выходит из ближайшего цикла или switch — break;
215   Ветка EBufferType::Structured
216     Вызывает checkf(EnumHasAnyFlags(Desc.Usage, BUF_StructuredBuffer), TEXT("The buffer descriptor is not a structured buffer, so is incompatible with this view type."))
217     Вызывает checkf(Format == PF_Unknown, TEXT("Structured buffer views should not specify a format."))
220     Записывает в Info.StrideInBytes значение Stride == 0 ? Desc.Stride : Stride
221     Вызывает checkf(Info.StrideInBytes > 0, TEXT("Stride for structured buffers must be set by the view, or on the underlying buffer resource."))
222     Вызывает checkf((OffsetInBytes % Info.StrideInBytes) == 0, TEXT("OffsetInBytes (%d) must be a multiple of element stride (%d)."), OffsetInBytes, Info.StrideInBytes)
223     Выходит из ближайшего цикла или switch — break;
225   Ветка EBufferType::AccelerationStructure
226     Вызывает checkf(EnumHasAnyFlags(Desc.Usage, BUF_AccelerationStructure), TEXT("The buffer descriptor is not a ray tracing acceleration structure, so is incompatible with this view type."))
227     Вызывает checkf(Format == PF_Unknown, TEXT("Acceleration structure views should not specify a format."))
228     Вызывает checkf(RayTracingScene != nullptr, TEXT("RayTracingScene must be specified when creating view of ray tracing acceleration structures."))
231     Записывает в Info.StrideInBytes значение 1
232     Выходит из ближайшего цикла или switch — break;
234   Ветка EBufferType::Raw
235     Вызывает checkf(GRHIGlobals.SupportsRawViewsForAnyBuffer || EnumHasAnyFlags(Desc.Usage, BUF_ByteAddressBuffer), TEXT("The current RHI does not support raw access to buffers created without the BUF_ByteAddressBuffer usage flag."))
236     Вызывает checkf(Format == PF_Unknown, TEXT("Raw buffer views should not specify a format."))
237     Вызывает checkf(Stride == 0, TEXT("Do not specify a stride for raw buffer views."))
238     Вызывает checkf((OffsetInBytes % 16) == 0, TEXT("The byte offset of raw views must be a multiple of 16 (specified offset: %d)."), OffsetInBytes)
241     Записывает в Info.StrideInBytes значение sizeof(uint32)
242     Записывает в Info.Format значение PF_Unknown
243     Выходит из ближайшего цикла или switch — break;
246 Вызывает checkf(OffsetInBytes < Desc.Size, TEXT("Buffer byte offset (%d) is out of bounds (size: %d)."), OffsetInBytes, Desc.Size)
247 Записывает в Info.OffsetInBytes значение OffsetInBytes
250 Вызывает checkf(Info.BufferType == EBufferType::AccelerationStructure || (OffsetInBytes == 0 || NumElements > 0), TEXT("NumElements field must be non-zero if a byte offset is used."))
253 Записывает в Info.NumElements значение (Info.BufferType == EBufferType::AccelerationStructure || NumElements == 0) ? (Desc.Size - OffsetInBytes) / Info.StrideInBytes : NumElements
254 Записывает в Info.SizeInBytes значение Info.NumElements * Info.StrideInBytes
256 Вызывает checkf(Info.OffsetInBytes + Info.SizeInBytes <= Desc.Size, TEXT("The bounds of the view (offset: %d, size in bytes: %d, stride: %d, num elements: %d) exceeds the size of the underlying buffer (%d bytes)."), Info.OffsetInBytes, Info.SizeInBytes, Info.StrideInBytes, Info.NumElements, Desc.Size)
264 Вызывает checkf(Info.Format == PF_Unknown || GPixelFormats[Info.Format].Supported, TEXT("Unsupported format (%d: %s) requested in view of buffer resource: %s") , Info.Format , GPixelFormats[Info.Format].Name , *TargetBuffer->GetName().ToString() )
270 Возвращает Info
```

<a id="sym-1514166"></a>

## FRHIViewDesc::FBufferSRV::GetViewInfo

Source/Runtime/RHI/Private/RHIResources.cpp, строка 273 · function

```
FRHIViewDesc::FBufferSRV::FViewInfo FRHIViewDesc::FBufferSRV::GetViewInfo(FRHIBuffer * TargetBuffer) const
```

Границы Ctags · строки 273–277

```
275 Вызывает check(ViewType == EViewType::BufferSRV)
276 Возвращает FViewInfo { FBuffer::GetViewInfo(TargetBuffer) }
```

<a id="sym-1514167"></a>

## FRHIViewDesc::FBufferUAV::GetViewInfo

Source/Runtime/RHI/Private/RHIResources.cpp, строка 279 · function

```
FRHIViewDesc::FBufferUAV::FViewInfo FRHIViewDesc::FBufferUAV::GetViewInfo(FRHIBuffer * TargetBuffer) const
```

Границы Ctags · строки 279–289

```
281 Вызывает check(ViewType == EViewType::BufferUAV)
282 Объявляет — FViewInfo Info = { FBuffer::GetViewInfo(TargetBuffer) };
285 Записывает в Info.bAtomicCounter значение bAtomicCounter
286 Записывает в Info.bAppendBuffer значение bAppendBuffer
288 Возвращает Info
```

<a id="sym-1514168"></a>

## FRHIViewDesc::FTexture::GetViewInfo

Source/Runtime/RHI/Private/RHIResources.cpp, строка 291 · function

```
FRHIViewDesc::FTexture::FViewInfo FRHIViewDesc::FTexture::GetViewInfo(FRHITexture * TargetTexture) const
```

Границы Ctags · строки 291–401

```
293 Вызывает check(TargetTexture)
294 Вызывает checkf(Dimension != EDimension::Unknown, TEXT("A texture dimension must be specified when creating a texture view. Use SetDimension() or SetDimensionFromTexture()."))
296 Объявляет — FRHITextureDesc const& Desc = TargetTexture->GetDesc();
298 Вызывает checkf(!Desc.IsTexture3D() || Dimension == EDimension::Texture3D, TEXT("Views of 3D textures must use 3D dimension."))
299 Вызывает checkf(Desc.IsTexture3D() || Dimension != EDimension::Texture3D, TEXT("The underlying texture resource must be a 3D texture to create a 3D dimension view."))
300 Вызывает checkf(Desc.IsTextureCube() || (Dimension != EDimension::TextureCube && Dimension != EDimension::TextureCubeArray), TEXT("The underlying texture resource must be a cube (or cube array) to create a cube dimension view."))
302 Вызывает checkf(MipRange.Num > 0 || MipRange.First == 0, TEXT("MipRange.Num cannot be zero, unless creating a view of the entire range."))
303 Вызывает checkf(MipRange.First + MipRange.Num <= Desc.NumMips, TEXT("Mip range (first: %d, num: %d) is out of bounds for texture description (num mips: %d)."), MipRange.First, MipRange.Num, Desc.NumMips )
309 Вызывает checkf(ArrayRange.Num > 0 || ArrayRange.First == 0, TEXT("ArrayRange.Num cannot be zero, unless creating a view of the entire range."))
311 Ветка препроцессора — #if DO_CHECK
314   Объявляет — uint16 TextureArraySize = Desc.IsTextureCube() ? Desc.ArraySize * 6 : Desc.ArraySize;
315   Объявляет — uint16 ViewArrayFirst = ArrayRange.First;
316   Объявляет — uint16 ViewArrayNum = ArrayRange.Num == 0 ? Desc.ArraySize : ArrayRange.Num;
318   Объявляет — bool bIsCubeView = false;
319   Если (Dimension == EDimension::TextureCube || Dimension == EDimension::TextureCubeArray)
321     Записывает в bIsCubeView значение true
322     Обновляет ViewArrayFirst операцией *= с 6
323     Обновляет ViewArrayNum операцией *= с 6
326   Объявляет — uint16 SliceDividerForCheckMessage = bIsCubeView ? 6 : 1;
327   Вызывает checkf(ViewArrayFirst + ViewArrayNum <= TextureArraySize, TEXT("Array range (first: %d, num: %d) is out of bounds for texture description (array size: %d)."), ViewArrayFirst / SliceDividerForCheckMessage, ViewArrayNum / SliceDividerForCheckMessage, TextureArraySize / SliceDividerForCheckMessage )
337 Объявляет — uint16 AdjustedTextureArraySize = Desc.ArraySize;
338 Если (Dimension == EDimension::Texture2DArray && Desc.IsTextureCube())
340   Обновляет AdjustedTextureArraySize операцией *= с 6
343 Объявляет — FViewInfo Info = {};
344 Записывает в Info.Format значение Format == PF_Unknown ? Desc.Format : Format
345 Записывает в Info.Plane значение Plane
346 Записывает в Info.Dimension значение Dimension
348 Выбор ветви — switch (Plane)
350   Ветка default
351     Вызывает checkNoEntry()
352     Операция — [[fallthrough]];
354   Ветка ERHITexturePlane::Primary
355   Ветка ERHITexturePlane::PrimaryCompressed
358     Если (Format == PF_X24_G8)
360       Вызывает check(EnumHasAnyFlags(Desc.Flags, TexCreate_DepthStencilTargetable))
361       Записывает в Info.Plane значение ERHITexturePlane::Stencil
363     Выходит из ближайшего цикла или switch — break;
365   Ветка ERHITexturePlane::Stencil
366     Вызывает check(EnumHasAnyFlags(Desc.Flags, TexCreate_DepthStencilTargetable))
367     Если (Format == PF_Unknown)
369       Записывает в Info.Format значение PF_X24_G8
371     Выходит из ближайшего цикла или switch — break;
373   Ветка ERHITexturePlane::HTile
374     Вызывает check(EnumHasAnyFlags(Desc.Flags, TexCreate_DepthStencilTargetable))
375     Выходит из ближайшего цикла или switch — break;
377   Ветка ERHITexturePlane::Depth
378   Ветка ERHITexturePlane::FMask
379   Ветка ERHITexturePlane::CMask
380     Выходит из ближайшего цикла или switch — break;
383 Вызывает checkf(Info.Format == PF_Unknown || GPixelFormats[Info.Format].Supported, TEXT("Unsupported format (%d: %s) requested in view of texture resource: %s") , Info.Format , GPixelFormats[Info.Format].Name , *TargetTexture->GetName().ToString() )
389 Записывает в Info.ArrayRange.First значение ArrayRange.First
390 Записывает в Info.ArrayRange.Num значение ArrayRange.Num == 0 ? AdjustedTextureArraySize : ArrayRange.Num
391 Записывает в Info.bAllSlices значение Info.ArrayRange.First == 0 && Info.ArrayRange.Num == AdjustedTextureArraySize
400 Возвращает Info
```

<a id="sym-1514169"></a>

## FRHIViewDesc::FTextureSRV::GetViewInfo

Source/Runtime/RHI/Private/RHIResources.cpp, строка 403 · function

```
FRHIViewDesc::FTextureSRV::FViewInfo FRHIViewDesc::FTextureSRV::GetViewInfo(FRHITexture * TargetTexture) const
```

Границы Ctags · строки 403–418

```
405 Вызывает check(ViewType == EViewType::TextureSRV)
406 Вызывает check(TargetTexture)
407 Объявляет — FRHITextureDesc const& Desc = TargetTexture->GetDesc();
409 Объявляет — FViewInfo Info = { FTexture::GetViewInfo(TargetTexture) };
411 Записывает в Info.MipRange.First значение MipRange.First
412 Записывает в Info.MipRange.Num значение MipRange.Num == 0 ? Desc.NumMips : MipRange.Num
413 Записывает в Info.bAllMips значение Info.MipRange.First == 0 && Info.MipRange.Num == Desc.NumMips
415 Записывает в Info.bSRGB значение bDisableSRGB ? false : EnumHasAnyFlags(Desc.Flags, TexCreate_SRGB)
417 Возвращает Info
```

<a id="sym-1514170"></a>

## FRHIViewDesc::FTextureUAV::GetViewInfo

Source/Runtime/RHI/Private/RHIResources.cpp, строка 420 · function

```
FRHIViewDesc::FTextureUAV::FViewInfo FRHIViewDesc::FTextureUAV::GetViewInfo(FRHITexture * TargetTexture) const
```

Границы Ctags · строки 420–437

```
422 Вызывает check(ViewType == EViewType::TextureUAV)
423 Вызывает check(TargetTexture)
424 Объявляет — FRHITextureDesc const& Desc = TargetTexture->GetDesc();
426 Объявляет — FViewInfo Info = { FTexture::GetViewInfo(TargetTexture) };
427 Записывает в Info.MipLevel значение MipRange.First
428 Вызывает check(MipRange.Num == 1)
430 Вызывает checkf(Desc.NumSamples == 1, TEXT("Cannot create an unordered access view of a multisampled texture."))
431 Вызывает checkf(Info.MipLevel <= Desc.NumMips, TEXT("Mip level (%d) is out of bounds for texture description (Num Mips: %d)."), Info.MipLevel, Desc.NumMips)
434 Записывает в Info.bAllMips значение Desc.NumMips == 1
436 Возвращает Info
```

<a id="sym-1514171"></a>

## offsetof

Source/Runtime/RHI/Private/RHIResources.cpp, строка 439 · prototype

```
static_assert (==offsetof (FRHIUniformBufferResourceInitializer,MemberOffset),"FRHIUniformBufferResource must be identical to FRHIUniformBufferResourceInitializer") offsetof(FRHIUniformBufferResource,MemberOffset)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-1514172"></a>

## offsetof

Source/Runtime/RHI/Private/RHIResources.cpp, строка 440 · prototype

```
static_assert (==offsetof (FRHIUniformBufferResourceInitializer,MemberType),"FRHIUniformBufferResource must be identical to FRHIUniformBufferResourceInitializer") offsetof(FRHIUniformBufferResource,MemberType)
```

[Одноимённые определения макроса](macros.md#macro-2329)

<a id="sym-1514173"></a>

## FRHIUniformBufferLayout::FRHIUniformBufferLayout

Source/Runtime/RHI/Private/RHIResources.cpp, строка 449 · function

```
FRHIUniformBufferLayout::FRHIUniformBufferLayout(const FRHIUniformBufferLayoutInitializer & Initializer)
```

AST · строки 449–465

```
450 Инициализирует — : FRHIResource(RRT_UniformBufferLayout) , Name(Initializer.GetDebugName()) , Resources(TConstArrayView<FRHIUniformBufferResourceInitializer>(Initializer.Resources)) , GraphResources(TConstArrayView<FRHIUniformBufferResourceInitializer>(Initializer.GraphResources)) , GraphTextures(TConstArrayView<FRHIUniformBufferResourceInitializer>(Initializer.GraphTextures)) , GraphBuffers(TConstArrayView<FRHIUniformBufferResourceInitializer>(Initializer.GraphBuffers)) , GraphUniformBuffers(TConstArrayView<FRHIUniformBufferResourceInitializer>(Initializer.GraphUniformBuffers)) , UniformBuffers(TConstArrayView<FRHIUniformBufferResourceInitializer>(Initializer.UniformBuffers)) , Hash(Initializer.GetHash()) , ConstantBufferSize(Initializer.ConstantBufferSize) , RenderTargetsOffset(Initializer.RenderTargetsOffset) , StaticSlot(Initializer.StaticSlot) , BindingFlags(Initializer.BindingFlags) , Flags(Initializer.Flags)
464 Пустое тело функции.
```

<a id="sym-1514174"></a>

## FRHIUniformBuffer::~FRHIUniformBuffer

Source/Runtime/RHI/Private/RHIResources.cpp, строка 467 · function

```
FRHIUniformBuffer::~FRHIUniformBuffer()
```

AST · строки 467–472

```
469 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
470   Вызывает UE::RHI::UniformBufferContentMap::Remove(this)
```

<a id="sym-1514175"></a>

## UE::RHI::UniformBufferContentMap::Update

Source/Runtime/RHI/Private/RHIResources.cpp, строка 487 · function

```
void UE::RHI::UniformBufferContentMap::Update(const FRHIUniformBuffer * InUniformBuffer,const void * Contents)
```

AST · строки 487–502

```
489 Если (GRHIUniformBufferContentMapEnable)
491   Вызывает check(InUniformBuffer)
492   Объявляет — FScopeLock ScopeLock(&CriticalSection);
493   Если (Contents)
495     Вызывает UniformBufferContentMap.Emplace(InUniformBuffer, TArray<uint8>((const uint8*)Contents, InUniformBuffer->GetSize()))
497   Иначе
499     Вызывает UniformBufferContentMap.Emplace(InUniformBuffer, TArray<uint8>())
```

<a id="sym-1514176"></a>

## UE::RHI::UniformBufferContentMap::Remove

Source/Runtime/RHI/Private/RHIResources.cpp, строка 504 · function

```
void UE::RHI::UniformBufferContentMap::Remove(const FRHIUniformBuffer * InUniformBuffer)
```

AST · строки 504–512

```
506 Если (GRHIUniformBufferContentMapEnable)
508   Вызывает check(InUniformBuffer)
509   Объявляет — FScopeLock ScopeLock(&CriticalSection);
510   Вызывает UniformBufferContentMap.Remove(InUniformBuffer)
```

<a id="sym-1514177"></a>

## UE::RHI::UniformBufferContentMap::Get

Source/Runtime/RHI/Private/RHIResources.cpp, строка 514 · function

```
const void * UE::RHI::UniformBufferContentMap::Get(const FRHIUniformBuffer * InUniformBuffer)
```

AST · строки 514–524

```
516 Если (GRHIUniformBufferContentMapEnable)
518   Вызывает check(InUniformBuffer)
519   Объявляет — FScopeLock ScopeLock(&CriticalSection);
520   Объявляет — TArray<uint8>* Result = UniformBufferContentMap.Find(InUniformBuffer);
521   Возвращает (Result != nullptr) ? (void*)Result->GetData() : nullptr
523 Возвращает nullptr
```

<a id="sym-1514178"></a>

## FRHIRayTracingScene::SetReferencedResources

Source/Runtime/RHI/Private/RHIResources.cpp, строка 528 · function

```
void FRHIRayTracingScene::SetReferencedResources(TConstArrayView<FRHIRayTracingGeometry * > InReferencedGeometries,TConstArrayView<FRHIBuffer * > InReferencedBuffers)
```

AST · строки 528–543

```
530 Вызывает ReferencedGeometries.Empty(InReferencedGeometries.Num())
532 Перебор — for (FRHIRayTracingGeometry* ReferencedGeometry : InReferencedGeometries)
534   Вызывает ReferencedGeometries.Add(ReferencedGeometry)
537 Вызывает ReferencedBuffers.Empty(InReferencedBuffers.Num())
539 Перебор — for (FRHIBuffer* ReferencedBuffer : InReferencedBuffers)
541   Вызывает ReferencedBuffers.Add(ReferencedBuffer)
```

<a id="sym-1514179"></a>

## FRayTracingPipelineStateInitializer::GetMaxLocalBindingDataSize

Source/Runtime/RHI/Private/RHIResources.cpp, строка 545 · function

```
uint32 FRayTracingPipelineStateInitializer::GetMaxLocalBindingDataSize() const
```

AST · строки 545–564

```
547 Объявляет — uint32 MaxLocalBindingDataSize = 0;
550 Перебор — for (FRHIRayTracingShader* Shader : MissTable)
552   Записывает в MaxLocalBindingDataSize значение FMath::Max(MaxLocalBindingDataSize, Shader->LocalBindingDataSize)
554 Перебор — for (FRHIRayTracingShader* Shader : HitGroupTable)
556   Записывает в MaxLocalBindingDataSize значение FMath::Max(MaxLocalBindingDataSize, Shader->LocalBindingDataSize)
558 Перебор — for (FRHIRayTracingShader* Shader : CallableTable)
560   Записывает в MaxLocalBindingDataSize значение FMath::Max(MaxLocalBindingDataSize, Shader->LocalBindingDataSize)
563 Возвращает MaxLocalBindingDataSize
```

<a id="sym-1514180"></a>

## UE::RHIShaderPlatformConfig::GetShaderFormatConfigCacheIni

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 13 · function

```
FConfigCacheIni * UE::RHIShaderPlatformConfig::GetShaderFormatConfigCacheIni(FName ShaderFormat)
```

Границы Ctags · строки 13–23

```
15 Ветка препроцессора — #if WITH_EDITOR
16   Если (ITargetPlatform* TargetPlatform = GetTargetPlatformManager()->FindTargetPlatformWithSupport(TEXT("ShaderFormat"), ShaderFormat))
18     Возвращает TargetPlatform->GetConfigSystem()
22 Возвращает GConfig
```

<a id="sym-1514181"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionNameForShaderPlatform

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 25 · function

```
void UE::RHIShaderPlatformConfig::GetConfigSectionNameForShaderPlatform(FStringBuilderBase & OutSectionName,EShaderPlatform ShaderPlatform)
```

Границы Ctags · строки 25–29

```
27 Вызывает FDataDrivenShaderPlatformInfo::GetName(ShaderPlatform).ToString(OutSectionName)
28 Вызывает OutSectionName.InsertAt(0, TEXT("ShaderPlatformConfig "))
```

<a id="sym-1514182"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 31 · function

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(FConfigCacheIni * Config,EShaderPlatform ShaderPlatform,FStringBuilderBase & OutSectionName)
```

Границы Ctags · строки 31–36

```
33 Вызывает GetConfigSectionNameForShaderPlatform(OutSectionName, ShaderPlatform)
35 Возвращает Config->GetSection(*OutSectionName, false, GEngineIni)
```

<a id="sym-1514183"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 38 · function

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(EShaderPlatform ShaderPlatform,FStringBuilderBase & OutSectionName)
```

Границы Ctags · строки 38–47

```
40 Объявляет — const FName ShaderFormat = FDataDrivenShaderPlatformInfo::GetShaderFormat(ShaderPlatform);
41 Если (FConfigCacheIni* Config = UE::RHIShaderPlatformConfig::GetShaderFormatConfigCacheIni(ShaderFormat))
43   Возвращает GetConfigSectionForShaderPlatform(Config, ShaderPlatform, OutSectionName)
46 Возвращает nullptr
```

<a id="sym-1514184"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 49 · function

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(FConfigCacheIni * Config,EShaderPlatform ShaderPlatform)
```

Границы Ctags · строки 49–53

```
51 Объявляет — TStringBuilder<64> SectionName;
52 Возвращает GetConfigSectionForShaderPlatform(Config, ShaderPlatform, SectionName)
```

<a id="sym-1514185"></a>

## UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 55 · function

```
const FConfigSection * UE::RHIShaderPlatformConfig::GetConfigSectionForShaderPlatform(EShaderPlatform ShaderPlatform)
```

Границы Ctags · строки 55–59

```
57 Объявляет — TStringBuilder<64> SectionName;
58 Возвращает GetConfigSectionForShaderPlatform(ShaderPlatform, SectionName)
```

<a id="sym-1514186"></a>

## UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 61 · function

```
const FConfigValue * UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform(FConfigCacheIni * Config,EShaderPlatform ShaderPlatform,FStringView SettingName)
```

Границы Ctags · строки 61–69

```
63 Если (const FConfigSection* ConfigSection = GetConfigSectionForShaderPlatform(Config, ShaderPlatform))
65   Возвращает ConfigSection->Find(FName(SettingName))
68 Возвращает nullptr
```

<a id="sym-1514187"></a>

## UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform

Source/Runtime/RHI/Private/RHIShaderPlatformConfig.cpp, строка 71 · function

```
const FConfigValue * UE::RHIShaderPlatformConfig::GetConfigValueForShaderPlatform(EShaderPlatform ShaderPlatform,FStringView SettingName)
```

Границы Ctags · строки 71–79

```
73 Если (const FConfigSection* ConfigSection = GetConfigSectionForShaderPlatform(ShaderPlatform))
75   Возвращает ConfigSection->Find(FName(SettingName))
78 Возвращает nullptr
```

<a id="sym-1514188"></a>

## FStaticShaderPlatformNames::FStaticShaderPlatformNames

Source/Runtime/RHI/Private/RHIStaticShaderPlatformNames.cpp, строка 6 · function

```
FStaticShaderPlatformNames::FStaticShaderPlatformNames()
```

AST · строки 6–20

```
8 Цикл — for (const FStaticNameMapEntry* Entry = GStaticShaderNames; Entry->Name; ++Entry)
10   Вызывает check(IsStaticPlatform(EShaderPlatform(Entry->Enum)))
11   Объявляет — uint32 PlatformIndex = Entry->Enum - SP_StaticPlatform_First;
13   Объявляет — FPlatform& Platform = Platforms[PlatformIndex];
14   Вызывает check(Platform.Name == NAME_None)
16   Записывает в Platform.Name значение Entry->Platform
17   Записывает в Platform.ShaderPlatform значение FName(*FString::Printf(TEXT("SP_%s"), Entry->Name), FNAME_Add)
18   Записывает в Platform.ShaderFormat значение FName(*FString::Printf(TEXT("SF_%s"), Entry->Name), FNAME_Add)
```

<a id="sym-1514189"></a>

## FStaticShaderPlatformNames::Get

Source/Runtime/RHI/Private/RHIStaticShaderPlatformNames.cpp, строка 22 · function

```
const FStaticShaderPlatformNames & FStaticShaderPlatformNames::Get()
```

Границы Ctags · строки 22–26

```
24 Объявляет — static FStaticShaderPlatformNames Names;
25 Возвращает Names
```

<a id="sym-1514190"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_RHIDraws)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514191"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_RHIDispatches)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514192"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 17 · prototype

```
DEFINE_STAT(STAT_RHIPrimitives)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514193"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 18 · prototype

```
DEFINE_STAT(STAT_RHIVertices)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514194"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_RenderTargetMemory2D)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Define memory stats.
```

<a id="sym-1514195"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_RenderTargetMemory3D)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514196"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_RenderTargetMemoryCube)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514197"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_UAVTextureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514198"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_TextureMemory2D)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514199"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_TextureMemory3D)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514200"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 29 · prototype

```
DEFINE_STAT(STAT_TextureMemoryCube)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514201"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 30 · prototype

```
DEFINE_STAT(STAT_UniformBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514202"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_IndexBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514203"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_VertexBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514204"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 33 · prototype

```
DEFINE_STAT(STAT_RTAccelerationStructureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514205"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_StructuredBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514206"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_ByteAddressBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514207"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 36 · prototype

```
DEFINE_STAT(STAT_DrawIndirectBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514208"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 37 · prototype

```
DEFINE_STAT(STAT_MiscBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514209"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 39 · prototype

```
DEFINE_STAT(STAT_ReservedUncommittedBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514210"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 40 · prototype

```
DEFINE_STAT(STAT_ReservedCommittedBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514211"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 41 · prototype

```
DEFINE_STAT(STAT_ReservedUncommittedTextureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514212"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 42 · prototype

```
DEFINE_STAT(STAT_ReservedCommittedTextureMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514213"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 44 · prototype

```
DEFINE_STAT(STAT_SamplerDescriptorsAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514214"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 45 · prototype

```
DEFINE_STAT(STAT_ResourceDescriptorsAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514215"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 47 · prototype

```
DEFINE_STAT(STAT_BindlessSamplerHeapMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514216"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 48 · prototype

```
DEFINE_STAT(STAT_BindlessResourceHeapMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514217"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 49 · prototype

```
DEFINE_STAT(STAT_BindlessSamplerDescriptorsAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514218"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 50 · prototype

```
DEFINE_STAT(STAT_BindlessResourceDescriptorsAllocated)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514219"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 55 · prototype

```
DEFINE_STAT(STAT_D3DUpdateVideoMemoryStats)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Define D3D memory stats.
```

<a id="sym-1514220"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 56 · prototype

```
DEFINE_STAT(STAT_D3DTotalVideoMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514221"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 57 · prototype

```
DEFINE_STAT(STAT_D3DTotalSystemMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514222"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 58 · prototype

```
DEFINE_STAT(STAT_D3DUsedVideoMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514223"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 59 · prototype

```
DEFINE_STAT(STAT_D3DUsedSystemMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514224"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 60 · prototype

```
DEFINE_STAT(STAT_D3DAvailableVideoMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514225"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 61 · prototype

```
DEFINE_STAT(STAT_D3DAvailableSystemMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514226"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 62 · prototype

```
DEFINE_STAT(STAT_D3DDemotedVideoMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514227"></a>

## DEFINE_STAT

Source/Runtime/RHI/Private/RHIStats.cpp, строка 63 · prototype

```
DEFINE_STAT(STAT_D3DDemotedSystemMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1514228"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/RHI/Private/RHIStats.cpp, строка 65 · prototype

```
CSV_DEFINE_CATEGORY(GPUMem,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1514229"></a>

## UpdateD3DMemoryStatsAndCSV

Source/Runtime/RHI/Private/RHIStats.cpp, строка 67 · function

```
void UpdateD3DMemoryStatsAndCSV(const FRHIMemoryStats & MemoryStats,bool bUpdateCSV)
```

AST · строки 67–102

```
69 Ветка препроцессора — #if STATS || CSV_PROFILER_STATS
70   Вызывает SCOPE_CYCLE_COUNTER(STAT_D3DUpdateVideoMemoryStats)
72   Ветка препроцессора — #if STATS
73     Вызывает SET_MEMORY_STAT(STAT_D3DTotalVideoMemory, MemoryStats.BudgetLocal)
74     Вызывает SET_MEMORY_STAT(STAT_D3DUsedVideoMemory, MemoryStats.UsedLocal)
75     Вызывает SET_MEMORY_STAT(STAT_D3DAvailableVideoMemory, MemoryStats.AvailableLocal)
76     Вызывает SET_MEMORY_STAT(STAT_D3DDemotedVideoMemory, MemoryStats.DemotedLocal)
78     Если (MemoryStats.BudgetSystem > 0)
80       Вызывает SET_MEMORY_STAT(STAT_D3DTotalSystemMemory, MemoryStats.BudgetSystem)
81       Вызывает SET_MEMORY_STAT(STAT_D3DUsedSystemMemory, MemoryStats.UsedSystem)
82       Вызывает SET_MEMORY_STAT(STAT_D3DAvailableSystemMemory, MemoryStats.AvailableSystem)
83       Вызывает SET_MEMORY_STAT(STAT_D3DDemotedSystemMemory, MemoryStats.DemotedSystem)
87   Ветка препроцессора — #if CSV_PROFILER_STATS
88     Если (bUpdateCSV)
91       Вызывает CSV_CUSTOM_STAT(GPUMem, LocalBudgetMB, float(MemoryStats.BudgetLocal / 1024.0 / 1024.0), ECsvCustomStatOp::Set)
92       Вызывает CSV_CUSTOM_STAT(GPUMem, LocalUsedMB, float(MemoryStats.UsedLocal / 1024.0 / 1024.0), ECsvCustomStatOp::Set)
94       Если (MemoryStats.BudgetSystem > 0)
96         Вызывает CSV_CUSTOM_STAT(GPUMem, SystemBudgetMB, float(MemoryStats.BudgetSystem / 1024.0 / 1024.0), ECsvCustomStatOp::Set)
97         Вызывает CSV_CUSTOM_STAT(GPUMem, SystemUsedMB, float(MemoryStats.UsedSystem / 1024.0 / 1024.0), ECsvCustomStatOp::Set)
```

<a id="sym-1514230"></a>

## BuildEnumNameBitList

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 22 · function

```
FString BuildEnumNameBitList(EnumType Value,const TCHAR * (* GetEnumName)(EnumType))
```

AST · строки 22–52

```
24 Если (Value == EnumType(0))
26   Возвращает GetEnumName(Value)
29 Операция — using T = __underlying_type(EnumType);
30 Объявляет — T StateValue = (T)Value;
32 Объявляет — FString Name;
34 Объявляет — int32 BitIndex = 0;
35 Цикл с условием — while (StateValue)
37   Если (StateValue & 1)
39     Если (Name.Len() > 0 && StateValue > 0)
41       Обновляет Name операцией += с TEXT("|")
44     Обновляет Name операцией += с GetEnumName(EnumType(T(1) << BitIndex))
47   Операция — BitIndex++
48   Обновляет StateValue операцией >>= с 1
51 Возвращает MoveTemp(Name)
```

<a id="sym-1514231"></a>

## RHIVendorIdToString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 54 · function

```
const TCHAR * RHIVendorIdToString()
```

AST · строки 54–57

```
56 Возвращает RHIVendorIdToString((EGpuVendorId)GRHIVendorId)
```

<a id="sym-1514232"></a>

## RHIVendorIdToString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 59 · function

```
const TCHAR * RHIVendorIdToString(EGpuVendorId VendorId)
```

AST · строки 59–87

```
62 Если (static_cast<int32>(VendorId) == 0x4D4F4351)
64   Возвращает TEXT("Qualcomm")
67 Выбор ветви — switch (VendorId)
69   Ветка EGpuVendorId::Amd
69     Возвращает TEXT("AMD")
70   Ветка EGpuVendorId::ImgTec
70     Возвращает TEXT("ImgTec")
71   Ветка EGpuVendorId::Nvidia
71     Возвращает TEXT("NVIDIA")
72   Ветка EGpuVendorId::Arm
72     Возвращает TEXT("ARM")
73   Ветка EGpuVendorId::Broadcom
73     Возвращает TEXT("Broadcom")
74   Ветка EGpuVendorId::Qualcomm
74     Возвращает TEXT("Qualcomm")
75   Ветка EGpuVendorId::Apple
75     Возвращает TEXT("Apple")
76   Ветка EGpuVendorId::Intel
76     Возвращает TEXT("Intel")
77   Ветка EGpuVendorId::Vivante
77     Возвращает TEXT("Vivante")
78   Ветка EGpuVendorId::VeriSilicon
78     Возвращает TEXT("VeriSilicon")
79   Ветка EGpuVendorId::Kazan
79     Возвращает TEXT("Kazan")
80   Ветка EGpuVendorId::Codeplay
80     Возвращает TEXT("Codeplay")
81   Ветка EGpuVendorId::Mesa
81     Возвращает TEXT("Mesa")
82   Ветка EGpuVendorId::SamsungAMD
82     Возвращает TEXT("SamsungAMD")
83   Ветка EGpuVendorId::Microsoft
83     Возвращает TEXT("Microsoft")
84   Ветка EGpuVendorId::NotQueried
84     Возвращает TEXT("Not Queried")
85   Ветка default
85     Возвращает TEXT("Unknown")
```

<a id="sym-1514233"></a>

## LexToString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 89 · function

```
FString LexToString(EShaderPlatform Platform,bool bError)
```

AST · строки 89–130

```
91 Выбор ветви — switch (Platform)
93   Ветка SP_PCD3D_SM6
93     Возвращает TEXT("PCD3D_SM6")
94   Ветка SP_PCD3D_SM5
94     Возвращает TEXT("PCD3D_SM5")
95   Ветка SP_PCD3D_ES3_1
95     Возвращает TEXT("PCD3D_ES3_1")
96   Ветка SP_OPENGL_PCES3_1
96     Возвращает TEXT("OPENGL_PCES3_1")
97   Ветка SP_OPENGL_ES3_1_ANDROID
97     Возвращает TEXT("OPENGL_ES3_1_ANDROID")
98   Ветка SP_METAL_ES3_1_IOS
98     Возвращает TEXT("METAL_ES3_1_IOS")
99   Ветка SP_METAL_SM5_IOS
99     Возвращает TEXT("METAL_SM5_IOS")
100   Ветка SP_METAL_SM6_IOS
100     Возвращает TEXT("METAL_SM6_IOS")
101   Ветка SP_METAL_ES3_1_TVOS
101     Возвращает TEXT("METAL_ES3_1_TVOS")
102   Ветка SP_METAL_SM5_TVOS
102     Возвращает TEXT("METAL_SM5_TVOS")
103   Ветка SP_METAL_SM5
103     Возвращает TEXT("METAL_SM5")
104   Ветка SP_METAL_SM6
104     Возвращает TEXT("METAL_SM6")
105   Ветка SP_METAL_SIM
105     Возвращает TEXT("METAL_SIM")
106   Ветка SP_METAL_ES3_1
106     Возвращает TEXT("METAL_ES3_1")
107   Ветка SP_VULKAN_ES3_1_ANDROID
107     Возвращает TEXT("VULKAN_ES3_1_ANDROID")
108   Ветка SP_VULKAN_PCES3_1
108     Возвращает TEXT("VULKAN_PCES3_1")
109   Ветка SP_VULKAN_SM5
109     Возвращает TEXT("VULKAN_SM5")
110   Ветка SP_VULKAN_SM6
110     Возвращает TEXT("VULKAN_SM6")
111   Ветка SP_VULKAN_SM5_ANDROID
111     Возвращает TEXT("VULKAN_SM5_ANDROID")
112   Ветка SP_CUSTOM_PLATFORM_FIRST
112     Возвращает TEXT("SP_CUSTOM_PLATFORM_FIRST")
113   Ветка SP_CUSTOM_PLATFORM_LAST
113     Возвращает TEXT("SP_CUSTOM_PLATFORM_LAST")
115   Ветка default
116     Если (FStaticShaderPlatformNames::IsStaticPlatform(Platform))
118       Возвращает FStaticShaderPlatformNames::Get().GetShaderPlatform(Platform).ToString()
120     Иначе
120       Если (Platform > SP_CUSTOM_PLATFORM_FIRST && Platform < SP_CUSTOM_PLATFORM_LAST)
122         Возвращает FString::Printf(TEXT("SP_CUSTOM_PLATFORM_%d"), Platform - SP_CUSTOM_PLATFORM_FIRST)
124       Иначе
126         Вызывает checkf(!bError, TEXT("Unknown or removed EShaderPlatform %d!"), (int32)Platform)
127         Возвращает FString::Printf(TEXT("Unknown or removed EShaderPlatform %d"), (int32)Platform)
```

<a id="sym-1514234"></a>

## LexToString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 132 · function

```
FString LexToString(ERHIFeatureLevel::Type Level)
```

AST · строки 132–143

```
134 Выбор ветви — switch (Level)
136   Ветка ERHIFeatureLevel::ES2_REMOVED
136     Возвращает TEXT("ES2_REMOVED")
137   Ветка ERHIFeatureLevel::ES3_1
137     Возвращает TEXT("ES3_1")
138   Ветка ERHIFeatureLevel::SM4_REMOVED
138     Возвращает TEXT("SM4_REMOVED")
139   Ветка ERHIFeatureLevel::SM5
139     Возвращает TEXT("SM5")
140   Ветка ERHIFeatureLevel::SM6
140     Возвращает TEXT("SM6")
141   Ветка default
141     Возвращает TEXT("UnknownFeatureLevel")
```

<a id="sym-1514235"></a>

## UE_ARRAY_COUNT

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 153 · prototype

```
static_assert (==ERHIFeatureLevel::Num,"Missing entry from feature level names.") UE_ARRAY_COUNT(FeatureLevelNames)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1514236"></a>

## GetFeatureLevelFromName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 155 · function

```
bool GetFeatureLevelFromName(const FString & Name,ERHIFeatureLevel::Type & OutFeatureLevel)
```

AST · строки 155–168

```
157 Цикл — for (int32 NameIndex = 0; NameIndex < UE_ARRAY_COUNT(FeatureLevelNames); NameIndex++)
159   Если (FCString::Strcmp(FeatureLevelNames[NameIndex], *Name) == 0)
161     Записывает в OutFeatureLevel значение (ERHIFeatureLevel::Type)NameIndex
162     Возвращает true
166 Записывает в OutFeatureLevel значение ERHIFeatureLevel::Num
167 Возвращает false
```

<a id="sym-1514237"></a>

## GetFeatureLevelFromName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 170 · function

```
bool GetFeatureLevelFromName(FName Name,ERHIFeatureLevel::Type & OutFeatureLevel)
```

AST · строки 170–174

```
172 Объявляет — const FString StringName(Name.ToString());
173 Возвращает GetFeatureLevelFromName(StringName, OutFeatureLevel)
```

<a id="sym-1514238"></a>

## GetFeatureLevelName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 176 · function

```
void GetFeatureLevelName(ERHIFeatureLevel::Type InFeatureLevel,FString & OutName)
```

AST · строки 176–187

```
178 Вызывает check(InFeatureLevel < UE_ARRAY_COUNT(FeatureLevelNames))
179 Если (InFeatureLevel < UE_ARRAY_COUNT(FeatureLevelNames))
181   Записывает в OutName значение FeatureLevelNames[(int32)InFeatureLevel]
183 Иначе
185   Записывает в OutName значение TEXT("InvalidFeatureLevel")
```

<a id="sym-1514239"></a>

## GetFeatureLevelName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 189 · function

```
void GetFeatureLevelName(ERHIFeatureLevel::Type InFeatureLevel,FName & OutName)
```

AST · строки 189–200

```
191 Вызывает check(InFeatureLevel < UE_ARRAY_COUNT(FeatureLevelNames))
192 Если (InFeatureLevel < UE_ARRAY_COUNT(FeatureLevelNames))
194   Записывает в OutName значение FName(FeatureLevelNames[(int32)InFeatureLevel])
196 Иначе
198   Записывает в OutName значение InvalidFeatureLevelName
```

<a id="sym-1514240"></a>

## ShaderPlatformToPlatformName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 205 · function

```
FName ShaderPlatformToPlatformName(EShaderPlatform Platform)
```

AST · строки 205–244

```
207 Выбор ветви — switch (Platform)
209   Ветка SP_PCD3D_SM6
210   Ветка SP_PCD3D_SM5
211   Ветка SP_PCD3D_ES3_1
212   Ветка SP_OPENGL_PCES3_1
213   Ветка SP_VULKAN_PCES3_1
214   Ветка SP_VULKAN_SM5
215   Ветка SP_VULKAN_SM6
216     Возвращает NAME_PLATFORM_WINDOWS
217   Ветка SP_VULKAN_ES3_1_ANDROID
218   Ветка SP_VULKAN_SM5_ANDROID
219   Ветка SP_OPENGL_ES3_1_ANDROID
220     Возвращает NAME_PLATFORM_ANDROID
221   Ветка SP_METAL_ES3_1_IOS
222   Ветка SP_METAL_SM5_IOS
223   Ветка SP_METAL_SM6_IOS
224   Ветка SP_METAL_SIM
225     Возвращает NAME_PLATFORM_IOS
226   Ветка SP_METAL_SM5
227   Ветка SP_METAL_SM6
228   Ветка SP_METAL_ES3_1
229     Возвращает NAME_PLATFORM_MAC
230   Ветка SP_METAL_ES3_1_TVOS
231   Ветка SP_METAL_SM5_TVOS
232     Возвращает NAME_PLATFORM_TVOS
234   Ветка default
235     Если (FStaticShaderPlatformNames::IsStaticPlatform(Platform))
237       Возвращает FStaticShaderPlatformNames::Get().GetPlatformName(Platform)
239     Иначе
241       Возвращает NAME_None
```

<a id="sym-1514241"></a>

## LegacyShaderPlatformToShaderFormat

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 246 · function

```
FName LegacyShaderPlatformToShaderFormat(EShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetShaderFormat с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает FDataDrivenShaderPlatformInfo::GetShaderFormat(Platform)
```

<a id="sym-1514242"></a>

## ShaderFormatToLegacyShaderPlatform

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 251 · function

```
EShaderPlatform ShaderFormatToLegacyShaderPlatform(FName ShaderFormat)
```

Возвращает результат ShaderFormatNameToShaderPlatform с аргументами ShaderFormat. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает ShaderFormatNameToShaderPlatform(ShaderFormat)
```

<a id="sym-1514243"></a>

## LexToString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 256 · function

```
const TCHAR * LexToString(ERHIDescriptorHeapType InHeapType)
```

AST · строки 256–266

```
258 Выбор ветви — switch (InHeapType)
260   Ветка default
260     Вызывает checkNoEntry()
260     Возвращает TEXT("UnknownDescriptorHeapType")
261   Ветка ERHIDescriptorHeapType::Standard
261     Возвращает TEXT("Standard")
262   Ветка ERHIDescriptorHeapType::RenderTarget
262     Возвращает TEXT("RenderTarget")
263   Ветка ERHIDescriptorHeapType::DepthStencil
263     Возвращает TEXT("DepthStencil")
264   Ветка ERHIDescriptorHeapType::Sampler
264     Возвращает TEXT("Sampler")
```

<a id="sym-1514244"></a>

## UE_ARRAY_COUNT

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 274 · prototype

```
static_assert (==ERHIShadingPath::Num,"Missing entry from shading path names.") UE_ARRAY_COUNT(ShadingPathNames)
```

[Одноимённые определения макроса](macros.md#macro-1896)

<a id="sym-1514245"></a>

## GetShadingPathFromName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 276 · function

```
bool GetShadingPathFromName(FName Name,ERHIShadingPath::Type & OutShadingPath)
```

AST · строки 276–289

```
278 Цикл — for (int32 NameIndex = 0; NameIndex < UE_ARRAY_COUNT(ShadingPathNames); NameIndex++)
280   Если (ShadingPathNames[NameIndex] == Name)
282     Записывает в OutShadingPath значение (ERHIShadingPath::Type)NameIndex
283     Возвращает true
287 Записывает в OutShadingPath значение ERHIShadingPath::Num
288 Возвращает false
```

<a id="sym-1514246"></a>

## GetShadingPathName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 291 · function

```
void GetShadingPathName(ERHIShadingPath::Type InShadingPath,FString & OutName)
```

AST · строки 291–302

```
293 Вызывает check(InShadingPath < UE_ARRAY_COUNT(ShadingPathNames))
294 Если (InShadingPath < UE_ARRAY_COUNT(ShadingPathNames))
296   Вызывает ShadingPathNames[(int32)InShadingPath].ToString(OutName)
298 Иначе
300   Записывает в OutName значение TEXT("InvalidShadingPath")
```

<a id="sym-1514247"></a>

## GetShadingPathName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 304 · function

```
void GetShadingPathName(ERHIShadingPath::Type InShadingPath,FName & OutName)
```

AST · строки 304–315

```
306 Вызывает check(InShadingPath < UE_ARRAY_COUNT(ShadingPathNames))
307 Если (InShadingPath < UE_ARRAY_COUNT(ShadingPathNames))
309   Записывает в OutName значение ShadingPathNames[(int32)InShadingPath]
311 Иначе
313   Записывает в OutName значение InvalidShadingPathName
```

<a id="sym-1514248"></a>

## GetBufferUsageFlagsName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 317 · function

```
FString GetBufferUsageFlagsName(EBufferUsageFlags BufferUsage)
```

AST · строки 317–350

```
319 Возвращает BuildEnumNameBitList<EBufferUsageFlags>(BufferUsage, [](EBufferUsageFlags BufferUsage) { switch (BufferUsage) { case BUF_None: return TEXT("BUF_None"); case BUF_Static: return TEXT("BUF_Static"); case BUF_Dynamic: return TEXT("BUF_Dynamic"); case BUF_Volatile: return TEXT("BUF_Volatile"); case BUF_UnorderedAccess: return TEXT("BUF_UnorderedAccess"); case BUF_ByteAddressBuffer: return TEXT("BUF_ByteAddressBuffer"); case BUF_SourceCopy: return TEXT("BUF_SourceCopy"); case BUF_DrawIndirect: return TEXT("BUF_DrawIndirect"); case BUF_ShaderResource: return TEXT("BUF_ShaderResource"); case BUF_KeepCPUAccessible: return TEXT("BUF_KeepCPUAccessible"); case BUF_FastVRAM: return TEXT("BUF_FastVRAM"); case EBufferUsageFlags::NNE: return TEXT("BUF_NNE"); case BUF_Shared: return TEXT("BUF_Shared"); case BUF_AccelerationStructure: return TEXT("BUF_AccelerationStructure"); case BUF_VertexBuffer: return TEXT("BUF_VertexBuffer"); case BUF_IndexBuffer: return TEXT("BUF_IndexBuffer"); case BUF_StructuredBuffer: return TEXT("BUF_StructuredBuffer"); case BUF_MultiGPUAllocate: return TEXT("BUF_MultiGPUAllocate"); case BUF_MultiGPUGraphIgnore: return TEXT("BUF_MultiGPUGraphIgnore"); case BUF_RayTracingScratch: return TEXT("BUF_RayTracingScratch"); case BUF_NullResource: return TEXT("BUF_NullResource"); case BUF_UniformBuffer: return TEXT("BUF_UniformBuffer"); case BUF_ReservedResource: return TEXT("BUF_ReservedResource"); } ensureMsgf(false, TEXT("Unexpected buffer usage flag bit: %x"), uint32{EnumToUnderlyingType(BufferUsage)}); return TEXT("BUF_Unknown"); })
```

<a id="sym-1514249"></a>

## GetBufferUsageFlagsName::__anon67fba8520102

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 320 · function

```
GetBufferUsageFlagsName::__anon67fba8520102(EBufferUsageFlags BufferUsage)
```

Лямбда AST · строки 320–349

```
319 Захват лямбды — []
321 Выбор ветви — switch (BufferUsage)
323   Ветка BUF_None
323     Возвращает TEXT("BUF_None")
324   Ветка BUF_Static
324     Возвращает TEXT("BUF_Static")
325   Ветка BUF_Dynamic
325     Возвращает TEXT("BUF_Dynamic")
326   Ветка BUF_Volatile
326     Возвращает TEXT("BUF_Volatile")
327   Ветка BUF_UnorderedAccess
327     Возвращает TEXT("BUF_UnorderedAccess")
328   Ветка BUF_ByteAddressBuffer
328     Возвращает TEXT("BUF_ByteAddressBuffer")
329   Ветка BUF_SourceCopy
329     Возвращает TEXT("BUF_SourceCopy")
330   Ветка BUF_DrawIndirect
330     Возвращает TEXT("BUF_DrawIndirect")
331   Ветка BUF_ShaderResource
331     Возвращает TEXT("BUF_ShaderResource")
332   Ветка BUF_KeepCPUAccessible
332     Возвращает TEXT("BUF_KeepCPUAccessible")
333   Ветка BUF_FastVRAM
333     Возвращает TEXT("BUF_FastVRAM")
334   Ветка EBufferUsageFlags::NNE
334     Возвращает TEXT("BUF_NNE")
335   Ветка BUF_Shared
335     Возвращает TEXT("BUF_Shared")
336   Ветка BUF_AccelerationStructure
336     Возвращает TEXT("BUF_AccelerationStructure")
337   Ветка BUF_VertexBuffer
337     Возвращает TEXT("BUF_VertexBuffer")
338   Ветка BUF_IndexBuffer
338     Возвращает TEXT("BUF_IndexBuffer")
339   Ветка BUF_StructuredBuffer
339     Возвращает TEXT("BUF_StructuredBuffer")
340   Ветка BUF_MultiGPUAllocate
340     Возвращает TEXT("BUF_MultiGPUAllocate")
341   Ветка BUF_MultiGPUGraphIgnore
341     Возвращает TEXT("BUF_MultiGPUGraphIgnore")
342   Ветка BUF_RayTracingScratch
342     Возвращает TEXT("BUF_RayTracingScratch")
343   Ветка BUF_NullResource
343     Возвращает TEXT("BUF_NullResource")
344   Ветка BUF_UniformBuffer
344     Возвращает TEXT("BUF_UniformBuffer")
345   Ветка BUF_ReservedResource
345     Возвращает TEXT("BUF_ReservedResource")
347 Вызывает ensureMsgf(false, TEXT("Unexpected buffer usage flag bit: %x"), uint32{EnumToUnderlyingType(BufferUsage)})
348 Возвращает TEXT("BUF_Unknown")
```

<a id="sym-1514250"></a>

## GetTextureCreateFlagsName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 352 · function

```
FString GetTextureCreateFlagsName(ETextureCreateFlags TextureCreateFlags)
```

AST с фрагментами · строки 352–399

```
354 Возвращает BuildEnumNameBitList<ETextureCreateFlags>(TextureCreateFlags, [](ETextureCreateFlags TextureCreateFlags) { switch (TextureCreateFlags) { case ETextureCreateFlags::None: return TEXT("None"); case ETextureCreateFlags::RenderTargetable: return TEXT("RenderTargetable"); case ETextureCreateFlags::ResolveTargetable: return TEXT("ResolveTargetable"); case ETextureCreateFlags::DepthStencilTargetable: return TEXT("DepthStencilTargetable"); case ETextureCreateFlags::ShaderResource: return TEXT("ShaderResource"); case ETextureCreateFlags::SRGB: return TEXT("SRGB"); case ETextureCreateFlags::CPUWritable: return TEXT("CPUWritable"); case ETextureCreateFlags::NoTiling: return TEXT("NoTiling"); case ETextureCreateFlags::VideoDecode: return TEXT("VideoDecode"); case ETextureCreateFlags::Dynamic: return TEXT("Dynamic"); case ETextureCreateFlags::InputAttachmentRead: return TEXT("InputAttachmentRead"); case ETextureCreateFlags::Foveation: return TEXT("Foveation"); case ETextureCreateFlags::Tiling3D: return TEXT("Tiling3D"); case ETextureCreateFlags::Memoryless: return TEXT("Memoryless"); case ETextureCreateFlags::FastVRAMPartialAlloc: return TEXT("FastVRAMPartialAlloc"); case ETextureCreateFlags::DisableSRVCreation: return TEXT("DisableSRVCreation"); case ETextureCreateFlags::DisableDCC: return TEXT("DisableDCC"); case ETextureCreateFlags::UAV: return TEXT("UAV"); case ETextureCreateFlags::Presentable: return TEXT("Presentable"); case ETextureCreateFlags::CPUReadback: return TEXT("CPUReadback"); case ETextureCreateFlags::OfflineProcessed: return TEXT("OfflineProcessed"); case ETextureCreateFlags::FastVRAM: return TEXT("FastVRAM"); case ETextureCreateFlags::HideInVisualizeTexture: return TEXT("HideInVisualizeTexture"); case ETextureCreateFlags::Virtual: return TEXT("Virtual"); case ETextureCreateFlags::TargetArraySlicesIndependently: return TEXT("TargetArraySlicesIndependently"); case ETextureCreateFlags::Shared: return TEXT("Shared"); case ETextureCreateFlags::NoFastClear: return TEXT("NoFastClear"); case ETextureCreateFlags::DepthStencilResolveTarget: return TEXT("DepthStencilResolveTarget"); case ETextureCreateFlags::Streamable: return TEXT("Streamable"); case ETextureCreateFlags::NoFastClearFinalize: return TEXT("NoFastClearFinalize"); case ETextureCreateFlags::ReduceMemoryWithTilingMode: return TEXT("ReduceMemoryWithTilingMode"); case ETextureCreateFlags::AtomicCompatible: return TEXT("AtomicCompatible"); case ETextureCreateFlags::Atomic64Compatible: return TEXT("Atomic64Compatible"); case ETextureCreateFlags::External: return TEXT("External"); case ETextureCreateFlags::MultiGPUGraphIgnore: return TEXT("MultiGPUGraphIgnore"); case ETextureCreateFlags::ReservedResource: return TEXT("ReservedResource"); case ETextureCreateFlags::ImmediateCommit: return TEXT("ImmediateCommit"); } ensureMsgf(false, TEXT("Unexpected texture creation flag bit: %" UINT64_x_FMT), uint64{EnumToUnderlyingType(TextureCreateFlags)}); return TEXT("Unknown"); })
```

<a id="sym-1514251"></a>

## GetTextureCreateFlagsName::__anon67fba8520202

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 355 · function

```
GetTextureCreateFlagsName::__anon67fba8520202(ETextureCreateFlags TextureCreateFlags)
```

Лямбда AST с фрагментами · строки 355–398

```
354 Захват лямбды — []
356 Выбор ветви — switch (TextureCreateFlags)
358   Ветка ETextureCreateFlags::None
358     Возвращает TEXT("None")
359   Ветка ETextureCreateFlags::RenderTargetable
359     Возвращает TEXT("RenderTargetable")
360   Ветка ETextureCreateFlags::ResolveTargetable
360     Возвращает TEXT("ResolveTargetable")
361   Ветка ETextureCreateFlags::DepthStencilTargetable
361     Возвращает TEXT("DepthStencilTargetable")
362   Ветка ETextureCreateFlags::ShaderResource
362     Возвращает TEXT("ShaderResource")
363   Ветка ETextureCreateFlags::SRGB
363     Возвращает TEXT("SRGB")
364   Ветка ETextureCreateFlags::CPUWritable
364     Возвращает TEXT("CPUWritable")
365   Ветка ETextureCreateFlags::NoTiling
365     Возвращает TEXT("NoTiling")
366   Ветка ETextureCreateFlags::VideoDecode
366     Возвращает TEXT("VideoDecode")
367   Ветка ETextureCreateFlags::Dynamic
367     Возвращает TEXT("Dynamic")
368   Ветка ETextureCreateFlags::InputAttachmentRead
368     Возвращает TEXT("InputAttachmentRead")
369   Ветка ETextureCreateFlags::Foveation
369     Возвращает TEXT("Foveation")
370   Ветка ETextureCreateFlags::Tiling3D
370     Возвращает TEXT("Tiling3D")
371   Ветка ETextureCreateFlags::Memoryless
371     Возвращает TEXT("Memoryless")
372   Ветка ETextureCreateFlags::FastVRAMPartialAlloc
372     Возвращает TEXT("FastVRAMPartialAlloc")
373   Ветка ETextureCreateFlags::DisableSRVCreation
373     Возвращает TEXT("DisableSRVCreation")
374   Ветка ETextureCreateFlags::DisableDCC
374     Возвращает TEXT("DisableDCC")
375   Ветка ETextureCreateFlags::UAV
375     Возвращает TEXT("UAV")
376   Ветка ETextureCreateFlags::Presentable
376     Возвращает TEXT("Presentable")
377   Ветка ETextureCreateFlags::CPUReadback
377     Возвращает TEXT("CPUReadback")
378   Ветка ETextureCreateFlags::OfflineProcessed
378     Возвращает TEXT("OfflineProcessed")
379   Ветка ETextureCreateFlags::FastVRAM
379     Возвращает TEXT("FastVRAM")
380   Ветка ETextureCreateFlags::HideInVisualizeTexture
380     Возвращает TEXT("HideInVisualizeTexture")
381   Ветка ETextureCreateFlags::Virtual
381     Возвращает TEXT("Virtual")
382   Ветка ETextureCreateFlags::TargetArraySlicesIndependently
382     Возвращает TEXT("TargetArraySlicesIndependently")
383   Ветка ETextureCreateFlags::Shared
383     Возвращает TEXT("Shared")
384   Ветка ETextureCreateFlags::NoFastClear
384     Возвращает TEXT("NoFastClear")
385   Ветка ETextureCreateFlags::DepthStencilResolveTarget
385     Возвращает TEXT("DepthStencilResolveTarget")
386   Ветка ETextureCreateFlags::Streamable
386     Возвращает TEXT("Streamable")
387   Ветка ETextureCreateFlags::NoFastClearFinalize
387     Возвращает TEXT("NoFastClearFinalize")
388   Ветка ETextureCreateFlags::ReduceMemoryWithTilingMode
388     Возвращает TEXT("ReduceMemoryWithTilingMode")
389   Ветка ETextureCreateFlags::AtomicCompatible
389     Возвращает TEXT("AtomicCompatible")
390   Ветка ETextureCreateFlags::Atomic64Compatible
390     Возвращает TEXT("Atomic64Compatible")
391   Ветка ETextureCreateFlags::External
391     Возвращает TEXT("External")
392   Ветка ETextureCreateFlags::MultiGPUGraphIgnore
392     Возвращает TEXT("MultiGPUGraphIgnore")
393   Ветка ETextureCreateFlags::ReservedResource
393     Возвращает TEXT("ReservedResource")
394   Ветка ETextureCreateFlags::ImmediateCommit
394     Возвращает TEXT("ImmediateCommit")
396 Вызывает ensureMsgf(false, TEXT("Unexpected texture creation flag bit: %" UINT64_x_FMT), uint64{EnumToUnderlyingType(TextureCreateFlags)})
397 Возвращает TEXT("Unknown")
```

<a id="sym-1514252"></a>

## RHIResourceTypeFromString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 458 · function

```
ERHIResourceType RHIResourceTypeFromString(const FString & InString)
```

AST · строки 458–468

```
460 Перебор — for (const auto& TypeName : GRHIResourceTypeNames)
462   Если (InString.Equals(TypeName.Name, ESearchCase::IgnoreCase))
464     Возвращает TypeName.Type
467 Возвращает RRT_None
```

<a id="sym-1514253"></a>

## StringFromRHIResourceType

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 470 · function

```
const TCHAR * StringFromRHIResourceType(ERHIResourceType ResourceType)
```

AST · строки 470–480

```
472 Перебор — for (const auto& TypeName : GRHIResourceTypeNames)
474   Если (TypeName.Type == ResourceType)
476     Возвращает TypeName.Name
479 Возвращает TEXT("<unknown>")
```

<a id="sym-1514254"></a>

## GetRHIAccessName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 482 · function

```
FString GetRHIAccessName(ERHIAccess Access)
```

AST · строки 482–512

```
484 Возвращает BuildEnumNameBitList<ERHIAccess>(Access, [](ERHIAccess AccessBit) { switch (AccessBit) { default: checkNoEntry(); // fall through case ERHIAccess::Unknown: return TEXT("Unknown"); case ERHIAccess::CPURead: return TEXT("CPURead"); case ERHIAccess::Present: return TEXT("Present"); case ERHIAccess::IndirectArgs: return TEXT("IndirectArgs"); case ERHIAccess::VertexOrIndexBuffer: return TEXT("VertexOrIndexBuffer"); case ERHIAccess::SRVCompute: return TEXT("SRVCompute"); case ERHIAccess::SRVGraphicsPixel: return TEXT("SRVGraphicsPixel"); case ERHIAccess::SRVGraphicsNonPixel: return TEXT("SRVGraphicsNonPixel"); case ERHIAccess::CopySrc: return TEXT("CopySrc"); case ERHIAccess::ResolveSrc: return TEXT("ResolveSrc"); case ERHIAccess::DSVRead: return TEXT("DSVRead"); case ERHIAccess::UAVCompute: return TEXT("UAVCompute"); case ERHIAccess::UAVGraphics: return TEXT("UAVGraphics"); case ERHIAccess::RTV: return TEXT("RTV"); case ERHIAccess::CopyDest: return TEXT("CopyDest"); case ERHIAccess::ResolveDst: return TEXT("ResolveDst"); case ERHIAccess::DSVWrite: return TEXT("DSVWrite"); case ERHIAccess::BVHRead: return TEXT("BVHRead"); case ERHIAccess::BVHWrite: return TEXT("BVHWrite"); case ERHIAccess::Discard: return TEXT("Discard"); case ERHIAccess::ShadingRateSource: return TEXT("ShadingRateSource"); } })
```

<a id="sym-1514255"></a>

## GetRHIAccessName::__anon67fba8520302

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 485 · function

```
GetRHIAccessName::__anon67fba8520302(ERHIAccess AccessBit)
```

Лямбда AST · строки 485–511

```
484 Захват лямбды — []
486 Выбор ветви — switch (AccessBit)
488   Ветка default
488     Вызывает checkNoEntry()
489   Ветка ERHIAccess::Unknown
489     Возвращает TEXT("Unknown")
490   Ветка ERHIAccess::CPURead
490     Возвращает TEXT("CPURead")
491   Ветка ERHIAccess::Present
491     Возвращает TEXT("Present")
492   Ветка ERHIAccess::IndirectArgs
492     Возвращает TEXT("IndirectArgs")
493   Ветка ERHIAccess::VertexOrIndexBuffer
493     Возвращает TEXT("VertexOrIndexBuffer")
494   Ветка ERHIAccess::SRVCompute
494     Возвращает TEXT("SRVCompute")
495   Ветка ERHIAccess::SRVGraphicsPixel
495     Возвращает TEXT("SRVGraphicsPixel")
496   Ветка ERHIAccess::SRVGraphicsNonPixel
496     Возвращает TEXT("SRVGraphicsNonPixel")
497   Ветка ERHIAccess::CopySrc
497     Возвращает TEXT("CopySrc")
498   Ветка ERHIAccess::ResolveSrc
498     Возвращает TEXT("ResolveSrc")
499   Ветка ERHIAccess::DSVRead
499     Возвращает TEXT("DSVRead")
500   Ветка ERHIAccess::UAVCompute
500     Возвращает TEXT("UAVCompute")
501   Ветка ERHIAccess::UAVGraphics
501     Возвращает TEXT("UAVGraphics")
502   Ветка ERHIAccess::RTV
502     Возвращает TEXT("RTV")
503   Ветка ERHIAccess::CopyDest
503     Возвращает TEXT("CopyDest")
504   Ветка ERHIAccess::ResolveDst
504     Возвращает TEXT("ResolveDst")
505   Ветка ERHIAccess::DSVWrite
505     Возвращает TEXT("DSVWrite")
506   Ветка ERHIAccess::BVHRead
506     Возвращает TEXT("BVHRead")
507   Ветка ERHIAccess::BVHWrite
507     Возвращает TEXT("BVHWrite")
508   Ветка ERHIAccess::Discard
508     Возвращает TEXT("Discard")
509   Ветка ERHIAccess::ShadingRateSource
509     Возвращает TEXT("ShadingRateSource")
```

<a id="sym-1514256"></a>

## GetResourceTransitionFlagsName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 514 · function

```
FString GetResourceTransitionFlagsName(EResourceTransitionFlags Flags)
```

AST · строки 514–526

```
516 Возвращает BuildEnumNameBitList<EResourceTransitionFlags>(Flags, [](EResourceTransitionFlags Value) { switch (Value) { default: checkNoEntry(); // fall through case EResourceTransitionFlags::None: return TEXT("None"); case EResourceTransitionFlags::MaintainCompression: return TEXT("MaintainCompression"); case EResourceTransitionFlags::IgnoreAfterState: return TEXT("IgnoreAfterState"); } })
```

<a id="sym-1514257"></a>

## GetResourceTransitionFlagsName::__anon67fba8520402

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 517 · function

```
GetResourceTransitionFlagsName::__anon67fba8520402(EResourceTransitionFlags Value)
```

Лямбда AST · строки 517–525

```
516 Захват лямбды — []
518 Выбор ветви — switch (Value)
520   Ветка default
520     Вызывает checkNoEntry()
521   Ветка EResourceTransitionFlags::None
521     Возвращает TEXT("None")
522   Ветка EResourceTransitionFlags::MaintainCompression
522     Возвращает TEXT("MaintainCompression")
523   Ветка EResourceTransitionFlags::IgnoreAfterState
523     Возвращает TEXT("IgnoreAfterState")
```

<a id="sym-1514258"></a>

## GetRHIPipelineName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 528 · function

```
FString GetRHIPipelineName(ERHIPipeline Pipeline)
```

AST · строки 528–544

```
530 Возвращает BuildEnumNameBitList<ERHIPipeline>(Pipeline, [](ERHIPipeline Value) { if (Value == ERHIPipeline(0)) { return TEXT("None"); } switch (Value) { default: checkNoEntry(); // fall through case ERHIPipeline::Graphics: return TEXT("Graphics"); case ERHIPipeline::AsyncCompute: return TEXT("AsyncCompute"); } })
```

<a id="sym-1514259"></a>

## GetRHIPipelineName::__anon67fba8520502

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 531 · function

```
GetRHIPipelineName::__anon67fba8520502(ERHIPipeline Value)
```

Лямбда AST · строки 531–543

```
530 Захват лямбды — []
532 Если (Value == ERHIPipeline(0))
534   Возвращает TEXT("None")
537 Выбор ветви — switch (Value)
539   Ветка default
539     Вызывает checkNoEntry()
540   Ветка ERHIPipeline::Graphics
540     Возвращает TEXT("Graphics")
541   Ветка ERHIPipeline::AsyncCompute
541     Возвращает TEXT("AsyncCompute")
```

<a id="sym-1514260"></a>

## GetTextureDimensionString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 546 · function

```
const TCHAR * GetTextureDimensionString(ETextureDimension Dimension)
```

AST · строки 546–557

```
548 Выбор ветви — switch (Dimension)
550   Ветка ETextureDimension::Texture2D
550     Возвращает TEXT("Texture2D")
551   Ветка ETextureDimension::Texture2DArray
551     Возвращает TEXT("Texture2DArray")
552   Ветка ETextureDimension::Texture3D
552     Возвращает TEXT("Texture3D")
553   Ветка ETextureDimension::TextureCube
553     Возвращает TEXT("TextureCube")
554   Ветка ETextureDimension::TextureCubeArray
554     Возвращает TEXT("TextureCubeArray")
555   Ветка default
555     Возвращает TEXT("")
```

<a id="sym-1514261"></a>

## GetTextureCreateFlagString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 559 · function

```
const TCHAR * GetTextureCreateFlagString(ETextureCreateFlags TextureCreateFlag)
```

AST · строки 559–635

```
561 Выбор ветви — switch (TextureCreateFlag)
563   Ветка ETextureCreateFlags::None
564     Возвращает TEXT("None")
565   Ветка ETextureCreateFlags::RenderTargetable
566     Возвращает TEXT("RenderTargetable")
567   Ветка ETextureCreateFlags::ResolveTargetable
568     Возвращает TEXT("ResolveTargetable")
569   Ветка ETextureCreateFlags::DepthStencilTargetable
570     Возвращает TEXT("DepthStencilTargetable")
571   Ветка ETextureCreateFlags::ShaderResource
572     Возвращает TEXT("ShaderResource")
573   Ветка ETextureCreateFlags::SRGB
574     Возвращает TEXT("SRGB")
575   Ветка ETextureCreateFlags::CPUWritable
576     Возвращает TEXT("CPUWritable")
577   Ветка ETextureCreateFlags::NoTiling
578     Возвращает TEXT("NoTiling")
579   Ветка ETextureCreateFlags::VideoDecode
580     Возвращает TEXT("VideoDecode")
581   Ветка ETextureCreateFlags::Dynamic
582     Возвращает TEXT("Dynamic")
583   Ветка ETextureCreateFlags::InputAttachmentRead
584     Возвращает TEXT("InputAttachmentRead")
585   Ветка ETextureCreateFlags::Foveation
586     Возвращает TEXT("Foveation")
587   Ветка ETextureCreateFlags::Tiling3D
588     Возвращает TEXT("Tiling3D")
589   Ветка ETextureCreateFlags::Memoryless
590     Возвращает TEXT("Memoryless")
591   Ветка ETextureCreateFlags::FastVRAMPartialAlloc
592     Возвращает TEXT("FastVRAMPartialAlloc")
593   Ветка ETextureCreateFlags::DisableSRVCreation
594     Возвращает TEXT("DisableSRVCreation")
595   Ветка ETextureCreateFlags::DisableDCC
596     Возвращает TEXT("DisableDCC")
597   Ветка ETextureCreateFlags::UAV
598     Возвращает TEXT("UAV")
599   Ветка ETextureCreateFlags::Presentable
600     Возвращает TEXT("Presentable")
601   Ветка ETextureCreateFlags::CPUReadback
602     Возвращает TEXT("CPUReadback")
603   Ветка ETextureCreateFlags::OfflineProcessed
604     Возвращает TEXT("OfflineProcessed")
605   Ветка ETextureCreateFlags::FastVRAM
606     Возвращает TEXT("FastVRAM")
607   Ветка ETextureCreateFlags::HideInVisualizeTexture
608     Возвращает TEXT("HideInVisualizeTexture")
609   Ветка ETextureCreateFlags::Virtual
610     Возвращает TEXT("Virtual")
611   Ветка ETextureCreateFlags::TargetArraySlicesIndependently
612     Возвращает TEXT("TargetArraySlicesIndependently")
613   Ветка ETextureCreateFlags::Shared
614     Возвращает TEXT("Shared")
615   Ветка ETextureCreateFlags::NoFastClear
616     Возвращает TEXT("NoFastClear")
617   Ветка ETextureCreateFlags::DepthStencilResolveTarget
618     Возвращает TEXT("DepthStencilResolveTarget")
619   Ветка ETextureCreateFlags::Streamable
620     Возвращает TEXT("Streamable")
621   Ветка ETextureCreateFlags::NoFastClearFinalize
622     Возвращает TEXT("NoFastClearFinalize")
623   Ветка ETextureCreateFlags::Atomic64Compatible
624     Возвращает TEXT("Atomic64Compatible")
625   Ветка ETextureCreateFlags::ReduceMemoryWithTilingMode
626     Возвращает TEXT("ReduceMemoryWithTilingMode")
627   Ветка ETextureCreateFlags::AtomicCompatible
628     Возвращает TEXT("AtomicCompatible")
629   Ветка ETextureCreateFlags::External
630     Возвращает TEXT("External")
631   Ветка ETextureCreateFlags::MultiGPUGraphIgnore
632     Возвращает TEXT("MultiGPUGraphIgnore")
634 Возвращает TEXT("")
```

<a id="sym-1514262"></a>

## GetBufferUsageFlagString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 637 · function

```
const TCHAR * GetBufferUsageFlagString(EBufferUsageFlags BufferUsage)
```

AST · строки 637–677

```
639 Выбор ветви — switch (BufferUsage)
641   Ветка EBufferUsageFlags::None
642     Возвращает TEXT("None")
643   Ветка EBufferUsageFlags::Static
644     Возвращает TEXT("Static")
645   Ветка EBufferUsageFlags::Dynamic
646     Возвращает TEXT("Dynamic")
647   Ветка EBufferUsageFlags::Volatile
648     Возвращает TEXT("Volatile")
649   Ветка EBufferUsageFlags::UnorderedAccess
650     Возвращает TEXT("UnorderedAccess")
651   Ветка EBufferUsageFlags::ByteAddressBuffer
652     Возвращает TEXT("ByteAddressBuffer")
653   Ветка EBufferUsageFlags::SourceCopy
654     Возвращает TEXT("SourceCopy")
655   Ветка EBufferUsageFlags::DrawIndirect
656     Возвращает TEXT("DrawIndirect")
657   Ветка EBufferUsageFlags::ShaderResource
658     Возвращает TEXT("ShaderResource")
659   Ветка EBufferUsageFlags::KeepCPUAccessible
660     Возвращает TEXT("KeepCPUAccessible")
661   Ветка EBufferUsageFlags::FastVRAM
662     Возвращает TEXT("FastVRAM")
663   Ветка EBufferUsageFlags::Shared
664     Возвращает TEXT("Shared")
665   Ветка EBufferUsageFlags::AccelerationStructure
666     Возвращает TEXT("AccelerationStructure")
667   Ветка EBufferUsageFlags::VertexBuffer
668     Возвращает TEXT("VertexBuffer")
669   Ветка EBufferUsageFlags::IndexBuffer
670     Возвращает TEXT("IndexBuffer")
671   Ветка EBufferUsageFlags::StructuredBuffer
672     Возвращает TEXT("StructuredBuffer")
673   Ветка EBufferUsageFlags::ReservedResource
674     Возвращает TEXT("ReservedResource")
676 Возвращает TEXT("")
```

<a id="sym-1514263"></a>

## GetUniformBufferBaseTypeString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 679 · function

```
const TCHAR * GetUniformBufferBaseTypeString(EUniformBufferBaseType BaseType)
```

AST · строки 679–737

```
681 Выбор ветви — switch (BaseType)
683   Ветка UBMT_INVALID
684     Возвращает TEXT("UBMT_INVALID")
685   Ветка UBMT_BOOL
686     Возвращает TEXT("UBMT_BOOL")
687   Ветка UBMT_INT32
688     Возвращает TEXT("UBMT_INT32")
689   Ветка UBMT_UINT32
690     Возвращает TEXT("UBMT_UINT32")
691   Ветка UBMT_FLOAT32
692     Возвращает TEXT("UBMT_FLOAT32")
693   Ветка UBMT_TEXTURE
694     Возвращает TEXT("UBMT_TEXTURE")
695   Ветка UBMT_SRV
696     Возвращает TEXT("UBMT_SRV")
697   Ветка UBMT_UAV
698     Возвращает TEXT("UBMT_UAV")
699   Ветка UBMT_SAMPLER
700     Возвращает TEXT("UBMT_SAMPLER")
701   Ветка UBMT_RDG_TEXTURE
702     Возвращает TEXT("UBMT_RDG_TEXTURE")
703   Ветка UBMT_RDG_TEXTURE_ACCESS
704     Возвращает TEXT("UBMT_RDG_TEXTURE_ACCESS")
705   Ветка UBMT_RDG_TEXTURE_ACCESS_ARRAY
706     Возвращает TEXT("UBMT_RDG_TEXTURE_ACCESS_ARRAY")
707   Ветка UBMT_RDG_TEXTURE_SRV
708     Возвращает TEXT("UBMT_RDG_TEXTURE_SRV")
709   Ветка UBMT_RDG_TEXTURE_NON_PIXEL_SRV
710     Возвращает TEXT("UBMT_RDG_TEXTURE_NON_PIXEL_SRV")
711   Ветка UBMT_RDG_TEXTURE_UAV
712     Возвращает TEXT("UBMT_RDG_TEXTURE_UAV")
713   Ветка UBMT_RDG_BUFFER_ACCESS
714     Возвращает TEXT("UBMT_RDG_BUFFER_ACCESS")
715   Ветка UBMT_RDG_BUFFER_ACCESS_ARRAY
716     Возвращает TEXT("UBMT_RDG_BUFFER_ACCESS_ARRAY")
717   Ветка UBMT_RDG_BUFFER_SRV
718     Возвращает TEXT("UBMT_RDG_BUFFER_SRV")
719   Ветка UBMT_RDG_BUFFER_UAV
720     Возвращает TEXT("UBMT_RDG_BUFFER_UAV")
721   Ветка UBMT_RDG_UNIFORM_BUFFER
722     Возвращает TEXT("UBMT_RDG_UNIFORM_BUFFER")
723   Ветка UBMT_NESTED_STRUCT
724     Возвращает TEXT("UBMT_NESTED_STRUCT")
725   Ветка UBMT_INCLUDED_STRUCT
726     Возвращает TEXT("UBMT_INCLUDED_STRUCT")
727   Ветка UBMT_REFERENCED_STRUCT
728     Возвращает TEXT("UBMT_REFERENCED_STRUCT")
729   Ветка UBMT_RENDER_TARGET_BINDING_SLOTS
730     Возвращает TEXT("UBMT_RENDER_TARGET_BINDING_SLOTS")
731   Ветка UBMT_RESOURCE_COLLECTION
732     Возвращает TEXT("UBMT_RESOURCE_COLLECTION")
733   Ветка UBMT_DESCRIPTOR_RANGE
734     Возвращает TEXT("UBMT_DESCRIPTOR_RANGE")
736 Возвращает TEXT("")
```

<a id="sym-1514264"></a>

## GetShaderCodeResourceBindingTypeName

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 739 · function

```
const TCHAR * GetShaderCodeResourceBindingTypeName(EShaderCodeResourceBindingType BindingType)
```

AST · строки 739–772

```
741 Выбор ветви — switch (BindingType)
743   Ветка EShaderCodeResourceBindingType::Invalid
743     Возвращает TEXT("Invalid")
744   Ветка EShaderCodeResourceBindingType::SamplerState
744     Возвращает TEXT("SamplerState")
745   Ветка EShaderCodeResourceBindingType::Texture2D
745     Возвращает TEXT("Texture2D")
746   Ветка EShaderCodeResourceBindingType::Texture2DArray
746     Возвращает TEXT("Texture2DArray")
747   Ветка EShaderCodeResourceBindingType::Texture2DMultiView
747     Возвращает TEXT("Texture2DMultiView")
748   Ветка EShaderCodeResourceBindingType::Texture2DMS
748     Возвращает TEXT("Texture2DMS")
749   Ветка EShaderCodeResourceBindingType::Texture3D
749     Возвращает TEXT("Texture3D")
750   Ветка EShaderCodeResourceBindingType::TextureCube
750     Возвращает TEXT("TextureCube")
751   Ветка EShaderCodeResourceBindingType::TextureCubeArray
751     Возвращает TEXT("TextureCubeArray")
752   Ветка EShaderCodeResourceBindingType::TextureMetadata
752     Возвращает TEXT("TextureMetadata")
753   Ветка EShaderCodeResourceBindingType::Buffer
753     Возвращает TEXT("Buffer")
754   Ветка EShaderCodeResourceBindingType::StructuredBuffer
754     Возвращает TEXT("StructuredBuffer")
755   Ветка EShaderCodeResourceBindingType::ByteAddressBuffer
755     Возвращает TEXT("ByteAddressBuffer")
756   Ветка EShaderCodeResourceBindingType::RaytracingAccelerationStructure
756     Возвращает TEXT("RaytracingAccelerationStructure")
757   Ветка EShaderCodeResourceBindingType::RWTexture2D
757     Возвращает TEXT("RWTexture2D")
758   Ветка EShaderCodeResourceBindingType::RWTexture2DArray
758     Возвращает TEXT("RWTexture2DArray")
759   Ветка EShaderCodeResourceBindingType::RWTexture2DMultiView
759     Возвращает TEXT("RWTexture2DMultiView")
760   Ветка EShaderCodeResourceBindingType::RWTexture3D
760     Возвращает TEXT("RWTexture3D")
761   Ветка EShaderCodeResourceBindingType::RWTextureCube
761     Возвращает TEXT("RWTextureCube")
762   Ветка EShaderCodeResourceBindingType::RWTextureMetadata
762     Возвращает TEXT("RWTextureMetadata")
763   Ветка EShaderCodeResourceBindingType::RWBuffer
763     Возвращает TEXT("RWBuffer")
764   Ветка EShaderCodeResourceBindingType::RWStructuredBuffer
764     Возвращает TEXT("RWStructuredBuffer")
765   Ветка EShaderCodeResourceBindingType::RWByteAddressBuffer
765     Возвращает TEXT("RWByteAddressBuffer")
766   Ветка EShaderCodeResourceBindingType::RasterizerOrderedTexture2D
766     Возвращает TEXT("RasterizerOrderedTexture2D")
767   Ветка EShaderCodeResourceBindingType::ResourceCollection
767     Возвращает TEXT("ResourceCollection")
768   Ветка EShaderCodeResourceBindingType::DescriptorRange
768     Возвращает TEXT("DescriptorRange")
769   Ветка default
769     Вызывает checkf(false, TEXT("Missing EShaderCodeResourceBindingType %d"), int32{EnumToUnderlyingType(BindingType)})
771 Возвращает TEXT("")
```

<a id="sym-1514265"></a>

## GetBindlessConfigurationFromString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 774 · function

```
bool GetBindlessConfigurationFromString(FStringView InString,ERHIBindlessConfiguration & OutBindlessConfiguration)
```

AST · строки 774–801

```
776 Если (InString.Equals(TEXT("Disabled"), ESearchCase::IgnoreCase))
778   Записывает в OutBindlessConfiguration значение ERHIBindlessConfiguration::Disabled
779   Возвращает true
782 Если (InString.Equals(TEXT("RayTracing"), ESearchCase::IgnoreCase))
784   Записывает в OutBindlessConfiguration значение ERHIBindlessConfiguration::RayTracing
785   Возвращает true
788 Если (InString.Equals(TEXT("Minimal"), ESearchCase::IgnoreCase))
790   Записывает в OutBindlessConfiguration значение ERHIBindlessConfiguration::Minimal
791   Возвращает true
794 Если (InString.Equals(TEXT("All"), ESearchCase::IgnoreCase))
796   Записывает в OutBindlessConfiguration значение ERHIBindlessConfiguration::All
797   Возвращает true
800 Возвращает false
```

<a id="sym-1514266"></a>

## GetBindlessConfigurationString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 803 · function

```
const TCHAR * GetBindlessConfigurationString(ERHIBindlessConfiguration InBindlessConfiguration)
```

AST · строки 803–815

```
805 Выбор ветви — switch (InBindlessConfiguration)
807   Ветка ERHIBindlessConfiguration::Disabled
807     Возвращает TEXT("Disabled")
808   Ветка ERHIBindlessConfiguration::RayTracing
808     Возвращает TEXT("RayTracing")
809   Ветка ERHIBindlessConfiguration::Minimal
809     Возвращает TEXT("Minimal")
810   Ветка ERHIBindlessConfiguration::All
810     Возвращает TEXT("All")
811   Ветка default
812     Вызывает checkf(false, TEXT("Unknown Bindless Configuration: %d"), static_cast<uint32>(InBindlessConfiguration))
813     Возвращает TEXT("")
```

<a id="sym-1514267"></a>

## GetDescriptorTypeString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 817 · function

```
const TCHAR * GetDescriptorTypeString(ERHIDescriptorType InDescriptorType)
```

AST · строки 817–835

```
819 Выбор ветви — switch (InDescriptorType)
821   Ветка ERHIDescriptorType::BufferSRV
821     Возвращает TEXT("BufferSRV")
822   Ветка ERHIDescriptorType::BufferUAV
822     Возвращает TEXT("BufferUAV")
823   Ветка ERHIDescriptorType::TypedBufferSRV
823     Возвращает TEXT("TypedBufferSRV")
824   Ветка ERHIDescriptorType::TypedBufferUAV
824     Возвращает TEXT("TypedBufferUAV")
825   Ветка ERHIDescriptorType::TextureSRV
825     Возвращает TEXT("TextureSRV")
826   Ветка ERHIDescriptorType::TextureUAV
826     Возвращает TEXT("TextureUAV")
827   Ветка ERHIDescriptorType::CBV
827     Возвращает TEXT("CBV")
828   Ветка ERHIDescriptorType::Sampler
828     Возвращает TEXT("Sampler")
829   Ветка ERHIDescriptorType::AccelerationStructure
829     Возвращает TEXT("AccelerationStructure")
830   Ветка ERHIDescriptorType::Invalid
830     Возвращает TEXT("Invalid")
831   Ветка default
832     Вызывает checkf(false, TEXT("Unknown DescriptorType: %d"), static_cast<uint32>(InDescriptorType))
833     Возвращает TEXT("")
```

<a id="sym-1514268"></a>

## GetDescriptorMaskString

Source/Runtime/RHI/Private/RHIStrings.cpp, строка 837 · function

```
FString GetDescriptorMaskString(ERHIDescriptorTypeMask InTypeMask)
```

AST · строки 837–863

```
839 Объявляет — TStringBuilder<128> Result;
841 Если (InTypeMask == ERHIDescriptorTypeMask::None)
843   Вызывает Result.Append(TEXT("<empty>"))
845 Иначе
847   Объявляет — uint32 IterMask = static_cast<uint32>(InTypeMask);
848   Цикл с условием — while (IterMask)
850     Объявляет — const uint32 TypeIndex = FBitSet::GetAndClearNextBit(IterMask);
851     Объявляет — const ERHIDescriptorType DescriptorType = static_cast<ERHIDescriptorType>(TypeIndex);
853     Если (Result.Len())
855       Вызывает Result.Append(TEXT("|"))
858     Вызывает Result.Append(GetDescriptorTypeString(DescriptorType))
862 Возвращает FString(Result)
```

<a id="sym-1514269"></a>

## FRHITextureInitializer::FRHITextureInitializer

Source/Runtime/RHI/Private/RHITextureInitializer.cpp, строка 8 · function

```
FRHITextureInitializer::FRHITextureInitializer(FRHICommandListBase & RHICmdList,FRHITexture * InTexture,void * InWritableData,uint64 InWritableSize,FRHITextureInitializer::FFinalizeCallback && InFinalizeCallback,FGetSubresourceCallback && InGetSubresourceCallback)
```

AST · строки 8–19

```
9 Инициализирует — : FinalizeCallback(Forward<FFinalizeCallback>(InFinalizeCallback)) , GetSubresourceCallback(Forward<FGetSubresourceCallback>(InGetSubresourceCallback)) , CommandList(&RHICmdList) , Texture(InTexture) , WritableData(InWritableData) , WritableSize(InWritableSize) , Desc(InTexture->GetDesc())
17 Вызывает check(InTexture != nullptr)
18 Вызывает RHICmdList.AddPendingTextureUpload(InTexture)
```

<a id="sym-1514270"></a>

## FRHITextureInitializer::Finalize

Source/Runtime/RHI/Private/RHITextureInitializer.cpp, строка 21 · function

```
FTextureRHIRef FRHITextureInitializer::Finalize()
```

AST · строки 21–42

```
23 Объявляет — FTextureRHIRef Result;
24 Если (FinalizeCallback)
26   Вызывает check(Texture != nullptr)
28   Вызывает LLM_SCOPE(EnumHasAnyFlags(Texture->GetFlags(), TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable) ? ELLMTag::RenderTargets : ELLMTag::Textures)
30   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(Texture->GetOwnerName(), ELLMTagSet::Assets)
31   Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(FRHITextureCreateDesc().GetTraceClassName(), ELLMTagSet::AssetClasses)
32   Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(Texture->GetName(), FRHITextureCreateDesc().GetTraceClassName(), Texture->GetOwnerName())
34   Объявляет — FRHICommandListScopedPipelineGuard ScopedPipeline(*CommandList);
35   Записывает в Result значение FinalizeCallback(*CommandList)
37   Вызывает RemovePendingTextureUpload()
39   Вызывает Reset()
41 Возвращает Result
```

<a id="sym-1514271"></a>

## FRHITextureInitializer::RemovePendingTextureUpload

Source/Runtime/RHI/Private/RHITextureInitializer.cpp, строка 44 · function

```
void FRHITextureInitializer::RemovePendingTextureUpload()
```

Передаёт управление CommandList->RemovePendingTextureUpload с аргументами Texture. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает CommandList->RemovePendingTextureUpload(Texture)
```

<a id="sym-1514272"></a>

## FRHITextureReference::FRHITextureReference

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 8 · function

```
FRHITextureReference::FRHITextureReference(FRHITexture * InReferencedTexture)
```

AST · строки 8–16

```
9 Инициализирует — : FRHITexture(RRT_TextureReference) , ReferencedTexture(InReferencedTexture ? InReferencedTexture : DefaultTexture.GetReference()) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , BindlessHandle(FRHIDescriptorHandle())
15 Вызывает check(DefaultTexture)
```

<a id="sym-1514273"></a>

## FRHITextureReference::FRHITextureReference

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 19 · function

```
FRHITextureReference::FRHITextureReference(FRHITexture * InReferencedTexture,FRHIDescriptorHandle InBindlessHandle)
```

AST · строки 19–25

```
20 Инициализирует — : FRHITexture(RRT_TextureReference) , ReferencedTexture(InReferencedTexture ? InReferencedTexture : DefaultTexture.GetReference()) , BindlessHandle(InBindlessHandle)
24 Вызывает check(DefaultTexture)
```

<a id="sym-1514274"></a>

## FRHITextureReference::~FRHITextureReference

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 28 · prototype

```
FRHITextureReference::~FRHITextureReference()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514275"></a>

## FRHITextureReference::GetTextureReference

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 30 · function

```
FRHITextureReference * FRHITextureReference::GetTextureReference()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 30–33

```
32 Возвращает this
```

<a id="sym-1514276"></a>

## FRHITextureReference::GetDefaultBindlessHandle

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 35 · function

```
FRHIDescriptorHandle FRHITextureReference::GetDefaultBindlessHandle() const
```

AST · строки 35–46

```
37 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
38   Если (BindlessHandle.IsValid())
40     Возвращает BindlessHandle
44 Вызывает check(ReferencedTexture)
45 Возвращает ReferencedTexture->GetDefaultBindlessHandle()
```

<a id="sym-1514277"></a>

## FRHITextureReference::GetNativeResource

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 48 · function

```
void * FRHITextureReference::GetNativeResource() const
```

AST · строки 48–52

```
50 Вызывает check(ReferencedTexture)
51 Возвращает ReferencedTexture->GetNativeResource()
```

<a id="sym-1514278"></a>

## FRHITextureReference::GetNativeShaderResourceView

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 54 · function

```
void * FRHITextureReference::GetNativeShaderResourceView() const
```

AST · строки 54–58

```
56 Вызывает check(ReferencedTexture)
57 Возвращает ReferencedTexture->GetNativeShaderResourceView()
```

<a id="sym-1514279"></a>

## FRHITextureReference::GetTextureBaseRHI

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 60 · function

```
void * FRHITextureReference::GetTextureBaseRHI()
```

AST · строки 60–64

```
62 Вызывает check(ReferencedTexture)
63 Возвращает ReferencedTexture->GetTextureBaseRHI()
```

<a id="sym-1514280"></a>

## FRHITextureReference::GetWriteMaskProperties

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 66 · function

```
void FRHITextureReference::GetWriteMaskProperties(void * & OutData,uint32 & OutSize)
```

AST · строки 66–70

```
68 Вызывает check(ReferencedTexture)
69 Возвращает ReferencedTexture->GetWriteMaskProperties(OutData, OutSize)
```

<a id="sym-1514281"></a>

## FRHITextureReference::GetTrackerResource

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 73 · function

```
RHIValidation::FResource * FRHITextureReference::GetTrackerResource()
```

AST · строки 73–77

```
75 Вызывает check(ReferencedTexture)
76 Возвращает ReferencedTexture->GetTrackerResource()
```

<a id="sym-1514282"></a>

## FRHITextureReference::GetDesc

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 80 · function

```
const FRHITextureDesc & FRHITextureReference::GetDesc() const
```

Границы Ctags · строки 80–84

```
82 Вызывает check(ReferencedTexture)
83 Возвращает ReferencedTexture->GetDesc()
```

<a id="sym-1514283"></a>

## FRHITextureReference::SetTrackedAccessFromContext

Source/Runtime/RHI/Private/RHITextureReference.cpp, строка 86 · function

```
void FRHITextureReference::SetTrackedAccessFromContext(FRHITrackedAccess InTrackedAccess)
```

AST · строки 86–90

```
88 Вызывает check(ReferencedTexture)
89 Вызывает ReferencedTexture->SetTrackedAccessFromContext(InTrackedAccess)
```

<a id="sym-1514284"></a>

## RenderTracing::CommandListCreated

Source/Runtime/RHI/Private/RHITracing.cpp, строка 86 · function

```
void RenderTracing::CommandListCreated(const FRHICommandListBase & CmdList,bool bImmediate)
```

AST · строки 86–96

```
88 Если (!IsEnabled(ERenderTracingChannels::RHICmdLists))
90   Завершает вызов без значения
93 Операция — RENDER_TRACE_LOG(CommandListCreated) << RENDER_TRACE_VALUE(CommandListCreated, CmdListID, reinterpret_cast<uintptr_t>(&CmdList)) << RENDER_TRACE_VALUE(CommandListCreated, bImmediate, bImmediate)
```

<a id="sym-1514285"></a>

## RenderTracing::CommandListDetach

Source/Runtime/RHI/Private/RHITracing.cpp, строка 98 · function

```
void RenderTracing::CommandListDetach(const FRHICommandListBase & SourceCmdList,const FRHICommandListBase & DetachedCmdList,bool bIsImmediateFlush)
```

AST · строки 98–109

```
100 Если (!IsEnabled(ERenderTracingChannels::RHICmdLists))
102   Завершает вызов без значения
105 Операция — RENDER_TRACE_LOG(CommandListDetach) << RENDER_TRACE_VALUE(CommandListDetach, SourceCmdListID, reinterpret_cast<uintptr_t>(&SourceCmdList)) << RENDER_TRACE_VALUE(CommandListDetach, DetachedCmdListID, reinterpret_cast<uintptr_t>(&DetachedCmdList)) << RENDER_TRACE_VALUE(CommandListDetach, bIsImmediateFlush, bIsImmediateFlush)
```

<a id="sym-1514286"></a>

## RenderTracing::CommandListFinishRecording

Source/Runtime/RHI/Private/RHITracing.cpp, строка 111 · function

```
void RenderTracing::CommandListFinishRecording(const FRHICommandListBase & CmdList,bool bUsesLockFence)
```

AST · строки 111–124

```
113 Если (!IsEnabled(ERenderTracingChannels::RHICmdLists))
115   Завершает вызов без значения
118 Объявляет — uint8 Flags = 0;
119 Обновляет Flags операцией |= с (uint8)bUsesLockFence << 0
121 Операция — RENDER_TRACE_LOG(CommandListFinishRecording) << RENDER_TRACE_VALUE(CommandListFinishRecording, CmdListID, reinterpret_cast<uintptr_t>(&CmdList)) << RENDER_TRACE_VALUE(CommandListFinishRecording, Flags, Flags)
```

<a id="sym-1514287"></a>

## RenderTracing::CommandListDestroyed

Source/Runtime/RHI/Private/RHITracing.cpp, строка 126 · function

```
void RenderTracing::CommandListDestroyed(const FRHICommandListBase & CmdList)
```

AST · строки 126–135

```
128 Если (!IsEnabled(ERenderTracingChannels::RHICmdLists))
130   Завершает вызов без значения
133 Операция — RENDER_TRACE_LOG(CommandListDestroyed) << RENDER_TRACE_VALUE(CommandListDestroyed, CmdListID, reinterpret_cast<uintptr_t>(&CmdList))
```

<a id="sym-1514288"></a>

## RenderTracing::SubmitCommandLists

Source/Runtime/RHI/Private/RHITracing.cpp, строка 137 · function

```
uint32 RenderTracing::SubmitCommandLists(TConstArrayView<FRHICommandListBase * > CmdLists,ERHISubmitFlags Flags)
```

AST · строки 137–154

```
139 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
141   Возвращает 0
146 Объявляет — const uint32 RTSubmissionID = EnumHasAllFlags(Flags, ERHISubmitFlags::SubmitToGPU) ? GNextRTSubmissionID++ : 0;
148 Операция — RENDER_TRACE_LOG(SubmitCommandLists) << RENDER_TRACE_ARRAY_VALUE(SubmitCommandLists, CmdListIDs, CmdLists, uint64) << RENDER_TRACE_VALUE(SubmitCommandLists, RTSubmissionID, RTSubmissionID) << RENDER_TRACE_VALUE(SubmitCommandLists, Flags, static_cast<uint16>(Flags))
153 Возвращает RTSubmissionID
```

<a id="sym-1514289"></a>

## RenderTracing::SplitTranslateJob

Source/Runtime/RHI/Private/RHITracing.cpp, строка 156 · function

```
void RenderTracing::SplitTranslateJob(const void * TranslateJobID,FRHICommandListBase & CmdList,bool bSplitParallel,bool bSplitForThreshold,bool bSplitForParentChild)
```

AST · строки 156–172

```
158 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
160   Завершает вызов без значения
163 Объявляет — uint8 Flags = 0;
164 Обновляет Flags операцией |= с (uint8)bSplitParallel << 0
165 Обновляет Flags операцией |= с (uint8)bSplitForThreshold << 1
166 Обновляет Flags операцией |= с (uint8)bSplitForParentChild << 2
168 Операция — RENDER_TRACE_LOG(SplitTranslateJob) << RENDER_TRACE_VALUE(SplitTranslateJob, TranslateJobID, reinterpret_cast<uintptr_t>(TranslateJobID)) << RENDER_TRACE_VALUE(SplitTranslateJob, CmdListID, reinterpret_cast<uintptr_t>(&CmdList)) << RENDER_TRACE_VALUE(SplitTranslateJob, Flags, Flags)
```

<a id="sym-1514290"></a>

## RenderTracing::DispatchCommandList

Source/Runtime/RHI/Private/RHITracing.cpp, строка 174 · function

```
void RenderTracing::DispatchCommandList(const void * TranslateJobID,const FRHICommandListBase & CmdList)
```

AST · строки 174–184

```
176 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
178   Завершает вызов без значения
181 Операция — RENDER_TRACE_LOG(DispatchCommandList) << RENDER_TRACE_VALUE(DispatchCommandList, TranslateJobID, reinterpret_cast<uintptr_t>(TranslateJobID)) << RENDER_TRACE_VALUE(DispatchCommandList, CmdListID, reinterpret_cast<uintptr_t>(&CmdList))
```

<a id="sym-1514291"></a>

## RenderTracing::BeginTranslateCommandList

Source/Runtime/RHI/Private/RHITracing.cpp, строка 186 · function

```
void RenderTracing::BeginTranslateCommandList(const void * TranslateJobID,const FRHICommandListBase & CmdList)
```

AST · строки 186–196

```
188 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
190   Завершает вызов без значения
193 Операция — RENDER_TRACE_LOG(BeginTranslateCommandList) << RENDER_TRACE_VALUE(BeginTranslateCommandList, TranslateJobID, reinterpret_cast<uintptr_t>(TranslateJobID)) << RENDER_TRACE_VALUE(BeginTranslateCommandList, CmdListID, reinterpret_cast<uintptr_t>(&CmdList))
```

<a id="sym-1514292"></a>

## RenderTracing::ActivatePipelines

Source/Runtime/RHI/Private/RHITracing.cpp, строка 198 · function

```
void RenderTracing::ActivatePipelines(const FRHICommandListBase & CmdList,uint8 Pipelines)
```

AST · строки 198–208

```
200 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
202   Завершает вызов без значения
205 Операция — RENDER_TRACE_LOG(ActivatePipelines) << RENDER_TRACE_VALUE(ActivatePipelines, CmdListID, reinterpret_cast<uintptr_t>(&CmdList)) << RENDER_TRACE_VALUE(ActivatePipelines, Pipelines, Pipelines)
```

<a id="sym-1514293"></a>

## RenderTracing::SetTranslateContext

Source/Runtime/RHI/Private/RHITracing.cpp, строка 210 · function

```
void RenderTracing::SetTranslateContext(const FRHICommandListBase & CmdList,const IRHIComputeContext * Context,uint8 Pipeline)
```

AST · строки 210–221

```
212 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
214   Завершает вызов без значения
217 Операция — RENDER_TRACE_LOG(SetTranslateContext) << RENDER_TRACE_VALUE(SetTranslateContext, CmdListID, reinterpret_cast<uintptr_t>(&CmdList)) << RENDER_TRACE_VALUE(SetTranslateContext, ContextID, reinterpret_cast<uintptr_t>(Context)) << RENDER_TRACE_VALUE(SetTranslateContext, Pipeline, Pipeline)
```

<a id="sym-1514294"></a>

## RenderTracing::EndTranslateCommandList

Source/Runtime/RHI/Private/RHITracing.cpp, строка 223 · function

```
void RenderTracing::EndTranslateCommandList(const FRHICommandListBase & CmdList)
```

AST · строки 223–232

```
225 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
227   Завершает вызов без значения
230 Операция — RENDER_TRACE_LOG(EndTranslateCommandList) << RENDER_TRACE_VALUE(EndTranslateCommandList, CmdListID, reinterpret_cast<uintptr_t>(&CmdList))
```

<a id="sym-1514295"></a>

## RenderTracing::FinalizeTranslateJob

Source/Runtime/RHI/Private/RHITracing.cpp, строка 234 · function

```
void RenderTracing::FinalizeTranslateJob(const void * TranslateJobID,bool bParallel,bool bUsingSubCmdLists)
```

AST · строки 234–248

```
236 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
238   Завершает вызов без значения
241 Объявляет — uint8 Flags = 0;
242 Обновляет Flags операцией |= с (uint8)bParallel << 0
243 Обновляет Flags операцией |= с (uint8)bUsingSubCmdLists << 1
245 Операция — RENDER_TRACE_LOG(FinalizeTranslateJob) << RENDER_TRACE_VALUE(FinalizeTranslateJob, TranslateJobID, reinterpret_cast<uintptr_t>(TranslateJobID)) << RENDER_TRACE_VALUE(FinalizeTranslateJob, Flags, Flags)
```

<a id="sym-1514296"></a>

## RenderTracing::SubmitTranslateJobs

Source/Runtime/RHI/Private/RHITracing.cpp, строка 250 · function

```
void RenderTracing::SubmitTranslateJobs(TConstArrayView<void * > TranslateJobIDs,uint64 SubmissionID)
```

AST · строки 250–260

```
252 Если (!IsEnabled(ERenderTracingChannels::RHITranslation))
254   Завершает вызов без значения
257 Операция — RENDER_TRACE_LOG(SubmitTranslateJobs) << RENDER_TRACE_ARRAY_VALUE(SubmitTranslateJobs, TranslateJobIDs, TranslateJobIDs, uint64) << RENDER_TRACE_VALUE(SubmitTranslateJobs, SubmissionID, SubmissionID)
```

<a id="sym-1514297"></a>

## RenderTracing::CommandListCreated

Source/Runtime/RHI/Private/RHITracing.h, строка 14 · prototype

```
void RenderTracing::CommandListCreated(const FRHICommandListBase & CmdList,bool bImmediate)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514284)

<a id="sym-1514298"></a>

## RenderTracing::CommandListDetach

Source/Runtime/RHI/Private/RHITracing.h, строка 15 · prototype

```
void RenderTracing::CommandListDetach(const FRHICommandListBase & SourceCmdList,const FRHICommandListBase & DetachedCmdList,bool bIsImmediateFlush)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514285)

<a id="sym-1514299"></a>

## RenderTracing::CommandListFinishRecording

Source/Runtime/RHI/Private/RHITracing.h, строка 16 · prototype

```
void RenderTracing::CommandListFinishRecording(const FRHICommandListBase & CmdList,bool bUsesLockFence)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514286)

<a id="sym-1514300"></a>

## RenderTracing::CommandListDestroyed

Source/Runtime/RHI/Private/RHITracing.h, строка 17 · prototype

```
void RenderTracing::CommandListDestroyed(const FRHICommandListBase & CmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514287)

<a id="sym-1514301"></a>

## RenderTracing::SubmitCommandLists

Source/Runtime/RHI/Private/RHITracing.h, строка 19 · prototype

```
uint32 RenderTracing::SubmitCommandLists(TConstArrayView<FRHICommandListBase * > CmdLists,ERHISubmitFlags Flags)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514288)

<a id="sym-1514302"></a>

## RenderTracing::SplitTranslateJob

Source/Runtime/RHI/Private/RHITracing.h, строка 20 · prototype

```
void RenderTracing::SplitTranslateJob(const void * TranslateJobID,FRHICommandListBase & CmdList,bool bSplitParallel,bool bSplitForThreshold,bool bSplitForParentChild)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514289)

<a id="sym-1514303"></a>

## RenderTracing::DispatchCommandList

Source/Runtime/RHI/Private/RHITracing.h, строка 21 · prototype

```
void RenderTracing::DispatchCommandList(const void * TranslateJobID,const FRHICommandListBase & CmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514290)

<a id="sym-1514304"></a>

## RenderTracing::BeginTranslateCommandList

Source/Runtime/RHI/Private/RHITracing.h, строка 22 · prototype

```
void RenderTracing::BeginTranslateCommandList(const void * TranslateJobID,const FRHICommandListBase & CmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514291)

<a id="sym-1514305"></a>

## RenderTracing::EndTranslateCommandList

Source/Runtime/RHI/Private/RHITracing.h, строка 23 · prototype

```
void RenderTracing::EndTranslateCommandList(const FRHICommandListBase & CmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514294)

<a id="sym-1514306"></a>

## RenderTracing::ActivatePipelines

Source/Runtime/RHI/Private/RHITracing.h, строка 24 · prototype

```
void RenderTracing::ActivatePipelines(const FRHICommandListBase & CmdList,uint8 Pipelines)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514292)

<a id="sym-1514307"></a>

## RenderTracing::SetTranslateContext

Source/Runtime/RHI/Private/RHITracing.h, строка 25 · prototype

```
void RenderTracing::SetTranslateContext(const FRHICommandListBase & CmdList,const IRHIComputeContext * Context,uint8 Pipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514293)

<a id="sym-1514308"></a>

## RenderTracing::FinalizeTranslateJob

Source/Runtime/RHI/Private/RHITracing.h, строка 26 · prototype

```
void RenderTracing::FinalizeTranslateJob(const void * TranslateJobID,bool bParallel,bool bUsingSubCmdLists)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514295)

<a id="sym-1514309"></a>

## RenderTracing::SubmitTranslateJobs

Source/Runtime/RHI/Private/RHITracing.h, строка 27 · prototype

```
void RenderTracing::SubmitTranslateJobs(TConstArrayView<void * > TranslateJobIDs,uint64 SubmissionID)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514296)

<a id="sym-1514310"></a>

## FRHITransientResource::FRHITransientResource

Source/Runtime/RHI/Private/RHITransientResourceAllocator.cpp, строка 5 · function

```
FRHITransientResource::FRHITransientResource(FRHIResource * InResource,uint64 InGpuVirtualAddress,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,ERHITransientResourceType InResourceType)
```

AST · строки 5–18

```
12 Инициализирует — : Resource(InResource) , GpuVirtualAddress(InGpuVirtualAddress) , Hash(InHash) , Size(InSize) , AllocationType(InAllocationType) , ResourceType(InResourceType)
18 Пустое тело функции.
```

<a id="sym-1514311"></a>

## FRHITransientResource::FRHITransientResource

Source/Runtime/RHI/Private/RHITransientResourceAllocator.cpp, строка 20 · function

```
FRHITransientResource::FRHITransientResource(const FResourceTask & InResourceTask,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,ERHITransientResourceType InResourceType)
```

AST · строки 20–31

```
26 Инициализирует — : ResourceTask(InResourceTask) , Hash(InHash) , Size(InSize) , AllocationType(InAllocationType) , ResourceType(InResourceType)
31 Пустое тело функции.
```

<a id="sym-1514312"></a>

## FRHITransientResource::~FRHITransientResource

Source/Runtime/RHI/Private/RHITransientResourceAllocator.cpp, строка 33 · prototype

```
FRHITransientResource::~FRHITransientResource()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514313"></a>

## FRHITransientTexture::FRHITransientTexture

Source/Runtime/RHI/Private/RHITransientResourceAllocator.cpp, строка 35 · function

```
FRHITransientTexture::FRHITransientTexture(const FResourceTask & InResourceTask,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,const FRHITextureCreateInfo & InCreateInfo)
```

AST · строки 35–43

```
41 Инициализирует — : FRHITransientResource(InResourceTask, InHash, InSize, InAllocationType, ERHITransientResourceType::Texture) , CreateInfo(InCreateInfo)
43 Пустое тело функции.
```

<a id="sym-1514314"></a>

## FRHITransientTexture::FRHITransientTexture

Source/Runtime/RHI/Private/RHITransientResourceAllocator.cpp, строка 45 · function

```
FRHITransientTexture::FRHITransientTexture(FRHIResource * InTexture,uint64 InGpuVirtualAddress,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,const FRHITextureCreateInfo & InCreateInfo)
```

AST · строки 45–54

```
52 Инициализирует — : FRHITransientResource(InTexture, InGpuVirtualAddress, InHash, InSize, InAllocationType, ERHITransientResourceType::Texture) , CreateInfo(InCreateInfo)
54 Пустое тело функции.
```

<a id="sym-1514315"></a>

## FRHITransientTexture::~FRHITransientTexture

Source/Runtime/RHI/Private/RHITransientResourceAllocator.cpp, строка 56 · prototype

```
FRHITransientTexture::~FRHITransientTexture()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514316"></a>

## FRHITransientBuffer::~FRHITransientBuffer

Source/Runtime/RHI/Private/RHITransientResourceAllocator.cpp, строка 58 · prototype

```
FRHITransientBuffer::~FRHITransientBuffer()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514317"></a>

## GetViewableResource

Source/Runtime/RHI/Private/RHITransition.cpp, строка 9 · function

```
FRHIViewableResource * GetViewableResource(const FRHITransitionInfo & Info)
```

AST · строки 9–41

```
11 Выбор ветви — switch (Info.Type)
13   Ветка FRHITransitionInfo::EType::Buffer
15     Возвращает Info.Buffer
18   Ветка FRHITransitionInfo::EType::Texture
20     Если (!Info.Texture)
22       Возвращает nullptr
25     Объявляет — FRHITextureReference* TextureReference = Info.Texture->GetTextureReference();
26     Если (TextureReference)
28       Возвращает TextureReference->GetReferencedTexture()
31     Возвращает Info.Texture
34   Ветка FRHITransitionInfo::EType::UAV
36     Возвращает Info.UAV ? Info.UAV->GetResource() : nullptr
40 Возвращает nullptr
```

<a id="sym-1514318"></a>

## FRHITransition::Cleanup

Source/Runtime/RHI/Private/RHITransition.cpp, строка 43 · function

```
void FRHITransition::Cleanup() const
```

AST · строки 43–51

```
45 Объявляет — FRHITransition* Transition = const_cast<FRHITransition*>(this);
46 Вызывает RHIReleaseTransition(Transition)
49 Вызывает Transition->~FRHITransition()
50 Вызывает FRHICmdListBaseLinearAllocator::Free(Transition)
```

<a id="sym-1514319"></a>

## FDumpTransitionsHelper::DumpTransitionForResourceHandler

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 46 · function

```
void FDumpTransitionsHelper::DumpTransitionForResourceHandler()
```

AST · строки 46–50

```
48 Объявляет — const FString NewValue = CVarDumpTransitionsForResource.GetValueOnGameThread();
49 Записывает в DumpTransitionForResource значение FName(*NewValue)
```

<a id="sym-1514320"></a>

## FDumpTransitionsHelper::DumpResourceTransition

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 52 · function

```
void FDumpTransitionsHelper::DumpResourceTransition(const FName & ResourceName,const ERHIAccess TransitionType)
```

AST · строки 52–64

```
54 Объявляет — const FName ResourceDumpName = FDumpTransitionsHelper::DumpTransitionForResource;
55 Если ((ResourceDumpName != NAME_None) && (ResourceDumpName == ResourceName))
57   Объявляет — const uint32 DumpCallstackSize = 2047;
58   Объявляет — ANSICHAR DumpCallstack[DumpCallstackSize] = { 0 };
60   Вызывает FPlatformStackWalk::StackWalkAndDump(DumpCallstack, DumpCallstackSize, 2)
61   Вызывает UE_LOGF(LogRHI, Log, "%ls transition to: %ls", *ResourceDumpName.ToString(), *GetRHIAccessName(TransitionType))
62   Вызывает UE_LOGF(LogRHI, Log, "%ls", ANSI_TO_TCHAR(DumpCallstack))
```

<a id="sym-1514321"></a>

## FDumpTransitionsHelper::CVarDumpTransitionsForResourceSink

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 66 · prototype

```
FAutoConsoleVariableSink FDumpTransitionsHelper::CVarDumpTransitionsForResourceSink(FConsoleCommandDelegate::CreateStatic (& FDumpTransitionsHelper::DumpTransitionForResourceHandler))
```

Реализация для этой записи пока не установлена.

<a id="sym-1514322"></a>

## SetDepthBoundsTest

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 68 · function

```
void SetDepthBoundsTest(FRHICommandList & RHICmdList,float WorldSpaceDepthNear,float WorldSpaceDepthFar,const FMatrix & ProjectionMatrix)
```

AST · строки 68–89

```
70 Если (GSupportsDepthBoundsTest)
72   Объявляет — FVector4 Near = ProjectionMatrix.TransformFVector4(FVector4(0, 0, WorldSpaceDepthNear));
73   Объявляет — FVector4 Far = ProjectionMatrix.TransformFVector4(FVector4(0, 0, WorldSpaceDepthFar));
74   Объявляет — float DepthNear = float(Near.Z / Near.W);
75   Объявляет — float DepthFar = float(Far.Z / Far.W);
77   Записывает в DepthFar значение FMath::Clamp(DepthFar, 0.0f, 1.0f)
78   Записывает в DepthNear значение FMath::Clamp(DepthNear, 0.0f, 1.0f)
80   Если (DepthNear <= DepthFar)
82     Записывает в DepthNear значение 1.0f
83     Записывает в DepthFar значение 0.0f
87   Вызывает RHICmdList.SetDepthBounds(DepthFar, DepthNear)
```

<a id="sym-1514323"></a>

## OnEnableConsole120FpsCVarRHIChanged

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 150 · function

```
void OnEnableConsole120FpsCVarRHIChanged(IConsoleVariable * Variable)
```

AST · строки 150–160

```
152 Обновляет InternalEnableConsole120Fps операцией &= с (FPlatformMisc::GetMaxSupportedRefreshRate() >= 120)
153 Если (InternalEnableConsole120Fps != GEnableConsole120Fps)
155   Записывает в GEnableConsole120Fps значение InternalEnableConsole120Fps
157   Вызывает FPlatformRHIFramePacer::SetFramePace(GEnableConsole120Fps ? 120 : 60)
158   Вызывает UE_LOGF(LogRHI, Log, "Console 120Fps = %d", GEnableConsole120Fps)
```

<a id="sym-1514324"></a>

## FRHIFrameFlipTrackingRunnable::FFramePair::FFramePair

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 180 · function

```
FRHIFrameFlipTrackingRunnable::FFramePair::FFramePair(uint64 InPresentIndex,const UE::Tasks::FTaskEvent & InEvent)
```

AST · строки 180–183

```
181 Инициализирует — : PresentIndex(InPresentIndex) , Event(InEvent)
183 Пустое тело функции.
```

<a id="sym-1514325"></a>

## FRHIFrameFlipTrackingRunnable::FFramePair::~FFramePair

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 185 · function

```
FRHIFrameFlipTrackingRunnable::FFramePair::~FFramePair()
```

AST · строки 185–189

```
187 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SyncTrigger_Swapchain)
188 Вызывает Event.Trigger()
```

<a id="sym-1514326"></a>

## FRHIFrameFlipTrackingRunnable::FRHIFrameFlipTrackingRunnable

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 196 · prototype

```
FRHIFrameFlipTrackingRunnable::FRHIFrameFlipTrackingRunnable()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514332)

<a id="sym-1514327"></a>

## FRHIFrameFlipTrackingRunnable::Run

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 198 · prototype

```
uint32 FRHIFrameFlipTrackingRunnable::Run()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514342)

<a id="sym-1514328"></a>

## FRHIFrameFlipTrackingRunnable::Stop

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 199 · prototype

```
void FRHIFrameFlipTrackingRunnable::Stop()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514343)

<a id="sym-1514329"></a>

## FRHIFrameFlipTrackingRunnable::Initialize

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 202 · prototype

```
void FRHIFrameFlipTrackingRunnable::Initialize()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514344)

<a id="sym-1514330"></a>

## FRHIFrameFlipTrackingRunnable::Shutdown

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 203 · prototype

```
void FRHIFrameFlipTrackingRunnable::Shutdown()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514345)

<a id="sym-1514331"></a>

## FRHIFrameFlipTrackingRunnable::TriggerTaskEventOnFlip

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 205 · prototype

```
void FRHIFrameFlipTrackingRunnable::TriggerTaskEventOnFlip(uint64 PresentIndex,UE::Tasks::FTaskEvent Event)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514346)

<a id="sym-1514332"></a>

## FRHIFrameFlipTrackingRunnable::FRHIFrameFlipTrackingRunnable

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 208 · function

```
FRHIFrameFlipTrackingRunnable::FRHIFrameFlipTrackingRunnable()
```

AST · строки 208–209

```
209 Пустое тело функции.
```

<a id="sym-1514333"></a>

## FRHIFrameOffsetThread::Run

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 224 · function

```
uint32 FRHIFrameOffsetThread::Run()
```

AST · строки 224–260

```
226 Цикл с условием — while (bRun)
228   Объявляет — FRHIFlipDetails NewFlipFrame = GDynamicRHI->RHIWaitForFlip(-1);
230   Объявляет — int32 SyncInterval = RHIGetSyncInterval();
231   Объявляет — double TargetFrameTimeInSeconds = double(SyncInterval) / double(FPlatformMisc::GetMaxRefreshRate());
232   Объявляет — double SlackInSeconds = FMath::Min(RHIGetSyncSlackMS() / 1000.0, TargetFrameTimeInSeconds);
233   Объявляет — double TargetFlipTime = (NewFlipFrame.VBlankTimeInSeconds + TargetFrameTimeInSeconds) - SlackInSeconds;
235   Объявляет — double Timeout = FMath::Max(0.0, TargetFlipTime - FPlatformTime::ToSeconds64(FPlatformTime::Cycles64()));
237   Вызывает FPlatformProcess::Sleep(Timeout)
241   Объявляет — FScopeLock Lock(&CS);
242   Записывает в LastFlipFrame значение NewFlipFrame
243   Записывает в LastFlipFrame.FlipTimeInSeconds значение LastFlipFrame.FlipTimeInSeconds + TargetFrameTimeInSeconds - SlackInSeconds
244   Записывает в LastFlipFrame.VBlankTimeInSeconds значение LastFlipFrame.VBlankTimeInSeconds + TargetFrameTimeInSeconds - SlackInSeconds
245   Операция — LastFlipFrame.PresentIndex++
248   Ветка препроцессора — #if UE_INPUT_LATENCY_TRACKING
249     Вызывает RHIFrameInfoSetVsyncDetails(NewFlipFrame)
253   Если (WaitEvent)
255     Вызывает WaitEvent->Trigger()
259 Возвращает 0
```

<a id="sym-1514334"></a>

## FRHIFrameOffsetThread::Stop

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 262 · function

```
void FRHIFrameOffsetThread::Stop()
```

AST · строки 262–266

```
264 Записывает в bRun значение false
265 Вызывает GDynamicRHI->RHISignalFlipEvent()
```

<a id="sym-1514335"></a>

## FRHIFrameOffsetThread::FRHIFrameOffsetThread

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 269 · function

```
FRHIFrameOffsetThread::FRHIFrameOffsetThread()
```

AST · строки 269–270

```
270 Пустое тело функции.
```

<a id="sym-1514336"></a>

## FRHIFrameOffsetThread::~FRHIFrameOffsetThread

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 272 · function

```
FRHIFrameOffsetThread::~FRHIFrameOffsetThread()
```

AST · строки 272–274

```
273 Пустое тело функции.
```

<a id="sym-1514337"></a>

## FRHIFrameOffsetThread::WaitForFlip

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 276 · function

```
FRHIFlipDetails FRHIFrameOffsetThread::WaitForFlip(double Timeout)
```

AST · строки 276–290

```
278 Вызывает check(Singleton.WaitEvent)
279 Если (Timeout >= 0)
281   Вызывает Singleton.WaitEvent->Wait((uint32)(Timeout * 1000.0))
283 Иначе
285   Вызывает Singleton.WaitEvent->Wait()
288 Объявляет — FScopeLock Lock(&Singleton.CS);
289 Возвращает Singleton.LastFlipFrame
```

<a id="sym-1514338"></a>

## FRHIFrameOffsetThread::Signal

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 292 · function

```
void FRHIFrameOffsetThread::Signal()
```

Передаёт управление Singleton.WaitEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает Singleton.WaitEvent->Trigger()
```

<a id="sym-1514339"></a>

## FRHIFrameOffsetThread::Initialize

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 297 · function

```
void FRHIFrameOffsetThread::Initialize()
```

AST · строки 297–304

```
299 Записывает в bInitialized значение true
300 Записывает в bRun значение true
301 Вызывает Singleton.GetOrInitializeWaitEvent()
302 Вызывает check(Thread == nullptr)
303 Записывает в Thread значение FRunnableThread::Create(&Singleton, TEXT("RHIFrameOffsetThread"), 0, TPri_AboveNormal, FPlatformAffinity::GetRHIFrameOffsetThreadMask())
```

<a id="sym-1514340"></a>

## FRHIFrameOffsetThread::Shutdown

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 306 · function

```
void FRHIFrameOffsetThread::Shutdown()
```

AST · строки 306–327

```
309 Если (!bInitialized)
311   Завершает вызов без значения
313 Записывает в bInitialized значение false
315 Если (WaitEvent)
317   Вызывает FPlatformProcess::ReturnSynchEventToPool(WaitEvent)
318   Записывает в WaitEvent значение nullptr
321 Если (Thread)
323   Вызывает Thread->Kill(true)
324   Операция — delete Thread
325   Записывает в Thread значение nullptr
```

<a id="sym-1514341"></a>

## FRHIFrameOffsetThread::GetOrInitializeWaitEvent

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 330 · function

```
FEvent * FRHIFrameOffsetThread::GetOrInitializeWaitEvent()
```

AST · строки 330–338

```
333 Если (WaitEvent == nullptr)
335   Записывает в WaitEvent значение FPlatformProcess::GetSynchEventFromPool(false)
337 Возвращает WaitEvent
```

<a id="sym-1514342"></a>

## FRHIFrameFlipTrackingRunnable::Run

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 350 · function

```
uint32 FRHIFrameFlipTrackingRunnable::Run()
```

AST · строки 350–413

```
352 Объявляет — uint64 SyncFrame = 0;
353 Объявляет — double SyncTime = FPlatformTime::Seconds();
354 Объявляет — bool bForceFlipSync = true;
356 Если ( ! FPlatformMisc::UseRenderThread() )
358   Возвращает 0
361 Цикл с условием — while (bRun)
364   Объявляет — int32 SyncInterval = RHIGetSyncInterval();
365   Объявляет — double TargetFrameTimeInSeconds = double(SyncInterval) / double(FPlatformMisc::GetMaxRefreshRate());
366   Объявляет — double ExpectedNextFlipTimeInSeconds = SyncTime + (TargetFrameTimeInSeconds * 1.02);
367   Объявляет — double CurrentTimeInSeconds = FPlatformTime::Seconds();
369   Объявляет — double TimeoutInSeconds = (SyncInterval == 0 || bForceFlipSync) ? -1.0 : FMath::Max(ExpectedNextFlipTimeInSeconds - CurrentTimeInSeconds, 0.0);
371   Ветка препроцессора — #if USE_FRAME_OFFSET_THREAD
372     Объявляет — FRHIFlipDetails FlippedFrame = FRHIFrameOffsetThread::WaitForFlip(TimeoutInSeconds);
373     Ветка препроцессора — #else
374       Объявляет — FRHIFlipDetails FlippedFrame = GDynamicRHI->RHIWaitForFlip(TimeoutInSeconds);
377   Записывает в CurrentTimeInSeconds значение FPlatformTime::Seconds()
378   Если (FlippedFrame.PresentIndex > SyncFrame)
381     Записывает в SyncFrame значение FlippedFrame.PresentIndex
382     Записывает в SyncTime значение FlippedFrame.VBlankTimeInSeconds
383     Записывает в bForceFlipSync значение CVarRHISyncAllowEarlyKick.GetValueOnAnyThread() == 0
385   Иначе
385     Если (SyncInterval != 0 && !bForceFlipSync && (CurrentTimeInSeconds > ExpectedNextFlipTimeInSeconds))
389       Записывает в SyncFrame значение FlippedFrame.PresentIndex + 1
390       Записывает в SyncTime значение CurrentTimeInSeconds
393   Объявляет — bool bUpdateRHIFrameTime = false;
395   Объявляет — FScopeLock Lock(&CS);
396   Цикл — for (int32 PairIndex = FramePairs.Num() - 1; PairIndex >= 0; --PairIndex)
398     Объявляет — auto& Pair = FramePairs[PairIndex];
399     Если (Pair.PresentIndex <= SyncFrame)
401       Вызывает FramePairs.RemoveAtSwap(PairIndex)
402       Записывает в bUpdateRHIFrameTime значение true
406   Если (bUpdateRHIFrameTime)
408     Вызывает RHICalculateFrameTime()
412 Возвращает 0
```

<a id="sym-1514343"></a>

## FRHIFrameFlipTrackingRunnable::Stop

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 415 · function

```
void FRHIFrameFlipTrackingRunnable::Stop()
```

AST · строки 415–423

```
417 Записывает в bRun значение false
418 Ветка препроцессора — #if USE_FRAME_OFFSET_THREAD
419   Вызывает FRHIFrameOffsetThread::Signal()
420   Ветка препроцессора — #else
421     Вызывает GDynamicRHI->RHISignalFlipEvent()
```

<a id="sym-1514344"></a>

## FRHIFrameFlipTrackingRunnable::Initialize

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 425 · function

```
void FRHIFrameFlipTrackingRunnable::Initialize()
```

AST · строки 425–436

```
427 Если ( ! FPlatformMisc::UseRenderThread() )
429   Завершает вызов без значения
432 Вызывает check(Thread == nullptr)
433 Записывает в bInitialized значение true
434 Записывает в bRun значение true
435 Записывает в Thread значение FRunnableThread::Create(&Singleton, TEXT("RHIFrameFlipThread"), 0, TPri_AboveNormal)
```

<a id="sym-1514345"></a>

## FRHIFrameFlipTrackingRunnable::Shutdown

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 438 · function

```
void FRHIFrameFlipTrackingRunnable::Shutdown()
```

AST · строки 438–464

```
440 Если ( ! FPlatformMisc::UseRenderThread() )
442   Завершает вызов без значения
445 Если (!bInitialized)
447   Завершает вызов без значения
449 Записывает в bInitialized значение false
450 Если (Thread)
452   Вызывает Thread->Kill(true)
453   Операция — delete Thread
454   Записывает в Thread значение nullptr
457 Объявляет — FScopeLock Lock(&Singleton.CS);
459 Вызывает Singleton.FramePairs.Empty()
461 Ветка препроцессора — #if USE_FRAME_OFFSET_THREAD
462   Вызывает FRHIFrameOffsetThread::Shutdown()
```

<a id="sym-1514346"></a>

## FRHIFrameFlipTrackingRunnable::TriggerTaskEventOnFlip

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 466 · function

```
void FRHIFrameFlipTrackingRunnable::TriggerTaskEventOnFlip(uint64 PresentIndex,UE::Tasks::FTaskEvent Event)
```

AST · строки 466–492

```
468 Если ( ! FPlatformMisc::UseRenderThread() )
470   Завершает вызов без значения
473 Объявляет — FScopeLock Lock(&Singleton.CS);
475 Если (Thread)
477   Вызывает Singleton.FramePairs.Emplace(PresentIndex, MoveTemp(Event))
479   Ветка препроцессора — #if USE_FRAME_OFFSET_THREAD
480     Вызывает FRHIFrameOffsetThread::Signal()
481     Ветка препроцессора — #else
482       Вызывает GDynamicRHI->RHISignalFlipEvent()
485 Иначе
489   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(SyncTrigger_Swapchain)
490   Вызывает Event.Trigger()
```

<a id="sym-1514347"></a>

## RHIGetSyncInterval

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 499 · function

```
uint32 RHIGetSyncInterval()
```

AST · строки 499–502

```
501 Возвращает FMath::Max(CVarRHISyncInterval.GetValueOnAnyThread(), 0)
```

<a id="sym-1514348"></a>

## RHIGetSyncSlackMS

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 504 · function

```
float RHIGetSyncSlackMS()
```

AST · строки 504–512

```
506 Ветка препроцессора — #if USE_FRAME_OFFSET_THREAD
507   Объявляет — const float SyncSlackMS = CVarRHISyncSlackMS.GetValueOnAnyThread();
508   Ветка препроцессора — #else // #if USE_FRAME_OFFSET_THREAD
509     Объявляет — const float SyncSlackMS = RHIGetSyncInterval() / float(FPlatformMisc::GetMaxRefreshRate()) * 1000.f;
511 Возвращает SyncSlackMS
```

<a id="sym-1514349"></a>

## RHIGetSyncAllowVariable

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 514 · function

```
bool RHIGetSyncAllowVariable()
```

AST · строки 514–517

```
516 Возвращает CVarRHISyncAllowVariable.GetValueOnAnyThread() != 0
```

<a id="sym-1514350"></a>

## RHIGetPresentThresholds

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 519 · function

```
void RHIGetPresentThresholds(float & OutTopPercent,float & OutBottomPercent)
```

AST · строки 519–523

```
521 Записывает в OutTopPercent значение FMath::Clamp(CVarRHIPresentThresholdTop.GetValueOnAnyThread(), 0.0f, 1.0f)
522 Записывает в OutBottomPercent значение FMath::Clamp(CVarRHIPresentThresholdBottom.GetValueOnAnyThread(), 0.0f, 1.0f)
```

<a id="sym-1514351"></a>

## RHITriggerTaskEventOnFlip

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 525 · function

```
void RHITriggerTaskEventOnFlip(uint64 PresentIndex,const UE::Tasks::FTaskEvent & Event)
```

Передаёт управление FRHIFrameFlipTrackingRunnable::TriggerTaskEventOnFlip с аргументами PresentIndex, Event. Сам вызов записан как отдельная инструкция.

AST · строки 525–528

```
527 Вызывает FRHIFrameFlipTrackingRunnable::TriggerTaskEventOnFlip(PresentIndex, Event)
```

<a id="sym-1514352"></a>

## RHIInitializeFlipTracking

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 531 · function

```
void RHIInitializeFlipTracking()
```

AST · строки 531–537

```
533 Ветка препроцессора — #if USE_FRAME_OFFSET_THREAD
534   Вызывает FRHIFrameOffsetThread::Initialize()
536 Вызывает FRHIFrameFlipTrackingRunnable::Initialize()
```

<a id="sym-1514353"></a>

## RHICalculateFrameTime

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 539 · function

```
void RHICalculateFrameTime()
```

AST · строки 539–544

```
541 Объявляет — double CurrentTimeInSeconds = FPlatformTime::Seconds();
542 Записывает в GRHIFrameTimeMS значение (float)((CurrentTimeInSeconds - GLastRHITimeInSeconds) * 1000.0)
543 Записывает в GLastRHITimeInSeconds значение CurrentTimeInSeconds
```

<a id="sym-1514354"></a>

## RHIGetFrameTime

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 546 · function

```
float RHIGetFrameTime()
```

AST · строки 546–549

```
548 Возвращает GRHIFrameTimeMS
```

<a id="sym-1514355"></a>

## RHIShutdownFlipTracking

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 551 · function

```
void RHIShutdownFlipTracking()
```

AST · строки 551–557

```
553 Вызывает FRHIFrameFlipTrackingRunnable::Shutdown()
554 Ветка препроцессора — #if USE_FRAME_OFFSET_THREAD
555   Вызывает FRHIFrameOffsetThread::Shutdown()
```

<a id="sym-1514356"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 559 · function

```
ERHIAccess RHIGetDefaultResourceState(ETextureCreateFlags InUsage,bool bInHasInitialData)
```

AST · строки 559–595

```
562 Объявляет — ERHIAccess ResourceState = ERHIAccess::SRVMask;
564 Если (!bInHasInitialData)
566   Если (EnumHasAnyFlags(InUsage, TexCreate_RenderTargetable))
568     Записывает в ResourceState значение ERHIAccess::RTV
570   Иначе
570     Если (EnumHasAnyFlags(InUsage, TexCreate_DepthStencilTargetable))
572       Записывает в ResourceState значение ERHIAccess::DSVWrite | ERHIAccess::DSVRead
574     Иначе
574       Если (EnumHasAnyFlags(InUsage, TexCreate_UAV))
576         Записывает в ResourceState значение ERHIAccess::UAVMask
578       Иначе
578         Если (EnumHasAnyFlags(InUsage, TexCreate_Presentable))
580           Записывает в ResourceState значение ERHIAccess::Present
582         Иначе
582           Если (EnumHasAnyFlags(InUsage, TexCreate_ShaderResource))
584             Записывает в ResourceState значение ERHIAccess::SRVMask
586           Иначе
586             Если (EnumHasAnyFlags(InUsage, TexCreate_Foveation))
588               Записывает в ResourceState значение ERHIAccess::ShadingRateSource
592 Вызывает check(ResourceState != ERHIAccess::Unknown)
594 Возвращает ResourceState
```

<a id="sym-1514357"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 597 · function

```
ERHIAccess RHIGetDefaultResourceState(EBufferUsageFlags InUsage,bool bInHasInitialData)
```

AST · строки 597–647

```
600 Объявляет — ERHIAccess DefaultReadingState = ERHIAccess::Unknown;
601 Если (EnumHasAnyFlags(InUsage, BUF_IndexBuffer))
603   Записывает в DefaultReadingState значение ERHIAccess::VertexOrIndexBuffer
605 Если (EnumHasAnyFlags(InUsage, BUF_VertexBuffer))
608   Записывает в DefaultReadingState значение DefaultReadingState | ERHIAccess::VertexOrIndexBuffer | ERHIAccess::SRVMask
610 Если (EnumHasAnyFlags(InUsage, BUF_StructuredBuffer))
612   Записывает в DefaultReadingState значение DefaultReadingState | ERHIAccess::SRVMask
614 Если (EnumHasAnyFlags(InUsage, BUF_AccelerationStructure))
616   Записывает в DefaultReadingState значение DefaultReadingState | ERHIAccess::BVHRead
621 Объявляет — ERHIAccess ResourceState = (!EnumHasAnyFlags(DefaultReadingState, ERHIAccess::VertexOrIndexBuffer)) ? ERHIAccess::Unknown : DefaultReadingState;
624 Если (bInHasInitialData)
626   Записывает в ResourceState значение DefaultReadingState
628 Иначе
630   Если (EnumHasAnyFlags(InUsage, BUF_UnorderedAccess))
632     Записывает в ResourceState значение ERHIAccess::UAVMask
634   Иначе
634     Если (EnumHasAnyFlags(InUsage, BUF_AccelerationStructure))
636       Записывает в ResourceState значение ERHIAccess::BVHWrite
638     Иначе
638       Если (EnumHasAnyFlags(InUsage, BUF_ShaderResource))
640         Записывает в ResourceState значение DefaultReadingState | ERHIAccess::SRVMask
644 Вызывает check(ResourceState != ERHIAccess::Unknown)
646 Возвращает ResourceState
```

<a id="sym-1514358"></a>

## DecodeRenderTargetMode

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 649 · function

```
void DecodeRenderTargetMode(ESimpleRenderTargetMode Mode,ERenderTargetLoadAction & ColorLoadAction,ERenderTargetStoreAction & ColorStoreAction,ERenderTargetLoadAction & DepthLoadAction,ERenderTargetStoreAction & DepthStoreAction,ERenderTargetLoadAction & StencilLoadAction,ERenderTargetStoreAction & StencilStoreAction,FExclusiveDepthStencil DepthStencilUsage)
```

AST · строки 649–722

```
652 Записывает в ColorStoreAction значение ERenderTargetStoreAction::EStore
653 Записывает в DepthStoreAction значение ERenderTargetStoreAction::EStore
654 Записывает в StencilStoreAction значение ERenderTargetStoreAction::EStore
656 Выбор ветви — switch (Mode)
658   Ветка ESimpleRenderTargetMode::EExistingColorAndDepth
659     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ELoad
660     Записывает в DepthLoadAction значение ERenderTargetLoadAction::ELoad
661     Выходит из ближайшего цикла или switch — break;
662   Ветка ESimpleRenderTargetMode::EUninitializedColorAndDepth
663     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ENoAction
664     Записывает в DepthLoadAction значение ERenderTargetLoadAction::ENoAction
665     Выходит из ближайшего цикла или switch — break;
666   Ветка ESimpleRenderTargetMode::EUninitializedColorExistingDepth
667     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ENoAction
668     Записывает в DepthLoadAction значение ERenderTargetLoadAction::ELoad
669     Выходит из ближайшего цикла или switch — break;
670   Ветка ESimpleRenderTargetMode::EUninitializedColorClearDepth
671     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ENoAction
672     Записывает в DepthLoadAction значение ERenderTargetLoadAction::EClear
673     Выходит из ближайшего цикла или switch — break;
674   Ветка ESimpleRenderTargetMode::EClearColorExistingDepth
675     Записывает в ColorLoadAction значение ERenderTargetLoadAction::EClear
676     Записывает в DepthLoadAction значение ERenderTargetLoadAction::ELoad
677     Выходит из ближайшего цикла или switch — break;
678   Ветка ESimpleRenderTargetMode::EClearColorAndDepth
679     Записывает в ColorLoadAction значение ERenderTargetLoadAction::EClear
680     Записывает в DepthLoadAction значение ERenderTargetLoadAction::EClear
681     Выходит из ближайшего цикла или switch — break;
682   Ветка ESimpleRenderTargetMode::EExistingContents_NoDepthStore
683     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ELoad
684     Записывает в DepthLoadAction значение ERenderTargetLoadAction::ELoad
685     Записывает в DepthStoreAction значение ERenderTargetStoreAction::ENoAction
686     Выходит из ближайшего цикла или switch — break;
687   Ветка ESimpleRenderTargetMode::EExistingColorAndClearDepth
688     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ELoad
689     Записывает в DepthLoadAction значение ERenderTargetLoadAction::EClear
690     Выходит из ближайшего цикла или switch — break;
691   Ветка ESimpleRenderTargetMode::EExistingColorAndDepthAndClearStencil
692     Записывает в ColorLoadAction значение ERenderTargetLoadAction::ELoad
693     Записывает в DepthLoadAction значение ERenderTargetLoadAction::ELoad
694     Выходит из ближайшего цикла или switch — break;
695   Ветка default
696     Вызывает UE_LOGF(LogRHI, Fatal, "Using a ESimpleRenderTargetMode that wasn't decoded in DecodeRenderTargetMode [value = %d]", (int32)Mode)
699 Записывает в StencilLoadAction значение DepthLoadAction
701 Если (!DepthStencilUsage.IsUsingDepth())
703   Записывает в DepthLoadAction значение ERenderTargetLoadAction::ENoAction
707 Если (!DepthStencilUsage.IsDepthWrite())
709   Записывает в DepthStoreAction значение ERenderTargetStoreAction::ENoAction
712 Если (!DepthStencilUsage.IsUsingStencil())
714   Записывает в StencilLoadAction значение ERenderTargetLoadAction::ENoAction
718 Если (!DepthStencilUsage.IsStencilWrite())
720   Записывает в StencilStoreAction значение ERenderTargetStoreAction::ENoAction
```

<a id="sym-1514359"></a>

## RHIGetPreferredAdapterVendor

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 724 · function

```
EGpuVendorId RHIGetPreferredAdapterVendor()
```

AST · строки 724–747

```
726 Если (FParse::Param(FCommandLine::Get(), TEXT("preferAMD")))
728   Возвращает EGpuVendorId::Amd
731 Если (FParse::Param(FCommandLine::Get(), TEXT("preferIntel")))
733   Возвращает EGpuVendorId::Intel
736 Если (FParse::Param(FCommandLine::Get(), TEXT("preferNvidia")))
738   Возвращает EGpuVendorId::Nvidia
741 Если (FParse::Param(FCommandLine::Get(), TEXT("preferMS")) || FParse::Param(FCommandLine::Get(), TEXT("preferMicrosoft")))
743   Возвращает EGpuVendorId::Microsoft
746 Возвращает EGpuVendorId::Unknown
```

<a id="sym-1514360"></a>

## FRHIFrameInfo::SetInputSampleMarker

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 749 · function

```
void FRHIFrameInfo::SetInputSampleMarker(uint64 FrameIndex)
```

AST · строки 749–760

```
751 Объявляет — uint64 Cycles64 = FPlatformTime::Cycles64();
754 Объявляет — UE::TUniqueLock ScopeLock(FramesMutex);
756 Объявляет — FRHIFrameInfoMarker& FrameMarker = Frames.FindOrAdd(FrameIndex);
757 Записывает в FrameMarker.InputCycle значение Cycles64
758 Вызывает Trim()
```

<a id="sym-1514361"></a>

## FRHIFrameInfo::SetPresentCounter

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 762 · function

```
void FRHIFrameInfo::SetPresentCounter(uint64 FrameIndex,uint64 PresentCounter)
```

AST · строки 762–772

```
765 Объявляет — UE::TUniqueLock ScopeLock(FramesMutex);
767 Объявляет — FRHIFrameInfoMarker& FrameMarker = Frames.FindOrAdd(FrameIndex);
768 Записывает в FrameMarker.PresentCounter значение PresentCounter
769 Вызывает Trim()
```

<a id="sym-1514362"></a>

## FRHIFrameInfo::SetVsyncDetails

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 775 · function

```
void FRHIFrameInfo::SetVsyncDetails(const FRHIFlipDetails & NewFlipFrame)
```

AST с фрагментами · строки 775–842

```
777 Объявляет — uint64 LatestFrameCounter = 0;
780 Объявляет — UE::TUniqueLock ScopeLock(FramesMutex);
782 Перебор — for (TPair<uint64, FRHIFrameInfoMarker>& Elem : Frames)
784   Если (Elem.Value.PresentCounter == NewFlipFrame.PresentIndex)
787     Объявляет — uint64 VBlankTimeInCycle = (NewFlipFrame.VBlankTimeInCycles != 0) ? NewFlipFrame.VBlankTimeInCycles : ((uint64)(NewFlipFrame.VBlankTimeInSeconds / FPlatformTime::GetSecondsPerCycle64()));
788     Объявляет — float Hz = NewFlipFrame.Hz;
790     Записывает в Elem.Value.VSyncCycle значение VBlankTimeInCycle
792     Записывает в LatestFrameCounter значение Elem.Key
794     Объявляет — uint64 CurrentInputLatency = 0;
796     Если (VBlankTimeInCycle > Elem.Value.InputCycle)
798       Записывает в CurrentInputLatency значение VBlankTimeInCycle - Elem.Value.InputCycle
801     Если (CurrentInputLatency)
803       Записывает в GInputLatencyTime значение CurrentInputLatency
806     Записывает в Elem.Value.InputLatencyMS значение FPlatformTime::ToMilliseconds64(CurrentInputLatency)
808     Ветка препроцессора — #if UE_INPUT_LATENCY_TRACKING
809       Если (GVsyncInformationInsights == 1)
811         Вызывает TRACE_BOOKMARK_CYCLES(Elem.Value.InputCycle, TEXT("Input Frame: %" UINT64_FMT), LatestFrameCounter)
813         Если (Hz)
815           Вызывает TRACE_BOOKMARK_CYCLES(VBlankTimeInCycle, TEXT("Vsync (%.2f Hz) Frame: %" UINT64_FMT), Hz, LatestFrameCounter)
817         Иначе
819           Вызывает TRACE_BOOKMARK_CYCLES(VBlankTimeInCycle, TEXT("Vsync Frame: %" UINT64_FMT), LatestFrameCounter)
822       Иначе
822         Если (GVsyncInformationInsights == 2)
824           Вызывает TRACE_BOOKMARK_CYCLES(Elem.Value.InputCycle, TEXT("Input P:%" UINT64_FMT " F:%" UINT64_FMT), Elem.Value.PresentCounter, LatestFrameCounter)
826           Если (Hz)
828             Вызывает TRACE_BOOKMARK_CYCLES(VBlankTimeInCycle, TEXT("Vsync (%.2f Hz) P:%" UINT64_FMT " F:%" UINT64_FMT " Lat:%.2f"), Hz, Elem.Value.PresentCounter, LatestFrameCounter, Elem.Value.InputLatencyMS)
830           Иначе
832             Вызывает TRACE_BOOKMARK_CYCLES(VBlankTimeInCycle, TEXT("Vsync P:%" UINT64_FMT " F:%" UINT64_FMT " Lat:%.2f"), Elem.Value.PresentCounter, LatestFrameCounter, Elem.Value.InputLatencyMS)
836     Выходит из ближайшего цикла или switch — break;
841 Вызывает ComputeHistory(LatestFrameCounter)
```

<a id="sym-1514363"></a>

## FRHIFrameInfo::ComputeHistory

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 844 · function

```
void FRHIFrameInfo::ComputeHistory(uint64 FrameNumber)
```

AST · строки 844–873

```
846 Объявляет — UE::TUniqueLock ScopeLock(FramesMutex);
848 Объявляет — const uint64 FrameThreshold = FrameNumber < FrameInfoHistoryCount ? FrameInfoHistoryCount : FrameNumber - FrameInfoHistoryCount;
850 Объявляет — uint32 ElementCount = 0;
851 Объявляет — double AccumulatedInputLatency = 0.0;
853 Цикл — for (auto It = Frames.CreateIterator(); It; ++It)
855   Если (It->Value.InputLatencyMS != 0.0)
857     Обновляет AccumulatedInputLatency операцией += с It->Value.InputLatencyMS
858     Операция — ElementCount++
861   Если (It->Key <= FrameThreshold)
863     Вызывает It.RemoveCurrent()
867 Если (ElementCount)
869   Записывает в AverageInputLatencyMs значение AccumulatedInputLatency / ((double)ElementCount)
872 Вызывает Trim()
```

<a id="sym-1514364"></a>

## FRHIFrameInfo::Trim

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 875 · function

```
void FRHIFrameInfo::Trim()
```

AST · строки 875–882

```
878 Если (Frames.Num() > (FrameInfoHistoryCount * 2))
880   Вызывает Frames.CreateIterator().RemoveCurrent()
```

<a id="sym-1514365"></a>

## RHIFrameInfoSetVsyncDetails

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 885 · function

```
void RHIFrameInfoSetVsyncDetails(const FRHIFlipDetails & NewFlipFrame)
```

Передаёт управление GRHIFrameInfo.SetVsyncDetails с аргументами NewFlipFrame. Сам вызов записан как отдельная инструкция.

AST · строки 885–888

```
887 Вызывает GRHIFrameInfo.SetVsyncDetails(NewFlipFrame)
```

<a id="sym-1514366"></a>

## RHIFrameInfoSetInputSampleMarker

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 890 · function

```
void RHIFrameInfoSetInputSampleMarker(uint64 FrameNumber)
```

Передаёт управление GRHIFrameInfo.SetInputSampleMarker с аргументами FrameNumber. Сам вызов записан как отдельная инструкция.

AST · строки 890–893

```
892 Вызывает GRHIFrameInfo.SetInputSampleMarker(FrameNumber)
```

<a id="sym-1514367"></a>

## RHIFrameInfoSetPresentCounter

Source/Runtime/RHI/Private/RHIUtilities.cpp, строка 895 · function

```
void RHIFrameInfoSetPresentCounter(uint64 FrameNumber,uint64 PresentCounter)
```

Передаёт управление GRHIFrameInfo.SetPresentCounter с аргументами FrameNumber, PresentCounter. Сам вызов записан как отдельная инструкция.

AST · строки 895–898

```
897 Вызывает GRHIFrameInfo.SetPresentCounter(FrameNumber, PresentCounter)
```

<a id="sym-1514368"></a>

## RHIValidation::GetAutoLogResourceNames

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 58 · function

```
TArray<FString> const & RHIValidation::GetAutoLogResourceNames()
```

Границы Ctags · строки 58–86

```
60 Объявляет — struct FInit { TArray<FString> Strings; FInit() { FString ResourceNames; if (FParse::Value(FCommandLine::Get(), TEXT("-RHIValidationLog="), ResourceNames, false)) { FString Left, Right; while (ResourceNames.Split(TEXT(","), &Left, &Right)) { Left.TrimStartAndEndInline(); Strings.Add(Left); ResourceNames = Right; } ResourceNames.TrimStartAndEndInline(); Strings.Add(ResourceNames); } GRHIValidationPrintHumanReadableCallStack = FParse::Param(FCommandLine::Get(), TEXT("RHIValidationLogStack")); } } static Init;
85 Возвращает Init.Strings
```

<a id="sym-1514369"></a>

## RHIValidation::GetAutoLogResourceNames::FInit::FInit

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 64 · function

```
RHIValidation::GetAutoLogResourceNames::FInit::FInit()
```

AST · строки 64–82

```
66 Объявляет — FString ResourceNames;
67 Если (FParse::Value(FCommandLine::Get(), TEXT("-RHIValidationLog="), ResourceNames, false))
69   Объявляет — FString Left, Right;
70   Цикл с условием — while (ResourceNames.Split(TEXT(","), &Left, &Right))
72     Вызывает Left.TrimStartAndEndInline()
73     Вызывает Strings.Add(Left)
74     Записывает в ResourceNames значение Right
77   Вызывает ResourceNames.TrimStartAndEndInline()
78   Вызывает Strings.Add(ResourceNames)
81 Записывает в GRHIValidationPrintHumanReadableCallStack значение FParse::Param(FCommandLine::Get(), TEXT("RHIValidationLogStack"))
```

<a id="sym-1514370"></a>

## RHIValidation::FBufferResource::FBufferResource

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 88 · function

```
RHIValidation::FBufferResource::FBufferResource(const FRHIBufferCreateDesc & CreateDesc)
```

Передаёт управление InitBarrierTracking с аргументами CreateDesc. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает InitBarrierTracking(CreateDesc)
```

<a id="sym-1514371"></a>

## RHIValidation::FBufferResource::InitBarrierTracking

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 93 · function

```
void RHIValidation::FBufferResource::InitBarrierTracking(const FRHIBufferCreateDesc & CreateDesc)
```

Передаёт управление FResource::InitBarrierTracking с аргументами 1, 1, 1, CreateDesc.InitialState, CreateDesc.DebugName. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает FResource::InitBarrierTracking(1, 1, 1, CreateDesc.InitialState, CreateDesc.DebugName)
```

<a id="sym-1514372"></a>

## RHIValidation::FTextureResource::FTextureResource

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 98 · function

```
RHIValidation::FTextureResource::FTextureResource(FRHITextureCreateDesc const & CreateDesc)
```

AST · строки 98–102

```
99 Инициализирует — : FTextureResource()
101 Вызывает InitBarrierTracking(CreateDesc)
```

<a id="sym-1514373"></a>

## RHIValidation::FTextureResource::InitBarrierTracking

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 104 · function

```
void RHIValidation::FTextureResource::InitBarrierTracking(FRHITextureCreateDesc const & CreateDesc)
```

AST · строки 104–113

```
106 Вызывает InitBarrierTracking( CreateDesc.NumMips, CreateDesc.ArraySize * (CreateDesc.IsTextureCube() ? 6 : 1), CreateDesc.Format, CreateDesc.Flags, CreateDesc.InitialState, CreateDesc.DebugName)
```

<a id="sym-1514374"></a>

## RHIValidation::FTextureResource::GetNumPlanesFromFormat

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 115 · function

```
int32 RHIValidation::FTextureResource::GetNumPlanesFromFormat(EPixelFormat Format)
```

AST · строки 115–130

```
117 Объявляет — int32 NumPlanes = 1;
120 Если (IsStencilFormat(Format))
122   Записывает в NumPlanes значение 2
124 Иначе
126   Записывает в NumPlanes значение 1
129 Возвращает NumPlanes
```

<a id="sym-1514375"></a>

## RHIValidation::FTextureResource::InitBarrierTracking

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 132 · function

```
void RHIValidation::FTextureResource::InitBarrierTracking(int32 InNumMips,int32 InNumArraySlices,EPixelFormat PixelFormat,ETextureCreateFlags,ERHIAccess InResourceState,const TCHAR * InDebugName)
```

AST · строки 132–139

```
134 Объявляет — FResource* Resource = GetTrackerResource();
135 Если (!Resource)
136   Завершает вызов без значения
138 Вызывает Resource->InitBarrierTracking(InNumMips, InNumArraySlices, GetNumPlanesFromFormat(PixelFormat), InResourceState, InDebugName)
```

<a id="sym-1514376"></a>

## RHIValidation::FTextureResource::CheckValidationLayout

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 141 · function

```
void RHIValidation::FTextureResource::CheckValidationLayout(int32 InNumMips,int32 InNumArraySlices,EPixelFormat PixelFormat)
```

AST · строки 141–149

```
143 Объявляет — FResource* Resource = GetTrackerResource();
144 Вызывает check(Resource)
146 Вызывает check(Resource->NumMips == InNumMips)
147 Вызывает check(Resource->NumArraySlices == InNumArraySlices)
148 Вызывает check(Resource->NumPlanes == GetNumPlanesFromFormat(PixelFormat))
```

<a id="sym-1514377"></a>

## RHIValidation::FTextureResource::GetViewIdentity

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 151 · function

```
FResourceIdentity RHIValidation::FTextureResource::GetViewIdentity(uint32 InMipIndex,uint32 InNumMips,uint32 InArraySlice,uint32 InNumArraySlices,uint32 InPlaneIndex,uint32 InNumPlanes)
```

AST · строки 151–181

```
153 Объявляет — FResource* Resource = GetTrackerResource();
155 Вызывает checkSlow((InMipIndex + InNumMips) <= Resource->NumMips)
156 Вызывает checkSlow((InArraySlice + InNumArraySlices) <= Resource->NumArraySlices)
157 Вызывает checkSlow((InPlaneIndex + InNumPlanes) <= Resource->NumPlanes)
159 Если (InNumMips == 0)
161   Записывает в InNumMips значение Resource->NumMips
163 Если (InNumArraySlices == 0)
165   Записывает в InNumArraySlices значение Resource->NumArraySlices
167 Если (InNumPlanes == 0)
169   Записывает в InNumPlanes значение Resource->NumPlanes
172 Объявляет — FResourceIdentity Identity;
173 Записывает в Identity.Resource значение Resource
174 Записывает в Identity.SubresourceRange.MipIndex значение InMipIndex
175 Записывает в Identity.SubresourceRange.NumMips значение InNumMips
176 Записывает в Identity.SubresourceRange.ArraySlice значение InArraySlice
177 Записывает в Identity.SubresourceRange.NumArraySlices значение InNumArraySlices
178 Записывает в Identity.SubresourceRange.PlaneIndex значение InPlaneIndex
179 Записывает в Identity.SubresourceRange.NumPlanes значение InNumPlanes
180 Возвращает Identity
```

<a id="sym-1514378"></a>

## RHIValidation::FTextureResource::GetTransitionIdentity

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 183 · function

```
FResourceIdentity RHIValidation::FTextureResource::GetTransitionIdentity(const FRHITransitionInfo & Info)
```

AST · строки 183–227

```
185 Объявляет — FResource* Resource = GetTrackerResource();
187 Объявляет — FResourceIdentity Identity;
188 Записывает в Identity.Resource значение Resource
190 Если (Info.IsAllMips())
192   Записывает в Identity.SubresourceRange.MipIndex значение 0
193   Записывает в Identity.SubresourceRange.NumMips значение Resource->NumMips
195 Иначе
197   Вызывает check(Info.MipIndex < uint32(Resource->NumMips))
198   Записывает в Identity.SubresourceRange.MipIndex значение Info.MipIndex
199   Записывает в Identity.SubresourceRange.NumMips значение 1
202 Если (Info.IsAllArraySlices())
204   Записывает в Identity.SubresourceRange.ArraySlice значение 0
205   Записывает в Identity.SubresourceRange.NumArraySlices значение Resource->NumArraySlices
207 Иначе
209   Вызывает check(Info.ArraySlice < uint32(Resource->NumArraySlices))
210   Записывает в Identity.SubresourceRange.ArraySlice значение Info.ArraySlice
211   Записывает в Identity.SubresourceRange.NumArraySlices значение 1
214 Если (Info.IsAllPlaneSlices())
216   Записывает в Identity.SubresourceRange.PlaneIndex значение 0
217   Записывает в Identity.SubresourceRange.NumPlanes значение Resource->NumPlanes
219 Иначе
221   Вызывает check(Info.PlaneSlice < uint32(Resource->NumPlanes))
222   Записывает в Identity.SubresourceRange.PlaneIndex значение Info.PlaneSlice
223   Записывает в Identity.SubresourceRange.NumPlanes значение 1
226 Возвращает Identity
```

<a id="sym-1514379"></a>

## RHIValidation::FViewIdentity::FViewIdentity

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 229 · function

```
RHIValidation::FViewIdentity::FViewIdentity(FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 229–311

```
231 Если (InViewDesc.IsBuffer())
233   Объявляет — FRHIBuffer* Buffer = static_cast<FRHIBuffer*>(InResource);
234   Записывает в Resource значение Buffer
236   Если (InViewDesc.IsUAV())
238     Объявляет — auto const Info = InViewDesc.Buffer.UAV.GetViewInfo(Buffer);
239     Если (ensureMsgf(!Info.bNullView, TEXT("Attempt to use a null buffer UAV.")))
241       Записывает в SubresourceRange значение Resource->GetWholeResourceRange()
242       Записывает в Stride значение Info.StrideInBytes
245   Иначе
247     Объявляет — auto const Info = InViewDesc.Buffer.SRV.GetViewInfo(Buffer);
248     Если (ensureMsgf(!Info.bNullView, TEXT("Attempt to use a null buffer SRV.")))
250       Записывает в SubresourceRange значение Resource->GetWholeResourceRange()
251       Записывает в Stride значение Info.StrideInBytes
255 Иначе
257   Объявляет — FRHITexture* Texture = static_cast<FRHITexture*>(InResource);
258   Записывает в Resource значение Texture->GetTrackerResource()
260   Объявляет — auto GetPlaneIndex = [](ERHITexturePlane Plane) { switch (Plane) { default: checkNoEntry(); [[fallthrough]]; case ERHITexturePlane::Primary: case ERHITexturePlane::PrimaryCompressed: case ERHITexturePlane::Depth: return EResourcePlane::Common; case ERHITexturePlane::Stencil: return EResourcePlane::Stencil; case ERHITexturePlane::HTile: return EResourcePlane::Htile; case ERHITexturePlane::FMask: return EResourcePlane::Cmask; case ERHITexturePlane::CMask: return EResourcePlane::Fmask; } };
284   Если (InViewDesc.IsUAV())
286     Объявляет — auto const Info = InViewDesc.Texture.UAV.GetViewInfo(Texture);
288     Записывает в SubresourceRange.MipIndex значение Info.MipLevel
289     Записывает в SubresourceRange.NumMips значение 1
290     Записывает в SubresourceRange.ArraySlice значение Info.ArrayRange.First
291     Записывает в SubresourceRange.NumArraySlices значение Info.ArrayRange.Num
292     Записывает в SubresourceRange.PlaneIndex значение uint32(GetPlaneIndex(Info.Plane))
293     Записывает в SubresourceRange.NumPlanes значение 1
295     Записывает в Stride значение GPixelFormats[Info.Format].BlockBytes
297   Иначе
299     Объявляет — auto const Info = InViewDesc.Texture.SRV.GetViewInfo(Texture);
301     Записывает в SubresourceRange.MipIndex значение Info.MipRange.First
302     Записывает в SubresourceRange.NumMips значение Info.MipRange.Num
303     Записывает в SubresourceRange.ArraySlice значение Info.ArrayRange.First
304     Записывает в SubresourceRange.NumArraySlices значение Info.ArrayRange.Num
305     Записывает в SubresourceRange.PlaneIndex значение uint32(GetPlaneIndex(Info.Plane))
306     Записывает в SubresourceRange.NumPlanes значение 1
308     Записывает в Stride значение GPixelFormats[Info.Format].BlockBytes
```

<a id="sym-1514380"></a>

## RHIValidation::FViewIdentity::FViewIdentity::__anon90b724b30102

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 261 · function

```
RHIValidation::FViewIdentity::FViewIdentity::__anon90b724b30102(ERHITexturePlane Plane)
```

Лямбда AST · строки 261–282

```
260 Захват лямбды — []
262 Выбор ветви — switch (Plane)
264   Ветка default
264     Вызывает checkNoEntry()
264     Операция — [[fallthrough]];
265   Ветка ERHITexturePlane::Primary
266   Ветка ERHITexturePlane::PrimaryCompressed
267   Ветка ERHITexturePlane::Depth
268     Возвращает EResourcePlane::Common
270   Ветка ERHITexturePlane::Stencil
271     Возвращает EResourcePlane::Stencil
273   Ветка ERHITexturePlane::HTile
274     Возвращает EResourcePlane::Htile
276   Ветка ERHITexturePlane::FMask
277     Возвращает EResourcePlane::Cmask
279   Ветка ERHITexturePlane::CMask
280     Возвращает EResourcePlane::Fmask
```

<a id="sym-1514381"></a>

## RHIValidation::FTracker::FUAVTracker::DrawOrDispatch

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 313 · function

```
void RHIValidation::FTracker::FUAVTracker::DrawOrDispatch(FTracker * BarrierTracker,const FState & RequiredState)
```

Границы Ctags · строки 313–348

```
318 Объявляет — TArray<FResourceIdentity, TInlineAllocator<FRHIGlobals::MinGuaranteedSimultaneousUAVs>> UniqueIdentities;
320 Цикл — for (int32 UAVIndex = 0; UAVIndex < UAVs.Num(); ++UAVIndex)
322   Если (UAVs[UAVIndex])
324     Объявляет — const FResourceIdentity& Identity = UAVs[UAVIndex]->GetViewIdentity();
327     Объявляет — bool bFound = false;
328     Цикл — for (int32 Index = 0; !bFound && Index < UniqueIdentities.Num(); ++Index)
330       Записывает в bFound значение UniqueIdentities[Index] == Identity
333     Если (!bFound)
335       Вызывает RHI_VALIDATION_CONTEXT_CHECK(UniqueIdentities.Num() < GRHIGlobals.MaxSimultaneousUAVs, BarrierTracker, *FString::Printf(TEXT("Using too many unique UAV's, Max UAV count is %d, current index %d"), GRHIGlobals.MaxSimultaneousUAVs, UniqueIdentities.Num() - 1))
341       Вызывает UniqueIdentities.Add(Identity)
344       Вызывает BarrierTracker->AddOp(FOperation::Assert(Identity, RequiredState))
```

<a id="sym-1514382"></a>

## RHIValidation::FRayTracingPipelineState::FRayTracingPipelineState

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 350 · function

```
RHIValidation::FRayTracingPipelineState::FRayTracingPipelineState(const FRayTracingPipelineStateInitializer & Initializer)
```

AST · строки 350–355

```
352 Записывает в HitGroupShaders значение Initializer.GetHitGroupTable()
353 Записывает в MissShaders значение Initializer.GetMissTable()
354 Записывает в CallableShaders значение Initializer.GetCallableTable()
```

<a id="sym-1514383"></a>

## RHIValidation::FRayTracingPipelineState::GetShader

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 357 · function

```
FRHIRayTracingShader * RHIValidation::FRayTracingPipelineState::GetShader(ERayTracingBindingType BindingType,uint32 Index) const
```

AST · строки 357–370

```
359 Выбор ветви — switch (BindingType)
361   Ветка ERayTracingBindingType::HitGroup
362     Возвращает HitGroupShaders[Index]
363   Ветка ERayTracingBindingType::CallableShader
364     Возвращает CallableShaders[Index]
365   Ветка ERayTracingBindingType::MissShader
366     Возвращает MissShaders[Index]
369 Возвращает nullptr
```

<a id="sym-1514384"></a>

## RHIValidation::FShaderBindingTable::FShaderBindingTable

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 372 · function

```
RHIValidation::FShaderBindingTable::FShaderBindingTable(const FRayTracingShaderBindingTableInitializer & InInitializer)
```

AST · строки 372–377

```
374 Записывает в LifeTime значение InInitializer.Lifetime
375 Записывает в ShaderBindingMode значение InInitializer.ShaderBindingMode
376 Записывает в HitGroupIndexingMode значение InInitializer.HitGroupIndexingMode
```

<a id="sym-1514385"></a>

## RHIValidation::CollectShaderBindingTableResources

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 379 · function

```
void RHIValidation::CollectShaderBindingTableResources(FRayTracingPipelineState * RayTracingPipelineState,FShaderBindingTable * ShaderTable,const FRayTracingLocalShaderBindings & LocalShaderBinding,ERayTracingBindingType BindingType,uint32 WorkerIndex)
```

AST · строки 379–466

```
381 Объявляет — FRHIRayTracingShader* Shader = RayTracingPipelineState->GetShader(BindingType, LocalShaderBinding.ShaderIndexInPipeline);
382 Вызывает ensure(Shader)
384 Операция — struct FResourceBinder { FResourceBinder(FShaderBindingTable* InShaderTable, FRHIRayTracingShader* InShader, uint32 InWorkerIndex, uint32 InRecordIndex) : ShaderBindingTable(InShaderTable), RHIShader(InShader), WorkerIndex(InWorkerIndex), RecordIndex(InRecordIndex) { } void SetUAV(FRHIUnorderedAccessView* UAV, uint8 Index) { if (GRHIValidationEnabled) { RHIValidation::ValidateUnorderedAccessView(RHIShader, Index, UAV); } ShaderBindingTable->AddUAV(UAV, Index, WorkerIndex); } void SetSRV(FRHIShaderResourceView* SRV, uint8 Index) { if (GRHIValidationEnabled) { RHIValidation::ValidateShaderResourceView(RHIShader, Index, SRV); } ShaderBindingTable->AddSRV(SRV->GetViewIdentity(), WorkerIndex); } void SetTexture(FRHITexture* Texture, uint8 Index) { if (GRHIValidationEnabled) { RHIValidation::ValidateShaderResourceView(RHIShader, Index, Texture); } ShaderBindingTable->AddSRV(Texture->GetWholeResourceIdentitySRV(), WorkerIndex); } void SetResourceCollection(FRHIResourceCollection* ResourceCollection, uint8 Index) { for (const FRHIResourceCollectionMember& Member : ResourceCollection->GetMembers()) { switch (Member.Type) { case FRHIResourceCollectionMember::EType::Texture: if (FRHITexture* Texture = static_cast<FRHITexture*>(Member.Resource)) { ShaderBindingTable->AddSRV(Texture->GetWholeResourceIdentitySRV(), WorkerIndex); } break; case FRHIResourceCollectionMember::EType::TextureReference: if (FRHITextureReference* Texture = static_cast<FRHITextureReference*>(Member.Resource)) { ShaderBindingTable->AddSRV(Texture->GetWholeResourceIdentitySRV(), WorkerIndex); } break; case FRHIResourceCollectionMember::EType::ShaderResourceView: if (FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Member.Resource)) { ShaderBindingTable->AddSRV(SRV->GetViewIdentity(), WorkerIndex); } break; default: break; } } } void SetSampler(FRHISamplerState* RHISampler, uint8 Index) { // nothing to validate } FShaderBindingTable* ShaderBindingTable; FRHIRayTracingShader* RHIShader; uint32 WorkerIndex; uint32 RecordIndex; }
458 Объявляет — FResourceBinder Binder(ShaderTable, Shader, WorkerIndex, LocalShaderBinding.RecordIndex);
461 Объявляет — RHIValidation::FTracker* ValidationTracker = nullptr;
464 Объявляет — uint32 DirtyUniformBuffers = ~(0u);
465 Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables(Binder, *Shader, DirtyUniformBuffers, LocalShaderBinding.UniformBuffers, ValidationTracker)
```

<a id="sym-1514386"></a>

## RHIValidation::CollectShaderBindingTableResources::FResourceBinder::FResourceBinder

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 386 · function

```
RHIValidation::CollectShaderBindingTableResources::FResourceBinder::FResourceBinder(FShaderBindingTable * InShaderTable,FRHIRayTracingShader * InShader,uint32 InWorkerIndex,uint32 InRecordIndex)
```

AST · строки 386–389

```
386 Инициализирует — : ShaderBindingTable(InShaderTable), RHIShader(InShader), WorkerIndex(InWorkerIndex), RecordIndex(InRecordIndex)
388 Пустое тело функции.
```

<a id="sym-1514387"></a>

## RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetUAV

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 391 · function

```
void RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetUAV(FRHIUnorderedAccessView * UAV,uint8 Index)
```

AST · строки 391–398

```
393 Если (GRHIValidationEnabled)
395   Вызывает RHIValidation::ValidateUnorderedAccessView(RHIShader, Index, UAV)
397 Вызывает ShaderBindingTable->AddUAV(UAV, Index, WorkerIndex)
```

<a id="sym-1514388"></a>

## RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetSRV

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 400 · function

```
void RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetSRV(FRHIShaderResourceView * SRV,uint8 Index)
```

AST · строки 400–407

```
402 Если (GRHIValidationEnabled)
404   Вызывает RHIValidation::ValidateShaderResourceView(RHIShader, Index, SRV)
406 Вызывает ShaderBindingTable->AddSRV(SRV->GetViewIdentity(), WorkerIndex)
```

<a id="sym-1514389"></a>

## RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetTexture

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 409 · function

```
void RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetTexture(FRHITexture * Texture,uint8 Index)
```

AST · строки 409–416

```
411 Если (GRHIValidationEnabled)
413   Вызывает RHIValidation::ValidateShaderResourceView(RHIShader, Index, Texture)
415 Вызывает ShaderBindingTable->AddSRV(Texture->GetWholeResourceIdentitySRV(), WorkerIndex)
```

<a id="sym-1514390"></a>

## RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetResourceCollection

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 418 · function

```
void RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint8 Index)
```

AST · строки 418–446

```
420 Перебор — for (const FRHIResourceCollectionMember& Member : ResourceCollection->GetMembers())
422   Выбор ветви — switch (Member.Type)
424     Ветка FRHIResourceCollectionMember::EType::Texture
425       Если (FRHITexture* Texture = static_cast<FRHITexture*>(Member.Resource))
427         Вызывает ShaderBindingTable->AddSRV(Texture->GetWholeResourceIdentitySRV(), WorkerIndex)
429       Выходит из ближайшего цикла или switch — break;
430     Ветка FRHIResourceCollectionMember::EType::TextureReference
431       Если (FRHITextureReference* Texture = static_cast<FRHITextureReference*>(Member.Resource))
433         Вызывает ShaderBindingTable->AddSRV(Texture->GetWholeResourceIdentitySRV(), WorkerIndex)
435       Выходит из ближайшего цикла или switch — break;
436     Ветка FRHIResourceCollectionMember::EType::ShaderResourceView
437       Если (FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Member.Resource))
439         Вызывает ShaderBindingTable->AddSRV(SRV->GetViewIdentity(), WorkerIndex)
441       Выходит из ближайшего цикла или switch — break;
442     Ветка default
443       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1514391"></a>

## RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetSampler

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 448 · function

```
void RHIValidation::CollectShaderBindingTableResources::FResourceBinder::SetSampler(FRHISamplerState * RHISampler,uint8 Index)
```

AST · строки 448–451

```
449 Пустое тело функции.
```

<a id="sym-1514392"></a>

## RHIValidation::FShaderBindingTable::SetBindingsOnShaderBindingTable

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 468 · function

```
void RHIValidation::FShaderBindingTable::SetBindingsOnShaderBindingTable(FRayTracingPipelineState * RayTracingPipelineState,uint32 NumBindings,const FRayTracingLocalShaderBindings * Bindings,ERayTracingBindingType BindingType)
```

AST · строки 468–524

```
470 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(RHIValidation-SetBindingsOnShaderBindingTable)
474 Если (LifeTime != ERayTracingShaderBindingTableLifetime::Persistent)
476   Объявляет — FGraphEventArray TaskList;
478   Объявляет — const uint32 NumWorkerThreads = FTaskGraphInterface::Get().GetNumWorkerThreads();
479   Объявляет — const uint32 MaxTasks = FApp::ShouldUseThreadingForPerformance() ? FMath::Min<uint32>(NumWorkerThreads, MaxBindingWorkers) : 1;
481   Операция — struct FTaskContext { uint32 WorkerIndex = 0; }
486   Объявляет — TArray<FTaskContext, TInlineAllocator<MaxBindingWorkers>> TaskContexts;
487   Цикл — for (uint32 WorkerIndex = 0; WorkerIndex < MaxTasks; ++WorkerIndex)
489     Вызывает TaskContexts.Add(FTaskContext{ WorkerIndex })
492   Объявляет — auto BindingTask = [this, RayTracingPipelineState, Bindings, BindingType](const FTaskContext& Context, int32 CurrentIndex) { const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex]; // only collect shader binding data if RTPSO & hit group indexing mode bool bValidBinding = (Binding.BindingType == ERayTracingLocalShaderBindingType::Persistent || Binding.BindingType == ERayTracingLocalShaderBindingType::Validation); if (HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow && bValidBinding) { if (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO)) { CollectShaderBindingTableResources(RayTracingPipelineState, this, Binding, BindingType, Context.WorkerIndex); // Also add SRV view requirement for all index and vertex buffers used in the SBT const FRayTracingGeometryInitializer& BLASInitializer = Binding.Geometry->GetInitializer(); if (BLASInitializer.IndexBuffer) { AddSRV(BLASInitializer.IndexBuffer->GetWholeResourceIdentity(), Context.WorkerIndex); } for (int32 SegmentIndex = 0; SegmentIndex < BLASInitializer.Segments.Num(); ++SegmentIndex) { AddSRV(BLASInitializer.Segments[SegmentIndex].VertexBuffer->GetWholeResourceIdentity(), Context.WorkerIndex); } } } };
518   Объявляет — const int32 ItemsPerTask = 1024;
519   Вызывает ParallelForWithExistingTaskContext(TEXT("SetRayTracingBindings"), MakeArrayView(TaskContexts), NumBindings, ItemsPerTask, BindingTask)
523 Записывает в bIsDirty значение true
```

<a id="sym-1514393"></a>

## RHIValidation::FShaderBindingTable::SetBindingsOnShaderBindingTable::__anon90b724b30202

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 493 · function

```
RHIValidation::FShaderBindingTable::SetBindingsOnShaderBindingTable::__anon90b724b30202(const FTaskContext& Context, int32 CurrentIndex)
```

Лямбда AST · строки 493–516

```
492 Захват лямбды — [this, RayTracingPipelineState, Bindings, BindingType]
494 Объявляет — const FRayTracingLocalShaderBindings& Binding = Bindings[CurrentIndex];
497 Объявляет — bool bValidBinding = (Binding.BindingType == ERayTracingLocalShaderBindingType::Persistent || Binding.BindingType == ERayTracingLocalShaderBindingType::Validation);
498 Если (HitGroupIndexingMode == ERayTracingHitGroupIndexingMode::Allow && bValidBinding)
500   Если (EnumHasAnyFlags(ShaderBindingMode, ERayTracingShaderBindingMode::RTPSO))
502     Вызывает CollectShaderBindingTableResources(RayTracingPipelineState, this, Binding, BindingType, Context.WorkerIndex)
505     Объявляет — const FRayTracingGeometryInitializer& BLASInitializer = Binding.Geometry->GetInitializer();
506     Если (BLASInitializer.IndexBuffer)
508       Вызывает AddSRV(BLASInitializer.IndexBuffer->GetWholeResourceIdentity(), Context.WorkerIndex)
510     Цикл — for (int32 SegmentIndex = 0; SegmentIndex < BLASInitializer.Segments.Num(); ++SegmentIndex)
512       Вызывает AddSRV(BLASInitializer.Segments[SegmentIndex].VertexBuffer->GetWholeResourceIdentity(), Context.WorkerIndex)
```

<a id="sym-1514394"></a>

## RHIValidation::FShaderBindingTable::Commit

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 526 · function

```
void RHIValidation::FShaderBindingTable::Commit()
```

AST · строки 526–546

```
529 Цикл — for (uint32 WorkerIndex = 1; WorkerIndex < MaxBindingWorkers; ++WorkerIndex)
531   Перебор — for (const FResourceIdentity& ResourceIdentity : WorkerData[WorkerIndex].SRVs)
533     Вызывает AddSRV(ResourceIdentity, 0)
536   Перебор — for (const FUAVBinding& UAVBinding : WorkerData[WorkerIndex].UAVs)
538     Вызывает AddUAV(UAVBinding.UAV, UAVBinding.Slot, 0)
541   Вызывает WorkerData[WorkerIndex].SRVs.Empty()
542   Вызывает WorkerData[WorkerIndex].UAVs.Empty()
545 Записывает в bIsDirty значение false
```

<a id="sym-1514395"></a>

## RHIValidation::FShaderBindingTable::ValidateStateForDispatch

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 548 · function

```
void RHIValidation::FShaderBindingTable::ValidateStateForDispatch(RHIValidation::FTracker * Tracker) const
```

AST · строки 548–563

```
550 Вызывает ensureMsgf(!bIsDirty, TEXT("RayTracing bindings have not been committed. You must call CommitRayTracingBindings first."))
553 Перебор — for (const FResourceIdentity& SRV : WorkerData[0].SRVs)
555   Вызывает Tracker->Assert(SRV, ERHIAccess::SRVCompute)
559 Перебор — for (const FUAVBinding& UAVBinding : WorkerData[0].UAVs)
561   Вызывает Tracker->AssertUAV(UAVBinding.UAV, ERHIAccess::UAVCompute, UAVBinding.Slot)
```

<a id="sym-1514396"></a>

## FValidationRHI::FValidationRHI

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 570 · function

```
FValidationRHI::FValidationRHI(FDynamicRHI * InRHI)
```

AST · строки 570–577

```
571 Инициализирует — : RHI(InRHI)
573 Вызывает check(RHI)
574 Вызывает UE_LOGF(LogRHI, Log, "FValidationRHI on, intercepting %ls RHI!", InRHI && InRHI->GetName() ? InRHI->GetName() : TEXT("<NULL>"))
575 Записывает в GRHIValidationEnabled значение true
576 Вызывает SeenFailureHashes.Reserve(256)
```

<a id="sym-1514397"></a>

## FValidationRHI::~FValidationRHI

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 579 · function

```
FValidationRHI::~FValidationRHI()
```

Выполняет присваивание GRHIValidationEnabled из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 579–582

```
581 Записывает в GRHIValidationEnabled значение false
```

<a id="sym-1514398"></a>

## FValidationRHI::RHICreateTransientResourceAllocator

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 584 · function

```
IRHITransientResourceAllocator * FValidationRHI::RHICreateTransientResourceAllocator()
```

AST · строки 584–595

```
587 Если (IRHITransientResourceAllocator* RHIAllocator = RHI->RHICreateTransientResourceAllocator())
589   Возвращает new FValidationTransientResourceAllocator(RHIAllocator)
591 Иначе
593   Возвращает nullptr
```

<a id="sym-1514399"></a>

## FValidationRHI::RHIGetDefaultContext

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 597 · function

```
IRHICommandContext * FValidationRHI::RHIGetDefaultContext()
```

AST · строки 597–610

```
599 Объявляет — IRHICommandContext* LowLevelContext = RHI->RHIGetDefaultContext();
600 Объявляет — IRHICommandContext* HighLevelContext = static_cast<IRHICommandContext*>(&LowLevelContext->GetHighestLevelContext());
602 Если (LowLevelContext == HighLevelContext)
604   Объявляет — FValidationContext* ValidationContext = new FValidationContext(FValidationContext::EType::Default);
605   Вызывает ValidationContext->LinkToContext(LowLevelContext)
606   Записывает в HighLevelContext значение ValidationContext
609 Возвращает HighLevelContext
```

<a id="sym-1514400"></a>

## FValidationCommandList::FValidationCommandList

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 619 · prototype

```
FValidationCommandList::FValidationCommandList()
```

Явное объявление · строки 619–619

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514401"></a>

## FValidationCommandList::FValidationCommandList

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 622 · function

```
FValidationCommandList::FValidationCommandList(IRHIComputeContext * OuterContext)
```

AST · строки 622–625

```
623 Инициализирует — : Pipeline (OuterContext->GetPipeline()) , CompletedOpList(OuterContext->Tracker->Finalize())
625 Пустое тело функции.
```

<a id="sym-1514402"></a>

## FValidationCommandList::IsUpload

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 627 · function

```
bool FValidationCommandList::IsUpload() const
```

Результат определяет оператор == для левого операнда Pipeline и правого операнда ERHIPipeline::None.

AST · строки 627–630

```
629 Возвращает Pipeline == ERHIPipeline::None
```

<a id="sym-1514403"></a>

## FValidationRHI::RHIGetCommandContext

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 633 · function

```
IRHIComputeContext * FValidationRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

AST · строки 633–658

```
635 Объявляет — IRHIComputeContext* InnerContext = RHI->RHIGetCommandContext(Pipeline);
636 Вызывает check(InnerContext)
638 Выбор ветви — switch (Pipeline)
640   Ветка ERHIPipeline::Graphics
642     Объявляет — FValidationContext* OuterContext = new FValidationContext(FValidationContext::EType::Parallel);
643     Вызывает OuterContext->LinkToContext(static_cast<IRHICommandContext*>(InnerContext))
644     Возвращает OuterContext
647   Ветка ERHIPipeline::AsyncCompute
649     Объявляет — FValidationComputeContext* OuterContext = new FValidationComputeContext(FValidationComputeContext::EType::Parallel);
650     Вызывает OuterContext->LinkToContext(InnerContext)
651     Возвращает OuterContext
654   Ветка default
655     Вызывает checkNoEntry()
656     Возвращает nullptr
```

<a id="sym-1514404"></a>

## FValidationRHI::RHIGetParallelCommandContext

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 660 · function

```
IRHICommandContext * FValidationRHI::RHIGetParallelCommandContext(FRHIParallelRenderPassInfo const & ParallelRenderPass)
```

AST · строки 660–670

```
662 Объявляет — FValidationContext* OuterContext = new FValidationContext(FValidationContext::EType::Parallel);
663 Вызывает OuterContext->ValidateBeginRenderPass(ParallelRenderPass, ParallelRenderPass.PassName)
665 Объявляет — IRHICommandContext* InnerContext = RHI->RHIGetParallelCommandContext(ParallelRenderPass);
666 Вызывает check(InnerContext)
668 Вызывает OuterContext->LinkToContext(InnerContext)
669 Возвращает OuterContext
```

<a id="sym-1514405"></a>

## FValidationRHI::RHIFinalizeContexts

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 672 · function

```
FDynamicRHI::FRHIFinalizeContextsResult FValidationRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

AST · строки 672–675

```
674 Возвращает RHI->RHIFinalizeContexts(MoveTemp(Args))
```

<a id="sym-1514406"></a>

## FValidationRHI::RHICloseTranslateChain

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 677 · function

```
FDynamicRHI::FRHICloseTranslateChainResult FValidationRHI::RHICloseTranslateChain(FRHICloseTranslateChainArgs && Args)
```

AST · строки 677–748

```
679 Объявляет — TRHIPipelineArray<FValidationCommandList*> OuterCommandLists { InPlace, nullptr };
682 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
684   Если (IRHIComputeContext* OuterContext = Args.Contexts[Pipeline])
687     Записывает в OuterCommandLists[OuterContext->GetPipeline()] значение new FValidationCommandList(OuterContext)
689     Если (Args.bShouldFinalize)
692       Записывает в Args.Contexts[Pipeline] значение &OuterContext->GetLowestLevelContext()
694       Выбор ветви — switch (OuterContext->GetPipeline())
696         Ветка ERHIPipeline::Graphics
697           Если (static_cast<FValidationContext*>(OuterContext)->Type == FValidationContext::EType::Parallel)
698             Операция — delete OuterContext
699           Выходит из ближайшего цикла или switch — break;
701         Ветка ERHIPipeline::AsyncCompute
702           Если (static_cast<FValidationComputeContext*>(OuterContext)->Type == FValidationComputeContext::EType::Parallel)
703             Операция — delete OuterContext
704           Выходит из ближайшего цикла или switch — break;
706         Ветка default
707           Вызывает checkNoEntry()
708           Выходит из ближайшего цикла или switch — break;
714 Объявляет — FDynamicRHI::FRHICloseTranslateChainResult Result;
715 Если (Args.bShouldFinalize)
717   Записывает в Result значение RHIFinalizeContexts(MoveTemp(Args))
721 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
723   Объявляет — IRHIPlatformCommandList*& CommandList = Result.CommandLists[Pipeline];
725   Если (FValidationCommandList* OuterCommandList = OuterCommandLists[Pipeline])
727     Вызывает check(OuterCommandList)
728     Записывает в OuterCommandList->InnerCommandList значение CommandList
730     Записывает в CommandList значение OuterCommandList
732   Иначе
734     Вызывает check(!CommandList)
738 Если (Result.UploadCommandList)
742   Объявляет — FValidationCommandList* UploadCommandList = new FValidationCommandList();
743   Записывает в UploadCommandList->InnerCommandList значение Result.UploadCommandList
744   Записывает в Result.UploadCommandList значение UploadCommandList
747 Возвращает Result
```

<a id="sym-1514407"></a>

## FValidationRHI::RHISubmitCommandLists

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 750 · function

```
void FValidationRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

AST · строки 750–786

```
752 Вызывает SCOPED_NAMED_EVENT(RHIValidation_SubmitCommandLists, FColor::Purple)
754 Объявляет — FDynamicRHI::FRHISubmitCommandListsArgs InnerArgs;
755 Вызывает InnerArgs.CommandLists.Reserve(Args.CommandLists.Num())
757 Перебор — for (IRHIPlatformCommandList* CmdList : Args.CommandLists)
759   Объявляет — FValidationCommandList* OuterCommandList = static_cast<FValidationCommandList*>(CmdList);
762   Если (!OuterCommandList->IsUpload())
764     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
765       Вызывает OuterCommandList->CompletedOpList.Insert(RHIValidation::FOperation::SetBreadcrumbRange(CmdList->BreadcrumbRange), 0)
769     Вызывает RHIValidation::FTracker::SubmitValidationOps(OuterCommandList->Pipeline, MoveTemp(OuterCommandList->CompletedOpList))
772   Если (IRHIPlatformCommandList* InnerCmdList = OuterCommandList->InnerCommandList)
774     Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
776       Записывает в InnerCmdList->BreadcrumbAllocators значение MoveTemp(CmdList->BreadcrumbAllocators)
777       Записывает в InnerCmdList->BreadcrumbRange значение CmdList->BreadcrumbRange
779     Вызывает InnerArgs.CommandLists.Add(InnerCmdList)
782   Операция — delete OuterCommandList
785 Вызывает RHI->RHISubmitCommandLists(MoveTemp(InnerArgs))
```

<a id="sym-1514408"></a>

## FValidationRHI::ValidatePipeline

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 788 · function

```
void FValidationRHI::ValidatePipeline(const FGraphicsPipelineStateInitializer & PSOInitializer)
```

AST · строки 788–828

```
792 Объявляет — bool bHasDepth = IsDepthOrStencilFormat(PSOInitializer.DepthStencilTargetFormat);
793 Объявляет — bool bHasStencil = IsStencilFormat(PSOInitializer.DepthStencilTargetFormat);
794 Объявляет — const FDepthStencilStateInitializerRHI& Initializer = DepthStencilStates.FindChecked(PSOInitializer.DepthStencilState);
795 Если (bHasDepth)
797   Если (!bHasStencil)
799     Вызывает RHI_VALIDATION_CHECK(!Initializer.bEnableFrontFaceStencil && Initializer.FrontFaceStencilTest == CF_Always && Initializer.FrontFaceStencilFailStencilOp == SO_Keep && Initializer.FrontFaceDepthFailStencilOp == SO_Keep && Initializer.FrontFacePassStencilOp == SO_Keep && !Initializer.bEnableBackFaceStencil && Initializer.BackFaceStencilTest == CF_Always && Initializer.BackFaceStencilFailStencilOp == SO_Keep && Initializer.BackFaceDepthFailStencilOp == SO_Keep && Initializer.BackFacePassStencilOp == SO_Keep, TEXT("No stencil render target set, yet PSO wants to use stencil operations!"))
817 Иначе
819   Вызывает RHI_VALIDATION_CHECK(!Initializer.bEnableDepthWrite && Initializer.DepthTest == CF_Always, TEXT("No depth render target set, yet PSO wants to use depth operations!"))
820   Вызывает RHI_VALIDATION_CHECK(PSOInitializer.DepthTargetLoadAction == ERenderTargetLoadAction::ENoAction && PSOInitializer.StencilTargetLoadAction == ERenderTargetLoadAction::ENoAction, TEXT("No depth/stencil target set, yet PSO wants to load from it!"))
823   Вызывает RHI_VALIDATION_CHECK(PSOInitializer.DepthTargetStoreAction == ERenderTargetStoreAction::ENoAction && PSOInitializer.StencilTargetStoreAction == ERenderTargetStoreAction::ENoAction, TEXT("No depth/stencil target set, yet PSO wants to store into it!"))
```

<a id="sym-1514409"></a>

## FValidationRHI::RHICreateTransition

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 830 · function

```
void FValidationRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 830–1009

```
832 Объявляет — using namespace RHIValidation;
834 Объявляет — const ERHIPipeline SrcPipelines = CreateInfo.SrcPipelines;
835 Объявляет — const ERHIPipeline DstPipelines = CreateInfo.DstPipelines;
837 Объявляет — TArray<FFence*> Fences;
839 Если (SrcPipelines != DstPipelines)
841   Перебор — for (ERHIPipeline SrcPipe : MakeFlagsRange(SrcPipelines))
843     Перебор — for (ERHIPipeline DstPipe : MakeFlagsRange(DstPipelines))
845       Если (SrcPipe == DstPipe)
847         Переходит к следующей итерации — continue;
850       Объявляет — FFence* Fence = new FFence;
851       Записывает в Fence->SrcPipe значение SrcPipe
852       Записывает в Fence->DstPipe значение DstPipe
853       Вызывает Fences.Add(Fence)
858 Объявляет — TRHIPipelineArray<TArray<FOperation>> SignalOps, WaitOps;
860 Объявляет — TArray<FOperation> AliasingOps, AliasingOverlapOps, BeginOps, EndOps;
861 Вызывает AliasingOverlapOps.Reserve(CreateInfo.AliasingInfos.Num())
862 Вызывает AliasingOps .Reserve(CreateInfo.AliasingInfos.Num())
863 Вызывает BeginOps .Reserve(CreateInfo.TransitionInfos.Num())
864 Вызывает EndOps .Reserve(CreateInfo.TransitionInfos.Num())
866 Перебор — for (FFence* Fence : Fences)
868   Вызывает WaitOps[Fence->DstPipe].Emplace(FOperation::Wait(Fence))
872 Объявляет — bool bDoTrace = false;
874 Перебор — for (const FRHITransientAliasingInfo& Info : CreateInfo.AliasingInfos)
876   Если (!Info.Resource)
878     Переходит к следующей итерации — continue;
881   Объявляет — FResource* Resource = nullptr;
883   Если (Info.Type == FRHITransientAliasingInfo::EType::Texture)
885     Записывает в Resource значение Info.Texture->GetTrackerResource()
887   Иначе
889     Записывает в Resource значение Info.Buffer
892   Обновляет bDoTrace операцией |= с (Resource->LoggingMode != RHIValidation::ELoggingMode::None)
894   Если (Info.IsAcquire())
896     Вызывает checkf(Resource->TransientState.bTransient, TEXT("Acquiring resource %s which is not transient. Only transient resources can be acquired."), Resource->GetDebugName())
898     Вызывает AliasingOps.Emplace(FOperation::AcquireTransientResource(Resource, nullptr))
900     Перебор — for (const FRHITransientAliasingOverlap& Overlap : Info.Overlaps)
902       Объявляет — FResource* ResourceBefore = nullptr;
904       Если (Overlap.Type == FRHITransientAliasingOverlap::EType::Texture)
906         Записывает в ResourceBefore значение Overlap.Texture->GetTrackerResource()
908       Иначе
910         Записывает в ResourceBefore значение Overlap.Buffer
913       Вызывает checkf(ResourceBefore, TEXT("Null resource provided as an aliasing overlap of %s"), Resource->GetDebugName())
915       Вызывает AliasingOverlapOps.Emplace(FOperation::AliasingOverlap(ResourceBefore, Resource, nullptr))
920 Цикл — for (int32 Index = 0; Index < CreateInfo.TransitionInfos.Num(); ++Index)
922   Объявляет — const FRHITransitionInfo& Info = CreateInfo.TransitionInfos[Index];
923   Если (!Info.Resource)
924     Переходит к следующей итерации — continue;
926   Вызывает RHI_VALIDATION_CHECK(Info.AccessAfter != ERHIAccess::Unknown || SrcPipelines == DstPipelines && DstPipelines != ERHIPipeline::All, TEXT("Cannot use Unknown after state when transitioning between pipelines."))
928   Вызывает checkf(Info.Type != FRHITransitionInfo::EType::Unknown, TEXT("FRHITransitionInfo::Type cannot be Unknown when creating a resource transition."))
930   Если (const FRHICommitResourceInfo* CommitInfo = Info.CommitInfo.GetPtrOrNull())
932     Если (Info.Type == FRHITransitionInfo::EType::Buffer)
934       Объявляет — const FRHIBuffer* Buffer = Info.Buffer;
935       Объявляет — const EBufferUsageFlags BufferUsage = Buffer->GetUsage();
936       Объявляет — const uint32 BufferSize = Buffer->GetSize();
937       Вызывает RHI_VALIDATION_CHECK(EnumHasAllFlags(BufferUsage, BUF_ReservedResource), TEXT("Commit transitions can only be used with reserved resources."))
938       Вызывает RHI_VALIDATION_CHECK(CommitInfo->SizeInBytes <= BufferSize, TEXT("Buffer commit size request must not be larger than the size of the buffer itself, as virtual memory allocation cannot be resized."))
940     Иначе
942       Вызывает RHI_VALIDATION_CHECK(false, TEXT("Reserved resource commit is only supported for buffers"))
946   Объявляет — FResourceIdentity Identity;
948   Выбор ветви — switch (Info.Type)
950     Ветка default
950       Вызывает checkNoEntry()
951     Ветка FRHITransitionInfo::EType::Texture
952       Записывает в Identity значение Info.Texture->GetTransitionIdentity(Info)
953       Выходит из ближайшего цикла или switch — break;
955     Ветка FRHITransitionInfo::EType::Buffer
956       Записывает в Identity значение Info.Buffer->GetWholeResourceIdentity()
957       Выходит из ближайшего цикла или switch — break;
959     Ветка FRHITransitionInfo::EType::UAV
960       Записывает в Identity значение Info.UAV->GetViewIdentity()
961       Выходит из ближайшего цикла или switch — break;
963     Ветка FRHITransitionInfo::EType::BVH
964       Записывает в Identity значение Info.BVH->GetWholeResourceIdentity()
965       Выходит из ближайшего цикла или switch — break;
968   Обновляет bDoTrace операцией |= с (Identity.Resource->LoggingMode != RHIValidation::ELoggingMode::None)
970   Объявляет — FState PreviousState = FState(Info.AccessBefore, SrcPipelines);
971   Объявляет — FState NextState = FState(Info.AccessAfter, DstPipelines);
973   Вызывает BeginOps.Emplace(FOperation::BeginTransitionResource(Identity, PreviousState, NextState, Info.Flags, CreateInfo.Flags, nullptr))
974   Вызывает EndOps.Emplace(FOperation::EndTransitionResource(Identity, PreviousState, NextState, Info.Flags, nullptr))
977 Если (bDoTrace)
979   Объявляет — void* Backtrace = CaptureBacktrace();
981   Перебор — for (FOperation& Op : AliasingOps)
983     Выбор ветви — switch (Op.Type)
985       Ветка EOpType::AcquireTransient
986         Записывает в Op.Data_AcquireTransient.CreateBacktrace значение Backtrace
987         Выходит из ближайшего цикла или switch — break;
991   Перебор — for (FOperation& Op : AliasingOverlapOps)
991     Записывает в Op.Data_AliasingOverlap.CreateBacktrace значение Backtrace
992   Перебор — for (FOperation& Op : BeginOps )
992     Записывает в Op.Data_BeginTransition.CreateBacktrace значение Backtrace
993   Перебор — for (FOperation& Op : EndOps )
993     Записывает в Op.Data_EndTransition .CreateBacktrace значение Backtrace
996 Перебор — for (FFence* Fence : Fences)
998   Вызывает SignalOps[Fence->SrcPipe].Emplace(FOperation::Signal(Fence))
1001 Записывает в Transition->PendingSignals значение MoveTemp(SignalOps)
1002 Записывает в Transition->PendingWaits значение MoveTemp(WaitOps)
1003 Записывает в Transition->PendingAliases значение MoveTemp(AliasingOps)
1004 Записывает в Transition->PendingAliasingOverlaps значение MoveTemp(AliasingOverlapOps)
1005 Записывает в Transition->PendingOperationsBegin значение MoveTemp(BeginOps)
1006 Записывает в Transition->PendingOperationsEnd значение MoveTemp(EndOps)
1008 Возвращает RHI->RHICreateTransition(Transition, CreateInfo)
```

<a id="sym-1514410"></a>

## RHIValidation::GetReasonString_LockBufferInsideRenderPass

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1013 · function

```
FString RHIValidation::GetReasonString_LockBufferInsideRenderPass(FResource * Buffer)
```

AST · строки 1013–1017

```
1015 Объявляет — const TCHAR* DebugName = Buffer->GetDebugName();
1016 Возвращает FString::Printf(TEXT("Locking non-volatile buffers for writing inside a render pass is not allowed. Resource: \"%s\" (0x%p)."), DebugName ? DebugName : TEXT("Unnamed"), Buffer)
```

<a id="sym-1514411"></a>

## FValidationRHI::LockBufferValidate

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1020 · function

```
void FValidationRHI::LockBufferValidate(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,EResourceLockMode LockMode)
```

AST с фрагментами · строки 1020–1041

```
1022 Объявляет — using namespace RHIValidation;
1024 Вызывает check(GRHISupportsMultithreadedResources || RHICmdList.IsImmediate())
1025 Вызывает check(LockMode != RLM_WriteOnly_NoOverwrite || GRHIGlobals.SupportsMapWriteNoOverwrite)
1027 Если (RHICmdList.IsGraphics() && !EnumHasAnyFlags(Buffer->GetUsage(), BUF_Volatile) && LockMode == RLM_WriteOnly)
1029   Объявляет — bool bIsInsideRenderPass;
1030   Если (RHICmdList.IsTopOfPipe())
1032     Записывает в bIsInsideRenderPass значение RHICmdList.IsInsideRenderPass()
1034   Иначе
1036     Объявляет — FValidationContext& Ctx = static_cast<FValidationContext&>(RHICmdList.GetContext());
1037     Записывает в bIsInsideRenderPass значение Ctx.State.bInsideBeginRenderPass
1039   Вызывает RHI_VALIDATION_CHECK(!bIsInsideRenderPass, *GetReasonString_LockBufferInsideRenderPass(Buffer))
```

<a id="sym-1514412"></a>

## FValidationRHI::RHILockBuffer

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1043 · function

```
void * FValidationRHI::RHILockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 1043–1048

```
1045 Вызывает LockBufferValidate(RHICmdList, Buffer, LockMode)
1047 Возвращает RHI->RHILockBuffer(RHICmdList, Buffer, Offset, SizeRHI, LockMode)
```

<a id="sym-1514413"></a>

## FValidationRHI::RHILockBufferMGPU

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1050 · function

```
void * FValidationRHI::RHILockBufferMGPU(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 1050–1055

```
1052 Вызывает LockBufferValidate(RHICmdList, Buffer, LockMode)
1054 Возвращает RHI->RHILockBufferMGPU(RHICmdList, Buffer, GPUIndex, Offset, SizeRHI, LockMode)
```

<a id="sym-1514414"></a>

## ValidateViewForBufferType

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1057 · function

```
void ValidateViewForBufferType(const FRHIViewDesc::FBuffer::FViewInfo & ViewInfo,FRHIBuffer * Buffer)
```

AST · строки 1057–1069

```
1059 Если (ViewInfo.BufferType == FRHIViewDesc::EBufferType::Typed)
1061   Объявляет — const uint64 MaxViewDimensionForTypedBuffer = GRHIGlobals.MaxViewDimensionForTypedBuffer;
1062   Вызывает RHI_VALIDATION_CHECK(uint64(ViewInfo.NumElements) <= MaxViewDimensionForTypedBuffer, *FString::Printf(TEXT("Creating a View with Buffer Type = %s , BuferName(Pointer) = %s(%p) with Number of elements = %d which is greater than the Max Number of elements for this Type: %llu"), FRHIViewDesc::GetBufferTypeString(ViewInfo.BufferType), *Buffer->GetName().ToString(), Buffer, ViewInfo.NumElements, MaxViewDimensionForTypedBuffer))
1064 Иначе
1066   Объявляет — const uint64 MaxViewSizeBytesForNonTypedBuffer = GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer;
1067   Вызывает RHI_VALIDATION_CHECK(uint64(ViewInfo.SizeInBytes) <= MaxViewSizeBytesForNonTypedBuffer, *FString::Printf(TEXT("Creating a View  with Buffer Type = %s , BuferName(Pointer) = %s(%p) with Size = %d which is greater than the Max Size for this Type: %llu"), FRHIViewDesc::GetBufferTypeString(ViewInfo.BufferType), *Buffer->GetName().ToString(), Buffer, ViewInfo.SizeInBytes, MaxViewSizeBytesForNonTypedBuffer))
```

<a id="sym-1514415"></a>

## FValidationRHI::RHICreateShaderResourceView

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1071 · function

```
FShaderResourceViewRHIRef FValidationRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 1071–1080

```
1073 Если (ViewDesc.IsBuffer())
1075   Объявляет — FRHIBuffer* Buffer = static_cast<FRHIBuffer*>(Resource);
1076   Объявляет — const FRHIViewDesc::FBufferSRV::FViewInfo Info = ViewDesc.Buffer.SRV.GetViewInfo(Buffer);
1077   Вызывает ValidateViewForBufferType(Info, Buffer)
1079 Возвращает RHI->RHICreateShaderResourceView(RHICmdList, Resource, ViewDesc)
```

<a id="sym-1514416"></a>

## FValidationRHI::RHICreateUnorderedAccessView

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1082 · function

```
FUnorderedAccessViewRHIRef FValidationRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 1082–1091

```
1084 Если (ViewDesc.IsBuffer())
1086   Объявляет — FRHIBuffer* Buffer = static_cast<FRHIBuffer*>(Resource);
1087   Объявляет — const FRHIViewDesc::FBufferUAV::FViewInfo Info = ViewDesc.Buffer.UAV.GetViewInfo(Buffer);
1088   Вызывает ValidateViewForBufferType(Info, Buffer)
1090 Возвращает RHI->RHICreateUnorderedAccessView(RHICmdList, Resource, ViewDesc)
```

<a id="sym-1514417"></a>

## FValidationRHI::RHILockTexture

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1093 · function

```
FRHILockTextureResult FValidationRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1093–1128

```
1095 Объявляет — FRHITexture* Texture = Arguments.Texture;
1096 Объявляет — const FRHITextureDesc& Desc = Arguments.Texture->GetDesc();
1098 Вызывает RHI_VALIDATION_CHECK(Arguments.MipIndex < Desc.NumMips, TEXT("Out of bounds MipIndex"))
1100 Выбор ветви — switch (Desc.Dimension)
1102   Ветка ETextureDimension::Texture2D
1103     Вызывает RHI_VALIDATION_CHECK(Arguments.ArrayIndex == 0, TEXT("Texture2D locks do not support array indexing"))
1104     Вызывает RHI_VALIDATION_CHECK(Arguments.FaceIndex == 0, TEXT("Texture2D locks do not support face indexing"))
1105     Выходит из ближайшего цикла или switch — break;
1106   Ветка ETextureDimension::Texture2DArray
1107     Вызывает RHI_VALIDATION_CHECK(Arguments.ArrayIndex < Desc.ArraySize, TEXT("Texture2DArray lock out of bounds ArrayIndex"))
1108     Вызывает RHI_VALIDATION_CHECK(Arguments.FaceIndex == 0, TEXT("Texture2DArray locks do not support face indexing"))
1109     Выходит из ближайшего цикла или switch — break;
1110   Ветка ETextureDimension::Texture3D
1111     Вызывает RHI_VALIDATION_CHECK(false, TEXT("Texture3D locks have not been fully tested"))
1112     Вызывает RHI_VALIDATION_CHECK(Arguments.FaceIndex == 0, TEXT("Texture3D locks do not support face indexing"))
1113     Выходит из ближайшего цикла или switch — break;
1114   Ветка ETextureDimension::TextureCube
1115     Вызывает RHI_VALIDATION_CHECK(Arguments.ArrayIndex == 0, TEXT("TextureCube locks do not support array indexing"))
1116     Вызывает RHI_VALIDATION_CHECK(Arguments.FaceIndex < 6, TEXT("TextureCube lock out of bounds FaceIndex"))
1117     Выходит из ближайшего цикла или switch — break;
1118   Ветка ETextureDimension::TextureCubeArray
1119     Вызывает RHI_VALIDATION_CHECK(Arguments.ArrayIndex < Desc.ArraySize, TEXT("Out of bounds ArrayIndex"))
1120     Вызывает RHI_VALIDATION_CHECK(Arguments.FaceIndex < 6, TEXT("TextureCubeArray lock out of bounds Face Index"))
1121     Выходит из ближайшего цикла или switch — break;
1122   Ветка default
1123     Вызывает checkNoEntry()
1124     Выходит из ближайшего цикла или switch — break;
1127 Возвращает RHI->RHILockTexture(RHICmdList, Arguments)
```

<a id="sym-1514418"></a>

## FValidationRHI::RHIUnlockTexture

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1130 · function

```
void FValidationRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

Возвращает результат RHI->RHIUnlockTexture с аргументами RHICmdList, Arguments. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1133

```
1132 Возвращает RHI->RHIUnlockTexture(RHICmdList, Arguments)
```

<a id="sym-1514419"></a>

## GetDescriptorTypeFromDescriptorResource

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1136 · function

```
ERHIDescriptorType GetDescriptorTypeFromDescriptorResource(const FRHIDescriptorResource & InResource)
```

AST · строки 1136–1154

```
1138 Если (InResource.Resource)
1140   Выбор ветви — switch (InResource.Type)
1142     Ветка FRHIDescriptorResource::EType::None
1143       Возвращает ERHIDescriptorType::Invalid
1144     Ветка FRHIDescriptorResource::EType::Texture
1145       Возвращает static_cast<const FRHITexture*>(InResource.Resource)->GetDefaultBindlessHandle().GetType()
1146     Ветка FRHIDescriptorResource::EType::ResourceView
1147       Возвращает static_cast<const FRHIShaderResourceView*>(InResource.Resource)->GetBindlessHandle().GetType()
1148     Ветка FRHIDescriptorResource::EType::UnorderedAccessView
1149       Возвращает static_cast<const FRHIUnorderedAccessView*>(InResource.Resource)->GetBindlessHandle().GetType()
1153 Возвращает ERHIDescriptorType::Invalid
```

<a id="sym-1514420"></a>

## ValidateDescriptorGroups

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1156 · function

```
bool ValidateDescriptorGroups(ERHIDescriptorTypeMask TypeMask)
```

AST · строки 1156–1168

```
1158 Перебор — for (ERHIDescriptorTypeMask ValidMaskGroup : GRHIGlobals.DescriptorTypeGroups)
1161   Если (!EnumHasAllFlags(ValidMaskGroup, TypeMask) && EnumHasAnyFlags(ValidMaskGroup, TypeMask))
1163     Возвращает false
1167 Возвращает true
```

<a id="sym-1514421"></a>

## GetAllDescriptorTypeGroupsAsString

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1170 · function

```
FString GetAllDescriptorTypeGroupsAsString()
```

AST · строки 1170–1182

```
1172 Объявляет — TStringBuilder<128> Result;
1173 Перебор — for (ERHIDescriptorTypeMask GroupMask : GRHIGlobals.DescriptorTypeGroups)
1175   Если (Result.Len())
1177     Вызывает Result.Append(TEXT(", "))
1179   Вызывает Result.Append(GetDescriptorMaskString(GroupMask))
1181 Возвращает FString(Result)
```

<a id="sym-1514422"></a>

## FValidationRHI::ValidateDescriptorRangeResources

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1184 · function

```
void FValidationRHI::ValidateDescriptorRangeResources(const FRHIDescriptorRangeDesc & RangeDesc,TConstArrayView<FRHIDescriptorResource> Resources)
```

AST · строки 1184–1206

```
1186 Вызывает RHI_VALIDATION_CHECK(ValidateDescriptorGroups(RangeDesc.TypeMask), *FString::Printf(TEXT("Invalid descriptor type mask \"%s\" overlaps type groups: %s"), *GetDescriptorMaskString(RangeDesc.TypeMask), *GetAllDescriptorTypeGroupsAsString()))
1189 Вызывает RHI_VALIDATION_CHECK(Resources.Num() <= (int32)RangeDesc.Count, *FString::Printf(TEXT("Resources count (%d) exceeds descriptor range capacity (%d)."), Resources.Num(), (int32)RangeDesc.Count))
1192 Перебор — for (const FRHIDescriptorResource& Resource : Resources)
1194   Вызывает RHI_VALIDATION_CHECK(Resource.Type == FRHIDescriptorResource::EType::None || Resource.Resource != nullptr, TEXT("Descriptor resource has a type set but a null resource pointer."))
1197   Если (Resource.Resource && Resource.Type != FRHIDescriptorResource::EType::None)
1199     Объявляет — const ERHIDescriptorType DescriptorType = GetDescriptorTypeFromDescriptorResource(Resource);
1201     Вызывает RHI_VALIDATION_CHECK(DescriptorType != ERHIDescriptorType::Invalid, TEXT("Invalid descriptor type found."))
1202     Вызывает RHI_VALIDATION_CHECK(EnumHasAllFlags(RangeDesc.TypeMask, RHIDescriptorTypeMaskFromType(DescriptorType)), *FString::Printf(TEXT("Unexpected descriptor type found: %s With expected type mask: %s"), GetDescriptorTypeString(DescriptorType), *GetDescriptorMaskString(RangeDesc.TypeMask)))
```

<a id="sym-1514423"></a>

## FRHIValidationQueueScope::FRHIValidationQueueScope

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1214 · function

```
FRHIValidationQueueScope::FRHIValidationQueueScope(RHIValidation::FOpQueueState & Queue)
```

AST · строки 1214–1218

```
1215 Инициализирует — : Prev(ActiveQueue)
1217 Записывает в ActiveQueue значение &Queue
```

<a id="sym-1514424"></a>

## FRHIValidationQueueScope::~FRHIValidationQueueScope

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1220 · function

```
FRHIValidationQueueScope::~FRHIValidationQueueScope()
```

Выполняет присваивание ActiveQueue из Prev. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1220–1223

```
1222 Записывает в ActiveQueue значение Prev
```

<a id="sym-1514425"></a>

## GetBreadcrumbPath

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1230 · function

```
FString GetBreadcrumbPath()
```

AST · строки 1230–1247

```
1232 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
1233   Объявляет — RHIValidation::FOpQueueState* Queue = FRHIValidationQueueScope::ActiveQueue;
1234   Если (Queue && Queue->Breadcrumbs.Current)
1236     Возвращает Queue->Breadcrumbs.Current->GetFullPath()
1239   Возвращает {}
1241   Ветка препроцессора — #else
1243     Возвращает TEXT("<breadcrumbs not enabled>")
```

<a id="sym-1514426"></a>

## FValidationRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1250 · function

```
void FValidationRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

AST · строки 1250–1258

```
1252 Вызывает RHICmdList.EnqueueLambda([Texture, Name = FString(Name)](FRHICommandListBase& RHICmdList) { ((FValidationContext&)RHICmdList.GetComputeContext()).Tracker->Rename(Texture->GetTrackerResource(), *Name); })
1257 Вызывает RHI->RHIBindDebugLabelName(RHICmdList, Texture, Name)
```

<a id="sym-1514427"></a>

## FValidationRHI::RHIBindDebugLabelName::__anon90b724b30302

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1253 · function

```
FValidationRHI::RHIBindDebugLabelName::__anon90b724b30302(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1253–1255

```
1252 Захват лямбды — [Texture, Name = FString(Name)]
1254 Вызывает ((FValidationContext&)RHICmdList.GetComputeContext()).Tracker->Rename(Texture->GetTrackerResource(), *Name)
```

<a id="sym-1514428"></a>

## FValidationRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1260 · function

```
void FValidationRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const TCHAR * Name)
```

AST · строки 1260–1268

```
1262 Вызывает RHICmdList.EnqueueLambda([Buffer, Name = FString(Name)](FRHICommandListBase& RHICmdList) { ((FValidationContext&)RHICmdList.GetComputeContext()).Tracker->Rename(Buffer, *Name); })
1267 Вызывает RHI->RHIBindDebugLabelName(RHICmdList, Buffer, Name)
```

<a id="sym-1514429"></a>

## FValidationRHI::RHIBindDebugLabelName::__anon90b724b30402

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1263 · function

```
FValidationRHI::RHIBindDebugLabelName::__anon90b724b30402(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1263–1265

```
1262 Захват лямбды — [Buffer, Name = FString(Name)]
1264 Вызывает ((FValidationContext&)RHICmdList.GetComputeContext()).Tracker->Rename(Buffer, *Name)
```

<a id="sym-1514430"></a>

## FValidationRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1270 · function

```
void FValidationRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

AST · строки 1270–1279

```
1272 Объявляет — RHIValidation::FResource* Resource = UnorderedAccessViewRHI->GetViewIdentity().Resource;
1273 Вызывает RHICmdList.EnqueueLambda([Resource, Name = FString(Name)](FRHICommandListBase& RHICmdList) { ((FValidationContext&)RHICmdList.GetComputeContext()).Tracker->Rename(Resource, *Name); })
1278 Вызывает RHI->RHIBindDebugLabelName(RHICmdList, UnorderedAccessViewRHI, Name)
```

<a id="sym-1514431"></a>

## FValidationRHI::RHIBindDebugLabelName::__anon90b724b30502

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1274 · function

```
FValidationRHI::RHIBindDebugLabelName::__anon90b724b30502(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1274–1276

```
1273 Захват лямбды — [Resource, Name = FString(Name)]
1275 Вызывает ((FValidationContext&)RHICmdList.GetComputeContext()).Tracker->Rename(Resource, *Name)
```

<a id="sym-1514432"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1281 · function

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,RHIValidation::FTracker * Tracker)
```

AST · строки 1281–1284

```
1283 Вызывает ReportValidationFailure(InMessage, Tracker->GetExecutingCmdList())
```

<a id="sym-1514433"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1286 · function

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,FValidationComputeContext * Context)
```

AST · строки 1286–1289

```
1288 Вызывает ReportValidationFailure(InMessage, &Context->RHIContext->GetExecutingCommandList())
```

<a id="sym-1514434"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1291 · function

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,FValidationContext * Context)
```

AST · строки 1291–1294

```
1293 Вызывает ReportValidationFailure(InMessage, &Context->RHIContext->GetExecutingCommandList())
```

<a id="sym-1514435"></a>

## FValidationRHI::ReportValidationFailure

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1296 · function

```
void FValidationRHI::ReportValidationFailure(const TCHAR * InMessage,FRHICommandListBase * CmdList)
```

AST с фрагментами · строки 1296–1351

```
1302 Объявляет — uint32 Hash = FCrc::StrCrc32<TCHAR>(InMessage);
1304 Вызывает SeenFailureHashesMutex.Lock()
1305 Объявляет — bool bIsAlreadyInSet;
1306 Вызывает SeenFailureHashes.Add(Hash, &bIsAlreadyInSet)
1307 Вызывает SeenFailureHashesMutex.Unlock()
1309 Если (bIsAlreadyInSet)
1311   Завершает вызов без значения
1314 Объявляет — FString Message;
1315 Объявляет — FString BreadcrumbPath;
1317 Если (CmdList)
1319   Объявляет — FRHIBreadcrumbNode* BreadcrumbNode = CmdList->GetCurrentBreadcrumbRef();
1320   Записывает в BreadcrumbPath значение BreadcrumbNode ? BreadcrumbNode->GetFullPath() : TEXT("NoBreadcrumb")
1322 Иначе
1324   Записывает в BreadcrumbPath значение GetBreadcrumbPath()
1327 Если (!BreadcrumbPath.IsEmpty())
1329   Записывает в Message значение FString::Printf( TEXT("%s\n") TEXT("Breadcrumbs: %s\n") TEXT("--------------------------------------------------------------------\n"), InMessage, *BreadcrumbPath)
1336 Если (Message.IsEmpty())
1338   Записывает в Message значение InMessage
1341 Вызывает UE_LOGF(LogRHI, Error, "%ls", *Message)
1343 Если (FPlatformMisc::IsDebuggerPresent() && RHIValidation::GBreakOnTransitionError)
1347   Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("%s\n"), *Message)
1348   Вызывает GLog->Flush()
1349   Вызывает PLATFORM_BREAK()
```

<a id="sym-1514436"></a>

## ValidateBoundUniformBuffers

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1353 · function

```
void ValidateBoundUniformBuffers(FRHIShader * Shader,const RHIValidation::FStaticUniformBuffers & StaticUniformBuffers,const RHIValidation::FStageBoundUniformBuffers & BoundUniformBuffers,FRHICommandListBase * InCmdList)
```

AST · строки 1353–1404

```
1355 Объявляет — const TCHAR* FreqName = GetShaderFrequencyString(Shader->GetFrequency(), false);
1356 Объявляет — const TArray<uint32>& LayoutHashes = Shader->GetShaderResourceTable().ResourceTableLayoutHashes;
1358 Объявляет — const TArray<FUniformBufferStaticSlot>& StaticSlots = Shader->GetStaticSlots();
1359 Если (LayoutHashes.Num() != StaticSlots.Num())
1361   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, InCmdList, *FString::Printf(TEXT("Shader %s(%s): The number of layout hashes (%d) is different from the number of static slots (%d)."), Shader->GetShaderName(), FreqName, LayoutHashes.Num(), StaticSlots.Num()))
1362   Завершает вызов без значения
1365 Цикл — for (int32 BindIndex = 0; BindIndex < LayoutHashes.Num(); ++BindIndex)
1367   Объявляет — uint32 ExpectedLayoutHash = LayoutHashes[BindIndex];
1368   Если (ExpectedLayoutHash == 0)
1370     Переходит к следующей итерации — continue;
1373   Объявляет — FRHIUniformBuffer* BoundBuffer = nullptr;
1374   Объявляет — bool bIsStatic = false;
1376   Объявляет — const FUniformBufferStaticSlot StaticSlot = StaticSlots[BindIndex];
1377   Если (IsUniformBufferStaticSlotValid(StaticSlot) && StaticSlot < StaticUniformBuffers.Bindings.Num())
1379     Записывает в BoundBuffer значение StaticUniformBuffers.Bindings[StaticSlot]
1380     Если (BoundBuffer)
1382       Записывает в bIsStatic значение true
1386   Если (BoundBuffer == nullptr && BindIndex < BoundUniformBuffers.Buffers.Num())
1388     Записывает в BoundBuffer значение BoundUniformBuffers.Buffers[BindIndex]
1391   Если (BoundBuffer != nullptr)
1393     Объявляет — const FRHIUniformBufferLayout& Layout = BoundBuffer->GetLayout();
1394     Объявляет — uint32 UniformBufferHash = Layout.GetHash();
1395     Вызывает RHI_VALIDATION_CONTEXT_CHECK(UniformBufferHash == ExpectedLayoutHash, InCmdList, *FString::Printf(TEXT("Shader %s(%s): Invalid layout hash %u for uniform buffer \"%s\" at bind index %d (static: %s). Expecting a buffer called \"%s\", hash %u.)"), Shader->GetShaderName(), FreqName, UniformBufferHash, *Layout.GetDebugName(), BindIndex, bIsStatic ? TEXT("yes") : TEXT("no"), *Shader->GetUniformBufferName(BindIndex), ExpectedLayoutHash))
1398   Иначе
1400     Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, InCmdList, *FString::Printf(TEXT("Shader %s(%s): missing uniform buffer \"%s\" at index %d."), Shader->GetShaderName(), FreqName , *Shader->GetUniformBufferName(BindIndex), BindIndex))
```

<a id="sym-1514437"></a>

## FValidationComputeContext::FValidationComputeContext

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1406 · function

```
FValidationComputeContext::FValidationComputeContext(EType InType)
```

AST · строки 1406–1411

```
1407 Инициализирует — : Type(InType)
1409 Вызывает State.Reset()
1410 Записывает в Tracker значение &State.TrackerInstance
```

<a id="sym-1514438"></a>

## FValidationComputeContext::ValidateDispatch

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1413 · function

```
void FValidationComputeContext::ValidateDispatch()
```

AST · строки 1413–1422

```
1415 Если (State.BoundShader == nullptr)
1417   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A compute PSO has to be set before dispatching a compute shader."))
1418   Завершает вызов без значения
1421 Вызывает ValidateBoundUniformBuffers(State.BoundShader, State.StaticUniformBuffers, State.BoundUniformBuffers, &GetExecutingCommandList())
```

<a id="sym-1514439"></a>

## FValidationComputeContext::FState::Reset

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1424 · function

```
void FValidationComputeContext::FState::Reset()
```

Границы Ctags · строки 1424–1431

```
1426 Вызывает ComputePassName.Reset()
1427 Записывает в BoundShader значение nullptr
1428 Вызывает TrackerInstance.ResetAllUAVState()
1429 Вызывает StaticUniformBuffers.Reset()
1430 Вызывает BoundUniformBuffers.Reset()
```

<a id="sym-1514440"></a>

## FValidationContext::FValidationContext

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1433 · function

```
FValidationContext::FValidationContext(EType InType)
```

AST · строки 1433–1438

```
1434 Инициализирует — : Type(InType)
1436 Вызывает State.Reset()
1437 Записывает в Tracker значение &State.TrackerInstance
```

<a id="sym-1514441"></a>

## FValidationRHI::RHIEndFrame_RenderThread

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1440 · function

```
void FValidationRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 1440–1444

```
1442 Операция — RenderThreadFrameID++
1443 Вызывает RHI->RHIEndFrame_RenderThread(RHICmdList)
```

<a id="sym-1514442"></a>

## FValidationRHI::RHIEndFrame

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1446 · function

```
void FValidationRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

AST · строки 1446–1450

```
1448 Операция — RHIThreadFrameID++
1449 Вызывает RHI->RHIEndFrame(Args)
```

<a id="sym-1514443"></a>

## RHIValidation::GetReasonString_SourceCopyFlagMissing

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1454 · function

```
FString RHIValidation::GetReasonString_SourceCopyFlagMissing(FRHIBuffer * Buffer)
```

AST · строки 1454–1458

```
1456 Возвращает FString::Printf(TEXT("Buffers used as copy source need to be created with BUF_SourceCopy! Resource: \"%s\" (0x%p)."), (Buffer->GetName().GetStringLength() > 0) ? *Buffer->GetName().ToString() : TEXT("Unnamed"), Buffer)
```

<a id="sym-1514444"></a>

## FValidationContext::RHICopyToStagingBuffer

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1461 · function

```
void FValidationContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 InOffset,uint32 InNumBytes)
```

AST · строки 1461–1470

```
1463 Объявляет — using namespace RHIValidation;
1464 Вызывает Tracker->Assert(SourceBufferRHI->GetWholeResourceIdentity(), ERHIAccess::CopySrc)
1465 Если (GRHIValidateBufferSourceCopy)
1467   Вызывает RHI_VALIDATION_CONTEXT_CHECK(EnumHasAnyFlags(SourceBufferRHI->GetUsage(), BUF_SourceCopy), this, *GetReasonString_SourceCopyFlagMissing(SourceBufferRHI))
1469 Вызывает RHIContext->RHICopyToStagingBuffer(SourceBufferRHI, DestinationStagingBufferRHI, InOffset, InNumBytes)
```

<a id="sym-1514445"></a>

## FValidationComputeContext::RHICopyToStagingBuffer

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1472 · function

```
void FValidationComputeContext::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 InOffset,uint32 InNumBytes)
```

AST · строки 1472–1481

```
1474 Объявляет — using namespace RHIValidation;
1475 Вызывает Tracker->Assert(SourceBufferRHI->GetWholeResourceIdentity(), ERHIAccess::CopySrc)
1476 Если (GRHIValidateBufferSourceCopy)
1478   Вызывает RHI_VALIDATION_CONTEXT_CHECK(EnumHasAnyFlags(SourceBufferRHI->GetUsage(), BUF_SourceCopy), this, *GetReasonString_SourceCopyFlagMissing(SourceBufferRHI))
1480 Вызывает RHIContext->RHICopyToStagingBuffer(SourceBufferRHI, DestinationStagingBufferRHI, InOffset, InNumBytes)
```

<a id="sym-1514446"></a>

## FValidationContext::ValidateDispatch

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1483 · function

```
void FValidationContext::ValidateDispatch()
```

AST · строки 1483–1492

```
1485 Если (State.BoundShaders[SF_Compute] == nullptr)
1487   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A compute PSO has to be set before dispatching a compute shader."))
1488   Завершает вызов без значения
1491 Вызывает ValidateBoundUniformBuffers(State.BoundShaders[SF_Compute], State.StaticUniformBuffers, State.BoundUniformBuffers.Get(SF_Compute), &RHIContext->GetExecutingCommandList())
```

<a id="sym-1514447"></a>

## FValidationContext::ValidateDrawing

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1494 · function

```
void FValidationContext::ValidateDrawing()
```

AST · строки 1494–1510

```
1496 Если (!State.bGfxPSOSet)
1498   Вызывает RHI_VALIDATION_CONTEXT_CHECK(false, this, TEXT("A graphics PSO has to be set in order to be able to draw!"))
1499   Завершает вызов без значения
1502 Цикл — for (int32 FrequencyIndex = 0; FrequencyIndex < SF_NumFrequencies; ++FrequencyIndex)
1504   Объявляет — EShaderFrequency Frequency = (EShaderFrequency)FrequencyIndex;
1505   Если (IsValidGraphicsFrequency(Frequency) && State.BoundShaders[Frequency])
1507     Вызывает ValidateBoundUniformBuffers(State.BoundShaders[Frequency], State.StaticUniformBuffers, State.BoundUniformBuffers.Get(Frequency), & GetExecutingCommandList())
```

<a id="sym-1514448"></a>

## FValidationContext::FState::Reset

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1512 · function

```
void FValidationContext::FState::Reset()
```

Границы Ctags · строки 1512–1523

```
1514 Записывает в bInsideBeginRenderPass значение false
1515 Записывает в bGfxPSOSet значение false
1516 Вызывает RenderPassName.Reset()
1517 Вызывает PreviousRenderPassName.Reset()
1518 Вызывает ComputePassName.Reset()
1519 Вызывает FMemory::Memset(BoundShaders, 0)
1520 Вызывает TrackerInstance.ResetAllUAVState()
1521 Вызывает StaticUniformBuffers.Reset()
1522 Вызывает BoundUniformBuffers.Reset()
```

<a id="sym-1514449"></a>

## RHIValidation::FStaticUniformBuffers::Reset

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1527 · function

```
void RHIValidation::FStaticUniformBuffers::Reset()
```

AST · строки 1527–1531

```
1529 Вызывает Bindings.Reset()
1530 Вызывает check(!bInSetPipelineStateCall)
```

<a id="sym-1514450"></a>

## RHIValidation::FStaticUniformBuffers::ValidateSetShaderUniformBuffer

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1533 · function

```
void RHIValidation::FStaticUniformBuffers::ValidateSetShaderUniformBuffer(FRHIUniformBuffer * UniformBuffer)
```

AST · строки 1533–1556

```
1535 Вызывает check(UniformBuffer)
1536 Вызывает UniformBuffer->ValidateLifeTime()
1539 Если (bInSetPipelineStateCall)
1541   Завершает вызов без значения
1544 Объявляет — const FRHIUniformBufferLayout& Layout = UniformBuffer->GetLayout();
1546 Вызывает checkf(EnumHasAnyFlags(Layout.BindingFlags, EUniformBufferBindingFlags::Shader), TEXT("Uniform buffer '%s' does not have the 'Shader' binding flag."), *Layout.GetDebugName())
1548 Если (Layout.StaticSlot < Bindings.Num())
1550   Вызывает check(Layout.BindingFlags == EUniformBufferBindingFlags::StaticAndShader)
1552   Вызывает ensureMsgf(Bindings[Layout.StaticSlot] == nullptr, TEXT("Uniform buffer '%s' was bound statically and is now being bound on a specific RHI shader. Only one binding model should be used at a time."), *Layout.GetDebugName())
```

<a id="sym-1514451"></a>

## RHIValidation::FStageBoundUniformBuffers::FStageBoundUniformBuffers

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1558 · function

```
RHIValidation::FStageBoundUniformBuffers::FStageBoundUniformBuffers()
```

Передаёт управление Buffers.Reserve с аргументами 32. Сам вызов записан как отдельная инструкция.

AST · строки 1558–1561

```
1560 Вызывает Buffers.Reserve(32)
```

<a id="sym-1514452"></a>

## RHIValidation::FStageBoundUniformBuffers::Reset

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1563 · function

```
void RHIValidation::FStageBoundUniformBuffers::Reset()
```

Передаёт управление Buffers.SetNum с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1563–1566

```
1565 Вызывает Buffers.SetNum(0)
```

<a id="sym-1514453"></a>

## RHIValidation::FStageBoundUniformBuffers::Bind

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1568 · function

```
void RHIValidation::FStageBoundUniformBuffers::Bind(uint32 Index,FRHIUniformBuffer * UniformBuffer)
```

AST · строки 1568–1576

```
1570 Если (Index >= (uint32)Buffers.Num())
1572   Вызывает Buffers.AddZeroed(Index + 1 - Buffers.Num())
1575 Записывает в Buffers[Index] значение UniformBuffer
```

<a id="sym-1514454"></a>

## RHIValidation::FBoundUniformBuffers::Reset

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1578 · function

```
void RHIValidation::FBoundUniformBuffers::Reset()
```

AST · строки 1578–1584

```
1580 Перебор — for (FStageBoundUniformBuffers& Stage : StageBindings)
1582   Вызывает Stage.Reset()
```

<a id="sym-1514455"></a>

## RHIValidation::DecayResourceAccess

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1586 · function

```
ERHIAccess RHIValidation::DecayResourceAccess(ERHIAccess AccessMask,ERHIAccess RequiredAccess,bool bAllowUAVOverlap)
```

AST · строки 1586–1627

```
1588 Операция — using T = __underlying_type(ERHIAccess);
1589 Вызывает checkf(RequiredAccess == ERHIAccess::SRVGraphics || (T(RequiredAccess) & (T(RequiredAccess) - 1)) == 0, TEXT("Only one required access bit may be set at once."))
1591 Если (EnumHasAnyFlags(RequiredAccess, ERHIAccess::UAVMask | ERHIAccess::BVHWrite))
1595   Возвращает !bAllowUAVOverlap ? ERHIAccess::None : AccessMask
1599 Если (EnumHasAnyFlags(RequiredAccess, ERHIAccess::DSVWrite))
1601   Объявляет — constexpr ERHIAccess CompatibleStates = ERHIAccess::DSVRead | ERHIAccess::DSVWrite;
1605   Возвращает AccessMask & CompatibleStates
1607 Если (EnumHasAnyFlags(RequiredAccess, ERHIAccess::DSVRead))
1609   Объявляет — constexpr ERHIAccess CompatibleStates = ERHIAccess::DSVRead | ERHIAccess::DSVWrite | ERHIAccess::SRVGraphics | ERHIAccess::SRVCompute | ERHIAccess::CopySrc;
1616   Возвращает AccessMask & CompatibleStates
1619 Если (EnumHasAnyFlags(RequiredAccess, ERHIAccess::WritableMask))
1622   Возвращает RequiredAccess
1626 Возвращает AccessMask
```

<a id="sym-1514456"></a>

## RHIValidation::GetResourceDebugName

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1650 · function

```
FString RHIValidation::GetResourceDebugName(FResource const * Resource,FSubresourceIndex const & SubresourceIndex)
```

AST · строки 1650–1675

```
1652 Объявляет — const TCHAR* DebugName = Resource->GetDebugName();
1653 Если (!DebugName)
1655   Записывает в DebugName значение TEXT("Unnamed")
1658 Если (SubresourceIndex.IsWholeResource())
1660   Возвращает FString::Printf( TEXT("\"%s\" (0x%p) (Whole Resource)"), DebugName, Resource)
1665 Иначе
1667   Возвращает FString::Printf( TEXT("\"%s\" (0x%p) (Mip %d, Slice %d, Plane %d)"), DebugName, Resource, SubresourceIndex.MipIndex, SubresourceIndex.ArraySlice, SubresourceIndex.PlaneIndex)
```

<a id="sym-1514457"></a>

## RHIValidation::GetReasonString_MissingBarrier

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1677 · function

```
FString RHIValidation::GetReasonString_MissingBarrier(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentState,const FState & RequiredState)
```

AST с фрагментами · строки 1677–1697

```
1682 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
1683 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to access resource %s from a hardware unit it is not currently accessible from. A resource transition is required.\n\n") TEXT("    --- Allowed access states for this resource are: %s\n") TEXT("    --- Required access states are:                  %s\n") TEXT("    --- Allowed pipelines for this resource are:     %s\n") TEXT("    --- Required pipelines are:                      %s\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(CurrentState.Access), *GetRHIAccessName(RequiredState.Access), *GetRHIPipelineName(CurrentState.Pipelines), *GetRHIPipelineName(RequiredState.Pipelines))
```

<a id="sym-1514458"></a>

## RHIValidation::GetReasonString_IncorrectSetTrackedAccess

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1699 · function

```
FString RHIValidation::GetReasonString_IncorrectSetTrackedAccess(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentState,const FState & TrackedState)
```

AST с фрагментами · строки 1699–1719

```
1704 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
1705 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to assign resource %s a tracked access that does not match its validation tracked access.\n\n") TEXT("    --- Actual access states:                    %s\n") TEXT("    --- Actual pipelines:                        %s\n") TEXT("    --- Assigned access states:                  %s\n") TEXT("    --- Assigned pipelines:                      %s\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(CurrentState.Access), *GetRHIPipelineName(CurrentState.Pipelines), *GetRHIAccessName(TrackedState.Access), *GetRHIPipelineName(TrackedState.Pipelines))
```

<a id="sym-1514459"></a>

## RHIValidation::GetReasonString_IncorrectGetTrackedAccess

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1721 · function

```
FString RHIValidation::GetReasonString_IncorrectGetTrackedAccess(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentState,const FState & TrackedState)
```

AST с фрагментами · строки 1721–1741

```
1726 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
1727 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to resolve ERHIAccess::Unknown for resource %s but its tracked access that does match its validation tracked access.\n\n") TEXT("    --- Validation actual access states:        %s\n") TEXT("    --- Validation actual pipelines:            %s\n") TEXT("    --- Tracked access states:                  %s\n") TEXT("    --- Tracked pipelines:                      %s\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(CurrentState.Access), *GetRHIPipelineName(CurrentState.Pipelines), *GetRHIAccessName(TrackedState.Access), *GetRHIPipelineName(TrackedState.Pipelines))
```

<a id="sym-1514460"></a>

## RHIValidation::ResolveAndFormatCallstack

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1743 · function

```
FString RHIValidation::ResolveAndFormatCallstack(uint64 * Trace)
```

AST · строки 1743–1779

```
1745 Объявляет — FString Callstack;
1746 Объявляет — ANSICHAR Buffer[1024];
1748 Цикл — for (uint32 Idx = IgnoreStackCount; Idx < NumStackFrames; Idx++)
1750   Записывает в Buffer[0] значение '\0'
1751   Объявляет — const ANSICHAR* TrimmedBuffer = Buffer;
1754   Объявляет — const bool bFoundSymbol = FPlatformStackWalk::ProgramCounterToHumanReadableString( Idx, Trace[Idx], Buffer, sizeof(Buffer) );
1761   Если (bFoundSymbol)
1764     Объявляет — const ANSICHAR* BufferAfterModuleAndAddress = FCStringAnsi::Strstr(Buffer, "!");
1765     Если (BufferAfterModuleAndAddress)
1767       Записывает в TrimmedBuffer значение BufferAfterModuleAndAddress + 1
1771   Если (FCStringAnsi::Strstr(Buffer, "UnknownFunction") == nullptr)
1774     Обновляет Callstack операцией += с FString(TrimmedBuffer) + TEXT("\r\n")
1778 Возвращает Callstack
```

<a id="sym-1514461"></a>

## RHIValidation::GetReasonString_BeginBacktrace

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1782 · function

```
FString RHIValidation::GetReasonString_BeginBacktrace(void * CreateTrace,void * BeginTrace)
```

AST с фрагментами · строки 1782–1810

```
1784 Если (CreateTrace || BeginTrace)
1786   Если (GRHIValidationPrintHumanReadableCallStack)
1788     Возвращает FString::Printf( TEXT("    --- Callstack backtraces for the transition which has not been completed:\n") TEXT("        RHICreateTransition: %s\n") TEXT("        RHIBeginTransitions: %s\n"), *ResolveAndFormatCallstack((uint64*)CreateTrace), *ResolveAndFormatCallstack((uint64*)BeginTrace))
1796   Иначе
1798     Возвращает FString::Printf( TEXT("    --- Callstack backtraces for the transition which has not been completed (resolve in the Watch window):\n") TEXT("        RHICreateTransition: (void**)0x%p,32\n") TEXT("        RHIBeginTransitions: (void**)0x%p,32\n"), CreateTrace, BeginTrace)
1806 Иначе
1808   Возвращает BARRIER_TRACKER_LOG_ENABLE_TRANSITION_BACKTRACE
```

<a id="sym-1514462"></a>

## RHIValidation::GetReasonString_Backtrace

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1812 · function

```
FString RHIValidation::GetReasonString_Backtrace(const TCHAR * OperationPrefix,const TCHAR * TracePrefix,void * Trace)
```

AST с фрагментами · строки 1812–1840

```
1814 Если (Trace)
1816   Если (GRHIValidationPrintHumanReadableCallStack)
1818     Возвращает FString::Printf( TEXT("    --- Callstack backtrace for %s operation:\n") TEXT("        %s: %s\n"), OperationPrefix, TracePrefix, *ResolveAndFormatCallstack((uint64*)Trace))
1825   Иначе
1827     Возвращает FString::Printf( TEXT("    --- Callstack backtrace for %s operation (resolve in the Watch window):\n") TEXT("        %s: (void**)0x%p,32\n"), OperationPrefix, TracePrefix, Trace)
1836 Иначе
1838   Возвращает FString(BARRIER_TRACKER_LOG_ENABLE_TRANSITION_BACKTRACE)
```

<a id="sym-1514463"></a>

## RHIValidation::GetReasonString_DuplicateBackTrace

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1842 · function

```
FString RHIValidation::GetReasonString_DuplicateBackTrace(void * PreviousTrace,void * CurrentTrace)
```

AST · строки 1842–1854

```
1844 Если (PreviousTrace || CurrentTrace)
1846   Возвращает GetReasonString_Backtrace(TEXT("previous"), TEXT("RHICreateTransition"), PreviousTrace) + GetReasonString_Backtrace(TEXT("current"), TEXT("RHICreateTransition"), CurrentTrace)
1850 Иначе
1852   Возвращает BARRIER_TRACKER_LOG_ENABLE_TRANSITION_BACKTRACE
```

<a id="sym-1514464"></a>

## RHIValidation::GetReasonString_AccessDuringTransition

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1856 · function

```
FString RHIValidation::GetReasonString_AccessDuringTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & PendingState,const FState & AttemptedState,void * CreateTrace,void * BeginTrace)
```

AST с фрагментами · строки 1856–1879

```
1862 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
1863 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to access resource %s whilst an asynchronous resource transition is in progress. A call to RHIEndTransitions() must be made before the resource can be accessed again.\n\n") TEXT("    --- Pending access states for this resource are: %s\n") TEXT("    --- Attempted access states are:                 %s\n") TEXT("    --- Pending pipelines for this resource are:     %s\n") TEXT("    --- Attempted pipelines are:                     %s\n") TEXT("%s") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(PendingState.Access), *GetRHIAccessName(AttemptedState.Access), *GetRHIPipelineName(PendingState.Pipelines), *GetRHIPipelineName(AttemptedState.Pipelines), *GetReasonString_BeginBacktrace(CreateTrace, BeginTrace))
```

<a id="sym-1514465"></a>

## RHIValidation::GetReasonString_TransitionWithoutAcquire

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1881 · function

```
FString RHIValidation::GetReasonString_TransitionWithoutAcquire(FResource * Resource)
```

AST с фрагментами · строки 1881–1890

```
1883 Объявляет — FString DebugName = GetResourceDebugName(Resource, {});
1884 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted a resource transition for transient resource %s without acquiring it. Transient resources must be acquired before any transitions are begun and discarded after all transitions are complete.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName)
```

<a id="sym-1514466"></a>

## RHIValidation::GetReasonString_AcquireNonTransient

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1892 · function

```
FString RHIValidation::GetReasonString_AcquireNonTransient(FResource * Resource)
```

AST с фрагментами · строки 1892–1901

```
1894 Объявляет — FString DebugName = GetResourceDebugName(Resource, {});
1895 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to acquire non-transient resource %s. Only transient resources may be acquired with the transient aliasing API.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName)
```

<a id="sym-1514467"></a>

## RHIValidation::GetReasonString_DiscardNonTransient

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1903 · function

```
FString RHIValidation::GetReasonString_DiscardNonTransient(FResource * Resource)
```

AST с фрагментами · строки 1903–1912

```
1905 Объявляет — FString DebugName = GetResourceDebugName(Resource, {});
1906 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to discard non-transient resource %s. Only transient resources may be discarded with the transient aliasing API.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName)
```

<a id="sym-1514468"></a>

## RHIValidation::GetReasonString_AliasingOverlapNonDiscarded

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1914 · function

```
FString RHIValidation::GetReasonString_AliasingOverlapNonDiscarded(FResource * ResourceBefore,FResource * ResourceAfter,void * CreateTrace)
```

AST с фрагментами · строки 1914–1928

```
1916 Объявляет — FString DebugNameBefore = GetResourceDebugName(ResourceBefore, {});
1917 Объявляет — FString DebugNameAfter = GetResourceDebugName(ResourceAfter, {});
1918 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to overlap resource %s (before) with resource %s (after), but %s (before) has not been discarded.\n") TEXT("%s") BARRIER_TRACKER_LOG_SUFFIX, *DebugNameAfter, *DebugNameBefore, *DebugNameAfter, *DebugNameBefore, *GetReasonString_Backtrace(TEXT("acquire"), TEXT("RHICreateTransition"), CreateTrace))
```

<a id="sym-1514469"></a>

## RHIValidation::GetReasonString_AliasingOverlapNonTransient

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1930 · function

```
FString RHIValidation::GetReasonString_AliasingOverlapNonTransient(FResource * ResourceBefore,FResource * ResourceAfter)
```

AST с фрагментами · строки 1930–1941

```
1932 Объявляет — FString DebugNameBefore = GetResourceDebugName(ResourceBefore, {});
1933 Объявляет — FString DebugNameAfter = GetResourceDebugName(ResourceAfter, {});
1934 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to overlap non-transient resource %s when acquiring resource %s. Only transient resources may be used in an aliasing overlap operation.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugNameBefore, *DebugNameBefore, *DebugNameAfter)
```

<a id="sym-1514470"></a>

## RHIValidation::GetReasonString_DuplicateAcquireTransient

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1943 · function

```
FString RHIValidation::GetReasonString_DuplicateAcquireTransient(FResource * Resource,void * PreviousAcquireTrace,void * CurrentAcquireTrace)
```

AST с фрагментами · строки 1943–1954

```
1945 Объявляет — FString DebugName = GetResourceDebugName(Resource, {});
1946 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Mismatched acquire of transient resource %s. A transient resource may only be acquired once in its lifetime.\n") TEXT("%s") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetReasonString_DuplicateBackTrace(PreviousAcquireTrace, CurrentAcquireTrace))
```

<a id="sym-1514471"></a>

## RHIValidation::GetReasonString_DiscardWithoutAcquireTransient

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1956 · function

```
FString RHIValidation::GetReasonString_DiscardWithoutAcquireTransient(FResource * Resource,void * DiscardTrace)
```

AST с фрагментами · строки 1956–1967

```
1958 Объявляет — FString DebugName = GetResourceDebugName(Resource, {});
1959 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to discard transient resource %s, but it was never acquired.\n") TEXT("%s") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetReasonString_Backtrace(TEXT("discard"), TEXT("RHICreateTransition"), DiscardTrace))
```

<a id="sym-1514472"></a>

## RHIValidation::GetReasonString_AlreadyDiscarded

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1969 · function

```
FString RHIValidation::GetReasonString_AlreadyDiscarded(FResource * Resource,void * DiscardTrace)
```

AST с фрагментами · строки 1969–1980

```
1971 Объявляет — FString DebugName = GetResourceDebugName(Resource, {});
1972 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to transition transient resource %s to ERHIAccess::Discard, but it has already been discarded.\n") TEXT("%s") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetReasonString_Backtrace(TEXT("discard"), TEXT("RHICreateTransition"), DiscardTrace))
```

<a id="sym-1514473"></a>

## RHIValidation::GetReasonString_DuplicateBeginTransition

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 1982 · function

```
FString RHIValidation::GetReasonString_DuplicateBeginTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & PendingState,const FState & TargetState,void * CreateTrace,void * BeginTrace)
```

AST с фрагментами · строки 1982–2005

```
1988 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
1989 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to begin a resource transition for resource %s whilst a previous asynchronous resource transition is already in progress. A call to RHIEndTransitions() must be made before the resource can be transitioned again.\n\n") TEXT("    --- Pending access states for this resource are:              %s\n") TEXT("    --- Attempted access states for the duplicate transition are: %s\n") TEXT("    --- Pending pipelines for this resource are:                  %s\n") TEXT("    --- Attempted pipelines for the duplicate transition are:     %s\n") TEXT("%s") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(PendingState.Access), *GetRHIAccessName(TargetState.Access), *GetRHIPipelineName(PendingState.Pipelines), *GetRHIPipelineName(TargetState.Pipelines), *GetReasonString_BeginBacktrace(CreateTrace, BeginTrace))
```

<a id="sym-1514474"></a>

## RHIValidation::GetReasonString_WrongPipeline

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2007 · function

```
FString RHIValidation::GetReasonString_WrongPipeline(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & ActualCurrentState,const FState & CurrentStateFromRHI)
```

AST с фрагментами · строки 2007–2026

```
2012 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2013 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to begin a resource transition for resource %s on the wrong pipeline(s) (\"%s\"). The resource is currently accessible on the \"%s\" pipeline(s).\n\n") TEXT("    --- Current access states for this resource are: %s\n") TEXT("    --- Attempted access states are:                 %s\n\n") TEXT("    --- Ensure that resource transitions are issued on the correct pipeline.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIPipelineName(CurrentStateFromRHI.Pipelines), *GetRHIPipelineName(ActualCurrentState.Pipelines), *GetRHIAccessName(ActualCurrentState.Access), *GetRHIAccessName(CurrentStateFromRHI.Access))
```

<a id="sym-1514475"></a>

## RHIValidation::GetReasonString_IncorrectFencing

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2028 · function

```
FString RHIValidation::GetReasonString_IncorrectFencing(FResource * Resource,FSubresourceIndex const & SubresourceIndex,ERHIPipeline SrcPipelineSkipped,ERHIPipeline DstPipeline)
```

AST с фрагментами · строки 2028–2048

```
2033 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2034 Объявляет — FString SrcPipelineName = *GetRHIPipelineName(SrcPipelineSkipped);
2035 Объявляет — FString DstPipelineName = *GetRHIPipelineName(DstPipeline);
2036 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attemped to begin a resource transition for resource %s on the %s pipeline but skipping the transition on the %s pipeline (which is allowed with the NoFence flag), however no external\n") TEXT("fence was issued between these two pipelines between this begin transition and the last end transition call on the %s pipeline. You must insert a manual fence from '%s' to '%s'.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *DstPipelineName, *SrcPipelineName, *SrcPipelineName, *SrcPipelineName, *DstPipelineName)
```

<a id="sym-1514476"></a>

## RHIValidation::GetReasonString_IncorrectPreviousExplicitState

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2050 · function

```
FString RHIValidation::GetReasonString_IncorrectPreviousExplicitState(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentState,const FState & CurrentStateFromRHI)
```

AST с фрагментами · строки 2050–2070

```
2055 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2056 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("The explicit previous state \"%s\" does not match the tracked current state \"%s\" for the resource %s.\n") TEXT("    --- Allowed pipelines for this resource are:                           %s\n") TEXT("    --- Previous pipelines passed as part of the resource transition were: %s\n\n") TEXT("    --- The best solution is to correct the explicit previous state passed for the resource in the call to RHICreateTransition().\n") TEXT("    --- Alternatively, use ERHIAccess::Unknown if the actual previous state cannot be determined. Unknown previous resource states have a performance impact so should be avoided if possible.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *GetRHIAccessName(CurrentStateFromRHI.Access), *GetRHIAccessName(CurrentState.Access), *DebugName, *GetRHIPipelineName(CurrentState.Pipelines), *GetRHIPipelineName(CurrentStateFromRHI.Pipelines))
```

<a id="sym-1514477"></a>

## RHIValidation::GetReasonString_IncorrectPreviousTrackedState

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2072 · function

```
FString RHIValidation::GetReasonString_IncorrectPreviousTrackedState(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentState,ERHIPipeline PipelineFromRHI)
```

AST с фрагментами · строки 2072–2093

```
2077 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2078 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("The tracked previous state \"%s\" does not match the tracked current state \"%s\" for the resource %s.\n") TEXT("    --- Allowed pipelines for this resource are:                           %s\n") TEXT("    --- Previous pipelines passed as part of the resource transition were: %s\n\n") TEXT("    --- The previous state was pulled from the last call to RHICmdList.SetTrackedAccess due to the use of ERHIAccess::Unknown. If this doesn't match the expected state, be sure to update the \n") TEXT("    --- tracked state after using manual low - level transitions. It is highly recommended to coalesce all subresources into the same state before relying on tracked previous states with \n") TEXT("    --- ERHIAccess::Unknown. RHICmdList.SetTrackedAccess applies to whole resources.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *GetRHIAccessName(Resource->GetTrackedState().Access), *GetRHIAccessName(CurrentState.Access), *DebugName, *GetRHIPipelineName(CurrentState.Pipelines), *GetRHIPipelineName(PipelineFromRHI))
```

<a id="sym-1514478"></a>

## RHIValidation::GetReasonString_MismatchedEndTransition

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2095 · function

```
FString RHIValidation::GetReasonString_MismatchedEndTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & TargetState,const FState & TargetStateFromRHI)
```

AST с фрагментами · строки 2095–2112

```
2100 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2101 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("The expected target state \"%s\" on pipe \"%s\" in end transition does not match the tracked target state \"%s\" on pipe \"%s\" for the resource %s.\n") TEXT("    --- The call to EndTransition() is mismatched with the another BeginTransition() with different states.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *GetRHIAccessName(TargetStateFromRHI.Access), *GetRHIPipelineName(TargetState.Pipelines), *GetRHIAccessName(TargetState.Access), *GetRHIPipelineName(TargetStateFromRHI.Pipelines), *DebugName)
```

<a id="sym-1514479"></a>

## RHIValidation::GetReasonString_UnnecessaryTransition

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2114 · function

```
FString RHIValidation::GetReasonString_UnnecessaryTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentState)
```

AST с фрагментами · строки 2114–2129

```
2118 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2119 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to begin a resource transition for the resource %s to the \"%s\" state on the \"%s\" pipe, but the resource is already in this state. The resource transition is unnecessary.\n") TEXT("    --- This is not fatal, but does have an effect on CPU and GPU performance. Consider refactoring rendering code to avoid unnecessary resource transitions.\n") TEXT("    --- RenderGraph (RDG) is capable of handling resource transitions automatically.\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(CurrentState.Access), *GetRHIPipelineName(CurrentState.Pipelines))
```

<a id="sym-1514480"></a>

## RHIValidation::GetReasonString_MismatchedAllUAVsOverlapCall

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2131 · function

```
FString RHIValidation::GetReasonString_MismatchedAllUAVsOverlapCall(bool bAllow)
```

AST с фрагментами · строки 2131–2140

```
2133 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_REASON("UAV overlap mismatch") TEXT("Mismatched call to %sUAVOverlap.\n\n") TEXT("    --- Ensure all calls to RHICmdList.BeginUAVOverlap() are paired with a call to RHICmdList.EndUAVOverlap().\n") BARRIER_TRACKER_LOG_SUFFIX, bAllow ? TEXT("Begin") : TEXT("End") )
```

<a id="sym-1514481"></a>

## RHIValidation::GetReasonString_MismatchedExplicitUAVOverlapCall

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2142 · function

```
FString RHIValidation::GetReasonString_MismatchedExplicitUAVOverlapCall(FResource * Resource,FSubresourceIndex const & SubresourceIndex,bool bAllow)
```

AST с фрагментами · строки 2142–2155

```
2146 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2147 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_REASON("UAV overlap mismatch") TEXT("Mismatched call to %sUAVOverlap(FRHIUnorderedAccessView*) for the resource %s.\n\n") TEXT("    --- Ensure all calls to RHICmdList.BeginUAVOverlap() are paired with a call to RHICmdList.EndUAVOverlap().\n") BARRIER_TRACKER_LOG_SUFFIX, bAllow ? TEXT("Begin") : TEXT("End"), *DebugName )
```

<a id="sym-1514482"></a>

## RHIValidation::GetReasonString_UAVOverlap

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2157 · function

```
FString RHIValidation::GetReasonString_UAVOverlap(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentState,const FState & RequiredState)
```

AST с фрагментами · строки 2157–2176

```
2161 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2162 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to access resource %s which was previously used with overlapping UAV access, but has not been transitioned since UAV overlap was disabled. A resource transition is required.\n\n") TEXT("    --- Allowed access states for this resource are: %s\n") TEXT("    --- Required access states are:                  %s\n") TEXT("    --- Allowed pipelines for this resource are:     %s\n") TEXT("    --- Required pipelines are:                      %s\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(CurrentState.Access), *GetRHIAccessName(RequiredState.Access), *GetRHIPipelineName(CurrentState.Pipelines), *GetRHIPipelineName(RequiredState.Pipelines))
```

<a id="sym-1514483"></a>

## RHIValidation::GetReasonString_IgnoreAfterStateAllPipes

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2178 · function

```
FString RHIValidation::GetReasonString_IgnoreAfterStateAllPipes(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & PendingState,const FState & TargetState)
```

AST с фрагментами · строки 2178–2198

```
2183 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2184 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to begin a resource transition for resource %s on All pipes. Transition with EResourceTransitionFlags::IgnoreAfterState on All pipes are not supported.\n\n") TEXT("    --- Pending access states for this resource are:              %s\n") TEXT("    --- Attempted access states for the current transition are: %s\n") TEXT("    --- Pending pipelines for this resource are:                  %s\n") TEXT("    --- Attempted pipelines for the current transition are:     %s\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(PendingState.Access), *GetRHIAccessName(TargetState.Access), *GetRHIPipelineName(PendingState.Pipelines), *GetRHIPipelineName(TargetState.Pipelines))
```

<a id="sym-1514484"></a>

## RHIValidation::GetReasonString_MismatchedIgnoreAfterState

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2200 · function

```
FString RHIValidation::GetReasonString_MismatchedIgnoreAfterState(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & PendingState,const FState & TargetState)
```

AST с фрагментами · строки 2200–2220

```
2205 Объявляет — FString DebugName = GetResourceDebugName(Resource, SubresourceIndex);
2206 Возвращает FString::Printf( BARRIER_TRACKER_LOG_PREFIX_RESNAME TEXT("Attempted to begin a resource transition for resource %s whilst not having the flag EResourceTransitionFlags::IgnoreAfterState matching the previous transiton. Transition with EResourceTransitionFlags::IgnoreAfterState always needs to be done in pairs.\n\n") TEXT("    --- Pending access states for this resource are:              %s\n") TEXT("    --- Attempted access states for the current transition are: %s\n") TEXT("    --- Pending pipelines for this resource are:                  %s\n") TEXT("    --- Attempted pipelines for the current transition are:     %s\n") BARRIER_TRACKER_LOG_SUFFIX, *DebugName, *DebugName, *GetRHIAccessName(PendingState.Access), *GetRHIAccessName(TargetState.Access), *GetRHIPipelineName(PendingState.Pipelines), *GetRHIPipelineName(TargetState.Pipelines))
```

<a id="sym-1514485"></a>

## RHIValidation::Log

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2222 · function

```
void * RHIValidation::Log(FResource * Resource,FSubresourceIndex const & SubresourceIndex,void * CreateTrace,const TCHAR * TracePrefix,const TCHAR * Type,const TCHAR * LogStr)
```

AST · строки 2222–2276

```
2224 Объявляет — void* Trace = CaptureBacktrace();
2226 Объявляет — FString BreadcrumbMessage = GetBreadcrumbPath();
2228 Если (CreateTrace)
2230   Если (GRHIValidationPrintHumanReadableCallStack)
2232     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("\n%s: Type: %s, %s, \nCreateTrace: %s\n, %sTrace: %s\n, %s\n"), *GetResourceDebugName(Resource, SubresourceIndex), Type, LogStr, *ResolveAndFormatCallstack((uint64*)CreateTrace), TracePrefix, *ResolveAndFormatCallstack((uint64*)Trace), *BreadcrumbMessage)
2241   Иначе
2243     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("\n%s: Type: %s, %s, CreateTrace: 0x%p, %sTrace: 0x%p, %s\n"), *GetResourceDebugName(Resource, SubresourceIndex), Type, LogStr, CreateTrace, TracePrefix, Trace, *BreadcrumbMessage)
2253 Иначе
2255   Если (GRHIValidationPrintHumanReadableCallStack)
2257     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("\n%s: Type: %s, %s, \nTrace: %s\n, %s\n"), *GetResourceDebugName(Resource, SubresourceIndex), Type, LogStr, *ResolveAndFormatCallstack((uint64*)Trace), *BreadcrumbMessage)
2264   Иначе
2266     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("\n%s: Type: %s, %s, Trace: 0x%p, %s\n"), *GetResourceDebugName(Resource, SubresourceIndex), Type, LogStr, Trace, *BreadcrumbMessage)
2275 Возвращает Trace
```

<a id="sym-1514486"></a>

## RHIValidation::FTransientState::Acquire

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2278 · function

```
void RHIValidation::FTransientState::Acquire(FResource * Resource,void * CreateTrace,ERHIPipeline ExecutingPipeline)
```

AST · строки 2278–2295

```
2280 Вызывает RHI_VALIDATION_CHECK(bTransient, *GetReasonString_AcquireNonTransient(Resource))
2281 Вызывает RHI_VALIDATION_CHECK(Status == EStatus::None, *GetReasonString_DuplicateAcquireTransient(Resource, AcquireBacktrace, CreateTrace))
2282 Записывает в Status значение EStatus::Acquired
2284 Если (!AcquireBacktrace)
2286   Записывает в AcquireBacktrace значение CreateTrace
2289 Записывает в NumAcquiredSubresources значение Resource->GetNumSubresources() * GetRHIPipelineCount()
2291 Если (Resource->LoggingMode != ELoggingMode::None)
2293   Вызывает Log(Resource, {}, CreateTrace, TEXT("Acquire"), TEXT("Acquire"), *FString::Printf(TEXT("Transient Acquire, Executing Pipeline : %s"), *GetRHIPipelineName(ExecutingPipeline)))
```

<a id="sym-1514487"></a>

## RHIValidation::FTransientState::Discard

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2297 · function

```
void RHIValidation::FTransientState::Discard(FResource * Resource,void * CreateTrace,ERHIPipeline DiscardPipelines,ERHIPipeline ExecutingPipeline)
```

AST · строки 2297–2317

```
2299 Вызывает RHI_VALIDATION_CHECK(bTransient, *GetReasonString_DiscardNonTransient(Resource))
2300 Вызывает RHI_VALIDATION_CHECK(Status != EStatus::None, *GetReasonString_DiscardWithoutAcquireTransient(Resource, CreateTrace))
2301 Вызывает RHI_VALIDATION_CHECK(Status != EStatus::Discarded, *GetReasonString_AlreadyDiscarded(Resource, CreateTrace))
2304 Объявляет — const uint32 NumDerefs = DiscardPipelines == ERHIPipeline::All ? 1 : 2;
2306 Обновляет NumAcquiredSubresources операцией -= с NumDerefs
2308 Если (NumAcquiredSubresources == 0)
2310   Записывает в Status значение EStatus::Discarded
2312   Если (Resource->LoggingMode != ELoggingMode::None)
2314     Вызывает Log(Resource, {}, CreateTrace, TEXT("Discard"), TEXT("Discard"), *FString::Printf(TEXT("Transient Discard, Executing Pipeline : %s"), *GetRHIPipelineName(ExecutingPipeline)) )
```

<a id="sym-1514488"></a>

## RHIValidation::FTransientState::AliasingOverlap

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2319 · function

```
void RHIValidation::FTransientState::AliasingOverlap(FResource * ResourceBefore,FResource * ResourceAfter,void * CreateTrace)
```

AST · строки 2319–2337

```
2321 Объявляет — FTransientState& TransientStateBefore = ResourceBefore->TransientState;
2322 Объявляет — FTransientState& TransientStateAfter = ResourceAfter->TransientState;
2325 Вызывает RHI_VALIDATION_CHECK(TransientStateBefore.bTransient, *GetReasonString_AliasingOverlapNonTransient(ResourceBefore, ResourceAfter))
2326 Вызывает RHI_VALIDATION_CHECK(TransientStateBefore.IsDiscarded(), *GetReasonString_AliasingOverlapNonDiscarded(ResourceBefore, ResourceAfter, CreateTrace))
2328 Если (ResourceBefore->LoggingMode != ELoggingMode::None)
2330   Вызывает Log(ResourceBefore, {}, CreateTrace, TEXT("AliasingOverlap"), TEXT("AliasingOverlap"), TEXT("Aliasing Overlap (Before)"))
2333 Если (ResourceAfter->LoggingMode != ELoggingMode::None)
2335   Вызывает Log(ResourceAfter, {}, CreateTrace, TEXT("AliasingOverlap"), TEXT("AliasingOverlap"), TEXT("Aliasing Overlap (After)"))
```

<a id="sym-1514489"></a>

## RHIValidation::FResource::SetDebugName

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2339 · function

```
void RHIValidation::FResource::SetDebugName(const TCHAR * Name,const TCHAR * Suffix)
```

AST · строки 2339–2363

```
2341 Записывает в DebugName значение Suffix ? FString::Printf(TEXT("%s%s"), Name, Suffix) : Name
2345 Если (LoggingMode != ELoggingMode::Manual)
2349   Если (Name)
2351     Перебор — for (FString const& Str : GetAutoLogResourceNames())
2353       Если (FCString::Stricmp(Name, *Str) == 0)
2355         Записывает в LoggingMode значение ELoggingMode::Automatic
2356         Завершает вызов без значения
2361   Записывает в LoggingMode значение ELoggingMode::None
```

<a id="sym-1514490"></a>

## RHIValidation::FResource::InitTransient

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2365 · function

```
void RHIValidation::FResource::InitTransient(const TCHAR * InDebugName)
```

AST · строки 2365–2380

```
2367 Вызывает check(TransientState.bTransient && TransientState.Status != FTransientState::EStatus::Acquired)
2368 Записывает в TransientState.Status значение FTransientState::EStatus::None
2369 Записывает в DebugName значение InDebugName
2371 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
2373   Объявляет — auto& State = WholeResourceState.States[Pipeline];
2375   Записывает в State.Current.Access значение ERHIAccess::Discard
2376   Записывает в State.Current.Pipelines значение Pipeline
2377   Записывает в State.Previous значение State.Current
2379 Вызывает SubresourceStates.Reset()
```

<a id="sym-1514491"></a>

## RHIValidation::FResource::InitBarrierTracking

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2382 · function

```
void RHIValidation::FResource::InitBarrierTracking(int32 InNumMips,int32 InNumArraySlices,int32 InNumPlanes,ERHIAccess InResourceState,const TCHAR * InDebugName)
```

AST · строки 2382–2406

```
2384 Вызывает checkSlow(InNumMips > 0 && InNumArraySlices > 0 && InNumPlanes > 0)
2385 Вызывает check(InResourceState != ERHIAccess::Unknown)
2387 Записывает в NumMips значение InNumMips
2388 Записывает в NumArraySlices значение InNumArraySlices
2389 Записывает в NumPlanes значение InNumPlanes
2390 Записывает в TransientState значение FTransientState(InResourceState)
2391 Записывает в TrackedState значение FState(InResourceState, ERHIPipeline::None)
2393 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
2395   Объявляет — auto& State = WholeResourceState.States[Pipeline];
2397   Записывает в State.Current.Access значение InResourceState
2398   Записывает в State.Current.Pipelines значение Pipeline
2399   Записывает в State.Previous значение State.Current
2402 Если (InDebugName != nullptr)
2404   Вызывает SetDebugName(InDebugName)
```

<a id="sym-1514492"></a>

## RHIValidation::FSubresourceState::BeginTransition

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2408 · function

```
void RHIValidation::FSubresourceState::BeginTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentStateFromRHI,const FState & InTargetState,EResourceTransitionFlags NewFlags,ERHITransitionCreateFlags CreateFlags,ERHIPipeline ExecutingPipeline,const TRHIPipelineArray<uint64> & PipelineMaxAwaitedFenceValues,void * CreateTrace)
```

AST с фрагментами · строки 2408–2542

```
2410 Объявляет — FPipelineState& State = States[ExecutingPipeline];
2412 Объявляет — FState TargetState = InTargetState;
2414 Если (TargetState.Access == ERHIAccess::Unknown)
2416   Записывает в TargetState.Access значение Resource->GetTrackedState().Access
2419 Объявляет — void* BeginTrace = nullptr;
2420 Если (Resource->LoggingMode != ELoggingMode::None #if LOG_UNNAMED_RESOURCES || Resource->GetDebugName() == nullptr #endif )
2426   Объявляет — const TCHAR* PulledFromTracked = TEXT("");
2428   Если (InTargetState.Access == ERHIAccess::Unknown)
2430     Записывает в PulledFromTracked значение TEXT(" (Pulled From SetTrackedAccess)")
2433   Записывает в BeginTrace значение Log(Resource, SubresourceIndex, CreateTrace, TEXT("Begin"), TEXT("BeginTransition"), *FString::Printf(TEXT("Current: (%s) -> Before(%s) New: (%s)%s, Flags: %s, Executing Pipeline: %s"), *State.Current.ToString(), *CurrentStateFromRHI.ToString(), *TargetState.ToString(), PulledFromTracked, *GetResourceTransitionFlagsName(NewFlags), *GetRHIPipelineName(ExecutingPipeline) ))
2443 Если (CurrentStateFromRHI.Access == ERHIAccess::Unknown)
2445   Вызывает RHI_VALIDATION_CHECK(Resource->GetTrackedState().Access == State.Previous.Access, *GetReasonString_IncorrectGetTrackedAccess(Resource, SubresourceIndex, State.Previous, Resource->GetTrackedState()))
2448 Если (Resource->TransientState.bTransient)
2450   Вызывает RHI_VALIDATION_CHECK(Resource->TransientState.IsAcquired(), *GetReasonString_TransitionWithoutAcquire(Resource))
2452   Если (EnumHasAnyFlags(TargetState.Access, ERHIAccess::Discard))
2454     Вызывает Resource->TransientState.Discard(Resource, CreateTrace, CurrentStateFromRHI.Pipelines, ExecutingPipeline)
2459 Если (EnumHasAnyFlags(CreateFlags, ERHITransitionCreateFlags::NoFence))
2461   Перебор — for (ERHIPipeline AlreadyFencedPipeline : MakeFlagsRange(State.Previous.Pipelines & ~CurrentStateFromRHI.Pipelines))
2464     Вызывает RHI_VALIDATION_CHECK(LastTransitionFences[AlreadyFencedPipeline] < PipelineMaxAwaitedFenceValues[AlreadyFencedPipeline], *GetReasonString_IncorrectFencing(Resource, SubresourceIndex, AlreadyFencedPipeline, ExecutingPipeline))
2469 Вызывает RHI_VALIDATION_CHECK(!State.bTransitioning, *GetReasonString_DuplicateBeginTransition(Resource, SubresourceIndex, State.Current, TargetState, State.CreateTransitionBacktrace, BeginTrace))
2474 Вызывает RHI_VALIDATION_CHECK(EnumHasAllFlags(CurrentStateFromRHI.Pipelines, ExecutingPipeline), *GetReasonString_WrongPipeline(Resource, SubresourceIndex, State.Current, TargetState))
2476 Объявляет — const auto HasMatchingPipelines = [CreateFlags, Resource] (ERHIPipeline PreviousFromState, ERHIPipeline PreviousFromRHI) { if (PreviousFromState == PreviousFromRHI) { return true; } // We allow collapsing pipes from All -> Single only if the flag is explicitly provided. if (EnumHasAnyFlags(CreateFlags, ERHITransitionCreateFlags::AllowDecayPipelines)) { return EnumHasAnyFlags(PreviousFromState, PreviousFromRHI) && PreviousFromState == Resource->GetTrackedState().Pipelines; } return false; };
2493 Объявляет — bool bHasMatchingPipelines = true;
2496 Если (EnumHasAnyFlags(NewFlags, EResourceTransitionFlags::IgnoreAfterState) == false)
2498   Записывает в bHasMatchingPipelines значение HasMatchingPipelines(State.Previous.Pipelines, CurrentStateFromRHI.Pipelines)
2501 Если (CurrentStateFromRHI.Access == ERHIAccess::Unknown)
2503   Вызывает RHI_VALIDATION_CHECK(Resource->TrackedState.Access == State.Previous.Access && bHasMatchingPipelines, *GetReasonString_IncorrectPreviousTrackedState(Resource, SubresourceIndex, State.Previous, CurrentStateFromRHI.Pipelines))
2506 Иначе
2509   Вызывает RHI_VALIDATION_CHECK(CurrentStateFromRHI.Access == State.Previous.Access && bHasMatchingPipelines, *GetReasonString_IncorrectPreviousExplicitState(Resource, SubresourceIndex, State.Previous, CurrentStateFromRHI))
2514 Объявляет — const bool bIgnoreAfterStateAllPipes = ((EnumHasAnyFlags(NewFlags, EResourceTransitionFlags::IgnoreAfterState)) && (CurrentStateFromRHI.Pipelines == ERHIPipeline::All));
2515 Вызывает RHI_VALIDATION_CHECK(bIgnoreAfterStateAllPipes == false, *GetReasonString_IgnoreAfterStateAllPipes(Resource, SubresourceIndex, State.Current, TargetState))
2518 Объявляет — const bool bRegularTransitionWhileIgnoring = (State.bIgnoringAfterState && (EnumHasAnyFlags(NewFlags, EResourceTransitionFlags::IgnoreAfterState) == false));
2520 Вызывает RHI_VALIDATION_CHECK(bRegularTransitionWhileIgnoring == false, *GetReasonString_MismatchedIgnoreAfterState(Resource, SubresourceIndex, State.Current, TargetState))
2523 Записывает в State.bTransitioning значение true
2524 Записывает в State.Flags значение NewFlags
2525 Записывает в State.BeginTransitionBacktrace значение BeginTrace
2527 Записывает в State.Previous значение TargetState
2528 Записывает в State.Current значение TargetState
2529 Записывает в State.CreateTransitionBacktrace значение CreateTrace
2530 Записывает в State.bUsedWithAllUAVsOverlap значение false
2531 Записывает в State.bUsedWithExplicitUAVsOverlap значение false
2534 Если (EnumHasAnyFlags(NewFlags, EResourceTransitionFlags::IgnoreAfterState) == false)
2537   Перебор — for (ERHIPipeline OtherPipeline : MakeFlagsRange(ERHIPipeline::All & ~CurrentStateFromRHI.Pipelines))
2539     Записывает в States[OtherPipeline] значение State
```

<a id="sym-1514493"></a>

## RHIValidation::FSubresourceState::BeginTransition::__anon90b724b30602

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2477 · function

```
RHIValidation::FSubresourceState::BeginTransition::__anon90b724b30602(ERHIPipeline PreviousFromState, ERHIPipeline PreviousFromRHI)
```

Лямбда AST · строки 2477–2490

```
2476 Захват лямбды — [CreateFlags, Resource]
2478 Если (PreviousFromState == PreviousFromRHI)
2480   Возвращает true
2484 Если (EnumHasAnyFlags(CreateFlags, ERHITransitionCreateFlags::AllowDecayPipelines))
2486   Возвращает EnumHasAnyFlags(PreviousFromState, PreviousFromRHI) && PreviousFromState == Resource->GetTrackedState().Pipelines
2489 Возвращает false
```

<a id="sym-1514494"></a>

## RHIValidation::FSubresourceState::EndTransition

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2544 · function

```
void RHIValidation::FSubresourceState::EndTransition(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & CurrentStateFromRHI,const FState & InTargetState,EResourceTransitionFlags NewFlags,ERHIPipeline ExecutingPipeline,uint64 ExecutingPipelineFenceValue,void * CreateTrace)
```

AST с фрагментами · строки 2544–2604

```
2546 Объявляет — FPipelineState& State = States[ExecutingPipeline];
2548 Объявляет — FState TargetState = InTargetState;
2550 Если (TargetState.Access == ERHIAccess::Unknown)
2552   Записывает в TargetState.Access значение Resource->GetTrackedState().Access
2555 Если (Resource->LoggingMode != ELoggingMode::None #if LOG_UNNAMED_RESOURCES || Resource->GetDebugName() == nullptr #endif )
2561   Объявляет — const TCHAR* PulledFromTracked = TEXT("");
2563   Если (InTargetState.Access == ERHIAccess::Unknown)
2565     Записывает в PulledFromTracked значение TEXT(" (Pulled From SetTrackedAccess)")
2568   Вызывает Log(Resource, SubresourceIndex, CreateTrace, TEXT("End"), TEXT("EndTransition"), *FString::Printf(TEXT("Access: %s%s, Pipeline: %s, Executing Pipeline: %s"), *GetRHIAccessName(TargetState.Access), PulledFromTracked, *GetRHIPipelineName(TargetState.Pipelines), *GetRHIPipelineName(ExecutingPipeline) ))
2577 Если (EnumHasAnyFlags(NewFlags, EResourceTransitionFlags::IgnoreAfterState))
2579   Записывает в State.bIgnoringAfterState значение !State.bIgnoringAfterState
2583 Вызывает RHI_VALIDATION_CHECK(State.bTransitioning, TEXT("Unsolicited resource end transition call."))
2584 Записывает в State.bTransitioning значение false
2585 Записывает в State.BeginTransitionBacktrace значение nullptr
2588 Вызывает RHI_VALIDATION_CHECK(TargetState == State.Current, *GetReasonString_MismatchedEndTransition(Resource, SubresourceIndex, State.Current, TargetState))
2591 Если (EnumHasAnyFlags(NewFlags, EResourceTransitionFlags::IgnoreAfterState) == false)
2594   Перебор — for (ERHIPipeline OtherPipeline : MakeFlagsRange(ERHIPipeline::All))
2596     Если (!EnumHasAnyFlags(TargetState.Pipelines, OtherPipeline))
2598       Записывает в States[OtherPipeline] значение State
2603 Записывает в LastTransitionFences[ExecutingPipeline] значение ExecutingPipelineFenceValue
```

<a id="sym-1514495"></a>

## RHIValidation::FSubresourceState::Assert

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2606 · function

```
void RHIValidation::FSubresourceState::Assert(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & RequiredState,bool bAllowAllUAVsOverlap)
```

AST с фрагментами · строки 2606–2640

```
2608 Если (Resource->LoggingMode != ELoggingMode::None #if LOG_UNNAMED_RESOURCES || Resource->GetDebugName() == nullptr #endif )
2614   Вызывает Log(Resource, SubresourceIndex, nullptr, nullptr, TEXT("Assert"), *FString::Printf(TEXT("Access: %s, Pipeline: %s"), *GetRHIAccessName(RequiredState.Access), *GetRHIPipelineName(RequiredState.Pipelines)))
2619 Объявляет — FPipelineState& State = States[RequiredState.Pipelines];
2622 Вызывает RHI_VALIDATION_CHECK(!State.bTransitioning, *GetReasonString_AccessDuringTransition(Resource, SubresourceIndex, State.Current, RequiredState, State.CreateTransitionBacktrace, State.BeginTransitionBacktrace))
2625 Вызывает RHI_VALIDATION_CHECK((bAllowAllUAVsOverlap || !State.bUsedWithAllUAVsOverlap) && (State.bExplicitAllowUAVOverlap || !State.bUsedWithExplicitUAVsOverlap), *GetReasonString_UAVOverlap(Resource, SubresourceIndex, State.Current, RequiredState))
2628 Вызывает RHI_VALIDATION_CHECK(EnumHasAllFlags(State.Current.Access, RequiredState.Access) && EnumHasAllFlags(State.Current.Pipelines, RequiredState.Pipelines), *GetReasonString_MissingBarrier(Resource, SubresourceIndex, State.Current, RequiredState))
2630 Записывает в State.Previous значение State.Current
2632 Если (EnumHasAnyFlags(RequiredState.Access, ERHIAccess::UAVMask | ERHIAccess::BVHWrite))
2634   Если (bAllowAllUAVsOverlap)
2634     Записывает в State.bUsedWithAllUAVsOverlap значение true
2635   Если (State.bExplicitAllowUAVOverlap)
2635     Записывает в State.bUsedWithExplicitUAVsOverlap значение true
2639 Записывает в State.Current.Access значение DecayResourceAccess(State.Current.Access, RequiredState.Access, bAllowAllUAVsOverlap || State.bExplicitAllowUAVOverlap)
```

<a id="sym-1514496"></a>

## RHIValidation::FSubresourceState::AssertTracked

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2642 · function

```
void RHIValidation::FSubresourceState::AssertTracked(FResource * Resource,FSubresourceIndex const & SubresourceIndex,const FState & RequiredState,ERHIPipeline ExecutingPipeline)
```

AST с фрагментами · строки 2642–2666

```
2644 Если (Resource->LoggingMode != ELoggingMode::None #if LOG_UNNAMED_RESOURCES || Resource->GetDebugName() == nullptr #endif )
2650   Вызывает Log(Resource, SubresourceIndex, nullptr, nullptr, TEXT("AssertTracked"), *FString::Printf(TEXT("Access: %s, Pipelines %s"), *GetRHIAccessName(RequiredState.Access), *GetRHIPipelineName(RequiredState.Pipelines)))
2653 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(RequiredState.Pipelines))
2655   Объявляет — FPipelineState& State = States[Pipeline];
2658   Если (State.Current.Pipelines == ExecutingPipeline)
2660     Вызывает RHI_VALIDATION_CHECK(!State.bTransitioning, *GetReasonString_AccessDuringTransition(Resource, SubresourceIndex, State.Current, RequiredState, State.CreateTransitionBacktrace, State.BeginTransitionBacktrace))
2664   Вызывает RHI_VALIDATION_CHECK(State.Current.Access == ERHIAccess::Discard || State.Current == RequiredState, *GetReasonString_IncorrectSetTrackedAccess(Resource, SubresourceIndex, State.Current, RequiredState))
```

<a id="sym-1514497"></a>

## RHIValidation::FSubresourceState::SpecificUAVOverlap

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2668 · function

```
void RHIValidation::FSubresourceState::SpecificUAVOverlap(FResource * Resource,FSubresourceIndex const & SubresourceIndex,ERHIPipeline Pipeline,bool bAllow)
```

AST с фрагментами · строки 2668–2682

```
2670 Если (Resource->LoggingMode != ELoggingMode::None #if LOG_UNNAMED_RESOURCES || Resource->GetDebugName() == nullptr #endif )
2676   Вызывает Log(Resource, SubresourceIndex, nullptr, nullptr, TEXT("UAVOverlap"), *FString::Printf(TEXT("Allow: %s"), bAllow ? TEXT("True") : TEXT("False")))
2679 Объявляет — FPipelineState& State = States[Pipeline];
2680 Вызывает RHI_VALIDATION_CHECK(State.bExplicitAllowUAVOverlap != bAllow, *GetReasonString_MismatchedExplicitUAVOverlapCall(Resource, SubresourceIndex, bAllow))
2681 Записывает в State.bExplicitAllowUAVOverlap значение bAllow
```

<a id="sym-1514498"></a>

## RHIValidation::FResource::EnumerateSubresources

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2684 · function

```
void RHIValidation::FResource::EnumerateSubresources(FSubresourceRange const & SubresourceRange,TFunctionRef<void (FSubresourceState &,FSubresourceIndex const &)> Callback,bool bBeginTransition)
```

AST · строки 2684–2731

```
2686 Объявляет — bool bWholeResource = SubresourceRange.IsWholeResource(*this);
2687 Если (bWholeResource && SubresourceStates.Num() == 0)
2689   Вызывает Callback(WholeResourceState, FSubresourceIndex())
2691 Иначе
2693   Если (SubresourceStates.Num() == 0)
2695     Объявляет — const uint32 NumSubresources = NumMips * NumArraySlices * NumPlanes;
2696     Вызывает SubresourceStates.Reserve(NumSubresources)
2699     Цикл — for (uint32 Index = 0; Index < NumSubresources; ++Index)
2701       Вызывает SubresourceStates.Add(WholeResourceState)
2705   Если (SubresourceStates.Num() != 0)
2707     Объявляет — uint32 LastMip = SubresourceRange.MipIndex + SubresourceRange.NumMips;
2708     Объявляет — uint32 LastArraySlice = SubresourceRange.ArraySlice + SubresourceRange.NumArraySlices;
2709     Объявляет — uint32 LastPlaneIndex = SubresourceRange.PlaneIndex + SubresourceRange.NumPlanes;
2711     Цикл — for (uint32 PlaneIndex = SubresourceRange.PlaneIndex; PlaneIndex < LastPlaneIndex; ++PlaneIndex)
2713       Цикл — for (uint32 MipIndex = SubresourceRange.MipIndex; MipIndex < LastMip; ++MipIndex)
2715         Цикл — for (uint32 ArraySlice = SubresourceRange.ArraySlice; ArraySlice < LastArraySlice; ++ArraySlice)
2717           Объявляет — uint32 SubresourceIndex = PlaneIndex + (MipIndex + ArraySlice * NumMips) * NumPlanes;
2718           Вызывает Callback(SubresourceStates[SubresourceIndex], FSubresourceIndex(MipIndex, ArraySlice, PlaneIndex))
2725 Если (bWholeResource && bBeginTransition && SubresourceStates.Num() != 0)
2728   Записывает в WholeResourceState значение SubresourceStates[0]
2729   Вызывает SubresourceStates.Reset()
```

<a id="sym-1514499"></a>

## RHIValidation::IsInRange

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2734 · function

```
bool RHIValidation::IsInRange(FRHIBreadcrumbRange const & Range,FRHIBreadcrumbNode * const Target,ERHIPipeline Pipeline)
```

AST · строки 2734–2757

```
2736 Перебор — for (FRHIBreadcrumbNode* Current : Range.Enumerate(Pipeline))
2738   Если (Current == Target)
2739     Возвращает true
2743 Цикл — for (FRHIBreadcrumbNode* Current = Range.Last; Current; Current = Current->GetParent())
2745   Если (Current == Target)
2746     Возвращает true
2750 Цикл — for (FRHIBreadcrumbNode* Current = Range.First; Current; Current = Current->GetParent())
2752   Если (Current == Target)
2753     Возвращает true
2756 Возвращает false
```

<a id="sym-1514500"></a>

## RHIValidation::CountLevels

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2759 · function

```
int32 RHIValidation::CountLevels(FRHIBreadcrumbNode * Node)
```

AST · строки 2759–2769

```
2761 Объявляет — auto Recurse = [](auto const& Recurse, FRHIBreadcrumbNode* Current) -> int32 { check(Current != FRHIBreadcrumbNode::Sentinel); return Current ? Recurse(Recurse, Current->GetParent()) + 1 : 0; };
2768 Возвращает Recurse(Recurse, Node) - 1
```

<a id="sym-1514501"></a>

## RHIValidation::CountLevels::__anon90b724b30702

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2762 · function

```
int32 RHIValidation::CountLevels::__anon90b724b30702(auto const& Recurse, FRHIBreadcrumbNode* Current)
```

Лямбда AST · строки 2762–2767

```
2761 Захват лямбды — []
2763 Вызывает check(Current != FRHIBreadcrumbNode::Sentinel)
2764 Возвращает Current ? Recurse(Recurse, Current->GetParent()) + 1 : 0
```

<a id="sym-1514502"></a>

## RHIValidation::LogNode

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2771 · function

```
void RHIValidation::LogNode(FRHIBreadcrumbNode * Node,bool bBegin,ERHIPipeline Pipeline)
```

AST · строки 2771–2793

```
2773 Объявляет — static bool bOutputBreadcrumbLog = FParse::Param(FCommandLine::Get(), TEXT("RHIValidationBreadcrumbLog"));
2774 Если (bOutputBreadcrumbLog)
2776   Объявляет — int32 Levels = CountLevels(Node);
2777   Объявляет — FString Output;
2778   Цикл — for (int32 Index = 0; Index < Levels; ++Index)
2780     Обновляет Output операцией += с TEXT("\t")
2782   Объявляет — FRHIBreadcrumb::FBuffer Buffer;
2783   Объявляет — const TCHAR* Str = Node->GetTCHAR(Buffer);
2784   Обновляет Output операцией += с Str
2785   Вызывает UE_LOGF(LogRHI, Display, " ## BC (0x%016p, 0x%08x) [%12ls] [%ls]: %ls" , Node , Node->ID , *GetRHIPipelineName(Pipeline) , bBegin ? TEXT("BEGIN") : TEXT(" END ") , *Output )
```

<a id="sym-1514503"></a>

## RHIValidation::FOperation::Replay

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2796 · function

```
bool RHIValidation::FOperation::Replay(FOpQueueState & Queue) const
```

AST · строки 2796–3005

```
2798 Выбор ветви — switch (Type)
2800   Ветка default
2801     Вызывает checkNoEntry()
2802     Выходит из ближайшего цикла или switch — break;
2804   Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
2805     Ветка EOpType::BeginBreadcrumbGPU
2807       Объявляет — FRHIBreadcrumbNode* Node = Data_Breadcrumb.Breadcrumb;
2809       Вызывает check(Node && Node != FRHIBreadcrumbNode::Sentinel)
2810       Вызывает check(Node->GetParent() != FRHIBreadcrumbNode::Sentinel)
2811       Вызывает check(Node->GetParent() == Queue.Breadcrumbs.Current)
2812       Вызывает check(GRHICommandList.Bypass() || IsInRange(Queue.Breadcrumbs.Range, Node, Queue.Pipeline))
2813       Вызывает check(EnumHasAllFlags(static_cast<ERHIPipeline>(Node->BeginPipes.load()), Queue.Pipeline))
2815       Вызывает LogNode(Node, true, Queue.Pipeline)
2817       Записывает в Queue.Breadcrumbs.Current значение Node
2819       Выходит из ближайшего цикла или switch — break;
2821     Ветка EOpType::EndBreadcrumbGPU
2823       Объявляет — FRHIBreadcrumbNode* Node = Data_Breadcrumb.Breadcrumb;
2825       Вызывает check(Node && Node != FRHIBreadcrumbNode::Sentinel)
2826       Вызывает check(Node->GetParent() != FRHIBreadcrumbNode::Sentinel)
2827       Вызывает check(Node == Queue.Breadcrumbs.Current)
2828       Вызывает check(GRHICommandList.Bypass() || IsInRange(Queue.Breadcrumbs.Range, Node, Queue.Pipeline))
2829       Вызывает check(EnumHasAllFlags(static_cast<ERHIPipeline>(Node->EndPipes.load()), Queue.Pipeline))
2831       Вызывает LogNode(Node, false, Queue.Pipeline)
2833       Записывает в Queue.Breadcrumbs.Current значение Node->GetParent()
2835       Выходит из ближайшего цикла или switch — break;
2837     Ветка EOpType::SetBreadcrumbRange
2839       Записывает в Queue.Breadcrumbs.Range значение Data_BreadcrumbRange.Range
2840       Вызывает check(!Queue.Breadcrumbs.Range.First == !Queue.Breadcrumbs.Range.Last)
2842       Объявляет — TSet<FRHIBreadcrumbAllocator*> AllAllocators;
2843       Перебор — for (FRHIBreadcrumbNode* Node : Queue.Breadcrumbs.Range.Enumerate(Queue.Pipeline))
2845         Вызывает AllAllocators.Add(Node->Allocator)
2848         Цикл — for (FRHIBreadcrumbNode* Other = Node; Other; Other = Other->GetParent())
2850           Вызывает check(Other != FRHIBreadcrumbNode::Sentinel)
2851           Вызывает check(Other->GetParent() != FRHIBreadcrumbNode::Sentinel)
2856       Перебор — for (FRHIBreadcrumbAllocator* Allocator : AllAllocators)
2858         Объявляет — auto Recurse = [](FRHIBreadcrumbAllocator* Current, auto& Recurse) -> void { checkf(!Current->bVisited, TEXT("Circular reference detected in breadcrumb allocators.")); Current->bVisited = true; for (auto const& Parent : Current->GetParents()) { Recurse(&Parent.Get(), Recurse); } Current->bVisited = false; };
2870         Вызывает Recurse(Allocator, Recurse)
2873       Выходит из ближайшего цикла или switch — break;
2876   Ветка EOpType::Rename
2877     Вызывает Data_Rename.Resource->SetDebugName(Data_Rename.DebugName, Data_Rename.Suffix)
2878     Операция — delete[] Data_Rename.DebugName
2879     Вызывает Data_Rename.Resource->ReleaseOpRef()
2880     Выходит из ближайшего цикла или switch — break;
2882   Ветка EOpType::BeginTransition
2883     Вызывает Data_BeginTransition.Identity.Resource->EnumerateSubresources(Data_BeginTransition.Identity.SubresourceRange, [this, &Queue](FSubresourceState& State, FSubresourceIndex const& SubresourceIndex) { State.BeginTransition( Data_BeginTransition.Identity.Resource, SubresourceIndex, Data_BeginTransition.PreviousState, Data_BeginTransition.NextState, Data_BeginTransition.Flags, Data_BeginTransition.CreateFlags, Queue.Pipeline, Queue.MaxAwaitedFenceValues, Data_BeginTransition.CreateBacktrace); }, true)
2897     Вызывает Data_BeginTransition.Identity.Resource->ReleaseOpRef()
2898     Выходит из ближайшего цикла или switch — break;
2900   Ветка EOpType::EndTransition
2901     Вызывает Data_EndTransition.Identity.Resource->EnumerateSubresources(Data_EndTransition.Identity.SubresourceRange, [this, &Queue](FSubresourceState& State, FSubresourceIndex const& SubresourceIndex) { State.EndTransition( Data_EndTransition.Identity.Resource, SubresourceIndex, Data_EndTransition.PreviousState, Data_EndTransition.NextState, Data_EndTransition.Flags, Queue.Pipeline, Queue.FenceValue, Data_EndTransition.CreateBacktrace); })
2913     Вызывает Data_EndTransition.Identity.Resource->ReleaseOpRef()
2914     Выходит из ближайшего цикла или switch — break;
2916   Ветка EOpType::AliasingOverlap
2917     Вызывает FTransientState::AliasingOverlap(Data_AliasingOverlap.ResourceBefore, Data_AliasingOverlap.ResourceAfter, Data_AliasingOverlap.CreateBacktrace)
2918     Вызывает Data_AliasingOverlap.ResourceBefore->ReleaseOpRef()
2919     Вызывает Data_AliasingOverlap.ResourceAfter->ReleaseOpRef()
2920     Выходит из ближайшего цикла или switch — break;
2922   Ветка EOpType::SetTrackedAccess
2924     Вызывает Data_Assert.Identity.Resource->EnumerateSubresources(Data_SetTrackedAccess.Resource->GetWholeResourceRange(), [this, &Queue](FSubresourceState& State, FSubresourceIndex const& SubresourceIndex) { State.AssertTracked( Data_SetTrackedAccess.Resource, SubresourceIndex, Data_SetTrackedAccess.State, Queue.Pipeline); })
2932     Объявляет — FResource* Resource = Data_SetTrackedAccess.Resource;
2933     Если (Resource->LoggingMode != ELoggingMode::None)
2935       Вызывает Log(Resource, {}, nullptr, TEXT("SetTrackedAccess"), TEXT("SetTrackedAccess"), *FString::Printf(TEXT("Access: (%s), Pipelines: (%s), Executing Pipeline: (%s)"), *GetRHIAccessName(Data_SetTrackedAccess.State.Access), *GetRHIPipelineName(Data_SetTrackedAccess.State.Pipelines), *GetRHIPipelineName(Queue.Pipeline)) )
2937     Записывает в Resource->TrackedState значение Data_SetTrackedAccess.State
2938     Вызывает Resource->ReleaseOpRef()
2939     Выходит из ближайшего цикла или switch — break;
2941   Ветка EOpType::AcquireTransient
2942     Вызывает Data_AcquireTransient.Resource->TransientState.Acquire(Data_AcquireTransient.Resource, Data_AcquireTransient.CreateBacktrace, Queue.Pipeline)
2943     Вызывает Data_AcquireTransient.Resource->ReleaseOpRef()
2944     Выходит из ближайшего цикла или switch — break;
2946   Ветка EOpType::InitTransient
2947     Вызывает Data_InitTransient.Resource->InitTransient(Data_InitTransient.DebugName)
2948     Операция — delete[] Data_InitTransient.DebugName
2949     Вызывает Data_InitTransient.Resource->ReleaseOpRef()
2950     Выходит из ближайшего цикла или switch — break;
2952   Ветка EOpType::Assert
2953     Вызывает Data_Assert.Identity.Resource->EnumerateSubresources(Data_Assert.Identity.SubresourceRange, [this, &Queue](FSubresourceState& State, FSubresourceIndex const& SubresourceIndex) { State.Assert( Data_Assert.Identity.Resource, SubresourceIndex, Data_Assert.RequiredState, Queue.bAllowAllUAVsOverlap); })
2961     Вызывает Data_Assert.Identity.Resource->ReleaseOpRef()
2962     Выходит из ближайшего цикла или switch — break;
2964   Ветка EOpType::Signal
2965     Вызывает check(Data_Signal.Fence->SrcPipe == Queue.Pipeline)
2966     Записывает в Data_Signal.Fence->bSignaled значение true
2967     Записывает в Data_Signal.Fence->FenceValue значение ++Queue.FenceValue
2968     Выходит из ближайшего цикла или switch — break;
2970   Ветка EOpType::Wait
2972     Объявляет — FFence* Fence = Data_Wait.Fence;
2973     Вызывает check(Fence->DstPipe == Queue.Pipeline)
2974     Если (!Fence->bSignaled)
2976       Возвращает false
2979     Записывает в Queue.MaxAwaitedFenceValues[Fence->SrcPipe] значение FMath::Max(Fence->FenceValue, Queue.MaxAwaitedFenceValues[Fence->SrcPipe])
2982     Операция — delete Fence
2984     Выходит из ближайшего цикла или switch — break;
2986   Ветка EOpType::AllUAVsOverlap
2987     Вызывает RHI_VALIDATION_CHECK(Queue.bAllowAllUAVsOverlap != Data_AllUAVsOverlap.bAllow, *GetReasonString_MismatchedAllUAVsOverlapCall(Data_AllUAVsOverlap.bAllow))
2988     Записывает в Queue.bAllowAllUAVsOverlap значение Data_AllUAVsOverlap.bAllow
2989     Выходит из ближайшего цикла или switch — break;
2991   Ветка EOpType::SpecificUAVOverlap
2992     Вызывает Data_SpecificUAVOverlap.Identity.Resource->EnumerateSubresources(Data_SpecificUAVOverlap.Identity.SubresourceRange, [this, &Queue](FSubresourceState& State, FSubresourceIndex const& SubresourceIndex) { State.SpecificUAVOverlap( Data_SpecificUAVOverlap.Identity.Resource, SubresourceIndex, Queue.Pipeline, Data_SpecificUAVOverlap.bAllow); })
3000     Вызывает Data_SpecificUAVOverlap.Identity.Resource->ReleaseOpRef()
3001     Выходит из ближайшего цикла или switch — break;
3004 Возвращает true
```

<a id="sym-1514504"></a>

## RHIValidation::FOperation::Replay::__anon90b724b30802

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2859 · function

```
void RHIValidation::FOperation::Replay::__anon90b724b30802(FRHIBreadcrumbAllocator* Current, auto& Recurse)
```

Лямбда AST · строки 2859–2869

```
2858 Захват лямбды — []
2860 Вызывает checkf(!Current->bVisited, TEXT("Circular reference detected in breadcrumb allocators."))
2861 Записывает в Current->bVisited значение true
2863 Перебор — for (auto const& Parent : Current->GetParents())
2865   Вызывает Recurse(&Parent.Get(), Recurse)
2868 Записывает в Current->bVisited значение false
```

<a id="sym-1514505"></a>

## RHIValidation::FOperation::Replay::__anon90b724b30902

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2884 · function

```
RHIValidation::FOperation::Replay::__anon90b724b30902(FSubresourceState& State, FSubresourceIndex const& SubresourceIndex)
```

Лямбда AST · строки 2884–2896

```
2883 Захват лямбды — [this, &Queue]
2885 Вызывает State.BeginTransition( Data_BeginTransition.Identity.Resource, SubresourceIndex, Data_BeginTransition.PreviousState, Data_BeginTransition.NextState, Data_BeginTransition.Flags, Data_BeginTransition.CreateFlags, Queue.Pipeline, Queue.MaxAwaitedFenceValues, Data_BeginTransition.CreateBacktrace)
```

<a id="sym-1514506"></a>

## RHIValidation::FOperation::Replay::__anon90b724b30a02

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2902 · function

```
RHIValidation::FOperation::Replay::__anon90b724b30a02(FSubresourceState& State, FSubresourceIndex const& SubresourceIndex)
```

Лямбда AST · строки 2902–2912

```
2901 Захват лямбды — [this, &Queue]
2903 Вызывает State.EndTransition( Data_EndTransition.Identity.Resource, SubresourceIndex, Data_EndTransition.PreviousState, Data_EndTransition.NextState, Data_EndTransition.Flags, Queue.Pipeline, Queue.FenceValue, Data_EndTransition.CreateBacktrace)
```

<a id="sym-1514507"></a>

## RHIValidation::FOperation::Replay::__anon90b724b30b02

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2925 · function

```
RHIValidation::FOperation::Replay::__anon90b724b30b02(FSubresourceState& State, FSubresourceIndex const& SubresourceIndex)
```

Лямбда AST · строки 2925–2931

```
2924 Захват лямбды — [this, &Queue]
2926 Вызывает State.AssertTracked( Data_SetTrackedAccess.Resource, SubresourceIndex, Data_SetTrackedAccess.State, Queue.Pipeline)
```

<a id="sym-1514508"></a>

## RHIValidation::FOperation::Replay::__anon90b724b30c02

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2954 · function

```
RHIValidation::FOperation::Replay::__anon90b724b30c02(FSubresourceState& State, FSubresourceIndex const& SubresourceIndex)
```

Лямбда AST · строки 2954–2960

```
2953 Захват лямбды — [this, &Queue]
2955 Вызывает State.Assert( Data_Assert.Identity.Resource, SubresourceIndex, Data_Assert.RequiredState, Queue.bAllowAllUAVsOverlap)
```

<a id="sym-1514509"></a>

## RHIValidation::FOperation::Replay::__anon90b724b30d02

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 2993 · function

```
RHIValidation::FOperation::Replay::__anon90b724b30d02(FSubresourceState& State, FSubresourceIndex const& SubresourceIndex)
```

Лямбда AST · строки 2993–2999

```
2992 Захват лямбды — [this, &Queue]
2994 Вызывает State.SpecificUAVOverlap( Data_SpecificUAVOverlap.Identity.Resource, SubresourceIndex, Queue.Pipeline, Data_SpecificUAVOverlap.bAllow)
```

<a id="sym-1514510"></a>

## RHIValidation::FTracker::AddOp

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3007 · function

```
void RHIValidation::FTracker::AddOp(const RHIValidation::FOperation & Op)
```

AST · строки 3007–3018

```
3009 Если (GRHICommandList.Bypass() && CurrentList.IsEmpty())
3011   Если (Op.Replay(GetQueue(Pipeline)))
3013     Завершает вызов без значения
3017 Вызывает CurrentList.Add(Op)
```

<a id="sym-1514511"></a>

## RHIValidation::FOpQueueState::AppendOps

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3020 · function

```
void RHIValidation::FOpQueueState::AppendOps(FValidationCommandList * CommandList)
```

AST · строки 3020–3023

```
3022 Вызывает Ops.Emplace(MoveTemp(CommandList->CompletedOpList))
```

<a id="sym-1514512"></a>

## RHIValidation::FOpQueueState::Execute

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3025 · function

```
bool RHIValidation::FOpQueueState::Execute()
```

AST · строки 3025–3050

```
3027 Если (!Ops.Num())
3028   Возвращает false
3030 Объявляет — bool bProgressMade = false;
3031 Объявляет — FRHIValidationQueueScope Scope(*this);
3033 Цикл с условием — while (Ops.Num())
3035   Цикл — for (FOpsList& List = Ops[0]; List.ReplayPos < List.Num(); ++List.ReplayPos)
3037     Если (!List[List.ReplayPos].Replay(*this))
3040       Возвращает bProgressMade
3043     Записывает в bProgressMade значение true
3046   Вызывает Ops.RemoveAt(0)
3049 Возвращает bProgressMade
```

<a id="sym-1514513"></a>

## RHIValidation::FTracker::SubmitValidationOps

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3052 · function

```
void RHIValidation::FTracker::SubmitValidationOps(ERHIPipeline Pipeline,TArray<RHIValidation::FOperation> && Ops)
```

AST · строки 3052–3068

```
3054 Вызывает GetQueue(Pipeline).Ops.Emplace(MoveTemp(Ops))
3058 Объявляет — bool bProgressMade;
3059 Тело цикла — do
3061   Записывает в bProgressMade значение false
3062   Перебор — for (FOpQueueState& CurrentQueue : OpQueues)
3064     Обновляет bProgressMade операцией |= с CurrentQueue.Execute()
3059 Условие продолжения — (bProgressMade)
```

<a id="sym-1514514"></a>

## RHIValidation::FUniformBufferResource::InitLifetimeTracking

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3071 · function

```
void RHIValidation::FUniformBufferResource::InitLifetimeTracking(uint64 FrameID,const void * Contents,EUniformBufferUsage Usage)
```

AST · строки 3071–3082

```
3073 Записывает в AllocatedFrameID значение FrameID
3074 Записывает в UniformBufferUsage значение Usage
3075 Записывает в bContainsNullContents значение Contents == nullptr
3077 Ветка препроцессора — #if CAPTURE_UNIFORMBUFFER_ALLOCATION_BACKTRACES
3078   Записывает в AllocatedCallstack значение (UniformBufferUsage != UniformBuffer_MultiFrame) ? RHIValidation::CaptureBacktrace() : nullptr
3079   Ветка препроцессора — #else
3080     Записывает в AllocatedCallstack значение nullptr
```

<a id="sym-1514515"></a>

## RHIValidation::FUniformBufferResource::UpdateAllocation

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3084 · function

```
void RHIValidation::FUniformBufferResource::UpdateAllocation(uint64 FrameID)
```

AST · строки 3084–3094

```
3086 Записывает в AllocatedFrameID значение FrameID
3087 Записывает в bContainsNullContents значение false
3089 Ветка препроцессора — #if CAPTURE_UNIFORMBUFFER_ALLOCATION_BACKTRACES
3090   Записывает в AllocatedCallstack значение (UniformBufferUsage != UniformBuffer_MultiFrame) ? RHIValidation::CaptureBacktrace() : nullptr
3091   Ветка препроцессора — #else
3092     Записывает в AllocatedCallstack значение nullptr
```

<a id="sym-1514516"></a>

## RHIValidation::FUniformBufferResource::ValidateLifeTime

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3096 · function

```
void RHIValidation::FUniformBufferResource::ValidateLifeTime()
```

AST · строки 3096–3111

```
3098 Объявляет — FValidationRHI* ValidateRHI = (FValidationRHI*)GDynamicRHI;
3100 Вызывает RHI_VALIDATION_CHECK(bContainsNullContents == false, TEXT("Uniform buffer created with null contents is now being bound for rendering on an RHI context. The contents must first be updated."))
3102 Если (UniformBufferUsage != UniformBuffer_MultiFrame && AllocatedFrameID < ValidateRHI->RHIThreadFrameID)
3104   Объявляет — FString ErrorMessage = "Non MultiFrame Uniform buffer has been allocated in a previous frame. The data could have been deleted already!";
3105   Если (AllocatedCallstack != nullptr)
3107     Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nAllocation callstack: (void**)0x%p,32"), AllocatedCallstack)
3109   Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
```

<a id="sym-1514517"></a>

## RHIValidation::FTracker::GetQueue

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3119 · function

```
FOpQueueState & RHIValidation::FTracker::GetQueue(ERHIPipeline Pipeline)
```

Границы Ctags · строки 3119–3135

```
3121 Объявляет — uint32 Index;
3122 Выбор ветви — switch (Pipeline)
3124   Ветка default
3124     Вызывает checkNoEntry()
3124     Операция — [[fallthrough]];
3125   Ветка ERHIPipeline::Graphics
3126     Записывает в Index значение 0
3127     Выходит из ближайшего цикла или switch — break;
3129   Ветка ERHIPipeline::AsyncCompute
3130     Записывает в Index значение 1
3131     Выходит из ближайшего цикла или switch — break;
3134 Возвращает OpQueues[Index]
```

<a id="sym-1514518"></a>

## RHIValidation::CaptureBacktrace

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3137 · function

```
void * RHIValidation::CaptureBacktrace()
```

AST · строки 3137–3144

```
3140 Объявляет — uint64* Backtrace = new uint64[NumStackFrames];
3141 Вызывает FPlatformStackWalk::CaptureStackBackTrace(Backtrace, NumStackFrames)
3143 Возвращает Backtrace
```

<a id="sym-1514519"></a>

## RHIValidation::ValidateDimension

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3146 · function

```
bool RHIValidation::ValidateDimension(EShaderCodeResourceBindingType Type,FRHIViewDesc::EDimension Dimension,ERHITexturePlane TexturePlane,bool SRV)
```

AST · строки 3146–3205

```
3149 Если (Type == EShaderCodeResourceBindingType::Invalid)
3151   Возвращает true
3154 Если (IsResourceBindingTypeSRV(Type) != SRV)
3156   Возвращает false
3159 Если (Type == EShaderCodeResourceBindingType::RWStructuredBuffer || Type == EShaderCodeResourceBindingType::StructuredBuffer)
3161   Возвращает TexturePlane == ERHITexturePlane::HTile
3164 Если (Type == EShaderCodeResourceBindingType::RWByteAddressBuffer || Type == EShaderCodeResourceBindingType::ByteAddressBuffer)
3166   Возвращает TexturePlane == ERHITexturePlane::CMask
3169 Если (Type == EShaderCodeResourceBindingType::RWBuffer || Type == EShaderCodeResourceBindingType::Buffer)
3171   Возвращает TexturePlane == ERHITexturePlane::PrimaryCompressed || TexturePlane == ERHITexturePlane::CMask
3174 Если (Type == EShaderCodeResourceBindingType::Texture2D || Type == EShaderCodeResourceBindingType::RWTexture2D || Type == EShaderCodeResourceBindingType::Texture2DMS)
3176   Возвращает Dimension == FRHIViewDesc::EDimension::Texture2D
3179 Если (Type == EShaderCodeResourceBindingType::Texture2DArray || Type == EShaderCodeResourceBindingType::RWTexture2DArray)
3181   Возвращает Dimension == FRHIViewDesc::EDimension::Texture2DArray || Dimension == FRHIViewDesc::EDimension::TextureCube
3184 Если (Type == EShaderCodeResourceBindingType::Texture3D || Type == EShaderCodeResourceBindingType::RWTexture3D)
3186   Возвращает Dimension == FRHIViewDesc::EDimension::Texture3D
3189 Если (Type == EShaderCodeResourceBindingType::TextureCube || Type == EShaderCodeResourceBindingType::RWTextureCube)
3191   Возвращает Dimension == FRHIViewDesc::EDimension::TextureCube
3194 Если (Type == EShaderCodeResourceBindingType::TextureCubeArray)
3196   Возвращает Dimension == FRHIViewDesc::EDimension::TextureCubeArray
3199 Если (Type == EShaderCodeResourceBindingType::Texture2DMultiView || Type == EShaderCodeResourceBindingType::RWTexture2DMultiView)
3201   Вызывает checkf(false, TEXT("Texture2DMultiView resource binding types should be parsed into Texture2D or Texture2DArray types during a shader's compilation, and so should not be added to the shader's debug type validation data."))
3204 Возвращает false
```

<a id="sym-1514520"></a>

## RHIValidation::ValidateDimension

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3207 · function

```
bool RHIValidation::ValidateDimension(EShaderCodeResourceBindingType Type,ETextureDimension Dimension,bool SRV)
```

AST · строки 3207–3246

```
3210 Если (Type == EShaderCodeResourceBindingType::Invalid)
3212   Возвращает true
3215 Если (Type == EShaderCodeResourceBindingType::Texture2D || Type == EShaderCodeResourceBindingType::RWTexture2D || Type == EShaderCodeResourceBindingType::Texture2DMS)
3217   Возвращает Dimension == ETextureDimension::Texture2D
3220 Если (Type == EShaderCodeResourceBindingType::Texture2DArray || Type == EShaderCodeResourceBindingType::RWTexture2DArray)
3222   Возвращает Dimension == ETextureDimension::Texture2DArray || Dimension == ETextureDimension::TextureCube
3225 Если (Type == EShaderCodeResourceBindingType::Texture3D || Type == EShaderCodeResourceBindingType::RWTexture3D)
3227   Возвращает Dimension == ETextureDimension::Texture3D
3230 Если (Type == EShaderCodeResourceBindingType::TextureCube || Type == EShaderCodeResourceBindingType::RWTextureCube)
3232   Возвращает Dimension == ETextureDimension::TextureCube
3235 Если (Type == EShaderCodeResourceBindingType::TextureCubeArray)
3237   Возвращает Dimension == ETextureDimension::TextureCubeArray
3240 Если (Type == EShaderCodeResourceBindingType::Texture2DMultiView || Type == EShaderCodeResourceBindingType::RWTexture2DMultiView)
3242   Вызывает checkf(false, TEXT("Texture2DMultiView resource binding types should be parsed into Texture2D or Texture2DArray types during a shader's compilation, and so should not be added to the shader's debug type validation data."))
3245 Возвращает false
```

<a id="sym-1514521"></a>

## RHIValidation::ValidateBuffer

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3248 · function

```
bool RHIValidation::ValidateBuffer(EShaderCodeResourceBindingType Type,FRHIViewDesc::EBufferType BufferType,bool SRV)
```

AST · строки 3248–3279

```
3251 Если (Type == EShaderCodeResourceBindingType::Invalid)
3253   Возвращает true
3256 Если (IsResourceBindingTypeSRV(Type) != SRV)
3258   Возвращает false
3261 Если (Type == EShaderCodeResourceBindingType::ByteAddressBuffer || Type == EShaderCodeResourceBindingType::RWByteAddressBuffer)
3263   Возвращает BufferType == FRHIViewDesc::EBufferType::Raw
3265 Иначе
3265   Если (Type == EShaderCodeResourceBindingType::StructuredBuffer || Type == EShaderCodeResourceBindingType::RWStructuredBuffer)
3267     Возвращает BufferType == FRHIViewDesc::EBufferType::Structured || BufferType == FRHIViewDesc::EBufferType::AccelerationStructure
3269   Иначе
3269     Если (Type == EShaderCodeResourceBindingType::Buffer || Type == EShaderCodeResourceBindingType::RWBuffer)
3271       Возвращает BufferType == FRHIViewDesc::EBufferType::Typed
3273     Иначе
3273       Если (Type == EShaderCodeResourceBindingType::RaytracingAccelerationStructure)
3275         Возвращает BufferType == FRHIViewDesc::EBufferType::AccelerationStructure
3278 Возвращает false
```

<a id="sym-1514522"></a>

## RHIValidation::ValidateShaderResourceView

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3282 · function

```
void RHIValidation::ValidateShaderResourceView(const FRHIShader * RHIShaderBase,uint32 BindIndex,const FRHIShaderResourceView * SRV)
```

AST · строки 3282–3382

```
3284 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
3285   Если (SRV)
3287     Объявляет — auto const ViewIdentity = SRV->GetViewIdentity();
3289     Объявляет — static const auto GetSRVName = [](const FRHIShaderResourceView* SRV, auto& ViewIdentity) -> FString { FString SRVName; if (ViewIdentity.Resource) { SRVName = ViewIdentity.Resource->GetDebugName(); } if (SRVName.IsEmpty()) { SRVName = SRV->GetOwnerName().ToString(); } return SRVName; };
3305     Объявляет — static const auto ShaderCodeValidationStridePredicate = [](const FShaderCodeValidationStride& lhs, const FShaderCodeValidationStride& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; };
3306     Объявляет — FShaderCodeValidationStride SRVValidationStride = { BindIndex , ViewIdentity.Stride };
3308     Объявляет — int32 FoundIndex = Algo::BinarySearch(RHIShaderBase->DebugStrideValidationData, SRVValidationStride, ShaderCodeValidationStridePredicate);
3309     Если (FoundIndex != INDEX_NONE)
3311       Объявляет — FString SRVName = GetSRVName(SRV, ViewIdentity);
3312       Объявляет — uint16 ExpectedStride = RHIShaderBase->DebugStrideValidationData[FoundIndex].Stride;
3313       Если (ExpectedStride != SRVValidationStride.Stride && SRV->GetDesc().Buffer.SRV.BufferType != FRHIViewDesc::EBufferType::AccelerationStructure)
3316         Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Buffer stride for \"%s\" must match structure size declared in the shader"), RHIShaderBase->GetShaderName(), *SRVName);
3317         Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, HLSL size: %d, Buffer Size: %d"), BindIndex, ExpectedStride, SRVValidationStride.Stride)
3318         Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3323     Если (!RHIShaderBase->DebugSRVTypeValidationData.Num())
3324       Завершает вызов без значения
3326     Объявляет — static const auto ShaderCodeValidationTypePredicate = [](const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; };
3328     Объявляет — FShaderCodeValidationType SRVValidationType = { BindIndex , EShaderCodeResourceBindingType::Invalid };
3329     Записывает в FoundIndex значение Algo::BinarySearch(RHIShaderBase->DebugSRVTypeValidationData, SRVValidationType, ShaderCodeValidationTypePredicate)
3331     Если (FoundIndex != INDEX_NONE)
3333       Объявляет — EShaderCodeResourceBindingType ExpectedType = RHIShaderBase->DebugSRVTypeValidationData[FoundIndex].Type;
3335       Если (SRV->IsTexture())
3337         Если (!ValidateDimension(ExpectedType, SRV->GetDesc().Texture.SRV.Dimension, SRV->GetDesc().Texture.SRV.Plane, true))
3339           Объявляет — FString SRVName = GetSRVName(SRV, ViewIdentity);
3340           Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Dimension for SRV \"%s\" must match type declared in the shader"), RHIShaderBase->GetShaderName(), *SRVName);
3341           Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, HLSL Type: %s, Actual Dimension: %s"), BindIndex, GetShaderCodeResourceBindingTypeName(ExpectedType), FRHIViewDesc::GetTextureDimensionString(SRV->GetDesc().Texture.SRV.Dimension))
3345           Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3348       Иначе
3348         Если (SRV->IsBuffer())
3350           Если (!ValidateBuffer(ExpectedType, SRV->GetDesc().Buffer.SRV.BufferType, true))
3352             Объявляет — FString SRVName = GetSRVName(SRV, ViewIdentity);
3353             Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Buffer type for SRV \"%s\" must match buffer type declared in the shader"), RHIShaderBase->GetShaderName(), *SRVName);
3354             Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, HLSL Type: %s, Actual Type: %s"), BindIndex, GetShaderCodeResourceBindingTypeName(ExpectedType), FRHIViewDesc::GetBufferTypeString(SRV->GetDesc().Buffer.SRV.BufferType))
3358             Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3362     Иначе
3364       Объявляет — FString SRVName = GetSRVName(SRV, ViewIdentity);
3365       Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: No bind point found for SRV \"%s\" possible UAV/SRV mismatch"), RHIShaderBase->GetShaderName(), *SRVName);
3366       Если (SRV->IsTexture())
3368         Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, Type: %s"), BindIndex, FRHIViewDesc::GetTextureDimensionString(SRV->GetDesc().Texture.SRV.Dimension))
3372       Иначе
3374         Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, Type: %s"), BindIndex, FRHIViewDesc::GetBufferTypeString(SRV->GetDesc().Buffer.SRV.BufferType))
3378       Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
```

<a id="sym-1514523"></a>

## RHIValidation::ValidateShaderResourceView::__anon90b724b30e02

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3290 · function

```
FString RHIValidation::ValidateShaderResourceView::__anon90b724b30e02(const FRHIShaderResourceView* SRV, auto& ViewIdentity)
```

Лямбда AST · строки 3290–3302

```
3289 Захват лямбды — []
3291 Объявляет — FString SRVName;
3292 Если (ViewIdentity.Resource)
3294   Записывает в SRVName значение ViewIdentity.Resource->GetDebugName()
3296 Если (SRVName.IsEmpty())
3298   Записывает в SRVName значение SRV->GetOwnerName().ToString()
3301 Возвращает SRVName
```

<a id="sym-1514524"></a>

## RHIValidation::ValidateShaderResourceView::__anon90b724b30f02

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3305 · function

```
bool RHIValidation::ValidateShaderResourceView::__anon90b724b30f02(const FShaderCodeValidationStride& lhs, const FShaderCodeValidationStride& rhs)
```

Лямбда AST · строки 3305–3305

```
3305 Захват лямбды — []
3305 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1514525"></a>

## RHIValidation::ValidateShaderResourceView::__anon90b724b31002

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3326 · function

```
bool RHIValidation::ValidateShaderResourceView::__anon90b724b31002(const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs)
```

Лямбда AST · строки 3326–3326

```
3326 Захват лямбды — []
3326 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1514526"></a>

## RHIValidation::ValidateShaderResourceView

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3385 · function

```
void RHIValidation::ValidateShaderResourceView(const FRHIShader * RHIShaderBase,uint32 BindIndex,const FRHITexture * Texture)
```

AST · строки 3385–3426

```
3387 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
3388   Если (Texture)
3391     Если (!RHIShaderBase->DebugSRVTypeValidationData.Num())
3392       Завершает вызов без значения
3394     Объявляет — static const auto ShaderCodeValidationTypePredicate = [](const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; };
3396     Объявляет — FShaderCodeValidationType SRVValidationType = { BindIndex , EShaderCodeResourceBindingType::Invalid };
3397     Объявляет — int32 FoundIndex = Algo::BinarySearch(RHIShaderBase->DebugSRVTypeValidationData, SRVValidationType, ShaderCodeValidationTypePredicate);
3399     Если (FoundIndex != INDEX_NONE)
3401       Объявляет — EShaderCodeResourceBindingType ExpectedType = RHIShaderBase->DebugSRVTypeValidationData[FoundIndex].Type;
3403       Если (!ValidateDimension(ExpectedType, Texture->GetDesc().Dimension, true))
3405         Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Dimension for Texture %s at BindIndex \"%d\" must match type declared in the shader"), RHIShaderBase->GetShaderName(), *Texture->GetName().ToString(), BindIndex);
3409         Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, HLSL Type: %s, Actual Dimension: %s"), BindIndex, GetShaderCodeResourceBindingTypeName(ExpectedType), GetTextureDimensionString(Texture->GetDesc().Dimension))
3413         Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3416     Иначе
3418       Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: No bind point found at BindIndex \"%d\" possible UAV/SRV mismatch"), RHIShaderBase->GetShaderName(), BindIndex);
3419       Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, Type: %s"), BindIndex, GetTextureDimensionString(Texture->GetDesc().Dimension))
3422       Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
```

<a id="sym-1514527"></a>

## RHIValidation::ValidateShaderResourceView::__anon90b724b31102

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3394 · function

```
bool RHIValidation::ValidateShaderResourceView::__anon90b724b31102(const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs)
```

Лямбда AST · строки 3394–3394

```
3394 Захват лямбды — []
3394 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1514528"></a>

## RHIValidation::ValidateUnorderedAccessView

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3429 · function

```
void RHIValidation::ValidateUnorderedAccessView(const FRHIShader * RHIShaderBase,uint32 BindIndex,const FRHIUnorderedAccessView * UAV)
```

AST · строки 3429–3512

```
3431 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
3432   Если (UAV)
3434     Объявляет — auto const ViewIdentity = UAV->GetViewIdentity();
3436     Объявляет — static const auto GetUAVName = [](const FRHIUnorderedAccessView* UAV, auto& ViewIdentity) -> FString { FString UAVName; if (ViewIdentity.Resource) { UAVName = ViewIdentity.Resource->GetDebugName(); } if (UAVName.IsEmpty()) { UAVName = UAV->GetOwnerName().ToString(); } return UAVName; };
3452     Если (!RHIShaderBase->DebugUAVTypeValidationData.Num())
3453       Завершает вызов без значения
3455     Объявляет — static const auto ShaderCodeValidationTypePredicate = [](const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; };
3457     Объявляет — FShaderCodeValidationType SRVValidationType = { BindIndex , EShaderCodeResourceBindingType::Invalid };
3458     Объявляет — int32 FoundIndex = Algo::BinarySearch(RHIShaderBase->DebugUAVTypeValidationData, SRVValidationType, ShaderCodeValidationTypePredicate);
3460     Если (FoundIndex != INDEX_NONE)
3462       Объявляет — EShaderCodeResourceBindingType ExpectedType = RHIShaderBase->DebugUAVTypeValidationData[FoundIndex].Type;
3464       Если (UAV->IsTexture())
3466         Если (!ValidateDimension(ExpectedType, UAV->GetDesc().Texture.UAV.Dimension, UAV->GetDesc().Texture.UAV.Plane, false))
3468           Объявляет — FString UAVName = GetUAVName(UAV, ViewIdentity);
3469           Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Dimension for UAV \"%s\" must match type declared in the shader"), RHIShaderBase->GetShaderName(), *UAVName);
3470           Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, HLSL Type: %s, Actual Dimension: %s"), BindIndex, GetShaderCodeResourceBindingTypeName(ExpectedType), FRHIViewDesc::GetTextureDimensionString(UAV->GetDesc().Texture.SRV.Dimension))
3474           Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3477       Иначе
3477         Если (UAV->IsBuffer())
3479           Если (!ValidateBuffer(ExpectedType, UAV->GetDesc().Buffer.UAV.BufferType, false))
3481             Объявляет — FString UAVName = GetUAVName(UAV, ViewIdentity);
3482             Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Buffer type for UAV \"%s\" must match buffer type declared in the shader"), RHIShaderBase->GetShaderName(), *UAVName);
3483             Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, HLSL Type: %s, Actual Type: %s"), BindIndex, GetShaderCodeResourceBindingTypeName(ExpectedType), FRHIViewDesc::GetBufferTypeString(UAV->GetDesc().Buffer.UAV.BufferType))
3487             Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3491     Иначе
3493       Объявляет — FString UAVName = GetUAVName(UAV, ViewIdentity);
3494       Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: No bind point found for UAV \"%s\" possible UAV/SRV mismatch"), RHIShaderBase->GetShaderName(), *UAVName);
3496       Если (UAV->IsTexture())
3498         Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, Type: %s"), BindIndex, FRHIViewDesc::GetTextureDimensionString(UAV->GetDesc().Texture.SRV.Dimension))
3502       Иначе
3504         Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, Type: %s"), BindIndex, FRHIViewDesc::GetBufferTypeString(UAV->GetDesc().Buffer.SRV.BufferType))
3508       Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
```

<a id="sym-1514529"></a>

## RHIValidation::ValidateUnorderedAccessView::__anon90b724b31202

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3437 · function

```
FString RHIValidation::ValidateUnorderedAccessView::__anon90b724b31202(const FRHIUnorderedAccessView* UAV, auto& ViewIdentity)
```

Лямбда AST · строки 3437–3449

```
3436 Захват лямбды — []
3438 Объявляет — FString UAVName;
3439 Если (ViewIdentity.Resource)
3441   Записывает в UAVName значение ViewIdentity.Resource->GetDebugName()
3443 Если (UAVName.IsEmpty())
3445   Записывает в UAVName значение UAV->GetOwnerName().ToString()
3448 Возвращает UAVName
```

<a id="sym-1514530"></a>

## RHIValidation::ValidateUnorderedAccessView::__anon90b724b31302

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3455 · function

```
bool RHIValidation::ValidateUnorderedAccessView::__anon90b724b31302(const FShaderCodeValidationType& lhs, const FShaderCodeValidationType& rhs)
```

Лямбда AST · строки 3455–3455

```
3455 Захват лямбды — []
3455 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1514531"></a>

## RHIValidation::ValidateUniformBuffer

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3515 · function

```
void RHIValidation::ValidateUniformBuffer(const FRHIShader * RHIShaderBase,uint32 BindIndex,FRHIUniformBuffer * UB)
```

AST · строки 3515–3560

```
3517 Если (!UB)
3519   Завершает вызов без значения
3522 Объявляет — const FRHIUniformBufferLayout& Layout = UB->GetLayout();
3524 Объявляет — const TArray<uint32>& LayoutHashes = RHIShaderBase->GetShaderResourceTable().ResourceTableLayoutHashes;
3525 Если (BindIndex >= (uint32)LayoutHashes.Num())
3527   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Invalid bind index %u for uniform buffer \"%s\" (UB table size: %d)"), RHIShaderBase->GetShaderName(), BindIndex, *Layout.GetDebugName(), LayoutHashes.Num());
3528   Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3529   Завершает вызов без значения
3532 Объявляет — uint32 ShaderTableHash = LayoutHashes[BindIndex];
3533 Объявляет — uint32 UniformBufferHash = Layout.GetHash();
3534 Если (ShaderTableHash != 0 && UniformBufferHash != ShaderTableHash)
3536   Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Invalid layout hash %u for uniform buffer \"%s\" at bind index %u, expecting %u"), RHIShaderBase->GetShaderName(), UniformBufferHash, *Layout.GetDebugName(), BindIndex, ShaderTableHash);
3537   Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
3540 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
3543   Объявляет — static const auto ShaderCodeValidationUBSizePredicate = [](const FShaderCodeValidationUBSize& lhs, const FShaderCodeValidationUBSize& rhs) -> bool { return lhs.BindPoint < rhs.BindPoint; };
3545   Объявляет — FShaderCodeValidationUBSize SRVValidationSize = { BindIndex , 0 };
3546   Объявляет — int32 FoundIndex = Algo::BinarySearch(RHIShaderBase->DebugUBSizeValidationData, SRVValidationSize, ShaderCodeValidationUBSizePredicate);
3547   Если (FoundIndex != INDEX_NONE)
3549     Объявляет — uint32_t Size = RHIShaderBase->DebugUBSizeValidationData[FoundIndex].Size;
3551     Если (Size > 0 && Size > UB->GetSize())
3553       Объявляет — FString ErrorMessage = FString::Printf(TEXT("Shader %s: Uniform buffer \"%s\" has unexpected size"), RHIShaderBase->GetShaderName(), *Layout.GetDebugName());
3554       Обновляет ErrorMessage операцией += с FString::Printf(TEXT("\nBind point: %d, HLSL size: %d, Actual size: %d"), BindIndex, Size, UB->GetSize())
3555       Вызывает RHI_VALIDATION_CHECK(false, *ErrorMessage)
```

<a id="sym-1514532"></a>

## RHIValidation::ValidateUniformBuffer::__anon90b724b31402

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3543 · function

```
bool RHIValidation::ValidateUniformBuffer::__anon90b724b31402(const FShaderCodeValidationUBSize& lhs, const FShaderCodeValidationUBSize& rhs)
```

Лямбда AST · строки 3543–3543

```
3543 Захват лямбды — []
3543 Возвращает lhs.BindPoint < rhs.BindPoint
```

<a id="sym-1514533"></a>

## FValidationTransientResourceAllocator::~FValidationTransientResourceAllocator

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3578 · function

```
FValidationTransientResourceAllocator::~FValidationTransientResourceAllocator()
```

AST · строки 3578–3581

```
3580 Вызывает checkf(!RHIAllocator, TEXT("Release was not called on FRHITransientResourceAllocator."))
```

<a id="sym-1514534"></a>

## FValidationTransientResourceAllocator::SetCreateMode

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3583 · function

```
void FValidationTransientResourceAllocator::SetCreateMode(ERHITransientResourceCreateMode InCreateMode)
```

AST · строки 3583–3586

```
3584 Пустое тело функции.
```

<a id="sym-1514535"></a>

## FValidationTransientResourceAllocator::CreateTexture

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3588 · function

```
FRHITransientTexture * FValidationTransientResourceAllocator::CreateTexture(const FRHITextureCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 3588–3622

```
3590 Вызывает check(FRHITextureCreateInfo::CheckValidity(InCreateInfo, InDebugName))
3592 Объявляет — FRHITransientTexture* TransientTexture = RHIAllocator->CreateTexture(InCreateInfo, InDebugName, Fences);
3594 Если (!TransientTexture)
3596   Возвращает nullptr
3599 Объявляет — FRHITexture* RHITexture = TransientTexture->GetRHI();
3601 Вызывает checkf(!AllocatedResourceMap.Contains(RHITexture), TEXT("Platform RHI returned an FRHITexture (0x%p) which was already in use by another transient texture resource on this allocator (0x%p)."), RHITexture, this)
3602 Вызывает AllocatedResourceMap.Add(RHITexture, { InDebugName, FAllocatedResourceData::EType::Texture })
3604 Объявляет — RHIValidation::FResource* Resource = RHITexture->GetTrackerResource();
3605 Вызывает check(Resource)
3607 Если (!Resource->IsBarrierTrackingInitialized())
3609   Вызывает RHITexture->InitBarrierTracking(InCreateInfo.NumMips, InCreateInfo.ArraySize * (InCreateInfo.IsTextureCube() ? 6 : 1), InCreateInfo.Format, InCreateInfo.Flags, ERHIAccess::Discard, InDebugName)
3611 Иначе
3614   Вызывает RHITexture->CheckValidationLayout(InCreateInfo.NumMips, InCreateInfo.ArraySize * (InCreateInfo.IsTextureCube() ? 6 : 1), InCreateInfo.Format)
3618   Вызывает PendingPipelineOps[ERHIPipeline::Graphics].Emplace(RHIValidation::FOperation::InitTransient(Resource, InDebugName))
3621 Возвращает TransientTexture
```

<a id="sym-1514536"></a>

## FValidationTransientResourceAllocator::CreateBuffer

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3624 · function

```
FRHITransientBuffer * FValidationTransientResourceAllocator::CreateBuffer(const FRHIBufferCreateInfo & InCreateInfo,const TCHAR * InDebugName,const FRHITransientAllocationFences & Fences)
```

AST · строки 3624–3654

```
3626 Объявляет — FRHITransientBuffer* TransientBuffer = RHIAllocator->CreateBuffer(InCreateInfo, InDebugName, Fences);
3628 Если (!TransientBuffer)
3630   Возвращает nullptr
3633 Объявляет — FRHIBuffer* RHIBuffer = TransientBuffer->GetRHI();
3635 Вызывает checkf(!AllocatedResourceMap.Contains(RHIBuffer), TEXT("Platform RHI returned an FRHIBuffer (0x%p) which was already in use by another transient buffer resource on this allocator (0x%p)."), RHIBuffer, this)
3636 Вызывает AllocatedResourceMap.Add(RHIBuffer, { InDebugName, FAllocatedResourceData::EType::Buffer })
3638 Если (!RHIBuffer->IsBarrierTrackingInitialized())
3640   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(InDebugName, InCreateInfo) .SetInitialState(ERHIAccess::Discard);
3644   Вызывает RHIBuffer->InitBarrierTracking(CreateDesc)
3646 Иначе
3650   Вызывает PendingPipelineOps[ERHIPipeline::Graphics].Emplace(RHIValidation::FOperation::InitTransient(RHIBuffer, InDebugName))
3653 Возвращает TransientBuffer
```

<a id="sym-1514537"></a>

## FValidationTransientResourceAllocator::DeallocateMemory

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3656 · function

```
void FValidationTransientResourceAllocator::DeallocateMemory(FRHITransientTexture * InTransientTexture,const FRHITransientAllocationFences & Fences)
```

AST · строки 3656–3664

```
3658 Вызывает check(InTransientTexture)
3660 Вызывает RHIAllocator->DeallocateMemory(InTransientTexture, Fences)
3662 Вызывает checkf(AllocatedResourceMap.Contains(InTransientTexture->GetRHI()), TEXT("DeallocateMemory called on texture %s, but it is not marked as allocated."), InTransientTexture->GetName())
3663 Вызывает AllocatedResourceMap.Remove(InTransientTexture->GetRHI())
```

<a id="sym-1514538"></a>

## FValidationTransientResourceAllocator::DeallocateMemory

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3666 · function

```
void FValidationTransientResourceAllocator::DeallocateMemory(FRHITransientBuffer * InTransientBuffer,const FRHITransientAllocationFences & Fences)
```

AST · строки 3666–3674

```
3668 Вызывает check(InTransientBuffer)
3670 Вызывает RHIAllocator->DeallocateMemory(InTransientBuffer, Fences)
3672 Вызывает checkf(AllocatedResourceMap.Contains(InTransientBuffer->GetRHI()), TEXT("DeallocateMemory called on buffer %s, but it is not marked as allocated."), InTransientBuffer->GetName())
3673 Вызывает AllocatedResourceMap.Remove(InTransientBuffer->GetRHI())
```

<a id="sym-1514539"></a>

## FValidationTransientResourceAllocator::Flush

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3676 · function

```
void FValidationTransientResourceAllocator::Flush(FRHICommandListImmediate & RHICmdList,FRHITransientAllocationStats * OutHeapStats)
```

AST · строки 3676–3693

```
3679 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
3681   Если (PendingPipelineOps[Pipeline].Num())
3683     Объявляет — FRHICommandListScopedPipeline Scope(RHICmdList, Pipeline);
3684     Вызывает RHICmdList.EnqueueLambda([Pipeline, PendingOps = MoveTemp(PendingPipelineOps[Pipeline])](FRHICommandListImmediate& InRHICmdList) { IRHIComputeContext& Context = InRHICmdList.GetComputeContext().GetLowestLevelContext(); Context.Tracker->AddOps(PendingOps); })
3692 Вызывает RHIAllocator->Flush(RHICmdList, OutHeapStats)
```

<a id="sym-1514540"></a>

## FValidationTransientResourceAllocator::Flush::__anon90b724b31502

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3685 · function

```
FValidationTransientResourceAllocator::Flush::__anon90b724b31502(FRHICommandListImmediate& InRHICmdList)
```

Лямбда AST · строки 3685–3688

```
3684 Захват лямбды — [Pipeline, PendingOps = MoveTemp(PendingPipelineOps[Pipeline])]
3686 Объявляет — IRHIComputeContext& Context = InRHICmdList.GetComputeContext().GetLowestLevelContext();
3687 Вызывает Context.Tracker->AddOps(PendingOps)
```

<a id="sym-1514541"></a>

## FValidationTransientResourceAllocator::Release

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3695 · function

```
void FValidationTransientResourceAllocator::Release(FRHICommandListImmediate & RHICmdList)
```

AST · строки 3695–3700

```
3697 Вызывает RHIAllocator->Release(RHICmdList)
3698 Записывает в RHIAllocator значение nullptr
3699 Операция — delete this
```

<a id="sym-1514542"></a>

## ValidateShaderParameters

Source/Runtime/RHI/Private/RHIValidation.cpp, строка 3702 · function

```
void ValidateShaderParameters(FRHIShader * RHIShader,RHIValidation::FTracker * Tracker,RHIValidation::FStaticUniformBuffers & StaticUniformBuffers,RHIValidation::FStageBoundUniformBuffers & BoundUniformBuffers,TConstArrayView<FRHIShaderParameterResource> InParameters,ERHIAccess InRequiredAccess,RHIValidation::EUAVMode InRequiredUAVMode)
```

AST · строки 3702–3830

```
3704 Перебор — for (const FRHIShaderParameterResource& Parameter : InParameters)
3706   Выбор ветви — switch (Parameter.Type)
3708     Ветка FRHIShaderParameterResource::EType::Texture
3709       Если (FRHITexture* Texture = static_cast<FRHITexture*>(Parameter.Resource))
3711         Если (GRHIValidationEnabled)
3713           Вызывает RHIValidation::ValidateShaderResourceView(RHIShader, Parameter.Index, Texture)
3715         Вызывает Tracker->Assert(Texture->GetWholeResourceIdentitySRV(), InRequiredAccess)
3717       Выходит из ближайшего цикла или switch — break;
3718     Ветка FRHIShaderParameterResource::EType::ResourceView
3719       Если (FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Parameter.Resource))
3721         Если (GRHIValidationEnabled)
3723           Вызывает RHIValidation::ValidateShaderResourceView(RHIShader, Parameter.Index, SRV)
3725         Вызывает Tracker->Assert(SRV->GetViewIdentity(), InRequiredAccess)
3727       Выходит из ближайшего цикла или switch — break;
3728     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
3729       Если (FRHIUnorderedAccessView* UAV = static_cast<FRHIUnorderedAccessView*>(Parameter.Resource))
3731         Если (GRHIValidationEnabled)
3733           Вызывает RHIValidation::ValidateUnorderedAccessView(RHIShader, Parameter.Index, UAV)
3735         Вызывает Tracker->AssertUAV(static_cast<FRHIUnorderedAccessView*>(Parameter.Resource), InRequiredUAVMode, Parameter.Index)
3737       Выходит из ближайшего цикла или switch — break;
3738     Ветка FRHIShaderParameterResource::EType::Sampler
3740       Выходит из ближайшего цикла или switch — break;
3741     Ветка FRHIShaderParameterResource::EType::UniformBuffer
3742       Если (FRHIUniformBuffer* UniformBuffer = static_cast<FRHIUniformBuffer*>(Parameter.Resource))
3744         Если (GRHIValidationEnabled)
3746           Вызывает RHIValidation::ValidateUniformBuffer(RHIShader, Parameter.Index, UniformBuffer)
3749         Вызывает BoundUniformBuffers.Bind(Parameter.Index, UniformBuffer)
3750         Вызывает StaticUniformBuffers.ValidateSetShaderUniformBuffer(UniformBuffer)
3752       Выходит из ближайшего цикла или switch — break;
3753     Ветка FRHIShaderParameterResource::EType::ResourceCollection
3754       Если (const FRHIResourceCollection* ResourceCollection = static_cast<const FRHIResourceCollection*>(Parameter.Resource))
3756         Перебор — for (const FRHIResourceCollectionMember& Member : ResourceCollection->GetMembers())
3758           Выбор ветви — switch (Member.Type)
3760             Ветка FRHIResourceCollectionMember::EType::Texture
3761               Если (FRHITexture* Texture = static_cast<FRHITexture*>(Member.Resource))
3763                 Вызывает Tracker->Assert(Texture->GetWholeResourceIdentitySRV(), InRequiredAccess)
3765               Выходит из ближайшего цикла или switch — break;
3766             Ветка FRHIResourceCollectionMember::EType::TextureReference
3767               Если (FRHITextureReference* Texture = static_cast<FRHITextureReference*>(Member.Resource))
3769                 Вызывает Tracker->Assert(Texture->GetWholeResourceIdentitySRV(), InRequiredAccess)
3771               Выходит из ближайшего цикла или switch — break;
3772             Ветка FRHIResourceCollectionMember::EType::ShaderResourceView
3773               Если (FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Member.Resource))
3775                 Вызывает Tracker->Assert(SRV->GetViewIdentity(), InRequiredAccess)
3777               Выходит из ближайшего цикла или switch — break;
3778             Ветка default
3779               Выходит из ближайшего цикла или switch — break;
3783       Выходит из ближайшего цикла или switch — break;
3784     Ветка FRHIShaderParameterResource::EType::DescriptorRange
3785       Если (const FRHIDescriptorRange* DescriptorRange = static_cast<const FRHIDescriptorRange*>(Parameter.Resource))
3787         Если (GRHIValidationEnabled)
3789           Вызывает RHI_VALIDATION_CHECK(DescriptorRange->IsValid(), TEXT("Descriptor range bound to shader is not valid. Allocation may have failed."))
3793         Цикл — for (int32 ResourceIndex = 0; ResourceIndex < DescriptorRange->GetNumResources(); ResourceIndex++)
3795           Объявляет — const FRHIDescriptorResource Resource = DescriptorRange->GetResource(ResourceIndex);
3796           Выбор ветви — switch (Resource.Type)
3798             Ветка FRHIDescriptorResource::EType::None
3799               Выходит из ближайшего цикла или switch — break;
3800             Ветка FRHIDescriptorResource::EType::Texture
3801               Если (FRHITexture* Texture = static_cast<FRHITexture*>(Resource.Resource))
3803                 Вызывает Tracker->Assert(Texture->GetWholeResourceIdentitySRV(), InRequiredAccess)
3805               Выходит из ближайшего цикла или switch — break;
3806             Ветка FRHIDescriptorResource::EType::ResourceView
3807               Если (FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Resource.Resource))
3809                 Вызывает Tracker->Assert(SRV->GetViewIdentity(), InRequiredAccess)
3811               Выходит из ближайшего цикла или switch — break;
3812             Ветка FRHIDescriptorResource::EType::UnorderedAccessView
3813               Если (FRHIUnorderedAccessView* UAV = static_cast<FRHIUnorderedAccessView*>(Resource.Resource))
3815                 Вызывает Tracker->AssertUAV(UAV, InRequiredUAVMode, Parameter.Index)
3817               Выходит из ближайшего цикла или switch — break;
3818             Ветка default
3819               Вызывает checkf(false, TEXT("Unhandled DescriptorRange resource type: %d"), static_cast<int32>(Resource.Type))
3820               Выходит из ближайшего цикла или switch — break;
3824       Выходит из ближайшего цикла или switch — break;
3825     Ветка default
3826       Вызывает checkf(false, TEXT("Unhandled resource type?"))
3827       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1514543"></a>

## RenderTracing::SetChannels

Source/Runtime/RHI/Private/RenderTracing.cpp, строка 24 · function

```
void RenderTracing::SetChannels(IConsoleVariable * CVar)
```

AST · строки 24–57

```
26 Объявляет — FString ChannelString;
27 Если (!FParse::Value(FCommandLine::Get(), TEXT("-rendertracechannels="), ChannelString, false))
29   Записывает в ChannelString значение CVar->GetString()
32 Записывает в GRenderTracingChannels значение ERenderTracingChannels::None
34 Объявляет — FStringView Trimmed = FStringView(ChannelString).TrimStartAndEnd();
35 Если (Trimmed.IsEmpty() || Trimmed.Equals(TEXT("none"), ESearchCase::IgnoreCase))
37   Вызывает UE_LOGF(LogRHI, Log, "Render tracing: all channels disabled.")
38   Завершает вызов без значения
41 Вызывает UE::String::ParseTokens(Trimmed, TEXT(','), [](FStringView Token) { FStringView Name = Token.TrimStartAndEnd(); if (Name.Equals(TEXT("RDGPasses"), ESearchCase::IgnoreCase)) { GRenderTracingChannels |= ERenderTracingChannels::RDGPasses; } else if (Name.Equals(TEXT("RHICmdLists"), ESearchCase::IgnoreCase)) { GRenderTracingChannels |= ERenderTracingChannels::RHICmdLists; } else if (Name.Equals(TEXT("RHITranslation"), ESearchCase::IgnoreCase)) { GRenderTracingChannels |= ERenderTracingChannels::RHITranslation; } else if (Name.Equals(TEXT("RHISubmission"), ESearchCase::IgnoreCase)) { GRenderTracingChannels |= ERenderTracingChannels::RHISubmission; } else if (Name.Equals(TEXT("Submission"), ESearchCase::IgnoreCase)) { GRenderTracingChannels |= ERenderTracingChannels::Submission; } else if (Name.Equals(TEXT("All"), ESearchCase::IgnoreCase)) { GRenderTracingChannels |= ERenderTracingChannels::All; } else { UE_LOGF(LogRHI, Warning, "Unknown render tracing channel '%.*ls', ignoring.", Name.Len(), Name.GetData()); } })
56 Вызывает UE_LOGF(LogRHI, Log, "Render tracing channels set: '%ls' -> 0x%llx", *ChannelString, static_cast<uint64>(GRenderTracingChannels))
```

<a id="sym-1514544"></a>

## RenderTracing::SetChannels::__anonc188e38d0102

Source/Runtime/RHI/Private/RenderTracing.cpp, строка 42 · function

```
RenderTracing::SetChannels::__anonc188e38d0102(FStringView Token)
```

Лямбда AST · строки 42–54

```
41 Захват лямбды — []
43 Объявляет — FStringView Name = Token.TrimStartAndEnd();
44 Если (Name.Equals(TEXT("RDGPasses"), ESearchCase::IgnoreCase))
44   Обновляет GRenderTracingChannels операцией |= с ERenderTracingChannels::RDGPasses
45 Иначе
45   Если (Name.Equals(TEXT("RHICmdLists"), ESearchCase::IgnoreCase))
45     Обновляет GRenderTracingChannels операцией |= с ERenderTracingChannels::RHICmdLists
46   Иначе
46     Если (Name.Equals(TEXT("RHITranslation"), ESearchCase::IgnoreCase))
46       Обновляет GRenderTracingChannels операцией |= с ERenderTracingChannels::RHITranslation
47     Иначе
47       Если (Name.Equals(TEXT("RHISubmission"), ESearchCase::IgnoreCase))
47         Обновляет GRenderTracingChannels операцией |= с ERenderTracingChannels::RHISubmission
48       Иначе
48         Если (Name.Equals(TEXT("Submission"), ESearchCase::IgnoreCase))
48           Обновляет GRenderTracingChannels операцией |= с ERenderTracingChannels::Submission
49         Иначе
49           Если (Name.Equals(TEXT("All"), ESearchCase::IgnoreCase))
49             Обновляет GRenderTracingChannels операцией |= с ERenderTracingChannels::All
50           Иначе
52             Вызывает UE_LOGF(LogRHI, Warning, "Unknown render tracing channel '%.*ls', ignoring.", Name.Len(), Name.GetData())
```

<a id="sym-1514545"></a>

## RenderTracing::Initialize

Source/Runtime/RHI/Private/RenderTracing.cpp, строка 71 · function

```
void RenderTracing::Initialize()
```

AST · строки 71–74

```
73 Вызывает SetChannels(CVarRenderTraceChannels.AsVariable())
```

<a id="sym-1514546"></a>

## RenderTracing::IsEnabled

Source/Runtime/RHI/Private/RenderTracing.cpp, строка 76 · function

```
bool RenderTracing::IsEnabled(ERenderTracingChannels ChannelMask)
```

AST · строки 76–79

```
78 Возвращает EnumHasAnyFlags(GRenderTracingChannels, ChannelMask) && UE_TRACE_CHANNELEXPR_IS_ENABLED(RenderTraceChannel)
```

<a id="sym-1514547"></a>

## GetOverrideRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 39 · function

```
FOverrideRHI * GetOverrideRHI()
```

AST · строки 39–64

```
41 Объявляет — static bool bHasChecked = false;
42 Объявляет — static FOverrideRHI* Override = nullptr;
43 Если (bHasChecked)
45   Возвращает Override
47 Записывает в bHasChecked значение true
49 Ветка препроцессора — #if ALLOW_OTHER_PLATFORM_CONFIG
50   Объявляет — FString OverrideRHIPlatformName;
51   Если (FParse::Value(FCommandLine::Get(), TEXT("PlatformRHI="), OverrideRHIPlatformName))
53     Записывает в Override значение new FOverrideRHI
54     Объявляет — FConfigCacheIni* Config = FConfigCacheIni::ForPlatform(*OverrideRHIPlatformName);
55     Вызывает Config->GetString(TEXT("ImportedRHI"), TEXT("ModuleName"), Override->ModuleName, GEngineIni)
56     Вызывает Config->GetString(TEXT("ImportedRHI"), TEXT("ModuleName"), Override->RHIName, GEngineIni)
57     Вызывает Config->GetString(TEXT("ImportedRHI"), TEXT("RHIName"), Override->RHIName, GEngineIni)
58     Объявляет — FString FeatureLevel;
59     Вызывает Config->GetString(TEXT("ImportedRHI"), TEXT("FeatureLevel"), FeatureLevel, GEngineIni)
60     Вызывает GetFeatureLevelFromName(FeatureLevel, Override->FeatureLevel)
63 Возвращает Override
```

<a id="sym-1514548"></a>

## GetLogName

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 67 · function

```
const TCHAR * GetLogName(EWindowsRHI InWindowsRHI)
```

AST · строки 67–78

```
69 Выбор ветви — switch (InWindowsRHI)
71   Ветка EWindowsRHI::D3D11
71     Возвращает TEXT("D3D11")
72   Ветка EWindowsRHI::D3D12
72     Возвращает TEXT("D3D12")
73   Ветка EWindowsRHI::Vulkan
73     Возвращает TEXT("Vulkan")
74   Ветка EWindowsRHI::OpenGL
74     Возвращает TEXT("OpenGL")
75   Ветка EWindowsRHI::Imported
75     Возвращает *GetOverrideRHI()->RHIName
76   Ветка default
76     Возвращает TEXT("<unknown>")
```

<a id="sym-1514549"></a>

## GetTextName

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 80 · function

```
FText GetTextName(EWindowsRHI InWindowsRHI)
```

AST · строки 80–91

```
82 Выбор ветви — switch (InWindowsRHI)
84   Ветка EWindowsRHI::D3D11
84     Возвращает LOCTEXT("D3D11", "DirectX 11")
85   Ветка EWindowsRHI::D3D12
85     Возвращает LOCTEXT("D3D12", "DirectX 12")
86   Ветка EWindowsRHI::Vulkan
86     Возвращает LOCTEXT("Vulkan", "Vulkan")
87   Ветка EWindowsRHI::OpenGL
87     Возвращает LOCTEXT("OpenGL", "OpenGL")
88   Ветка EWindowsRHI::Imported
88     Возвращает FText::FromString(GetOverrideRHI()->RHIName)
89   Ветка default
89     Возвращает LOCTEXT("UnknownRHI", "<Unknown>")
```

<a id="sym-1514550"></a>

## GetLogName

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 93 · function

```
const TCHAR * GetLogName(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 93–102

```
95 Выбор ветви — switch (InFeatureLevel)
97   Ветка ERHIFeatureLevel::ES3_1
97     Возвращает TEXT("ES3_1")
98   Ветка ERHIFeatureLevel::SM5
98     Возвращает TEXT("SM5")
99   Ветка ERHIFeatureLevel::SM6
99     Возвращает TEXT("SM6")
100   Ветка default
100     Возвращает TEXT("<unknown>")
```

<a id="sym-1514551"></a>

## GetTextName

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 104 · function

```
FText GetTextName(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 104–113

```
106 Выбор ветви — switch (InFeatureLevel)
108   Ветка ERHIFeatureLevel::ES3_1
108     Возвращает LOCTEXT("FeatureLevelES31", "ES3_1")
109   Ветка ERHIFeatureLevel::SM5
109     Возвращает LOCTEXT("FeatureLevelSM4", "SM5")
110   Ветка ERHIFeatureLevel::SM6
110     Возвращает LOCTEXT("FeatureLevelSM6", "SM6")
111   Ветка default
111     Возвращает LOCTEXT("FeatureLevelUnknown", "<unknown>")
```

<a id="sym-1514552"></a>

## IsPreferredRHIAllowed

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 137 · function

```
bool IsPreferredRHIAllowed()
```

AST · строки 137–147

```
139 Объявляет — bool bAllowPreferredRHI = GIsEditor || CVarForcePreferredRHISupport.GetValueOnGameThread();
140 Если (!bAllowPreferredRHI)
142   Записывает в bAllowPreferredRHI значение true
143   Вызывает GConfig->GetBool(TEXT("RHI"), TEXT("bUsePreferredRHI"), bAllowPreferredRHI, GEngineIni)
146 Возвращает bAllowPreferredRHI
```

<a id="sym-1514553"></a>

## IsSM5Allowed

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 149 · function

```
bool IsSM5Allowed()
```

AST · строки 149–160

```
151 Объявляет — bool bAllowSM5 = GIsEditor;
152 Если (!bAllowSM5)
154   Объявляет — bool bBlockSM5 = false;
155   Вызывает GConfig->GetBool(TEXT("RHI"), TEXT("bBlockSM5"), bBlockSM5, GEngineIni)
156   Записывает в bAllowSM5 значение !bBlockSM5
159 Возвращает bAllowSM5
```

<a id="sym-1514554"></a>

## ModuleNameFromWindowsRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 162 · function

```
const TCHAR * ModuleNameFromWindowsRHI(EWindowsRHI InWindowsRHI)
```

AST · строки 162–173

```
164 Выбор ветви — switch (InWindowsRHI)
166   Ветка default
166     Вызывает check(false)
167   Ветка EWindowsRHI::D3D11
167     Возвращает TEXT("D3D11RHI")
168   Ветка EWindowsRHI::D3D12
168     Возвращает TEXT("D3D12RHI")
169   Ветка EWindowsRHI::Vulkan
169     Возвращает TEXT("VulkanRHI")
170   Ветка EWindowsRHI::OpenGL
170     Возвращает TEXT("OpenGLDrv")
171   Ветка EWindowsRHI::Imported
171     Возвращает *GetOverrideRHI()->ModuleName
```

<a id="sym-1514555"></a>

## GetRHINameFromWindowsRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 175 · function

```
const TCHAR * GetRHINameFromWindowsRHI(EWindowsRHI InWindowsRHI)
```

AST · строки 175–186

```
177 Выбор ветви — switch (InWindowsRHI)
179   Ветка default
179     Вызывает check(false)
180   Ветка EWindowsRHI::D3D11
180     Возвращает TEXT("DirectX 11")
181   Ветка EWindowsRHI::D3D12
181     Возвращает TEXT("DirectX 12")
182   Ветка EWindowsRHI::Vulkan
182     Возвращает TEXT("Vulkan")
183   Ветка EWindowsRHI::OpenGL
183     Возвращает TEXT("OpenGL")
184   Ветка EWindowsRHI::Imported
184     Возвращает *GetOverrideRHI()->RHIName
```

<a id="sym-1514556"></a>

## GetRHINameFromWindowsRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 188 · function

```
FString GetRHINameFromWindowsRHI(EWindowsRHI InWindowsRHI,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 188–208

```
190 Выбор ветви — switch (InWindowsRHI)
192   Ветка EWindowsRHI::D3D12
193   Ветка default
195     Объявляет — FString FeatureLevelName;
196     Вызывает GetFeatureLevelName(InFeatureLevel, FeatureLevelName)
197     Возвращает FString::Printf(TEXT("%s (%s)"), GetLogName(InWindowsRHI), *FeatureLevelName)
199   Ветка EWindowsRHI::D3D11
199     Возвращает TEXT("DirectX 11")
200   Ветка EWindowsRHI::Vulkan
202     Объявляет — FString FeatureLevelName;
203     Вызывает GetFeatureLevelName(InFeatureLevel, FeatureLevelName)
204     Возвращает FString::Printf(TEXT("Vulkan (%s)"), *FeatureLevelName)
206   Ветка EWindowsRHI::OpenGL
206     Возвращает TEXT("OpenGL")
```

<a id="sym-1514557"></a>

## GetES31ModuleName

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 210 · function

```
const TCHAR * GetES31ModuleName(ERHIInterfaceType InterfaceType)
```

AST · строки 210–220

```
212 Выбор ветви — switch (InterfaceType)
214   Ветка default
214     Вызывает check(false)
215   Ветка ERHIInterfaceType::D3D11
215     Возвращает TEXT("ES31_D3D11RHI")
216   Ветка ERHIInterfaceType::D3D12
216     Возвращает TEXT("ES31_D3D12RHI")
217   Ветка ERHIInterfaceType::Vulkan
217     Возвращает TEXT("ES31_VulkanRHI")
218   Ветка ERHIInterfaceType::OpenGL
218     Возвращает TEXT("ES31_OpenGLDrv")
```

<a id="sym-1514558"></a>

## GetES31ModuleNameByString

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 222 · function

```
const TCHAR * GetES31ModuleNameByString(const TCHAR * RHIModuleName)
```

AST · строки 222–246

```
224 Если (FCString::Strcmp(RHIModuleName, ModuleNameFromWindowsRHI(EWindowsRHI::D3D11)) == 0)
226   Возвращает GetES31ModuleName(ERHIInterfaceType::D3D11)
229 Если (FCString::Strcmp(RHIModuleName, ModuleNameFromWindowsRHI(EWindowsRHI::D3D12)) == 0)
231   Возвращает GetES31ModuleName(ERHIInterfaceType::D3D12)
234 Если (FCString::Strcmp(RHIModuleName, ModuleNameFromWindowsRHI(EWindowsRHI::Vulkan)) == 0)
236   Возвращает GetES31ModuleName(ERHIInterfaceType::Vulkan)
239 Если (FCString::Strcmp(RHIModuleName, ModuleNameFromWindowsRHI(EWindowsRHI::OpenGL)) == 0)
241   Возвращает GetES31ModuleName(ERHIInterfaceType::OpenGL)
244 Вызывает check(false)
245 Возвращает RHIModuleName
```

<a id="sym-1514559"></a>

## GetDefaultFeatureLevelForRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 248 · function

```
ERHIFeatureLevel::Type GetDefaultFeatureLevelForRHI(EWindowsRHI InWindowsRHI)
```

AST · строки 248–259

```
250 Выбор ветви — switch (InWindowsRHI)
252   Ветка EWindowsRHI::D3D11
252     Возвращает ERHIFeatureLevel::SM5
253   Ветка EWindowsRHI::D3D12
253     Возвращает ERHIFeatureLevel::SM5
254   Ветка EWindowsRHI::Vulkan
254     Возвращает ERHIFeatureLevel::SM5
255   Ветка EWindowsRHI::OpenGL
255     Возвращает ERHIFeatureLevel::ES3_1
256   Ветка EWindowsRHI::Imported
256     Возвращает GetOverrideRHI()->FeatureLevel
257   Ветка default
257     Вызывает check(false)
257     Возвращает ERHIFeatureLevel::SM5
```

<a id="sym-1514560"></a>

## FParsedWindowsDynamicRHIConfig::IsEmpty

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 273 · prototype

```
bool FParsedWindowsDynamicRHIConfig::IsEmpty() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514567)

<a id="sym-1514561"></a>

## FParsedWindowsDynamicRHIConfig::IsRHISupported

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 275 · prototype

```
bool FParsedWindowsDynamicRHIConfig::IsRHISupported(EWindowsRHI InWindowsRHI) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514568)

<a id="sym-1514562"></a>

## FParsedWindowsDynamicRHIConfig::GetHighestSupportedFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 276 · prototype

```
TOptional<ERHIFeatureLevel::Type> FParsedWindowsDynamicRHIConfig::GetHighestSupportedFeatureLevel(EWindowsRHI InWindowsRHI) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514569)

<a id="sym-1514563"></a>

## FParsedWindowsDynamicRHIConfig::GetNextHighestTargetedFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 277 · prototype

```
TOptional<ERHIFeatureLevel::Type> FParsedWindowsDynamicRHIConfig::GetNextHighestTargetedFeatureLevel(EWindowsRHI InWindowsRHI,ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514570)

<a id="sym-1514564"></a>

## FParsedWindowsDynamicRHIConfig::IsFeatureLevelTargeted

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 279 · prototype

```
bool FParsedWindowsDynamicRHIConfig::IsFeatureLevelTargeted(EWindowsRHI InWindowsRHI,ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514572)

<a id="sym-1514565"></a>

## FParsedWindowsDynamicRHIConfig::GetFirstRHIWithFeatureLevelSupport

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 280 · prototype

```
TOptional<EWindowsRHI> FParsedWindowsDynamicRHIConfig::GetFirstRHIWithFeatureLevelSupport(ERHIFeatureLevel::Type InFeatureLevel) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514573)

<a id="sym-1514566"></a>

## FParsedWindowsDynamicRHIConfig::MergeConfig

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 282 · prototype

```
void FParsedWindowsDynamicRHIConfig::MergeConfig(EWindowsRHI InWindowsRHI,const FWindowsRHIConfig & Other)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514574)

<a id="sym-1514567"></a>

## FParsedWindowsDynamicRHIConfig::IsEmpty

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 285 · function

```
bool FParsedWindowsDynamicRHIConfig::IsEmpty() const
```

AST · строки 285–296

```
287 Перебор — for (const FWindowsRHIConfig& Config : RHIConfigs)
289   Если (!Config.ShaderPlatforms.IsEmpty())
291     Возвращает false
295 Возвращает true
```

<a id="sym-1514568"></a>

## FParsedWindowsDynamicRHIConfig::IsRHISupported

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 298 · function

```
bool FParsedWindowsDynamicRHIConfig::IsRHISupported(EWindowsRHI InWindowsRHI) const
```

AST · строки 298–307

```
301 Если (!FPlatformProperties::RequiresCookedData())
303   Возвращает true
306 Возвращает !RHIConfigs[(int32)InWindowsRHI].ShaderPlatforms.IsEmpty()
```

<a id="sym-1514569"></a>

## FParsedWindowsDynamicRHIConfig::GetHighestSupportedFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 309 · function

```
TOptional<ERHIFeatureLevel::Type> FParsedWindowsDynamicRHIConfig::GetHighestSupportedFeatureLevel(EWindowsRHI InWindowsRHI) const
```

AST · строки 309–323

```
311 Объявляет — const TArray<ERHIFeatureLevel::Type>& FeatureLevels = RHIConfigs[(int32)InWindowsRHI].FeatureLevels;
312 Если (FeatureLevels.Num() == 0)
314   Возвращает TOptional<ERHIFeatureLevel::Type>()
317 Объявляет — ERHIFeatureLevel::Type MaxFeatureLevel = (ERHIFeatureLevel::Type)0;
318 Перебор — for (ERHIFeatureLevel::Type SupportedFeatureLevel : FeatureLevels)
320   Записывает в MaxFeatureLevel значение std::max(MaxFeatureLevel, SupportedFeatureLevel)
322 Возвращает MaxFeatureLevel
```

<a id="sym-1514570"></a>

## FParsedWindowsDynamicRHIConfig::GetNextHighestTargetedFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 325 · function

```
TOptional<ERHIFeatureLevel::Type> FParsedWindowsDynamicRHIConfig::GetNextHighestTargetedFeatureLevel(EWindowsRHI InWindowsRHI,ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 325–341

```
327 Объявляет — TArray<ERHIFeatureLevel::Type> LowerFeatureLevels(RHIConfigs[(int32)InWindowsRHI].FeatureLevels);
328 Вызывает LowerFeatureLevels.RemoveAll([InFeatureLevel](ERHIFeatureLevel::Type OtherFeatureLevel) { return OtherFeatureLevel >= InFeatureLevel; })
330 Если (LowerFeatureLevels.Num())
332   Объявляет — ERHIFeatureLevel::Type MaxFeatureLevel = (ERHIFeatureLevel::Type)0;
333   Перебор — for (ERHIFeatureLevel::Type SupportedFeatureLevel : LowerFeatureLevels)
335     Записывает в MaxFeatureLevel значение std::max(MaxFeatureLevel, SupportedFeatureLevel)
337   Возвращает MaxFeatureLevel
340 Возвращает TOptional<ERHIFeatureLevel::Type>()
```

<a id="sym-1514571"></a>

## FParsedWindowsDynamicRHIConfig::GetNextHighestTargetedFeatureLevel::__anoneccea8320102

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 328 · function

```
FParsedWindowsDynamicRHIConfig::GetNextHighestTargetedFeatureLevel::__anoneccea8320102(ERHIFeatureLevel::Type OtherFeatureLevel)
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [InFeatureLevel]
328 Возвращает OtherFeatureLevel >= InFeatureLevel
```

<a id="sym-1514572"></a>

## FParsedWindowsDynamicRHIConfig::IsFeatureLevelTargeted

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 343 · function

```
bool FParsedWindowsDynamicRHIConfig::IsFeatureLevelTargeted(EWindowsRHI InWindowsRHI,ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 343–353

```
345 Перебор — for (ERHIFeatureLevel::Type SupportedFeatureLevel : RHIConfigs[(int32)InWindowsRHI].FeatureLevels)
347   Если (SupportedFeatureLevel == InFeatureLevel)
349     Возвращает true
352 Возвращает false
```

<a id="sym-1514573"></a>

## FParsedWindowsDynamicRHIConfig::GetFirstRHIWithFeatureLevelSupport

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 355 · function

```
TOptional<EWindowsRHI> FParsedWindowsDynamicRHIConfig::GetFirstRHIWithFeatureLevelSupport(ERHIFeatureLevel::Type InFeatureLevel) const
```

AST · строки 355–365

```
357 Перебор — for (EWindowsRHI WindowsRHI : GRHISearchOrder)
359   Если (IsFeatureLevelTargeted(WindowsRHI, InFeatureLevel))
361     Возвращает WindowsRHI
364 Возвращает {}
```

<a id="sym-1514574"></a>

## FParsedWindowsDynamicRHIConfig::MergeConfig

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 367 · function

```
void FParsedWindowsDynamicRHIConfig::MergeConfig(EWindowsRHI InWindowsRHI,const FWindowsRHIConfig & Other)
```

AST · строки 367–380

```
369 Объявляет — FWindowsRHIConfig& ExistingConfig = RHIConfigs[(int32)InWindowsRHI];
371 Перебор — for (EShaderPlatform ShaderPlatform : Other.ShaderPlatforms)
373   Вызывает ExistingConfig.ShaderPlatforms.AddUnique(ShaderPlatform)
376 Перебор — for (ERHIFeatureLevel::Type FeatureLevel : Other.FeatureLevels)
378   Вызывает ExistingConfig.FeatureLevels.AddUnique(FeatureLevel)
```

<a id="sym-1514575"></a>

## ParseDefaultWindowsRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 382 · function

```
TOptional<EWindowsRHI> ParseDefaultWindowsRHI()
```

AST · строки 382–412

```
384 Объявляет — TOptional<EWindowsRHI> DefaultRHI{};
386 Объявляет — FString DefaultGraphicsRHI;
387 Если (GConfig->GetString(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), TEXT("DefaultGraphicsRHI"), DefaultGraphicsRHI, GEngineIni))
389   Объявляет — const FString NAME_DX11("DefaultGraphicsRHI_DX11");
390   Объявляет — const FString NAME_DX12("DefaultGraphicsRHI_DX12");
391   Объявляет — const FString NAME_VULKAN("DefaultGraphicsRHI_Vulkan");
393   Если (DefaultGraphicsRHI == NAME_DX11)
395     Записывает в DefaultRHI значение EWindowsRHI::D3D11
397   Иначе
397     Если (DefaultGraphicsRHI == NAME_DX12)
399       Записывает в DefaultRHI значение EWindowsRHI::D3D12
401     Иначе
401       Если (DefaultGraphicsRHI == NAME_VULKAN)
403         Записывает в DefaultRHI значение EWindowsRHI::Vulkan
405       Иначе
405         Если (DefaultGraphicsRHI != TEXT("DefaultGraphicsRHI_Default"))
407           Вызывает UE_LOGF(LogRHI, Error, "Unrecognized setting '%ls' for DefaultGraphicsRHI", *DefaultGraphicsRHI)
411 Возвращает DefaultRHI
```

<a id="sym-1514576"></a>

## GetGPUInfo

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 414 · function

```
FWindowsGPUInfo GetGPUInfo()
```

AST · строки 414–424

```
416 Объявляет — FWindowsGPUInfo Info = FWindowsD3D::GetExpectedGPUInfo();
418 Если (Info.AdapterName.IsEmpty())
420   Записывает в Info.AdapterName значение FPlatformMisc::GetPrimaryGPUBrand()
423 Возвращает Info
```

<a id="sym-1514577"></a>

## IsGPUInHardwareListForRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 426 · function

```
bool IsGPUInHardwareListForRHI(const FWindowsGPUInfo & BestGPUInfo,const TCHAR * const ConfigKey,const TCHAR * const MatchingRHIName)
```

AST · строки 426–472

```
428 Объявляет — TArray<FString> DeviceRHIList;
429 Вызывает GConfig->GetArray(TEXT("Devices"), ConfigKey, DeviceRHIList, GHardwareIni)
431 Объявляет — const FString& GPUBrand = BestGPUInfo.AdapterName;
432 Перебор — for (const FString& DeviceRHIString : DeviceRHIList)
434   Объявляет — const TCHAR* Line = *DeviceRHIString;
436   Вызывает ensure(Line[0] == TCHAR('('))
438   Объявляет — FString RHIName;
439   Вызывает FParse::Value(Line + 1, TEXT("RHI="), RHIName)
441   Объявляет — FString DeviceName;
442   Вызывает FParse::Value(Line + 1, TEXT("DeviceName="), DeviceName)
444   Если (RHIName.Compare(MatchingRHIName, ESearchCase::IgnoreCase) == 0 && GPUBrand.Compare(DeviceName, ESearchCase::IgnoreCase) == 0)
446     Вызывает UE_LOGF(LogRHI, Log, "%ls: Found RHIName %ls with DeviceName %ls", ConfigKey, *RHIName, *DeviceName)
447     Возвращает true
450   Объявляет — FString VendorId;
451   Вызывает FParse::Value(Line + 1, TEXT("VendorId="), VendorId)
452   Объявляет — uint32 VendorIdInt = FParse::HexNumber(*VendorId);
454   Объявляет — FString DeviceId;
455   Объявляет — const bool bSpecificDevice = FParse::Value(Line + 1, TEXT("DeviceId="), DeviceId);
456   Объявляет — uint32 DeviceIdInt = FParse::HexNumber(*DeviceId);
458   Если (BestGPUInfo.VendorId && (BestGPUInfo.VendorId == VendorIdInt))
460     Если (!bSpecificDevice || (BestGPUInfo.DeviceId && (BestGPUInfo.DeviceId == DeviceIdInt)))
462       Если (RHIName.Compare(MatchingRHIName, ESearchCase::IgnoreCase) == 0)
464         Вызывает UE_LOGF(LogRHI, Log, "%ls: Found RHIName %ls with VendorId %ls, and DeviceId %ls", ConfigKey, *RHIName, *VendorId, *DeviceId)
465         Возвращает true
471 Возвращает false
```

<a id="sym-1514578"></a>

## ShouldAvoidD3D11_SM5

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 474 · function

```
bool ShouldAvoidD3D11_SM5()
```

AST · строки 474–499

```
476 Объявляет — bool bAvoidD3D11SM5 = false;
478 Объявляет — static TOptional<bool> AvoidD3D11SM5;
479 Если (AvoidD3D11SM5.IsSet())
481   Записывает в bAvoidD3D11SM5 значение AvoidD3D11SM5.GetValue()
483 Иначе
483   Если (!FParse::Param(FCommandLine::Get(), TEXT("d3d11")) && !FParse::Param(FCommandLine::Get(), TEXT("dx11")) && !FParse::Param(FCommandLine::Get(), TEXT("sm5")))
487     Объявляет — const FWindowsGPUInfo BestGPUInfo = GetGPUInfo();
489     Записывает в bAvoidD3D11SM5 значение IsGPUInHardwareListForRHI(BestGPUInfo, TEXT("DeviceAvoidRHIList"), TEXT("D3D11_SM5"))
490     Если (bAvoidD3D11SM5)
492       Вызывает UE_LOGF(LogRHI, Log, "Avoiding feature level D3D11 %ls", GetLogName(ERHIFeatureLevel::SM5))
495     Записывает в AvoidD3D11SM5 значение bAvoidD3D11SM5
498 Возвращает bAvoidD3D11SM5
```

<a id="sym-1514579"></a>

## ShouldAvoidD3D11_ES31

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 501 · function

```
bool ShouldAvoidD3D11_ES31()
```

AST · строки 501–528

```
503 Объявляет — bool bAvoidD3D11ES31 = false;
505 Объявляет — static TOptional<bool> AvoidD3D11ES31;
506 Если (AvoidD3D11ES31.IsSet())
508   Записывает в bAvoidD3D11ES31 значение AvoidD3D11ES31.GetValue()
510 Иначе
510   Если (!FParse::Param(FCommandLine::Get(), TEXT("d3d11")) && !FParse::Param(FCommandLine::Get(), TEXT("dx11")) && !FParse::Param(FCommandLine::Get(), TEXT("es31")) && !FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES31")) && !FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES3_1")))
516     Объявляет — const FWindowsGPUInfo BestGPUInfo = GetGPUInfo();
518     Записывает в bAvoidD3D11ES31 значение IsGPUInHardwareListForRHI(BestGPUInfo, TEXT("DeviceAvoidRHIList"), TEXT("D3D11_ES31"))
519     Если (bAvoidD3D11ES31)
521       Вызывает UE_LOGF(LogRHI, Log, "Avoiding feature level D3D11 %ls", GetLogName(ERHIFeatureLevel::ES3_1))
524     Записывает в AvoidD3D11ES31 значение bAvoidD3D11ES31
527 Возвращает bAvoidD3D11ES31
```

<a id="sym-1514580"></a>

## ParseShaderPlatformsConfig

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 530 · function

```
TArray<EShaderPlatform> ParseShaderPlatformsConfig(const TCHAR * InSettingName)
```

AST · строки 530–593

```
532 Объявляет — TArray<FString> TargetedShaderFormats;
533 Вызывает GConfig->GetArray(TEXT("/Script/WindowsTargetPlatform.WindowsTargetSettings"), InSettingName, TargetedShaderFormats, GEngineIni)
535 Объявляет — TArray<EShaderPlatform> ShaderPlatforms;
536 Вызывает ShaderPlatforms.Reserve(TargetedShaderFormats.Num())
538 Перебор — for (const FString& ShaderFormat : TargetedShaderFormats)
540   Вызывает ShaderPlatforms.AddUnique(ShaderFormatToLegacyShaderPlatform(FName(*ShaderFormat)))
543 Если (GIsEditor)
545   Вызывает ShaderPlatforms.RemoveAll( [](EShaderPlatform ShaderPlatform) { return FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) < ERHIFeatureLevel::SM5; })
551 Иначе
553   Если (!IsSM5Allowed())
555     Вызывает ShaderPlatforms.RemoveAll( [](EShaderPlatform ShaderPlatform) { return FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) == ERHIFeatureLevel::SM5; })
562   Если (FCString::Strcmp(InSettingName, TEXT("D3D11TargetedShaderFormats")) == 0)
564     Объявляет — bool bUseSM5AvoidGPUList = false;
565     Если (GConfig->GetBool(TEXT("D3D11_SM5"), TEXT("bUseSM5AvoidGPUList"), bUseSM5AvoidGPUList, GEngineIni))
567       Если (bUseSM5AvoidGPUList && ShouldAvoidD3D11_SM5())
569         Вызывает ShaderPlatforms.RemoveAll( [](EShaderPlatform ShaderPlatform) { return FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) == ERHIFeatureLevel::SM5; })
577     Объявляет — bool bUseES31AvoidGPUList = false;
578     Если (GConfig->GetBool(TEXT("D3D11_ES31"), TEXT("bUseES31AvoidGPUList"), bUseES31AvoidGPUList, GEngineIni))
580       Если (bUseES31AvoidGPUList && ShouldAvoidD3D11_ES31())
582         Вызывает ShaderPlatforms.RemoveAll( [](EShaderPlatform ShaderPlatform) { return FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) == ERHIFeatureLevel::ES3_1; })
592 Возвращает ShaderPlatforms
```

<a id="sym-1514581"></a>

## ParseShaderPlatformsConfig::__anoneccea8320202

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 547 · function

```
ParseShaderPlatformsConfig::__anoneccea8320202(EShaderPlatform ShaderPlatform)
```

Лямбда AST · строки 547–549

```
546 Захват лямбды — []
548 Возвращает FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) < ERHIFeatureLevel::SM5
```

<a id="sym-1514582"></a>

## ParseShaderPlatformsConfig::__anoneccea8320302

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 557 · function

```
ParseShaderPlatformsConfig::__anoneccea8320302(EShaderPlatform ShaderPlatform)
```

Лямбда AST · строки 557–559

```
556 Захват лямбды — []
558 Возвращает FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) == ERHIFeatureLevel::SM5
```

<a id="sym-1514583"></a>

## ParseShaderPlatformsConfig::__anoneccea8320402

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 571 · function

```
ParseShaderPlatformsConfig::__anoneccea8320402(EShaderPlatform ShaderPlatform)
```

Лямбда AST · строки 571–573

```
570 Захват лямбды — []
572 Возвращает FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) == ERHIFeatureLevel::SM5
```

<a id="sym-1514584"></a>

## ParseShaderPlatformsConfig::__anoneccea8320502

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 584 · function

```
ParseShaderPlatformsConfig::__anoneccea8320502(EShaderPlatform ShaderPlatform)
```

Лямбда AST · строки 584–586

```
583 Захват лямбды — []
585 Возвращает FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform) == ERHIFeatureLevel::ES3_1
```

<a id="sym-1514585"></a>

## FeatureLevelsFromShaderPlatforms

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 595 · function

```
TArray<ERHIFeatureLevel::Type> FeatureLevelsFromShaderPlatforms(const TArray<EShaderPlatform> & InShaderPlatforms)
```

AST · строки 595–606

```
597 Объявляет — TArray<ERHIFeatureLevel::Type> FeatureLevels;
598 Вызывает FeatureLevels.Reserve(InShaderPlatforms.Num())
600 Перебор — for (EShaderPlatform ShaderPlatform : InShaderPlatforms)
602   Вызывает FeatureLevels.AddUnique(FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(ShaderPlatform))
605 Возвращает FeatureLevels
```

<a id="sym-1514586"></a>

## ParseWindowsRHIConfig

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 608 · function

```
FWindowsRHIConfig ParseWindowsRHIConfig(const TCHAR * ShaderFormatsSettingName)
```

AST · строки 608–616

```
610 Объявляет — FWindowsRHIConfig Config;
612 Записывает в Config.ShaderPlatforms значение ParseShaderPlatformsConfig(ShaderFormatsSettingName)
613 Записывает в Config.FeatureLevels значение FeatureLevelsFromShaderPlatforms(Config.ShaderPlatforms)
615 Возвращает Config
```

<a id="sym-1514587"></a>

## ParseWindowsDynamicRHIConfig

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 618 · function

```
FParsedWindowsDynamicRHIConfig ParseWindowsDynamicRHIConfig()
```

AST · строки 618–645

```
620 Объявляет — FParsedWindowsDynamicRHIConfig Config;
622 Записывает в Config.DefaultRHI значение ParseDefaultWindowsRHI()
624 Записывает в Config.RHIConfigs[(int32)EWindowsRHI::D3D11] значение ParseWindowsRHIConfig(TEXT("D3D11TargetedShaderFormats"))
625 Записывает в Config.RHIConfigs[(int32)EWindowsRHI::D3D12] значение ParseWindowsRHIConfig(TEXT("D3D12TargetedShaderFormats"))
626 Записывает в Config.RHIConfigs[(int32)EWindowsRHI::Vulkan] значение ParseWindowsRHIConfig(TEXT("VulkanTargetedShaderFormats"))
629 Если (!FPlatformProperties::RequiresCookedData())
631   Вызывает Config.RHIConfigs[(int32)EWindowsRHI::OpenGL].ShaderPlatforms.Add(SP_OPENGL_PCES3_1)
632   Вызывает Config.RHIConfigs[(int32)EWindowsRHI::OpenGL].FeatureLevels.Add(ERHIFeatureLevel::ES3_1)
635 Если (FWindowsRHIConfig DeprecatedConfig = ParseWindowsRHIConfig(TEXT("TargetedRHIs")); !DeprecatedConfig.ShaderPlatforms.IsEmpty())
638   Вызывает Config.MergeConfig(EWindowsRHI::D3D11, DeprecatedConfig)
639   Вызывает Config.MergeConfig(EWindowsRHI::D3D12, DeprecatedConfig)
640   Вызывает Config.MergeConfig(EWindowsRHI::Vulkan, DeprecatedConfig)
641   Вызывает Config.MergeConfig(EWindowsRHI::OpenGL, DeprecatedConfig)
644 Возвращает Config
```

<a id="sym-1514588"></a>

## IsForcedToD3D11_ES31

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 647 · function

```
bool IsForcedToD3D11_ES31()
```

AST · строки 647–670

```
649 Объявляет — bool bRequireD3D11ES31 = false;
651 Объявляет — static TOptional<bool> ForceD3D11_ES31;
652 Если (ForceD3D11_ES31.IsSet())
654   Записывает в bRequireD3D11ES31 значение ForceD3D11_ES31.GetValue()
656 Иначе
658   Объявляет — const FWindowsGPUInfo BestGPUInfo = GetGPUInfo();
660   Записывает в bRequireD3D11ES31 значение IsGPUInHardwareListForRHI(BestGPUInfo, TEXT("DeviceForceRHIList"), TEXT("D3D11_ES31"))
661   Если (bRequireD3D11ES31)
663     Вызывает UE_LOGF(LogRHI, Log, "Forced feature level to D3D11 %ls", GetLogName(ERHIFeatureLevel::ES3_1))
666   Записывает в ForceD3D11_ES31 значение bRequireD3D11ES31
669 Возвращает bRequireD3D11ES31
```

<a id="sym-1514589"></a>

## ShouldDefaultToPerformanceMode

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 674 · function

```
bool ShouldDefaultToPerformanceMode(bool & bOutForceD3D11)
```

AST · строки 674–752

```
676 Объявляет — static TOptional<bool> ForceES31;
677 Объявляет — static bool bForceD3D11 = false;
678 Если (ForceES31.IsSet())
680   Записывает в bOutForceD3D11 значение bForceD3D11
681   Возвращает ForceES31.GetValue()
684 Объявляет — const FWindowsGPUInfo BestGPUInfo = GetGPUInfo();
686 Если (IsGPUInHardwareListForRHI(BestGPUInfo, TEXT("DeviceDefaultRHIList"), TEXT("D3D11_ES31")))
688   Вызывает UE_LOGF(LogRHI, Log, "Default feature level to %ls", GetLogName(ERHIFeatureLevel::ES3_1))
690   Записывает в ForceES31 значение true
691   Записывает в bForceD3D11 значение true
693   Записывает в bOutForceD3D11 значение true
694   Возвращает true
699 Объявляет — bool bIsLaptop = FPlatformMisc::IsRunningOnBattery();
700 Если (GConfig->GetBoolOrDefault(TEXT("PerformanceMode"), TEXT("bDefaultOnLaptops"), false, GEngineIni) && bIsLaptop)
702   Вызывает UE_LOGF(LogRHI, Log, "Running on laptop: default feature level to %ls", GetLogName(ERHIFeatureLevel::ES3_1))
703   Записывает в ForceES31 значение true
704   Возвращает true
708 Объявляет — int MinCoreCount = 0;
709 Если (GConfig->GetInt(TEXT("PerformanceMode"), TEXT("MinCoreCount"), MinCoreCount, GEngineIni) && FPlatformMisc::NumberOfCoresIncludingHyperthreads() < MinCoreCount)
711   Вызывает UE_LOGF(LogRHI, Log, "MinCoreCount found (%d) and user core count (%d): default feature level to %ls", MinCoreCount, FPlatformMisc::NumberOfCoresIncludingHyperthreads(), GetLogName(ERHIFeatureLevel::ES3_1))
712   Записывает в ForceES31 значение true
713   Возвращает true
716 Объявляет — FString MinMemorySizeBucketString;
717 Объявляет — FString MinIntegratedMemorySizeBucketString;
718 Если (GConfig->GetString(TEXT("PerformanceMode"), TEXT("MinMemorySizeBucket"), MinMemorySizeBucketString, GEngineIni) && GConfig->GetString(TEXT("PerformanceMode"), TEXT("MinIntegratedMemorySizeBucket"), MinIntegratedMemorySizeBucketString, GEngineIni))
720   Цикл — for (int EnumIndex = int(EPlatformMemorySizeBucket::Largest); EnumIndex <= int(EPlatformMemorySizeBucket::Tiniest); EnumIndex++)
722     Объявляет — const TCHAR* BucketString = LexToString(EPlatformMemorySizeBucket(EnumIndex));
724     Если (MinMemorySizeBucketString == BucketString)
726       Если (FPlatformMemory::GetMemorySizeBucket() >= EPlatformMemorySizeBucket(EnumIndex))
728         Вызывает UE_LOGF(LogRHI, Log, "MinMemorySizeBucket found (%ls) and user memory (%d): default feature level to %ls", *MinMemorySizeBucketString, int32(FPlatformMemory::GetMemorySizeBucket()), GetLogName(ERHIFeatureLevel::ES3_1))
730         Записывает в ForceES31 значение true
731         Возвращает true
736     Если (MinIntegratedMemorySizeBucketString == BucketString)
738       Объявляет — const int MIN_GPU_MEMORY = 512 * 1024 * 1024;
739       Если (FPlatformMemory::GetMemorySizeBucket() >= EPlatformMemorySizeBucket(EnumIndex) && BestGPUInfo.DedicatedVideoMemory < MIN_GPU_MEMORY)
741         Вызывает UE_LOGF(LogRHI, Log, "MinMemorySizeBucket found (%ls) and user memory (%d): default feature level to %ls", *MinMemorySizeBucketString, int32(FPlatformMemory::GetMemorySizeBucket()), GetLogName(ERHIFeatureLevel::ES3_1))
743         Записывает в ForceES31 значение true
744         Возвращает true
750 Записывает в ForceES31 значение false
751 Возвращает false
```

<a id="sym-1514590"></a>

## GetPreferredFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 754 · function

```
TOptional<ERHIFeatureLevel::Type> GetPreferredFeatureLevel(EWindowsRHI ChosenRHI,const FParsedWindowsDynamicRHIConfig & Config,bool & bOutForceD3D11)
```

AST · строки 754–833

```
756 Записывает в bOutForceD3D11 значение false
758 Объявляет — TOptional<ERHIFeatureLevel::Type> PreferredFeatureLevel;
759 Если (!GIsEditor)
761   Объявляет — bool bSetD3D11_ES31 = IsForcedToD3D11_ES31();
762   Если (bSetD3D11_ES31)
764     Записывает в bOutForceD3D11 значение true
765     Записывает в PreferredFeatureLevel значение ERHIFeatureLevel::ES3_1
767   Иначе
769     Объявляет — FString PreferredFeatureLevelName;
770     Если (GConfig->GetString(TEXT("D3DRHIPreference"), TEXT("PreferredFeatureLevel"), PreferredFeatureLevelName, GGameUserSettingsIni))
772       Вызывает UE_LOGF(LogRHI, Log, "Found D3DRHIPreference PreferredFeatureLevel: %ls", *PreferredFeatureLevelName)
774       Если (PreferredFeatureLevelName == TEXT("sm5"))
776         Если (IsSM5Allowed())
778           Записывает в PreferredFeatureLevel значение ERHIFeatureLevel::SM5
780         Иначе
782           Вызывает UE_LOGF(LogRHI, Log, "Ignoring PreferredFeatureLevel for SM5, which is not allowed")
783           Записывает в GDynamicRHIIgnoredSM5Preference значение true
786       Иначе
786         Если (PreferredFeatureLevelName == TEXT("sm6"))
788           Записывает в PreferredFeatureLevel значение ERHIFeatureLevel::SM6
790         Иначе
790           Если (PreferredFeatureLevelName == TEXT("es31"))
792             Записывает в PreferredFeatureLevel значение ERHIFeatureLevel::ES3_1
794           Иначе
796             Вызывает UE_LOGF(LogRHI, Error, "unknown feature level name \"%ls\" in game user settings, using default", *PreferredFeatureLevelName)
799     Иначе
799       Если (Config.IsFeatureLevelTargeted(ChosenRHI, ERHIFeatureLevel::ES3_1))
801         Объявляет — bool bPreferFeatureLevelES31 = false;
802         Объявляет — bool bFoundPreference = GConfig->GetBool(TEXT("D3DRHIPreference"), TEXT("bPreferFeatureLevelES31"), bPreferFeatureLevelES31, GGameUserSettingsIni);
803         Если (bFoundPreference)
805           Вызывает UE_LOGF(LogRHI, Log, "Found D3DRHIPreference bPreferFeatureLevelES31: %s", bPreferFeatureLevelES31 ? "true" : "false")
809         Объявляет — bool bDefaultES31 = false;
810         Если (!bFoundPreference && !CVarIgnorePerformanceModeCheck.GetValueOnGameThread())
812           Записывает в bDefaultES31 значение ShouldDefaultToPerformanceMode(bOutForceD3D11)
815         Если (bPreferFeatureLevelES31 || bDefaultES31)
817           Записывает в bSetD3D11_ES31 значение !bFoundPreference
818           Записывает в PreferredFeatureLevel значение ERHIFeatureLevel::ES3_1
823   Если (bSetD3D11_ES31)
825     Вызывает GConfig->SetString(TEXT("D3DRHIPreference"), TEXT("PreferredFeatureLevel"), TEXT("es31"), GGameUserSettingsIni)
826     Если (bOutForceD3D11 && IsPreferredRHIAllowed())
828       Вызывает GConfig->SetString(TEXT("D3DRHIPreference"), TEXT("PreferredRHI"), TEXT("dx11"), GGameUserSettingsIni)
832 Возвращает PreferredFeatureLevel
```

<a id="sym-1514591"></a>

## ShouldDevicePreferSM5

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 835 · function

```
bool ShouldDevicePreferSM5(uint32 DeviceId)
```

AST · строки 835–865

```
837 Объявляет — uint32 SM5PreferedDeviceIds[] = { 0x1B80, // "NVIDIA GeForce GTX 1080" 0x1B81, // "NVIDIA GeForce GTX 1070" 0x1B82, // "NVIDIA GeForce GTX 1070 Ti" 0x1B83, // "NVIDIA GeForce GTX 1060 6GB" 0x1B84, // "NVIDIA GeForce GTX 1060 3GB" 0x1C01, // "NVIDIA GeForce GTX 1050 Ti" 0x1C02, // "NVIDIA GeForce GTX 1060 3GB" 0x1C03, // "NVIDIA GeForce GTX 1060 6GB" 0x1C04, // "NVIDIA GeForce GTX 1060 5GB" 0x1C06, // "NVIDIA GeForce GTX 1060 6GB" 0x1C08, // "NVIDIA GeForce GTX 1050" 0x1C81, // "NVIDIA GeForce GTX 1050" 0x1C82, // "NVIDIA GeForce GTX 1050 Ti" 0x1C83, // "NVIDIA GeForce GTX 1050" 0x1B06, // "NVIDIA GeForce GTX 1080 Ti" };
856 Цикл — for (int Index = 0; Index < UE_ARRAY_COUNT(SM5PreferedDeviceIds); ++Index)
858   Если (DeviceId == SM5PreferedDeviceIds[Index])
860     Возвращает true
864 Возвращает false
```

<a id="sym-1514592"></a>

## ShouldDevicePreferSM6

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 869 · function

```
bool ShouldDevicePreferSM6(uint32 SM6CapableDeviceId)
```

AST · строки 869–884

```
871 Объявляет — TArray<FString> SM6PreferredDeviceIds;
872 Вызывает GConfig->GetArray(TEXT("D3D12_SM6"), TEXT("SM6PreferredGPUDeviceIDs"), SM6PreferredDeviceIds, GEngineIni)
874 Перебор — for (const FString& PreferredDeviceID : SM6PreferredDeviceIds)
876   Если (SM6CapableDeviceId == FCString::Strtoi(*PreferredDeviceID, nullptr, 10) || SM6CapableDeviceId == FCString::Strtoi(*PreferredDeviceID, nullptr, 16))
879     Возвращает true
883 Возвращает false
```

<a id="sym-1514593"></a>

## IsRHIAllowedAsDefault

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 886 · function

```
bool IsRHIAllowedAsDefault(EWindowsRHI InRHI,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 886–920

```
888 Объявляет — static const FWindowsGPUInfo BestGPUInfo = GetGPUInfo();
890 Если (InRHI == EWindowsRHI::D3D12 && InFeatureLevel == ERHIFeatureLevel::SM6)
892   Если (ShouldDevicePreferSM6(BestGPUInfo.DeviceId))
894     Возвращает true
898 Объявляет — bool bAllowed = true;
899 Если (InRHI == EWindowsRHI::D3D12 && InFeatureLevel >= ERHIFeatureLevel::SM6)
901   Объявляет — int32 MinDedicatedMemoryMB = 0;
902   Если (GConfig->GetInt(TEXT("D3D12_SM6"), TEXT("MinDedicatedMemory"), MinDedicatedMemoryMB, GEngineIni))
904     Объявляет — const uint64 MinDedicatedMemory = static_cast<uint64>(MinDedicatedMemoryMB) << 20;
905     Обновляет bAllowed операцией &= с BestGPUInfo.DedicatedVideoMemory >= MinDedicatedMemory
908   Объявляет — bool bAllowSM5 = IsSM5Allowed();
909   Если (bAllowSM5)
911     Объявляет — bool bUseSM5PreferredGPUList = true;
912     Вызывает GConfig->GetBool(TEXT("D3D12_SM6"), TEXT("bUseSM5PreferredGPUList"), bUseSM5PreferredGPUList, GEngineIni)
913     Если (bUseSM5PreferredGPUList)
915       Обновляет bAllowed операцией &= с !ShouldDevicePreferSM5(BestGPUInfo.DeviceId)
919 Возвращает bAllowed
```

<a id="sym-1514594"></a>

## ChooseDefaultFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 922 · function

```
TOptional<ERHIFeatureLevel::Type> ChooseDefaultFeatureLevel(EWindowsRHI InRHI,const FParsedWindowsDynamicRHIConfig & Config)
```

AST · строки 922–935

```
924 Объявляет — TOptional<ERHIFeatureLevel::Type> HighestFL = Config.GetHighestSupportedFeatureLevel(InRHI);
925 Цикл с условием — while (HighestFL)
927   Если (IsRHIAllowedAsDefault(InRHI, HighestFL.GetValue()))
929     Возвращает HighestFL
931   Записывает в HighestFL значение Config.GetNextHighestTargetedFeatureLevel(InRHI, HighestFL.GetValue())
934 Возвращает TOptional<ERHIFeatureLevel::Type>()
```

<a id="sym-1514595"></a>

## ChooseDefaultRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 941 · function

```
EWindowsRHI ChooseDefaultRHI(const FParsedWindowsDynamicRHIConfig & Config)
```

AST · строки 941–960

```
943 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ChooseDefaultRHI)
945 Если (TOptional<EWindowsRHI> ConfigDefault = Config.DefaultRHI)
947   Возвращает ConfigDefault.GetValue()
951 Перебор — for (EWindowsRHI DefaultRHI : GRHISearchOrder)
953   Если (TOptional<ERHIFeatureLevel::Type> HighestFL = ChooseDefaultFeatureLevel(DefaultRHI, Config))
955     Возвращает DefaultRHI
959 Возвращает EWindowsRHI::D3D11
```

<a id="sym-1514596"></a>

## ChoosePreferredRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 962 · function

```
TOptional<EWindowsRHI> ChoosePreferredRHI(EWindowsRHI InDefaultRHI)
```

AST · строки 962–1041

```
964 Объявляет — TOptional<EWindowsRHI> RHIPreference{};
967 Если (!GIsEditor && (InDefaultRHI == EWindowsRHI::D3D11 || InDefaultRHI == EWindowsRHI::D3D12))
969   Объявляет — bool bUseD3D12InGame = false;
970   Объявляет — bool bPreferFeatureLevelES31 = false;
971   Объявляет — FString PreferredRHIName;
972   Если (GConfig->GetString(TEXT("D3DRHIPreference"), TEXT("PreferredRHI"), PreferredRHIName, GGameUserSettingsIni))
974     Если (IsPreferredRHIAllowed())
976       Объявляет — bool bBlockSM5 = !IsSM5Allowed();
977       Если (bBlockSM5)
979         Объявляет — FString PreferredFeatureLevelName;
980         Записывает в bBlockSM5 значение GConfig->GetString(TEXT("D3DRHIPreference"), TEXT("PreferredFeatureLevel"), PreferredFeatureLevelName, GGameUserSettingsIni) && (PreferredFeatureLevelName == TEXT("sm5"))
985       Если (bBlockSM5)
987         Вызывает UE_LOGF(LogRHI, Log, "Ignoring PreferredRHI \"%ls\" because PreferredFeatureLevel specifies SM5, which is not allowed", *PreferredRHIName)
988         Записывает в GDynamicRHIIgnoredSM5Preference значение true
990       Иначе
992         Вызывает UE_LOGF(LogRHI, Log, "Found D3DRHIPreference PreferredRHI: %ls", *PreferredRHIName)
994         Если (PreferredRHIName == TEXT("dx12"))
996           Записывает в RHIPreference значение EWindowsRHI::D3D12
998         Иначе
998           Если (PreferredRHIName == TEXT("dx11"))
1000             Записывает в RHIPreference значение EWindowsRHI::D3D11
1002           Иначе
1002             Если (PreferredRHIName == TEXT("vulkan"))
1004               Записывает в RHIPreference значение EWindowsRHI::Vulkan
1006             Иначе
1006               Если (PreferredRHIName == TEXT("opengl"))
1008                 Записывает в RHIPreference значение EWindowsRHI::OpenGL
1010               Иначе
1012                 Вызывает UE_LOGF(LogRHI, Error, "unknown RHI name \"%ls\" in game user settings, using default", *PreferredRHIName)
1016     Иначе
1018       Вызывает UE_LOGF(LogRHI, Log, "Ignoring PreferredRHI %ls, which is not used", *PreferredRHIName)
1019       Записывает в GDynamicRHIIgnoredPreferredRHI значение PreferredRHIName
1022   Иначе
1022     Если (GConfig->GetBool(TEXT("D3DRHIPreference"), TEXT("bUseD3D12InGame"), bUseD3D12InGame, GGameUserSettingsIni) && GConfig->GetBool(TEXT("D3DRHIPreference"), TEXT("bPreferFeatureLevelES31"), bPreferFeatureLevelES31, GGameUserSettingsIni))
1026       Вызывает UE_LOGF(LogRHI, Log, "Found D3DRHIPreference bUseD3D12InGame: %s", bUseD3D12InGame ? "true" : "false")
1027       Вызывает UE_LOGF(LogRHI, Log, "Found D3DRHIPreference bPreferFeatureLevelES31: %s", bPreferFeatureLevelES31 ? "true" : "false")
1029       Если (bUseD3D12InGame)
1031         Записывает в RHIPreference значение EWindowsRHI::D3D12
1033       Иначе
1033         Если (bPreferFeatureLevelES31)
1035           Записывает в RHIPreference значение EWindowsRHI::D3D11
1040 Возвращает RHIPreference
```

<a id="sym-1514597"></a>

## ChooseForcedRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1043 · function

```
TOptional<EWindowsRHI> ChooseForcedRHI(TOptional<ERHIFeatureLevel::Type> ForcedFeatureLevel,const FParsedWindowsDynamicRHIConfig & Config)
```

AST · строки 1043–1109

```
1045 Объявляет — TOptional<EWindowsRHI> ForcedRHI = {};
1048 Объявляет — uint32 Sum = 0;
1049 Если (FParse::Param(FCommandLine::Get(), TEXT("vulkan")))
1051   Записывает в ForcedRHI значение EWindowsRHI::Vulkan
1052   Операция — Sum++
1054 Если (FParse::Param(FCommandLine::Get(), TEXT("opengl")))
1056   Записывает в ForcedRHI значение EWindowsRHI::OpenGL
1057   Операция — Sum++
1059 Если (FParse::Param(FCommandLine::Get(), TEXT("d3d11")) || FParse::Param(FCommandLine::Get(), TEXT("dx11")))
1061   Записывает в ForcedRHI значение EWindowsRHI::D3D11
1062   Операция — Sum++
1064 Если (FParse::Param(FCommandLine::Get(), TEXT("d3d12")) || FParse::Param(FCommandLine::Get(), TEXT("dx12")))
1066   Записывает в ForcedRHI значение EWindowsRHI::D3D12
1067   Операция — Sum++
1069 Если (GetOverrideRHI() != nullptr)
1071   Записывает в ForcedRHI значение EWindowsRHI::Imported
1072   Операция — Sum++
1075 Ветка препроцессора — #if WITH_EDITOR
1076   Если (!ForcedRHI)
1078     Если (TOptional<ERHIBindlessConfiguration> ForcedConfig = RHIGetForcedBindlessConfiguration(); ForcedConfig && ForcedConfig != ERHIBindlessConfiguration::Disabled)
1080       Записывает в ForcedRHI значение EWindowsRHI::D3D12
1085 Если (Sum > 1)
1087   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RHIOptionsError", "-d3d12/dx12, -d3d11/dx11, -vulkan, -opengl, and -platformrhi are mutually exclusive options, but more than one was specified on the command-line."))
1088   Вызывает UE_LOGF(LogRHI, Fatal, "-d3d12, -d3d11, -vulkan, -opengl, and -platformrhi are mutually exclusive options, but more than one was specified on the command-line.")
1092 Если (FPlatformProperties::RequiresCookedData() && ForcedFeatureLevel)
1094   Если (ForcedRHI)
1096     Если (!Config.IsFeatureLevelTargeted(ForcedRHI.GetValue(), ForcedFeatureLevel.GetValue()))
1098       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("RHINotSupported", "{0} does not support {1}."), GetTextName(ForcedRHI.GetValue()), GetTextName(ForcedFeatureLevel.GetValue())))
1099       Вызывает FPlatformMisc::RequestExit(true, TEXT("ChooseForcedRHI"))
1102   Иначе
1102     Если ((ForcedRHI = Config.GetFirstRHIWithFeatureLevelSupport(ForcedFeatureLevel.GetValue())))
1104       Вызывает UE_LOGF(LogRHI, Log, "Forcing RHI to %ls since Feature Level %ls was forced", GetLogName(ForcedRHI.GetValue()), GetLogName(ForcedFeatureLevel.GetValue()))
1108 Возвращает ForcedRHI
```

<a id="sym-1514598"></a>

## GetForcedFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1111 · function

```
TOptional<ERHIFeatureLevel::Type> GetForcedFeatureLevel()
```

AST · строки 1111–1143

```
1113 Объявляет — TOptional<ERHIFeatureLevel::Type> ForcedFeatureLevel{};
1115 Если (GetOverrideRHI() != nullptr)
1117   Записывает в ForcedFeatureLevel значение GetOverrideRHI()->FeatureLevel
1120 Если (FParse::Param(FCommandLine::Get(), TEXT("es31")) || FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES31")) || FParse::Param(FCommandLine::Get(), TEXT("FeatureLevelES3_1")))
1122   Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::ES3_1
1125 Если (FParse::Param(FCommandLine::Get(), TEXT("sm5")))
1127   Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::SM5
1130 Если (FParse::Param(FCommandLine::Get(), TEXT("sm6")))
1132   Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::SM6
1135 Ветка препроцессора — #if WITH_EDITOR
1136   Если (TOptional<ERHIBindlessConfiguration> ForcedConfig = RHIGetForcedBindlessConfiguration(); ForcedConfig && ForcedConfig != ERHIBindlessConfiguration::Disabled)
1138     Записывает в ForcedFeatureLevel значение ERHIFeatureLevel::SM6
1142 Возвращает ForcedFeatureLevel
```

<a id="sym-1514599"></a>

## ChooseFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1145 · function

```
ERHIFeatureLevel::Type ChooseFeatureLevel(EWindowsRHI ChosenRHI,const TOptional<ERHIFeatureLevel::Type> ForcedFeatureLevel,const FParsedWindowsDynamicRHIConfig & Config,bool & bOutForceD3D11)
```

AST · строки 1145–1200

```
1147 Записывает в bOutForceD3D11 значение false
1149 Если (ForcedFeatureLevel)
1152   Если (!FPlatformProperties::RequiresCookedData())
1154     Вызывает UE_LOGF(LogRHI, Log, "Using Forced Feature Level in Editor: %ls", GetLogName(ForcedFeatureLevel.GetValue()))
1155     Возвращает ForcedFeatureLevel.GetValue()
1159   Если (Config.IsFeatureLevelTargeted(ChosenRHI, ForcedFeatureLevel.GetValue()))
1161     Вызывает UE_LOGF(LogRHI, Log, "Using Forced Feature Level the Game is configured for: %ls", GetLogName(ForcedFeatureLevel.GetValue()))
1162     Возвращает ForcedFeatureLevel.GetValue()
1166 Объявляет — TOptional<ERHIFeatureLevel::Type> FeatureLevel = GetPreferredFeatureLevel(ChosenRHI, Config, bOutForceD3D11);
1168 Если (!FeatureLevel || (FPlatformProperties::RequiresCookedData() && !Config.IsFeatureLevelTargeted(ChosenRHI, FeatureLevel.GetValue())))
1170   Записывает в FeatureLevel значение Config.GetHighestSupportedFeatureLevel(ChosenRHI)
1173   Если (!FeatureLevel)
1175     Записывает в FeatureLevel значение GetDefaultFeatureLevelForRHI(ChosenRHI)
1177     Если (FPlatformProperties::RequiresCookedData())
1179       Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(LOCTEXT("MissingTargetedShaderFormats", "Unable to launch with RHI '{0}' since the project is not configured to support it."), GetTextName(ChosenRHI)))
1180       Вызывает UE_LOGF(LogRHI, Fatal, "Unable to launch with RHI '%ls' since the project is not configured to support it.", GetLogName(ChosenRHI))
1182     Иначе
1184       Вызывает UE_LOGF(LogRHI, Warning, "User requested RHI '%ls' but that is not supported by this project's data. Defaulting to Feature Level '%ls'.", GetLogName(ChosenRHI), GetLogName(FeatureLevel.GetValue()))
1187   Иначе
1189     Вызывает UE_LOGF(LogRHI, Log, "Using Highest Feature Level of %ls: %ls", GetLogName(ChosenRHI), GetLogName(FeatureLevel.GetValue()))
1194 Если (ForcedFeatureLevel)
1196   Вызывает UE_LOGF(LogRHI, Warning, "User requested Feature Level '%ls' but that is not supported by this project. Falling back to Feature Level '%ls'.", GetLogName(ForcedFeatureLevel.GetValue()), GetLogName(FeatureLevel.GetValue()))
1199 Возвращает FeatureLevel.GetValue()
```

<a id="sym-1514600"></a>

## HandleUnsupportedFeatureLevel

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1202 · function

```
bool HandleUnsupportedFeatureLevel(EWindowsRHI & WindowsRHI,ERHIFeatureLevel::Type & FeatureLevel,TOptional<ERHIFeatureLevel::Type> ForcedFeatureLevel,const FParsedWindowsDynamicRHIConfig & Config)
```

AST · строки 1202–1229

```
1204 Если (ForcedFeatureLevel)
1206   Если (WindowsRHI == EWindowsRHI::D3D12 && FeatureLevel == ERHIFeatureLevel::SM6)
1208     Вызывает UE_LOGF(LogRHI, Log, "RHI %ls with Feature Level %ls is not supported on your system.", GetLogName(WindowsRHI), GetLogName(FeatureLevel))
1210     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RequiredDX12SM6", "DirectX 12 with Feature Level SM6 is not supported on your system. Try running without the -sm6 command line argument."))
1211     Вызывает FPlatformMisc::RequestExit(true, TEXT("HandleUnsupportedFeatureLevel"))
1214   Возвращает false
1217 Если (FeatureLevel == ERHIFeatureLevel::SM6)
1219   Записывает в GDynamicRHIFailedToInitializeAdvancedPlatform значение true
1222 Если (TOptional<ERHIFeatureLevel::Type> FallbackFeatureLevel = Config.GetNextHighestTargetedFeatureLevel(WindowsRHI, FeatureLevel))
1224   Записывает в FeatureLevel значение FallbackFeatureLevel.GetValue()
1225   Возвращает true
1228 Возвращает false
```

<a id="sym-1514601"></a>

## HandleUnsupportedRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1231 · function

```
bool HandleUnsupportedRHI(EWindowsRHI & WindowsRHI,ERHIFeatureLevel::Type & FeatureLevel,TOptional<EWindowsRHI> ForcedRHI,const FParsedWindowsDynamicRHIConfig & Config)
```

AST · строки 1231–1282

```
1233 Если (ForcedRHI)
1235   Если (ForcedRHI == EWindowsRHI::D3D12)
1237     Вызывает UE_LOGF(LogRHI, Log, "RHI %ls with Feature Level %ls is not supported on your system.", GetLogName(WindowsRHI), GetLogName(FeatureLevel))
1239     Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RequiredDX12", "DirectX 12 is not supported on your system. Try running without the -dx12 or -d3d12 command line argument."))
1240     Вызывает FPlatformMisc::RequestExit(true, TEXT("HandleUnsupportedRHI.ForcedRHI"))
1241     Возвращает false
1245 Если (WindowsRHI == EWindowsRHI::D3D12)
1247   Если (TOptional<ERHIFeatureLevel::Type> D3D11FeatureLevel = Config.GetHighestSupportedFeatureLevel(EWindowsRHI::D3D11))
1249     Записывает в WindowsRHI значение EWindowsRHI::D3D11
1250     Записывает в FeatureLevel значение D3D11FeatureLevel.GetValue()
1251     Возвращает true
1255 Вызывает UE_LOGF(LogRHI, Log, "RHI %ls is not supported on your system.", GetLogName(WindowsRHI))
1257 Если (WindowsRHI == EWindowsRHI::D3D12)
1259   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RequiredDX12", "DirectX 12 is not supported on your system. Try running without the -dx12 or -d3d12 command line argument."))
1260   Вызывает FPlatformMisc::RequestExit(true, TEXT("HandleUnsupportedRHI.D3D12"))
1263 Если (WindowsRHI == EWindowsRHI::D3D11)
1265   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RequiredDX11Feature_11_SM5", "A D3D11-compatible GPU (Feature Level 11.0, Shader Model 5.0) is required to run the engine."))
1266   Вызывает FPlatformMisc::RequestExit(true, TEXT("HandleUnsupportedRHI.D3D11"))
1269 Если (WindowsRHI == EWindowsRHI::Vulkan)
1271   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RequiredVulkan", "A compatible Vulkan Driver is required to run the engine."))
1272   Вызывает FPlatformMisc::RequestExit(true, TEXT("HandleUnsupportedRHI.Vulkan"))
1275 Если (WindowsRHI == EWindowsRHI::OpenGL)
1277   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("RequiredOpenGL", "OpenGL 4.3 is required to run the engine."))
1278   Вызывает FPlatformMisc::RequestExit(true, TEXT("HandleUnsupportedRHI.OpenGL"))
1281 Возвращает false
```

<a id="sym-1514602"></a>

## LogTDRSummary

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1284 · function

```
void LogTDRSummary()
```

AST с фрагментами · строки 1284–1301

```
1286 Объявляет — FTDRInfo TDRInfo = FWindowsPlatformMisc::GetTDRInfo();
1287 Объявляет — FString TDRSummary;
1288 Если (TDRInfo.Level == ETDRLevel::Recover && TDRInfo.Delay == FTDRInfo::DefaultDelay && TDRInfo.DdiDelay == FTDRInfo::DefaultDdiDelay)
1292   Обновляет TDRSummary операцией += с FString::Printf(TEXT("\r\n\t- TDR settings OK"))
1294 Иначе
1296   Обновляет TDRSummary операцией += с FString::Printf(TEXT("\r\n\t- TDR using non-default settings"))
1299 Обновляет TDRSummary операцией += с FString::Printf(TEXT(" - Level: %s, Delay: %d, DdiDelay: %d"), LexToString(TDRInfo.Level), TDRInfo.Delay, TDRInfo.DdiDelay)
1300 Вызывает UE_LOGF(LogRHI, Display, "Timeout Detection and Recovery (TDR) summary: %ls", *TDRSummary)
```

<a id="sym-1514603"></a>

## LoadDynamicRHIModule

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1303 · function

```
IDynamicRHIModule * LoadDynamicRHIModule(ERHIFeatureLevel::Type & DesiredFeatureLevel,const TCHAR * & LoadedRHIModuleName)
```

AST · строки 1303–1405

```
1305 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(LoadDynamicRHIModule)
1308 Вызывает FGenericDataDrivenShaderPlatformInfo::Initialize()
1310 Объявляет — bool bUseGPUCrashDebugging = false;
1311 Если (!GIsEditor && GConfig->GetBool(TEXT("D3DRHIPreference"), TEXT("bUseGPUCrashDebugging"), bUseGPUCrashDebugging, GGameUserSettingsIni))
1313   Объявляет — auto GPUCrashDebuggingCVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.GPUCrashDebugging"));
1314   Записывает в *GPUCrashDebuggingCVar значение bUseGPUCrashDebugging
1317 Объявляет — const FParsedWindowsDynamicRHIConfig Config = ParseWindowsDynamicRHIConfig();
1323 Объявляет — EWindowsRHI DefaultRHI = ChooseDefaultRHI(Config);
1324 Объявляет — const TOptional<EWindowsRHI> PreferredRHI = ChoosePreferredRHI(DefaultRHI);
1325 Объявляет — const TOptional<ERHIFeatureLevel::Type> ForcedFeatureLevel = GetForcedFeatureLevel();
1326 Объявляет — const TOptional<EWindowsRHI> ForcedRHI = ChooseForcedRHI(ForcedFeatureLevel, Config);
1328 Объявляет — EWindowsRHI ChosenRHI = DefaultRHI;
1329 Если (ForcedRHI)
1331   Записывает в ChosenRHI значение ForcedRHI.GetValue()
1333   Вызывает UE_LOGF(LogRHI, Log, "Using Forced RHI: %ls", GetLogName(ChosenRHI))
1335 Иначе
1335   Если (PreferredRHI)
1337     Если (Config.RHIConfigs[static_cast<uint32>(PreferredRHI.GetValue())].ShaderPlatforms.IsEmpty())
1339       Вызывает UE_LOGF(LogRHI, Log, "Preferred RHI has no ShaderPlatforms available: %ls", GetLogName(PreferredRHI.GetValue()))
1341     Иначе
1343       Записывает в ChosenRHI значение PreferredRHI.GetValue()
1344       Вызывает UE_LOGF(LogRHI, Log, "Using Preferred RHI: %ls", GetLogName(ChosenRHI))
1347   Иначе
1349     Вызывает UE_LOGF(LogRHI, Log, "Using Default RHI: %ls", GetLogName(ChosenRHI))
1352 Объявляет — bool bOutForceD3D11 = false;
1353 Записывает в DesiredFeatureLevel значение ChooseFeatureLevel(ChosenRHI, ForcedFeatureLevel, Config, bOutForceD3D11)
1354 Если (bOutForceD3D11)
1356   Записывает в ChosenRHI значение EWindowsRHI::D3D11
1357   Вызывает UE_LOGF(LogRHI, Log, "Using Device RHI: %ls", GetLogName(ChosenRHI))
1362 Объявляет — bool bTryWithNewConfig = false;
1363 Тело цикла — do
1365   Объявляет — const FString RHIName = GetRHINameFromWindowsRHI(ChosenRHI, DesiredFeatureLevel);
1366   Вызывает FApp::SetGraphicsRHI(RHIName)
1368   Объявляет — const TCHAR* ModuleName = ModuleNameFromWindowsRHI(ChosenRHI);
1370   Вызывает UE_LOGF(LogRHI, Log, "Loading RHI module %ls", ModuleName)
1372   Объявляет — IDynamicRHIModule* DynamicRHIModule = FModuleManager::LoadModulePtr<IDynamicRHIModule>(ModuleName);
1374   Вызывает UE_LOGF(LogRHI, Log, "Checking if RHI %ls with Feature Level %ls is supported by your system.", GetLogName(ChosenRHI), GetLogName(DesiredFeatureLevel))
1376   Если (DynamicRHIModule && DynamicRHIModule->IsSupported(DesiredFeatureLevel))
1378     Вызывает UE_LOGF(LogRHI, Log, "RHI %ls with Feature Level %ls is supported and will be used.", GetLogName(ChosenRHI), GetLogName(DesiredFeatureLevel))
1380     Записывает в LoadedRHIModuleName значение ModuleName
1381     Возвращает DynamicRHIModule
1384   Объявляет — const EWindowsRHI PreviousRHI = ChosenRHI;
1385   Объявляет — const ERHIFeatureLevel::Type PreviousFeatureLevel = DesiredFeatureLevel;
1387   Записывает в bTryWithNewConfig значение HandleUnsupportedFeatureLevel(ChosenRHI, DesiredFeatureLevel, ForcedFeatureLevel, Config)
1389   Если (!bTryWithNewConfig)
1391     Записывает в bTryWithNewConfig значение HandleUnsupportedRHI(ChosenRHI, DesiredFeatureLevel, ForcedRHI, Config)
1394   Если (bTryWithNewConfig)
1396     Вызывает UE_LOGF(LogRHI, Log, "RHI %ls with Feature Level %ls is not supported on your system, attempting to fall back to RHI %ls with Feature Level %ls", GetLogName(PreviousRHI), GetLogName(PreviousFeatureLevel), GetLogName(ChosenRHI), GetLogName(DesiredFeatureLevel))
1363 Условие продолжения — (bTryWithNewConfig)
1402 Вызывает UE_LOGF(LogRHI, Log, "RHI %ls with Feature Level %ls is not supported on your system. No RHI was supported, failing initialization.", GetLogName(ChosenRHI), GetLogName(DesiredFeatureLevel))
1404 Возвращает nullptr
```

<a id="sym-1514604"></a>

## PlatformCreateDynamicRHI

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1407 · function

```
FDynamicRHI * PlatformCreateDynamicRHI()
```

AST · строки 1407–1440

```
1409 Объявляет — FDynamicRHI* DynamicRHI = nullptr;
1411 Объявляет — ERHIFeatureLevel::Type RequestedFeatureLevel;
1412 Объявляет — const TCHAR* LoadedRHIModuleName;
1413 Объявляет — IDynamicRHIModule* DynamicRHIModule = LoadDynamicRHIModule(RequestedFeatureLevel, LoadedRHIModuleName);
1415 Вызывает FWindowsD3D::ReleaseCachedAdapterDevices()
1417 Если (DynamicRHIModule)
1420   Ветка препроцессора — #if WITH_WINDOWS_CONFIGRULES
1422     Вызывает SCOPED_BOOT_TIMING("FWindowsConfigRules::Parse")
1423     Вызывает FWindowsConfigRules::SetRHIPredefinedVars(LoadedRHIModuleName, LexToString(RequestedFeatureLevel))
1424     Вызывает FWindowsConfigRules::Parse()
1427     Вызывает SCOPED_BOOT_TIMING("ApplyWindowsCompatConfigRules")
1428     Вызывает FWindowsPlatformMisc::ApplyWindowsCompatConfigRules()
1433   Записывает в DynamicRHI значение DynamicRHIModule->CreateRHI(RequestedFeatureLevel)
1434   Записывает в GLoadedRHIModuleName значение LoadedRHIModuleName
1437 Вызывает LogTDRSummary()
1439 Возвращает DynamicRHI
```

<a id="sym-1514605"></a>

## GetSelectedDynamicRHIModuleName

Source/Runtime/RHI/Private/Windows/WindowsDynamicRHI.cpp, строка 1442 · function

```
const TCHAR * GetSelectedDynamicRHIModuleName(bool bCleanup)
```

AST · строки 1442–1465

```
1444 Вызывает check(FApp::CanEverRender())
1446 Если (GDynamicRHI)
1448   Вызывает check(!!GLoadedRHIModuleName)
1449   Возвращает GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1 ? GetES31ModuleName(GDynamicRHI->GetInterfaceType()) : GLoadedRHIModuleName
1451 Иначе
1453   Объявляет — ERHIFeatureLevel::Type DesiredFeatureLevel;
1454   Объявляет — const TCHAR* RHIModuleName;
1455   Объявляет — IDynamicRHIModule* DynamicRHIModule = LoadDynamicRHIModule(DesiredFeatureLevel, RHIModuleName);
1456   Вызывает check(DynamicRHIModule)
1457   Вызывает check(RHIModuleName)
1458   Если (bCleanup)
1460     Вызывает FModuleManager::Get().UnloadModule(RHIModuleName)
1463   Возвращает DesiredFeatureLevel == ERHIFeatureLevel::ES3_1 ? GetES31ModuleNameByString(RHIModuleName) : RHIModuleName
```

<a id="sym-1514606"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING

Source/Runtime/RHI/Public/Android/AndroidDataDrivenShaderPlatformInfo.inl, строка 8 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING(GetTargetsTiledGPU,true)
```

[Одноимённые определения макроса](macros.md#macro-636)

<a id="sym-1514607"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING

Source/Runtime/RHI/Public/Android/AndroidDataDrivenShaderPlatformInfo.inl, строка 9 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING(GetSupportsDxc,true)
```

[Одноимённые определения макроса](macros.md#macro-636)

<a id="sym-1514608"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING

Source/Runtime/RHI/Public/Android/AndroidDataDrivenShaderPlatformInfo.inl, строка 10 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING(GetSupportsUniformBufferObjects,true)
```

[Одноимённые определения макроса](macros.md#macro-636)

<a id="sym-1514609"></a>

## FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING_WITH_RETURN_TYPE

Source/Runtime/RHI/Public/Android/AndroidDataDrivenShaderPlatformInfo.inl, строка 13 · prototype

```
FDataDrivenShaderPlatformInfo::IMPLEMENT_DDPSPI_SETTING_WITH_RETURN_TYPE(ERHIFeatureLevel::Type,GetMaxFeatureLevel,FStaticFeatureLevel (UE_ANDROID_STATIC_FEATURE_LEVEL))
```

[Одноимённые определения макроса](macros.md#macro-637)

<a id="sym-1514610"></a>

## UE::FAndroidPlatformDynamicRHI::GetRHIOnReInitWindowCallback

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 12 · prototype

```
FRHIReInitWindowCallbackType & UE::FAndroidPlatformDynamicRHI::GetRHIOnReInitWindowCallback()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513244)

<a id="sym-1514611"></a>

## UE::FAndroidPlatformDynamicRHI::SetRHIOnReInitWindowCallback

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 13 · prototype

```
void UE::FAndroidPlatformDynamicRHI::SetRHIOnReInitWindowCallback(FRHIReInitWindowCallbackType && InRHIOnReInitWindowCallback)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513245)

<a id="sym-1514612"></a>

## UE::FAndroidPlatformDynamicRHI::GetRHIOnReleaseWindowCallback

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 16 · prototype

```
FRHIReleaseWindowCallbackType & UE::FAndroidPlatformDynamicRHI::GetRHIOnReleaseWindowCallback()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513246)

<a id="sym-1514613"></a>

## UE::FAndroidPlatformDynamicRHI::SetRHIOnReleaseWindowCallback

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 17 · prototype

```
void UE::FAndroidPlatformDynamicRHI::SetRHIOnReleaseWindowCallback(FRHIReleaseWindowCallbackType && InOnReleaseWindowCallback)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513247)

<a id="sym-1514614"></a>

## UE::FAndroidPlatformDynamicRHI::GetRHIOnWindowCreatedCallback

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 20 · prototype

```
FRHIOnWindowCreatedCallbackType & UE::FAndroidPlatformDynamicRHI::GetRHIOnWindowCreatedCallback()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513248)

<a id="sym-1514615"></a>

## UE::FAndroidPlatformDynamicRHI::SetRHIOnWindowCreatedCallback

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 21 · prototype

```
void UE::FAndroidPlatformDynamicRHI::SetRHIOnWindowCreatedCallback(FRHIOnWindowCreatedCallbackType && InOnWindowCreatedCallback)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513249)

<a id="sym-1514616"></a>

## UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::FPSOServicePriInfo

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 28 · prototype

```
UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::FPSOServicePriInfo(EPSOPrecacheCompileType PSOCompileType)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513242)

<a id="sym-1514617"></a>

## UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::GetPriorityInfo

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 29 · function

```
uint64 UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::GetPriorityInfo() const
```

AST · строки 29–29

```
29 Возвращает PriInfo
```

<a id="sym-1514618"></a>

## UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::SetSchedPolicy

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 31 · function

```
void UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::SetSchedPolicy(char SchedPolicy,char SchedPri)
```

AST · строки 31–31

```
31 Вызывает check(SchedPri < 128)
31 Записывает в PriInfo значение PriInfo | 1 << 0 | (SchedPolicy << 8) | ((SchedPri + 128) & 0xFF) << 16
```

<a id="sym-1514619"></a>

## UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::SetNice

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 32 · function

```
void UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::SetNice(char Nice)
```

AST · строки 32–32

```
32 Вызывает check(Nice < 128)
32 Записывает в PriInfo значение PriInfo | 1 << 1 | ((Nice + 128) & 0xFF) << 24
```

<a id="sym-1514620"></a>

## UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::SetAffinity

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 33 · function

```
void UE::FAndroidPlatformDynamicRHI::FPSOServicePriInfo::SetAffinity(uint32 AffinityMask)
```

AST · строки 33–33

```
33 Записывает в PriInfo значение PriInfo | 1 << 2 | ((uint64)AffinityMask << 32)
```

<a id="sym-1514621"></a>

## UE::FAndroidPlatformDynamicRHI::GetPSOServiceFailureThreshold

Source/Runtime/RHI/Public/Android/AndroidDynamicRHI.h, строка 37 · prototype

```
int32 UE::FAndroidPlatformDynamicRHI::GetPSOServiceFailureThreshold()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513243)

<a id="sym-1514622"></a>

## FStaticFeatureLevel::FStaticFeatureLevel

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 13 · function

```
FStaticFeatureLevel::FStaticFeatureLevel(const ERHIFeatureLevel::Type InFeatureLevel)
```

Передаёт управление checkSlow с аргументами InFeatureLevel == UE_ANDROID_STATIC_FEATURE_LEVEL. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает checkSlow(InFeatureLevel == UE_ANDROID_STATIC_FEATURE_LEVEL)
```

<a id="sym-1514623"></a>

## FStaticFeatureLevel::FStaticFeatureLevel

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 18 · function

```
FStaticFeatureLevel::FStaticFeatureLevel(const TEnumAsByte<ERHIFeatureLevel::Type> InFeatureLevel)
```

AST · строки 18–21

```
20 Вызывает checkSlow(InFeatureLevel.GetValue() == UE_ANDROID_STATIC_FEATURE_LEVEL)
```

<a id="sym-1514624"></a>

## FStaticFeatureLevel::operator ERHIFeatureLevel::Type

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 23 · function

```
FStaticFeatureLevel::operator ERHIFeatureLevel::Type() const
```

Границы Ctags · строки 23–26

```
25 Возвращает UE_ANDROID_STATIC_FEATURE_LEVEL
```

<a id="sym-1514625"></a>

## FStaticFeatureLevel::operator ==

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 28 · function

```
bool FStaticFeatureLevel::operator ==(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда UE_ANDROID_STATIC_FEATURE_LEVEL.

AST · строки 28–31

```
30 Возвращает Other == UE_ANDROID_STATIC_FEATURE_LEVEL
```

<a id="sym-1514626"></a>

## FStaticFeatureLevel::operator !=

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 33 · function

```
bool FStaticFeatureLevel::operator !=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор != для левого операнда Other и правого операнда UE_ANDROID_STATIC_FEATURE_LEVEL.

AST · строки 33–36

```
35 Возвращает Other != UE_ANDROID_STATIC_FEATURE_LEVEL
```

<a id="sym-1514627"></a>

## FStaticFeatureLevel::operator <=

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 38 · function

```
bool FStaticFeatureLevel::operator <=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор <= для левого операнда UE_ANDROID_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 38–41

```
40 Возвращает UE_ANDROID_STATIC_FEATURE_LEVEL <= Other
```

<a id="sym-1514628"></a>

## FStaticFeatureLevel::operator <

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 43 · function

```
bool FStaticFeatureLevel::operator <(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор < для левого операнда UE_ANDROID_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 43–46

```
45 Возвращает UE_ANDROID_STATIC_FEATURE_LEVEL < Other
```

<a id="sym-1514629"></a>

## FStaticFeatureLevel::operator >=

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 48 · function

```
bool FStaticFeatureLevel::operator >=(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор >= для левого операнда UE_ANDROID_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 48–51

```
50 Возвращает UE_ANDROID_STATIC_FEATURE_LEVEL >= Other
```

<a id="sym-1514630"></a>

## FStaticFeatureLevel::operator >

Source/Runtime/RHI/Public/Android/AndroidStaticFeatureLevel.inl, строка 53 · function

```
bool FStaticFeatureLevel::operator >(const ERHIFeatureLevel::Type Other) const
```

Результат определяет оператор > для левого операнда UE_ANDROID_STATIC_FEATURE_LEVEL и правого операнда Other.

AST · строки 53–56

```
55 Возвращает UE_ANDROID_STATIC_FEATURE_LEVEL > Other
```

<a id="sym-1514631"></a>

## FStaticShaderPlatform::FStaticShaderPlatform

Source/Runtime/RHI/Public/Android/AndroidStaticShaderPlatform.inl, строка 19 · function

```
FStaticShaderPlatform::FStaticShaderPlatform(const EShaderPlatform InPlatform)
```

Передаёт управление checkSlow с аргументами UE_ANDROID_STATIC_SHADER_PLATFORM == InPlatform. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает checkSlow(UE_ANDROID_STATIC_SHADER_PLATFORM == InPlatform)
```

<a id="sym-1514632"></a>

## FStaticShaderPlatform::operator EShaderPlatform

Source/Runtime/RHI/Public/Android/AndroidStaticShaderPlatform.inl, строка 24 · function

```
FStaticShaderPlatform::operator EShaderPlatform() const
```

Границы Ctags · строки 24–27

```
26 Возвращает UE_ANDROID_STATIC_SHADER_PLATFORM
```

<a id="sym-1514633"></a>

## FStaticShaderPlatform::operator ==

Source/Runtime/RHI/Public/Android/AndroidStaticShaderPlatform.inl, строка 29 · function

```
bool FStaticShaderPlatform::operator ==(const EShaderPlatform Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда UE_ANDROID_STATIC_SHADER_PLATFORM.

AST · строки 29–32

```
31 Возвращает Other == UE_ANDROID_STATIC_SHADER_PLATFORM
```

<a id="sym-1514634"></a>

## FStaticShaderPlatform::operator !=

Source/Runtime/RHI/Public/Android/AndroidStaticShaderPlatform.inl, строка 34 · function

```
bool FStaticShaderPlatform::operator !=(const EShaderPlatform Other) const
```

Результат определяет оператор != для левого операнда Other и правого операнда UE_ANDROID_STATIC_SHADER_PLATFORM.

AST · строки 34–37

```
36 Возвращает Other != UE_ANDROID_STATIC_SHADER_PLATFORM
```

<a id="sym-1514635"></a>

## FBoundShaderStateKey::FBoundShaderStateKey

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 20 · function

```
FBoundShaderStateKey::FBoundShaderStateKey(FRHIVertexDeclaration * InVertexDeclaration,FRHIVertexShader * InVertexShader,FRHIPixelShader * InPixelShader,FRHIGeometryShader * InGeometryShader=nullptr)
```

AST · строки 20–30

```
26 Инициализирует — : VertexDeclaration(InVertexDeclaration) , VertexShader(InVertexShader) , PixelShader(InPixelShader) , GeometryShader(InGeometryShader)
30 Пустое тело функции.
```

<a id="sym-1514636"></a>

## FBoundShaderStateKey::FBoundShaderStateKey

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 33 · function

```
FBoundShaderStateKey::FBoundShaderStateKey(FRHIMeshShader * InMeshShader,FRHIAmplificationShader * InAmplificationShader,FRHIPixelShader * InPixelShader)
```

AST · строки 33–41

```
38 Инициализирует — : MeshShader(InMeshShader) , AmplificationShader(InAmplificationShader) , PixelShader(InPixelShader)
41 Пустое тело функции.
```

<a id="sym-1514637"></a>

## FBoundShaderStateKey::GetVertexShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 46 · function

```
FRHIVertexShader * FBoundShaderStateKey::GetVertexShader() const
```

AST · строки 46–46

```
46 Возвращает VertexShader
```

<a id="sym-1514638"></a>

## FBoundShaderStateKey::GetMeshShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 47 · function

```
FRHIMeshShader * FBoundShaderStateKey::GetMeshShader() const
```

AST · строки 47–47

```
47 Возвращает MeshShader
```

<a id="sym-1514639"></a>

## FBoundShaderStateKey::GetAmplificationShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 48 · function

```
FRHIAmplificationShader * FBoundShaderStateKey::GetAmplificationShader() const
```

AST · строки 48–48

```
48 Возвращает AmplificationShader
```

<a id="sym-1514640"></a>

## FBoundShaderStateKey::GetPixelShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 49 · function

```
FRHIPixelShader * FBoundShaderStateKey::GetPixelShader() const
```

AST · строки 49–49

```
49 Возвращает PixelShader
```

<a id="sym-1514641"></a>

## FBoundShaderStateKey::GetGeometryShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 50 · function

```
FRHIGeometryShader * FBoundShaderStateKey::GetGeometryShader() const
```

AST · строки 50–50

```
50 Возвращает GeometryShader
```

<a id="sym-1514642"></a>

## FBoundShaderStateKey::GetVertexDeclaration

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 55 · function

```
FRHIVertexDeclaration * FBoundShaderStateKey::GetVertexDeclaration() const
```

AST · строки 55–55

```
55 Возвращает VertexDeclaration
```

<a id="sym-1514643"></a>

## FBoundShaderStateLookupKey::FBoundShaderStateLookupKey

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 92 · function

```
FBoundShaderStateLookupKey::FBoundShaderStateLookupKey(const FBoundShaderStateKey & Key)
```

AST · строки 92–99

```
93 Инициализирует — : VertexDeclaration(Key.VertexDeclaration.GetReference()) , VertexShader(Key.VertexShader.GetReference()) , MeshShader(Key.MeshShader.GetReference()) , AmplificationShader(Key.AmplificationShader.GetReference()) , PixelShader(Key.PixelShader.GetReference()) , GeometryShader(Key.GeometryShader.GetReference())
99 Пустое тело функции.
```

<a id="sym-1514644"></a>

## FBoundShaderStateLookupKey::FBoundShaderStateLookupKey

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 101 · function

```
FBoundShaderStateLookupKey::FBoundShaderStateLookupKey(FRHIVertexDeclaration * InVertexDeclaration,FRHIVertexShader * InVertexShader,FRHIPixelShader * InPixelShader,FRHIGeometryShader * InGeometryShader=nullptr)
```

AST · строки 101–111

```
107 Инициализирует — : VertexDeclaration(InVertexDeclaration) , VertexShader(InVertexShader) , PixelShader(InPixelShader) , GeometryShader(InGeometryShader)
111 Пустое тело функции.
```

<a id="sym-1514645"></a>

## FBoundShaderStateLookupKey::FBoundShaderStateLookupKey

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 113 · function

```
FBoundShaderStateLookupKey::FBoundShaderStateLookupKey(FRHIMeshShader * InMeshShader,FRHIAmplificationShader * InAmplificationShader,FRHIPixelShader * InPixelShader)
```

AST · строки 113–121

```
118 Инициализирует — : MeshShader(InMeshShader) , AmplificationShader(InAmplificationShader) , PixelShader(InPixelShader)
121 Пустое тело функции.
```

<a id="sym-1514646"></a>

## operator ==

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 128 · function

```
bool operator ==(const FBoundShaderStateLookupKey & A,const FBoundShaderStateLookupKey & B)
```

AST · строки 128–136

```
130 Возвращает A.VertexDeclaration == B.VertexDeclaration && A.VertexShader == B.VertexShader && A.MeshShader == B.MeshShader && A.AmplificationShader == B.AmplificationShader && A.PixelShader == B.PixelShader && A.GeometryShader == B.GeometryShader
```

<a id="sym-1514647"></a>

## GetTypeHash

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 143 · function

```
uint32 GetTypeHash(const FBoundShaderStateLookupKey & Key)
```

AST · строки 143–151

```
145 Возвращает GetTypeHash(Key.VertexDeclaration) ^ GetTypeHash(Key.VertexShader) ^ GetTypeHash(Key.MeshShader) ^ GetTypeHash(Key.AmplificationShader) ^ GetTypeHash(Key.PixelShader) ^ GetTypeHash(Key.GeometryShader)
```

<a id="sym-1514648"></a>

## FCachedBoundShaderStateLink::FCachedBoundShaderStateLink

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 178 · prototype

```
FCachedBoundShaderStateLink::FCachedBoundShaderStateLink(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIBoundShaderState * InBoundShaderState,bool bAddToSingleThreadedCache=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513265)

Комментарий исходника

```
Adds the bound shader state to the cache.
```

<a id="sym-1514649"></a>

## FCachedBoundShaderStateLink::FCachedBoundShaderStateLink

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 187 · prototype

```
FCachedBoundShaderStateLink::FCachedBoundShaderStateLink(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader,FRHIBoundShaderState * InBoundShaderState,bool bAddToSingleThreadedCache=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513266)

Комментарий исходника

```
Adds the bound shader state to the cache.
```

<a id="sym-1514650"></a>

## FCachedBoundShaderStateLink::FCachedBoundShaderStateLink

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 197 · prototype

```
FCachedBoundShaderStateLink::FCachedBoundShaderStateLink(FRHIMeshShader * MeshShader,FRHIAmplificationShader * AmplificationShader,FRHIPixelShader * PixelShader,FRHIBoundShaderState * InBoundShaderState,bool bAddToSingleThreadedCache=true)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513267)

Комментарий исходника

```
Adds the bound shader state to the cache.
```

<a id="sym-1514651"></a>

## FCachedBoundShaderStateLink::~FCachedBoundShaderStateLink

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 206 · prototype

```
FCachedBoundShaderStateLink::~FCachedBoundShaderStateLink()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513268)

Комментарий исходника

```
Destructor.  Removes the bound shader state from the cache.
```

<a id="sym-1514652"></a>

## FCachedBoundShaderStateLink::GetVertexShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 211 · function

```
FRHIVertexShader * FCachedBoundShaderStateLink::GetVertexShader() const
```

Возвращает результат Key.GetVertexShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает Key.GetVertexShader()
```

<a id="sym-1514653"></a>

## FCachedBoundShaderStateLink::GetMeshShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 212 · function

```
FRHIMeshShader * FCachedBoundShaderStateLink::GetMeshShader() const
```

Возвращает результат Key.GetMeshShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–212

```
212 Возвращает Key.GetMeshShader()
```

<a id="sym-1514654"></a>

## FCachedBoundShaderStateLink::GetAmplificationShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 213 · function

```
FRHIAmplificationShader * FCachedBoundShaderStateLink::GetAmplificationShader() const
```

Возвращает результат Key.GetAmplificationShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает Key.GetAmplificationShader()
```

<a id="sym-1514655"></a>

## FCachedBoundShaderStateLink::GetPixelShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 214 · function

```
FRHIPixelShader * FCachedBoundShaderStateLink::GetPixelShader() const
```

Возвращает результат Key.GetPixelShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–214

```
214 Возвращает Key.GetPixelShader()
```

<a id="sym-1514656"></a>

## FCachedBoundShaderStateLink::GetGeometryShader

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 215 · function

```
FRHIGeometryShader * FCachedBoundShaderStateLink::GetGeometryShader() const
```

Возвращает результат Key.GetGeometryShader без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает Key.GetGeometryShader()
```

<a id="sym-1514657"></a>

## FCachedBoundShaderStateLink::GetVertexDeclaration

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 220 · function

```
FRHIVertexDeclaration * FCachedBoundShaderStateLink::GetVertexDeclaration() const
```

Возвращает результат Key.GetVertexDeclaration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–220

```
220 Возвращает Key.GetVertexDeclaration()
```

<a id="sym-1514658"></a>

## GetCachedBoundShaderState

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 232 · prototype

```
FCachedBoundShaderStateLink * GetCachedBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader=nullptr,FRHIMeshShader * MeshShader=nullptr,FRHIAmplificationShader * AmplificationShader=nullptr)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513269)

Комментарий исходника

```
Searches for a cached bound shader state.
@return If a bound shader state matching the parameters is cached, it is returned; otherwise NULL is returned.
```

<a id="sym-1514659"></a>

## EmptyCachedBoundShaderStates

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 241 · prototype

```
void EmptyCachedBoundShaderStates()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513273)

<a id="sym-1514660"></a>

## FCachedBoundShaderStateLink_Threadsafe::FCachedBoundShaderStateLink_Threadsafe

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 247 · function

```
FCachedBoundShaderStateLink_Threadsafe::FCachedBoundShaderStateLink_Threadsafe(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIBoundShaderState * InBoundShaderState)
```

AST · строки 247–255

```
253 Инициализирует — : FCachedBoundShaderStateLink(VertexDeclaration, VertexShader, PixelShader, InBoundShaderState, false)
254 Пустое тело функции.
```

<a id="sym-1514661"></a>

## FCachedBoundShaderStateLink_Threadsafe::FCachedBoundShaderStateLink_Threadsafe

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 258 · function

```
FCachedBoundShaderStateLink_Threadsafe::FCachedBoundShaderStateLink_Threadsafe(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader,FRHIBoundShaderState * InBoundShaderState)
```

AST · строки 258–267

```
265 Инициализирует — : FCachedBoundShaderStateLink(VertexDeclaration, VertexShader, PixelShader, GeometryShader, InBoundShaderState, false)
266 Пустое тело функции.
```

<a id="sym-1514662"></a>

## FCachedBoundShaderStateLink_Threadsafe::FCachedBoundShaderStateLink_Threadsafe

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 270 · function

```
FCachedBoundShaderStateLink_Threadsafe::FCachedBoundShaderStateLink_Threadsafe(FRHIMeshShader * MeshShader,FRHIAmplificationShader * AmplificationShader,FRHIPixelShader * PixelShader,FRHIBoundShaderState * InBoundShaderState)
```

AST · строки 270–278

```
276 Инициализирует — : FCachedBoundShaderStateLink(MeshShader, AmplificationShader, PixelShader, InBoundShaderState, false)
277 Пустое тело функции.
```

<a id="sym-1514663"></a>

## FCachedBoundShaderStateLink_Threadsafe::AddToCache

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 280 · prototype

```
void FCachedBoundShaderStateLink_Threadsafe::AddToCache()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513270)

<a id="sym-1514664"></a>

## FCachedBoundShaderStateLink_Threadsafe::RemoveFromCache

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 281 · prototype

```
void FCachedBoundShaderStateLink_Threadsafe::RemoveFromCache()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513271)

<a id="sym-1514665"></a>

## GetCachedBoundShaderState_Threadsafe

Source/Runtime/RHI/Public/BoundShaderStateCache.h, строка 288 · prototype

```
FBoundShaderStateRHIRef GetCachedBoundShaderState_Threadsafe(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader=nullptr,FRHIMeshShader * MeshShader=nullptr,FRHIAmplificationShader * AmplificationShader=nullptr)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513272)

Комментарий исходника

```
Searches for a cached bound shader state. Threadsafe version.
@return If a bound shader state matching the parameters is cached, it is returned; otherwise NULL is returned.
```

<a id="sym-1514666"></a>

## FGenericDataDrivenShaderPlatformInfo::FGenericDataDrivenShaderPlatformInfo

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 142 · function

```
FGenericDataDrivenShaderPlatformInfo::FGenericDataDrivenShaderPlatformInfo()
```

AST · строки 142–147

```
144 Вызывает FMemory::Memzero(this, sizeof(*this))
146 Вызывает SetDefaultValues()
```

<a id="sym-1514667"></a>

## FGenericDataDrivenShaderPlatformInfo::FGenericDataDrivenShaderPlatformInfo

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 149 · prototype

```
FGenericDataDrivenShaderPlatformInfo::FGenericDataDrivenShaderPlatformInfo(const FGenericDataDrivenShaderPlatformInfo &)
```

Явное объявление · строки 149–149

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514668"></a>

## FGenericDataDrivenShaderPlatformInfo::SetDefaultValues

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 151 · prototype

```
void FGenericDataDrivenShaderPlatformInfo::SetDefaultValues()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513281)

<a id="sym-1514669"></a>

## FGenericDataDrivenShaderPlatformInfo::Initialize

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 154 · prototype

```
void FGenericDataDrivenShaderPlatformInfo::Initialize()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513283)

<a id="sym-1514670"></a>

## FGenericDataDrivenShaderPlatformInfo::GetShaderPlatformFromName

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 155 · prototype

```
const EShaderPlatform FGenericDataDrivenShaderPlatformInfo::GetShaderPlatformFromName(const FName ShaderPlatformName)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513290)

<a id="sym-1514671"></a>

## FGenericDataDrivenShaderPlatformInfo::GetName

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 157 · function

```
const FName FGenericDataDrivenShaderPlatformInfo::GetName(const FStaticShaderPlatform Platform)
```

AST · строки 157–161

```
159 Вызывает check(IsValid(Platform))
160 Возвращает Infos[Platform].Name
```

<a id="sym-1514672"></a>

## FGenericDataDrivenShaderPlatformInfo::GetPlatformName

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 163 · function

```
const FName FGenericDataDrivenShaderPlatformInfo::GetPlatformName(const FStaticShaderPlatform Platform)
```

AST · строки 163–167

```
165 Вызывает check(IsValid(Platform))
166 Возвращает Infos[Platform].PlatformName
```

<a id="sym-1514673"></a>

## FGenericDataDrivenShaderPlatformInfo::GetShaderFormat

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 169 · function

```
const FName FGenericDataDrivenShaderPlatformInfo::GetShaderFormat(const FStaticShaderPlatform Platform)
```

AST · строки 169–173

```
171 Вызывает check(IsValid(Platform))
172 Возвращает Infos[Platform].ShaderFormat
```

<a id="sym-1514674"></a>

## FGenericDataDrivenShaderPlatformInfo::GetShaderPlatformPropertiesHash

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 175 · function

```
uint32 FGenericDataDrivenShaderPlatformInfo::GetShaderPlatformPropertiesHash(const FStaticShaderPlatform Platform)
```

AST · строки 175–179

```
177 Вызывает check(IsValid(Platform))
178 Возвращает Infos[Platform].ShaderPropertiesHash
```

<a id="sym-1514675"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsLanguageD3D

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 181 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsLanguageD3D(const FStaticShaderPlatform Platform)
```

AST · строки 181–185

```
183 Вызывает check(IsValid(Platform))
184 Возвращает Infos[Platform].Language == LANGUAGE_D3D
```

<a id="sym-1514676"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsLanguageMetal

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 187 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsLanguageMetal(const FStaticShaderPlatform Platform)
```

AST · строки 187–191

```
189 Вызывает check(IsValid(Platform))
190 Возвращает Infos[Platform].Language == LANGUAGE_Metal
```

<a id="sym-1514677"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsLanguageOpenGL

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 193 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsLanguageOpenGL(const FStaticShaderPlatform Platform)
```

AST · строки 193–197

```
195 Вызывает check(IsValid(Platform))
196 Возвращает Infos[Platform].Language == LANGUAGE_OpenGL
```

<a id="sym-1514678"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsLanguageVulkan

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 199 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsLanguageVulkan(const FStaticShaderPlatform Platform)
```

AST · строки 199–203

```
201 Вызывает check(IsValid(Platform))
202 Возвращает Infos[Platform].Language == LANGUAGE_Vulkan
```

<a id="sym-1514679"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsLanguageSony

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 205 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsLanguageSony(const FStaticShaderPlatform Platform)
```

AST · строки 205–209

```
207 Вызывает check(IsValid(Platform))
208 Возвращает Infos[Platform].Language == LANGUAGE_Sony
```

<a id="sym-1514680"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsLanguageNintendo

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 211 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsLanguageNintendo(const FStaticShaderPlatform Platform)
```

AST · строки 211–215

```
213 Вызывает check(IsValid(Platform))
214 Возвращает Infos[Platform].Language == LANGUAGE_Nintendo
```

<a id="sym-1514681"></a>

## FGenericDataDrivenShaderPlatformInfo::GetLanguage

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 217 · function

```
const FName FGenericDataDrivenShaderPlatformInfo::GetLanguage(const FStaticShaderPlatform Platform)
```

AST · строки 217–224

```
219 Если (IsValid(Platform))
221   Возвращает Infos[Platform].Language
223 Возвращает NAME_None
```

<a id="sym-1514682"></a>

## FGenericDataDrivenShaderPlatformInfo::GetMaxFeatureLevel

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 226 · function

```
const ERHIFeatureLevel::Type FGenericDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(const FStaticShaderPlatform Platform)
```

AST · строки 226–230

```
228 Вызывает check(IsValid(Platform))
229 Возвращает Infos[Platform].MaxFeatureLevel
```

<a id="sym-1514683"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsMobile

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 232 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsMobile(const FStaticShaderPlatform Platform)
```

AST · строки 232–236

```
234 Вызывает check(IsValid(Platform))
235 Возвращает Infos[Platform].bIsMobile
```

<a id="sym-1514684"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsMetalMobileSM5

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 238 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsMetalMobileSM5(const FStaticShaderPlatform Platform)
```

Результат определяет оператор == для левого операнда Platform и правого операнда SP_METAL_SM5_IOS.

AST · строки 238–241

```
240 Возвращает Platform == SP_METAL_SM5_IOS
```

<a id="sym-1514685"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsMetalMobileSM6

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 243 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsMetalMobileSM6(const FStaticShaderPlatform Platform)
```

Результат определяет оператор == для левого операнда Platform и правого операнда SP_METAL_SM6_IOS.

AST · строки 243–246

```
245 Возвращает Platform == SP_METAL_SM6_IOS
```

<a id="sym-1514686"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsPC

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 248 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsPC(const FStaticShaderPlatform Platform)
```

AST · строки 248–252

```
250 Вызывает check(IsValid(Platform))
251 Возвращает Infos[Platform].bIsPC
```

<a id="sym-1514687"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsConsole

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 254 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsConsole(const FStaticShaderPlatform Platform)
```

AST · строки 254–258

```
256 Вызывает check(IsValid(Platform))
257 Возвращает Infos[Platform].bIsConsole
```

<a id="sym-1514688"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsAndroidOpenGLES

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 260 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsAndroidOpenGLES(const FStaticShaderPlatform Platform)
```

AST · строки 260–264

```
262 Вызывает check(IsValid(Platform))
263 Возвращает Infos[Platform].bIsAndroidOpenGLES
```

<a id="sym-1514689"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDebugViewShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 266 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDebugViewShaders(const FStaticShaderPlatform Platform)
```

AST · строки 266–270

```
268 Вызывает check(IsValid(Platform))
269 Возвращает Infos[Platform].bSupportsDebugViewShaders
```

<a id="sym-1514690"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsMobileMultiView

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 272 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsMobileMultiView(const FStaticShaderPlatform Platform)
```

AST · строки 272–276

```
274 Вызывает check(IsValid(Platform))
275 Возвращает Infos[Platform].bSupportsMobileMultiView
```

<a id="sym-1514691"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsArrayTextureCompression

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 278 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsArrayTextureCompression(const FStaticShaderPlatform Platform)
```

AST · строки 278–282

```
280 Вызывает check(IsValid(Platform))
281 Возвращает Infos[Platform].bSupportsArrayTextureCompression
```

<a id="sym-1514692"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDistanceFields

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 284 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDistanceFields(const FStaticShaderPlatform Platform)
```

AST · строки 284–288

```
286 Вызывает check(IsValid(Platform))
287 Возвращает Infos[Platform].bSupportsDistanceFields
```

<a id="sym-1514693"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDiaphragmDOF

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 290 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDiaphragmDOF(const FStaticShaderPlatform Platform)
```

AST · строки 290–294

```
292 Вызывает check(IsValid(Platform))
293 Возвращает Infos[Platform].bSupportsDiaphragmDOF
```

<a id="sym-1514694"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRGBColorBuffer

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 296 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRGBColorBuffer(const FStaticShaderPlatform Platform)
```

AST · строки 296–300

```
298 Вызывает check(IsValid(Platform))
299 Возвращает Infos[Platform].bSupportsRGBColorBuffer
```

<a id="sym-1514695"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsPercentageCloserShadows

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 302 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsPercentageCloserShadows(const FStaticShaderPlatform Platform)
```

AST · строки 302–306

```
304 Вызывает check(IsValid(Platform))
305 Возвращает Infos[Platform].bSupportsPercentageCloserShadows
```

<a id="sym-1514696"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsIndexBufferUAVs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 308 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsIndexBufferUAVs(const FStaticShaderPlatform Platform)
```

AST · строки 308–312

```
310 Вызывает check(IsValid(Platform))
311 Возвращает Infos[Platform].bSupportsIndexBufferUAVs
```

<a id="sym-1514697"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsInstancedStereo

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 314 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsInstancedStereo(const FStaticShaderPlatform Platform)
```

AST · строки 314–318

```
316 Вызывает check(IsValid(Platform))
317 Возвращает Infos[Platform].bSupportsInstancedStereo
```

<a id="sym-1514698"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsMultiViewport

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 320 · function

```
const ERHIFeatureSupport FGenericDataDrivenShaderPlatformInfo::GetSupportsMultiViewport(const FStaticShaderPlatform Platform)
```

AST · строки 320–324

```
322 Вызывает check(IsValid(Platform))
323 Возвращает ERHIFeatureSupport(Infos[Platform].SupportsMultiViewport)
```

<a id="sym-1514699"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsMSAA

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 326 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsMSAA(const FStaticShaderPlatform Platform)
```

AST · строки 326–330

```
328 Вызывает check(IsValid(Platform))
329 Возвращает Infos[Platform].bSupportsMSAA
```

<a id="sym-1514700"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupports4ComponentUAVReadWrite

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 332 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupports4ComponentUAVReadWrite(const FStaticShaderPlatform Platform)
```

AST · строки 332–336

```
334 Вызывает check(IsValid(Platform))
335 Возвращает Infos[Platform].bSupports4ComponentUAVReadWrite
```

<a id="sym-1514701"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsSwapchainUAVs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 338 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsSwapchainUAVs(const FStaticShaderPlatform Platform)
```

AST · строки 338–342

```
340 Вызывает check(IsValid(Platform))
341 Возвращает Infos[Platform].bSupportsSwapchainUAVs
```

<a id="sym-1514702"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsShaderRootConstants

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 344 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsShaderRootConstants(const FStaticShaderPlatform Platform)
```

AST · строки 344–348

```
346 Вызывает check(IsValid(Platform))
347 Возвращает Infos[Platform].bSupportsShaderRootConstants
```

<a id="sym-1514703"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsShaderBundleDispatch

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 350 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsShaderBundleDispatch(const FStaticShaderPlatform Platform)
```

AST · строки 350–354

```
352 Вызывает check(IsValid(Platform))
353 Возвращает Infos[Platform].bSupportsShaderBundleDispatch
```

<a id="sym-1514704"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRenderTargetWriteMask

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 356 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRenderTargetWriteMask(const FStaticShaderPlatform Platform)
```

AST · строки 356–360

```
358 Вызывает check(IsValid(Platform))
359 Возвращает Infos[Platform].bSupportsRenderTargetWriteMask
```

<a id="sym-1514705"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 362 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportSceneDataCompressedTransforms(const FStaticShaderPlatform Platform)
```

AST · строки 362–366

```
364 Вызывает check(IsValid(Platform))
365 Возвращает Infos[Platform].bSupportsSceneDataCompressedTransforms
```

<a id="sym-1514706"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracing

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 368 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracing(const FStaticShaderPlatform Platform)
```

AST · строки 368–372

```
370 Вызывает check(IsValid(Platform))
371 Возвращает Infos[Platform].bSupportsRayTracing
```

<a id="sym-1514707"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 374 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingShaders(const FStaticShaderPlatform Platform)
```

AST · строки 374–379

```
376 Вызывает check(IsValid(Platform))
378 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsRayTracingShaders
```

<a id="sym-1514708"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsInlineRayTracing

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 381 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsInlineRayTracing(const FStaticShaderPlatform Platform)
```

AST · строки 381–385

```
383 Вызывает check(IsValid(Platform))
384 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsInlineRayTracing
```

<a id="sym-1514709"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresBindlessForInlineRayTracing

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 387 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresBindlessForInlineRayTracing(const FStaticShaderPlatform Platform)
```

AST · строки 387–391

```
389 Вызывает check(IsValid(Platform))
390 Возвращает Infos[Platform].bInlineRayTracingRequiresBindless
```

<a id="sym-1514710"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingCallableShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 393 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingCallableShaders(const FStaticShaderPlatform Platform)
```

AST · строки 393–397

```
395 Вызывает check(IsValid(Platform))
396 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsRayTracingCallableShaders
```

<a id="sym-1514711"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingProceduralPrimitive

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 399 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingProceduralPrimitive(const FStaticShaderPlatform Platform)
```

AST · строки 399–403

```
401 Вызывает check(IsValid(Platform))
402 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsRayTracingProceduralPrimitive
```

<a id="sym-1514712"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingLinearSweptSpheres

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 405 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingLinearSweptSpheres(const FStaticShaderPlatform Platform)
```

AST · строки 405–409

```
407 Вызывает check(IsValid(Platform))
408 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsRayTracingLinearSweptSpheres
```

<a id="sym-1514713"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingTraversalStatistics

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 411 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingTraversalStatistics(const FStaticShaderPlatform Platform)
```

AST · строки 411–415

```
413 Вызывает check(IsValid(Platform))
414 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsRayTracingTraversalStatistics
```

<a id="sym-1514714"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingIndirectInstanceData

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 417 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingIndirectInstanceData(const FStaticShaderPlatform Platform)
```

AST · строки 417–421

```
419 Вызывает check(IsValid(Platform))
420 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsRayTracingIndirectInstanceData
```

<a id="sym-1514715"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingClusterOps

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 423 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRayTracingClusterOps(const FStaticShaderPlatform Platform)
```

AST · строки 423–427

```
425 Вызывает check(IsValid(Platform))
426 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsRayTracingClusterOps
```

<a id="sym-1514716"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsPathTracing

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 429 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsPathTracing(const FStaticShaderPlatform Platform)
```

AST · строки 429–433

```
431 Вызывает check(IsValid(Platform))
432 Возвращает Infos[Platform].bSupportsRayTracing && Infos[Platform].bSupportsPathTracing
```

<a id="sym-1514717"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsShaderExecutionReordering

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 435 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsShaderExecutionReordering(const FStaticShaderPlatform Platform)
```

AST · строки 435–439

```
437 Вызывает check(IsValid(Platform))
438 Возвращает Infos[Platform].bSupportsShaderExecutionReordering
```

<a id="sym-1514718"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsComputeFramework

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 441 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsComputeFramework(const FStaticShaderPlatform Platform)
```

AST · строки 441–445

```
443 Вызывает check(IsValid(Platform))
444 Возвращает Infos[Platform].bSupportsComputeFramework
```

<a id="sym-1514719"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsAnisotropicMaterials

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 447 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsAnisotropicMaterials(const FStaticShaderPlatform Platform)
```

AST · строки 447–451

```
449 Вызывает check(IsValid(Platform))
450 Возвращает Infos[Platform].bSupportsAnisotropicMaterials
```

<a id="sym-1514720"></a>

## FGenericDataDrivenShaderPlatformInfo::GetTargetsTiledGPU

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 453 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetTargetsTiledGPU(const FStaticShaderPlatform Platform)
```

AST · строки 453–457

```
455 Вызывает check(IsValid(Platform))
456 Возвращает Infos[Platform].bTargetsTiledGPU
```

<a id="sym-1514721"></a>

## FGenericDataDrivenShaderPlatformInfo::GetNeedsOfflineCompiler

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 459 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetNeedsOfflineCompiler(const FStaticShaderPlatform Platform)
```

AST · строки 459–463

```
461 Вызывает check(IsValid(Platform))
462 Возвращает Infos[Platform].bNeedsOfflineCompiler
```

<a id="sym-1514722"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsUnrestrictedHalfFloatBuffers

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 465 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsUnrestrictedHalfFloatBuffers(const FStaticShaderPlatform Platform)
```

AST · строки 465–469

```
467 Вызывает check(IsValid(Platform))
468 Возвращает Infos[Platform].bSupportsUnrestrictedHalfFloatBuffers
```

<a id="sym-1514723"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsWaveOperations

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 471 · function

```
const ERHIFeatureSupport FGenericDataDrivenShaderPlatformInfo::GetSupportsWaveOperations(const FStaticShaderPlatform Platform)
```

AST · строки 471–475

```
473 Вызывает check(IsValid(Platform))
474 Возвращает ERHIFeatureSupport(Infos[Platform].bSupportsWaveOperations)
```

<a id="sym-1514724"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsWavePermute

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 477 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsWavePermute(const FStaticShaderPlatform Platform)
```

AST · строки 477–481

```
479 Вызывает check(IsValid(Platform))
480 Возвращает Infos[Platform].bSupportsWavePermute
```

<a id="sym-1514725"></a>

## FGenericDataDrivenShaderPlatformInfo::GetMinimumWaveSize

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 483 · function

```
const uint32 FGenericDataDrivenShaderPlatformInfo::GetMinimumWaveSize(const FStaticShaderPlatform Platform)
```

AST · строки 483–487

```
485 Вызывает check(IsValid(Platform))
486 Возвращает Infos[Platform].MinimumWaveSize
```

<a id="sym-1514726"></a>

## FGenericDataDrivenShaderPlatformInfo::GetMaximumWaveSize

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 489 · function

```
const uint32 FGenericDataDrivenShaderPlatformInfo::GetMaximumWaveSize(const FStaticShaderPlatform Platform)
```

AST · строки 489–493

```
491 Вызывает check(IsValid(Platform))
492 Возвращает Infos[Platform].MaximumWaveSize
```

<a id="sym-1514727"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsTemporalHistoryUpscale

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 495 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsTemporalHistoryUpscale(const FStaticShaderPlatform Platform)
```

AST · строки 495–499

```
497 Вызывает check(IsValid(Platform))
498 Возвращает Infos[Platform].bSupportsTemporalHistoryUpscale
```

<a id="sym-1514728"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsGPUScene

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 501 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsGPUScene(const FStaticShaderPlatform Platform)
```

AST · строки 501–505

```
503 Вызывает check(IsValid(Platform))
504 Возвращает Infos[Platform].bSupportsGPUScene
```

<a id="sym-1514729"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresExplicit128bitRT

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 507 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresExplicit128bitRT(const FStaticShaderPlatform Platform)
```

AST · строки 507–511

```
509 Вызывает check(IsValid(Platform))
510 Возвращает Infos[Platform].bRequiresExplicit128bitRT
```

<a id="sym-1514730"></a>

## FGenericDataDrivenShaderPlatformInfo::GetStripNaniteVertexShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 513 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetStripNaniteVertexShaders(const FStaticShaderPlatform Platform)
```

AST · строки 513–517

```
515 Вызывает check(IsValid(Platform))
516 Возвращает Infos[Platform].bStripNaniteVertexShaders
```

<a id="sym-1514731"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsPrimitiveShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 519 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsPrimitiveShaders(const FStaticShaderPlatform Platform)
```

AST · строки 519–523

```
521 Вызывает check(IsValid(Platform))
522 Возвращает Infos[Platform].bSupportsPrimitiveShaders
```

<a id="sym-1514732"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsUInt64ImageAtomics

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 525 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsUInt64ImageAtomics(const FStaticShaderPlatform Platform)
```

AST · строки 525–529

```
527 Вызывает check(IsValid(Platform))
528 Возвращает Infos[Platform].bSupportsUInt64ImageAtomics
```

<a id="sym-1514733"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresVendorExtensionsForAtomics

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 531 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresVendorExtensionsForAtomics(const FStaticShaderPlatform Platform)
```

AST · строки 531–535

```
533 Вызывает check(IsValid(Platform))
534 Возвращает Infos[Platform].bRequiresVendorExtensionsForAtomics
```

<a id="sym-1514734"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsNanite

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 537 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsNanite(const FStaticShaderPlatform Platform)
```

AST · строки 537–541

```
539 Вызывает check(IsValid(Platform))
540 Возвращает Infos[Platform].bSupportsNanite
```

<a id="sym-1514735"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsLumenGI

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 543 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsLumenGI(const FStaticShaderPlatform Platform)
```

AST · строки 543–547

```
545 Вызывает check(IsValid(Platform))
546 Возвращает Infos[Platform].bSupportsLumenGI
```

<a id="sym-1514736"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsSSDIndirect

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 549 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsSSDIndirect(const FStaticShaderPlatform Platform)
```

AST · строки 549–553

```
551 Вызывает check(IsValid(Platform))
552 Возвращает Infos[Platform].bSupportsSSDIndirect
```

<a id="sym-1514737"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRTIndexFromVS

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 555 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsRTIndexFromVS(const FStaticShaderPlatform Platform)
```

AST · строки 555–559

```
557 Вызывает check(IsValid(Platform))
558 Возвращает Infos[Platform].bSupportsRTIndexFromVS
```

<a id="sym-1514738"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsIntrinsicWaveOnce

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 561 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsIntrinsicWaveOnce(const FStaticShaderPlatform Platform)
```

AST · строки 561–565

```
563 Вызывает check(IsValid(Platform))
564 Возвращает Infos[Platform].bSupportsIntrinsicWaveOnce
```

<a id="sym-1514739"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsConservativeRasterization

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 567 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsConservativeRasterization(const FStaticShaderPlatform Platform)
```

AST · строки 567–571

```
569 Вызывает check(IsValid(Platform))
570 Возвращает Infos[Platform].bSupportsConservativeRasterization
```

<a id="sym-1514740"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsGen5TemporalAA

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 573 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsGen5TemporalAA(const FStaticShaderPlatform Platform)
```

AST · строки 573–577

```
575 Вызывает check(IsValid(Platform))
576 Возвращает Infos[Platform].bSupportsGen5TemporalAA
```

<a id="sym-1514741"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDualSourceBlending

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 579 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDualSourceBlending(const FStaticShaderPlatform Platform)
```

AST · строки 579–583

```
581 Вызывает check(IsValid(Platform))
582 Возвращает Infos[Platform].bSupportsDualSourceBlending
```

<a id="sym-1514742"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresGeneratePrevTransformBuffer

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 585 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresGeneratePrevTransformBuffer(const FStaticShaderPlatform Platform)
```

AST · строки 585–589

```
587 Вызывает check(IsValid(Platform))
588 Возвращает Infos[Platform].bRequiresGeneratePrevTransformBuffer
```

<a id="sym-1514743"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresRenderTargetDuringRaster

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 591 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresRenderTargetDuringRaster(const FStaticShaderPlatform Platform)
```

AST · строки 591–595

```
593 Вызывает check(IsValid(Platform))
594 Возвращает Infos[Platform].bRequiresRenderTargetDuringRaster
```

<a id="sym-1514744"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresDisableForwardLocalLights

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 597 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresDisableForwardLocalLights(const FStaticShaderPlatform Platform)
```

AST · строки 597–601

```
599 Вызывает check(IsValid(Platform))
600 Возвращает Infos[Platform].bRequiresDisableForwardLocalLights
```

<a id="sym-1514745"></a>

## FGenericDataDrivenShaderPlatformInfo::GetCompileSignalProcessingPipeline

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 603 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetCompileSignalProcessingPipeline(const FStaticShaderPlatform Platform)
```

AST · строки 603–607

```
605 Вызывает check(IsValid(Platform))
606 Возвращает Infos[Platform].bCompileSignalProcessingPipeline
```

<a id="sym-1514746"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier0

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 609 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier0(const FStaticShaderPlatform Platform)
```

AST · строки 609–613

```
611 Вызывает check(IsValid(Platform))
612 Возвращает Infos[Platform].bSupportsMeshShadersTier0
```

<a id="sym-1514747"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier1

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 615 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier1(const FStaticShaderPlatform Platform)
```

AST · строки 615–619

```
617 Вызывает check(IsValid(Platform))
618 Возвращает Infos[Platform].bSupportsMeshShadersTier1
```

<a id="sym-1514748"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsMeshShadersWithClipDistance

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 621 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsMeshShadersWithClipDistance(const FStaticShaderPlatform Platform)
```

AST · строки 621–625

```
623 Вызывает check(IsValid(Platform))
624 Возвращает Infos[Platform].bSupportsMeshShadersWithClipDistance
```

<a id="sym-1514749"></a>

## FGenericDataDrivenShaderPlatformInfo::GetMaxMeshShaderThreadGroupSize

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 627 · function

```
const uint32 FGenericDataDrivenShaderPlatformInfo::GetMaxMeshShaderThreadGroupSize(const FStaticShaderPlatform Platform)
```

AST · строки 627–631

```
629 Вызывает check(IsValid(Platform))
630 Возвращает Infos[Platform].MaxMeshShaderThreadGroupSize
```

<a id="sym-1514750"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresUnwrappedMeshShaderArgs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 633 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresUnwrappedMeshShaderArgs(const FStaticShaderPlatform Platform)
```

AST · строки 633–637

```
635 Вызывает check(IsValid(Platform))
636 Возвращает Infos[Platform].bRequiresUnwrappedMeshShaderArgs
```

<a id="sym-1514751"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsPerPixelDBufferMask

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 639 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsPerPixelDBufferMask(const FStaticShaderPlatform Platform)
```

AST · строки 639–643

```
641 Вызывает check(IsValid(Platform))
642 Возвращает Infos[Platform].bSupportsPerPixelDBufferMask
```

<a id="sym-1514752"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsHlslcc

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 646 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsHlslcc(const FStaticShaderPlatform Platform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 646–649

```
648 Возвращает false
```

<a id="sym-1514753"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDxc

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 651 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDxc(const FStaticShaderPlatform Platform)
```

AST · строки 651–655

```
653 Вызывает check(IsValid(Platform))
654 Возвращает Infos[Platform].bSupportsDxc
```

<a id="sym-1514754"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsSPIRV

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 657 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsSPIRV(const FStaticShaderPlatform Platform)
```

AST · строки 657–661

```
659 Вызывает check(IsValid(Platform))
660 Возвращает Infos[Platform].bIsSPIRV
```

<a id="sym-1514755"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 663 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsVariableRateShading(const FStaticShaderPlatform Platform)
```

AST · строки 663–667

```
665 Вызывает check(IsValid(Platform))
666 Возвращает Infos[Platform].bSupportsVariableRateShading
```

<a id="sym-1514756"></a>

## FGenericDataDrivenShaderPlatformInfo::GetNumberOfComputeThreads

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 669 · function

```
const uint32 FGenericDataDrivenShaderPlatformInfo::GetNumberOfComputeThreads(const FStaticShaderPlatform Platform)
```

AST · строки 669–673

```
671 Вызывает check(IsValid(Platform))
672 Возвращает Infos[Platform].NumberOfComputeThreads
```

<a id="sym-1514757"></a>

## FGenericDataDrivenShaderPlatformInfo::GetWaterUsesSimpleForwardShading

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 675 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetWaterUsesSimpleForwardShading(const FStaticShaderPlatform Platform)
```

AST · строки 675–679

```
677 Вызывает check(IsValid(Platform))
678 Возвращает Infos[Platform].bWaterUsesSimpleForwardShading
```

<a id="sym-1514758"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsHairStrandGeometry

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 681 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsHairStrandGeometry(const FStaticShaderPlatform Platform)
```

AST · строки 681–685

```
683 Вызывает check(IsValid(Platform))
684 Возвращает Infos[Platform].bSupportsHairStrandGeometry
```

<a id="sym-1514759"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDOFHybridScattering

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 687 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDOFHybridScattering(const FStaticShaderPlatform Platform)
```

AST · строки 687–691

```
689 Вызывает check(IsValid(Platform))
690 Возвращает Infos[Platform].bSupportsDOFHybridScattering
```

<a id="sym-1514760"></a>

## FGenericDataDrivenShaderPlatformInfo::GetNeedsExtraMobileFrames

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 693 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetNeedsExtraMobileFrames(const FStaticShaderPlatform Platform)
```

AST · строки 693–697

```
695 Вызывает check(IsValid(Platform))
696 Возвращает Infos[Platform].bNeedsExtraMobileFrames
```

<a id="sym-1514761"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsHZBOcclusion

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 699 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsHZBOcclusion(const FStaticShaderPlatform Platform)
```

AST · строки 699–703

```
701 Вызывает check(IsValid(Platform))
702 Возвращает Infos[Platform].bSupportsHZBOcclusion
```

<a id="sym-1514762"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsWaterIndirectDraw

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 705 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsWaterIndirectDraw(const FStaticShaderPlatform Platform)
```

AST · строки 705–709

```
707 Вызывает check(IsValid(Platform))
708 Возвращает Infos[Platform].bSupportsWaterIndirectDraw
```

<a id="sym-1514763"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsAsyncPipelineCompilation

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 711 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsAsyncPipelineCompilation(const FStaticShaderPlatform Platform)
```

AST · строки 711–715

```
713 Вызывает check(IsValid(Platform))
714 Возвращает Infos[Platform].bSupportsAsyncPipelineCompilation
```

<a id="sym-1514764"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 717 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsVertexShaderSRVs(const FStaticShaderPlatform Platform)
```

AST · строки 717–721

```
719 Вызывает check(IsValid(Platform))
720 Возвращает Infos[Platform].bSupportsVertexShaderSRVs
```

<a id="sym-1514765"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsVertexShaderUAVs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 723 · function

```
const ERHIFeatureSupport FGenericDataDrivenShaderPlatformInfo::GetSupportsVertexShaderUAVs(const FStaticShaderPlatform Platform)
```

AST · строки 723–727

```
725 Вызывает check(IsValid(Platform))
726 Возвращает ERHIFeatureSupport(Infos[Platform].bSupportsVertexShaderUAVs)
```

<a id="sym-1514766"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsTypedBufferSRVs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 729 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsTypedBufferSRVs(const FStaticShaderPlatform Platform)
```

AST · строки 729–733

```
731 Вызывает check(IsValid(Platform))
732 Возвращает Infos[Platform].bSupportsTypedBufferSRVs
```

<a id="sym-1514767"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsManualVertexFetch

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 735 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsManualVertexFetch(const FStaticShaderPlatform Platform)
```

AST · строки 735–739

```
737 Вызывает check(IsValid(Platform))
738 Возвращает Infos[Platform].bSupportsManualVertexFetch
```

<a id="sym-1514768"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresReverseCullingOnMobile

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 741 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresReverseCullingOnMobile(const FStaticShaderPlatform Platform)
```

AST · строки 741–745

```
743 Вызывает check(IsValid(Platform))
744 Возвращает Infos[Platform].bRequiresReverseCullingOnMobile
```

<a id="sym-1514769"></a>

## FGenericDataDrivenShaderPlatformInfo::GetOverrideFMaterial_NeedsGBufferEnabled

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 747 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetOverrideFMaterial_NeedsGBufferEnabled(const FStaticShaderPlatform Platform)
```

AST · строки 747–751

```
749 Вызывает check(IsValid(Platform))
750 Возвращает Infos[Platform].bOverrideFMaterial_NeedsGBufferEnabled
```

<a id="sym-1514770"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsFFTBloom

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 753 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsFFTBloom(const FStaticShaderPlatform Platform)
```

AST · строки 753–757

```
755 Вызывает check(IsValid(Platform))
756 Возвращает Infos[Platform].bSupportsFFTBloom
```

<a id="sym-1514771"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsVertexShaderLayer

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 759 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsVertexShaderLayer(const FStaticShaderPlatform Platform)
```

AST · строки 759–763

```
761 Вызывает check(IsValid(Platform))
762 Возвращает Infos[Platform].bSupportsVertexShaderLayer
```

<a id="sym-1514772"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsBindless

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 765 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsBindless(const FStaticShaderPlatform Platform)
```

AST · строки 765–769

```
767 Вызывает check(IsValid(Platform))
768 Возвращает Infos[Platform].bSupportsBindless
```

<a id="sym-1514773"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDescriptorRange

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 771 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDescriptorRange(const FStaticShaderPlatform Platform)
```

AST · строки 771–775

```
773 Вызывает check(IsValid(Platform))
774 Возвращает Infos[Platform].bSupportsDescriptorRange
```

<a id="sym-1514774"></a>

## FGenericDataDrivenShaderPlatformInfo::GetBindlessSupport

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 779 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const ERHIBindlessSupport FGenericDataDrivenShaderPlatformInfo::GetBindlessSupport(const FStaticShaderPlatform Platform)
```

AST · строки 779–782

```
781 Возвращает GetSupportsBindless(Platform) ? ERHIBindlessSupport::AllShaderTypes : ERHIBindlessSupport::Unsupported
```

<a id="sym-1514775"></a>

## FGenericDataDrivenShaderPlatformInfo::GetStaticShaderBindingLayoutSupport

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 785 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS const ERHIStaticShaderBindingLayoutSupport FGenericDataDrivenShaderPlatformInfo::GetStaticShaderBindingLayoutSupport(const FStaticShaderPlatform Platform)
```

AST · строки 785–789

```
787 Вызывает check(IsValid(Platform))
788 Возвращает static_cast<ERHIStaticShaderBindingLayoutSupport>(Infos[Platform].StaticShaderBindingLayoutSupport)
```

<a id="sym-1514776"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsVolumeTextureAtomics

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 791 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsVolumeTextureAtomics(const FStaticShaderPlatform Platform)
```

AST · строки 791–794

```
793 Возвращает Infos[Platform].bSupportsVolumeTextureAtomics
```

<a id="sym-1514777"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsPipelineShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 796 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsPipelineShaders(const FStaticShaderPlatform Platform)
```

AST · строки 796–799

```
798 Возвращает Infos[Platform].bSupportsShaderPipelines
```

<a id="sym-1514778"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsROV

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 801 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsROV(const FStaticShaderPlatform Platform)
```

AST · строки 801–804

```
803 Возвращает Infos[Platform].bSupportsROV
```

<a id="sym-1514779"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsOIT

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 806 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsOIT(const FStaticShaderPlatform Platform)
```

AST · строки 806–809

```
808 Возвращает Infos[Platform].bSupportsOIT
```

<a id="sym-1514780"></a>

## FGenericDataDrivenShaderPlatformInfo::GetIsPreviewPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 811 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(const FStaticShaderPlatform Platform)
```

AST · строки 811–814

```
813 Возвращает Infos[Platform].bIsPreviewPlatform
```

<a id="sym-1514781"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsRealTypes

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 816 · function

```
const ERHIFeatureSupport FGenericDataDrivenShaderPlatformInfo::GetSupportsRealTypes(const FStaticShaderPlatform Platform)
```

Возвращает результат ERHIFeatureSupport с аргументами Infos[Platform].bSupportsRealTypes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–819

```
818 Возвращает ERHIFeatureSupport(Infos[Platform].bSupportsRealTypes)
```

<a id="sym-1514782"></a>

## FGenericDataDrivenShaderPlatformInfo::GetEnablesHLSL2021ByDefault

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 821 · function

```
const uint32 FGenericDataDrivenShaderPlatformInfo::GetEnablesHLSL2021ByDefault(const FStaticShaderPlatform Platform)
```

AST · строки 821–824

```
823 Возвращает Infos[Platform].EnablesHLSL2021ByDefault
```

<a id="sym-1514783"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsClipDistance

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 826 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsClipDistance(const FStaticShaderPlatform Platform)
```

AST · строки 826–830

```
828 Вызывает check(IsValid(Platform))
829 Возвращает Infos[Platform].bSupportsClipDistance
```

<a id="sym-1514784"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsNNEShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 832 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsNNEShaders(const FStaticShaderPlatform Platform)
```

AST · строки 832–836

```
834 Вызывает check(IsValid(Platform))
835 Возвращает Infos[Platform].bSupportsNNEShaders
```

<a id="sym-1514785"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsUniformBufferObjects

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 838 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsUniformBufferObjects(const FStaticShaderPlatform Platform)
```

AST · строки 838–842

```
840 Вызывает check(IsValid(Platform))
841 Возвращает Infos[Platform].bSupportsUniformBufferObjects
```

<a id="sym-1514786"></a>

## FGenericDataDrivenShaderPlatformInfo::GetRequiresBindfulUtilityShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 844 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetRequiresBindfulUtilityShaders(const FStaticShaderPlatform Platform)
```

AST · строки 844–848

```
846 Вызывает check(IsValid(Platform))
847 Возвращает Infos[Platform].bRequiresBindfulUtilityShaders
```

<a id="sym-1514787"></a>

## FGenericDataDrivenShaderPlatformInfo::GetMaxSamplers

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 850 · function

```
const uint32 FGenericDataDrivenShaderPlatformInfo::GetMaxSamplers(const FStaticShaderPlatform Platform)
```

AST · строки 850–854

```
852 Вызывает check(IsValid(Platform))
853 Возвращает Infos[Platform].MaxSamplers
```

<a id="sym-1514788"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsBarycentricsIntrinsics

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 856 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsBarycentricsIntrinsics(const FStaticShaderPlatform Platform)
```

AST · строки 856–860

```
858 Вызывает check(IsValid(Platform))
859 Возвращает Infos[Platform].SupportsBarycentricsIntrinsics
```

<a id="sym-1514789"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsBarycentricsSemantic

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 862 · function

```
const ERHIFeatureSupport FGenericDataDrivenShaderPlatformInfo::GetSupportsBarycentricsSemantic(const FStaticShaderPlatform Platform)
```

AST · строки 862–866

```
864 Вызывает check(IsValid(Platform))
865 Возвращает ERHIFeatureSupport(Infos[Platform].SupportsBarycentricsSemantic)
```

<a id="sym-1514790"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsWave64

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 868 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsWave64(const FStaticShaderPlatform Platform)
```

AST · строки 868–872

```
870 Вызывает check(IsValid(Platform))
871 Возвращает Infos[Platform].bSupportsWave64
```

<a id="sym-1514791"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsIndependentSamplers

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 874 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsIndependentSamplers(const FStaticShaderPlatform Platform)
```

AST · строки 874–878

```
876 Вызывает check(IsValid(Platform))
877 Возвращает Infos[Platform].bSupportsIndependentSamplers
```

<a id="sym-1514792"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsWorkGraphs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 880 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsWorkGraphs(const FStaticShaderPlatform Platform)
```

AST · строки 880–884

```
882 Вызывает check(IsValid(Platform))
883 Возвращает Infos[Platform].bSupportsWorkGraphs
```

<a id="sym-1514793"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsWorkGraphsTier1_1

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 886 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsWorkGraphsTier1_1(const FStaticShaderPlatform Platform)
```

AST · строки 886–890

```
888 Вызывает check(IsValid(Platform))
889 Возвращает Infos[Platform].bSupportsWorkGraphsTier1_1
```

<a id="sym-1514794"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsDLSSShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 892 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsDLSSShaders(const FStaticShaderPlatform Platform)
```

AST · строки 892–896

```
894 Вызывает check(IsValid(Platform))
895 Возвращает Infos[Platform].bSupportsDLSSShaders
```

<a id="sym-1514795"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsAdaptiveGBuffer

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 898 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsAdaptiveGBuffer(const FStaticShaderPlatform Platform)
```

AST · строки 898–902

```
900 Вызывает check(IsValid(Platform))
901 Возвращает Infos[Platform].bSupportsAdaptiveGBuffer
```

<a id="sym-1514796"></a>

## FGenericDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 904 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::GetSupportsSpecializationConstants(const FStaticShaderPlatform Platform)
```

AST · строки 904–908

```
906 Вызывает check(IsValid(Platform))
907 Возвращает Infos[Platform].bSupportsSpecializationConstants
```

<a id="sym-1514797"></a>

## FGenericDataDrivenShaderPlatformInfo::IsValid

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 910 · function

```
const bool FGenericDataDrivenShaderPlatformInfo::IsValid(const FStaticShaderPlatform Platform)
```

AST · строки 910–913

```
912 Возвращает Infos[Platform].bContainsValidPlatformInfo
```

<a id="sym-1514798"></a>

## FGenericDataDrivenShaderPlatformInfo::UpdatePreviewPlatforms

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 916 · prototype

```
void FGenericDataDrivenShaderPlatformInfo::UpdatePreviewPlatforms()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513284)

<a id="sym-1514799"></a>

## FGenericDataDrivenShaderPlatformInfo::GetFriendlyName

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 917 · prototype

```
FText FGenericDataDrivenShaderPlatformInfo::GetFriendlyName(EShaderPlatform Platform,FName DeviceProfileName=NAME_None)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513285)

<a id="sym-1514800"></a>

## FGenericDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 918 · prototype

```
const EShaderPlatform FGenericDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513286)

<a id="sym-1514801"></a>

## FGenericDataDrivenShaderPlatformInfo::GetPreviewRuntimePlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 919 · prototype

```
const EShaderPlatform FGenericDataDrivenShaderPlatformInfo::GetPreviewRuntimePlatform(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513287)

<a id="sym-1514802"></a>

## FGenericDataDrivenShaderPlatformInfo::CanUseForMaterialValidation

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 920 · prototype

```
const bool FGenericDataDrivenShaderPlatformInfo::CanUseForMaterialValidation(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513288)

<a id="sym-1514803"></a>

## FGenericDataDrivenShaderPlatformInfo::GetPreferredShaderCodeFormat

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 921 · prototype

```
FName FGenericDataDrivenShaderPlatformInfo::GetPreferredShaderCodeFormat(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513289)

<a id="sym-1514804"></a>

## FGenericDataDrivenShaderPlatformInfo::OverrideShaderFormatForShaderPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 926 · function

```
const void FGenericDataDrivenShaderPlatformInfo::OverrideShaderFormatForShaderPlatform(const FStaticShaderPlatform Platform,FName ShaderFormat)
```

AST · строки 926–930

```
928 Вызывает check(IsValid(Platform))
929 Записывает в Infos[Platform].ShaderFormat значение ShaderFormat
```

<a id="sym-1514805"></a>

## FGenericDataDrivenShaderPlatformInfo::ParseDataDrivenShaderInfo

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 933 · prototype

```
void FGenericDataDrivenShaderPlatformInfo::ParseDataDrivenShaderInfo(const FConfigSection & Section,uint32 Index)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513282)

<a id="sym-1514806"></a>

## IsPCPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 954 · function

```
bool IsPCPlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsPC с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–957

```
956 Возвращает FDataDrivenShaderPlatformInfo::GetIsPC(Platform)
```

<a id="sym-1514807"></a>

## IsMobilePlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 960 · function

```
bool IsMobilePlatform(const FStaticShaderPlatform Platform)
```

AST · строки 960–963

```
962 Возвращает FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(Platform) == ERHIFeatureLevel::ES3_1
```

<a id="sym-1514808"></a>

## IsOpenGLPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 965 · function

```
bool IsOpenGLPlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsLanguageOpenGL с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 965–968

```
967 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageOpenGL(Platform)
```

<a id="sym-1514809"></a>

## IsMetalPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 970 · function

```
bool IsMetalPlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsLanguageMetal с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 970–973

```
972 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageMetal(Platform)
```

<a id="sym-1514810"></a>

## IsMetalMobilePlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 975 · function

```
bool IsMetalMobilePlatform(const FStaticShaderPlatform Platform)
```

AST · строки 975–979

```
977 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageMetal(Platform) && FDataDrivenShaderPlatformInfo::GetIsMobile(Platform)
```

<a id="sym-1514811"></a>

## IsMetalMobileSM5Platform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 981 · function

```
bool IsMetalMobileSM5Platform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsMetalMobileSM5 с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 981–984

```
983 Возвращает FDataDrivenShaderPlatformInfo::GetIsMetalMobileSM5(Platform)
```

<a id="sym-1514812"></a>

## IsMetalMobileSM6Platform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 986 · function

```
bool IsMetalMobileSM6Platform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsMetalMobileSM6 с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 986–989

```
988 Возвращает FDataDrivenShaderPlatformInfo::GetIsMetalMobileSM6(Platform)
```

<a id="sym-1514813"></a>

## IsMetalSM5Platform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 991 · function

```
bool IsMetalSM5Platform(const FStaticShaderPlatform Platform)
```

AST · строки 991–995

```
993 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageMetal(Platform) && FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(Platform) == ERHIFeatureLevel::SM5
```

<a id="sym-1514814"></a>

## IsMetalSM6Platform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 997 · function

```
bool IsMetalSM6Platform(const FStaticShaderPlatform Platform)
```

AST · строки 997–1001

```
999 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageMetal(Platform) && FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(Platform) == ERHIFeatureLevel::SM6
```

<a id="sym-1514815"></a>

## IsConsolePlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1003 · function

```
bool IsConsolePlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsConsole с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1003–1006

```
1005 Возвращает FDataDrivenShaderPlatformInfo::GetIsConsole(Platform)
```

<a id="sym-1514816"></a>

## IsAndroidPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1009 · function

```
bool IsAndroidPlatform(const FStaticShaderPlatform Platform)
```

AST · строки 1009–1012

```
1011 Возвращает (Platform == SP_VULKAN_ES3_1_ANDROID) || (Platform == SP_VULKAN_SM5_ANDROID) || (Platform == SP_OPENGL_ES3_1_ANDROID)
```

<a id="sym-1514817"></a>

## IsVulkanPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1014 · function

```
bool IsVulkanPlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsLanguageVulkan с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1014–1017

```
1016 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageVulkan(Platform)
```

<a id="sym-1514818"></a>

## IsVulkanMobileSM5Platform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1020 · function

```
bool IsVulkanMobileSM5Platform(const FStaticShaderPlatform Platform)
```

Результат определяет оператор == для левого операнда Platform и правого операнда SP_VULKAN_SM5_ANDROID.

AST · строки 1020–1026

```
1022 Возвращает Platform == SP_VULKAN_SM5_ANDROID
```

<a id="sym-1514819"></a>

## IsAndroidOpenGLESPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1028 · function

```
bool IsAndroidOpenGLESPlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsAndroidOpenGLES с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1028–1031

```
1030 Возвращает FDataDrivenShaderPlatformInfo::GetIsAndroidOpenGLES(Platform)
```

<a id="sym-1514820"></a>

## IsVulkanMobilePlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1033 · function

```
bool IsVulkanMobilePlatform(const FStaticShaderPlatform Platform)
```

AST · строки 1033–1039

```
1035 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageVulkan(Platform) //&& FDataDrivenShaderPlatformInfo::GetIsMobile(Platform) // This was limited to the ES3_1 platforms when hard coded && FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(Platform) == ERHIFeatureLevel::ES3_1
```

<a id="sym-1514821"></a>

## IsD3DPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1041 · function

```
bool IsD3DPlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsLanguageD3D с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1044

```
1043 Возвращает FDataDrivenShaderPlatformInfo::GetIsLanguageD3D(Platform)
```

<a id="sym-1514822"></a>

## IsHlslccShaderPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1047 · function

```
bool IsHlslccShaderPlatform(const FStaticShaderPlatform Platform)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1047–1050

```
1049 Возвращает false
```

<a id="sym-1514823"></a>

## GetMaxSupportedFeatureLevel

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1052 · function

```
FStaticFeatureLevel GetMaxSupportedFeatureLevel(const FStaticShaderPlatform InShaderPlatform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel с аргументами InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1052–1055

```
1054 Возвращает FDataDrivenShaderPlatformInfo::GetMaxFeatureLevel(InShaderPlatform)
```

<a id="sym-1514824"></a>

## IsSimulatedPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1058 · function

```
bool IsSimulatedPlatform(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1061

```
1060 Возвращает FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(Platform)
```

<a id="sym-1514825"></a>

## GetSimulatedPlatform

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1064 · function

```
EShaderPlatform GetSimulatedPlatform(FStaticShaderPlatform Platform)
```

AST · строки 1064–1072

```
1066 Если (IsSimulatedPlatform(Platform))
1068   Возвращает FDataDrivenShaderPlatformInfo::GetPreviewShaderPlatformParent(Platform)
1071 Возвращает Platform
```

<a id="sym-1514826"></a>

## IsFeatureLevelSupported

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1076 · function

```
bool IsFeatureLevelSupported(const FStaticShaderPlatform InShaderPlatform,ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 1076–1079

```
1078 Возвращает InFeatureLevel <= GetMaxSupportedFeatureLevel(InShaderPlatform)
```

<a id="sym-1514827"></a>

## RHISupportsSeparateMSAAAndResolveTextures

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1081 · function

```
bool RHISupportsSeparateMSAAAndResolveTextures(const FStaticShaderPlatform Platform)
```

AST · строки 1081–1085

```
1084 Возвращает !IsMetalMobilePlatform(Platform)
```

<a id="sym-1514828"></a>

## RHISupportsGeometryShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1087 · function

```
bool RHISupportsGeometryShaders(const FStaticShaderPlatform Platform)
```

AST · строки 1087–1094

```
1089 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5) && !IsMetalPlatform(Platform) && !IsVulkanMobilePlatform(Platform) && !IsVulkanMobileSM5Platform(Platform) && !(FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(Platform) && FDataDrivenShaderPlatformInfo::GetIsSPIRV(Platform))
```

<a id="sym-1514829"></a>

## RHIHasTiledGPU

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1096 · function

```
bool RHIHasTiledGPU(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetTargetsTiledGPU с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1099

```
1098 Возвращает FDataDrivenShaderPlatformInfo::GetTargetsTiledGPU(Platform)
```

<a id="sym-1514830"></a>

## RHISupportsMobileMultiView

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1101 · function

```
bool RHISupportsMobileMultiView(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsMobileMultiView с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1104

```
1103 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsMobileMultiView(Platform)
```

<a id="sym-1514831"></a>

## RHISupportsNativeShaderLibraries

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1106 · function

```
bool RHISupportsNativeShaderLibraries(const FStaticShaderPlatform Platform)
```

Возвращает результат IsMetalPlatform с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1106–1109

```
1108 Возвращает IsMetalPlatform(Platform)
```

<a id="sym-1514832"></a>

## RHISupportsShaderPipelines

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1111 · function

```
bool RHISupportsShaderPipelines(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsPipelineShaders с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1111–1114

```
1113 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsPipelineShaders(Platform)
```

<a id="sym-1514833"></a>

## RHISupportsDualSourceBlending

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1116 · function

```
bool RHISupportsDualSourceBlending(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsDualSourceBlending с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1116–1120

```
1119 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsDualSourceBlending(Platform)
```

<a id="sym-1514834"></a>

## RHISupportsIndexBufferUAVs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1123 · function

```
bool RHISupportsIndexBufferUAVs(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsIndexBufferUAVs с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1123–1126

```
1125 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsIndexBufferUAVs(Platform)
```

<a id="sym-1514835"></a>

## RHISupportsInstancedStereo

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1130 · function

```
bool RHISupportsInstancedStereo(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsInstancedStereo с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1130–1133

```
1132 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsInstancedStereo(Platform)
```

<a id="sym-1514836"></a>

## RHISupportsMultiViewport

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1139 · function

```
bool RHISupportsMultiViewport(const FStaticShaderPlatform Platform)
```

AST · строки 1139–1142

```
1141 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsMultiViewport(Platform) != ERHIFeatureSupport::Unsupported
```

<a id="sym-1514837"></a>

## RHISupportsMSAA

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1144 · function

```
bool RHISupportsMSAA(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsMSAA с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1144–1148

```
1147 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsMSAA(Platform)
```

<a id="sym-1514838"></a>

## RHISupportsBufferLoadTypeConversion

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1150 · function

```
bool RHISupportsBufferLoadTypeConversion(const FStaticShaderPlatform Platform)
```

AST · строки 1150–1153

```
1152 Возвращает !IsMetalPlatform(Platform) && !IsOpenGLPlatform(Platform)
```

<a id="sym-1514839"></a>

## RHISupportsVolumeTextures

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1156 · function

```
bool RHISupportsVolumeTextures(const FStaticFeatureLevel FeatureLevel)
```

Результат определяет оператор >= для левого операнда FeatureLevel и правого операнда ERHIFeatureLevel::SM5.

AST · строки 1156–1159

```
1158 Возвращает FeatureLevel >= ERHIFeatureLevel::SM5
```

<a id="sym-1514840"></a>

## RHISupportsVertexShaderLayer

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1161 · function

```
bool RHISupportsVertexShaderLayer(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderLayer с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1161–1164

```
1163 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVertexShaderLayer(Platform)
```

<a id="sym-1514841"></a>

## RHIVolumeTextureRenderingSupportGuaranteed

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1169 · function

```
bool RHIVolumeTextureRenderingSupportGuaranteed(const FStaticShaderPlatform Platform)
```

AST · строки 1169–1174

```
1171 Возвращает IsFeatureLevelSupported(Platform, ERHIFeatureLevel::SM5) && (!IsMetalPlatform(Platform) || RHISupportsVertexShaderLayer(Platform)) // For Metal only shader platforms & versions that support vertex-shader-layer can render to volume textures - this is a compile/cook time check. && !IsOpenGLPlatform(Platform)
```

<a id="sym-1514842"></a>

## RHISupports4ComponentUAVReadWrite

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1176 · function

```
bool RHISupports4ComponentUAVReadWrite(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupports4ComponentUAVReadWrite с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1176–1181

```
1180 Возвращает FDataDrivenShaderPlatformInfo::GetSupports4ComponentUAVReadWrite(Platform)
```

<a id="sym-1514843"></a>

## RHISupportsManualVertexFetch

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1185 · function

```
bool RHISupportsManualVertexFetch(const FStaticShaderPlatform InShaderPlatform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsManualVertexFetch с аргументами InShaderPlatform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1185–1188

```
1187 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsManualVertexFetch(InShaderPlatform)
```

<a id="sym-1514844"></a>

## RHISupportsSwapchainUAVs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1190 · function

```
bool RHISupportsSwapchainUAVs(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsSwapchainUAVs с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1190–1193

```
1192 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsSwapchainUAVs(Platform)
```

<a id="sym-1514845"></a>

## RHISupportsAbsoluteVertexID

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1198 · function

```
bool RHISupportsAbsoluteVertexID(const FStaticShaderPlatform InShaderPlatform)
```

AST · строки 1198–1201

```
1200 Возвращает IsVulkanPlatform(InShaderPlatform) || IsVulkanMobilePlatform(InShaderPlatform)
```

<a id="sym-1514846"></a>

## RHISupportsRayTracing

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1208 · function

```
bool RHISupportsRayTracing(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsRayTracing с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1211

```
1210 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsRayTracing(Platform)
```

<a id="sym-1514847"></a>

## RHISupportsRayTracingShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1216 · function

```
bool RHISupportsRayTracingShaders(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsRayTracingShaders с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1219

```
1218 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsRayTracingShaders(Platform)
```

<a id="sym-1514848"></a>

## RHISupportsInlineRayTracing

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1224 · function

```
bool RHISupportsInlineRayTracing(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsInlineRayTracing с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1224–1227

```
1226 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsInlineRayTracing(Platform)
```

<a id="sym-1514849"></a>

## RHISupportsRayTracingCallableShaders

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1232 · function

```
bool RHISupportsRayTracingCallableShaders(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsRayTracingCallableShaders с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1232–1235

```
1234 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsRayTracingCallableShaders(Platform)
```

<a id="sym-1514850"></a>

## RHISupportsMeshShadersTier0

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1240 · function

```
bool RHISupportsMeshShadersTier0(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier0 с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1240–1243

```
1242 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier0(Platform)
```

<a id="sym-1514851"></a>

## RHISupportsMeshShadersTier1

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1248 · function

```
bool RHISupportsMeshShadersTier1(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier1 с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1251

```
1250 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsMeshShadersTier1(Platform)
```

<a id="sym-1514852"></a>

## RHIMaxMeshShaderThreadGroupSize

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1253 · function

```
uint32 RHIMaxMeshShaderThreadGroupSize(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetMaxMeshShaderThreadGroupSize с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1253–1256

```
1255 Возвращает FDataDrivenShaderPlatformInfo::GetMaxMeshShaderThreadGroupSize(Platform)
```

<a id="sym-1514853"></a>

## RHISupportsWaveOperations

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1261 · function

```
bool RHISupportsWaveOperations(const FStaticShaderPlatform Platform)
```

AST · строки 1261–1264

```
1263 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsWaveOperations(Platform) != ERHIFeatureSupport::Unsupported
```

<a id="sym-1514854"></a>

## RHISupportsShaderRootConstants

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1267 · function

```
bool RHISupportsShaderRootConstants(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsShaderRootConstants с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1267–1270

```
1269 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsShaderRootConstants(Platform)
```

<a id="sym-1514855"></a>

## RHISupportsShaderBundleDispatch

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1273 · function

```
bool RHISupportsShaderBundleDispatch(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsShaderBundleDispatch с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1276

```
1275 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsShaderBundleDispatch(Platform)
```

<a id="sym-1514856"></a>

## RHISupportsRenderTargetWriteMask

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1279 · function

```
bool RHISupportsRenderTargetWriteMask(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsRenderTargetWriteMask с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1279–1282

```
1281 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsRenderTargetWriteMask(Platform)
```

<a id="sym-1514857"></a>

## RHISupportsConservativeRasterization

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1285 · function

```
bool RHISupportsConservativeRasterization(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsConservativeRasterization с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1285–1288

```
1287 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsConservativeRasterization(Platform)
```

<a id="sym-1514858"></a>

## RHIGetBindlessSupport

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1292 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ERHIBindlessSupport RHIGetBindlessSupport(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetBindlessSupport с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1292–1295

```
1294 Возвращает FDataDrivenShaderPlatformInfo::GetBindlessSupport(Platform)
```

<a id="sym-1514859"></a>

## RHIGetStaticShaderBindingLayoutSupport

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1299 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ERHIStaticShaderBindingLayoutSupport RHIGetStaticShaderBindingLayoutSupport(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetStaticShaderBindingLayoutSupport с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1302

```
1301 Возвращает FDataDrivenShaderPlatformInfo::GetStaticShaderBindingLayoutSupport(Platform)
```

<a id="sym-1514860"></a>

## RHISupportsVolumeTextureAtomics

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1304 · function

```
bool RHISupportsVolumeTextureAtomics(EShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsVolumeTextureAtomics с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1307

```
1306 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsVolumeTextureAtomics(Platform)
```

<a id="sym-1514861"></a>

## RHISupportsWaveSize64

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1310 · function

```
bool RHISupportsWaveSize64(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsWave64 с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1310–1313

```
1312 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsWave64(Platform)
```

<a id="sym-1514862"></a>

## RHISupportsWorkGraphs

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1316 · function

```
bool RHISupportsWorkGraphs(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsWorkGraphs с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1316–1319

```
1318 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsWorkGraphs(Platform)
```

<a id="sym-1514863"></a>

## RHISupportsWorkGraphsTier1_1

Source/Runtime/RHI/Public/DataDrivenShaderPlatformInfo.h, строка 1321 · function

```
bool RHISupportsWorkGraphsTier1_1(const FStaticShaderPlatform Platform)
```

Возвращает результат FDataDrivenShaderPlatformInfo::GetSupportsWorkGraphsTier1_1 с аргументами Platform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1321–1324

```
1323 Возвращает FDataDrivenShaderPlatformInfo::GetSupportsWorkGraphsTier1_1(Platform)
```

<a id="sym-1514864"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 53 · prototype

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,EPixelFormat InFormat,uint32 InStartOffsetBytes,uint32 InNumElements)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513319)

<a id="sym-1514865"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 54 · prototype

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,EPixelFormat InFormat)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513320)

<a id="sym-1514866"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 55 · prototype

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,uint32 InStartOffsetBytes,uint32 InNumElements)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513321)

<a id="sym-1514867"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 56 · prototype

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer,FRHIRayTracingScene * InRayTracingScene,uint32 InStartOffsetBytes)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513322)

<a id="sym-1514868"></a>

## FShaderResourceViewInitializer::FShaderResourceViewInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 57 · prototype

```
FShaderResourceViewInitializer::FShaderResourceViewInitializer(FRHIBuffer * InBuffer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513323)

<a id="sym-1514869"></a>

## FRawBufferShaderResourceViewInitializer::FRawBufferShaderResourceViewInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 69 · function

```
FRawBufferShaderResourceViewInitializer::FRawBufferShaderResourceViewInitializer(FRHIBuffer * InBuffer)
```

AST · строки 69–73

```
70 Инициализирует — : FShaderResourceViewInitializer(InBuffer)
72 Вызывает SetType(FRHIViewDesc::EBufferType::Raw)
```

<a id="sym-1514870"></a>

## FDefaultRHIRenderQueryPool::FDefaultRHIRenderQueryPool

Source/Runtime/RHI/Public/DynamicRHI.h, строка 81 · function

```
FDefaultRHIRenderQueryPool::FDefaultRHIRenderQueryPool(ERenderQueryType InQueryType)
```

AST · строки 81–83

```
82 Инициализирует — : QueryType(InQueryType)
83 Пустое тело функции.
```

<a id="sym-1514871"></a>

## FDefaultRHIRenderQueryPool::~FDefaultRHIRenderQueryPool

Source/Runtime/RHI/Public/DynamicRHI.h, строка 85 · prototype

```
FDefaultRHIRenderQueryPool::~FDefaultRHIRenderQueryPool()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513312)

<a id="sym-1514872"></a>

## FDefaultRHIRenderQueryPool::AllocateQuery

Source/Runtime/RHI/Public/DynamicRHI.h, строка 88 · prototype

```
FRHIPooledRenderQuery FDefaultRHIRenderQueryPool::AllocateQuery()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513313)

<a id="sym-1514873"></a>

## FDefaultRHIRenderQueryPool::ReleaseQuery

Source/Runtime/RHI/Public/DynamicRHI.h, строка 89 · prototype

```
void FDefaultRHIRenderQueryPool::ReleaseQuery(TRefCountPtr<FRHIRenderQuery> && Query)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513314)

<a id="sym-1514874"></a>

## FRHILockedTextureDesc::operator ==

Source/Runtime/RHI/Public/DynamicRHI.h, строка 113 · function

```
bool FRHILockedTextureDesc::operator ==(const FRHILockedTextureDesc & Other) const
```

AST · строки 113–119

```
115 Возвращает Texture == Other.Texture && FaceIndex == Other.FaceIndex && ArrayIndex == Other.ArrayIndex && MipIndex == Other.MipIndex
```

<a id="sym-1514875"></a>

## FRHILockedTextureDesc::operator !=

Source/Runtime/RHI/Public/DynamicRHI.h, строка 120 · function

```
bool FRHILockedTextureDesc::operator !=(const FRHILockedTextureDesc & Other) const
```

AST · строки 120–123

```
122 Возвращает !(*this == Other)
```

<a id="sym-1514876"></a>

## FRHILockTextureArgs::Lock2D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 128 · function

```
FRHILockTextureArgs FRHILockTextureArgs::Lock2D(FRHITexture * InTexture,uint32 InMipIndex,EResourceLockMode InLockMode,bool bInLockWithinMiptail,bool bFlushRHIThread=true)
```

AST · строки 128–139

```
130 Объявляет — FRHILockTextureArgs Result;
132 Записывает в Result.Texture значение InTexture
133 Записывает в Result.LockMode значение InLockMode
134 Записывает в Result.MipIndex значение InMipIndex
135 Записывает в Result.bLockWithinMiptail значение bInLockWithinMiptail
136 Записывает в Result.bNeedsDefaultRHIFlush значение bFlushRHIThread
138 Возвращает Result
```

<a id="sym-1514877"></a>

## FRHILockTextureArgs::Lock2DArray

Source/Runtime/RHI/Public/DynamicRHI.h, строка 140 · function

```
FRHILockTextureArgs FRHILockTextureArgs::Lock2DArray(FRHITexture * InTexture,uint32 InArrayIndex,uint32 InMipIndex,EResourceLockMode InLockMode,bool bInLockWithinMiptail)
```

AST · строки 140–151

```
142 Объявляет — FRHILockTextureArgs Result;
144 Записывает в Result.Texture значение InTexture
145 Записывает в Result.LockMode значение InLockMode
146 Записывает в Result.ArrayIndex значение InArrayIndex
147 Записывает в Result.MipIndex значение InMipIndex
148 Записывает в Result.bLockWithinMiptail значение bInLockWithinMiptail
150 Возвращает Result
```

<a id="sym-1514878"></a>

## FRHILockTextureArgs::LockCubeFace

Source/Runtime/RHI/Public/DynamicRHI.h, строка 152 · function

```
FRHILockTextureArgs FRHILockTextureArgs::LockCubeFace(FRHITexture * InTexture,uint32 InFaceIndex,uint32 InArrayIndex,uint32 InMipIndex,EResourceLockMode InLockMode,bool bInLockWithinMiptail)
```

AST · строки 152–164

```
154 Объявляет — FRHILockTextureArgs Result;
156 Записывает в Result.Texture значение InTexture
157 Записывает в Result.LockMode значение InLockMode
158 Записывает в Result.FaceIndex значение InFaceIndex
159 Записывает в Result.ArrayIndex значение InArrayIndex
160 Записывает в Result.MipIndex значение InMipIndex
161 Записывает в Result.bLockWithinMiptail значение bInLockWithinMiptail
163 Возвращает Result
```

<a id="sym-1514879"></a>

## FRHILockTextureArgs::FRHILockTextureArgs

Source/Runtime/RHI/Public/DynamicRHI.h, строка 172 · prototype

```
FRHILockTextureArgs::FRHILockTextureArgs()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1514880"></a>

## FDynamicRHI::~FDynamicRHI

Source/Runtime/RHI/Public/DynamicRHI.h, строка 204 · prototype

```
FDynamicRHI::~FDynamicRHI()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513297)

Комментарий исходника

```
Declare a virtual destructor, so the dynamic RHI can be deleted without knowing its type.
```

<a id="sym-1514881"></a>

## FDynamicRHI::Init

Source/Runtime/RHI/Public/DynamicRHI.h, строка 207 · prototype

```
void FDynamicRHI::Init()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514882"></a>

## FDynamicRHI::PostInit

Source/Runtime/RHI/Public/DynamicRHI.h, строка 210 · function

```
void FDynamicRHI::PostInit()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-1514883"></a>

## FDynamicRHI::Shutdown

Source/Runtime/RHI/Public/DynamicRHI.h, строка 213 · prototype

```
void FDynamicRHI::Shutdown()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514884"></a>

## FDynamicRHI::GetName

Source/Runtime/RHI/Public/DynamicRHI.h, строка 215 · prototype

```
const TCHAR * FDynamicRHI::GetName()
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514885"></a>

## FDynamicRHI::GetInterfaceType

Source/Runtime/RHI/Public/DynamicRHI.h, строка 217 · function

```
ERHIInterfaceType FDynamicRHI::GetInterfaceType() const
```

AST · строки 217–217

```
217 Возвращает ERHIInterfaceType::Hidden
```

<a id="sym-1514886"></a>

## FDynamicRHI::GetNonValidationRHI

Source/Runtime/RHI/Public/DynamicRHI.h, строка 218 · function

```
FDynamicRHI * FDynamicRHI::GetNonValidationRHI()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 218–218

```
218 Возвращает this
```

<a id="sym-1514887"></a>

## FDynamicRHI::InitPixelFormatInfo

Source/Runtime/RHI/Public/DynamicRHI.h, строка 221 · function

```
void FDynamicRHI::InitPixelFormatInfo(const TArray<uint32> & PixelFormatBlockBytesIn)
```

Выполняет присваивание PixelFormatBlockBytes из PixelFormatBlockBytesIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–224

```
223 Записывает в PixelFormatBlockBytes значение PixelFormatBlockBytesIn
```

<a id="sym-1514888"></a>

## FDynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/RHI/Public/DynamicRHI.h, строка 228 · prototype

```
void FDynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513298)

<a id="sym-1514889"></a>

## FDynamicRHI::RHIEndFrame

Source/Runtime/RHI/Public/DynamicRHI.h, строка 229 · prototype

```
void FDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514890"></a>

## FDynamicRHI::RHICreateSamplerState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 232 · prototype

```
FSamplerStateRHIRef FDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514891"></a>

## FDynamicRHI::RHICreateRasterizerState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 235 · prototype

```
FRasterizerStateRHIRef FDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514892"></a>

## FDynamicRHI::RHICreateDepthStencilState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 238 · prototype

```
FDepthStencilStateRHIRef FDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514893"></a>

## FDynamicRHI::RHICreateBlendState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 241 · prototype

```
FBlendStateRHIRef FDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514894"></a>

## FDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/RHI/Public/DynamicRHI.h, строка 244 · prototype

```
FVertexDeclarationRHIRef FDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514895"></a>

## FDynamicRHI::RHICreatePixelShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 247 · prototype

```
FPixelShaderRHIRef FDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514896"></a>

## FDynamicRHI::RHICreateVertexShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 250 · prototype

```
FVertexShaderRHIRef FDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514897"></a>

## FDynamicRHI::RHICreateGeometryShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 253 · prototype

```
FGeometryShaderRHIRef FDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514898"></a>

## FDynamicRHI::RHICreateMeshShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 256 · function

```
FMeshShaderRHIRef FDynamicRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Возвращает результат FMeshShaderRHIRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает FMeshShaderRHIRef()
```

<a id="sym-1514899"></a>

## FDynamicRHI::RHICreateAmplificationShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 262 · function

```
FAmplificationShaderRHIRef FDynamicRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Возвращает результат FAmplificationShaderRHIRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает FAmplificationShaderRHIRef()
```

<a id="sym-1514900"></a>

## FDynamicRHI::FlushPendingLogs

Source/Runtime/RHI/Public/DynamicRHI.h, строка 268 · function

```
void FDynamicRHI::FlushPendingLogs()
```

AST · строки 268–268

```
268 Пустое тело функции.
```

<a id="sym-1514901"></a>

## FDynamicRHI::RHICreateComputeShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 271 · prototype

```
FComputeShaderRHIRef FDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514902"></a>

## FDynamicRHI::RHICreateWorkGraphShader

Source/Runtime/RHI/Public/DynamicRHI.h, строка 274 · function

```
FWorkGraphShaderRHIRef FDynamicRHI::RHICreateWorkGraphShader(const FRHICreateShaderDesc & CreateShaderDesc,EShaderFrequency ShaderFrequency)
```

Возвращает результат FWorkGraphShaderRHIRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает FWorkGraphShaderRHIRef()
```

<a id="sym-1514903"></a>

## FDynamicRHI::RHICreateShaderLibrary

Source/Runtime/RHI/Public/DynamicRHI.h, строка 287 · function

```
FRHIShaderLibraryRef FDynamicRHI::RHICreateShaderLibrary(EShaderPlatform Platform,FString const & FilePath,FString const & Name)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 287–290

```
289 Возвращает nullptr
```

<a id="sym-1514904"></a>

## FDynamicRHI::RHICreateGPUFence

Source/Runtime/RHI/Public/DynamicRHI.h, строка 292 · prototype

```
FGPUFenceRHIRef FDynamicRHI::RHICreateGPUFence(const FName & Name)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514905"></a>

## FDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/RHI/Public/DynamicRHI.h, строка 299 · prototype

```
void FDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514100)

Комментарий исходника

```

Called by the thread recording an RHI command list (via RHICmdList.WriteGPUFence()).
Allows the platform RHI to perform operations on the GPU fence at the top-of-pipe.
Default implementation just enqueues an RHI command to call IRHIComputeContext::WriteGPUFence().
```

<a id="sym-1514906"></a>

## FDynamicRHI::RHICreateTransition

Source/Runtime/RHI/Public/DynamicRHI.h, строка 301 · function

```
void FDynamicRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 301–303

```
302 Пустое тело функции.
```

<a id="sym-1514907"></a>

## FDynamicRHI::RHIReleaseTransition

Source/Runtime/RHI/Public/DynamicRHI.h, строка 305 · function

```
void FDynamicRHI::RHIReleaseTransition(FRHITransition * Transition)
```

AST · строки 305–307

```
306 Пустое тело функции.
```

<a id="sym-1514908"></a>

## FDynamicRHI::RHICreateTransientResourceAllocator

Source/Runtime/RHI/Public/DynamicRHI.h, строка 312 · function

```
IRHITransientResourceAllocator * FDynamicRHI::RHICreateTransientResourceAllocator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 312–312

```
312 Возвращает nullptr
```

<a id="sym-1514909"></a>

## FDynamicRHI::RHICreateStagingBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 319 · function

```
FStagingBufferRHIRef FDynamicRHI::RHICreateStagingBuffer()
```

AST · строки 319–322

```
321 Возвращает new FGenericRHIStagingBuffer()
```

<a id="sym-1514910"></a>

## FDynamicRHI::RHILockStagingBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 333 · prototype

```
void * FDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514103)

Комментарий исходника

```
Lock a staging buffer to read contents on the CPU that were written by the GPU, without having to stall.
@discussion This function requires that you have issued an CopyToStagingBuffer invocation and verified that the FRHIGPUFence has been signaled before calling.
@param StagingBuffer The buffer to lock.
@param Fence An optional fence synchronized with the last buffer update.
@param Offset The offset in the buffer to return.
@param SizeRHI The length of the region in the buffer to lock.
@returns A pointer to the data starting at 'Offset' and of length 'SizeRHI' from 'StagingBuffer', or nullptr when there is an error.
```

<a id="sym-1514911"></a>

## FDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 339 · prototype

```
void FDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514104)

Комментарий исходника

```
Unlock a staging buffer previously locked with RHILockStagingBuffer.
@param StagingBuffer The buffer that was previously locked.
```

<a id="sym-1514912"></a>

## FDynamicRHI::LockStagingBuffer_RenderThread

Source/Runtime/RHI/Public/DynamicRHI.h, строка 351 · prototype

```
void * FDynamicRHI::LockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514105)

Комментарий исходника

```
Lock a staging buffer to read contents on the CPU that were written by the GPU, without having to stall.
@discussion This function requires that you have issued an CopyToStagingBuffer invocation and verified that the FRHIGPUFence has been signaled before calling.
@param RHICmdList The command-list to execute on or synchronize with.
@param StagingBuffer The buffer to lock.
@param Fence An optional fence synchronized with the last buffer update.
@param Offset The offset in the buffer to return.
@param SizeRHI The length of the region in the buffer to lock.
@returns A pointer to the data starting at 'Offset' and of length 'SizeRHI' from 'StagingBuffer', or nullptr when there is an error.
```

<a id="sym-1514913"></a>

## FDynamicRHI::UnlockStagingBuffer_RenderThread

Source/Runtime/RHI/Public/DynamicRHI.h, строка 358 · prototype

```
void FDynamicRHI::UnlockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514106)

Комментарий исходника

```
Unlock a staging buffer previously locked with LockStagingBuffer_RenderThread.
@param RHICmdList The command-list to execute on or synchronize with.
@param StagingBuffer The buffer what was previously locked.
```

<a id="sym-1514914"></a>

## FDynamicRHI::RHICreateBoundShaderState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 370 · prototype

```
FBoundShaderStateRHIRef FDynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514915"></a>

## FDynamicRHI::RHICreateBoundShaderState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 382 · prototype

```
FBoundShaderStateRHIRef FDynamicRHI::RHICreateBoundShaderState(FRHIAmplificationShader * AmplificationShader,FRHIMeshShader * MeshShader,FRHIPixelShader * PixelShader)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514916"></a>

## FDynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 395 · prototype

```
FGraphicsPipelineStateRHIRef FDynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514917"></a>

## FDynamicRHI::RHICreateComputePipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 398 · prototype

```
FComputePipelineStateRHIRef FDynamicRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514918"></a>

## FDynamicRHI::RHICreateWorkGraphPipelineState

Source/Runtime/RHI/Public/DynamicRHI.h, строка 400 · function

```
FWorkGraphPipelineStateRHIRef FDynamicRHI::RHICreateWorkGraphPipelineState(const FWorkGraphPipelineStateInitializer & Initializer)
```

AST · строки 400–404

```
402 Вызывает checkNoEntry()
403 Возвращает nullptr
```

<a id="sym-1514919"></a>

## FDynamicRHI::RHICreateUniformBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 414 · prototype

```
FUniformBufferRHIRef FDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514920"></a>

## FDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 416 · prototype

```
void FDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514921"></a>

## FDynamicRHI::RHIReplaceResources

Source/Runtime/RHI/Public/DynamicRHI.h, строка 423 · prototype

```
void FDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

Явное объявление · строки 423–423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514922"></a>

## FDynamicRHI::RHICreateBufferInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 425 · prototype

```
FRHIBufferInitializer FDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514923"></a>

## FDynamicRHI::RHILockBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 427 · prototype

```
void * FDynamicRHI::RHILockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514097)

<a id="sym-1514924"></a>

## FDynamicRHI::RHILockBufferMGPU

Source/Runtime/RHI/Public/DynamicRHI.h, строка 428 · prototype

```
void * FDynamicRHI::RHILockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513317)

<a id="sym-1514925"></a>

## FDynamicRHI::RHIUnlockBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 431 · prototype

```
void FDynamicRHI::RHIUnlockBuffer(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514098)

Комментарий исходника

```
FlushType: Flush RHI Thread
```

<a id="sym-1514926"></a>

## FDynamicRHI::RHIUnlockBufferMGPU

Source/Runtime/RHI/Public/DynamicRHI.h, строка 432 · prototype

```
void FDynamicRHI::RHIUnlockBufferMGPU(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513318)

<a id="sym-1514927"></a>

## FDynamicRHI::RHIUpdateTextureReference

Source/Runtime/RHI/Public/DynamicRHI.h, строка 434 · prototype

```
void FDynamicRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513304)

<a id="sym-1514928"></a>

## FDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/RHI/Public/DynamicRHI.h, строка 437 · prototype

```
void FDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

Явное объявление · строки 437–437

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514929"></a>

## FDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 449 · prototype

```
FRHICalcTextureSizeResult FDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514930"></a>

## FDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/RHI/Public/DynamicRHI.h, строка 456 · prototype

```
uint64 FDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513308)

Комментарий исходника

```
FlushType: Thread safe
```

<a id="sym-1514931"></a>

## FDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/RHI/Public/DynamicRHI.h, строка 463 · prototype

```
void FDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514932"></a>

## FDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/RHI/Public/DynamicRHI.h, строка 477 · prototype

```
bool FDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

Явное объявление · строки 477–477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514933"></a>

## FDynamicRHI::RHICreateTextureInitializer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 481 · prototype

```
FRHITextureInitializer FDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

Явное объявление · строки 481–481

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514934"></a>

## FDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 498 · prototype

```
FTextureRHIRef FDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

Явное объявление · строки 498–498

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514935"></a>

## FDynamicRHI::RHICreateTextureReference

Source/Runtime/RHI/Public/DynamicRHI.h, строка 503 · prototype

```
FTextureReferenceRHIRef FDynamicRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513303)

Комментарий исходника

```
Create a texture reference. InReferencedTexture can be null.
```

<a id="sym-1514936"></a>

## FDynamicRHI::RHICreateShaderResourceView

Source/Runtime/RHI/Public/DynamicRHI.h, строка 506 · prototype

```
FShaderResourceViewRHIRef FDynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

Явное объявление · строки 506–506

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514937"></a>

## FDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/RHI/Public/DynamicRHI.h, строка 507 · prototype

```
FUnorderedAccessViewRHIRef FDynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

Явное объявление · строки 507–507

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514938"></a>

## FDynamicRHI::RHICreateResourceCollection

Source/Runtime/RHI/Public/DynamicRHI.h, строка 509 · function

```
FRHIResourceCollectionRef FDynamicRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

AST · строки 509–512

```
511 Возвращает FRHIResourceCollectionRef{}
```

<a id="sym-1514939"></a>

## FDynamicRHI::RHIUpdateResourceCollection

Source/Runtime/RHI/Public/DynamicRHI.h, строка 514 · function

```
void FDynamicRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

AST · строки 514–516

```
515 Пустое тело функции.
```

<a id="sym-1514940"></a>

## FDynamicRHI::RHICreateDescriptorRange

Source/Runtime/RHI/Public/DynamicRHI.h, строка 518 · function

```
FDescriptorRangeRHIRef FDynamicRHI::RHICreateDescriptorRange(FRHICommandListBase & RHICmdList,const FRHIDescriptorRangeDesc & Desc,TConstArrayView<FRHIDescriptorResource> InitialResources)
```

AST · строки 518–521

```
520 Возвращает FDescriptorRangeRHIRef{}
```

<a id="sym-1514941"></a>

## FDynamicRHI::RHIUpdateDescriptorRange

Source/Runtime/RHI/Public/DynamicRHI.h, строка 523 · function

```
void FDynamicRHI::RHIUpdateDescriptorRange(FRHICommandListBase & RHICmdList,FRHIDescriptorRange * DescriptorRange,uint32 FirstResourceIndex,TConstArrayView<FRHIDescriptorResource> NewResources)
```

AST · строки 523–525

```
524 Пустое тело функции.
```

<a id="sym-1514942"></a>

## FDynamicRHI::RHIComputeMemorySize

Source/Runtime/RHI/Public/DynamicRHI.h, строка 534 · prototype

```
uint32 FDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

Явное объявление · строки 534–534

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514943"></a>

## FDynamicRHI::RHIGetMemoryStats

Source/Runtime/RHI/Public/DynamicRHI.h, строка 536 · function

```
void FDynamicRHI::RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

AST · строки 536–536

```
536 Пустое тело функции.
```

<a id="sym-1514944"></a>

## FDynamicRHI::RHILockTexture

Source/Runtime/RHI/Public/DynamicRHI.h, строка 538 · prototype

```
FRHILockTextureResult FDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514945"></a>

## FDynamicRHI::RHIUnlockTexture

Source/Runtime/RHI/Public/DynamicRHI.h, строка 539 · prototype

```
void FDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

Явное объявление · строки 539–539

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514946"></a>

## FDynamicRHI::RHIUpdateTexture2D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 549 · prototype

```
void FDynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

Явное объявление · строки 549–549

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514947"></a>

## FDynamicRHI::RHIUpdateFromBufferTexture2D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 559 · function

```
void FDynamicRHI::RHIUpdateFromBufferTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,FRHIBuffer * Buffer,uint32 BufferOffset)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 559–562

```
561 Вызывает checkNoEntry()
```

<a id="sym-1514948"></a>

## FDynamicRHI::RHIUpdateTexture3D

Source/Runtime/RHI/Public/DynamicRHI.h, строка 573 · prototype

```
void FDynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

Явное объявление · строки 573–573

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514949"></a>

## FDynamicRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Public/DynamicRHI.h, строка 575 · prototype

```
void FDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513324)

<a id="sym-1514950"></a>

## FDynamicRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Public/DynamicRHI.h, строка 576 · prototype

```
void FDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513325)

<a id="sym-1514951"></a>

## FDynamicRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Public/DynamicRHI.h, строка 577 · prototype

```
void FDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513326)

<a id="sym-1514952"></a>

## FDynamicRHI::RHIReadSurfaceData

Source/Runtime/RHI/Public/DynamicRHI.h, строка 584 · prototype

```
void FDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514953"></a>

## FDynamicRHI::RHIReadSurfaceData

Source/Runtime/RHI/Public/DynamicRHI.h, строка 587 · prototype

```
void FDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513299)

Комментарий исходника

```
Default fallback; will not work for non-8-bit surfaces and it's extremely slow.
```

<a id="sym-1514954"></a>

## FDynamicRHI::RHIMapStagingSurface

Source/Runtime/RHI/Public/DynamicRHI.h, строка 591 · prototype

```
void FDynamicRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=0)
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514955"></a>

## FDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/RHI/Public/DynamicRHI.h, строка 595 · prototype

```
void FDynamicRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=0)
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514956"></a>

## FDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/RHI/Public/DynamicRHI.h, строка 598 · prototype

```
void FDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

Явное объявление · строки 598–598

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514957"></a>

## FDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/RHI/Public/DynamicRHI.h, строка 601 · prototype

```
void FDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513300)

Комментарий исходника

```
FlushType: Flush Immediate (seems wrong)
```

<a id="sym-1514958"></a>

## FDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/RHI/Public/DynamicRHI.h, строка 604 · prototype

```
void FDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

Явное объявление · строки 604–604

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514959"></a>

## FDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/RHI/Public/DynamicRHI.h, строка 607 · prototype

```
void FDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513301)

Комментарий исходника

```
FlushType: Flush Immediate (seems wrong)
```

<a id="sym-1514960"></a>

## FDynamicRHI::RHICreateRenderQuery

Source/Runtime/RHI/Public/DynamicRHI.h, строка 610 · prototype

```
FRenderQueryRHIRef FDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

Явное объявление · строки 610–610

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514961"></a>

## FDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/RHI/Public/DynamicRHI.h, строка 612 · function

```
void FDynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 612–612

```
612 Пустое тело функции.
```

<a id="sym-1514962"></a>

## FDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/RHI/Public/DynamicRHI.h, строка 613 · function

```
void FDynamicRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 613–613

```
613 Пустое тело функции.
```

<a id="sym-1514963"></a>

## FDynamicRHI::RHIBeginRenderQuery_TopOfPipe

Source/Runtime/RHI/Public/DynamicRHI.h, строка 615 · prototype

```
void FDynamicRHI::RHIBeginRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514101)

<a id="sym-1514964"></a>

## FDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/RHI/Public/DynamicRHI.h, строка 616 · prototype

```
void FDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514102)

<a id="sym-1514965"></a>

## FDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/RHI/Public/DynamicRHI.h, строка 620 · prototype

```
bool FDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

Явное объявление · строки 620–620

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514966"></a>

## FDynamicRHI::RHIGetViewportNextPresentGPUIndex

Source/Runtime/RHI/Public/DynamicRHI.h, строка 623 · function

```
uint32 FDynamicRHI::RHIGetViewportNextPresentGPUIndex(FRHIViewport * Viewport)
```

AST · строки 623–626

```
625 Возвращает 0
```

<a id="sym-1514967"></a>

## FDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/RHI/Public/DynamicRHI.h, строка 630 · prototype

```
FTextureRHIRef FDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

Явное объявление · строки 630–630

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514968"></a>

## FDynamicRHI::RHIGetViewportBackBufferAtLayerIndex

Source/Runtime/RHI/Public/DynamicRHI.h, строка 632 · function

```
FTextureRHIRef FDynamicRHI::RHIGetViewportBackBufferAtLayerIndex(FRHIViewport * Viewport,uint32 DrawLayerIndex)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 632–635

```
634 Возвращает nullptr
```

<a id="sym-1514969"></a>

## FDynamicRHI::RHIGetHTilePlatformConfig

Source/Runtime/RHI/Public/DynamicRHI.h, строка 637 · function

```
uint32 FDynamicRHI::RHIGetHTilePlatformConfig(uint32 DepthWidth,uint32 DepthHeight) const
```

AST · строки 637–640

```
639 Возвращает 0
```

<a id="sym-1514970"></a>

## FDynamicRHI::RHIGetHTilePlatformConfig

Source/Runtime/RHI/Public/DynamicRHI.h, строка 642 · function

```
uint32 FDynamicRHI::RHIGetHTilePlatformConfig(const FRHITextureDesc & DepthDesc) const
```

AST · строки 642–645

```
644 Возвращает 0
```

<a id="sym-1514971"></a>

## FDynamicRHI::RHIAliasTextureResources

Source/Runtime/RHI/Public/DynamicRHI.h, строка 647 · function

```
void FDynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTexture,FTextureRHIRef & SrcTexture)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 647–650

```
649 Вызывает checkNoEntry()
```

<a id="sym-1514972"></a>

## FDynamicRHI::RHICreateAliasedTexture

Source/Runtime/RHI/Public/DynamicRHI.h, строка 652 · function

```
FTextureRHIRef FDynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTexture)
```

AST · строки 652–656

```
654 Вызывает checkNoEntry()
655 Возвращает nullptr
```

<a id="sym-1514973"></a>

## FDynamicRHI::RHIGetDisplaysInformation

Source/Runtime/RHI/Public/DynamicRHI.h, строка 658 · function

```
void FDynamicRHI::RHIGetDisplaysInformation(FDisplayInformationArray & OutDisplayInformation)
```

AST · строки 658–660

```
659 Пустое тело функции.
```

<a id="sym-1514974"></a>

## FDynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/RHI/Public/DynamicRHI.h, строка 663 · prototype

```
uint64 FDynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513309)

Комментарий исходника

```
Compute the hash of the state components of the PSO initializer for PSO Precaching (only hash data relevant for the RHI specific PSO)
```

<a id="sym-1514975"></a>

## FDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/RHI/Public/DynamicRHI.h, строка 666 · prototype

```
uint64 FDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513310)

Комментарий исходника

```
Compute the hash of the PSO initializer for PSO Precaching (only hash data relevant for the RHI specific PSO)
```

<a id="sym-1514976"></a>

## FDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/RHI/Public/DynamicRHI.h, строка 669 · prototype

```
bool FDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513311)

Комментарий исходника

```
Check if PSO Initializers are the same used during PSO Precaching (only compare data relevant for the RHI specific PSO)
```

<a id="sym-1514977"></a>

## FDynamicRHI::RHIAcquireThreadOwnership

Source/Runtime/RHI/Public/DynamicRHI.h, строка 675 · function

```
void FDynamicRHI::RHIAcquireThreadOwnership()
```

AST · строки 675–675

```
675 Пустое тело функции.
```

<a id="sym-1514978"></a>

## FDynamicRHI::RHIReleaseThreadOwnership

Source/Runtime/RHI/Public/DynamicRHI.h, строка 676 · function

```
void FDynamicRHI::RHIReleaseThreadOwnership()
```

AST · строки 676–676

```
676 Пустое тело функции.
```

<a id="sym-1514979"></a>

## FDynamicRHI::RHICreateViewport

Source/Runtime/RHI/Public/DynamicRHI.h, строка 680 · prototype

```
FViewportRHIRef FDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

Явное объявление · строки 680–680

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514980"></a>

## FDynamicRHI::RHIResizeViewport

Source/Runtime/RHI/Public/DynamicRHI.h, строка 684 · prototype

```
void FDynamicRHI::RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

Явное объявление · строки 684–684

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514981"></a>

## FDynamicRHI::RHIEndDrawingViewport

Source/Runtime/RHI/Public/DynamicRHI.h, строка 687 · prototype

```
void FDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,FRHIPresentArgs const & PresentArgs)
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514982"></a>

## FDynamicRHI::RHIHandleDisplayChange

Source/Runtime/RHI/Public/DynamicRHI.h, строка 689 · function

```
void FDynamicRHI::RHIHandleDisplayChange()
```

AST · строки 689–689

```
689 Пустое тело функции.
```

<a id="sym-1514983"></a>

## FDynamicRHI::RHITick

Source/Runtime/RHI/Public/DynamicRHI.h, строка 693 · prototype

```
void FDynamicRHI::RHITick(float DeltaTime)
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514984"></a>

## FDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/RHI/Public/DynamicRHI.h, строка 697 · prototype

```
void FDynamicRHI::RHIBlockUntilGPUIdle()
```

Явное объявление · строки 697–697

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514985"></a>

## FDynamicRHI::RHIBeginSuspendRendering

Source/Runtime/RHI/Public/DynamicRHI.h, строка 700 · function

```
void FDynamicRHI::RHIBeginSuspendRendering()
```

Границы Ctags · строки 700–700

```
700 Пустое тело функции.
```

<a id="sym-1514986"></a>

## FDynamicRHI::RHISuspendRendering

Source/Runtime/RHI/Public/DynamicRHI.h, строка 704 · function

```
void FDynamicRHI::RHISuspendRendering()
```

Границы Ctags · строки 704–704

```
704 Пустое тело функции.
```

<a id="sym-1514987"></a>

## FDynamicRHI::RHIResumeRendering

Source/Runtime/RHI/Public/DynamicRHI.h, строка 707 · function

```
void FDynamicRHI::RHIResumeRendering()
```

Границы Ctags · строки 707–707

```
707 Пустое тело функции.
```

<a id="sym-1514988"></a>

## FDynamicRHI::RHIIsRenderingSuspended

Source/Runtime/RHI/Public/DynamicRHI.h, строка 710 · function

```
bool FDynamicRHI::RHIIsRenderingSuspended()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 710–710

```
710 Возвращает false
```

<a id="sym-1514989"></a>

## FDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/RHI/Public/DynamicRHI.h, строка 721 · prototype

```
bool FDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

Явное объявление · строки 721–721

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514990"></a>

## FDynamicRHI::RHIGetAvailableResolutionsForDisplay

Source/Runtime/RHI/Public/DynamicRHI.h, строка 733 · function

```
bool FDynamicRHI::RHIGetAvailableResolutionsForDisplay(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate,void * NativeMonitorHandle)
```

Возвращает результат RHIGetAvailableResolutions с аргументами Resolutions, bIgnoreRefreshRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает RHIGetAvailableResolutions(Resolutions, bIgnoreRefreshRate)
```

<a id="sym-1514991"></a>

## FDynamicRHI::RHIGetSupportedResolution

Source/Runtime/RHI/Public/DynamicRHI.h, строка 744 · prototype

```
void FDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

Явное объявление · строки 744–744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514992"></a>

## FDynamicRHI::RHIVirtualTextureSetFirstMipInMemory

Source/Runtime/RHI/Public/DynamicRHI.h, строка 753 · prototype

```
void FDynamicRHI::RHIVirtualTextureSetFirstMipInMemory(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 FirstMip)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513306)

Комментарий исходника

```
FlushType: Wait RHI Thread
```

<a id="sym-1514993"></a>

## FDynamicRHI::RHIVirtualTextureSetFirstMipVisible

Source/Runtime/RHI/Public/DynamicRHI.h, строка 761 · prototype

```
void FDynamicRHI::RHIVirtualTextureSetFirstMipVisible(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 FirstMip)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513307)

Комментарий исходника

```
FlushType: Wait RHI Thread
```

<a id="sym-1514994"></a>

## FDynamicRHI::RHIGetNativeDevice

Source/Runtime/RHI/Public/DynamicRHI.h, строка 767 · prototype

```
void * FDynamicRHI::RHIGetNativeDevice()
```

Явное объявление · строки 767–767

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514995"></a>

## FDynamicRHI::RHIGetNativePhysicalDevice

Source/Runtime/RHI/Public/DynamicRHI.h, строка 773 · function

```
void * FDynamicRHI::RHIGetNativePhysicalDevice()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 773–777

```
776 Возвращает nullptr
```

<a id="sym-1514996"></a>

## FDynamicRHI::RHIGetNativeGraphicsQueue

Source/Runtime/RHI/Public/DynamicRHI.h, строка 783 · function

```
void * FDynamicRHI::RHIGetNativeGraphicsQueue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 783–786

```
785 Возвращает nullptr
```

<a id="sym-1514997"></a>

## FDynamicRHI::RHIGetNativeComputeQueue

Source/Runtime/RHI/Public/DynamicRHI.h, строка 792 · function

```
void * FDynamicRHI::RHIGetNativeComputeQueue()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 792–795

```
794 Возвращает nullptr
```

<a id="sym-1514998"></a>

## FDynamicRHI::RHIGetDefaultContext

Source/Runtime/RHI/Public/DynamicRHI.h, строка 799 · prototype

```
IRHICommandContext * FDynamicRHI::RHIGetDefaultContext()
```

Явное объявление · строки 799–799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1514999"></a>

## FDynamicRHI::RHIGetCommandContext

Source/Runtime/RHI/Public/DynamicRHI.h, строка 808 · prototype

```
IRHIComputeContext * FDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

Явное объявление · строки 808–808

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1515000"></a>

## FDynamicRHI::RHIGetParallelCommandContext

Source/Runtime/RHI/Public/DynamicRHI.h, строка 817 · function

```
IRHICommandContext * FDynamicRHI::RHIGetParallelCommandContext(FRHIParallelRenderPassInfo const & ParallelRenderPass)
```

AST · строки 817–821

```
819 Вызывает checkNoEntry()
820 Возвращает nullptr
```

