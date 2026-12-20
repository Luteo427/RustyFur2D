# Записи 1250001–1251000

[По модулям](README.md) · [Предыдущий том](symbols-1250.md) · [Следующий том](symbols-1252.md)

<a id="sym-1250001"></a>

## Verse::AsFormattedString

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 35 · function

```
FString Verse::AsFormattedString(const ERuntimeDiagnostic & Diagnostic,const FText & MessageText)
```

AST · строки 35–56

```
37 Объявляет — const SRuntimeDiagnosticInfo& Info = GetRuntimeDiagnosticInfo(Diagnostic);
38 Объявляет — TStringBuilder<128> Result;
39 Обновляет Result операцией += с TEXT("Verse ")
40 Выбор ветви — switch (Info.Severity)
42   Ветка ERuntimeDiagnosticSeverity::UnrecoverableError
43     Вызывает Result.Append(TEXT("unrecoverable error"))
44     Выходит из ближайшего цикла или switch — break;
45   Ветка default
47     Вызывает ensureMsgf(false, TEXT("Unsupported enum: %d!"), int32{EnumToUnderlyingType(Info.Severity)})
48     Выходит из ближайшего цикла или switch — break;
50 Вызывает Result.Appendf(TEXT(": %hs: %hs"), Info.Name, Info.Description)
51 Если (!MessageText.IsEmpty())
53   Вызывает Result.Appendf(TEXT(" (%s)"), *MessageText.ToString())
55 Возвращает FString(Result)
```

<a id="sym-1250002"></a>

## Verse::FContext::RaiseVerseRuntimeError

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 59 · function

```
void Verse::FContext::RaiseVerseRuntimeError(const Verse::ERuntimeDiagnostic Diagnostic,const FText & MessageText)
```

AST · строки 59–91

```
61 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
63 Если (Verse::CVarBreakOnVerseRuntimeError->GetBool() == true && FPlatformMisc::IsDebuggerPresent())
65   Вызывает PLATFORM_BREAK()
68 Объявляет — FRunningContext RunningContext(FRunningContextPromise{});
69 Если (Verse::FNativeFrame* NativeFrame = RunningContext.NativeFrame())
71   Объявляет — VFailureContext* Failure = NativeFrame->RootFailureContext();
75   Вызывает AutoRTFM::CascadingAbortTransaction()
78   Вызывает Failure->Fail<FTransaction::EAbortMode::AutoRTFMTransactionAlreadyAborted>(RunningContext)
82 Если (verse::FContentScopeGuard::IsActive())
88   Вызывает FVerseRuntimeErrorDelegates::OnVerseRuntimeError.Broadcast(Diagnostic, MessageText)
89   Вызывает verse::FContentScopeGuard::GetActiveScope()->Terminate()
```

<a id="sym-1250003"></a>

## Verse::RaiseVerseRuntimeError

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 93 · function

```
void Verse::RaiseVerseRuntimeError(const Verse::ERuntimeDiagnostic Diagnostic,const FText & MessageText)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM
```

AST · строки 93–101

```
95 Вызывает AutoRTFM::Open([Diagnostic, Str = MessageText.BuildSourceString()] { FText MessageTextCopy = FText::FromString(Str); FRunningContext RunningContext{FRunningContextPromise{}}; RunningContext.RaiseVerseRuntimeError(Diagnostic, MessageTextCopy); })
```

<a id="sym-1250004"></a>

## Verse::RaiseVerseRuntimeError::__anon3c2288b50102

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 95 · function

```
Verse::RaiseVerseRuntimeError::__anon3c2288b50102
```

Лямбда AST · строки 95–100

```
95 Захват лямбды — [Diagnostic, Str = MessageText.BuildSourceString()]
96 Объявляет — FText MessageTextCopy = FText::FromString(Str);
98 Объявляет — FRunningContext RunningContext{FRunningContextPromise{}};
99 Вызывает RunningContext.RaiseVerseRuntimeError(Diagnostic, MessageTextCopy)
```

<a id="sym-1250005"></a>

## Verse::DoRaiseVerseRuntimeErrorInOpen

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 103 · function

```
void Verse::DoRaiseVerseRuntimeErrorInOpen(const Verse::ERuntimeDiagnostic Diagnostic,const FText & MessageText)
```

AST · строки 103–125

```
106 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
108 Вызывает FVerseRuntimeErrorDelegates::OnUnwindRuntimeError.Broadcast(Diagnostic, MessageText)
110 Если (verse::FContentScopeGuard::IsActive())
116   Вызывает FVerseRuntimeErrorDelegates::OnVerseRuntimeError.Broadcast(Diagnostic, MessageText)
117   Вызывает verse::FContentScopeGuard::GetActiveScope()->Terminate()
120 Если (FFrame* Frame = FFrame::GetThreadLocalTopStackFrame())
122   Объявляет — FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::AbortExecution, MessageText);
123   Вызывает FBlueprintCoreDelegates::ThrowScriptException(Frame->Object, *Frame, ExceptionInfo)
```

<a id="sym-1250006"></a>

## Verse::RaiseVerseRuntimeError

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 127 · function

```
void Verse::RaiseVerseRuntimeError(const Verse::ERuntimeDiagnostic Diagnostic,const FText & MessageText)
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_VERSE_VM → #else
```

AST · строки 127–157

```
129 Если (Verse::CVarBreakOnVerseRuntimeError->GetBool() == true && FPlatformMisc::IsDebuggerPresent())
131   Вызывает PLATFORM_BREAK()
134 Если (AutoRTFM::IsTransactional())
141   Вызывает ensure(AutoRTFM::IsClosed())
143   Операция — (void)AutoRTFM::Close([&] { // We use a cascading abort here because when a runtime error occurs, script execution is entirely halted. // Runtime errors are unrecoverable. AutoRTFM::OnComplete([Diagnostic, Str = MessageText.BuildSourceString()] { FText MessageTextCopy = FText::FromString(Str); DoRaiseVerseRuntimeErrorInOpen(Diagnostic, MessageTextCopy); }); AutoRTFM::CascadingAbortTransaction(); })
153 Иначе
155   Вызывает DoRaiseVerseRuntimeErrorInOpen(Diagnostic, MessageText)
```

<a id="sym-1250007"></a>

## Verse::RaiseVerseRuntimeError::__anon3c2288b50202

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 143 · function

```
Verse::RaiseVerseRuntimeError::__anon3c2288b50202
```

Лямбда AST · строки 143–151

```
143 Захват лямбды — [&]
146 Вызывает AutoRTFM::OnComplete([Diagnostic, Str = MessageText.BuildSourceString()] { FText MessageTextCopy = FText::FromString(Str); DoRaiseVerseRuntimeErrorInOpen(Diagnostic, MessageTextCopy); })
150 Вызывает AutoRTFM::CascadingAbortTransaction()
```

<a id="sym-1250008"></a>

## Verse::RaiseVerseRuntimeError::__anon3c2288b50202::__anon3c2288b50302

Source/Runtime/CoreUObject/Private/VerseVM/VVMRuntimeError.cpp, строка 146 · function

```
Verse::RaiseVerseRuntimeError::__anon3c2288b50202::__anon3c2288b50302
```

Лямбда AST · строки 146–149

```
146 Захват лямбды — [Diagnostic, Str = MessageText.BuildSourceString()]
147 Объявляет — FText MessageTextCopy = FText::FromString(Str);
148 Вызывает DoRaiseVerseRuntimeErrorInOpen(Diagnostic, MessageTextCopy)
```

<a id="sym-1250009"></a>

## Verse::FVerseChannel::OnToggle

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 26 · function

```
bool Verse::FVerseChannel::OnToggle(bool bRequestedState,const TCHAR ** OutReason)
```

AST · строки 26–37

```
29 Объявляет — FSamplingProfiler* Sampler = GetSamplingProfiler();
30 Если (!Sampler)
32   Записывает в Sampler значение new FSamplingProfiler()
33   Вызывает SetSamplingProfiler(Sampler)
34   Вызывает UE_LOGF(LogVerseVM, Log, "Created Verse sampling profiler")
36 Возвращает true
```

<a id="sym-1250010"></a>

## Verse::FVerseChannel::OnToggled

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 39 · function

```
void Verse::FVerseChannel::OnToggled(bool bNewState)
```

AST · строки 39–57

```
41 Объявляет — FSamplingProfiler* Sampler = GetSamplingProfiler();
42 Если (Sampler == nullptr)
44   Завершает вызов без значения
47 Если (bNewState)
49   Вызывает UE_LOGF(LogVerseVM, Log, "Starting Verse sampling profiler")
50   Вызывает Sampler->Start()
52 Иначе
54   Вызывает UE_LOGF(LogVerseVM, Log, "Stopping Verse sampling profiler")
55   Вызывает Sampler->Stop()
```

<a id="sym-1250011"></a>

## Verse::UE_TRACE_MINIMAL_EVENT_BEGIN

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 64 · prototype

```
Verse::UE_TRACE_MINIMAL_EVENT_BEGIN(Verse,DeclareString)
```

[Одноимённые определения макроса](macros.md#macro-1994)

<a id="sym-1250012"></a>

## Verse::GetSamplingProfiler

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 83 · function

```
FSamplingProfiler * Verse::GetSamplingProfiler()
```

AST · строки 83–86

```
85 Возвращает GSamplingProfiler
```

<a id="sym-1250013"></a>

## Verse::GetRunningSamplingProfiler

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 88 · function

```
FSamplingProfiler * Verse::GetRunningSamplingProfiler()
```

AST · строки 88–92

```
90 Возвращает GSamplingProfiler && GSamplingProfiler->bIsRunning ? GSamplingProfiler : nullptr
```

<a id="sym-1250014"></a>

## Verse::SetSamplingProfiler

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 94 · function

```
void Verse::SetSamplingProfiler(FSamplingProfiler * SamplingProfiler)
```

AST · строки 94–100

```
96 Вызывает V_DIE_IF(GSamplingProfiler)
97 Вызывает V_DIE_UNLESS(SamplingProfiler)
98 Вызывает StoreStoreFence()
99 Записывает в GSamplingProfiler значение SamplingProfiler
```

<a id="sym-1250015"></a>

## Verse::FSamplingProfiler::FProcessor::Start

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 103 · function

```
void Verse::FSamplingProfiler::FProcessor::Start(FSamplingProfiler * InProfiler)
```

Границы Ctags · строки 103–108

```
105 Записывает в Profiler значение InProfiler
106 Записывает в Thread значение TUniquePtr<FRunnableThread>(FForkProcessHelper::CreateForkableThread( this, TEXT("Verse VM Sampling Profiler (Processor)")))
```

<a id="sym-1250016"></a>

## Verse::FSamplingProfiler::FProcessor::Run

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 110 · function

```
uint32 Verse::FSamplingProfiler::FProcessor::Run()
```

Границы Ctags · строки 110–131

```
112 Цикл с условием — while (true)
114   Объявляет — UE::FEventCountToken Token = Profiler->WaitEvent.PrepareWait();
115   Если (Profiler->bStopRequested)
117     Возвращает 0
120   Если (Profiler->bPauseRequested)
122     Вызывает Profiler->WaitEvent.Wait(Token)
123     Переходит к следующей итерации — continue;
127   Вызывает FPlatformProcess::Sleep(100.0f / 1000.0f)
129   Вызывает Profiler->ProcessSamples()
```

<a id="sym-1250017"></a>

## Verse::FSamplingProfiler::FSamplingProfiler

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 134 · function

```
Verse::FSamplingProfiler::FSamplingProfiler()
```

Передаёт управление Start без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 134–137

```
136 Вызывает Start()
```

<a id="sym-1250018"></a>

## Verse::FSamplingProfiler::Start

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 139 · function

```
void Verse::FSamplingProfiler::Start()
```

AST · строки 139–154

```
141 Если (!Thread)
145   Записывает в Thread значение TUniquePtr<FRunnableThread>(FForkProcessHelper::CreateForkableThread( this, TEXT("Verse VM Sampling Profiler (Sampling)")))
148   Вызывает Processor.Start(this)
151 Вызывает bPauseRequested.store(false, std::memory_order_seq_cst)
152 Вызывает bStopRequested.store(false, std::memory_order_seq_cst)
153 Вызывает WaitEvent.Notify()
```

<a id="sym-1250019"></a>

## Verse::FSamplingProfiler::Run

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 156 · function

```
uint32 Verse::FSamplingProfiler::Run()
```

AST · строки 156–198

```
158 Вызывает FIOContext::Create([this](FIOContext Context) { bIsRunning = true; while (true) { UE::FEventCountToken Token = WaitEvent.PrepareWait(); if (bStopRequested) { break; } if (bPauseRequested) { WaitEvent.Wait(Token); continue; } FPlatformProcess::Sleep(1.0f / 1000.0f); TArray<FContextImpl*> Snapshot; { UE::TUniqueLock Lock(FContextImpl::LiveAndFreeContextsMutex); Snapshot = FContextImpl::LiveContexts->Array(); } for (FContextImpl* Impl : Snapshot) { if (Impl->NativeFrame() != nullptr) { // TODO: This samples each context... but blocks on handshake which // drops our sample ~1ms rate per context We really need to request all // handshakes at once and then wait for them but we need to be careful // not to lock around 'HandshakeMutex' SampleRequested.store(true, std::memory_order_seq_cst); FRunningContext LiveContext(Impl, EIsInHandshake::No); Context.PairHandshake(LiveContext, [](FHandshakeContext HandshakeContext) {}); } } } bIsRunning = false; })
197 Возвращает 0
```

<a id="sym-1250020"></a>

## Verse::FSamplingProfiler::Run::__anon385546050102

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 158 · function

```
Verse::FSamplingProfiler::Run::__anon385546050102(FIOContext Context)
```

Лямбда AST · строки 158–196

```
158 Захват лямбды — [this]
159 Записывает в bIsRunning значение true
160 Цикл с условием — while (true)
162   Объявляет — UE::FEventCountToken Token = WaitEvent.PrepareWait();
163   Если (bStopRequested)
165     Выходит из ближайшего цикла или switch — break;
168   Если (bPauseRequested)
170     Вызывает WaitEvent.Wait(Token)
171     Переходит к следующей итерации — continue;
174   Вызывает FPlatformProcess::Sleep(1.0f / 1000.0f)
176   Объявляет — TArray<FContextImpl*> Snapshot;
178   Объявляет — UE::TUniqueLock Lock(FContextImpl::LiveAndFreeContextsMutex);
179   Записывает в Snapshot значение FContextImpl::LiveContexts->Array()
181   Перебор — for (FContextImpl* Impl : Snapshot)
183     Если (Impl->NativeFrame() != nullptr)
189       Вызывает SampleRequested.store(true, std::memory_order_seq_cst)
190       Объявляет — FRunningContext LiveContext(Impl, EIsInHandshake::No);
191       Вызывает Context.PairHandshake(LiveContext, [](FHandshakeContext HandshakeContext) {})
195 Записывает в bIsRunning значение false
```

<a id="sym-1250021"></a>

## Verse::FSamplingProfiler::Run::__anon385546050102::__anon385546050202

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 191 · function

```
Verse::FSamplingProfiler::Run::__anon385546050102::__anon385546050202(FHandshakeContext HandshakeContext)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Пустое тело функции.
```

<a id="sym-1250022"></a>

## Verse::FSamplingProfiler::Exit

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 200 · function

```
void Verse::FSamplingProfiler::Exit()
```

AST · строки 200–212

```
203 Если (Processor.Thread)
205   Вызывает Processor.Thread->WaitForCompletion()
206   Записывает в Processor.Thread значение nullptr
209 Записывает в Thread значение nullptr
210 Вызывает bStopRequested.store(false, std::memory_order_seq_cst)
211 Вызывает bPauseRequested.store(false, std::memory_order_seq_cst)
```

<a id="sym-1250023"></a>

## Verse::FSamplingProfiler::ForceSampleCurrentContext

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 214 · function

```
void Verse::FSamplingProfiler::ForceSampleCurrentContext()
```

AST · строки 214–223

```
216 Объявляет — FContextImpl* const Impl = FContextImpl::GetCurrentImpl();
217 Если (!Impl || !Impl->IsLive())
219   Завершает вызов без значения
221 Объявляет — FRunningContext Context(Impl, EIsInHandshake::No);
222 Вызывает Sample(Context, nullptr, nullptr, nullptr)
```

<a id="sym-1250024"></a>

## Verse::FSamplingProfiler::Sample

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 225 · function

```
void Verse::FSamplingProfiler::Sample(FRunningContext Context,FOp * PC,VFrame * Frame,VTask * Task)
```

AST · строки 225–261

```
228 Если (PC == &StopInterpreterSentry || Frame == VFrame::GlobalEmptyFrame.Get())
233   Завершает вызов без значения
236 Объявляет — TArray<TWriteBarrier<VUniqueString>> Callstack;
237 Вызывает Context.NativeFrame()->WalkCallstackFrames( PC, Frame, Task, [&Callstack](const FOp*, const VFrame* Frame) { if (Frame->Procedure && Frame->Procedure->Name && !Frame->Procedure->Name->AsStringView().IsEmpty()) { Callstack.Add(Frame->Procedure->Name); } }, [&Callstack](const FNativeFrame* NativeFrame) { if (const VNativeProcedure* Callee = NativeFrame->Callee; Callee && Callee->Name && !Callee->Name->AsStringView().IsEmpty()) { Callstack.Add(Callee->Name); } })
253 Объявляет — UE::TUniqueLock Lock(SampleMutex);
254 Вызывает Samples.Add(FSampledFrame{ .Frame = {Context, Frame}, .bIsNativeCall = !!Context.NativeFrame()->Callee, .Callstack = MoveTemp(Callstack), .BytecodeOffset = Frame ? Frame->Procedure->BytecodeOffset(*PC) : 0, .Cycles = FPlatformTime::Cycles64() })
```

<a id="sym-1250025"></a>

## Verse::FSamplingProfiler::Sample::__anon385546050302

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 239 · function

```
Verse::FSamplingProfiler::Sample::__anon385546050302(const FOp*, const VFrame* Frame)
```

Лямбда AST · строки 239–244

```
239 Захват лямбды — [&Callstack]
240 Если (Frame->Procedure && Frame->Procedure->Name && !Frame->Procedure->Name->AsStringView().IsEmpty())
242   Вызывает Callstack.Add(Frame->Procedure->Name)
```

<a id="sym-1250026"></a>

## Verse::FSamplingProfiler::Sample::__anon385546050402

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 245 · function

```
Verse::FSamplingProfiler::Sample::__anon385546050402(const FNativeFrame* NativeFrame)
```

Лямбда AST · строки 245–251

```
245 Захват лямбды — [&Callstack]
246 Если (const VNativeProcedure* Callee = NativeFrame->Callee; Callee && Callee->Name && !Callee->Name->AsStringView().IsEmpty())
249   Вызывает Callstack.Add(Callee->Name)
```

<a id="sym-1250027"></a>

## Verse::FSamplingProfiler::MarkReferencedCells

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 263 · function

```
void Verse::FSamplingProfiler::MarkReferencedCells(FMarkStack & MarkStack)
```

AST · строки 263–278

```
265 Перебор — for (auto& Pair : TracedStringIds)
267   Вызывает MarkStack.MarkNonNull(Pair.Key)
270 Объявляет — UE::TUniqueLock ProcessingLock( ProcessingMutex);
273 Объявляет — UE::TUniqueLock SampleLock(SampleMutex);
274 Цикл — for (uint32 Index = 0; Index < Samples.Num(); ++Index)
276   Вызывает Samples[Index].MarkReferencedCells(MarkStack)
```

<a id="sym-1250028"></a>

## Verse::FSamplingProfiler::ProcessSamples

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 280 · function

```
void Verse::FSamplingProfiler::ProcessSamples()
```

AST · строки 280–329

```
282 Объявляет — auto GetAndTraceString = [this](VUniqueString* String) -> uint32 { if (uint32* Result = TracedStringIds.Find(String)) { return *Result; } UE_TRACE_MINIMAL_LOG(Verse, DeclareString, VerseChannel) << DeclareString.Id(++StringIdCounter) << DeclareString.Name(*String->AsString()); return TracedStringIds.Add(String, StringIdCounter); };
293 Объявляет — UE::TUniqueLock GCLock(ProcessingMutex);
294 Объявляет — TArray<FSampledFrame> LocalSamples;
296 Объявляет — UE::TUniqueLock Lock(SampleMutex);
297 Записывает в LocalSamples значение MoveTemp(Samples)
300 Цикл — for (uint32 Index = 0; Index < LocalSamples.Num(); ++Index)
302   Объявляет — FSampledFrame& Sample = LocalSamples[Index];
303   Объявляет — TArray<uint32> CallstackIds;
304   Цикл — for (uint32 CallstackIndex = 0; CallstackIndex < Sample.Callstack.Num(); ++CallstackIndex)
307     Вызывает CallstackIds.Add( GetAndTraceString(Sample.Callstack[CallstackIndex].Get()))
311   Если (Sample.bIsNativeCall)
313     Операция — UE_TRACE_MINIMAL_LOG(Verse, NativeSample, VerseChannel) << NativeSample.Cycles(Sample.Cycles) << NativeSample.Callstack(CallstackIds.GetData(), CallstackIds.Num())
317   Иначе
317     Если (VFrame* F = Sample.Frame.Get())
319       Объявляет — const FLocation* Location = F->Procedure->GetLocation(Sample.BytecodeOffset);
321       Операция — UE_TRACE_MINIMAL_LOG(Verse, BytecodeSample, VerseChannel) << BytecodeSample.Cycles(Sample.Cycles) << BytecodeSample.BytecodeOffset(Sample.BytecodeOffset) << BytecodeSample.Line(Location ? Location->Line : 0u) << BytecodeSample.Callstack(CallstackIds.GetData(), CallstackIds.Num())
```

<a id="sym-1250029"></a>

## Verse::FSamplingProfiler::ProcessSamples::__anon385546050502

Source/Runtime/CoreUObject/Private/VerseVM/VVMSamplingProfiler.cpp, строка 282 · function

```
uint32 Verse::FSamplingProfiler::ProcessSamples::__anon385546050502(VUniqueString* String)
```

Лямбда AST · строки 282–291

```
282 Захват лямбды — [this]
283 Если (uint32* Result = TracedStringIds.Find(String))
285   Возвращает *Result
287 Операция — UE_TRACE_MINIMAL_LOG(Verse, DeclareString, VerseChannel) << DeclareString.Id(++StringIdCounter) << DeclareString.Name(*String->AsString())
290 Возвращает TracedStringIds.Add(String, StringIdCounter)
```

<a id="sym-1250030"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMScope.cpp, строка 11 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VScope)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250031"></a>

## Verse::VScope::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMScope.cpp, строка 15 · function

```
void Verse::VScope::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 15–19

```
17 Вызывает Visitor.Visit(ParentScope, TEXT("ParentScope"))
18 Вызывает Visitor.Visit(Captures, Captures + NumCaptures, TEXT("Captures"))
```

<a id="sym-1250032"></a>

## Verse::VScope::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMScope.cpp, строка 21 · function

```
void Verse::VScope::SerializeLayout(FAllocationContext Context,VScope * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 21–33

```
23 Объявляет — uint32 NumCaptures = 0;
24 Если (!Visitor.IsLoading())
26   Записывает в NumCaptures значение This->NumCaptures
28 Вызывает Visitor.Visit(NumCaptures, TEXT("NumCaptures"))
29 Если (Visitor.IsLoading())
31   Записывает в This значение &VScope::NewUninitialized(Context, NumCaptures)
```

<a id="sym-1250033"></a>

## Verse::VScope::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMScope.cpp, строка 35 · function

```
void Verse::VScope::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 35–39

```
37 Вызывает Visitor.Visit(ParentScope, TEXT("ParentScope"))
38 Вызывает Visitor.Visit(Captures, Captures + NumCaptures, TEXT("Captures"))
```

<a id="sym-1250034"></a>

## Verse::FSession::GetSession

Source/Runtime/CoreUObject/Private/VerseVM/VVMSession.cpp, строка 14 · function

```
FSession & Verse::FSession::GetSession()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static TNeverDestroyed<FSession> Session;
17 Возвращает Session.Get()
```

<a id="sym-1250035"></a>

## Verse::FSession::ResetWeakMaps

Source/Runtime/CoreUObject/Private/VerseVM/VVMSession.cpp, строка 23 · function

```
void Verse::FSession::ResetWeakMaps()
```

AST с фрагментами · строки 23–48

```
25 Вызывает SessionMapReferences.RemoveAllSwap([](auto&& Arg) { return !Arg.Value.IsValid(); })
26 Перебор — for (auto& MapReference : SessionMapReferences)
28   Объявляет — const FMapProperty* Property = MapReference.Key;
29   Объявляет — UObject* Container = MapReference.Value.Get();
30   Вызывает check(Container)
31   Вызывает Property->DestroyValue_InContainer(Container)
32   Вызывает Property->InitializeValue_InContainer(Container)
34 Ветка препроцессора — #if WITH_VERSE_VM
35   Объявляет — FRunningContext Context = FRunningContextPromise();
36   Фрагмент с неоднозначным синтаксисом — AutoRTFM::Open([this, Context] AUTORTFM_DISABLE
37   Объявляет — UE::TUniqueLock Lock(CensusMutex);
38   Перебор — for (TWeakBarrier<VRef>& MapReference : SessionMapVRefs)
40     Если (VRef* Ref = MapReference.Get(Context))
43       Вызывает Ref->Set(Context, VMapBase::New<VMutableMap>(Context))
46   Фрагмент с неоднозначным синтаксисом — )
46   Операция — ;
```

<a id="sym-1250036"></a>

## Verse::FSession::ResetWeakMaps::__anonbd3c1aeb0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMSession.cpp, строка 25 · function

```
Verse::FSession::ResetWeakMaps::__anonbd3c1aeb0102(auto&& Arg)
```

Лямбда AST · строки 25–25

```
25 Захват лямбды — []
25 Возвращает !Arg.Value.IsValid()
```

<a id="sym-1250037"></a>

## Verse::FSession::AddSessionMap

Source/Runtime/CoreUObject/Private/VerseVM/VVMSession.cpp, строка 50 · function

```
void Verse::FSession::AddSessionMap(const FMapProperty * Property,UObject * Container)
```

Передаёт управление SessionMapReferences.Emplace с аргументами Property, Container. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает SessionMapReferences.Emplace(Property, Container)
```

<a id="sym-1250038"></a>

## Verse::FSession::AddSessionMap

Source/Runtime/CoreUObject/Private/VerseVM/VVMSession.cpp, строка 56 · function

```
void Verse::FSession::AddSessionMap(FRunningContext Context,VRef & SessionMap)
```

AST · строки 56–60

```
58 Объявляет — UE::TUniqueLock Lock(CensusMutex);
59 Вызывает SessionMapVRefs.Emplace(TWeakBarrier<VRef>(SessionMap))
```

<a id="sym-1250039"></a>

## Verse::FSession::ConductCensus

Source/Runtime/CoreUObject/Private/VerseVM/VVMSession.cpp, строка 62 · function

```
void Verse::FSession::ConductCensus()
```

AST · строки 62–72

```
64 Объявляет — UE::TUniqueLock Lock(CensusMutex);
65 Цикл — for (TArray<TWeakBarrier<VRef>>::TIterator Iter = SessionMapVRefs.CreateIterator(); Iter; ++Iter)
67   Если (Iter->ClearWeakDuringCensus())
69     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1250040"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMShape.cpp, строка 15 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VShape)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250041"></a>

## Verse::VShape::VShape

Source/Runtime/CoreUObject/Private/VerseVM/VVMShape.cpp, строка 18 · function

```
Verse::VShape::VShape(FAllocationContext Context,FieldsMap && InFields)
```

AST · строки 18–48

```
19 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context)) , Fields(MoveTemp(InFields))
24 Объявляет — uint64 CurrentIndex = 0;
25 Перебор — for (auto& Pair : Fields)
27   Выбор ветви — switch (Pair.Value.Type)
29     Ветка EFieldType::Offset
30       Записывает в Pair.Value.Index значение CurrentIndex++
31       Выходит из ближайшего цикла или switch — break;
32     Ветка EFieldType::Constant
34       Если (!bHasAccessors && Pair.Value.Value.Get().IsCellOfType<VAccessor>())
36         Записывает в bHasAccessors значение true
38       Выходит из ближайшего цикла или switch — break;
40     Ветка EFieldType::FProperty
41     Ветка EFieldType::FPropertyVar
42     Ветка EFieldType::FVerseProperty
43     Ветка default
44       Выходит из ближайшего цикла или switch — break;
47 Записывает в NumIndexedFields значение CurrentIndex
```

<a id="sym-1250042"></a>

## Verse::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMShape.cpp, строка 51 · function

```
void Verse::Visit(TVisitor & Visitor,VShape::VEntry & Value)
```

AST · строки 51–64

```
53 Выбор ветви — switch (Value.Type)
55   Ветка EFieldType::Offset
56   Ветка EFieldType::FProperty
57   Ветка EFieldType::FPropertyVar
58   Ветка EFieldType::FVerseProperty
59     Выходит из ближайшего цикла или switch — break;
60   Ветка EFieldType::Constant
61     Вызывает Visitor.Visit(Value.Value, TEXT("Value"))
62     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1250043"></a>

## Verse::VShape::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMShape.cpp, строка 67 · function

```
void Verse::VShape::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 67–70

```
69 Вызывает Visitor.Visit(Fields, TEXT("Fields"))
```

<a id="sym-1250044"></a>

## Verse::VShape::New

Source/Runtime/CoreUObject/Private/VerseVM/VVMShape.cpp, строка 72 · function

```
VShape * Verse::VShape::New(FAllocationContext Context,FieldsMap && InFields)
```

AST · строки 72–77

```
76 Возвращает new (Context.Allocate(FHeap::DestructorSpace, sizeof(VShape))) VShape(Context, MoveTemp(InFields))
```

<a id="sym-1250045"></a>

## Verse::VShape::CopyToMeltedShape

Source/Runtime/CoreUObject/Private/VerseVM/VVMShape.cpp, строка 79 · function

```
VShape & Verse::VShape::CopyToMeltedShape(FAllocationContext Context)
```

Границы Ctags · строки 79–90

```
81 Объявляет — FieldsMap NewFields;
82 Вызывает NewFields.Reserve(Fields.Num())
83 Цикл — for (auto It = Fields.CreateIterator(); It; ++It)
85   Вызывает V_DIE_IF(It->Value.IsProperty())
87   Вызывает NewFields.Add(It->Key, VEntry::Offset())
89 Возвращает *VShape::New(Context, MoveTemp(NewFields))
```

<a id="sym-1250046"></a>

## Verse::FStoppedWorld::FStoppedWorld

Source/Runtime/CoreUObject/Private/VerseVM/VVMStoppedWorld.cpp, строка 11 · function

```
Verse::FStoppedWorld::FStoppedWorld(FStoppedWorld && Other)
```

AST · строки 11–17

```
12 Инициализирует — : Contexts(MoveTemp(Other.Contexts)) , bHoldingStoppedWorldMutex(Other.bHoldingStoppedWorldMutex)
15 Вызывает V_DIE_UNLESS(Other.Contexts.IsEmpty())
16 Записывает в Other.bHoldingStoppedWorldMutex значение false
```

<a id="sym-1250047"></a>

## Verse::FStoppedWorld::operator =

Source/Runtime/CoreUObject/Private/VerseVM/VVMStoppedWorld.cpp, строка 19 · function

```
FStoppedWorld & Verse::FStoppedWorld::operator =(FStoppedWorld && Other)
```

Границы Ctags · строки 19–31

```
21 Вызывает V_DIE_UNLESS(Contexts.IsEmpty())
22 Вызывает V_DIE_IF(bHoldingStoppedWorldMutex)
24 Записывает в Contexts значение MoveTemp(Other.Contexts)
25 Записывает в bHoldingStoppedWorldMutex значение Other.bHoldingStoppedWorldMutex
27 Вызывает V_DIE_UNLESS(Other.Contexts.IsEmpty())
28 Записывает в Other.bHoldingStoppedWorldMutex значение false
30 Возвращает *this
```

<a id="sym-1250048"></a>

## Verse::FStoppedWorld::CancelStop

Source/Runtime/CoreUObject/Private/VerseVM/VVMStoppedWorld.cpp, строка 33 · function

```
void Verse::FStoppedWorld::CancelStop()
```

AST · строки 33–49

```
35 Если (bHoldingStoppedWorldMutex)
37   Перебор — for (FAccessContext Context : Contexts)
39     Вызывает Context.GetImpl()->CancelStop()
41   Вызывает FContextImpl::StoppedWorldMutex.Unlock()
42   Вызывает Contexts.Empty()
43   Записывает в bHoldingStoppedWorldMutex значение false
45 Иначе
47   Вызывает V_DIE_UNLESS(Contexts.IsEmpty())
```

<a id="sym-1250049"></a>

## Verse::FStoppedWorld::~FStoppedWorld

Source/Runtime/CoreUObject/Private/VerseVM/VVMStoppedWorld.cpp, строка 51 · function

```
Verse::FStoppedWorld::~FStoppedWorld()
```

AST · строки 51–55

```
53 Вызывает V_DIE_UNLESS(Contexts.IsEmpty())
54 Вызывает V_DIE_IF(bHoldingStoppedWorldMutex)
```

<a id="sym-1250050"></a>

## Verse::FStrongCellRegistry::~FStrongCellRegistry

Source/Runtime/CoreUObject/Private/VerseVM/VVMStrongCellRegistry.cpp, строка 12 · function

```
Verse::FStrongCellRegistry::~FStrongCellRegistry()
```

AST · строки 12–16

```
15 Вызывает V_DIE_UNLESS(Registry.IsEmpty())
```

<a id="sym-1250051"></a>

## Verse::FStrongCellRegistry::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStrongCellRegistry.cpp, строка 18 · function

```
void Verse::FStrongCellRegistry::Visit(FMarkStackVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает VisitImpl(Visitor)
```

<a id="sym-1250052"></a>

## Verse::FStrongCellRegistry::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStrongCellRegistry.cpp, строка 23 · function

```
void Verse::FStrongCellRegistry::Visit(FAbstractVisitor & Visitor)
```

Передаёт управление VisitImpl с аргументами Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает VisitImpl(Visitor)
```

<a id="sym-1250053"></a>

## Verse::FStrongCellRegistry::VisitImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMStrongCellRegistry.cpp, строка 29 · function

```
void Verse::FStrongCellRegistry::VisitImpl(VisitorType & Visitor)
```

AST · строки 29–36

```
31 Объявляет — UE::TUniqueLock Lock(Mutex);
32 Цикл — for (auto It = Registry.CreateIterator(); It; ++It)
34   Вызывает Visitor.VisitNonNull(It->Key, TEXT("Cell"))
```

<a id="sym-1250054"></a>

## Verse::FStrongCellRegistry::AddInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMStrongCellRegistry.cpp, строка 38 · function

```
void Verse::FStrongCellRegistry::AddInternal(FAccessContext Context,VCell * Cell)
```

AST · строки 38–42

```
40 Объявляет — UE::TScopeLock Lock(Mutex);
41 Вызывает Registry.Add(TWriteBarrier<VCell>(Context, Cell).Get(), 1)
```

<a id="sym-1250055"></a>

## Verse::FStrongCellRegistry::RemoveInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMStrongCellRegistry.cpp, строка 44 · function

```
void Verse::FStrongCellRegistry::RemoveInternal(FSetElementId Id)
```

AST · строки 44–48

```
46 Объявляет — UE::TScopeLock Lock(Mutex);
47 Вызывает Registry.Remove(Id)
```

<a id="sym-1250056"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 22 · function

```
void Verse::FStructuredArchiveVisitor::Visit(VCell * & Value,const TCHAR * ElementName)
```

AST · строки 22–25

```
24 Операция — Slot(ElementName) << Value
```

<a id="sym-1250057"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 27 · function

```
void Verse::FStructuredArchiveVisitor::Visit(UObject * & Value,const TCHAR * ElementName)
```

AST · строки 27–30

```
29 Операция — Slot(ElementName) << Value
```

<a id="sym-1250058"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 32 · function

```
void Verse::FStructuredArchiveVisitor::Visit(VValue & Value,const TCHAR * ElementName)
```

AST · строки 32–45

```
34 Объявляет — FStructuredArchiveRecord Record = Slot(ElementName).EnterRecord();
36 Если (IsLoading())
38   Объявляет — EEncodedType EncodedType = ReadElementType(Record);
39   Записывает в Value значение ReadValueBody(Record, EncodedType)
41 Иначе
43   Вызывает WriteValueBody(Record, Value)
```

<a id="sym-1250059"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 47 · function

```
void Verse::FStructuredArchiveVisitor::Visit(VInt & Value,const TCHAR * ElementName)
```

AST · строки 47–50

```
49 Вызывает Visit(static_cast<VValue&>(Value), ElementName)
```

<a id="sym-1250060"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 52 · function

```
void Verse::FStructuredArchiveVisitor::Visit(bool & Value,const TCHAR * ElementName)
```

AST · строки 52–55

```
54 Операция — Slot(ElementName) << Value
```

<a id="sym-1250061"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 57 · function

```
void Verse::FStructuredArchiveVisitor::Visit(uint8 & Value,const TCHAR * ElementName)
```

AST · строки 57–60

```
59 Операция — Slot(ElementName) << Value
```

<a id="sym-1250062"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 62 · function

```
void Verse::FStructuredArchiveVisitor::Visit(uint16 & Value,const TCHAR * ElementName)
```

AST · строки 62–65

```
64 Операция — Slot(ElementName) << Value
```

<a id="sym-1250063"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 67 · function

```
void Verse::FStructuredArchiveVisitor::Visit(int32 & Value,const TCHAR * ElementName)
```

AST · строки 67–70

```
69 Операция — Slot(ElementName) << Value
```

<a id="sym-1250064"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 72 · function

```
void Verse::FStructuredArchiveVisitor::Visit(uint32 & Value,const TCHAR * ElementName)
```

AST · строки 72–75

```
74 Операция — Slot(ElementName) << Value
```

<a id="sym-1250065"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 77 · function

```
void Verse::FStructuredArchiveVisitor::Visit(double & Value,const TCHAR * ElementName)
```

AST · строки 77–80

```
79 Операция — Slot(ElementName) << Value
```

<a id="sym-1250066"></a>

## Verse::FStructuredArchiveVisitor::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 82 · function

```
void Verse::FStructuredArchiveVisitor::Visit(FUtf8String & Value,const TCHAR * ElementName)
```

AST · строки 82–85

```
84 Операция — Slot(ElementName) << Value
```

<a id="sym-1250067"></a>

## Verse::FStructuredArchiveVisitor::VisitBulkData

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 87 · function

```
void Verse::FStructuredArchiveVisitor::VisitBulkData(void * Data,uint64 DataSize,const TCHAR * ElementName)
```

AST · строки 87–90

```
89 Вызывает Slot(ElementName).Serialize(Data, DataSize)
```

<a id="sym-1250068"></a>

## Verse::FStructuredArchiveVisitor::EncodedTypeNames

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 92 · function

```
const TArray<FName,TFixedAllocator<uint32 (FStructuredArchiveVisitor::EEncodedType::Count)>> & Verse::FStructuredArchiveVisitor::EncodedTypeNames()
```

Границы Ctags · строки 92–105

```
94 Объявляет — static TArray<FName, TFixedAllocator<uint32(EEncodedType::Count)>> Names{ FName("None"), FName("Cell"), FName("TransparentRef"), FName("Object"), FName("Char"), FName("Char32"), FName("Float"), FName("Int"), };
104 Возвращает Names
```

<a id="sym-1250069"></a>

## Verse::FStructuredArchiveVisitor::WriteElementType

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 107 · function

```
void Verse::FStructuredArchiveVisitor::WriteElementType(FStructuredArchiveRecord Record,EEncodedType EncodedType)
```

AST · строки 107–119

```
109 Если (Archive.IsTextFormat())
111   Объявляет — FName TypeName = EncodedTypeNames()[uint32(EncodedType)];
112   Операция — Record.EnterField(TEXT("Type")) << TypeName
114 Иначе
116   Объявляет — uint8 ScratchType = static_cast<uint8>(EncodedType);
117   Операция — Record.EnterField(TEXT("Type")) << ScratchType
```

<a id="sym-1250070"></a>

## Verse::FStructuredArchiveVisitor::ReadElementType

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 121 · function

```
FStructuredArchiveVisitor::EEncodedType Verse::FStructuredArchiveVisitor::ReadElementType(FStructuredArchiveRecord Record)
```

AST · строки 121–139

```
123 Объявляет — EEncodedType EncodedType = EEncodedType::None;
124 Если (Archive.IsTextFormat())
126   Объявляет — FName TypeName;
127   Операция — Record.EnterField(TEXT("Type")) << TypeName
129   Записывает в EncodedType значение EEncodedType(EncodedTypeNames().Find(TypeName))
131 Иначе
133   Объявляет — uint8 ScratchType;
134   Операция — Record.EnterField(TEXT("Type")) << ScratchType
136   Записывает в EncodedType значение EEncodedType(ScratchType)
138 Возвращает EncodedType
```

<a id="sym-1250071"></a>

## Verse::FStructuredArchiveVisitor::WriteValueBody

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 141 · function

```
void Verse::FStructuredArchiveVisitor::WriteValueBody(FStructuredArchiveRecord Record,VValue & InValue,bool bAllowBatch)
```

AST с фрагментами · строки 141–228

```
143 Записывает в InValue значение InValue.Follow()
144 Вызывает V_DIE_IF_MSG(InValue.IsPlaceholder(), "Unfollowable placeholder: 0x%" PRIxPTR, InValue.GetEncodedBits())
146 Если (InValue.IsUninitialized())
148   Вызывает WriteElementType(Record, EEncodedType::None)
149   Если (IsModifying())
151     Записывает в InValue значение VValue()
154 Иначе
154   Если (VCell* Ref = InValue.ExtractTransparentRef())
159     Вызывает WriteElementType(Record, EEncodedType::TransparentRef)
160     Операция — Record.EnterField(TEXT("Value")) << Ref
161     Если (IsModifying())
163       Записывает в InValue значение VValue(*Ref)
166   Иначе
166     Если (VCell* Cell = InValue.ExtractCell())
168       Вызывает WriteElementType(Record, EEncodedType::Cell)
169       Операция — Record.EnterField(TEXT("Value")) << Cell
170       Если (IsModifying())
172         Записывает в InValue значение VValue(*Cell)
175     Иначе
175       Если (UObject* Object = InValue.ExtractUObject())
177         Вызывает WriteElementType(Record, EEncodedType::Object)
178         Операция — Record.EnterField(TEXT("Value")) << Object
179         Если (IsModifying())
181           Записывает в InValue значение VValue(Object)
184       Иначе
184         Если (InValue.IsChar())
186           Объявляет — uint8 Char = InValue.AsChar();
187           Вызывает WriteElementType(Record, EEncodedType::Char)
188           Операция — Record.EnterField(TEXT("Value")) << Char
189           Если (IsModifying())
191             Записывает в InValue значение VValue::Char(Char)
194         Иначе
194           Если (InValue.IsChar32())
196             Объявляет — uint32 Char32 = InValue.AsChar32();
197             Вызывает WriteElementType(Record, EEncodedType::Char32)
198             Операция — Record.EnterField(TEXT("Value")) << Char32
199             Если (IsModifying())
201               Записывает в InValue значение VValue::Char32(Char32)
204           Иначе
204             Если (InValue.IsFloat())
206               Объявляет — double Double = InValue.AsFloat().AsDouble();
207               Вызывает WriteElementType(Record, EEncodedType::Float)
208               Операция — Record.EnterField(TEXT("Value")) << Double
209               Если (IsModifying())
211                 Записывает в InValue значение VValue(VFloat(Double))
214             Иначе
214               Если (InValue.IsInt32())
216                 Объявляет — int32 Int = InValue.AsInt32();
217                 Вызывает WriteElementType(Record, EEncodedType::Int)
218                 Операция — Record.EnterField(TEXT("Value")) << Int
219                 Если (IsModifying())
221                   Записывает в InValue значение VValue::FromInt32(Int)
224               Иначе
226                 Вызывает V_DIE("Unexpected Verse value encoding: 0x%" PRIxPTR, InValue.GetEncodedBits())
```

<a id="sym-1250072"></a>

## Verse::FStructuredArchiveVisitor::ReadValueBody

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 230 · function

```
VValue Verse::FStructuredArchiveVisitor::ReadValueBody(FStructuredArchiveRecord Record,EEncodedType EncodedType,bool bAllowBatch)
```

AST · строки 230–289

```
232 Выбор ветви — switch (EncodedType)
234   Ветка EEncodedType::None
235     Возвращает VValue()
237   Ветка EEncodedType::TransparentRef
239     Объявляет — VCell* Cell = nullptr;
240     Операция — Record.EnterField(TEXT("Value")) << Cell
241     Возвращает VValue::TransparentRef(Cell->StaticCast<VRef>())
244   Ветка EEncodedType::Cell
246     Объявляет — VCell* Cell = nullptr;
247     Операция — Record.EnterField(TEXT("Value")) << Cell
248     Возвращает VValue(*Cell)
251   Ветка EEncodedType::Object
253     Объявляет — UObject* Object = nullptr;
254     Операция — Record.EnterField(TEXT("Value")) << Object
255     Возвращает VValue(Object)
258   Ветка EEncodedType::Char
260     Объявляет — uint8 Char;
261     Операция — Record.EnterField(TEXT("Value")) << Char
262     Возвращает VValue::Char(Char)
265   Ветка EEncodedType::Char32
267     Объявляет — uint32 Char32;
268     Операция — Record.EnterField(TEXT("Value")) << Char32
269     Возвращает VValue::Char32(Char32)
272   Ветка EEncodedType::Float
274     Объявляет — double Double;
275     Операция — Record.EnterField(TEXT("Value")) << Double
276     Возвращает VValue(VFloat(Double))
279   Ветка EEncodedType::Int
281     Объявляет — int32 Int;
282     Операция — Record.EnterField(TEXT("Value")) << Int
283     Возвращает VValue::FromInt32(Int)
286   Ветка default
287     Вызывает V_DIE("Unexpected encoded type %u", static_cast<uint8>(EncodedType))
```

<a id="sym-1250073"></a>

## Verse::FStructuredArchiveVisitor::Slot

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 291 · function

```
FStructuredArchiveSlot Verse::FStructuredArchiveVisitor::Slot(const TCHAR * ElementName)
```

AST · строки 291–305

```
293 Возвращает ::Visit( FOverloaded{ [this](FStructuredArchiveSlot& Slot) { return Slot; }, [this, ElementName](FStructuredArchiveRecord& Slot) { return Slot.EnterField(ElementName); }, [this](FStructuredArchiveStream& Slot) { return Slot.EnterElement(); }}, CurrentSlot)
```

<a id="sym-1250074"></a>

## Verse::FStructuredArchiveVisitor::Slot::__anon0c0667ae0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 295 · function

```
Verse::FStructuredArchiveVisitor::Slot::__anon0c0667ae0102(FStructuredArchiveSlot& Slot)
```

Лямбда AST · строки 295–297

```
295 Захват лямбды — [this]
296 Возвращает Slot
```

<a id="sym-1250075"></a>

## Verse::FStructuredArchiveVisitor::Slot::__anon0c0667ae0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 298 · function

```
Verse::FStructuredArchiveVisitor::Slot::__anon0c0667ae0202(FStructuredArchiveRecord& Slot)
```

Лямбда AST · строки 298–300

```
298 Захват лямбды — [this, ElementName]
299 Возвращает Slot.EnterField(ElementName)
```

<a id="sym-1250076"></a>

## Verse::FStructuredArchiveVisitor::Slot::__anon0c0667ae0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMStructuredArchiveVisitor.cpp, строка 301 · function

```
Verse::FStructuredArchiveVisitor::Slot::__anon0c0667ae0302(FStructuredArchiveStream& Slot)
```

Лямбда AST · строки 301–303

```
301 Захват лямбды — [this]
302 Возвращает Slot.EnterElement()
```

<a id="sym-1250077"></a>

## Verse::FSubspace::Create

Source/Runtime/CoreUObject/Private/VerseVM/VVMSubspace.cpp, строка 10 · function

```
FSubspace * Verse::FSubspace::Create(size_t MinAlign,size_t ReservationSize,size_t ReservationAlignment)
```

AST · строки 10–13

```
12 Возвращает reinterpret_cast<FSubspace*>(verse_heap_create(MinAlign, ReservationSize, ReservationAlignment))
```

<a id="sym-1250078"></a>

## Verse::FSubspace::GetBase

Source/Runtime/CoreUObject/Private/VerseVM/VVMSubspace.cpp, строка 15 · function

```
std::byte * Verse::FSubspace::GetBase() const
```

AST · строки 15–18

```
17 Возвращает static_cast<std::byte*>(verse_heap_get_base(const_cast<pas_heap*>(reinterpret_cast<const pas_heap*>(this))))
```

<a id="sym-1250079"></a>

## Verse::FSubspace::TryAllocate

Source/Runtime/CoreUObject/Private/VerseVM/VVMSubspace.cpp, строка 20 · function

```
std::byte * Verse::FSubspace::TryAllocate(size_t Size)
```

AST · строки 20–23

```
22 Возвращает static_cast<std::byte*>(verse_heap_try_allocate(reinterpret_cast<pas_heap*>(this), Size))
```

<a id="sym-1250080"></a>

## Verse::FSubspace::TryAllocate

Source/Runtime/CoreUObject/Private/VerseVM/VVMSubspace.cpp, строка 25 · function

```
std::byte * Verse::FSubspace::TryAllocate(size_t Size,size_t Alignment)
```

AST · строки 25–28

```
27 Возвращает static_cast<std::byte*>(verse_heap_try_allocate_with_alignment(reinterpret_cast<pas_heap*>(this), Size, Alignment))
```

<a id="sym-1250081"></a>

## Verse::FSubspace::Allocate

Source/Runtime/CoreUObject/Private/VerseVM/VVMSubspace.cpp, строка 30 · function

```
std::byte * Verse::FSubspace::Allocate(size_t Size)
```

AST · строки 30–33

```
32 Возвращает static_cast<std::byte*>(verse_heap_allocate(reinterpret_cast<pas_heap*>(this), Size))
```

<a id="sym-1250082"></a>

## Verse::FSubspace::Allocate

Source/Runtime/CoreUObject/Private/VerseVM/VVMSubspace.cpp, строка 35 · function

```
std::byte * Verse::FSubspace::Allocate(size_t Size,size_t Alignment)
```

AST · строки 35–38

```
37 Возвращает static_cast<std::byte*>(verse_heap_allocate_with_alignment(reinterpret_cast<pas_heap*>(this), Size, Alignment))
```

<a id="sym-1250083"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 19 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VSuspension)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250084"></a>

## Verse::VSuspension::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 22 · function

```
void Verse::VSuspension::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 22–32

```
24 Вызывает Visitor.Visit(FailureContext, TEXT("FailureContext"))
25 Вызывает Visitor.Visit(Task, TEXT("Task"))
26 Вызывает Visitor.Visit(Next, TEXT("Next"))
28 Ветка препроцессора — #if WITH_EDITORONLY_DATA
29   Вызывает Visitor.Visit(CurrentPackage, TEXT("CurrentPackage"))
31 Вызывает Visitor.Visit(CurrentOuter, TEXT("CurrentOuter"))
```

<a id="sym-1250085"></a>

## Verse::VSuspension::VSuspension

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 34 · function

```
Verse::VSuspension::VSuspension(FAllocationContext Context,VEmergentType * EmergentType,VFailureContext * FailureContext,VTask * Task)
```

AST · строки 34–44

```
35 Инициализирует — : VCell(Context, EmergentType) , FailureContext(Context, FailureContext) , Task(Context, Task) #if WITH_EDITORONLY_DATA , CurrentPackage(Context, Context.GetCurrentPackage()) #endif , CurrentOuter(Context, FInstantiationScope::Context.Outer) , CurrentFlags(FInstantiationScope::Context.Flags)
43 Пустое тело функции.
```

<a id="sym-1250086"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 46 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VBytecodeSuspension)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250087"></a>

## Verse::VBytecodeSuspension::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 50 · function

```
void Verse::VBytecodeSuspension::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 50–58

```
52 Вызывает Visitor.Visit(Procedure, TEXT("Procedure"))
53 Вызывает CaptureSwitch([&Visitor](auto& Captures) { Captures.ForEachOperand([&Visitor](EOperandRole, auto& Value, const TCHAR* Name) { Visitor.Visit(Value, Name); }); })
```

<a id="sym-1250088"></a>

## Verse::VBytecodeSuspension::VisitReferencesImpl::__anonea5edc3e0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 53 · function

```
Verse::VBytecodeSuspension::VisitReferencesImpl::__anonea5edc3e0102(auto& Captures)
```

Лямбда AST · строки 53–57

```
53 Захват лямбды — [&Visitor]
54 Вызывает Captures.ForEachOperand([&Visitor](EOperandRole, auto& Value, const TCHAR* Name) { Visitor.Visit(Value, Name); })
```

<a id="sym-1250089"></a>

## Verse::VBytecodeSuspension::VisitReferencesImpl::__anonea5edc3e0102::__anonea5edc3e0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 54 · function

```
Verse::VBytecodeSuspension::VisitReferencesImpl::__anonea5edc3e0102::__anonea5edc3e0202(EOperandRole, auto& Value, const TCHAR* Name)
```

Лямбда AST · строки 54–56

```
54 Захват лямбды — [&Visitor]
55 Вызывает Visitor.Visit(Value, Name)
```

<a id="sym-1250090"></a>

## Verse::DestroyCaptures

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 61 · function

```
void Verse::DestroyCaptures(Captures & TheCaptures)
```

AST · строки 61–64

```
63 Вызывает TheCaptures.~Captures()
```

<a id="sym-1250091"></a>

## Verse::VBytecodeSuspension::~VBytecodeSuspension

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 66 · function

```
Verse::VBytecodeSuspension::~VBytecodeSuspension()
```

AST · строки 66–71

```
68 Вызывает CaptureSwitch([](auto& Captures) { DestroyCaptures(Captures); })
```

<a id="sym-1250092"></a>

## Verse::VBytecodeSuspension::~VBytecodeSuspension::__anonea5edc3e0302

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 68 · function

```
Verse::VBytecodeSuspension::~VBytecodeSuspension::__anonea5edc3e0302(auto& Captures)
```

Лямбда AST · строки 68–70

```
68 Захват лямбды — []
69 Вызывает DestroyCaptures(Captures)
```

<a id="sym-1250093"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 73 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VLambdaSuspension)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250094"></a>

## Verse::VLambdaSuspension::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMSuspension.cpp, строка 77 · function

```
void Verse::VLambdaSuspension::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 77–80

```
79 Вызывает Visitor.Visit(Args(), NumValues, TEXT("Values"))
```

<a id="sym-1250095"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 23 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VTask)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250096"></a>

## Verse::VTask::VTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 26 · function

```
Verse::VTask::VTask(FAllocationContext Context,VEmergentType & TaskEmergentType,FOp * YieldPC,VFrame * YieldFrame,VTask * YieldTask,VTask * Parent,VFrame * InRootFrame)
```

AST · строки 26–35

```
27 Инициализирует — : VValueObject(Context, TaskEmergentType) , TIntrusiveTree(Context, Parent, EWriteMode::Transactional) , ResumeSlot(Context, nullptr) , YieldPC(YieldPC) , YieldFrame(Context, YieldFrame) , YieldTask(Context, YieldTask) , RootFrame(Context, InRootFrame)
34 Пустое тело функции.
```

<a id="sym-1250097"></a>

## Verse::VTask::AddToTaskGroup

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 37 · function

```
void Verse::VTask::AddToTaskGroup(FAllocationContext Context)
```

AST · строки 37–46

```
39 Если (VTaskGroup* ActiveTaskGroup = Context.CurrentTaskGroup())
41   Если (ActiveTaskGroup->AddTaskTransactionally(Context, *this))
43     Вызывает TaskGroup.SetTransactionally(Context, *ActiveTaskGroup)
```

<a id="sym-1250098"></a>

## Verse::VTask::RemoveFromTaskGroup

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 48 · function

```
bool Verse::VTask::RemoveFromTaskGroup(FAllocationContext Context)
```

AST · строки 48–57

```
50 Объявляет — bool bDidRemove = false;
51 Если (TaskGroup)
53   Записывает в bDidRemove значение TaskGroup->RemoveTaskTransactionally(Context, *this)
54   Вызывает TaskGroup.ResetTransactionally()
56 Возвращает bDidRemove
```

<a id="sym-1250099"></a>

## Verse::VTask::BindStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 59 · function

```
void Verse::VTask::BindStruct(FAllocationContext Context,VClass & TaskClass)
```

AST · строки 59–83

```
61 Объявляет — Verse::VPackage* VerseNativePackage = &TaskClass.GetPackage();
63 Объявляет — const FUtf8StringView VerseModulePath = "/Verse.org/Concurrency";
64 Объявляет — const FUtf8StringView VerseScopeName = "task";
66 Объявляет — TUtf8StringBuilder<32> VerseScopePath;
67 Операция — VerseScopePath << VerseModulePath << "/" << VerseScopeName
69 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Active", &VTask::ActiveImpl)
70 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Completed", &VTask::CompletedImpl)
71 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Canceling", &VTask::CancelingImpl)
72 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Canceled", &VTask::CanceledImpl)
73 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Unsettled", &VTask::UnsettledImpl)
74 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Settled", &VTask::SettledImpl)
75 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Uninterrupted", &VTask::UninterruptedImpl)
76 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "(/Verse.org/Concurrency/task:)Interrupted", &VTask::InterruptedImpl)
78 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "Await", &VTask::AwaitImpl)
79 Вызывает Verse::VNativeProcedure::SetThunk(VerseNativePackage, VerseScopePath, "Cancel", &VTask::CancelImpl)
81 Объявляет — VEmergentType& NewEmergentType = TaskClass.GetOrCreateEmergentTypeForVObject(Context, &VTask::StaticCppClassInfo, TaskClass.GetArchetype());
82 Вызывает VTask::EmergentType.Set(Context, &NewEmergentType)
```

<a id="sym-1250100"></a>

## Verse::VTask::BindStructTrivial

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 85 · function

```
void Verse::VTask::BindStructTrivial(FAllocationContext Context)
```

AST · строки 85–90

```
87 Объявляет — VEmergentType* NewEmergentType = VEmergentType::New(Context, VTrivialType::Singleton.Get(), &VTask::StaticCppClassInfo);
88 Вызывает NewEmergentType->Shape.Set(Context, VShape::New(Context, {}))
89 Вызывает VTask::EmergentType.Set(Context, NewEmergentType)
```

<a id="sym-1250101"></a>

## Verse::VTask::ActiveImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 92 · function

```
FOpResult Verse::VTask::ActiveImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 92–99

```
94 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
95 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
97 Вызывает V_FAIL_UNLESS(Self->Active())
98 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250102"></a>

## Verse::VTask::CompletedImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 101 · function

```
FOpResult Verse::VTask::CompletedImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 101–108

```
103 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
104 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
106 Вызывает V_FAIL_UNLESS(Self->Completed())
107 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250103"></a>

## Verse::VTask::CancelingImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 110 · function

```
FOpResult Verse::VTask::CancelingImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 110–117

```
112 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
113 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
115 Вызывает V_FAIL_UNLESS(EPhase::CancelStarted <= Self->Phase && Self->Phase < EPhase::Canceled)
116 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250104"></a>

## Verse::VTask::CanceledImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 119 · function

```
FOpResult Verse::VTask::CanceledImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 119–126

```
121 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
122 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
124 Вызывает V_FAIL_UNLESS(Self->Phase == EPhase::Canceled)
125 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250105"></a>

## Verse::VTask::UnsettledImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 128 · function

```
FOpResult Verse::VTask::UnsettledImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 128–135

```
130 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
131 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
133 Вызывает V_FAIL_UNLESS(Self->Phase < EPhase::Canceled && !Self->Result)
134 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250106"></a>

## Verse::VTask::SettledImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 137 · function

```
FOpResult Verse::VTask::SettledImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 137–144

```
139 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
140 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
142 Вызывает V_FAIL_UNLESS(Self->Phase == EPhase::Canceled || Self->Result)
143 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250107"></a>

## Verse::VTask::UninterruptedImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 146 · function

```
FOpResult Verse::VTask::UninterruptedImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 146–153

```
148 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
149 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
151 Вызывает V_FAIL_UNLESS(Self->Phase == EPhase::Active)
152 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250108"></a>

## Verse::VTask::InterruptedImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 155 · function

```
FOpResult Verse::VTask::InterruptedImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 155–162

```
157 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
158 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
160 Вызывает V_FAIL_UNLESS(Self->Phase != EPhase::Active)
161 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250109"></a>

## Verse::VTask::AwaitImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 164 · function

```
FOpResult Verse::VTask::AwaitImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 164–182

```
166 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
167 Объявляет — VTask* Self = &Scope.StaticCast<VTask>();
169 Если (!Self->Result)
171   Объявляет — VTask* Task = Context.NativeFrame()->Task;
173   Вызывает Task->Park(Context, Self->LastAwait)
174   Вызывает Task->DeferOpen(Context, [Self](FAllocationContext Context, VTask* Task) { Task->Unpark(Context, Self->LastAwait); })
178   Вызывает V_YIELD()
181 Вызывает V_RETURN(Self->Result.Get())
```

<a id="sym-1250110"></a>

## Verse::VTask::AwaitImpl::__anon5f9920da0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 174 · function

```
Verse::VTask::AwaitImpl::__anon5f9920da0102(FAllocationContext Context, VTask* Task)
```

Лямбда AST · строки 174–176

```
174 Захват лямбды — [Self]
175 Вызывает Task->Unpark(Context, Self->LastAwait)
```

<a id="sym-1250111"></a>

## Verse::VTask::CancelImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 202 · function

```
FOpResult Verse::VTask::CancelImpl(FRunningContext Context,VValue Scope,VNativeProcedure::Args Arguments)
```

AST · строки 202–206

```
204 Вызывает V_DIE_UNLESS(Scope.IsCellOfType<VTask>())
205 Возвращает Scope.StaticCast<VTask>().Cancel(Context)
```

<a id="sym-1250112"></a>

## Verse::VTask::Cancel

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 208 · function

```
FOpResult Verse::VTask::Cancel(FRunningContext Context)
```

AST · строки 208–224

```
210 Если (Phase < EPhase::Canceled && !Result)
212   Если (!RequestCancel(Context))
214     Объявляет — VTask* CurrentTask = Context.NativeFrame()->Task;
215     Вызывает CurrentTask->Park(Context, LastCancel)
216     Вызывает CurrentTask->DeferOpen(Context, [this](FAllocationContext Context, VTask* CurrentTask) { CurrentTask->Unpark(Context, LastCancel); })
219     Вызывает V_YIELD()
221   Вызывает Unwind(Context)
223 Вызывает V_RETURN(GlobalFalse())
```

<a id="sym-1250113"></a>

## Verse::VTask::Cancel::__anon5f9920da0202

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 216 · function

```
Verse::VTask::Cancel::__anon5f9920da0202(FAllocationContext Context, VTask* CurrentTask)
```

Лямбда AST · строки 216–218

```
216 Захват лямбды — [this]
217 Вызывает CurrentTask->Unpark(Context, LastCancel)
```

<a id="sym-1250114"></a>

## Verse::VTask::RequestCancel

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 227 · function

```
bool Verse::VTask::RequestCancel(FRunningContext Context)
```

AST · строки 227–250

```
229 Вызывает V_DIE_UNLESS(Phase < EPhase::Canceled && !Result)
231 Если (Phase < EPhase::CancelRequested)
233   Вызывает SetPhaseTransactionally(EPhase::CancelRequested)
237 Если (bRunning)
239   Возвращает false
243 Если (Phase == EPhase::CancelStarted)
245   Возвращает false
248 Вызывает SetPhaseTransactionally(EPhase::CancelStarted)
249 Возвращает CancelChildren(Context)
```

<a id="sym-1250115"></a>

## Verse::VTask::CancelChildren

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 253 · function

```
bool Verse::VTask::CancelChildren(FRunningContext Context)
```

AST · строки 253–270

```
256 Объявляет — AutoRTFM::TScopedAssign GuardRunning(bRunning, true);
258 Цикл с условием — while (VTask* Child = LastChild.Get())
260   Если (!Child->RequestCancel(Context))
262     Возвращает false
265   Вызывает V_DIE_UNLESS(Child == LastChild.Get())
266   Вызывает Child->Unwind(Context)
269 Возвращает true
```

<a id="sym-1250116"></a>

## Verse::VTask::Terminate

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 272 · function

```
void Verse::VTask::Terminate(FAllocationContext Context)
```

AST · строки 272–286

```
277 Вызывает V_DIE_IF(Parent)
279 Если (TaskGroup)
281   Вызывает TaskGroup->RemoveTask(Context, *this)
282   Вызывает TaskGroup.Reset()
285 Вызывает TerminateRecursively(Context)
```

<a id="sym-1250117"></a>

## Verse::VTask::TerminateRecursively

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 288 · function

```
void Verse::VTask::TerminateRecursively(FAllocationContext Context)
```

AST · строки 288–323

```
290 Вызывает V_DIE_IF(TaskGroup)
292 Записывает в Phase значение EPhase::Canceled
296 Цикл с условием — while (NativeDefers)
298   Объявляет — VTaskNativeHook& Hook = *NativeDefers;
299   Вызывает NativeDefers.Set(Context, Hook.Next.Get())
300   Вызывает Hook.Invoke(Context, this)
302 Вызывает NativeDefers.Reset()
303 Цикл с условием — while (NativeAwaitsHead)
305   Объявляет — VTaskNativeHook& Hook = *NativeAwaitsHead;
306   Вызывает NativeAwaitsHead.Set(Context, Hook.Next.Get())
307   Вызывает Hook.Invoke(Context, this)
309 Вызывает NativeAwaitsTail.Reset()
312 Вызывает ResumeFrame.Reset()
313 Записывает в ResumePC значение nullptr
314 Вызывает YieldFrame.Reset()
315 Записывает в YieldPC значение nullptr
316 Вызывает ResumeSlot.Reset()
317 Вызывает YieldTask.Reset()
319 Цикл — for (VTask* Child = LastChild.Get(); Child; Child = Child->Prev.Get())
321   Вызывает Child->TerminateRecursively(Context)
```

<a id="sym-1250118"></a>

## Verse::VTask::GetNumChildrenRecursively

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 325 · function

```
int64 Verse::VTask::GetNumChildrenRecursively() const
```

AST · строки 325–333

```
327 Объявляет — int64 Num = 0;
328 Цикл — for (VTask* Child = LastChild.Get(); Child; Child = Child->Prev.Get())
330   Обновляет Num операцией += с Child->GetNumChildrenRecursively() + 1
332 Возвращает Num
```

<a id="sym-1250119"></a>

## Verse::VTask::Await

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 335 · function

```
void Verse::VTask::Await(FAllocationContext Context,VTaskNativeHook & Hook)
```

AST · строки 335–353

```
337 Если (Completed())
339   Вызывает Hook.InvokeTransactionally(Context, this)
341 Иначе
343   Если (NativeAwaitsTail)
345     Вызывает NativeAwaitsTail->Next.SetTransactionally(Context, &Hook)
347   Вызывает NativeAwaitsTail.SetTransactionally(Context, &Hook)
348   Если (!NativeAwaitsHead)
350     Вызывает NativeAwaitsHead.SetTransactionally(Context, &Hook)
```

<a id="sym-1250120"></a>

## Verse::VTask::ExecNativeDefer

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 355 · function

```
void Verse::VTask::ExecNativeDefer(FAllocationContext Context)
```

AST · строки 355–363

```
357 Цикл с условием — while (NativeDefers)
359   Объявляет — VTaskNativeHook& Hook = *NativeDefers;
360   Вызывает NativeDefers.SetTransactionally(Context, Hook.Next.Get())
361   Вызывает Hook.InvokeTransactionally(Context, this)
```

<a id="sym-1250121"></a>

## Verse::VTask::ExecNativeAwaits

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 365 · function

```
void Verse::VTask::ExecNativeAwaits(FAllocationContext Context)
```

AST · строки 365–374

```
367 Цикл с условием — while (NativeAwaitsHead)
369   Объявляет — VTaskNativeHook& Hook = *NativeAwaitsHead;
370   Вызывает NativeAwaitsHead.SetTransactionally(Context, Hook.Next.Get())
371   Вызывает Hook.InvokeTransactionally(Context, this)
373 Вызывает NativeAwaitsTail.ResetTransactionally()
```

<a id="sym-1250122"></a>

## Verse::VTask::InitializeGlobals

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 386 · function

```
void Verse::VTask::InitializeGlobals(FAllocationContext Context)
```

AST · строки 386–408

```
388 Объявляет — VUniqueString& FunctionName = VUniqueString::New(Context, "__SpawnReturnImpl__");
389 Объявляет — FOpEmitter Emitter(Context, FunctionName, FunctionName, 0, 0);
393 Вызывает Emitter.DisableRegisterAllocation()
394 Записывает в EndTaskHelper.ResultRegister значение Emitter.AllocateRegister(EmptyLocation())
395 Объявляет — FOpEmitter::FLabel EndTasklabel = Emitter.AllocateLabel();
396 Вызывает Emitter.EnterUnwindRegion(EndTasklabel)
397 Вызывает Emitter.Err(EmptyLocation())
398 Вызывает Emitter.BeginTask(EmptyLocation(), Emitter.NoRegister(), FValueOperand{}, /*bAddToTaskGroup*/ false, EndTasklabel)
399 Вызывает Emitter.Err(EmptyLocation())
400 Вызывает Emitter.NoteUnwind()
401 Вызывает Emitter.LeaveUnwindRegion()
402 Вызывает Emitter.BindLabel(EndTasklabel)
403 Вызывает Emitter.EndTask(EmptyLocation(), Emitter.NoRegister(), Emitter.NoRegister(), EndTaskHelper.ResultRegister, FValueOperand(), FValueOperand())
404 Вызывает Emitter.Return(EmptyLocation(), EndTaskHelper.ResultRegister)
405 Объявляет — VProcedure& EndTaskProcedure = Emitter.MakeProcedure(Context);
406 Записывает в EndTaskHelper.EndTaskPC значение EndTaskProcedure.GetPCForOffset(Emitter.GetOffsetForLabel(EndTasklabel))
407 Вызывает EndTaskHelper.Procedure.Set(Context, &EndTaskProcedure)
```

<a id="sym-1250123"></a>

## Verse::VTask::MakeFrameForSpawn

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 410 · function

```
VTask::FCallerSpec Verse::VTask::MakeFrameForSpawn(FAllocationContext Context)
```

AST с фрагментами · строки 410–419

```
412 Объявляет — COREUOBJECT_API extern FOpErr StopInterpreterSentry;
414 Объявляет — VFrame& EndTaskFrame = VFrame::New(Context, &StopInterpreterSentry, nullptr, nullptr, *EndTaskHelper.Procedure);
415 Возвращает { .PC = EndTaskHelper.EndTaskPC, .Frame = &EndTaskFrame, .ReturnSlot = &EndTaskFrame.Registers[EndTaskHelper.ResultRegister.Index]}
```

<a id="sym-1250124"></a>

## Verse::VTask::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 422 · function

```
void Verse::VTask::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 422–445

```
424 Вызывает TIntrusiveTree<VTask>::VisitReferencesImpl(Visitor)
426 Вызывает Visitor.Visit(TaskGroup, TEXT("TaskGroup"))
428 Вызывает Visitor.Visit(NativeDefers, TEXT("NativeDefers"))
429 Вызывает Visitor.Visit(NativeAwaitsHead, TEXT("NativeAwaitsHead"))
430 Вызывает Visitor.Visit(NativeAwaitsTail, TEXT("NativeAwaitsTail"))
432 Вызывает Visitor.Visit(ResumeFrame, TEXT("ResumeFrame"))
433 Вызывает Visitor.Visit(ResumeSlot, TEXT("ResumeSlot"))
434 Вызывает Visitor.Visit(RootFrame, TEXT("RootFrame"))
436 Вызывает Visitor.Visit(YieldFrame, TEXT("YieldFrame"))
437 Вызывает Visitor.Visit(YieldTask, TEXT("YieldTask"))
439 Вызывает Visitor.Visit(Result, TEXT("Result"))
440 Вызывает Visitor.Visit(LastAwait, TEXT("LastAwait"))
441 Вызывает Visitor.Visit(LastCancel, TEXT("LastCancel"))
443 Вызывает Visitor.Visit(PrevTask, TEXT("PrevTask"))
444 Вызывает Visitor.Visit(NextTask, TEXT("NextTask"))
```

<a id="sym-1250125"></a>

## Verse::VTask::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 447 · function

```
void Verse::VTask::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 447–454

```
450 Если (!IsCellFormat(Format))
452   Вызывает VValueObject::AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth)
```

<a id="sym-1250126"></a>

## Verse::VTask::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 456 · function

```
void Verse::VTask::SerializeLayout(FAllocationContext Context,VTask * & This,FStructuredArchiveVisitor & Visitor)
```

Передаёт управление VCell::SerializeLayout с аргументами Context, This, Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 456–460

```
459 Вызывает VCell::SerializeLayout(Context, This, Visitor)
```

<a id="sym-1250127"></a>

## Verse::VTask::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 462 · function

```
void Verse::VTask::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Передаёт управление VCell::SerializeImpl с аргументами Context, Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 462–466

```
465 Вызывает VCell::SerializeImpl(Context, Visitor)
```

<a id="sym-1250128"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 468 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VSemaphore)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250129"></a>

## Verse::VSemaphore::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTask.cpp, строка 472 · function

```
void Verse::VSemaphore::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 472–475

```
474 Вызывает Visitor.Visit(Await, TEXT("Await"))
```

<a id="sym-1250130"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 15 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VTaskGroup)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250131"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 16 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VTaskGroup)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1250132"></a>

## Verse::VTaskGroup::ConductCensusImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 19 · function

```
void Verse::VTaskGroup::ConductCensusImpl()
```

AST · строки 19–33

```
21 Объявляет — FCellUniqueLock Lock(Mutex);
23 Цикл — for (auto Iter = ActiveTasks.CreateIterator(); Iter; ++Iter)
28   Если (Iter->ClearWeakDuringCensus())
30     Вызывает Iter.RemoveCurrent()
```

<a id="sym-1250133"></a>

## Verse::VTaskGroup::GetNumActive

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 35 · function

```
int64 Verse::VTaskGroup::GetNumActive() const
```

AST · строки 35–48

```
37 Объявляет — FCellUniqueLock Lock(Mutex);
39 Объявляет — int64 Num = 0;
40 Цикл — for (auto Iter = ActiveTasks.CreateConstIterator(); Iter; ++Iter)
42   Если (VTask* RootTask = Iter->Get())
44     Обновляет Num операцией += с RootTask->GetNumChildrenRecursively() + 1
47 Возвращает Num
```

<a id="sym-1250134"></a>

## Verse::VTaskGroup::HasActiveTasks

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 50 · function

```
bool Verse::VTaskGroup::HasActiveTasks() const
```

AST · строки 50–55

```
52 Объявляет — FCellUniqueLock Lock(Mutex);
54 Возвращает !ActiveTasks.IsEmpty()
```

<a id="sym-1250135"></a>

## Verse::VTaskGroup::AddTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 57 · function

```
bool Verse::VTaskGroup::AddTask(FAllocationContext,VTask & Task)
```

AST · строки 57–71

```
61 Если (Task.Parent != nullptr)
63   Возвращает false
66 Объявляет — FCellUniqueLock Lock(Mutex);
68 Вызывает ActiveTasks.Emplace(InPlace, Task)
70 Возвращает true
```

<a id="sym-1250136"></a>

## Verse::VTaskGroup::AddTaskTransactionally

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 73 · function

```
bool Verse::VTaskGroup::AddTaskTransactionally(FAllocationContext,VTask & Task)
```

AST · строки 73–92

```
75 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8465")
79 Если (Task.Parent != nullptr)
81   Возвращает false
84 Объявляет — FCellUniqueLock Lock(Mutex);
86 Объявляет — AutoRTFM::ETransactionStatus ContextStatus = AutoRTFM::Close([this, &Task] { ActiveTasks.Emplace(InPlace, Task); });
89 Вызывает V_DIE_UNLESS(ContextStatus == AutoRTFM::ETransactionStatus::Executing)
91 Возвращает true
```

<a id="sym-1250137"></a>

## Verse::VTaskGroup::AddTaskTransactionally::__anona7896fa70102

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 86 · function

```
Verse::VTaskGroup::AddTaskTransactionally::__anona7896fa70102
```

Лямбда AST · строки 86–88

```
86 Захват лямбды — [this, &Task]
87 Вызывает ActiveTasks.Emplace(InPlace, Task)
```

<a id="sym-1250138"></a>

## Verse::VTaskGroup::RemoveTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 94 · function

```
bool Verse::VTaskGroup::RemoveTask(FAllocationContext,VTask & Task)
```

AST · строки 94–99

```
96 Объявляет — FCellUniqueLock Lock(Mutex);
98 Возвращает ActiveTasks.Remove(TWeakBarrier<VTask>(Task)) > 0
```

<a id="sym-1250139"></a>

## Verse::VTaskGroup::RemoveTaskTransactionally

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 101 · function

```
bool Verse::VTaskGroup::RemoveTaskTransactionally(FAllocationContext,VTask & Task)
```

AST · строки 101–114

```
103 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8465")
105 Объявляет — FCellUniqueLock Lock(Mutex);
107 Объявляет — bool bFoundTask = false;
108 Объявляет — AutoRTFM::ETransactionStatus ContextStatus = AutoRTFM::Close([this, &Task, &bFoundTask] { bFoundTask = ActiveTasks.Remove(TWeakBarrier<VTask>(Task)) > 0; });
111 Вызывает V_DIE_UNLESS(ContextStatus == AutoRTFM::ETransactionStatus::Executing)
113 Возвращает bFoundTask
```

<a id="sym-1250140"></a>

## Verse::VTaskGroup::RemoveTaskTransactionally::__anona7896fa70202

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 108 · function

```
Verse::VTaskGroup::RemoveTaskTransactionally::__anona7896fa70202
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [this, &Task, &bFoundTask]
109 Записывает в bFoundTask значение ActiveTasks.Remove(TWeakBarrier<VTask>(Task)) > 0
```

<a id="sym-1250141"></a>

## Verse::VTaskGroup::TerminateAll

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 116 · function

```
void Verse::VTaskGroup::TerminateAll(FAllocationContext Context)
```

AST · строки 116–122

```
118 Цикл с условием — while (VTask* Task = GetAnyTask())
120   Вызывает Task->Terminate(Context)
```

<a id="sym-1250142"></a>

## Verse::VTaskGroup::GetAnyTask

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskGroup.cpp, строка 124 · function

```
VTask * Verse::VTaskGroup::GetAnyTask()
```

AST · строки 124–129

```
126 Объявляет — FCellUniqueLock Lock(Mutex);
127 Объявляет — TWeakBarrier<VTask>* Task = ActiveTasks.FindArbitraryElement();
128 Возвращает Task ? Task->Get() : nullptr
```

<a id="sym-1250143"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskNativeHook.cpp, строка 11 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VTaskNativeHook)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250144"></a>

## Verse::VTaskNativeHook::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTaskNativeHook.cpp, строка 15 · function

```
void Verse::VTaskNativeHook::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 15–18

```
17 Вызывает Visitor.Visit(Next, TEXT("Next"))
```

<a id="sym-1250145"></a>

## DecodeCodePointFromUTF8

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 8 · function

```
bool DecodeCodePointFromUTF8(const UTF8CHAR * & FirstCodeUnit,const UTF8CHAR * CodeUnitsEnd,UTF32CHAR & OutCodePoint)
```

AST · строки 8–89

```
10 Вызывает checkfSlow(FirstCodeUnit < CodeUnitsEnd, TEXT("Can't decode UTF-8 from empty string!"))
13 Объявляет — UTF8CHAR Byte1 = *FirstCodeUnit;
14 Если (Byte1 < 128)
16   Операция — ++FirstCodeUnit
17   Записывает в OutCodePoint значение static_cast<UTF32CHAR>(Byte1)
18   Возвращает true
20 Иначе
20   Если (Byte1 >= 192 && Byte1 < 224)
23     Если (FirstCodeUnit + 2 <= CodeUnitsEnd)
25       Обновляет Byte1 операцией -= с (128 + 64)
26       Объявляет — const UTF8CHAR Byte2 = FirstCodeUnit[1];
27       Если ((Byte2 & (128 + 64)) == 128)
29         Объявляет — const UTF32CHAR CodePoint = ((Byte1 << 6) | (Byte2 - 128));
30         Если ((CodePoint >= 0x80) && (CodePoint <= 0x7FF))
32           Обновляет FirstCodeUnit операцией += с 2
33           Записывает в OutCodePoint значение CodePoint
34           Возвращает true
39   Иначе
39     Если (Byte1 < 240)
42       Если (FirstCodeUnit + 3 <= CodeUnitsEnd)
44         Обновляет Byte1 операцией -= с (128 + 64 + 32)
45         Объявляет — const UTF8CHAR Byte2 = FirstCodeUnit[1];
46         Объявляет — const UTF8CHAR Byte3 = FirstCodeUnit[2];
47         Если ((Byte2 & (128 + 64)) == 128 && (Byte3 & (128 + 64)) == 128)
49           Объявляет — const UTF32CHAR CodePoint = (((Byte1 << 12)) | ((Byte2 - 128) << 6) | ((Byte3 - 128)));
52           Объявляет — constexpr UTF32CHAR UTF16HighSurrogateStartCodePoint = 0xD800;
53           Объявляет — constexpr UTF32CHAR UTF16HighSurrogateEndCodePoint = 0xDBFF;
54           Объявляет — constexpr UTF32CHAR UTF16LowSurrogateStartCodePoint = 0xDC00;
55           Объявляет — constexpr UTF32CHAR UTF16LowSurrogateEndCodePoint = 0xDFFF;
56           Если ((CodePoint < UTF16HighSurrogateStartCodePoint || CodePoint > UTF16HighSurrogateEndCodePoint) && (CodePoint < UTF16LowSurrogateStartCodePoint || CodePoint > UTF16LowSurrogateEndCodePoint))
59             Обновляет FirstCodeUnit операцией += с 3
60             Записывает в OutCodePoint значение CodePoint
61             Возвращает true
66     Иначе
66       Если (Byte1 < 248)
69         Если (FirstCodeUnit + 4 <= CodeUnitsEnd)
71           Обновляет Byte1 операцией -= с (128 + 64 + 32 + 16)
72           Объявляет — const UTF8CHAR Byte2 = FirstCodeUnit[1];
73           Объявляет — const UTF8CHAR Byte3 = FirstCodeUnit[2];
74           Объявляет — const UTF8CHAR Byte4 = FirstCodeUnit[3];
75           Если ((Byte2 & (128 + 64)) == 128 && (Byte3 & (128 + 64)) == 128 && (Byte4 & (128 + 64)) == 128)
77             Объявляет — const UTF32CHAR CodePoint = (((Byte1 << 18)) | ((Byte2 - 128) << 12) | ((Byte3 - 128) << 6) | ((Byte4 - 128)));
78             Если ((CodePoint >= 0x10000) && (CodePoint <= 0x10FFFF))
80               Обновляет FirstCodeUnit операцией += с 4
81               Записывает в OutCodePoint значение CodePoint
82               Возвращает true
88 Возвращает false
```

<a id="sym-1250146"></a>

## IsPrintableASCII

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 91 · function

```
bool IsPrintableASCII(UTF32CHAR C)
```

AST · строки 91–94

```
93 Возвращает C >= 32 && C <= 126
```

<a id="sym-1250147"></a>

## IsPrintableAsEscapeCode

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 96 · function

```
bool IsPrintableAsEscapeCode(UTF32CHAR CodePoint,char & OutEscapedChar)
```

AST · строки 96–124

```
98 Выбор ветви — switch (CodePoint)
100   Ветка '\t'
101     Записывает в OutEscapedChar значение 't'
102     Возвращает true
103   Ветка '\n'
104     Записывает в OutEscapedChar значение 'n'
105     Возвращает true
106   Ветка '\r'
107     Записывает в OutEscapedChar значение 'r'
108     Возвращает true
109   Ветка '"'
110   Ветка '#'
111   Ветка '&'
112   Ветка '\''
113   Ветка '<'
114   Ветка '>'
115   Ветка '\\'
116   Ветка '{'
117   Ветка '}'
118   Ветка '~'
119     Записывает в OutEscapedChar значение static_cast<char>(CodePoint)
120     Возвращает true
121   Ветка default
122     Возвращает false
```

<a id="sym-1250148"></a>

## Verse::AppendVerseToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 128 · function

```
void Verse::AppendVerseToString(FUtf8StringBuilderBase & Builder,UTF8CHAR Char)
```

AST · строки 128–143

```
130 Объявляет — char EscapedChar = 0;
131 Если (IsPrintableAsEscapeCode(static_cast<UTF32CHAR>(Char), EscapedChar))
133   Вызывает Builder.Appendf(UTF8TEXT("'\\%c'"), EscapedChar)
135 Иначе
135   Если (IsPrintableASCII(static_cast<UTF32CHAR>(Char)))
137     Вызывает Builder.Appendf(UTF8TEXT("'%c'"), static_cast<char>(Char))
139   Иначе
141     Вызывает Builder.Appendf(UTF8TEXT("0o%.2x"), static_cast<unsigned int>(Char))
```

<a id="sym-1250149"></a>

## Verse::AppendVerseToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 145 · function

```
void Verse::AppendVerseToString(FUtf8StringBuilderBase & Builder,UTF32CHAR Char)
```

AST · строки 145–148

```
147 Вызывает Builder.Appendf(UTF8TEXT("0u%x"), static_cast<unsigned int>(Char))
```

<a id="sym-1250150"></a>

## Verse::AppendVerseToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 150 · function

```
void Verse::AppendVerseToString(FUtf8StringBuilderBase & Builder,FUtf8StringView String)
```

AST · строки 150–185

```
152 Вызывает Builder.AppendChar(UTF8TEXT('\"'))
154 Объявляет — const UTF8CHAR* NextCodeUnit = String.GetData();
155 Объявляет — const UTF8CHAR* CodeUnitsEnd = NextCodeUnit + String.Len();
156 Цикл с условием — while (NextCodeUnit < CodeUnitsEnd)
158   Объявляет — UTF32CHAR CodePoint;
159   Если (!DecodeCodePointFromUTF8(NextCodeUnit, CodeUnitsEnd, CodePoint))
162     Записывает в CodePoint значение static_cast<UTF32CHAR>(*NextCodeUnit++)
165   Объявляет — char EscapedChar = 0;
166   Если (IsPrintableAsEscapeCode(CodePoint, EscapedChar))
168     Вызывает Builder.AppendChar(UTF8TEXT('\\'))
169     Вызывает Builder.AppendChar(EscapedChar)
171   Иначе
171     Если (IsPrintableASCII(CodePoint))
173       Вызывает Builder.AppendChar(static_cast<char>(CodePoint))
175     Иначе
175       Если (CodePoint <= 0xff)
177         Вызывает Builder.Appendf(UTF8TEXT("{0o%.2x}"), CodePoint)
179       Иначе
181         Вызывает Builder.Appendf(UTF8TEXT("{0u%x}"), CodePoint)
184 Вызывает Builder.AppendChar(UTF8TEXT('\"'))
```

<a id="sym-1250151"></a>

## Verse::ToVerseString

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 187 · function

```
FUtf8String Verse::ToVerseString(UTF8CHAR Char)
```

AST · строки 187–192

```
189 Объявляет — TUtf8StringBuilder<8> Builder;
190 Вызывает AppendVerseToString(Builder, Char)
191 Возвращает FUtf8String(MoveTemp(Builder))
```

<a id="sym-1250152"></a>

## Verse::ToVerseString

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 194 · function

```
FUtf8String Verse::ToVerseString(UTF32CHAR Char)
```

AST · строки 194–199

```
196 Объявляет — TUtf8StringBuilder<8> Builder;
197 Вызывает AppendVerseToString(Builder, Char)
198 Возвращает FUtf8String(MoveTemp(Builder))
```

<a id="sym-1250153"></a>

## Verse::ToVerseString

Source/Runtime/CoreUObject/Private/VerseVM/VVMTextPrinting.cpp, строка 201 · function

```
FUtf8String Verse::ToVerseString(FUtf8StringView String)
```

AST · строки 201–206

```
203 Объявляет — TUtf8StringBuilder<32> Builder;
204 Вызывает AppendVerseToString(Builder, String)
205 Возвращает FUtf8String(MoveTemp(Builder))
```

<a id="sym-1250154"></a>

## Verse::FThreadLocalContextHolder::~FThreadLocalContextHolder

Source/Runtime/CoreUObject/Private/VerseVM/VVMThreadLocalContextHolder.cpp, строка 11 · function

```
Verse::FThreadLocalContextHolder::~FThreadLocalContextHolder()
```

AST · строки 11–20

```
13 Если (Context && !GIsCriticalError)
15   Вызывает Context->FreeContextDueToThreadDeath()
19 Записывает в Context значение reinterpret_cast<FContextImpl*>(static_cast<uintptr_t>(0xd1e7beef))
```

<a id="sym-1250155"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 17 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VTupleType)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250156"></a>

## Verse::VTupleType::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 21 · function

```
void Verse::VTupleType::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 21–28

```
23 Вызывает Visitor.Visit(MangledName, TEXT("MangledName"))
24 Вызывает Visitor.Visit(Elements, NumElements, TEXT("Elements"))
26 Объявляет — FCellUniqueLock Lock(Mutex);
27 Вызывает Visitor.Visit(AssociatedUStructs, TEXT("AssociatedUStructs"))
```

<a id="sym-1250157"></a>

## Verse::VTupleType::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 30 · function

```
void Verse::VTupleType::SerializeLayout(FAllocationContext Context,VTupleType * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 30–48

```
32 Объявляет — FUtf8String MangledNameString;
33 Объявляет — int32 NumElements = 0;
34 Если (!Visitor.IsLoading())
36   Записывает в MangledNameString значение This->MangledName->AsStringView()
37   Записывает в NumElements значение This->NumElements
40 Вызывает Visitor.Visit(MangledNameString, TEXT("MangledName"))
41 Вызывает Visitor.Visit(NumElements, TEXT("NumElements"))
42 Если (Visitor.IsLoading())
44   Объявляет — VUniqueString& MangledName = VUniqueString::New(Context, MangledNameString);
45   Объявляет — bool bNew = false;
46   Записывает в This значение &VTupleType::New(Context, *GlobalProgram, MangledName, NumElements, bNew)
```

<a id="sym-1250158"></a>

## Verse::VTupleType::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 50 · function

```
void Verse::VTupleType::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 50–55

```
54 Вызывает Visitor.Visit(Elements, NumElements, TEXT("Elements"))
```

<a id="sym-1250159"></a>

## Verse::VTupleType::New

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 57 · function

```
VTupleType & Verse::VTupleType::New(FAllocationContext Context,VProgram & Program,VUniqueString & InMangledName,int32 InNumElements,bool & bOutNew)
```

Границы Ctags · строки 57–70

```
59 Если (VTupleType* TupleTypeEntry = Program.LookupTupleType(Context, InMangledName))
61   Записывает в bOutNew значение false
62   Возвращает *TupleTypeEntry
64 Записывает в bOutNew значение true
66 Объявляет — size_t NumBytes = offsetof(VTupleType, Elements) + InNumElements * sizeof(Elements[0]);
67 Объявляет — VTupleType* TupleType = new (Context.Allocate(FHeap::DestructorSpace, NumBytes)) VTupleType(Context, InMangledName, InNumElements);
68 Вызывает Program.AddTupleType(Context, InMangledName, *TupleType)
69 Возвращает *TupleType
```

<a id="sym-1250160"></a>

## Verse::VTupleType::AddUStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 72 · function

```
void Verse::VTupleType::AddUStruct(FAllocationContext Context,UPackage * Package,UVerseStruct * Struct)
```

AST · строки 72–76

```
74 Объявляет — FCellUniqueLock Lock(Mutex);
75 Вызывает AssociatedUStructs.Add({Context, Package}, {Context, Struct})
```

<a id="sym-1250161"></a>

## Verse::VTupleType::CreateUStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 78 · function

```
UVerseStruct * Verse::VTupleType::CreateUStruct(FAllocationContext Context,UPackage * Package,bool bIsInstanced)
```

AST · строки 78–109

```
80 Объявляет — IEngineEnvironment* Environment = VerseVM::GetEngineEnvironment();
81 Вызывает check(Environment)
84 Объявляет — UVerseStruct* UeStruct = NewObject<UVerseStruct>(Package, FName(MangledName->AsStringView()), RF_Public /* | RF_Transient*/);
86 Обновляет UeStruct->VerseClassFlags операцией |= с VCLASS_Tuple
88 Ветка препроцессора — #if WITH_EDITOR
89   Вызывает UeStruct->SetMetaData(TEXT("IsBlueprintBase"), TEXT("false"))
93 Объявляет — FField::FLinkedListBuilder PropertyListBuilder(&UeStruct->ChildProperties);
94 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
96   Объявляет — VValue TypeValue = Elements[Index].Follow();
97   Вызывает V_DIE_IF(TypeValue.IsPlaceholder())
99   Объявляет — VType& ElementType = TypeValue.StaticCast<VType>();
100   Объявляет — FProperty* FieldProperty = Environment->CreateProperty(Context, Package, UeStruct, FUtf8String::Printf("Elem%d", Index), FUtf8String::Printf("Elem%d", Index), ElementType, true, bIsInstanced);
101   Вызывает PropertyListBuilder.AppendNoTerminate(*FieldProperty)
105 Вызывает UeStruct->Bind()
106 Вызывает UeStruct->StaticLink(/*bRelinkExistingProperties =*/true)
108 Возвращает UeStruct
```

<a id="sym-1250162"></a>

## Verse::VTupleType::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 111 · function

```
TSharedPtr<FJsonValue> Verse::VTupleType::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST с фрагментами · строки 111–146

```
113 Если (EVisitState* VisitState = VisitedObjects.Find(this); VisitState && *VisitState == EVisitState::Visiting)
116   Возвращает nullptr
118 Вызывает VisitedObjects.Add(this, Verse::EVisitState::Visiting)
119 Операция — ON_SCOPE_EXIT { VisitedObjects.Add(this, EVisitState::Visited); }
124 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
125 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::ObjectString)
127 Объявляет — TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>();
128 Объявляет — TArray<TSharedPtr<FJsonValue>> RequiredProperties;
129 Цикл — for (int32 Index = 0; Index < NumElements; ++Index)
131   Объявляет — VValue TypeValue = Elements[Index].Follow();
132   Вызывает V_DIE_IF(TypeValue.IsPlaceholder())
134   Объявляет — TSharedPtr<FJsonValue> Value = TypeValue.ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
135   Если (!Value)
137     Возвращает nullptr
139   Вызывает Properties->SetField(FString::FromInt(Index), ::MoveTemp(Value))
140   Вызывает RequiredProperties.Add(MakeShared<FJsonValueString>(FString::FromInt(Index)))
142 Вызывает Object->SetObjectField(JSON_FIELD(Properties), ::MoveTemp(Properties))
143 Вызывает Object->SetArrayField(JSON_FIELD(Required), ::MoveTemp(RequiredProperties))
145 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1250163"></a>

## Verse::TupleFromJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 148 · function

```
AUTORTFM_DISABLE VArray * Verse::TupleFromJSON(FRunningContext Context,const FJsonObject & JsonObject,VTupleType & TupleType,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 148–186

```
155 Объявляет — TArrayView<TWriteBarrier<VValue>> Elements = TupleType.GetElements();
156 Если (Elements.Num() == 0)
159   Возвращает &VArray::New(Context, 0, EArrayType::None)
161 Объявляет — VArray& Result = VArray::New(Context, Elements.Num(), EArrayType::VValue);
162 Объявляет — auto&& JsonValues = JsonObject.Values;
163 Если (Elements.Num() != JsonValues.Num())
165   Возвращает nullptr
167 Объявляет — auto ElementTypes = Elements.GetData();
168 Объявляет — VValue* ElementValues = Result.GetData<VValue>();
169 Перебор — for (auto&& [FieldKey, FieldJsonValue] : JsonValues)
171   Объявляет — VType* ElementType = ElementTypes->Get().Follow().DynamicCast<VType>();
172   Если (!ElementType)
174     Возвращает nullptr
176   Объявляет — VValue Value = ElementType->FromJSON(Context, *FieldJsonValue, Format, Callback);
177   Если (!Value)
179     Возвращает nullptr
181   Записывает в *ElementValues значение Value
182   Операция — ++ElementTypes
183   Операция — ++ElementValues
185 Возвращает &Result
```

<a id="sym-1250164"></a>

## Verse::TupleFromJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 188 · function

```
AUTORTFM_DISABLE VArray * Verse::TupleFromJSON(FRunningContext Context,const TArray<TSharedPtr<FJsonValue>> & JsonArray,VTupleType & TupleType,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 188–220

```
195 Объявляет — TArrayView<TWriteBarrier<VValue>> Elements = TupleType.GetElements();
196 Если (Elements.Num() != JsonArray.Num())
198   Возвращает nullptr
200 Объявляет — VArray& Result = VArray::New(Context, Elements.Num(), EArrayType::VValue);
201 Объявляет — auto ElementTypes = Elements.GetData();
202 Объявляет — VValue* ElementValues = Result.GetData<VValue>();
203 Перебор — for (const TSharedPtr<FJsonValue>& ElementJsonValue : JsonArray)
205   Объявляет — VType* ElementType = ElementTypes->Get().Follow().DynamicCast<VType>();
206   Если (!ElementType)
208     Возвращает nullptr
210   Объявляет — VValue Value = ElementType->FromJSON(Context, *ElementJsonValue, Format, Callback);
211   Если (!Value)
213     Возвращает nullptr
215   Записывает в *ElementValues значение Value
216   Операция — ++ElementTypes
217   Операция — ++ElementValues
219 Возвращает &Result
```

<a id="sym-1250165"></a>

## Verse::TupleFromJSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 222 · function

```
AUTORTFM_DISABLE VArray * Verse::TupleFromJSON(FRunningContext Context,const FJsonValue & JsonValue,VTupleType & TupleType,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 222–245

```
229 Объявляет — FUtf8String String;
230 Если (JsonValue.TryGetUtf8String(String))
232   Возвращает &VArray::New(Context, String)
234 Объявляет — const TSharedPtr<FJsonObject>* JsonObject;
235 Если (JsonValue.TryGetObject(JsonObject))
237   Возвращает TupleFromJSON(Context, **JsonObject, TupleType, Format, Callback)
239 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonArray;
240 Если (JsonValue.TryGetArray(JsonArray))
242   Возвращает TupleFromJSON(Context, *JsonArray, TupleType, Format, Callback)
244 Возвращает nullptr
```

<a id="sym-1250166"></a>

## Verse::VTupleType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMTupleType.cpp, строка 247 · function

```
VValue Verse::VTupleType::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 247–255

```
249 Объявляет — VArray* Array = TupleFromJSON(Context, JsonValue, *this, Format, Callback);
250 Если (!Array)
252   Возвращает VValue()
254 Возвращает *Array
```

<a id="sym-1250167"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 21 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VType)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250168"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 22 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VType)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1250169"></a>

## Verse::VType::VType

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 24 · function

```
Verse::VType::VType(FAllocationContext Context,VEmergentType * Type)
```

AST · строки 24–27

```
25 Инициализирует — : VHeapValue(Context, Type)
26 Пустое тело функции.
```

<a id="sym-1250170"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 30 · prototype

```
VTrivialType Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VTrivialType)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1250171"></a>

## Verse::VTrivialType::Initialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 34 · function

```
void Verse::VTrivialType::Initialize(FAllocationContext Context)
```

AST · строки 34–38

```
36 Вызывает V_DIE_UNLESS(VEmergentTypeCreator::EmergentTypeForTrivialType)
37 Вызывает Singleton.Set(Context, new (Context.AllocateFastCell(sizeof(VTrivialType))) VTrivialType(Context))
```

<a id="sym-1250172"></a>

## Verse::VTrivialType::VTrivialType

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 40 · function

```
Verse::VTrivialType::VTrivialType(FAllocationContext Context)
```

AST · строки 40–43

```
41 Инициализирует — : VType(Context, VEmergentTypeCreator::EmergentTypeForTrivialType.Get())
42 Пустое тело функции.
```

<a id="sym-1250173"></a>

## Verse::DEFINE_PRIMITIVE_TYPE_DEFAULT_JSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 93 · function

```
Verse::DEFINE_PRIMITIVE_TYPE_DEFAULT_JSON(Any)
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 93–98

```
97 Возвращает true
```

<a id="sym-1250174"></a>

## Verse::DEFINE_PRIMITIVE_TYPE_DEFAULT_JSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 101 · function

```
Comparable Verse::DEFINE_PRIMITIVE_TYPE_DEFAULT_JSON(Function)
```

Границы Ctags · строки 101–116

```
111 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
112 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::IntegerString)
113 Вызывает Object->SetNumberField(JSON_FIELD(Minimum), 0)
114 Вызывает Object->SetNumberField(JSON_FIELD(Maximum), UINT8_MAX)
115 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1250175"></a>

## Verse::VChar8Type::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 118 · function

```
VValue Verse::VChar8Type::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat,FFromJsonCallback Callback)
```

AST · строки 118–130

```
120 Если (VValue Result = Callback(Context, JsonValue, *this))
122   Возвращает Result
124 Объявляет — uint8 Char8Value;
125 Если (!JsonValue.TryGetNumber(Char8Value))
127   Возвращает VValue()
129 Возвращает VValue::Char(Char8Value)
```

<a id="sym-1250176"></a>

## Verse::DEFINE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 132 · function

```
Verse::DEFINE_PRIMITIVE_TYPE(Char32)
```

Границы Ctags · строки 132–142

```
135 Если (Format == EValueJSONFormat::Persona)
137   Возвращает nullptr
139 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
140 Вызывает Object->SetStringField(TEXT("Type"), "Char32")
141 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1250177"></a>

## Verse::VChar32Type::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 144 · function

```
VValue Verse::VChar32Type::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat,FFromJsonCallback Callback)
```

AST · строки 144–156

```
146 Если (VValue Result = Callback(Context, JsonValue, *this))
148   Возвращает Result
150 Объявляет — uint32 Int32Value;
151 Если (!JsonValue.TryGetNumber(Int32Value))
153   Возвращает VValue()
155 Возвращает VValue::Char32(Int32Value)
```

<a id="sym-1250178"></a>

## Verse::DEFINE_PRIMITIVE_TYPE

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 158 · function

```
Verse::DEFINE_PRIMITIVE_TYPE(Logic)
```

Границы Ctags · строки 158–164

```
161 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
162 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::BooleanString)
163 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1250179"></a>

## Verse::VLogicType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 166 · function

```
VValue Verse::VLogicType::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat,FFromJsonCallback Callback)
```

AST · строки 166–178

```
168 Если (VValue Result = Callback(Context, JsonValue, *this))
170   Возвращает Result
172 Объявляет — bool BoolValue;
173 Если (!JsonValue.TryGetBool(BoolValue))
175   Возвращает VValue()
177 Возвращает BoolValue ? VValue(GlobalTrue()) : VValue(GlobalFalse())
```

<a id="sym-1250180"></a>

## Verse::DEFINE_STRUCTURAL_TYPE_DEFAULT_JSON

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 208 · function

```
Verse::DEFINE_STRUCTURAL_TYPE_DEFAULT_JSON(Type,TYPE_FIELDS)
```

Границы Ctags · строки 208–252

```
233 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
234 Если (ElementType.Get().DynamicCast<VChar8Type>())
236   Если (Format == EValueJSONFormat::Persona)
238     Возвращает nullptr
240   Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::StringString)
241   Возвращает MakeShared<FJsonValueObject>(Object)
244 Объявляет — TSharedPtr<FJsonValue> Items = ElementType.Get().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
245 Если (!Items)
247   Возвращает nullptr
249 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::ArrayString)
250 Вызывает Object->SetField(JSON_FIELD(Items), ::MoveTemp(Items))
251 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1250181"></a>

## Verse::ArrayFromJson

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 254 · function

```
AUTORTFM_DISABLE VArray * Verse::ArrayFromJson(FRunningContext Context,const FJsonObject & JsonObject,VArrayType & ArrayType,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 254–288

```
261 Объявляет — VType* ElementType = ArrayType.ElementType.Get().Follow().DynamicCast<VType>();
262 Если (!ElementType)
264   Возвращает nullptr
266 Объявляет — auto&& JsonValues = JsonObject.Values;
267 Объявляет — auto NumElements = JsonValues.Num();
268 Объявляет — VArray& Result = VArray::New(Context, NumElements, EArrayType::VValue);
269 Объявляет — VValue* ElementValues = Result.GetData<VValue>();
270 Перебор — for (auto&& [FieldKey, FieldJsonValue] : JsonValues)
273   Объявляет — int32 Index;
274   Если (FStringView(FieldKey).FindChar('$', Index))
276     Вызывает V_DIE_UNLESS(NumElements == 1)
277     Возвращает &VArray::New(Context, 0, EArrayType::None)
279   Объявляет — VValue Value = ElementType->FromJSON(Context, *FieldJsonValue, Format, Callback);
280   Если (!Value)
282     Возвращает nullptr
284   Записывает в *ElementValues значение Value
285   Операция — ++ElementValues
287 Возвращает &Result
```

<a id="sym-1250182"></a>

## Verse::ArrayFromJson

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 290 · function

```
AUTORTFM_DISABLE VArray * Verse::ArrayFromJson(FRunningContext Context,const TArray<TSharedPtr<FJsonValue>> & JsonArray,VArrayType & ArrayType,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 290–316

```
297 Объявляет — VType* ElementType = ArrayType.ElementType.Get().Follow().DynamicCast<VType>();
298 Если (!ElementType)
300   Возвращает nullptr
302 Объявляет — auto NumElements = JsonArray.Num();
303 Объявляет — VArray& Result = VArray::New(Context, NumElements, EArrayType::VValue);
304 Объявляет — VValue* ElementValues = Result.GetData<VValue>();
305 Перебор — for (auto&& ElementJsonValue : JsonArray)
307   Объявляет — VValue Value = ElementType->FromJSON(Context, *ElementJsonValue, Format, Callback);
308   Если (!Value)
310     Возвращает nullptr
312   Записывает в *ElementValues значение Value
313   Операция — ++ElementValues
315 Возвращает &Result
```

<a id="sym-1250183"></a>

## Verse::ArrayFromJson

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 318 · function

```
AUTORTFM_DISABLE VArray * Verse::ArrayFromJson(FRunningContext Context,const FJsonValue & JsonValue,VArrayType & ArrayType,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 318–341

```
325 Объявляет — FUtf8String String;
326 Если (JsonValue.TryGetUtf8String(String))
328   Возвращает &VArray::New(Context, String)
330 Объявляет — const TSharedPtr<FJsonObject>* JsonObject;
331 Если (JsonValue.TryGetObject(JsonObject))
333   Возвращает ArrayFromJson(Context, **JsonObject, ArrayType, Format, Callback)
335 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonArray;
336 Если (JsonValue.TryGetArray(JsonArray))
338   Возвращает ArrayFromJson(Context, *JsonArray, ArrayType, Format, Callback)
340 Возвращает nullptr
```

<a id="sym-1250184"></a>

## Verse::VArrayType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 343 · function

```
VValue Verse::VArrayType::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 343–359

```
345 Если (VValue Result = Callback(Context, JsonValue, *this))
347   Возвращает Result
349 Если (Format == EValueJSONFormat::Persona && ElementType.Get().DynamicCast<VChar8Type>())
351   Возвращает {}
353 Объявляет — VArray* Array = ArrayFromJson(Context, JsonValue, *this, Format, Callback);
354 Если (!Array)
356   Возвращает {}
358 Возвращает *Array
```

<a id="sym-1250185"></a>

## Verse::DEFINE_STRUCTURAL_TYPE

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 362 · function

```
Verse::DEFINE_STRUCTURAL_TYPE(WeakMap,TYPE_FIELDS)
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 362–367

```
366 Возвращает nullptr
```

<a id="sym-1250186"></a>

## Verse::VWeakMapType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 368 · function

```
VValue Verse::VWeakMapType::FromJSONImpl(FRunningContext,const FJsonValue &,EValueJSONFormat,FFromJsonCallback)
```

Возвращает результат VValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает VValue()
```

<a id="sym-1250187"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 374 · prototype

```
VMapType Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VMapType)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1250188"></a>

## Verse::VMapType::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 377 · function

```
void Verse::VMapType::SerializeLayout(FAllocationContext Context,VMapType * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 377–383

```
379 Если (Visitor.IsLoading())
381   Записывает в This значение &VMapType::New(Context, VValue(), VValue())
```

<a id="sym-1250189"></a>

## Verse::VMapType::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 385 · function

```
void Verse::VMapType::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

Передаёт управление VWeakMapType::SerializeImpl с аргументами Context, Visitor. Сам вызов записан как отдельная инструкция.

AST · строки 385–388

```
387 Вызывает VWeakMapType::SerializeImpl(Context, Visitor)
```

<a id="sym-1250190"></a>

## Verse::VMapType::ToJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 390 · function

```
TSharedPtr<FJsonValue> Verse::VMapType::ToJSONImpl(FRunningContext Context,EValueJSONFormat Format,TMap<const void *,EVisitState> & VisitedObjects,FToJsonCallback Callback,uint32 RecursionDepth,FJsonObject * Defs)
```

AST · строки 390–413

```
392 Объявляет — TSharedPtr<FJsonValue> Key = KeyType.Get().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
393 Если (!Key)
395   Возвращает nullptr
397 Объявляет — TSharedPtr<FJsonValue> Value = ValueType.Get().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
398 Если (!Value)
400   Возвращает nullptr
402 Объявляет — TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>();
403 Вызывает Properties->SetField(JSON_FIELD(Key), ::MoveTemp(Key))
404 Вызывает Properties->SetField(JSON_FIELD(Value), ::MoveTemp(Value))
405 Объявляет — TSharedRef<FJsonObject> Items = MakeShared<FJsonObject>();
406 Вызывает Items->SetStringField(JSON_FIELD(Type), Persona::ObjectString)
407 Вызывает Items->SetObjectField(JSON_FIELD(Properties), ::MoveTemp(Properties))
408 Вызывает Items->SetArrayField(JSON_FIELD(Required), {MakeShared<FJsonValueString>(Persona::KeyString), MakeShared<FJsonValueString>(Persona::ValueString)})
409 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
410 Вызывает Object->SetStringField(JSON_FIELD(Type), Persona::ArrayString)
411 Вызывает Object->SetObjectField(JSON_FIELD(Items), ::MoveTemp(Items))
412 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1250191"></a>

## Verse::VMapType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 415 · function

```
VValue Verse::VMapType::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 415–483

```
417 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
419 Если (VValue Result = Callback(Context, JsonValue, *this))
421   Возвращает Result
423 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonArray;
424 Если (!JsonValue.TryGetArray(JsonArray))
426   Возвращает VValue()
428 Объявляет — VType* Key = KeyType.Get().Follow().DynamicCast<VType>();
429 Если (!Key)
431   Возвращает VValue()
433 Объявляет — VType* Value = ValueType.Get().Follow().DynamicCast<VType>();
434 Если (!Value)
436   Возвращает VValue()
438 Объявляет — VMap& Result = VMapBase::New<VMap>(Context, JsonArray->Num());
439 Объявляет — FString KeyString = Format == EValueJSONFormat::Persistence ? Persistence::KeyKey : Persona::KeyString;
440 Объявляет — FString ValueString = Format == EValueJSONFormat::Persistence ? Persistence::ValueKey : Persona::ValueString;
441 Перебор — for (const TSharedPtr<FJsonValue>& ElementJsonValue : *JsonArray)
443   Объявляет — const TSharedPtr<FJsonObject>* JsonObject;
444   Если (!ElementJsonValue->TryGetObject(JsonObject))
446     Возвращает VValue()
448   Объявляет — TSharedPtr<FJsonValue> KeyJsonValue = (*JsonObject)->TryGetField(KeyString);
449   Если (!KeyJsonValue)
451     Возвращает VValue()
454   Записывает в KeyJsonValue значение Unwrap(KeyJsonValue, Format)
455   Если (!KeyJsonValue)
457     Возвращает VValue()
459   Объявляет — TSharedPtr<FJsonValue> ValueJsonValue = (*JsonObject)->TryGetField(ValueString);
460   Если (!ValueJsonValue)
462     Возвращает VValue()
465   Записывает в ValueJsonValue значение Unwrap(ValueJsonValue, Format)
466   Если (!ValueJsonValue)
468     Возвращает VValue()
470   Объявляет — VValue KeyVal = Key->FromJSON(Context, *KeyJsonValue, Format, Callback);
471   Если (!KeyVal)
473     Возвращает VValue()
475   Объявляет — VValue ValueVal = Value->FromJSON(Context, *ValueJsonValue, Format, Callback);
476   Если (!ValueVal)
478     Возвращает VValue()
480   Вызывает Result.Add(Context, KeyVal, ValueVal)
482 Возвращает Result
```

<a id="sym-1250192"></a>

## Verse::DEFINE_STRUCTURAL_TYPE

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 486 · function

```
Verse::DEFINE_STRUCTURAL_TYPE(Option,TYPE_FIELDS)
```

Границы Ctags · строки 486–519

```
490 Объявляет — TSharedPtr<FJsonValue> Value = ValueType.Get().ToJSON(Context, Format, VisitedObjects, Callback, RecursionDepth, Defs);
491 Если (!Value)
493   Возвращает nullptr
495 Если (Format == EValueJSONFormat::Persona)
497   Объявляет — const TSharedPtr<FJsonObject>* InnerObject = nullptr;
498   Если (!Value->TryGetObject(InnerObject) || !InnerObject || !InnerObject->IsValid())
500     Возвращает nullptr
502   Вызывает (*InnerObject)->SetBoolField(Persona::NullableString, true)
503   Возвращает Value
505 Объявляет — TArray<TSharedPtr<FJsonValue>> Options;
506 Вызывает Options.Reserve(2)
507 Объявляет — TSharedRef<FJsonObject> False = MakeShared<FJsonObject>();
508 Вызывает False->SetStringField(JSON_FIELD(Type), Persona::BooleanString)
509 Вызывает Options.Emplace(MakeShared<FJsonValueObject>(::MoveTemp(False)))
511 Объявляет — TSharedRef<FJsonObject> Truth = MakeShared<FJsonObject>();
512 Вызывает Truth->SetStringField(JSON_FIELD(Type), Persona::ObjectString)
513 Вызывает Truth->SetField(JSON_FIELD(Properties), Wrap(Value))
514 Вызывает Options.Emplace(MakeShared<FJsonValueObject>(::MoveTemp(Truth)))
516 Объявляет — TSharedRef<FJsonObject> Object = MakeShared<FJsonObject>();
517 Вызывает Object->SetArrayField(JSON_FIELD(AnyOf), Options)
518 Возвращает MakeShared<FJsonValueObject>(Object)
```

<a id="sym-1250193"></a>

## Verse::VOptionType::FromJSONImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMType.cpp, строка 521 · function

```
VValue Verse::VOptionType::FromJSONImpl(FRunningContext Context,const FJsonValue & JsonValue,EValueJSONFormat Format,FFromJsonCallback Callback)
```

AST · строки 521–560

```
523 Если (VValue Result = Callback(Context, JsonValue, *this))
525   Возвращает Result
527 Если (Format == EValueJSONFormat::Persona)
529   Если (JsonValue.Type == EJson::Null)
531     Возвращает GlobalFalse()
533   Объявляет — VValue Value = ValueType.Get().FromJSON(Context, JsonValue, Format, Callback);
534   Если (!Value)
536     Возвращает VValue()
538   Возвращает VOption::New(Context, Value)
540 Объявляет — bool BoolValue;
541 Если (JsonValue.TryGetBool(BoolValue))
543   Если (BoolValue)
545     Возвращает VValue()
547   Возвращает GlobalFalse()
549 Объявляет — TSharedPtr<FJsonValue> UnwrappedJsonValue = Unwrap(JsonValue);
550 Если (!UnwrappedJsonValue)
552   Возвращает VValue()
554 Объявляет — VValue Value = ValueType.Get().FromJSON(Context, *UnwrappedJsonValue, Format, Callback);
555 Если (!Value)
557   Возвращает VValue()
559 Возвращает VOption::New(Context, Value)
```

<a id="sym-1250194"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogVerseValidation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1250195"></a>

## Verse::FInitOrValidateUField::SetMetaData

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 14 · function

```
void Verse::FInitOrValidateUField::SetMetaData(bool bEnabled,FName MetaDataName,const TCHAR * MetaDataValue) const
```

AST · строки 14–49

```
16 Если (bEnabled)
18   Вызывает check(MetaDataValue)
19   Если (bIsValidating)
21     Объявляет — const FString* Value = Field->FindMetaData(MetaDataName);
22     Если (Value == nullptr || *Value != MetaDataValue)
24       Вызывает LogError(FString::Format(TEXT("'{0}:metadata:{1}' doesn't have the expected value.  Expected '{2}'"), {Field->GetName(), *MetaDataName.ToString(), MetaDataValue}))
28   Иначе
30     Вызывает Field->SetMetaData(MetaDataName, MetaDataValue)
33 Иначе
35   Если (bIsValidating)
37     Объявляет — const FString* Value = Field->FindMetaData(MetaDataName);
38     Если (Value != nullptr)
40       Вызывает LogError(FString::Format(TEXT("'{0}:metadata:{1}' has a value when none was expected."), {Field->GetName(), *MetaDataName.ToString()}))
44   Иначе
```

<a id="sym-1250196"></a>

## Verse::FInitOrValidateUEnum::SetEnums

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 52 · function

```
void Verse::FInitOrValidateUEnum::SetEnums(TArray<TPair<FName,int64>> & InNames,UEnum::ECppForm InCppForm,UEnum::EUnderlyingType InUnderlyingType) const
```

AST · строки 52–88

```
54 Если (bIsValidating)
56   Объявляет — UEnum* Enum = GetUEnum();
57   Вызывает CheckValueMismatch(Enum->GetCppForm(), InCppForm, TEXT("CppForm"))
58   Вызывает CheckValueMismatch(Enum->GetUnderlyingType(), InUnderlyingType, TEXT("UnderlyingType"))
60   Объявляет — int32 ExistingCount = Enum->NumEnums();
61   Объявляет — TMap<FName, int64> ExistingValues;
62   Вызывает ExistingValues.Reserve(ExistingCount)
63   Цикл — for (int32 Index = 0; Index < ExistingCount; ++Index)
65     Вызывает ExistingValues.Emplace(Enum->GetNameByIndex(Index), Enum->GetValueByIndex(Index))
70   Перебор — for (const TPair<FName, int64>& Name : InNames)
72     Объявляет — const int64* ExistingValue = ExistingValues.Find(Name.Key);
73     Если (ExistingValue == nullptr)
75       Вызывает LogError(FString::Format(TEXT("'{0}:Names:{1}' is expected but not found"), {Field->GetName(), *Name.Key.ToString()}))
78     Иначе
78       Если (*ExistingValue != Name.Value)
80         Вызывает LogValueMismatch(*ExistingValue, Name.Value, TEXT("Names"), *Name.Key.ToString())
84 Иначе
86   Вызывает GetUEnum()->SetEnums(InNames, InCppForm, InUnderlyingType, EEnumFlags::None, UEnum::EAddMaxKeyIfMissing::Yes)
```

<a id="sym-1250197"></a>

## Verse::FInitOrValidateUStruct::SetSuperStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 90 · function

```
void Verse::FInitOrValidateUStruct::SetSuperStruct(UClass * SuperStruct) const
```

AST · строки 90–102

```
92 Объявляет — UStruct* Struct = GetUStruct();
93 Если (bIsValidating)
95   Вызывает CheckValueMismatch(Struct->GetSuperStruct(), SuperStruct, TEXT("SuperStruct"))
97 Иначе
99   Вызывает Struct->SetSuperStruct(SuperStruct)
100   Записывает в Struct->PropertyLink значение SuperStruct->PropertyLink
```

<a id="sym-1250198"></a>

## Verse::FInitOrValidateUVerseStruct::SetVerseClassFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 104 · function

```
void Verse::FInitOrValidateUVerseStruct::SetVerseClassFlags(uint32 ClassFlags,bool bSetFlags,const TCHAR * What) const
```

AST · строки 104–117

```
106 Объявляет — UVerseStruct* VerseStruct = GetUVerseStruct();
107 Объявляет — uint32 Value = bSetFlags ? ClassFlags : 0;
109 Если (bIsValidating)
111   Вызывает CheckValueMismatch((VerseStruct->VerseClassFlags & ClassFlags) != 0, Value != 0, TEXT("VerseStructFlag"), What)
113 Иначе
115   Записывает в VerseStruct->VerseClassFlags значение (VerseStruct->VerseClassFlags & ~ClassFlags) | Value
```

<a id="sym-1250199"></a>

## Verse::FInitOrValidateUVerseStruct::ForceVerseClassFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 119 · function

```
void Verse::FInitOrValidateUVerseStruct::ForceVerseClassFlags(uint32 ClassFlags,bool bSetFlags) const
```

AST · строки 119–124

```
121 Объявляет — UVerseStruct* VerseStruct = GetUVerseStruct();
122 Объявляет — uint32 Value = bSetFlags ? ClassFlags : 0;
123 Записывает в VerseStruct->VerseClassFlags значение (VerseStruct->VerseClassFlags & ~ClassFlags) | Value
```

<a id="sym-1250200"></a>

## Verse::FInitOrValidateUClass::SetClassFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 126 · function

```
void Verse::FInitOrValidateUClass::SetClassFlags(EClassFlags ClassFlags,bool bSetFlags,const TCHAR * What) const
```

AST · строки 126–139

```
128 Объявляет — UClass* Class = GetUClass();
129 Объявляет — EClassFlags Value = bSetFlags ? ClassFlags : CLASS_None;
131 Если (bIsValidating)
133   Вызывает CheckValueMismatch((Class->ClassFlags & ClassFlags) != 0, Value != 0, TEXT("ClassFlag"), What)
135 Иначе
137   Записывает в Class->ClassFlags значение (Class->ClassFlags & ~ClassFlags) | Value
```

<a id="sym-1250201"></a>

## Verse::FInitOrValidateUClass::SetClassFlagsNoValidate

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 141 · function

```
void Verse::FInitOrValidateUClass::SetClassFlagsNoValidate(EClassFlags ClassFlags,bool bSetFlags) const
```

AST · строки 141–149

```
143 Если (!bIsValidating)
145   Объявляет — UClass* Class = GetUClass();
146   Объявляет — EClassFlags Value = bSetFlags ? ClassFlags : CLASS_None;
147   Записывает в Class->ClassFlags значение (Class->ClassFlags & ~ClassFlags) | Value
```

<a id="sym-1250202"></a>

## Verse::FInitOrValidateUVerseClass::SetVerseClassFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 151 · function

```
void Verse::FInitOrValidateUVerseClass::SetVerseClassFlags(uint32 ClassFlags,bool bSetFlags,const TCHAR * What) const
```

AST · строки 151–164

```
153 Объявляет — UVerseClass* VerseClass = GetUVerseClass();
154 Объявляет — uint32 Value = bSetFlags ? ClassFlags : 0;
156 Если (bIsValidating)
158   Вызывает CheckValueMismatch((VerseClass->SolClassFlags & ClassFlags) != 0, Value != 0, TEXT("VerseClassFlag"), What)
160 Иначе
162   Записывает в VerseClass->SolClassFlags значение (VerseClass->SolClassFlags & ~ClassFlags) | Value
```

<a id="sym-1250203"></a>

## Verse::FInitOrValidateUVerseClass::ForceVerseClassFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 166 · function

```
void Verse::FInitOrValidateUVerseClass::ForceVerseClassFlags(uint32 ClassFlags,bool bSetFlags) const
```

AST · строки 166–171

```
168 Объявляет — UVerseClass* VerseClass = GetUVerseClass();
169 Объявляет — uint32 Value = bSetFlags ? ClassFlags : 0;
170 Записывает в VerseClass->SolClassFlags значение (VerseClass->SolClassFlags & ~ClassFlags) | Value
```

<a id="sym-1250204"></a>

## Verse::FInitOrValidateUVerseClass::AddInterface

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 173 · function

```
bool Verse::FInitOrValidateUVerseClass::AddInterface(UClass * InterfaceClass,EAddInterfaceType InterfaceType)
```

AST · строки 173–212

```
175 Объявляет — UVerseClass* VerseClass = GetUVerseClass();
177 Если (bIsValidating)
179   Если (Interfaces.Contains(InterfaceClass))
181     Возвращает false
184   Вызывает Interfaces.Emplace(InterfaceClass)
186   Если (InterfaceType == EAddInterfaceType::Direct)
188     Вызывает check(!DirectInterfaces.Contains(InterfaceClass))
189     Вызывает DirectInterfaces.Emplace(InterfaceClass)
191   Возвращает true
193 Иначе
195   Если (VerseClass->Interfaces.ContainsByPredicate([InterfaceClass](const FImplementedInterface& Interface) { return Interface.Class == InterfaceClass; }))
197     Возвращает false
202   Вызывает VerseClass->Interfaces.Emplace(InterfaceClass, 0, false)
204   Если (InterfaceType == EAddInterfaceType::Direct)
206     Объявляет — UVerseClass* InterfaceVerseClass = CastChecked<UVerseClass>(InterfaceClass);
207     Вызывает check(!VerseClass->DirectInterfaces.Contains(InterfaceVerseClass))
208     Вызывает VerseClass->DirectInterfaces.Emplace(CastChecked<UVerseClass>(InterfaceVerseClass))
210   Возвращает true
```

<a id="sym-1250205"></a>

## Verse::FInitOrValidateUVerseClass::AddInterface::__anon83c6f1280102

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 195 · function

```
Verse::FInitOrValidateUVerseClass::AddInterface::__anon83c6f1280102(const FImplementedInterface& Interface)
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — [InterfaceClass]
195 Возвращает Interface.Class == InterfaceClass
```

<a id="sym-1250206"></a>

## Verse::FInitOrValidateUVerseClass::ValidateInterfaces

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 214 · function

```
void Verse::FInitOrValidateUVerseClass::ValidateInterfaces()
```

AST · строки 214–255

```
216 Если (!bIsValidating)
218   Завершает вызов без значения
221 Объявляет — UVerseClass* VerseClass = GetUVerseClass();
224 Перебор — for (const UClass* InterfaceClass : Interfaces)
226   Если (!VerseClass->Interfaces.ContainsByPredicate([InterfaceClass](const FImplementedInterface& Interface) { return Interface.Class == InterfaceClass; }))
228     Вызывает LogError(FString::Format(TEXT("'{0}:Interfaces' is missing the expected interface '%s'"), {Field->GetName(), FormatValue(InterfaceClass)}))
234 Объявляет — bool bMismatch = false;
235 Перебор — for (const UClass* InterfaceClass : DirectInterfaces)
237   Если (!VerseClass->DirectInterfaces.Contains(InterfaceClass))
239     Записывает в bMismatch значение true
240     Вызывает LogError(FString::Format(TEXT("'{0}:DirectInterfaces' is missing the expected direct interface '%s'"), {Field->GetName(), FormatValue(InterfaceClass)}))
244 Если (bMismatch)
246   Перебор — for (const UClass* InterfaceClass : VerseClass->DirectInterfaces)
248     Если (!DirectInterfaces.Contains(InterfaceClass))
250       Вызывает LogError(FString::Format(TEXT("'{0}:DirectInterfaces' has the unexpected direct interface '%s'"), {Field->GetName(), FormatValue(InterfaceClass)}))
```

<a id="sym-1250207"></a>

## Verse::FInitOrValidateUVerseClass::ValidateInterfaces::__anon83c6f1280202

Source/Runtime/CoreUObject/Private/VerseVM/VVMTypeInitOrValidate.cpp, строка 226 · function

```
Verse::FInitOrValidateUVerseClass::ValidateInterfaces::__anon83c6f1280202(const FImplementedInterface& Interface)
```

Лямбда AST · строки 226–226

```
226 Захват лямбды — [InterfaceClass]
226 Возвращает Interface.Class == InterfaceClass
```

<a id="sym-1250208"></a>

## Verse::CodeGen::Private::ConstructUVerseClassNoInit

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 17 · function

```
void Verse::CodeGen::Private::ConstructUVerseClassNoInit(const TCHAR * PackageName,const TCHAR * Name,UClass * & ReturnClass,void (* RegisterNativeFunc)(),uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InConfigName,UClass::ClassConstructorType InClassConstructor,UClass::ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions,UClass::StaticClassFunctionType InSuperClassFn,UClass::StaticClassFunctionType InWithinClassFn)
```

AST · строки 17–51

```
33 Вызывает UECodeGen_Private::ConstructUClassNoInitHelper<UVerseClass>( PackageName, Name, ReturnClass, RegisterNativeFunc, InSize, InAlignment, InClassFlags, InClassCastFlags, InConfigName, InClassConstructor, InClassVTableHelperCtorCaller, MoveTemp(InCppClassStaticFunctions), InSuperClassFn, InWithinClassFn, [](UVerseClass* VerseClass) { VerseClass->SolClassFlags |= VCLASS_UHTNative; })
```

<a id="sym-1250209"></a>

## Verse::CodeGen::Private::ConstructUVerseClassNoInit::__anonb1434f560102

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 48 · function

```
Verse::CodeGen::Private::ConstructUVerseClassNoInit::__anonb1434f560102(UVerseClass* VerseClass)
```

Лямбда AST · строки 48–50

```
48 Захват лямбды — []
49 Обновляет VerseClass->SolClassFlags операцией |= с VCLASS_UHTNative
```

<a id="sym-1250210"></a>

## Verse::CodeGen::Private::ConstructUVerseEnum

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 53 · function

```
void Verse::CodeGen::Private::ConstructUVerseEnum(UEnum * & OutEnum,const UECodeGen_Private::FVerseEnumParams & Params)
```

AST · строки 53–60

```
55 Вызывает UECodeGen_Private::ConstructUEnumHelper<UVerseEnum>(OutEnum, Params, [](UVerseEnum* VerseEnum, const UECodeGen_Private::FVerseEnumParams& Params) { EnumAddFlags(VerseEnum->VerseEnumFlags, EVerseEnumFlags::UHTNative); VerseEnum->QualifiedName = Params.QaulifiedName; VerseEnum->SetNativeTypeDesc(Params.NativeTypeDesc); })
```

<a id="sym-1250211"></a>

## Verse::CodeGen::Private::ConstructUVerseEnum::__anonb1434f560202

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 55 · function

```
Verse::CodeGen::Private::ConstructUVerseEnum::__anonb1434f560202(UVerseEnum* VerseEnum, const UECodeGen_Private::FVerseEnumParams& Params)
```

Лямбда AST · строки 55–59

```
55 Захват лямбды — []
56 Вызывает EnumAddFlags(VerseEnum->VerseEnumFlags, EVerseEnumFlags::UHTNative)
57 Записывает в VerseEnum->QualifiedName значение Params.QaulifiedName
58 Вызывает VerseEnum->SetNativeTypeDesc(Params.NativeTypeDesc)
```

<a id="sym-1250212"></a>

## Verse::CodeGen::Private::ConstructUVerseStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 62 · function

```
void Verse::CodeGen::Private::ConstructUVerseStruct(UScriptStruct * & OutStruct,const UECodeGen_Private::FVerseStructParams & Params)
```

AST · строки 62–70

```
64 Вызывает UECodeGen_Private::ConstructUScriptStructHelper<UVerseStruct>(OutStruct, Params, [](UVerseStruct* VerseStruct, const UECodeGen_Private::FVerseStructParams& Params) { VerseStruct->VerseClassFlags |= VCLASS_UHTNative | Params.VerseClassFlags; VerseStruct->Guid = FGuid(FCrc::Strihash_DEPRECATED(*VerseStruct->GetName()), GetTypeHash(VerseStruct->GetPackage()->GetName()), 0, 0); VerseStruct->QualifiedName = Params.QaulifiedName; VerseStruct->SetNativeTypeDesc(Params.NativeTypeDesc); })
```

<a id="sym-1250213"></a>

## Verse::CodeGen::Private::ConstructUVerseStruct::__anonb1434f560302

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 64 · function

```
Verse::CodeGen::Private::ConstructUVerseStruct::__anonb1434f560302(UVerseStruct* VerseStruct, const UECodeGen_Private::FVerseStructParams& Params)
```

Лямбда AST · строки 64–69

```
64 Захват лямбды — []
65 Обновляет VerseStruct->VerseClassFlags операцией |= с VCLASS_UHTNative | Params.VerseClassFlags
66 Записывает в VerseStruct->Guid значение FGuid(FCrc::Strihash_DEPRECATED(*VerseStruct->GetName()), GetTypeHash(VerseStruct->GetPackage()->GetName()), 0, 0)
67 Записывает в VerseStruct->QualifiedName значение Params.QaulifiedName
68 Вызывает VerseStruct->SetNativeTypeDesc(Params.NativeTypeDesc)
```

<a id="sym-1250214"></a>

## Verse::CodeGen::Private::ConstructUVerseFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 72 · function

```
void Verse::CodeGen::Private::ConstructUVerseFunction(UFunction ** SingletonPtr,const UECodeGen_Private::FVerseFunctionParams & Params)
```

AST · строки 72–85

```
74 Вызывает UECodeGen_Private::ConstructUFunctionHelper<UVerseFunction>(*SingletonPtr, Params, SingletonPtr, [](UObject* Outer, UFunction* Super, FName FuncName, const UECodeGen_Private::FVerseFunctionParams& Params) -> UFunction* { UVerseFunction* NewFunction = new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) UVerseFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize); NewFunction->AlternateName = FName(UTF8_TO_TCHAR(Params.AlternateName)); NewFunction->VerseFunctionFlags |= EVerseFunctionFlags::UHTNative; return NewFunction; })
```

<a id="sym-1250215"></a>

## Verse::CodeGen::Private::ConstructUVerseFunction::__anonb1434f560402

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 75 · function

```
UFunction * Verse::CodeGen::Private::ConstructUVerseFunction::__anonb1434f560402(UObject* Outer, UFunction* Super, FName FuncName, const UECodeGen_Private::FVerseFunctionParams& Params)
```

Лямбда AST · строки 75–84

```
75 Захват лямбды — []
76 Объявляет — UVerseFunction* NewFunction = new (EC_InternalUseOnlyConstructor, Outer, FuncName, Params.ObjectFlags) UVerseFunction( FObjectInitializer(), Super, Params.FunctionFlags, Params.StructureSize);
81 Записывает в NewFunction->AlternateName значение FName(UTF8_TO_TCHAR(Params.AlternateName))
82 Обновляет NewFunction->VerseFunctionFlags операцией |= с EVerseFunctionFlags::UHTNative
83 Возвращает NewFunction
```

<a id="sym-1250216"></a>

## Verse::CodeGen::Private::ConstructUVerseClass

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 87 · function

```
void Verse::CodeGen::Private::ConstructUVerseClass(UClass * & OutClass,const UECodeGen_Private::FVerseClassParams & Params)
```

AST · строки 87–112

```
89 Вызывает UECodeGen_Private::ConstructUClassHelper<UVerseClass>(OutClass, Params, [](UVerseClass* VerseClass, const UECodeGen_Private::FVerseClassParams& Params) { if (int32 NumImplementedInterfaces = Params.NumImplementedInterfaces) { for (const UECodeGen_Private::FImplementedInterfaceParams *ImplementedInterface = Params.ImplementedInterfaceArray, *ImplementedInterfaceEnd = ImplementedInterface + NumImplementedInterfaces; ImplementedInterface != ImplementedInterfaceEnd; ++ImplementedInterface) { if (ImplementedInterface->bDirectInterface) { UClass* (*ClassFunc)(ETypeConstructPhase) = ImplementedInterface->ClassFunc; UClass* InterfaceClass = ClassFunc ? ClassFunc(ETypeConstructPhase::Outer) : nullptr; if (InterfaceClass != nullptr) { VerseClass->DirectInterfaces.Add(CastChecked<UVerseClass>(InterfaceClass)); } } } } VerseClass->PackageRelativeVersePath = UTF8_TO_TCHAR(Params.PackageRelativeVersePath); VerseClass->MangledPackageVersePath = FName(UTF8_TO_TCHAR(Params.MangledPackageVersePath)); VerseClass->SolClassFlags |= Params.VerseClassFlags; VerseClass->SetNativeTypeDesc(Params.NativeTypeDesc); })
```

<a id="sym-1250217"></a>

## Verse::CodeGen::Private::ConstructUVerseClass::__anonb1434f560502

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 89 · function

```
Verse::CodeGen::Private::ConstructUVerseClass::__anonb1434f560502(UVerseClass* VerseClass, const UECodeGen_Private::FVerseClassParams& Params)
```

Лямбда AST · строки 89–111

```
89 Захват лямбды — []
90 Если (int32 NumImplementedInterfaces = Params.NumImplementedInterfaces)
92   Цикл — for (const UECodeGen_Private::FImplementedInterfaceParams *ImplementedInterface = Params.ImplementedInterfaceArray, *ImplementedInterfaceEnd = ImplementedInterface + NumImplementedInterfaces; ImplementedInterface != ImplementedInterfaceEnd; ++ImplementedInterface)
95     Если (ImplementedInterface->bDirectInterface)
97       Операция — UClass* (*ClassFunc)(ETypeConstructPhase) = ImplementedInterface->ClassFunc
98       Объявляет — UClass* InterfaceClass = ClassFunc ? ClassFunc(ETypeConstructPhase::Outer) : nullptr;
99       Если (InterfaceClass != nullptr)
101         Вызывает VerseClass->DirectInterfaces.Add(CastChecked<UVerseClass>(InterfaceClass))
107 Записывает в VerseClass->PackageRelativeVersePath значение UTF8_TO_TCHAR(Params.PackageRelativeVersePath)
108 Записывает в VerseClass->MangledPackageVersePath значение FName(UTF8_TO_TCHAR(Params.MangledPackageVersePath))
109 Обновляет VerseClass->SolClassFlags операцией |= с Params.VerseClassFlags
110 Вызывает VerseClass->SetNativeTypeDesc(Params.NativeTypeDesc)
```

<a id="sym-1250218"></a>

## Verse::CodeGen::Private::RegisterVerseCallableThunks

Source/Runtime/CoreUObject/Private/VerseVM/VVMUECodeGen.cpp, строка 115 · function

```
void Verse::CodeGen::Private::RegisterVerseCallableThunks(UClass * Class,const FVerseCallableThunk * InThunks,uint32 InNumThunks)
```

AST · строки 115–119

```
117 Объявляет — UVerseClass* VerseClass = static_cast<UVerseClass*>(Class);
118 Вызывает VerseClass->SetVerseCallableThunks(InThunks, InNumThunks)
```

<a id="sym-1250219"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 19 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VUniqueString)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250220"></a>

## Verse::DEFINE_TRIVIAL_VISIT_REFERENCES

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 20 · prototype

```
Verse::DEFINE_TRIVIAL_VISIT_REFERENCES(VUniqueString)
```

[Одноимённые определения макроса](macros.md#macro-452)

<a id="sym-1250221"></a>

## Verse::VUniqueString::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 25 · function

```
void Verse::VUniqueString::SerializeLayout(FAllocationContext Context,VUniqueString * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 25–38

```
27 Объявляет — FUtf8String String;
28 Если (!Visitor.IsLoading())
30   Записывает в String значение This->AsStringView()
33 Вызывает Visitor.Visit(String, TEXT("Value"))
34 Если (Visitor.IsLoading())
36   Записывает в This значение &VUniqueString::New(Context, String)
```

<a id="sym-1250222"></a>

## Verse::VUniqueString::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 40 · function

```
void Verse::VUniqueString::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1250223"></a>

## Verse::VStringInternPool::Intern

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 44 · function

```
VUniqueString & Verse::VStringInternPool::Intern(FAllocationContext Context,FUtf8StringView String)
```

Границы Ctags · строки 44–60

```
46 Объявляет — UE::TUniqueLock Lock(Mutex);
47 Если (TWeakBarrier<VUniqueString>* UniqueStringEntry = UniqueStrings.Find(String))
51   Если (VUniqueString* UniqueString = UniqueStringEntry->Get(Context))
53     Возвращает *UniqueString
57 Объявляет — VUniqueString& UniqueString = VUniqueString::Make(Context, String);
58 Вызывает UniqueStrings.Add(TWeakBarrier<VUniqueString>(UniqueString))
59 Возвращает UniqueString
```

<a id="sym-1250224"></a>

## Verse::VStringInternPool::ConductCensus

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 62 · function

```
void Verse::VStringInternPool::ConductCensus()
```

AST · строки 62–74

```
64 Объявляет — UE::TUniqueLock Lock(Mutex);
65 Цикл — for (auto It = UniqueStrings.CreateIterator(); It; ++It)
69   Если (It->ClearWeakDuringCensus())
71     Вызывает It.RemoveCurrent()
```

<a id="sym-1250225"></a>

## Verse::VUniqueStringSet::Equals

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 76 · function

```
bool Verse::VUniqueStringSet::Equals(const VUniqueStringSet & Other) const
```

AST · строки 76–90

```
78 Если (Num() != Other.Num())
80   Возвращает false
82 Перебор — for (const TWriteBarrier<VUniqueString>& String : *this)
84   Если (!Other.IsValidId(Other.FindId(String->AsStringView())))
86     Возвращает false
89 Возвращает true
```

<a id="sym-1250226"></a>

## Verse::VUniqueStringSetInternPool::Intern

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 92 · function

```
VUniqueStringSet & Verse::VUniqueStringSetInternPool::Intern(FAllocationContext Context,const TSet<VUniqueString * > & InSet)
```

Границы Ctags · строки 92–108

```
94 Объявляет — UE::TUniqueLock Lock(Mutex);
95 Если (TWeakBarrier<VUniqueStringSet>* UniqueSet = Sets.Find({InSet}))
99   Если (VUniqueStringSet* CurrentSet = UniqueSet->Get(Context))
101     Возвращает *CurrentSet
105 Объявляет — VUniqueStringSet& UniqueStringSet = VUniqueStringSet::Make(Context, InSet);
106 Вызывает Sets.Add({UniqueStringSet})
107 Возвращает UniqueStringSet
```

<a id="sym-1250227"></a>

## Verse::VUniqueStringSetInternPool::ConductCensus

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 110 · function

```
void Verse::VUniqueStringSetInternPool::ConductCensus()
```

AST · строки 110–122

```
112 Объявляет — UE::TUniqueLock Lock(Mutex);
113 Цикл — for (auto It = Sets.CreateIterator(); It; ++It)
117   Если (It->ClearWeakDuringCensus())
119     Вызывает It.RemoveCurrent()
```

<a id="sym-1250228"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 126 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VUniqueStringSet)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250229"></a>

## Verse::VUniqueStringSet::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 132 · function

```
void Verse::VUniqueStringSet::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 132–136

```
135 Вызывает Visitor.Visit(Strings, TEXT("Strings"))
```

<a id="sym-1250230"></a>

## Verse::VUniqueStringSet::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMUniqueString.cpp, строка 138 · function

```
void Verse::VUniqueStringSet::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 138–151

```
140 Объявляет — int Index = 0;
141 Перебор — for (auto& CurrentString : *this)
143   Если (Index++ != 0)
145     Вызывает Builder.Append(UTF8TEXT(", "))
147   Вызывает Builder.Append(UTF8TEXT("("))
148   Вызывает CurrentString->AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
149   Вызывает Builder.Append(UTF8TEXT(")"))
```

<a id="sym-1250231"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 19 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VValueObject)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250232"></a>

## Verse::VValueObject::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 23 · function

```
void Verse::VValueObject::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 23–27

```
25 Объявляет — const VEmergentType* EmergentType = GetEmergentType();
26 Вызывает Visitor.Visit(GetFieldData(*EmergentType->CppClassInfo), EmergentType->Shape->NumIndexedFields, TEXT("IndexedFields"))
```

<a id="sym-1250233"></a>

## Verse::VValueObject::EqualImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 29 · function

```
ECompares Verse::VValueObject::EqualImpl(FAllocationContext Context,VCell * Other,const TFunction<void (VValue,VValue)> & HandlePlaceholder)
```

AST · строки 29–101

```
31 Если (!IsStruct())
34   Если (this == Other)
36     Возвращает ECompares::Eq
38   Объявляет — VValueObject* OtherValueObject = Other->DynamicCast<VValueObject>();
39   Если (!OtherValueObject)
41     Возвращает ECompares::Neq
43   Если (OtherValueObject->IsStruct())
45     Возвращает ECompares::Neq
47   Объявляет — VClass& Class = GetClass();
48   Если (&Class != &OtherValueObject->GetClass())
50     Возвращает ECompares::Neq
52   Если (Class.IsUnique())
54     Возвращает ECompares::Neq
56   Возвращает ECompares::Undecidable
59 Если (!Other->IsA<VObject>())
61   Возвращает ECompares::Neq
64 Объявляет — VEmergentType* EmergentType = GetEmergentType();
65 Объявляет — const VEmergentType* OtherEmergentType = Other->GetEmergentType();
67 Если (EmergentType->Type != OtherEmergentType->Type)
69   Возвращает ECompares::Neq
72 Если (EmergentType->Shape->Fields.Num() != OtherEmergentType->Shape->Fields.Num())
74   Возвращает ECompares::Neq
78 Объявляет — VObject& OtherObject = Other->StaticCast<VObject>();
79 Цикл — for (VShape::FieldsMap::TConstIterator It = EmergentType->Shape->Fields.CreateConstIterator(); It; ++It)
81   Объявляет — FOpResult Field = LoadField(Context, *EmergentType, &It->Value);
82   Если (!Field.IsReturn())
84     Вызывает V_DIE_UNLESS(Field.IsError())
85     Возвращает ECompares::RuntimeError
88   Объявляет — FOpResult OtherField = OtherObject.LoadField(Context, *It.Key().Get());
89   Если (!OtherField.IsReturn())
91     Вызывает V_DIE_UNLESS(Field.IsError())
92     Возвращает ECompares::RuntimeError
95   Если (ECompares Cmp = VValue::Equal(Context, OtherField.Value, Field.Value, HandlePlaceholder); Cmp != ECompares::Eq)
97     Возвращает Cmp
100 Возвращает ECompares::Eq
```

<a id="sym-1250234"></a>

## Verse::VValueObject::GetTypeHashImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 104 · function

```
uint32 Verse::VValueObject::GetTypeHashImpl()
```

AST · строки 104–132

```
106 Если (!IsStruct())
108   Возвращает PointerHash(this)
111 Объявляет — const VEmergentType* EmergentType = GetEmergentType();
112 Объявляет — VRestValue* Data = GetFieldData(*EmergentType->CppClassInfo);
115 Объявляет — uint32 Result = PointerHash(EmergentType->Type.Get());
116 Цикл — for (VShape::FieldsMap::TConstIterator It = EmergentType->Shape->Fields.CreateConstIterator(); It; ++It)
119   Записывает в Result значение ::HashCombineFast(Result, GetTypeHash(It.Key()))
122   Если (It.Value().Type == EFieldType::Constant)
124     Записывает в Result значение ::HashCombineFast(Result, GetTypeHash(It.Value().Value))
126   Иначе
128     Записывает в Result значение ::HashCombineFast(Result, GetTypeHash(Data[It.Value().Index]))
131 Возвращает Result
```

<a id="sym-1250235"></a>

## Verse::VValueObject::MeltImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 134 · function

```
VValue Verse::VValueObject::MeltImpl(FAllocationContext Context)
```

AST · строки 134–177

```
136 Вызывает V_DIE_UNLESS(IsStruct())
138 Объявляет — VEmergentType& EmergentType = *GetEmergentType();
139 Объявляет — VEmergentType& NewEmergentType = EmergentType.GetOrCreateMeltTransition(Context);
141 Объявляет — VValueObject& NewObject = NewUninitialized(Context, NewEmergentType);
142 Вызывает NewObject.SetIsStruct()
143 Если (&EmergentType == &NewEmergentType)
145   Объявляет — VRestValue* Data = GetFieldData(*EmergentType.CppClassInfo);
146   Объявляет — VRestValue* TargetData = NewObject.GetFieldData(*EmergentType.CppClassInfo);
147   Объявляет — uint64 NumIndexedFields = EmergentType.Shape->NumIndexedFields;
148   Цикл — for (uint64 I = 0; I < NumIndexedFields; ++I)
150     Объявляет — VValue MeltResult = VValue::Melt(Context, Data[I].Get(Context));
151     Если (MeltResult.IsPlaceholder())
153       Возвращает MeltResult
156     Вызывает TargetData[I].Set(Context, MeltResult)
159 Иначе
161   Цикл — for (auto It = EmergentType.Shape->CreateFieldsIterator(); It; ++It)
163     Объявляет — FOpResult LoadResult = LoadField(Context, EmergentType, &It->Value);
164     Вызывает V_DIE_UNLESS(LoadResult.IsReturn())
166     Объявляет — VValue MeltResult = VValue::Melt(Context, LoadResult.Value);
167     Если (MeltResult.IsPlaceholder())
169       Возвращает MeltResult
171     Объявляет — FOpResult Result = NewObject.SetField<EWriteMode::NonTransactional>(Context, *It->Key.Get(), MeltResult);
172     Вызывает V_DIE_UNLESS(Result.IsReturn())
176 Возвращает VValue(NewObject)
```

<a id="sym-1250236"></a>

## Verse::VValueObject::FreezeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 179 · function

```
FOpResult Verse::VValueObject::FreezeImpl(FAllocationContext Context,VTask * Task)
```

AST · строки 179–208

```
181 Вызывает V_DIE_UNLESS(IsStruct())
183 Объявляет — VEmergentType& EmergentType = *GetEmergentType();
184 Объявляет — VValueObject& NewObject = NewUninitialized(Context, EmergentType);
185 Вызывает NewObject.SetIsStruct()
188 Объявляет — uint64 NumIndexedFields = EmergentType.Shape->NumIndexedFields;
189 Вызывает V_DIE_UNLESS(NumIndexedFields == EmergentType.Shape->GetNumFields())
191 Объявляет — VRestValue* Data = GetFieldData(*EmergentType.CppClassInfo);
192 Объявляет — VRestValue* TargetData = NewObject.GetFieldData(*EmergentType.CppClassInfo);
193 Цикл — for (uint64 I = 0; I != NumIndexedFields; ++I)
195   Объявляет — VValue FieldValue = UnwrapTransparentRef( Context, Data[I].Get(Context), Task, [&](VValue FieldValue) { AUTORTFM_SANITIZER_DISABLE_SCOPE(); Data[I].Set(Context, FieldValue); });
203   Объявляет — FOpResult Result = VValue::Freeze(Context, FieldValue, Task);
204   Вызывает V_DIE_UNLESS(Result.IsReturn())
205   Вызывает TargetData[I].Set(Context, Result.Value)
207 Вызывает V_RETURN(NewObject)
```

<a id="sym-1250237"></a>

## Verse::VValueObject::FreezeImpl::__anone450cbbb0102

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 199 · function

```
Verse::VValueObject::FreezeImpl::__anone450cbbb0102(VValue FieldValue)
```

Лямбда AST · строки 199–202

```
199 Захват лямбды — [&]
200 Вызывает AUTORTFM_SANITIZER_DISABLE_SCOPE()
201 Вызывает Data[I].Set(Context, FieldValue)
```

<a id="sym-1250238"></a>

## Verse::VValueObject::SerializeLayout

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 210 · function

```
void Verse::VValueObject::SerializeLayout(FAllocationContext Context,VValueObject * & This,FStructuredArchiveVisitor & Visitor)
```

AST · строки 210–229

```
212 Объявляет — uint32 NumIndexedFields = 0;
213 Если (!Visitor.IsLoading())
215   Объявляет — VEmergentType* EmergentType = This->GetEmergentType();
216   Записывает в NumIndexedFields значение EmergentType->Shape->NumIndexedFields
219 Вызывает Visitor.Visit(NumIndexedFields, TEXT("NumIndexedFields"))
220 Если (Visitor.IsLoading())
222   Объявляет — VEmergentType& TrivialEmergentType = GlobalTrivialEmergentType.Get(Context, true);
223   Записывает в This значение new (AllocateCell(Context, StaticCppClassInfo, NumIndexedFields)) VValueObject(Context, TrivialEmergentType)
224   Цикл — for (uint64 Index = 0; Index < NumIndexedFields; ++Index)
226     Операция — new (This->GetFieldData(StaticCppClassInfo) + Index) VRestValue()
```

<a id="sym-1250239"></a>

## Verse::VValueObject::SerializeImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMValueObject.cpp, строка 231 · function

```
void Verse::VValueObject::SerializeImpl(FAllocationContext Context,FStructuredArchiveVisitor & Visitor)
```

AST · строки 231–293

```
233 Объявляет — VClass* Class = nullptr;
234 Объявляет — TArray<TPair<TWriteBarrier<VUniqueString>, TWriteBarrier<VValue>>> Fields;
235 Если (!Visitor.IsLoading())
237   Объявляет — VEmergentType* EmergentType = GetEmergentType();
238   Записывает в Class значение &EmergentType->Type->StaticCast<VClass>()
239   Вызывает Fields.Reserve(EmergentType->Shape->NumIndexedFields)
240   Цикл — for (auto It = EmergentType->Shape->CreateFieldsIterator(); It; ++It)
242     Если (It->Value.Type == EFieldType::Offset)
244       Объявляет — TPair<TWriteBarrier<VUniqueString>, TWriteBarrier<VValue>>& Field = Fields.Emplace_GetRef();
245       Вызывает Field.Key.Set(Context, *It->Key)
246       Вызывает Field.Value.Set(Context, GetFieldData(StaticCppClassInfo)[It->Value.Index].Get(Context))
251 Вызывает Visitor.Visit(reinterpret_cast<VCell*&>(Class), TEXT("Class"))
252 Объявляет — int32 NumIndexedFields = Fields.Num();
253 Вызывает Visitor.Visit(NumIndexedFields, TEXT("NumIndexedFields"))
254 Если (Visitor.IsLoading())
256   Вызывает Fields.SetNum(NumIndexedFields)
258 Вызывает Visitor.Visit(Fields.GetData(), Fields.Num(), TEXT("Fields"))
259 Если (Visitor.IsLoading())
261   Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
263   Объявляет — TArray<VArchetype::VEntry> Entries;
264   Вызывает Entries.Reserve(Fields.Num())
265   Перебор — for (TPair<TWriteBarrier<VUniqueString>, TWriteBarrier<VValue>>& Field : Fields)
267     Вызывает Entries.Add(VArchetype::VEntry::ObjectField(Context, *Field.Key))
269   Объявляет — VArchetype& Archetype = VArchetype::New(Context, VValue(), Entries);
271   Объявляет — VEmergentType& EmergentType = Class->GetOrCreateEmergentTypeForVObject(Context, &StaticCppClassInfo, Archetype);
272   Вызывает SetEmergentType(Context, &EmergentType)
273   Если (Class->IsStruct())
275     Вызывает SetIsStruct()
277   Перебор — for (TPair<TWriteBarrier<VUniqueString>, TWriteBarrier<VValue>>& Field : Fields)
279     Объявляет — bool bCreated = CreateField(Context, *Field.Key);
280     Вызывает V_DIE_UNLESS(bCreated)
281     Объявляет — Verse::FOpResult Result = SetField<EWriteMode::NonTransactional>(Context, *Field.Key, Field.Value.Get());
282     Вызывает V_DIE_UNLESS(Result.IsReturn())
```

<a id="sym-1250240"></a>

## Verse::VInt::AppendDecimalToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 29 · function

```
void Verse::VInt::AppendDecimalToString(FUtf8StringBuilderBase & Builder,FAllocationContext Context) const
```

AST · строки 29–40

```
31 Если (IsInt64())
33   Объявляет — const int64 Int64 = AsInt64();
34   Операция — Builder << Int64
36 Иначе
38   Вызывает StaticCast<VHeapInt>().AppendDecimalToString(Builder, Context)
```

<a id="sym-1250241"></a>

## Verse::VInt::AppendHexToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 42 · function

```
void Verse::VInt::AppendHexToString(FUtf8StringBuilderBase & Builder) const
```

AST · строки 42–60

```
44 Если (IsInt64())
46   Объявляет — const int64 Int64 = AsInt64();
47   Если (Int64 < 0)
49     Вызывает Builder.Appendf(UTF8TEXT("-0x%x"), -Int64)
51   Иначе
53     Вызывает Builder.Appendf(UTF8TEXT("0x%x"), Int64)
56 Иначе
58   Вызывает StaticCast<VHeapInt>().AppendHexToString(Builder)
```

<a id="sym-1250242"></a>

## Verse::VValue::AppendToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 62 · function

```
void Verse::VValue::AppendToString(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth) const
```

AST с фрагментами · строки 62–158

```
65 Если (RecursionDepth > 10)
67   Операция — Builder << UTF8TEXT("\"...\"")
68   Завершает вызов без значения
71 Если (IsInt())
73   Если (IsCellFormat(Format) && (*this == VValue::EffectDoneMarker() || *this == VValue::CreateFieldMarker()))
75     Вызывает AsInt().AppendHexToString(Builder)
77   Иначе
79     Вызывает AsInt().AppendDecimalToString(Builder, Context)
82 Иначе
82   Если (IsCell())
84     Вызывает AsCell().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth)
86   Иначе
86     Если (VRef* Ref = ExtractTransparentRef())
88       Если (Format != EValueStringFormat::VerseSyntax)
90         Вызывает Builder.Append(UTF8TEXT("TransparentRef("))
92       Вызывает Ref->AppendToStringImpl(Context, Builder, Format, VisitedObjects, RecursionDepth)
93       Если (Format != EValueStringFormat::VerseSyntax)
95         Вызывает Builder.Append(UTF8TEXT(")"))
98     Иначе
98       Если (IsUObject())
100         Вызывает ::Verse::AppendToString(Builder, AsUObject(), Format, VisitedObjects, RecursionDepth)
102       Иначе
102         Если (IsPlaceholder())
104           Объявляет — VPlaceholder& Placeholder = AsPlaceholder();
105           Объявляет — VValue Pointee = Placeholder.Follow();
106           Если (Format == EValueStringFormat::VerseSyntax || Format == EValueStringFormat::Diagnostic)
108             Если (Pointee.IsPlaceholder())
110               Вызывает Builder.Append(UTF8TEXT("_"))
112             Иначе
114               Вызывает Pointee.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
117           Иначе
119             Вызывает Builder.Appendf(UTF8TEXT("Placeholder(0x%" PRIxPTR "->"), &Placeholder)
120             Если (Pointee.IsPlaceholder())
122               Вызывает Builder.Appendf(UTF8TEXT("0x%" PRIxPTR), &Pointee.AsPlaceholder())
124             Иначе
126               Вызывает Pointee.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth + 1)
128             Вызывает Builder.Append(TEXT(")"))
131         Иначе
133           Если (IsFloat())
135             Вызывает AppendDecimalToString(Builder, AsFloat())
137           Иначе
137             Если (IsChar())
139               Вызывает AppendVerseToString(Builder, AsChar())
141             Иначе
141               Если (IsChar32())
143                 Вызывает AppendVerseToString(Builder, AsChar32())
145               Иначе
145                 Если (IsRoot())
147                   Вызывает Builder.Appendf(UTF8TEXT("Root(%u)"), GetSplitDepth())
149                 Иначе
149                   Если (IsUninitialized())
151                     Вызывает Builder.Append(UTF8TEXT("Uninitialized"))
153                   Иначе
155                     Вызывает V_DIE("Unhandled Verse value encoding: 0x%" PRIxPTR, GetEncodedBits())
```

<a id="sym-1250243"></a>

## Verse::VRestValue::AppendToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 160 · function

```
void Verse::VRestValue::AppendToString(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth) const
```

AST · строки 160–163

```
162 Вызывает Value.Get().AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth)
```

<a id="sym-1250244"></a>

## Verse::VCell::AppendToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 165 · function

```
void Verse::VCell::AppendToString(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 165–216

```
168 Если (RecursionDepth > 10)
170   Операция — Builder << UTF8TEXT("\"...\"")
171   Завершает вызов без значения
176 Если (this == &GlobalFalse())
178   Операция — Builder << UTF8TEXT("false")
179   Завершает вызов без значения
181 Иначе
181   Если (this == &GlobalTrue())
183     Операция — Builder << UTF8TEXT("true")
184     Завершает вызов без значения
186   Иначе
186     Если (IsA<VVoidType>())
188       Операция — Builder << UTF8TEXT("void")
189       Завершает вызов без значения
192 Объявляет — VEmergentType* EmergentType = GetEmergentType();
194 Если (IsCellFormat(Format))
196   Объявляет — FString DebugName = EmergentType->CppClassInfo->DebugName();
197   Объявляет — FStringView DebugNameWithoutV = DebugName;
198   Если (DebugName[0] == TEXT('V'))
200     Записывает в DebugNameWithoutV значение DebugNameWithoutV.Mid(1)
202   Операция — Builder << DebugNameWithoutV
203   Если (Format == EValueStringFormat::CellsWithAddresses)
205     Вызывает Builder.Appendf(UTF8TEXT("@0x%p"), this)
207   Операция — Builder << UTF8TEXT('(')
210 Вызывает EmergentType->CppClassInfo->AppendToString(Context, this, Builder, Format, VisitedObjects, RecursionDepth)
212 Если (IsCellFormat(Format))
214   Операция — Builder << UTF8TEXT(')')
```

<a id="sym-1250245"></a>

## Verse::VCell::AppendToStringImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 218 · function

```
void Verse::VCell::AppendToStringImpl(FAllocationContext Context,FUtf8StringBuilderBase & Builder,EValueStringFormat Format,TSet<const void * > & VisitedObjects,uint32 RecursionDepth)
```

AST · строки 218–223

```
220 Операция — Builder << UTF8TEXT("\"")
221 Операция — Builder << GetEmergentType()->CppClassInfo->DebugName()
222 Операция — Builder << UTF8TEXT("\{}\"")
```

<a id="sym-1250246"></a>

## Verse::VValue::ToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 225 · function

```
FUtf8String Verse::VValue::ToString(FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth) const
```

AST с фрагментами · строки 225–234

```
228 Возвращает AutoRTFM::Open([&] AUTORTFM_DISABLE { TUtf8StringBuilder<64> Builder; TSet<const void*> VisitedObjects; AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth); return FUtf8String(Builder); })
```

<a id="sym-1250247"></a>

## Verse::VRestValue::ToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 236 · function

```
FUtf8String Verse::VRestValue::ToString(FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth) const
```

AST · строки 236–239

```
238 Возвращает Value.Get().ToString(Context, Format, RecursionDepth)
```

<a id="sym-1250248"></a>

## Verse::VCell::ToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 241 · function

```
FUtf8String Verse::VCell::ToString(FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth)
```

AST с фрагментами · строки 241–250

```
244 Возвращает AutoRTFM::Open([&] AUTORTFM_DISABLE { TUtf8StringBuilder<64> Builder; TSet<const void*> VisitedObjects; AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth); return FUtf8String(Builder); })
```

<a id="sym-1250249"></a>

## Verse::ToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 252 · function

```
FUtf8String Verse::ToString(VCell * Cell,FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth)
```

AST с фрагментами · строки 252–261

```
255 Возвращает AutoRTFM::Open([&] AUTORTFM_DISABLE { TUtf8StringBuilder<64> Builder; TSet<const void*> VisitedObjects; Cell->AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth); return FUtf8String(Builder); })
```

<a id="sym-1250250"></a>

## Verse::ToString

Source/Runtime/CoreUObject/Private/VerseVM/VVMValuePrinting.cpp, строка 263 · function

```
FUtf8String Verse::ToString(VValue Value,FAllocationContext Context,EValueStringFormat Format,uint32 RecursionDepth)
```

AST с фрагментами · строки 263–272

```
266 Возвращает AutoRTFM::Open([&] AUTORTFM_DISABLE { TUtf8StringBuilder<64> Builder; TSet<const void*> VisitedObjects; Value.AppendToString(Context, Builder, Format, VisitedObjects, RecursionDepth); return FUtf8String(Builder); })
```

<a id="sym-1250251"></a>

## Verse::VerseVM::Startup

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerse.cpp, строка 26 · function

```
void Verse::VerseVM::Startup()
```

AST · строки 26–69

```
28 Вызывает AutoRTFM::UnreachableIfClosed("#jira SOL-8415")
30 Вызывает FHeap::Initialize()
31 Объявляет — FRunningContext Context = FRunningContextPromise{};
33 Вызывает VCell::InitializeGlobals(Context)
35 Вызывает VEmergentTypeCreator::Initialize(Context)
36 Вызывает VFalse::InitializeGlobals(Context)
38 Вызывает VVoidType::Initialize(Context)
39 Вызывает VAnyType::Initialize(Context)
40 Вызывает VComparableType::Initialize(Context)
41 Вызывает VLogicType::Initialize(Context)
42 Вызывает VRationalType::Initialize(Context)
43 Вызывает VChar8Type::Initialize(Context)
44 Вызывает VChar32Type::Initialize(Context)
45 Вызывает VRangeType::Initialize(Context)
46 Вызывает VReferenceType::Initialize(Context)
47 Вызывает VFunctionType::Initialize(Context)
48 Вызывает VPersistableType::Initialize(Context)
50 Вызывает VFrame::InitializeGlobals(Context)
51 Вызывает VTask::InitializeGlobals(Context)
52 Вызывает VTask::BindStructTrivial(Context)
55 Ветка препроцессора — #if UE_AUTORTFM || defined(__INTELLISENSE__)
56   Вызывает AutoRTFM::ForTheRuntime::SetAutoRTFMRuntime(AutoRTFM::ForTheRuntime::EAutoRTFMEnabledState::AutoRTFM_Enabled)
60 Вызывает FVCellProperty::StaticClass()
61 Вызывает FVValueProperty::StaticClass()
62 Вызывает FVRestValueProperty::StaticClass()
64 Если (!GlobalProgram)
66   Вызывает GlobalProgram.Set(Context, &VProgram::New(Context, 32))
67   Вызывает VIntrinsics::Initialize(Context)
```

<a id="sym-1250252"></a>

## Verse::VerseVM::Shutdown

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerse.cpp, строка 71 · function

```
void Verse::VerseVM::Shutdown()
```

Передаёт управление FHeap::Deinitialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает FHeap::Deinitialize()
```

<a id="sym-1250253"></a>

## Verse::VerseVM::GetEngineEnvironment

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerse.cpp, строка 77 · function

```
IEngineEnvironment * Verse::VerseVM::GetEngineEnvironment()
```

AST · строки 77–80

```
79 Возвращает Private::GEngineEnvironment
```

<a id="sym-1250254"></a>

## Verse::VerseVM::SetEngineEnvironment

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerse.cpp, строка 82 · function

```
void Verse::VerseVM::SetEngineEnvironment(IEngineEnvironment * Environment)
```

AST · строки 82–86

```
84 Вызывает ensure(Environment == nullptr || Private::GEngineEnvironment == nullptr)
85 Записывает в Private::GEngineEnvironment значение Environment
```

<a id="sym-1250255"></a>

## Verse::VerseVM::IsUHTGeneratedVerseVNIObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerse.cpp, строка 88 · function

```
bool Verse::VerseVM::IsUHTGeneratedVerseVNIObject(UObject * Object)
```

AST · строки 88–110

```
90 Если (Object == nullptr)
92   Возвращает false
94 Иначе
94   Если (UVerseClass* VerseClass = Cast<UVerseClass>(Object))
96     Возвращает VerseClass->IsUHTNative()
98   Иначе
98     Если (UVerseStruct* VerseStruct = Cast<UVerseStruct>(Object))
100       Возвращает VerseStruct->IsUHTNative()
102     Иначе
102       Если (UVerseEnum* VerseEnum = Cast<UVerseEnum>(Object))
104         Возвращает VerseEnum->IsUHTNative()
106       Иначе
108         Возвращает false
```

<a id="sym-1250256"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 58 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogSolGeneratedClass,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1250257"></a>

## UVerseClass::UVerseClass

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 70 · function

```
UVerseClass::UVerseClass(EStaticConstructor,FName InName,uint32 InSize,uint32 InAlignment,EClassFlags InClassFlags,EClassCastFlags InClassCastFlags,const TCHAR * InClassConfigName,EObjectFlags InFlags,ClassConstructorType InClassConstructor,ClassVTableHelperCtorCallerType InClassVTableHelperCtorCaller,FUObjectCppClassStaticFunctions && InCppClassStaticFunctions)
```

AST · строки 70–95

```
82 Инициализирует — : Super( EC_StaticConstructor, InName, InSize, InAlignment, InClassFlags, InClassCastFlags, InClassConfigName, InFlags, InClassConstructor, InClassVTableHelperCtorCaller, MoveTemp(InCppClassStaticFunctions))
94 Пустое тело функции.
```

<a id="sym-1250258"></a>

## UVerseClass::UVerseClass

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 97 · function

```
UVerseClass::UVerseClass(const FObjectInitializer & ObjectInitializer)
```

AST · строки 97–100

```
98 Инициализирует — : Super(ObjectInitializer)
99 Пустое тело функции.
```

<a id="sym-1250259"></a>

## UVerseClass::GetVersePath

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 102 · function

```
UE::Core::FVersePath UVerseClass::GetVersePath() const
```

AST · строки 102–124

```
104 Ветка препроцессора — #if WITH_VERSE_BPVM
105   Если (MangledPackageVersePath.IsNone())
107     Возвращает {}
110   Объявляет — FString PackageVersePath = Verse::Names::Private::UnmangleCasedName(MangledPackageVersePath);
111   Объявляет — FString VersePath = PackageRelativeVersePath.IsEmpty() ? PackageVersePath : PackageVersePath / PackageRelativeVersePath;
112   Объявляет — UE::Core::FVersePath Result;
113   Вызывает ensure(UE::Core::FVersePath::TryMake(Result, MoveTemp(VersePath)))
114   Возвращает Result
116 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
117   Объявляет — TUtf8StringBuilder<Verse::Names::DefaultNameLength> ScopeName;
118   Вызывает Class->AppendScopeName(ScopeName)
120   Объявляет — UE::Core::FVersePath Result;
121   Вызывает ensure(UE::Core::FVersePath::TryMake(Result, FString(ScopeName)))
122   Возвращает Result
```

<a id="sym-1250260"></a>

## UVerseClass::GetPropertyLinkFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 126 · function

```
EStructPropertyLinkFlags UVerseClass::GetPropertyLinkFlags(UStruct * ContainerStruct,FProperty * Property) const
```

AST · строки 126–134

```
128 Объявляет — EStructPropertyLinkFlags OutFlags = Super::GetPropertyLinkFlags(ContainerStruct, Property);
129 Если (IsNativeBound() && ContainerStruct->IsA<UClass>())
131   Обновляет OutFlags операцией |= с EStructPropertyLinkFlags::NeverLinkDestructor_Internal
133 Возвращает OutFlags
```

<a id="sym-1250261"></a>

## UVerseClass::Link

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 136 · function

```
void UVerseClass::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST с фрагментами · строки 136–283

```
138 Вызывает Super::Link(Ar, bRelinkExistingProperties)
141 Ветка препроцессора — #if WITH_SERVER_CODE
142   Объявляет — UPackage* Package = GetPackage();
143   Объявляет — EVersePackageType PackageType;
144   Операция — (void)Verse::FPackageName::GetVersePackageNameFromUPackagePath(Package->GetFName(), &PackageType)
145   Если (PackageType != EVersePackageType::VNI)
147     Объявляет — TArray<FCoreRedirect> Redirects;
149     Объявляет — const FString& Name = GetName();
151     Объявляет — FString OldName{Name};
152     Вызывает OldName.ReplaceCharInline('-', '_', ESearchCase::CaseSensitive)
154     Объявляет — int32 Index;
155     Объявляет — FString OldShortName = Name.FindLastChar('-', Index) ? Name.RightChop(Index + 1) : Name;
157     Объявляет — TStringBuilder<Verse::Names::DefaultNameLength> OldPackageName(InPlace, Package->GetName(), '/', OldName);
158     Объявляет — TStringBuilder<Verse::Names::DefaultNameLength> PackageName(InPlace, Package->GetName());
159     Объявляет — TStringBuilder<Verse::Names::DefaultNameLength> OldFullName(InPlace, OldPackageName, '.', OldShortName);
160     Объявляет — TStringBuilder<Verse::Names::DefaultNameLength> FullName(InPlace, PackageName, '.', Name);
161     Вызывает Redirects.Emplace(ECoreRedirectFlags::Type_Class, OldFullName.ToString(), FullName.ToString())
163     Вызывает FCoreRedirects::AddRedirectList(Redirects, FullName.ToString())
167 Ветка препроцессора — #if WITH_VERSE_BPVM
168   Если (Ar.IsLoading())
171     Если (!FPlatformProperties::RequiresCookedData())
173       Перебор — for (UVerseClass* TaskClass : TaskClasses)
175         Если (TaskClass)
177           Вызывает Ar.Preload(TaskClass)
187 Если (IsNativeBound())
189   Объявляет — Verse::IEngineEnvironment* Environment = Verse::VerseVM::GetEngineEnvironment();
190   Вызывает ensure(Environment)
191   Ветка препроцессора — #if WITH_VERSE_BPVM
192     Вызывает Environment->TryBindVniType(this)
194   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
195     Вызывает Environment->TryBindVniType(&Class->GetPackage(), this)
199 Ветка препроцессора — #if WITH_VERSE_BPVM
200   Если (!IsUHTNative())
203     Перебор — for (const FNativeFunctionLookup& NativeFunctionLookup : NativeFunctionLookupTable)
205       Объявляет — UFunction* Function = FindFunctionByName(NativeFunctionLookup.Name);
206       Если (ensureMsgf(Function, TEXT("The function: %s could not be found, even though it should have been available!"), *NativeFunctionLookup.Name.ToString()))
208         Вызывает Function->SetNativeFunc(NativeFunctionLookup.Pointer)
209         Обновляет Function->FunctionFlags операцией |= с FUNC_Native
219 Если (Ar.IsLoading() || HasAnyClassFlags(CLASS_NewerVersionExists))
221   Вызывает AssembleReferenceTokenStream(bRelinkExistingProperties)
224 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
225   Если (Ar.IsLoading())
227     Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
229     Вызывает V_DIE_UNLESS_MSG(Class, "Missing VClass for %s. This class should have been created in-memory from a VClass, not loaded from a cooked package.", *GetFullName())
230     Вызывает SetShape(Context, Class->CreateShapeForExistingUStruct(Context))
237 Записывает в bNeedsDynamicSubobjectInstancing значение Verse::CVarUseDynamicSubobjectInstancing.GetValueOnAnyThread()
245 Объявляет — const bool bHasInstancedPropertySemantics = HasInstancedSemantics();
246 Если (bHasInstancedPropertySemantics && bNeedsDynamicSubobjectInstancing)
249   Записывает в bNeedsDynamicSubobjectInstancing значение false
255 Если (Ar.IsLoading())
257   Объявляет — const bool bHasDynamicInstancedReferenceSupport = !bHasInstancedPropertySemantics;
258   Если (bHasDynamicInstancedReferenceSupport && !bNeedsDynamicSubobjectInstancing)
261     Вызывает DisableDynamicInstancedReferenceSupport()
263   Ветка препроцессора — #if WITH_EDITOR && !UE_BUILD_SHIPPING
264     Операция — else { // In this case, dynamic subobject instancing is enabled, but the (cooked) class may have been packaged // with it disabled. We enable support in this case since it is an inheritable class trait (e.g. prefabs). // Note: This is restricted to the editor context, because we only need it to support testing/iteration, // where we might be running the editor against engine data (e.g. VNI types) cooked w/ the CVar turned off. if (!bHasDynamicInstancedReferenceSupport && bNeedsDynamicSubobjectInstancing) { EnableDynamicInstancedReferenceSupport(); } }
278   Если (HasTransientSubobjects())
280     Записывает в bNeedsPostLoadSubobjectInstancing значение true
```

<a id="sym-1250262"></a>

## UVerseClass::PreloadChildren

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 285 · function

```
void UVerseClass::PreloadChildren(FArchive & Ar)
```

AST · строки 285–299

```
287 Ветка препроцессора — #if WITH_VERSE_BPVM
291   Цикл — for (UField* Field = Children; Field; Field = Field->Next)
293     Если (!Cast<UFunction>(Field))
295       Вызывает Ar.Preload(Field)
```

<a id="sym-1250263"></a>

## UVerseClass::GetAuthoredNameForField

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 301 · function

```
FString UVerseClass::GetAuthoredNameForField(const FField * Field) const
```

AST · строки 301–320

```
303 Если (Field)
305   Ветка препроцессора — #if WITH_EDITORONLY_DATA
306     Объявляет — static const FName NAME_DisplayName("DisplayName");
307     Если (const FString* NativeDisplayName = Field->FindMetaData(NAME_DisplayName))
309       Возвращает *NativeDisplayName
311     Ветка препроцессора — #else
312       Если (CVar_UseAuthoredNameNonEditor)
314         Возвращает Verse::Names::UEPropToVerseName(Field->GetName())
319 Возвращает Super::GetAuthoredNameForField(Field)
```

<a id="sym-1250264"></a>

## UVerseClass::IsAsset

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 322 · function

```
bool UVerseClass::IsAsset() const
```

AST · строки 322–334

```
324 Ветка препроцессора — #if WITH_EDITOR
327   Если (UE::FPropertyBagRepository::IsPropertyBagPlaceholderType(this))
329     Возвращает false
333 Возвращает true
```

<a id="sym-1250265"></a>

## UVerseClass::GetPreloadDependencies

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 336 · function

```
void UVerseClass::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 336–354

```
338 Вызывает Super::GetPreloadDependencies(OutDeps)
342 Вызывает OutDeps.Add(GetSuperClass()->GetDefaultObject())
347 Если (IsNativeBound())
349   Перебор — for (UVerseClass* TaskClass : TaskClasses)
351     Вызывает OutDeps.Add(TaskClass)
```

<a id="sym-1250266"></a>

## UVerseClass::GetAssetRegistryTags

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 356 · function

```
void UVerseClass::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 356–397

```
358 Вызывает Super::GetAssetRegistryTags(Context)
360 Ветка препроцессора — #if WITH_EDITOR
363   Объявляет — FString NativeParentClassName;
364   Если (UClass* ParentClass = GetSuperClass())
367     Объявляет — UClass* NativeParentClass = ParentClass;
368     Цикл с условием — while (!NativeParentClass->HasAnyClassFlags(CLASS_Native | CLASS_Intrinsic))
370       Записывает в NativeParentClass значение NativeParentClass->GetSuperClass()
372     Записывает в NativeParentClassName значение FObjectPropertyBase::GetExportPath(NativeParentClass)
374   Иначе
376     Записывает в NativeParentClassName значение TEXT("None")
379   Вызывает Context.AddTag(FAssetRegistryTag(NativeParentClassTagName, MoveTemp(NativeParentClassName), FAssetRegistryTag::TT_Alphabetical))
382   Если (!MangledPackageVersePath.IsNone())
384     Вызывает Context.AddTag(FAssetRegistryTag(PackageVersePathTagName, Verse::Names::Private::UnmangleCasedName(MangledPackageVersePath), FAssetRegistryTag::TT_Alphabetical))
388   Вызывает Context.AddTag(FAssetRegistryTag(PackageRelativeVersePathTagName, PackageRelativeVersePath, FAssetRegistryTag::TT_Alphabetical))
392   Если (SolClassFlags & VCLASS_InternalCodegen)
394     Вызывает Context.AddTag(FAssetRegistryTag(Verse::InternalCodegenAssetRegistryTagName, TEXT("True"), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1250267"></a>

## UVerseClass::GetAssetRegistryTagMetadata

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 400 · function

```
void UVerseClass::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 400–422

```
402 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
405 Объявляет — FAssetRegistryTagMetadata Metadata;
406 Записывает в Metadata.DisplayName значение NSLOCTEXT("UVerseClass", "NativeParentClass", "Native Parent Class")
407 Записывает в Metadata.TooltipText значение NSLOCTEXT("UVerseClass", "NativeParentClassTooltip", "The native parent class of this type.")
408 Вызывает OutMetadata.Emplace(NativeParentClassTagName, MoveTemp(Metadata))
411 Объявляет — FAssetRegistryTagMetadata Metadata;
412 Записывает в Metadata.DisplayName значение NSLOCTEXT("UVerseClass", "PackageVersePath", "Package Verse Path")
413 Записывает в Metadata.TooltipText значение NSLOCTEXT("UVerseClass", "PackageVersePathTooltip", "The verse path of the package of this type.")
414 Вызывает OutMetadata.Emplace(PackageVersePathTagName, MoveTemp(Metadata))
417 Объявляет — FAssetRegistryTagMetadata Metadata;
418 Записывает в Metadata.DisplayName значение NSLOCTEXT("UVerseClass", "PackageRelativeVersePath", "Relative Package Verse Path")
419 Записывает в Metadata.TooltipText значение NSLOCTEXT("UVerseClass", "PackageRelativeVersePathTooltip", "The relative verse path of the package of this type.")
420 Вызывает OutMetadata.Emplace(PackageRelativeVersePathTagName, MoveTemp(Metadata))
```

<a id="sym-1250268"></a>

## NeedsInit

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 425 · function

```
bool NeedsInit(UObject * InObj)
```

AST · строки 425–439

```
427 Если (InObj->HasAnyFlags(RF_NeedPostLoad))
429   Возвращает false
431 Если (InObj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
433   Если (InObj->GetClass()->HasAnyFlags(RF_NeedPostLoad))
435     Возвращает false
438 Возвращает true
```

<a id="sym-1250269"></a>

## UVerseClass::PostInitInstance

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 441 · function

```
void UVerseClass::PostInitInstance(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

AST · строки 441–461

```
443 Вызывает Super::PostInitInstance(InObj, InstanceGraph)
445 Если ((SolClassFlags & EVerseClassFlags::VCLASS_HasVar) && Verse::FInstantiationScope::Context.bModuleTopLevel)
448   Вызывает RAISE_VERSE_RUNTIME_ERROR_FORMAT(::Verse::ERuntimeDiagnostic::ErrRuntime_UnimplementedGlobalVariable, TEXT("Allocating a variable (via instantiation of %s) at global scope is not yet implemented."), *GetVersePath().ToString())
449   Завершает вызов без значения
452 Если (NeedsInit(InObj))
454   Вызывает CallInitInstanceFunctions(InObj, InstanceGraph)
455   Вызывает AddSessionVars(InObj)
458 Ветка препроцессора — #if WITH_VERSE_BPVM
459   Вызывает AddPersistentVars(InObj)
```

<a id="sym-1250270"></a>

## UVerseClass::PostLoadInstance

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 463 · function

```
void UVerseClass::PostLoadInstance(UObject * InObj)
```

AST · строки 463–473

```
465 Вызывает Super::PostLoadInstance(InObj)
469 Ветка препроцессора — #if WITH_VERSE_BPVM
470   Вызывает CallInitInstanceFunctions(InObj, nullptr)
472 Вызывает AddSessionVars(InObj)
```

<a id="sym-1250271"></a>

## UVerseClass::SetupObjectInitializer

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 475 · function

```
void UVerseClass::SetupObjectInitializer(FObjectInitializer & ObjectInitializer) const
```

AST · строки 475–599

```
477 Вызывает Super::SetupObjectInitializer(ObjectInitializer)
479 Объявляет — UObject* Obj = ObjectInitializer.GetObj();
483 Если (Obj->HasAllFlags(RF_NeedLoad))
485   Вызывает Obj->SetFlags(Obj->GetOuter()->GetMaskedFlags(RF_PropagateToSubObjects))
512 Если (Obj == GetDefaultObject(/*bCreateIfNeeded =*/false))
514   Ветка препроцессора — #if WITH_VERSE_BPVM
516     Объявляет — const UObject* ObjArchetype = ObjectInitializer.GetArchetype();
517     Если (ObjArchetype)
520       Вызывает checkf(ObjArchetype->HasAnyFlags(RF_ClassDefaultObject) && ObjArchetype->GetClass() == Obj->GetClass()->GetSuperClass(), TEXT("SetupObjectInitializer for CDO (%s): The object archetype (%s) is not the parent class default object."), *Obj->GetPathName(), *ObjArchetype->GetPathName())
526       Вызывает checkf(!ObjArchetype->HasAnyFlags(RF_NeedLoad), TEXT("SetupObjectInitializer for CDO (%s): The object archetype (%s) is being loaded, but has not yet been fully serialized."), *Obj->GetPathName(), *ObjArchetype->GetPathName())
533       Перебор — for (const TFieldPath<FProperty>& FieldPath : PropertiesWrittenByInitCDO)
535         Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
538         Объявляет — const FProperty* Property = FieldPath.Get();
539         Если (!Property || !Property->ContainsObjectReference(EncounteredStructProps))
542           Переходит к следующей итерации — continue;
545         Вызывает ObjectInitializer.AddPropertyToSubobjectExclusionList(Property)
548     Ветка препроцессора — #elif WITH_VERSE_VM || defined(__INTELLISENSE__)
551       Если (Class)
554         Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
555         Объявляет — Verse::VArchetype& Archetype = *Class->Archetype;
556         Объявляет — Verse::VShape& VerseShape = const_cast<Verse::VRestValue&>(Shape).Get(Context).StaticCast<Verse::VShape>();
557         Цикл — for (uint32 Index = 0; Index < Archetype.NumEntries; ++Index)
559           Объявляет — Verse::VArchetype::VEntry& ArchetypeEntry = Archetype.Entries[Index];
560           Объявляет — const Verse::VShape::VEntry* Field = VerseShape.GetField(*ArchetypeEntry.Name);
561           Если (ArchetypeEntry.HasDefaultValueExpression() && Field->IsProperty())
563             Вызывает ObjectInitializer.AddPropertyToSubobjectExclusionList(Field->UProperty)
576   Цикл — for (FProperty* RefProp = RefLink; RefProp; RefProp = RefProp->NextRef)
578     Объявляет — const UVerseClass* OwnerAsVerseClass = RefProp->GetOwner<UVerseClass>();
579     Если (!OwnerAsVerseClass)
581       Переходит к следующей итерации — continue;
585     Объявляет — const TFieldPath<FProperty>* VerseFieldPtr = OwnerAsVerseClass->VerseFields.Find(RefProp);
586     Если (!VerseFieldPtr)
588       Переходит к следующей итерации — continue;
591     Объявляет — const FProperty* VerseField = VerseFieldPtr->Get();
592     Если (VerseField && !ObjectInitializer.IsPropertyInSubobjectExclusionList(VerseField))
595       Вызывает ObjectInitializer.AddPropertyToSubobjectExclusionList(VerseField)
```

<a id="sym-1250272"></a>

## VerseClassPrivate::TraverseSubobjectsInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 609 · prototype

```
void VerseClassPrivate::TraverseSubobjectsInternal(UObject * InObject,void * ContainerPtr,FProperty * RefProperty,const FString & Prefix,const TFunctionRef<void (UObject *,const FString &)> Operation,ETraverseSubobjectsFlag Flags)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250295)

<a id="sym-1250273"></a>

## VerseClassPrivate::TraverseValueInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 612 · prototype

```
AUTORTFM_DISABLE bool VerseClassPrivate::TraverseValueInternal(Verse::FAllocationContext Context,bool bTransactional,UObject * InObject,Verse::VValue Value,const FString & PropName,const FString & Prefix,int32 Index,ETraverseSubobjectsFlag Flags,const TFunctionRef<void (UObject *,const FString &)> Operation)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 801](symbols-1251.md#sym-1250282) · [строка 1499](symbols-1251.md#sym-1250303)

<a id="sym-1250274"></a>

## UVerseClass::CanCreateInstanceDataObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 620 · function

```
bool UVerseClass::CanCreateInstanceDataObject() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 620–623

```
622 Возвращает true
```

<a id="sym-1250275"></a>

## UVerseClass::SerializeDefaultObject

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 625 · function

```
void UVerseClass::SerializeDefaultObject(UObject * Object,FStructuredArchive::FSlot Slot)
```

AST · строки 625–630

```
627 Вызывает Super::SerializeDefaultObject(Object, Slot)
629 Вызывает TrackDefaultInitializedProperties(Object)
```

<a id="sym-1250276"></a>

## MaybeSetHasTransientSubobjectsTrait

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 632 · function

```
void MaybeSetHasTransientSubobjectsTrait(UObject * CDO,const FProperty * Property,const UObject * Subobject)
```

AST · строки 632–676

```
634 Объявляет — UVerseClass* VerseClass = Cast<UVerseClass>(CDO->GetClass());
635 Если (!ensure(VerseClass))
637   Завершает вызов без значения
641 Если (VerseClass->HasTransientSubobjects())
643   Завершает вызов без значения
647 Объявляет — const FProperty* OwnerProperty = Property->GetOwnerProperty();
652 Объявляет — const bool bIsTransientReference = OwnerProperty->HasAnyPropertyFlags(CPF_Transient);
653 Если (bIsTransientReference && OwnerProperty->IsNative())
655   Завершает вызов без значения
671 Объявляет — const bool bIsInstancedReference = OwnerProperty->HasAnyPropertyFlags(CPF_InstancedReference) || Subobject->IsInOuter(CDO);
672 Если (bIsInstancedReference && (bIsTransientReference || Subobject->GetClass()->HasAnyClassFlags(CLASS_Transient)))
674   Вызывает VerseClass->SetHasTransientSubobjects()
```

<a id="sym-1250277"></a>

## FInitializedPropertyVisitor::FInitializedPropertyVisitor

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 684 · function

```
FInitializedPropertyVisitor::FInitializedPropertyVisitor(const UObject * InCDO)
```

AST · строки 684–687

```
685 Инициализирует — : CDO(InCDO)
686 Пустое тело функции.
```

<a id="sym-1250278"></a>

## FInitializedPropertyVisitor::operator ()

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 689 · function

```
EPropertyVisitorControlFlow FInitializedPropertyVisitor::operator ()(const FPropertyVisitorContext & Context)
```

AST · строки 689–750

```
691 Объявляет — const FPropertyVisitorPath& PropertyPath = Context.Path;
692 Объявляет — const FPropertyVisitorData& Data = Context.Data;
693 Объявляет — const FProperty* Property = PropertyPath.Top().Property;
694 Объявляет — void* Owner = Data.ParentStructData;
695 Объявляет — TTuple<const FProperty*, void*> PropOwner(Property, Owner);
697 Если (!Property || VisitedPropOwners.Contains(PropOwner))
699   Возвращает EPropertyVisitorControlFlow::StepOver
702 Объявляет — bool bIsInCDO = true;
703 Объявляет — bool bIsCreatedByCDO = true;
705 Объявляет — const UStruct* OwnerType = PropertyPath.Top().ParentStructType;
707 Если (OwnerType && OwnerType->IsChildOf<UObject>())
709   Объявляет — const UObject* OwnerObject = (const UObject*)Owner;
711   Если (OwnerObject)
713     Записывает в bIsInCDO значение OwnerObject->IsInOuter(CDO)
718     Записывает в bIsCreatedByCDO значение Property->HasAnyPropertyFlags(CPF_RequiredParm)
719     Если (!bIsCreatedByCDO)
721       Объявляет — const UClass* OwnerClass = CastChecked<UClass>(OwnerType);
722       Записывает в bIsCreatedByCDO значение OwnerObject->GetArchetype() == OwnerClass->GetDefaultObject(false)
729 Если (bIsInCDO && OwnerType && Property->HasAnyPropertyFlags(CPF_RequiredParm) && OwnerType->IsChildOf(Property->GetOwnerStruct()))
731   Вызывает UE::FInitializedPropertyValueState(OwnerType, Owner).Set(Property)
734 Вызывает VisitedPropOwners.Add(PropOwner)
736 Если (bIsInCDO && bIsCreatedByCDO)
738   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
739     Если (const FVRestValueProperty* VerseProperty = CastField<FVRestValueProperty>(Property))
741       Вызывает VerseProperty->VisitProperties(Context, *this)
744   Возвращает EPropertyVisitorControlFlow::StepInto
746 Иначе
748   Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-1250279"></a>

## TrackDefaultInitializedPropertiesInSubobject

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 753 · function

```
void TrackDefaultInitializedPropertiesInSubobject(UObject * Subobject,const UObject * CDO)
```

AST · строки 753–757

```
755 Объявляет — FInitializedPropertyVisitor Visitor(CDO);
756 Вызывает Subobject->GetClass()->Visit(Subobject, Visitor)
```

<a id="sym-1250280"></a>

## UVerseClass::TrackDefaultInitializedProperties

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 759 · function

```
void UVerseClass::TrackDefaultInitializedProperties(void * DefaultData) const
```

AST · строки 759–793

```
761 Если (HasAnyClassFlags(CLASS_NewerVersionExists))
763   Завершает вызов без значения
766 Объявляет — UObject* CDO = (UObject*)DefaultData;
770 Если (const UVerseClass* VerseSuperClass = Cast<UVerseClass>(GetSuperClass()))
772   Вызывает VerseSuperClass->TrackDefaultInitializedProperties(CDO)
775 Перебор — for (const TFieldPath<FProperty>& FieldPath : PropertiesWrittenByInitCDO)
778   Объявляет — FProperty* Property = FieldPath.Get();
781   Если (Property->HasAnyPropertyFlags(CPF_RequiredParm))
783     Вызывает UE::FInitializedPropertyValueState(CDO).Set(Property)
786   Вызывает VerseClassPrivate::TraverseSubobjectsInternal( CDO, CDO, Property, /*Prefix*/ FString(), [CDO, Property](UObject* Subobject, const FString& CanonicalSubobjectName) { TrackDefaultInitializedPropertiesInSubobject(Subobject, CDO); MaybeSetHasTransientSubobjectsTrait(CDO, Property, Subobject); }, VerseClassPrivate::ETraverseSubobjectsFlag::NoNameGeneration)
```

<a id="sym-1250281"></a>

## UVerseClass::TrackDefaultInitializedProperties::__anona07b1d220102

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 787 · function

```
UVerseClass::TrackDefaultInitializedProperties::__anona07b1d220102(UObject* Subobject, const FString& CanonicalSubobjectName)
```

Лямбда AST · строки 787–790

```
787 Захват лямбды — [CDO, Property]
788 Вызывает TrackDefaultInitializedPropertiesInSubobject(Subobject, CDO)
789 Вызывает MaybeSetHasTransientSubobjectsTrait(CDO, Property, Subobject)
```

<a id="sym-1250282"></a>

## UVerseClass::TrackDefaultInitializedPropertiesOfGlobalField

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 796 · function

```
void UVerseClass::TrackDefaultInitializedPropertiesOfGlobalField(Verse::FAllocationContext Context,UObject * Module,Verse::VValue Value)
```

AST · строки 796–811

```
801 Вызывает VerseClassPrivate::TraverseValueInternal( Context, false, Module, Value, FString(), FString(), 0, VerseClassPrivate::ETraverseSubobjectsFlag::NoNameGeneration, [Module](UObject* Obj, const FString& Name) { TrackDefaultInitializedPropertiesInSubobject(Obj, Module); })
```

<a id="sym-1250283"></a>

## UVerseClass::TrackDefaultInitializedPropertiesOfGlobalField::__anona07b1d220202

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 810 · function

```
UVerseClass::TrackDefaultInitializedPropertiesOfGlobalField::__anona07b1d220202(UObject* Obj, const FString& Name)
```

Лямбда AST · строки 810–810

```
810 Захват лямбды — [Module]
810 Вызывает TrackDefaultInitializedPropertiesInSubobject(Obj, Module)
```

<a id="sym-1250284"></a>

## UVerseClass::GetReinstancedClassPathName_Impl

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 816 · function

```
FTopLevelAssetPath UVerseClass::GetReinstancedClassPathName_Impl() const
```

AST · строки 816–823

```
818 Ветка препроцессора — #if WITH_VERSE_COMPILER
819   Возвращает FTopLevelAssetPath(PreviousPathName)
820   Ветка препроцессора — #else
821     Возвращает nullptr
```

<a id="sym-1250285"></a>

## UVerseClass::GetPrefixCPP

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 826 · function

```
const TCHAR * UVerseClass::GetPrefixCPP() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает TEXT("")
```

<a id="sym-1250286"></a>

## UVerseClass::AddPersistentVars

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 832 · function

```
void UVerseClass::AddPersistentVars(UObject * InObj)
```

AST · строки 832–841

```
835 Если (!PersistentVars.IsEmpty())
837   Объявляет — Verse::IEngineEnvironment* Environment = Verse::VerseVM::GetEngineEnvironment();
838   Вызывает ensure(Environment)
839   Вызывает Environment->AddPersistentVars(InObj, PersistentVars)
```

<a id="sym-1250287"></a>

## UVerseClass::AddSessionVars

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 844 · function

```
void UVerseClass::AddSessionVars(UObject * InObj)
```

AST · строки 844–853

```
847 Если (!SessionVars.IsEmpty())
849   Объявляет — Verse::IEngineEnvironment* Environment = Verse::VerseVM::GetEngineEnvironment();
850   Вызывает ensure(Environment)
851   Вызывает Environment->AddSessionVars(InObj, SessionVars)
```

<a id="sym-1250288"></a>

## UVerseClass::PreSave

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 855 · function

```
void UVerseClass::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 855–888

```
857 Вызывает Super::PreSave(ObjectSaveContext)
859 Ветка препроцессора — #if WITH_EDITOR
861   Если (ObjectSaveContext.IsCooking() && ensure(ObjectSaveContext.GetTargetPlatform()) && !ObjectSaveContext.GetTargetPlatform()->IsServerOnly())
865     Записывает в InitInstanceFunction значение nullptr
869   Если (ObjectSaveContext.IsCooking() && (ObjectSaveContext.GetSaveFlags() & SAVE_Optional))
871     Если (!CachedCookedMetaDataPtr)
873       Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::NewCookedMetaData<UClassCookedMetaData>(this, "CookedClassMetaData")
876     Вызывает CachedCookedMetaDataPtr->CacheMetaData(this)
878     Если (!CachedCookedMetaDataPtr->HasMetaData())
880       Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UClassCookedMetaData>(CachedCookedMetaDataPtr)
883   Иначе
883     Если (CachedCookedMetaDataPtr)
885       Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UClassCookedMetaData>(CachedCookedMetaDataPtr)
```

<a id="sym-1250289"></a>

## UVerseClass::CallInitInstanceFunctions

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 890 · function

```
void UVerseClass::CallInitInstanceFunctions(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

AST с фрагментами · строки 890–997

```
892 Если (!Verse::FInstantiationScope::Context.bCallInitInstanceFunctions)
894   Завершает вызов без значения
897 Ветка препроцессора — #if WITH_EDITOR
898   Вызывает InObj->SetFlags(RF_Transactional)
901 Если (InObj->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
904   Завершает вызов без значения
906 Если (InstanceGraph && InObj == InstanceGraph->GetDestinationRoot())
909   Завершает вызов без значения
912 Если (GIsClient && !GIsEditor && !WITH_VERSE_COMPILER)
915   Завершает вызов без значения
918 Ветка препроцессора — #if WITH_VERSE_BPVM
919   Объявляет — verse::FEnsureGameThreadScope EnsureGameThreadScope;
921   Если (InitInstanceFunction)
924     Вызывает checkf(!InitInstanceFunction->HasAnyFlags(RF_NeedLoad), TEXT("Trying to call \"%s\" on \"%s\" but the function has not yet been loaded."), *InitInstanceFunction->GetPathName(), *InObj->GetFullName())
925     Вызывает InitInstanceFunction->ConditionalPostLoad()
928     Объявляет — TGuardValue<bool> GuardIsRoutingPostLoad(FUObjectThreadContext::Get().IsRoutingPostLoad, false);
929     Если (AutoRTFM::IsClosed())
931       Вызывает InObj->ProcessEvent(InitInstanceFunction, nullptr)
933     Иначе
939       Операция — UE_AUTORTFM_TRANSACT { InObj->ProcessEvent(InitInstanceFunction, nullptr); }
946   Вызывает CallPropertyInitInstanceFunctions(InObj, InstanceGraph)
948 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
949   Объявляет — Verse::FOpResult OpResult{Verse::FOpResult::Error};
950   Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { Verse::FRunningContext Context = Verse::FRunningContextPromise{}; Context.EnterVM([&] { // We may be running on an object of some prefab subclass that was never reflected to Verse. // To ensure we have at least *some* shape, call GetShapeForLoadField instead of GetShape. Verse::VShape& ClassShape = UVerseClass::GetShapeForLoadField(Context, InObj->GetClass()); Verse::VNativeConstructorWrapper& Wrapper = Verse::VNativeConstructorWrapper::New(Context, *Class, ClassShape, InObj); // Mark all properties as initialized, including those without default initializers. // TODO(SOL-8957): This is too permissive- some non-default properties may be // initialized via the object's archetype, or by the caller of NewObject, but we should // catch those that are still uninitialized. Verse::VEmergentType* EmergentType = Wrapper.GetEmergentType(); for (auto It = ClassShape.CreateFieldsIterator(); It; ++It) { if (It->Value.IsProperty()) { int32 FieldIndex = It.GetId().AsInteger(); if (!EmergentType->IsFieldCreated(FieldIndex)) { EmergentType = EmergentType->MarkFieldAsCreated(Context, FieldIndex); Verse::VValue Placeholder = Wrapper.UnifyField(Context, FieldIndex); V_DIE_IF(Placeholder); } } } Wrapper.SetEmergentType(Context, EmergentType); // TODO: Consider wrapping the constructor/blocks procedure below with a stub that runs UnifyNativeObject? Wrapper.SelfPlaceholder.Set(Context, InObj); if (Verse::CVarUObjectLeniency.GetValueOnAnyThread()) { Verse::VValue CreateFieldToken = Verse::VValue::CreateFieldMarker(); Verse::VValue SkipBlocks = Verse::VValue(); Verse::VValue InitSuper = Verse::VValue(); OpResult = Class->GetConstructor().InvokeWithSelf(Context, Wrapper, {CreateFieldToken, SkipBlocks, InitSuper}); } else { OpResult = Class->GetBlocks().InvokeWithSelf(Context, Wrapper, Verse::VFunction::Args{}); } }); })
995   Вызывает ensure(OpResult.IsReturn())
```

<a id="sym-1250290"></a>

## UVerseClass::CallInitInstanceFunctions::__anona07b1d220302

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 952 · function

```
UVerseClass::CallInitInstanceFunctions::__anona07b1d220302
```

Лямбда AST · строки 952–993

```
952 Захват лямбды — [&]
955 Объявляет — Verse::VShape& ClassShape = UVerseClass::GetShapeForLoadField(Context, InObj->GetClass());
957 Объявляет — Verse::VNativeConstructorWrapper& Wrapper = Verse::VNativeConstructorWrapper::New(Context, *Class, ClassShape, InObj);
963 Объявляет — Verse::VEmergentType* EmergentType = Wrapper.GetEmergentType();
964 Цикл — for (auto It = ClassShape.CreateFieldsIterator(); It; ++It)
966   Если (It->Value.IsProperty())
968     Объявляет — int32 FieldIndex = It.GetId().AsInteger();
969     Если (!EmergentType->IsFieldCreated(FieldIndex))
971       Записывает в EmergentType значение EmergentType->MarkFieldAsCreated(Context, FieldIndex)
972       Объявляет — Verse::VValue Placeholder = Wrapper.UnifyField(Context, FieldIndex);
973       Вызывает V_DIE_IF(Placeholder)
977 Вызывает Wrapper.SetEmergentType(Context, EmergentType)
980 Вызывает Wrapper.SelfPlaceholder.Set(Context, InObj)
982 Если (Verse::CVarUObjectLeniency.GetValueOnAnyThread())
984   Объявляет — Verse::VValue CreateFieldToken = Verse::VValue::CreateFieldMarker();
985   Объявляет — Verse::VValue SkipBlocks = Verse::VValue();
986   Объявляет — Verse::VValue InitSuper = Verse::VValue();
987   Записывает в OpResult значение Class->GetConstructor().InvokeWithSelf(Context, Wrapper, {CreateFieldToken, SkipBlocks, InitSuper})
989 Иначе
991   Записывает в OpResult значение Class->GetBlocks().InvokeWithSelf(Context, Wrapper, Verse::VFunction::Args{})
```

<a id="sym-1250291"></a>

## UVerseClass::CallPropertyInitInstanceFunctions

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 999 · function

```
void UVerseClass::CallPropertyInitInstanceFunctions(UObject * InObj,FObjectInstancingGraph * InstanceGraph)
```

AST с фрагментами · строки 999–1028

```
1001 Вызывает checkf(!GIsClient || GIsEditor || WITH_VERSE_COMPILER, TEXT("SOL-4610: UEFN clients are not supposed to run Verse code."))
1003 Цикл — for (FProperty* Property = (FProperty*)ChildProperties; Property; Property = (FProperty*)Property->Next)
1005   Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1007     Объявляет — UVerseStruct* SolarisStruct = Cast<UVerseStruct>(StructProperty->Struct);
1008     Если (SolarisStruct && SolarisStruct->InitFunction && SolarisStruct->ModuleClass && (!InstanceGraph || !InstanceGraph->IsPropertyInSubobjectExclusionList(Property)))
1010       Объявляет — UObject* ModuleCDO = SolarisStruct->ModuleClass->GetDefaultObject();
1011       Объявляет — void* Data = StructProperty->ContainerPtrToValuePtr<void>(InObj);
1012       Если (AutoRTFM::IsClosed())
1014         Вызывает ModuleCDO->ProcessEvent(SolarisStruct->InitFunction, Data)
1016       Иначе
1019         Вызывает check(!AutoRTFM::IsTransactional())
1020         Операция — UE_AUTORTFM_TRANSACT { ModuleCDO->ProcessEvent(SolarisStruct->InitFunction, Data); }
```

<a id="sym-1250292"></a>

## VerseClassPrivate::GenerateSubobjectName

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1033 · function

```
void VerseClassPrivate::GenerateSubobjectName(FString & OutName,const FString & InPrefix,const FString & PropName,int32 Index)
```

AST · строки 1033–1045

```
1035 Если (InPrefix.Len())
1037   Записывает в OutName значение InPrefix
1038   Обновляет OutName операцией += с TEXT("_")
1040 Обновляет OutName операцией += с PropName
1041 Если (Index > 0)
1043   Обновляет OutName операцией += с FString::Printf(TEXT("_%d"), Index)
```

<a id="sym-1250293"></a>

## VerseClassPrivate::RenameSubobject

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1047 · function

```
void VerseClassPrivate::RenameSubobject(UObject * Subobject,const FString & InName)
```

AST · строки 1047–1058

```
1049 Объявляет — const ERenameFlags RenameFlags = REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional;
1050 Объявляет — UObject* ExistingSubobject = StaticFindObjectFast(UObject::StaticClass(), Subobject->GetOuter(), *InName, EFindObjectFlags::None);
1051 Если (ExistingSubobject && ExistingSubobject != Subobject)
1055   Вызывает ExistingSubobject->Rename(*MakeUniqueObjectName(ExistingSubobject->GetOuter(), ExistingSubobject->GetClass()).ToString(), nullptr, RenameFlags)
1057 Вызывает Subobject->Rename(*InName, nullptr, RenameFlags)
```

<a id="sym-1250294"></a>

## VerseClassPrivate::TraverseSubobjectsInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1060 · prototype

```
void VerseClassPrivate::TraverseSubobjectsInternal(UObject * InObject,void * ContainerPtr,UStruct * Struct,const FString & Prefix,const TFunctionRef<void (UObject *,const FString &)> Operation,ETraverseSubobjectsFlag Flags=ETraverseSubobjectsFlag::None)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250296)

<a id="sym-1250295"></a>

## VerseClassPrivate::TraverseSubobjectsInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1062 · function

```
void VerseClassPrivate::TraverseSubobjectsInternal(UObject * InObject,void * ContainerPtr,FProperty * RefProperty,const FString & Prefix,const TFunctionRef<void (UObject *,const FString &)> Operation,ETraverseSubobjectsFlag Flags)
```

AST с фрагментами · строки 1062–1239

```
1065 Объявляет — UStruct* OwnerStruct = RefProperty ? RefProperty->GetOwner<UStruct>() : nullptr;
1068 Если (OwnerStruct && !OwnerStruct->IsA<UVerseClass>() && !OwnerStruct->IsA<UVerseStruct>())
1071   Завершает вызов без значения
1075 Объявляет — bool bShouldGenerateSubobjectName = !(Flags & ETraverseSubobjectsFlag::NoNameGeneration);
1077 Если (FObjectProperty* ObjProp = CastField<FObjectProperty>(RefProperty))
1080   Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjProp->ArrayDim; ++ObjectIndex)
1082     Объявляет — void* Address = ObjProp->ContainerPtrToValuePtr<void>(ContainerPtr, ObjectIndex);
1083     Объявляет — UObject* Subobject = ObjProp->GetObjectPropertyValue(Address);
1084     Если (Subobject && Subobject->GetOuter() == InObject)
1086       Объявляет — FString CanonicalSubobjectName;
1088       Если (bShouldGenerateSubobjectName)
1090         Вызывает GenerateSubobjectName(CanonicalSubobjectName, Prefix, ObjProp->GetName(), ObjectIndex)
1093       Вызывает Operation(Subobject, CanonicalSubobjectName)
1097 Иначе
1097   Если (FArrayProperty* ArrayProp = CastField<FArrayProperty>(RefProperty))
1100     Цикл — for (int32 Index = 0; Index < ArrayProp->ArrayDim; ++Index)
1102       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, ArrayProp->ContainerPtrToValuePtr<void>(ContainerPtr, Index));
1106       Объявляет — int32 ArrayNum = ArrayHelper.NumUnchecked();
1108       Цикл — for (int32 ElementIndex = 0; ElementIndex < ArrayNum; ++ElementIndex)
1110         Объявляет — FString NewPrefix;
1112         Если (bShouldGenerateSubobjectName)
1114           Вызывает GenerateSubobjectName(NewPrefix, Prefix, ArrayProp->GetName(), ElementIndex)
1117         Объявляет — void* ElementAddress = ArrayHelper.GetRawPtr(ElementIndex);
1118         Вызывает TraverseSubobjectsInternal(InObject, ElementAddress, ArrayProp->Inner, NewPrefix, Operation, Flags)
1122   Иначе
1122     Если (FSetProperty* SetProp = CastField<FSetProperty>(RefProperty))
1124       Цикл — for (int32 Index = 0; Index < SetProp->ArrayDim; ++Index)
1126         Объявляет — FScriptSetHelper SetHelper(SetProp, SetProp->ContainerPtrToValuePtr<void>(ContainerPtr, Index));
1129         Объявляет — int32 SetNum = SetHelper.NumUnchecked();
1131         Цикл — for (int32 ElementIndex = 0, Count = SetNum; Count; ++ElementIndex)
1133           Если (SetHelper.IsValidIndex(ElementIndex))
1135             Объявляет — FString NewPrefix;
1137             Если (bShouldGenerateSubobjectName)
1139               Вызывает GenerateSubobjectName(NewPrefix, Prefix, SetProp->GetName(), ElementIndex)
1142             Объявляет — void* ElementAddress = SetHelper.GetElementPtr(ElementIndex);
1143             Вызывает TraverseSubobjectsInternal(InObject, ElementAddress, SetProp->ElementProp, NewPrefix, Operation, Flags)
1144             Операция — --Count
1149     Иначе
1149       Если (FMapProperty* MapProp = CastField<FMapProperty>(RefProperty))
1151         Цикл — for (int32 Index = 0; Index < MapProp->ArrayDim; ++Index)
1153           Объявляет — FScriptMapHelper MapHelper(MapProp, MapProp->ContainerPtrToValuePtr<void>(ContainerPtr, Index));
1156           Объявляет — int32 MapNum = MapHelper.NumUnchecked();
1158           Цикл — for (int32 ElementIndex = 0, Count = MapNum; Count; ++ElementIndex)
1160             Если (MapHelper.IsValidIndex(ElementIndex))
1162               Объявляет — FString NewPrefix;
1164               Если (bShouldGenerateSubobjectName)
1166                 Вызывает GenerateSubobjectName(NewPrefix, Prefix, MapProp->GetName(), ElementIndex)
1169               Объявляет — uint8* ValuePairPtr = MapHelper.GetPairPtr(ElementIndex);
1171               Вызывает TraverseSubobjectsInternal(InObject, ValuePairPtr, MapProp->KeyProp, NewPrefix + TEXT("_Key"), Operation, Flags)
1172               Вызывает TraverseSubobjectsInternal(InObject, ValuePairPtr, MapProp->ValueProp, NewPrefix + TEXT("_Value"), Operation, Flags)
1174               Операция — --Count
1179       Иначе
1179         Если (FStructProperty* StructProp = CastField<FStructProperty>(RefProperty))
1181           Цикл — for (int32 Index = 0; Index < StructProp->ArrayDim; ++Index)
1183             Объявляет — FString NewPrefix;
1185             Если (bShouldGenerateSubobjectName)
1187               Вызывает GenerateSubobjectName(NewPrefix, Prefix, StructProp->GetName(), Index)
1190             Объявляет — void* StructAddress = StructProp->ContainerPtrToValuePtr<void>(ContainerPtr, Index);
1191             Вызывает TraverseSubobjectsInternal(InObject, StructAddress, StructProp->Struct, NewPrefix, Operation, Flags)
1194         Иначе
1194           Если (FOptionalProperty* OptionProp = CastField<FOptionalProperty>(RefProperty))
1196             Объявляет — FProperty* ValueProp = OptionProp->GetValueProperty();
1197             Вызывает checkf(ValueProp->GetOffset_ForInternal() == 0, TEXT("Expected offset of value property of option property \"%s\" to be 0, got %d"), *OptionProp->GetFullName(), ValueProp->GetOffset_ForInternal())
1198             Объявляет — FString NewPrefix(Prefix);
1199             Цикл — for (int32 Index = 0; Index < OptionProp->ArrayDim; ++Index)
1202               Объявляет — void* ValueAddress = OptionProp->ContainerPtrToValuePtr<void>(ContainerPtr, Index);
1204               Если (OptionProp->ArrayDim > 1)
1206                 Если (bShouldGenerateSubobjectName)
1208                   Вызывает GenerateSubobjectName(NewPrefix, Prefix, OptionProp->GetName(), Index)
1211               Вызывает TraverseSubobjectsInternal(InObject, ValueAddress, ValueProp, NewPrefix, Operation, Flags)
1214 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1215   Вложенное определение — else if (FVRestValueProperty* ValueProp = CastField<FVRestValueProperty>(RefProperty))
```

<a id="sym-1250296"></a>

## VerseClassPrivate::TraverseSubobjectsInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1241 · function

```
void VerseClassPrivate::TraverseSubobjectsInternal(UObject * InObject,void * ContainerPtr,UStruct * Struct,const FString & Prefix,const TFunctionRef<void (UObject *,const FString &)> Operation,ETraverseSubobjectsFlag Flags)
```

AST · строки 1241–1247

```
1243 Цикл — for (FProperty* RefProperty = Struct->RefLink; RefProperty; RefProperty = RefProperty->NextRef)
1245   Вызывает TraverseSubobjectsInternal(InObject, ContainerPtr, RefProperty, Prefix, Operation, Flags)
```

<a id="sym-1250297"></a>

## VerseClassPrivate::TraverseValueInternal

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1250 · function

```
bool VerseClassPrivate::TraverseValueInternal(Verse::FAllocationContext Context,bool bTransactional,UObject * InObject,Verse::VValue Value,const FString & PropName,const FString & Prefix,int32 Index,ETraverseSubobjectsFlag Flags,const TFunctionRef<void (UObject *,const FString &)> Operation)
```

AST · строки 1250–1370

```
1255 Объявляет — bool bShouldGenerateSubobjectName = !(Flags & ETraverseSubobjectsFlag::NoNameGeneration);
1257 Если (UObject* Subobject = Value.ExtractUObject())
1259   Если (Subobject->GetOuter() == InObject)
1261     Объявляет — FString CanonicalSubobjectName;
1263     Если (bShouldGenerateSubobjectName)
1265       Вызывает GenerateSubobjectName(CanonicalSubobjectName, Prefix, PropName, Index)
1268     Если (bTransactional)
1270       Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { Operation(Subobject, CanonicalSubobjectName); });
1271       Если (Status != AutoRTFM::ETransactionStatus::Executing)
1273         Возвращает false
1276     Иначе
1278       Вызывает Operation(Subobject, CanonicalSubobjectName)
1282 Иначе
1282   Если (Verse::VArrayBase* Array = Value.DynamicCast<Verse::VArrayBase>())
1284     Объявляет — uint32 ArrayNum = Array->Num();
1285     Цикл — for (uint32 ElementIndex = 0; ElementIndex < ArrayNum; ++ElementIndex)
1287       Объявляет — FString NewPrefix;
1289       Если (bShouldGenerateSubobjectName)
1291         Вызывает GenerateSubobjectName(NewPrefix, Prefix, PropName, ElementIndex)
1294       Вызывает TraverseValueInternal(Context, bTransactional, InObject, Array->GetValue(ElementIndex), PropName, NewPrefix, 0, Flags, Operation)
1297   Иначе
1297     Если (Verse::VMapBase* Map = Value.DynamicCast<Verse::VMapBase>())
1299       Объявляет — int32 ElementIndex = 0;
1300       Перебор — for (TPair<Verse::VValue, Verse::VValue> Pair : *Map)
1302         Объявляет — FString NewPrefix;
1304         Если (bShouldGenerateSubobjectName)
1306           Вызывает GenerateSubobjectName(NewPrefix, Prefix, PropName, ElementIndex)
1309         Вызывает TraverseValueInternal(Context, bTransactional, InObject, Pair.Key, PropName, NewPrefix + TEXT("_Key"), 0, Flags, Operation)
1310         Вызывает TraverseValueInternal(Context, bTransactional, InObject, Pair.Value, PropName, NewPrefix + TEXT("_Value"), 0, Flags, Operation)
1312         Операция — ++ElementIndex
1315     Иначе
1315       Если (Verse::VNativeStruct* NativeStruct = Value.DynamicCast<Verse::VNativeStruct>())
1317         Объявляет — FString NewPrefix;
1319         Если (bShouldGenerateSubobjectName)
1321           Вызывает GenerateSubobjectName(NewPrefix, Prefix, PropName, Index)
1324         Объявляет — void* StructAddress = NativeStruct->GetStruct();
1325         Объявляет — UScriptStruct* ScriptStruct = Verse::VNativeStruct::GetUScriptStruct(*NativeStruct->GetEmergentType());
1326         Если (bTransactional)
1328           Объявляет — AutoRTFM::ETransactionStatus Status = AutoRTFM::Close([&] { TraverseSubobjectsInternal(InObject, StructAddress, ScriptStruct, NewPrefix, Operation, Flags); });
1329           Если (Status != AutoRTFM::ETransactionStatus::Executing)
1331             Возвращает false
1334         Иначе
1336           Вызывает TraverseSubobjectsInternal(InObject, StructAddress, ScriptStruct, NewPrefix, Operation, Flags)
1339       Иначе
1339         Если (Verse::VValueObject* Struct = Value.DynamicCast<Verse::VValueObject>(); Struct && Struct->IsStruct())
1341           Объявляет — FString NewPrefix;
1343           Если (bShouldGenerateSubobjectName)
1345             Вызывает GenerateSubobjectName(NewPrefix, Prefix, PropName, Index)
1348           Объявляет — Verse::VEmergentType& EmergentType = *Struct->GetEmergentType();
1349           Цикл — for (auto It = EmergentType.Shape->CreateFieldsIterator(); It; ++It)
1351             Объявляет — Verse::FOpResult LoadResult = Struct->LoadField(Context, *It->Key);
1352             Вызывает V_DIE_UNLESS(LoadResult.IsReturn())
1355             Вызывает TraverseValueInternal(Context, bTransactional, InObject, LoadResult.Value, PropName, NewPrefix, 0, Flags, Operation)
1358         Иначе
1358           Если (Verse::VOption* Option = Value.DynamicCast<Verse::VOption>())
1360             Объявляет — FString NewPrefix;
1362             Если (bShouldGenerateSubobjectName)
1364               Вызывает GenerateSubobjectName(NewPrefix, Prefix, PropName, Index)
1367             Вызывает TraverseValueInternal(Context, bTransactional, InObject, Option->GetValue(), PropName, NewPrefix, 0, Flags, Operation)
1369 Возвращает true
```

<a id="sym-1250298"></a>

## VerseClassPrivate::TraverseValueInternal::__anona07b1d220402

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1270 · function

```
VerseClassPrivate::TraverseValueInternal::__anona07b1d220402
```

Лямбда AST · строки 1270–1270

```
1270 Захват лямбды — [&]
1270 Вызывает Operation(Subobject, CanonicalSubobjectName)
```

<a id="sym-1250299"></a>

## VerseClassPrivate::TraverseValueInternal::__anona07b1d220502

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1328 · function

```
VerseClassPrivate::TraverseValueInternal::__anona07b1d220502
```

Лямбда AST · строки 1328–1328

```
1328 Захват лямбды — [&]
1328 Вызывает TraverseSubobjectsInternal(InObject, StructAddress, ScriptStruct, NewPrefix, Operation, Flags)
```

<a id="sym-1250300"></a>

## UVerseClass::RenameDefaultSubobjects

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1375 · function

```
void UVerseClass::RenameDefaultSubobjects(UObject * InObject)
```

AST · строки 1375–1380

```
1377 Вызывает VerseClassPrivate::TraverseSubobjectsInternal(InObject, InObject, InObject->GetClass(), /*Prefix*/ FString(), [](UObject* Subobject, const FString& CanonicalSubobjectName) { VerseClassPrivate::RenameSubobject(Subobject, CanonicalSubobjectName); })
```

<a id="sym-1250301"></a>

## UVerseClass::RenameDefaultSubobjects::__anona07b1d220602

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1377 · function

```
UVerseClass::RenameDefaultSubobjects::__anona07b1d220602(UObject* Subobject, const FString& CanonicalSubobjectName)
```

Лямбда AST · строки 1377–1379

```
1377 Захват лямбды — []
1378 Вызывает VerseClassPrivate::RenameSubobject(Subobject, CanonicalSubobjectName)
```

<a id="sym-1250302"></a>

## UVerseClass::PrePopulateVerseFields

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1382 · function

```
void UVerseClass::PrePopulateVerseFields(UObject * CDO)
```

AST · строки 1382–1483

```
1384 Объявляет — TSet<FProperty*> SetupDestinationProperty;
1385 Цикл — for (FProperty* Property = RefLink; Property; Property = Property->NextRef)
1387   Объявляет — FProperty* FieldProperty = nullptr;
1388   Если (UVerseClass* VerseClass = Property->GetOwner<UVerseClass>())
1390     Если (TFieldPath<FProperty>* Value = VerseClass->VerseFields.Find(Property))
1392       Записывает в FieldProperty значение Value->Get()
1395   Если (!FieldProperty)
1397     Переходит к следующей итерации — continue;
1401   Обновляет SolClassFlags операцией |= с VCLASS_HasFieldAttribute
1403   Объявляет — const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property);
1404   Объявляет — const FOptionalProperty* OptionalProperty = nullptr;
1405   Если (!ObjectProperty)
1407     Записывает в OptionalProperty значение CastField<FOptionalProperty>(Property)
1408     Записывает в ObjectProperty значение OptionalProperty ? CastField<FObjectPropertyBase>(OptionalProperty->GetValueProperty()) : nullptr
1411   Если (!ObjectProperty)
1413     Вызывает UE_LOGF(LogSolGeneratedClass, Error, "The verse field source property(%ls) of class(%ls) only works on object property types.", *Property->GetName(), *GetName())
1414     Переходит к следующей итерации — continue;
1417   Объявляет — int32 Num = Property->ArrayDim;
1418   Цикл — for (int32 StaticIndex = 0; StaticIndex < Num; ++StaticIndex)
1421     Объявляет — UObject* Object = nullptr;
1422     Объявляет — UClass* ObjectClass = nullptr;
1424     Если (ObjectProperty)
1426       Объявляет — const void* PropertyValue = Property->ContainerPtrToValuePtr<void>(CDO, StaticIndex);
1427       Если (OptionalProperty)
1429         Записывает в PropertyValue значение OptionalProperty->GetValuePointerForReadIfSet(PropertyValue)
1431       Записывает в Object значение PropertyValue ? ObjectProperty->GetObjectPropertyValue(PropertyValue) : nullptr
1432       Записывает в ObjectClass значение ObjectProperty->PropertyClass
1435     Если (Object)
1437       Если (FArrayProperty* FieldArrayProperty = CastField<FArrayProperty>(FieldProperty))
1439         Объявляет — FScriptArrayHelper ArrayHelper(FieldArrayProperty, FieldArrayProperty->ContainerPtrToValuePtr<void>(CDO));
1440         Если (const FObjectPropertyBase* InnerObjectProperty = CastField<FObjectPropertyBase>(FieldArrayProperty->Inner))
1443           Если (ObjectClass == InnerObjectProperty->PropertyClass || ObjectClass->IsChildOf(InnerObjectProperty->PropertyClass))
1446             Если (!SetupDestinationProperty.Contains(FieldArrayProperty))
1448               Если (ArrayHelper.Num() > 0)
1451                 Вызывает ArrayHelper.EmptyValues(1)
1454               Если (!FieldArrayProperty->HasAnyPropertyFlags(CPF_ForcePostConstructLink))
1456                 Вызывает UE_LOGF(LogSolGeneratedClass, Error, "The verse field destination property(%ls) of class(%ls) need to be setup with CPF_ForcePostConstructLink for it to work", *FieldProperty->GetName(), *GetName())
1459               Вызывает SetupDestinationProperty.Add(FieldArrayProperty)
1463             Вызывает ArrayHelper.InsertValues(0)
1464             Вызывает InnerObjectProperty->SetObjectPropertyValue(ArrayHelper.GetRawPtr(0), Object)
1466           Иначе
1468             Вызывает UE_LOGF(LogSolGeneratedClass, Error, "The verse field source(%ls) and destination property(%ls) of class(%ls) class type are not compatible", *Property->GetName(), *FieldProperty->GetName(), *GetName())
1471         Иначе
1473           Вызывает UE_LOGF(LogSolGeneratedClass, Error, "The verse field destination property(%ls) of class(%ls) only works on an array of objects", *FieldProperty->GetName(), *GetName())
1476       Иначе
1478         Вызывает UE_LOGF(LogSolGeneratedClass, Error, "The verse field destination property(%ls) of class(%ls) only works on an array of objects", *FieldProperty->GetName(), *GetName())
```

<a id="sym-1250303"></a>

## UVerseClass::RenameSubobjectsOfGlobalField

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1486 · function

```
void UVerseClass::RenameSubobjectsOfGlobalField(Verse::FAllocationContext Context,UObject * Module,const FString & GlobalFieldName,Verse::VValue Value)
```

AST · строки 1486–1509

```
1492 Вызывает check(Module)
1493 Вызывает check(!GlobalFieldName.IsEmpty())
1497 Объявляет — const FString UEFieldName = Verse::Names::VersePropToUEName(GlobalFieldName);
1499 Вызывает VerseClassPrivate::TraverseValueInternal( Context, false, Module, Value, UEFieldName, FString{}, 0, VerseClassPrivate::ETraverseSubobjectsFlag::None, [](UObject* UEObject, const FString& Name) { VerseClassPrivate::RenameSubobject(UEObject, Name); })
```

<a id="sym-1250304"></a>

## UVerseClass::RenameSubobjectsOfGlobalField::__anona07b1d220702

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1508 · function

```
UVerseClass::RenameSubobjectsOfGlobalField::__anona07b1d220702(UObject* UEObject, const FString& Name)
```

Лямбда AST · строки 1508–1508

```
1508 Захват лямбды — []
1508 Вызывает VerseClassPrivate::RenameSubobject(UEObject, Name)
```

<a id="sym-1250305"></a>

## UVerseClass::ValidateSubobjectArchetypes

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1512 · function

```
bool UVerseClass::ValidateSubobjectArchetypes(UObject * InObject,UObject * InArchetype)
```

AST · строки 1512–1548

```
1514 Объявляет — bool bIsValid = true;
1516 Вызывает check(InObject)
1518 Если (InArchetype)
1520   Вызывает VerseClassPrivate::TraverseSubobjectsInternal(InObject, InObject, InObject->GetClass(), /*Prefix*/ FString(), [InArchetype, &bIsValid](UObject* Subobject, const FString& CanonicalSubobjectName) { if (!CanonicalSubobjectName.Equals(Subobject->GetName())) { UObject* SubArchetypeInOwnerArchetype = static_cast<UObject*>(FindObjectWithOuter(InArchetype, Subobject->GetClass(), Subobject->GetFName())); if (!SubArchetypeInOwnerArchetype) { const TCHAR* CanonicalSubobjectNameCStr = CanonicalSubobjectName.GetCharArray().GetData(); UObject* ExpectedSubArchetype = static_cast<UObject*>(FindObjectWithOuter(InArchetype, Subobject->GetClass(), CanonicalSubobjectNameCStr)); if (ExpectedSubArchetype) { UObject* SubArchetype = Subobject->GetArchetype(); FString SubArchetypePath = SubArchetype ? SubArchetype->GetPathName() : FString(); FString ExpectedSubArchetypePath = ExpectedSubArchetype->GetPathName(); UE_LOGF(LogSolGeneratedClass, Display, "Incorrectly named Verse sub-object: '%ls', expected name: '%ls' (path: '%ls', archetype path: '%ls', expected archetype path: '%ls')", *Subobject->GetName(), CanonicalSubobjectNameCStr, *Subobject->GetPathName(), *SubArchetypePath, *ExpectedSubArchetypePath); bIsValid = false; } } } })
1547 Возвращает bIsValid
```

<a id="sym-1250306"></a>

## UVerseClass::ValidateSubobjectArchetypes::__anona07b1d220802

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1520 · function

```
UVerseClass::ValidateSubobjectArchetypes::__anona07b1d220802(UObject* Subobject, const FString& CanonicalSubobjectName)
```

Лямбда AST · строки 1520–1544

```
1520 Захват лямбды — [InArchetype, &bIsValid]
1521 Если (!CanonicalSubobjectName.Equals(Subobject->GetName()))
1523   Объявляет — UObject* SubArchetypeInOwnerArchetype = static_cast<UObject*>(FindObjectWithOuter(InArchetype, Subobject->GetClass(), Subobject->GetFName()));
1525   Если (!SubArchetypeInOwnerArchetype)
1527     Объявляет — const TCHAR* CanonicalSubobjectNameCStr = CanonicalSubobjectName.GetCharArray().GetData();
1529     Объявляет — UObject* ExpectedSubArchetype = static_cast<UObject*>(FindObjectWithOuter(InArchetype, Subobject->GetClass(), CanonicalSubobjectNameCStr));
1531     Если (ExpectedSubArchetype)
1533       Объявляет — UObject* SubArchetype = Subobject->GetArchetype();
1534       Объявляет — FString SubArchetypePath = SubArchetype ? SubArchetype->GetPathName() : FString();
1535       Объявляет — FString ExpectedSubArchetypePath = ExpectedSubArchetype->GetPathName();
1537       Вызывает UE_LOGF(LogSolGeneratedClass, Display, "Incorrectly named Verse sub-object: '%ls', expected name: '%ls' (path: '%ls', archetype path: '%ls', expected archetype path: '%ls')", *Subobject->GetName(), CanonicalSubobjectNameCStr, *Subobject->GetPathName(), *SubArchetypePath, *ExpectedSubArchetypePath)
1540       Записывает в bIsValid значение false
```

<a id="sym-1250307"></a>

## UVerseClass::GetVerseFunctionParameterCount

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1550 · function

```
int32 UVerseClass::GetVerseFunctionParameterCount(UFunction * Func)
```

AST · строки 1550–1577

```
1552 Объявляет — int32 ParameterCount = 0;
1553 Если (FStructProperty* TupleProperty = CastField<FStructProperty>(Func->ChildProperties))
1555   Если (UStruct* TupleStruct = TupleProperty->Struct)
1557     Цикл — for (TFieldIterator<FProperty> It(TupleProperty->Struct); It; ++It)
1559       Если (It->GetFName() != UVerseClass::StructPaddingDummyName)
1561         Операция — ParameterCount++
1566 Иначе
1568   Цикл — for (TFieldIterator<FProperty> It(Func); It && (It->PropertyFlags & CPF_Parm); ++It)
1570     Если (!It->HasAnyPropertyFlags(CPF_OutParm))
1572       Операция — ParameterCount++
1576 Возвращает ParameterCount
```

<a id="sym-1250308"></a>

## UVerseClass::CanMemberFunctionBeCalledFromGameplaySystems

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1579 · function

```
bool UVerseClass::CanMemberFunctionBeCalledFromGameplaySystems(FName FuncName)
```

AST · строки 1579–1605

```
1581 Объявляет — bool bResult = false;
1582 Ветка препроцессора — #if WITH_VERSE_BPVM
1583   Вызывает ForEachClassInHierarchy([&bResult, &FuncName](const UVerseClass* Class) { if (const FName* MangledFuncName = Class->DisplayNameToUENameFunctionMap.Find(FuncName)) { if (UVerseFunction* VMFunc = Cast<UVerseFunction>(Class->FindFunctionByName(*MangledFuncName))) { // Function must be public and be accessible from gameplay systems. // For now, only parameterless and void-returning functions can be called. // Later, gameplay systems may be able to specify a signature to match. if (EnumHasAllFlags(VMFunc->FunctionFlags, EFunctionFlags::FUNC_Public) && VMFunc->IsAccessibleFromEngineGameplay() && GetVerseFunctionParameterCount(VMFunc) == 0 && !VMFunc->GetReturnProperty()) { bResult = true; } return false; // Found the function, stop searching regardless of result } } return true; })
1604 Возвращает bResult
```

<a id="sym-1250309"></a>

## UVerseClass::CanMemberFunctionBeCalledFromGameplaySystems::__anona07b1d220902

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1583 · function

```
UVerseClass::CanMemberFunctionBeCalledFromGameplaySystems::__anona07b1d220902(const UVerseClass* Class)
```

Лямбда AST · строки 1583–1602

```
1583 Захват лямбды — [&bResult, &FuncName]
1584 Если (const FName* MangledFuncName = Class->DisplayNameToUENameFunctionMap.Find(FuncName))
1586   Если (UVerseFunction* VMFunc = Cast<UVerseFunction>(Class->FindFunctionByName(*MangledFuncName)))
1591     Если (EnumHasAllFlags(VMFunc->FunctionFlags, EFunctionFlags::FUNC_Public) && VMFunc->IsAccessibleFromEngineGameplay() && GetVerseFunctionParameterCount(VMFunc) == 0 && !VMFunc->GetReturnProperty())
1596       Записывает в bResult значение true
1598     Возвращает false
1601 Возвращает true
```

<a id="sym-1250310"></a>

## UVerseClass::ForEachVerseFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1607 · function

```
void UVerseClass::ForEachVerseFunction(TFunctionRef<bool (FVerseFunctionDescriptor)> Operation,EFieldIterationFlags IterationFlags)
```

AST · строки 1607–1626

```
1609 Ветка препроцессора — #if WITH_VERSE_BPVM
1610   Вызывает ForEachClassInHierarchy([&Operation](const UVerseClass* Class) { for (const TPair<FName, FName>& NamePair : Class->DisplayNameToUENameFunctionMap) { if (UFunction* VMFunc = Class->FindFunctionByName(NamePair.Value)) { FVerseFunctionDescriptor Descriptor(VMFunc, NamePair.Key, NamePair.Value); if (!Operation(Descriptor)) { return false; } } } return true; }, IterationFlags)
```

<a id="sym-1250311"></a>

## UVerseClass::ForEachVerseFunction::__anona07b1d220a02

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1610 · function

```
UVerseClass::ForEachVerseFunction::__anona07b1d220a02(const UVerseClass* Class)
```

Лямбда AST · строки 1610–1623

```
1610 Захват лямбды — [&Operation]
1611 Перебор — for (const TPair<FName, FName>& NamePair : Class->DisplayNameToUENameFunctionMap)
1613   Если (UFunction* VMFunc = Class->FindFunctionByName(NamePair.Value))
1615     Объявляет — FVerseFunctionDescriptor Descriptor(VMFunc, NamePair.Key, NamePair.Value);
1616     Если (!Operation(Descriptor))
1618       Возвращает false
1622 Возвращает true
```

<a id="sym-1250312"></a>

## UVerseClass::FindVerseFunctionByDisplayName

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1629 · function

```
FVerseFunctionDescriptor UVerseClass::FindVerseFunctionByDisplayName(UObject * Object,const FString & DisplayName,EFieldIterationFlags SearchFlags)
```

AST · строки 1629–1637

```
1631 Вызывает checkf(Object, TEXT("Object instance must be provided when searching for Verse functions"))
1632 Если (UVerseClass* Class = Cast<UVerseClass>(Object->GetClass()))
1634   Возвращает Class->FindVerseFunctionByDisplayName(DisplayName, SearchFlags)
1636 Возвращает FVerseFunctionDescriptor()
```

<a id="sym-1250313"></a>

## UVerseClass::FindVerseFunctionByDisplayName

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1639 · function

```
FVerseFunctionDescriptor UVerseClass::FindVerseFunctionByDisplayName(const FString & DisplayName,EFieldIterationFlags SearchFlags)
```

AST · строки 1639–1653

```
1641 Объявляет — FName DisplayFName(DisplayName);
1642 Объявляет — FVerseFunctionDescriptor Result = FVerseFunctionDescriptor();
1643 Вызывает ForEachClassInHierarchy([&Result, &DisplayFName](const UVerseClass* Class) { if (const FName* UEName = Class->DisplayNameToUENameFunctionMap.Find(DisplayFName)) { Result = FVerseFunctionDescriptor(nullptr, DisplayFName, *UEName); return false; } return true; }, SearchFlags)
1652 Возвращает Result
```

<a id="sym-1250314"></a>

## UVerseClass::FindVerseFunctionByDisplayName::__anona07b1d220b02

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1643 · function

```
UVerseClass::FindVerseFunctionByDisplayName::__anona07b1d220b02(const UVerseClass* Class)
```

Лямбда AST · строки 1643–1650

```
1643 Захват лямбды — [&Result, &DisplayFName]
1644 Если (const FName* UEName = Class->DisplayNameToUENameFunctionMap.Find(DisplayFName))
1646   Записывает в Result значение FVerseFunctionDescriptor(nullptr, DisplayFName, *UEName)
1647   Возвращает false
1649 Возвращает true
```

<a id="sym-1250315"></a>

## UVerseClass::SetShape

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1657 · function

```
void UVerseClass::SetShape(Verse::FAllocationContext Context,Verse::VShape * InShape)
```

AST · строки 1657–1665

```
1659 Вызывает V_DIE_UNLESS(Shape.CanDefQuickly())
1660 Если (GUObjectArray.IsDisregardForGC(this))
1662   Вызывает InShape->AddRef(Context)
1664 Вызывает Shape.Set(Context, *InShape)
```

<a id="sym-1250316"></a>

## UVerseClass::LoadField

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1667 · function

```
Verse::FOpResult UVerseClass::LoadField(Verse::FAllocationContext Context,UObject * Object,const Verse::VShape::VEntry * Field,Verse::VValue Self)
```

AST · строки 1667–1717

```
1669 Объявляет — using namespace Verse;
1671 Выбор ветви — switch (Field->Type)
1673   Ветка EFieldType::FProperty
1674     Возвращает VNativeRef::Get(Context, Object, Field->UProperty)
1675   Ветка EFieldType::FPropertyVar
1676     Вызывает V_RETURN(VNativeRef::New(Context, Object, Field->UProperty))
1677   Ветка EFieldType::FVerseProperty
1679     Объявляет — VRestValue& Slot = *Field->UProperty->ContainerPtrToValuePtr<VRestValue>(Object);
1681     Если (LIKELY(Slot.CanDefQuickly()) && GUObjectArray.IsDisregardForGC(Object))
1683       Объявляет — VValue Placeholder = Slot.Get(Context);
1684       Вызывает Placeholder.AsPlaceholder().AddRef(Context)
1685       Вызывает V_RETURN(Placeholder)
1688     Вызывает V_RETURN(Slot.Get(Context))
1690   Ветка EFieldType::Constant
1692     Объявляет — VValue FieldValue = Field->Value.Get();
1696     Если (Self.IsUninitialized())
1698       Записывает в Self значение Object
1703     Если (VFunction* Function = FieldValue.DynamicCast<VFunction>(); Function && !Function->HasSelf())
1705       Вызывает V_RETURN(Function->Bind(Context, Self))
1707     Иначе
1707       Если (VAccessor* Accessor = FieldValue.DynamicCast<VAccessor>())
1709         Вызывает V_RETURN(VAccessorRef::New(Context, Self, *Accessor))
1711     Вызывает V_RETURN(FieldValue)
1713   Ветка EFieldType::Offset
1714   Ветка default
1715     Вызывает VERSE_UNREACHABLE()
```

<a id="sym-1250317"></a>

## UVerseClass::VisitMembers

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1719 · function

```
void UVerseClass::VisitMembers(Verse::FAllocationContext Context,UObject * Object,Verse::FDebuggerVisitor & Visitor)
```

AST · строки 1719–1729

```
1721 Объявляет — using namespace Verse;
1722 Вызывает Visitor.VisitObject([Context, Object, &Visitor] { VShape& Shape = UVerseClass::GetShapeForLoadField(Context, Object->GetClass()); for (auto It = Shape.CreateFieldsIterator(); It; ++It) { Visitor.Visit(UVerseClass::LoadField(Context, Object, &It->Value), It->Key->AsStringView()); } })
```

<a id="sym-1250318"></a>

## UVerseClass::VisitMembers::__anona07b1d220c02

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1722 · function

```
UVerseClass::VisitMembers::__anona07b1d220c02
```

Лямбда AST · строки 1722–1728

```
1722 Захват лямбды — [Context, Object, &Visitor]
1723 Объявляет — VShape& Shape = UVerseClass::GetShapeForLoadField(Context, Object->GetClass());
1724 Цикл — for (auto It = Shape.CreateFieldsIterator(); It; ++It)
1726   Вызывает Visitor.Visit(UVerseClass::LoadField(Context, Object, &It->Value), It->Key->AsStringView())
```

<a id="sym-1250319"></a>

## UVerseClass::AddReferencedObjects

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1731 · function

```
void UVerseClass::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1731–1736

```
1733 Вызывает Super::AddReferencedObjects(InThis, Collector)
1734 Объявляет — UVerseClass* This = static_cast<UVerseClass*>(InThis);
1735 Вызывает Collector.AddReferencedVerseValue(This->Shape)
```

<a id="sym-1250320"></a>

## VerseClassPrivate::CanTreatAsInstancedProperty

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1749 · function

```
bool VerseClassPrivate::CanTreatAsInstancedProperty(FProperty * RefProp)
```

AST · строки 1749–1762

```
1752 Объявляет — static const FName ContextSelfName("_Self");
1753 Объявляет — const bool bHasTaskClassNamePrefix = RefProp->GetOwnerClass()->GetName().StartsWith(Verse::FPackageName::TaskUClassPrefix);
1754 Если (bHasTaskClassNamePrefix && RefProp->HasAnyPropertyFlags(CPF_Parm) && RefProp->GetFName() == ContextSelfName)
1758   Возвращает false
1761 Возвращает true
```

<a id="sym-1250321"></a>

## VerseClassPrivate::ApplyInstancedObjectPropertyFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1765 · function

```
void VerseClassPrivate::ApplyInstancedObjectPropertyFlags(FProperty * RefProp)
```

AST · строки 1765–1831

```
1767 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(RefProp))
1769   Вызывает ApplyInstancedObjectPropertyFlags(ArrayProperty->Inner)
1770   Если (ArrayProperty->Inner->ContainsInstancedObjectProperty())
1772     Вызывает ArrayProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
1775 Иначе
1775   Если (FSetProperty* SetProperty = CastField<FSetProperty>(RefProp))
1777     Вызывает ApplyInstancedObjectPropertyFlags(SetProperty->ElementProp)
1778     Если (SetProperty->ElementProp->ContainsInstancedObjectProperty())
1780       Вызывает SetProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
1783   Иначе
1783     Если (FMapProperty* MapProperty = CastField<FMapProperty>(RefProp))
1785       Вызывает ApplyInstancedObjectPropertyFlags(MapProperty->KeyProp)
1786       Вызывает ApplyInstancedObjectPropertyFlags(MapProperty->ValueProp)
1787       Если (MapProperty->KeyProp->ContainsInstancedObjectProperty() || MapProperty->ValueProp->ContainsInstancedObjectProperty())
1790         Вызывает MapProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
1793     Иначе
1793       Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(RefProp))
1795         Вызывает ApplyInstancedObjectPropertyFlags(OptionalProperty->GetValueProperty())
1796         Если (OptionalProperty->GetValueProperty()->ContainsInstancedObjectProperty())
1798           Вызывает OptionalProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
1801       Иначе
1801         Если (FStructProperty* StructProperty = CastField<FStructProperty>(RefProp))
1805           Вызывает StructProperty->SetPropertyFlags(CPF_ContainsInstancedReference)
1807         Иначе
1807           Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(RefProp))
1809             Вызывает ObjectProperty->SetPropertyFlags(CPF_PersistentInstance | CPF_ExportObject | CPF_InstancedReference)
1810             Ветка препроцессора — #if WITH_EDITOR
1813               Если (!ObjectProperty->HasMetaData(MD_EditInline))
1815                 Вызывает ObjectProperty->SetMetaData(MD_SupportsDynamicInstance, TEXT("true"))
1819 Ветка препроцессора — #if WITH_VERSE_BPVM
1820   Вложенное определение — else if (FVerseDynamicProperty* DynamicProperty = CastField<FVerseDynamicProperty>(RefProp))
1825 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1826   Вложенное определение — else if (FVRestValueProperty* RestValueProperty = CastField<FVRestValueProperty>(RefProp))
```

<a id="sym-1250322"></a>

## VerseClassPrivate::ClearInstancedObjectPropertyFlags

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1834 · function

```
void VerseClassPrivate::ClearInstancedObjectPropertyFlags(FProperty * RefProp)
```

AST · строки 1834–1904

```
1836 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(RefProp))
1838   Если (ArrayProperty->Inner->ContainsInstancedObjectProperty())
1840     Вызывает ArrayProperty->ClearPropertyFlags(CPF_ContainsInstancedReference)
1843   Вызывает ClearInstancedObjectPropertyFlags(ArrayProperty->Inner)
1845 Иначе
1845   Если (FSetProperty* SetProperty = CastField<FSetProperty>(RefProp))
1847     Если (SetProperty->ElementProp->ContainsInstancedObjectProperty())
1849       Вызывает SetProperty->ClearPropertyFlags(CPF_ContainsInstancedReference)
1852     Вызывает ClearInstancedObjectPropertyFlags(SetProperty->ElementProp)
1854   Иначе
1854     Если (FMapProperty* MapProperty = CastField<FMapProperty>(RefProp))
1856       Если (MapProperty->KeyProp->ContainsInstancedObjectProperty() || MapProperty->ValueProp->ContainsInstancedObjectProperty())
1859         Вызывает MapProperty->ClearPropertyFlags(CPF_ContainsInstancedReference)
1862       Вызывает ClearInstancedObjectPropertyFlags(MapProperty->KeyProp)
1863       Вызывает ClearInstancedObjectPropertyFlags(MapProperty->ValueProp)
1865     Иначе
1865       Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(RefProp))
1867         Если (OptionalProperty->GetValueProperty()->ContainsInstancedObjectProperty())
1869           Вызывает OptionalProperty->ClearPropertyFlags(CPF_ContainsInstancedReference)
1872         Вызывает ClearInstancedObjectPropertyFlags(OptionalProperty->GetValueProperty())
1874       Иначе
1874         Если (FStructProperty* StructProperty = CastField<FStructProperty>(RefProp))
1878           Вызывает StructProperty->ClearPropertyFlags(CPF_ContainsInstancedReference)
1880         Иначе
1880           Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(RefProp))
1882             Вызывает ObjectProperty->ClearPropertyFlags(CPF_PersistentInstance | CPF_ExportObject | CPF_InstancedReference)
1883             Ветка препроцессора — #if WITH_EDITOR
1886               Если (!ObjectProperty->HasMetaData(MD_EditInline))
1888                 Вызывает ObjectProperty->RemoveMetaData(MD_SupportsDynamicInstance)
1892 Ветка препроцессора — #if WITH_VERSE_BPVM
1893   Вложенное определение — else if (FVerseDynamicProperty* DynamicProperty = CastField<FVerseDynamicProperty>(RefProp))
1898 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1899   Вложенное определение — else if (FVRestValueProperty* RestValueProperty = CastField<FVRestValueProperty>(RefProp))
```

<a id="sym-1250323"></a>

## UVerseClass::EnableDynamicInstancedReferenceSupport

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1908 · function

```
void UVerseClass::EnableDynamicInstancedReferenceSupport()
```

AST · строки 1908–1930

```
1911 Если (!HasInstancedSemantics())
1913   Завершает вызов без значения
1917 Цикл — for (FProperty* RefProp = RefLink; RefProp && RefProp->GetOwnerClass() == this; RefProp = RefProp->NextRef)
1919   Если (VerseClassPrivate::CanTreatAsInstancedProperty(RefProp))
1921     Вызывает VerseClassPrivate::ClearInstancedObjectPropertyFlags(RefProp)
1926 Обновляет SolClassFlags операцией &= с ~VCLASS_HasInstancedSemantics
1929 Записывает в bNeedsDynamicSubobjectInstancing значение true
```

<a id="sym-1250324"></a>

## UVerseClass::DisableDynamicInstancedReferenceSupport

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1932 · function

```
void UVerseClass::DisableDynamicInstancedReferenceSupport()
```

AST · строки 1932–1954

```
1935 Если (HasInstancedSemantics())
1937   Завершает вызов без значения
1941 Цикл — for (FProperty* RefProp = RefLink; RefProp && RefProp->GetOwnerClass() == this; RefProp = RefProp->NextRef)
1943   Если (VerseClassPrivate::CanTreatAsInstancedProperty(RefProp))
1945     Вызывает VerseClassPrivate::ApplyInstancedObjectPropertyFlags(RefProp)
1950 Обновляет SolClassFlags операцией |= с VCLASS_HasInstancedSemantics
1953 Записывает в bNeedsDynamicSubobjectInstancing значение false
```

<a id="sym-1250325"></a>

## UVerseClass::ResetUHTNative

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1956 · function

```
UVerseClass::FStaleClassInfo UVerseClass::ResetUHTNative()
```

AST · строки 1956–1971

```
1958 Вызывает check(IsUHTNative())
1960 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
1961   Вызывает Shape.Reset(0)
1964 Объявляет — FStaleClassInfo StaleState;
1965 Записывает в StaleState.SourceClass значение this
1966 Вызывает Swap(StaleState.DisplayNameToUENameFunctionMap, DisplayNameToUENameFunctionMap)
1967 Вызывает Swap(StaleState.FunctionMangledNames, FunctionMangledNames)
1968 Вызывает Swap(StaleState.TaskClasses, TaskClasses)
1969 Вызывает StripVerseGeneratedFunctions(&StaleState.Children)
1970 Возвращает StaleState
```

<a id="sym-1250326"></a>

## UVerseClass::StripVerseGeneratedFunctions

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 1973 · function

```
void UVerseClass::StripVerseGeneratedFunctions(TArray<TKeyValuePair<FName,TObjectPtr<UField>>> * StrippedFields)
```

AST · строки 1973–2002

```
1975 Объявляет — UField* Current = Children;
1976 Записывает в Children значение nullptr
1977 Объявляет — UField::FLinkedListBuilder KeepBuilder(ToRawPtr(MutableView(Children)));
1978 Цикл с условием — while (Current != nullptr)
1980   Объявляет — UField* NextField = Current->Next;
1981   Записывает в Current->Next значение nullptr
1982   Если (UVerseFunction::IsVerseGeneratedFunction(Current))
1984     Если (UFunction* AsFunction = Cast<UFunction>(Current))
1986       Вызывает RemoveFunctionFromFunctionMap(AsFunction)
1987       Объявляет — FName OriginalName = AsFunction->GetFName();
1988       Вызывает Verse::Names::MakeTypeDead(AsFunction, AsFunction->GetOuter())
1989       Если (StrippedFields != nullptr)
1991         Вызывает StrippedFields->Emplace(OriginalName, AsFunction)
1995   Иначе
1997     Вызывает KeepBuilder.AppendNoTerminate(*Current)
1999   Записывает в Current значение NextField
2001 Вызывает ClearFunctionMapsCaches()
```

<a id="sym-1250327"></a>

## UVerseClass::BindVerseFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 2005 · function

```
void UVerseClass::BindVerseFunction(const char * DecoratedFunctionName,FNativeFuncPtr NativeThunkPtr)
```

AST · строки 2005–2022

```
2007 Объявляет — FString UEName = Verse::Names::VerseFuncToUEName(FString(DecoratedFunctionName));
2008 Объявляет — FName UEFName = FName(UEName);
2011 Объявляет — FNativeFunctionLookup* FuncMapping = NativeFunctionLookupTable.FindByPredicate([UEFName](const FNativeFunctionLookup& NativeFunctionLookup) { return UEFName == NativeFunctionLookup.Name; });
2014 Если (FuncMapping == nullptr)
2016   Вызывает NativeFunctionLookupTable.Emplace(UEFName, NativeThunkPtr)
2018 Иначе
2020   Записывает в FuncMapping->Pointer значение NativeThunkPtr
```

<a id="sym-1250328"></a>

## UVerseClass::BindVerseFunction::__anona07b1d220d02

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 2011 · function

```
UVerseClass::BindVerseFunction::__anona07b1d220d02(const FNativeFunctionLookup& NativeFunctionLookup)
```

Лямбда AST · строки 2011–2013

```
2011 Захват лямбды — [UEFName]
2012 Возвращает UEFName == NativeFunctionLookup.Name
```

<a id="sym-1250329"></a>

## UVerseClass::BindVerseCoroClass

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 2026 · function

```
void UVerseClass::BindVerseCoroClass(const char * DecoratedFunctionName,FNativeFuncPtr NativeThunkPtr)
```

AST · строки 2026–2036

```
2028 Объявляет — FString UEName = Verse::Names::VerseFuncToUEName(FString(DecoratedFunctionName));
2030 Объявляет — const FString TaskClassName = Verse::FPackageName::GetTaskUClassName(*this, *UEName);
2031 Объявляет — UVerseClass* TaskClass = FindObject<UVerseClass>(GetOutermost(), *TaskClassName);
2032 Если (ensureAlwaysMsgf(TaskClass, TEXT("Failed to find coroutine task class: `%s`"), *TaskClassName))
2034   Вызывает TaskClass->BindVerseFunction("Update", NativeThunkPtr)
```

<a id="sym-1250330"></a>

## UVerseClass::SetVerseCallableThunks

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 2040 · function

```
void UVerseClass::SetVerseCallableThunks(const FVerseCallableThunk * InThunks,uint32 NumThunks)
```

AST · строки 2040–2043

```
2042 Записывает в VerseCallableThunks значение TConstArrayView<FVerseCallableThunk>(InThunks, NumThunks)
```

<a id="sym-1250331"></a>

## UVerseClass::BindVerseCallableFunctions

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 2047 · function

```
void UVerseClass::BindVerseCallableFunctions(Verse::VPackage * VersePackage,FUtf8StringView VerseScopePath)
```

AST · строки 2047–2053

```
2049 Перебор — for (const FVerseCallableThunk& Thunk : VerseCallableThunks)
2051   Вызывает Verse::VNativeProcedure::SetThunk(VersePackage, VerseScopePath, Thunk.NameUTF8, Thunk.Pointer)
```

<a id="sym-1250332"></a>

## Verse::IsInternalCodegenAsset

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseClass.cpp, строка 2058 · function

```
bool Verse::IsInternalCodegenAsset(const UObject & Object)
```

AST · строки 2058–2070

```
2061 Если (const UVerseClass* MaybeVerseClass = Cast<UVerseClass>(&Object); MaybeVerseClass && MaybeVerseClass->SolClassFlags & EVerseClassFlags::VCLASS_InternalCodegen)
2063   Возвращает true
2065 Если (const UVerseStruct* MaybeVerseStruct = Cast<UVerseStruct>(&Object); MaybeVerseStruct && MaybeVerseStruct->VerseClassFlags & EVerseClassFlags::VCLASS_InternalCodegen)
2067   Возвращает true
2069 Возвращает false
```

<a id="sym-1250333"></a>

## UVerseEnum::UVerseEnum

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseEnum.cpp, строка 15 · function

```
UVerseEnum::UVerseEnum(const FObjectInitializer & ObjectInitialzer)
```

AST · строки 15–18

```
16 Инициализирует — : UEnum(ObjectInitialzer)
17 Пустое тело функции.
```

<a id="sym-1250334"></a>

## UVerseEnum::Serialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseEnum.cpp, строка 20 · function

```
void UVerseEnum::Serialize(FArchive & Ar)
```

AST · строки 20–36

```
22 Вызывает Super::Serialize(Ar)
24 Ветка препроцессора — #if WITH_VERSE_BPVM
25   Если (Ar.IsLoading())
28     Если (IsNativeBound())
30       Объявляет — Verse::IEngineEnvironment* Environment = Verse::VerseVM::GetEngineEnvironment();
31       Вызывает ensure(Environment)
32       Вызывает Environment->TryBindVniType(this)
```

<a id="sym-1250335"></a>

## UVerseEnum::PreSave

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseEnum.cpp, строка 38 · function

```
void UVerseEnum::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 38–63

```
40 Вызывает Super::PreSave(ObjectSaveContext)
42 Ветка препроцессора — #if WITH_EDITOR
44   Если (ObjectSaveContext.IsCooking() && (ObjectSaveContext.GetSaveFlags() & SAVE_Optional))
46     Если (!CachedCookedMetaDataPtr)
48       Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::NewCookedMetaData<UEnumCookedMetaData>(this, "CookedEnumMetaData")
51     Вызывает CachedCookedMetaDataPtr->CacheMetaData(this)
53     Если (!CachedCookedMetaDataPtr->HasMetaData())
55       Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UEnumCookedMetaData>(CachedCookedMetaDataPtr)
58   Иначе
58     Если (CachedCookedMetaDataPtr)
60       Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UEnumCookedMetaData>(CachedCookedMetaDataPtr)
```

<a id="sym-1250336"></a>

## UVerseFunction::UVerseFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 12 · function

```
UVerseFunction::UVerseFunction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-1250337"></a>

## UVerseFunction::UVerseFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 17 · function

```
UVerseFunction::UVerseFunction(const FObjectInitializer & ObjectInitializer,UFunction * InSuperFunction,EFunctionFlags InFunctionFlags,SIZE_T ParamsSize)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer, InSuperFunction, InFunctionFlags, ParamsSize)
19 Пустое тело функции.
```

<a id="sym-1250338"></a>

## UVerseFunction::AddReferencedObjects

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 23 · function

```
void UVerseFunction::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 23–28

```
25 Вызывает Super::AddReferencedObjects(InThis, Collector)
26 Объявляет — UVerseFunction* This = static_cast<UVerseFunction*>(InThis);
27 Вызывает Collector.AddReferencedVerseValue(This->Callee)
```

<a id="sym-1250339"></a>

## __anon181876d20111::DEFINE_FUNCTION

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 32 · function

```
__anon181876d20111::DEFINE_FUNCTION(InvokeCalleeThunk)
```

AST с фрагментами · строки 32–53

```
34 Объявляет — Verse::FOpResult OpResult{Verse::FOpResult::Error};
36 Вызывает AutoRTFM::Open([&] AUTORTFM_DISABLE { // TODO: Marshal arguments Verse::VFunction::Args ArgValues; P_FINISH; Verse::FRunningContext RunningContext = Verse::FRunningContextPromise{}; UVerseFunction* ThisFunction = CastChecked<UVerseFunction>(Stack.CurrentNativeFunction); Verse::VValue Self(Context); // Invoke the callee RunningContext.EnterVM([RunningContext, ThisFunction, Self, &ArgValues, &OpResult] { OpResult = ThisFunction->Callee->InvokeWithSelf(RunningContext, Self, MoveTemp(ArgValues)); }); })
52 Вызывает ensure(OpResult.IsReturn())
```

<a id="sym-1250340"></a>

## __anon181876d20111::DEFINE_FUNCTION::__anon181876d20202

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 46 · function

```
__anon181876d20111::DEFINE_FUNCTION::__anon181876d20202
```

Лямбда AST · строки 46–48

```
46 Захват лямбды — [RunningContext, ThisFunction, Self, &ArgValues, &OpResult]
47 Записывает в OpResult значение ThisFunction->Callee->InvokeWithSelf(RunningContext, Self, MoveTemp(ArgValues))
```

<a id="sym-1250341"></a>

## UVerseFunction::Bind

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 57 · function

```
void UVerseFunction::Bind()
```

AST · строки 57–85

```
59 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
60   Вызывает SetNativeFunc(&InvokeCalleeThunk)
62 Ветка препроцессора — #if WITH_VERSE_BPVM
63   Если (EnumHasAnyFlags(FunctionFlags, FUNC_Native) && EnumHasAnyFlags(VerseFunctionFlags, EVerseFunctionFlags::UHTTaskUpdate))
65     Объявляет — UClass* OwnerClass = GetOwnerClass();
66     Если (OwnerClass != nullptr)
68       Объявляет — FName Name = GetFName();
69       Объявляет — FNativeFunctionLookup* Found = OwnerClass->NativeFunctionLookupTable.FindByPredicate([=](const FNativeFunctionLookup& NativeFunctionLookup) { return Name == NativeFunctionLookup.Name; });
70       Если (Found)
72         Вызывает SetNativeFunc(Found->Pointer)
73         Завершает вызов без значения
77     Если (TryBindingCoroutine())
79       Завершает вызов без значения
83   Вызывает UFunction::Bind()
```

<a id="sym-1250342"></a>

## UVerseFunction::Bind::__anon181876d20302

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 69 · function

```
UVerseFunction::Bind::__anon181876d20302(const FNativeFunctionLookup& NativeFunctionLookup)
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [=]
69 Возвращает Name == NativeFunctionLookup.Name
```

<a id="sym-1250343"></a>

## UVerseFunction::TryBindingCoroutine

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 88 · function

```
bool UVerseFunction::TryBindingCoroutine()
```

AST · строки 88–127

```
90 Объявляет — UClass* TaskClass = GetOwnerClass();
91 Если (TaskClass == nullptr)
93   Возвращает false
96 Объявляет — FNameBuilder TaskClassName(TaskClass->GetFName());
97 Объявляет — TStringView TaskClassNameView(TaskClassName.ToView());
98 Если (!TaskClassNameView.StartsWith(Verse::FPackageName::TaskUClassPrefix))
100   Возвращает false
103 Вызывает TaskClassNameView.RightChopInline(FCString::Strlen(Verse::FPackageName::TaskUClassPrefix))
104 Объявляет — int Index;
105 Если (!TaskClassNameView.FindChar('$', Index))
107   Возвращает false
110 Объявляет — FStringView ClassNameView = TaskClassNameView.Left(Index);
111 Объявляет — FStringView FuncNameView = TaskClassNameView.RightChop(Index + 1);
112 Объявляет — UClass* VerseClass = FindObjectFast<UClass>(TaskClass->GetOuter(), FName(ClassNameView));
113 Если (VerseClass == nullptr)
115   Возвращает false
118 Объявляет — FName Name(FuncNameView);
119 Объявляет — FNativeFunctionLookup* Found = VerseClass->NativeFunctionLookupTable.FindByPredicate([=](const FNativeFunctionLookup& NativeFunctionLookup) { return Name == NativeFunctionLookup.Name; });
120 Если (Found)
122   Вызывает SetNativeFunc(Found->Pointer)
123   Вызывает TaskClass->NativeFunctionLookupTable.Emplace(GetFName(), Found->Pointer)
124   Возвращает true
126 Возвращает false
```

<a id="sym-1250344"></a>

## UVerseFunction::TryBindingCoroutine::__anon181876d20402

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 119 · function

```
UVerseFunction::TryBindingCoroutine::__anon181876d20402(const FNativeFunctionLookup& NativeFunctionLookup)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — [=]
119 Возвращает Name == NativeFunctionLookup.Name
```

<a id="sym-1250345"></a>

## UVerseFunction::GetUFunctionFName

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseFunction.cpp, строка 132 · function

```
FName UVerseFunction::GetUFunctionFName(Verse::VFunction & Callee)
```

AST · строки 132–148

```
134 Объявляет — FUtf8StringView Name;
135 Если (Verse::VProcedure* Procedure = Callee.Procedure.Get().DynamicCast<Verse::VProcedure>())
137   Записывает в Name значение Procedure->Name->AsStringView()
139 Иначе
139   Если (Verse::VNativeProcedure* NativeProcedure = Callee.Procedure.Get().DynamicCast<Verse::VNativeProcedure>())
141     Записывает в Name значение NativeProcedure->Name->AsStringView()
143   Иначе
145     Вызывает VERSE_UNREACHABLE()
147 Возвращает Verse::Names::VerseFuncToUEFName(StringCast<TCHAR>(Name.GetData(), Name.Len()))
```

<a id="sym-1250346"></a>

## OnVerseHangDetectionThresholdChanged

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 17 · function

```
void OnVerseHangDetectionThresholdChanged()
```

Передаёт управление UE_LOGF с аргументами LogVerseVM, Log, "Verse hang detection threshold changed to '%f'", GVerseHangDetectionThresholdSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает UE_LOGF(LogVerseVM, Log, "Verse hang detection threshold changed to '%f'", GVerseHangDetectionThresholdSeconds)
```

<a id="sym-1250347"></a>

## __anonb9e39c890102

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 26 · function

```
__anonb9e39c890102(IConsoleVariable*)
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Вызывает OnVerseHangDetectionThresholdChanged()
```

<a id="sym-1250348"></a>

## __anonb9e39c890211::FOverheadTracker::Get

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 52 · function

```
FOverheadTracker & __anonb9e39c890211::FOverheadTracker::Get()
```

Границы Ctags · строки 52–56

```
54 Объявляет — thread_local FOverheadTracker TrackerInstance;
55 Возвращает TrackerInstance
```

<a id="sym-1250349"></a>

## __anonb9e39c890211::FOverheadTracker::InstallOverheadTracking

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 58 · function

```
void __anonb9e39c890211::FOverheadTracker::InstallOverheadTracking(TFunction<void ()> InOnOverheadBegin,TFunction<void (double Duration)> InOnOverheadEnd)
```

AST · строки 58–81

```
60 Если (!bInstalled)
62   Вызывает UE_LOGF(LogVerseVM, VeryVerbose, "OverheadTracking INSTALL: HasOnBegin=%d HasOnEnd=%d ThreadId=%u", (bool)InOnOverheadBegin, (bool)InOnOverheadEnd, FPlatformTLS::GetCurrentThreadId())
64   Записывает в OnOverheadBegin значение MoveTemp(InOnOverheadBegin)
65   Записывает в OnOverheadEnd значение MoveTemp(InOnOverheadEnd)
67   Ветка препроцессора — #if UE_TRACK_ENSURE_OVERHEAD_DURING_SCRIPTS
69     Записывает в PreviousEnsureHandler значение SetEnsureHandler([this](const FEnsureHandlerArgs& Args) -> bool { BeginOverheadScope(); return PreviousEnsureHandler ? PreviousEnsureHandler(Args) : false; })
75   Записывает в bInstalled значение true
77 Иначе
79   Вызывает UE_LOGF(LogVerseVM, Warning, "OverheadTracking INSTALL SKIPPED (already installed): ThreadId=%u", FPlatformTLS::GetCurrentThreadId())
```

<a id="sym-1250350"></a>

## __anonb9e39c890211::FOverheadTracker::InstallOverheadTracking::__anonb9e39c890302

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 69 · function

```
bool __anonb9e39c890211::FOverheadTracker::InstallOverheadTracking::__anonb9e39c890302(const FEnsureHandlerArgs& Args)
```

Лямбда AST · строки 69–72

```
69 Захват лямбды — [this]
70 Вызывает BeginOverheadScope()
71 Возвращает PreviousEnsureHandler ? PreviousEnsureHandler(Args) : false
```

<a id="sym-1250351"></a>

## __anonb9e39c890211::FOverheadTracker::UninstallOverheadTracking

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 83 · function

```
void __anonb9e39c890211::FOverheadTracker::UninstallOverheadTracking()
```

AST · строки 83–99

```
85 Если (bInstalled)
87   Вызывает UE_LOGF(LogVerseVM, VeryVerbose, "OverheadTracking UNINSTALL: HasOnBegin=%d HasOnEnd=%d ThreadId=%u", (bool)OnOverheadBegin, (bool)OnOverheadEnd, FPlatformTLS::GetCurrentThreadId())
89   Записывает в OnOverheadBegin значение nullptr
90   Записывает в OnOverheadEnd значение nullptr
92   Ветка препроцессора — #if UE_TRACK_ENSURE_OVERHEAD_DURING_SCRIPTS
94     Вызывает SetEnsureHandler(MoveTemp(PreviousEnsureHandler))
97   Записывает в bInstalled значение false
```

<a id="sym-1250352"></a>

## __anonb9e39c890211::FOverheadTracker::BeginOverheadScope

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 101 · function

```
void __anonb9e39c890211::FOverheadTracker::BeginOverheadScope()
```

AST · строки 101–115

```
103 Если (NestingDepth == 0)
105   Вызывает UE_LOGF(LogVerseVM, Log, "BeginOverheadScope HasOnBegin=%d", (bool)OnOverheadBegin)
107   Записывает в OverheadStartTime значение FPlatformTime::Seconds()
108   Если (OnOverheadBegin)
110     Вызывает OnOverheadBegin()
114 Операция — NestingDepth++
```

<a id="sym-1250353"></a>

## __anonb9e39c890211::FOverheadTracker::EndOverheadScope

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 117 · function

```
void __anonb9e39c890211::FOverheadTracker::EndOverheadScope()
```

AST · строки 117–135

```
119 Если (NestingDepth > 0)
121   Операция — --NestingDepth
122   Если (NestingDepth == 0)
124     Объявляет — const double OverheadDuration = FPlatformTime::Seconds() - OverheadStartTime;
126     Вызывает UE_LOGF(LogVerseVM, Log, "EndOverheadScope OverheadDuration=%.2f HasOnEnd=%d", OverheadDuration, (bool)OnOverheadBegin)
128     Записывает в OverheadStartTime значение 0.0
129     Если (OnOverheadEnd)
131       Вызывает OnOverheadEnd(OverheadDuration)
```

<a id="sym-1250354"></a>

## VerseHangDetection::VerseHangThreshold

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 154 · function

```
float VerseHangDetection::VerseHangThreshold()
```

AST · строки 154–186

```
156 Объявляет — float HangThreshold = GVerseHangDetectionThresholdSeconds;
158 Ветка препроцессора — #if !UE_BUILD_SHIPPING
159   Если (::IsRunningCommandlet())
161     Возвращает GVerseHangDetectionThresholdSecondsDuringCook
164   Объявляет — constexpr float VeryLargeHangThreshold = 120.0f;
166   Если (VeryLargeHangThreshold > GVerseHangDetectionThresholdSeconds)
172     Ветка препроцессора — #if AUTORTFM_SANITIZER
173       Записывает в HangThreshold значение VeryLargeHangThreshold
174       Ветка препроцессора — #else
177         Если (AutoRTFM::ForTheRuntime::GetRetryTransaction() != AutoRTFM::ForTheRuntime::EAutoRTFMRetryTransactionState::NoRetry)
179           Записывает в HangThreshold значение VeryLargeHangThreshold
185 Возвращает HangThreshold
```

<a id="sym-1250355"></a>

## VerseHangDetection::ShouldExcludeOverhead

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 188 · function

```
bool VerseHangDetection::ShouldExcludeOverhead()
```

AST · строки 188–191

```
190 Возвращает GVerseHangDetectionExcludeOverhead
```

<a id="sym-1250356"></a>

## VerseHangDetection::IsComputationLimitExceeded

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 193 · function

```
bool VerseHangDetection::IsComputationLimitExceeded(const double StartTime,double HangThreshold)
```

AST · строки 193–206

```
195 Если (StartTime == 0.0f)
197   Возвращает false
200 Объявляет — double RunningTime = ::FPlatformTime::Seconds() - StartTime;
201 Если (RunningTime < HangThreshold || (!GVerseHangDetectionDuringDebugging && ::FPlatformMisc::IsDebuggerPresent()))
203   Возвращает false
205 Возвращает true
```

<a id="sym-1250357"></a>

## VerseHangDetection::InstallOverheadTracking

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 208 · function

```
void VerseHangDetection::InstallOverheadTracking(TFunction<void ()> OnOverheadBegin,TFunction<void (double Duration)> OnOverheadEnd)
```

AST · строки 208–211

```
210 Вызывает FOverheadTracker::Get().InstallOverheadTracking(MoveTemp(OnOverheadBegin), MoveTemp(OnOverheadEnd))
```

<a id="sym-1250358"></a>

## VerseHangDetection::UninstallOverheadTracking

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 213 · function

```
void VerseHangDetection::UninstallOverheadTracking()
```

AST · строки 213–216

```
215 Вызывает FOverheadTracker::Get().UninstallOverheadTracking()
```

<a id="sym-1250359"></a>

## VerseHangDetection::BeginOverheadScope

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 218 · function

```
void VerseHangDetection::BeginOverheadScope()
```

AST · строки 218–221

```
220 Вызывает FOverheadTracker::Get().BeginOverheadScope()
```

<a id="sym-1250360"></a>

## VerseHangDetection::EndOverheadScope

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseHangDetection.cpp, строка 223 · function

```
void VerseHangDetection::EndOverheadScope()
```

AST · строки 223–226

```
225 Вызывает FOverheadTracker::Get().EndOverheadScope()
```

<a id="sym-1250361"></a>

## UVerseStruct::UVerseStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 28 · function

```
UVerseStruct::UVerseStruct(const FObjectInitializer & ObjectInitializer,UScriptStruct * InSuperStruct,ICppStructOps * InCppStructOps,EStructFlags InStructFlags,SIZE_T ExplicitSize,SIZE_T ExplicitAlignment)
```

AST · строки 28–45

```
35 Инициализирует — : Super( ObjectInitializer, InSuperStruct, InCppStructOps, InStructFlags, ExplicitSize, ExplicitAlignment)
44 Вызывает SetFlags(RF_WasLoaded | RF_LoadCompleted)
```

<a id="sym-1250362"></a>

## UVerseStruct::UVerseStruct

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 47 · function

```
UVerseStruct::UVerseStruct(const FObjectInitializer & ObjectInitializer)
```

AST · строки 47–50

```
48 Инициализирует — : UScriptStruct(ObjectInitializer)
49 Пустое тело функции.
```

<a id="sym-1250363"></a>

## UVerseStruct::Serialize

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 52 · function

```
void UVerseStruct::Serialize(FArchive & Ar)
```

AST · строки 52–70

```
57 Объявляет — bool bIsNativeCooked = IsUHTNative() && Ar.IsCooking();
58 Операция — Ar << bIsNativeCooked
59 Если (!bIsNativeCooked)
61   Вызывает Super::Serialize(Ar)
63 Иначе
```

<a id="sym-1250364"></a>

## UVerseStruct::Link

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 72 · function

```
void UVerseStruct::Link(FArchive & Ar,bool bRelinkExistingProperties)
```

AST · строки 72–108

```
74 Вызывает Super::Link(Ar, bRelinkExistingProperties)
78 Если (IsNativeBound())
80   Объявляет — Verse::IEngineEnvironment* Environment = Verse::VerseVM::GetEngineEnvironment();
81   Вызывает ensure(Environment)
82   Ветка препроцессора — #if WITH_VERSE_BPVM
83     Вызывает Environment->TryBindVniType(this)
85   Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
86     Вызывает Environment->TryBindVniType(&Class->GetPackage(), this)
90 Ветка препроцессора — #if WITH_VERSE_VM || defined(__INTELLISENSE__)
91   Если (Ar.IsLoading() && !IsUHTNative() && !IsTuple())
93     Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
94     Вызывает SetShape(Context, Class->CreateShapeForExistingUStruct(Context))
97   Если (IsTuple())
99     Объявляет — Verse::FAllocationContext Context = Verse::FAllocationContextPromise{};
101     Объявляет — FUtf8String MangledNameString = GetFName().ToUtf8String();
102     Объявляет — Verse::VUniqueString& MangledName = Verse::VUniqueString::New(Context, MangledNameString);
103     Объявляет — Verse::VTupleType* TupleType = Verse::GlobalProgram->LookupTupleType(Context, MangledName);
104     Вызывает V_DIE_UNLESS_MSG(TupleType, "Expected TupleTypeMap to contain `%hs`", *MangledNameString)
105     Вызывает TupleType->AddUStruct(Context, GetPackage(), this)
```

<a id="sym-1250365"></a>

## UVerseStruct::PreSave

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 110 · function

```
void UVerseStruct::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 110–135

```
112 Вызывает Super::PreSave(ObjectSaveContext)
114 Ветка препроцессора — #if WITH_EDITOR
116   Если (ObjectSaveContext.IsCooking() && (ObjectSaveContext.GetSaveFlags() & SAVE_Optional))
118     Если (!CachedCookedMetaDataPtr)
120       Записывает в CachedCookedMetaDataPtr значение CookedMetaDataUtil::NewCookedMetaData<UStructCookedMetaData>(this, "CookedStructMetaData")
123     Вызывает CachedCookedMetaDataPtr->CacheMetaData(this)
125     Если (!CachedCookedMetaDataPtr->HasMetaData())
127       Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UStructCookedMetaData>(CachedCookedMetaDataPtr)
130   Иначе
130     Если (CachedCookedMetaDataPtr)
132       Вызывает CookedMetaDataUtil::PurgeCookedMetaData<UStructCookedMetaData>(CachedCookedMetaDataPtr)
```

<a id="sym-1250366"></a>

## UVerseStruct::GetStructTypeHash

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 137 · function

```
uint32 UVerseStruct::GetStructTypeHash(const void * Src) const
```

AST · строки 137–159

```
140 Если (UScriptStruct::ICppStructOps* TheCppStructOps = GetCppStructOps())
142   Если (ensureMsgf(TheCppStructOps->HasGetTypeHash(), TEXT("Expected comparable C++/Verse struct %s to have C++ GetTypeHash function defined"), *GetName()))
144     Возвращает TheCppStructOps->GetStructTypeHash(Src)
149 Объявляет — uint32 CumulativeHash = 0;
150 Цикл — for (TFieldIterator<FProperty> PropertyIt(this); PropertyIt; ++PropertyIt)
152   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < PropertyIt->ArrayDim; ArrayIndex++)
154     Объявляет — const uint32 PropertyHash = PropertyIt->GetValueTypeHash(PropertyIt->ContainerPtrToValuePtr<uint8>(Src, ArrayIndex));
155     Записывает в CumulativeHash значение HashCombineFast(CumulativeHash, PropertyHash)
158 Возвращает CumulativeHash
```

<a id="sym-1250367"></a>

## UVerseStruct::GetAssetRegistryTags

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 161 · function

```
void UVerseStruct::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 161–173

```
163 Вызывает Super::GetAssetRegistryTags(Context)
165 Ветка препроцессора — #if WITH_EDITOR
168   Если (VerseClassFlags & VCLASS_InternalCodegen)
170     Вызывает Context.AddTag(FAssetRegistryTag(Verse::InternalCodegenAssetRegistryTagName, TEXT("True"), FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1250368"></a>

## UVerseStruct::GetAuthoredNameForField

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 175 · function

```
FString UVerseStruct::GetAuthoredNameForField(const FField * Field) const
```

AST · строки 175–191

```
177 Ветка препроцессора — #if WITH_EDITORONLY_DATA
179   Если (Field)
181     Объявляет — static const FName NAME_DisplayName("DisplayName");
182     Если (const FString* NativeDisplayName = Field->FindMetaData(NAME_DisplayName))
184       Возвращает *NativeDisplayName
190 Возвращает Super::GetAuthoredNameForField(Field)
```

<a id="sym-1250369"></a>

## UVerseStruct::InvokeDefaultFactoryFunction

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 193 · function

```
void UVerseStruct::InvokeDefaultFactoryFunction(uint8 * InStructData) const
```

AST · строки 193–202

```
195 Если (!verse::FExecutionContext::IsExecutionBlocked())
197   Если (FactoryFunction && ModuleClass)
199     Вызывает ModuleClass->ProcessEvent(FactoryFunction, InStructData)
```

<a id="sym-1250370"></a>

## UVerseStruct::ResetUHTNative

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 205 · function

```
void UVerseStruct::ResetUHTNative()
```

Передаёт управление Shape.Reset с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Shape.Reset(0)
```

<a id="sym-1250371"></a>

## UVerseStruct::SetShape

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 210 · function

```
void UVerseStruct::SetShape(Verse::FAllocationContext Context,Verse::VShape * InShape)
```

AST · строки 210–218

```
212 Вызывает V_DIE_UNLESS(Shape.CanDefQuickly())
213 Если (GUObjectArray.IsDisregardForGC(this))
215   Вызывает InShape->AddRef(Context)
217 Вызывает Shape.Set(Context, *InShape)
```

<a id="sym-1250372"></a>

## UVerseStruct::AddReferencedObjects

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 220 · function

```
void UVerseStruct::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 220–225

```
222 Вызывает Super::AddReferencedObjects(InThis, Collector)
223 Объявляет — UVerseStruct* This = static_cast<UVerseStruct*>(InThis);
224 Вызывает Collector.AddReferencedVerseValue(This->Shape)
```

<a id="sym-1250373"></a>

## UVerseStruct::AssembleReferenceTokenStream

Source/Runtime/CoreUObject/Private/VerseVM/VVMVerseStruct.cpp, строка 227 · function

```
void UVerseStruct::AssembleReferenceTokenStream(bool bForce)
```

AST · строки 227–249

```
229 Если (!ReferenceSchema.Get().IsEmpty() && !bForce)
231   Завершает вызов без значения
234 Если (MinAlignment < sizeof(UObject*))
236   Завершает вызов без значения
239 Объявляет — UE::GC::FSchemaBuilder Schema(GetStructureSize());
240 Объявляет — UE::GC::FPropertyStack DebugPath;
241 Объявляет — FStructProperty DummyStructProperty(nullptr, NAME_None);
242 Записывает в DummyStructProperty.Struct значение this
243 Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
245 Вызывает DummyStructProperty.EmitReferenceInfo(Schema, 0, EncounteredStructProps, DebugPath)
247 Объявляет — UE::GC::FSchemaView View(Schema.Build(), UE::GC::EOrigin::Other);
248 Вызывает ReferenceSchema.Set(View)
```

<a id="sym-1250374"></a>

## Verse::DEFINE_DERIVED_VCPPCLASSINFO

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 12 · prototype

```
Verse::DEFINE_DERIVED_VCPPCLASSINFO(VWeakCellMap)
```

[Одноимённые определения макроса](macros.md#macro-399)

<a id="sym-1250375"></a>

## Verse::VWeakCellMap::Find

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 15 · function

```
VCell * Verse::VWeakCellMap::Find(FAccessContext Context,VCell * Key)
```

AST · строки 15–28

```
17 Вызывает V_DIE_UNLESS(Key)
18 Объявляет — FCellUniqueLock Lock(Mutex);
19 Объявляет — VCell** Result = Map.Find(Key);
20 Если (Result)
22   Возвращает Context.RunWeakReadBarrier(*Result)
24 Иначе
26   Возвращает nullptr
```

<a id="sym-1250376"></a>

## Verse::VWeakCellMap::Add

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 30 · function

```
void Verse::VWeakCellMap::Add(FAccessContext Context,VCell * Key,VCell * Value)
```

AST · строки 30–39

```
32 Вызывает V_DIE_UNLESS(Key)
33 Вызывает V_DIE_UNLESS(Value)
34 Объявляет — FCellUniqueLock Lock(Mutex);
35 Объявляет — TNativeAllocationGuard NativeAllocationGuard(this);
36 Вызывает Context.RunWriteBarrierNonNull(Value)
37 Вызывает Key->AddWeakMapping(this, Value)
38 Вызывает Map.Add(Key, Value)
```

<a id="sym-1250377"></a>

## Verse::VWeakCellMap::Remove

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 41 · function

```
void Verse::VWeakCellMap::Remove(VCell * Key)
```

AST · строки 41–48

```
43 Вызывает V_DIE_UNLESS(Key)
44 Объявляет — FCellUniqueLock Lock(Mutex);
45 Объявляет — TNativeAllocationGuard NativeAllocationGuard(this);
46 Вызывает Key->RemoveWeakMapping(this)
47 Вызывает Map.Remove(Key)
```

<a id="sym-1250378"></a>

## Verse::VWeakCellMap::VisitReferencesImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 51 · function

```
void Verse::VWeakCellMap::VisitReferencesImpl(TVisitor & Visitor)
```

AST · строки 51–62

```
53 Объявляет — FCellUniqueLock Lock(Mutex);
54 Цикл — for (auto It = Map.CreateIterator(); It; ++It)
56   Если (Visitor.IsMarked(It->Key, TEXT("Key")))
58     Вызывает Visitor.VisitNonNull(It->Value, TEXT("Value"))
61 Вызывает Visitor.ReportNativeBytes(GetAllocatedSize())
```

<a id="sym-1250379"></a>

## Verse::VWeakCellMap::ConductCensusImpl

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 64 · function

```
void Verse::VWeakCellMap::ConductCensusImpl()
```

AST · строки 64–85

```
66 Объявляет — FCellUniqueLock Lock(Mutex);
67 Объявляет — TNativeAllocationGuard NativeAllocationGuard(this);
68 Вызывает V_DIE_UNLESS(FHeap::IsMarked(this))
69 Цикл — for (auto It = Map.CreateIterator(); It; ++It)
76   Если (FHeap::IsMarked(It->Key))
78     Вызывает V_DIE_UNLESS(FHeap::IsMarked(It->Value))
80   Иначе
82     Вызывает It.RemoveCurrent()
```

<a id="sym-1250380"></a>

## Verse::VWeakCellMap::VWeakCellMap

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 87 · function

```
Verse::VWeakCellMap::VWeakCellMap(FAllocationContext Context)
```

AST · строки 87–91

```
88 Инициализирует — : VCell(Context, &GlobalTrivialEmergentType.Get(Context))
90 Вызывает FHeap::ReportAllocatedNativeBytes(GetAllocatedSize())
```

<a id="sym-1250381"></a>

## Verse::VWeakCellMap::~VWeakCellMap

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakCellMap.cpp, строка 93 · function

```
Verse::VWeakCellMap::~VWeakCellMap()
```

AST · строки 93–96

```
95 Вызывает FHeap::ReportDeallocatedNativeBytes(GetAllocatedSize())
```

<a id="sym-1250382"></a>

## Verse::FWeakKeyMap::FWeakKeyMap

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMap.cpp, строка 12 · function

```
Verse::FWeakKeyMap::FWeakKeyMap()
```

AST · строки 12–15

```
14 Вызывает FHeap::ReportAllocatedNativeBytes(GetAllocatedSize())
```

<a id="sym-1250383"></a>

## Verse::FWeakKeyMap::~FWeakKeyMap

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMap.cpp, строка 17 · function

```
Verse::FWeakKeyMap::~FWeakKeyMap()
```

AST · строки 17–20

```
19 Вызывает FHeap::ReportDeallocatedNativeBytes(GetAllocatedSize())
```

<a id="sym-1250384"></a>

## Verse::FWeakKeyMap::HasEntriesForKey

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMap.cpp, строка 22 · function

```
bool Verse::FWeakKeyMap::HasEntriesForKey(VCell * Key) const
```

AST · строки 22–33

```
24 Объявляет — const TMap<VCell*, VCell*>* MapMap = InternalMap.Find(Key);
25 Если (MapMap)
27   Возвращает !MapMap->IsEmpty()
29 Иначе
31   Возвращает false
```

<a id="sym-1250385"></a>

## Verse::FWeakKeyMap::Add

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMap.cpp, строка 35 · function

```
void Verse::FWeakKeyMap::Add(VCell * Key,VCell * Map,VCell * Value)
```

AST · строки 35–39

```
37 Объявляет — TNativeAllocationGuard NativeAllocationGuard(this);
38 Вызывает InternalMap.Emplace(Key).Add(Map, Value)
```

<a id="sym-1250386"></a>

## Verse::FWeakKeyMap::Remove

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMap.cpp, строка 41 · function

```
void Verse::FWeakKeyMap::Remove(VCell * Key,VCell * Map)
```

AST · строки 41–50

```
43 Объявляет — TNativeAllocationGuard NativeAllocationGuard(this);
44 Если (TMap<VCell*, VCell*>* MapMap = InternalMap.Find(Key))
46   Вызывает MapMap->Remove(Map)
```

<a id="sym-1250387"></a>

## Verse::FWeakKeyMap::Visit

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMap.cpp, строка 53 · function

```
void Verse::FWeakKeyMap::Visit(VCell * Key,TVisitor & Visitor)
```

AST · строки 53–66

```
55 Если (TMap<VCell*, VCell*>* MapMap = InternalMap.Find(Key))
57   Цикл — for (auto It = MapMap->CreateIterator(); It; ++It)
60     Если (Visitor.IsMarked(It->Key, TEXT("Key")))
62       Вызывает Visitor.VisitNonNull(It->Value, TEXT("Value"))
```

<a id="sym-1250388"></a>

## Verse::FWeakKeyMap::ConductCensus

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMap.cpp, строка 71 · function

```
void Verse::FWeakKeyMap::ConductCensus()
```

AST · строки 71–102

```
73 Объявляет — TNativeAllocationGuard NativeAllocationGuard(this);
74 Цикл — for (auto OuterIt = InternalMap.CreateIterator(); OuterIt; ++OuterIt)
76   Объявляет — bool bDidMarkAny = false;
77   Если (FHeap::IsMarked(OuterIt->Key))
79     Цикл — for (auto InnerIt = OuterIt->Value.CreateIterator(); InnerIt; ++InnerIt)
86       Если (FHeap::IsMarked(InnerIt->Key))
88         Вызывает V_DIE_UNLESS(FHeap::IsMarked(InnerIt->Value))
89         Записывает в bDidMarkAny значение true
91       Иначе
93         Вызывает InnerIt.RemoveCurrent()
97   Если (!bDidMarkAny)
99     Вызывает OuterIt.RemoveCurrent()
```

<a id="sym-1250389"></a>

## Verse::FWeakKeyMapGuard::ConductCensus

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMapGuard.cpp, строка 13 · function

```
bool Verse::FWeakKeyMapGuard::ConductCensus()
```

AST · строки 13–28

```
15 Вызывает V_DIE_UNLESS(TryGet())
16 Вызывает TryGet()->ConductCensus()
17 Если (TryGet()->IsEmpty())
19   Операция — delete TryGet()
20   Записывает в GetRef() значение nullptr
21   Возвращает true
23 Иначе
25   Вызывает FHeap::ReportMarkedNativeBytes(TryGet()->GetAllocatedSize())
26   Возвращает false
```

<a id="sym-1250390"></a>

## Verse::FWeakKeyMapGuard::GetSlow

Source/Runtime/CoreUObject/Private/VerseVM/VVMWeakKeyMapGuard.cpp, строка 30 · function

```
FWeakKeyMap * Verse::FWeakKeyMapGuard::GetSlow()
```

AST · строки 30–39

```
32 Объявляет — using namespace UE;
33 Записывает в GetRef() значение new FWeakKeyMap()
35 Объявляет — TUniqueLock Lock(FHeap::WeakKeyMapsMutex);
36 Вызывает FHeap::WeakKeyMapsByHeader->Push(Guard.GetHeader())
38 Возвращает GetRef()
```

<a id="sym-1250391"></a>

## Verse::RollbackAutoRTFMWrite

Source/Runtime/CoreUObject/Private/VerseVM/VVMWriteBarrier.cpp, строка 18 · function

```
void Verse::RollbackAutoRTFMWrite(void * LogicalAddress,const void * Data,size_t Size,autortfm_write_flags Flags)
```

AST · строки 18–141

```
20 Операция — using Word = uintptr_t;
21 Операция — static_assert(sizeof(TWriteBarrier<VValue>) == sizeof(Word));
22 Объявляет — constexpr size_t WordSize = sizeof(Word);
23 Объявляет — constexpr size_t WordBits = sizeof(Word) * 8;
25 Объявляет — FAccessContextPromise Context;
26 Объявляет — auto Rollback = [&Context, Flags](void* Target, uintptr_t Data) { switch (static_cast<AutoRTFM::EWriteFlags>(Flags & ~autortfm_write_no_sanitize)) { case AutoRTFMWriteFlagsFor<TWriteBarrier<VValue>>: { TWriteBarrier<VValue>* ValueSlot = reinterpret_cast<TWriteBarrier<VValue>*>(Target); ValueSlot->Set(Context, VValue::Decode(Data)); break; } case AutoRTFMWriteFlagsFor<TWriteBarrier<TAux<void>>>: { TWriteBarrier<TAux<void>>* AuxSlot = reinterpret_cast<TWriteBarrier<TAux<void>>*>(Target); AuxSlot->Set(Context, TAux<void>(BitCast<void*>(Data))); break; } case AutoRTFMWriteFlagsFor<TWriteBarrier<VCell>>: { TWriteBarrier<VCell>* ValueSlot = reinterpret_cast<TWriteBarrier<VCell>*>(Target); ValueSlot->Set(Context, BitCast<VCell*>(Data)); break; } default: V_DIE("unhandled AutoRTFM::EWriteFlags for HandleAutoRTFMCustomRollback"); break; } };
54 Объявляет — std::byte* const StartLogicalAddress = reinterpret_cast<std::byte*>(LogicalAddress);
55 Объявляет — std::byte* const EndLogicalAddress = StartLogicalAddress + Size;
56 Объявляет — size_t const StartMisalignment = static_cast<size_t>(reinterpret_cast<uintptr_t>(StartLogicalAddress) & (WordSize - 1));
57 Объявляет — size_t const EndMisalignment = static_cast<size_t>(reinterpret_cast<uintptr_t>(EndLogicalAddress) & (WordSize - 1));
59 Если (UNLIKELY(StartMisalignment > 0 || EndMisalignment > 0))
61   Объявляет — std::byte* const AlignedStartLogicalAddress = StartLogicalAddress - StartMisalignment;
62   Объявляет — std::byte* const AlignedEndLogicalAddress = EndLogicalAddress - EndMisalignment;
63   Объявляет — std::byte const* const StartDataAddress = reinterpret_cast<const std::byte*>(Data);
64   Объявляет — std::byte const* const EndDataAddress = StartDataAddress + Size;
65   Объявляет — std::byte const* const AlignedStartData = StartDataAddress - StartMisalignment;
66   Объявляет — std::byte const* const AlignedEndData = EndDataAddress - EndMisalignment;
68   Вызывает V_DIE_UNLESS_MSG(PLATFORM_LITTLE_ENDIAN, "partial word handling currently assumes little endianness")
69   Операция — struct FPartialWord { std::byte* AlignedLogicalAddress = nullptr; Word Data = 0; // Word-aligned masked load. }
74   Объявляет — static FPartialWord PartialWord;
76   Объявляет — auto Bitmask = [](size_t StartBit, size_t EndBit) { uint64_t StartMask = StartBit < WordBits ? (static_cast<Word>(1) << StartBit) - 1 : ~static_cast<Word>(0); uint64_t EndMask = EndBit < WordBits ? (static_cast<Word>(1) << EndBit) - 1 : ~static_cast<Word>(0); return StartMask ^ EndMask; };
82   Если (UNLIKELY(StartLogicalAddress > AlignedEndLogicalAddress))
88     Вызывает V_DIE_UNLESS_MSG((PartialWord.Data & Bitmask(0, EndMisalignment * 8)) == 0, "existing partial word has unexpected bits set in its data")
90     Вызывает V_DIE_UNLESS(PartialWord.AlignedLogicalAddress == nullptr || PartialWord.AlignedLogicalAddress == AlignedStartLogicalAddress)
91     Объявляет — Word const Mask = Bitmask(StartMisalignment * 8, EndMisalignment * 8);
92     Объявляет — Word const MaskedData = FPlatformMemory::ReadUnaligned<Word>(AlignedEndData) & Mask;
93     Записывает в PartialWord.AlignedLogicalAddress значение AlignedStartLogicalAddress
94     Записывает в PartialWord.Data значение MaskedData | PartialWord.Data
95     Завершает вызов без значения
98   Если (PartialWord.AlignedLogicalAddress)
101     Вызывает V_DIE_UNLESS(AlignedEndLogicalAddress == PartialWord.AlignedLogicalAddress)
103     Объявляет — Word const Mask = Bitmask(0, EndMisalignment * 8);
104     Вызывает V_DIE_UNLESS_MSG((PartialWord.Data & Mask) == 0, "existing partial word has unexpected bits set in its data")
107     Объявляет — Word const MaskedData = FPlatformMemory::ReadUnaligned<Word>(AlignedEndData) & Mask;
108     Объявляет — Word const WholeWord = MaskedData | PartialWord.Data;
109     Вызывает Rollback(AlignedEndLogicalAddress, WholeWord)
111     Обновляет Size операцией -= с EndMisalignment
112     Записывает в PartialWord значение {}
115   Если (StartMisalignment)
119     Объявляет — Word const Mask = Bitmask(StartMisalignment * 8, WordBits);
120     Записывает в PartialWord.AlignedLogicalAddress значение AlignedStartLogicalAddress
121     Записывает в PartialWord.Data значение FPlatformMemory::ReadUnaligned<Word>(AlignedStartData) & Mask
123     Объявляет — size_t const TrimBytes = WordSize - StartMisalignment;
124     Обновляет Size операцией -= с TrimBytes
125     Записывает в LogicalAddress значение StartLogicalAddress + TrimBytes
126     Записывает в Data значение StartDataAddress + TrimBytes
131 Вызывает V_DIE_UNLESS((reinterpret_cast<uintptr_t>(LogicalAddress) & (WordSize - 1)) == 0)
132 Вызывает V_DIE_UNLESS((Size & (WordSize - 1)) == 0)
134 Объявляет — Word* const Target = reinterpret_cast<Word*>(LogicalAddress);
135 Объявляет — size_t const Count = Size / sizeof(Word);
136 Цикл — for (size_t I = 0; I < Count; I++)
138   Объявляет — std::byte const* const Source = reinterpret_cast<const std::byte*>(Data) + sizeof(Word) * I;
139   Вызывает Rollback(&Target[I], FPlatformMemory::ReadUnaligned<Word>(Source))
```

<a id="sym-1250392"></a>

## Verse::RollbackAutoRTFMWrite::__anonda4ad4d90102

Source/Runtime/CoreUObject/Private/VerseVM/VVMWriteBarrier.cpp, строка 26 · function

```
Verse::RollbackAutoRTFMWrite::__anonda4ad4d90102(void* Target, uintptr_t Data)
```

Лямбда AST · строки 26–51

```
26 Захват лямбды — [&Context, Flags]
27 Выбор ветви — switch (static_cast<AutoRTFM::EWriteFlags>(Flags & ~autortfm_write_no_sanitize))
29   Ветка AutoRTFMWriteFlagsFor<TWriteBarrier<VValue>>
31     Объявляет — TWriteBarrier<VValue>* ValueSlot = reinterpret_cast<TWriteBarrier<VValue>*>(Target);
32     Вызывает ValueSlot->Set(Context, VValue::Decode(Data))
33     Выходит из ближайшего цикла или switch — break;
35   Ветка AutoRTFMWriteFlagsFor<TWriteBarrier<TAux<void>>>
37     Объявляет — TWriteBarrier<TAux<void>>* AuxSlot = reinterpret_cast<TWriteBarrier<TAux<void>>*>(Target);
38     Вызывает AuxSlot->Set(Context, TAux<void>(BitCast<void*>(Data)))
39     Выходит из ближайшего цикла или switch — break;
41   Ветка AutoRTFMWriteFlagsFor<TWriteBarrier<VCell>>
43     Объявляет — TWriteBarrier<VCell>* ValueSlot = reinterpret_cast<TWriteBarrier<VCell>*>(Target);
44     Вызывает ValueSlot->Set(Context, BitCast<VCell*>(Data))
45     Выходит из ближайшего цикла или switch — break;
47   Ветка default
48     Вызывает V_DIE("unhandled AutoRTFM::EWriteFlags for HandleAutoRTFMCustomRollback")
49     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1250393"></a>

## Verse::RollbackAutoRTFMWrite::__anonda4ad4d90202

Source/Runtime/CoreUObject/Private/VerseVM/VVMWriteBarrier.cpp, строка 76 · function

```
Verse::RollbackAutoRTFMWrite::__anonda4ad4d90202(size_t StartBit, size_t EndBit)
```

Лямбда AST · строки 76–80

```
76 Захват лямбды — []
77 Объявляет — uint64_t StartMask = StartBit < WordBits ? (static_cast<Word>(1) << StartBit) - 1 : ~static_cast<Word>(0);
78 Объявляет — uint64_t EndMask = EndBit < WordBits ? (static_cast<Word>(1) << EndBit) - 1 : ~static_cast<Word>(0);
79 Возвращает StartMask ^ EndMask
```

<a id="sym-1250394"></a>

## FARFilter::FARFilter

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 27 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FARFilter::FARFilter()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250395"></a>

## FARFilter::FARFilter

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 28 · prototype

```
FARFilter::FARFilter(FARFilter &&)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250396"></a>

## FARFilter::FARFilter

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 29 · prototype

```
FARFilter::FARFilter(const FARFilter &)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250397"></a>

## FARFilter::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 30 · prototype

```
FARFilter & FARFilter::operator =(FARFilter &&)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250398"></a>

## FARFilter::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 31 · prototype

```
FARFilter & FARFilter::operator =(const FARFilter &)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250399"></a>

## FARFilter::Append

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 100 · function

```
void FARFilter::Append(const FARFilter & Other)
```

AST · строки 100–119

```
102 Вызывает PackageNames.Append(Other.PackageNames)
103 Вызывает PackagePaths.Append(Other.PackagePaths)
104 Вызывает SoftObjectPaths.Append(Other.SoftObjectPaths)
105 Вызывает ClassPaths.Append(Other.ClassPaths)
107 Цикл — for (auto TagIt = Other.TagsAndValues.CreateConstIterator(); TagIt; ++TagIt)
109   Вызывает TagsAndValues.Add(TagIt.Key(), TagIt.Value())
112 Вызывает RecursiveClassPathsExclusionSet.Append(Other.RecursiveClassPathsExclusionSet)
114 Обновляет bRecursivePaths операцией |= с Other.bRecursivePaths
115 Обновляет bRecursiveClasses операцией |= с Other.bRecursiveClasses
116 Обновляет bIncludeOnlyOnDiskAssets операцией |= с Other.bIncludeOnlyOnDiskAssets
117 Обновляет WithoutPackageFlags операцией |= с Other.WithoutPackageFlags
118 Обновляет WithPackageFlags операцией |= с Other.WithPackageFlags
```

<a id="sym-1250400"></a>

## FARFilter::IsEmpty

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 122 · function

```
bool FARFilter::IsEmpty() const
```

AST · строки 122–125

```
124 Возвращает (PackageNames.Num() | PackagePaths.Num() | SoftObjectPaths.Num() | ClassPaths.Num() | TagsAndValues.Num() | WithoutPackageFlags | WithPackageFlags) == 0
```

<a id="sym-1250401"></a>

## FARFilter::IsRecursive

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 128 · function

```
bool FARFilter::IsRecursive() const
```

AST · строки 128–131

```
130 Возвращает bRecursivePaths || bRecursiveClasses
```

<a id="sym-1250402"></a>

## FARFilter::Clear

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 134 · function

```
void FARFilter::Clear()
```

AST · строки 134–150

```
136 Вызывает PackageNames.Empty()
137 Вызывает PackagePaths.Empty()
138 Вызывает SoftObjectPaths.Empty()
139 Вызывает ClassPaths.Empty()
140 Вызывает TagsAndValues.Empty()
141 Вызывает RecursiveClassPathsExclusionSet.Empty()
143 Записывает в bRecursivePaths значение false
144 Записывает в bRecursiveClasses значение false
145 Записывает в bIncludeOnlyOnDiskAssets значение false
146 Записывает в WithoutPackageFlags значение 0
147 Записывает в WithPackageFlags значение 0
149 Вызывает ensure(IsEmpty())
```

<a id="sym-1250403"></a>

## FARFilter::PostSerialize

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 152 · prototype

```
void FARFilter::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238510)

<a id="sym-1250404"></a>

## FARFilter::SortForSaving

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 158 · prototype

```
void FARFilter::SortForSaving()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238422)

Комментарий исходника

```
Sort the structures (e.g. PackageNames) on this filter to be deterministic for saving the structure during
cooking. This is also required for correctness of operator== when comparing the order-independent arrays.
```

<a id="sym-1250405"></a>

## FARFilter::operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 159 · prototype

```
bool FARFilter::operator ==(const FARFilter & Other) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238423)

<a id="sym-1250406"></a>

## FARFilter::operator <

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 160 · prototype

```
bool FARFilter::operator <(const FARFilter & Other) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238424)

<a id="sym-1250407"></a>

## FARFilter::Save

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 163 · prototype

```
void FARFilter::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238425)

<a id="sym-1250408"></a>

## FARFilter::TryLoad

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 164 · prototype

```
bool FARFilter::TryLoad(const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238426)

<a id="sym-1250409"></a>

## operator <<

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 167 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FARFilter & Filter)
```

Границы Ctags · строки 167–171

```
169 Вызывает Filter.Save(Writer)
170 Возвращает Writer
```

<a id="sym-1250410"></a>

## LoadFromCompactBinary

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 172 · function

```
bool LoadFromCompactBinary(const FCbFieldView & Field,FARFilter & Filter)
```

Возвращает результат Filter.TryLoad с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–175

```
174 Возвращает Filter.TryLoad(Field)
```

<a id="sym-1250411"></a>

## FARCompiledFilter::FARCompiledFilter

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 194 · prototype

```
FARCompiledFilter::FARCompiledFilter()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250412"></a>

## FARCompiledFilter::FARCompiledFilter

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 195 · prototype

```
FARCompiledFilter::FARCompiledFilter(FARCompiledFilter &&)
```

Явное объявление · строки 195–195

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250413"></a>

## FARCompiledFilter::FARCompiledFilter

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 196 · prototype

```
FARCompiledFilter::FARCompiledFilter(const FARCompiledFilter &)
```

Явное объявление · строки 196–196

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250414"></a>

## FARCompiledFilter::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 197 · prototype

```
FARCompiledFilter & FARCompiledFilter::operator =(FARCompiledFilter &&)
```

Явное объявление · строки 197–197

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250415"></a>

## FARCompiledFilter::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 198 · prototype

```
FARCompiledFilter & FARCompiledFilter::operator =(const FARCompiledFilter &)
```

Явное объявление · строки 198–198

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250416"></a>

## FARCompiledFilter::IsEmpty

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 225 · function

```
bool FARCompiledFilter::IsEmpty() const
```

AST · строки 225–228

```
227 Возвращает (PackageNames.Num() | PackagePaths.Num() | SoftObjectPaths.Num() | ClassPaths.Num() | TagsAndValues.Num() | WithoutPackageFlags | WithPackageFlags) == 0
```

<a id="sym-1250417"></a>

## FARCompiledFilter::Clear

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 231 · function

```
void FARCompiledFilter::Clear()
```

AST · строки 231–244

```
233 Вызывает PackageNames.Empty()
234 Вызывает PackagePaths.Empty()
235 Вызывает SoftObjectPaths.Empty()
236 Вызывает ClassPaths.Empty()
237 Вызывает TagsAndValues.Empty()
239 Записывает в bIncludeOnlyOnDiskAssets значение false
240 Записывает в WithoutPackageFlags значение 0
241 Записывает в WithPackageFlags значение 0
243 Вызывает ensure(IsEmpty())
```

<a id="sym-1250418"></a>

## UE::AssetRegistry::GetTypeHash

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 249 · prototype

```
uint32 UE::AssetRegistry::GetTypeHash(const FARFilter & Filter)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238427)

<a id="sym-1250419"></a>

## UE::AssetRegistry::ConvertToNonCompiledFilter

Source/Runtime/CoreUObject/Public/AssetRegistry/ARFilter.h, строка 251 · prototype

```
FARFilter UE::AssetRegistry::ConvertToNonCompiledFilter(const FARCompiledFilter & CompiledFilter)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238428)

<a id="sym-1250420"></a>

## FAssetBundleEntry::FAssetBundleEntry

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 28 · function

```
UE_FORCEINLINE_HINT FAssetBundleEntry::FAssetBundleEntry()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1250421"></a>

## FAssetBundleEntry::~FAssetBundleEntry

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 30 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_FORCEINLINE_HINT FAssetBundleEntry::~FAssetBundleEntry()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250422"></a>

## FAssetBundleEntry::FAssetBundleEntry

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 33 · prototype

```
FAssetBundleEntry::FAssetBundleEntry(const FAssetBundleEntry &)
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250423"></a>

## FAssetBundleEntry::FAssetBundleEntry

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 34 · prototype

```
FAssetBundleEntry::FAssetBundleEntry(FAssetBundleEntry &&)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250424"></a>

## FAssetBundleEntry::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 35 · prototype

```
FAssetBundleEntry & FAssetBundleEntry::operator =(const FAssetBundleEntry &)
```

Явное объявление · строки 35–35

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250425"></a>

## FAssetBundleEntry::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 36 · prototype

```
FAssetBundleEntry & FAssetBundleEntry::operator =(FAssetBundleEntry &&)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250426"></a>

## FAssetBundleEntry::FAssetBundleEntry

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 54 · function

```
FAssetBundleEntry::FAssetBundleEntry(FName InBundleName)
```

AST · строки 54–58

```
55 Инициализирует — : BundleName(InBundleName)
56 Пустое тело функции.
```

<a id="sym-1250427"></a>

## FAssetBundleEntry::IsValid

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 61 · function

```
bool FAssetBundleEntry::IsValid() const
```

AST · строки 61–61

```
61 Возвращает !BundleName.IsNone()
```

<a id="sym-1250428"></a>

## FAssetBundleEntry::operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 64 · function

```
bool FAssetBundleEntry::operator ==(const FAssetBundleEntry & Other) const
```

AST · строки 64–69

```
67 Возвращает BundleName == Other.BundleName && AssetPaths == Other.AssetPaths
```

<a id="sym-1250429"></a>

## FAssetBundleEntry::operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 70 · function

```
bool FAssetBundleEntry::operator !=(const FAssetBundleEntry & Other) const
```

AST · строки 70–73

```
72 Возвращает !(*this == Other)
```

<a id="sym-1250430"></a>

## FAssetBundleEntry::ExportTextItem

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 75 · prototype

```
bool FAssetBundleEntry::ExportTextItem(FString & ValueStr,const FAssetBundleEntry & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238430)

<a id="sym-1250431"></a>

## FAssetBundleEntry::ImportTextItem

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 76 · prototype

```
bool FAssetBundleEntry::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238431)

<a id="sym-1250432"></a>

## FAssetBundleData::FAssetBundleData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 87 · function

```
UE_FORCEINLINE_HINT FAssetBundleData::FAssetBundleData()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1250433"></a>

## FAssetBundleData::~FAssetBundleData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 88 · prototype

```
UE_FORCEINLINE_HINT FAssetBundleData::~FAssetBundleData()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250434"></a>

## FAssetBundleData::FAssetBundleData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 89 · prototype

```
FAssetBundleData::FAssetBundleData(const FAssetBundleData &)
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250435"></a>

## FAssetBundleData::FAssetBundleData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 90 · prototype

```
FAssetBundleData::FAssetBundleData(FAssetBundleData &&)
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250436"></a>

## FAssetBundleData::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 91 · prototype

```
FAssetBundleData & FAssetBundleData::operator =(const FAssetBundleData &)
```

Явное объявление · строки 91–91

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250437"></a>

## FAssetBundleData::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 92 · prototype

```
FAssetBundleData & FAssetBundleData::operator =(FAssetBundleData &&)
```

Явное объявление · строки 92–92

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250438"></a>

## FAssetBundleData::operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 99 · function

```
bool FAssetBundleData::operator ==(const FAssetBundleData & Other) const
```

Результат определяет оператор == для левого операнда Bundles и правого операнда Other.Bundles.

AST · строки 99–102

```
101 Возвращает Bundles == Other.Bundles
```

<a id="sym-1250439"></a>

## FAssetBundleData::operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 103 · function

```
bool FAssetBundleData::operator !=(const FAssetBundleData & Other) const
```

AST · строки 103–106

```
105 Возвращает !(*this == Other)
```

<a id="sym-1250440"></a>

## FAssetBundleData::FindEntry

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 109 · prototype

```
FAssetBundleEntry * FAssetBundleData::FindEntry(FName SearchName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238432)

Комментарий исходника

```
Returns pointer to an entry with given Scope/Name
```

<a id="sym-1250441"></a>

## FAssetBundleData::AddBundleAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 112 · prototype

```
void FAssetBundleData::AddBundleAsset(FName BundleName,const FTopLevelAssetPath & AssetPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238433)

Комментарий исходника

```
Adds or updates an entry with the given BundleName -> Path.
```

<a id="sym-1250442"></a>

## FAssetBundleData::AddBundleAssets

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 115 · prototype

```
void FAssetBundleData::AddBundleAssets(FName BundleName,const TArray<FTopLevelAssetPath> & AssetPaths)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238434)

Комментарий исходника

```
Adds multiple assets at once
```

<a id="sym-1250443"></a>

## FAssetBundleData::SetBundleAssets

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 118 · prototype

```
void FAssetBundleData::SetBundleAssets(FName BundleName,TArray<FTopLevelAssetPath> && AssetPaths)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238435)

Комментарий исходника

```
A fast set of asset bundle assets, will destroy copied in path list
```

<a id="sym-1250444"></a>

## FAssetBundleData::AddBundleAssetTruncated

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 121 · prototype

```
void FAssetBundleData::AddBundleAssetTruncated(FName BundleName,const FSoftObjectPath & AssetPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238437)

Комментарий исходника

```
Adds or updates an entry with the given BundleName -> Path, truncating to a top-level asset path if necessary.
```

<a id="sym-1250445"></a>

## FAssetBundleData::AddBundleAssetsTruncated

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 124 · prototype

```
void FAssetBundleData::AddBundleAssetsTruncated(FName BundleName,const TArray<FSoftObjectPath> & AssetPaths)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238438)

Комментарий исходника

```
Adds multiple assets at once, truncating to top-level asset paths if necessary
```

<a id="sym-1250446"></a>

## FAssetBundleData::SetBundleAssetsTruncated

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 127 · prototype

```
void FAssetBundleData::SetBundleAssetsTruncated(FName BundleName,const TArray<FSoftObjectPath> & AssetPaths)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238439)

Комментарий исходника

```
Replaces the contents of this bundle with the given assets, truncating to top-level asset paths if necessary.
```

<a id="sym-1250447"></a>

## FAssetBundleData::Reset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 130 · prototype

```
void FAssetBundleData::Reset()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238441)

Комментарий исходника

```
Resets the data to defaults
```

<a id="sym-1250448"></a>

## FAssetBundleData::ExportTextItem

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 133 · prototype

```
bool FAssetBundleData::ExportTextItem(FString & ValueStr,FAssetBundleData const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238442)

Комментарий исходника

```
Override Import/Export to not write out empty structs
```

<a id="sym-1250449"></a>

## FAssetBundleData::ImportTextItem

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 134 · prototype

```
bool FAssetBundleData::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238443)

<a id="sym-1250450"></a>

## FAssetBundleData::ToDebugString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetBundleData.h, строка 136 · prototype

```
FString FAssetBundleData::ToDebugString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238444)

<a id="sym-1250451"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 66 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAssetData,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1250452"></a>

## FAssetRegistryVersion::SerializeVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 120 · prototype

```
bool FAssetRegistryVersion::SerializeVersion(FArchive & Ar,FAssetRegistryVersion::Type & Version)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238498)

Комментарий исходника

```
Read/write the custom version to the archive, should call at the very beginning
```

<a id="sym-1250453"></a>

## FAssetRegistryVersion::FAssetRegistryVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 123 · function

```
FAssetRegistryVersion::FAssetRegistryVersion()
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1250454"></a>

## UE::AssetRegistry::Private::SplitIntoOuterPathAndAssetName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 143 · prototype

```
FAssetPathParts UE::AssetRegistry::Private::SplitIntoOuterPathAndAssetName(FStringView InObjectPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238453)

Комментарий исходника

```
Split a full object path into the path of the innermost object's outer and the name of that object.
E.g. splits /Path/To/PackageName.AssetName:SubObject.Innermost into /Path/To/PackageName.AssetName:SubObject and Innermost
```

<a id="sym-1250455"></a>

## UE::AssetRegistry::Private::ConcatenateOuterPathAndObjectName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 145 · prototype

```
void UE::AssetRegistry::Private::ConcatenateOuterPathAndObjectName(FStringBuilderBase & Builder,FName OuterPath,FName ObjectName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238454)

Комментарий исходника

```
Concatenates an existing object path with an inner object with the correct separator ('.' or ':'). Assumes the outer path already contains correct separators.
```

<a id="sym-1250456"></a>

## FAssetData::GetCollectionTagPrefix

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 168 · function

```
const TCHAR * FAssetData::GetCollectionTagPrefix()
```

Возвращает результат TEXT с аргументами "CL_". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает TEXT("CL_")
```

<a id="sym-1250457"></a>

## FAssetData::SetTagsAndAssetBundles

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 234 · prototype

```
void FAssetData::SetTagsAndAssetBundles(FAssetDataTagMap && Tags)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238488)

<a id="sym-1250458"></a>

## FAssetData::GetChunkIDs

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 240 · prototype

```
FChunkArrayView FAssetData::GetChunkIDs() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238481)

<a id="sym-1250459"></a>

## FAssetData::SetChunkIDs

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 241 · prototype

```
void FAssetData::SetChunkIDs(FChunkArray && InChunkIDs)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238482)

<a id="sym-1250460"></a>

## FAssetData::SetChunkIDs

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 242 · prototype

```
void FAssetData::SetChunkIDs(const FChunkArrayView & InChunkIDs)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238483)

<a id="sym-1250461"></a>

## FAssetData::AddChunkID

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 243 · prototype

```
void FAssetData::AddChunkID(int32 ChunkID)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238484)

<a id="sym-1250462"></a>

## FAssetData::ClearChunkIDs

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 244 · prototype

```
void FAssetData::ClearChunkIDs()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238485)

<a id="sym-1250463"></a>

## FAssetData::HasSameChunkIDs

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 245 · prototype

```
bool FAssetData::HasSameChunkIDs(const FAssetData & OtherAssetData) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238486)

<a id="sym-1250464"></a>

## FAssetData::GetChunkArrayRegistryAllocatedSize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 248 · prototype

```
SIZE_T FAssetData::GetChunkArrayRegistryAllocatedSize()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238487)

Комментарий исходника

```
Returns overhead of the chunk array registry that's used to manage chunk ID arrays.
```

<a id="sym-1250465"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 253 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FAssetData::FAssetData()
```

AST · строки 253–255

```
254 Пустое тело функции.
```

<a id="sym-1250466"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 256 · prototype

```
FAssetData::FAssetData(FAssetData &&)
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250467"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 257 · prototype

```
FAssetData::FAssetData(const FAssetData &)
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250468"></a>

## FAssetData::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 258 · prototype

```
FAssetData & FAssetData::operator =(FAssetData &&)
```

Явное объявление · строки 258–258

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250469"></a>

## FAssetData::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 259 · prototype

```
FAssetData & FAssetData::operator =(const FAssetData &)
```

Явное объявление · строки 259–259

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250470"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 263 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FAssetData::FAssetData(FName InPackageName,FName InPackagePath,FName InAssetName,FTopLevelAssetPath InAssetClassPathName,FAssetDataTagMap InTags=FAssetDataTagMap (),TArrayView<const int32> InChunkIDs=TArrayView<const int32> (),uint32 InPackageFlags=0)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238471)

Комментарий исходника

```
Constructor building the ObjectPath in the form of InPackageName.InAssetName. does not work for object outer-ed to a different package.
```

<a id="sym-1250471"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 265 · prototype

```
FAssetData::FAssetData(FStringView InLongPackageName,FStringView InObjectPath,FTopLevelAssetPath InAssetClassPathName,FAssetDataTagMap InTags=FAssetDataTagMap (),TArrayView<const int32> InChunkIDs=TArrayView<const int32> (),uint32 InPackageFlags=0)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238472)

Комментарий исходника

```
Constructor with a long package name and a full object path which might not be part of the package this asset is in.
```

<a id="sym-1250472"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 268 · prototype

```
FAssetData::FAssetData(const UObject * InAsset,FAssetData::ECreationFlags InCreationFlags=ECreationFlags::None)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238473)

Комментарий исходника

```
Constructor taking a UObject. By default trying to create one for a blueprint class will create one for the UBlueprint instead, but this can be overridden
```

<a id="sym-1250473"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 269 · prototype

```
FAssetData::FAssetData(const UObject * InAsset,FAssetData::ECreationFlags InCreationFlags,EAssetRegistryTagsCaller Caller)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238474)

<a id="sym-1250474"></a>

## FAssetData::FAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 272 · function

```
FAssetData::FAssetData(const UObject * InAsset,bool bAllowBlueprintClass)
```

AST · строки 272–275

```
273 Инициализирует — : FAssetData(InAsset, bAllowBlueprintClass ? ECreationFlags::AllowBlueprintClass : ECreationFlags::None)
274 Пустое тело функции.
```

<a id="sym-1250475"></a>

## FAssetData::operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 278 · function

```
bool FAssetData::operator ==(const FAssetData & Other) const
```

AST · строки 278–281

```
280 Возвращает PackageName == Other.PackageName && AssetName == Other.AssetName
```

<a id="sym-1250476"></a>

## FAssetData::operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 283 · function

```
bool FAssetData::operator !=(const FAssetData & Other) const
```

AST · строки 283–286

```
285 Возвращает PackageName != Other.PackageName || AssetName != Other.AssetName
```

<a id="sym-1250477"></a>

## FAssetData::operator >

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 289 · function

```
bool FAssetData::operator >(const FAssetData & Other) const
```

AST · строки 289–296

```
291 Если (PackageName == Other.PackageName)
293   Возвращает Other.AssetName.LexicalLess(AssetName)
295 Возвращает Other.PackageName.LexicalLess(PackageName)
```

<a id="sym-1250478"></a>

## FAssetData::operator <

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 299 · function

```
bool FAssetData::operator <(const FAssetData & Other) const
```

AST · строки 299–306

```
301 Если (PackageName == Other.PackageName)
303   Возвращает AssetName.LexicalLess(Other.AssetName)
305 Возвращает PackageName.LexicalLess(Other.PackageName)
```

<a id="sym-1250479"></a>

## FAssetData::IsValid

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 309 · function

```
bool FAssetData::IsValid() const
```

AST · строки 309–312

```
311 Возвращает !PackageName.IsNone() && !AssetName.IsNone()
```

<a id="sym-1250480"></a>

## FAssetData::IsUAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 320 · function

```
bool FAssetData::IsUAsset() const
```

AST · строки 320–340

```
322 Если (!IsValid())
324   Возвращает false
327 Ветка препроцессора — #if WITH_EDITORONLY_DATA
328   Если (!OptionalOuterPath.IsNone())
330     Возвращает false
334 Объявляет — TStringBuilder<FName::StringBufferSize> AssetNameStrBuilder;
335 Вызывает AssetName.ToString(AssetNameStrBuilder)
337 Объявляет — TStringBuilder<FName::StringBufferSize> PackageNameStrBuilder;
338 Вызывает PackageName.ToString(PackageNameStrBuilder)
339 Возвращает DetectIsUAssetByNames(PackageNameStrBuilder, AssetNameStrBuilder)
```

<a id="sym-1250481"></a>

## FAssetData::GetSoftObjectPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 343 · prototype

```
FSoftObjectPath FAssetData::GetSoftObjectPath() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238475)

Комментарий исходника

```
Convert to a SoftObjectPath. PackageName.AssetName for ToplevelAssets. OptionalOuterName and AssetName joined by : or . for sub-object assets
```

<a id="sym-1250482"></a>

## FAssetData::ToSoftObjectPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 346 · function

```
FSoftObjectPath FAssetData::ToSoftObjectPath() const
```

Возвращает результат GetSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает GetSoftObjectPath()
```

<a id="sym-1250483"></a>

## FAssetData::GetObjectPathString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 352 · function

```
FString FAssetData::GetObjectPathString() const
```

AST · строки 352–357

```
354 Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
355 Вызывает AppendObjectPath(Builder)
356 Возвращает FString(Builder)
```

<a id="sym-1250484"></a>

## FAssetData::IsUAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 363 · prototype

```
bool FAssetData::IsUAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238476)

Комментарий исходника

```
Returns true if the given UObject is the main asset in a package, true for maps and assets but false for secondary objects like class redirectors
Every UAsset is also a TopLevelAsset.
```

<a id="sym-1250485"></a>

## FAssetData::IsTopLevelAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 371 · prototype

```
bool FAssetData::IsTopLevelAsset() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238477)

Комментарий исходника

```
Returns true iff the Asset is a TopLevelAsset (not a subobject, its outer is a UPackage).
Only TopLevelAssets can be PrimaryAssets in the AssetManager.
A TopLevelAsset is not necessarily the main asset in a package; see IsUAsset.
Note that this is distinct from UObject::IsAsset because IsAsset can be overloaded (see e.g. AActor::IsAsset)
```

<a id="sym-1250486"></a>

## FAssetData::IsTopLevelAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 378 · prototype

```
bool FAssetData::IsTopLevelAsset(UObject * Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238478)

Комментарий исходника

```
Returns true iff the given Object, assumed to be an Asset, is a TopLevelAsset (not a subobject, its outer is a UPackage).
Only TopLevelAssets can be PrimaryAssets in the AssetManager.
A TopLevelAsset is not necessarily the main asset in a package; see IsUAsset.
```

<a id="sym-1250487"></a>

## FAssetData::Shrink

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 380 · function

```
void FAssetData::Shrink()
```

Передаёт управление TagsAndValues.Shrink без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 380–383

```
382 Вызывает TagsAndValues.Shrink()
```

<a id="sym-1250488"></a>

## FAssetData::GetOptionalOuterPathName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 386 · function

```
FName FAssetData::GetOptionalOuterPathName() const
```

AST · строки 386–386

```
386 Возвращает OptionalOuterPath
```

<a id="sym-1250489"></a>

## FAssetData::SetOptionalOuterPathName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 387 · function

```
void FAssetData::SetOptionalOuterPathName(FName InName)
```

Выполняет присваивание OptionalOuterPath из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 387–387

```
387 Записывает в OptionalOuterPath значение InName
```

<a id="sym-1250490"></a>

## FAssetData::GetFullName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 391 · function

```
FString FAssetData::GetFullName() const
```

AST · строки 391–396

```
393 Объявляет — FString FullName;
394 Вызывает GetFullName(FullName)
395 Возвращает FullName
```

<a id="sym-1250491"></a>

## FAssetData::GetFullName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 399 · function

```
void FAssetData::GetFullName(FString & OutFullName) const
```

AST · строки 399–405

```
401 Вызывает OutFullName.Reset()
402 Обновляет OutFullName операцией += с AssetClassPath.ToString()
403 Вызывает OutFullName.AppendChar(TEXT(' '))
404 Вызывает AppendObjectPath(OutFullName)
```

<a id="sym-1250492"></a>

## FAssetData::GetFullName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 408 · function

```
void FAssetData::GetFullName(FStringBuilderBase & OutFullNameBuilder) const
```

AST · строки 408–414

```
410 Вызывает OutFullNameBuilder.Reset()
411 Вызывает AssetClassPath.AppendString(OutFullNameBuilder)
412 Вызывает OutFullNameBuilder.AppendChar(TEXT(' '))
413 Вызывает AppendObjectPath(OutFullNameBuilder)
```

<a id="sym-1250493"></a>

## FAssetData::GetExportTextName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 417 · function

```
FString FAssetData::GetExportTextName() const
```

AST · строки 417–422

```
419 Объявляет — FString ExportTextName;
420 Вызывает GetExportTextName(ExportTextName)
421 Возвращает ExportTextName
```

<a id="sym-1250494"></a>

## FAssetData::GetExportTextName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 425 · function

```
void FAssetData::GetExportTextName(FString & OutExportTextName) const
```

AST · строки 425–432

```
427 Вызывает OutExportTextName.Reset()
428 Вызывает OutExportTextName.Append(AssetClassPath.ToString())
429 Вызывает OutExportTextName.AppendChar(TEXT('\''))
430 Вызывает AppendObjectPath(OutExportTextName)
431 Вызывает OutExportTextName.AppendChar(TEXT('\''))
```

<a id="sym-1250495"></a>

## FAssetData::GetExportTextName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 435 · function

```
void FAssetData::GetExportTextName(FStringBuilderBase & OutExportTextNameBuilder) const
```

AST · строки 435–442

```
437 Вызывает OutExportTextNameBuilder.Reset()
438 Вызывает AssetClassPath.AppendString(OutExportTextNameBuilder)
439 Вызывает OutExportTextNameBuilder.AppendChar(TEXT('\''))
440 Вызывает AppendObjectPath(OutExportTextNameBuilder)
441 Вызывает OutExportTextNameBuilder.AppendChar(TEXT('\''))
```

<a id="sym-1250496"></a>

## FAssetData::GetVersePath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 449 · prototype

```
UE::Core::FVersePath FAssetData::GetVersePath() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238479)

Комментарий исходника

```
Gets the versepath of the asset.

@return The VersePath of the asset
```

<a id="sym-1250497"></a>

## FAssetData::IsRedirector

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 452 · function

```
bool FAssetData::IsRedirector() const
```

Возвращает результат IsRedirectorClassName с аргументами AssetClassPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает IsRedirectorClassName(AssetClassPath)
```

<a id="sym-1250498"></a>

## FAssetData::IsRedirector

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 457 · function

```
bool FAssetData::IsRedirector(UObject * Object)
```

AST · строки 457–460

```
459 Возвращает Object && IsRedirectorClassName(Object->GetClass()->GetClassPathName())
```

<a id="sym-1250499"></a>

## FAssetData::GetClass

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 466 · prototype

```
UClass * FAssetData::GetClass(EResolveClass ResolveClass=EResolveClass::No) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238480)

Комментарий исходника

```
Returns the class UClass if it is loaded.  If you choose to override ResolveClass, to EResolveClass::Yes
it will attempt to load the class if unloaded.
```

<a id="sym-1250500"></a>

## FAssetData::IsInstanceOf

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 472 · function

```
bool FAssetData::IsInstanceOf(const UClass * BaseClass,EResolveClass ResolveClass=EResolveClass::No) const
```

AST · строки 472–476

```
474 Объявляет — UClass* ClassPointer = GetClass(ResolveClass);
475 Возвращает ClassPointer && ClassPointer->IsChildOf(BaseClass)
```

<a id="sym-1250501"></a>

## FAssetData::IsInstanceOf

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 479 · function

```
bool FAssetData::IsInstanceOf(EResolveClass ResolveClass=EResolveClass::No) const
```

AST · строки 479–482

```
481 Возвращает IsInstanceOf(BaseClass::StaticClass(), ResolveClass)
```

<a id="sym-1250502"></a>

## FAssetData::AppendObjectPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 485 · function

```
void FAssetData::AppendObjectPath(FStringBuilderBase & Builder) const
```

AST с фрагментами · строки 485–502

```
487 Если (!IsValid())
489   Завершает вызов без значения
492 Ветка препроцессора — #if WITH_EDITORONLY_DATA
493   Если (!OptionalOuterPath.IsNone())
495     Вызывает UE::AssetRegistry::Private::ConcatenateOuterPathAndObjectName(Builder, OptionalOuterPath, AssetName)
497   Фрагмент с неоднозначным синтаксисом — else
500 Операция — Builder << PackageName << '.' << AssetName
```

<a id="sym-1250503"></a>

## FAssetData::AppendObjectPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 505 · function

```
void FAssetData::AppendObjectPath(FString & String) const
```

AST · строки 505–510

```
507 Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
508 Вызывает AppendObjectPath(Builder)
509 Вызывает String.Append(FString(Builder))
```

<a id="sym-1250504"></a>

## FAssetData::GetPrimaryAssetId

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 513 · prototype

```
FPrimaryAssetId FAssetData::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238489)

Комментарий исходника

```
Gets primary asset id of this data
```

<a id="sym-1250505"></a>

## FAssetData::FastGetAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 523 · function

```
UObject * FAssetData::FastGetAsset(bool bLoad=false,TSet<FName> LoadTags={}) const
```

AST с фрагментами · строки 523–564

```
525 Если (!IsValid())
528   Возвращает nullptr
532 Объявляет — UPackage* FoundPackage = FindObjectFast<UPackage>(nullptr, PackageName);
535 Если (FoundPackage && !FoundPackage->IsFullyLoaded())
537   Записывает в FoundPackage значение nullptr
540 Если (FoundPackage == nullptr && bLoad)
542   Объявляет — FLinkerInstancingContext InstancingContext(MoveTemp(LoadTags));
543   Записывает в FoundPackage значение LoadPackage(nullptr, *PackageName.ToString(), LOAD_None, nullptr, &InstancingContext)
546 Если (!FoundPackage)
548   Возвращает nullptr
551 Ветка препроцессора — #if WITH_EDITORONLY_DATA
552   Если (!OptionalOuterPath.IsNone())
554     Объявляет — TStringBuilder<FName::StringBufferSize> Builder;
555     Вызывает AppendObjectPath(Builder)
556     Возвращает FindObject<UObject>(nullptr, *Builder)
558   Фрагмент с неоднозначным синтаксисом — else
562 Возвращает FindObjectFast<UObject>(FoundPackage, AssetName)
```

<a id="sym-1250506"></a>

## FAssetData::GetAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 573 · function

```
UObject * FAssetData::GetAsset(TSet<FName> LoadTags={}) const
```

Границы Ctags · строки 573–577

```
576 Возвращает FastGetAsset(true /* bLoad */, MoveTemp(LoadTags))
```

<a id="sym-1250507"></a>

## FAssetData::HasAnyPackageFlags

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 585 · function

```
bool FAssetData::HasAnyPackageFlags(uint32 FlagsToCheck) const
```

AST · строки 585–588

```
587 Возвращает (PackageFlags & FlagsToCheck) != 0
```

<a id="sym-1250508"></a>

## FAssetData::HasAllPackageFlags

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 596 · function

```
bool FAssetData::HasAllPackageFlags(uint32 FlagsToCheck) const
```

AST · строки 596–599

```
598 Возвращает ((PackageFlags & FlagsToCheck) == FlagsToCheck)
```

<a id="sym-1250509"></a>

## FAssetData::GetAssetAccessSpecifier

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 602 · function

```
EAssetAccessSpecifier FAssetData::GetAssetAccessSpecifier() const
```

AST · строки 602–614

```
604 Если (PackageFlags & PKG_NotExternallyReferenceable)
606   Возвращает EAssetAccessSpecifier::Private
608 Иначе
608   Если (PackageFlags & PKG_AccessSpecifierEpicInternal)
610     Возвращает EAssetAccessSpecifier::EpicInternal
613 Возвращает EAssetAccessSpecifier::Public
```

<a id="sym-1250510"></a>

## FAssetData::GetPackage

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 617 · function

```
UPackage * FAssetData::GetPackage() const
```

AST · строки 617–635

```
619 Если (PackageName.IsNone())
621   Возвращает nullptr
624 Объявляет — UPackage* Package = FindPackage(NULL, *PackageName.ToString());
625 Если (Package)
627   Вызывает Package->FullyLoad()
629 Иначе
631   Записывает в Package значение LoadPackage(NULL, *PackageName.ToString(), LOAD_None)
634 Возвращает Package
```

<a id="sym-1250511"></a>

## FAssetData::FindTag

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 638 · function

```
bool FAssetData::FindTag(const FName InTagName) const
```

AST · строки 638–641

```
640 Возвращает TagsAndValues.FindTag(InTagName).IsSet()
```

<a id="sym-1250512"></a>

## FAssetData::GetTagValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 645 · prototype

```
bool FAssetData::GetTagValue(FName Tag,ValueType & OutValue) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250533)

Комментарий исходника

```
Try and get the value associated with the given tag as a type converted value
```

<a id="sym-1250513"></a>

## FAssetData::EnumerateTags

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 649 · function

```
void FAssetData::EnumerateTags(Func Fn) const
```

Передаёт управление TagsAndValues.ForEach с аргументами Fn. Сам вызов записан как отдельная инструкция.

AST · строки 649–652

```
651 Вызывает TagsAndValues.ForEach(Fn)
```

<a id="sym-1250514"></a>

## FAssetData::GetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 656 · prototype

```
ValueType FAssetData::GetTagValueRef(const FName Tag) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250537)

Комментарий исходника

```
Try and get the value associated with the given tag as a type converted value, or an empty value if it doesn't exist
```

<a id="sym-1250515"></a>

## FAssetData::IsAssetLoaded

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 659 · function

```
bool FAssetData::IsAssetLoaded() const
```

AST · строки 659–662

```
661 Возвращает FastGetAsset(false) != nullptr
```

<a id="sym-1250516"></a>

## FAssetData::PrintAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 665 · function

```
void FAssetData::PrintAssetData() const
```

AST · строки 665–689

```
667 Вызывает UE_LOGF(LogAssetData, Log, "    FAssetData for %ls", *GetObjectPathString())
668 Вызывает UE_LOGF(LogAssetData, Log, "    =============================")
669 Вызывает UE_LOGF(LogAssetData, Log, "        PackageName: %ls", *PackageName.ToString())
670 Вызывает UE_LOGF(LogAssetData, Log, "        PackagePath: %ls", *PackagePath.ToString())
671 Вызывает UE_LOGF(LogAssetData, Log, "        AssetName: %ls", *AssetName.ToString())
672 Вызывает UE_LOGF(LogAssetData, Log, "        AssetClassPath: %ls", *AssetClassPath.ToString())
673 Вызывает UE_LOGF(LogAssetData, Log, "        TagsAndValues: %d", TagsAndValues.Num())
675 Перебор — for (const auto TagValue: TagsAndValues)
677   Вызывает UE_LOGF(LogAssetData, Log, "            %ls : %ls", *TagValue.Key.ToString(), *TagValue.Value.AsString())
680 Объявляет — const TConstArrayView<int32> CurrentChunkIDs = GetChunkIDs();
681 Вызывает UE_LOGF(LogAssetData, Log, "        ChunkIDs: %d", CurrentChunkIDs.Num())
683 Перебор — for (int32 Chunk : CurrentChunkIDs)
685   Вызывает UE_LOGF(LogAssetData, Log, "                 %d", Chunk)
688 Вызывает UE_LOGF(LogAssetData, Log, "        PackageFlags: %d", PackageFlags)
```

<a id="sym-1250517"></a>

## FAssetData::GetFirstAssetDataOfClass

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 692 · function

```
FAssetData FAssetData::GetFirstAssetDataOfClass(const TArray<FAssetData> & Assets,const UClass * DesiredClass)
```

AST · строки 692–703

```
694 Цикл — for(int32 AssetIdx=0; AssetIdx<Assets.Num(); AssetIdx++)
696   Объявляет — const FAssetData& Data = Assets[AssetIdx];
697   Если (Data.IsInstanceOf(DesiredClass))
699     Возвращает Data
702 Возвращает FAssetData()
```

<a id="sym-1250518"></a>

## FAssetData::GetFirstAsset

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 707 · function

```
T * FAssetData::GetFirstAsset(const TArray<FAssetData> & Assets)
```

AST · строки 707–713

```
709 Объявляет — UClass* DesiredClass = T::StaticClass();
710 Объявляет — UObject* Asset = FAssetData::GetFirstAssetDataOfClass(Assets, DesiredClass).GetAsset();
711 Вызывает check(Asset == NULL || Asset->IsA(DesiredClass))
712 Возвращает (T*)Asset
```

<a id="sym-1250519"></a>

## FAssetData::SerializeForCache

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 720 · function

```
void FAssetData::SerializeForCache(Archive && Ar)
```

AST · строки 720–725

```
722 Вызывает SerializeForCacheWithTagsAndBundles(Ar, [](FArchive& Ar, FAssetData& Ad, FAssetRegistryVersion::Type) { static_cast<Archive&>(Ar).SerializeTagsAndBundles(Ad); })
```

<a id="sym-1250520"></a>

## FAssetData::SerializeForCache::__anon20c9dde20102

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 722 · function

```
FAssetData::SerializeForCache::__anon20c9dde20102(FArchive& Ar, FAssetData& Ad, FAssetRegistryVersion::Type)
```

Лямбда AST · строки 722–724

```
722 Захват лямбды — []
723 Вызывает static_cast<Archive&>(Ar).SerializeTagsAndBundles(Ad)
```

<a id="sym-1250521"></a>

## FAssetData::SerializeForCacheOldVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 730 · function

```
void FAssetData::SerializeForCacheOldVersion(Archive && Ar,FAssetRegistryVersion::Type Version=FAssetRegistryVersion::LatestVersion)
```

AST · строки 730–735

```
732 Вызывает SerializeForCacheOldVersionWithTagsAndBundles(Ar, Version, [](FArchive& Ar, FAssetData& Ad, FAssetRegistryVersion::Type Version) { static_cast<Archive&>(Ar).SerializeTagsAndBundlesOldVersion(Ad, Version); })
```

<a id="sym-1250522"></a>

## FAssetData::SerializeForCacheOldVersion::__anon20c9dde20202

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 732 · function

```
FAssetData::SerializeForCacheOldVersion::__anon20c9dde20202(FArchive& Ar, FAssetData& Ad, FAssetRegistryVersion::Type Version)
```

Лямбда AST · строки 732–734

```
732 Захват лямбды — []
733 Вызывает static_cast<Archive&>(Ar).SerializeTagsAndBundlesOldVersion(Ad, Version)
```

<a id="sym-1250523"></a>

## FAssetData::NetworkWrite

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 739 · prototype

```
void FAssetData::NetworkWrite(FCbWriter & Writer,bool bWritePackageName) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238491)

Комментарий исходника

```
Note: these functions should only be used for live communication between processes running the same version of the engine.
There is no versioning support
```

<a id="sym-1250524"></a>

## FAssetData::TryNetworkRead

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 740 · prototype

```
bool FAssetData::TryNetworkRead(FCbFieldView Field,bool bReadPackageName,FName InPackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238493)

<a id="sym-1250525"></a>

## FAssetData::SerializeForCacheInternal

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 747 · prototype

```
UE_FORCEINLINE_HINT void FAssetData::SerializeForCacheInternal(FArchive & Ar,FAssetRegistryVersion::Type Version,void (* SerializeTagsAndBundles)(FArchive &,FAssetData &,FAssetRegistryVersion::Type))
```

Комментарий исходника

```
The actual implementation of SerializeForCache.
Note that this function is force-inlined but defined in AssetData.cpp which is fine as functions will get inlined
as long as they're defined before they are used for the first time by other functions (SerializeForCacheWithTagsAndBundles in this case)
```

<a id="sym-1250526"></a>

## FAssetData::SerializeForCacheWithTagsAndBundles

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 748 · prototype

```
void FAssetData::SerializeForCacheWithTagsAndBundles(FArchive & Ar,void (* SerializeTagsAndBundles)(FArchive &,FAssetData &,FAssetRegistryVersion::Type))
```

[Разбор связанной реализации](symbols-1239.md#sym-1238494)

<a id="sym-1250527"></a>

## FAssetData::SerializeForCacheOldVersionWithTagsAndBundles

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 749 · prototype

```
void FAssetData::SerializeForCacheOldVersionWithTagsAndBundles(FArchive & Ar,FAssetRegistryVersion::Type Version,void (* SerializeTagsAndBundles)(FArchive &,FAssetData &,FAssetRegistryVersion::Type))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 732](symbols-1251.md#sym-1250521)

<a id="sym-1250528"></a>

## FAssetData::DetectIsUAssetByNames

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 751 · function

```
bool FAssetData::DetectIsUAssetByNames(FStringView PackageName,FStringView ObjectPathName)
```

AST · строки 751–762

```
753 Объявляет — FStringView PackageBaseName;
756 Объявляет — int32 IndexOfLastSlash = INDEX_NONE;
757 Вызывает PackageName.FindLastChar(TEXT('/'), IndexOfLastSlash)
758 Записывает в PackageBaseName значение PackageName.Mid(IndexOfLastSlash + 1)
761 Возвращает PackageBaseName.Equals(ObjectPathName, ESearchCase::IgnoreCase)
```

<a id="sym-1250529"></a>

## FAssetData::IsRedirectorClassName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 765 · prototype

```
bool FAssetData::IsRedirectorClassName(FTopLevelAssetPath ClassPathName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238496)

<a id="sym-1250530"></a>

## FAssetData::TryConvertShortClassNameToPathName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 768 · prototype

```
FTopLevelAssetPath FAssetData::TryConvertShortClassNameToPathName(FName InClassName,ELogVerbosity::Type FailureMessageVerbosity=ELogVerbosity::Warning)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238497)

Комментарий исходника

```
Helper function that tries to convert short class name to path name
```

<a id="sym-1250531"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 770 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FAssetData & AssetData)
```

AST · строки 770–773

```
772 Возвращает HashCombine(GetTypeHash(AssetData.PackageName), GetTypeHash(AssetData.AssetName))
```

<a id="sym-1250532"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 776 · prototype

```
ENUM_CLASS_FLAGS(FAssetData::ECreationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1250533"></a>

## FAssetData::GetTagValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 789 · function

```
bool FAssetData::GetTagValue(FName Tag,ValueType & OutValue) const
```

AST · строки 789–799

```
791 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
792 Если (FoundValue.IsSet())
794   Вызывает FMemory::Memzero(&OutValue, sizeof(ValueType))
795   Вызывает LexFromString(OutValue, *FoundValue.GetValue())
796   Возвращает true
798 Возвращает false
```

<a id="sym-1250534"></a>

## FAssetData::GetTagValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 802 · function

```
bool FAssetData::GetTagValue(FName Tag,FString & OutValue) const
```

Границы Ctags · строки 802–812

```
804 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
805 Если (FoundValue.IsSet())
807   Записывает в OutValue значение FoundValue.AsString()
808   Возвращает true
811 Возвращает false
```

<a id="sym-1250535"></a>

## FAssetData::GetTagValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 815 · function

```
bool FAssetData::GetTagValue(FName Tag,FText & OutValue) const
```

Границы Ctags · строки 815–825

```
817 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
818 Если (FoundValue.IsSet())
820   Записывает в OutValue значение FoundValue.AsText()
821   Возвращает true
824 Возвращает false
```

<a id="sym-1250536"></a>

## FAssetData::GetTagValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 828 · function

```
bool FAssetData::GetTagValue(FName Tag,FName & OutValue) const
```

Границы Ctags · строки 828–837

```
830 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
831 Если (FoundValue.IsSet())
833   Записывает в OutValue значение FoundValue.AsName()
834   Возвращает true
836 Возвращает false
```

<a id="sym-1250537"></a>

## FAssetData::GetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 840 · function

```
ValueType FAssetData::GetTagValueRef(FName Tag) const
```

AST · строки 840–850

```
842 Объявляет — ValueType TmpValue;
843 Вызывает FMemory::Memzero(&TmpValue, sizeof(ValueType))
844 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
845 Если (FoundValue.IsSet())
847   Вызывает LexFromString(TmpValue, *FoundValue.GetValue())
849 Возвращает TmpValue
```

<a id="sym-1250538"></a>

## FAssetData::GetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 853 · function

```
FString FAssetData::GetTagValueRef(FName Tag) const
```

Границы Ctags · строки 853–857

```
855 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
856 Возвращает FoundValue.IsSet() ? FoundValue.AsString() : FString()
```

<a id="sym-1250539"></a>

## FAssetData::GetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 860 · function

```
FText FAssetData::GetTagValueRef(FName Tag) const
```

Границы Ctags · строки 860–865

```
862 Объявляет — FText TmpValue;
863 Вызывает GetTagValue(Tag, TmpValue)
864 Возвращает TmpValue
```

<a id="sym-1250540"></a>

## FAssetData::GetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 868 · function

```
FName FAssetData::GetTagValueRef(FName Tag) const
```

Границы Ctags · строки 868–872

```
870 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
871 Возвращает FoundValue.IsSet() ? FoundValue.AsName() : FName()
```

<a id="sym-1250541"></a>

## FAssetData::GetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 875 · function

```
FAssetRegistryExportPath FAssetData::GetTagValueRef(FName Tag) const
```

Границы Ctags · строки 875–879

```
877 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult FoundValue = TagsAndValues.FindTag(Tag);
878 Возвращает FoundValue.IsSet() ? FoundValue.AsExportPath() : FAssetRegistryExportPath()
```

<a id="sym-1250542"></a>

## UE::AssetRegistry::FPackageCustomVersion::FPackageCustomVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 890 · prototype

```
UE::AssetRegistry::FPackageCustomVersion::FPackageCustomVersion()
```

Явное объявление · строки 890–890

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250543"></a>

## UE::AssetRegistry::FPackageCustomVersion::FPackageCustomVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 891 · function

```
UE::AssetRegistry::FPackageCustomVersion::FPackageCustomVersion(const FGuid & InKey,const int32 InVersion)
```

AST · строки 891–895

```
892 Инициализирует — : Key(InKey) , Version(InVersion)
894 Пустое тело функции.
```

<a id="sym-1250544"></a>

## UE::AssetRegistry::FPackageCustomVersion::operator <

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 896 · function

```
bool UE::AssetRegistry::FPackageCustomVersion::operator <(const FPackageCustomVersion & RHS) const
```

AST · строки 896–901

```
898 Если (Key < RHS.Key)
898   Возвращает true
899 Если (RHS.Key < Key)
899   Возвращает false
900 Возвращает Version < RHS.Version
```

<a id="sym-1250545"></a>

## UE::AssetRegistry::FPackageCustomVersion::operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 902 · function

```
bool UE::AssetRegistry::FPackageCustomVersion::operator ==(const FPackageCustomVersion & RHS) const
```

AST · строки 902–905

```
904 Возвращает Key == RHS.Key && Version == RHS.Version
```

<a id="sym-1250546"></a>

## UE::AssetRegistry::operator <<

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 906 · function

```
FArchive & UE::AssetRegistry::operator <<(FArchive & Ar,FPackageCustomVersion & CustomVersion)
```

Границы Ctags · строки 906–909

```
908 Возвращает Ar << CustomVersion.Key << CustomVersion.Version
```

<a id="sym-1250547"></a>

## UE::AssetRegistry::operator <<

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 912 · function

```
FCbWriter & UE::AssetRegistry::operator <<(FCbWriter & Writer,const FPackageCustomVersion & Value)
```

Возвращает результат Value.Write с аргументами Writer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 912–915

```
914 Возвращает Value.Write(Writer)
```

<a id="sym-1250548"></a>

## UE::AssetRegistry::FPackageCustomVersion::Write

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 916 · prototype

```
FCbWriter & UE::AssetRegistry::FPackageCustomVersion::Write(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238499)

<a id="sym-1250549"></a>

## UE::AssetRegistry::LoadFromCompactBinary

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 917 · function

```
bool UE::AssetRegistry::LoadFromCompactBinary(const FCbFieldView & Field,FPackageCustomVersion & Value)
```

Возвращает результат Value.TryRead с аргументами Field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–920

```
919 Возвращает Value.TryRead(Field)
```

<a id="sym-1250550"></a>

## UE::AssetRegistry::FPackageCustomVersion::TryRead

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 921 · prototype

```
bool UE::AssetRegistry::FPackageCustomVersion::TryRead(const FCbFieldView & Field)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238500)

<a id="sym-1250551"></a>

## UE::AssetRegistry::FPackageCustomVersionsHandle::Get

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 928 · function

```
TConstArrayView<FPackageCustomVersion> UE::AssetRegistry::FPackageCustomVersionsHandle::Get() const
```

AST · строки 928–928

```
928 Возвращает Ptr
```

<a id="sym-1250552"></a>

## UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 930 · prototype

```
FPackageCustomVersionsHandle UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(TConstArrayView<FCustomVersion> InCustomVersions)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238514)

<a id="sym-1250553"></a>

## UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 931 · prototype

```
FPackageCustomVersionsHandle UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(TConstArrayView<FPackageCustomVersion> InCustomVersions)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238515)

<a id="sym-1250554"></a>

## UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 932 · prototype

```
FPackageCustomVersionsHandle UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(TArray<FPackageCustomVersion> && InCustomVersions)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238516)

<a id="sym-1250555"></a>

## FAssetPackageData::FAssetPackageData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 988 · function

```
FAssetPackageData::FAssetPackageData()
```

AST · строки 988–994

```
989 Инициализирует — : Extension(EPackageExtension::Unspecified) , Flags(0) , DiskSize(0) , FileVersionLicenseeUE(-1)
993 Пустое тело функции.
```

<a id="sym-1250556"></a>

## FAssetPackageData::GetCustomVersions

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1000 · function

```
TConstArrayView<UE::AssetRegistry::FPackageCustomVersion> FAssetPackageData::GetCustomVersions() const
```

Возвращает результат CustomVersions.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает CustomVersions.Get()
```

<a id="sym-1250557"></a>

## FAssetPackageData::SetCustomVersions

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1004 · function

```
void FAssetPackageData::SetCustomVersions(TConstArrayView<FCustomVersion> InCustomVersions)
```

AST · строки 1004–1007

```
1006 Записывает в CustomVersions значение UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(InCustomVersions)
```

<a id="sym-1250558"></a>

## FAssetPackageData::SetCustomVersions

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1008 · function

```
void FAssetPackageData::SetCustomVersions(TConstArrayView<UE::AssetRegistry::FPackageCustomVersion> InCustomVersions)
```

AST · строки 1008–1011

```
1010 Записывает в CustomVersions значение UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(InCustomVersions)
```

<a id="sym-1250559"></a>

## FAssetPackageData::SetCustomVersions

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1012 · function

```
void FAssetPackageData::SetCustomVersions(TArray<UE::AssetRegistry::FPackageCustomVersion> && InCustomVersions)
```

AST · строки 1012–1015

```
1014 Записывает в CustomVersions значение UE::AssetRegistry::FPackageCustomVersionsHandle::FindOrAdd(MoveTemp(InCustomVersions))
```

<a id="sym-1250560"></a>

## FAssetPackageData::IsLicenseeVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1018 · function

```
bool FAssetPackageData::IsLicenseeVersion() const
```

AST · строки 1018–1018

```
1018 Возвращает (Flags & FLAG_LICENSEE_VERSION) != 0
```

<a id="sym-1250561"></a>

## FAssetPackageData::SetIsLicenseeVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1019 · function

```
void FAssetPackageData::SetIsLicenseeVersion(bool bValue)
```

AST · строки 1019–1019

```
1019 Записывает в Flags значение (Flags & ~FLAG_LICENSEE_VERSION) | (bValue ? FLAG_LICENSEE_VERSION : 0)
```

<a id="sym-1250562"></a>

## FAssetPackageData::HasVirtualizedPayloads

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1022 · function

```
bool FAssetPackageData::HasVirtualizedPayloads() const
```

AST · строки 1022–1022

```
1022 Возвращает (Flags & FLAG_HAS_VIRTUALIZED_PAYLOADS) != 0
```

<a id="sym-1250563"></a>

## FAssetPackageData::SetHasVirtualizedPayloads

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1023 · function

```
void FAssetPackageData::SetHasVirtualizedPayloads(bool bValue)
```

AST · строки 1023–1023

```
1023 Записывает в Flags значение (Flags & ~FLAG_HAS_VIRTUALIZED_PAYLOADS) | (bValue ? FLAG_HAS_VIRTUALIZED_PAYLOADS : 0)
```

<a id="sym-1250564"></a>

## FAssetPackageData::IsReadOnly

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1026 · function

```
bool FAssetPackageData::IsReadOnly() const
```

AST · строки 1026–1026

```
1026 Возвращает (Flags & FLAG_PACKAGE_READ_ONLY) != 0
```

<a id="sym-1250565"></a>

## FAssetPackageData::SetIsReadOnly

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1027 · function

```
void FAssetPackageData::SetIsReadOnly(bool bValue)
```

AST · строки 1027–1027

```
1027 Записывает в Flags значение (Flags & ~FLAG_PACKAGE_READ_ONLY) | (bValue ? FLAG_PACKAGE_READ_ONLY : 0)
```

<a id="sym-1250566"></a>

## FAssetPackageData::SerializeForCache

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1033 · prototype

```
void FAssetPackageData::SerializeForCache(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238502)

Комментарий исходника

```
Serialize as part of the registry cache. This is not meant to be serialized as part of a package so it does not handle versions normally
To version this data change FAssetRegistryVersion
```

<a id="sym-1250567"></a>

## FAssetPackageData::SerializeForCacheOldVersion

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1034 · prototype

```
void FAssetPackageData::SerializeForCacheOldVersion(FArchive & Ar,FAssetRegistryVersion::Type Version)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238503)

<a id="sym-1250568"></a>

## FAssetPackageData::GetAllocatedSize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1037 · function

```
SIZE_T FAssetPackageData::GetAllocatedSize() const
```

Возвращает результат ImportedClasses.GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1037–1040

```
1039 Возвращает ImportedClasses.GetAllocatedSize()
```

<a id="sym-1250569"></a>

## FAssetPackageData::GetPackageSavedHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1044 · prototype

```
FIoHash FAssetPackageData::GetPackageSavedHash() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238504)

<a id="sym-1250570"></a>

## FAssetPackageData::SetPackageSavedHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1045 · prototype

```
void FAssetPackageData::SetPackageSavedHash(const FIoHash & InHash)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238505)

<a id="sym-1250571"></a>

## FAssetPackageData::NetworkWrite

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1050 · prototype

```
void FAssetPackageData::NetworkWrite(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238508)

Комментарий исходника

```
Note: these functions should only be used for live communication between processes running the same version of the engine.
There is no versioning support
```

<a id="sym-1250572"></a>

## FAssetPackageData::TryNetworkRead

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1051 · prototype

```
bool FAssetPackageData::TryNetworkRead(FCbFieldView Field)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238509)

<a id="sym-1250573"></a>

## FAssetPackageData::SetPackageLocation

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1053 · function

```
void FAssetPackageData::SetPackageLocation(FPackageName::EPackageLocationFilter PackageLocation)
```

AST · строки 1053–1061

```
1056 Записывает в Flags значение Flags & ~FLAG_PACKAGE_LOCATION_MASK
1058 Операция — static_assert((uint8)FPackageName::EPackageLocationFilter::MaxBit <= 2, "We are storing PackageLocation in two bits");
1059 Вызывает check(PackageLocation <= FPackageName::EPackageLocationFilter::ValidMask)
1060 Обновляет Flags операцией |= с uint32(PackageLocation) << FLAG_PACKAGE_LOCATION_TO_ENUM_SHIFT_SIZE
```

<a id="sym-1250574"></a>

## FAssetPackageData::GetPackageLocation

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1063 · function

```
FPackageName::EPackageLocationFilter FAssetPackageData::GetPackageLocation() const
```

AST · строки 1063–1066

```
1065 Возвращает FPackageName::EPackageLocationFilter((Flags & FLAG_PACKAGE_LOCATION_MASK) >> FLAG_PACKAGE_LOCATION_TO_ENUM_SHIFT_SIZE)
```

<a id="sym-1250575"></a>

## FAssetPackageData::SerializeForCacheInternal

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1069 · prototype

```
UE_FORCEINLINE_HINT void FAssetPackageData::SerializeForCacheInternal(FArchive & Ar,FAssetPackageData & PackageData,FAssetRegistryVersion::Type Version)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1109](symbols-1239.md#sym-1238502) · [строка 1114](symbols-1239.md#sym-1238503)

<a id="sym-1250576"></a>

## FReferenceViewerParams::FReferenceViewerParams

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetData.h, строка 1092 · function

```
FReferenceViewerParams::FReferenceViewerParams()
```

AST · строки 1092–1107

```
1094 Инициализирует — : bShowReferencers(true) , bShowDependencies(true) // Slider-based options , FixAndHideSearchDepthLimit(0) , FixAndHideSearchBreadthLimit(0) , bShowCollectionFilter(true) , bShowPluginFilter(true) // Checkbox options , bShowShowReferencesOptions(true) , bShowShowSearchableNames(true) , bShowShowCodePackages(true) , bShowShowFilteredPackagesOnly(true) , bShowCompactMode(true)
1107 Пустое тело функции.
```

<a id="sym-1250577"></a>

## FAssetRegistryExportPath::FAssetRegistryExportPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 28 · prototype

```
FAssetRegistryExportPath::FAssetRegistryExportPath()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250578"></a>

## FAssetRegistryExportPath::FAssetRegistryExportPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 29 · prototype

```
FAssetRegistryExportPath::FAssetRegistryExportPath(FAssetRegistryExportPath &&)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250579"></a>

## FAssetRegistryExportPath::FAssetRegistryExportPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 30 · prototype

```
FAssetRegistryExportPath::FAssetRegistryExportPath(const FAssetRegistryExportPath &)
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250580"></a>

## FAssetRegistryExportPath::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 31 · prototype

```
FAssetRegistryExportPath & FAssetRegistryExportPath::operator =(FAssetRegistryExportPath &&)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250581"></a>

## FAssetRegistryExportPath::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 32 · prototype

```
FAssetRegistryExportPath & FAssetRegistryExportPath::operator =(const FAssetRegistryExportPath &)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250582"></a>

## FAssetRegistryExportPath::FAssetRegistryExportPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 34 · prototype

```
FAssetRegistryExportPath::FAssetRegistryExportPath(FWideStringView String)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238523)

<a id="sym-1250583"></a>

## FAssetRegistryExportPath::FAssetRegistryExportPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 35 · prototype

```
FAssetRegistryExportPath::FAssetRegistryExportPath(FAnsiStringView String)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238524)

<a id="sym-1250584"></a>

## FAssetRegistryExportPath::ToString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 41 · prototype

```
FString FAssetRegistryExportPath::ToString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238525)

<a id="sym-1250585"></a>

## FAssetRegistryExportPath::ToName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 42 · prototype

```
FName FAssetRegistryExportPath::ToName() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238526)

<a id="sym-1250586"></a>

## FAssetRegistryExportPath::ToString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 43 · prototype

```
void FAssetRegistryExportPath::ToString(FStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238527)

<a id="sym-1250587"></a>

## FAssetRegistryExportPath::ToPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 44 · prototype

```
FString FAssetRegistryExportPath::ToPath() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238528)

<a id="sym-1250588"></a>

## FAssetRegistryExportPath::ToPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 45 · prototype

```
void FAssetRegistryExportPath::ToPath(FStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238529)

<a id="sym-1250589"></a>

## FAssetRegistryExportPath::ToTopLevelAssetPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 46 · function

```
FTopLevelAssetPath FAssetRegistryExportPath::ToTopLevelAssetPath() const
```

Возвращает результат FTopLevelAssetPath с аргументами Package, Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает FTopLevelAssetPath(Package, Object)
```

<a id="sym-1250590"></a>

## FAssetRegistryExportPath::IsEmpty

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 50 · function

```
bool FAssetRegistryExportPath::IsEmpty() const
```

AST · строки 50–50

```
50 Возвращает ClassPath.IsNull() & Package.IsNone() & Object.IsNone()
```

<a id="sym-1250591"></a>

## FAssetRegistryExportPath::operator bool

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 51 · function

```
FAssetRegistryExportPath::operator bool() const
```

Границы Ctags · строки 51–51

```
51 Возвращает !IsEmpty()
```

<a id="sym-1250592"></a>

## FixedTagPrivate::FNumberlessExportPath::ToString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 67 · prototype

```
FString FixedTagPrivate::FNumberlessExportPath::ToString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238572)

<a id="sym-1250593"></a>

## FixedTagPrivate::FNumberlessExportPath::ToName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 68 · prototype

```
FName FixedTagPrivate::FNumberlessExportPath::ToName() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238573)

<a id="sym-1250594"></a>

## FixedTagPrivate::FNumberlessExportPath::ToString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 69 · prototype

```
void FixedTagPrivate::FNumberlessExportPath::ToString(FStringBuilderBase & Out) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238574)

<a id="sym-1250595"></a>

## FixedTagPrivate::operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 72 · prototype

```
bool FixedTagPrivate::operator ==(const FNumberlessExportPath & A,const FNumberlessExportPath & B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1250596"></a>

## FixedTagPrivate::GetTypeHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 73 · prototype

```
uint32 FixedTagPrivate::GetTypeHash(const FNumberlessExportPath & Export)
```

Реализация для этой записи пока не установлена.

<a id="sym-1250597"></a>

## FixedTagPrivate::FValueId::ToInt

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 85 · function

```
uint32 FixedTagPrivate::FValueId::ToInt() const
```

AST · строки 85–88

```
87 Возвращает static_cast<uint32>(Type) | (Index << TypeBits)
```

<a id="sym-1250598"></a>

## FixedTagPrivate::FValueId::FromInt

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 90 · function

```
FValueId FixedTagPrivate::FValueId::FromInt(uint32 Int)
```

AST · строки 90–93

```
92 Возвращает { static_cast<EValueType>((Int << IndexBits) >> IndexBits), Int >> TypeBits }
```

<a id="sym-1250599"></a>

## FixedTagPrivate::FValueHandle::AsDisplayString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 114 · prototype

```
FString FixedTagPrivate::FValueHandle::AsDisplayString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238583)

<a id="sym-1250600"></a>

## FixedTagPrivate::FValueHandle::AsStorageString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 115 · prototype

```
FString FixedTagPrivate::FValueHandle::AsStorageString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238584)

<a id="sym-1250601"></a>

## FixedTagPrivate::FValueHandle::AsName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 116 · prototype

```
FName FixedTagPrivate::FValueHandle::AsName() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238585)

<a id="sym-1250602"></a>

## FixedTagPrivate::FValueHandle::AsExportPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 117 · prototype

```
FAssetRegistryExportPath FixedTagPrivate::FValueHandle::AsExportPath() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238586)

<a id="sym-1250603"></a>

## FixedTagPrivate::FValueHandle::AsText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 118 · prototype

```
bool FixedTagPrivate::FValueHandle::AsText(FText & Out) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238587)

<a id="sym-1250604"></a>

## FixedTagPrivate::FValueHandle::AsMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 119 · prototype

```
bool FixedTagPrivate::FValueHandle::AsMarshalledText(FMarshalledText & Out) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238588)

<a id="sym-1250605"></a>

## FixedTagPrivate::FValueHandle::Equals

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 120 · prototype

```
bool FixedTagPrivate::FValueHandle::Equals(FStringView Str) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238592)

<a id="sym-1250606"></a>

## FixedTagPrivate::FValueHandle::Contains

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 121 · prototype

```
bool FixedTagPrivate::FValueHandle::Contains(const TCHAR * Str) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1250607"></a>

## FixedTagPrivate::FValueHandle::GetResourceSize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 122 · prototype

```
int64 FixedTagPrivate::FValueHandle::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238582)

<a id="sym-1250608"></a>

## FixedTagPrivate::FValueHandle::AsString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 126 · prototype

```
FString FixedTagPrivate::FValueHandle::AsString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238581)

<a id="sym-1250609"></a>

## FixedTagPrivate::FMapHandle::FindValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 140 · prototype

```
const FValueId * FixedTagPrivate::FMapHandle::FindValue(FName Key) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238597)

<a id="sym-1250610"></a>

## FixedTagPrivate::FMapHandle::GetNumberedView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 142 · prototype

```
TArrayView<const FNumberedPair> FixedTagPrivate::FMapHandle::GetNumberedView() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238595)

<a id="sym-1250611"></a>

## FixedTagPrivate::FMapHandle::GetNumberlessView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 143 · prototype

```
TArrayView<const FNumberlessPair> FixedTagPrivate::FMapHandle::GetNumberlessView() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238596)

<a id="sym-1250612"></a>

## FixedTagPrivate::FMapHandle::At

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 146 · prototype

```
FNumberedPair FixedTagPrivate::FMapHandle::At(uint32 Index) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238600)

Комментарий исходника

```
Get numbered pair at an index regardless if numberless keys are used
```

<a id="sym-1250613"></a>

## FixedTagPrivate::FMapHandle::ForEachPair

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 151 · function

```
void FixedTagPrivate::FMapHandle::ForEachPair(Func Fn) const
```

AST · строки 151–167

```
153 Если (HasNumberlessKeys != 0)
155   Перебор — for (FNumberlessPair Pair : GetNumberlessView())
157     Вызывает Fn(FNumberedPair{Pair.Key.ToName(NAME_NO_NUMBER_INTERNAL), Pair.Value})
160 Иначе
162   Перебор — for (FNumberedPair Pair : GetNumberedView())
164     Вызывает Fn(Pair)
```

<a id="sym-1250614"></a>

## FAssetTagValueRef::FFixedTagValue::IsFixed

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 210 · function

```
uint64 FAssetTagValueRef::FFixedTagValue::IsFixed() const
```

AST · строки 210–210

```
210 Возвращает Bits & FixedMask
```

<a id="sym-1250615"></a>

## FAssetTagValueRef::FFixedTagValue::GetStoreIndex

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 211 · function

```
uint32 FAssetTagValueRef::FFixedTagValue::GetStoreIndex() const
```

AST · строки 211–211

```
211 Возвращает static_cast<uint32>((Bits & ~FixedMask) >> 32)
```

<a id="sym-1250616"></a>

## FAssetTagValueRef::FFixedTagValue::GetValueId

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 212 · function

```
uint32 FAssetTagValueRef::FFixedTagValue::GetValueId() const
```

AST · строки 212–212

```
212 Возвращает static_cast<uint32>(Bits)
```

<a id="sym-1250617"></a>

## FAssetTagValueRef::FFixedTagValue::FFixedTagValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 214 · prototype

```
FAssetTagValueRef::FFixedTagValue::FFixedTagValue()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250618"></a>

## FAssetTagValueRef::FFixedTagValue::FFixedTagValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 215 · function

```
FAssetTagValueRef::FFixedTagValue::FFixedTagValue(uint32 StoreIndex,uint32 ValueId)
```

AST · строки 215–217

```
216 Инициализирует — : Bits(FixedMask | (uint64(StoreIndex) << 32) | uint64(ValueId))
217 Пустое тело функции.
```

<a id="sym-1250619"></a>

## FAssetTagValueRef::AsFixed

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 229 · prototype

```
FixedTagPrivate::FValueHandle FAssetTagValueRef::AsFixed() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238701)

<a id="sym-1250620"></a>

## FAssetTagValueRef::AsLoose

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 230 · prototype

```
const FString & FAssetTagValueRef::AsLoose() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238702)

<a id="sym-1250621"></a>

## FAssetTagValueRef::FAssetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 233 · prototype

```
FAssetTagValueRef::FAssetTagValueRef()
```

Явное объявление · строки 233–233

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250622"></a>

## FAssetTagValueRef::FAssetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 234 · prototype

```
FAssetTagValueRef::FAssetTagValueRef(const FAssetTagValueRef &)
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250623"></a>

## FAssetTagValueRef::FAssetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 235 · prototype

```
FAssetTagValueRef::FAssetTagValueRef(FAssetTagValueRef &&)
```

Явное объявление · строки 235–235

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250624"></a>

## FAssetTagValueRef::FAssetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 236 · function

```
FAssetTagValueRef::FAssetTagValueRef(const FString * Str)
```

AST · строки 236–236

```
236 Инициализирует — : Loose(Str)
236 Пустое тело функции.
```

<a id="sym-1250625"></a>

## FAssetTagValueRef::FAssetTagValueRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 237 · function

```
FAssetTagValueRef::FAssetTagValueRef(uint32 StoreIndex,FixedTagPrivate::FValueId ValueId)
```

AST · строки 237–237

```
237 Инициализирует — : Fixed(StoreIndex, ValueId.ToInt())
237 Пустое тело функции.
```

<a id="sym-1250626"></a>

## FAssetTagValueRef::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 239 · prototype

```
FAssetTagValueRef & FAssetTagValueRef::operator =(const FAssetTagValueRef &)
```

Явное объявление · строки 239–239

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250627"></a>

## FAssetTagValueRef::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 240 · prototype

```
FAssetTagValueRef & FAssetTagValueRef::operator =(FAssetTagValueRef &&)
```

Явное объявление · строки 240–240

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1250628"></a>

## FAssetTagValueRef::IsSet

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 242 · function

```
bool FAssetTagValueRef::IsSet() const
```

Результат определяет оператор != для левого операнда Bits и правого операнда 0.

AST · строки 242–242

```
242 Возвращает Bits != 0
```

<a id="sym-1250629"></a>

## FAssetTagValueRef::IsFixed

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 243 · function

```
bool FAssetTagValueRef::IsFixed() const
```

AST · строки 243–243

```
243 Возвращает Fixed.IsFixed() != 0
```

<a id="sym-1250630"></a>

## FAssetTagValueRef::AsString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 245 · prototype

```
FString FAssetTagValueRef::AsString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238703)

<a id="sym-1250631"></a>

## FAssetTagValueRef::AsName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 246 · prototype

```
FName FAssetTagValueRef::AsName() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238704)

<a id="sym-1250632"></a>

## FAssetTagValueRef::AsExportPath

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 247 · prototype

```
FAssetRegistryExportPath FAssetTagValueRef::AsExportPath() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238705)

<a id="sym-1250633"></a>

## FAssetTagValueRef::AsText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 248 · prototype

```
FText FAssetTagValueRef::AsText() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238707)

<a id="sym-1250634"></a>

## FAssetTagValueRef::TryGetAsText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 249 · prototype

```
bool FAssetTagValueRef::TryGetAsText(FText & Out) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238706)

<a id="sym-1250635"></a>

## FAssetTagValueRef::GetValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 251 · function

```
FString FAssetTagValueRef::GetValue() const
```

Возвращает результат AsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–251

```
251 Возвращает AsString()
```

<a id="sym-1250636"></a>

## FAssetTagValueRef::GetStorageString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 253 · function

```
FString FAssetTagValueRef::GetStorageString() const
```

Возвращает результат ToLoose без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–253

```
253 Возвращает ToLoose()
```

<a id="sym-1250637"></a>

## FAssetTagValueRef::GetResourceSize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 258 · prototype

```
int64 FAssetTagValueRef::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238709)

Комментарий исходника

```
Measure how much memory is used by the value. Does not account for deduplication, adding the results
for keys sharing a duplicated value will overreport how much memory is used.
```

<a id="sym-1250638"></a>

## FAssetTagValueRef::Equals

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 260 · prototype

```
bool FAssetTagValueRef::Equals(FStringView Str) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238711)

<a id="sym-1250639"></a>

## FAssetTagValueRef::TryGetAsMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 264 · prototype

```
bool FAssetTagValueRef::TryGetAsMarshalledText(FixedTagPrivate::FMarshalledText & Out) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238710)

Комментарий исходника

```
Return whether this's value is a MarshalledFText, and copy it into out parameter if so
```

<a id="sym-1250640"></a>

## FAssetTagValueRef::ToLoose

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 269 · prototype

```
FString FAssetTagValueRef::ToLoose() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238708)

Комментарий исходника

```
Copy this's value (whether loose or fixed) into the loose format.
The returned loose value is in StorageFormat (e.g. complex strings) rather than display format.
```

<a id="sym-1250641"></a>

## operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 274 · function

```
bool operator ==(FAssetTagValueRef A,FStringView B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–274

```
274 Возвращает A.Equals(B)
```

<a id="sym-1250642"></a>

## operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 275 · function

```
bool operator !=(FAssetTagValueRef A,FStringView B)
```

AST · строки 275–275

```
275 Возвращает !A.Equals(B)
```

<a id="sym-1250643"></a>

## operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 276 · function

```
bool operator ==(FStringView A,FAssetTagValueRef B)
```

Возвращает результат B.Equals с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает B.Equals(A)
```

<a id="sym-1250644"></a>

## operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 277 · function

```
bool operator !=(FStringView A,FAssetTagValueRef B)
```

AST · строки 277–277

```
277 Возвращает !B.Equals(A)
```

<a id="sym-1250645"></a>

## operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 280 · function

```
bool operator ==(FAssetTagValueRef A,const FString & B)
```

Возвращает результат A.Equals с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает A.Equals(B)
```

<a id="sym-1250646"></a>

## operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 281 · function

```
bool operator !=(FAssetTagValueRef A,const FString & B)
```

AST · строки 281–281

```
281 Возвращает !A.Equals(B)
```

<a id="sym-1250647"></a>

## operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 282 · function

```
bool operator ==(const FString & A,FAssetTagValueRef B)
```

Возвращает результат B.Equals с аргументами A. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–282

```
282 Возвращает B.Equals(A)
```

<a id="sym-1250648"></a>

## operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 283 · function

```
bool operator !=(const FString & A,FAssetTagValueRef B)
```

AST · строки 283–283

```
283 Возвращает !B.Equals(A)
```

<a id="sym-1250649"></a>

## FAssetDataTagMap::FAssetDataTagMap

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 295 · prototype

```
FAssetDataTagMap::FAssetDataTagMap()
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250650"></a>

## FAssetDataTagMap::FAssetDataTagMap

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 296 · function

```
FAssetDataTagMap::FAssetDataTagMap(const FAssetDataTagMap & O)
```

AST · строки 296–296

```
296 Инициализирует — : FAssetDataTagMapBase(O)
296 Пустое тело функции.
```

<a id="sym-1250651"></a>

## FAssetDataTagMap::FAssetDataTagMap

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 297 · function

```
FAssetDataTagMap::FAssetDataTagMap(FAssetDataTagMap && O)
```

AST · строки 297–297

```
297 Инициализирует — : FAssetDataTagMapBase(MoveTemp(O))
297 Пустое тело функции.
```

<a id="sym-1250652"></a>

## FAssetDataTagMap::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 298 · function

```
FAssetDataTagMap & FAssetDataTagMap::operator =(const FAssetDataTagMap & O)
```

Границы Ctags с фрагментами · строки 298–298

```
298 Возвращает static_cast<FAssetDataTagMap&>(this->FAssetDataTagMapBase::operator=(O))
```

<a id="sym-1250653"></a>

## FAssetDataTagMap::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 299 · function

```
FAssetDataTagMap & FAssetDataTagMap::operator =(FAssetDataTagMap && O)
```

Границы Ctags с фрагментами · строки 299–299

```
299 Возвращает static_cast<FAssetDataTagMap&>(this->FAssetDataTagMapBase::operator=(MoveTemp(O)))
```

<a id="sym-1250654"></a>

## FAssetDataTagMapSharedView::IsFixed

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 312 · function

```
bool FAssetDataTagMapSharedView::IsFixed() const
```

AST · строки 312–315

```
314 Возвращает Fixed.IsValid
```

<a id="sym-1250655"></a>

## FAssetDataTagMapSharedView::IsLoose

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 317 · function

```
bool FAssetDataTagMapSharedView::IsLoose() const
```

AST · строки 317–320

```
319 Возвращает (!Fixed.IsValid) & (Loose != nullptr)
```

<a id="sym-1250656"></a>

## FAssetDataTagMapSharedView::FindFixedValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 322 · function

```
FAssetTagValueRef FAssetDataTagMapSharedView::FindFixedValue(FName Key) const
```

AST · строки 322–327

```
324 Вызывает checkSlow(IsFixed())
325 Объявляет — const FixedTagPrivate::FValueId* Value = Fixed.FindValue(Key);
326 Возвращает Value ? FAssetTagValueRef(Fixed.StoreIndex, *Value) : FAssetTagValueRef()
```

<a id="sym-1250657"></a>

## FAssetDataTagMapSharedView::MakePair

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 329 · function

```
TPair<FName,FAssetTagValueRef> FAssetDataTagMapSharedView::MakePair(FixedTagPrivate::FNumberedPair FixedPair,uint32 StoreIndex)
```

AST · строки 329–332

```
331 Возвращает MakeTuple(FixedPair.Key, FAssetTagValueRef(StoreIndex, FixedPair.Value))
```

<a id="sym-1250658"></a>

## FAssetDataTagMapSharedView::MakePair

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 334 · function

```
TPair<FName,FAssetTagValueRef> FAssetDataTagMapSharedView::MakePair(const FAssetDataTagMap::ElementType & LoosePair)
```

AST · строки 334–337

```
336 Возвращает MakeTuple(LoosePair.Key, FAssetTagValueRef(&LoosePair.Value))
```

<a id="sym-1250659"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 340 · prototype

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView()
```

Явное объявление · строки 340–340

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250660"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 341 · prototype

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(const FAssetDataTagMapSharedView & O)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238712)

<a id="sym-1250661"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 342 · prototype

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(FAssetDataTagMapSharedView && O)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238713)

<a id="sym-1250662"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 343 · prototype

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(FixedTagPrivate::FMapHandle InFixed)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238714)

<a id="sym-1250663"></a>

## FAssetDataTagMapSharedView::FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 344 · prototype

```
FAssetDataTagMapSharedView::FAssetDataTagMapSharedView(FAssetDataTagMap && InLoose)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238715)

<a id="sym-1250664"></a>

## FAssetDataTagMapSharedView::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 346 · prototype

```
FAssetDataTagMapSharedView & FAssetDataTagMapSharedView::operator =(const FAssetDataTagMapSharedView &)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238716)

<a id="sym-1250665"></a>

## FAssetDataTagMapSharedView::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 347 · prototype

```
FAssetDataTagMapSharedView & FAssetDataTagMapSharedView::operator =(FAssetDataTagMapSharedView &&)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238717)

<a id="sym-1250666"></a>

## FAssetDataTagMapSharedView::~FAssetDataTagMapSharedView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 349 · prototype

```
FAssetDataTagMapSharedView::~FAssetDataTagMapSharedView()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238718)

<a id="sym-1250667"></a>

## FAssetDataTagMapSharedView::FindTag

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 354 · function

```
FAssetTagValueRef FAssetDataTagMapSharedView::FindTag(FName Tag) const
```

AST · строки 354–362

```
356 Если (IsFixed())
358   Возвращает FindFixedValue(Tag)
361 Возвращает Loose != nullptr ? FAssetTagValueRef(Loose->Find(Tag)) : FAssetTagValueRef()
```

<a id="sym-1250668"></a>

## FAssetDataTagMapSharedView::ContainsKeyValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 365 · function

```
bool FAssetDataTagMapSharedView::ContainsKeyValue(FName Tag,const FString & Value) const
```

AST · строки 365–368

```
367 Возвращает FindTag(Tag).Equals(Value)
```

<a id="sym-1250669"></a>

## FAssetDataTagMapSharedView::Contains

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 371 · function

```
bool FAssetDataTagMapSharedView::Contains(FName Key) const
```

AST · строки 371–374

```
373 Возвращает FindTag(Key).IsSet()
```

<a id="sym-1250670"></a>

## FAssetDataTagMapSharedView::Num

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 377 · function

```
int32 FAssetDataTagMapSharedView::Num() const
```

AST · строки 377–385

```
379 Если (IsFixed())
381   Возвращает Fixed.Num
384 Возвращает Loose != nullptr ? Loose->Num() : 0
```

<a id="sym-1250671"></a>

## FAssetDataTagMapSharedView::CopyMap

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 388 · prototype

```
FAssetDataTagMap FAssetDataTagMapSharedView::CopyMap() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238719)

Комментарий исходника

```
Copy map contents to a loose FAssetDataTagMap
```

<a id="sym-1250672"></a>

## FAssetDataTagMapSharedView::ForEach

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 391 · function

```
void FAssetDataTagMapSharedView::ForEach(Func Fn) const
```

AST · строки 391–404

```
393 Если (IsFixed())
395   Вызывает Fixed.ForEachPair([&](FixedTagPrivate::FNumberedPair Pair) { Fn(MakePair(Pair, Fixed.StoreIndex)); })
397 Иначе
397   Если (Loose != nullptr)
399     Перебор — for (const FAssetDataTagMap::ElementType& Pair : *Loose)
401       Вызывает Fn(MakePair(Pair))
```

<a id="sym-1250673"></a>

## FAssetDataTagMapSharedView::ForEach::__anonbbbefa9c0302

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 395 · function

```
FAssetDataTagMapSharedView::ForEach::__anonbbbefa9c0302(FixedTagPrivate::FNumberedPair Pair)
```

Лямбда AST · строки 395–395

```
395 Захват лямбды — [&]
395 Вызывает Fn(MakePair(Pair, Fixed.StoreIndex))
```

<a id="sym-1250674"></a>

## FAssetDataTagMapSharedView::Shrink

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 411 · prototype

```
void FAssetDataTagMapSharedView::Shrink()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238721)

Комментарий исходника

```
** Shrinks the contained map */
```

<a id="sym-1250675"></a>

## FAssetDataTagMapSharedView::TConstIterator::TConstIterator

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 416 · function

```
FAssetDataTagMapSharedView::TConstIterator::TConstIterator(const FAssetDataTagMapSharedView & InView,uint32 InIndex)
```

AST · строки 416–419

```
417 Инициализирует — : View(InView) , Index(InIndex)
419 Пустое тело функции.
```

<a id="sym-1250676"></a>

## FAssetDataTagMapSharedView::TConstIterator::operator *

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 421 · function

```
TPair<FName,FAssetTagValueRef> FAssetDataTagMapSharedView::TConstIterator::operator *() const
```

AST · строки 421–426

```
423 Вызывает check(View.Bits != 0)
424 Возвращает View.IsFixed() ? MakePair(View.Fixed.At(Index), View.Fixed.StoreIndex) : MakePair((&*View.Loose->begin())[Index])
```

<a id="sym-1250677"></a>

## FAssetDataTagMapSharedView::TConstIterator::operator ++

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 428 · function

```
TConstIterator & FAssetDataTagMapSharedView::TConstIterator::operator ++()
```

Границы Ctags · строки 428–432

```
430 Операция — ++Index
431 Возвращает *this
```

<a id="sym-1250678"></a>

## FAssetDataTagMapSharedView::TConstIterator::operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 434 · function

```
bool FAssetDataTagMapSharedView::TConstIterator::operator !=(TConstIterator Rhs) const
```

Результат определяет оператор != для левого операнда Index и правого операнда Rhs.Index.

AST · строки 434–434

```
434 Возвращает Index != Rhs.Index
```

<a id="sym-1250679"></a>

## FAssetDataTagMapSharedView::TConstIteratorWithEnd::TConstIteratorWithEnd

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 444 · function

```
FAssetDataTagMapSharedView::TConstIteratorWithEnd::TConstIteratorWithEnd(const FAssetDataTagMapSharedView & InView,uint32 InBeginIndex,uint32 InEndIndex)
```

AST · строки 444–447

```
445 Инициализирует — : TConstIterator(InView, InBeginIndex) , EndIndex(InEndIndex)
447 Пустое тело функции.
```

<a id="sym-1250680"></a>

## FAssetDataTagMapSharedView::TConstIteratorWithEnd::operator bool

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 449 · function

```
FAssetDataTagMapSharedView::TConstIteratorWithEnd::operator bool() const
```

Результат определяет оператор != для левого операнда Index и правого операнда EndIndex.

Границы Ctags · строки 449–449

```
449 Возвращает Index != EndIndex
```

<a id="sym-1250681"></a>

## FAssetDataTagMapSharedView::TConstIteratorWithEnd::Key

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 450 · function

```
FName FAssetDataTagMapSharedView::TConstIteratorWithEnd::Key() const
```

AST с фрагментами · строки 450–450

```
450 Возвращает operator*().Key
```

<a id="sym-1250682"></a>

## FAssetDataTagMapSharedView::TConstIteratorWithEnd::Value

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 451 · function

```
FAssetTagValueRef FAssetDataTagMapSharedView::TConstIteratorWithEnd::Value() const
```

AST с фрагментами · строки 451–451

```
451 Возвращает operator*().Value
```

<a id="sym-1250683"></a>

## FAssetDataTagMapSharedView::CreateConstIterator

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 457 · function

```
TConstIteratorWithEnd FAssetDataTagMapSharedView::CreateConstIterator() const
```

AST · строки 457–460

```
459 Возвращает TConstIteratorWithEnd(*this, 0, Num())
```

<a id="sym-1250684"></a>

## FAssetDataTagMapSharedView::begin

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 463 · function

```
TConstIterator FAssetDataTagMapSharedView::begin() const
```

Возвращает результат TConstIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает TConstIterator(*this, 0)
```

<a id="sym-1250685"></a>

## FAssetDataTagMapSharedView::end

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 469 · function

```
TConstIterator FAssetDataTagMapSharedView::end() const
```

AST · строки 469–472

```
471 Возвращает TConstIterator(*this, Num())
```

<a id="sym-1250686"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::Include

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 480 · prototype

```
void FAssetDataTagMapSharedView::FMemoryCounter::Include(const FAssetDataTagMapSharedView & Tags)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238726)

<a id="sym-1250687"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::GetLooseSize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 481 · function

```
SIZE_T FAssetDataTagMapSharedView::FMemoryCounter::GetLooseSize() const
```

AST · строки 481–481

```
481 Возвращает LooseBytes
```

<a id="sym-1250688"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::GetFixedSize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 482 · prototype

```
SIZE_T FAssetDataTagMapSharedView::FMemoryCounter::GetFixedSize() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238727)

<a id="sym-1250689"></a>

## FAssetDataTagMapSharedView::FMemoryCounter::ReportFixedStoreBreakdown

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 483 · prototype

```
void FAssetDataTagMapSharedView::FMemoryCounter::ReportFixedStoreBreakdown() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238729)

<a id="sym-1250690"></a>

## operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 486 · function

```
bool operator ==(const FAssetDataTagMap & A,const FAssetDataTagMapSharedView & B)
```

Результат определяет оператор == для левого операнда B и правого операнда A.

AST · строки 486–486

```
486 Возвращает B == A
```

<a id="sym-1250691"></a>

## operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 487 · function

```
bool operator !=(const FAssetDataTagMap & A,const FAssetDataTagMapSharedView & B)
```

AST · строки 487–487

```
487 Возвращает !(B == A)
```

<a id="sym-1250692"></a>

## operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 488 · function

```
bool operator !=(const FAssetDataTagMapSharedView & A,const FAssetDataTagMap & B)
```

AST · строки 488–488

```
488 Возвращает !(A == B)
```

<a id="sym-1250693"></a>

## operator !=

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMap.h, строка 489 · function

```
bool operator !=(const FAssetDataTagMapSharedView & A,const FAssetDataTagMapSharedView & B)
```

AST · строки 489–489

```
489 Возвращает !(A == B)
```

<a id="sym-1250694"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 35 · prototype

```
FixedTagPrivate::FMarshalledText::FMarshalledText()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250695"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 36 · prototype

```
FixedTagPrivate::FMarshalledText::FMarshalledText(const FUtf8String & InString)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238538)

<a id="sym-1250696"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 37 · prototype

```
FixedTagPrivate::FMarshalledText::FMarshalledText(const FString & InString)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238539)

<a id="sym-1250697"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 38 · prototype

```
FixedTagPrivate::FMarshalledText::FMarshalledText(FUtf8String && InString)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238540)

<a id="sym-1250698"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 39 · prototype

```
FixedTagPrivate::FMarshalledText::FMarshalledText(const FText & InText)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238541)

<a id="sym-1250699"></a>

## FixedTagPrivate::FMarshalledText::FMarshalledText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 40 · prototype

```
FixedTagPrivate::FMarshalledText::FMarshalledText(FText && InText)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238542)

<a id="sym-1250700"></a>

## FixedTagPrivate::FMarshalledText::GetAsComplexString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 42 · prototype

```
const FUtf8String & FixedTagPrivate::FMarshalledText::GetAsComplexString() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238543)

<a id="sym-1250701"></a>

## FixedTagPrivate::FMarshalledText::GetAsText

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 43 · prototype

```
FText FixedTagPrivate::FMarshalledText::GetAsText() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238544)

<a id="sym-1250702"></a>

## FixedTagPrivate::FMarshalledText::CompareToCaseIgnored

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 44 · prototype

```
int32 FixedTagPrivate::FMarshalledText::CompareToCaseIgnored(const FMarshalledText & Other) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238546)

<a id="sym-1250703"></a>

## FixedTagPrivate::FMarshalledText::GetResourceSize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 45 · prototype

```
int64 FixedTagPrivate::FMarshalledText::GetResourceSize() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238545)

<a id="sym-1250704"></a>

## FixedTagPrivate::FStoreRefCount::UE_NONCOPYABLE

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 69 · prototype

```
FixedTagPrivate::FStoreRefCount::UE_NONCOPYABLE(FStoreRefCount)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1250705"></a>

## FixedTagPrivate::FStoreRefCount::FStoreRefCount

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 70 · prototype

```
FixedTagPrivate::FStoreRefCount::FStoreRefCount(FStore * InOwner)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238624)

<a id="sym-1250706"></a>

## FixedTagPrivate::FStoreRefCount::StrongAddRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 72 · function

```
void FixedTagPrivate::FStoreRefCount::StrongAddRef()
```

AST с фрагментами · строки 72–83

```
74 Операция — UE_AUTORTFM_OPEN { StrongRefCount.fetch_add(1, std::memory_order_relaxed); }
79 Вложенное определение — UE_AUTORTFM_ONABORT(this)
82 Операция — ;
```

<a id="sym-1250707"></a>

## FixedTagPrivate::FStoreRefCount::StrongRelease

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 85 · prototype

```
void FixedTagPrivate::FStoreRefCount::StrongRelease()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238625)

<a id="sym-1250708"></a>

## FixedTagPrivate::FStoreRefCount::WeakAddRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 86 · prototype

```
void FixedTagPrivate::FStoreRefCount::WeakAddRef()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238626)

<a id="sym-1250709"></a>

## FixedTagPrivate::FStoreRefCount::WeakRelease

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 87 · prototype

```
void FixedTagPrivate::FStoreRefCount::WeakRelease()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238627)

<a id="sym-1250710"></a>

## FixedTagPrivate::FStoreRefCount::Pin

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 88 · prototype

```
TRefCountPtr<const FStore> FixedTagPrivate::FStoreRefCount::Pin()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238628)

<a id="sym-1250711"></a>

## FixedTagPrivate::FStore::AllocateMemoryForView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 114 · prototype

```
void * FixedTagPrivate::FStore::AllocateMemoryForView(SIZE_T NumBytes,SIZE_T AlignmentRequired)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238620)

Комментарий исходника

```
Allocates a pointer from the heap if a view cannot use the memory-mapped data in place.
```

<a id="sym-1250712"></a>

## FixedTagPrivate::FStore::AddRef

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 116 · function

```
void FixedTagPrivate::FStore::AddRef() const
```

Передаёт управление RefCountObject->StrongAddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает RefCountObject->StrongAddRef()
```

<a id="sym-1250713"></a>

## FixedTagPrivate::FStore::Release

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 121 · function

```
void FixedTagPrivate::FStore::Release() const
```

Передаёт управление RefCountObject->StrongRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает RefCountObject->StrongRelease()
```

<a id="sym-1250714"></a>

## FixedTagPrivate::FStore::GetAnsiString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 126 · function

```
const ANSICHAR * FixedTagPrivate::FStore::GetAnsiString(uint32 Idx) const
```

AST · строки 126–126

```
126 Возвращает &AnsiStrings[AnsiStringOffsets[Idx]]
```

<a id="sym-1250715"></a>

## FixedTagPrivate::FStore::GetWideString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 127 · function

```
const WIDECHAR * FixedTagPrivate::FStore::GetWideString(uint32 Idx) const
```

AST · строки 127–127

```
127 Возвращает &WideStrings[WideStringOffsets[Idx]]
```

<a id="sym-1250716"></a>

## FixedTagPrivate::FStore::FStore

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 134 · prototype

```
FixedTagPrivate::FStore::FStore(uint32 InIndex)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238621)

<a id="sym-1250717"></a>

## FixedTagPrivate::FStore::~FStore

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 135 · prototype

```
FixedTagPrivate::FStore::~FStore()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238622)

<a id="sym-1250718"></a>

## FixedTagPrivate::FPartialMapHandle::MakeFullHandle

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 159 · prototype

```
FMapHandle FixedTagPrivate::FPartialMapHandle::MakeFullHandle(uint32 StoreIndex) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238605)

<a id="sym-1250719"></a>

## FixedTagPrivate::FPartialMapHandle::ToInt

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 160 · prototype

```
uint64 FixedTagPrivate::FPartialMapHandle::ToInt() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238603)

<a id="sym-1250720"></a>

## FixedTagPrivate::FPartialMapHandle::FromInt

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 161 · prototype

```
FPartialMapHandle FixedTagPrivate::FPartialMapHandle::FromInt(uint64 Int)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238604)

<a id="sym-1250721"></a>

## FixedTagPrivate::HashCaseSensitive

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 181 · prototype

```
uint32 FixedTagPrivate::HashCaseSensitive(const TCHAR * Str,int32 Len)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238548)

<a id="sym-1250722"></a>

## FixedTagPrivate::HashCaseSensitive

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 182 · prototype

```
uint32 FixedTagPrivate::HashCaseSensitive(const UTF8CHAR * Str,int32 Len)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238549)

<a id="sym-1250723"></a>

## FixedTagPrivate::HashCombineQuick

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 183 · prototype

```
uint32 FixedTagPrivate::HashCombineQuick(uint32 A,uint32 B)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238550)

<a id="sym-1250724"></a>

## FixedTagPrivate::HashCombineQuick

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 184 · prototype

```
uint32 FixedTagPrivate::HashCombineQuick(uint32 A,uint32 B,uint32 C)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238551)

<a id="sym-1250725"></a>

## FixedTagPrivate::FStoreBuilder::FStoreBuilder

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 190 · function

```
FixedTagPrivate::FStoreBuilder::FStoreBuilder(const FOptions & InOptions)
```

AST · строки 190–190

```
190 Инициализирует — : Options(InOptions)
190 Пустое тело функции.
```

<a id="sym-1250726"></a>

## FixedTagPrivate::FStoreBuilder::FStoreBuilder

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 191 · function

```
FixedTagPrivate::FStoreBuilder::FStoreBuilder(FOptions && InOptions)
```

AST · строки 191–191

```
191 Инициализирует — : Options(MoveTemp(InOptions))
191 Пустое тело функции.
```

<a id="sym-1250727"></a>

## FixedTagPrivate::FStoreBuilder::AddTagMap

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 193 · prototype

```
FPartialMapHandle FixedTagPrivate::FStoreBuilder::AddTagMap(const FAssetDataTagMapSharedView & Map)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238606)

<a id="sym-1250728"></a>

## FixedTagPrivate::FStoreBuilder::Finalize

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 196 · prototype

```
FStoreData FixedTagPrivate::FStoreBuilder::Finalize()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238614)

Комментарий исходника

```
Call once after all tag maps have been added
```

<a id="sym-1250729"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetSetKey

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 204 · function

```
const KeyType & FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetSetKey(const TPair<KeyType,ValueType> & Element)
```

Границы Ctags · строки 204–207

```
206 Возвращает Element.Key
```

<a id="sym-1250730"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 209 · function

```
bool FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1250731"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 213 · function

```
bool FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches(const FUtf8String & A,const FUtf8String & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–216

```
215 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-1250732"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 217 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash(const FString & Key)
```

AST · строки 217–220

```
219 Возвращает HashCaseSensitive(GetData(Key), Key.Len())
```

<a id="sym-1250733"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 221 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash(const FUtf8String & Key)
```

AST · строки 221–224

```
223 Возвращает HashCaseSensitive(GetData(Key), Key.Len())
```

<a id="sym-1250734"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 226 · function

```
bool FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches(FNameEntryId A,FNameEntryId B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 226–229

```
228 Возвращает A == B
```

<a id="sym-1250735"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 230 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash(FNameEntryId Key)
```

Возвращает результат GetTypeHash с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–233

```
232 Возвращает GetTypeHash(Key)
```

<a id="sym-1250736"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 235 · function

```
bool FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches(FName A,FName B)
```

AST · строки 235–238

```
237 Возвращает (A.GetDisplayIndex() == B.GetDisplayIndex()) & (A.GetNumber() == B.GetNumber())
```

<a id="sym-1250737"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 239 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash(FName Key)
```

AST · строки 239–242

```
241 Возвращает HashCombineQuick(GetTypeHash(Key.GetDisplayIndex()), Key.GetNumber())
```

<a id="sym-1250738"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 244 · function

```
bool FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches(const FNumberlessExportPath & A,const FNumberlessExportPath & B)
```

AST · строки 244–247

```
246 Возвращает Matches(A.ClassPackage, B.ClassPackage) & Matches(A.ClassObject, B.ClassObject) & Matches(A.Package, B.Package) & Matches(A.Object, B.Object)
```

<a id="sym-1250739"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 248 · function

```
bool FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches(const FAssetRegistryExportPath & A,const FAssetRegistryExportPath & B)
```

AST · строки 248–251

```
250 Возвращает Matches(A.ClassPath.GetPackageName(), B.ClassPath.GetPackageName()) & Matches(A.ClassPath.GetAssetName(), B.ClassPath.GetAssetName()) & Matches(A.Package, B.Package) & Matches(A.Object, B.Object)
```

<a id="sym-1250740"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 253 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash(const FNumberlessExportPath & Key)
```

AST · строки 253–256

```
255 Возвращает HashCombineQuick(HashCombineQuick(GetKeyHash(Key.ClassPackage), GetKeyHash(Key.ClassObject)), GetKeyHash(Key.Package), GetKeyHash(Key.Object))
```

<a id="sym-1250741"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 257 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash(const FAssetRegistryExportPath & Key)
```

AST · строки 257–260

```
259 Возвращает HashCombineQuick(HashCombineQuick(GetKeyHash(Key.ClassPath.GetPackageName()), GetKeyHash(Key.ClassPath.GetAssetName())), GetKeyHash(Key.Package), GetKeyHash(Key.Object))
```

<a id="sym-1250742"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 262 · function

```
bool FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::Matches(const FMarshalledText & A,const FMarshalledText & B)
```

AST · строки 262–265

```
264 Возвращает Matches(A.GetAsComplexString(), B.GetAsComplexString())
```

<a id="sym-1250743"></a>

## FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 267 · function

```
uint32 FixedTagPrivate::FStoreBuilder::FCaseSensitiveFuncs::GetKeyHash(const FMarshalledText & Key)
```

AST · строки 267–270

```
269 Возвращает GetKeyHash(Key.GetAsComplexString())
```

<a id="sym-1250744"></a>

## FixedTagPrivate::FStoreBuilder::FStringIndexer::Index

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 279 · prototype

```
uint32 FixedTagPrivate::FStoreBuilder::FStringIndexer::Index(FString && String)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238616)

<a id="sym-1250745"></a>

## FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsAnsi

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 281 · prototype

```
TArray<ANSICHAR> FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsAnsi() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238610)

<a id="sym-1250746"></a>

## FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsWide

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 282 · prototype

```
TArray<WIDECHAR> FixedTagPrivate::FStoreBuilder::FStringIndexer::FlattenAsWide() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238611)

<a id="sym-1250747"></a>

## FixedTagPrivate::FStoreBuilder::IndexValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 299 · prototype

```
FValueId FixedTagPrivate::FStoreBuilder::IndexValue(FName Key,FAssetTagValueRef Value)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238617)

<a id="sym-1250748"></a>

## FixedTagPrivate::SaveStore

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 304 · prototype

```
void FixedTagPrivate::SaveStore(const FStoreData & Store,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238693)

<a id="sym-1250749"></a>

## FixedTagPrivate::LoadStore

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 305 · prototype

```
TRefCountPtr<const FStore> FixedTagPrivate::LoadStore(FArchive & Ar,FAssetRegistryVersion::Type Version=FAssetRegistryVersion::LatestVersion,TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> InBackingFile=nullptr)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238694)

<a id="sym-1250750"></a>

## FixedTagPrivate::SkipBytesStore

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 307 · prototype

```
void FixedTagPrivate::SkipBytesStore(FArchive & Ar,FAssetRegistryVersion::Type Version=FAssetRegistryVersion::LatestVersion)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238695)

Комментарий исходника

```
Advance the offset of Ar to skip over the bytes for an FStore that starts at its current offset.
```

<a id="sym-1250751"></a>

## FixedTagPrivate::FAsyncStoreLoader::FAsyncStoreLoader

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 318 · prototype

```
FixedTagPrivate::FAsyncStoreLoader::FAsyncStoreLoader()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238696)

<a id="sym-1250752"></a>

## FixedTagPrivate::FAsyncStoreLoader::ReadInitialDataAndKickLoad

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 325 · prototype

```
TFuture<void> FixedTagPrivate::FAsyncStoreLoader::ReadInitialDataAndKickLoad(FArchive & Ar,uint32 MaxWorkerTasks,FAssetRegistryVersion::Type HeaderVersion)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238697)

Комментарий исходника

```
1) Read initial data and kick expensive tag value creation task

Won't load FNames to allow concurrent name batch loading

@return handle to step 3
```

<a id="sym-1250753"></a>

## FixedTagPrivate::FAsyncStoreLoader::LoadFinalData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 330 · prototype

```
TRefCountPtr<const FStore> FixedTagPrivate::FAsyncStoreLoader::LoadFinalData(FArchive & Ar,FAssetRegistryVersion::Type HeaderVersion)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238699)

Комментарий исходника

```
2) Read remaining data, including FNames

@return indexed store, usable for FPartialMapHandle::MakeFullHandle()
```

<a id="sym-1250754"></a>

## FixedTagPrivate::FAsyncStoreLoader::SetStoreBackingFile

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 333 · function

```
void FixedTagPrivate::FAsyncStoreLoader::SetStoreBackingFile(TSharedPtr<UE::AssetRegistry::FMemoryMappedFile> InBackingFile)
```

AST · строки 333–343

```
335 Ветка препроцессора — #if WITH_EDITOR
336   Записывает в Store->BackingFile значение MoveTemp(InBackingFile)
337   Ветка препроцессора — #else
338     Если (InBackingFile)
340       Вызывает UE_LOGF(LogAssetData, Error, "Reading asset registry from a memory mapped file is not supported in a non-editor binary.")
```

<a id="sym-1250755"></a>

## FixedTagPrivate::InitializeFromBuilder

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataTagMapSerializationDetails.h, строка 351 · prototype

```
TRefCountPtr<const FStore> FixedTagPrivate::InitializeFromBuilder(FStoreBuilder & InBuilder)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238700)

Комментарий исходника

```
Initializes a managed FStore from an unfinalized builder.
```

<a id="sym-1250756"></a>

## FAssetDataToken::FPrivateToken::FPrivateToken

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 14 · prototype

```
FAssetDataToken::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250757"></a>

## FAssetDataToken::Create

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 17 · prototype

```
TSharedRef<FAssetDataToken> FAssetDataToken::Create(const FAssetData & AssetData,const FText & InLabelOverride=FText ())
```

[Разбор связанной реализации](symbols-1239.md#sym-1238741)

Комментарий исходника

```
Factory method, tokens can only be constructed as shared refs
```

<a id="sym-1250758"></a>

## FAssetDataToken::FAssetDataToken

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 20 · prototype

```
FAssetDataToken::FAssetDataToken(FPrivateToken,const FAssetData & InAssetData,const FText & InLabelOverride)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238742)

Комментарий исходника

```
Private constructor (via FPrivateToken argument)
```

<a id="sym-1250759"></a>

## FAssetDataToken::GetType

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 23 · function

```
EMessageToken::Type FAssetDataToken::GetType() const
```

AST · строки 23–26

```
25 Возвращает EMessageToken::AssetData
```

<a id="sym-1250760"></a>

## FAssetDataToken::GetOnMessageTokenActivated

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 28 · prototype

```
const FOnMessageTokenActivated & FAssetDataToken::GetOnMessageTokenActivated() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238743)

<a id="sym-1250761"></a>

## FAssetDataToken::GetAssetData

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 31 · function

```
const FAssetData & FAssetDataToken::GetAssetData() const
```

Границы Ctags · строки 31–34

```
33 Возвращает AssetData
```

<a id="sym-1250762"></a>

## FAssetDataToken::DefaultOnMessageTokenActivated

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 37 · function

```
FOnMessageTokenActivated & FAssetDataToken::DefaultOnMessageTokenActivated()
```

Границы Ctags · строки 37–40

```
39 Возвращает DefaultMessageTokenActivated
```

<a id="sym-1250763"></a>

## FAssetDataToken::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 43 · prototype

```
FAssetDataToken::DECLARE_DELEGATE_RetVal_TwoParams(FText,FOnGetDisplayName,const FAssetData &,bool)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (FText,FOnGetDisplayName,const FAssetData &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1250764"></a>

## FAssetDataToken::DefaultOnGetAssetDisplayName

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetDataToken.h, строка 44 · function

```
FOnGetDisplayName & FAssetDataToken::DefaultOnGetAssetDisplayName()
```

Границы Ctags · строки 44–47

```
46 Возвращает DefaultGetAssetDisplayName
```

<a id="sym-1250765"></a>

## FAssetIdentifier::FAssetIdentifier

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 23 · function

```
FAssetIdentifier::FAssetIdentifier(FName InPackageName,FName InObjectName=FName (),FName InValueName=FName ())
```

AST · строки 23–25

```
24 Инициализирует — : PackageName(InPackageName), PrimaryAssetType(), ObjectName(InObjectName), ValueName(InValueName)
25 Пустое тело функции.
```

<a id="sym-1250766"></a>

## FAssetIdentifier::FAssetIdentifier

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 28 · function

```
FAssetIdentifier::FAssetIdentifier(const FPrimaryAssetId & PrimaryAssetId,FName InValueName=FName ())
```

AST · строки 28–30

```
29 Инициализирует — : PackageName(), PrimaryAssetType(PrimaryAssetId.PrimaryAssetType), ObjectName(PrimaryAssetId.PrimaryAssetName), ValueName(InValueName)
30 Пустое тело функции.
```

<a id="sym-1250767"></a>

## FAssetIdentifier::FAssetIdentifier

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 32 · prototype

```
FAssetIdentifier::FAssetIdentifier(UObject * SourceObject,FName InValueName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238518)

<a id="sym-1250768"></a>

## FAssetIdentifier::FAssetIdentifier

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 34 · function

```
FAssetIdentifier::FAssetIdentifier()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1250769"></a>

## FAssetIdentifier::GetPrimaryAssetId

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 37 · function

```
FPrimaryAssetId FAssetIdentifier::GetPrimaryAssetId() const
```

AST · строки 37–44

```
39 Если (PrimaryAssetType.IsValid())
41   Возвращает FPrimaryAssetId(PrimaryAssetType, ObjectName)
43 Возвращает FPrimaryAssetId()
```

<a id="sym-1250770"></a>

## FAssetIdentifier::IsPackage

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 47 · function

```
bool FAssetIdentifier::IsPackage() const
```

AST · строки 47–50

```
49 Возвращает PackageName != NAME_None && !IsObject() && !IsValue()
```

<a id="sym-1250771"></a>

## FAssetIdentifier::IsObject

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 53 · function

```
bool FAssetIdentifier::IsObject() const
```

AST · строки 53–56

```
55 Возвращает ObjectName != NAME_None && !IsValue()
```

<a id="sym-1250772"></a>

## FAssetIdentifier::IsValue

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 59 · function

```
bool FAssetIdentifier::IsValue() const
```

Результат определяет оператор != для левого операнда ValueName и правого операнда NAME_None.

AST · строки 59–62

```
61 Возвращает ValueName != NAME_None
```

<a id="sym-1250773"></a>

## FAssetIdentifier::IsValid

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 65 · function

```
bool FAssetIdentifier::IsValid() const
```

AST · строки 65–68

```
67 Возвращает PackageName != NAME_None || GetPrimaryAssetId().IsValid()
```

<a id="sym-1250774"></a>

## FAssetIdentifier::ToString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 71 · function

```
FString FAssetIdentifier::ToString() const
```

AST · строки 71–76

```
73 Объявляет — TStringBuilder<256> Builder;
74 Вызывает AppendString(Builder)
75 Возвращает FString::ConstructFromPtrSize(Builder.GetData(), Builder.Len())
```

<a id="sym-1250775"></a>

## FAssetIdentifier::AppendString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 79 · function

```
void FAssetIdentifier::AppendString(FStringBuilderBase & Builder) const
```

AST · строки 79–99

```
81 Если (PrimaryAssetType.IsValid())
83   Вызывает GetPrimaryAssetId().AppendString(Builder)
85 Иначе
87   Вызывает PackageName.AppendString(Builder)
88   Если (ObjectName != NAME_None)
90     Вызывает Builder.Append(TEXT("."))
91     Вызывает ObjectName.AppendString(Builder)
94 Если (ValueName != NAME_None)
96   Вызывает Builder.Append(TEXT("::"))
97   Вызывает ValueName.AppendString(Builder)
```

<a id="sym-1250776"></a>

## FAssetIdentifier::FromString

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 102 · function

```
FAssetIdentifier FAssetIdentifier::FromString(const FString & String)
```

AST · строки 102–127

```
105 Объявляет — FString PackageString;
106 Объявляет — FString ObjectString;
107 Объявляет — FString ValueString;
110 Если (!String.Split(TEXT("::"), &PackageString, &ValueString))
112   Записывает в PackageString значение String
116 Объявляет — FPrimaryAssetId PrimaryId = FPrimaryAssetId::FromString(PackageString);
118 Если (PrimaryId.IsValid())
120   Возвращает FAssetIdentifier(PrimaryId, *ValueString)
124 Вызывает FString(PackageString).Split(TEXT("."), &PackageString, &ObjectString)
126 Возвращает FAssetIdentifier(*PackageString, *ObjectString, *ValueString)
```

<a id="sym-1250777"></a>

## operator ==

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 129 · function

```
bool operator ==(const FAssetIdentifier & A,const FAssetIdentifier & B)
```

AST · строки 129–133

```
131 Возвращает A.PackageName == B.PackageName && A.PrimaryAssetType == B.PrimaryAssetType && A.ObjectName == B.ObjectName && A.ValueName == B.ValueName
```

<a id="sym-1250778"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 135 · function

```
uint32 GetTypeHash(const FAssetIdentifier & Key)
```

AST · строки 135–150

```
137 Объявляет — uint32 Hash = 0;
140 Если (Key.ObjectName.IsNone() && Key.ValueName.IsNone())
142   Возвращает GetTypeHash(Key.PackageName)
145 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.PackageName))
146 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.PrimaryAssetType))
147 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ObjectName))
148 Записывает в Hash значение HashCombine(Hash, GetTypeHash(Key.ValueName))
149 Возвращает Hash
```

<a id="sym-1250779"></a>

## operator <<

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 153 · function

```
FArchive & operator <<(FArchive & Ar,FAssetIdentifier & AssetIdentifier)
```

Границы Ctags · строки 153–192

```
156 Объявляет — uint8 FieldBits = 0;
158 Если (Ar.IsSaving())
160   Обновляет FieldBits операцией |= с (AssetIdentifier.PackageName != NAME_None) << 0
161   Обновляет FieldBits операцией |= с (AssetIdentifier.PrimaryAssetType.IsValid()) << 1
162   Обновляет FieldBits операцией |= с (AssetIdentifier.ObjectName != NAME_None) << 2
163   Обновляет FieldBits операцией |= с (AssetIdentifier.ValueName != NAME_None) << 3
166 Операция — Ar << FieldBits
168 Если (FieldBits & (1 << 0))
170   Операция — Ar << AssetIdentifier.PackageName
172 Если (FieldBits & (1 << 1))
174   Объявляет — FName TypeName = AssetIdentifier.PrimaryAssetType.GetName();
175   Операция — Ar << TypeName
177   Если (Ar.IsLoading())
179     Записывает в AssetIdentifier.PrimaryAssetType значение TypeName
182 Если (FieldBits & (1 << 2))
184   Операция — Ar << AssetIdentifier.ObjectName
186 Если (FieldBits & (1 << 3))
188   Операция — Ar << AssetIdentifier.ValueName
191 Возвращает Ar
```

<a id="sym-1250780"></a>

## FAssetIdentifier::LexicalLess

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 194 · function

```
bool FAssetIdentifier::LexicalLess(const FAssetIdentifier & Other) const
```

AST · строки 194–209

```
196 Если (PrimaryAssetType != Other.PrimaryAssetType)
198   Возвращает PrimaryAssetType.LexicalLess(Other.PrimaryAssetType)
200 Если (PackageName != Other.PackageName)
202   Возвращает PackageName.LexicalLess(Other.PackageName)
204 Если (ObjectName != Other.ObjectName)
206   Возвращает ObjectName.LexicalLess(Other.ObjectName)
208 Возвращает ValueName.LexicalLess(Other.ValueName)
```

<a id="sym-1250781"></a>

## FAssetIdentifier::FastLess

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 211 · function

```
bool FAssetIdentifier::FastLess(const FAssetIdentifier & Other) const
```

AST · строки 211–226

```
213 Если (PrimaryAssetType != Other.PrimaryAssetType)
215   Возвращает PrimaryAssetType.FastLess(Other.PrimaryAssetType)
217 Если (PackageName != Other.PackageName)
219   Возвращает PackageName.FastLess(Other.PackageName)
221 Если (ObjectName != Other.ObjectName)
223   Возвращает ObjectName.FastLess(Other.ObjectName)
225 Возвращает ValueName.FastLess(Other.ValueName)
```

<a id="sym-1250782"></a>

## FAssetIdentifier::WriteCompactBinary

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 228 · prototype

```
void FAssetIdentifier::WriteCompactBinary(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238450)

<a id="sym-1250783"></a>

## operator <<

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetIdentifier.h, строка 230 · function

```
FCbWriter & operator <<(FCbWriter & Writer,const FAssetIdentifier & Identifier)
```

Границы Ctags · строки 230–235

```
233 Вызывает Identifier.WriteCompactBinary(Writer)
234 Возвращает Writer
```

<a id="sym-1250784"></a>

## UE::AssetRegistry::FMemoryMappedFile::FMemoryMappedFile

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistrySerializationDetails.h, строка 17 · prototype

```
UE::AssetRegistry::FMemoryMappedFile::FMemoryMappedFile()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250785"></a>

## UE::AssetRegistry::FMemoryMappedFile::FMemoryMappedFile

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistrySerializationDetails.h, строка 18 · prototype

```
UE::AssetRegistry::FMemoryMappedFile::FMemoryMappedFile(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238731)

<a id="sym-1250786"></a>

## UE::AssetRegistry::FMemoryMappedFile::GetWholeFileView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistrySerializationDetails.h, строка 20 · function

```
FMemoryView UE::AssetRegistry::FMemoryMappedFile::GetWholeFileView() const
```

Возвращает результат GetView с аргументами 0, MAX_int64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает GetView(0, MAX_int64)
```

<a id="sym-1250787"></a>

## UE::AssetRegistry::FMemoryMappedFile::GetView

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistrySerializationDetails.h, строка 26 · prototype

```
FMemoryView UE::AssetRegistry::FMemoryMappedFile::GetView(uint64 Start,uint64 Length) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238732)

Комментарий исходника

```
Provides a new View, allocating it if it doesn't exist.
```

<a id="sym-1250788"></a>

## UE::AssetRegistry::AlignPosInArchive

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistrySerializationDetails.h, строка 47 · prototype

```
void UE::AssetRegistry::AlignPosInArchive(FArchive & Archive)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238521)

Комментарий исходника

```
When saving, saves extra memory to make sure the following data is aligned. When loading, seeks over that many bytes (does not load them).
```

<a id="sym-1250789"></a>

## UE::AssetRegistry::IsPosInArchiveAligned

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistrySerializationDetails.h, строка 50 · function

```
bool UE::AssetRegistry::IsPosInArchiveAligned(FArchive & Archive)
```

AST · строки 50–53

```
52 Возвращает IsAligned(Archive.Tell(), AlignmentForMemoryMappedArchive)
```

<a id="sym-1250790"></a>

## FixedTagPrivate::FWeakStorePtr::FWeakStorePtr

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 22 · prototype

```
FixedTagPrivate::FWeakStorePtr::FWeakStorePtr()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250791"></a>

## FixedTagPrivate::FWeakStorePtr::FWeakStorePtr

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 23 · prototype

```
FixedTagPrivate::FWeakStorePtr::FWeakStorePtr(const TRefCountPtr<const FStore> & Store)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238629)

<a id="sym-1250792"></a>

## FixedTagPrivate::FWeakStorePtr::FWeakStorePtr

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 24 · prototype

```
FixedTagPrivate::FWeakStorePtr::FWeakStorePtr(const FWeakStorePtr & Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238630)

<a id="sym-1250793"></a>

## FixedTagPrivate::FWeakStorePtr::FWeakStorePtr

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 25 · prototype

```
FixedTagPrivate::FWeakStorePtr::FWeakStorePtr(FWeakStorePtr && Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238631)

<a id="sym-1250794"></a>

## FixedTagPrivate::FWeakStorePtr::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 26 · prototype

```
FWeakStorePtr & FixedTagPrivate::FWeakStorePtr::operator =(const FWeakStorePtr & Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238632)

<a id="sym-1250795"></a>

## FixedTagPrivate::FWeakStorePtr::operator =

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 27 · prototype

```
FWeakStorePtr & FixedTagPrivate::FWeakStorePtr::operator =(FWeakStorePtr && Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238633)

<a id="sym-1250796"></a>

## FixedTagPrivate::FWeakStorePtr::~FWeakStorePtr

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 28 · prototype

```
FixedTagPrivate::FWeakStorePtr::~FWeakStorePtr()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238634)

<a id="sym-1250797"></a>

## FixedTagPrivate::FWeakStorePtr::Pin

Source/Runtime/CoreUObject/Public/AssetRegistry/AssetRegistryStateSerialization.h, строка 30 · prototype

```
TRefCountPtr<const FStore> FixedTagPrivate::FWeakStorePtr::Pin() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238635)

<a id="sym-1250798"></a>

## FCookTagList::FCookTagList

Source/Runtime/CoreUObject/Public/AssetRegistry/CookTagList.h, строка 37 · function

```
FCookTagList::FCookTagList(UPackage * InPackage)
```

AST · строки 37–37

```
37 Инициализирует — : Package(InPackage)
37 Пустое тело функции.
```

<a id="sym-1250799"></a>

## FCookTagList::Add

Source/Runtime/CoreUObject/Public/AssetRegistry/CookTagList.h, строка 47 · function

```
void FCookTagList::Add(UObject * InObject,FName InTagName,FString && InTagValue)
```

AST · строки 47–59

```
49 Если (!Package || !InObject || !ensure(InObject->GetOutermost() == Package))
51   Завершает вызов без значения
54 Если (InObject->IsAsset())
56   Объявляет — TArray<FTagNameValuePair>& ObjectTags = ObjectToTags.FindOrAdd(InObject);
57   Вызывает ObjectTags.Add(FTagNameValuePair(InTagName, InTagValue))
```

<a id="sym-1250800"></a>

## FCookTagList::Reset

Source/Runtime/CoreUObject/Public/AssetRegistry/CookTagList.h, строка 61 · function

```
void FCookTagList::Reset()
```

Передаёт управление ObjectToTags.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает ObjectToTags.Reset()
```

<a id="sym-1250801"></a>

## FBlueprintExceptionInfo::FBlueprintExceptionInfo

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintExceptionInfo.h, строка 29 · function

```
FBlueprintExceptionInfo::FBlueprintExceptionInfo(EBlueprintExceptionType::Type InEventType)
```

AST · строки 29–32

```
30 Инициализирует — : EventType(InEventType)
31 Пустое тело функции.
```

<a id="sym-1250802"></a>

## FBlueprintExceptionInfo::FBlueprintExceptionInfo

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintExceptionInfo.h, строка 34 · function

```
FBlueprintExceptionInfo::FBlueprintExceptionInfo(EBlueprintExceptionType::Type InEventType,const FText & InDescription)
```

AST · строки 34–38

```
35 Инициализирует — : EventType(InEventType) , Description(InDescription)
37 Пустое тело функции.
```

<a id="sym-1250803"></a>

## FBlueprintExceptionInfo::GetType

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintExceptionInfo.h, строка 40 · function

```
EBlueprintExceptionType::Type FBlueprintExceptionInfo::GetType() const
```

AST · строки 40–43

```
42 Возвращает EventType
```

<a id="sym-1250804"></a>

## FBlueprintExceptionInfo::GetDescription

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintExceptionInfo.h, строка 45 · function

```
const FText & FBlueprintExceptionInfo::GetDescription() const
```

Границы Ctags · строки 45–52

```
47 Если (!Description.IsSet())
49   Записывает в Description значение FText()
51 Возвращает Description.GetValue()
```

<a id="sym-1250805"></a>

## FBlueprintWarningDeclaration::FBlueprintWarningDeclaration

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 65 · function

```
FBlueprintWarningDeclaration::FBlueprintWarningDeclaration(FName InWarningIdentifier,FText InWarningDescription)
```

AST · строки 65–69

```
66 Инициализирует — : WarningIdentifier(InWarningIdentifier) , WarningDescription( InWarningDescription )
68 Пустое тело функции.
```

<a id="sym-1250806"></a>

## FBlueprintSupport::DuplicateAllFields

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 93 · prototype

```
void FBlueprintSupport::DuplicateAllFields(class UStruct * StructToDuplicate,class FDuplicateDataWriter & Writer)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238745)

Комментарий исходника

```
Defined in BlueprintSupport.cpp
Duplicates all fields of a struct in depth-first order. It makes sure that everything contained
in a class is duplicated before the struct itself, as well as all function parameters before the
function itself.

@param	StructToDuplicate			Instance of the struct that is about to be duplicated
@param	Writer						duplicate writer instance to write the duplicated data to
```

<a id="sym-1250807"></a>

## FBlueprintSupport::UseDeferredDependencyLoading

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 99 · prototype

```
bool FBlueprintSupport::UseDeferredDependencyLoading()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238746)

Комментарий исходника

```
A series of query functions that we can use to easily gate-off/disable 
aspects of the deferred loading (mostly for testing purposes).
```

<a id="sym-1250808"></a>

## FBlueprintSupport::IsDeferredExportCreationDisabled

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 100 · prototype

```
bool FBlueprintSupport::IsDeferredExportCreationDisabled()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238747)

<a id="sym-1250809"></a>

## FBlueprintSupport::IsDeferredCDOInitializationDisabled

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 101 · prototype

```
bool FBlueprintSupport::IsDeferredCDOInitializationDisabled()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238748)

<a id="sym-1250810"></a>

## FBlueprintSupport::FlushReinstancingQueue

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 104 · prototype

```
void FBlueprintSupport::FlushReinstancingQueue()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238749)

Комментарий исходника

```
Checks for any old instances and reinstances them:
```

<a id="sym-1250811"></a>

## FBlueprintSupport::FlushCompilationQueue

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 106 · prototype

```
void FBlueprintSupport::FlushCompilationQueue(FUObjectSerializeContext * InLoadContext=nullptr)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238750)

Комментарий исходника

```
Flushes all queued compilation requests
```

<a id="sym-1250812"></a>

## FBlueprintSupport::SetFlushReinstancingQueueFPtr

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 107 · prototype

```
void FBlueprintSupport::SetFlushReinstancingQueueFPtr(FFlushReinstancingQueueFPtr Ptr)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238752)

<a id="sym-1250813"></a>

## FBlueprintSupport::SetFlushCompilationQueueFPtr

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 108 · prototype

```
void FBlueprintSupport::SetFlushCompilationQueueFPtr(FFlushCompilationQueueFPtr Ptr)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238753)

<a id="sym-1250814"></a>

## FBlueprintSupport::ReparentHierarchies

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 110 · prototype

```
void FBlueprintSupport::ReparentHierarchies(const TMap<UClass *,UClass * > & OldClassToNewClass)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238751)

<a id="sym-1250815"></a>

## FBlueprintSupport::SetClassReparentingFPtr

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 111 · prototype

```
void FBlueprintSupport::SetClassReparentingFPtr(FClassReparentingFPtr Ptr)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238754)

<a id="sym-1250816"></a>

## FBlueprintSupport::IsDeferredDependencyPlaceholder

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 114 · prototype

```
bool FBlueprintSupport::IsDeferredDependencyPlaceholder(const UObject * LoadedObj)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238755)

Комментарий исходника

```
Tells if the specified object is one of the many flavors of FLinkerPlaceholderBase that we have.
```

<a id="sym-1250817"></a>

## FBlueprintSupport::RegisterDeferredDependenciesInStruct

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 118 · prototype

```
void FBlueprintSupport::RegisterDeferredDependenciesInStruct(const UStruct * Struct,void * StructData)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238756)

Комментарий исходника

```
Registers any object properties in this struct with the deferred dependency system
```

<a id="sym-1250818"></a>

## FBlueprintSupport::RepairDeferredDependenciesInObject

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 122 · prototype

```
void FBlueprintSupport::RepairDeferredDependenciesInObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238757)

Комментарий исходника

```
Repair function to scan for any deferred dependency placeholders and attempt to resolve them in-place with real assets
```

<a id="sym-1250819"></a>

## FBlueprintSupport::IsInBlueprintPackage

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 125 · prototype

```
bool FBlueprintSupport::IsInBlueprintPackage(UObject * LoadedObj)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238758)

Комментарий исходника

```
Not a particularly fast function. Mostly intended for validation in debug builds.
```

<a id="sym-1250820"></a>

## FBlueprintSupport::RegisterBlueprintWarning

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 127 · prototype

```
void FBlueprintSupport::RegisterBlueprintWarning(const FBlueprintWarningDeclaration & Warning)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238760)

<a id="sym-1250821"></a>

## FBlueprintSupport::GetBlueprintWarnings

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 128 · prototype

```
const TArray<FBlueprintWarningDeclaration> & FBlueprintSupport::GetBlueprintWarnings()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238761)

<a id="sym-1250822"></a>

## FBlueprintSupport::UpdateWarningBehavior

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 129 · prototype

```
void FBlueprintSupport::UpdateWarningBehavior(const TArray<FName> & WarningIdentifiersToTreatAsError,const TArray<FName> & WarningIdentifiersToSuppress)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238762)

<a id="sym-1250823"></a>

## FBlueprintSupport::ShouldTreatWarningAsError

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 130 · prototype

```
bool FBlueprintSupport::ShouldTreatWarningAsError(FName WarningIdentifier)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238763)

<a id="sym-1250824"></a>

## FBlueprintSupport::ShouldSuppressWarning

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 131 · prototype

```
bool FBlueprintSupport::ShouldSuppressWarning(FName WarningIdentifier)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238764)

<a id="sym-1250825"></a>

## FBlueprintSupport::IsClassPlaceholder

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 133 · prototype

```
bool FBlueprintSupport::IsClassPlaceholder(const UClass * Class)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238765)

<a id="sym-1250826"></a>

## FBlueprintSupport::ValidateNoRefsToOutOfDateClasses

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 137 · prototype

```
void FBlueprintSupport::ValidateNoRefsToOutOfDateClasses()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238766)

Комментарий исходника

```
Function that walks the object graph, ensuring that there are no references to TRASH or REINST classes:
```

<a id="sym-1250827"></a>

## FBlueprintSupport::ValidateNoExternalRefsToSkeletons

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 140 · prototype

```
void FBlueprintSupport::ValidateNoExternalRefsToSkeletons()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238768)

Комментарий исходника

```
Function that walks the object graph, ensuring that there are no references to SKEL classes:
```

<a id="sym-1250828"></a>

## FScopedPlaceholderRawContainerTracker::FScopedPlaceholderRawContainerTracker

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 152 · prototype

```
FScopedPlaceholderRawContainerTracker::FScopedPlaceholderRawContainerTracker(void * InData)
```

[Разбор связанной реализации](symbols-1245.md#sym-1244334)

<a id="sym-1250829"></a>

## FScopedPlaceholderRawContainerTracker::~FScopedPlaceholderRawContainerTracker

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 153 · prototype

```
FScopedPlaceholderRawContainerTracker::~FScopedPlaceholderRawContainerTracker()
```

[Разбор связанной реализации](symbols-1245.md#sym-1244335)

<a id="sym-1250830"></a>

## FScopedClassDependencyGather::FScopedClassDependencyGather

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 171 · prototype

```
FScopedClassDependencyGather::FScopedClassDependencyGather(UClass * ClassToGather,FUObjectSerializeContext * InLoadContext)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238772)

<a id="sym-1250831"></a>

## FScopedClassDependencyGather::~FScopedClassDependencyGather

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 172 · prototype

```
FScopedClassDependencyGather::~FScopedClassDependencyGather()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238773)

<a id="sym-1250832"></a>

## FScopedClassDependencyGather::GetCachedDependencies

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 181 · prototype

```
TArray<UClass * > const & FScopedClassDependencyGather::GetCachedDependencies()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238775)

Комментарий исходника

```
Post load, some systems would like an easy list of dependencies. This will
retrieve that latest BatchClassDependencies (filled with dependencies from
the last loaded class).

@return The most recent array of tracked dependencies.
```

<a id="sym-1250833"></a>

## FScopedClassDependencyGather::GetAuthoritativeScope

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 186 · prototype

```
FScopedClassDependencyGather * FScopedClassDependencyGather::GetAuthoritativeScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238774)

Комментарий исходника

```
Returns the current authoratitative scope on the stack if one exist.
```

<a id="sym-1250834"></a>

## FScopedClassDependencyGather::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 188 · prototype

```
FScopedClassDependencyGather::DECLARE_TS_MULTICAST_DELEGATE(FOnScopeExit)
```

[Одноимённые определения макроса](macros.md#macro-374)

<a id="sym-1250835"></a>

## FScopedClassDependencyGather::FScopedClassDependencyGather

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 210 · prototype

```
FScopedClassDependencyGather::FScopedClassDependencyGather()
```

Реализация для этой записи пока не установлена.

<a id="sym-1250836"></a>

## FDeferredInitializationTrackerBase::~FDeferredInitializationTrackerBase

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 226 · prototype

```
FDeferredInitializationTrackerBase::~FDeferredInitializationTrackerBase()
```

Явное объявление · строки 226–226

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250837"></a>

## FDeferredInitializationTrackerBase::Add

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 238 · prototype

```
FObjectInitializer * FDeferredInitializationTrackerBase::Add(const UObject * InitDependency,const FObjectInitializer & DeferringInitializer)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238833)

Комментарий исходника

```
Makes a copy of the specified initializer and stores it (mapped under its 
dependency), so that it can instead be executed later via ResolveArchetypeInstances().

@param  InitDependency			The object (usually the initializer's archetype) that this initializer is dependent on. The key 
								you'll pass to ResolveArchetypeInstances() later to run this initializer.
@param  DeferringInitializer		The initializer you want to defer.

@raturn A copy of the specified initializer. This should always succeed (only returns null if InitDependency is null).
```

<a id="sym-1250838"></a>

## FDeferredInitializationTrackerBase::ResolveArchetypeInstances

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 247 · prototype

```
void FDeferredInitializationTrackerBase::ResolveArchetypeInstances(UObject * ArchetypeKey)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238834)

Комментарий исходника

```
Runs all deferred initializers that were dependent on the specified archetype 
(unless they're dependent on another), and runs Preload() on any objects that 
had their Preload() skipped as a result.

@param  ArchetypeKey		The initializer dependency that has been fully loaded/serialized.
```

<a id="sym-1250839"></a>

## FDeferredInitializationTrackerBase::IsInitializationDeferred

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 253 · prototype

```
bool FDeferredInitializationTrackerBase::IsInitializationDeferred(const UObject * Object) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238835)

Комментарий исходника

```
Checks to see if the specified object has had its initialization deferred (meaning a super/archetype
hasn't had FObjectInitializer::PostConstructInit() ran on it yet).
```

<a id="sym-1250840"></a>

## FDeferredInitializationTrackerBase::DeferPreload

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 267 · prototype

```
bool FDeferredInitializationTrackerBase::DeferPreload(UObject * Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238836)

Комментарий исходника

```
Determines if the specified object needs to have its Preload() call deferred 
(this is meant to be called from Preload() itself). If so, this will record the object
and serialize it in later, once it's initializer dependency has been resolved 
(from ResolveArchetypeInstances).

This should be the case for any object that's had its initialization deferred (need 
to initialize before you serialize), and any dependencies (sub-objects, etc.) waiting 
on that object's initialization.

@return True if Object's load/serialization should be skipped (for now).
```

<a id="sym-1250841"></a>

## FDeferredInitializationTrackerBase::IsResolving

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 273 · prototype

```
bool FDeferredInitializationTrackerBase::IsResolving(UObject * ArchetypeInstance) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238837)

Комментарий исходника

```
Used to keep DeferPreload() from re-adding objects while we're in the midst of resolving.
```

<a id="sym-1250842"></a>

## FDeferredInitializationTrackerBase::ResolveDeferredInitialization

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 287 · prototype

```
bool FDeferredInitializationTrackerBase::ResolveDeferredInitialization(UObject * ResolvingObject,UObject * ArchetypeInstance)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238838)

Комментарий исходника

```
Runs the deferred initializer for the specified archetype object if its not dependent 
on other archetypes (like a sub-object that first requires the super's CDO to be constructed, 
and then for its archetype to be serialized).

If the initializer needs to be further deferred, this should re-register under its new dependency.

@param  ResolvingObject		The dependency that has been fully loaded/serialized, that the object's initializer was logged under.
@param  ArchetypeInstance	The object which has had its initializer deferred.

@return True if the initializer was ran, other wise false.
```

<a id="sym-1250843"></a>

## FDeferredInitializationTrackerBase::PreloadDeferredDependents

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 293 · prototype

```
void FDeferredInitializationTrackerBase::PreloadDeferredDependents(UObject * ArchetypeInstance)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238839)

Комментарий исходника

```
Runs through all objects that had their Preload() skipped due to an initializer 
being deferred. Runs serialization on each object.
```

<a id="sym-1250844"></a>

## FDeferredCdoInitializationTracker::DeferPreload

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 318 · prototype

```
bool FDeferredCdoInitializationTracker::DeferPreload(UObject * Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238840)

Комментарий исходника

```
~ FDeferredInitializationTrackerBase interface
```

<a id="sym-1250845"></a>

## FDeferredSubObjInitializationTracker::ResolveDeferredInitialization

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 329 · prototype

```
bool FDeferredSubObjInitializationTracker::ResolveDeferredInitialization(UObject * ResolvingObject,UObject * ArchetypeInstance)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238842)

Комментарий исходника

```
~ FDeferredInitializationTrackerBase interface
```

<a id="sym-1250846"></a>

## FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 347 · prototype

```
FObjectInitializer * FDeferredObjInitializationHelper::DeferObjectInitializerIfNeeded(const FObjectInitializer & DeferringInitializer)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238843)

Комментарий исходника

```
Determines if the specified initializer needs to be deferred (does it have a 
archetype dependency that needs to be serialized first?). If so, the FObjectInitializer will
be copied and stored with the appropriate tracker (CDO vs. sub-object, etc.).

Designed to be called from the FObjectInitializer itself (before it runs initialization).

@return A pointer to the initializer copy (if one was made), null if no deferral was needed.
```

<a id="sym-1250847"></a>

## FDeferredObjInitializationHelper::DeferObjectPreload

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 378 · prototype

```
bool FDeferredObjInitializationHelper::DeferObjectPreload(UObject * Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238846)

Комментарий исходника

```
Determines if the specified object should have its Preload() skipped. If so, this
should cache the sub-object so it can be loaded later, when its dependency is resolved.

Designed to be called from the Preload() itself (before it runs serializes the object).

More info: Because of delta serialization, we require that a parent's CDO be
           fully serialized before its children's CDOs are created. However,
           due to cyclic parent/child dependencies, we have some cases where
           the linker breaks that expected behavior. In those cases, we
           defer the child's initialization (i.e. defer copying of parent
           property values, etc.), and wait until we can guarantee that the
           parent CDO has been fully loaded.

           In a normal scenario, the order of property initialization is:
           Creation (zeroed) -> Initialization (copied super's values) -> Serialization (overridden values loaded)
           When the initialization has been deferred we have to make sure to
           defer serialization here as well (don't worry, it will be invoked
           again from FinalizeBlueprint()->ResolveDeferredExports())

           also, if this is an inherited sub-object on a CDO, and that CDO has had
           its initialization deferred (for reasons explained above), then
           we shouldn't serialize in data for this quite yet... not until
           its owner has had a chaTnce to initialize itself (because, as part
           of CDO initialization, inherited sub-objects get filled in with
           values inherited from the super)

@return True if the object's Preload() should be skipped.
```

<a id="sym-1250848"></a>

## FDeferredObjInitializationHelper::ResolveDeferredInitsFromArchetype

Source/Runtime/CoreUObject/Public/Blueprint/BlueprintSupport.h, строка 386 · prototype

```
void FDeferredObjInitializationHelper::ResolveDeferredInitsFromArchetype(UObject * Archetype)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238847)

Комментарий исходника

```
Loops through all object initializers and preloads that were skipped due 
to this archetype object not being ready yet.

Should be called once the object has been fully serialized in.
```

<a id="sym-1250849"></a>

## CBaseStructureProvider::Requires

Source/Runtime/CoreUObject/Public/Concepts/BaseStructureProvider.h, строка 16 · prototype

```
decltype(StructRef=TBaseStructure<T>::Get ()) CBaseStructureProvider::Requires(UScriptStruct * & StructRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1250850"></a>

## CStructSerializableWithDefaults::Requires

Source/Runtime/CoreUObject/Public/Concepts/StructSerializableWithDefaults.h, строка 13 · prototype

```
decltype(Data->Serialize (Ar,DefaultsStruct,Defaults)) CStructSerializableWithDefaults::Requires(FArchive & Ar,StructType * Data,UStruct * DefaultsStruct,const void * Defaults)
```

Реализация для этой записи пока не установлена.

<a id="sym-1250851"></a>

## CStructStructuredSerializableWithDefaults::Requires

Source/Runtime/CoreUObject/Public/Concepts/StructSerializableWithDefaults.h, строка 21 · prototype

```
decltype(Data->Serialize (Slot,DefaultsStruct,Defaults)) CStructStructuredSerializableWithDefaults::Requires(FStructuredArchiveSlot Slot,StructType * Data,UStruct * DefaultsStruct,const void * Defaults)
```

Реализация для этой записи пока не установлена.

<a id="sym-1250852"></a>

## UE::Cook::FBuildResultDependenciesMap::Add

Source/Runtime/CoreUObject/Public/Cooker/BuildResultDependenciesMap.h, строка 28 · prototype

```
void UE::Cook::FBuildResultDependenciesMap::Add(FName Name,UE::Cook::FCookDependency CookDependency)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238849)

<a id="sym-1250853"></a>

## UE::Cook::FBuildResultDependenciesMap::Append

Source/Runtime/CoreUObject/Public/Cooker/BuildResultDependenciesMap.h, строка 29 · prototype

```
void UE::Cook::FBuildResultDependenciesMap::Append(FName Name,TArray<UE::Cook::FCookDependency> CookDependencies)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238850)

<a id="sym-1250854"></a>

## UE::Cook::FBuildResultDependenciesMap::Append

Source/Runtime/CoreUObject/Public/Cooker/BuildResultDependenciesMap.h, строка 30 · prototype

```
void UE::Cook::FBuildResultDependenciesMap::Append(const FBuildResultDependenciesMap & Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238851)

<a id="sym-1250855"></a>

## UE::Cook::FBuildResultDependenciesMap::Append

Source/Runtime/CoreUObject/Public/Cooker/BuildResultDependenciesMap.h, строка 31 · prototype

```
void UE::Cook::FBuildResultDependenciesMap::Append(FBuildResultDependenciesMap && Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238852)

<a id="sym-1250856"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetCookInfo

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 58 · prototype

```
ICookInfo & UE::Cook::Artifact::FCompareSettingsContext::GetCookInfo() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250888)

<a id="sym-1250857"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetArtifactReader

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 59 · prototype

```
UE::Cook::ICookArtifactReader & UE::Cook::Artifact::FCompareSettingsContext::GetArtifactReader() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250889)

<a id="sym-1250858"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 62 · prototype

```
const ITargetPlatform * UE::Cook::Artifact::FCompareSettingsContext::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250890)

Комментарий исходника

```
The TargetPlatform being tested; invalidation requests are allowed to differ between platforms. Non-null.
```

<a id="sym-1250859"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetPrevious

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 63 · prototype

```
const FConfigFile & UE::Cook::Artifact::FCompareSettingsContext::GetPrevious() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250891)

<a id="sym-1250860"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetCurrent

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 64 · prototype

```
const FConfigFile & UE::Cook::Artifact::FCompareSettingsContext::GetCurrent() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250892)

<a id="sym-1250861"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetPreviousFileName

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 65 · prototype

```
const FString & UE::Cook::Artifact::FCompareSettingsContext::GetPreviousFileName() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250893)

<a id="sym-1250862"></a>

## UE::Cook::Artifact::FCompareSettingsContext::IsRequestInvalidate

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 66 · prototype

```
bool UE::Cook::Artifact::FCompareSettingsContext::IsRequestInvalidate() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250894)

<a id="sym-1250863"></a>

## UE::Cook::Artifact::FCompareSettingsContext::IsRequestFullRecook

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 67 · prototype

```
bool UE::Cook::Artifact::FCompareSettingsContext::IsRequestFullRecook() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250895)

<a id="sym-1250864"></a>

## UE::Cook::Artifact::FCompareSettingsContext::RequestInvalidate

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 74 · prototype

```
void UE::Cook::Artifact::FCompareSettingsContext::RequestInvalidate(bool bValue)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250896)

Комментарий исходника

```
Request an invalidation of just this artifact. Initial value is false. OnInvalidate will be called, unless
the cooker or some artifact requests OnFullRecook, in which case OnFullRecook will be called and OnInvalidate
will not be called.
```

<a id="sym-1250865"></a>

## UE::Cook::Artifact::FCompareSettingsContext::RequestFullRecook

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 79 · prototype

```
void UE::Cook::Artifact::FCompareSettingsContext::RequestFullRecook(bool bValue)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250897)

Комментарий исходника

```
Request a full recook; all artifacts invalidated and all packages recooked. Initial value is false.
OnFullRecook will be called. OnInvalidate will not be called.
```

<a id="sym-1250866"></a>

## UE::Cook::Artifact::FCompareSettingsContext::FCompareSettingsContext

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 82 · prototype

```
UE::Cook::Artifact::FCompareSettingsContext::FCompareSettingsContext(ICookInfo & InCookInfo,UE::Cook::ICookArtifactReader & InArtifactReader,const FConfigFile & InPrevious,const FConfigFile & InCurrent,const FString & InPreviousFileName)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250887)

<a id="sym-1250867"></a>

## UE::Cook::Artifact::FOplogPackageData::GetReferenceType

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 106 · prototype

```
UE::Cook::EPackageReferenceType UE::Cook::Artifact::FOplogPackageData::GetReferenceType() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250902)

Комментарий исходника

```
Degree to which the package is referenced in the cook, @see EPackageReferenceType.
```

<a id="sym-1250868"></a>

## UE::Cook::Artifact::FOplogPackageData::WasIncrementallyCooked

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 111 · prototype

```
bool UE::Cook::Artifact::FOplogPackageData::WasIncrementallyCooked() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250903)

Комментарий исходника

```
True if the package was referenced in the cook (GetReferenceType != EPackageReferenceType::Unreferenced), and
was either not present in an earlier incremental cook (NewCooked) or was found to be modified and was Recooked.
```

<a id="sym-1250869"></a>

## UE::Cook::Artifact::FOplogPackageData::WasIncrementallySkipped

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 116 · prototype

```
bool UE::Cook::Artifact::FOplogPackageData::WasIncrementallySkipped() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250904)

Комментарий исходника

```
True if the package was referenced in the cook (GetReferenceType != EPackageReferenceType::Unreferenced), and
was found to be cooked in a previous cook and not modified so it was not Recooked.
```

<a id="sym-1250870"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::GetCookInfo

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 130 · prototype

```
ICookInfo & UE::Cook::Artifact::FUpdateOplogPackagesContext::GetCookInfo() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250899)

<a id="sym-1250871"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 132 · prototype

```
const ITargetPlatform * UE::Cook::Artifact::FUpdateOplogPackagesContext::GetTargetPlatform() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250900)

Комментарий исходника

```
The TargetPlatform being reported. Non-null.
```

<a id="sym-1250872"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::GetOplogPackages

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 140 · prototype

```
const TMap<FName,FOplogPackageData> & UE::Cook::Artifact::FUpdateOplogPackagesContext::GetOplogPackages() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250901)

Комментарий исходника

```
Get the list of OplogPackages that were present in the current CookSession, and data about their cookstatus.
An OplogPackage is a package cooked in the current cook session or cooked in a previous incrementalcook session
that is still available for future cooks that reference it. Data includes whether it was referenced and whether
it was cooked, @see FOplogPackageData.
```

<a id="sym-1250873"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::FUpdateOplogPackagesContext

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 143 · prototype

```
UE::Cook::Artifact::FUpdateOplogPackagesContext::FUpdateOplogPackagesContext(ICookInfo & InCookInfo)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250898)

<a id="sym-1250874"></a>

## UE::Cook::Artifact::FAppendPackageMetaDataContext::SetAttachment

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 166 · prototype

```
void UE::Cook::Artifact::FAppendPackageMetaDataContext::SetAttachment(FName Key,FCbObject Value,EFieldStorage InFieldStorage=EFieldStorage::Attachment)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238872)

Комментарий исходника

```
Stores a pre-built FCbObject as the attachment for Key. Use this for conditional
cases where the attachment should only be written when data is available.
```

<a id="sym-1250875"></a>

## UE::Cook::Artifact::FAppendPackageMetaDataContext::HasEntries

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 168 · function

```
bool UE::Cook::Artifact::FAppendPackageMetaDataContext::HasEntries()
```

AST · строки 168–168

```
168 Возвращает !Entries.IsEmpty()
```

<a id="sym-1250876"></a>

## UE::Cook::Artifact::FStoreDataInOplogContext::AppendOp

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 190 · prototype

```
void UE::Cook::Artifact::FStoreDataInOplogContext::AppendOp(FName OpName,FCbObject Object)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238874)

Комментарий исходника

```
Stores a pre-built FCbObject as the attachment for Key.
```

<a id="sym-1250877"></a>

## UE::Cook::ICookArtifact::~ICookArtifact

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 215 · prototype

```
UE::Cook::ICookArtifact::~ICookArtifact()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250878"></a>

## UE::Cook::ICookArtifact::GetArtifactName

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 218 · prototype

```
FString UE::Cook::ICookArtifact::GetArtifactName() const
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250879"></a>

## UE::Cook::ICookArtifact::RegisterOnCookWorker

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 228 · function

```
bool UE::Cook::ICookArtifact::RegisterOnCookWorker() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 228–228

```
228 Возвращает false
```

<a id="sym-1250880"></a>

## UE::Cook::ICookArtifact::CalculateCurrentSettings

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 236 · function

```
FConfigFile UE::Cook::ICookArtifact::CalculateCurrentSettings(ICookInfo & CookInfo,const ITargetPlatform * TargetPlatform)
```

Возвращает результат FConfigFile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает FConfigFile()
```

<a id="sym-1250881"></a>

## UE::Cook::ICookArtifact::CompareSettings

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 245 · function

```
void UE::Cook::ICookArtifact::CompareSettings(UE::Cook::Artifact::FCompareSettingsContext & Context)
```

AST · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-1250882"></a>

## UE::Cook::ICookArtifact::OnInvalidate

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 254 · function

```
void UE::Cook::ICookArtifact::OnInvalidate(const ITargetPlatform * TargetPlatform)
```

AST · строки 254–256

```
255 Пустое тело функции.
```

<a id="sym-1250883"></a>

## UE::Cook::ICookArtifact::OnFullRecook

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 263 · function

```
void UE::Cook::ICookArtifact::OnFullRecook(const ITargetPlatform * TargetPlatform)
```

AST · строки 263–265

```
264 Пустое тело функции.
```

<a id="sym-1250884"></a>

## UE::Cook::ICookArtifact::UpdateOplogPackages

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 275 · function

```
void UE::Cook::ICookArtifact::UpdateOplogPackages(UE::Cook::Artifact::FUpdateOplogPackagesContext & Context)
```

AST · строки 275–277

```
276 Пустое тело функции.
```

<a id="sym-1250885"></a>

## UE::Cook::ICookArtifact::AppendPackageMetadata

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 284 · function

```
void UE::Cook::ICookArtifact::AppendPackageMetadata(Artifact::FAppendPackageMetaDataContext & Context)
```

AST · строки 284–286

```
285 Пустое тело функции.
```

<a id="sym-1250886"></a>

## UE::Cook::ICookArtifact::StoreDataInOplog

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 294 · function

```
void UE::Cook::ICookArtifact::StoreDataInOplog(Artifact::FStoreDataInOplogContext & Context)
```

AST · строки 294–296

```
295 Пустое тело функции.
```

<a id="sym-1250887"></a>

## UE::Cook::Artifact::FCompareSettingsContext::FCompareSettingsContext

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 311 · function

```
UE::Cook::Artifact::FCompareSettingsContext::FCompareSettingsContext(ICookInfo & InCookInfo,UE::Cook::ICookArtifactReader & InArtifactReader,const FConfigFile & InPrevious,const FConfigFile & InCurrent,const FString & InPreviousFileName)
```

AST · строки 311–320

```
314 Инициализирует — : CookInfo(InCookInfo) , ArtifactReader(InArtifactReader) , Previous(InPrevious) , Current(InCurrent) , PreviousFileName(InPreviousFileName)
319 Пустое тело функции.
```

<a id="sym-1250888"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetCookInfo

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 322 · function

```
ICookInfo & UE::Cook::Artifact::FCompareSettingsContext::GetCookInfo() const
```

Границы Ctags · строки 322–325

```
324 Возвращает CookInfo
```

<a id="sym-1250889"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetArtifactReader

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 326 · function

```
UE::Cook::ICookArtifactReader & UE::Cook::Artifact::FCompareSettingsContext::GetArtifactReader() const
```

Границы Ctags · строки 326–329

```
328 Возвращает ArtifactReader
```

<a id="sym-1250890"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 330 · function

```
const ITargetPlatform * UE::Cook::Artifact::FCompareSettingsContext::GetTargetPlatform() const
```

AST · строки 330–333

```
332 Возвращает TargetPlatform
```

<a id="sym-1250891"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetPrevious

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 334 · function

```
const FConfigFile & UE::Cook::Artifact::FCompareSettingsContext::GetPrevious() const
```

Границы Ctags · строки 334–337

```
336 Возвращает Previous
```

<a id="sym-1250892"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetCurrent

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 338 · function

```
const FConfigFile & UE::Cook::Artifact::FCompareSettingsContext::GetCurrent() const
```

Границы Ctags · строки 338–341

```
340 Возвращает Current
```

<a id="sym-1250893"></a>

## UE::Cook::Artifact::FCompareSettingsContext::GetPreviousFileName

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 342 · function

```
const FString & UE::Cook::Artifact::FCompareSettingsContext::GetPreviousFileName() const
```

Границы Ctags · строки 342–345

```
344 Возвращает PreviousFileName
```

<a id="sym-1250894"></a>

## UE::Cook::Artifact::FCompareSettingsContext::IsRequestInvalidate

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 346 · function

```
bool UE::Cook::Artifact::FCompareSettingsContext::IsRequestInvalidate() const
```

AST · строки 346–349

```
348 Возвращает bRequestInvalidate
```

<a id="sym-1250895"></a>

## UE::Cook::Artifact::FCompareSettingsContext::IsRequestFullRecook

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 350 · function

```
bool UE::Cook::Artifact::FCompareSettingsContext::IsRequestFullRecook() const
```

AST · строки 350–353

```
352 Возвращает bRequestFullRecook
```

<a id="sym-1250896"></a>

## UE::Cook::Artifact::FCompareSettingsContext::RequestInvalidate

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 354 · function

```
void UE::Cook::Artifact::FCompareSettingsContext::RequestInvalidate(bool bValue)
```

Выполняет присваивание bRequestInvalidate из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 354–357

```
356 Записывает в bRequestInvalidate значение bValue
```

<a id="sym-1250897"></a>

## UE::Cook::Artifact::FCompareSettingsContext::RequestFullRecook

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 358 · function

```
void UE::Cook::Artifact::FCompareSettingsContext::RequestFullRecook(bool bValue)
```

Выполняет присваивание bRequestFullRecook из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–361

```
360 Записывает в bRequestFullRecook значение bValue
```

<a id="sym-1250898"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::FUpdateOplogPackagesContext

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 363 · function

```
UE::Cook::Artifact::FUpdateOplogPackagesContext::FUpdateOplogPackagesContext(ICookInfo & InCookInfo)
```

AST · строки 363–366

```
364 Инициализирует — : CookInfo(InCookInfo)
365 Пустое тело функции.
```

<a id="sym-1250899"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::GetCookInfo

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 367 · function

```
ICookInfo & UE::Cook::Artifact::FUpdateOplogPackagesContext::GetCookInfo() const
```

Границы Ctags · строки 367–370

```
369 Возвращает CookInfo
```

<a id="sym-1250900"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::GetTargetPlatform

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 372 · function

```
const ITargetPlatform * UE::Cook::Artifact::FUpdateOplogPackagesContext::GetTargetPlatform() const
```

AST · строки 372–375

```
374 Возвращает TargetPlatform
```

<a id="sym-1250901"></a>

## UE::Cook::Artifact::FUpdateOplogPackagesContext::GetOplogPackages

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 377 · function

```
const TMap<FName,FOplogPackageData> & UE::Cook::Artifact::FUpdateOplogPackagesContext::GetOplogPackages() const
```

Границы Ctags · строки 377–380

```
379 Возвращает OplogPackages
```

<a id="sym-1250902"></a>

## UE::Cook::Artifact::FOplogPackageData::GetReferenceType

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 382 · function

```
UE::Cook::EPackageReferenceType UE::Cook::Artifact::FOplogPackageData::GetReferenceType() const
```

AST · строки 382–385

```
384 Возвращает ReferenceType
```

<a id="sym-1250903"></a>

## UE::Cook::Artifact::FOplogPackageData::WasIncrementallyCooked

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 387 · function

```
bool UE::Cook::Artifact::FOplogPackageData::WasIncrementallyCooked() const
```

AST · строки 387–390

```
389 Возвращает (ReferenceType != UE::Cook::EPackageReferenceType::Unreferenced) && bIncrementallyCooked
```

<a id="sym-1250904"></a>

## UE::Cook::Artifact::FOplogPackageData::WasIncrementallySkipped

Source/Runtime/CoreUObject/Public/Cooker/CookArtifact.h, строка 392 · function

```
bool UE::Cook::Artifact::FOplogPackageData::WasIncrementallySkipped() const
```

AST · строки 392–395

```
394 Возвращает (ReferenceType != UE::Cook::EPackageReferenceType::Unreferenced) && !bIncrementallyCooked
```

<a id="sym-1250905"></a>

## UE::Cook::ICookArtifactReader::~ICookArtifactReader

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 24 · prototype

```
UE::Cook::ICookArtifactReader::~ICookArtifactReader()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1250906"></a>

## UE::Cook::ICookArtifactReader::Initialize

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 26 · function

```
void UE::Cook::ICookArtifactReader::Initialize(bool bCleanBuild)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1250907"></a>

## UE::Cook::ICookArtifactReader::FileExists

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 28 · prototype

```
bool UE::Cook::ICookArtifactReader::FileExists(const TCHAR * Filename)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250908"></a>

## UE::Cook::ICookArtifactReader::FileSize

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 29 · prototype

```
int64 UE::Cook::ICookArtifactReader::FileSize(const TCHAR * Filename)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250909"></a>

## UE::Cook::ICookArtifactReader::OpenRead

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 30 · prototype

```
IFileHandle * UE::Cook::ICookArtifactReader::OpenRead(const TCHAR * Filename)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250910"></a>

## UE::Cook::ICookArtifactReader::IterateDirectory

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 32 · prototype

```
bool UE::Cook::ICookArtifactReader::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250911"></a>

## UE::Cook::ICookArtifactReader::CreateFileReader

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 35 · prototype

```
FArchive * UE::Cook::ICookArtifactReader::CreateFileReader(const TCHAR * Filename)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250912"></a>

## UE::Cook::ICookArtifactReader::IterateDirectoryRecursively

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 36 · prototype

```
bool UE::Cook::ICookArtifactReader::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250913"></a>

## UE::Cook::ICookArtifactReader::FindFiles

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 37 · prototype

```
void UE::Cook::ICookArtifactReader::FindFiles(TArray<FString> & Result,const TCHAR * Filename,bool Files,bool Directories)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250914"></a>

## UE::Cook::ICookArtifactReader::FindFiles

Source/Runtime/CoreUObject/Public/Cooker/CookArtifactReader.h, строка 38 · prototype

```
void UE::Cook::ICookArtifactReader::FindFiles(TArray<FString> & FoundFiles,const TCHAR * Directory,const TCHAR * FileExtension=nullptr)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1250915"></a>

## UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::FAddPackageDependenciesScope

Source/Runtime/CoreUObject/Public/Cooker/CookAssetRegistryAccessTracker_AddPackageDep.h, строка 11 · prototype

```
UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::FAddPackageDependenciesScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238876)

<a id="sym-1250916"></a>

## UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::~FAddPackageDependenciesScope

Source/Runtime/CoreUObject/Public/Cooker/CookAssetRegistryAccessTracker_AddPackageDep.h, строка 12 · prototype

```
UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::~FAddPackageDependenciesScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238877)

<a id="sym-1250917"></a>

## UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::GetAddPackageDependenciesEnabled

Source/Runtime/CoreUObject/Public/Cooker/CookAssetRegistryAccessTracker_AddPackageDep.h, строка 14 · prototype

```
bool UE::CookAssetRegistryAccessTracker::FAddPackageDependenciesScope::GetAddPackageDependenciesEnabled()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238878)

<a id="sym-1250918"></a>

## UE::CookAssetRegistryAccessTracker::FIgnoreScope::FIgnoreScope

Source/Runtime/CoreUObject/Public/Cooker/CookAssetRegistryAccessTracker_IgnoreScope.h, строка 11 · prototype

```
UE::CookAssetRegistryAccessTracker::FIgnoreScope::FIgnoreScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238879)

<a id="sym-1250919"></a>

## UE::CookAssetRegistryAccessTracker::FIgnoreScope::~FIgnoreScope

Source/Runtime/CoreUObject/Public/Cooker/CookAssetRegistryAccessTracker_IgnoreScope.h, строка 12 · prototype

```
UE::CookAssetRegistryAccessTracker::FIgnoreScope::~FIgnoreScope()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238880)

<a id="sym-1250920"></a>

## UE::CookAssetRegistryAccessTracker::FIgnoreScope::ShouldIgnoreAccessTracker

Source/Runtime/CoreUObject/Public/Cooker/CookAssetRegistryAccessTracker_IgnoreScope.h, строка 14 · prototype

```
bool UE::CookAssetRegistryAccessTracker::FIgnoreScope::ShouldIgnoreAccessTracker()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238881)

<a id="sym-1250921"></a>

## UE::Cook::LexToString

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 50 · prototype

```
const TCHAR * UE::Cook::LexToString(ECookDependency CookDependency)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238883)

<a id="sym-1250922"></a>

## UE::Cook::FCookDependency::File

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 119 · prototype

```
FCookDependency UE::Cook::FCookDependency::File(FStringView InFileName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238884)

Комментарий исходника

```
Create a dependency on the contents of the file. Filename will be normalized. Contents are loaded via
IFileManager::Get().CreateFileReader and contents are hashed for comparison.
```

<a id="sym-1250923"></a>

## UE::Cook::FCookDependency::Function

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 131 · prototype

```
FCookDependency UE::Cook::FCookDependency::Function(FName InFunctionName,FCbFieldIterator && InArgs)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238885)

Комментарий исходника

```
Create a dependency on a call to the specified function with the given arguments. Arguments should be
created using FCbWriter Writer; ... <append arbitrary number of fields to Writer> ...; Writer.Save().
The function should read the arguments using the corresponding FCbFieldIteratorView methods and
LoadFromCompactBinary calls.

The function must be registered during editor startup for use with FCookDependency via
UE_COOK_DEPENDENCY_FUNCTION(CppTokenUsedAsName, CppNameOfFunctionToCall).
The name to pass to FCookDependency::Function can be retrieved via
UE_COOK_DEPENDENCY_FUNCTION_CALL(CppTokenUsedAsName).
```

<a id="sym-1250924"></a>

## UE::Cook::FCookDependency::TransitiveBuild

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 138 · prototype

```
FCookDependency UE::Cook::FCookDependency::TransitiveBuild(FName PackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238886)

Комментарий исходника

```
Create a transitive build dependency on another package. In an incremental cook if the other package was not
cooked in a previous cook session, or its previous cook result was invalidated, the current package will also
have its cook result invalidated.
```

<a id="sym-1250925"></a>

## UE::Cook::FCookDependency::TransitiveBuildAndRuntime

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 140 · prototype

```
FCookDependency UE::Cook::FCookDependency::TransitiveBuildAndRuntime(FName PackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238887)

<a id="sym-1250926"></a>

## UE::Cook::FCookDependency::Package

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 146 · prototype

```
FCookDependency UE::Cook::FCookDependency::Package(FName PackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238888)

Комментарий исходника

```
Create a build dependency on the contents of a package.
Only the bytes of the .uasset/.umap file are considered.
```

<a id="sym-1250927"></a>

## UE::Cook::FCookDependency::ConsoleVariable

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 152 · prototype

```
FCookDependency UE::Cook::FCookDependency::ConsoleVariable(const FStringView & VariableName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238889)

Комментарий исходника

```
Create a dependency on the value of a cvar. The cvar will be read and its value (as a string) will be hashed into the oplog data
If the cvar value is changed, the packages that depend on it will be invalidated
```

<a id="sym-1250928"></a>

## UE::Cook::FCookDependency::ConsoleVariable

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 153 · prototype

```
FCookDependency UE::Cook::FCookDependency::ConsoleVariable(const FStringView & VariableName,const ITargetPlatform * TargetPlatform,bool bFallbackToNonPlatform)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238890)

<a id="sym-1250929"></a>

## UE::Cook::FCookDependency::Config

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 156 · prototype

```
FCookDependency UE::Cook::FCookDependency::Config(UE::ConfigAccessTracking::FConfigAccessData AccessData)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238891)

Комментарий исходника

```
Create a dependency on the value of a config variable.
```

<a id="sym-1250930"></a>

## UE::Cook::FCookDependency::Config

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 157 · prototype

```
FCookDependency UE::Cook::FCookDependency::Config(UE::ConfigAccessTracking::ELoadType LoadType,FName Platform,FName FileName,FName SectionName,FName ValueName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238892)

<a id="sym-1250931"></a>

## UE::Cook::FCookDependency::Config

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 160 · prototype

```
FCookDependency UE::Cook::FCookDependency::Config(FName FileName,FName SectionName,FName ValueName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238893)

Комментарий исходника

```
Create a dependency on the value of a config variable, with LoadType=ConfigSystem and Platform=NAME_None.
```

<a id="sym-1250932"></a>

## UE::Cook::FCookDependency::SettingsObject

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 170 · prototype

```
FCookDependency UE::Cook::FCookDependency::SettingsObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238894)

Комментарий исходника

```
Adds a dependency on the config values and class schema of a settings object. Gives an error and ignores the object
if the object is not a config-driven settings object, such as the CDO of a config UClass or a perObjectConfig
object.

SettingsObject dependencies are not directly persistable; all of the dependencies reported by the SettingsObject are
copied onto the dependencies of the package declaring the SettingsObject dependency.
```

<a id="sym-1250933"></a>

## UE::Cook::FCookDependency::NativeClass

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 173 · prototype

```
FCookDependency UE::Cook::FCookDependency::NativeClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238895)

Комментарий исходника

```
Adds a dependency on the class schema of a nativeclass.
```

<a id="sym-1250934"></a>

## UE::Cook::FCookDependency::NativeClass

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 174 · prototype

```
FCookDependency UE::Cook::FCookDependency::NativeClass(FStringView ClassPath)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238896)

<a id="sym-1250935"></a>

## UE::Cook::FCookDependency::RedirectionTarget

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 177 · prototype

```
FCookDependency UE::Cook::FCookDependency::RedirectionTarget(FName PackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238898)

Комментарий исходника

```
Adds a dependency on the ObjectRedirectors and CoreRedirects that affect the given PackageName.
```

<a id="sym-1250936"></a>

## UE::Cook::FCookDependency::AssetRegistryQuery

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 180 · prototype

```
FCookDependency UE::Cook::FCookDependency::AssetRegistryQuery(FARFilter Filter)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238897)

Комментарий исходника

```
Adds a dependency on the results reported by an AssetRegistry query.
```

<a id="sym-1250937"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 183 · prototype

```
UE::Cook::FCookDependency::FCookDependency()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238899)

Комментарий исходника

```
Construct an empty dependency; it will never be invalidated.
```

<a id="sym-1250938"></a>

## UE::Cook::FCookDependency::~FCookDependency

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 185 · prototype

```
UE::Cook::FCookDependency::~FCookDependency()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238901)

<a id="sym-1250939"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 186 · prototype

```
UE::Cook::FCookDependency::FCookDependency(const FCookDependency & Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238902)

<a id="sym-1250940"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 187 · prototype

```
UE::Cook::FCookDependency::FCookDependency(FCookDependency && Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238903)

<a id="sym-1250941"></a>

## UE::Cook::FCookDependency::operator =

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 188 · prototype

```
FCookDependency & UE::Cook::FCookDependency::operator =(const FCookDependency & Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238904)

<a id="sym-1250942"></a>

## UE::Cook::FCookDependency::operator =

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 189 · prototype

```
FCookDependency & UE::Cook::FCookDependency::operator =(FCookDependency && Other)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238905)

<a id="sym-1250943"></a>

## UE::Cook::FCookDependency::GetType

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 192 · prototype

```
ECookDependency UE::Cook::FCookDependency::GetType() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250983)

Комментарий исходника

```
FCookDependency is a vararg type. Return the type of this instance.
```

<a id="sym-1250944"></a>

## UE::Cook::FCookDependency::GetDebugIdentifier

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 195 · prototype

```
FString UE::Cook::FCookDependency::GetDebugIdentifier() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238906)

Комментарий исходника

```
Return a string that describes which data is looked up by this CookDependency, within the context of its type.
```

<a id="sym-1250945"></a>

## UE::Cook::FCookDependency::GetFileName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 198 · prototype

```
FStringView UE::Cook::FCookDependency::GetFileName() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250984)

Комментарий исходника

```
FileName if GetType() == File, else empty. StringView points to null or a null-terminated string.
```

<a id="sym-1250946"></a>

## UE::Cook::FCookDependency::GetFunctionName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 201 · prototype

```
FName UE::Cook::FCookDependency::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250985)

Комментарий исходника

```
FunctionName if GetType() == Function, else NAME_None.
```

<a id="sym-1250947"></a>

## UE::Cook::FCookDependency::GetFunctionArgs

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 203 · prototype

```
FCbFieldViewIterator UE::Cook::FCookDependency::GetFunctionArgs() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250986)

Комментарий исходника

```
FunctionArgs if GetType() == Function, else FCbFieldViewIterator().
```

<a id="sym-1250948"></a>

## UE::Cook::FCookDependency::GetPackageName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 206 · prototype

```
FName UE::Cook::FCookDependency::GetPackageName() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250987)

Комментарий исходника

```
PackageName if GetType() == TransitiveBuild or GetType() == Package, else NAME_None.
```

<a id="sym-1250949"></a>

## UE::Cook::FCookDependency::IsAlsoAddRuntimeDependency

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 208 · prototype

```
bool UE::Cook::FCookDependency::IsAlsoAddRuntimeDependency() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250988)

<a id="sym-1250950"></a>

## UE::Cook::FCookDependency::GetConfigAccessData

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 211 · prototype

```
UE::ConfigAccessTracking::FConfigAccessData UE::Cook::FCookDependency::GetConfigAccessData() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238907)

Комментарий исходника

```
Returns the ConfigAccess in its struct form (File,Section,Key) if GetType() == Config, else empty.
```

<a id="sym-1250951"></a>

## UE::Cook::FCookDependency::GetConfigPath

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 216 · prototype

```
FString UE::Cook::FCookDependency::GetConfigPath() const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238908)

Комментарий исходника

```
Returns the full path of the config access (e.g. Platform.Filename.Section.ValueName)
if GetType() == Config, else empty.
```

<a id="sym-1250952"></a>

## UE::Cook::FCookDependency::GetSettingsObject

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 222 · prototype

```
const UObject * UE::Cook::FCookDependency::GetSettingsObject() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250989)

Комментарий исходника

```
Returns the SettingsObject pointer if GetType() == SettingsObject, else nullptr. Can also be null for
SettingsObject that was found to be invalid.
```

<a id="sym-1250953"></a>

## UE::Cook::FCookDependency::GetClassPath

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 228 · prototype

```
FStringView UE::Cook::FCookDependency::GetClassPath() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250990)

Комментарий исходника

```
Returns the classpath if GetType() == NativeClass, else empty string. Can also be empty for
NativeClass that was found to be invalid.
```

<a id="sym-1250954"></a>

## UE::Cook::FCookDependency::GetARFilter

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 231 · prototype

```
const FARFilter * UE::Cook::FCookDependency::GetARFilter() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250991)

Комментарий исходника

```
Returns the FARFilter if GetType() == AssetRegistryQuery, else nullptr.
```

<a id="sym-1250955"></a>

## UE::Cook::FCookDependency::GetRawValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 234 · prototype

```
const uint8 * UE::Cook::FCookDependency::GetRawValue() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250992)

Комментарий исходника

```
Returns the value of the dependency. It's an array of size FCookDependency::VALUE_MAX_BYTES_SIZE
```

<a id="sym-1250956"></a>

## UE::Cook::FCookDependency::GetHashValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 236 · prototype

```
const FBlake3Hash & UE::Cook::FCookDependency::GetHashValue() const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250993)

Комментарий исходника

```
Returns the value of the dependency, interpreted as a Blake3Hash.
```

<a id="sym-1250957"></a>

## UE::Cook::FCookDependency::operator <

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 242 · prototype

```
bool UE::Cook::FCookDependency::operator <(const FCookDependency & Other) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250994)

Комментарий исходника

```
Comparison operator for e.g. deterministic ordering of dependencies.
Uses persistent comparison data and is somewhat expensive.
```

<a id="sym-1250958"></a>

## UE::Cook::FCookDependency::operator ==

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 244 · prototype

```
bool UE::Cook::FCookDependency::operator ==(const FCookDependency & Other) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250995)

Комментарий исходника

```
Equality operator for uniqueness testing
```

<a id="sym-1250959"></a>

## UE::Cook::FCookDependency::operator !=

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 245 · prototype

```
bool UE::Cook::FCookDependency::operator !=(const FCookDependency & Other) const
```

[Разбор связанной реализации](symbols-1251.md#sym-1250996)

<a id="sym-1250960"></a>

## UE::Cook::FCookDependency::UpdateHash

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 248 · prototype

```
void UE::Cook::FCookDependency::UpdateHash(FCookDependencyContext & Context,FBlake3Hash * OutCurrentValue=nullptr) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238909)

Комментарий исходника

```
Calculate the current hash of this CookDependency, add it into Context, and optionally return it.
```

<a id="sym-1250961"></a>

## UE::Cook::FCookDependency::SetValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 250 · prototype

```
void UE::Cook::FCookDependency::SetValue(const FBlake3Hash & Hash)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238912)

<a id="sym-1250962"></a>

## UE::Cook::FCookDependency::SetValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 251 · prototype

```
void UE::Cook::FCookDependency::SetValue(const FIoHash & Hash)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250997)

<a id="sym-1250963"></a>

## UE::Cook::FCookDependency::SetValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 252 · prototype

```
void UE::Cook::FCookDependency::SetValue(const FUtf8String & String)
```

[Разбор связанной реализации](symbols-1251.md#sym-1250998)

<a id="sym-1250964"></a>

## UE::Cook::FCookDependency::ConvertToHash

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 254 · prototype

```
FBlake3Hash UE::Cook::FCookDependency::ConvertToHash(const FIoHash & Hash)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238913)

<a id="sym-1250965"></a>

## UE::Cook::FCookDependency::ConvertToHash

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 255 · prototype

```
FBlake3Hash UE::Cook::FCookDependency::ConvertToHash(const FUtf8String & String)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238914)

<a id="sym-1250966"></a>

## UE::Cook::FCookDependency::FCookDependency

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 260 · prototype

```
UE::Cook::FCookDependency::FCookDependency(ECookDependency InType)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238900)

<a id="sym-1250967"></a>

## UE::Cook::FCookDependency::Construct

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 261 · prototype

```
void UE::Cook::FCookDependency::Construct()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238915)

<a id="sym-1250968"></a>

## UE::Cook::FCookDependency::Destruct

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 262 · prototype

```
void UE::Cook::FCookDependency::Destruct()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238916)

<a id="sym-1250969"></a>

## UE::Cook::FCookDependency::Save

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 263 · prototype

```
void UE::Cook::FCookDependency::Save(FCbWriter & Writer) const
```

[Разбор связанной реализации](symbols-1239.md#sym-1238917)

<a id="sym-1250970"></a>

## UE::Cook::FCookDependency::Load

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 264 · prototype

```
bool UE::Cook::FCookDependency::Load(FCbFieldView Value)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238918)

<a id="sym-1250971"></a>

## UE::Cook::FCookDependency::ConfigAccessDataLessThan

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 265 · prototype

```
bool UE::Cook::FCookDependency::ConfigAccessDataLessThan(const UE::ConfigAccessTracking::FConfigAccessData & A,const UE::ConfigAccessTracking::FConfigAccessData & B)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238919)

<a id="sym-1250972"></a>

## UE::Cook::FCookDependency::ConfigAccessDataEqual

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 267 · prototype

```
bool UE::Cook::FCookDependency::ConfigAccessDataEqual(const UE::ConfigAccessTracking::FConfigAccessData & A,const UE::ConfigAccessTracking::FConfigAccessData & B)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238920)

<a id="sym-1250973"></a>

## UE::Cook::FCookDependency::ARFilterLessThan

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 269 · prototype

```
bool UE::Cook::FCookDependency::ARFilterLessThan(const FARFilter & A,const FARFilter & B)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238921)

<a id="sym-1250974"></a>

## UE::Cook::FCookDependency::ARFilterEqual

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 270 · prototype

```
bool UE::Cook::FCookDependency::ARFilterEqual(const FARFilter & A,const FARFilter & B)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238922)

<a id="sym-1250975"></a>

## UE::Cook::FCookDependency::ConsoleVariableDataLessThan

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 272 · prototype

```
bool UE::Cook::FCookDependency::ConsoleVariableDataLessThan(const FConsoleVariableData & A,const FConsoleVariableData & B)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238923)

<a id="sym-1250976"></a>

## UE::Cook::FCookDependency::ConsoleVariableDataEqual

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 273 · prototype

```
bool UE::Cook::FCookDependency::ConsoleVariableDataEqual(const FConsoleVariableData & A,const FConsoleVariableData & B)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238924)

<a id="sym-1250977"></a>

## UE::Cook::operator <<

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 276 · function

```
FCbWriter & UE::Cook::operator <<(FCbWriter & Writer,const FCookDependency & CookDependency)
```

Границы Ctags · строки 276–280

```
278 Вызывает CookDependency.Save(Writer)
279 Возвращает Writer
```

<a id="sym-1250978"></a>

## UE::Cook::LoadFromCompactBinary

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 282 · function

```
bool UE::Cook::LoadFromCompactBinary(FCbFieldView Value,FCookDependency & CookDependency)
```

Возвращает результат CookDependency.Load с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает CookDependency.Load(Value)
```

<a id="sym-1250979"></a>

## UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::FCookDependencyFunctionRegistration

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 348 · function

```
UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::FCookDependencyFunctionRegistration(const TCHAR (& InName)[N],FCookDependencyFunction InFunction)
```

AST · строки 348–354

```
349 Инициализирует — : Name(InName), Function(InFunction), Next(nullptr)
351 Операция — static_assert(N > 0, "Name must be provided");
352 Вызывает check(InName[0] != '\0')
353 Вызывает Construct()
```

<a id="sym-1250980"></a>

## UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::~FCookDependencyFunctionRegistration

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 355 · prototype

```
UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::~FCookDependencyFunctionRegistration()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238927)

<a id="sym-1250981"></a>

## UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::Construct

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 356 · prototype

```
void UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::Construct()
```

[Разбор связанной реализации](symbols-1239.md#sym-1238926)

<a id="sym-1250982"></a>

## UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::GetFName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 357 · prototype

```
FName UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::GetFName()
```

[Разбор связанной реализации](symbols-1251.md#sym-1250999)

<a id="sym-1250983"></a>

## UE::Cook::FCookDependency::GetType

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 396 · function

```
ECookDependency UE::Cook::FCookDependency::GetType() const
```

AST · строки 396–399

```
398 Возвращает Type
```

<a id="sym-1250984"></a>

## UE::Cook::FCookDependency::GetFileName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 401 · function

```
FStringView UE::Cook::FCookDependency::GetFileName() const
```

AST · строки 401–404

```
403 Возвращает Type == ECookDependency::File ? StringData : FStringView()
```

<a id="sym-1250985"></a>

## UE::Cook::FCookDependency::GetFunctionName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 406 · function

```
FName UE::Cook::FCookDependency::GetFunctionName() const
```

AST · строки 406–409

```
408 Возвращает Type == ECookDependency::Function ? FunctionData.Name : NAME_None
```

<a id="sym-1250986"></a>

## UE::Cook::FCookDependency::GetFunctionArgs

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 411 · function

```
FCbFieldViewIterator UE::Cook::FCookDependency::GetFunctionArgs() const
```

AST · строки 411–414

```
413 Возвращает Type == ECookDependency::Function ? FunctionData.Args : FCbFieldViewIterator()
```

<a id="sym-1250987"></a>

## UE::Cook::FCookDependency::GetPackageName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 416 · function

```
FName UE::Cook::FCookDependency::GetPackageName() const
```

AST · строки 416–431

```
418 Операция — PRAGMA_DISABLE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
419 Выбор ветви — switch (GetType())
421   Ветка ECookDependency::TransitiveBuild
422     Возвращает TransitiveBuildData.PackageName
423   Ветка ECookDependency::Package
424     Возвращает NameData
425   Ветка ECookDependency::RedirectionTarget
426     Возвращает NameData
427   Ветка default
428     Возвращает NAME_None
429 Операция — ;
430 Операция — PRAGMA_RESTORE_SWITCH_UNHANDLED_ENUM_CASE_WARNINGS
```

<a id="sym-1250988"></a>

## UE::Cook::FCookDependency::IsAlsoAddRuntimeDependency

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 433 · function

```
bool UE::Cook::FCookDependency::IsAlsoAddRuntimeDependency() const
```

AST · строки 433–438

```
435 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
436 Возвращает Type == ECookDependency::TransitiveBuild ? TransitiveBuildData.bAlsoAddRuntimeDependency : false
437 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1250989"></a>

## UE::Cook::FCookDependency::GetSettingsObject

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 440 · function

```
const UObject * UE::Cook::FCookDependency::GetSettingsObject() const
```

AST · строки 440–443

```
442 Возвращает Type == ECookDependency::SettingsObject ? ObjectPtr : nullptr
```

<a id="sym-1250990"></a>

## UE::Cook::FCookDependency::GetClassPath

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 445 · function

```
FStringView UE::Cook::FCookDependency::GetClassPath() const
```

AST · строки 445–448

```
447 Возвращает Type == ECookDependency::NativeClass ? StringData : FStringView()
```

<a id="sym-1250991"></a>

## UE::Cook::FCookDependency::GetARFilter

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 450 · function

```
const FARFilter * UE::Cook::FCookDependency::GetARFilter() const
```

AST · строки 450–453

```
452 Возвращает Type == ECookDependency::AssetRegistryQuery ? ARFilter.Get() : nullptr
```

<a id="sym-1250992"></a>

## UE::Cook::FCookDependency::GetRawValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 455 · function

```
const uint8 * UE::Cook::FCookDependency::GetRawValue() const
```

AST · строки 455–458

```
457 Возвращает RawValue
```

<a id="sym-1250993"></a>

## UE::Cook::FCookDependency::GetHashValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 460 · function

```
const FBlake3Hash & UE::Cook::FCookDependency::GetHashValue() const
```

Границы Ctags · строки 460–463

```
462 Возвращает HashedValue
```

<a id="sym-1250994"></a>

## UE::Cook::FCookDependency::operator <

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 465 · function

```
bool UE::Cook::FCookDependency::operator <(const FCookDependency & Other) const
```

AST · строки 465–554

```
467 Если (static_cast<uint8>(Type) != static_cast<uint8>(Other.Type))
469   Возвращает static_cast<uint8>(Type) < static_cast<uint8>(Other.Type)
472 Выбор ветви — switch (Type)
474   Ветка ECookDependency::None
475     Возвращает false
476   Ветка ECookDependency::File
477   Ветка ECookDependency::NativeClass
478     Возвращает StringData.Compare(Other.StringData, ESearchCase::IgnoreCase) < 0
480   Ветка ECookDependency::ConsoleVariable
482     Если (ConsoleVariableData.IsValid() != Other.ConsoleVariableData.IsValid())
484       Возвращает !ConsoleVariableData.IsValid()
487     Если (ConsoleVariableData.IsValid())
489       Возвращает ConsoleVariableDataLessThan(*ConsoleVariableData, *Other.ConsoleVariableData)
492     Возвращает false
495   Ветка ECookDependency::Function
497     Объявляет — int32 Compare = FunctionData.Name.Compare(Other.FunctionData.Name);
498     Если (Compare != 0)
500       Возвращает Compare < 0
502     Объявляет — FMemoryView ViewA;
503     Объявляет — FMemoryView ViewB;
504     Объявляет — bool bHasViewA = FunctionData.Args.TryGetRangeView(ViewA);
505     Объявляет — bool bHasViewB = Other.FunctionData.Args.TryGetRangeView(ViewB);
506     Если ((!bHasViewA) | (!bHasViewB))
508       Возвращает bHasViewB
510     Возвращает ViewA.CompareBytes(ViewB) < 0
512   Ветка ECookDependency::TransitiveBuild
515     Объявляет — int32 Compare = TransitiveBuildData.PackageName.Compare(Other.TransitiveBuildData.PackageName);
516     Если (Compare != 0)
518       Возвращает Compare < 0
520     Возвращает false
522   Ветка ECookDependency::Package
523     Возвращает NameData.Compare(Other.NameData) < 0
524   Ветка ECookDependency::Config
525     Если (ConfigAccessData.IsValid() != Other.ConfigAccessData.IsValid())
527       Возвращает !ConfigAccessData.IsValid()
529     Если (!ConfigAccessData.IsValid())
531       Возвращает false
533     Возвращает ConfigAccessDataLessThan(*ConfigAccessData, *Other.ConfigAccessData)
534   Ветка ECookDependency::SettingsObject
536     Возвращает ObjectPtr < Other.ObjectPtr
537   Ветка ECookDependency::AssetRegistryQuery
538     Если (ARFilter.IsValid() != Other.ARFilter.IsValid())
540       Возвращает !ARFilter.IsValid()
542     Если (!ARFilter.IsValid())
544       Возвращает false
546     Возвращает ARFilterLessThan(*ARFilter, *Other.ARFilter)
547   Ветка ECookDependency::RedirectionTarget
548     Возвращает NameData.Compare(Other.NameData) < 0
549   Ветка ECookDependency::Count
550   Ветка default
551     Вызывает checkNoEntry()
552     Возвращает false
```

<a id="sym-1250995"></a>

## UE::Cook::FCookDependency::operator ==

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 556 · function

```
bool UE::Cook::FCookDependency::operator ==(const FCookDependency & Other) const
```

AST · строки 556–647

```
558 Если (static_cast<uint8>(Type) != static_cast<uint8>(Other.Type))
560   Возвращает false
563 Выбор ветви — switch (Type)
565   Ветка ECookDependency::None
566     Возвращает true
567   Ветка ECookDependency::File
568   Ветка ECookDependency::NativeClass
569     Возвращает StringData.Compare(Other.StringData, ESearchCase::IgnoreCase) == 0
571   Ветка ECookDependency::ConsoleVariable
573     Если (ConsoleVariableData.IsValid() != Other.ConsoleVariableData.IsValid())
575       Возвращает false
578     Если (!ConsoleVariableData.IsValid())
580       Возвращает true
583     Возвращает ConsoleVariableDataEqual(*ConsoleVariableData, *Other.ConsoleVariableData)
586   Ветка ECookDependency::Function
588     Если (FunctionData.Name.Compare(Other.FunctionData.Name) != 0)
590       Возвращает false
592     Объявляет — FMemoryView ViewA;
593     Объявляет — FMemoryView ViewB;
594     Объявляет — bool bHasViewA = FunctionData.Args.TryGetRangeView(ViewA);
595     Объявляет — bool bHasViewB = Other.FunctionData.Args.TryGetRangeView(ViewB);
596     Если (bHasViewA != bHasViewB)
598       Возвращает false
600     Возвращает ViewA.CompareBytes(ViewB) == 0
602   Ветка ECookDependency::TransitiveBuild
605     Объявляет — int32 Compare = TransitiveBuildData.PackageName.Compare(Other.TransitiveBuildData.PackageName);
606     Если (Compare != 0)
608       Возвращает false
610     Возвращает true
612   Ветка ECookDependency::Package
613     Возвращает NameData.Compare(Other.NameData) == 0
614   Ветка ECookDependency::Config
615     Если (ConfigAccessData.IsValid() != Other.ConfigAccessData.IsValid())
617       Возвращает false
619     Если (!ConfigAccessData.IsValid())
621       Возвращает true
623     Возвращает ConfigAccessDataEqual(*ConfigAccessData, *Other.ConfigAccessData)
624   Ветка ECookDependency::SettingsObject
626     Возвращает ObjectPtr == Other.ObjectPtr
627   Ветка ECookDependency::AssetRegistryQuery
629     Если (ARFilter.IsValid() != Other.ARFilter.IsValid())
631       Возвращает false
633     Если (!ARFilter.IsValid())
635       Возвращает true
638     Возвращает ARFilterEqual(*ARFilter, *Other.ARFilter)
640   Ветка ECookDependency::RedirectionTarget
641     Возвращает NameData.Compare(Other.NameData) == 0
642   Ветка ECookDependency::Count
643   Ветка default
644     Вызывает checkNoEntry()
645     Возвращает false
```

<a id="sym-1250996"></a>

## UE::Cook::FCookDependency::operator !=

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 649 · function

```
bool UE::Cook::FCookDependency::operator !=(const FCookDependency & Other) const
```

AST · строки 649–652

```
651 Возвращает !(*this == Other)
```

<a id="sym-1250997"></a>

## UE::Cook::FCookDependency::SetValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 654 · function

```
void UE::Cook::FCookDependency::SetValue(const FIoHash & Hash)
```

AST · строки 654–657

```
656 Вызывает SetValue(ConvertToHash(Hash))
```

<a id="sym-1250998"></a>

## UE::Cook::FCookDependency::SetValue

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 659 · function

```
void UE::Cook::FCookDependency::SetValue(const FUtf8String & String)
```

AST · строки 659–662

```
661 Вызывает SetValue(ConvertToHash(String))
```

<a id="sym-1250999"></a>

## UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::GetFName

Source/Runtime/CoreUObject/Public/Cooker/CookDependency.h, строка 669 · function

```
FName UE::Cook::Dependency::Private::FCookDependencyFunctionRegistration::GetFName()
```

Возвращает результат Name.Resolve без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 669–672

```
671 Возвращает Name.Resolve()
```

<a id="sym-1251000"></a>

## UE::Cook::FCookDependencyContext::FCookDependencyContext

Source/Runtime/CoreUObject/Public/Cooker/CookDependencyContext.h, строка 20 · prototype

```
UE::Cook::FCookDependencyContext::FCookDependencyContext(void * InHasher,TUniqueFunction<void (ELogVerbosity::Type,FString &&)> && InOnLog,TUniqueFunction<void (ELogVerbosity::Type)> && InOnInvalidated,FName InPackageName)
```

[Разбор связанной реализации](symbols-1239.md#sym-1238928)

Комментарий исходника

```
InHasher is void* to mask the implementation details of the hashbuilder. See Update function.
```

