# Записи 809001–810000

[По модулям](README.md) · [Предыдущий том](symbols-0809.md) · [Следующий том](symbols-0811.md)

<a id="sym-809001"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 408 · function

```
void UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryResponse(const FDCMMessage_DiscoveryResponse & InMessage,const TSharedRef<IMessageContext> & InContext)
```

AST · строки 408–447

```
411 Если (InContext->GetSender() == MessageEndpoint->GetAddress())
413   Завершает вызов без значения
419 Объявляет — const bool bAlreadyExists = DiscoveredEndpoints.ContainsByPredicate([Addr = InContext->GetSender()](const FDCEndpoint& Item) { return Item.Address == Addr; });
425 Если (bAlreadyExists)
427   Завершает вызов без значения
431 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Verbose, "MSG: received DiscoveryResponse from %ls @ %ls", *InMessage.Endpoint.Name, *InContext->GetSender().ToString())
434 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Log, "MSG: Discovered endpoint: name=%ls, addr=%ls", *InMessage.Endpoint.Name, *InContext->GetSender().ToString())
437 Объявляет — const FDCEndpoint& EndpointJoinedRef = DiscoveredEndpoints.Add_GetRef( { .Residence = InMessage.Residence, .Endpoint = InMessage.Endpoint, .Address = InContext->GetSender(), .LastActivityTime = GetLastActivityTime(), });
446 Вызывает OnEndpointJoined.Broadcast(EndpointJoinedRef)
```

<a id="sym-809002"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryResponse::__anon1451744f0502

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 420 · function

```
UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryResponse::__anon1451744f0502(const FDCEndpoint& Item)
```

Лямбда AST · строки 420–422

```
419 Захват лямбды — [Addr = InContext->GetSender()]
421 Возвращает Item.Address == Addr
```

<a id="sym-809003"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnHeartbeat

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 449 · function

```
void UE::nDisplay::Monitor::FDCMessenger::OnHeartbeat(const FDCMMessage_Heartbeat & InMessage,const TSharedRef<IMessageContext> & InContext)
```

AST · строки 449–462

```
452 Если (InContext->GetSender() == MessageEndpoint->GetAddress())
454   Завершает вызов без значения
457 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, VeryVerbose, "MSG: received Heartbeat from %ls", *InContext->GetSender().ToString())
460 Объявляет — const FMessageAddress& SenderAddress = InContext->GetSender();
461 Вызывает UpdateLastActivityTime(SenderAddress)
```

<a id="sym-809004"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnShutdown

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 464 · function

```
void UE::nDisplay::Monitor::FDCMessenger::OnShutdown(const FDCMMessage_Shutdown & InMessage,const TSharedRef<IMessageContext> & InContext)
```

AST · строки 464–488

```
467 Если (InContext->GetSender() == MessageEndpoint->GetAddress())
469   Завершает вызов без значения
472 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Verbose, "Got shutdown notification: addr=%ls", *InContext->GetSender().ToString())
475 Объявляет — const FMessageAddress& SenderAddress = InContext->GetSender();
476 Объявляет — const int32 EndpointIdx = GetEndpointIdx(SenderAddress);
477 Если (EndpointIdx == INDEX_NONE)
479   Завершает вызов без значения
483 Объявляет — FDCEndpoint EndpointLeft = MoveTemp(DiscoveredEndpoints[EndpointIdx]);
484 Вызывает DiscoveredEndpoints.RemoveAt(EndpointIdx)
487 Вызывает OnEndpointLeft.Broadcast(EndpointLeft, InMessage.Reason)
```

<a id="sym-809005"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnExecuteConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 490 · function

```
void UE::nDisplay::Monitor::FDCMessenger::OnExecuteConsoleCommand(const FDCMMessage_ExecuteConsoleCommand & InMessage,const TSharedRef<IMessageContext> & InContext)
```

AST · строки 490–507

```
493 Если (!OnConsoleCommand.IsBound())
495   Завершает вызов без значения
499 Объявляет — const FDCEndpoint* const RequestorEndpoint = GetEndpoint(InContext->GetSender());
500 Если (!RequestorEndpoint)
502   Завершает вызов без значения
506 Вызывает OnConsoleCommand.Execute(*RequestorEndpoint, InMessage.ExecutorName, InMessage.Command)
```

<a id="sym-809006"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnUserMessages

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorMessenger.cpp, строка 509 · function

```
void UE::nDisplay::Monitor::FDCMessenger::OnUserMessages(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

AST · строки 509–556

```
512 Если (InContext->GetSender() == MessageEndpoint->GetAddress())
514   Завершает вызов без значения
518 Если (!InContext->IsValid())
520   Завершает вызов без значения
524 Объявляет — const FMessageAddress& SenderAddress = InContext->GetSender();
525 Вызывает UpdateLastActivityTime(SenderAddress)
528 Объявляет — const FDCEndpoint* const Endpoint = GetEndpoint(SenderAddress);
529 Если (!Endpoint)
531   Завершает вызов без значения
535 Объявляет — const UScriptStruct* const MessageTypeInfo = InContext->GetMessageTypeInfo().Get();
536 Если (!MessageTypeInfo)
538   Завершает вызов без значения
542 Объявляет — const bool bIsUserMessage = MessageTypeInfo->IsChildOf(FDCMMessage::StaticStruct());
543 Если (!bIsUserMessage)
545   Завершает вызов без значения
549 Объявляет — const FDCMMessage* const Message = reinterpret_cast<const FDCMMessage*>(InContext->GetMessage());
550 Вызывает check(Message)
552 Вызывает UE_LOGF(LogDisplayClusterMonitorMsg, Verbose, "MSG: received user message '%ls' from '%ls'", *MessageTypeInfo->GetName() , *Endpoint->Endpoint.Name)
555 Вызывает CallUserFunction(MessageTypeInfo, *Endpoint, *Message)
```

<a id="sym-809007"></a>

## FDisplayClusterMonitorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.cpp, строка 9 · function

```
void FDisplayClusterMonitorModule::StartupModule()
```

AST · строки 9–16

```
11 Если (IDisplayCluster::IsAvailable())
13   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().AddRaw(this, &FDisplayClusterMonitorModule::OnDisplayClusterSessionStart)
14   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterEndSession().AddRaw(this, &FDisplayClusterMonitorModule::OnDisplayClusterSessionEnd)
```

<a id="sym-809008"></a>

## FDisplayClusterMonitorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.cpp, строка 18 · function

```
void FDisplayClusterMonitorModule::ShutdownModule()
```

AST · строки 18–28

```
20 Если (IDisplayCluster::IsAvailable())
22   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterStartSession().RemoveAll(this)
23   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterEndSession().RemoveAll(this)
27 Вызывает StopProviders()
```

<a id="sym-809009"></a>

## FDisplayClusterMonitorModule::StartProviders

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.cpp, строка 30 · function

```
void FDisplayClusterMonitorModule::StartProviders()
```

AST · строки 30–37

```
32 Если (!ProviderMedia)
34   Записывает в ProviderMedia значение MakeUnique<FDCMProviderMedia>()
35   Вызывает ProviderMedia->Start()
```

<a id="sym-809010"></a>

## FDisplayClusterMonitorModule::StopProviders

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.cpp, строка 39 · function

```
void FDisplayClusterMonitorModule::StopProviders()
```

AST · строки 39–46

```
41 Если (ProviderMedia)
43   Вызывает ProviderMedia->Stop()
44   Вызывает ProviderMedia.Reset()
```

<a id="sym-809011"></a>

## FDisplayClusterMonitorModule::OnDisplayClusterSessionStart

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.cpp, строка 48 · function

```
void FDisplayClusterMonitorModule::OnDisplayClusterSessionStart()
```

AST · строки 48–59

```
51 Объявляет — const bool bRunningClusterMode = (IDisplayCluster::Get().GetOperationMode() == EDisplayClusterOperationMode::Cluster);
52 Если (!bRunningClusterMode)
54   Завершает вызов без значения
58 Вызывает StartProviders()
```

<a id="sym-809012"></a>

## FDisplayClusterMonitorModule::OnDisplayClusterSessionEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.cpp, строка 61 · function

```
void FDisplayClusterMonitorModule::OnDisplayClusterSessionEnd()
```

Передаёт управление StopProviders без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–65

```
64 Вызывает StopProviders()
```

<a id="sym-809013"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.cpp, строка 67 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterMonitorModule,DisplayClusterMonitor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-809014"></a>

## FDisplayClusterMonitorModule::FDisplayClusterMonitorModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 24 · prototype

```
FDisplayClusterMonitorModule::FDisplayClusterMonitorModule()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809015"></a>

## FDisplayClusterMonitorModule::~FDisplayClusterMonitorModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 25 · prototype

```
FDisplayClusterMonitorModule::~FDisplayClusterMonitorModule()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809016"></a>

## FDisplayClusterMonitorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 30 · prototype

```
void FDisplayClusterMonitorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809007)

Комментарий исходника

```
~ Begin IModuleInterface Implementation
```

<a id="sym-809017"></a>

## FDisplayClusterMonitorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 31 · prototype

```
void FDisplayClusterMonitorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809008)

<a id="sym-809018"></a>

## FDisplayClusterMonitorModule::StartProviders

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 37 · prototype

```
void FDisplayClusterMonitorModule::StartProviders()
```

[Разбор связанной реализации](symbols-0810.md#sym-809009)

Комментарий исходника

```
Starts all observable providers that are managed by this module
```

<a id="sym-809019"></a>

## FDisplayClusterMonitorModule::StopProviders

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 40 · prototype

```
void FDisplayClusterMonitorModule::StopProviders()
```

[Разбор связанной реализации](symbols-0810.md#sym-809010)

Комментарий исходника

```
Stops all observable providers that are managed by this module
```

<a id="sym-809020"></a>

## FDisplayClusterMonitorModule::OnDisplayClusterSessionStart

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 45 · prototype

```
void FDisplayClusterMonitorModule::OnDisplayClusterSessionStart()
```

[Разбор связанной реализации](symbols-0810.md#sym-809011)

Комментарий исходника

```
Handles nDisplay session start event to initialize per-session internals
```

<a id="sym-809021"></a>

## FDisplayClusterMonitorModule::OnDisplayClusterSessionEnd

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorModule.h, строка 48 · prototype

```
void FDisplayClusterMonitorModule::OnDisplayClusterSessionEnd()
```

[Разбор связанной реализации](symbols-0810.md#sym-809012)

Комментарий исходника

```
Handles nDisplay session end event to release per-session internals
```

<a id="sym-809022"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::FDisplayClusterMonitorProviderBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderBase.cpp, строка 9 · function

```
UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::FDisplayClusterMonitorProviderBase()
```

AST · строки 9–12

```
10 Инициализирует — : Messenger(MakeUnique<FDCMessenger>())
11 Пустое тело функции.
```

<a id="sym-809023"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderBase.cpp, строка 14 · function

```
bool UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Start()
```

AST · строки 14–28

```
16 Если (!Messenger.IsValid())
18   Возвращает false
22 Объявляет — const FString EndpointName = GetMessengerName();
23 Объявляет — const TSet<EDCMessengerRole> EndpointRoles = { EDCMessengerRole::ObservablesProvider };
24 Вызывает Messenger->Start(EndpointName, EndpointRoles)
26 Объявляет — const bool bIsMessengerRunning = Messenger->IsRunning();
27 Возвращает bIsMessengerRunning
```

<a id="sym-809024"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderBase.cpp, строка 30 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Stop()
```

AST · строки 30–37

```
32 Если (Messenger)
34   Вызывает Messenger->Stop()
35   Вызывает Messenger.Reset()
```

<a id="sym-809025"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 29 · function

```
bool UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Start()
```

AST · строки 29–46

```
31 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "Starting media observables provider...")
33 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FDisplayClusterMonitorProviderMedia::OnEndFrame)
35 Вызывает Messenger->OnEndpointLeft.AddRaw(this, &FDisplayClusterMonitorProviderMedia::OnEndpointLeft)
36 Вызывает Messenger->OnEndpointTimeout.AddRaw(this, &FDisplayClusterMonitorProviderMedia::OnEndpointTimeout)
38 Вызывает Messenger->OnConsoleCommand.BindRaw(this, &FDisplayClusterMonitorProviderMedia::OnConsoleCommand)
40 Вызывает Messenger->OnMessage<FDCMMessage_NodeObservablesRequest>().AddRaw(this, &FDisplayClusterMonitorProviderMedia::OnNodeObservablesRequest)
41 Вызывает Messenger->OnMessage<FDCMMessage_StartSessionRequest>().AddRaw(this, &FDisplayClusterMonitorProviderMedia::OnStartSessionRequest)
42 Вызывает Messenger->OnMessage<FDCMMessage_StopSessionRequest>().AddRaw(this, &FDisplayClusterMonitorProviderMedia::OnStopSessionRequest)
43 Вызывает Messenger->OnMessage<FDCMMessage_ObservableControlRequest>().AddRaw(this, &FDisplayClusterMonitorProviderMedia::OnObservableControlRequest)
45 Возвращает Super::Start()
```

<a id="sym-809026"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 48 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Stop()
```

AST · строки 48–68

```
50 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "Shutting down media observables provider...")
52 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
54 Вызывает Messenger->OnEndpointLeft.RemoveAll(this)
55 Вызывает Messenger->OnEndpointTimeout.RemoveAll(this)
57 Вызывает Messenger->OnConsoleCommand.Unbind()
59 Вызывает Messenger->OnMessage<FDCMMessage_NodeObservablesRequest>().RemoveAll(this)
60 Вызывает Messenger->OnMessage<FDCMMessage_StartSessionRequest>().RemoveAll(this)
61 Вызывает Messenger->OnMessage<FDCMMessage_StopSessionRequest>().RemoveAll(this)
62 Вызывает Messenger->OnMessage<FDCMMessage_ObservableControlRequest>().RemoveAll(this)
65 Вызывает StopActiveSessions()
67 Вызывает Super::Stop()
```

<a id="sym-809027"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::CreateObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 70 · function

```
TSharedPtr<IMediaObservable> UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::CreateObservable(EDCObservableType InType,const FSourceInfo & SourceInfo)
```

AST · строки 70–92

```
73 Выбор ветви — switch (InType)
75   Ветка EDCObservableType::Backbuffer
76     Возвращает MakeShared<FMediaObservableBackbuffer>(SourceInfo.Id, SourceInfo.DisplayName, SourceInfo.ResourceName)
78   Ветка EDCObservableType::UI
79     Возвращает MakeShared<FMediaObservableUI>(SourceInfo.Id, SourceInfo.DisplayName, SourceInfo.ResourceName)
81   Ветка EDCObservableType::Viewport
82   Ветка EDCObservableType::ICVFXCamera
83   Ветка EDCObservableType::ICVFXCameraTile
84     Возвращает MakeShared<FMediaObservablePostRender>(SourceInfo.Id, SourceInfo.DisplayName, SourceInfo.ResourceName)
86   Ветка default
87     Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Warning, "'%ls' type has not been implemented yet", *StaticEnum<EDCObservableType>()->GetNameStringByValue(static_cast<int64>(InType)))
91 Возвращает nullptr
```

<a id="sym-809028"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnNodeObservablesRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 94 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnNodeObservablesRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_NodeObservablesRequest & InMessage)
```

Передаёт управление Messenger->Send с аргументами { InEndpoint.Address }, FDCMMessage_NodeObservablesResponse { .Observables = LastObservablesInfo, }. Сам вызов записан как отдельная инструкция.

AST · строки 94–102

```
97 Вызывает Messenger->Send({ InEndpoint.Address }, FDCMMessage_NodeObservablesResponse { .Observables = LastObservablesInfo, })
```

<a id="sym-809029"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStartSessionRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 104 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStartSessionRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_StartSessionRequest & InMessage)
```

AST · строки 104–163

```
106 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "Got StartSession request for observable '%ls'", *InMessage.ObservableId.ToString())
109 Объявляет — const FDCMMessage_StartSessionResponse ResponseError { .ObservableId = InMessage.ObservableId, .Result = EDCRequestResult::Fail, };
116 Объявляет — TMap<FGuid, TSharedPtr<IMediaObservable>>& MonitorSessions = ActiveSessions.FindOrAdd(InEndpoint.Address);
119 Если (MonitorSessions.Contains(InMessage.ObservableId))
121   Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Warning, "Observable '%ls' is already running", *InMessage.ObservableId.ToString())
122   Вызывает Messenger->Send({ InEndpoint.Address }, ResponseError)
123   Завершает вызов без значения
127 Объявляет — auto CreateObservableImpl = [this](const FGuid& InObservableId) -> TSharedPtr<IMediaObservable> { // Search for the requested observable source, and instantiate the observable session for (const auto& [Type, SourceMap] : ActiveSources) { for (const auto& [SourceName, SourceInfo] : SourceMap) { if (SourceInfo.Id == InObservableId) { return CreateObservable(Type, SourceInfo); } } } return nullptr; };
145 Объявляет — TSharedPtr<IMediaObservable> Observable = CreateObservableImpl(InMessage.ObservableId);
146 Если (!Observable.IsValid())
148   Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Error, "Observable '%ls' not found, or could not start a session", *InMessage.ObservableId.ToString())
149   Вызывает Messenger->Send({ InEndpoint.Address }, ResponseError)
150   Завершает вызов без значения
154 Вызывает MonitorSessions.Emplace(InMessage.ObservableId, Observable)
157 Вызывает Messenger->Send({ InEndpoint.Address }, FDCMMessage_StartSessionResponse { .ObservableId = InMessage.ObservableId, .Result = EDCRequestResult::Ok, })
```

<a id="sym-809030"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStartSessionRequest::__anon2f0905f10102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 128 · function

```
TSharedPtr<IMediaObservable> UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStartSessionRequest::__anon2f0905f10102(const FGuid& InObservableId)
```

Лямбда AST · строки 128–142

```
127 Захват лямбды — [this]
130 Перебор — for (const auto& [Type, SourceMap] : ActiveSources)
132   Перебор — for (const auto& [SourceName, SourceInfo] : SourceMap)
134     Если (SourceInfo.Id == InObservableId)
136       Возвращает CreateObservable(Type, SourceInfo)
141 Возвращает nullptr
```

<a id="sym-809031"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStopSessionRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 165 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStopSessionRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_StopSessionRequest & InMessage)
```

AST · строки 165–219

```
167 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "Got StopSession request for observable '%ls'", *InMessage.ObservableId.ToString())
170 Объявляет — const FDCMMessage_StopSessionResponse ResponseError { .ObservableId = InMessage.ObservableId, .Result = EDCRequestResult::Fail, };
177 Объявляет — TMap<FGuid, TSharedPtr<IMediaObservable>>* MonitorSessions = ActiveSessions.Find(InEndpoint.Address);
178 Если (!MonitorSessions)
180   Вызывает Messenger->Send({ InEndpoint.Address }, ResponseError)
181   Завершает вызов без значения
185 Объявляет — TSharedPtr<IMediaObservable>* FoundSession = MonitorSessions->Find(InMessage.ObservableId);
186 Если (!FoundSession)
188   Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Warning, "Session '%ls' not found", *InMessage.ObservableId.ToString())
189   Вызывает Messenger->Send({ InEndpoint.Address }, ResponseError)
190   Завершает вызов без значения
194 Если (!FoundSession->IsValid())
196   Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Warning, "Session '%ls' has invalid state", *InMessage.ObservableId.ToString())
197   Вызывает Messenger->Send({ InEndpoint.Address }, ResponseError)
198   Завершает вызов без значения
202 Вызывает (*FoundSession)->StopCapture()
205 Вызывает MonitorSessions->Remove(InMessage.ObservableId)
206 Если (MonitorSessions->IsEmpty())
209   Вызывает ActiveSessions.Remove(InEndpoint.Address)
213 Вызывает Messenger->Send({ InEndpoint.Address }, FDCMMessage_StopSessionResponse { .ObservableId = InMessage.ObservableId, .Result = EDCRequestResult::Ok, })
```

<a id="sym-809032"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnObservableControlRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 221 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnObservableControlRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_ObservableControlRequest & InMessage)
```

AST · строки 221–276

```
223 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "Got CTRL request for observable '%ls'", *InMessage.ObservableId.ToString())
226 Объявляет — const FDCMMessage_ObservableControlResponse ResponseError { .ObservableId = InMessage.ObservableId, .Result = EDCRequestResult::Fail, };
233 Объявляет — TMap<FGuid, TSharedPtr<IMediaObservable>>& MonitorSessions = ActiveSessions.FindOrAdd(InEndpoint.Address);
236 Объявляет — TSharedPtr<IMediaObservable>* FoundSession = MonitorSessions.Find(InMessage.ObservableId);
237 Если (!FoundSession || !FoundSession->IsValid())
239   Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Error, "Observable '%ls' has no active session", *InMessage.ObservableId.ToString())
240   Вызывает Messenger->Send({ InEndpoint.Address }, ResponseError)
241   Завершает вызов без значения
245 Объявляет — bool bResult = false;
246 Выбор ветви — switch (InMessage.Command)
248   Ветка EDCControlCommand::Play
249     Записывает в bResult значение (*FoundSession)->StartCapture()
250     Выходит из ближайшего цикла или switch — break;
252   Ветка EDCControlCommand::Pause
253     Записывает в bResult значение true
254     Выходит из ближайшего цикла или switch — break;
256   Ветка EDCControlCommand::Stop
257     Вызывает (*FoundSession)->StopCapture()
258     Записывает в bResult значение true
259     Выходит из ближайшего цикла или switch — break;
262 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "CTRL request '%ls' for observable '%ls'/'%ls' %ls", *StaticEnum<EDCControlCommand>()->GetNameStringByValue(static_cast<int64>(InMessage.Command)), *InMessage.ObservableId.ToString(), *(*FoundSession)->GetName(), bResult ? TEXT("was handled successfully") : TEXT("failed!") )
270 Вызывает Messenger->Send({ InEndpoint.Address }, FDCMMessage_ObservableControlResponse { .ObservableId = InMessage.ObservableId, .Result = (bResult ? EDCRequestResult::Ok : EDCRequestResult::Fail), })
```

<a id="sym-809033"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 278 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointLeft(const FDCEndpoint & InEndpoint,const FString & InReason)
```

AST · строки 278–284

```
280 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "Client '%ls@%ls' has left: %ls", *InEndpoint.Endpoint.Name, *InEndpoint.Address.ToString(), *InReason)
283 Вызывает DeleteClientData(InEndpoint.Address)
```

<a id="sym-809034"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 286 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointTimeout(const FDCEndpoint & InEndpoint)
```

AST · строки 286–292

```
288 Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Log, "Client '%ls@%ls' has timed out", *InEndpoint.Endpoint.Name, *InEndpoint.Address.ToString())
291 Вызывает DeleteClientData(InEndpoint.Address)
```

<a id="sym-809035"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 294 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndFrame()
```

AST · строки 294–376

```
297 Если (UE_GET_LOG_VERBOSITY(LogDisplayClusterMonitorProviderMedia) >= ELogVerbosity::VeryVerbose)
299   Объявляет — int32 SessionsNum = 0;
300   Перебор — for (const auto& [Monitor, SessionMap] : ActiveSessions)
302     Объявляет — const int32 ClientSessions = SessionMap.Num();
303     Обновляет SessionsNum операцией += с ClientSessions
305     Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, VeryVerbose, "Client %ls sessions: %d", *Monitor.ToString(), ClientSessions)
308   Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, VeryVerbose, "Active sessions: %d", SessionsNum)
312 Объявляет — const IDisplayClusterRenderManager* const RenderMgr = IDisplayCluster::Get().GetRenderMgr();
313 Если (!RenderMgr)
315   Завершает вызов без значения
319 Объявляет — const IDisplayClusterViewportManager* const ViewportMgr = RenderMgr->GetViewportManager();
320 Если (!ViewportMgr)
322   Завершает вызов без значения
326 Объявляет — const TArrayView<TSharedPtr<IDisplayClusterViewport>> Viewports = ViewportMgr->GetCurrentRenderFrameViewports();
327 Перебор — for (const TSharedPtr<IDisplayClusterViewport>& Viewport : Viewports)
330   Если (!Viewport.IsValid())
332     Переходит к следующей итерации — continue;
336   Если (Viewport->GetContexts().Num() < 1)
338     Переходит к следующей итерации — continue;
342   Если (Viewport->GetContexts()[0].bDisableRender)
344     Переходит к следующей итерации — continue;
348   Объявляет — const EDisplayClusterViewportFlags Flags = Viewport->GetViewportFlags();
349   Выбор ветви — switch (Flags)
351     Ветка EDisplayClusterViewportFlags::None
352       Вызывает EvaluateViewport(Viewport)
353       Выходит из ближайшего цикла или switch — break;
355     Ветка EDisplayClusterViewportFlags::ICVFX_InnerFrustum
356       Вызывает EvaluateICVFXCamera(Viewport)
357       Выходит из ближайшего цикла или switch — break;
359     Ветка EDisplayClusterViewportFlags::ICVFX_InnerFrustum | EDisplayClusterViewportFlags::TileViewport
360       Вызывает EvaluateICVFXCameraTile(Viewport)
361       Выходит из ближайшего цикла или switch — break;
363     Ветка default
364       Выходит из ближайшего цикла или switch — break;
369 Вызывает EvaluateUI()
372 Вызывает EvaluateBackbuffer()
375 Вызывает PropagateSourceInfo()
```

<a id="sym-809036"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 378 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnConsoleCommand(const FDCEndpoint & InSenderEndpoint,const FString & InExecutorName,const FString & InCommand)
```

Передаёт управление FDisplayClusterConsoleExec::Exec с аргументами InExecutorName, InCommand. Сам вызов записан как отдельная инструкция.

AST · строки 378–381

```
380 Вызывает FDisplayClusterConsoleExec::Exec(InExecutorName, InCommand)
```

<a id="sym-809037"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 383 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateViewport(const TSharedPtr<IDisplayClusterViewport> & InViewport)
```

AST · строки 383–426

```
385 Объявляет — const FString SourceName = InViewport->GetId();
386 Объявляет — const FIntPoint CurrentSize = InViewport->GetContexts()[0].ContextSize;
389 Если (CurrentSize.GetMin() < 1)
391   Завершает вызов без значения
395 Объявляет — TMap<FString, FSourceInfo>& Sources = ActiveSources.FindOrAdd(EDCObservableType::Viewport);
396 Объявляет — FSourceInfo* FoundItem = Sources.Find(SourceName);
399 Если (!FoundItem)
401   Вызывает Sources.Emplace(SourceName, FSourceInfo { .Id = FGuid::NewGuid(), .DisplayName = InViewport->GetBaseId(), .ResourceName = SourceName, .Size = CurrentSize, .Status = ESourceStatus::New, })
411   Завершает вызов без значения
415 Если (CurrentSize == FoundItem->Size)
417   Записывает в FoundItem->Status значение ESourceStatus::Unchanged
418   Завершает вызов без значения
420 Иначе
422   Записывает в FoundItem->Size значение CurrentSize
423   Записывает в FoundItem->Status значение ESourceStatus::Updated
424   Завершает вызов без значения
```

<a id="sym-809038"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 428 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCamera(const TSharedPtr<IDisplayClusterViewport> & InViewport)
```

AST · строки 428–475

```
430 Если (InViewport->GetRenderSettings().TileSettings.GetType() != EDisplayClusterViewportTileType::None)
432   Завершает вызов без значения
435 Объявляет — const FString SourceName = InViewport->GetId();
436 Объявляет — const FIntPoint CurrentSize = InViewport->GetContexts()[0].ContextSize;
439 Если (CurrentSize.GetMin() < 1)
441   Завершает вызов без значения
445 Объявляет — TMap<FString, FSourceInfo>& Sources = ActiveSources.FindOrAdd(EDCObservableType::ICVFXCamera);
446 Объявляет — FSourceInfo* FoundItem = Sources.Find(SourceName);
449 Если (!FoundItem)
451   Вызывает Sources.Emplace(SourceName, FSourceInfo { .Id = FGuid::NewGuid(), .DisplayName = InViewport->GetBaseId(), .ResourceName = SourceName, .Size = CurrentSize, .Status = ESourceStatus::New, })
460   Завершает вызов без значения
464 Если (CurrentSize == FoundItem->Size)
466   Записывает в FoundItem->Status значение ESourceStatus::Unchanged
467   Завершает вызов без значения
469 Иначе
471   Записывает в FoundItem->Size значение CurrentSize
472   Записывает в FoundItem->Status значение ESourceStatus::Updated
473   Завершает вызов без значения
```

<a id="sym-809039"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCameraTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 477 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCameraTile(const TSharedPtr<IDisplayClusterViewport> & InViewport)
```

AST · строки 477–528

```
479 Если (InViewport->GetRenderSettings().TileSettings.GetType() != EDisplayClusterViewportTileType::Tile)
481   Завершает вызов без значения
484 Объявляет — const FString SourceName = InViewport->GetId();
485 Объявляет — const FIntPoint CurrentSize = InViewport->GetContexts()[0].ContextSize;
488 Если (CurrentSize.GetMin() < 1)
490   Завершает вызов без значения
494 Объявляет — TMap<FString, FSourceInfo>& Sources = ActiveSources.FindOrAdd(EDCObservableType::ICVFXCameraTile);
495 Объявляет — FSourceInfo* FoundItem = Sources.Find(SourceName);
498 Если (!FoundItem)
500   Объявляет — const FIntPoint& TilePos = InViewport->GetRenderSettings().TileSettings.GetPos();
502   Вызывает Sources.Emplace(SourceName, FSourceInfo { .Id = FGuid::NewGuid(), .DisplayName = FString::Printf(TEXT("Tile [%d:%d]"), TilePos.X, TilePos.Y), .ResourceName = SourceName, .Size = CurrentSize, .ParentName = InViewport->GetBaseId(), .TilePos = TilePos, .Status = ESourceStatus::New, })
513   Завершает вызов без значения
517 Если (CurrentSize == FoundItem->Size)
519   Записывает в FoundItem->Status значение ESourceStatus::Unchanged
520   Завершает вызов без значения
522 Иначе
524   Записывает в FoundItem->Size значение CurrentSize
525   Записывает в FoundItem->Status значение ESourceStatus::Updated
526   Завершает вызов без значения
```

<a id="sym-809040"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateUI

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 530 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateUI()
```

AST · строки 530–585

```
533 Объявляет — const IDisplayClusterRenderManager* const RenderMgr = IDisplayCluster::Get().GetRenderMgr();
534 Если (!RenderMgr)
536   Завершает вызов без значения
540 Объявляет — IDisplayClusterGUILayerController& GuiCtrl = RenderMgr->GetGuiLayerController();
541 Если (!GuiCtrl.IsEnabled())
543   Завершает вызов без значения
547 Объявляет — static const FString SourceName = TEXT("UI");
548 Объявляет — const FIntPoint CurrentSize = GuiCtrl.GetGuiLayerTextureSize();
551 Если (CurrentSize.GetMin() < 1)
553   Завершает вызов без значения
556 Объявляет — TMap<FString, FSourceInfo>& Sources = ActiveSources.FindOrAdd(EDCObservableType::UI);
557 Объявляет — FSourceInfo* FoundItem = Sources.Find(SourceName);
560 Если (!FoundItem)
562   Вызывает Sources.Emplace(SourceName, FSourceInfo { .Id = FGuid::NewGuid(), .DisplayName = SourceName, .Size = CurrentSize, .Status = ESourceStatus::New, })
570   Завершает вызов без значения
574 Если (CurrentSize == FoundItem->Size)
576   Записывает в FoundItem->Status значение ESourceStatus::Unchanged
577   Завершает вызов без значения
579 Иначе
581   Записывает в FoundItem->Size значение CurrentSize
582   Записывает в FoundItem->Status значение ESourceStatus::Updated
583   Завершает вызов без значения
```

<a id="sym-809041"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateBackbuffer

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 587 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateBackbuffer()
```

AST · строки 587–635

```
589 Если (!GEngine || !GEngine->GameViewport || !GEngine->GameViewport->Viewport)
591   Завершает вызов без значения
595 Объявляет — static const FString SourceName = TEXT("Backbuffer");
596 Объявляет — const FIntPoint CurrentSize = GEngine->GameViewport->Viewport->GetSizeXY();
599 Если (CurrentSize.GetMin() < 1)
601   Завершает вызов без значения
604 Объявляет — TMap<FString, FSourceInfo>& Sources = ActiveSources.FindOrAdd(EDCObservableType::Backbuffer);
605 Объявляет — FSourceInfo* FoundItem = Sources.Find(SourceName);
608 Если (!FoundItem)
610   Вызывает Sources.Emplace(SourceName, FSourceInfo { .Id = FGuid::NewGuid(), .DisplayName = SourceName, .ResourceName = SourceName, .Size = CurrentSize, .Status = ESourceStatus::New, })
620   Завершает вызов без значения
624 Если (CurrentSize == FoundItem->Size)
626   Записывает в FoundItem->Status значение ESourceStatus::Unchanged
627   Завершает вызов без значения
629 Иначе
631   Записывает в FoundItem->Size значение CurrentSize
632   Записывает в FoundItem->Status значение ESourceStatus::Updated
633   Завершает вызов без значения
```

<a id="sym-809042"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::PropagateSourceInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 637 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::PropagateSourceInfo()
```

AST · строки 637–721

```
639 Объявляет — FDCMData_NodeObservables NodeObservablesData;
642 Цикл — for (auto TypeIt = ActiveSources.CreateIterator(); TypeIt; ++TypeIt)
645   Цикл — for (auto SrcIt = TypeIt.Value().CreateIterator(); SrcIt; ++SrcIt)
648     Объявляет — FDCMData_ObservableInfo SourceInfo { .Type = TypeIt.Key(), .Id = SrcIt.Value().Id, .Name = SrcIt.Value().DisplayName, .Resolution = SrcIt.Value().Size, .ParentName = SrcIt.Value().ParentName.Get(FString()), .TilePos = SrcIt.Value().TilePos.Get(FDCMData_ObservableInfo::InvalidTilePos) };
659     Выбор ветви — switch (SrcIt.Value().Status)
661       Ветка ESourceStatus::Unchanged
662         Вызывает NodeObservablesData.ObservablesUnchanged.Add(MoveTemp(SourceInfo))
663         Выходит из ближайшего цикла или switch — break;
665       Ветка ESourceStatus::Updated
666         Вызывает NodeObservablesData.ObservablesUpdated.Add(MoveTemp(SourceInfo))
667         Выходит из ближайшего цикла или switch — break;
669       Ветка ESourceStatus::New
670         Вызывает NodeObservablesData.ObservablesAdded.Add(MoveTemp(SourceInfo))
671         Выходит из ближайшего цикла или switch — break;
673       Ветка ESourceStatus::Removed
674         Вызывает NodeObservablesData.ObservablesRemoved.Add(MoveTemp(SourceInfo))
675         Выходит из ближайшего цикла или switch — break;
677       Ветка default
679         Выходит из ближайшего цикла или switch — break;
684     Если (SrcIt.Value().Status == ESourceStatus::Removed)
686       Вызывает SrcIt.RemoveCurrent()
688     Иначе
690       Записывает в SrcIt.Value().Status значение ESourceStatus::Removed
696 Объявляет — const bool bPropagationRequired = ( NodeObservablesData.ObservablesAdded.Num() > 0 || NodeObservablesData.ObservablesRemoved.Num() > 0 || NodeObservablesData.ObservablesUpdated.Num() > 0);
702 Если (bPropagationRequired)
704   Вызывает UE_LOGF(LogDisplayClusterMonitorProviderMedia, Verbose, "Sending media observables update: added=%d, removed=%d, updated=%d, unchanged=%d", NodeObservablesData.ObservablesAdded.Num(), NodeObservablesData.ObservablesRemoved.Num(), NodeObservablesData.ObservablesUpdated.Num(), NodeObservablesData.ObservablesUnchanged.Num())
711   Записывает в LastObservablesInfo значение NodeObservablesData
714   Объявляет — const TSet<EDCMessengerRole> RecipientRoles = { EDCMessengerRole::Monitor };
715   Вызывает Messenger->SendToRoles(RecipientRoles, FDCMMessage_NodeObservablesNotification { .Observables = MoveTemp(NodeObservablesData), })
```

<a id="sym-809043"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::DeleteClientData

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 723 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::DeleteClientData(const FMessageAddress & ClientAddress)
```

AST · строки 723–737

```
726 Если (TMap<FGuid, TSharedPtr<IMediaObservable>>* ClientSessions = ActiveSessions.Find(ClientAddress))
729   Перебор — for (auto& [Id, Session] : *ClientSessions)
731     Вызывает Session->StopCapture()
735   Вызывает ActiveSessions.Remove(ClientAddress)
```

<a id="sym-809044"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::StopActiveSessions

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.cpp, строка 739 · function

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::StopActiveSessions()
```

AST · строки 739–752

```
742 Перебор — for (auto& [MonitorAddr, MonitorSessions] : ActiveSessions)
744   Перебор — for (auto& [Id, Session] : MonitorSessions)
746     Вызывает Session->StopCapture()
751 Вызывает ActiveSessions.Empty()
```

<a id="sym-809045"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::FDisplayClusterMonitorProviderMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 27 · prototype

```
UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::FDisplayClusterMonitorProviderMedia()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809046"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::~FDisplayClusterMonitorProviderMedia

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 28 · prototype

```
UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::~FDisplayClusterMonitorProviderMedia()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809047"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 33 · prototype

```
bool UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Start()
```

[Разбор связанной реализации](symbols-0810.md#sym-809025)

Комментарий исходника

```
~ Begin FDisplayClusterMonitorProviderBase
```

<a id="sym-809048"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 34 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::Stop()
```

[Разбор связанной реализации](symbols-0810.md#sym-809026)

<a id="sym-809049"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::GetMessengerName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 36 · function

```
FString UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::GetMessengerName() const
```

Возвращает результат TEXT с аргументами "MediaObservablesMessenger". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает TEXT("MediaObservablesMessenger")
```

<a id="sym-809050"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::CreateObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 83 · prototype

```
TSharedPtr<IMediaObservable> UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::CreateObservable(EDCObservableType InType,const FSourceInfo & SourceInfo)
```

[Разбор связанной реализации](symbols-0810.md#sym-809027)

Комментарий исходника

```
Factory method to create an observable of specific type
```

<a id="sym-809051"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnNodeObservablesRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 88 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnNodeObservablesRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_NodeObservablesRequest & InMessage)
```

[Разбор связанной реализации](symbols-0810.md#sym-809028)

Комментарий исходника

```
Handles remote requests to provide the list of available observables
```

<a id="sym-809052"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStartSessionRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 91 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStartSessionRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_StartSessionRequest & InMessage)
```

[Разбор связанной реализации](symbols-0810.md#sym-809029)

Комментарий исходника

```
Handles remote requests to start observation sessions
```

<a id="sym-809053"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStopSessionRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 94 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnStopSessionRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_StopSessionRequest & InMessage)
```

[Разбор связанной реализации](symbols-0810.md#sym-809031)

Комментарий исходника

```
Handles remote requests to stop observation sessions
```

<a id="sym-809054"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnObservableControlRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 97 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnObservableControlRequest(const FDCEndpoint & InEndpoint,const FDCMMessage_ObservableControlRequest & InMessage)
```

[Разбор связанной реализации](symbols-0810.md#sym-809032)

Комментарий исходника

```
Handles session control commands
```

<a id="sym-809055"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 100 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointLeft(const FDCEndpoint & InEndpoint,const FString & InReason)
```

[Разбор связанной реализации](symbols-0810.md#sym-809033)

Комментарий исходника

```
Handles an endpoint leaving the cluster
```

<a id="sym-809056"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 103 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndpointTimeout(const FDCEndpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0810.md#sym-809034)

Комментарий исходника

```
Handles an endpoint timeout
```

<a id="sym-809057"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 106 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnEndFrame()
```

[Разбор связанной реализации](symbols-0810.md#sym-809035)

Комментарий исходника

```
Handles end frame (game thread)
```

<a id="sym-809058"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 109 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::OnConsoleCommand(const FDCEndpoint & InSenderEndpoint,const FString & InExecutorName,const FString & InCommand)
```

[Разбор связанной реализации](symbols-0810.md#sym-809036)

Комментарий исходника

```
Handles remote console commands
```

<a id="sym-809059"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 114 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateViewport(const TSharedPtr<IDisplayClusterViewport> & InViewport)
```

[Разбор связанной реализации](symbols-0810.md#sym-809037)

Комментарий исходника

```
Evaluates regular viewports
```

<a id="sym-809060"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 117 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCamera(const TSharedPtr<IDisplayClusterViewport> & InViewport)
```

[Разбор связанной реализации](symbols-0810.md#sym-809038)

Комментарий исходника

```
Evaluates ICVFX cameras
```

<a id="sym-809061"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCameraTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 120 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateICVFXCameraTile(const TSharedPtr<IDisplayClusterViewport> & InViewport)
```

[Разбор связанной реализации](symbols-0810.md#sym-809039)

Комментарий исходника

```
Evaluates ICVFX camera tiles
```

<a id="sym-809062"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateUI

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 123 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateUI()
```

[Разбор связанной реализации](symbols-0810.md#sym-809040)

Комментарий исходника

```
Evaluates the GUI layer
```

<a id="sym-809063"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateBackbuffer

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 126 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::EvaluateBackbuffer()
```

[Разбор связанной реализации](symbols-0810.md#sym-809041)

Комментарий исходника

```
Evaluates the backbuffer
```

<a id="sym-809064"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::PropagateSourceInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 129 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::PropagateSourceInfo()
```

[Разбор связанной реализации](symbols-0810.md#sym-809042)

Комментарий исходника

```
Propaages data to the monitors
```

<a id="sym-809065"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::DeleteClientData

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 132 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::DeleteClientData(const FMessageAddress & ClientAddress)
```

[Разбор связанной реализации](symbols-0810.md#sym-809043)

Комментарий исходника

```
Removes all client's data from internal storage
```

<a id="sym-809066"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::StopActiveSessions

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/DisplayClusterMonitorProviderMedia.h, строка 135 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderMedia::StopActiveSessions()
```

[Разбор связанной реализации](symbols-0810.md#sym-809044)

Комментарий исходника

```
Terminates all active sessions
```

<a id="sym-809067"></a>

## UE::nDisplay::Monitor::IMediaObservable::~IMediaObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/IMediaObservable.h, строка 20 · prototype

```
UE::nDisplay::Monitor::IMediaObservable::~IMediaObservable()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809068"></a>

## UE::nDisplay::Monitor::IMediaObservable::GetId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/IMediaObservable.h, строка 25 · prototype

```
FGuid UE::nDisplay::Monitor::IMediaObservable::GetId() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809069"></a>

## UE::nDisplay::Monitor::IMediaObservable::GetName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/IMediaObservable.h, строка 28 · prototype

```
FString UE::nDisplay::Monitor::IMediaObservable::GetName() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809070"></a>

## UE::nDisplay::Monitor::IMediaObservable::GetResourceId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/IMediaObservable.h, строка 31 · prototype

```
FString UE::nDisplay::Monitor::IMediaObservable::GetResourceId() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809071"></a>

## UE::nDisplay::Monitor::IMediaObservable::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/IMediaObservable.h, строка 34 · prototype

```
bool UE::nDisplay::Monitor::IMediaObservable::StartCapture()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809072"></a>

## UE::nDisplay::Monitor::IMediaObservable::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/IMediaObservable.h, строка 37 · prototype

```
void UE::nDisplay::Monitor::IMediaObservable::StopCapture()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809073"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::FMediaObservableBackbuffer

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.cpp, строка 21 · function

```
UE::nDisplay::Monitor::FMediaObservableBackbuffer::FMediaObservableBackbuffer(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

AST · строки 21–24

```
22 Инициализирует — : Super(InObservableId, InObservableName, InResourceId)
23 Пустое тело функции.
```

<a id="sym-809074"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.cpp, строка 26 · function

```
bool UE::nDisplay::Monitor::FMediaObservableBackbuffer::StartCapture()
```

AST · строки 26–36

```
28 Объявляет — const bool bStarted = Super::StartCapture();
30 Если (bStarted)
32   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().AddRaw(this, &FMediaObservableBackbuffer::OnPostBackbufferUpdated_RenderThread)
35 Возвращает bStarted
```

<a id="sym-809075"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.cpp, строка 38 · function

```
void UE::nDisplay::Monitor::FMediaObservableBackbuffer::StopCapture()
```

AST · строки 38–42

```
40 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().RemoveAll(this)
41 Вызывает Super::StopCapture()
```

<a id="sym-809076"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::OnPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.cpp, строка 44 · function

```
void UE::nDisplay::Monitor::FMediaObservableBackbuffer::OnPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

AST · строки 44–69

```
46 Если (!Viewport)
48   Завершает вызов без значения
52 Если (FRHITexture* const BackbufferTexture = Viewport->GetRenderTargetTexture())
54   Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
57   Объявляет — FRDGTextureRef BackbufferTextureRef = RegisterExternalTexture(GraphBuilder, BackbufferTexture, TEXT("DCObservableBackbuffer"));
58   Объявляет — const FIntRect TextureRegion = { FIntPoint::ZeroValue, BackbufferTextureRef->Desc.Extent };
59   Объявляет — const FMediaOutputTextureInfo TextureInfo{ BackbufferTextureRef, TextureRegion };
61   Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, VeryVerbose, "'%ls' capturing backbuffer of size %dx%d", *GetName(), BackbufferTextureRef->Desc.Extent.X, BackbufferTextureRef->Desc.Extent.Y)
65   Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
67   Вызывает GraphBuilder.Execute()
```

<a id="sym-809077"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.cpp, строка 71 · function

```
FIntPoint UE::nDisplay::Monitor::FMediaObservableBackbuffer::GetCaptureSize() const
```

AST · строки 71–81

```
74 Если (GEngine && GEngine->GameViewport && GEngine->GameViewport->Viewport)
76   Объявляет — const FIntPoint Size = GEngine->GameViewport->Viewport->GetSizeXY();
77   Возвращает Size
80 Возвращает FIntPoint::ZeroValue
```

<a id="sym-809078"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::FMediaObservableBackbuffer

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.h, строка 25 · prototype

```
UE::nDisplay::Monitor::FMediaObservableBackbuffer::FMediaObservableBackbuffer(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809073)

<a id="sym-809079"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::~FMediaObservableBackbuffer

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.h, строка 26 · prototype

```
UE::nDisplay::Monitor::FMediaObservableBackbuffer::~FMediaObservableBackbuffer()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809080"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.h, строка 31 · prototype

```
bool UE::nDisplay::Monitor::FMediaObservableBackbuffer::StartCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809074)

Комментарий исходника

```
~ Begin IMediaObservableBase interface
```

<a id="sym-809081"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.h, строка 32 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableBackbuffer::StopCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809075)

<a id="sym-809082"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.h, строка 38 · prototype

```
FIntPoint UE::nDisplay::Monitor::FMediaObservableBackbuffer::GetCaptureSize() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809077)

Комментарий исходника

```
Returns backbuffer size
```

<a id="sym-809083"></a>

## UE::nDisplay::Monitor::FMediaObservableBackbuffer::OnPostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBackbuffer.h, строка 44 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableBackbuffer::OnPostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0810.md#sym-809076)

Комментарий исходника

```
Handles the backbuffer updates. When it's called, we can safely grab
the current frame output and stream it out.
```

<a id="sym-809084"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::FMediaObservableBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 18 · function

```
UE::nDisplay::Monitor::FMediaObservableBase::FMediaObservableBase(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

AST · строки 18–25

```
19 Инициализирует — : ObservableId(InObservableId) , ObservableName(InObservableName) , ResourceId(InResourceId) , MediaOutput(NewObject<UNDIMediaOutput>())
24 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostTick().AddRaw(this, &FMediaObservableBase::OnPostClusterTick)
```

<a id="sym-809085"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::~FMediaObservableBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 27 · function

```
UE::nDisplay::Monitor::FMediaObservableBase::~FMediaObservableBase()
```

AST · строки 27–30

```
29 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostTick().RemoveAll(this)
```

<a id="sym-809086"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 32 · function

```
void UE::nDisplay::Monitor::FMediaObservableBase::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 32–36

```
34 Вызывает Collector.AddReferencedObject(MediaOutput)
35 Вызывает Collector.AddReferencedObject(MediaCapture)
```

<a id="sym-809087"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 38 · function

```
bool UE::nDisplay::Monitor::FMediaObservableBase::StartCapture()
```

AST · строки 38–62

```
41 Если (MediaCapture && bWasCaptureStarted)
43   Возвращает true
47 Записывает в MediaOutput->SourceName значение GenerateMediaSourceName()
50 Записывает в MediaCapture значение MediaOutput->CreateMediaCapture()
51 Если (!IsValid(MediaCapture))
53   Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, Error, "Failed to create MediaCapture '%ls'", *GetName())
54   Возвращает false
58 Вызывает MediaCapture->SetMediaOutput(MediaOutput)
59 Записывает в bWasCaptureStarted значение StartMediaCapture()
61 Возвращает bWasCaptureStarted
```

<a id="sym-809088"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 64 · function

```
void UE::nDisplay::Monitor::FMediaObservableBase::StopCapture()
```

AST · строки 64–73

```
67 Если (MediaCapture)
69   Вызывает MediaCapture->StopCapture(false)
70   Записывает в MediaCapture значение nullptr
71   Записывает в bWasCaptureStarted значение false
```

<a id="sym-809089"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::OnPostClusterTick

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 75 · function

```
void UE::nDisplay::Monitor::FMediaObservableBase::OnPostClusterTick()
```

AST · строки 75–125

```
77 Если (MediaCapture)
79   Объявляет — EMediaCaptureState MediaCaptureState = MediaCapture->GetState();
84   Если (MediaCaptureState == EMediaCaptureState::Capturing)
86     Объявляет — const FIntPoint LastSrcRegionIntPoint = LastSrcRegionSize.load().ToIntPoint();
87     Объявляет — const FIntPoint DesiredSize = MediaCapture->GetDesiredSize();
88     Объявляет — const bool bHasExportedAlready = (LastSrcRegionIntPoint != FIntPoint::ZeroValue);
89     Объявляет — const bool bDesiredSizeMatchesLastRegion = (DesiredSize == LastSrcRegionIntPoint);
90     Объявляет — const bool bDesiredSizeMatchesCustomRegion = (CustomResolution.X > 0 && CustomResolution.Y > 0 && DesiredSize == CustomResolution);
99     Если (bHasExportedAlready && !(bDesiredSizeMatchesLastRegion || bDesiredSizeMatchesCustomRegion))
101       Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, Log, "Stopping MediaCapture '%ls' because its DesiredSize (%d, %d) doesn't match the captured texture size (%d, %d)", *GetName(), DesiredSize.X, DesiredSize.Y, LastSrcRegionIntPoint.X, LastSrcRegionIntPoint.Y)
104       Вызывает MediaCapture->StopCapture(false /* bAllowPendingFrameToBeProcess */)
105       Записывает в MediaCaptureState значение MediaCapture->GetState()
109   Объявляет — const bool bMediaCaptureNeedsRestart = (MediaCaptureState == EMediaCaptureState::Error) || (MediaCaptureState == EMediaCaptureState::Stopped);
111   Если (!bWasCaptureStarted || bMediaCaptureNeedsRestart)
113     Объявляет — constexpr double Interval = 1.0;
114     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
116     Если (CurrentTime - LastRestartTimestamp > Interval)
118       Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, Log, "MediaCapture '%ls' is in error or stopped, restarting it.", *GetName())
120       Записывает в bWasCaptureStarted значение StartMediaCapture()
121       Записывает в LastRestartTimestamp значение CurrentTime
```

<a id="sym-809090"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::StartMediaCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 127 · function

```
bool UE::nDisplay::Monitor::FMediaObservableBase::StartMediaCapture()
```

AST · строки 127–173

```
129 Объявляет — FRHICaptureResourceDescription Descriptor;
131 Если (LastSrcRegionSize.load().ToIntPoint() == FIntPoint::ZeroValue)
133   Записывает в Descriptor.ResourceSize значение GetCaptureSize()
135 Иначе
137   Записывает в Descriptor.ResourceSize значение LastSrcRegionSize.load().ToIntPoint()
140 Если (Descriptor.ResourceSize == FIntPoint::ZeroValue)
142   Возвращает false
145 Объявляет — FMediaCaptureOptions MediaCaptureOptions;
146 Записывает в MediaCaptureOptions.NumberOfFramesToCapture значение -1
147 Записывает в MediaCaptureOptions.bAutoRestartOnSourceSizeChange значение false
148 Записывает в MediaCaptureOptions.bSkipFrameWhenRunningExpensiveTasks значение false
149 Записывает в MediaCaptureOptions.OverrunAction значение EMediaCaptureOverrunAction::Flush
152 Если (CustomResolution.X > 0 && CustomResolution.Y > 0)
154   Записывает в Descriptor.ResourceSize значение CustomResolution
155   Записывает в MediaCaptureOptions.Crop значение EMediaCaptureCroppingType::None
156   Записывает в MediaCaptureOptions.ResizeMethod значение EMediaCaptureResizeMethod::ResizeInRenderPass
159 Объявляет — const bool bCaptureStarted = MediaCapture->CaptureRHITexture(Descriptor, MediaCaptureOptions);
161 Если (bCaptureStarted)
163   Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, Log, "Started media capture: '%ls' (%d x %d)", *GetName(), Descriptor.ResourceSize.X, Descriptor.ResourceSize.Y)
166 Иначе
168   Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, Warning, "Couldn't start media capture '%ls' (%d x %d)", *GetName(), Descriptor.ResourceSize.X, Descriptor.ResourceSize.Y)
172 Возвращает bCaptureStarted
```

<a id="sym-809091"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GenerateMediaSourceName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 175 · function

```
FString UE::nDisplay::Monitor::FMediaObservableBase::GenerateMediaSourceName() const
```

AST · строки 175–184

```
178 Объявляет — FString MediaSourceName = GetName();
181 Вызывает MediaSourceName.ReplaceInline(TEXT(":"), TEXT(" "))
183 Возвращает MediaSourceName
```

<a id="sym-809092"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::ExportMediaData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 186 · function

```
void UE::nDisplay::Monitor::FMediaObservableBase::ExportMediaData_RenderThread(FRDGBuilder & GraphBuilder,const FMediaOutputTextureInfo & TextureInfo)
```

AST · строки 186–218

```
189 Если (!IsValid(MediaCapture))
191   Завершает вызов без значения
195 Если (!TextureInfo.IsValidData())
197   Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, Warning, "MediaObservable '%ls': wrong capture data on RT frame %llu", *GetName(), GFrameCounterRenderThread)
198   Завершает вызов без значения
203 Объявляет — const FIntPoint& SrcTextureSize = TextureInfo.Texture->Desc.Extent;
204 Объявляет — const FIntPoint SrcRegionSize = TextureInfo.Region.Size();
206 Записывает в LastSrcRegionSize значение FIntSize(SrcRegionSize)
208 Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, VeryVerbose, "MediaObservable '%ls': Requested texture export [size=%dx%d, rect=%dx%d, format=%u] on RT frame '%llu'...", *GetName(), SrcTextureSize.X, SrcTextureSize.Y, SrcRegionSize.X, SrcRegionSize.Y, (uint32)TextureInfo.Texture->Desc.Format, GFrameCounterRenderThread)
213 Объявляет — const bool bCaptureSucceeded = MediaCapture->TryCaptureImmediate_RenderThread(GraphBuilder, TextureInfo.Texture, TextureInfo.Region);
214 Если (!bCaptureSucceeded)
216   Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, Warning, "MediaCapture '%ls': failed to capture", *GetName())
```

<a id="sym-809093"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::FMediaOutputTextureInfo::IsValidData

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.cpp, строка 220 · function

```
bool UE::nDisplay::Monitor::FMediaObservableBase::FMediaOutputTextureInfo::IsValidData() const
```

Границы Ctags · строки 220–237

```
223 Если (!Texture)
225   Возвращает false
229 Объявляет — const FIntPoint RegionSize = Region.Size();
230 Объявляет — const bool bCorrectRegion = Region.Min.GetMin() >= 0 && RegionSize.GetMin() > 0 && (Region.Min.X + RegionSize.X) <= Texture->Desc.Extent.X && (Region.Min.Y + RegionSize.Y) <= Texture->Desc.Extent.Y;
236 Возвращает bCorrectRegion
```

<a id="sym-809094"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::FMediaObservableBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 29 · prototype

```
UE::nDisplay::Monitor::FMediaObservableBase::FMediaObservableBase(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809084)

<a id="sym-809095"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::~FMediaObservableBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 30 · prototype

```
UE::nDisplay::Monitor::FMediaObservableBase::~FMediaObservableBase()
```

[Разбор связанной реализации](symbols-0810.md#sym-809085)

<a id="sym-809096"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GetId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 36 · function

```
FGuid UE::nDisplay::Monitor::FMediaObservableBase::GetId() const
```

AST · строки 36–39

```
38 Возвращает ObservableId
```

<a id="sym-809097"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GetName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 41 · function

```
FString UE::nDisplay::Monitor::FMediaObservableBase::GetName() const
```

AST · строки 41–44

```
43 Возвращает ObservableName
```

<a id="sym-809098"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GetResourceId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 46 · function

```
FString UE::nDisplay::Monitor::FMediaObservableBase::GetResourceId() const
```

AST · строки 46–49

```
48 Возвращает ResourceId
```

<a id="sym-809099"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 51 · prototype

```
bool UE::nDisplay::Monitor::FMediaObservableBase::StartCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809087)

<a id="sym-809100"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 52 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableBase::StopCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809088)

<a id="sym-809101"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 59 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0810.md#sym-809086)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-809102"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GetReferencerName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 60 · function

```
FString UE::nDisplay::Monitor::FMediaObservableBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMediaObservableBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает TEXT("FMediaObservableBase")
```

<a id="sym-809103"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::FMediaOutputTextureInfo::IsValidData

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 78 · prototype

```
bool UE::nDisplay::Monitor::FMediaObservableBase::FMediaOutputTextureInfo::IsValidData() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809093)

Комментарий исходника

```
Validates if capture request data is valid
```

<a id="sym-809104"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::OnPostClusterTick

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 84 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableBase::OnPostClusterTick()
```

[Разбор связанной реализации](symbols-0810.md#sym-809089)

Комментарий исходника

```
PostClusterTick event handler. It's used to restart capturing if needed
```

<a id="sym-809105"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::StartMediaCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 87 · prototype

```
bool UE::nDisplay::Monitor::FMediaObservableBase::StartMediaCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809090)

Комментарий исходника

```
Re-starts media capturing after failure
```

<a id="sym-809106"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GenerateMediaSourceName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 90 · prototype

```
FString UE::nDisplay::Monitor::FMediaObservableBase::GenerateMediaSourceName() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809091)

Комментарий исходника

```
Generates kind of unique media ID to use as media source name
```

<a id="sym-809107"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::ExportMediaData_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 93 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableBase::ExportMediaData_RenderThread(FRDGBuilder & GraphBuilder,const FMediaOutputTextureInfo & TextureInfo)
```

[Разбор связанной реализации](symbols-0810.md#sym-809092)

Комментарий исходника

```
Passes capture data request to the capture device
```

<a id="sym-809108"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 96 · prototype

```
FIntPoint UE::nDisplay::Monitor::FMediaObservableBase::GetCaptureSize() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809109"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::GetMediaOutput

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 99 · function

```
UNDIMediaOutput * UE::nDisplay::Monitor::FMediaObservableBase::GetMediaOutput() const
```

AST · строки 99–102

```
101 Возвращает MediaOutput
```

<a id="sym-809110"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::FIntSize::FIntSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 114 · function

```
UE::nDisplay::Monitor::FMediaObservableBase::FIntSize::FIntSize(int32 InX,int32 InY)
```

AST · строки 114–114

```
114 Инициализирует — : X(InX), Y(InY)
114 Пустое тело функции.
```

<a id="sym-809111"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::FIntSize::FIntSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 115 · function

```
UE::nDisplay::Monitor::FMediaObservableBase::FIntSize::FIntSize(const FIntPoint & IntPoint)
```

AST · строки 115–115

```
115 Инициализирует — : X(IntPoint.X), Y(IntPoint.Y)
115 Пустое тело функции.
```

<a id="sym-809112"></a>

## UE::nDisplay::Monitor::FMediaObservableBase::FIntSize::ToIntPoint

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableBase.h, строка 117 · function

```
FIntPoint UE::nDisplay::Monitor::FMediaObservableBase::FIntSize::ToIntPoint()
```

Возвращает результат FIntPoint с аргументами X, Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает FIntPoint(X, Y)
```

<a id="sym-809113"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::FMediaObservablePostRender

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.cpp, строка 23 · function

```
UE::nDisplay::Monitor::FMediaObservablePostRender::FMediaObservablePostRender(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

AST · строки 23–25

```
24 Инициализирует — : FMediaObservableBase(InObservableId, InObservableName, InResourceId)
25 Пустое тело функции.
```

<a id="sym-809114"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.cpp, строка 27 · function

```
bool UE::nDisplay::Monitor::FMediaObservablePostRender::StartCapture()
```

AST · строки 27–37

```
30 Объявляет — const bool bStarted = Super::StartCapture();
31 Если (bStarted)
33   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostRenderViewFamily_RenderThread().AddRaw(this, &FMediaObservablePostRender::OnPostRenderViewFamily_RenderThread)
36 Возвращает bStarted
```

<a id="sym-809115"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.cpp, строка 39 · function

```
void UE::nDisplay::Monitor::FMediaObservablePostRender::StopCapture()
```

AST · строки 39–46

```
42 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostRenderViewFamily_RenderThread().RemoveAll(this)
45 Вызывает Super::StopCapture()
```

<a id="sym-809116"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.cpp, строка 48 · function

```
FIntPoint UE::nDisplay::Monitor::FMediaObservablePostRender::GetCaptureSize() const
```

AST · строки 48–67

```
51 Если (const IDisplayClusterRenderManager* const RenderMgr = IDisplayCluster::Get().GetRenderMgr())
53   Если (const IDisplayClusterViewportManager* const ViewportMgr = RenderMgr->GetViewportManager())
55     Если (const IDisplayClusterViewport* const Viewport = ViewportMgr->FindViewport(GetResourceId()))
57       Объявляет — const TArray<FDisplayClusterViewport_Context>& Contexts = Viewport->GetContexts();
58       Если (Contexts.Num() > 0)
60         Возвращает Contexts[0].ContextSize
66 Возвращает FIntPoint::ZeroValue
```

<a id="sym-809117"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::OnPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.cpp, строка 69 · function

```
void UE::nDisplay::Monitor::FMediaObservablePostRender::OnPostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,const FSceneViewFamily &,const IDisplayClusterViewportProxy * ViewportProxy)
```

AST · строки 69–124

```
71 Вызывает checkSlow(ViewportProxy)
73 Если (ViewportProxy && ViewportProxy->GetId().Equals(GetResourceId(), ESearchCase::IgnoreCase))
75   Объявляет — TArray<FRHITexture*> Textures;
76   Объявляет — TArray<FIntRect> Regions;
79   Если (ViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InternalRenderTargetEntireRectResource, Textures, Regions))
81     Если (Textures.Num() > 0 && Regions.Num() > 0 && Textures[0])
84       Объявляет — bool bFrustumRotated = false;
85       Если (const TSharedPtr<IDisplayClusterProjectionPolicy> ProjectionPolicy = ViewportProxy->GetProjectionPolicy_RenderThread())
87         Записывает в bFrustumRotated значение ProjectionPolicy->IsFrustumRotatedToFitContextSize_RenderThread(ViewportProxy, 0)
91       Если (bFrustumRotated)
94         Объявляет — FDisplayClusterShaderParameters_TransformTexture TransformParams;
95         Записывает в TransformParams.InputTexture значение RegisterExternalTexture(GraphBuilder, Textures[0], TEXT("nD.ViewportToRotate"))
96         Записывает в TransformParams.InputRegion значение Regions[0]
97         Записывает в TransformParams.TranformationType значение FDisplayClusterShaderParameters_TransformTexture::ETranformation::Rotation_270
100         Вызывает IDisplayClusterShaders::Get().AddTransformTexturePass(GraphBuilder, TransformParams)
103         Если (TransformParams.OutputTexture)
105           Вызывает ExportMediaData_RenderThread( GraphBuilder, FMediaOutputTextureInfo { .Texture = TransformParams.OutputTexture, .Region = { FIntPoint::ZeroValue, TransformParams.OutputTexture->Desc.Extent}, // capture whole output })
115       Иначе
117         Объявляет — FRDGTextureRef SrcTextureRef = RegisterExternalTexture(GraphBuilder, Textures[0], TEXT("DCObservablePostRender"));
118         Объявляет — FMediaOutputTextureInfo TextureInfo{ SrcTextureRef, Regions[0] };
119         Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
```

<a id="sym-809118"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::FMediaObservablePostRender

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.h, строка 30 · prototype

```
UE::nDisplay::Monitor::FMediaObservablePostRender::FMediaObservablePostRender(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809113)

<a id="sym-809119"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::~FMediaObservablePostRender

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.h, строка 31 · prototype

```
UE::nDisplay::Monitor::FMediaObservablePostRender::~FMediaObservablePostRender()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809120"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.h, строка 36 · prototype

```
bool UE::nDisplay::Monitor::FMediaObservablePostRender::StartCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809114)

Комментарий исходника

```
~ Begin IMediaObservableBase interface
```

<a id="sym-809121"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.h, строка 37 · prototype

```
void UE::nDisplay::Monitor::FMediaObservablePostRender::StopCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809115)

<a id="sym-809122"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.h, строка 45 · prototype

```
FIntPoint UE::nDisplay::Monitor::FMediaObservablePostRender::GetCaptureSize() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809116)

Комментарий исходника

```
Returns texture size of a viewport assigned to capture (main thread)
```

<a id="sym-809123"></a>

## UE::nDisplay::Monitor::FMediaObservablePostRender::OnPostRenderViewFamily_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservablePostRender.h, строка 52 · prototype

```
void UE::nDisplay::Monitor::FMediaObservablePostRender::OnPostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const IDisplayClusterViewportProxy * ViewportProxy)
```

[Разбор связанной реализации](symbols-0810.md#sym-809117)

Комментарий исходника

```
PostRenderViewFamily callback handler where data is captured right after it's rendered
```

<a id="sym-809124"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::FMediaObservableUI

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.cpp, строка 18 · function

```
UE::nDisplay::Monitor::FMediaObservableUI::FMediaObservableUI(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

AST · строки 18–21

```
19 Инициализирует — : FMediaObservableBase(InObservableId, InObservableName, InResourceId)
20 Пустое тело функции.
```

<a id="sym-809125"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.cpp, строка 23 · function

```
bool UE::nDisplay::Monitor::FMediaObservableUI::StartCapture()
```

AST · строки 23–33

```
25 Объявляет — const bool bStarted = Super::StartCapture();
27 Если (bStarted)
29   Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().AddRaw(this, &FMediaObservableUI::HandlePostBackbufferUpdated_RenderThread)
32 Возвращает bStarted
```

<a id="sym-809126"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.cpp, строка 35 · function

```
void UE::nDisplay::Monitor::FMediaObservableUI::StopCapture()
```

AST · строки 35–39

```
37 Вызывает IDisplayCluster::Get().GetCallbacks().OnDisplayClusterPostBackbufferUpdated_RenderThread().RemoveAll(this)
38 Вызывает Super::StopCapture()
```

<a id="sym-809127"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.cpp, строка 42 · function

```
FIntPoint UE::nDisplay::Monitor::FMediaObservableUI::GetCaptureSize() const
```

AST · строки 42–55

```
45 Объявляет — const IDisplayClusterRenderManager* const RenderMgr = IDisplayCluster::Get().GetRenderMgr();
46 Если (!RenderMgr)
48   Возвращает FIntPoint::ZeroValue
52 Объявляет — IDisplayClusterGUILayerController& GuiGtrl = RenderMgr->GetGuiLayerController();
53 Объявляет — const FIntPoint GuiTextureSize = GuiGtrl.GetGuiLayerTextureSize();
54 Возвращает GuiTextureSize
```

<a id="sym-809128"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::HandlePostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.cpp, строка 57 · function

```
void UE::nDisplay::Monitor::FMediaObservableUI::HandlePostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

AST · строки 57–89

```
59 Если (!Viewport)
61   Завершает вызов без значения
64 Объявляет — const IDisplayClusterRenderManager* const RenderMgr = IDisplayCluster::Get().GetRenderMgr();
65 Если (!RenderMgr)
67   Завершает вызов без значения
71 Объявляет — IDisplayClusterGUILayerController& GuiGtrl = RenderMgr->GetGuiLayerController();
72 Если (FTextureRHIRef GuiTexture = GuiGtrl.GetGuiLayerTexture_RenderThread())
74   Объявляет — FRDGBuilder GraphBuilder(RHICmdList);
77   Объявляет — FRDGTextureRef GuiTextureRef = RegisterExternalTexture(GraphBuilder, GuiTexture, TEXT("DCObservableUI"));
78   Объявляет — const FIntRect TextureRegion = { FIntPoint::ZeroValue, GuiTextureRef->Desc.Extent };
79   Объявляет — const FMediaOutputTextureInfo TextureInfo{ GuiTextureRef, TextureRegion };
81   Вызывает UE_LOGF(LogDisplayClusterMonitorObservableMedia, VeryVerbose, "'%ls' capturing GUI layer texture of size %dx%d", *GetName(), GuiTextureRef->Desc.Extent.X, GuiTextureRef->Desc.Extent.Y)
85   Вызывает ExportMediaData_RenderThread(GraphBuilder, TextureInfo)
87   Вызывает GraphBuilder.Execute()
```

<a id="sym-809129"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::FMediaObservableUI

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.h, строка 27 · prototype

```
UE::nDisplay::Monitor::FMediaObservableUI::FMediaObservableUI(const FGuid & InObservableId,const FString & InObservableName,const FString & InResourceId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809124)

<a id="sym-809130"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::~FMediaObservableUI

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.h, строка 28 · prototype

```
UE::nDisplay::Monitor::FMediaObservableUI::~FMediaObservableUI()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809131"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::StartCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.h, строка 33 · prototype

```
bool UE::nDisplay::Monitor::FMediaObservableUI::StartCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809125)

Комментарий исходника

```
~ Begin IMediaObservableBase interface
```

<a id="sym-809132"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::StopCapture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.h, строка 34 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableUI::StopCapture()
```

[Разбор связанной реализации](symbols-0810.md#sym-809126)

<a id="sym-809133"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::GetCaptureSize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.h, строка 40 · prototype

```
FIntPoint UE::nDisplay::Monitor::FMediaObservableUI::GetCaptureSize() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809127)

Комментарий исходника

```
Returns UI layer size
```

<a id="sym-809134"></a>

## UE::nDisplay::Monitor::FMediaObservableUI::HandlePostBackbufferUpdated_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Private/MediaObservables/MediaObservableUI.h, строка 46 · prototype

```
void UE::nDisplay::Monitor::FMediaObservableUI::HandlePostBackbufferUpdated_RenderThread(FRHICommandListImmediate & RHICmdList,FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0810.md#sym-809128)

Комментарий исходника

```
It's called, when the backbuffer is already updated for current frame.
This also means the GUI texture is ready as well so we can safely grab it.
```

<a id="sym-809135"></a>

## UE::nDisplay::Monitor::FDCMessenger::FDCMessenger

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 28 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::FDCMessenger()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809136"></a>

## UE::nDisplay::Monitor::FDCMessenger::~FDCMessenger

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 29 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::~FDCMessenger()
```

[Разбор связанной реализации](symbols-0809.md#sym-808978)

<a id="sym-809137"></a>

## UE::nDisplay::Monitor::FDCMessenger::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 41 · prototype

```
bool UE::nDisplay::Monitor::FDCMessenger::Start(const FString & InEndpointName,const TSet<EDCMessengerRole> & InEndpointRoles)
```

[Разбор связанной реализации](symbols-0809.md#sym-808979)

Комментарий исходника

```
Start messenger with given name and roles

@param InEndpointName  - Entity name
@param InEndpointRoles - Set of roles for this entity

@return - True if started successfully
```

<a id="sym-809138"></a>

## UE::nDisplay::Monitor::FDCMessenger::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 48 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::Stop(const FString & InReason=FString ())
```

[Разбор связанной реализации](symbols-0809.md#sym-808980)

Комментарий исходника

```
Stop messenger

@param InReason - (optional) The reason for shutting down this entity
```

<a id="sym-809139"></a>

## UE::nDisplay::Monitor::FDCMessenger::IsRunning

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 55 · function

```
bool UE::nDisplay::Monitor::FDCMessenger::IsRunning() const
```

AST · строки 55–58

```
57 Возвращает bIsRunning
```

<a id="sym-809140"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 65 · prototype

```
FMessageAddress UE::nDisplay::Monitor::FDCMessenger::GetAddress() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808981)

Комментарий исходника

```
Returns MessageBus address of this messenger

@return - MessageBus address
```

<a id="sym-809141"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetAddress

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 75 · prototype

```
FMessageAddress UE::nDisplay::Monitor::FDCMessenger::GetAddress(const FGuid & InClusterId,const FGuid & InNodeId) const
```

[Разбор связанной реализации](symbols-0809.md#sym-808982)

Комментарий исходника

```
Returns MessageBus address of a spcific residence

@param ClusterId - GUID of a cluster
@param NodeId    - GUID of a cluster node

@return - MessageBus address
```

<a id="sym-809142"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetEndpointInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 82 · prototype

```
const FDCEndpoint & UE::nDisplay::Monitor::FDCMessenger::GetEndpointInfo() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808984)

Комментарий исходника

```
Returns this messenger's endpoint info

@return - Endpoint information
```

<a id="sym-809143"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetDiscoveredEndpoints

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 89 · prototype

```
TConstArrayView<FDCEndpoint> UE::nDisplay::Monitor::FDCMessenger::GetDiscoveredEndpoints() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808985)

Комментарий исходника

```
Returns a list of endpoints that have been discovered

@return - Discovered endpoints
```

<a id="sym-809144"></a>

## UE::nDisplay::Monitor::FDCMessenger::Send

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 101 · function

```
requires std::derived_from<MessageType,FDCMMessageBase> void UE::nDisplay::Monitor::FDCMessenger::Send(const TArray<FMessageAddress> & InRecipients,const MessageType & InMessage)
```

AST · строки 101–107

```
103 Вызывает SendImpl( InRecipients, FMessageEndpoint::MakeMessage<MessageType>(InMessage), MessageType::StaticStruct())
```

<a id="sym-809145"></a>

## UE::nDisplay::Monitor::FDCMessenger::Send

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 117 · function

```
requires std::derived_from<MessageType,FDCMMessageBase> void UE::nDisplay::Monitor::FDCMessenger::Send(const TArray<FMessageAddress> & InRecipients,MessageType && InMessage)
```

AST · строки 117–124

```
119 Вызывает SendImpl( InRecipients, FMessageEndpoint::MakeMessage<MessageType>(Forward<MessageType>(InMessage)), MessageType::StaticStruct() )
```

<a id="sym-809146"></a>

## UE::nDisplay::Monitor::FDCMessenger::SendToRoles

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 134 · function

```
requires std::derived_from<MessageType,FDCMMessageBase> void UE::nDisplay::Monitor::FDCMessenger::SendToRoles(const TSet<EDCMessengerRole> & InEndpointTypes,MessageType && InMessage)
```

AST · строки 134–137

```
136 Вызывает SendToRoles(InEndpointTypes, FMessageEndpoint::MakeMessage<MessageType>(InMessage), MessageType::StaticStruct())
```

<a id="sym-809147"></a>

## UE::nDisplay::Monitor::FDCMessenger::Broadcast

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 148 · function

```
requires std::derived_from<MessageType,FDCMMessageBase> void UE::nDisplay::Monitor::FDCMessenger::Broadcast(MessageType && InMessage)
```

AST · строки 148–151

```
150 Вызывает BroadcastImpl(FMessageEndpoint::MakeMessage<MessageType>(InMessage), MessageType::StaticStruct())
```

<a id="sym-809148"></a>

## UE::nDisplay::Monitor::FDCMessenger::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 156 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEndpointJoined,const FDCEndpoint &)
```

Явное объявление · строки 156–156

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndpointJoined,const FDCEndpoint &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-809149"></a>

## UE::nDisplay::Monitor::FDCMessenger::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 160 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::DECLARE_MULTICAST_DELEGATE_OneParam(FOnEndpointTimeout,const FDCEndpoint &)
```

Явное объявление · строки 160–160

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndpointTimeout,const FDCEndpoint &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-809150"></a>

## UE::nDisplay::Monitor::FDCMessenger::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 164 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnEndpointLeft,const FDCEndpoint &,const FString &)
```

Явное объявление · строки 164–164

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndpointLeft,const FDCEndpoint &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-809151"></a>

## UE::nDisplay::Monitor::FDCMessenger::DECLARE_DELEGATE_ThreeParams

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 168 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::DECLARE_DELEGATE_ThreeParams(FOnConsoleCommand,const FDCEndpoint &,const FString &,const FString &)
```

Явное объявление · строки 168–168

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConsoleCommand,const FDCEndpoint &,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-809152"></a>

## UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEventBase::~FCustomMessageEventBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 178 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEventBase::~FCustomMessageEventBase()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809153"></a>

## UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEventBase::Broadcast

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 181 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEventBase::Broadcast(const FDCEndpoint & Endpoint,const FDCMMessage & Msg)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809154"></a>

## UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEvent::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 192 · prototype

```
UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEvent::DECLARE_MULTICAST_DELEGATE_TwoParams(FDelegate,const FDCEndpoint &,const MessageType &)
```

Явное объявление · строки 192–192

```
Объявляет многоадресный делегат. Аргументы объявления — (FDelegate,const FDCEndpoint &,const MessageType &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-809155"></a>

## UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEvent::Broadcast

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 196 · function

```
void UE::nDisplay::Monitor::FDCMessenger::FCustomMessageEvent::Broadcast(const FDCEndpoint & Endpoint,const FDCMMessage & Msg)
```

AST · строки 196–200

```
198 Объявляет — const MessageType* TypedMsg = static_cast<const MessageType*>(&Msg);
199 Вызывает Delegate.Broadcast(Endpoint, *TypedMsg)
```

<a id="sym-809156"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnMessage

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 213 · function

```
requires std::derived_from<MessageType,FDCMMessage> FCustomMessageEvent<MessageType>::FDelegate & UE::nDisplay::Monitor::FDCMessenger::OnMessage()
```

Границы Ctags · строки 213–227

```
216 Объявляет — UScriptStruct* Key = MessageType::StaticStruct();
217 Объявляет — TSharedPtr<FCustomMessageEventBase>& BaseDelegatePtr = UserMessageEvents.FindOrAdd(Key);
220 Если (!BaseDelegatePtr)
222   Записывает в BaseDelegatePtr значение MakeShared<FCustomMessageEvent<MessageType>>()
226 Возвращает static_cast<FCustomMessageEvent<MessageType>*>(BaseDelegatePtr.Get())->Delegate
```

<a id="sym-809157"></a>

## UE::nDisplay::Monitor::FDCMessenger::CallUserFunction

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 232 · function

```
void UE::nDisplay::Monitor::FDCMessenger::CallUserFunction(const UScriptStruct * MessageTypeInfo,const FDCEndpoint & Endpoint,const FDCMMessage & Message)
```

AST · строки 232–245

```
235 Если (!MessageTypeInfo || !MessageTypeInfo->IsChildOf(FDCMMessage::StaticStruct()))
237   Завершает вызов без значения
241 Если (TSharedPtr<FCustomMessageEventBase>* Base = UserMessageEvents.Find(MessageTypeInfo))
243   Вызывает Base->Get()->Broadcast(Endpoint, Message)
```

<a id="sym-809158"></a>

## UE::nDisplay::Monitor::FDCMessenger::SendImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 250 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::SendImpl(const TArray<FMessageAddress> & InRecipients,void * InPayload,UScriptStruct * InType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808986)

Комментарий исходника

```
Private implementation of the public templated "Send" function
```

<a id="sym-809159"></a>

## UE::nDisplay::Monitor::FDCMessenger::SendToRoles

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 253 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::SendToRoles(const TSet<EDCMessengerRole> & InEndpointTypes,void * InPayload,UScriptStruct * InType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808987)

Комментарий исходника

```
Private implementation of the public templated "SendToRoles" function
```

<a id="sym-809160"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 256 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastImpl(void * InPayload,UScriptStruct * InType)
```

[Разбор связанной реализации](symbols-0809.md#sym-808990)

Комментарий исходника

```
Private implementation of the public templated "Broadcast" function
```

<a id="sym-809161"></a>

## UE::nDisplay::Monitor::FDCMessenger::Tick

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 261 · prototype

```
bool UE::nDisplay::Monitor::FDCMessenger::Tick(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0809.md#sym-808991)

Комментарий исходника

```
Our custom Tick() handler
```

<a id="sym-809162"></a>

## UE::nDisplay::Monitor::FDCMessenger::TickTask_PulseHearbeat

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 264 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::TickTask_PulseHearbeat(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0809.md#sym-808992)

Комментарий исходника

```
Broadcasts heartbeat pulse
```

<a id="sym-809163"></a>

## UE::nDisplay::Monitor::FDCMessenger::TickTask_CheckInactiveEndpoints

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 267 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::TickTask_CheckInactiveEndpoints(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0809.md#sym-808993)

Комментарий исходника

```
Checks if there are any unresponsive endpoints among the known ones
```

<a id="sym-809164"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetEndpoint

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 272 · function

```
FDCEndpoint * UE::nDisplay::Monitor::FDCMessenger::GetEndpoint(const FMessageAddress & InAddress)
```

AST · строки 272–275

```
274 Возвращает DiscoveredEndpoints.FindByPredicate([&InAddress](const FDCEndpoint& EP) { return EP.Address == InAddress; })
```

<a id="sym-809165"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetEndpoint::__anon7b4f92f80102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 274 · function

```
UE::nDisplay::Monitor::FDCMessenger::GetEndpoint::__anon7b4f92f80102(const FDCEndpoint& EP)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [&InAddress]
274 Возвращает EP.Address == InAddress
```

<a id="sym-809166"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetEndpointIdx

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 278 · function

```
int32 UE::nDisplay::Monitor::FDCMessenger::GetEndpointIdx(const FMessageAddress & InAddress) const
```

AST · строки 278–281

```
280 Возвращает DiscoveredEndpoints.IndexOfByPredicate([&InAddress](const FDCEndpoint& EP) { return EP.Address == InAddress; })
```

<a id="sym-809167"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetEndpointIdx::__anon7b4f92f80202

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 280 · function

```
UE::nDisplay::Monitor::FDCMessenger::GetEndpointIdx::__anon7b4f92f80202(const FDCEndpoint& EP)
```

Лямбда AST · строки 280–280

```
280 Захват лямбды — [&InAddress]
280 Возвращает EP.Address == InAddress
```

<a id="sym-809168"></a>

## UE::nDisplay::Monitor::FDCMessenger::MakeDeterministicClusterGuid

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 287 · prototype

```
FGuid UE::nDisplay::Monitor::FDCMessenger::MakeDeterministicClusterGuid(const FString & InPrimaryNodeId,const FString & InPrimaryNodeAddr,uint16 InPrimaryExclusiveCommPort)
```

[Разбор связанной реализации](symbols-0809.md#sym-808994)

Комментарий исходника

```
Auxiliary function that generates the cluster GUID deterministically. The generated GUID
is expected to be the same on every cluster node.
```

<a id="sym-809169"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetResidenceDescriptor

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 292 · prototype

```
FDCMData_ResidenceDescriptor UE::nDisplay::Monitor::FDCMessenger::GetResidenceDescriptor() const
```

[Разбор связанной реализации](symbols-0809.md#sym-808995)

Комментарий исходника

```
Returns residence discriptor of this messenger
```

<a id="sym-809170"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastJoin

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 297 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastJoin()
```

[Разбор связанной реализации](symbols-0809.md#sym-808996)

Комментарий исходника

```
Notify everyone this messenger is online
```

<a id="sym-809171"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastHeartbeat

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 300 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastHeartbeat()
```

[Разбор связанной реализации](symbols-0809.md#sym-808997)

Комментарий исходника

```
Broadcast hearbeat pulse
```

<a id="sym-809172"></a>

## UE::nDisplay::Monitor::FDCMessenger::BroadcastLeave

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 303 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::BroadcastLeave(const FString & InShutdownReason)
```

[Разбор связанной реализации](symbols-0809.md#sym-808998)

Комментарий исходника

```
Notify everyone this messenger is shutting down
```

<a id="sym-809173"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryRequest

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 308 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryRequest(const FDCMMessage_DiscoveryRequest & InMessage,const TSharedRef<IMessageContext> & InContext)
```

[Разбор связанной реализации](symbols-0809.md#sym-808999)

Комментарий исходника

```
Handles discovery requests
```

<a id="sym-809174"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 311 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::OnDiscoveryResponse(const FDCMMessage_DiscoveryResponse & InMessage,const TSharedRef<IMessageContext> & InContext)
```

[Разбор связанной реализации](symbols-0810.md#sym-809001)

Комментарий исходника

```
Handles discovery responses
```

<a id="sym-809175"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnHeartbeat

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 314 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::OnHeartbeat(const FDCMMessage_Heartbeat & InMessage,const TSharedRef<IMessageContext> & InContext)
```

[Разбор связанной реализации](symbols-0810.md#sym-809003)

Комментарий исходника

```
Handles heartbeat notifications
```

<a id="sym-809176"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnShutdown

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 317 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::OnShutdown(const FDCMMessage_Shutdown & InMessage,const TSharedRef<IMessageContext> & InContext)
```

[Разбор связанной реализации](symbols-0810.md#sym-809004)

Комментарий исходника

```
Handles endpoints shutdown
```

<a id="sym-809177"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnExecuteConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 320 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::OnExecuteConsoleCommand(const FDCMMessage_ExecuteConsoleCommand & InMessage,const TSharedRef<IMessageContext> & InContext)
```

[Разбор связанной реализации](symbols-0810.md#sym-809005)

Комментарий исходника

```
Executes console commands locally
```

<a id="sym-809178"></a>

## UE::nDisplay::Monitor::FDCMessenger::OnUserMessages

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 323 · prototype

```
void UE::nDisplay::Monitor::FDCMessenger::OnUserMessages(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & InContext)
```

[Разбор связанной реализации](symbols-0810.md#sym-809006)

Комментарий исходника

```
Handles all user messages
```

<a id="sym-809179"></a>

## UE::nDisplay::Monitor::FDCMessenger::UpdateLastActivityTime

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 328 · function

```
void UE::nDisplay::Monitor::FDCMessenger::UpdateLastActivityTime(const FMessageAddress & InAddress)
```

AST · строки 328–334

```
330 Если (FDCEndpoint* Endpoint = GetEndpoint(InAddress))
332   Вызывает UpdateLastActivityTime(*Endpoint)
```

<a id="sym-809180"></a>

## UE::nDisplay::Monitor::FDCMessenger::UpdateLastActivityTime

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 337 · function

```
void UE::nDisplay::Monitor::FDCMessenger::UpdateLastActivityTime(FDCEndpoint & InEndpoint)
```

AST · строки 337–340

```
339 Записывает в InEndpoint.LastActivityTime значение GetLastActivityTime()
```

<a id="sym-809181"></a>

## UE::nDisplay::Monitor::FDCMessenger::GetLastActivityTime

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorMessenger.h, строка 343 · function

```
double UE::nDisplay::Monitor::FDCMessenger::GetLastActivityTime()
```

Возвращает результат FApp::GetCurrentTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает FApp::GetCurrentTime()
```

<a id="sym-809182"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::FDisplayClusterMonitorProviderBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorProviderBase.h, строка 20 · prototype

```
UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::FDisplayClusterMonitorProviderBase()
```

[Разбор связанной реализации](symbols-0810.md#sym-809022)

<a id="sym-809183"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::~FDisplayClusterMonitorProviderBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorProviderBase.h, строка 21 · prototype

```
UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::~FDisplayClusterMonitorProviderBase()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809184"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Start

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorProviderBase.h, строка 26 · prototype

```
bool UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Start()
```

[Разбор связанной реализации](symbols-0810.md#sym-809023)

Комментарий исходника

```
Start provider activity
```

<a id="sym-809185"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorProviderBase.h, строка 29 · prototype

```
void UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::Stop()
```

[Разбор связанной реализации](symbols-0810.md#sym-809024)

Комментарий исходника

```
Stop provider activity
```

<a id="sym-809186"></a>

## UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::GetMessengerName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorProviderBase.h, строка 36 · prototype

```
FString UE::nDisplay::Monitor::FDisplayClusterMonitorProviderBase::GetMessengerName() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809187"></a>

## FDCMData_ObservableInfo::IsValid

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitor/Public/DisplayClusterMonitorTypes.h, строка 198 · function

```
bool FDCMData_ObservableInfo::IsValid() const
```

AST · строки 198–201

```
200 Возвращает Type != EDCObservableType::None && Id.IsValid() && !Name.IsEmpty() && Resolution.GetMin() > 0
```

<a id="sym-809188"></a>

## FClusterMonitorController::FClusterMonitorController

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 14 · function

```
FClusterMonitorController::FClusterMonitorController()
```

AST · строки 14–17

```
15 Инициализирует — : Messenger(MakeShared<FDCMessenger>())
16 Пустое тело функции.
```

<a id="sym-809189"></a>

## FClusterMonitorController::StartCommunication

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 19 · function

```
bool FClusterMonitorController::StartCommunication()
```

AST · строки 19–38

```
22 Вызывает Messenger->OnEndpointJoined.AddRaw(this, &FClusterMonitorController::OnEndpointJoined)
23 Вызывает Messenger->OnEndpointLeft.AddRaw(this, &FClusterMonitorController::OnEndpointLeft)
24 Вызывает Messenger->OnEndpointTimeout.AddRaw(this, &FClusterMonitorController::OnEndpointTimeout)
27 Вызывает Messenger->OnMessage<FDCMMessage_NodeObservablesResponse>().AddSP(this, &FClusterMonitorController::OnObservablesInfoResponse)
28 Вызывает Messenger->OnMessage<FDCMMessage_NodeObservablesNotification>().AddSP(this, &FClusterMonitorController::OnObservablesInfoNotification)
31 Объявляет — const FString MessengerName = TEXT("DCMonitor");
32 Объявляет — const bool bStarted = Messenger->Start(MessengerName, { EDCMessengerRole::Monitor });
34 Вызывает UE_LOGF(LogClusterMonitorEditor, Log, "Cluster monitor messenger '%ls' %ls", *MessengerName, bStarted ? TEXT("has started") : TEXT("could not start"))
37 Возвращает bStarted
```

<a id="sym-809190"></a>

## FClusterMonitorController::StopCommunication

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 40 · function

```
void FClusterMonitorController::StopCommunication()
```

AST · строки 40–55

```
43 Вызывает Messenger->Stop()
46 Вызывает Messenger->OnEndpointJoined.RemoveAll(this)
47 Вызывает Messenger->OnEndpointLeft.RemoveAll(this)
48 Вызывает Messenger->OnEndpointTimeout.RemoveAll(this)
51 Вызывает Messenger->OnMessage<FDCMMessage_NodeObservablesResponse>().RemoveAll(this)
52 Вызывает Messenger->OnMessage<FDCMMessage_NodeObservablesNotification>().RemoveAll(this)
54 Вызывает UE_LOGF(LogClusterMonitorEditor, Log, "Cluster monitor messenger has stopped")
```

<a id="sym-809191"></a>

## FClusterMonitorController::GetObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 57 · function

```
TSharedPtr<IClusterObservable> FClusterMonitorController::GetObservable(const FGuid & InObservableGuid) const
```

AST · строки 57–61

```
59 Объявляет — const TSharedRef<IClusterObservable>* FoundItem = Observables.Find(InObservableGuid);
60 Возвращает FoundItem ? FoundItem->ToSharedPtr() : nullptr
```

<a id="sym-809192"></a>

## FClusterMonitorController::GetResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 63 · function

```
TSharedPtr<IClusterResidence> FClusterMonitorController::GetResidence(const FGuid & InObservableGuid) const
```

AST · строки 63–67

```
65 Объявляет — const TSharedPtr<IClusterObservable> Observable = GetObservable(InObservableGuid);
66 Возвращает Observable.IsValid() ? Observable->GetResidence().ToSharedPtr() : nullptr
```

<a id="sym-809193"></a>

## FClusterMonitorController::GetObservablesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 69 · function

```
int32 FClusterMonitorController::GetObservablesNum() const
```

Возвращает результат Observables.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Observables.Num()
```

<a id="sym-809194"></a>

## FClusterMonitorController::GetActiveSessionsNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 74 · function

```
int32 FClusterMonitorController::GetActiveSessionsNum() const
```

Возвращает результат ActiveSessions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает ActiveSessions.Num()
```

<a id="sym-809195"></a>

## FClusterMonitorController::GetUnresponsiveNodesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 79 · function

```
int32 FClusterMonitorController::GetUnresponsiveNodesNum() const
```

Возвращает результат UnresponsiveObservables.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает UnresponsiveObservables.Num()
```

<a id="sym-809196"></a>

## FClusterMonitorController::Rescan

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 84 · function

```
void FClusterMonitorController::Rescan()
```

AST · строки 84–123

```
87 Вызывает RequestAllSessionsStop()
90 Вызывает StopCommunication()
93 Объявляет — TSet<FGuid> ObservableIds;
94 Вызывает Observables.GetKeys(ObservableIds)
95 Перебор — for (const FGuid& ObservableId : ObservableIds)
97   Вызывает RemoveObservable(ObservableId)
101 Вызывает Clusters.Empty()
102 Вызывает Residences.Empty()
103 Вызывает ObservableIds.Empty()
104 Вызывает ActiveSessions.Empty()
105 Вызывает UnresponsiveObservables.Empty()
110 Объявляет — constexpr float RestartCommunicationDelay = 0.5f;
111 Вызывает FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda([This = AsShared().ToWeakPtr()](float) { TSharedPtr<FClusterMonitorController> PinnedThis = This.Pin(); if (PinnedThis.IsValid()) { PinnedThis->StartCommunication(); } return false; }), RestartCommunicationDelay)
```

<a id="sym-809197"></a>

## FClusterMonitorController::Rescan::__anonba660cf30102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 113 · function

```
FClusterMonitorController::Rescan::__anonba660cf30102(float)
```

Лямбда AST · строки 113–121

```
112 Захват лямбды — [This = AsShared().ToWeakPtr()]
114 Объявляет — TSharedPtr<FClusterMonitorController> PinnedThis = This.Pin();
115 Если (PinnedThis.IsValid())
117   Вызывает PinnedThis->StartCommunication()
120 Возвращает false
```

<a id="sym-809198"></a>

## FClusterMonitorController::ClearUnresponsiveEndpoints

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 125 · function

```
void FClusterMonitorController::ClearUnresponsiveEndpoints()
```

AST · строки 125–138

```
128 Цикл — for (auto It = UnresponsiveObservables.CreateIterator(); It; ++It)
131   Вызывает RequestSessionStop(It.Key())
134   Вызывает Observables.Remove(It.Key())
135   Вызывает OnObservableLeft().Broadcast(It.Value(), TEXT("CleanUnresponsiveRequest"))
136   Вызывает It.RemoveCurrent()
```

<a id="sym-809199"></a>

## FClusterMonitorController::RequestSessionStart

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 140 · function

```
void FClusterMonitorController::RequestSessionStart(const FGuid & InObservableGuid)
```

AST · строки 140–168

```
143 Если (ActiveSessions.Contains(InObservableGuid))
145   Завершает вызов без значения
149 Объявляет — TSharedPtr<IClusterObservable> Observable = GetObservable(InObservableGuid);
150 Если (!Observable.IsValid())
152   Завершает вызов без значения
155 Объявляет — TSharedRef<IClusterObservable> ObservableRef = Observable.ToSharedRef();
158 Вызывает SessionStartRequestedEvent.Broadcast(ObservableRef)
161 Вызывает ActiveSessions.Add(Observable->GetId(), ObservableRef)
164 Вызывает ObservableRef->StartSession()
167 Вызывает SessionStartedEvent.Broadcast(ObservableRef)
```

<a id="sym-809200"></a>

## FClusterMonitorController::RequestSessionStop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 170 · function

```
void FClusterMonitorController::RequestSessionStop(const FGuid & InObservableGuid)
```

AST · строки 170–198

```
173 Если (!ActiveSessions.Contains(InObservableGuid))
175   Завершает вызов без значения
179 Объявляет — TSharedPtr<IClusterObservable> Observable = GetObservable(InObservableGuid);
180 Если (!Observable.IsValid())
182   Завершает вызов без значения
185 Объявляет — TSharedRef<IClusterObservable> ObservableRef = Observable.ToSharedRef();
188 Вызывает SessionStopRequestedEvent.Broadcast(ObservableRef)
191 Вызывает ActiveSessions.Remove(Observable->GetId())
194 Вызывает Observable->StopSession()
197 Вызывает SessionStoppedEvent.Broadcast(Observable.ToSharedRef())
```

<a id="sym-809201"></a>

## FClusterMonitorController::RequestAllSessionsStop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 200 · function

```
void FClusterMonitorController::RequestAllSessionsStop()
```

AST · строки 200–210

```
202 Объявляет — TArray<FGuid> ActiveSessionGuids;
203 Вызывает ActiveSessions.GenerateKeyArray(ActiveSessionGuids)
206 Перебор — for (const FGuid& ObservableId : ActiveSessionGuids)
208   Вызывает RequestSessionStop(ObservableId)
```

<a id="sym-809202"></a>

## FClusterMonitorController::FindOrCreateNodeResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 212 · function

```
TSharedRef<IClusterResidence> FClusterMonitorController::FindOrCreateNodeResidence(const FDCMData_ResidenceDescriptor & InResidence)
```

AST · строки 212–229

```
215 Объявляет — TSharedRef<IClusterResidence>* FoundExisting = Residences.Find(InResidence.NodeId);
216 Если (FoundExisting)
218   Возвращает *FoundExisting
222 Объявляет — TSharedRef<IClusterResidence>& NewResidence = Residences.Emplace(InResidence.NodeId, MakeShared<FClusterResidence>(InResidence));
223 Вызывает NewResidence->SetConnectionState(IClusterResidence::EConnectionState::Online)
226 Вызывает Clusters.Add(NewResidence->GetClusterId())
228 Возвращает NewResidence
```

<a id="sym-809203"></a>

## FClusterMonitorController::RemoveNodeResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 231 · function

```
void FClusterMonitorController::RemoveNodeResidence(const FDCMData_ResidenceDescriptor & InResidence)
```

Передаёт управление Residences.Remove с аргументами InResidence.NodeId. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает Residences.Remove(InResidence.NodeId)
```

<a id="sym-809204"></a>

## FClusterMonitorController::CreateObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 236 · function

```
TSharedRef<IClusterObservable> FClusterMonitorController::CreateObservable(const FDCMData_ResidenceDescriptor & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

AST · строки 236–240

```
238 Объявляет — TSharedRef<IClusterResidence> Residence = FindOrCreateNodeResidence(InResidence);
239 Возвращает CreateObservable(Residence, InObservableInfo)
```

<a id="sym-809205"></a>

## FClusterMonitorController::CreateObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 242 · function

```
TSharedRef<IClusterObservable> FClusterMonitorController::CreateObservable(const TSharedRef<IClusterResidence> & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

AST · строки 242–247

```
244 Объявляет — TSharedRef<IClusterObservable>& NewObservable = Observables.Emplace(InObservableInfo.Id, MakeShared<FClusterObservable>(InResidence, InObservableInfo, AsWeak()));
245 Вызывает OnObservableJoined().Broadcast(NewObservable)
246 Возвращает NewObservable
```

<a id="sym-809206"></a>

## FClusterMonitorController::RemoveObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 249 · function

```
void FClusterMonitorController::RemoveObservable(const FGuid & InObservableId)
```

AST · строки 249–273

```
252 Объявляет — TSharedRef<IClusterObservable>* ObservableToDeletePtr = Observables.Find(InObservableId);
253 Если (!ObservableToDeletePtr)
255   Завершает вызов без значения
258 Объявляет — TSharedRef<IClusterObservable> ObservableToDelete = *ObservableToDeletePtr;
261 Если (ObservableToDelete->IsSessionRunning())
263   Вызывает ObservableToDelete->StopSession()
267 Вызывает Observables.Remove(InObservableId)
268 Вызывает ActiveSessions.Remove(InObservableId)
269 Вызывает UnresponsiveObservables.Remove(InObservableId)
272 Вызывает OnObservableLeft().Broadcast(ObservableToDelete, FString())
```

<a id="sym-809207"></a>

## FClusterMonitorController::UpdateObsrevable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 275 · function

```
void FClusterMonitorController::UpdateObsrevable(const FDCMData_ResidenceDescriptor & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

AST · строки 275–294

```
278 Объявляет — TSharedRef<IClusterObservable>* ObservableToUpdate = Observables.Find(InObservableInfo.Id);
279 Если (!ObservableToUpdate)
281   Вызывает CreateObservable(InResidence, InObservableInfo)
282   Завершает вызов без значения
286 Объявляет — const bool bHasAnyUpdates = (*ObservableToUpdate)->HasAnyUpdates(InObservableInfo);
287 Если (bHasAnyUpdates)
290   Вызывает (*ObservableToUpdate)->Update(InObservableInfo)
292   Вызывает OnObservableUpdated().Broadcast(*ObservableToUpdate)
```

<a id="sym-809208"></a>

## FClusterMonitorController::CheckObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 296 · function

```
void FClusterMonitorController::CheckObservable(const FDCMData_ResidenceDescriptor & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

AST · строки 296–303

```
299 Если (!Observables.Contains(InObservableInfo.Id))
301   Вызывает CreateObservable(InResidence, InObservableInfo)
```

<a id="sym-809209"></a>

## FClusterMonitorController::OnEndpointJoined

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 305 · function

```
void FClusterMonitorController::OnEndpointJoined(const FDCEndpoint & InEndpoint)
```

AST · строки 305–320

```
308 Если (!InEndpoint.Endpoint.Roles.Contains(EDCMessengerRole::ObservablesProvider))
310   Завершает вызов без значения
313 Вызывает UE_LOGF(LogClusterMonitorEditor, Log, "Endpoint joined: name=%ls, addr=%ls", *InEndpoint.Endpoint.Name, *InEndpoint.Address.ToString())
316 Вызывает FindOrCreateNodeResidence(InEndpoint.Residence)
319 Вызывает Messenger->Send({ InEndpoint.Address }, FDCMMessage_NodeObservablesRequest{ })
```

<a id="sym-809210"></a>

## FClusterMonitorController::OnEndpointLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 322 · function

```
void FClusterMonitorController::OnEndpointLeft(const FDCEndpoint & InEndpoint,const FString & InReason)
```

AST · строки 322–350

```
325 Если (!InEndpoint.Endpoint.Roles.Contains(EDCMessengerRole::ObservablesProvider))
327   Завершает вызов без значения
330 Вызывает UE_LOGF(LogClusterMonitorEditor, Log, "Endpoint left: name=%ls, addr=%ls", *InEndpoint.Endpoint.Name, *InEndpoint.Address.ToString())
333 Цикл — for (auto It = Observables.CreateIterator(); It; ++It)
335   Если (It.Value()->GetResidence()->GetNodeId() == InEndpoint.Residence.NodeId)
337     Объявляет — const TSharedRef<IClusterObservable> ObservableLeft = It.Value();
340     Вызывает RequestSessionStop(ObservableLeft->GetId())
342     Вызывает It.RemoveCurrent()
344     Вызывает OnObservableLeft().Broadcast(ObservableLeft, InReason)
349 Вызывает RemoveNodeResidence(InEndpoint.Residence)
```

<a id="sym-809211"></a>

## FClusterMonitorController::OnEndpointTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 352 · function

```
void FClusterMonitorController::OnEndpointTimeout(const FDCEndpoint & InEndpoint)
```

AST · строки 352–382

```
355 Если (!InEndpoint.Endpoint.Roles.Contains(EDCMessengerRole::ObservablesProvider))
357   Завершает вызов без значения
361 Объявляет — const TSharedRef<IClusterResidence> Residence = FindOrCreateNodeResidence(InEndpoint.Residence);
362 Вызывает Residence->SetConnectionState(IClusterResidence::EConnectionState::Timeout)
364 Вызывает UE_LOGF(LogClusterMonitorEditor, Log, "Endpoint timeout: name=%ls, addr=%ls", *InEndpoint.Endpoint.Name, *InEndpoint.Address.ToString())
367 Цикл — for (auto It = Observables.CreateIterator(); It; ++It)
369   Если (It.Value()->GetResidence()->GetNodeId() == InEndpoint.Residence.NodeId)
372     Объявляет — TSharedRef<IClusterObservable> Observable = It.Value();
373     Вызывает RequestSessionStop(Observable->GetId())
376     Вызывает UnresponsiveObservables.Emplace(Observable->GetId(), Observable)
379     Вызывает OnObservableTimeout().Broadcast(It.Value())
```

<a id="sym-809212"></a>

## FClusterMonitorController::HandleObservablesInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 384 · function

```
void FClusterMonitorController::HandleObservablesInfo(const FDCEndpoint & InEndpoint,const FDCMData_NodeObservables & InNodeObservables)
```

AST · строки 384–409

```
387 Перебор — for (const FDCMData_ObservableInfo& ObservableInfo : InNodeObservables.ObservablesRemoved)
389   Вызывает RemoveObservable(ObservableInfo.Id)
393 Перебор — for (const FDCMData_ObservableInfo& ObservableInfo : InNodeObservables.ObservablesUpdated)
395   Вызывает UpdateObsrevable(InEndpoint.Residence, ObservableInfo)
399 Перебор — for (const FDCMData_ObservableInfo& ObservableInfo : InNodeObservables.ObservablesAdded)
401   Вызывает CreateObservable(InEndpoint.Residence, ObservableInfo)
405 Перебор — for (const FDCMData_ObservableInfo& ObservableInfo : InNodeObservables.ObservablesUnchanged)
407   Вызывает CheckObservable(InEndpoint.Residence, ObservableInfo)
```

<a id="sym-809213"></a>

## FClusterMonitorController::OnObservablesInfoResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 411 · function

```
void FClusterMonitorController::OnObservablesInfoResponse(const FDCEndpoint & InEndpoint,const FDCMMessage_NodeObservablesResponse & InResponseMsg)
```

AST · строки 411–415

```
413 Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Got data response from: name=%ls, addr=%ls", *InEndpoint.Endpoint.Name, *InEndpoint.Address.ToString())
414 Вызывает HandleObservablesInfo(InEndpoint, InResponseMsg.Observables)
```

<a id="sym-809214"></a>

## FClusterMonitorController::OnObservablesInfoNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.cpp, строка 417 · function

```
void FClusterMonitorController::OnObservablesInfoNotification(const FDCEndpoint & InEndpoint,const FDCMMessage_NodeObservablesNotification & InResponseMsg)
```

AST · строки 417–421

```
419 Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Got data notification from: name=%ls, addr=%ls", *InEndpoint.Endpoint.Name, *InEndpoint.Address.ToString())
420 Вызывает HandleObservablesInfo(InEndpoint, InResponseMsg.Observables)
```

<a id="sym-809215"></a>

## FClusterMonitorController::FClusterMonitorController

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 33 · prototype

```
FClusterMonitorController::FClusterMonitorController()
```

[Разбор связанной реализации](symbols-0810.md#sym-809188)

<a id="sym-809216"></a>

## FClusterMonitorController::~FClusterMonitorController

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 34 · prototype

```
FClusterMonitorController::~FClusterMonitorController()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809217"></a>

## FClusterMonitorController::GetMessenger

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 41 · function

```
TSharedRef<UE::nDisplay::Monitor::FDCMessenger> FClusterMonitorController::GetMessenger()
```

AST · строки 41–44

```
43 Возвращает Messenger
```

<a id="sym-809218"></a>

## FClusterMonitorController::StartCommunication

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 46 · prototype

```
bool FClusterMonitorController::StartCommunication()
```

[Разбор связанной реализации](symbols-0810.md#sym-809189)

<a id="sym-809219"></a>

## FClusterMonitorController::StopCommunication

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 47 · prototype

```
void FClusterMonitorController::StopCommunication()
```

[Разбор связанной реализации](symbols-0810.md#sym-809190)

<a id="sym-809220"></a>

## FClusterMonitorController::GetObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 51 · prototype

```
TSharedPtr<IClusterObservable> FClusterMonitorController::GetObservable(const FGuid & InObservableGuid) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809191)

<a id="sym-809221"></a>

## FClusterMonitorController::GetResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 52 · prototype

```
TSharedPtr<IClusterResidence> FClusterMonitorController::GetResidence(const FGuid & InObservableGuid) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809192)

<a id="sym-809222"></a>

## FClusterMonitorController::GetObservablesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 54 · prototype

```
int32 FClusterMonitorController::GetObservablesNum() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809193)

<a id="sym-809223"></a>

## FClusterMonitorController::GetActiveSessionsNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 55 · prototype

```
int32 FClusterMonitorController::GetActiveSessionsNum() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809194)

<a id="sym-809224"></a>

## FClusterMonitorController::GetUnresponsiveNodesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 56 · prototype

```
int32 FClusterMonitorController::GetUnresponsiveNodesNum() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809195)

<a id="sym-809225"></a>

## FClusterMonitorController::Rescan

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 60 · prototype

```
void FClusterMonitorController::Rescan()
```

[Разбор связанной реализации](symbols-0810.md#sym-809196)

<a id="sym-809226"></a>

## FClusterMonitorController::ClearUnresponsiveEndpoints

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 61 · prototype

```
void FClusterMonitorController::ClearUnresponsiveEndpoints()
```

[Разбор связанной реализации](symbols-0810.md#sym-809198)

<a id="sym-809227"></a>

## FClusterMonitorController::RequestSessionStart

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 63 · prototype

```
void FClusterMonitorController::RequestSessionStart(const FGuid & InObservableGuid)
```

[Разбор связанной реализации](symbols-0810.md#sym-809199)

<a id="sym-809228"></a>

## FClusterMonitorController::RequestSessionStop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 64 · prototype

```
void FClusterMonitorController::RequestSessionStop(const FGuid & InObservableGuid)
```

[Разбор связанной реализации](symbols-0810.md#sym-809200)

<a id="sym-809229"></a>

## FClusterMonitorController::RequestAllSessionsStop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 65 · prototype

```
void FClusterMonitorController::RequestAllSessionsStop()
```

[Разбор связанной реализации](symbols-0810.md#sym-809201)

<a id="sym-809230"></a>

## FClusterMonitorController::OnObservableJoined

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 69 · function

```
FObservableJoinedEvent & FClusterMonitorController::OnObservableJoined()
```

Границы Ctags · строки 69–72

```
71 Возвращает ObservableJoinedEvent
```

<a id="sym-809231"></a>

## FClusterMonitorController::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 74 · function

```
FObservableUpdatedEvent & FClusterMonitorController::OnObservableUpdated()
```

Границы Ctags · строки 74–77

```
76 Возвращает ObservableUpdatedEvent
```

<a id="sym-809232"></a>

## FClusterMonitorController::OnObservableLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 79 · function

```
FObservableLeftEvent & FClusterMonitorController::OnObservableLeft()
```

Границы Ctags · строки 79–82

```
81 Возвращает ObservableLeftEvent
```

<a id="sym-809233"></a>

## FClusterMonitorController::OnObservableTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 84 · function

```
FObservableTimeoutEvent & FClusterMonitorController::OnObservableTimeout()
```

Границы Ctags · строки 84–87

```
86 Возвращает ObservableTimeoutEvent
```

<a id="sym-809234"></a>

## FClusterMonitorController::OnSessionStartRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 91 · function

```
FSessionStartRequestedEvent & FClusterMonitorController::OnSessionStartRequested()
```

Границы Ctags · строки 91–94

```
93 Возвращает SessionStartRequestedEvent
```

<a id="sym-809235"></a>

## FClusterMonitorController::OnSessionStopRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 96 · function

```
FSessionStopRequestedEvent & FClusterMonitorController::OnSessionStopRequested()
```

Границы Ctags · строки 96–99

```
98 Возвращает SessionStopRequestedEvent
```

<a id="sym-809236"></a>

## FClusterMonitorController::OnSessionStarted

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 101 · function

```
FSessionStartedEvent & FClusterMonitorController::OnSessionStarted()
```

Границы Ctags · строки 101–104

```
103 Возвращает SessionStartedEvent
```

<a id="sym-809237"></a>

## FClusterMonitorController::OnSessionStopped

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 106 · function

```
FSessionStoppedEvent & FClusterMonitorController::OnSessionStopped()
```

Границы Ctags · строки 106–109

```
108 Возвращает SessionStoppedEvent
```

<a id="sym-809238"></a>

## FClusterMonitorController::FindOrCreateNodeResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 116 · prototype

```
TSharedRef<IClusterResidence> FClusterMonitorController::FindOrCreateNodeResidence(const FDCMData_ResidenceDescriptor & InResidence)
```

[Разбор связанной реализации](symbols-0810.md#sym-809202)

Комментарий исходника

```
Finds existing, or creates a new residence entity for local tracking based on the residence descriptor
```

<a id="sym-809239"></a>

## FClusterMonitorController::RemoveNodeResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 119 · prototype

```
void FClusterMonitorController::RemoveNodeResidence(const FDCMData_ResidenceDescriptor & InResidence)
```

[Разбор связанной реализации](symbols-0810.md#sym-809203)

Комментарий исходника

```
Remove specified residence
```

<a id="sym-809240"></a>

## FClusterMonitorController::CreateObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 122 · prototype

```
TSharedRef<IClusterObservable> FClusterMonitorController::CreateObservable(const FDCMData_ResidenceDescriptor & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

[Разбор связанной реализации](symbols-0810.md#sym-809204)

Комментарий исходника

```
Creates new observable entity with the residence descriptor
```

<a id="sym-809241"></a>

## FClusterMonitorController::CreateObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 125 · prototype

```
TSharedRef<IClusterObservable> FClusterMonitorController::CreateObservable(const TSharedRef<IClusterResidence> & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

[Разбор связанной реализации](symbols-0810.md#sym-809205)

Комментарий исходника

```
Creates new observable entity with an existing residence entity
```

<a id="sym-809242"></a>

## FClusterMonitorController::RemoveObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 128 · prototype

```
void FClusterMonitorController::RemoveObservable(const FGuid & ObservableId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809206)

Комментарий исходника

```
Removes specified observable from internal data
```

<a id="sym-809243"></a>

## FClusterMonitorController::UpdateObsrevable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 131 · prototype

```
void FClusterMonitorController::UpdateObsrevable(const FDCMData_ResidenceDescriptor & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

[Разбор связанной реализации](symbols-0810.md#sym-809207)

Комментарий исходника

```
Updates the requested observable entity from the original source
```

<a id="sym-809244"></a>

## FClusterMonitorController::CheckObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 134 · prototype

```
void FClusterMonitorController::CheckObservable(const FDCMData_ResidenceDescriptor & InResidence,const FDCMData_ObservableInfo & InObservableInfo)
```

[Разбор связанной реализации](symbols-0810.md#sym-809208)

Комментарий исходника

```
Checks if an observable entity exists for a given source data. If not, creates it.
```

<a id="sym-809245"></a>

## FClusterMonitorController::OnEndpointJoined

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 139 · prototype

```
void FClusterMonitorController::OnEndpointJoined(const FDCEndpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0810.md#sym-809209)

Комментарий исходника

```
Handles notification that a new endpoint was discovered
```

<a id="sym-809246"></a>

## FClusterMonitorController::OnEndpointLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 142 · prototype

```
void FClusterMonitorController::OnEndpointLeft(const FDCEndpoint & InEndpoint,const FString & InReason)
```

[Разбор связанной реализации](symbols-0810.md#sym-809210)

Комментарий исходника

```
Handles notification that an endpoint was shut down
```

<a id="sym-809247"></a>

## FClusterMonitorController::OnEndpointTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 145 · prototype

```
void FClusterMonitorController::OnEndpointTimeout(const FDCEndpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0810.md#sym-809211)

Комментарий исходника

```
Handles notification that specified endpoint is now considered unresponsive (timeout)
```

<a id="sym-809248"></a>

## FClusterMonitorController::HandleObservablesInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 150 · prototype

```
void FClusterMonitorController::HandleObservablesInfo(const FDCEndpoint & InEndpoint,const FDCMData_NodeObservables & InNodeObservables)
```

[Разбор связанной реализации](symbols-0810.md#sym-809212)

Комментарий исходника

```
Processes observable information that we get from various providers
```

<a id="sym-809249"></a>

## FClusterMonitorController::OnObservablesInfoResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 153 · prototype

```
void FClusterMonitorController::OnObservablesInfoResponse(const FDCEndpoint & InEndpoint,const FDCMMessage_NodeObservablesResponse & InResponseMsg)
```

[Разбор связанной реализации](symbols-0810.md#sym-809213)

Комментарий исходника

```
Handles responses to requests for node observables info
```

<a id="sym-809250"></a>

## FClusterMonitorController::OnObservablesInfoNotification

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterMonitorController.h, строка 156 · prototype

```
void FClusterMonitorController::OnObservablesInfoNotification(const FDCEndpoint & InEndpoint,const FDCMMessage_NodeObservablesNotification & InResponseMsg)
```

[Разбор связанной реализации](symbols-0810.md#sym-809214)

Комментарий исходника

```
Handles notifications about changes in node observables
```

<a id="sym-809251"></a>

## FClusterObservable::FClusterObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 19 · function

```
FClusterObservable::FClusterObservable(const TSharedRef<IClusterResidence> & InResidence,const FDCMData_ObservableInfo & InObservableInfo,TWeakPtr<IClusterMonitorController> InController)
```

AST · строки 19–49

```
24 Инициализирует — : Controller(InController) , Residence(InResidence) , Id(InObservableInfo.Id) , Name(InObservableInfo.Name) , Type(InObservableInfo.Type) , Resolution(InObservableInfo.Resolution) , ParentName(InObservableInfo.ParentName.IsEmpty() ? TOptional<FString>() : InObservableInfo.ParentName) , TilePos(InObservableInfo.TilePos == FDCMData_ObservableInfo::InvalidTilePos ? TOptional<FIntPoint>() : InObservableInfo.TilePos)
34 Записывает в MediaSource значение NewObject<UNDIMediaSource>()
35 Вызывает ConfigureMediaSource(Name)
38 Записывает в MediaPlayer значение NewObject<UMediaPlayer>()
39 Записывает в MediaPlayer->PlayOnOpen значение true
40 Вызывает MediaPlayer->SetLooping(false)
43 Записывает в MediaTexture значение NewObject<UMediaTexture>()
44 Записывает в MediaTexture->AutoClear значение true
45 Записывает в MediaTexture->ClearColor значение FLinearColor::Black
46 Записывает в MediaTexture->NewStyleOutput значение true
47 Вызывает MediaTexture->SetMediaPlayer(MediaPlayer)
48 Вызывает MediaTexture->UpdateResource()
```

<a id="sym-809252"></a>

## FClusterObservable::~FClusterObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 51 · function

```
FClusterObservable::~FClusterObservable()
```

AST · строки 51–63

```
53 Если (IsValid(MediaPlayer))
55   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
58 Если (TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin())
60   Вызывает PinnedController->GetMessenger()->OnMessage<FDCMMessage_StartSessionResponse>().RemoveAll(this)
61   Вызывает PinnedController->GetMessenger()->OnMessage<FDCMMessage_ObservableControlResponse>().RemoveAll(this)
```

<a id="sym-809253"></a>

## FClusterObservable::GetDefaultIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 65 · function

```
const FSlateBrush * FClusterObservable::GetDefaultIcon(EDCObservableType InObservableType)
```

AST · строки 65–88

```
67 Выбор ветви — switch (InObservableType)
69   Ветка EDCObservableType::Backbuffer
70     Возвращает FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.Backbuffer")
72   Ветка EDCObservableType::UI
73     Возвращает FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.UI")
73     Операция — ;
75   Ветка EDCObservableType::Viewport
76     Возвращает FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.Viewport")
78   Ветка EDCObservableType::ICVFXCamera
79     Возвращает FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.ICVFXCamera")
81   Ветка EDCObservableType::ICVFXCameraTile
82     Возвращает FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.ICVFXCameraTile")
84   Ветка EDCObservableType::None
85   Ветка default
86     Возвращает nullptr
```

<a id="sym-809254"></a>

## FClusterObservable::HasAnyUpdates

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 90 · function

```
bool FClusterObservable::HasAnyUpdates(const FDCMData_ObservableInfo & InObservableInfo) const
```

AST · строки 90–102

```
92 Вызывает checkSlow(Id == InObservableInfo.Id)
93 Вызывает checkSlow(Name.Equals(InObservableInfo.Name, ESearchCase::IgnoreCase))
96 Объявляет — const bool bSameResolution = (Resolution == InObservableInfo.Resolution);
99 Объявляет — const bool bUpdatesRequired = (!bSameResolution);
101 Возвращает bUpdatesRequired
```

<a id="sym-809255"></a>

## FClusterObservable::Update

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 104 · function

```
void FClusterObservable::Update(const FDCMData_ObservableInfo & InObservableInfo)
```

AST · строки 104–115

```
106 Вызывает checkSlow(InObservableInfo.IsValid())
107 Вызывает checkSlow(Id == InObservableInfo.Id)
108 Вызывает checkSlow(Name.Equals(InObservableInfo.Name, ESearchCase::IgnoreCase))
111 Записывает в Resolution значение InObservableInfo.Resolution
114 Вызывает OnObservableUpdated().Broadcast()
```

<a id="sym-809256"></a>

## FClusterObservable::IsSessionRunning

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 117 · function

```
bool FClusterObservable::IsSessionRunning() const
```

Результат определяет оператор != для левого операнда SessionState и правого операнда ESessionState::None.

AST · строки 117–120

```
119 Возвращает SessionState != ESessionState::None
```

<a id="sym-809257"></a>

## FClusterObservable::StartSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 122 · function

```
void FClusterObservable::StartSession()
```

AST · строки 122–163

```
125 Объявляет — const bool bHasStartedSession = IsSessionRunning();
126 Если (bHasStartedSession)
128   Завершает вызов без значения
132 Вызывает SetSessionState(ESessionState::Transition)
135 Объявляет — TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin();
136 Если (!PinnedController.IsValid())
138   Вызывает SetSessionState(ESessionState::Error)
139   Завершает вызов без значения
143 Вызывает PinnedController->GetMessenger()->OnMessage<FDCMMessage_StartSessionResponse>().AddSP(this, &FClusterObservable::OnStartSessionResponse)
144 Вызывает PinnedController->GetMessenger()->OnMessage<FDCMMessage_ObservableControlResponse>().AddSP(this, &FClusterObservable::OnObservableControlResponse)
147 Вызывает MediaPlayer->OnMediaEvent().AddRaw(this, &FClusterObservable::OnMediaEvent)
150 Объявляет — const FMessageAddress ObservableAddress = PinnedController->GetMessenger()->GetAddress(Residence->GetClusterId(), Residence->GetNodeId());
151 Если (!ObservableAddress.IsValid())
153   Вызывает SetSessionState(ESessionState::Error)
154   Завершает вызов без значения
158 Вызывает PinnedController->GetMessenger()->Send({ ObservableAddress }, FDCMMessage_StartSessionRequest { .ObservableId = GetId(), })
```

<a id="sym-809258"></a>

## FClusterObservable::StopSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 165 · function

```
void FClusterObservable::StopSession()
```

AST · строки 165–208

```
168 Объявляет — const bool bHasStartedSession = IsSessionRunning();
169 Если (!bHasStartedSession)
171   Завершает вызов без значения
175 Вызывает SetSessionState(ESessionState::None)
178 Объявляет — TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin();
179 Если (!PinnedController.IsValid())
181   Завершает вызов без значения
185 Вызывает PinnedController->GetMessenger()->OnMessage<FDCMMessage_StartSessionResponse>().RemoveAll(this)
186 Вызывает PinnedController->GetMessenger()->OnMessage<FDCMMessage_ObservableControlResponse>().RemoveAll(this)
189 Если (MediaPlayer)
191   Вызывает MediaPlayer->OnMediaEvent().RemoveAll(this)
192   Вызывает MediaPlayer->Close()
196 Объявляет — const FMessageAddress ObservableAddress = PinnedController->GetMessenger()->GetAddress(Residence->GetClusterId(), Residence->GetNodeId());
197 Если (!ObservableAddress.IsValid())
199   Завершает вызов без значения
203 Вызывает PinnedController->GetMessenger()->Send({ ObservableAddress }, FDCMMessage_StopSessionRequest { .ObservableId = GetId(), })
```

<a id="sym-809259"></a>

## FClusterObservable::Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 210 · function

```
void FClusterObservable::Play()
```

AST · строки 210–237

```
212 Если (!IsSessionRunning())
214   Завершает вызов без значения
217 Если (!IsValid(MediaPlayer) || !IsValid(MediaSource))
219   Завершает вызов без значения
222 Если (MediaPlayer->IsPlaying())
224   Завершает вызов без значения
227 Если (MediaPlayer->IsPaused())
229   Вызывает MediaPlayer->Play()
232 Если (MediaPlayer->IsClosed())
234   Вызывает UE_LOGF(LogClusterMonitorEditor, Display, "Observable '%ls' starting playback", *GetName())
235   Вызывает MediaPlayer->OpenSource(MediaSource)
```

<a id="sym-809260"></a>

## FClusterObservable::Pause

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 239 · function

```
void FClusterObservable::Pause()
```

AST · строки 239–259

```
241 Если (!IsSessionRunning())
243   Завершает вызов без значения
246 Если (!IsValid(MediaPlayer))
248   Завершает вызов без значения
251 Если (MediaPlayer->IsPaused())
253   Вызывает MediaPlayer->Play()
255 Иначе
257   Вызывает MediaPlayer->Pause()
```

<a id="sym-809261"></a>

## FClusterObservable::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 261 · function

```
void FClusterObservable::Stop()
```

AST · строки 261–279

```
263 Если (!IsSessionRunning())
265   Завершает вызов без значения
268 Если (!IsValid(MediaPlayer))
270   Завершает вызов без значения
273 Если (MediaPlayer->IsClosed())
275   Завершает вызов без значения
278 Вызывает MediaPlayer->Close()
```

<a id="sym-809262"></a>

## FClusterObservable::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 281 · function

```
void FClusterObservable::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 281–286

```
283 Вызывает Collector.AddReferencedObject(MediaPlayer)
284 Вызывает Collector.AddReferencedObject(MediaSource)
285 Вызывает Collector.AddReferencedObject(MediaTexture)
```

<a id="sym-809263"></a>

## FClusterObservable::SetSessionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 288 · function

```
void FClusterObservable::SetSessionState(ESessionState InNewState)
```

AST · строки 288–299

```
290 Объявляет — const bool bNewState = (SessionState != InNewState);
291 Записывает в SessionState значение InNewState
294 Если (bNewState)
296   Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Observable '%ls' changed state to %d", *GetName(), static_cast<int32>(InNewState))
297   Вызывает OnSessionStateChanged().Broadcast(SessionState)
```

<a id="sym-809264"></a>

## FClusterObservable::ConfigureMediaSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 301 · function

```
void FClusterObservable::ConfigureMediaSource(const FString & InObservableName)
```

AST · строки 301–313

```
303 Объявляет — FString MediaSourceName = *FString::Printf(TEXT("%s (%s)"), *Residence->GetHostname(), *InObservableName);
305 Вызывает MediaSourceName.ReplaceInline(TEXT(":"), TEXT(" "))
307 Записывает в MediaSource->bAutoDetectInput значение false
308 Записывает в MediaSource->MediaConfiguration.MediaConnection.Protocol значение FName("ndi")
309 Записывает в MediaSource->MediaConfiguration.MediaConnection.PortIdentifier значение 0
310 Записывает в MediaSource->MediaConfiguration.MediaMode.DeviceModeIdentifier значение 0
311 Записывает в MediaSource->MediaConfiguration.MediaConnection.Device.DeviceIdentifier значение 0
312 Записывает в MediaSource->MediaConfiguration.MediaConnection.Device.DeviceName значение *MediaSourceName
```

<a id="sym-809265"></a>

## FClusterObservable::OnMediaEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 315 · function

```
void FClusterObservable::OnMediaEvent(EMediaEvent MediaEvent)
```

AST · строки 315–353

```
317 Выбор ветви — switch (MediaEvent)
319   Ветка EMediaEvent::MediaConnecting
320     Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Media event for '%ls': Connecting", *GetName())
321     Вызывает SetSessionState(ESessionState::Transition)
322     Выходит из ближайшего цикла или switch — break;
324   Ветка EMediaEvent::MediaOpened
325     Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Media event for '%ls': Opened", *GetName())
326     Вызывает SetSessionState(ESessionState::Inactive)
327     Выходит из ближайшего цикла или switch — break;
329   Ветка EMediaEvent::MediaOpenFailed
330     Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Media event for '%ls': OpenFailed", *GetName())
331     Вызывает SetSessionState(ESessionState::Error)
332     Выходит из ближайшего цикла или switch — break;
334   Ветка EMediaEvent::PlaybackResumed
335     Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Media event for '%ls': PlaybackResumed", *GetName())
336     Вызывает SetSessionState(ESessionState::Active)
337     Выходит из ближайшего цикла или switch — break;
339   Ветка EMediaEvent::PlaybackSuspended
340     Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Media event for '%ls': Suspended", *GetName())
341     Вызывает SetSessionState(ESessionState::Inactive)
342     Выходит из ближайшего цикла или switch — break;
344   Ветка EMediaEvent::MediaClosed
345     Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Media event for '%ls': Closed", *GetName())
346     Вызывает SetSessionState(ESessionState::Inactive)
347     Выходит из ближайшего цикла или switch — break;
349   Ветка default
350     Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Media event for '%ls': %d", *GetName(), static_cast<int32>(MediaEvent))
351     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-809266"></a>

## FClusterObservable::OnStartSessionResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 355 · function

```
void FClusterObservable::OnStartSessionResponse(const FDCEndpoint & InEndpoint,const FDCMMessage_StartSessionResponse & InMessage)
```

AST · строки 355–394

```
359 Если (InMessage.ObservableId != GetId())
361   Завершает вызов без значения
365 Если (InMessage.Result != EDCRequestResult::Ok)
367   Вызывает UE_LOGF(LogClusterMonitorEditor, Warning, "Observable '%ls' failed to start session", *GetName())
368   Вызывает SetSessionState(ESessionState::Error)
369   Завершает вызов без значения
373 Объявляет — TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin();
374 Если (!PinnedController.IsValid())
376   Вызывает UE_LOGF(LogClusterMonitorEditor, Warning, "Observable '%ls' can't access the controller anymore", *GetName())
377   Вызывает SetSessionState(ESessionState::Error)
378   Завершает вызов без значения
382 Вызывает PinnedController->GetMessenger()->Send({ InEndpoint.Address }, FDCMMessage_ObservableControlRequest { .ObservableId = GetId(), .Command = EDCControlCommand::Play, })
389 Вызывает UE_LOGF(LogClusterMonitorEditor, Display, "Observable '%ls' starting playback: %ls", *GetName(), *MediaSource->MediaConfiguration.MediaConnection.Device.DeviceName.ToString())
393 Вызывает MediaPlayer->OpenSource(MediaSource)
```

<a id="sym-809267"></a>

## FClusterObservable::OnObservableControlResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.cpp, строка 396 · function

```
void FClusterObservable::OnObservableControlResponse(const FDCEndpoint & InEndpoint,const FDCMMessage_ObservableControlResponse & InMessage)
```

AST · строки 396–416

```
400 Если (InMessage.ObservableId != GetId())
402   Завершает вызов без значения
406 Если (InMessage.Result != EDCRequestResult::Ok)
408   Вызывает UE_LOGF(LogClusterMonitorEditor, Warning, "Observable '%ls' failed to process control command '%ls'", *GetName(), *StaticEnum<EDCControlCommand>()->GetNameStringByValue(static_cast<int64>(InMessage.Command)))
411   Завершает вызов без значения
414 Вызывает UE_LOGF(LogClusterMonitorEditor, Verbose, "Observable '%ls' processed '%ls' successfully", *GetName(), *StaticEnum<EDCControlCommand>()->GetNameStringByValue(static_cast<int64>(InMessage.Command)))
```

<a id="sym-809268"></a>

## FClusterObservable::FClusterObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 29 · prototype

```
FClusterObservable::FClusterObservable(const TSharedRef<IClusterResidence> & InResidence,const FDCMData_ObservableInfo & InObservableInfo,TWeakPtr<IClusterMonitorController> InController)
```

[Разбор связанной реализации](symbols-0810.md#sym-809251)

<a id="sym-809269"></a>

## FClusterObservable::GetDefaultIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 35 · prototype

```
const FSlateBrush * FClusterObservable::GetDefaultIcon(EDCObservableType InObservableType)
```

[Разбор связанной реализации](symbols-0810.md#sym-809253)

Комментарий исходника

```
Returns default icon for the specified observable type
```

<a id="sym-809270"></a>

## FClusterObservable::GetResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 41 · function

```
TSharedRef<IClusterResidence> FClusterObservable::GetResidence() const
```

AST · строки 41–44

```
43 Возвращает Residence
```

<a id="sym-809271"></a>

## FClusterObservable::GetId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 46 · function

```
FGuid FClusterObservable::GetId() const
```

AST · строки 46–49

```
48 Возвращает Id
```

<a id="sym-809272"></a>

## FClusterObservable::GetName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 51 · function

```
FString FClusterObservable::GetName() const
```

AST · строки 51–54

```
53 Возвращает Name
```

<a id="sym-809273"></a>

## FClusterObservable::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 56 · function

```
EDCObservableType FClusterObservable::GetType() const
```

AST · строки 56–59

```
58 Возвращает Type
```

<a id="sym-809274"></a>

## FClusterObservable::GetDisplayIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 61 · function

```
const FSlateBrush * FClusterObservable::GetDisplayIcon() const
```

Возвращает результат GetDefaultIcon с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает GetDefaultIcon(Type)
```

<a id="sym-809275"></a>

## FClusterObservable::GetResolution

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 66 · function

```
FIntPoint FClusterObservable::GetResolution() const
```

AST · строки 66–69

```
68 Возвращает Resolution
```

<a id="sym-809276"></a>

## FClusterObservable::IsTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 73 · function

```
bool FClusterObservable::IsTile() const
```

AST · строки 73–76

```
75 Возвращает ParentName.IsSet() && TilePos.IsSet()
```

<a id="sym-809277"></a>

## FClusterObservable::GetParentName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 78 · function

```
TOptional<FString> FClusterObservable::GetParentName() const
```

AST · строки 78–81

```
80 Возвращает ParentName
```

<a id="sym-809278"></a>

## FClusterObservable::GetTilePos

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 83 · function

```
TOptional<FIntPoint> FClusterObservable::GetTilePos() const
```

AST · строки 83–86

```
85 Возвращает TilePos
```

<a id="sym-809279"></a>

## FClusterObservable::GetSessionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 90 · function

```
ESessionState FClusterObservable::GetSessionState() const
```

AST · строки 90–93

```
92 Возвращает SessionState
```

<a id="sym-809280"></a>

## FClusterObservable::HasAnyUpdates

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 95 · prototype

```
bool FClusterObservable::HasAnyUpdates(const FDCMData_ObservableInfo & InObservableInfo) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809254)

<a id="sym-809281"></a>

## FClusterObservable::Update

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 96 · prototype

```
void FClusterObservable::Update(const FDCMData_ObservableInfo & InObservableInfo)
```

[Разбор связанной реализации](symbols-0810.md#sym-809255)

<a id="sym-809282"></a>

## FClusterObservable::IsSessionRunning

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 100 · prototype

```
bool FClusterObservable::IsSessionRunning() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809256)

<a id="sym-809283"></a>

## FClusterObservable::StartSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 101 · prototype

```
void FClusterObservable::StartSession()
```

[Разбор связанной реализации](symbols-0810.md#sym-809257)

<a id="sym-809284"></a>

## FClusterObservable::StopSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 102 · prototype

```
void FClusterObservable::StopSession()
```

[Разбор связанной реализации](symbols-0810.md#sym-809258)

<a id="sym-809285"></a>

## FClusterObservable::Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 106 · prototype

```
void FClusterObservable::Play()
```

[Разбор связанной реализации](symbols-0810.md#sym-809259)

<a id="sym-809286"></a>

## FClusterObservable::Pause

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 107 · prototype

```
void FClusterObservable::Pause()
```

[Разбор связанной реализации](symbols-0810.md#sym-809260)

<a id="sym-809287"></a>

## FClusterObservable::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 108 · prototype

```
void FClusterObservable::Stop()
```

[Разбор связанной реализации](symbols-0810.md#sym-809261)

<a id="sym-809288"></a>

## FClusterObservable::GetMediaSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 112 · function

```
UNDIMediaSource * FClusterObservable::GetMediaSource() const
```

AST · строки 112–115

```
114 Возвращает MediaSource
```

<a id="sym-809289"></a>

## FClusterObservable::GetMediaTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 117 · function

```
UMediaTexture * FClusterObservable::GetMediaTexture() const
```

AST · строки 117–120

```
119 Возвращает MediaTexture
```

<a id="sym-809290"></a>

## FClusterObservable::GetMediaPlayer

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 122 · function

```
UMediaPlayer * FClusterObservable::GetMediaPlayer() const
```

AST · строки 122–125

```
124 Возвращает MediaPlayer
```

<a id="sym-809291"></a>

## FClusterObservable::OnSessionStateChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 129 · function

```
FSessionStateChangedEvent & FClusterObservable::OnSessionStateChanged()
```

Границы Ctags · строки 129–132

```
131 Возвращает SessionStateChangedEvent
```

<a id="sym-809292"></a>

## FClusterObservable::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 134 · function

```
FObservableUpdatedEvent & FClusterObservable::OnObservableUpdated()
```

Границы Ctags · строки 134–137

```
136 Возвращает ObservableUpdatedEvent
```

<a id="sym-809293"></a>

## FClusterObservable::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 144 · prototype

```
void FClusterObservable::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0810.md#sym-809262)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-809294"></a>

## FClusterObservable::GetReferencerName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 145 · function

```
FString FClusterObservable::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FClusterObservable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает TEXT("FClusterObservable")
```

<a id="sym-809295"></a>

## FClusterObservable::SetSessionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 154 · prototype

```
void FClusterObservable::SetSessionState(ESessionState InNewState)
```

[Разбор связанной реализации](symbols-0810.md#sym-809263)

Комментарий исходника

```
Set new session state
```

<a id="sym-809296"></a>

## FClusterObservable::ConfigureMediaSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 157 · prototype

```
void FClusterObservable::ConfigureMediaSource(const FString & InObservableName)
```

[Разбор связанной реализации](symbols-0810.md#sym-809264)

Комментарий исходника

```
Configures the media source based on the specified name
```

<a id="sym-809297"></a>

## FClusterObservable::OnMediaEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 162 · prototype

```
void FClusterObservable::OnMediaEvent(EMediaEvent MediaEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809265)

Комментарий исходника

```
Handles state events from the media player
```

<a id="sym-809298"></a>

## FClusterObservable::OnStartSessionResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 165 · prototype

```
void FClusterObservable::OnStartSessionResponse(const FDCEndpoint & InEndpoint,const FDCMMessage_StartSessionResponse & InMessage)
```

[Разбор связанной реализации](symbols-0810.md#sym-809266)

Комментарий исходника

```
Handles StartSession responses
```

<a id="sym-809299"></a>

## FClusterObservable::OnObservableControlResponse

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterObservable.h, строка 168 · prototype

```
void FClusterObservable::OnObservableControlResponse(const FDCEndpoint & InEndpoint,const FDCMMessage_ObservableControlResponse & InMessage)
```

[Разбор связанной реализации](symbols-0810.md#sym-809267)

Комментарий исходника

```
Handles control (play, pause, stop) responses
```

<a id="sym-809300"></a>

## FClusterResidence::FClusterResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.cpp, строка 8 · function

```
FClusterResidence::FClusterResidence(const FDCMData_ResidenceDescriptor & InResidence)
```

AST · строки 8–17

```
9 Инициализирует — : ClusterId(InResidence.ClusterId) , ClusterName(TEXT("Cluster")) , NodeId(InResidence.NodeId) , NodeName(InResidence.NodeName) , Hostname(InResidence.Hostname) , bIsPrimary(InResidence.bIsPrimary) , bIsOffscreen(InResidence.bIsOffscreen)
16 Пустое тело функции.
```

<a id="sym-809301"></a>

## FClusterResidence::FClusterResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 19 · prototype

```
FClusterResidence::FClusterResidence(const FDCMData_ResidenceDescriptor & InResidence)
```

[Разбор связанной реализации](symbols-0810.md#sym-809300)

<a id="sym-809302"></a>

## FClusterResidence::~FClusterResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 20 · prototype

```
FClusterResidence::~FClusterResidence()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809303"></a>

## FClusterResidence::GetClusterId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 26 · function

```
FGuid FClusterResidence::GetClusterId() const
```

AST · строки 26–29

```
28 Возвращает ClusterId
```

<a id="sym-809304"></a>

## FClusterResidence::GetClusterName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 31 · function

```
FString FClusterResidence::GetClusterName() const
```

AST · строки 31–34

```
33 Возвращает ClusterName
```

<a id="sym-809305"></a>

## FClusterResidence::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 36 · function

```
FGuid FClusterResidence::GetNodeId() const
```

AST · строки 36–39

```
38 Возвращает NodeId
```

<a id="sym-809306"></a>

## FClusterResidence::GetNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 41 · function

```
FString FClusterResidence::GetNodeName() const
```

AST · строки 41–44

```
43 Возвращает NodeName
```

<a id="sym-809307"></a>

## FClusterResidence::GetHostname

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 46 · function

```
FString FClusterResidence::GetHostname() const
```

AST · строки 46–49

```
48 Возвращает Hostname
```

<a id="sym-809308"></a>

## FClusterResidence::IsNodeOffscreen

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 51 · function

```
bool FClusterResidence::IsNodeOffscreen() const
```

AST · строки 51–54

```
53 Возвращает bIsOffscreen
```

<a id="sym-809309"></a>

## FClusterResidence::GetActiveObservablesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 56 · function

```
int32 FClusterResidence::GetActiveObservablesNum() const
```

AST · строки 56–59

```
58 Возвращает ActiveObservablesNum
```

<a id="sym-809310"></a>

## FClusterResidence::GetConnectionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 61 · function

```
EConnectionState FClusterResidence::GetConnectionState() const
```

AST · строки 61–64

```
63 Возвращает ConnectionState
```

<a id="sym-809311"></a>

## FClusterResidence::SetConnectionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/ClusterResidence.h, строка 66 · function

```
void FClusterResidence::SetConnectionState(EConnectionState InNewState)
```

Выполняет присваивание ConnectionState из InNewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в ConnectionState значение InNewState
```

<a id="sym-809312"></a>

## IClusterMonitorController::~IClusterMonitorController

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 25 · prototype

```
IClusterMonitorController::~IClusterMonitorController()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809313"></a>

## IClusterMonitorController::GetMessenger

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 30 · prototype

```
TSharedRef<UE::nDisplay::Monitor::FDCMessenger> IClusterMonitorController::GetMessenger()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809314"></a>

## IClusterMonitorController::StartCommunication

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 33 · prototype

```
bool IClusterMonitorController::StartCommunication()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809315"></a>

## IClusterMonitorController::StopCommunication

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 36 · prototype

```
void IClusterMonitorController::StopCommunication()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809316"></a>

## IClusterMonitorController::GetObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 42 · prototype

```
TSharedPtr<IClusterObservable> IClusterMonitorController::GetObservable(const FGuid & Guid) const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809317"></a>

## IClusterMonitorController::GetResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 45 · prototype

```
TSharedPtr<IClusterResidence> IClusterMonitorController::GetResidence(const FGuid & ObservableGuid) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809318"></a>

## IClusterMonitorController::GetObservablesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 48 · prototype

```
int32 IClusterMonitorController::GetObservablesNum() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809319"></a>

## IClusterMonitorController::GetActiveSessionsNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 51 · prototype

```
int32 IClusterMonitorController::GetActiveSessionsNum() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809320"></a>

## IClusterMonitorController::GetUnresponsiveNodesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 54 · prototype

```
int32 IClusterMonitorController::GetUnresponsiveNodesNum() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809321"></a>

## IClusterMonitorController::Rescan

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 57 · prototype

```
void IClusterMonitorController::Rescan()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809322"></a>

## IClusterMonitorController::ClearUnresponsiveEndpoints

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 60 · prototype

```
void IClusterMonitorController::ClearUnresponsiveEndpoints()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809323"></a>

## IClusterMonitorController::RequestSessionStart

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 65 · prototype

```
void IClusterMonitorController::RequestSessionStart(const FGuid & Observable)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809324"></a>

## IClusterMonitorController::RequestSessionStop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 68 · prototype

```
void IClusterMonitorController::RequestSessionStop(const FGuid & Observable)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809325"></a>

## IClusterMonitorController::RequestAllSessionsStop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 71 · prototype

```
void IClusterMonitorController::RequestAllSessionsStop()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809326"></a>

## IClusterMonitorController::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 76 · prototype

```
IClusterMonitorController::DECLARE_EVENT_OneParam(IClusterMonitorController,FObservableJoinedEvent,const TSharedRef<IClusterObservable> &)
```

Явное объявление · строки 76–76

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FObservableJoinedEvent,const TSharedRef<IClusterObservable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809327"></a>

## IClusterMonitorController::OnObservableJoined

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 77 · prototype

```
FObservableJoinedEvent & IClusterMonitorController::OnObservableJoined()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809328"></a>

## IClusterMonitorController::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 80 · prototype

```
IClusterMonitorController::DECLARE_EVENT_OneParam(IClusterMonitorController,FObservableUpdatedEvent,const TSharedRef<IClusterObservable> &)
```

Явное объявление · строки 80–80

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FObservableUpdatedEvent,const TSharedRef<IClusterObservable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809329"></a>

## IClusterMonitorController::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 81 · prototype

```
FObservableUpdatedEvent & IClusterMonitorController::OnObservableUpdated()
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809330"></a>

## IClusterMonitorController::DECLARE_EVENT_TwoParams

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 84 · prototype

```
IClusterMonitorController::DECLARE_EVENT_TwoParams(IClusterMonitorController,FObservableLeftEvent,const TSharedRef<IClusterObservable> &,const FString &)
```

Явное объявление · строки 84–84

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FObservableLeftEvent,const TSharedRef<IClusterObservable> &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-809331"></a>

## IClusterMonitorController::OnObservableLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 85 · prototype

```
FObservableLeftEvent & IClusterMonitorController::OnObservableLeft()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809332"></a>

## IClusterMonitorController::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 88 · prototype

```
IClusterMonitorController::DECLARE_EVENT_OneParam(IClusterMonitorController,FObservableTimeoutEvent,const TSharedRef<IClusterObservable> &)
```

Явное объявление · строки 88–88

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FObservableTimeoutEvent,const TSharedRef<IClusterObservable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809333"></a>

## IClusterMonitorController::OnObservableTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 89 · prototype

```
FObservableTimeoutEvent & IClusterMonitorController::OnObservableTimeout()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809334"></a>

## IClusterMonitorController::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 94 · prototype

```
IClusterMonitorController::DECLARE_EVENT_OneParam(IClusterMonitorController,FSessionStartRequestedEvent,const TSharedRef<IClusterObservable> &)
```

Явное объявление · строки 94–94

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FSessionStartRequestedEvent,const TSharedRef<IClusterObservable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809335"></a>

## IClusterMonitorController::OnSessionStartRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 95 · prototype

```
FSessionStartRequestedEvent & IClusterMonitorController::OnSessionStartRequested()
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809336"></a>

## IClusterMonitorController::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 98 · prototype

```
IClusterMonitorController::DECLARE_EVENT_OneParam(IClusterMonitorController,FSessionStopRequestedEvent,const TSharedRef<IClusterObservable> &)
```

Явное объявление · строки 98–98

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FSessionStopRequestedEvent,const TSharedRef<IClusterObservable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809337"></a>

## IClusterMonitorController::OnSessionStopRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 99 · prototype

```
FSessionStopRequestedEvent & IClusterMonitorController::OnSessionStopRequested()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809338"></a>

## IClusterMonitorController::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 102 · prototype

```
IClusterMonitorController::DECLARE_EVENT_OneParam(IClusterMonitorController,FSessionStartedEvent,const TSharedRef<IClusterObservable> &)
```

Явное объявление · строки 102–102

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FSessionStartedEvent,const TSharedRef<IClusterObservable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809339"></a>

## IClusterMonitorController::OnSessionStarted

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 103 · prototype

```
FSessionStartedEvent & IClusterMonitorController::OnSessionStarted()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809340"></a>

## IClusterMonitorController::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 106 · prototype

```
IClusterMonitorController::DECLARE_EVENT_OneParam(IClusterMonitorController,FSessionStoppedEvent,const TSharedRef<IClusterObservable> &)
```

Явное объявление · строки 106–106

```
Объявляет событие. Аргументы объявления — (IClusterMonitorController,FSessionStoppedEvent,const TSharedRef<IClusterObservable> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809341"></a>

## IClusterMonitorController::OnSessionStopped

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterMonitorController.h, строка 107 · prototype

```
FSessionStoppedEvent & IClusterMonitorController::OnSessionStopped()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809342"></a>

## IClusterObservable::~IClusterObservable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 26 · prototype

```
IClusterObservable::~IClusterObservable()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809343"></a>

## IClusterObservable::GetResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 45 · prototype

```
TSharedRef<IClusterResidence> IClusterObservable::GetResidence() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809344"></a>

## IClusterObservable::GetId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 48 · prototype

```
FGuid IClusterObservable::GetId() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809345"></a>

## IClusterObservable::GetName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 51 · prototype

```
FString IClusterObservable::GetName() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809346"></a>

## IClusterObservable::GetType

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 54 · prototype

```
EDCObservableType IClusterObservable::GetType() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809347"></a>

## IClusterObservable::GetDisplayIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 57 · prototype

```
const FSlateBrush * IClusterObservable::GetDisplayIcon() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809348"></a>

## IClusterObservable::GetResolution

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 60 · prototype

```
FIntPoint IClusterObservable::GetResolution() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809349"></a>

## IClusterObservable::IsTile

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 65 · prototype

```
bool IClusterObservable::IsTile() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809350"></a>

## IClusterObservable::GetParentName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 68 · prototype

```
TOptional<FString> IClusterObservable::GetParentName() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809351"></a>

## IClusterObservable::GetTilePos

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 71 · prototype

```
TOptional<FIntPoint> IClusterObservable::GetTilePos() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809352"></a>

## IClusterObservable::GetSessionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 76 · prototype

```
ESessionState IClusterObservable::GetSessionState() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809353"></a>

## IClusterObservable::HasAnyUpdates

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 79 · prototype

```
bool IClusterObservable::HasAnyUpdates(const FDCMData_ObservableInfo & InObservableInfo) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809354"></a>

## IClusterObservable::Update

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 82 · prototype

```
void IClusterObservable::Update(const FDCMData_ObservableInfo & InObservableInfo)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809355"></a>

## IClusterObservable::IsSessionRunning

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 87 · prototype

```
bool IClusterObservable::IsSessionRunning() const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809356"></a>

## IClusterObservable::StartSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 90 · prototype

```
void IClusterObservable::StartSession()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809357"></a>

## IClusterObservable::StopSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 93 · prototype

```
void IClusterObservable::StopSession()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809358"></a>

## IClusterObservable::Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 98 · prototype

```
void IClusterObservable::Play()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809359"></a>

## IClusterObservable::Pause

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 101 · prototype

```
void IClusterObservable::Pause()
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809360"></a>

## IClusterObservable::Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 104 · prototype

```
void IClusterObservable::Stop()
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809361"></a>

## IClusterObservable::GetMediaSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 109 · prototype

```
UNDIMediaSource * IClusterObservable::GetMediaSource() const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809362"></a>

## IClusterObservable::GetMediaTexture

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 112 · prototype

```
UMediaTexture * IClusterObservable::GetMediaTexture() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809363"></a>

## IClusterObservable::GetMediaPlayer

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 115 · prototype

```
UMediaPlayer * IClusterObservable::GetMediaPlayer() const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809364"></a>

## IClusterObservable::DECLARE_EVENT_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 120 · prototype

```
IClusterObservable::DECLARE_EVENT_OneParam(IClusterObservable,FSessionStateChangedEvent,ESessionState)
```

Явное объявление · строки 120–120

```
Объявляет событие. Аргументы объявления — (IClusterObservable,FSessionStateChangedEvent,ESessionState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-809365"></a>

## IClusterObservable::OnSessionStateChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 121 · prototype

```
FSessionStateChangedEvent & IClusterObservable::OnSessionStateChanged()
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809366"></a>

## IClusterObservable::DECLARE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 124 · prototype

```
IClusterObservable::DECLARE_EVENT(IClusterObservable,FObservableUpdatedEvent)
```

Явное объявление · строки 124–124

```
Объявляет событие. Аргументы объявления — (IClusterObservable,FObservableUpdatedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-809367"></a>

## IClusterObservable::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterObservable.h, строка 125 · prototype

```
FObservableUpdatedEvent & IClusterObservable::OnObservableUpdated()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809368"></a>

## IClusterResidence::~IClusterResidence

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 20 · prototype

```
IClusterResidence::~IClusterResidence()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809369"></a>

## IClusterResidence::GetClusterId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 37 · prototype

```
FGuid IClusterResidence::GetClusterId() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809370"></a>

## IClusterResidence::GetClusterName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 40 · prototype

```
FString IClusterResidence::GetClusterName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809371"></a>

## IClusterResidence::GetNodeId

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 43 · prototype

```
FGuid IClusterResidence::GetNodeId() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809372"></a>

## IClusterResidence::GetNodeName

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 46 · prototype

```
FString IClusterResidence::GetNodeName() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809373"></a>

## IClusterResidence::GetHostname

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 49 · prototype

```
FString IClusterResidence::GetHostname() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809374"></a>

## IClusterResidence::IsNodeOffscreen

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 52 · prototype

```
bool IClusterResidence::IsNodeOffscreen() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809375"></a>

## IClusterResidence::GetActiveObservablesNum

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 55 · prototype

```
int32 IClusterResidence::GetActiveObservablesNum() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809376"></a>

## IClusterResidence::GetConnectionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 58 · prototype

```
EConnectionState IClusterResidence::GetConnectionState() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809377"></a>

## IClusterResidence::SetConnectionState

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Core/IClusterResidence.h, строка 61 · prototype

```
void IClusterResidence::SetConnectionState(EConnectionState InNewState)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-809378"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogClusterMonitorEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-809379"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogClusterMonitorEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-809380"></a>

## FDCMonitorEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.cpp, строка 23 · function

```
void FDCMonitorEditorModule::StartupModule()
```

AST · строки 23–27

```
25 Вызывает RegisterSettings()
26 Вызывает RegisterTabs()
```

<a id="sym-809381"></a>

## FDCMonitorEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.cpp, строка 29 · function

```
void FDCMonitorEditorModule::ShutdownModule()
```

AST · строки 29–33

```
31 Вызывает UnregisterTabs()
32 Вызывает UnregisterSettings()
```

<a id="sym-809382"></a>

## FDCMonitorEditorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.cpp, строка 35 · function

```
void FDCMonitorEditorModule::RegisterSettings()
```

AST · строки 35–47

```
37 Если (ISettingsModule* const SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
39   Вызывает SettingsModule->RegisterSettings( NAME_ClusterMonitor_Container, NAME_ClusterMonitor_Category, NAME_ClusterMonitor_Section, LOCTEXT("CME_SettingsName", "Cluster Monitor"), LOCTEXT("CME_SettingsDescription", "Configure cluster monitor settings"), GetMutableDefault<UDisplayClusterMonitorSettings>())
```

<a id="sym-809383"></a>

## FDCMonitorEditorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.cpp, строка 49 · function

```
void FDCMonitorEditorModule::UnregisterSettings()
```

AST · строки 49–59

```
51 Если (ISettingsModule* const SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>(TEXT("Settings")))
53   Вызывает SettingsModule->UnregisterSettings( NAME_ClusterMonitor_Container, NAME_ClusterMonitor_Category, NAME_ClusterMonitor_Section )
```

<a id="sym-809384"></a>

## FDCMonitorEditorModule::RegisterTabs

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.cpp, строка 61 · function

```
void FDCMonitorEditorModule::RegisterTabs()
```

AST · строки 61–66

```
63 Объявляет — const IWorkspaceMenuStructure& WorkspaceMenuStructure = WorkspaceMenu::GetMenuStructure();
64 Объявляет — TSharedRef<FWorkspaceItem> Category = WorkspaceMenuStructure.GetLevelEditorVirtualProductionCategory();
65 Вызывает SClusterMonitorPanel::RegisterTabSpawner(Category)
```

<a id="sym-809385"></a>

## FDCMonitorEditorModule::UnregisterTabs

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.cpp, строка 68 · function

```
void FDCMonitorEditorModule::UnregisterTabs()
```

Передаёт управление SClusterMonitorPanel::UnregisterTabSpawner без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает SClusterMonitorPanel::UnregisterTabSpawner()
```

<a id="sym-809386"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.cpp, строка 76 · prototype

```
IMPLEMENT_MODULE(FDCMonitorEditorModule,DisplayClusterMonitorEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-809387"></a>

## FDCMonitorEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.h, строка 24 · prototype

```
void FDCMonitorEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809380)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-809388"></a>

## FDCMonitorEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.h, строка 25 · prototype

```
void FDCMonitorEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809381)

<a id="sym-809389"></a>

## FDCMonitorEditorModule::RegisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.h, строка 31 · prototype

```
void FDCMonitorEditorModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0810.md#sym-809382)

Комментарий исходника

```
Registers internal settings
```

<a id="sym-809390"></a>

## FDCMonitorEditorModule::UnregisterSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.h, строка 34 · prototype

```
void FDCMonitorEditorModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0810.md#sym-809383)

Комментарий исходника

```
Unregisters internal settings
```

<a id="sym-809391"></a>

## FDCMonitorEditorModule::RegisterTabs

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.h, строка 37 · prototype

```
void FDCMonitorEditorModule::RegisterTabs()
```

[Разбор связанной реализации](symbols-0810.md#sym-809384)

Комментарий исходника

```
Registers internal UI tabs
```

<a id="sym-809392"></a>

## FDCMonitorEditorModule::UnregisterTabs

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorModule.h, строка 40 · prototype

```
void FDCMonitorEditorModule::UnregisterTabs()
```

[Разбор связанной реализации](symbols-0810.md#sym-809385)

Комментарий исходника

```
Unregisters internal UI tabs
```

<a id="sym-809393"></a>

## FDCMonitorEditorStyle::FDCMonitorEditorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorStyle.cpp, строка 15 · function

```
FDCMonitorEditorStyle::FDCMonitorEditorStyle()
```

AST · строки 15–20

```
16 Инициализирует — : FSlateStyleSet("ClusterMonitorEditorStyle")
18 Вызывает Initialize()
19 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-809394"></a>

## FDCMonitorEditorStyle::~FDCMonitorEditorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorStyle.cpp, строка 22 · function

```
FDCMonitorEditorStyle::~FDCMonitorEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-809395"></a>

## FDCMonitorEditorStyle::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorStyle.cpp, строка 27 · function

```
FDCMonitorEditorStyle & FDCMonitorEditorStyle::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FDCMonitorEditorStyle Instance;
30 Возвращает Instance
```

<a id="sym-809396"></a>

## FDCMonitorEditorStyle::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorStyle.cpp, строка 33 · function

```
void FDCMonitorEditorStyle::Initialize()
```

AST · строки 33–87

```
36 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("nDisplay"));
37 Если (!Plugin.IsValid())
39   Завершает вызов без значения
43 Объявляет — const FString ContentDir = Plugin->GetContentDir();
44 Вызывает SetContentRoot(ContentDir)
47 Объявляет — const FString CoreContentDir = FPaths::Combine(FPaths::EngineContentDir(), TEXT("Slate"));
48 Вызывает SetCoreContentRoot(CoreContentDir)
52 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
53 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
56 Вызывает Set("ClusterMonitor.TabIcon", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_TabIcon", Icon20x20))
59 Вызывает Set("ClusterMonitor.TreeItem.Backbuffer", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_Backbuffer", Icon16x16))
60 Вызывает Set("ClusterMonitor.TreeItem.Cluster", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_Cluster", Icon16x16))
61 Вызывает Set("ClusterMonitor.TreeItem.Node", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_Node", Icon16x16))
62 Вызывает Set("ClusterMonitor.TreeItem.NodeOffscreen", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_NodeOffscreen", Icon16x16))
63 Вызывает Set("ClusterMonitor.TreeItem.ICVFXCamera", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_ICVFXCamera", Icon16x16))
64 Вызывает Set("ClusterMonitor.TreeItem.ICVFXCameraTile", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_ICVFXCameraTile", Icon16x16))
65 Вызывает Set("ClusterMonitor.TreeItem.UI", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_UI", Icon16x16))
66 Вызывает Set("ClusterMonitor.TreeItem.Viewport", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Item_Viewport", Icon16x16))
69 Вызывает Set("ClusterMonitor.TreeColumn.Connection", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Info_Connection", Icon16x16))
70 Вызывает Set("ClusterMonitor.TreeColumn.Streaming", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Info_Streaming", Icon16x16))
73 Вызывает Set("ClusterMonitor.ConnStatus.Online", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Connection_Online", Icon16x16))
74 Вызывает Set("ClusterMonitor.ConnStatus.Timeout", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Connection_Timeout", Icon16x16))
75 Вызывает Set("ClusterMonitor.ConnStatus.Offline", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Connection_Disconnected", Icon16x16))
78 Вызывает Set("ClusterMonitor.SessionState.Inactive", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Session_Inactive", Icon16x16))
79 Вызывает Set("ClusterMonitor.SessionState.Active", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Session_Active", Icon16x16))
80 Вызывает Set("ClusterMonitor.SessionState.Transition", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Session_Transition", Icon16x16))
81 Вызывает Set("ClusterMonitor.SessionState.Error", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Session_Error", Icon16x16))
84 Вызывает Set("ClusterMonitor.Viewport.ZoomTo100", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Zoom_100", Icon16x16))
85 Вызывает Set("ClusterMonitor.Viewport.ZoomToFit", new IMAGE_BRUSH_SVG("Icons/ClusterMonitor/CM_Zoom_Fit", Icon16x16))
```

<a id="sym-809397"></a>

## FDCMonitorEditorStyle::FDCMonitorEditorStyle

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorStyle.h, строка 16 · prototype

```
FDCMonitorEditorStyle::FDCMonitorEditorStyle()
```

[Разбор связанной реализации](symbols-0810.md#sym-809393)

Комментарий исходника

```
Private singleton constructor
```

<a id="sym-809398"></a>

## FDCMonitorEditorStyle::Get

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorStyle.h, строка 24 · prototype

```
FDCMonitorEditorStyle & FDCMonitorEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0810.md#sym-809395)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-809399"></a>

## FDCMonitorEditorStyle::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/DCMonitorEditorStyle.h, строка 29 · prototype

```
void FDCMonitorEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0810.md#sym-809396)

Комментарий исходника

```
Initializes internal data
```

<a id="sym-809400"></a>

## SClusterMonitorPanel::RegisterTabSpawner

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 35 · function

```
void SClusterMonitorPanel::RegisterTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

AST · строки 35–65

```
38 Объявляет — auto RegisterTabSpawner = [InWorkspaceItem]() { FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(NAME_LevelEditorModuleName); TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager(); if (!LevelEditorTabManager.IsValid()) { return; } LevelEditorTabManager->RegisterTabSpawner(NAME_ClusterMonitorTabId, FOnSpawnTab::CreateStatic(&SClusterMonitorPanel::SpawnTab)) .SetDisplayName(LOCTEXT("TabTitle", "nDisplay Monitor")) .SetTooltipText(LOCTEXT("TooltipText", "Observe nDisplay cluster nodes")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FDCMonitorEditorStyle::Get().GetStyleSetName(), "ClusterMonitor.TabIcon")); };
56 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(NAME_LevelEditorModuleName);
57 Если (LevelEditorModule.GetLevelEditorTabManager())
59   Вызывает RegisterTabSpawner()
61 Иначе
63   Записывает в LevelEditorTabManagerChangedHandle значение LevelEditorModule.OnTabManagerChanged().AddLambda(RegisterTabSpawner)
```

<a id="sym-809401"></a>

## SClusterMonitorPanel::RegisterTabSpawner::__anon730b9b200102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 39 · function

```
SClusterMonitorPanel::RegisterTabSpawner::__anon730b9b200102()
```

Лямбда AST · строки 39–53

```
38 Захват лямбды — [InWorkspaceItem]
40 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::LoadModuleChecked<FLevelEditorModule>(NAME_LevelEditorModuleName);
41 Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
43 Если (!LevelEditorTabManager.IsValid())
45   Завершает вызов без значения
48 Вызывает LevelEditorTabManager->RegisterTabSpawner(NAME_ClusterMonitorTabId, FOnSpawnTab::CreateStatic(&SClusterMonitorPanel::SpawnTab)) .SetDisplayName(LOCTEXT("TabTitle", "nDisplay Monitor")) .SetTooltipText(LOCTEXT("TooltipText", "Observe nDisplay cluster nodes")) .SetGroup(InWorkspaceItem) .SetIcon(FSlateIcon(FDCMonitorEditorStyle::Get().GetStyleSetName(), "ClusterMonitor.TabIcon"))
```

<a id="sym-809402"></a>

## SClusterMonitorPanel::UnregisterTabSpawner

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 67 · function

```
void SClusterMonitorPanel::UnregisterTabSpawner()
```

AST · строки 67–86

```
69 Если (FSlateApplication::IsInitialized() && FModuleManager::Get().IsModuleLoaded(NAME_LevelEditorModuleName))
72   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(NAME_LevelEditorModuleName);
73   Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager;
74   Если (LevelEditorModule)
76     Записывает в LevelEditorTabManager значение LevelEditorModule->GetLevelEditorTabManager()
77     Вызывает LevelEditorModule->OnTabManagerChanged().Remove(LevelEditorTabManagerChangedHandle)
81   Если (LevelEditorTabManager.IsValid())
83     Вызывает LevelEditorTabManager->UnregisterTabSpawner(NAME_ClusterMonitorTabId)
```

<a id="sym-809403"></a>

## SClusterMonitorPanel::GetPanelInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 88 · function

```
TSharedPtr<SClusterMonitorPanel> SClusterMonitorPanel::GetPanelInstance()
```

Возвращает результат SClusterMonitorPanel::PanelInstance.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает SClusterMonitorPanel::PanelInstance.Pin()
```

<a id="sym-809404"></a>

## SClusterMonitorPanel::SpawnTab

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 93 · function

```
TSharedRef<SDockTab> SClusterMonitorPanel::SpawnTab(const FSpawnTabArgs & Args)
```

AST · строки 93–101

```
96 Возвращает SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SClusterMonitorPanel) ]
```

<a id="sym-809405"></a>

## SClusterMonitorPanel::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 103 · function

```
void SClusterMonitorPanel::Construct(const FArguments & InArgs)
```

AST · строки 103–149

```
106 Записывает в PanelInstance значение StaticCastSharedRef<SClusterMonitorPanel>(AsShared())
109 Записывает в Controller значение MakeShared<FClusterMonitorController>()
112 Операция — ChildSlot [ SNew(SOverlay) // Layer: UI +SOverlay::Slot() [ SNew(SVerticalBox) // Toolbar +SVerticalBox::Slot() .AutoHeight() .Padding(2.f, 2.f, 2.f, 2.f) [ CreateWidget_Toolbar() ] // Workspace +SVerticalBox::Slot() .Padding(2.f, 2.f, 2.f, 2.f) .FillHeight(.8) [ CreateWidget_Workspace() ] // Status bar +SVerticalBox::Slot() .Padding(2.f, 2.f, 2.f, 2.f) .AutoHeight() [ CreateWidget_Status() ] ] ]
148 Вызывает Controller->StartCommunication()
```

<a id="sym-809406"></a>

## SClusterMonitorPanel::~SClusterMonitorPanel

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 151 · function

```
SClusterMonitorPanel::~SClusterMonitorPanel()
```

AST · строки 151–157

```
154 Вызывает Controller->StopCommunication()
156 Вызывает PanelInstance.Reset()
```

<a id="sym-809407"></a>

## SClusterMonitorPanel::CreateWidget_Toolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 159 · function

```
TSharedRef<SWidget> SClusterMonitorPanel::CreateWidget_Toolbar()
```

AST · строки 159–269

```
162 Объявляет — TSharedRef<SWidget> Widget = SNew(SBorder) .VAlign(VAlign_Center) .Padding(FMargin(2.f, 2.f, 2.f, 2.f)) [ SNew(SHorizontalBox) // Button: Show cluster monitor settings +SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("Button_ShowSettings_ToolTip", "Show the cluster monitor project settings")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SClusterMonitorPanel::OnClicked_ShowSettings) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Cogs) .ColorAndOpacity(FLinearColor::White) ] ] // Separator +SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Button: Rescan +SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("Button_Rescan_ToolTip", "Rescan available clusters")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked(this, &SClusterMonitorPanel::OnClicked_Rescan) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Refresh) .ColorAndOpacity(FLinearColor::White) ] ] // Button: Stop all sessions +SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .ToolTipText(LOCTEXT("Button_StopAll_ToolTip", "Terminate all active sessions")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled_Lambda([this]() { return Controller ? Controller->GetActiveSessionsNum() > 0 : false; }) .OnClicked(this, &SClusterMonitorPanel::OnClicked_StopAllSessions) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Ban) .ColorAndOpacity(FLinearColor::White) ] ] // Button: clear unresponsive entities +SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SButton) .Text(FText::FromName(TEXT("Clear"))) .ToolTipText(LOCTEXT("Button_ClearUnresponsive_ToolTip", "Clear unresponsive entities")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .IsEnabled_Lambda([this]() { return Controller ? Controller->GetUnresponsiveNodesNum() > 0 : false; }) .OnClicked(this, &SClusterMonitorPanel::OnClicked_ClearUnresponsiveEntities) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Trash) .ColorAndOpacity(FLinearColor::White) ] ] ];
268 Возвращает Widget
```

<a id="sym-809408"></a>

## SClusterMonitorPanel::CreateWidget_Toolbar::__anon730b9b200202

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 230 · function

```
SClusterMonitorPanel::CreateWidget_Toolbar::__anon730b9b200202()
```

Лямбда AST · строки 230–232

```
229 Захват лямбды — [this]
231 Возвращает Controller ? Controller->GetActiveSessionsNum() > 0 : false
```

<a id="sym-809409"></a>

## SClusterMonitorPanel::CreateWidget_Toolbar::__anon730b9b200302

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 255 · function

```
SClusterMonitorPanel::CreateWidget_Toolbar::__anon730b9b200302()
```

Лямбда AST · строки 255–257

```
254 Захват лямбды — [this]
256 Возвращает Controller ? Controller->GetUnresponsiveNodesNum() > 0 : false
```

<a id="sym-809410"></a>

## SClusterMonitorPanel::CreateWidget_Workspace

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 271 · function

```
TSharedRef<SWidget> SClusterMonitorPanel::CreateWidget_Workspace()
```

AST · строки 271–294

```
274 Объявляет — TSharedRef<SWidget> Widget = SNew(SBorder) [ SNew(SSplitter) .Orientation(Orient_Horizontal) // Cluster tree +SSplitter::Slot() .Value(.35f) [ SAssignNew(ClusterTreeView, SClusterTreeView, Controller) ] // Active sessions layout +SSplitter::Slot() [ SAssignNew(ClusterSessionsView, SClusterSessionsView, Controller) ] ];
293 Возвращает Widget
```

<a id="sym-809411"></a>

## SClusterMonitorPanel::CreateWidget_Status

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 296 · function

```
TSharedRef<SWidget> SClusterMonitorPanel::CreateWidget_Status()
```

AST · строки 296–323

```
298 Объявляет — using namespace UE::OutputLog;
301 Объявляет — const FConsoleInputBoxCreationParams CreationParams { .OnInterceptConsoleCommand = FInterceptConsoleCommandDelegate::CreateSP(this, &SClusterMonitorPanel::OnInterceptConsoleCommand), .OnHistoryOverride = FHistoryOverrideDelegate::CreateSP(this, &SClusterMonitorPanel::OnOverrideHistory), };
308 Объявляет — FConsoleInputBoxCreationResult Result = FOutputLogModule::Get().MakeConsoleInputBox(CreationParams);
311 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) // Console command widget +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .Padding(4.f, 4.f, 4.f, 4.f) [ Result.ConsoleInputBox.IsValid() ? Result.ConsoleInputBox.ToSharedRef() : SNullWidget::NullWidget ];
322 Возвращает Widget
```

<a id="sym-809412"></a>

## SClusterMonitorPanel::Rescan

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 325 · function

```
void SClusterMonitorPanel::Rescan()
```

AST · строки 325–332

```
328 Если (Controller.IsValid())
330   Вызывает Controller->Rescan()
```

<a id="sym-809413"></a>

## SClusterMonitorPanel::ClearUnresponsiveEntities

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 334 · function

```
void SClusterMonitorPanel::ClearUnresponsiveEntities()
```

AST · строки 334–341

```
337 Если (Controller.IsValid())
339   Вызывает Controller->ClearUnresponsiveEndpoints()
```

<a id="sym-809414"></a>

## SClusterMonitorPanel::OnClicked_ShowSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 343 · function

```
FReply SClusterMonitorPanel::OnClicked_ShowSettings()
```

AST · строки 343–349

```
346 Объявляет — ISettingsModule& SetttingsModule = FModuleManager::LoadModuleChecked<ISettingsModule>("Settings");
347 Вызывает SetttingsModule.ShowViewer("Project", "Plugins", "ClusterMonitorSettings")
348 Возвращает FReply::Handled()
```

<a id="sym-809415"></a>

## SClusterMonitorPanel::OnClicked_Rescan

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 351 · function

```
FReply SClusterMonitorPanel::OnClicked_Rescan()
```

AST · строки 351–355

```
353 Вызывает Rescan()
354 Возвращает FReply::Handled()
```

<a id="sym-809416"></a>

## SClusterMonitorPanel::OnClicked_StopAllSessions

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 357 · function

```
FReply SClusterMonitorPanel::OnClicked_StopAllSessions()
```

AST · строки 357–373

```
360 Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open( EAppMsgType::YesNo, LOCTEXT("ConfirmStopAllStreamsMessage", "This will stop all currently active streams. Are you sure?"));
364 Если (Response == EAppReturnType::Type::Yes)
366   Если (Controller.IsValid())
368     Вызывает Controller->RequestAllSessionsStop()
372 Возвращает FReply::Handled()
```

<a id="sym-809417"></a>

## SClusterMonitorPanel::OnClicked_ClearUnresponsiveEntities

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 375 · function

```
FReply SClusterMonitorPanel::OnClicked_ClearUnresponsiveEntities()
```

AST · строки 375–379

```
377 Вызывает ClearUnresponsiveEntities()
378 Возвращает FReply::Handled()
```

<a id="sym-809418"></a>

## SClusterMonitorPanel::OnOverrideHistory

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 381 · function

```
bool SClusterMonitorPanel::OnOverrideHistory(const FName & InExecutorName,TArray<FString> & OutHistory)
```

AST · строки 381–386

```
384 Записывает в OutHistory значение CommandHistory.FindOrAdd(InExecutorName)
385 Возвращает true
```

<a id="sym-809419"></a>

## SClusterMonitorPanel::OnInterceptConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 388 · function

```
bool SClusterMonitorPanel::OnInterceptConsoleCommand(const FName & InExecutorName,const FString & InExecCommand)
```

AST · строки 388–418

```
392 Если (InExecCommand.IsEmpty())
394   Возвращает false
398 Вызывает PropagateConsoleCommand(InExecutorName.ToString(), InExecCommand)
403 Объявляет — TArray<FString>& ExecutorHistory = CommandHistory.FindOrAdd(InExecutorName);
404 Вызывает ExecutorHistory.Remove(InExecCommand)
405 Вызывает ExecutorHistory.Add(InExecCommand)
408 Объявляет — constexpr int32 MaxHistoryLen = 30;
409 Объявляет — const int32 HistoryLen = ExecutorHistory.Num();
410 Если (HistoryLen > MaxHistoryLen)
412   Вызывает ExecutorHistory.RemoveAt(0, HistoryLen - MaxHistoryLen)
417 Возвращает true
```

<a id="sym-809420"></a>

## SClusterMonitorPanel::PropagateConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.cpp, строка 420 · function

```
void SClusterMonitorPanel::PropagateConsoleCommand(const FString & ExecutorName,const FString & Command)
```

AST · строки 420–432

```
422 Если (Controller.IsValid())
425   Вызывает Controller->GetMessenger()->SendToRoles({ EDCMessengerRole::ObservablesProvider }, FDCMMessage_ExecuteConsoleCommand { .ExecutorName = ExecutorName, .Command = Command, })
```

<a id="sym-809421"></a>

## SClusterMonitorPanel::RegisterTabSpawner

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 27 · prototype

```
void SClusterMonitorPanel::RegisterTabSpawner(TSharedRef<FWorkspaceItem> InWorkspaceItem)
```

[Разбор связанной реализации](symbols-0810.md#sym-809400)

Комментарий исходника

```
Registers this panel widget as a nomad tab
```

<a id="sym-809422"></a>

## SClusterMonitorPanel::UnregisterTabSpawner

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 30 · prototype

```
void SClusterMonitorPanel::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0810.md#sym-809402)

Комментарий исходника

```
Unregisters this panel from the tab management sytem
```

<a id="sym-809423"></a>

## SClusterMonitorPanel::GetPanelInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 33 · prototype

```
TSharedPtr<SClusterMonitorPanel> SClusterMonitorPanel::GetPanelInstance()
```

[Разбор связанной реализации](symbols-0810.md#sym-809403)

Комментарий исходника

```
Returns this panel instance (may be invalid if not currently spawned)
```

<a id="sym-809424"></a>

## SClusterMonitorPanel::SpawnTab

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 55 · prototype

```
TSharedRef<SDockTab> SClusterMonitorPanel::SpawnTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0810.md#sym-809404)

Комментарий исходника

```
Factory method that instantiates this panel widget
```

<a id="sym-809425"></a>

## SClusterMonitorPanel::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 59 · function

```
SClusterMonitorPanel::SLATE_BEGIN_ARGS(SClusterMonitorPanel)
```

AST · строки 59–60

```
60 Пустое тело функции.
```

<a id="sym-809426"></a>

## SClusterMonitorPanel::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 61 · prototype

```
SClusterMonitorPanel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-809427"></a>

## SClusterMonitorPanel::~SClusterMonitorPanel

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 67 · prototype

```
SClusterMonitorPanel::~SClusterMonitorPanel()
```

[Разбор связанной реализации](symbols-0810.md#sym-809406)

Комментарий исходника

```
Widget destruction
```

<a id="sym-809428"></a>

## SClusterMonitorPanel::CreateWidget_Toolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 72 · prototype

```
TSharedRef<SWidget> SClusterMonitorPanel::CreateWidget_Toolbar()
```

[Разбор связанной реализации](symbols-0810.md#sym-809407)

Комментарий исходника

```
Entry point to build the toolbar widget
```

<a id="sym-809429"></a>

## SClusterMonitorPanel::CreateWidget_Workspace

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 75 · prototype

```
TSharedRef<SWidget> SClusterMonitorPanel::CreateWidget_Workspace()
```

[Разбор связанной реализации](symbols-0810.md#sym-809410)

Комментарий исходника

```
Entry point to build the main workspace widget
```

<a id="sym-809430"></a>

## SClusterMonitorPanel::CreateWidget_Status

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 78 · prototype

```
TSharedRef<SWidget> SClusterMonitorPanel::CreateWidget_Status()
```

[Разбор связанной реализации](symbols-0810.md#sym-809411)

Комментарий исходника

```
Entry point to build the status bar widget
```

<a id="sym-809431"></a>

## SClusterMonitorPanel::Rescan

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 83 · prototype

```
void SClusterMonitorPanel::Rescan()
```

[Разбор связанной реализации](symbols-0810.md#sym-809412)

Комментарий исходника

```
Rescan clusters from scratch
```

<a id="sym-809432"></a>

## SClusterMonitorPanel::ClearUnresponsiveEntities

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 86 · prototype

```
void SClusterMonitorPanel::ClearUnresponsiveEntities()
```

[Разбор связанной реализации](symbols-0810.md#sym-809413)

Комментарий исходника

```
Clears all unresponsive entities
```

<a id="sym-809433"></a>

## SClusterMonitorPanel::OnClicked_ShowSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 91 · prototype

```
FReply SClusterMonitorPanel::OnClicked_ShowSettings()
```

[Разбор связанной реализации](symbols-0810.md#sym-809414)

Комментарий исходника

```
Handles 'show settings' button clicks
```

<a id="sym-809434"></a>

## SClusterMonitorPanel::OnClicked_Rescan

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 94 · prototype

```
FReply SClusterMonitorPanel::OnClicked_Rescan()
```

[Разбор связанной реализации](symbols-0810.md#sym-809415)

Комментарий исходника

```
Handles 'rescan' button clicks
```

<a id="sym-809435"></a>

## SClusterMonitorPanel::OnClicked_StopAllSessions

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 97 · prototype

```
FReply SClusterMonitorPanel::OnClicked_StopAllSessions()
```

[Разбор связанной реализации](symbols-0810.md#sym-809416)

Комментарий исходника

```
Handles 'stop all sessions' button clicks
```

<a id="sym-809436"></a>

## SClusterMonitorPanel::OnClicked_ClearUnresponsiveEntities

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 100 · prototype

```
FReply SClusterMonitorPanel::OnClicked_ClearUnresponsiveEntities()
```

[Разбор связанной реализации](symbols-0810.md#sym-809417)

Комментарий исходника

```
Handles 'clear unresponsive entities' button clicks
```

<a id="sym-809437"></a>

## SClusterMonitorPanel::OnOverrideHistory

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 103 · prototype

```
bool SClusterMonitorPanel::OnOverrideHistory(const FName & InExecutorName,TArray<FString> & OutHistory)
```

[Разбор связанной реализации](symbols-0810.md#sym-809418)

<a id="sym-809438"></a>

## SClusterMonitorPanel::OnInterceptConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 106 · prototype

```
bool SClusterMonitorPanel::OnInterceptConsoleCommand(const FName & InExecutorName,const FString & InExecCommand)
```

[Разбор связанной реализации](symbols-0810.md#sym-809419)

<a id="sym-809439"></a>

## SClusterMonitorPanel::PropagateConsoleCommand

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterMonitorPanel.h, строка 109 · prototype

```
void SClusterMonitorPanel::PropagateConsoleCommand(const FString & ExecutorName,const FString & Command)
```

[Разбор связанной реализации](symbols-0810.md#sym-809420)

<a id="sym-809440"></a>

## SClusterSessionsView::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 22 · function

```
void SClusterSessionsView::Construct(const FArguments & InArgs,const TSharedPtr<IClusterMonitorController> & InController)
```

AST · строки 22–43

```
24 Записывает в Controller значение InController
27 Если (TSharedPtr<IClusterMonitorController> ControllerPtr = Controller.Pin())
29   Вызывает ControllerPtr->OnSessionStartRequested().AddSP(this, &SClusterSessionsView::OnSessionStartRequested)
30   Вызывает ControllerPtr->OnSessionStopRequested().AddSP(this, &SClusterSessionsView::OnSessionStopRequested)
31   Вызывает ControllerPtr->OnObservableLeft().AddSP(this, &SClusterSessionsView::OnObservableLeft)
35 Операция — ChildSlot [ // Empty container. Its content will be procedurally generated. SAssignNew(LayoutContainer, SOverlay) ]
42 Вызывает UpdateDisplays()
```

<a id="sym-809441"></a>

## SClusterSessionsView::~SClusterSessionsView

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 45 · function

```
SClusterSessionsView::~SClusterSessionsView()
```

AST · строки 45–54

```
47 Если (TSharedPtr<IClusterMonitorController> ControllerPtr = Controller.Pin())
49   Вызывает ControllerPtr->OnSessionStartRequested().RemoveAll(this)
50   Вызывает ControllerPtr->OnSessionStopRequested().RemoveAll(this)
51   Вызывает ControllerPtr->OnObservableLeft().RemoveAll(this)
52   Вызывает ControllerPtr->OnObservableTimeout().RemoveAll(this)
```

<a id="sym-809442"></a>

## SClusterSessionsView::CanMaximizeViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 56 · function

```
bool SClusterSessionsView::CanMaximizeViewport(const FGuid & InObservableId) const
```

AST · строки 56–65

```
58 Объявляет — const bool bValidId = InObservableId.IsValid();
59 Объявляет — const bool bNoCurrentlyMaximized = !MaximizedViewportId.IsValid();
60 Объявляет — const bool bRequestedViewportExists = HasViewport(InObservableId);
62 Объявляет — const bool bCanMaximize = bValidId && bNoCurrentlyMaximized && bRequestedViewportExists;
64 Возвращает bCanMaximize
```

<a id="sym-809443"></a>

## SClusterSessionsView::MaximizeViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 67 · function

```
void SClusterSessionsView::MaximizeViewport(const FGuid & InObservableId)
```

AST · строки 67–88

```
70 Если (!CanMaximizeViewport(InObservableId))
72   Завершает вызов без значения
76 Записывает в MaximizedViewportId значение InObservableId
79 Вызывает UpdateDisplays()
83 Если (const FViewportItem* const ViewportItem = GetViewportItem(MaximizedViewportId))
85   Вызывает FSlateApplication::Get().ClearKeyboardFocus()
86   Вызывает FSlateApplication::Get().SetKeyboardFocus(ViewportItem->Widget)
```

<a id="sym-809444"></a>

## SClusterSessionsView::IsViewportMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 90 · function

```
bool SClusterSessionsView::IsViewportMaximized(const FGuid & InObservableId) const
```

AST · строки 90–94

```
92 Объявляет — const bool bIsMaximized = (MaximizedViewportId == InObservableId);
93 Возвращает bIsMaximized
```

<a id="sym-809445"></a>

## SClusterSessionsView::CanResetMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 96 · function

```
bool SClusterSessionsView::CanResetMaximized() const
```

Возвращает результат MaximizedViewportId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает MaximizedViewportId.IsValid()
```

<a id="sym-809446"></a>

## SClusterSessionsView::ResetMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 101 · function

```
void SClusterSessionsView::ResetMaximized()
```

AST · строки 101–119

```
104 Объявляет — const FGuid LastMaximizedViewportId = MaximizedViewportId;
107 Вызывает MaximizedViewportId.Invalidate()
110 Вызывает UpdateDisplays()
114 Если (const FViewportItem* const ViewportItem = GetViewportItem(LastMaximizedViewportId))
116   Вызывает FSlateApplication::Get().ClearKeyboardFocus()
117   Вызывает FSlateApplication::Get().SetKeyboardFocus(ViewportItem->Widget)
```

<a id="sym-809447"></a>

## SClusterSessionsView::SetViewportImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 121 · function

```
void SClusterSessionsView::SetViewportImmersive(const FGuid & InObservableId)
```

AST · строки 121–152

```
123 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
124 Если (!ParentWindow.IsValid())
126   Завершает вызов без значения
130 Объявляет — const FViewportItem* const ViewportItem = GetViewportItem(InObservableId);
131 Если (!ViewportItem)
133   Завершает вызов без значения
137 Если (!ViewportItem->Widget.IsValid())
139   Завершает вызов без значения
143 Записывает в ImmersiveViewportId значение InObservableId
146 Вызывает ParentWindow->SetFullWindowOverlayContent(ViewportItem->Widget)
150 Вызывает FSlateApplication::Get().ClearKeyboardFocus()
151 Вызывает FSlateApplication::Get().SetKeyboardFocus(ViewportItem->Widget)
```

<a id="sym-809448"></a>

## SClusterSessionsView::IsViewportImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 154 · function

```
bool SClusterSessionsView::IsViewportImmersive(const FGuid & InObservableId) const
```

Результат определяет оператор == для левого операнда ImmersiveViewportId и правого операнда InObservableId.

AST · строки 154–157

```
156 Возвращает ImmersiveViewportId == InObservableId
```

<a id="sym-809449"></a>

## SClusterSessionsView::ResetImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 159 · function

```
void SClusterSessionsView::ResetImmersive()
```

AST · строки 159–195

```
161 Если (!ImmersiveViewportId.IsValid())
163   Завершает вызов без значения
166 Объявляет — TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
167 Если (!ParentWindow.IsValid())
169   Завершает вызов без значения
173 Объявляет — const FViewportItem* const ViewportItem = GetViewportItem(ImmersiveViewportId);
174 Если (!ViewportItem)
176   Завершает вызов без значения
180 Если (!ViewportItem->Widget.IsValid())
182   Завершает вызов без значения
186 Вызывает ImmersiveViewportId.Invalidate()
189 Вызывает ParentWindow->SetFullWindowOverlayContent(nullptr)
193 Вызывает FSlateApplication::Get().ClearKeyboardFocus()
194 Вызывает FSlateApplication::Get().SetKeyboardFocus(ViewportItem->Widget)
```

<a id="sym-809450"></a>

## SClusterSessionsView::UpdateDisplays

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 197 · function

```
void SClusterSessionsView::UpdateDisplays()
```

AST · строки 197–207

```
200 Вызывает LayoutContainer->ClearChildren()
203 Операция — LayoutContainer->AddSlot() [ ConstructViewportLayout() ]
```

<a id="sym-809451"></a>

## SClusterSessionsView::ConstructViewportLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 209 · function

```
TSharedRef<SWidget> SClusterSessionsView::ConstructViewportLayout()
```

AST · строки 209–232

```
212 Если (ViewportItems.Num() < 1)
214   Возвращает CreateWidget_NoViewportsAvailable()
218 Если (MaximizedViewportId.IsValid())
220   Если (HasViewport(MaximizedViewportId))
222     Возвращает CreateWidget_Viewport(MaximizedViewportId)
224   Иначе
226     Вызывает MaximizedViewportId.Invalidate()
231 Возвращает CreateWidget_ViewportGrid()
```

<a id="sym-809452"></a>

## SClusterSessionsView::CreateWidget_NoViewportsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 234 · function

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_NoViewportsAvailable()
```

AST · строки 234–244

```
236 Возвращает SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .BorderImage(FAppStyle::GetBrush("NoBorder")) [ SNew(STextBlock) .Text(LOCTEXT("MessageNoActiveSessions", "No active sessions")) ]
```

<a id="sym-809453"></a>

## SClusterSessionsView::CreateWidget_ViewportGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 246 · function

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_ViewportGrid()
```

AST · строки 246–307

```
249 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
250 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
253 Объявляет — TSharedRef<SScrollBox> ScrollBox = SNew(SScrollBox) .Orientation(Orient_Vertical) // A single vertical box with arbitrary amount of rows +SScrollBox::Slot() .FillContentSize(0.5f) [ SAssignNew(VerticalBox, SVerticalBox) ];
264 Объявляет — const UDisplayClusterMonitorSettings* const DCMSettings = GetDefault<UDisplayClusterMonitorSettings>();
267 Объявляет — const int32 SlotsInRow = (DCMSettings->ViewportsInRow > 0 ? DCMSettings->ViewportsInRow : 2);
270 Объявляет — const bool bUseFixedViewportHeight = DCMSettings->bUseFixedViewportHeight;
271 Объявляет — const float FixedViewportHeight = FMath::Clamp(DCMSettings->FixedViewportHeight, 200.f, 2000.f);
274 Цикл — for (int32 ViewportIdx = 0; ViewportIdx < ViewportItems.Num(); ++ViewportIdx)
277   Объявляет — const int32 ItemInRowIdx = (ViewportIdx % SlotsInRow);
280   Если (ItemInRowIdx == 0)
282     Операция — VerticalBox->AddSlot() .MinHeight(FixedViewportHeight) .MaxHeight(bUseFixedViewportHeight ? FixedViewportHeight : TAttribute<float>()) [ SAssignNew(HorizontalBox, SHorizontalBox) ]
291   Операция — HorizontalBox->AddSlot() [ SNew(SBox) .Padding(FMargin(5)) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Black) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) [ CreateWidget_Viewport(ViewportItems[ViewportIdx]) ] ] ]
306 Возвращает ScrollBox
```

<a id="sym-809454"></a>

## SClusterSessionsView::CreateWidget_Viewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 309 · function

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_Viewport(const FGuid & InObservableId)
```

AST · строки 309–313

```
311 Объявляет — FViewportItem* ViewportItem = GetViewportItem(InObservableId);
312 Возвращает ViewportItem ? CreateWidget_Viewport(*ViewportItem) : SNullWidget::NullWidget
```

<a id="sym-809455"></a>

## SClusterSessionsView::CreateWidget_Viewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 315 · function

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_Viewport(FViewportItem & InViewportItem)
```

AST · строки 315–323

```
317 Если (InViewportItem.Widget.IsValid())
319   Возвращает InViewportItem.Widget.ToSharedRef()
322 Возвращает SAssignNew(InViewportItem.Widget, SSessionViewport, SharedThis(this), Controller.Pin(), InViewportItem.Observable)
```

<a id="sym-809456"></a>

## SClusterSessionsView::OnSessionStartRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 325 · function

```
void SClusterSessionsView::OnSessionStartRequested(const TSharedRef<IClusterObservable> & InObservable)
```

Передаёт управление AddViewport с аргументами InObservable. Сам вызов записан как отдельная инструкция.

AST · строки 325–328

```
327 Вызывает AddViewport(InObservable)
```

<a id="sym-809457"></a>

## SClusterSessionsView::OnSessionStopRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 330 · function

```
void SClusterSessionsView::OnSessionStopRequested(const TSharedRef<IClusterObservable> & InObservable)
```

Передаёт управление RemoveViewport с аргументами InObservable. Сам вызов записан как отдельная инструкция.

AST · строки 330–333

```
332 Вызывает RemoveViewport(InObservable)
```

<a id="sym-809458"></a>

## SClusterSessionsView::OnObservableLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 335 · function

```
void SClusterSessionsView::OnObservableLeft(const TSharedRef<IClusterObservable> & InObservable,const FString & InReason)
```

Передаёт управление RemoveViewport с аргументами InObservable. Сам вызов записан как отдельная инструкция.

AST · строки 335–338

```
337 Вызывает RemoveViewport(InObservable)
```

<a id="sym-809459"></a>

## SClusterSessionsView::AddViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 340 · function

```
void SClusterSessionsView::AddViewport(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 340–369

```
343 Объявляет — const FGuid NewId = InObservable->GetId();
344 Если (HasViewport(NewId))
346   Завершает вызов без значения
350 Объявляет — FViewportItem NewItem { .Id = NewId, .Observable = InObservable, };
357 Объявляет — const bool bAddToFront = GetDefault<UDisplayClusterMonitorSettings>()->bAddNewObservablesToFront;
358 Если (bAddToFront)
360   Вызывает ViewportItems.Insert(MoveTemp(NewItem), 0)
362 Иначе
364   Вызывает ViewportItems.Add(MoveTemp(NewItem))
368 Вызывает UpdateDisplays()
```

<a id="sym-809460"></a>

## SClusterSessionsView::RemoveViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 370 · function

```
void SClusterSessionsView::RemoveViewport(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 370–395

```
373 Если (IsViewportImmersive(InObservable->GetId()))
375   Вызывает ResetImmersive()
379 Если (IsViewportMaximized(InObservable->GetId()))
381   Вызывает ResetMaximized()
385 Объявляет — const int32 RemovedNum = ViewportItems.RemoveAll([&InObservable](const FViewportItem& Item) { return Item.Id == InObservable->GetId(); });
391 Если (RemovedNum > 0)
393   Вызывает UpdateDisplays()
```

<a id="sym-809461"></a>

## SClusterSessionsView::RemoveViewport::__anonb8eb979a0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.cpp, строка 386 · function

```
SClusterSessionsView::RemoveViewport::__anonb8eb979a0102(const FViewportItem& Item)
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — [&InObservable]
387 Возвращает Item.Id == InObservable->GetId()
```

<a id="sym-809462"></a>

## SClusterSessionsView::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 25 · function

```
SClusterSessionsView::SLATE_BEGIN_ARGS(SClusterSessionsView)
```

AST · строки 25–26

```
26 Пустое тело функции.
```

<a id="sym-809463"></a>

## SClusterSessionsView::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 27 · prototype

```
SClusterSessionsView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-809464"></a>

## SClusterSessionsView::CanMaximizeViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 38 · prototype

```
bool SClusterSessionsView::CanMaximizeViewport(const FGuid & InObservableId) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809442)

Комментарий исходника

```
Whether a viewport can be maximized now
```

<a id="sym-809465"></a>

## SClusterSessionsView::MaximizeViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 41 · prototype

```
void SClusterSessionsView::MaximizeViewport(const FGuid & InObservableId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809443)

Комментарий исходника

```
Maximize viewport of a specified session
```

<a id="sym-809466"></a>

## SClusterSessionsView::IsViewportMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 44 · prototype

```
bool SClusterSessionsView::IsViewportMaximized(const FGuid & InObservableId) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809444)

Комментарий исходника

```
Whether a specified viewport is currently maximized
```

<a id="sym-809467"></a>

## SClusterSessionsView::CanResetMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 47 · prototype

```
bool SClusterSessionsView::CanResetMaximized() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809445)

Комментарий исходника

```
Whether there is a maximized viewport, and we can get back to normal grid view
```

<a id="sym-809468"></a>

## SClusterSessionsView::ResetMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 50 · prototype

```
void SClusterSessionsView::ResetMaximized()
```

[Разбор связанной реализации](symbols-0810.md#sym-809446)

Комментарий исходника

```
Get back to normal grid view
```

<a id="sym-809469"></a>

## SClusterSessionsView::SetViewportImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 55 · prototype

```
void SClusterSessionsView::SetViewportImmersive(const FGuid & InObservableId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809447)

Комментарий исходника

```
Switches specified viewport into immersive mode
```

<a id="sym-809470"></a>

## SClusterSessionsView::IsViewportImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 58 · prototype

```
bool SClusterSessionsView::IsViewportImmersive(const FGuid & InObservableId) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809448)

Комментарий исходника

```
Whether a specified viewport is in immersive mode
```

<a id="sym-809471"></a>

## SClusterSessionsView::ResetImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 61 · prototype

```
void SClusterSessionsView::ResetImmersive()
```

[Разбор связанной реализации](symbols-0810.md#sym-809449)

Комментарий исходника

```
Reset immersive mode
```

<a id="sym-809472"></a>

## SClusterSessionsView::UpdateDisplays

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 66 · prototype

```
void SClusterSessionsView::UpdateDisplays()
```

[Разбор связанной реализации](symbols-0810.md#sym-809450)

Комментарий исходника

```
Generates UI layout for active sessions
```

<a id="sym-809473"></a>

## SClusterSessionsView::ConstructViewportLayout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 69 · prototype

```
TSharedRef<SWidget> SClusterSessionsView::ConstructViewportLayout()
```

[Разбор связанной реализации](symbols-0810.md#sym-809451)

Комментарий исходника

```
UI layout generation entry point
```

<a id="sym-809474"></a>

## SClusterSessionsView::CreateWidget_NoViewportsAvailable

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 72 · prototype

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_NoViewportsAvailable()
```

[Разбор связанной реализации](symbols-0810.md#sym-809452)

Комментарий исходника

```
Generates UI when no active sessions (viewports) available
```

<a id="sym-809475"></a>

## SClusterSessionsView::CreateWidget_ViewportGrid

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 75 · prototype

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_ViewportGrid()
```

[Разбор связанной реализации](symbols-0810.md#sym-809453)

Комментарий исходника

```
Generates UI layout
```

<a id="sym-809476"></a>

## SClusterSessionsView::CreateWidget_Viewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 78 · prototype

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_Viewport(const FGuid & InObservableId)
```

[Разбор связанной реализации](symbols-0810.md#sym-809454)

Комментарий исходника

```
Generates viewport widget
```

<a id="sym-809477"></a>

## SClusterSessionsView::CreateWidget_Viewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 81 · prototype

```
TSharedRef<SWidget> SClusterSessionsView::CreateWidget_Viewport(FViewportItem & InViewportItem)
```

[Разбор связанной реализации](symbols-0810.md#sym-809455)

Комментарий исходника

```
Generates viewport widget
```

<a id="sym-809478"></a>

## SClusterSessionsView::HasViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 86 · function

```
bool SClusterSessionsView::HasViewport(const FGuid & Id) const
```

AST · строки 86–92

```
88 Возвращает ViewportItems.ContainsByPredicate([&Id](const FViewportItem& Item) { return Item.Id == Id; })
```

<a id="sym-809479"></a>

## SClusterSessionsView::HasViewport::__anonf91e123f0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 89 · function

```
SClusterSessionsView::HasViewport::__anonf91e123f0102(const FViewportItem& Item)
```

Лямбда AST · строки 89–91

```
88 Захват лямбды — [&Id]
90 Возвращает Item.Id == Id
```

<a id="sym-809480"></a>

## SClusterSessionsView::GetViewportItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 95 · function

```
FViewportItem * SClusterSessionsView::GetViewportItem(const FGuid & Id)
```

AST · строки 95–101

```
97 Возвращает ViewportItems.FindByPredicate([&Id](const FViewportItem& Item) { return Item.Id == Id; })
```

<a id="sym-809481"></a>

## SClusterSessionsView::GetViewportItem::__anonf91e123f0202

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 98 · function

```
SClusterSessionsView::GetViewportItem::__anonf91e123f0202(const FViewportItem& Item)
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [&Id]
99 Возвращает Item.Id == Id
```

<a id="sym-809482"></a>

## SClusterSessionsView::OnSessionStartRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 106 · prototype

```
void SClusterSessionsView::OnSessionStartRequested(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809456)

Комментарий исходника

```
Handles session start request notifications. Creates a corresponding viewport.
```

<a id="sym-809483"></a>

## SClusterSessionsView::OnSessionStopRequested

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 109 · prototype

```
void SClusterSessionsView::OnSessionStopRequested(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809457)

Комментарий исходника

```
Handles session stop request notifications. Deletes a corresponding viewport.
```

<a id="sym-809484"></a>

## SClusterSessionsView::OnObservableLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 112 · prototype

```
void SClusterSessionsView::OnObservableLeft(const TSharedRef<IClusterObservable> & InObservable,const FString & InReason)
```

[Разбор связанной реализации](symbols-0810.md#sym-809458)

Комментарий исходника

```
Handles observable left notifications. Deletes a corresponding viewport.
```

<a id="sym-809485"></a>

## SClusterSessionsView::AddViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 117 · prototype

```
void SClusterSessionsView::AddViewport(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809459)

Комментарий исходника

```
Creates viewport for a specified observable session
```

<a id="sym-809486"></a>

## SClusterSessionsView::RemoveViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterSessionsView.h, строка 120 · prototype

```
void SClusterSessionsView::RemoveViewport(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809460)

Комментарий исходника

```
Removes viewport of a specified observable session
```

<a id="sym-809487"></a>

## SClusterTreeItemRow::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 37 · function

```
SClusterTreeItemRow::SLATE_BEGIN_ARGS(SClusterTreeItemRow)
```

AST · строки 37–38

```
38 Пустое тело функции.
```

<a id="sym-809488"></a>

## SClusterTreeItemRow::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 44 · function

```
void SClusterTreeItemRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTableView,SClusterTreeView::FTreeItemPtr InTreeItem)
```

AST · строки 44–52

```
46 Записывает в TreeItem значение InTreeItem
48 Объявляет — FSuperRowType::FArguments Args = FSuperRowType::FArguments() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("SceneOutliner.TableViewRow"));
51 Вызывает Super::Construct(Args, InOwnerTableView)
```

<a id="sym-809489"></a>

## SClusterTreeItemRow::GetConnectionStatusIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 55 · function

```
const FSlateBrush * SClusterTreeItemRow::GetConnectionStatusIcon() const
```

AST · строки 55–101

```
58 Объявляет — SClusterTreeView::FTreeItemPtr PinnedTreeItem = TreeItem.Pin();
59 Если (!PinnedTreeItem.IsValid())
61   Возвращает nullptr
65 Если (!PinnedTreeItem->IsClusterNode())
67   Возвращает nullptr
71 Если (!PinnedTreeItem->Residence.IsValid())
73   Возвращает nullptr
77 Объявляет — const IClusterResidence::EConnectionState ConnectionState = PinnedTreeItem->Residence->GetConnectionState();
80 Объявляет — const FSlateBrush* ConnectionStatusIcon = nullptr;
81 Выбор ветви — switch (ConnectionState)
83   Ветка IClusterResidence::EConnectionState::Online
84     Записывает в ConnectionStatusIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.ConnStatus.Online")
85     Выходит из ближайшего цикла или switch — break;
87   Ветка IClusterResidence::EConnectionState::Timeout
88     Записывает в ConnectionStatusIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.ConnStatus.Timeout")
89     Выходит из ближайшего цикла или switch — break;
91   Ветка IClusterResidence::EConnectionState::Offline
92     Записывает в ConnectionStatusIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.ConnStatus.Offline")
93     Выходит из ближайшего цикла или switch — break;
95   Ветка default
96     Записывает в ConnectionStatusIcon значение nullptr
97     Выходит из ближайшего цикла или switch — break;
100 Возвращает ConnectionStatusIcon
```

<a id="sym-809490"></a>

## SClusterTreeItemRow::GetItemInfoText

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 104 · function

```
FText SClusterTreeItemRow::GetItemInfoText() const
```

AST · строки 104–125

```
107 Объявляет — SClusterTreeView::FTreeItemPtr PinnedTreeItem = TreeItem.Pin();
108 Если (!PinnedTreeItem.IsValid())
110   Возвращает FText::GetEmpty()
114 Если (!PinnedTreeItem->IsLeaf())
116   Возвращает FText::GetEmpty()
120 Объявляет — const FIntPoint Resolution = PinnedTreeItem->Observable->GetResolution();
121 Объявляет — const FText ResolutionText = FText::FromString( FString::Printf(TEXT("%d x %d"), Resolution.X, Resolution.Y));
124 Возвращает ResolutionText
```

<a id="sym-809491"></a>

## SClusterTreeItemRow::GetSessionStateIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 128 · function

```
const FSlateBrush * SClusterTreeItemRow::GetSessionStateIcon() const
```

AST · строки 128–176

```
131 Объявляет — SClusterTreeView::FTreeItemPtr PinnedTreeItem = TreeItem.Pin();
132 Если (!PinnedTreeItem.IsValid())
134   Возвращает nullptr
138 Если (!PinnedTreeItem->IsLeaf())
140   Возвращает nullptr
144 Объявляет — const IClusterObservable::ESessionState SessionState = PinnedTreeItem->Observable->GetSessionState();
147 Объявляет — const FSlateBrush* SessionStateIcon = nullptr;
148 Выбор ветви — switch (SessionState)
150   Ветка IClusterObservable::ESessionState::None
151     Записывает в SessionStateIcon значение nullptr
152     Выходит из ближайшего цикла или switch — break;
154   Ветка IClusterObservable::ESessionState::Transition
155     Записывает в SessionStateIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.SessionState.Transition")
156     Выходит из ближайшего цикла или switch — break;
158   Ветка IClusterObservable::ESessionState::Inactive
159     Записывает в SessionStateIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.SessionState.Inactive")
160     Выходит из ближайшего цикла или switch — break;
162   Ветка IClusterObservable::ESessionState::Active
163     Записывает в SessionStateIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.SessionState.Active")
164     Выходит из ближайшего цикла или switch — break;
166   Ветка IClusterObservable::ESessionState::Error
167     Записывает в SessionStateIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.SessionState.Error")
168     Выходит из ближайшего цикла или switch — break;
170   Ветка default
171     Записывает в SessionStateIcon значение nullptr
172     Выходит из ближайшего цикла или switch — break;
175 Возвращает SessionStateIcon
```

<a id="sym-809492"></a>

## SClusterTreeItemRow::CreateWidget_LabelWithIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 179 · function

```
TSharedRef<SWidget> SClusterTreeItemRow::CreateWidget_LabelWithIcon(const FString & InLabel,const FSlateBrush * InIcon)
```

AST · строки 179–218

```
182 Объявляет — TSharedPtr<SWidget> LabelWidget = SNullWidget::NullWidget;
183 Если (!InLabel.IsEmpty())
185   Записывает в LabelWidget значение SNew(STextBlock) .Text(FText::FromString(InLabel))
190 Объявляет — TSharedPtr<SWidget> IconWidget = SNullWidget::NullWidget;
191 Если (InIcon)
193   Записывает в IconWidget значение SNew(SBox) .WidthOverride(16.0f) .HeightOverride(16.0f) [ SNew(SImage).Image(InIcon) ]
202 Объявляет — const FMargin LeftMargin = InIcon ? FMargin(6.0f, 1.0f, 6.0f, 1.0f) : FMargin();
203 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(LeftMargin) .AutoWidth() [ IconWidget.ToSharedRef() ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ LabelWidget.ToSharedRef() ]
```

<a id="sym-809493"></a>

## SClusterTreeItemRow::CreateColumnWidget_Connection

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 221 · function

```
TSharedRef<SWidget> SClusterTreeItemRow::CreateColumnWidget_Connection()
```

AST · строки 221–237

```
223 Объявляет — SClusterTreeView::FTreeItemPtr PinnedTreeItem = TreeItem.Pin();
224 Если (!PinnedTreeItem.IsValid())
226   Возвращает SNullWidget::NullWidget
230 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SClusterTreeItemRow::GetConnectionStatusIcon) ]
```

<a id="sym-809494"></a>

## SClusterTreeItemRow::CreateColumnWidget_Name

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 240 · function

```
TSharedRef<SWidget> SClusterTreeItemRow::CreateColumnWidget_Name()
```

AST · строки 240–270

```
242 Объявляет — SClusterTreeView::FTreeItemPtr PinnedTreeItem = TreeItem.Pin();
243 Если (!PinnedTreeItem.IsValid())
245   Возвращает SNullWidget::NullWidget
249 Возвращает SNew(SBox) .MinDesiredHeight(20.0f) [ SNew(SHorizontalBox) // Expander for children +SHorizontalBox::Slot() .AutoWidth() .Padding(6.f, 0.f, 0.f, 0.f) [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(12) ] // Label:name +SHorizontalBox::Slot() .FillWidth(1.0f) [ CreateWidget_LabelWithIcon(PinnedTreeItem->Name, SClusterTreeView::FTreeItem::GetTreeItemIcon(PinnedTreeItem->Type)) ] ]
```

<a id="sym-809495"></a>

## SClusterTreeItemRow::CreateColumnWidget_Info

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 273 · function

```
TSharedRef<SWidget> SClusterTreeItemRow::CreateColumnWidget_Info()
```

AST · строки 273–313

```
275 Объявляет — SClusterTreeView::FTreeItemPtr PinnedTreeItem = TreeItem.Pin();
276 Если (!PinnedTreeItem.IsValid())
278   Возвращает SNullWidget::NullWidget
282 Объявляет — const bool bIsLeaf = PinnedTreeItem->IsLeaf();
283 Если (!bIsLeaf)
285   Возвращает SNullWidget::NullWidget
289 Объявляет — const FIntPoint& Resolution = PinnedTreeItem->Resolution;
290 Объявляет — const bool bValidResolution = (Resolution.X > 0 && Resolution.Y > 0);
293 Объявляет — TSharedPtr<SWidget> ResolutionWidget = SNullWidget::NullWidget;
294 Если (bValidResolution)
296   Записывает в ResolutionWidget значение SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Mono", 10)) .Text(this, &SClusterTreeItemRow::GetItemInfoText)
302 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .HAlign(HAlign_Left) [ ResolutionWidget.ToSharedRef() ] ]
```

<a id="sym-809496"></a>

## SClusterTreeItemRow::CreateColumnWidget_Stream

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 316 · function

```
TSharedRef<SWidget> SClusterTreeItemRow::CreateColumnWidget_Stream()
```

AST · строки 316–332

```
318 Объявляет — SClusterTreeView::FTreeItemPtr PinnedTreeItem = TreeItem.Pin();
319 Если (!PinnedTreeItem.IsValid())
321   Возвращает SNullWidget::NullWidget
325 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SClusterTreeItemRow::GetSessionStateIcon) ]
```

<a id="sym-809497"></a>

## SClusterTreeItemRow::GenerateWidgetForColumn

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 335 · function

```
TSharedRef<SWidget> SClusterTreeItemRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 335–355

```
337 Если (ColumnName == SClusterTreeView::Column_ItemConnection)
339   Возвращает CreateColumnWidget_Connection()
341 Иначе
341   Если (ColumnName == SClusterTreeView::Column_ItemName)
343     Возвращает CreateColumnWidget_Name()
345   Иначе
345     Если (ColumnName == SClusterTreeView::Column_ItemInfo)
347       Возвращает CreateColumnWidget_Info()
349     Иначе
349       Если (ColumnName == SClusterTreeView::Column_ItemStream)
351         Возвращает CreateColumnWidget_Stream()
354 Возвращает SNullWidget::NullWidget
```

<a id="sym-809498"></a>

## SClusterTreeFilterBar::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 380 · function

```
SClusterTreeFilterBar::SLATE_BEGIN_ARGS(SClusterTreeFilterBar)
```

AST · строки 380–381

```
381 Пустое тело функции.
```

<a id="sym-809499"></a>

## SClusterTreeFilterBar::SLATE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 382 · function

```
SClusterTreeFilterBar::SLATE_EVENT(SClusterTreeFilterBar<TFilterType>::FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 382–395

```
389 Объявляет — typename SBasicFilterBar<TFilterType>::FArguments Args;
390 Записывает в Args._OnFilterChanged значение InArgs._OnFilterChanged
391 Записывает в Args._CustomFilters значение InArgs._CustomFilters
392 Записывает в Args._UseSectionsForCategories значение true
394 Вызывает SBasicFilterBar<TFilterType>::Construct(Args.FilterPillStyle(EFilterPillStyle::Basic))
```

<a id="sym-809500"></a>

## SClusterTreeFilterBar::MakeAddFilterMenu

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 400 · function

```
TSharedRef<SWidget> SClusterTreeFilterBar::MakeAddFilterMenu()
```

AST · строки 400–431

```
403 Объявляет — const FName FilterMenuName = "ClusterMonitorTreeFilterBar.FilterMenu";
404 Если (!UToolMenus::Get()->IsMenuRegistered(FilterMenuName))
406   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(FilterMenuName);
407   Записывает в Menu->bShouldCloseWindowAfterMenuSelection значение true
408   Записывает в Menu->bCloseSelfOnly значение true
410   Вызывает Menu->AddDynamicSection(NAME_None, FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>()) { Context->PopulateFilterMenu.ExecuteIfBound(InMenu); Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu); } }))
421 Объявляет — UFilterBarContext* FilterBarContext = NewObject<UFilterBarContext>();
422 Записывает в FilterBarContext->PopulateFilterMenu значение FOnPopulateAddFilterMenu::CreateLambda([this](UToolMenu* Menu) { Super::PopulateCommonFilterSections(Menu); Super::PopulateCustomFilters(Menu); })
427 Объявляет — FToolMenuContext ToolMenuContext(FilterBarContext);
430 Возвращает UToolMenus::Get()->GenerateWidget(FilterMenuName, ToolMenuContext)
```

<a id="sym-809501"></a>

## SClusterTreeFilterBar::MakeAddFilterMenu::__anon82e225530102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 411 · function

```
SClusterTreeFilterBar::MakeAddFilterMenu::__anon82e225530102(UToolMenu* InMenu)
```

Лямбда AST · строки 411–417

```
410 Захват лямбды — []
412 Если (UFilterBarContext* Context = InMenu->FindContext<UFilterBarContext>())
414   Вызывает Context->PopulateFilterMenu.ExecuteIfBound(InMenu)
415   Вызывает Context->OnExtendAddFilterMenu.ExecuteIfBound(InMenu)
```

<a id="sym-809502"></a>

## SClusterTreeFilterBar::MakeAddFilterMenu::__anon82e225530202

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 423 · function

```
SClusterTreeFilterBar::MakeAddFilterMenu::__anon82e225530202(UToolMenu* Menu)
```

Лямбда AST · строки 423–426

```
422 Захват лямбды — [this]
424 Вызывает Super::PopulateCommonFilterSections(Menu)
425 Вызывает Super::PopulateCustomFilters(Menu)
```

<a id="sym-809503"></a>

## SClusterTreeToolbar::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 449 · function

```
FOnFilterChanged SClusterTreeToolbar::SLATE_BEGIN_ARGS(SClusterTreeToolbar)
```

AST · строки 449–450

```
450 Пустое тело функции.
```

<a id="sym-809504"></a>

## SClusterTreeToolbar::SLATE_EVENT

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 451 · function

```
SClusterTreeToolbar::SLATE_EVENT(FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 451–519

```
457 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
460 Вызывает InitializeFilters()
463 Записывает в FilterBar значение SNew(SClusterTreeFilterBar<FFilterType>) .CustomFilters(CustomFilters) .OnFilterChanged(this, &SClusterTreeToolbar::FilterChanged)
468 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f, 2.0f, 0.0f) .AutoWidth() [ SClusterTreeFilterBar<FFilterType>::MakeAddFilterButton(FilterBar.ToSharedRef()) ] +SHorizontalBox::Slot() .FillWidth(1.0f) [ SNew(SFilterSearchBox) .HintText(LOCTEXT("FilterSearch", "Search...")) .ToolTipText(LOCTEXT("FilterSearch_Hint", "Type here to search for specific media sources or outputs")) .OnTextChanged_Lambda([this](const FText& InText) { TextFilter->SetRawFilterText(InText); }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButtonWithIcon") .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ FilterBar.ToSharedRef() ] ]
```

<a id="sym-809505"></a>

## SClusterTreeToolbar::SLATE_EVENT::__anon82e225530302

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 492 · function

```
SClusterTreeToolbar::SLATE_EVENT::__anon82e225530302(const FText& InText)
```

Лямбда AST · строки 492–494

```
491 Захват лямбды — [this]
493 Вызывает TextFilter->SetRawFilterText(InText)
```

<a id="sym-809506"></a>

## SClusterTreeToolbar::ItemPassesFilters

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 522 · function

```
bool SClusterTreeToolbar::ItemPassesFilters(const FFilterType & InItem) const
```

AST · строки 522–547

```
526 Объявляет — auto PassesAnyFilterBarFilter = [this](const FFilterType& InItem) { const TSharedPtr<TFilterCollection<FFilterType>> FilterCollection = FilterBar->GetAllActiveFilters(); if (!FilterCollection.IsValid() || FilterCollection->Num() == 0) { return true; } for (const TSharedPtr<IFilter<FFilterType>>& Filter : *FilterCollection.Get()) { if (Filter->PassesFilter(InItem)) { return true; } } return false; };
546 Возвращает TextFilter->PassesFilter(InItem) && PassesAnyFilterBarFilter(InItem)
```

<a id="sym-809507"></a>

## SClusterTreeToolbar::ItemPassesFilters::__anon82e225530402

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 527 · function

```
SClusterTreeToolbar::ItemPassesFilters::__anon82e225530402(const FFilterType& InItem)
```

Лямбда AST · строки 527–543

```
526 Захват лямбды — [this]
528 Объявляет — const TSharedPtr<TFilterCollection<FFilterType>> FilterCollection = FilterBar->GetAllActiveFilters();
529 Если (!FilterCollection.IsValid() || FilterCollection->Num() == 0)
531   Возвращает true
534 Перебор — for (const TSharedPtr<IFilter<FFilterType>>& Filter : *FilterCollection.Get())
536   Если (Filter->PassesFilter(InItem))
538     Возвращает true
542 Возвращает false
```

<a id="sym-809508"></a>

## SClusterTreeToolbar::InitializeFilters

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 552 · function

```
void SClusterTreeToolbar::InitializeFilters()
```

AST · строки 552–665

```
555 Объявляет — static const TMap<SClusterTreeView::EItemType, TTuple<const TCHAR*, FText>> ItemTypeNames { { SClusterTreeView::EItemType::Obs_Backbuffer, { TEXT("Backbuffer"), LOCTEXT("ObservableItemTypeBackbuffer", "Backbuffer")}}, { SClusterTreeView::EItemType::Obs_UI, { TEXT("UI"), LOCTEXT("ObservableItemTypeUI", "UI") }}, { SClusterTreeView::EItemType::Obs_Viewport, { TEXT("Viewport"), LOCTEXT("ObservableItemTypeViewport", "Viewport") }}, { SClusterTreeView::EItemType::Obs_ICVFXCamera, { TEXT("ICVFX Camera"), LOCTEXT("ObservableItemTypeICVFXCamera", "ICVFX Camera") }}, { SClusterTreeView::EItemType::Obs_ICVFXCameraTile, { TEXT("ICVFX Camera Tile"), LOCTEXT("ObservableItemTypeICVFXCameraTile", "ICVFX Camera Tile") }}, };
566 Объявляет — TSharedPtr<FFilterCategory> TypeFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("TypeFiltersCategory", "Type"), FText::GetEmpty());
569 Перебор — for (const TPair<SClusterTreeView::EItemType, TTuple<const TCHAR*, FText>>& ItemType : ItemTypeNames)
571   Объявляет — TSharedPtr<FGenericFilter<FFilterType>> ItemTypeFilter = MakeShared<FGenericFilter<FFilterType>>( TypeFiltersCategory, FString::Format(TEXT("{0}TypeFilter"), { ItemType.Value.Key }), ItemType.Value.Value, FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([Type = ItemType.Key](FFilterType InItem) { if (!InItem.IsValid()) { return false; } const bool bTypeMatches = (Type == InItem->Type); return bTypeMatches; }));
587   Вызывает CustomFilters.Add(ItemTypeFilter.ToSharedRef())
593 Объявляет — TSharedPtr<FFilterCategory> StateFiltersCategory = MakeShared<FFilterCategory>(LOCTEXT("StateFiltersCategory", "State"), FText::GetEmpty());
595 Объявляет — TSharedPtr<FGenericFilter<FFilterType>> ActiveSessionsFilter = MakeShared<FGenericFilter<FFilterType>>( StateFiltersCategory, TEXT("ActiveSessionsFilter"), LOCTEXT("ActiveSessionsFilter_Name", "Active Entities"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { if (!InItem.IsValid()) { return false; } const bool bIsLeaf = InItem->IsLeaf(); if (!bIsLeaf) { return false; } const IClusterObservable::ESessionState SessionState = InItem->Observable->GetSessionState(); const bool bSessionRunnig = (SessionState != IClusterObservable::ESessionState::None); return bSessionRunnig; }));
618 Вызывает ActiveSessionsFilter->SetToolTipText(LOCTEXT("ActiveSessionsFilter_Tooltip", "Only show active observation sessions"))
619 Вызывает CustomFilters.Add(ActiveSessionsFilter.ToSharedRef())
621 Объявляет — TSharedPtr<FGenericFilter<FFilterType>> InactiveSessionsFilter = MakeShared<FGenericFilter<FFilterType>>( StateFiltersCategory, TEXT("InactiveSessionsFilter"), LOCTEXT("InactiveSessionsFilter_Name", "Inactive Entites"), FGenericFilter<FFilterType>::FOnItemFiltered::CreateLambda([](FFilterType InItem) { if (!InItem.IsValid()) { return false; } const bool bIsLeaf = InItem->IsLeaf(); if (!bIsLeaf) { return false; } const IClusterObservable::ESessionState SessionState = InItem->Observable->GetSessionState(); const bool bNoSessionRunnig = (SessionState == IClusterObservable::ESessionState::None); return bNoSessionRunnig; }));
644 Вызывает InactiveSessionsFilter->SetToolTipText(LOCTEXT("InactiveSessionsFilter_Tooltip", "Only show inactive entities"))
645 Вызывает CustomFilters.Add(InactiveSessionsFilter.ToSharedRef())
650 Записывает в TextFilter значение MakeShared<FClusterTextFilter>(FClusterTextFilter::FItemToStringArray::CreateLambda([&](const FFilterType& InItem, TArray<FString>& OutStrings) { if (InItem.IsValid()) { OutStrings.Add(InItem->Name); if (const TTuple<const TCHAR*, FText>* const FoundItem = ItemTypeNames.Find(InItem->Type)) { OutStrings.Add(FoundItem->Key); } } }))
663 Вызывает TextFilter->OnChanged().AddSP(this, &SClusterTreeToolbar::FilterChanged)
```

<a id="sym-809509"></a>

## SClusterTreeToolbar::InitializeFilters::__anon82e225530502

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 576 · function

```
SClusterTreeToolbar::InitializeFilters::__anon82e225530502(FFilterType InItem)
```

Лямбда AST · строки 576–585

```
575 Захват лямбды — [Type = ItemType.Key]
577 Если (!InItem.IsValid())
579   Возвращает false
582 Объявляет — const bool bTypeMatches = (Type == InItem->Type);
584 Возвращает bTypeMatches
```

<a id="sym-809510"></a>

## SClusterTreeToolbar::InitializeFilters::__anon82e225530602

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 600 · function

```
SClusterTreeToolbar::InitializeFilters::__anon82e225530602(FFilterType InItem)
```

Лямбда AST · строки 600–616

```
599 Захват лямбды — []
601 Если (!InItem.IsValid())
603   Возвращает false
606 Объявляет — const bool bIsLeaf = InItem->IsLeaf();
607 Если (!bIsLeaf)
609   Возвращает false
612 Объявляет — const IClusterObservable::ESessionState SessionState = InItem->Observable->GetSessionState();
613 Объявляет — const bool bSessionRunnig = (SessionState != IClusterObservable::ESessionState::None);
615 Возвращает bSessionRunnig
```

<a id="sym-809511"></a>

## SClusterTreeToolbar::InitializeFilters::__anon82e225530702

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 626 · function

```
SClusterTreeToolbar::InitializeFilters::__anon82e225530702(FFilterType InItem)
```

Лямбда AST · строки 626–642

```
625 Захват лямбды — []
627 Если (!InItem.IsValid())
629   Возвращает false
632 Объявляет — const bool bIsLeaf = InItem->IsLeaf();
633 Если (!bIsLeaf)
635   Возвращает false
638 Объявляет — const IClusterObservable::ESessionState SessionState = InItem->Observable->GetSessionState();
639 Объявляет — const bool bNoSessionRunnig = (SessionState == IClusterObservable::ESessionState::None);
641 Возвращает bNoSessionRunnig
```

<a id="sym-809512"></a>

## SClusterTreeToolbar::InitializeFilters::__anon82e225530802

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 651 · function

```
SClusterTreeToolbar::InitializeFilters::__anon82e225530802(const FFilterType& InItem, TArray<FString>& OutStrings)
```

Лямбда AST · строки 651–661

```
650 Захват лямбды — [&]
652 Если (InItem.IsValid())
654   Вызывает OutStrings.Add(InItem->Name)
656   Если (const TTuple<const TCHAR*, FText>* const FoundItem = ItemTypeNames.Find(InItem->Type))
658     Вызывает OutStrings.Add(FoundItem->Key)
```

<a id="sym-809513"></a>

## SClusterTreeToolbar::FilterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 668 · function

```
void SClusterTreeToolbar::FilterChanged()
```

Передаёт управление OnFilterChanged.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 668–671

```
670 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-809514"></a>

## SClusterTreeView::FTreeItem::GetTreeItemType

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 689 · function

```
SClusterTreeView::EItemType SClusterTreeView::FTreeItem::GetTreeItemType(EDCObservableType InObservableType)
```

Границы Ctags · строки 689–718

```
693 Выбор ветви — switch (InObservableType)
695   Ветка EDCObservableType::None
696     Возвращает SClusterTreeView::EItemType::Unknown
698   Ветка EDCObservableType::Backbuffer
699     Возвращает SClusterTreeView::EItemType::Obs_Backbuffer
701   Ветка EDCObservableType::UI
702     Возвращает SClusterTreeView::EItemType::Obs_UI
704   Ветка EDCObservableType::Viewport
705     Возвращает SClusterTreeView::EItemType::Obs_Viewport
707   Ветка EDCObservableType::ICVFXCamera
708     Возвращает SClusterTreeView::EItemType::Obs_ICVFXCamera
710   Ветка EDCObservableType::ICVFXCameraTile
711     Возвращает SClusterTreeView::EItemType::Obs_ICVFXCameraTile
713   Ветка default
714     Вызывает checkNoEntry()
717 Возвращает SClusterTreeView::EItemType::Unknown
```

<a id="sym-809515"></a>

## SClusterTreeView::FTreeItem::GetTreeItemIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 720 · function

```
const FSlateBrush * SClusterTreeView::FTreeItem::GetTreeItemIcon(SClusterTreeView::EItemType Type)
```

Границы Ctags · строки 720–769

```
723 Объявляет — const FSlateBrush* ItemIcon = nullptr;
724 Выбор ветви — switch (Type)
726   Ветка SClusterTreeView::EItemType::Cluster
727     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.Cluster")
728     Выходит из ближайшего цикла или switch — break;
730   Ветка SClusterTreeView::EItemType::Node
731     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.Node")
732     Выходит из ближайшего цикла или switch — break;
734   Ветка SClusterTreeView::EItemType::NodeOffscreen
735     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.NodeOffscreen")
736     Выходит из ближайшего цикла или switch — break;
738   Ветка SClusterTreeView::EItemType::Obs_Backbuffer
739     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.Backbuffer")
740     Выходит из ближайшего цикла или switch — break;
742   Ветка SClusterTreeView::EItemType::Obs_UI
743     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.UI")
744     Выходит из ближайшего цикла или switch — break;
746   Ветка SClusterTreeView::EItemType::Obs_Viewport
747     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.Viewport")
748     Выходит из ближайшего цикла или switch — break;
750   Ветка SClusterTreeView::EItemType::ICVFXCameraTiled
751   Ветка SClusterTreeView::EItemType::Obs_ICVFXCamera
752     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.ICVFXCamera")
753     Выходит из ближайшего цикла или switch — break;
755   Ветка SClusterTreeView::EItemType::Obs_ICVFXCameraTile
756     Записывает в ItemIcon значение FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeItem.ICVFXCameraTile")
757     Выходит из ближайшего цикла или switch — break;
759   Ветка SClusterTreeView::EItemType::Unknown
760     Записывает в ItemIcon значение nullptr
761     Выходит из ближайшего цикла или switch — break;
763   Ветка default
764     Записывает в ItemIcon значение nullptr
765     Выходит из ближайшего цикла или switch — break;
768 Возвращает ItemIcon
```

<a id="sym-809516"></a>

## SClusterTreeView::FTreeItem::IsLeaf

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 771 · function

```
bool SClusterTreeView::FTreeItem::IsLeaf() const
```

Границы Ctags · строки 771–779

```
773 Объявляет — const bool bNotNode = !IsClusterNode();
774 Объявляет — const bool bNotCluster = (Type != SClusterTreeView::EItemType::Cluster);
775 Объявляет — const bool bNotGroup = (Type != SClusterTreeView::EItemType::ICVFXCameraTiled);
776 Объявляет — const bool bNotUnknown = (Type != SClusterTreeView::EItemType::Unknown);
778 Возвращает bNotNode && bNotCluster && bNotGroup && bNotUnknown
```

<a id="sym-809517"></a>

## SClusterTreeView::FTreeItem::IsClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 781 · function

```
bool SClusterTreeView::FTreeItem::IsClusterNode() const
```

Границы Ctags · строки 781–784

```
783 Возвращает Type == SClusterTreeView::EItemType::Node || Type == SClusterTreeView::EItemType::NodeOffscreen
```

<a id="sym-809518"></a>

## SClusterTreeView::FTreeItem::SortChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 786 · function

```
void SClusterTreeView::FTreeItem::SortChildren()
```

Границы Ctags · строки 786–818

```
788 Вызывает Children.Sort([&](const TSharedPtr<FTreeItem>& LHS, const TSharedPtr<FTreeItem>& RHS) { using FOrderPriorityType = uint8; // Sorting order based on the item types static const TMap<EItemType, FOrderPriorityType> SortPriorities{ {EItemType::Cluster, 0 }, {EItemType::Node, 20 }, {EItemType::NodeOffscreen, 21 }, {EItemType::Obs_Backbuffer, 40 }, {EItemType::Obs_UI, 41 }, {EItemType::Obs_Viewport, 42 }, {EItemType::Obs_ICVFXCamera, 43 }, {EItemType::ICVFXCameraTiled, 44 }, {EItemType::Obs_ICVFXCameraTile, 64 }, {EItemType::Unknown, TNumericLimits<FOrderPriorityType>::Max() } }; checkSlow(LHS.IsValid() && RHS.IsValid()); checkSlow(SortPriorities.Contains(LHS->Type) && SortPriorities.Contains(RHS->Type)); const FOrderPriorityType LHSPrio = LHS.IsValid() ? SortPriorities[LHS->Type] : 0; const FOrderPriorityType RHSPrio = RHS.IsValid() ? SortPriorities[RHS->Type] : 0; return (LHSPrio == RHSPrio ? // Sort entities of the same type by name in lexicographical order LHS->Name.Compare(RHS->Name, ESearchCase::IgnoreCase) < 0 : // Different types are sorted by priority LHSPrio < RHSPrio); })
```

<a id="sym-809519"></a>

## SClusterTreeView::FTreeItem::SortChildren::__anon82e225530902

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 789 · function

```
SClusterTreeView::FTreeItem::SortChildren::__anon82e225530902(const TSharedPtr<FTreeItem>& LHS, const TSharedPtr<FTreeItem>& RHS)
```

Лямбда AST · строки 789–817

```
788 Захват лямбды — [&]
790 Операция — using FOrderPriorityType = uint8;
793 Объявляет — static const TMap<EItemType, FOrderPriorityType> SortPriorities{ {EItemType::Cluster, 0 }, {EItemType::Node, 20 }, {EItemType::NodeOffscreen, 21 }, {EItemType::Obs_Backbuffer, 40 }, {EItemType::Obs_UI, 41 }, {EItemType::Obs_Viewport, 42 }, {EItemType::Obs_ICVFXCamera, 43 }, {EItemType::ICVFXCameraTiled, 44 }, {EItemType::Obs_ICVFXCameraTile, 64 }, {EItemType::Unknown, TNumericLimits<FOrderPriorityType>::Max() } };
806 Вызывает checkSlow(LHS.IsValid() && RHS.IsValid())
807 Вызывает checkSlow(SortPriorities.Contains(LHS->Type) && SortPriorities.Contains(RHS->Type))
809 Объявляет — const FOrderPriorityType LHSPrio = LHS.IsValid() ? SortPriorities[LHS->Type] : 0;
810 Объявляет — const FOrderPriorityType RHSPrio = RHS.IsValid() ? SortPriorities[RHS->Type] : 0;
812 Возвращает (LHSPrio == RHSPrio ? // Sort entities of the same type by name in lexicographical order LHS->Name.Compare(RHS->Name, ESearchCase::IgnoreCase) < 0 : // Different types are sorted by priority LHSPrio < RHSPrio)
```

<a id="sym-809520"></a>

## SClusterTreeView::FTreeItem::Update

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 820 · function

```
void SClusterTreeView::FTreeItem::Update()
```

Границы Ctags · строки 820–823

```
822 Записывает в Resolution значение Observable->GetResolution()
```

<a id="sym-809521"></a>

## SClusterTreeView::FTreeItem::GetTopMostParent

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 825 · function

```
TSharedPtr<SClusterTreeView::FTreeItem> SClusterTreeView::FTreeItem::GetTopMostParent() const
```

Границы Ctags · строки 825–835

```
828 Объявляет — TSharedPtr<FTreeItem> Current = Parent.Pin();
829 Цикл с условием — while (Current.IsValid() && Current->Parent.IsValid())
831   Записывает в Current значение Current->Parent.Pin()
834 Возвращает Current
```

<a id="sym-809522"></a>

## SClusterTreeView::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 838 · function

```
void SClusterTreeView::Construct(const FArguments & InArgs,const TSharedPtr<IClusterMonitorController> & InController)
```

AST · строки 838–922

```
840 Записывает в Controller значение InController
843 Если (TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin())
845   Вызывает PinnedController->OnObservableJoined().AddSP(this, &SClusterTreeView::OnObservableJoined)
846   Вызывает PinnedController->OnObservableUpdated().AddSP(this, &SClusterTreeView::OnObservableUpdated)
847   Вызывает PinnedController->OnObservableLeft().AddSP(this, &SClusterTreeView::OnObservableLeft)
848   Вызывает PinnedController->OnObservableTimeout().AddSP(this, &SClusterTreeView::OnObservableTimeout)
849   Вызывает PinnedController->OnSessionStarted().AddSP(this, &SClusterTreeView::OnSessionChanged)
850   Вызывает PinnedController->OnSessionStopped().AddSP(this, &SClusterTreeView::OnSessionChanged)
854 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar +SVerticalBox::Slot() .AutoHeight() .Padding(8.0f, 8.0f, 8.0f, 4.0f) [ SAssignNew(Toolbar, SClusterTreeToolbar) .OnFilterChanged(this, &SClusterTreeView::OnFilterChanged) ] // Cluster tree +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(TreeView, STreeView<FTreeItemPtr>) .TreeItemsSource(&TreeItems) .SelectionMode(ESelectionMode::Single) .OnGetChildren(this, &SClusterTreeView::GetTreeItemChildren) .OnGenerateRow(this, &SClusterTreeView::GenerateTreeItemRow) .OnMouseButtonDoubleClick(this, &SClusterTreeView::OnItemDoubleClicked) .HeaderRow ( SNew(SHeaderRow) +SHeaderRow::Column(Column_ItemConnection) .FillWidth(0.1f) .ToolTipText(LOCTEXT("TreeItemColumnConnection_Tooltip", "Connection status")) .HeaderContent() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeColumn.Connection")) ] ] +SHeaderRow::Column(Column_ItemName) .FillWidth(0.5f) .DefaultLabel(LOCTEXT("TreeItemColumnName_Label", "Name")) +SHeaderRow::Column(Column_ItemInfo) .FillWidth(0.3f) .DefaultLabel(LOCTEXT("TreeItemColumnInfo_Label", "Info")) +SHeaderRow::Column(Column_ItemStream) .FillWidth(0.1f) .ToolTipText(LOCTEXT("TreeItemColumnStream_Tooltip", "Streaming status")) .HeaderContent() [ SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SImage) .Image(FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.TreeColumn.Streaming")) ] ] ) ] ]
921 Вызывает ExpandAll()
```

<a id="sym-809523"></a>

## SClusterTreeView::~SClusterTreeView

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 924 · function

```
SClusterTreeView::~SClusterTreeView()
```

AST · строки 924–935

```
926 Если (TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin())
928   Вызывает PinnedController->OnObservableJoined().RemoveAll(this)
929   Вызывает PinnedController->OnObservableUpdated().RemoveAll(this)
930   Вызывает PinnedController->OnObservableLeft().RemoveAll(this)
931   Вызывает PinnedController->OnObservableTimeout().RemoveAll(this)
932   Вызывает PinnedController->OnSessionStarted().RemoveAll(this)
933   Вызывает PinnedController->OnSessionStopped().RemoveAll(this)
```

<a id="sym-809524"></a>

## SClusterTreeView::ExpandAll

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 937 · function

```
void SClusterTreeView::ExpandAll(bool bIncludingChildren)
```

Передаёт управление SetExpansion с аргументами true, bIncludingChildren. Сам вызов записан как отдельная инструкция.

AST · строки 937–940

```
939 Вызывает SetExpansion(true, bIncludingChildren)
```

<a id="sym-809525"></a>

## SClusterTreeView::CollapseAll

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 942 · function

```
void SClusterTreeView::CollapseAll(bool bIncludingChildren)
```

Передаёт управление SetExpansion с аргументами false, bIncludingChildren. Сам вызов записан как отдельная инструкция.

AST · строки 942–945

```
944 Вызывает SetExpansion(false, bIncludingChildren)
```

<a id="sym-809526"></a>

## SClusterTreeView::SetExpansion

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 947 · function

```
void SClusterTreeView::SetExpansion(FTreeItemPtr InTreeItem,bool bExpanded,bool bIncludingChildren)
```

AST · строки 947–979

```
950 Если (bIncludingChildren)
952   Объявляет — TFunction<void(const FTreeItemPtr&)> SetExpansionRecursive;
954   Записывает в SetExpansionRecursive значение [&](const FTreeItemPtr& Item) { if (!Item.IsValid()) { return; } TreeView->SetItemExpansion(Item, bExpanded); for (const FTreeItemPtr& Child : Item->Children) { SetExpansionRecursive(Child); } }
969   Вызывает SetExpansionRecursive(InTreeItem)
972 Иначе
974   Вызывает TreeView->SetItemExpansion(InTreeItem, bExpanded)
978 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-809527"></a>

## SClusterTreeView::SetExpansion::__anon82e225530a02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 955 · function

```
SClusterTreeView::SetExpansion::__anon82e225530a02(const FTreeItemPtr& Item)
```

Лямбда AST · строки 955–967

```
954 Захват лямбды — [&]
956 Если (!Item.IsValid())
958   Завершает вызов без значения
961 Вызывает TreeView->SetItemExpansion(Item, bExpanded)
963 Перебор — for (const FTreeItemPtr& Child : Item->Children)
965   Вызывает SetExpansionRecursive(Child)
```

<a id="sym-809528"></a>

## SClusterTreeView::SetExpansion

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 981 · function

```
void SClusterTreeView::SetExpansion(bool bExpanded,bool bIncludingChildren)
```

AST · строки 981–991

```
984 Перебор — for (const FTreeItemPtr& TreeItem : TreeItems)
986   Вызывает SetExpansion(TreeItem, bExpanded, bIncludingChildren)
990 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-809529"></a>

## SClusterTreeView::GenerateTreeItemRow

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 993 · function

```
TSharedRef<ITableRow> SClusterTreeView::GenerateTreeItemRow(FTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

Возвращает результат SNew с аргументами SClusterTreeItemRow, InOwnerTableView, InTreeItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 993–996

```
995 Возвращает SNew(SClusterTreeItemRow, InOwnerTableView, InTreeItem)
```

<a id="sym-809530"></a>

## SClusterTreeView::FindOrCreateClusterItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 998 · function

```
SClusterTreeView::FTreeItemPtr SClusterTreeView::FindOrCreateClusterItem(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 998–1022

```
1001 Объявляет — const TSharedRef<IClusterResidence> Residence = InObservable->GetResidence();
1002 Объявляет — FTreeItemPtr* FoundItem = TreeItems.FindByPredicate([&Residence](const FTreeItemPtr& Item) { return Item->Id == Residence->GetClusterId(); });
1008 Если (FoundItem)
1010   Возвращает *FoundItem
1014 Объявляет — FTreeItemPtr NewItem = FTreeItem::Create(Residence->GetClusterId());
1015 Записывает в NewItem->Name значение Residence->GetClusterName()
1016 Записывает в NewItem->Type значение SClusterTreeView::EItemType::Cluster
1019 Вызывает TreeItems.Add(NewItem)
1021 Возвращает NewItem
```

<a id="sym-809531"></a>

## SClusterTreeView::FindOrCreateClusterItem::__anon82e225530b02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1003 · function

```
SClusterTreeView::FindOrCreateClusterItem::__anon82e225530b02(const FTreeItemPtr& Item)
```

Лямбда AST · строки 1003–1005

```
1002 Захват лямбды — [&Residence]
1004 Возвращает Item->Id == Residence->GetClusterId()
```

<a id="sym-809532"></a>

## SClusterTreeView::FindOrCreateNodeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1024 · function

```
SClusterTreeView::FTreeItemPtr SClusterTreeView::FindOrCreateNodeItem(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 1024–1060

```
1027 Объявляет — FTreeItemPtr ClusterItem = FindOrCreateClusterItem(InObservable);
1028 Если (!ClusterItem.IsValid())
1030   Возвращает nullptr
1034 Объявляет — const TSharedRef<IClusterResidence> Residence = InObservable->GetResidence();
1035 Объявляет — FTreeItemPtr* FoundItem = ClusterItem->Children.FindByPredicate([&Residence](const FTreeItemPtr& Item) { return Item->Id == Residence->GetNodeId(); });
1041 Если (FoundItem)
1043   Возвращает *FoundItem
1047 Объявляет — FTreeItemPtr NewNodeItem = FTreeItem::Create(Residence->GetNodeId());
1048 Записывает в NewNodeItem->Parent значение ClusterItem
1049 Записывает в NewNodeItem->Name значение Residence->GetNodeName()
1050 Записывает в NewNodeItem->Type значение Residence->IsNodeOffscreen() ? SClusterTreeView::EItemType::NodeOffscreen : SClusterTreeView::EItemType::Node
1051 Записывает в NewNodeItem->Residence значение Residence
1054 Вызывает ClusterItem->Children.Add(NewNodeItem)
1057 Вызывает ClusterItem->SortChildren()
1059 Возвращает NewNodeItem
```

<a id="sym-809533"></a>

## SClusterTreeView::FindOrCreateNodeItem::__anon82e225530c02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1036 · function

```
SClusterTreeView::FindOrCreateNodeItem::__anon82e225530c02(const FTreeItemPtr& Item)
```

Лямбда AST · строки 1036–1038

```
1035 Захват лямбды — [&Residence]
1037 Возвращает Item->Id == Residence->GetNodeId()
```

<a id="sym-809534"></a>

## SClusterTreeView::FindObservableItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1062 · function

```
SClusterTreeView::FTreeItemPtr SClusterTreeView::FindObservableItem(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 1062–1065

```
1064 Возвращает FTreeItem::Find(InObservable->GetId())
```

<a id="sym-809535"></a>

## SClusterTreeView::CreateObservableItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1067 · function

```
SClusterTreeView::FTreeItemPtr SClusterTreeView::CreateObservableItem(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 1067–1117

```
1070 Объявляет — FTreeItemPtr ParentItem = FindOrCreateNodeItem(InObservable);
1071 Если (!ParentItem)
1073   Возвращает nullptr
1077 Объявляет — const bool bIsTile = InObservable->IsTile();
1078 Если (bIsTile)
1083   Объявляет — const TOptional<FString> ParentName = InObservable->GetParentName();
1084   Записывает в ParentItem значение FindOrCreateGroupItem(ParentItem, EItemType::ICVFXCameraTiled, ParentName.Get(TEXT("CameraTiled")))
1089 Объявляет — const bool bAlreadyExists = ParentItem->Children.ContainsByPredicate([Id = InObservable->GetId()](const FTreeItemPtr& Item) { return Item->Id == Id; });
1094 Если (bAlreadyExists)
1096   Вызывает checkfSlow(false, TEXT("Observable name=%ls, id=%ls already exists"), *InObservable->GetName(), *InObservable->GetId().ToString())
1097   Возвращает nullptr
1098 Операция — ;
1102 Объявляет — FTreeItemPtr NewObsItem = FTreeItem::Create(InObservable->GetId());
1103 Записывает в NewObsItem->Parent значение ParentItem
1104 Записывает в NewObsItem->Name значение InObservable->GetName()
1105 Записывает в NewObsItem->Type значение FTreeItem::GetTreeItemType(InObservable->GetType())
1106 Записывает в NewObsItem->Resolution значение InObservable->GetResolution()
1107 Записывает в NewObsItem->Observable значение InObservable
1108 Записывает в NewObsItem->Residence значение InObservable->GetResidence()
1111 Вызывает ParentItem->Children.Add(NewObsItem)
1114 Вызывает ParentItem->SortChildren()
1116 Возвращает NewObsItem
```

<a id="sym-809536"></a>

## SClusterTreeView::CreateObservableItem::__anon82e225530d02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1090 · function

```
SClusterTreeView::CreateObservableItem::__anon82e225530d02(const FTreeItemPtr& Item)
```

Лямбда AST · строки 1090–1092

```
1089 Захват лямбды — [Id = InObservable->GetId()]
1091 Возвращает Item->Id == Id
```

<a id="sym-809537"></a>

## SClusterTreeView::FindOrCreateGroupItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1119 · function

```
SClusterTreeView::FTreeItemPtr SClusterTreeView::FindOrCreateGroupItem(FTreeItemPtr NodeItem,EItemType InType,const FString & InName)
```

AST · строки 1119–1146

```
1122 Объявляет — FTreeItemPtr* FoundItem = NodeItem->Children.FindByPredicate([&InType, &InName](const FTreeItemPtr& Item) { return Item->Type == InType && Item->Name.Equals(InName, ESearchCase::IgnoreCase); });
1128 Если (FoundItem)
1130   Возвращает *FoundItem
1134 Объявляет — FTreeItemPtr NewGroupItem = FTreeItem::Create(FGuid::NewGuid());
1135 Записывает в NewGroupItem->Parent значение NodeItem
1136 Записывает в NewGroupItem->Name значение InName
1137 Записывает в NewGroupItem->Type значение InType
1140 Вызывает NodeItem->Children.Add(NewGroupItem)
1143 Вызывает NodeItem->SortChildren()
1145 Возвращает NewGroupItem
```

<a id="sym-809538"></a>

## SClusterTreeView::FindOrCreateGroupItem::__anon82e225530e02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1123 · function

```
SClusterTreeView::FindOrCreateGroupItem::__anon82e225530e02(const FTreeItemPtr& Item)
```

Лямбда AST · строки 1123–1125

```
1122 Захват лямбды — [&InType, &InName]
1124 Возвращает Item->Type == InType && Item->Name.Equals(InName, ESearchCase::IgnoreCase)
```

<a id="sym-809539"></a>

## SClusterTreeView::GetTreeItemChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1148 · function

```
void SClusterTreeView::GetTreeItemChildren(FTreeItemPtr InTreeItem,TArray<FTreeItemPtr> & OutChildren) const
```

AST · строки 1148–1160

```
1150 Если (InTreeItem.IsValid())
1152   Перебор — for (const FTreeItemPtr& Child : InTreeItem->Children)
1154     Если (Child.IsValid() && !Child->bFilteredOut)
1156       Вызывает OutChildren.Add(Child)
```

<a id="sym-809540"></a>

## SClusterTreeView::TryStartObservationSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1162 · function

```
void SClusterTreeView::TryStartObservationSession(FTreeItemPtr InTreeItem)
```

AST · строки 1162–1211

```
1164 Если (!InTreeItem.IsValid())
1166   Завершает вызов без значения
1169 Если (!InTreeItem->Observable.IsValid())
1171   Завершает вызов без значения
1175 Объявляет — TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin();
1176 Если (!PinnedController.IsValid())
1178   Завершает вызов без значения
1182 Объявляет — const IClusterObservable::ESessionState SessionState = InTreeItem->Observable->GetSessionState();
1183 Объявляет — const FGuid ObservableId = InTreeItem->Observable->GetId();
1184 Объявляет — const bool bHasRunningSession = InTreeItem->Observable->IsSessionRunning();
1187 Если (bHasRunningSession)
1190   Если (SessionState == IClusterObservable::ESessionState::Error || SessionState == IClusterObservable::ESessionState::Inactive)
1193     Вызывает PinnedController->RequestSessionStop(ObservableId)
1194     Вызывает PinnedController->RequestSessionStart(ObservableId)
1197   Иначе
1199     Завершает вызов без значения
1203 Иначе
1206   Вызывает PinnedController->RequestSessionStart(ObservableId)
1210 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-809541"></a>

## SClusterTreeView::RemoveEmptyItems

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1213 · function

```
void SClusterTreeView::RemoveEmptyItems()
```

AST · строки 1213–1261

```
1216 Объявляет — TFunction<bool(FTreeItemPtr&)> ClearEmptyGroups;
1219 Записывает в ClearEmptyGroups значение [&](FTreeItemPtr& Item) -> bool { // Should be removed if (!Item.IsValid()) { return false; } // Don't delete this branch if (Item->IsLeaf()) { return true; } // Recursively iterate all children bool bHasAnyLeaves = false; for (auto It = Item->Children.CreateIterator(); It; ++It) { // Remove if no leaves underneath const bool bItemHasAnyLeaves = ClearEmptyGroups(*It); if (!bItemHasAnyLeaves) { It.RemoveCurrent(); } bHasAnyLeaves |= bItemHasAnyLeaves; } // Forward leaf availability to the upper level return bHasAnyLeaves; }
1252 Цикл — for (auto It = TreeItems.CreateIterator(); It; ++It)
1255   Объявляет — const bool bHasAnyLeaves = ClearEmptyGroups(*It);
1256   Если (!bHasAnyLeaves)
1258     Вызывает It.RemoveCurrent()
```

<a id="sym-809542"></a>

## SClusterTreeView::RemoveEmptyItems::__anon82e225530f02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1220 · function

```
bool SClusterTreeView::RemoveEmptyItems::__anon82e225530f02(FTreeItemPtr& Item)
```

Лямбда AST · строки 1220–1249

```
1219 Захват лямбды — [&]
1222 Если (!Item.IsValid())
1224   Возвращает false
1228 Если (Item->IsLeaf())
1230   Возвращает true
1234 Объявляет — bool bHasAnyLeaves = false;
1235 Цикл — for (auto It = Item->Children.CreateIterator(); It; ++It)
1238   Объявляет — const bool bItemHasAnyLeaves = ClearEmptyGroups(*It);
1239   Если (!bItemHasAnyLeaves)
1241     Вызывает It.RemoveCurrent()
1244   Обновляет bHasAnyLeaves операцией |= с bItemHasAnyLeaves
1248 Возвращает bHasAnyLeaves
```

<a id="sym-809543"></a>

## SClusterTreeView::OnObservableJoined

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1263 · function

```
void SClusterTreeView::OnObservableJoined(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 1263–1283

```
1266 Объявляет — const FTreeItemPtr NodeItem = CreateObservableItem(InObservable);
1267 Если (!NodeItem.IsValid())
1269   Завершает вызов без значения
1273 Объявляет — const FTreeItemPtr TopMostItem = NodeItem->GetTopMostParent();
1274 Если (!TopMostItem.IsValid())
1276   Завершает вызов без значения
1280 Объявляет — static constexpr bool bExpanded = true;
1281 Объявляет — static constexpr bool bIncludingChildren = true;
1282 Вызывает SetExpansion(TopMostItem, bExpanded, bIncludingChildren)
```

<a id="sym-809544"></a>

## SClusterTreeView::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1285 · function

```
void SClusterTreeView::OnObservableUpdated(const TSharedRef<IClusterObservable> & InObservable)
```

AST · строки 1285–1299

```
1288 Объявляет — const FTreeItemPtr NodeItem = FindObservableItem(InObservable);
1289 Если (!NodeItem.IsValid())
1291   Завершает вызов без значения
1295 Вызывает NodeItem->Update()
1298 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-809545"></a>

## SClusterTreeView::OnObservableLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1301 · function

```
void SClusterTreeView::OnObservableLeft(const TSharedRef<IClusterObservable> & InObservable,const FString & InReason)
```

AST · строки 1301–1330

```
1304 Объявляет — const FTreeItemPtr Child = FindObservableItem(InObservable);
1305 Если (!Child.IsValid())
1307   Завершает вызов без значения
1311 Если (FTreeItemPtr PinnedParent = Child->Parent.Pin())
1313   Вызывает PinnedParent->Children.Remove(Child)
1317 Объявляет — const FGuid ObservableId = InObservable->GetId();
1320 Вызывает TreeItems.RemoveAll([&ObservableId](const FTreeItemPtr& Item) { return Item.IsValid() && Item->Id == ObservableId; })
1326 Вызывает RemoveEmptyItems()
1329 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-809546"></a>

## SClusterTreeView::OnObservableLeft::__anon82e225531002

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1321 · function

```
SClusterTreeView::OnObservableLeft::__anon82e225531002(const FTreeItemPtr& Item)
```

Лямбда AST · строки 1321–1323

```
1320 Захват лямбды — [&ObservableId]
1322 Возвращает Item.IsValid() && Item->Id == ObservableId
```

<a id="sym-809547"></a>

## SClusterTreeView::OnObservableTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1332 · function

```
void SClusterTreeView::OnObservableTimeout(const TSharedRef<IClusterObservable> & InObservable)
```

Передаёт управление TreeView->RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1332–1335

```
1334 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-809548"></a>

## SClusterTreeView::OnSessionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1337 · function

```
void SClusterTreeView::OnSessionChanged(const TSharedRef<IClusterObservable> & InObservable)
```

Передаёт управление TreeView->RequestTreeRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1337–1340

```
1339 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-809549"></a>

## SClusterTreeView::OnItemDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1342 · function

```
void SClusterTreeView::OnItemDoubleClicked(FTreeItemPtr InTreeItem)
```

AST · строки 1342–1361

```
1344 Если (!InTreeItem.IsValid())
1346   Завершает вызов без значения
1349 Объявляет — const bool bIsLeaf = InTreeItem->IsLeaf();
1350 Если (bIsLeaf)
1353   Вызывает TryStartObservationSession(InTreeItem)
1355 Иначе
1358   Объявляет — const bool bIsExpanded = TreeView->IsItemExpanded(InTreeItem);
1359   Вызывает TreeView->SetItemExpansion(InTreeItem, !bIsExpanded)
```

<a id="sym-809550"></a>

## SClusterTreeView::OnFilterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1363 · function

```
void SClusterTreeView::OnFilterChanged()
```

AST · строки 1363–1413

```
1366 Объявляет — TFunction<uint32(const FTreeItemPtr&)> FilterTreeItems;
1370 Записывает в FilterTreeItems значение [&](const FTreeItemPtr& Item) -> uint32 { // Ignore any invalid input if (!Item.IsValid()) { return 0; } // Recursively iterate all children, and remember the passed count uint32 ChildrenPassedAnyFilter = 0; for (const FTreeItemPtr& Child : Item->Children) { ChildrenPassedAnyFilter += FilterTreeItems(Child); } // If any child has passed, there is no sense to test this item. // It's automatically marked as passed. if (ChildrenPassedAnyFilter > 0) { Item->bFilteredOut = false; ++ChildrenPassedAnyFilter; // Plus this } // No children have passed. Then test this item. else { const bool bPassedFiltering = Toolbar->ItemPassesFilters(Item); Item->bFilteredOut = !bPassedFiltering; ChildrenPassedAnyFilter += (bPassedFiltering) ? 1 : 0; } // Return passed count at this depth return ChildrenPassedAnyFilter; }
1405 Перебор — for (const FTreeItemPtr& TreeItem : TreeItems)
1408   Вызывает FilterTreeItems(TreeItem)
1412 Вызывает ExpandAll()
```

<a id="sym-809551"></a>

## SClusterTreeView::OnFilterChanged::__anon82e225531102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.cpp, строка 1371 · function

```
uint32 SClusterTreeView::OnFilterChanged::__anon82e225531102(const FTreeItemPtr& Item)
```

Лямбда AST · строки 1371–1402

```
1370 Захват лямбды — [&]
1373 Если (!Item.IsValid())
1375   Возвращает 0
1379 Объявляет — uint32 ChildrenPassedAnyFilter = 0;
1380 Перебор — for (const FTreeItemPtr& Child : Item->Children)
1382   Обновляет ChildrenPassedAnyFilter операцией += с FilterTreeItems(Child)
1387 Если (ChildrenPassedAnyFilter > 0)
1389   Записывает в Item->bFilteredOut значение false
1390   Операция — ++ChildrenPassedAnyFilter
1393 Иначе
1395   Объявляет — const bool bPassedFiltering = Toolbar->ItemPassesFilters(Item);
1396   Записывает в Item->bFilteredOut значение !bPassedFiltering
1397   Обновляет ChildrenPassedAnyFilter операцией += с (bPassedFiltering) ? 1 : 0
1401 Возвращает ChildrenPassedAnyFilter
```

<a id="sym-809552"></a>

## SClusterTreeView::FTreeItem::Create

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 54 · function

```
TSharedRef<FTreeItem> SClusterTreeView::FTreeItem::Create(const FGuid & InGuid)
```

AST · строки 54–62

```
56 Вызывает checkSlow(!TreeItemGuids.Contains(InGuid))
59 Объявляет — TSharedRef<FTreeItem> NewItem = MakeShareable(new FTreeItem(InGuid));
60 Вызывает TreeItemGuids.Emplace(InGuid, NewItem)
61 Возвращает NewItem
```

<a id="sym-809553"></a>

## SClusterTreeView::FTreeItem::Find

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 65 · function

```
TSharedPtr<FTreeItem> SClusterTreeView::FTreeItem::Find(const FGuid & InGuid)
```

AST · строки 65–69

```
67 Объявляет — TWeakPtr<FTreeItem>* FoundItem = TreeItemGuids.Find(InGuid);
68 Возвращает FoundItem ? FoundItem->Pin() : nullptr
```

<a id="sym-809554"></a>

## SClusterTreeView::FTreeItem::FTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 74 · function

```
SClusterTreeView::FTreeItem::FTreeItem(const FGuid & InGuid)
```

AST · строки 74–76

```
75 Инициализирует — : Id(InGuid)
76 Пустое тело функции.
```

<a id="sym-809555"></a>

## SClusterTreeView::FTreeItem::~FTreeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 80 · function

```
SClusterTreeView::FTreeItem::~FTreeItem()
```

Передаёт управление TreeItemGuids.Remove с аргументами Id. Сам вызов записан как отдельная инструкция.

AST · строки 80–84

```
83 Вызывает TreeItemGuids.Remove(Id)
```

<a id="sym-809556"></a>

## SClusterTreeView::FTreeItem::GetTreeItemType

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 118 · prototype

```
EItemType SClusterTreeView::FTreeItem::GetTreeItemType(EDCObservableType InObservableType)
```

[Разбор связанной реализации](symbols-0810.md#sym-809514)

Комментарий исходника

```
Converts observable types into tree item types
```

<a id="sym-809557"></a>

## SClusterTreeView::FTreeItem::GetTreeItemIcon

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 121 · prototype

```
const FSlateBrush * SClusterTreeView::FTreeItem::GetTreeItemIcon(EItemType Type)
```

Комментарий исходника

```
Returns icon for a specific tree item type
```

<a id="sym-809558"></a>

## SClusterTreeView::FTreeItem::IsLeaf

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 126 · prototype

```
bool SClusterTreeView::FTreeItem::IsLeaf() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809516)

Комментарий исходника

```
Returns true if this tree item is a leaf
```

<a id="sym-809559"></a>

## SClusterTreeView::FTreeItem::IsClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 129 · prototype

```
bool SClusterTreeView::FTreeItem::IsClusterNode() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809517)

Комментарий исходника

```
Returns true if this item is a cluster node
```

<a id="sym-809560"></a>

## SClusterTreeView::FTreeItem::SortChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 132 · prototype

```
void SClusterTreeView::FTreeItem::SortChildren()
```

[Разбор связанной реализации](symbols-0810.md#sym-809518)

Комментарий исходника

```
Sort children items
```

<a id="sym-809561"></a>

## SClusterTreeView::FTreeItem::Update

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 135 · prototype

```
void SClusterTreeView::FTreeItem::Update()
```

[Разбор связанной реализации](symbols-0810.md#sym-809520)

Комментарий исходника

```
Updates local tree item data from the original observable item
```

<a id="sym-809562"></a>

## SClusterTreeView::FTreeItem::GetTopMostParent

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 138 · prototype

```
TSharedPtr<FTreeItem> SClusterTreeView::FTreeItem::GetTopMostParent() const
```

Комментарий исходника

```
Returns the top most parent tree item of this one
```

<a id="sym-809563"></a>

## SClusterTreeView::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 150 · function

```
SClusterTreeView::SLATE_BEGIN_ARGS(SClusterTreeView)
```

AST · строки 150–151

```
151 Пустое тело функции.
```

<a id="sym-809564"></a>

## SClusterTreeView::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 152 · prototype

```
SClusterTreeView::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-809565"></a>

## SClusterTreeView::ExpandAll

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 163 · prototype

```
void SClusterTreeView::ExpandAll(bool bIncludingChildren=true)
```

[Разбор связанной реализации](symbols-0810.md#sym-809524)

Комментарий исходника

```
Expands all tree items
```

<a id="sym-809566"></a>

## SClusterTreeView::CollapseAll

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 166 · prototype

```
void SClusterTreeView::CollapseAll(bool bIncludingChildren=true)
```

[Разбор связанной реализации](symbols-0810.md#sym-809525)

Комментарий исходника

```
Collapses all tree items
```

<a id="sym-809567"></a>

## SClusterTreeView::SetExpansion

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 169 · prototype

```
void SClusterTreeView::SetExpansion(FTreeItemPtr InTreeItem,bool bExpanded,bool bIncludingChildren)
```

[Разбор связанной реализации](symbols-0810.md#sym-809526)

Комментарий исходника

```
Expand or collapse specific tree item
```

<a id="sym-809568"></a>

## SClusterTreeView::SetExpansion

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 172 · prototype

```
void SClusterTreeView::SetExpansion(bool bExpanded,bool bIncludingChildren=true)
```

[Разбор связанной реализации](symbols-0810.md#sym-809528)

Комментарий исходника

```
Expands or collapses all tree items
```

<a id="sym-809569"></a>

## SClusterTreeView::GenerateTreeItemRow

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 177 · prototype

```
TSharedRef<ITableRow> SClusterTreeView::GenerateTreeItemRow(FTreeItemPtr InTreeItem,const TSharedRef<STableViewBase> & InOwnerTableView)
```

[Разбор связанной реализации](symbols-0810.md#sym-809529)

Комментарий исходника

```
Generates new row
```

<a id="sym-809570"></a>

## SClusterTreeView::FindOrCreateClusterItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 180 · prototype

```
FTreeItemPtr SClusterTreeView::FindOrCreateClusterItem(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809530)

Комментарий исходника

```
Finds or creates a 1st level cluster item
```

<a id="sym-809571"></a>

## SClusterTreeView::FindOrCreateNodeItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 183 · prototype

```
FTreeItemPtr SClusterTreeView::FindOrCreateNodeItem(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809532)

Комментарий исходника

```
Finds or creates a 2nd level cluster node item
```

<a id="sym-809572"></a>

## SClusterTreeView::FindObservableItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 186 · prototype

```
FTreeItemPtr SClusterTreeView::FindObservableItem(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809534)

Комментарий исходника

```
Returns a tree item for a specified observable
```

<a id="sym-809573"></a>

## SClusterTreeView::CreateObservableItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 189 · prototype

```
FTreeItemPtr SClusterTreeView::CreateObservableItem(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809535)

Комментарий исходника

```
Creates a tree item for a specified observable
```

<a id="sym-809574"></a>

## SClusterTreeView::FindOrCreateGroupItem

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 192 · prototype

```
FTreeItemPtr SClusterTreeView::FindOrCreateGroupItem(FTreeItemPtr NodeItem,EItemType InType,const FString & InName)
```

[Разбор связанной реализации](symbols-0810.md#sym-809537)

Комментарий исходника

```
Finds or creates a tile group tree item
```

<a id="sym-809575"></a>

## SClusterTreeView::GetTreeItemChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 197 · prototype

```
void SClusterTreeView::GetTreeItemChildren(FTreeItemPtr InTreeItem,TArray<FTreeItemPtr> & OutChildren) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809539)

Комментарий исходника

```
Reports all children that aren't filtered out currently
```

<a id="sym-809576"></a>

## SClusterTreeView::TryStartObservationSession

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 200 · prototype

```
void SClusterTreeView::TryStartObservationSession(FTreeItemPtr InTreeItem)
```

[Разбор связанной реализации](symbols-0810.md#sym-809540)

Комментарий исходника

```
Starts obsevation of a specified observable if not started yet
```

<a id="sym-809577"></a>

## SClusterTreeView::RemoveEmptyItems

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 203 · prototype

```
void SClusterTreeView::RemoveEmptyItems()
```

[Разбор связанной реализации](symbols-0810.md#sym-809541)

Комментарий исходника

```
Removes empty tree items that aren't the leaves
```

<a id="sym-809578"></a>

## SClusterTreeView::OnObservableJoined

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 208 · prototype

```
void SClusterTreeView::OnObservableJoined(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809543)

Комментарий исходника

```
Called when a new observable is discovered, and becomes available for observation.
```

<a id="sym-809579"></a>

## SClusterTreeView::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 211 · prototype

```
void SClusterTreeView::OnObservableUpdated(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809544)

Комментарий исходника

```
Called when the state of an observable has been updated
```

<a id="sym-809580"></a>

## SClusterTreeView::OnObservableLeft

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 214 · prototype

```
void SClusterTreeView::OnObservableLeft(const TSharedRef<IClusterObservable> & InObservable,const FString & InReason)
```

[Разбор связанной реализации](symbols-0810.md#sym-809545)

Комментарий исходника

```
Called when an observable shuts down
```

<a id="sym-809581"></a>

## SClusterTreeView::OnObservableTimeout

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 217 · prototype

```
void SClusterTreeView::OnObservableTimeout(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809547)

Комментарий исходника

```
Called when an observable stops responding and is considered timed out
```

<a id="sym-809582"></a>

## SClusterTreeView::OnSessionChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 220 · prototype

```
void SClusterTreeView::OnSessionChanged(const TSharedRef<IClusterObservable> & InObservable)
```

[Разбор связанной реализации](symbols-0810.md#sym-809548)

Комментарий исходника

```
Called when the observation session state for an observable changes
```

<a id="sym-809583"></a>

## SClusterTreeView::OnItemDoubleClicked

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 223 · prototype

```
void SClusterTreeView::OnItemDoubleClicked(FTreeItemPtr InTreeItem)
```

[Разбор связанной реализации](symbols-0810.md#sym-809549)

Комментарий исходника

```
Handles LMB double clicks on tree items
```

<a id="sym-809584"></a>

## SClusterTreeView::OnFilterChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SClusterTreeView.h, строка 229 · prototype

```
void SClusterTreeView::OnFilterChanged()
```

[Разбор связанной реализации](symbols-0810.md#sym-809550)

Комментарий исходника

```
Raised when the filter has changed in the toolbar,
updates the tree view's source list to show only filtered items
```

<a id="sym-809585"></a>

## SObservableMediaImage::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 14 · function

```
void SObservableMediaImage::Construct(const FArguments & InArgs,TSharedPtr<IClusterObservable> InObservable)
```

AST · строки 14–107

```
16 Записывает в Observable значение InObservable
19 Записывает в ZoomStep значение FMath::Clamp(InArgs._ZoomStep, 0.1f, 1.f)
20 Записывает в ZoomMin значение FMath::Clamp(InArgs._ZoomMin, 0.1f, 1.f)
21 Записывает в ZoomMax значение FMath::Clamp(InArgs._ZoomMax, 1.f, 8.f)
24 Объявляет — UMediaTexture* MediaTexture = nullptr;
26 Если (InObservable.IsValid())
29   Вызывает InObservable->OnObservableUpdated().AddSP(this, &SObservableMediaImage::OnObservableUpdated)
32   Записывает в OriginalImageSize значение InObservable->GetResolution()
35   Записывает в MediaTexture значение InObservable.IsValid() ? InObservable->GetMediaTexture() : nullptr
36   Вызывает checkSlow(MediaTexture)
40 Вызывает SAssignNew(VScrollBar, SScrollBar) .Orientation(Orient_Vertical) .Thickness(InArgs._ScrollBarThickness)
45 Вызывает SAssignNew(HScrollBar, SScrollBar) .Orientation(Orient_Horizontal) .Thickness(InArgs._ScrollBarThickness)
50 Объявляет — TSharedPtr<SWidget> MediaImageWidget = SNullWidget::NullWidget;
51 Если (MediaTexture)
53   Записывает в MediaImageWidget значение SNew(SMediaImage, MediaTexture) .BrushImageSize_Lambda([this]() { return OriginalImageSize; })
60 Операция — ChildSlot [ SNew(SGridPanel) .FillColumn(0, 1.f) .FillRow(0, 1.f) // Slot [0,0] — scrollable media image area +SGridPanel::Slot(0, 0) [ // Vertical scrollbox SAssignNew(ScrollBoxV, SScrollBox) .Orientation(Orient_Vertical) .ExternalScrollbar(VScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Never) +SScrollBox::Slot() [ // Horisontal scrollbox SAssignNew(ScrollBoxH, SScrollBox) .Orientation(Orient_Horizontal) .ExternalScrollbar(HScrollBar) .ConsumeMouseWheel(EConsumeMouseWheel::Never) +SScrollBox::Slot() [ // Image size box SAssignNew(ImageSizeBox, SBox) .WidthOverride(OriginalImageSize.X) .HeightOverride(OriginalImageSize.Y) [ MediaImageWidget.ToSharedRef() ] ] ] ] // Slot [1,0] — vertical scrollbar (right edge) +SGridPanel::Slot(1, 0) [ VScrollBar.ToSharedRef() ] // Slot [0,1] — horizontal scrollbar (bottom edge) +SGridPanel::Slot(0, 1) [ HScrollBar.ToSharedRef() ] ]
```

<a id="sym-809586"></a>

## SObservableMediaImage::Construct::__anon266cb20e0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 55 · function

```
SObservableMediaImage::Construct::__anon266cb20e0102()
```

Лямбда AST · строки 55–57

```
54 Захват лямбды — [this]
56 Возвращает OriginalImageSize
```

<a id="sym-809587"></a>

## SObservableMediaImage::~SObservableMediaImage

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 109 · function

```
SObservableMediaImage::~SObservableMediaImage()
```

AST · строки 109–115

```
111 Если (TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin())
113   Вызывает PinnedObservable->OnObservableUpdated().RemoveAll(this)
```

<a id="sym-809588"></a>

## SObservableMediaImage::OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 117 · function

```
FReply SObservableMediaImage::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 117–133

```
120 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
122   Записывает в bIsPanning значение true
123   Записывает в PanStartMousePos значение MouseEvent.GetScreenSpacePosition()
124   Записывает в PanStartScrollOffsetH значение ScrollBoxH->GetScrollOffset()
125   Записывает в PanStartScrollOffsetV значение ScrollBoxV->GetScrollOffset()
129   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
132 Возвращает FReply::Unhandled()
```

<a id="sym-809589"></a>

## SObservableMediaImage::OnMouseButtonUp

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 135 · function

```
FReply SObservableMediaImage::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 135–145

```
138 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsPanning)
140   Записывает в bIsPanning значение false
141   Возвращает FReply::Handled().ReleaseMouseCapture()
144 Возвращает FReply::Unhandled()
```

<a id="sym-809590"></a>

## SObservableMediaImage::OnMouseMove

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 147 · function

```
FReply SObservableMediaImage::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 147–166

```
150 Если (bIsPanning)
152   Объявляет — const FVector2D CurrentMousePos = MouseEvent.GetScreenSpacePosition();
153   Объявляет — const FVector2D Delta = CurrentMousePos - PanStartMousePos;
156   Объявляет — const float NewOffsetH = PanStartScrollOffsetH - Delta.X;
157   Объявляет — const float NewOffsetV = PanStartScrollOffsetV - Delta.Y;
159   Вызывает ScrollBoxH->SetScrollOffset(NewOffsetH)
160   Вызывает ScrollBoxV->SetScrollOffset(NewOffsetV)
162   Возвращает FReply::Handled()
165 Возвращает FReply::Unhandled()
```

<a id="sym-809591"></a>

## SObservableMediaImage::OnMouseWheel

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 168 · function

```
FReply SObservableMediaImage::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 168–181

```
171 Объявляет — const float WheelDelta = MouseEvent.GetWheelDelta();
172 Объявляет — const float NewScale = FMath::Clamp(CurrentZoom + WheelDelta * ZoomStep, ZoomMin, ZoomMax);
175 Если (!FMath::IsNearlyEqual(NewScale, CurrentZoom))
177   Вызывает ApplyZoom(NewScale, MyGeometry, MouseEvent)
180 Возвращает FReply::Handled()
```

<a id="sym-809592"></a>

## SObservableMediaImage::GetCurrentZoom

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 183 · function

```
float SObservableMediaImage::GetCurrentZoom() const
```

AST · строки 183–186

```
185 Возвращает CurrentZoom
```

<a id="sym-809593"></a>

## SObservableMediaImage::ZoomToFit

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 188 · function

```
void SObservableMediaImage::ZoomToFit()
```

AST · строки 188–221

```
191 Если (FMath::IsNearlyZero(OriginalImageSize.X) || FMath::IsNearlyZero(OriginalImageSize.Y))
193   Завершает вызов без значения
197 Объявляет — const FVector2D LocalSize = GetTickSpaceGeometry().GetLocalSize();
198 Если (FMath::IsNearlyZero(LocalSize.X) || FMath::IsNearlyZero(LocalSize.Y))
200   Завершает вызов без значения
204 Объявляет — const float RelH = LocalSize.X / OriginalImageSize.X;
205 Объявляет — const float RelV = LocalSize.Y / OriginalImageSize.Y;
208 Записывает в CurrentZoom значение FMath::Min(RelH, RelV) * 0.99f
211 Объявляет — const FVector2D NewBoxSize = OriginalImageSize * CurrentZoom;
212 Вызывает ImageSizeBox->SetWidthOverride(NewBoxSize.X)
213 Вызывает ImageSizeBox->SetHeightOverride(NewBoxSize.Y)
216 Вызывает ScrollBoxH->SetScrollOffset(0.f)
217 Вызывает ScrollBoxV->SetScrollOffset(0.f)
220 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-809594"></a>

## SObservableMediaImage::ZoomTo100

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 223 · function

```
void SObservableMediaImage::ZoomTo100()
```

AST · строки 223–244

```
226 Записывает в CurrentZoom значение 1.f
229 Объявляет — const FVector2D NewBoxSize = OriginalImageSize * CurrentZoom;
230 Если (FMath::IsNearlyZero(NewBoxSize.X) || FMath::IsNearlyZero(NewBoxSize.Y))
232   Завершает вызов без значения
235 Вызывает ImageSizeBox->SetWidthOverride(NewBoxSize.X)
236 Вызывает ImageSizeBox->SetHeightOverride(NewBoxSize.Y)
239 Вызывает ScrollBoxH->SetScrollOffset(0.f)
240 Вызывает ScrollBoxV->SetScrollOffset(0.f)
243 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-809595"></a>

## SObservableMediaImage::ApplyZoom

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 246 · function

```
void SObservableMediaImage::ApplyZoom(float NewScale,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 246–280

```
249 Объявляет — const FVector2D CursorLocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
250 Объявляет — const FVector2D WidgetSize = MyGeometry.GetLocalSize();
253 Объявляет — const float OldOffsetH = ScrollBoxH->GetScrollOffset();
254 Объявляет — const float OldOffsetV = ScrollBoxV->GetScrollOffset();
257 Объявляет — const float ImagePointX = OldOffsetH + CursorLocalPos.X;
258 Объявляет — const float ImagePointY = OldOffsetV + CursorLocalPos.Y;
261 Объявляет — const float ScaleRatio = NewScale / CurrentZoom;
262 Записывает в CurrentZoom значение NewScale
265 Объявляет — const float NewImagePointX = ImagePointX * ScaleRatio;
266 Объявляет — const float NewImagePointY = ImagePointY * ScaleRatio;
269 Объявляет — const FVector2D NewBoxSize = OriginalImageSize * CurrentZoom;
270 Вызывает ImageSizeBox->SetWidthOverride(NewBoxSize.X)
271 Вызывает ImageSizeBox->SetHeightOverride(NewBoxSize.Y)
274 Объявляет — const float NewOffsetH = NewImagePointX - CursorLocalPos.X;
275 Объявляет — const float NewOffsetV = NewImagePointY - CursorLocalPos.Y;
278 Вызывает ScrollBoxH->SetScrollOffset(NewOffsetH)
279 Вызывает ScrollBoxV->SetScrollOffset(NewOffsetV)
```

<a id="sym-809596"></a>

## SObservableMediaImage::HandleResize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 282 · function

```
void SObservableMediaImage::HandleResize(const FVector2D & InNewImageSize)
```

AST · строки 282–299

```
284 Объявляет — const float OldOffsetStartH = ScrollBoxH->GetScrollOffset();
285 Объявляет — const float OldOffsetStartV = ScrollBoxV->GetScrollOffset();
286 Объявляет — const float OldOffsetEndH = ScrollBoxH->GetScrollOffset();
287 Объявляет — const float OldOffsetEndV = ScrollBoxV->GetScrollOffset();
290 Записывает в OriginalImageSize значение InNewImageSize
293 Объявляет — const FVector2D NewBoxSize = OriginalImageSize * CurrentZoom;
294 Вызывает ImageSizeBox->SetWidthOverride(NewBoxSize.X)
295 Вызывает ImageSizeBox->SetHeightOverride(NewBoxSize.Y)
298 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-809597"></a>

## SObservableMediaImage::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 301 · function

```
void SObservableMediaImage::OnObservableUpdated()
```

AST · строки 301–312

```
303 Если (const TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin())
306   Объявляет — const FVector2D NewSize = PinnedObservable->GetResolution();
307   Если (!OriginalImageSize.Equals(NewSize, 10))
309     Вызывает HandleResize(NewSize)
```

<a id="sym-809598"></a>

## SObservableMediaImage::OnCursorQuery

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.cpp, строка 314 · function

```
FCursorReply SObservableMediaImage::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 314–324

```
317 Если (bIsPanning)
319   Возвращает FCursorReply::Cursor(EMouseCursor::GrabHandClosed)
323 Возвращает FCursorReply::Cursor(EMouseCursor::GrabHand)
```

<a id="sym-809599"></a>

## SObservableMediaImage::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 27 · function

```
SObservableMediaImage::SLATE_BEGIN_ARGS(SObservableMediaImage)
```

AST · строки 27–29

```
28 Инициализирует — : _ScrollBarThickness(FVector2D(8.f, 8.f))
29 Пустое тело функции.
```

<a id="sym-809600"></a>

## SObservableMediaImage::SLATE_ARGUMENT

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 31 · prototype

```
SObservableMediaImage::SLATE_ARGUMENT(FVector2D,ScrollBarThickness)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Thickness of the scrollbar handles
```

<a id="sym-809601"></a>

## SObservableMediaImage::OnMouseButtonDown

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 52 · prototype

```
FReply SObservableMediaImage::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809588)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-809602"></a>

## SObservableMediaImage::OnMouseButtonUp

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 53 · prototype

```
FReply SObservableMediaImage::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809589)

<a id="sym-809603"></a>

## SObservableMediaImage::OnMouseMove

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 54 · prototype

```
FReply SObservableMediaImage::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809590)

<a id="sym-809604"></a>

## SObservableMediaImage::OnMouseWheel

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 55 · prototype

```
FReply SObservableMediaImage::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809591)

<a id="sym-809605"></a>

## SObservableMediaImage::OnCursorQuery

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 56 · prototype

```
FCursorReply SObservableMediaImage::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809598)

<a id="sym-809606"></a>

## SObservableMediaImage::GetCurrentZoom

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 62 · prototype

```
float SObservableMediaImage::GetCurrentZoom() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809592)

Комментарий исходника

```
Returns current scale multiplier
```

<a id="sym-809607"></a>

## SObservableMediaImage::ZoomToFit

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 65 · prototype

```
void SObservableMediaImage::ZoomToFit()
```

[Разбор связанной реализации](symbols-0810.md#sym-809593)

Комментарий исходника

```
Zooms the media image to fit within the available space
```

<a id="sym-809608"></a>

## SObservableMediaImage::ZoomTo100

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 68 · prototype

```
void SObservableMediaImage::ZoomTo100()
```

[Разбор связанной реализации](symbols-0810.md#sym-809594)

Комментарий исходника

```
Makes the original image look unscaled
```

<a id="sym-809609"></a>

## SObservableMediaImage::ApplyZoom

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 73 · prototype

```
void SObservableMediaImage::ApplyZoom(float NewScale,const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809595)

Комментарий исходника

```
Recalculates internal widget states in order to follow the new scale
```

<a id="sym-809610"></a>

## SObservableMediaImage::HandleResize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 76 · prototype

```
void SObservableMediaImage::HandleResize(const FVector2D & InNewImageSize)
```

[Разбор связанной реализации](symbols-0810.md#sym-809596)

Комментарий исходника

```
Recalculates internal widget states on order to follow the new image size
```

<a id="sym-809611"></a>

## SObservableMediaImage::OnObservableUpdated

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SObservableMediaImage.h, строка 79 · prototype

```
void SObservableMediaImage::OnObservableUpdated()
```

[Разбор связанной реализации](symbols-0810.md#sym-809597)

Комментарий исходника

```
Called when the observable entity bound to this widget is changed
```

<a id="sym-809612"></a>

## SSessionViewport::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 34 · function

```
void SSessionViewport::Construct(const FArguments & InArgs,TSharedPtr<SClusterSessionsView> InOwningView,TSharedPtr<IClusterMonitorController> InController,TSharedPtr<IClusterObservable> InObservable)
```

AST · строки 34–145

```
40 Записывает в OwningView значение InOwningView
41 Записывает в Controller значение InController
42 Записывает в Observable значение InObservable
44 Записывает в CommandList значение MakeShared<FUICommandList>()
45 Вызывает BindCommands()
47 Операция — ChildSlot [ SNew(SVerticalBox) // Toolbar +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ CreateWidget_Toolbar() ] ] // Workspace +SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SOverlay) // Media content +SOverlay::Slot() [ CreateWidget_Media() ] // Throbber +SOverlay::Slot() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SSessionViewport::GetLayerVisibility_Throbber) [ SNew(SThrobber) ] ] // Error message +SOverlay::Slot() [ SNew(SBorder) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Visibility(this, &SSessionViewport::GetLayerVisibility_Error) [ SNew(STextBlock) .Text(LOCTEXT("MessagePlaybackError", "Can't play media stream")) ] ] ] // Status bar +SVerticalBox::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoHeight() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ CreateWidget_Statusbar() ] ] ]
119 Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda( [WeakThis = AsWeak()](double /*InCurrentTime*/, float /*InDeltaTime*/) { // Stop polling if the main widget has gone TSharedPtr<SSessionViewport> PinnedThis = StaticCastSharedPtr<SSessionViewport>(WeakThis.Pin()); if (!PinnedThis.IsValid()) { return EActiveTimerReturnType::Stop; } // Stop polling if the image widget is invalid. This is never expected. if (!PinnedThis->MediaImage.IsValid()) { return EActiveTimerReturnType::Stop; } // Ok, everything is fine, but it's not initialized yet. Keep polling. if (PinnedThis->MediaImage->GetTickSpaceGeometry().GetLocalSize().IsNearlyZero()) { return EActiveTimerReturnType::Continue; } // MediaImage has cached geometry. Set initial zoom, and stop polling. PinnedThis->MediaImage->ZoomToFit(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-809613"></a>

## SSessionViewport::Construct::__anonc43c590a0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 121 · function

```
SSessionViewport::Construct::__anonc43c590a0102(double , float )
```

Лямбда AST · строки 121–144

```
120 Захват лямбды — [WeakThis = AsWeak()]
123 Объявляет — TSharedPtr<SSessionViewport> PinnedThis = StaticCastSharedPtr<SSessionViewport>(WeakThis.Pin());
124 Если (!PinnedThis.IsValid())
126   Возвращает EActiveTimerReturnType::Stop
130 Если (!PinnedThis->MediaImage.IsValid())
132   Возвращает EActiveTimerReturnType::Stop
136 Если (PinnedThis->MediaImage->GetTickSpaceGeometry().GetLocalSize().IsNearlyZero())
138   Возвращает EActiveTimerReturnType::Continue
142 Вызывает PinnedThis->MediaImage->ZoomToFit()
143 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-809614"></a>

## SSessionViewport::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 147 · function

```
FReply SSessionViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 147–155

```
149 Если (CommandList->ProcessCommandBindings(InKeyEvent))
151   Возвращает FReply::Handled()
154 Возвращает FReply::Unhandled()
```

<a id="sym-809615"></a>

## SSessionViewport::SupportsKeyboardFocus

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 157 · function

```
bool SSessionViewport::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 157–160

```
159 Возвращает true
```

<a id="sym-809616"></a>

## SSessionViewport::CreateWidget_Toolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 162 · function

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_Toolbar()
```

AST · строки 162–244

```
164 Объявляет — const FName ViewportToolbarName = "ObservableSessionViewport.Toolbar";
167 Если (!UToolMenus::Get()->IsMenuRegistered(ViewportToolbarName))
169   Объявляет — UToolMenu* ToolbarMenu = UToolMenus::Get()->RegisterMenu(ViewportToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
170   Записывает в ToolbarMenu->StyleName значение "ViewportToolbar"
173   Объявляет — FToolMenuSection& TitleSection = ToolbarMenu->AddSection("Title");
174   Записывает в TitleSection.Alignment значение EToolMenuSectionAlign::First
175   Вызывает TitleSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<SSessionViewport> ContextWidget; if (const UClusterObservableViewportToolbarContext* const Context = Section.FindContext<UClusterObservableViewportToolbarContext>()) { ContextWidget = Context->GetViewportWidget(); } if (!ContextWidget.IsValid()) { return; } Section.AddEntry(ContextWidget->CreateMenu_Title()); }))
192   Объявляет — FToolMenuSection& SessionCtrlSection = ToolbarMenu->AddSection("SessionCtrl");
193   Записывает в SessionCtrlSection.Alignment значение EToolMenuSectionAlign::Middle
194   Вызывает SessionCtrlSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<SSessionViewport> ContextWidget; if (const UClusterObservableViewportToolbarContext* const Context = Section.FindContext<UClusterObservableViewportToolbarContext>()) { ContextWidget = Context->GetViewportWidget(); } if (!ContextWidget.IsValid()) { return; } Section.AddEntry(ContextWidget->CreateMenu_SessionControl()); }))
211   Объявляет — FToolMenuSection& ViewportCtrlSection = ToolbarMenu->AddSection("ViewportCtrl");
212   Записывает в ViewportCtrlSection.Alignment значение EToolMenuSectionAlign::Last
213   Вызывает ViewportCtrlSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& Section) { TSharedPtr<SSessionViewport> ContextWidget; if (const UClusterObservableViewportToolbarContext* const Context = Section.FindContext<UClusterObservableViewportToolbarContext>()) { ContextWidget = Context->GetViewportWidget(); } if (!ContextWidget.IsValid()) { return; } Section.AddEntry(ContextWidget->CreateMenu_ZoomControl()); Section.AddEntry(ContextWidget->CreateMenu_ViewportControl()); Section.AddEntry(ContextWidget->CreateMenu_ViewportClose()); }))
233 Объявляет — FToolMenuContext Context;
235 Вызывает Context.AppendCommandList(CommandList)
237 Объявляет — UClusterObservableViewportToolbarContext* ContextObject = NewObject<UClusterObservableViewportToolbarContext>();
238 Вызывает ContextObject->SetViewportWidget(SharedThis(this))
239 Вызывает Context.AddObject(ContextObject)
243 Возвращает UToolMenus::Get()->GenerateWidget(ViewportToolbarName, Context)
```

<a id="sym-809617"></a>

## SSessionViewport::CreateWidget_Toolbar::__anonc43c590a0202

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 176 · function

```
SSessionViewport::CreateWidget_Toolbar::__anonc43c590a0202(FToolMenuSection& Section)
```

Лямбда AST · строки 176–189

```
175 Захват лямбды — []
177 Объявляет — TSharedPtr<SSessionViewport> ContextWidget;
178 Если (const UClusterObservableViewportToolbarContext* const Context = Section.FindContext<UClusterObservableViewportToolbarContext>())
180   Записывает в ContextWidget значение Context->GetViewportWidget()
183 Если (!ContextWidget.IsValid())
185   Завершает вызов без значения
188 Вызывает Section.AddEntry(ContextWidget->CreateMenu_Title())
```

<a id="sym-809618"></a>

## SSessionViewport::CreateWidget_Toolbar::__anonc43c590a0302

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 195 · function

```
SSessionViewport::CreateWidget_Toolbar::__anonc43c590a0302(FToolMenuSection& Section)
```

Лямбда AST · строки 195–208

```
194 Захват лямбды — []
196 Объявляет — TSharedPtr<SSessionViewport> ContextWidget;
197 Если (const UClusterObservableViewportToolbarContext* const Context = Section.FindContext<UClusterObservableViewportToolbarContext>())
199   Записывает в ContextWidget значение Context->GetViewportWidget()
202 Если (!ContextWidget.IsValid())
204   Завершает вызов без значения
207 Вызывает Section.AddEntry(ContextWidget->CreateMenu_SessionControl())
```

<a id="sym-809619"></a>

## SSessionViewport::CreateWidget_Toolbar::__anonc43c590a0402

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 214 · function

```
SSessionViewport::CreateWidget_Toolbar::__anonc43c590a0402(FToolMenuSection& Section)
```

Лямбда AST · строки 214–229

```
213 Захват лямбды — []
215 Объявляет — TSharedPtr<SSessionViewport> ContextWidget;
216 Если (const UClusterObservableViewportToolbarContext* const Context = Section.FindContext<UClusterObservableViewportToolbarContext>())
218   Записывает в ContextWidget значение Context->GetViewportWidget()
221 Если (!ContextWidget.IsValid())
223   Завершает вызов без значения
226 Вызывает Section.AddEntry(ContextWidget->CreateMenu_ZoomControl())
227 Вызывает Section.AddEntry(ContextWidget->CreateMenu_ViewportControl())
228 Вызывает Section.AddEntry(ContextWidget->CreateMenu_ViewportClose())
```

<a id="sym-809620"></a>

## SSessionViewport::CreateWidget_Media

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 246 · function

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_Media()
```

AST · строки 246–267

```
248 Объявляет — TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin();
249 Если (!PinnedObservable.IsValid())
251   Возвращает SNullWidget::NullWidget
254 Возвращает SNew(SBox) [ SNew(SBorder) .BorderBackgroundColor(FLinearColor::Black) .BorderImage(FAppStyle::GetBrush("WhiteBrush")) [ SAssignNew(MediaImage, SObservableMediaImage, PinnedObservable) .ScrollBarThickness(FVector2D(6.f, 6.f)) .ZoomStep(0.2f) // 20% (absolute) per wheel notch .ZoomMin(0.2f) // 20% of original size .ZoomMax(8.f) // 800% of original size ] ]
```

<a id="sym-809621"></a>

## SSessionViewport::CreateWidget_Statusbar

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 269 · function

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_Statusbar()
```

AST · строки 269–322

```
271 Объявляет — TSharedRef<SWidget> Widget = SNew(SHorizontalBox) // Media resolution +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 4.f, 4.f, 4.f) [ SNew(STextBlock) .Text_Lambda([this]() { if (TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin()) { const FIntPoint Res = PinndedObservable->GetResolution(); return FText::Format(LOCTEXT("StatusResolution", "Res: [{0}x{1}]"), Res.X, Res.Y); } return LOCTEXT("StatusUnknownResolution", "Res: - ? -"); }) ] // Separator +SHorizontalBox::Slot() .Padding(4.f) .AutoWidth() .VAlign(VAlign_Center) [ SNew(SSeparator) .Orientation(Orient_Vertical) ] // Current zoom +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(4.f, 4.f, 4.f, 4.f) [ SNew(STextBlock) .Text_Lambda([this]() { if (MediaImage.IsValid()) { const float CurrentZoom = MediaImage->GetCurrentZoom(); return FText::Format(LOCTEXT("CurrentZoom", "Zoom: {0}%"), static_cast<int32>(CurrentZoom * 100)); } return LOCTEXT("StatusUnknownZoom", "Zoom: - ? -"); }) ];
321 Возвращает Widget
```

<a id="sym-809622"></a>

## SSessionViewport::CreateWidget_Statusbar::__anonc43c590a0502

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 282 · function

```
SSessionViewport::CreateWidget_Statusbar::__anonc43c590a0502()
```

Лямбда AST · строки 282–289

```
281 Захват лямбды — [this]
283 Если (TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin())
285   Объявляет — const FIntPoint Res = PinndedObservable->GetResolution();
286   Возвращает FText::Format(LOCTEXT("StatusResolution", "Res: [{0}x{1}]"), Res.X, Res.Y)
288 Возвращает LOCTEXT("StatusUnknownResolution", "Res: - ? -")
```

<a id="sym-809623"></a>

## SSessionViewport::CreateWidget_Statusbar::__anonc43c590a0602

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 311 · function

```
SSessionViewport::CreateWidget_Statusbar::__anonc43c590a0602()
```

Лямбда AST · строки 311–318

```
310 Захват лямбды — [this]
312 Если (MediaImage.IsValid())
314   Объявляет — const float CurrentZoom = MediaImage->GetCurrentZoom();
315   Возвращает FText::Format(LOCTEXT("CurrentZoom", "Zoom: {0}%"), static_cast<int32>(CurrentZoom * 100))
317 Возвращает LOCTEXT("StatusUnknownZoom", "Zoom: - ? -")
```

<a id="sym-809624"></a>

## SSessionViewport::CreateWidget_ZoomControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 324 · function

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_ZoomControl()
```

AST · строки 324–373

```
326 Возвращает SNew(SHorizontalBox) // Zoom to fit +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .ToolTipText(LOCTEXT("Button_ZoomToFit_ToolTip", "Zooms the media image to fit within the available space")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { if (MediaImage.IsValid()) { MediaImage->ZoomToFit(); } return FReply::Handled(); }) [ SNew(SImage).Image(FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.Viewport.ZoomToFit")) ] ] // Zoom to 100 (original size) +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .ToolTipText(LOCTEXT("Button_ZoomTo100_ToolTip", "Zooms the media image to its original unscaled size")) .ContentPadding(FMargin(4.f, 4.f)) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnClicked_Lambda([this]() { if (MediaImage.IsValid()) { MediaImage->ZoomTo100(); } return FReply::Handled(); }) [ SNew(SImage).Image(FDCMonitorEditorStyle::Get().GetBrush("ClusterMonitor.Viewport.ZoomTo100")) ] ]
```

<a id="sym-809625"></a>

## SSessionViewport::CreateWidget_ZoomControl::__anonc43c590a0702

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 339 · function

```
SSessionViewport::CreateWidget_ZoomControl::__anonc43c590a0702()
```

Лямбда AST · строки 339–345

```
338 Захват лямбды — [this]
340 Если (MediaImage.IsValid())
342   Вызывает MediaImage->ZoomToFit()
344 Возвращает FReply::Handled()
```

<a id="sym-809626"></a>

## SSessionViewport::CreateWidget_ZoomControl::__anonc43c590a0802

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 362 · function

```
SSessionViewport::CreateWidget_ZoomControl::__anonc43c590a0802()
```

Лямбда AST · строки 362–368

```
361 Захват лямбды — [this]
363 Если (MediaImage.IsValid())
365   Вызывает MediaImage->ZoomTo100()
367 Возвращает FReply::Handled()
```

<a id="sym-809627"></a>

## SSessionViewport::CreateMenu_Title

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 375 · function

```
FToolMenuEntry SSessionViewport::CreateMenu_Title()
```

AST · строки 375–413

```
377 Объявляет — TSharedRef<SWidget> ObservableNameWidget = SNullWidget::NullWidget;
379 Объявляет — TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin();
380 Если (PinnedObservable.IsValid())
382   Объявляет — const FString ObservableName = PinnedObservable->GetName();
384   Записывает в ObservableNameWidget значение SNew(SHorizontalBox) // Observable type icon +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage).Image(PinnedObservable->GetDisplayIcon()) ] // Observable name +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2)) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FText::FromString(ObservableName)) .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) .ColorAndOpacity(FStyleColors::AccentOrange) ]
410 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitWidget("ObservableSessionHeader", ObservableNameWidget, FText::GetEmpty(), true);
412 Возвращает Entry
```

<a id="sym-809628"></a>

## SSessionViewport::CreateMenu_SessionControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 415 · function

```
FToolMenuEntry SSessionViewport::CreateMenu_SessionControl()
```

AST · строки 415–486

```
417 Объявляет — TSharedRef<SWidget> MenuEntryWidget = SNew(SHorizontalBox) // Play +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .Text(FText::FromString("Play")) .OnClicked_Lambda([this]() { OnClicked_Play(); return FReply::Handled(); }) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Play) .ColorAndOpacity(FLinearColor::White) ] ] // Pause +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .Text(FText::FromString("Pause")) .IsEnabled(false) //@note NDI media player doesn't support pause yet, so deactivate this button .OnClicked_Lambda([this]() { OnClicked_Pause(); return FReply::Handled(); }) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Pause) .ColorAndOpacity(FLinearColor::White) ] ] // Stop +SHorizontalBox::Slot() .AutoWidth() .Padding(2.f, 0.f) [ SNew(SButton) .Text(FText::FromString("Stop")) .OnClicked_Lambda([this]() { OnClicked_Stop(); return FReply::Handled(); }) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Stop) .ColorAndOpacity(FLinearColor::White) ] ];
485 Возвращает FToolMenuEntry::InitWidget("ObservableSessionControl", MenuEntryWidget, FText::GetEmpty(), true)
```

<a id="sym-809629"></a>

## SSessionViewport::CreateMenu_SessionControl::__anonc43c590a0902

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 429 · function

```
SSessionViewport::CreateMenu_SessionControl::__anonc43c590a0902()
```

Лямбда AST · строки 429–432

```
428 Захват лямбды — [this]
430 Вызывает OnClicked_Play()
431 Возвращает FReply::Handled()
```

<a id="sym-809630"></a>

## SSessionViewport::CreateMenu_SessionControl::__anonc43c590a0a02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 451 · function

```
SSessionViewport::CreateMenu_SessionControl::__anonc43c590a0a02()
```

Лямбда AST · строки 451–454

```
450 Захват лямбды — [this]
452 Вызывает OnClicked_Pause()
453 Возвращает FReply::Handled()
```

<a id="sym-809631"></a>

## SSessionViewport::CreateMenu_SessionControl::__anonc43c590a0b02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 472 · function

```
SSessionViewport::CreateMenu_SessionControl::__anonc43c590a0b02()
```

Лямбда AST · строки 472–475

```
471 Захват лямбды — [this]
473 Вызывает OnClicked_Stop()
474 Возвращает FReply::Handled()
```

<a id="sym-809632"></a>

## SSessionViewport::CreateMenu_ZoomControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 488 · function

```
FToolMenuEntry SSessionViewport::CreateMenu_ZoomControl()
```

AST · строки 488–495

```
490 Объявляет — TSharedRef<SWidget> Widget = CreateWidget_ZoomControl();
492 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitWidget("ZoomControl", Widget, FText::GetEmpty(), true);
494 Возвращает Entry
```

<a id="sym-809633"></a>

## SSessionViewport::CreateMenu_ViewportControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 497 · function

```
FToolMenuEntry SSessionViewport::CreateMenu_ViewportControl()
```

AST · строки 497–518

```
499 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitSubMenu( "SessionViewportArrangementMenu", LOCTEXT("SessionViewportDropdown_Label", "..."), LOCTEXT("SessionViewportArrangement_Tooltip", "Viewport arrangements"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* Submenu) { FToolMenuSection& MaximizeSection = Submenu->FindOrAddSection("MaximizeSection"); MaximizeSection.AddSeparator("MaximizeSeparator"); MaximizeSection.AddEntry(FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleImmersive)); MaximizeSection.AddEntry(CreateSubMenu_ViewportMaximize()); }));
512 Записывает в Entry.StyleNameOverride значение FName("ViewportToolbarViewportSizingSubmenu")
513 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
514 Записывает в Entry.ToolBarData.LabelOverride значение FText()
515 Записывает в Entry.ToolBarData.ResizeParams.AllowClipping значение false
517 Возвращает Entry
```

<a id="sym-809634"></a>

## SSessionViewport::CreateMenu_ViewportControl::__anonc43c590a0c02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 504 · function

```
SSessionViewport::CreateMenu_ViewportControl::__anonc43c590a0c02(UToolMenu* Submenu)
```

Лямбда AST · строки 504–510

```
503 Захват лямбды — [this]
505 Объявляет — FToolMenuSection& MaximizeSection = Submenu->FindOrAddSection("MaximizeSection");
507 Вызывает MaximizeSection.AddSeparator("MaximizeSeparator")
508 Вызывает MaximizeSection.AddEntry(FToolMenuEntry::InitMenuEntry(FLevelViewportCommands::Get().ToggleImmersive))
509 Вызывает MaximizeSection.AddEntry(CreateSubMenu_ViewportMaximize())
```

<a id="sym-809635"></a>

## SSessionViewport::CreateSubMenu_ViewportMaximize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 520 · function

```
FToolMenuEntry SSessionViewport::CreateSubMenu_ViewportMaximize()
```

AST · строки 520–549

```
522 Объявляет — FToolMenuEntry MaximizeRestoreEntry = FToolMenuEntry::InitMenuEntry( FLevelViewportCommands::Get().ToggleMaximize, TAttribute<FText>::CreateLambda([this]() { return IsMaximized() ? LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports") : LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport"); }), TAttribute<FText>::CreateLambda([this]() { return IsMaximized() ? LOCTEXT("MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports") : LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport"); }), TAttribute<FSlateIcon>::CreateLambda([this]() { return IsMaximized() ? FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked") : FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal"); }) );
544 Вызывает MaximizeRestoreEntry.SetShowInToolbarTopLevel(true)
545 Записывает в MaximizeRestoreEntry.ToolBarData.ResizeParams.AllowClipping значение false
546 Записывает в MaximizeRestoreEntry.StyleNameOverride значение FName("ViewportToolbarViewportSizingSubmenu")
548 Возвращает MaximizeRestoreEntry
```

<a id="sym-809636"></a>

## SSessionViewport::CreateSubMenu_ViewportMaximize::__anonc43c590a0d02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 525 · function

```
SSessionViewport::CreateSubMenu_ViewportMaximize::__anonc43c590a0d02()
```

Лямбда AST · строки 525–529

```
524 Захват лямбды — [this]
526 Возвращает IsMaximized() ? LOCTEXT("MaximizeRestoreLabel_Restore", "Restore All Viewports") : LOCTEXT("MaximizeRestoreLabel_Maximize", "Maximize Viewport")
```

<a id="sym-809637"></a>

## SSessionViewport::CreateSubMenu_ViewportMaximize::__anonc43c590a0e02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 531 · function

```
SSessionViewport::CreateSubMenu_ViewportMaximize::__anonc43c590a0e02()
```

Лямбда AST · строки 531–535

```
530 Захват лямбды — [this]
532 Возвращает IsMaximized() ? LOCTEXT("MaximizeRestoreTooltip_Restore", "Restores the layout to show all viewports") : LOCTEXT("MaximizeRestoreTooltip_Maximize", "Maximizes this viewport")
```

<a id="sym-809638"></a>

## SSessionViewport::CreateSubMenu_ViewportMaximize::__anonc43c590a0f02

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 537 · function

```
SSessionViewport::CreateSubMenu_ViewportMaximize::__anonc43c590a0f02()
```

Лямбда AST · строки 537–541

```
536 Захват лямбды — [this]
538 Возвращает IsMaximized() ? FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Checked") : FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewportToolBar.Maximize.Normal")
```

<a id="sym-809639"></a>

## SSessionViewport::CreateMenu_ViewportClose

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 551 · function

```
FToolMenuEntry SSessionViewport::CreateMenu_ViewportClose()
```

AST · строки 551–580

```
553 Объявляет — TSharedRef<SWidget> Widget = SNew(SButton) .Text(FText::FromString("Close")) .OnClicked_Lambda([this]() { // When pressed, ask the controller to stop this session TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin(); TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin(); if (PinnedController.IsValid() && PinnedObservable.IsValid()) { const FGuid ObservableId = PinnedObservable->GetId(); PinnedController->RequestSessionStop(ObservableId); } return FReply::Handled(); }) .Content() [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.14")) .Text(FEditorFontGlyphs::Times) .ColorAndOpacity(FLinearColor::White) ];
576 Объявляет — FToolMenuEntry Entry = FToolMenuEntry::InitWidget("StopSessionViewport", Widget, FText::GetEmpty(), true);
577 Записывает в Entry.InsertPosition.Position значение EToolMenuInsertType::Last
579 Возвращает Entry
```

<a id="sym-809640"></a>

## SSessionViewport::CreateMenu_ViewportClose::__anonc43c590a1002

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 556 · function

```
SSessionViewport::CreateMenu_ViewportClose::__anonc43c590a1002()
```

Лямбда AST · строки 556–567

```
555 Захват лямбды — [this]
558 Объявляет — TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin();
559 Объявляет — TSharedPtr<IClusterMonitorController> PinnedController = Controller.Pin();
560 Если (PinnedController.IsValid() && PinnedObservable.IsValid())
562   Объявляет — const FGuid ObservableId = PinnedObservable->GetId();
563   Вызывает PinnedController->RequestSessionStop(ObservableId)
566 Возвращает FReply::Handled()
```

<a id="sym-809641"></a>

## SSessionViewport::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 582 · function

```
void SSessionViewport::BindCommands()
```

AST · строки 582–673

```
585 Вызывает CommandList->MapAction( FLevelViewportCommands::Get().ToggleImmersive, FUIAction( FExecuteAction::CreateLambda([this]() { TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin(); TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin(); if (!PinnedOwningView.IsValid() || !PinndedObservable.IsValid()) { return; } // If going to immersive if (!IsImmersive()) { const FGuid OvservableId = PinndedObservable->GetId(); // Remember 'maximized' state before immersive bWasMaximizedBeforeImmersive = IsMaximized(); // Maximize viewport, if not currently maximizied if (!bWasMaximizedBeforeImmersive) { PinnedOwningView->MaximizeViewport(OvservableId); } // Set immersive mode PinnedOwningView->SetViewportImmersive(OvservableId); } // If leaving immersive else { // Reset immersive PinnedOwningView->ResetImmersive(); // Also reset maximized if it was auto-set if (!bWasMaximizedBeforeImmersive) { PinnedOwningView->ResetMaximized(); } } }), FCanExecuteAction(), FIsActionChecked::CreateLambda([this] { return IsImmersive(); }) ))
632 Вызывает CommandList->MapAction(FLevelViewportCommands::Get().ToggleMaximize, FUIAction( FExecuteAction::CreateLambda([this]() { TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin(); TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin(); if (!PinnedOwningView.IsValid() || !PinndedObservable.IsValid()) { return; } if (!IsMaximized()) { const FGuid OvservableId = PinndedObservable->GetId(); PinnedOwningView->MaximizeViewport(OvservableId); } else { PinnedOwningView->ResetMaximized(); } }), FCanExecuteAction::CreateLambda([this]() { TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin(); TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin(); if (!PinnedOwningView.IsValid() || !PinndedObservable.IsValid()) { return false; } const FGuid OvservableId = PinndedObservable->GetId(); // Disable the maximized control when immersive if (PinnedOwningView->IsViewportImmersive(OvservableId)) { return false; } return IsMaximized() ? PinnedOwningView->CanResetMaximized() : PinnedOwningView->CanMaximizeViewport(OvservableId); }) ))
```

<a id="sym-809642"></a>

## SSessionViewport::BindCommands::__anonc43c590a1102

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 589 · function

```
SSessionViewport::BindCommands::__anonc43c590a1102()
```

Лямбда AST · строки 589–626

```
588 Захват лямбды — [this]
590 Объявляет — TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin();
591 Объявляет — TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin();
592 Если (!PinnedOwningView.IsValid() || !PinndedObservable.IsValid())
594   Завершает вызов без значения
598 Если (!IsImmersive())
600   Объявляет — const FGuid OvservableId = PinndedObservable->GetId();
603   Записывает в bWasMaximizedBeforeImmersive значение IsMaximized()
606   Если (!bWasMaximizedBeforeImmersive)
608     Вызывает PinnedOwningView->MaximizeViewport(OvservableId)
612   Вызывает PinnedOwningView->SetViewportImmersive(OvservableId)
615 Иначе
618   Вызывает PinnedOwningView->ResetImmersive()
621   Если (!bWasMaximizedBeforeImmersive)
623     Вызывает PinnedOwningView->ResetMaximized()
```

<a id="sym-809643"></a>

## SSessionViewport::BindCommands::__anonc43c590a1202

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 628 · function

```
SSessionViewport::BindCommands::__anonc43c590a1202
```

Лямбда AST · строки 628–628

```
628 Захват лямбды — [this]
628 Возвращает IsImmersive()
```

<a id="sym-809644"></a>

## SSessionViewport::BindCommands::__anonc43c590a1302

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 635 · function

```
SSessionViewport::BindCommands::__anonc43c590a1302()
```

Лямбда AST · строки 635–652

```
634 Захват лямбды — [this]
636 Объявляет — TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin();
637 Объявляет — TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin();
638 Если (!PinnedOwningView.IsValid() || !PinndedObservable.IsValid())
640   Завершает вызов без значения
643 Если (!IsMaximized())
645   Объявляет — const FGuid OvservableId = PinndedObservable->GetId();
646   Вызывает PinnedOwningView->MaximizeViewport(OvservableId)
648 Иначе
650   Вызывает PinnedOwningView->ResetMaximized()
```

<a id="sym-809645"></a>

## SSessionViewport::BindCommands::__anonc43c590a1402

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 654 · function

```
SSessionViewport::BindCommands::__anonc43c590a1402()
```

Лямбда AST · строки 654–671

```
653 Захват лямбды — [this]
655 Объявляет — TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin();
656 Объявляет — TSharedPtr<IClusterObservable> PinndedObservable = Observable.Pin();
657 Если (!PinnedOwningView.IsValid() || !PinndedObservable.IsValid())
659   Возвращает false
662 Объявляет — const FGuid OvservableId = PinndedObservable->GetId();
665 Если (PinnedOwningView->IsViewportImmersive(OvservableId))
667   Возвращает false
670 Возвращает IsMaximized() ? PinnedOwningView->CanResetMaximized() : PinnedOwningView->CanMaximizeViewport(OvservableId)
```

<a id="sym-809646"></a>

## SSessionViewport::IsMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 675 · function

```
bool SSessionViewport::IsMaximized() const
```

AST · строки 675–687

```
677 Объявляет — TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin();
678 Объявляет — TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin();
679 Если (!PinnedOwningView.IsValid() || !PinnedObservable.IsValid())
681   Возвращает false
685 Объявляет — const FGuid ObservableId = PinnedObservable->GetId();
686 Возвращает PinnedOwningView->IsViewportMaximized(ObservableId)
```

<a id="sym-809647"></a>

## SSessionViewport::IsImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 689 · function

```
bool SSessionViewport::IsImmersive() const
```

AST · строки 689–701

```
691 Объявляет — TSharedPtr<SClusterSessionsView> PinnedOwningView = OwningView.Pin();
692 Объявляет — TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin();
693 Если (!PinnedOwningView.IsValid() || !PinnedObservable.IsValid())
695   Возвращает false
699 Объявляет — const FGuid ObservableId = PinnedObservable->GetId();
700 Возвращает PinnedOwningView->IsViewportImmersive(ObservableId)
```

<a id="sym-809648"></a>

## SSessionViewport::OnClicked_Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 703 · function

```
void SSessionViewport::OnClicked_Play()
```

AST · строки 703–709

```
705 Если (TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin())
707   Вызывает PinnedObservable->Play()
```

<a id="sym-809649"></a>

## SSessionViewport::OnClicked_Pause

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 711 · function

```
void SSessionViewport::OnClicked_Pause()
```

AST · строки 711–717

```
713 Если (TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin())
715   Вызывает PinnedObservable->Pause()
```

<a id="sym-809650"></a>

## SSessionViewport::OnClicked_Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 719 · function

```
void SSessionViewport::OnClicked_Stop()
```

AST · строки 719–725

```
721 Если (TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin())
723   Вызывает PinnedObservable->Stop()
```

<a id="sym-809651"></a>

## SSessionViewport::GetLayerVisibility_Throbber

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 727 · function

```
EVisibility SSessionViewport::GetLayerVisibility_Throbber() const
```

AST · строки 727–742

```
729 Объявляет — TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin();
730 Если (!PinnedObservable.IsValid())
732   Возвращает EVisibility::Hidden
735 Объявляет — const IClusterObservable::ESessionState SessionState = PinnedObservable->GetSessionState();
736 Если (SessionState == IClusterObservable::ESessionState::Transition)
738   Возвращает EVisibility::Visible
741 Возвращает EVisibility::Hidden
```

<a id="sym-809652"></a>

## SSessionViewport::GetLayerVisibility_Error

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.cpp, строка 744 · function

```
EVisibility SSessionViewport::GetLayerVisibility_Error() const
```

AST · строки 744–759

```
746 Объявляет — TSharedPtr<IClusterObservable> PinnedObservable = Observable.Pin();
747 Если (!PinnedObservable.IsValid())
749   Возвращает EVisibility::Visible
752 Объявляет — const IClusterObservable::ESessionState SessionState = PinnedObservable->GetSessionState();
753 Если (SessionState == IClusterObservable::ESessionState::Error)
755   Возвращает EVisibility::Visible
758 Возвращает EVisibility::Hidden
```

<a id="sym-809653"></a>

## UClusterObservableViewportToolbarContext::GetViewportWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 31 · function

```
TSharedPtr<SSessionViewport> UClusterObservableViewportToolbarContext::GetViewportWidget() const
```

Возвращает результат ViewportWidget.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает ViewportWidget.Pin()
```

<a id="sym-809654"></a>

## UClusterObservableViewportToolbarContext::SetViewportWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 37 · function

```
void UClusterObservableViewportToolbarContext::SetViewportWidget(const TSharedPtr<SSessionViewport> & InWidget)
```

Выполняет присваивание ViewportWidget из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в ViewportWidget значение InWidget
```

<a id="sym-809655"></a>

## SSessionViewport::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 60 · function

```
SSessionViewport::SLATE_BEGIN_ARGS(SSessionViewport)
```

AST · строки 60–61

```
61 Пустое тело функции.
```

<a id="sym-809656"></a>

## SSessionViewport::SLATE_END_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 62 · prototype

```
SSessionViewport::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-809657"></a>

## SSessionViewport::OnKeyDown

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 70 · prototype

```
FReply SSessionViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809614)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-809658"></a>

## SSessionViewport::SupportsKeyboardFocus

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 71 · prototype

```
bool SSessionViewport::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809615)

<a id="sym-809659"></a>

## SSessionViewport::CreateWidget_Toolbar

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 77 · prototype

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_Toolbar()
```

[Разбор связанной реализации](symbols-0810.md#sym-809616)

Комментарий исходника

```
Creates viewport toolbar widget
```

<a id="sym-809660"></a>

## SSessionViewport::CreateWidget_Media

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 80 · prototype

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_Media()
```

[Разбор связанной реализации](symbols-0810.md#sym-809620)

Комментарий исходника

```
Creates media output widget
```

<a id="sym-809661"></a>

## SSessionViewport::CreateWidget_Statusbar

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 83 · prototype

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_Statusbar()
```

[Разбор связанной реализации](symbols-0810.md#sym-809621)

Комментарий исходника

```
Creates information/status bar
```

<a id="sym-809662"></a>

## SSessionViewport::CreateWidget_ZoomControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 86 · prototype

```
TSharedRef<SWidget> SSessionViewport::CreateWidget_ZoomControl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809624)

Комментарий исходника

```
Creates zoom control widget
```

<a id="sym-809663"></a>

## SSessionViewport::BindCommands

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 91 · prototype

```
void SSessionViewport::BindCommands()
```

[Разбор связанной реализации](symbols-0810.md#sym-809641)

Комментарий исходника

```
Binds UI commands that this viewport handles
```

<a id="sym-809664"></a>

## SSessionViewport::CreateMenu_Title

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 94 · prototype

```
FToolMenuEntry SSessionViewport::CreateMenu_Title()
```

[Разбор связанной реализации](symbols-0810.md#sym-809627)

Комментарий исходника

```
Toolbar: Viewport title
```

<a id="sym-809665"></a>

## SSessionViewport::CreateMenu_SessionControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 97 · prototype

```
FToolMenuEntry SSessionViewport::CreateMenu_SessionControl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809628)

Комментарий исходника

```
Toolbar: Session control tools (play, stop, etc.)
```

<a id="sym-809666"></a>

## SSessionViewport::CreateMenu_ZoomControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 100 · prototype

```
FToolMenuEntry SSessionViewport::CreateMenu_ZoomControl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809632)

Комментарий исходника

```
Toolbar: Zoom control tools (Fit, 100%, etc.)
```

<a id="sym-809667"></a>

## SSessionViewport::CreateMenu_ViewportControl

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 103 · prototype

```
FToolMenuEntry SSessionViewport::CreateMenu_ViewportControl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809633)

Комментарий исходника

```
Toolbar: Viewport control tools (maximize, immerse)
```

<a id="sym-809668"></a>

## SSessionViewport::CreateSubMenu_ViewportMaximize

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 106 · prototype

```
FToolMenuEntry SSessionViewport::CreateSubMenu_ViewportMaximize()
```

[Разбор связанной реализации](symbols-0810.md#sym-809635)

Комментарий исходника

```
Toolbar: Maximize viewport button
```

<a id="sym-809669"></a>

## SSessionViewport::CreateMenu_ViewportClose

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 109 · prototype

```
FToolMenuEntry SSessionViewport::CreateMenu_ViewportClose()
```

[Разбор связанной реализации](symbols-0810.md#sym-809639)

Комментарий исходника

```
Toolbar: Close viewport button
```

<a id="sym-809670"></a>

## SSessionViewport::IsMaximized

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 114 · prototype

```
bool SSessionViewport::IsMaximized() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809646)

Комментарий исходника

```
Whether this viewport is maximized currently
```

<a id="sym-809671"></a>

## SSessionViewport::IsImmersive

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 117 · prototype

```
bool SSessionViewport::IsImmersive() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809647)

Комментарий исходника

```
Whether this viewport is in immersive mode currently
```

<a id="sym-809672"></a>

## SSessionViewport::OnClicked_Play

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 122 · prototype

```
void SSessionViewport::OnClicked_Play()
```

[Разбор связанной реализации](symbols-0810.md#sym-809648)

Комментарий исходника

```
Handles 'Play' button pressed
```

<a id="sym-809673"></a>

## SSessionViewport::OnClicked_Pause

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 125 · prototype

```
void SSessionViewport::OnClicked_Pause()
```

[Разбор связанной реализации](symbols-0810.md#sym-809649)

Комментарий исходника

```
Handles 'Pause' button pressed
```

<a id="sym-809674"></a>

## SSessionViewport::OnClicked_Stop

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 128 · prototype

```
void SSessionViewport::OnClicked_Stop()
```

[Разбор связанной реализации](symbols-0810.md#sym-809650)

Комментарий исходника

```
Handles 'Stop' button pressed
```

<a id="sym-809675"></a>

## SSessionViewport::GetLayerVisibility_Throbber

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 133 · prototype

```
EVisibility SSessionViewport::GetLayerVisibility_Throbber() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809651)

Комментарий исходника

```
Returns current visibility of the throbber layer
```

<a id="sym-809676"></a>

## SSessionViewport::GetLayerVisibility_Error

Plugins/Runtime/nDisplay/Source/DisplayClusterMonitorEditor/Private/Widgets/SSessionViewport.h, строка 136 · prototype

```
EVisibility SSessionViewport::GetLayerVisibility_Error() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809652)

Комментарий исходника

```
Returns current visibility of the error message layer
```

<a id="sym-809677"></a>

## UDisplayClusterMoviePipelineSettings::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineSettings.cpp, строка 12 · function

```
void UDisplayClusterMoviePipelineSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 12–33

```
14 Объявляет — static const FName PropName_Configuration = GET_MEMBER_NAME_CHECKED(UDisplayClusterMoviePipelineSettings, Configuration);
15 Объявляет — static const FName PropMemberName_RootActor = GET_MEMBER_NAME_CHECKED(FDisplayClusterMoviePipelineConfiguration, DCRootActor);
17 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == PropMemberName_RootActor && PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetFName() == PropName_Configuration)
22   Если (Configuration.DCRootActor.IsValid())
24     Записывает в Configuration.DCRootActorClass значение Configuration.DCRootActor->GetClass()
26   Иначе
28     Записывает в Configuration.DCRootActorClass значение nullptr
32 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-809678"></a>

## UDisplayClusterMoviePipelineSettings::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineSettings.cpp, строка 36 · function

```
ADisplayClusterRootActor * UDisplayClusterMoviePipelineSettings::GetRootActor(const UWorld * InWorld) const
```

AST · строки 36–91

```
38 Если (!InWorld)
40   Возвращает nullptr
43 Объявляет — const TSoftObjectPtr<ADisplayClusterRootActor>& RootActorRef = Configuration.DCRootActor;
44 Объявляет — const TSoftClassPtr<ADisplayClusterRootActor>& RootActorClassRef = Configuration.DCRootActorClass;
46 Объявляет — UClass* TargetClass = nullptr;
48 Если (RootActorRef.IsValid())
51   Если (RootActorRef->GetWorld() == InWorld)
53     Возвращает RootActorRef.Get()
57   Записывает в TargetClass значение RootActorRef->GetClass()
59 Иначе
59   Если (!RootActorClassRef.IsNull())
62     Записывает в TargetClass значение RootActorClassRef.LoadSynchronous()
66 Если (TargetClass)
68   Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor> RootActorIt : TActorRange<ADisplayClusterRootActor>(InWorld))
70     Если (RootActorIt.IsValid() && RootActorIt->IsA(TargetClass))
72       Возвращает RootActorIt.Get()
77   Возвращает nullptr
81 Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor> RootActorIt : TActorRange<ADisplayClusterRootActor>(InWorld))
83   Если (RootActorIt.IsValid())
85     Возвращает RootActorIt.Get()
90 Возвращает nullptr
```

<a id="sym-809679"></a>

## UDisplayClusterMoviePipelineSettings::GetViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineSettings.cpp, строка 93 · function

```
bool UDisplayClusterMoviePipelineSettings::GetViewports(const UWorld * InWorld,TArray<FString> & OutViewports,TArray<FIntPoint> & OutViewportResolutions) const
```

AST · строки 93–140

```
95 Вызывает OutViewports.Reset()
96 Вызывает OutViewportResolutions.Reset()
99 Объявляет — const bool bRenderAllViewports = Configuration.bRenderAllViewports || Configuration.AllowedViewportNamesList.IsEmpty();
101 Если (ADisplayClusterRootActor* RootActorPtr = GetRootActor(InWorld))
103   Если (const UDisplayClusterConfigurationData* InConfigurationData = RootActorPtr->GetConfigData())
105     Если (const UDisplayClusterConfigurationCluster* InClusterCfg = InConfigurationData->Cluster)
107       Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodeIt : InClusterCfg->Nodes)
109         Если (const UDisplayClusterConfigurationClusterNode* InConfigurationClusterNode = NodeIt.Value)
111           Объявляет — const FString& InClusterNodeId = NodeIt.Key;
112           Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& InConfigurationViewportIt : InConfigurationClusterNode->Viewports)
114             Если (const UDisplayClusterConfigurationViewport* InConfigurationViewport = InConfigurationViewportIt.Value)
116               Если (InConfigurationViewport->bAllowRendering)
118                 Объявляет — const FString& InViewportId = InConfigurationViewportIt.Key;
119                 Если (bRenderAllViewports || Configuration.AllowedViewportNamesList.Find(InViewportId) != INDEX_NONE)
121                   Вызывает OutViewports.Add(InViewportId)
123                   Если (Configuration.bUseViewportResolutions)
125                     Вызывает OutViewportResolutions.Add(InConfigurationViewportIt.Value->Region.ToRect().Size())
134       Возвращает OutViewports.Num() > 0
139 Возвращает false
```

<a id="sym-809680"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineSettings.cpp, строка 142 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,DisplayClusterMoviePipeline)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-809681"></a>

## UE::DisplayClusterMoviePipeline::GetClusterNodeInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.cpp, строка 16 · function

```
FClusterNodeInfo UE::DisplayClusterMoviePipeline::GetClusterNodeInfo(const TSharedRef<IDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport)
```

AST · строки 16–30

```
18 Объявляет — FClusterNodeInfo ClusterNodeInfo;
19 Записывает в ClusterNodeInfo.Id значение InViewport->GetClusterNodeId()
21 Если (const UDisplayClusterConfigurationData* CfgData = InViewport->GetConfiguration().GetConfigurationData())
23   Если (const UDisplayClusterConfigurationClusterNode* GetClusterNodeCfg = CfgData->GetNode(InViewport->GetClusterNodeId()))
25     Записывает в ClusterNodeInfo.Host значение GetClusterNodeCfg->Host
29 Возвращает ClusterNodeInfo
```

<a id="sym-809682"></a>

## UE::DisplayClusterMoviePipeline::GetStereoEyeNameImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.cpp, строка 39 · function

```
auto UE::DisplayClusterMoviePipeline::GetStereoEyeNameImpl(const int32 ContextNum,const bool bStereoRendering)
```

AST · строки 39–48

```
41 Если (bStereoRendering)
44   Возвращает !ContextNum ? TEXT("left") : TEXT("right")
47 Возвращает TEXT("")
```

<a id="sym-809683"></a>

## UE::DisplayClusterMoviePipeline::MakeUniqueCameraName

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.cpp, строка 58 · function

```
FString UE::DisplayClusterMoviePipeline::MakeUniqueCameraName(const FRenderSettings & InRenderSettings,const FClusterInfo & InClusterInfo,const TSharedRef<IDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,const int32 InContextNum)
```

AST · строки 58–89

```
66 Объявляет — FString OutCameraName;
67 Выбор ветви — switch (InClusterInfo.ClusterTopology)
69   Ветка EClusterTopology::PerNode
70     Записывает в OutCameraName значение FString::Printf(TEXT("%s_%s"), *InViewport->GetClusterNodeId(), *InViewport->GetBaseId())
71     Выходит из ближайшего цикла или switch — break;
73   Ветка EClusterTopology::PerViewport
74   Ветка EClusterTopology::None
75   Ветка default
76     Записывает в OutCameraName значение InViewport->GetBaseId()
77     Выходит из ближайшего цикла или switch — break;
80 Объявляет — const bool bStereoRendering = InViewport->GetContexts().Num() > 1;
81 Если (bStereoRendering)
84   Обновляет OutCameraName операцией += с TEXT("_")
85   Обновляет OutCameraName операцией += с GetStereoEyeNameImpl(InContextNum, bStereoRendering)
88 Возвращает OutCameraName
```

<a id="sym-809684"></a>

## UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.cpp, строка 96 · function

```
UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo(const FRenderSettings & InRenderSettings,const UE::DisplayClusterMoviePipeline::FClusterInfo & InClusterInfo,const TSharedRef<IDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,const int32 InContextNum)
```

Границы Ctags · строки 96–109

```
109 Пустое тело функции.
```

<a id="sym-809685"></a>

## UE::DisplayClusterMoviePipeline::FViewportCameraInfo::GetStereoEyeName

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.cpp, строка 111 · function

```
const FString UE::DisplayClusterMoviePipeline::FViewportCameraInfo::GetStereoEyeName() const
```

Возвращает результат UE::DisplayClusterMoviePipeline::GetStereoEyeNameImpl с аргументами ContextNum, bStereoRendering. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–114

```
113 Возвращает UE::DisplayClusterMoviePipeline::GetStereoEyeNameImpl(ContextNum, bStereoRendering)
```

<a id="sym-809686"></a>

## UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.h, строка 57 · prototype

```
UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809687"></a>

## UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.h, строка 60 · function

```
UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo(const FViewportCameraInfo & In)
```

AST · строки 60–66

```
61 Инициализирует — : ClusterInfo(In.ClusterInfo) , ClusterNodeInfo(In.ClusterNodeInfo) , CameraName(In.CameraName) , ViewportId(In.ViewportId) , ContextNum(In.ContextNum) , bStereoRendering(In.bStereoRendering)
66 Пустое тело функции.
```

<a id="sym-809688"></a>

## UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.h, строка 76 · prototype

```
UE::DisplayClusterMoviePipeline::FViewportCameraInfo::FViewportCameraInfo(const FRenderSettings & InRenderSettings,const FClusterInfo & InClusterInfo,const TSharedRef<IDisplayClusterViewport,ESPMode::ThreadSafe> & InViewport,const int32 InContextNum)
```

Комментарий исходника

```
Constructs a camera entry from an nDisplay viewport.

@param InRenderSettings  Render settings captured from the render pass node during Initialize().
@param InClusterInfo     Cluster-level info (ID, root actor name).
@param InViewport        nDisplay viewport to derive camera name, viewport ID, and cluster node from.
@param InContextNum      Stereo context index (0 = mono/left eye, 1 = right eye).
```

<a id="sym-809689"></a>

## UE::DisplayClusterMoviePipeline::FViewportCameraInfo::GetStereoEyeName

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.h, строка 83 · prototype

```
const FString UE::DisplayClusterMoviePipeline::FViewportCameraInfo::GetStereoEyeName() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809685)

Комментарий исходника

```
Return stereo eye name.
```

<a id="sym-809690"></a>

## UE::DisplayClusterMoviePipeline::FViewportCameraInfo::IsActive

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportCameraInfo.h, строка 86 · function

```
const bool UE::DisplayClusterMoviePipeline::FViewportCameraInfo::IsActive() const
```

AST · строки 86–89

```
88 Возвращает !CameraName.IsEmpty() && !ViewportId.IsEmpty()
```

<a id="sym-809691"></a>

## FDisplayClusterMoviePipelineViewportManager::FDisplayClusterMoviePipelineViewportManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.cpp, строка 24 · function

```
FDisplayClusterMoviePipelineViewportManager::FDisplayClusterMoviePipelineViewportManager(const FString & InClusterNodeId,ADisplayClusterRootActor * InRootActor)
```

AST · строки 24–35

```
25 Инициализирует — : ClusterNodeId(InClusterNodeId) , ViewportManagerRef(IDisplayClusterViewportManager::CreateViewportManager())
28 Вызывает check(InRootActor)
31 Вызывает ViewportManagerRef->GetConfiguration().SetExclusiveLockOnRootActors(true)
34 Вызывает ViewportManagerRef->GetConfiguration().SetRootActor(EDisplayClusterRootActorType::Any, InRootActor)
```

<a id="sym-809692"></a>

## FDisplayClusterMoviePipelineViewportManager::~FDisplayClusterMoviePipelineViewportManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.cpp, строка 37 · function

```
FDisplayClusterMoviePipelineViewportManager::~FDisplayClusterMoviePipelineViewportManager()
```

AST · строки 37–44

```
40 Вызывает ViewportManagerRef->GetConfiguration().SetExclusiveLockOnRootActors(false)
43 Вызывает ViewportManagerRef->Release()
```

<a id="sym-809693"></a>

## FDisplayClusterMoviePipelineViewportManager::ResolveRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.cpp, строка 46 · function

```
ADisplayClusterRootActor * FDisplayClusterMoviePipelineViewportManager::ResolveRootActor(UMovieSceneSequencePlayer * InSequencePlayer,const TSoftObjectPtr<ADisplayClusterRootActor> InRootActor,const TSoftClassPtr<ADisplayClusterRootActor> InRootActorClass)
```

AST · строки 46–165

```
49 Объявляет — UClass* TargetClass = nullptr;
50 Объявляет — FName TargetActorName;
51 Если (!InRootActor.IsNull())
53   Если (InRootActor.IsValid())
56     Записывает в TargetClass значение InRootActor->GetClass()
57     Записывает в TargetActorName значение InRootActor->GetFName()
59   Иначе
59     Если (!InRootActorClass.IsNull())
62       Записывает в TargetClass значение InRootActorClass.LoadSynchronous()
69 Объявляет — auto FindBestMatch = [&](ADisplayClusterRootActor* RootActor, ADisplayClusterRootActor*& InOutAnyClass, ADisplayClusterRootActor*& InOutTargetClass) -> ADisplayClusterRootActor* { if (!TargetClass) { // No override active — any DCRA is acceptable. return RootActor; } InOutAnyClass = InOutAnyClass ? InOutAnyClass : RootActor; if (RootActor->IsA(TargetClass)) { InOutTargetClass = InOutTargetClass ? InOutTargetClass : RootActor; // Exact match: class matches and either name is unspecified or also matches. if (TargetActorName.IsNone() || TargetActorName == RootActor->GetFName()) { return RootActor; } // No actor name, looking only for class if (TargetActorName.IsNone() && InOutTargetClass) { return InOutTargetClass; } } return nullptr; };
102 Объявляет — ADisplayClusterRootActor* Sequence_AnyRootActor = nullptr;
103 Объявляет — ADisplayClusterRootActor* Sequence_TargetClassRootActor = nullptr;
104 Если (InSequencePlayer)
107   Объявляет — const UMovieSceneSequence* Sequence = InSequencePlayer->GetSequence();
108   Если (const UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr)
111     Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
114       Перебор — for (const TWeakObjectPtr<UObject>& BoundObjectIt : InSequencePlayer->FindBoundObjects(Binding.GetObjectGuid(), MovieSceneSequenceID::Root))
117         Если (ADisplayClusterRootActor* RootActor = Cast<ADisplayClusterRootActor>(BoundObjectIt.Get()))
120           Если (ADisplayClusterRootActor* Result = FindBestMatch(RootActor, Sequence_AnyRootActor, Sequence_TargetClassRootActor))
122             Возвращает Result
132 Объявляет — ADisplayClusterRootActor* AnyRootActor = nullptr;
133 Объявляет — ADisplayClusterRootActor* TargetClassRootActor = nullptr;
134 Если (const UWorld* CurrentWorld = InSequencePlayer ? InSequencePlayer->GetWorld() : nullptr)
136   Перебор — for (const TWeakObjectPtr<ADisplayClusterRootActor> RootActorIt : TActorRange<ADisplayClusterRootActor>(CurrentWorld))
138     Если (ADisplayClusterRootActor* RootActor = RootActorIt.Get())
140       Если (ADisplayClusterRootActor* Result = FindBestMatch(RootActor, AnyRootActor, TargetClassRootActor))
142         Возвращает Result
149 Если (Sequence_TargetClassRootActor)
151   Возвращает Sequence_TargetClassRootActor
153 Иначе
153   Если (TargetClassRootActor)
155     Возвращает TargetClassRootActor
159 Если (Sequence_AnyRootActor)
161   Возвращает Sequence_AnyRootActor
164 Возвращает AnyRootActor
```

<a id="sym-809694"></a>

## FDisplayClusterMoviePipelineViewportManager::ResolveRootActor::__anon66d979bd0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.cpp, строка 72 · function

```
ADisplayClusterRootActor * FDisplayClusterMoviePipelineViewportManager::ResolveRootActor::__anon66d979bd0102(ADisplayClusterRootActor* RootActor, ADisplayClusterRootActor*& InOutAnyClass, ADisplayClusterRootActor*& InOutTargetClass)
```

Лямбда AST · строки 72–99

```
69 Захват лямбды — [&]
73 Если (!TargetClass)
76   Возвращает RootActor
79 Записывает в InOutAnyClass значение InOutAnyClass ? InOutAnyClass : RootActor
81 Если (RootActor->IsA(TargetClass))
83   Записывает в InOutTargetClass значение InOutTargetClass ? InOutTargetClass : RootActor
86   Если (TargetActorName.IsNone() || TargetActorName == RootActor->GetFName())
88     Возвращает RootActor
92   Если (TargetActorName.IsNone() && InOutTargetClass)
94     Возвращает InOutTargetClass
98 Возвращает nullptr
```

<a id="sym-809695"></a>

## FDisplayClusterMoviePipelineViewportManager::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.cpp, строка 167 · function

```
void FDisplayClusterMoviePipelineViewportManager::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,IDisplayClusterViewportProxy * InViewportProxy,const uint32 ContextNum,const FTextureRHIRef & InOutRTT) const
```

AST · строки 167–240

```
169 Если (!InViewportProxy || !InOutRTT.IsValid() || !InViewportProxy->GetContexts_RenderThread().IsValidIndex(ContextNum) || !InViewportProxy->GetProjectionPolicy_RenderThread() || !InViewportProxy->GetProjectionPolicy_RenderThread()->IsWarpBlendSupported_RenderThread(InViewportProxy))
174   Завершает вызов без значения
192 Объявляет — TArray<FRHITexture*> TempIn, TempOut;
193 Объявляет — TArray<FIntRect> TempInRects, TempOutRects;
194 Если (!InViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, TempIn, TempInRects) || !InViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::AdditionalTargetableResource, TempOut, TempOutRects) || !TempIn.IsValidIndex(ContextNum) || !TempInRects.IsValidIndex(ContextNum) || !TempOut.IsValidIndex(ContextNum) || !TempOutRects.IsValidIndex(ContextNum))
199   Завершает вызов без значения
202 Объявляет — const FIntRect& ViewportContentRect = InViewportProxy->GetContexts_RenderThread()[ContextNum].GetViewportContentRect();
203 Объявляет — FRHICopyTextureInfo CopyInfo;
204 Записывает в CopyInfo.Size значение FIntVector(ViewportContentRect.Size().X, ViewportContentRect.Size().Y, 1)
208 Записывает в CopyInfo.SourcePosition.X значение ViewportContentRect.Min.X
209 Записывает в CopyInfo.SourcePosition.Y значение ViewportContentRect.Min.Y
210 Записывает в CopyInfo.DestPosition.X значение TempInRects[ContextNum].Min.X
211 Записывает в CopyInfo.DestPosition.Y значение TempInRects[ContextNum].Min.Y
213 Вызывает TransitionAndCopyTexture(RHICmdList, InOutRTT, TempIn[ContextNum], CopyInfo)
219 Вызывает InViewportProxy->GetProjectionPolicy_RenderThread()->ApplyWarpBlend_RenderThread(RHICmdList, InViewportProxy)
227 Записывает в CopyInfo.SourcePosition.X значение TempOutRects[ContextNum].Min.X
228 Записывает в CopyInfo.SourcePosition.Y значение TempOutRects[ContextNum].Min.Y
229 Записывает в CopyInfo.DestPosition.X значение ViewportContentRect.Min.X
230 Записывает в CopyInfo.DestPosition.Y значение ViewportContentRect.Min.Y
232 Вызывает TransitionAndCopyTexture(RHICmdList, TempOut[ContextNum], InOutRTT, CopyInfo)
238 Вызывает RHICmdList.Transition(FRHITransitionInfo(InOutRTT, ERHIAccess::CopyDest, ERHIAccess::SRVGraphics))
```

<a id="sym-809696"></a>

## FDisplayClusterMoviePipelineViewportManager::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.cpp, строка 242 · function

```
bool FDisplayClusterMoviePipelineViewportManager::BeginNewFrame(const UE::DisplayClusterMoviePipeline::FRenderSettings & InRenderSettings,UWorld * InWorld,const uint32 * InFrameNumberOverride)
```

AST · строки 242–326

```
247 Записывает в RenderFrame значение FDisplayClusterRenderFrame()
249 Объявляет — ADisplayClusterRootActor* RootActor = ViewportManagerRef->GetConfiguration().GetRootActor(EDisplayClusterRootActorType::Scene);
250 Если (!RootActor)
252   Возвращает false
255 Объявляет — UWorld* CurrentWorld = InWorld ? InWorld : RootActor->GetWorld();
256 Если (!CurrentWorld)
258   Возвращает false
263 Если (RootActor->CurrentConfigData && RootActor->CurrentConfigData->bFollowLocalPlayerCamera)
265   Если (APlayerController* const CurPlayerController = CurrentWorld->GetFirstPlayerController())
267     Объявляет — APlayerCameraManager* const CurPlayerCameraManager = CurPlayerController->PlayerCameraManager;
268     Если (CurPlayerCameraManager)
270       Вызывает RootActor->SetActorLocationAndRotation(CurPlayerCameraManager->GetCameraLocation(), CurPlayerCameraManager->GetCameraRotation())
276 Объявляет — FDisplayClusterViewport_PreviewSettings NewPreviewSettings = RootActor->GetPreviewSettings(true);
277 Записывает в NewPreviewSettings.bPreviewEnable значение false
280 Вызывает ViewportManagerRef->GetConfiguration().SetPreviewSettings(NewPreviewSettings)
283 Вызывает ViewportManagerRef->GetConfiguration().SetRenderResolutionScale(InRenderSettings.RenderResolutionScale)
286 Вызывает ViewportManagerRef->GetConfiguration().SetExternalOverscan( InRenderSettings.ExternalOverscan.bActive, InRenderSettings.ExternalOverscan.Fraction.IsSet() ? &InRenderSettings.ExternalOverscan.Fraction.GetValue() : nullptr)
291 Если (ViewportManagerRef->GetConfiguration().UpdateConfigurationForClusterNode(InRenderSettings.RenderMode, CurrentWorld, ClusterNodeId, InFrameNumberOverride))
294   Перебор — for (TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : ViewportManagerRef->GetCurrentRenderFrameViewports())
296     Если (!ViewportIt.IsValid())
298       Переходит к следующей итерации — continue;
301     Объявляет — FDisplayClusterViewport_RenderSettings InOutSettings = ViewportIt->GetRenderSettings();
304     Записывает в InOutSettings.bWarpBlendRenderAlphaChannel значение true
306     Если (InRenderSettings.WarpBlendMode == EDisplayClusterMoviePipelineWarpBlendMode::None)
309       Записывает в InOutSettings.bSkipRendering значение true
313     Вызывает ViewportIt->SetRenderSettings(InOutSettings)
316   Если (ViewportManagerRef->BeginNewFrame(nullptr, RenderFrame))
318     Вызывает ViewportManagerRef->InitializeNewFrame()
319     Вызывает ViewportManagerRef->FinalizeNewFrame()
321     Возвращает true
325 Возвращает false
```

<a id="sym-809697"></a>

## FDisplayClusterMoviePipelineViewportManager::FDisplayClusterMoviePipelineViewportManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.h, строка 24 · prototype

```
FDisplayClusterMoviePipelineViewportManager::FDisplayClusterMoviePipelineViewportManager(const FString & InClusterNodeId,ADisplayClusterRootActor * InRootActor)
```

[Разбор связанной реализации](symbols-0810.md#sym-809691)

Комментарий исходника

```
Creates a viewport manager for the given cluster node and binds it to InRootActor.

@param InClusterNodeId The cluster node this instance is responsible for rendering.
@param InRootActor     The DCRA that owns the cluster configuration.
```

<a id="sym-809698"></a>

## FDisplayClusterMoviePipelineViewportManager::~FDisplayClusterMoviePipelineViewportManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.h, строка 27 · prototype

```
FDisplayClusterMoviePipelineViewportManager::~FDisplayClusterMoviePipelineViewportManager()
```

[Разбор связанной реализации](symbols-0810.md#sym-809692)

Комментарий исходника

```
Releases the viewport manager.
```

<a id="sym-809699"></a>

## FDisplayClusterMoviePipelineViewportManager::BeginNewFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.h, строка 36 · prototype

```
bool FDisplayClusterMoviePipelineViewportManager::BeginNewFrame(const UE::DisplayClusterMoviePipeline::FRenderSettings & InRenderSettings,UWorld * InWorld=nullptr,const uint32 * InFrameNumberOverride=nullptr)
```

[Разбор связанной реализации](symbols-0810.md#sym-809696)

Комментарий исходника

```
Updates viewport configuration and builds the render frame for this cluster node.

@param InWorld               World to use for rendering. If null, uses the world from the root actor.
@param InFrameNumberOverride Optional frame number override passed to the viewport configuration update.
@return True if the render frame was built successfully; false if the root actor or world is unavailable.
```

<a id="sym-809700"></a>

## FDisplayClusterMoviePipelineViewportManager::ResolveRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.h, строка 58 · prototype

```
ADisplayClusterRootActor * FDisplayClusterMoviePipelineViewportManager::ResolveRootActor(class UMovieSceneSequencePlayer * InSequencePlayer,const TSoftObjectPtr<ADisplayClusterRootActor> InRootActor,const TSoftClassPtr<ADisplayClusterRootActor> InRootActorClass)
```

[Разбор связанной реализации](symbols-0810.md#sym-809693)

Комментарий исходника

```
Resolves the ADisplayClusterRootActor to render, respecting the provided override references.

Search order:
  1. Sequence bindings — preferred because the sequence explicitly owns the actor.
  2. World actor list — fallback when the actor is in the world but not bound in the sequence.

Within each source, the match priority is:
  a. Exact name + class match
  b. Class match only
  c. Any DCRA

@param InSequencePlayer      Sequence player used to access the sequence bindings and the world.
@param InRootActor           Soft reference to a specific actor to prefer; use a null soft pointer to skip.
@param InRootActorClass      Soft reference to a subclass to prefer when no exact actor match is found; use a null soft pointer to skip.
@return                      The best-matching DCRA, or nullptr if none could be found.
```

<a id="sym-809701"></a>

## FDisplayClusterMoviePipelineViewportManager::ApplyWarpBlend_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportManager.h, строка 76 · prototype

```
void FDisplayClusterMoviePipelineViewportManager::ApplyWarpBlend_RenderThread(FRHICommandListImmediate & RHICmdList,class IDisplayClusterViewportProxy * InViewportProxy,const uint32 ContextNum,const FTextureRHIRef & InOutRTT) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809695)

Комментарий исходника

```
Apply viewport WarpBlend to the InOutRTT

nDisplay WarpBlend PP does :
RTT > copy > TempIn > WarpShader > TempOut > copy back > RTT + Transition for MRP

RTT     = InOutRTT
TempIn  = EDisplayClusterViewportResourceType::InputShaderResource
TempOut = EDisplayClusterViewportResourceType::AdditionalTargetableResource

Note: After the final copy-back, the RTT must be in the state OnRenderTargetReady_RenderThread expects
```

<a id="sym-809702"></a>

## UE::DisplayCluster::MoviePipelineViewportPass::DisplayClusterWarpBlendImpl_RenderThread

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 23 · function

```
void UE::DisplayCluster::MoviePipelineViewportPass::DisplayClusterWarpBlendImpl_RenderThread(FRHICommandListImmediate & RHICmdList,const FTextureRHIRef & RenderTargetRHI,IDisplayClusterViewportManagerProxy * InViewportManagerProxy,const FString & InViewportId,const FIntPoint & OffsetMin,const FIntPoint & OffsetMax)
```

AST · строки 23–81

```
25 Вызывает check(InViewportManagerProxy)
26 Вызывает check(RenderTargetRHI.IsValid())
28 Если (InViewportManagerProxy)
30   Если (IDisplayClusterViewportProxy* InViewportProxy = InViewportManagerProxy->FindViewport_RenderThread(InViewportId))
32     Объявляет — const TSharedPtr<IDisplayClusterProjectionPolicy, ESPMode::ThreadSafe>& InPolicy = InViewportProxy->GetProjectionPolicy_RenderThread();
33     Если (InPolicy.IsValid() && InPolicy->IsWarpBlendSupported_RenderThread(InViewportProxy))
35       Объявляет — TArray<FRHITexture*> WarpInputTextures, WarpOutputTextures;
36       Объявляет — TArray<FIntRect> WarpInputRects, WarpOutputRects;
38       Если (InViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::InputShaderResource, WarpInputTextures, WarpInputRects))
40         Если (InViewportProxy->GetResourcesWithRects_RenderThread(EDisplayClusterViewportResourceType::AdditionalTargetableResource, WarpOutputTextures, WarpOutputRects))
42           Объявляет — const FIntRect RTTRect(FIntPoint(0, 0), RenderTargetRHI->GetSizeXY());
43           Объявляет — const FIntRect WarpInputRect = WarpInputRects[0];
44           Объявляет — const FIntRect WarpOutpuRect = WarpOutputRects[0];
46           Объявляет — FRHICopyTextureInfo CopyInfo;
47           Записывает в CopyInfo.Size значение FIntVector( RTTRect.Width() - OffsetMin.X - OffsetMax.X, RTTRect.Height() - OffsetMin.Y - OffsetMax.Y, 1)
53           Записывает в CopyInfo.SourcePosition.X значение RTTRect.Min.X + OffsetMin.X
54           Записывает в CopyInfo.SourcePosition.Y значение RTTRect.Min.Y + OffsetMin.Y
55           Записывает в CopyInfo.DestPosition.X значение WarpInputRect.Min.X
56           Записывает в CopyInfo.DestPosition.Y значение WarpInputRect.Min.Y
58           Вызывает TransitionAndCopyTexture(RHICmdList, RenderTargetRHI, WarpInputTextures[0], CopyInfo)
62           Вызывает InPolicy->ApplyWarpBlend_RenderThread(RHICmdList, InViewportProxy)
66           Записывает в CopyInfo.SourcePosition.X значение WarpOutpuRect.Min.X
67           Записывает в CopyInfo.SourcePosition.Y значение WarpOutpuRect.Min.Y
68           Записывает в CopyInfo.DestPosition.X значение RTTRect.Min.X + OffsetMin.X
69           Записывает в CopyInfo.DestPosition.Y значение RTTRect.Min.Y + OffsetMin.Y
71           Вызывает TransitionAndCopyTexture(RHICmdList, WarpOutputTextures[0], RenderTargetRHI, CopyInfo)
75           Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
```

<a id="sym-809703"></a>

## UDisplayClusterMoviePipelineViewportPassBase::UDisplayClusterMoviePipelineViewportPassBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 88 · function

```
UDisplayClusterMoviePipelineViewportPassBase::UDisplayClusterMoviePipelineViewportPassBase(const FString & InRenderPassName)
```

AST · строки 88–95

```
89 Инициализирует — : UMoviePipelineDeferredPassBase() , RenderPassName(InRenderPassName)
92 Записывает в PassIdentifier значение FMoviePipelinePassIdentifier(RenderPassName)
94 Записывает в bAllowCameraAspectRatio значение false
```

<a id="sym-809704"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 97 · function

```
ADisplayClusterRootActor * UDisplayClusterMoviePipelineViewportPassBase::GetRootActor() const
```

Возвращает результат RootActorWeakPtr.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает RootActorWeakPtr.Get()
```

<a id="sym-809705"></a>

## UDisplayClusterMoviePipelineViewportPassBase::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 102 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 102–110

```
104 Если (InitializeDisplayCluster())
106   Вызывает check(GetRootActor())
109 Вызывает Super::SetupImpl(InPassInitSettings)
```

<a id="sym-809706"></a>

## UDisplayClusterMoviePipelineViewportPassBase::TeardownImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 112 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::TeardownImpl()
```

AST · строки 112–117

```
114 Вызывает ReleaseDisplayCluster()
116 Вызывает Super::TeardownImpl()
```

<a id="sym-809707"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetOverscannedResolutionForCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 119 · function

```
FIntPoint UDisplayClusterMoviePipelineViewportPassBase::GetOverscannedResolutionForCamera(const int32 InCameraIndex) const
```

AST · строки 119–132

```
121 Если (DisplayClusterViewportSizes.IsValidIndex(InCameraIndex))
123   Возвращает DisplayClusterViewportSizes[InCameraIndex]
127 Объявляет — UMoviePipelinePrimaryConfig* PrimaryConfig = GetPipeline()->GetPipelinePrimaryConfig();
128 Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
129 Объявляет — const FIntPoint OutputResolution = UMoviePipelineBlueprintLibrary::GetOverscannedResolution(PrimaryConfig, CurrentShot);
131 Возвращает OutputResolution
```

<a id="sym-809708"></a>

## UDisplayClusterMoviePipelineViewportPassBase::UpdateTelemetry

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 134 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

Выполняет присваивание InTelemetry->bUsesNDisplay из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–137

```
136 Записывает в InTelemetry->bUsesNDisplay значение true
```

<a id="sym-809709"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 140 · function

```
UE::MoviePipeline::FImagePassCameraViewData UDisplayClusterMoviePipelineViewportPassBase::GetCameraInfo(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload) const
```

AST · строки 140–165

```
142 Объявляет — UE::MoviePipeline::FImagePassCameraViewData OutCameraData;
145 Записывает в OutCameraData.ViewActor значение GetWorld()->GetFirstPlayerController()->GetViewTarget()
147 Объявляет — const int32 InViewportIndex = InOutSampleState.OutputState.CameraIndex;
148 Объявляет — FString ViewportId;
149 Если (GetViewportId(InViewportIndex, ViewportId))
151   Если (DCViews.Contains(InViewportIndex) && DCPrevViews.Contains(InViewportIndex))
154     Записывает в OutCameraData.bUseCustomProjectionMatrix значение true
155     Записывает в OutCameraData.CustomProjectionMatrix значение DCViews[InViewportIndex].ProjectionMatrix
157     Записывает в OutCameraData.ViewInfo.Location значение DCViews[InViewportIndex].ViewLocation
158     Записывает в OutCameraData.ViewInfo.Rotation значение DCViews[InViewportIndex].ViewRotation
160     Записывает в OutCameraData.ViewInfo.PreviousViewTransform значение FTransform(DCPrevViews[InViewportIndex].ViewRotation, DCPrevViews[InViewportIndex].ViewLocation)
164 Возвращает OutCameraData
```

<a id="sym-809710"></a>

## UDisplayClusterMoviePipelineViewportPassBase::BlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 167 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::BlendPostProcessSettings(FSceneView * InView,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 167–211

```
169 Объявляет — const int32 InViewportIndex = InOutSampleState.OutputState.CameraIndex;
170 Объявляет — FString ViewportId;
171 Если (GetViewportId(InViewportIndex, ViewportId))
173   Если (DCViews.Contains(InViewportIndex) && DCPrevViews.Contains(InViewportIndex))
176     Объявляет — FVector ViewLocation = DCViews[InViewportIndex].ViewLocation;
178     Перебор — for (IInterface_PostProcessVolume& PPVolume : GetWorld()->GetPostProcessVolumeIterator())
180       Объявляет — const FPostProcessVolumeProperties VolumeProperties = PPVolume.GetProperties();
183       Если (!VolumeProperties.bIsEnabled)
185         Переходит к следующей итерации — continue;
188       Объявляет — float LocalWeight = FMath::Clamp(VolumeProperties.BlendWeight, 0.0f, 1.0f);
190       Если (!VolumeProperties.bIsUnbound)
192         Объявляет — float DistanceToPoint = 0.0f;
193         Вызывает PPVolume.EncompassesPoint(ViewLocation, 0.0f, &DistanceToPoint)
195         Если (DistanceToPoint >= 0 && DistanceToPoint < VolumeProperties.BlendRadius)
197           Обновляет LocalWeight операцией *= с FMath::Clamp(1.0f - DistanceToPoint / VolumeProperties.BlendRadius, 0.0f, 1.0f)
199         Иначе
201           Записывает в LocalWeight значение 0.0f
205       Вызывает InView->OverridePostProcessSettings(*VolumeProperties.Settings, LocalWeight)
```

<a id="sym-809711"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetNumCamerasToRender

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 213 · function

```
int32 UDisplayClusterMoviePipelineViewportPassBase::GetNumCamerasToRender() const
```

Возвращает результат DisplayClusterViewports.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–217

```
216 Возвращает DisplayClusterViewports.Num()
```

<a id="sym-809712"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraIndexForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 219 · function

```
int32 UDisplayClusterMoviePipelineViewportPassBase::GetCameraIndexForRenderPass(const int32 InCameraIndex) const
```

AST · строки 219–223

```
222 Возвращает InCameraIndex
```

<a id="sym-809713"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraName

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 225 · function

```
FString UDisplayClusterMoviePipelineViewportPassBase::GetCameraName(const int32 InCameraIndex) const
```

AST · строки 225–228

```
227 Возвращает DisplayClusterViewports.IsValidIndex(InCameraIndex) ? DisplayClusterViewports[InCameraIndex] : TEXT("UndefinedCameraName")
```

<a id="sym-809714"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraNameOverride

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 230 · function

```
FString UDisplayClusterMoviePipelineViewportPassBase::GetCameraNameOverride(const int32 InCameraIndex) const
```

AST · строки 230–233

```
232 Возвращает DisplayClusterViewports.IsValidIndex(InCameraIndex) ? DisplayClusterViewports[InCameraIndex] : TEXT("")
```

<a id="sym-809715"></a>

## UDisplayClusterMoviePipelineViewportPassBase::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 235 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::ModifyProjectionMatrixForTiling(const FMoviePipelineRenderPassMetrics & InSampleState,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

AST · строки 235–283

```
237 Объявляет — const FMatrix InProjectionMatrix(InOutProjectionMatrix);
238 Вызывает Super::ModifyProjectionMatrixForTiling(InSampleState, bInOrthographic, InOutProjectionMatrix, OutDoFSensorScale)
241 Если (!bInOrthographic)
243   Объявляет — const FIntPoint TileCounts = InSampleState.TileCounts;
244   Объявляет — const FIntPoint TileSize = InSampleState.TileSize;
246   Объявляет — const double TileLeft = InSampleState.OverlappedOffset.X;
247   Объявляет — const double TileRight = TileLeft + TileSize.X + InSampleState.OverlappedPad.X * 2;
249   Объявляет — const double TileTop = InSampleState.OverlappedOffset.Y;
250   Объявляет — const double TileBottom = TileTop + TileSize.Y + InSampleState.OverlappedPad.Y * 2;
252   Объявляет — const double Width = TileSize.X * TileCounts.X;
253   Объявляет — const double Height = TileSize.Y * TileCounts.Y;
255   Объявляет — const float ZNear = GNearClippingPlane;
258   Объявляет — const double FOVWidth = (2.f * ZNear) / InProjectionMatrix.M[0][0];
259   Объявляет — const double FOVHeight = (2.f * ZNear) / InProjectionMatrix.M[1][1];
260   Объявляет — const double FOVOffsetX = InProjectionMatrix.M[2][0] * FOVWidth;
261   Объявляет — const double FOVOffsetY = InProjectionMatrix.M[2][1] * FOVHeight;
263   Объявляет — const double FOVLeft = -(FOVOffsetX + FOVWidth) / 2.;
264   Объявляет — const double FOVRight = -FOVOffsetX - FOVLeft;
265   Объявляет — const double FOVBottom = -(FOVOffsetY + FOVHeight) / 2.;
266   Объявляет — const double FOVTop = -(FOVOffsetY + FOVBottom);
268   Объявляет — const FVector2D UnscaledFOV(FOVRight - FOVLeft, FOVBottom - FOVTop);
269   Объявляет — const FVector2D FOVCenter(FOVLeft + UnscaledFOV.X * 0.5, FOVTop + UnscaledFOV.Y * 0.5);
272   Объявляет — const FVector2D OverscanFOV(UnscaledFOV * (1.0f + InSampleState.OverscanPercentage));
273   Объявляет — const FVector2D FOVMin(FOVCenter.X - OverscanFOV.X * .5, FOVCenter.Y - OverscanFOV.Y * .5);
276   Объявляет — const double TileFOVLeft = FOVMin.X + OverscanFOV.X * TileLeft / Width;
277   Объявляет — const double TileFOVRight = FOVMin.X + OverscanFOV.X* TileRight / Width;
278   Объявляет — const double TileFOVTop = FOVMin.Y + OverscanFOV.Y * TileTop / Height;
279   Объявляет — const double TileFOVBottom = FOVMin.Y + OverscanFOV.Y * TileBottom / Height;
281   Записывает в InOutProjectionMatrix значение IDisplayClusterViewport::MakeProjectionMatrix(TileFOVLeft, TileFOVRight, TileFOVTop, TileFOVBottom, ZNear, ZNear)
```

<a id="sym-809716"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetSceneViewForSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 285 · function

```
FSceneView * UDisplayClusterMoviePipelineViewportPassBase::GetSceneViewForSampleState(FSceneViewFamily * ViewFamily,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

AST · строки 285–345

```
287 Объявляет — IDisplayClusterViewport* DCViewport = nullptr;
289 Объявляет — const int32 InViewportIndex = InOutSampleState.OutputState.CameraIndex;
290 Объявляет — FString ViewportId;
292 Объявляет — ADisplayClusterRootActor* DCRootActor = GetRootActor();
293 Если (DCRootActor && GetViewportId(InViewportIndex, ViewportId))
295   Объявляет — UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()];
296   Объявляет — UMoviePipelineHighResSetting* HighResSettings = GetPipeline()->FindOrAddSettingForShot<UMoviePipelineHighResSetting>(CurrentShot);
298   Записывает в bFrameWarpBlend значение bEnabledWarpBlend
299   Если (HighResSettings->TileCount > 1 && bFrameWarpBlend)
302     Записывает в bFrameWarpBlend значение false
303     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "DCRA WarpBlend isn't supported when using tiling! (Viewport '%ls')", *ViewportId)
306   Объявляет — FIntPoint OffsetMin = FIntPoint::ZeroValue;
307   Объявляет — FIntPoint OffsetMax = FIntPoint::ZeroValue;
308   Вызывает GetViewportCutOffset(InOutSampleState, OffsetMin, OffsetMax)
310   Объявляет — const FIntPoint FullDestSize(InOutSampleState.TileSize.X, InOutSampleState.TileSize.Y);
311   Объявляет — const FIntPoint DestSize = FullDestSize - OffsetMin - OffsetMax;
313   Объявляет — FDisplayClusterViewInfo NewView;
314   Записывает в DCViewport значение GetAndCalculateDisplayClusterViewport(InOutSampleState, *ViewportId, DestSize, 0, NewView)
315   Если (DCViewport)
318     Если (!DCViews.Contains(InViewportIndex))
320       Вызывает DCViews.Emplace(InViewportIndex, NewView)
323     Вызывает DCPrevViews.Emplace(InViewportIndex, DCViews[InViewportIndex])
324     Вызывает DCViews.Emplace(InViewportIndex, NewView)
326   Иначе
328     Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "DCRA render failed for viewport '%ls')", *ViewportId)
331 Иначе
333   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "DCRA render failed: undefined viewport index, skipped")
336 Объявляет — FSceneView* SceneView = Super::GetSceneViewForSampleState(ViewFamily, InOutSampleState, OptPayload);
338 Если (DCViewport && SceneView)
340   Объявляет — const uint32 ContextNum = 0;
341   Вызывает DCViewport->SetupSceneView(ContextNum, GetWorld(), *ViewFamily, *SceneView)
344 Возвращает SceneView
```

<a id="sym-809717"></a>

## UDisplayClusterMoviePipelineViewportPassBase::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 347 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::PostRendererSubmission(const FMoviePipelineRenderPassMetrics & InSampleState,const FMoviePipelinePassIdentifier InPassIdentifier,const int32 InSortingOrder,FCanvas & InCanvas)
```

AST · строки 347–384

```
349 Если (bFrameWarpBlend)
351   Объявляет — const int32 InViewportIndex = InSampleState.OutputState.CameraIndex;
352   Объявляет — FString ViewportId;
354   Объявляет — ADisplayClusterRootActor* DCRootActor = GetRootActor();
355   Если (DCRootActor && GetViewportId(InViewportIndex, ViewportId))
357     Если (FRenderTarget* RenderTarget = InCanvas.GetRenderTarget())
359       Если (IDisplayClusterViewportManager* ViewportManager = DCRootActor->GetViewportManager())
361         Объявляет — FIntPoint OffsetMin = FIntPoint::ZeroValue;
362         Объявляет — FIntPoint OffsetMax = FIntPoint::ZeroValue;
363         Вызывает GetViewportCutOffset(InSampleState, OffsetMin, OffsetMax)
365         Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterMoviePipelineWarp)([ RenderTarget, ViewportManagerProxy = ViewportManager->GetProxy(), InViewportId = ViewportId, OffsetMin, OffsetMax](FRHICommandListImmediate& RHICmdList) mutable { FTextureRHIRef RenderTargetRHIRef = RenderTarget->GetRenderTargetTexture(); if (RenderTargetRHIRef.IsValid()) { DisplayClusterWarpBlendImpl_RenderThread(RHICmdList, RenderTargetRHIRef, ViewportManagerProxy, InViewportId, OffsetMin, OffsetMax); } })
383 Вызывает Super::PostRendererSubmission(InSampleState, InPassIdentifier, InSortingOrder, InCanvas)
```

<a id="sym-809718"></a>

## UDisplayClusterMoviePipelineViewportPassBase::PostRendererSubmission::__anondfcac8b90102

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 370 · function

```
UDisplayClusterMoviePipelineViewportPassBase::PostRendererSubmission::__anondfcac8b90102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 370–376

```
365 Захват лямбды — [ RenderTarget, ViewportManagerProxy = ViewportManager->GetProxy(), InViewportId = ViewportId, OffsetMin, OffsetMax]
371 Объявляет — FTextureRHIRef RenderTargetRHIRef = RenderTarget->GetRenderTargetTexture();
372 Если (RenderTargetRHIRef.IsValid())
374   Вызывает DisplayClusterWarpBlendImpl_RenderThread(RHICmdList, RenderTargetRHIRef, ViewportManagerProxy, InViewportId, OffsetMin, OffsetMax)
```

<a id="sym-809719"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetViewportCutOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 386 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::GetViewportCutOffset(const FMoviePipelineRenderPassMetrics & InSampleState,FIntPoint & OutOffsetMin,FIntPoint & OutOffsetMax) const
```

AST · строки 386–431

```
389 Записывает в OutOffsetMin значение FIntPoint::ZeroValue
390 Записывает в OutOffsetMax значение FIntPoint::ZeroValue
392 Объявляет — APlayerCameraManager* PlayerCameraManager = GetWorld()->GetFirstPlayerController()->PlayerCameraManager;
393 Если (PlayerCameraManager && PlayerCameraManager->GetCameraCacheView().bConstrainAspectRatio)
395   Объявляет — const FMinimalViewInfo CameraCache = PlayerCameraManager->GetCameraCacheView();
398   Объявляет — FIntPoint FullOutputSize = UMoviePipelineBlueprintLibrary::GetOverscannedResolution(GetPipeline()->GetPipelinePrimaryConfig(), GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()]);
400   Объявляет — float OutputSizeAspectRatio = FullOutputSize.X / (float)FullOutputSize.Y;
401   Объявляет — const FIntPoint ConstrainedFullSize = CameraCache.AspectRatio > OutputSizeAspectRatio ? FIntPoint(FullOutputSize.X, FMath::RoundToInt((double)FullOutputSize.X / (double)CameraCache.AspectRatio)) : FIntPoint(FMath::RoundToInt(CameraCache.AspectRatio * FullOutputSize.Y), FullOutputSize.Y);
405   Объявляет — const FIntPoint TileViewMin = InSampleState.OverlappedOffset;
406   Объявляет — const FIntPoint TileViewMax = TileViewMin + InSampleState.BackbufferSize;
409   Объявляет — FIntPoint ConstrainedViewMin = (FullOutputSize - ConstrainedFullSize) / 2;
410   Объявляет — FIntPoint ConstrainedViewMax = ConstrainedViewMin + ConstrainedFullSize;
411   Записывает в ConstrainedViewMin значение FIntPoint(FMath::Clamp(ConstrainedViewMin.X, TileViewMin.X, TileViewMax.X), FMath::Clamp(ConstrainedViewMin.Y, TileViewMin.Y, TileViewMax.Y))
413   Записывает в ConstrainedViewMax значение FIntPoint(FMath::Clamp(ConstrainedViewMax.X, TileViewMin.X, TileViewMax.X), FMath::Clamp(ConstrainedViewMax.Y, TileViewMin.Y, TileViewMax.Y))
417   Записывает в OutOffsetMin значение ConstrainedViewMin - TileViewMin
418   Записывает в OutOffsetMax значение TileViewMax - ConstrainedViewMax
421   Объявляет — const float BorderRatio = FMath::Clamp((InSampleState.OverscanPercentage / (1.0f + InSampleState.OverscanPercentage)) / 2.0f, 0.0f, 0.5f);
422   Объявляет — const FIntPoint InnerSize = FullOutputSize - OutOffsetMin - OutOffsetMax;
423   Объявляет — const int32 OverscanBorderWidth = FMath::RoundToInt(InnerSize.X* BorderRatio);
424   Объявляет — const int32 OverscanBorderHeight = FMath::RoundToInt(InnerSize.Y * BorderRatio);
426   Обновляет OutOffsetMin.X операцией += с OverscanBorderWidth
427   Обновляет OutOffsetMin.Y операцией += с OverscanBorderHeight
428   Обновляет OutOffsetMax.X операцией += с OverscanBorderWidth
429   Обновляет OutOffsetMax.Y операцией += с OverscanBorderHeight
```

<a id="sym-809720"></a>

## UDisplayClusterMoviePipelineViewportPassBase::ReleaseDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 433 · function

```
void UDisplayClusterMoviePipelineViewportPassBase::ReleaseDisplayCluster()
```

AST · строки 433–457

```
435 Объявляет — ADisplayClusterRootActor* DCRootActor = GetRootActor();
436 Если (DCRootActor)
438   Если (IDisplayClusterViewportManager* ViewportManager = DCRootActor->GetViewportManager())
441     Вызывает ViewportManager->GetConfiguration().SetExclusiveLockOnRootActors(false)
446   Вызывает DCRootActor->RemoveViewportManager()
450 Вызывает RootActorWeakPtr.Reset()
452 Записывает в bFrameWarpBlend значение false
454 Вызывает DisplayClusterViewports.Empty()
455 Вызывает DCViews.Empty()
456 Вызывает DCPrevViews.Empty()
```

<a id="sym-809721"></a>

## UDisplayClusterMoviePipelineViewportPassBase::InitializeDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 459 · function

```
bool UDisplayClusterMoviePipelineViewportPassBase::InitializeDisplayCluster()
```

AST · строки 459–513

```
461 Вызывает check(IsInGameThread())
463 Вызывает ReleaseDisplayCluster()
465 Объявляет — UWorld* CurrentWorld = GetWorld();
466 Если (CurrentWorld == nullptr)
468   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to find current world for nDisplay render")
470   Возвращает false
473 Если (UMoviePipelineExecutorShot* CurrentShot = GetPipeline()->GetActiveShotList()[GetPipeline()->GetCurrentShotIndex()])
475   Если (UDisplayClusterMoviePipelineSettings* DCMoviePipelineSettings = GetPipeline()->FindOrAddSettingForShot<UDisplayClusterMoviePipelineSettings>(CurrentShot))
477     Объявляет — ADisplayClusterRootActor* DCRootActor = DCMoviePipelineSettings->GetRootActor(CurrentWorld);
478     Если (DCRootActor == nullptr)
480       Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to find nDisplay RootActor")
482       Возвращает false
485     Если (!DCMoviePipelineSettings->GetViewports(CurrentWorld, DisplayClusterViewports, DisplayClusterViewportSizes))
487       Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to find nDisplay viewports")
489       Возвращает false
492     Если (IDisplayClusterViewportManager* ViewportManager = DCRootActor->GetOrCreateViewportManager())
495       Вызывает ViewportManager->GetConfiguration().SetExclusiveLockOnRootActors(true)
498       Если (ViewportManager->GetConfiguration().UpdateConfigurationForViewportsList(EDisplayClusterRenderFrameMode::MRQ_Mono, GetWorld(), DisplayClusterViewports))
501         Записывает в RootActorWeakPtr значение DCRootActor
503         Возвращает true
509 Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Failed to initialize nDisplay render")
510 Вызывает ReleaseDisplayCluster()
512 Возвращает false
```

<a id="sym-809722"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetViewportId

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 515 · function

```
bool UDisplayClusterMoviePipelineViewportPassBase::GetViewportId(int32 InViewportIndex,FString & OutViewportId) const
```

AST · строки 515–526

```
517 Объявляет — ADisplayClusterRootActor* DCRootActor = GetRootActor();
518 Если (DCRootActor && InViewportIndex >= 0 && InViewportIndex < DisplayClusterViewports.Num())
520   Записывает в OutViewportId значение DisplayClusterViewports[InViewportIndex]
522   Возвращает true
525 Возвращает false
```

<a id="sym-809723"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetAndCalculateDisplayClusterViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 528 · function

```
IDisplayClusterViewport * UDisplayClusterMoviePipelineViewportPassBase::GetAndCalculateDisplayClusterViewport(const FMoviePipelineRenderPassMetrics & InSampleState,const FString & InViewportId,const FIntPoint & InDestSize,const uint32 InContextNum,FDisplayClusterViewInfo & OutView)
```

AST · строки 528–612

```
530 Объявляет — ADisplayClusterRootActor* DCRootActor = GetRootActor();
531 Вызывает check(DCRootActor)
533 Объявляет — UWorld* CurrentWorld = GetWorld();
534 Вызывает check(CurrentWorld)
536 Объявляет — UGameViewportClient* GameViewportClient = CurrentWorld->GetGameViewport();
537 Вызывает check(GameViewportClient)
539 Объявляет — IDisplayClusterViewportManager* ViewportManager = DCRootActor->GetViewportManager();
540 Вызывает check(ViewportManager)
542 Если (IDisplayClusterViewport* DCViewport = ViewportManager->FindViewport(InViewportId))
545   Объявляет — const FString CameraId = DCViewport->GetRenderSettings().CameraId;
549   Объявляет — FDisplayClusterViewport_RenderSettings RenderSettings;
550   Записывает в RenderSettings.Rect значение FIntRect(FIntPoint(0, 0), InDestSize)
551   Записывает в RenderSettings.CaptureMode значение EDisplayClusterViewportCaptureMode::MoviePipeline
554   Записывает в RenderSettings.CameraId значение CameraId
556   Если (!bFrameWarpBlend)
559     Записывает в RenderSettings.bSkipRendering значение true
563   Записывает в RenderSettings.bDisableCustomFrustumFeature значение true
564   Записывает в RenderSettings.bDisableFrustumOverscanFeature значение true
567   Записывает в RenderSettings.bWarpBlendRenderAlphaChannel значение bAccumulatorIncludesAlpha
569   Вызывает DCViewport->SetRenderSettings(RenderSettings)
572   Объявляет — FDisplayClusterRenderFrame RenderFrame;
573   Если (ViewportManager->BeginNewFrame(GameViewportClient->Viewport, RenderFrame))
576     Вызывает ViewportManager->InitializeNewFrame()
579     Объявляет — FMinimalViewInfo ViewInfo;
580     Если (!DCViewport->SetupViewPoint(InContextNum, ViewInfo))
582       Возвращает nullptr
585     Записывает в OutView.ViewRotation значение ViewInfo.Rotation
586     Записывает в OutView.ViewLocation значение ViewInfo.Location
588     Объявляет — bool bResult = false;
591     Если (DCViewport->CalculateView(InContextNum, OutView.ViewLocation, OutView.ViewRotation, ViewportManager->GetConfiguration().GetWorldToMeters()))
593       Записывает в OutView.ProjectionMatrix значение FMatrix::Identity
595       Записывает в bResult значение ViewportManager->GetConfiguration().IsSceneOpened() && DCViewport->GetProjectionMatrix(InContextNum, OutView.ProjectionMatrix)
598     Если (bFrameWarpBlend)
601       Вызывает ViewportManager->FinalizeNewFrame()
604     Если (bResult)
606       Возвращает DCViewport
611 Возвращает nullptr
```

<a id="sym-809724"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::GetFooterText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 618 · function

```
FText UDisplayClusterMoviePipelineViewportPass_PathTracer::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

Возвращает результат NSLOCTEXT с аргументами  "MovieRenderPipeline", "DCViewportBasePassSetting_FooterText_PathTracer", "Sampling for the nDisplay Path Tracer is controlled by the Anti-Aliasing settings and the Reference Motion Blur setting.\n" "All other Path Tracer settings are taken from the Post Process settings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–624

```
619 Возвращает NSLOCTEXT( "MovieRenderPipeline", "DCViewportBasePassSetting_FooterText_PathTracer", "Sampling for the nDisplay Path Tracer is controlled by the Anti-Aliasing settings and the Reference Motion Blur setting.\n" "All other Path Tracer settings are taken from the Post Process settings.")
```

<a id="sym-809725"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::ValidateStateImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 627 · function

```
void UDisplayClusterMoviePipelineViewportPass_PathTracer::ValidateStateImpl()
```

AST · строки 627–631

```
629 Вызывает Super::ValidateStateImpl()
630 Вызывает PathTracerValidationImpl()
```

<a id="sym-809726"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/DisplayClusterMoviePipelineViewportPass.cpp, строка 633 · function

```
void UDisplayClusterMoviePipelineViewportPass_PathTracer::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

AST · строки 633–643

```
635 Если (!CheckIfPathTracerIsSupported())
637   Вызывает UE_LOGF(LogMovieRenderPipeline, Error, "Cannot render a nDisplay Path Tracer pass, Path Tracer is not enabled by this project.")
638   Вызывает GetPipeline()->Shutdown(true)
639   Завершает вызов без значения
642 Вызывает Super::SetupImpl(InPassInitSettings)
```

<a id="sym-809727"></a>

## FDisplayClusterMovieGraphRenderCameraSource::OnBeginFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 21 · function

```
void FDisplayClusterMovieGraphRenderCameraSource::OnBeginFrame(const UMovieGraphPipeline * InMoviePipeline,const FMovieGraphTimeStepData * InTimeData)
```

AST · строки 21–65

```
29 Записывает в RenderSettings.ExternalOverscan значение UE::DisplayClusterMoviePipeline::FRenderSettings::FExternalOverscan()
30 Выбор ветви — switch (RenderSettings.OverscanMode)
32   Ветка EDisplayClusterMoviePipelineOverscanMode::Default
33   Ветка default
35     Если (InTimeData && InTimeData->EvaluatedConfig)
37       Объявляет — constexpr bool bIncludeCDOs = false;
38       Если (const UMovieGraphCameraSettingNode* CameraSetting = InTimeData->EvaluatedConfig ->GetSettingForBranch<UMovieGraphCameraSettingNode>(UMovieGraphNode::GlobalsPinName, bIncludeCDOs))
41         Если (CameraSetting->bOverride_OverscanPercentage)
44           Записывает в RenderSettings.ExternalOverscan.Fraction значение FMath::Clamp(CameraSetting->OverscanPercentage / 100.f, 0.f, 1.f)
48     Записывает в RenderSettings.ExternalOverscan.bActive значение true
49     Выходит из ближайшего цикла или switch — break;
51   Ветка EDisplayClusterMoviePipelineOverscanMode::Viewport
53     Выходит из ближайшего цикла или switch — break;
57 Объявляет — const uint32 FrameNumberOverride = InTimeData ? FMath::Max(0, InTimeData->RenderedFrameNumber) : 0;
58 Объявляет — UWorld* CurrentWorld = InMoviePipeline ? InMoviePipeline->GetWorld() : nullptr;
61 Перебор — for (TPair<FString, TSharedRef<FDisplayClusterMoviePipelineViewportManager, ESPMode::ThreadSafe>>& ClusterNodeIt : ClusterNodes)
63   Вызывает ClusterNodeIt.Value->BeginNewFrame(RenderSettings, CurrentWorld, InTimeData ? &FrameNumberOverride : nullptr)
```

<a id="sym-809728"></a>

## FDisplayClusterMovieGraphRenderCameraSource::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 67 · function

```
void FDisplayClusterMovieGraphRenderCameraSource::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 67–73

```
69 Перебор — for (TPair<FString, TSharedRef<FDisplayClusterMoviePipelineViewportManager, ESPMode::ThreadSafe>> ClusterNodeIt : ClusterNodes)
71   Вызывает ClusterNodeIt.Value->ViewportManagerRef->AddReferencedObjects(Collector)
```

<a id="sym-809729"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraName

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 75 · function

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraName(const int32 InCameraIndex,FString & OutCameraName) const
```

AST · строки 75–85

```
77 Если (CameraViewports.IsValidIndex(InCameraIndex))
79   Записывает в OutCameraName значение CameraViewports[InCameraIndex].CameraName
81   Возвращает true
84 Возвращает false
```

<a id="sym-809730"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 87 · function

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewActor(const int32 InCameraIndex,AActor * & OutCameraActor) const
```

AST · строки 87–95

```
92 Записывает в OutCameraActor значение nullptr
94 Возвращает true
```

<a id="sym-809731"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscan

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 97 · function

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscan(const int32 InCameraIndex,float & OutCameraOverscan) const
```

AST · строки 97–103

```
100 Записывает в OutCameraOverscan значение 0.f
102 Возвращает true
```

<a id="sym-809732"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 105 · function

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewInfo(const int32 InCameraIndex,FMinimalViewInfo & OutViewInfo) const
```

AST · строки 105–111

```
107 Объявляет — int32 ContextNum = 0;
108 Объявляет — IDisplayClusterViewport* Viewport = FindViewport(InCameraIndex, ContextNum);
110 Возвращает Viewport && Viewport->SetupViewPoint(ContextNum, OutViewInfo)
```

<a id="sym-809733"></a>

## FDisplayClusterMovieGraphRenderCameraSource::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 113 · function

```
void FDisplayClusterMovieGraphRenderCameraSource::PostRendererSubmission(const int32 InCameraIndex,const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 113–163

```
119 Если (RenderSettings.WarpBlendMode == EDisplayClusterMoviePipelineWarpBlendMode::None)
121   Завершает вызов без значения
125 Объявляет — const bool bIsTiled = InCameraInfo.TilingParams.TileCount.X > 1 || InCameraInfo.TilingParams.TileCount.Y > 1;
126 Если (bIsTiled)
128   Если (!RenderSettings.bEnabledWarpBlendErrorMsgShowOnce)
130     Записывает в RenderSettings.bEnabledWarpBlendErrorMsgShowOnce значение true
131     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "DCRA '%ls': WarpBlend is not supported when using tiled rendering and has been disabled.", *ClusterInfo.RootActorName)
134   Завершает вызов без значения
137 Объявляет — FRenderTarget* RenderTarget = InCanvas.GetRenderTarget();
138 Если (!RenderTarget)
140   Завершает вызов без значения
143 Объявляет — int32 ContextNum = 0;
144 Объявляет — IDisplayClusterViewport* Viewport = FindViewport(InCameraIndex, ContextNum);
145 Если (!Viewport)
147   Завершает вызов без значения
150 Если (!Viewport->GetProjectionPolicy().IsValid() || !Viewport->GetProjectionPolicy()->IsWarpBlendSupported(Viewport))
154   Завершает вызов без значения
157 Объявляет — const TSharedRef<FDisplayClusterMoviePipelineViewportManager, ESPMode::ThreadSafe> MoviePipelineViewportManager = ClusterNodes[Viewport->GetClusterNodeId()];
158 Вызывает ENQUEUE_RENDER_COMMAND(DisplayClusterMovieGraphWarpBlend)( [MoviePipelineViewportManager, ViewportProxy = Viewport->GetViewportProxy(), ContextNum, RenderTarget](FRHICommandListImmediate& RHICmdList) { MoviePipelineViewportManager->ApplyWarpBlend_RenderThread(RHICmdList, ViewportProxy.ToSharedPtr().Get(), ContextNum, RenderTarget->GetRenderTargetTexture()); })
```

<a id="sym-809734"></a>

## FDisplayClusterMovieGraphRenderCameraSource::PostRendererSubmission::__anonffdd37590102

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.cpp, строка 160 · function

```
FDisplayClusterMovieGraphRenderCameraSource::PostRendererSubmission::__anonffdd37590102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 160–162

```
159 Захват лямбды — [MoviePipelineViewportManager, ViewportProxy = Viewport->GetViewportProxy(), ContextNum, RenderTarget]
161 Вызывает MoviePipelineViewportManager->ApplyWarpBlend_RenderThread(RHICmdList, ViewportProxy.ToSharedPtr().Get(), ContextNum, RenderTarget->GetRenderTargetTexture())
```

<a id="sym-809735"></a>

## FDisplayClusterMovieGraphRenderCameraSource::~FDisplayClusterMovieGraphRenderCameraSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 31 · prototype

```
FDisplayClusterMovieGraphRenderCameraSource::~FDisplayClusterMovieGraphRenderCameraSource()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809736"></a>

## FDisplayClusterMovieGraphRenderCameraSource::AddReferencedObjects

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 35 · prototype

```
void FDisplayClusterMovieGraphRenderCameraSource::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0810.md#sym-809728)

Комментарий исходника

```
FMovieGraphRenderCameraSource Interface
```

<a id="sym-809737"></a>

## FDisplayClusterMovieGraphRenderCameraSource::OnBeginFrame

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 36 · prototype

```
void FDisplayClusterMovieGraphRenderCameraSource::OnBeginFrame(const UMovieGraphPipeline * InMoviePipeline,const FMovieGraphTimeStepData * InTimeData)
```

[Разбор связанной реализации](symbols-0810.md#sym-809727)

<a id="sym-809738"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetNumCameras

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 38 · function

```
int32 FDisplayClusterMovieGraphRenderCameraSource::GetNumCameras() const
```

Возвращает результат CameraViewports.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–38

```
38 Возвращает CameraViewports.Num()
```

<a id="sym-809739"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraName

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 40 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraName(const int32 InCameraIndex,FString & OutCameraName) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809729)

<a id="sym-809740"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 41 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewActor(const int32 InCameraIndex,AActor * & OutCameraActor) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809730)

<a id="sym-809741"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscan

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 42 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscan(const int32 InCameraIndex,float & OutCameraOverscan) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809731)

<a id="sym-809742"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 44 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraViewInfo(const int32 InCameraIndex,FMinimalViewInfo & OutViewInfo) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809732)

<a id="sym-809743"></a>

## FDisplayClusterMovieGraphRenderCameraSource::SetupCameraViewProjectionData

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 45 · prototype

```
void FDisplayClusterMovieGraphRenderCameraSource::SetupCameraViewProjectionData(const int32 InCameraIndex,FSceneViewProjectionData & InOutProjectionData) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809758)

<a id="sym-809744"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscannedResolution

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 47 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscannedResolution(const int32 InCameraIndex,FIntPoint & InOutOverscannedResolution,FIntRect & InOutOverscanCropRectangle,float & InOutOverscanFraction) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809759)

<a id="sym-809745"></a>

## FDisplayClusterMovieGraphRenderCameraSource::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 61 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::Initialize(const TDisplayClusterRenderPassNode & InRenderPassNode,const UMovieGraphPipeline * InMovieGraphPipeline,const UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

[Разбор связанной реализации](symbols-0810.md#sym-809755)

Комментарий исходника

```
Resolves the root actor and viewports, creates per-cluster-node viewport managers, and
populates this source with the resulting render pass layer data.
Returns false if the root actor could not be resolved or no viewports are available.

@param InRenderPassNode      Render pass node providing configuration (output method, viewports, etc.).
@param InMovieGraphPipeline  Active pipeline, used to resolve the sequence player and world.
@param InEvaluatedConfig     Evaluated graph config for the current shot.
```

<a id="sym-809746"></a>

## FDisplayClusterMovieGraphRenderCameraSource::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 75 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::ModifyProjectionMatrixForTiling(const int32 InCameraIndex,const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809760)

Комментарий исходника

```
Implements FMovieGraphImagePassBase::ModifyProjectionMatrixForTiling() for nDisplay.

@param InCameraIndex          Index into the camera viewport list.
@param InTilingParams        Tiling configuration for the current sample.
@param bInOrthographic       Whether the camera uses an orthographic projection.
@param InOutProjectionMatrix Projection matrix to adjust for the current tile.
@param OutDoFSensorScale     Receives the sensor scale factor used for depth-of-field calculations.
```

<a id="sym-809747"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetFormatResolveArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 88 · prototype

```
void FDisplayClusterMovieGraphRenderCameraSource::GetFormatResolveArgs(const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,FMovieGraphResolveArgs & OutMergedFormatArgs)
```

[Разбор связанной реализации](symbols-0810.md#sym-809765)

Комментарий исходника

```
Returns the set of nDisplay filename tokens for the UI. Uses dummy instances because no DCRA or live viewports are present in that context.

@param InRenderDataIdentifier  Identifier used to derive the metadata path prefix.
@param OutMergedFormatArgs     Receives the nDisplay filename and metadata token entries.
```

<a id="sym-809748"></a>

## FDisplayClusterMovieGraphRenderCameraSource::ApplyCameraOverridesToSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 97 · prototype

```
void FDisplayClusterMovieGraphRenderCameraSource::ApplyCameraOverridesToSampleState(const int32 InCameraIndex,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,UE::MovieGraph::FMovieGraphSampleState & InOutSampleState) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809764)

Комментарий исходника

```
Applies nDisplay-specific overrides (e.g. layer name) to the sample state for the given camera.

@param InCameraIndex          Index into the camera viewport list.
@param InRenderDataIdentifier Identifier for the current render data, used to derive per-viewport overrides.
@param InOutSampleState       Sample state to modify in place.
```

<a id="sym-809749"></a>

## FDisplayClusterMovieGraphRenderCameraSource::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 111 · prototype

```
void FDisplayClusterMovieGraphRenderCameraSource::PostRendererSubmission(const int32 InCameraIndex,const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809733)

Комментарий исходника

```
Called after the renderer submits a frame; applies warp-blend to the canvas render target for the given camera.

@param InCameraIndex             Index into the camera viewport list.
@param InSampleState             Sample state for the current frame.
@param InRenderTargetInitParams  Parameters used to initialize the render target.
@param InCanvas                  Canvas whose render target receives the warp-blend result.
@param InCameraInfo              Camera and tiling parameters for the current sample.
```

<a id="sym-809750"></a>

## FDisplayClusterMovieGraphRenderCameraSource::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 124 · function

```
IDisplayClusterViewport * FDisplayClusterMovieGraphRenderCameraSource::FindViewport(const int32 CameraIndex,int32 & OutContextNum) const
```

AST · строки 124–135

```
126 Записывает в OutContextNum значение 0
128 Если (CameraViewports.IsValidIndex(CameraIndex))
130   Записывает в OutContextNum значение CameraViewports[CameraIndex].ContextNum
131   Возвращает FindViewport(CameraViewports[CameraIndex])
134 Возвращает nullptr
```

<a id="sym-809751"></a>

## FDisplayClusterMovieGraphRenderCameraSource::FindViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource.h, строка 143 · function

```
IDisplayClusterViewport * FDisplayClusterMovieGraphRenderCameraSource::FindViewport(const UE::DisplayClusterMoviePipeline::FViewportCameraInfo & InCamera) const
```

AST · строки 143–151

```
145 Если (const TSharedRef<FDisplayClusterMoviePipelineViewportManager, ESPMode::ThreadSafe>* DeviceContext = ClusterNodes.Find(InCamera.ClusterNodeInfo.Id))
147   Возвращает (*DeviceContext)->ViewportManagerRef->FindViewport(InCamera.ViewportId)
150 Возвращает nullptr
```

<a id="sym-809752"></a>

## UE::DisplayClusterMovieGraph::GetClusterNodeIds

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Initialize.cpp, строка 18 · function

```
TArray<FString> UE::DisplayClusterMovieGraph::GetClusterNodeIds(ADisplayClusterRootActor & InRootActor)
```

AST · строки 18–36

```
20 Объявляет — TArray<FString> OutClusterNodeNames;
21 Если (const UDisplayClusterConfigurationData* InConfigurationData = InRootActor.GetConfigData())
23   Если (const UDisplayClusterConfigurationCluster* InClusterCfg = InConfigurationData->Cluster)
25     Перебор — for (const TPair<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& NodeIt : InClusterCfg->Nodes)
27       Если (const UDisplayClusterConfigurationClusterNode* InConfigurationClusterNode = NodeIt.Value)
29         Вызывает OutClusterNodeNames.Add(NodeIt.Key)
35 Возвращает OutClusterNodeNames
```

<a id="sym-809753"></a>

## UE::DisplayClusterMovieGraph::CanUseClusterNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Initialize.cpp, строка 40 · function

```
bool UE::DisplayClusterMovieGraph::CanUseClusterNode(const TDisplayClusterRenderPassNode & InConfiguration,const FString & InClusterNodeId)
```

AST · строки 40–48

```
42 Если (!InConfiguration.bOverride_AllowedNodeNamesList || InConfiguration.AllowedNodeNamesList.IsEmpty())
44   Возвращает true
47 Возвращает InConfiguration.AllowedNodeNamesList.Contains(InClusterNodeId)
```

<a id="sym-809754"></a>

## UE::DisplayClusterMovieGraph::CanUseViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Initialize.cpp, строка 55 · function

```
bool UE::DisplayClusterMovieGraph::CanUseViewport(const TDisplayClusterRenderPassNode & InConfiguration,const class IDisplayClusterViewport * InViewport)
```

AST · строки 55–79

```
57 Если (!InViewport)
59   Возвращает false
64 Если (EnumHasAnyFlags(InViewport->GetViewportFlags(), EDisplayClusterViewportFlags::ICVFX_AnyRole))
66   Возвращает false
70 Если (InConfiguration.bOverride_AllowedViewportNamesList && !InConfiguration.AllowedViewportNamesList.IsEmpty())
72   Если (!InConfiguration.AllowedViewportNamesList.Contains(InViewport->GetId()))
74     Возвращает false
78 Возвращает true
```

<a id="sym-809755"></a>

## FDisplayClusterMovieGraphRenderCameraSource::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Initialize.cpp, строка 87 · function

```
bool FDisplayClusterMovieGraphRenderCameraSource::Initialize(const TDisplayClusterRenderPassNode & InRenderPassNode,const UMovieGraphPipeline * MoviePipeline,const UMovieGraphEvaluatedConfig * EvaluatedConfig)
```

AST · строки 87–267

```
92 Объявляет — using namespace UE::DisplayClusterMovieGraph;
94 Вызывает CameraViewports.Empty()
95 Вызывает ClusterNodes.Empty()
99 Объявляет — const bool bRenderStereo = InRenderPassNode.StereoMode != EDisplayClusterMoviePipelineStereoMode::None;
100 Объявляет — const EDisplayClusterRenderFrameMode RenderMode = bRenderStereo ? EDisplayClusterRenderFrameMode::MRG_Stereo : EDisplayClusterRenderFrameMode::MRG_Mono;
105 Объявляет — int32 SingleEyeContextIndex = INDEX_NONE;
106 Выбор ветви — switch (InRenderPassNode.StereoMode)
108   Ветка EDisplayClusterMoviePipelineStereoMode::LeftEye
108     Записывает в SingleEyeContextIndex значение 0
108     Выходит из ближайшего цикла или switch — break;
109   Ветка EDisplayClusterMoviePipelineStereoMode::RightEye
109     Записывает в SingleEyeContextIndex значение 1
109     Выходит из ближайшего цикла или switch — break;
110   Ветка default
110     Выходит из ближайшего цикла или switch — break;
114 Объявляет — const UMovieGraphSequenceDataSource* DataSource = Cast<UMovieGraphSequenceDataSource>( MoviePipeline ? MoviePipeline->GetDataSourceInstance() : nullptr);
116 Объявляет — UMovieSceneSequencePlayer* SequencePlayer = DataSource ? DataSource->GetSequencePlayer() : nullptr;
119 Объявляет — ADisplayClusterRootActor* RootActor = InRenderPassNode.bOverride_RootActorRef ? FDisplayClusterMoviePipelineViewportManager::ResolveRootActor(SequencePlayer, InRenderPassNode.RootActorRef, InRenderPassNode.RootActorClassRef) : FDisplayClusterMoviePipelineViewportManager::ResolveRootActor(SequencePlayer, nullptr, nullptr);
122 Если (!RootActor)
124   Возвращает false
129 Записывает в ClusterInfo.RootActorName значение RootActor->GetActorLabel()
130 Вызывает RootActor->GetClass()->GetName(ClusterInfo.RootActorClassName)
135 Записывает в RenderSettings.RenderMode значение RenderMode
137 Записывает в RenderSettings.OverscanMode значение InRenderPassNode.OverscanMode
138 Записывает в RenderSettings.RenderResolutionScale значение InRenderPassNode.ResolutionScale
139 Записывает в RenderSettings.OutputResolutionOverride значение InRenderPassNode.OutputResolution
141 Записывает в RenderSettings.WarpBlendMode значение InRenderPassNode.WarpBlendMode
142 Записывает в RenderSettings.bEnabledWarpBlendErrorMsgShowOnce значение false
145 Если (EvaluatedConfig)
147   Записывает в RenderSettings.bIsMultiLayerEXROutput значение !EvaluatedConfig->GetSettingsForBranch( UMovieGraphImageSequenceOutputNode_MultiLayerEXR::StaticClass(), UMovieGraphNode::GlobalsPinName, /*bIncludeCDOs*/false, /*bExactMatch*/true).IsEmpty()
157 Операция — struct FViewToRender { /** nDisplay viewport. */ TSharedRef<IDisplayClusterViewport, ESPMode::ThreadSafe> ViewportRef; /** Stereo context index (0 = mono or left eye, 1 = right eye). */ int32 ContextNum = 0; }
167 Объявляет — TArray<FViewToRender> PendingViews;
170 Перебор — for (const FString& ClusterNodeId : GetClusterNodeIds(*RootActor))
172   Если (!CanUseClusterNode(InRenderPassNode, ClusterNodeId))
174     Переходит к следующей итерации — continue;
178   Объявляет — const TSharedRef<FDisplayClusterMoviePipelineViewportManager, ESPMode::ThreadSafe> RenderDeviceContext = MakeShared<FDisplayClusterMoviePipelineViewportManager, ESPMode::ThreadSafe>(ClusterNodeId, RootActor);
180   Если (!RenderDeviceContext->BeginNewFrame(RenderSettings))
182     Переходит к следующей итерации — continue;
186   Объявляет — int32 NumRenderableViewports = 0;
187   Перебор — for (const TSharedPtr<IDisplayClusterViewport, ESPMode::ThreadSafe>& ViewportIt : RenderDeviceContext->ViewportManagerRef->GetCurrentRenderFrameViewports())
190     Если (!ViewportIt.IsValid())
192       Переходит к следующей итерации — continue;
195     Если (ViewportIt->GetClusterNodeId() != ClusterNodeId)
197       Переходит к следующей итерации — continue;
200     Если (!CanUseViewport(InRenderPassNode, ViewportIt.Get()))
202       Переходит к следующей итерации — continue;
206     Объявляет — int32 NumRenderableContexts = 0;
207     Цикл — for (int32 ContextNum = 0; ContextNum < ViewportIt->GetContexts().Num(); ContextNum++)
209       Если (SingleEyeContextIndex != INDEX_NONE && ContextNum != SingleEyeContextIndex)
212         Переходит к следующей итерации — continue;
215       Объявляет — const FDisplayClusterViewport_Context& SrcContext = ViewportIt->GetContexts()[ContextNum];
218       Если (SrcContext.bValidData && SrcContext.bCalculated)
220         Вызывает PendingViews.Add({ ViewportIt.ToSharedRef(), ContextNum })
221         Операция — NumRenderableContexts++
223       Иначе
226         Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "nDisplay viewport '%ls' on node '%ls' cannot be rendered; ignoring this viewport.", *ViewportIt->GetId(), *ViewportIt->GetClusterNodeId())
232     Если (NumRenderableContexts > 0)
234       Операция — NumRenderableViewports++
240   Если (NumRenderableViewports > 0)
242     Вызывает ClusterNodes.Emplace(ClusterNodeId, RenderDeviceContext)
248 Объявляет — using namespace UE::DisplayClusterMoviePipeline;
250 Записывает в ClusterInfo.ClusterTopology значение PendingViews.Num() <= 1 ? EClusterTopology::None // single view — no disambiguation needed : ClusterNodes.Num() <= 1 ? EClusterTopology::PerViewport // multiple views on one node : EClusterTopology::PerNode
257 Перебор — for (const FViewToRender& ViewIt : PendingViews)
259   Вызывает CameraViewports.Add({ RenderSettings, ClusterInfo, ViewIt.ViewportRef, ViewIt.ContextNum })
266 Возвращает !CameraViewports.IsEmpty()
```

<a id="sym-809756"></a>

## FDisplayClusterMovieGraphRenderCameraSource::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Initialize.cpp, строка 271 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::Initialize(const UDisplayClusterMovieGraphDeferredRenderPassNode &,const UMovieGraphPipeline *,const UMovieGraphEvaluatedConfig *)
```

Комментарий исходника

```
Explicit instantiations — Initialize<T> is defined in this TU; callers in other TUs
need these symbols to be emitted here so the linker can resolve them.
```

<a id="sym-809757"></a>

## FDisplayClusterMovieGraphRenderCameraSource::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Initialize.cpp, строка 274 · prototype

```
bool FDisplayClusterMovieGraphRenderCameraSource::Initialize(const UDisplayClusterMovieGraphPathTracerRenderPassNode &,const UMovieGraphPipeline *,const UMovieGraphEvaluatedConfig *)
```

Реализация для этой записи пока не установлена.

<a id="sym-809758"></a>

## FDisplayClusterMovieGraphRenderCameraSource::SetupCameraViewProjectionData

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Math.cpp, строка 15 · function

```
void FDisplayClusterMovieGraphRenderCameraSource::SetupCameraViewProjectionData(const int32 InCameraIndex,FSceneViewProjectionData & InOutProjectionData) const
```

AST · строки 15–49

```
17 Объявляет — int32 ContextNum = 0;
18 Объявляет — IDisplayClusterViewport* Viewport = FindViewport(InCameraIndex, ContextNum);
19 Если (!Viewport || !Viewport->GetContexts().IsValidIndex(ContextNum))
21   Завершает вызов без значения
24 Объявляет — const FDisplayClusterViewport_Context& SrcContext = Viewport->GetContexts()[ContextNum];
30 Ветка препроцессора — #if DISPLAYCLUSTERMOVIEGRAPH_VALIDATE_PROJECTION_ENCODING
31   Если (!FDisplayClusterProjectionMath::MatricesNearlyEqual( InOutProjectionData.ProjectionMatrix, SrcContext.GetRenderProjectionMatrix()) && CameraViewports.IsValidIndex(InCameraIndex))
35     Вызывает UE_LOGF(LogMovieRenderPipeline, Warning, "nDisplay projection matrix encoding mismatch for viewport '%ls'.\n  Computed: %ls\n  Expected: %ls", *CameraViewports[InCameraIndex].CameraName, *InOutProjectionData.ProjectionMatrix.ToString(), *SrcContext.GetRenderProjectionMatrix().ToString() )
45 Вызывает InOutProjectionData.SetViewRectangle(SrcContext.RenderTargetRect)
48 Записывает в InOutProjectionData.ViewOrigin значение SrcContext.ViewData.RenderLocation
```

<a id="sym-809759"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscannedResolution

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Math.cpp, строка 51 · function

```
bool FDisplayClusterMovieGraphRenderCameraSource::GetCameraOverscannedResolution(const int32 InCameraIndex,FIntPoint & InOutResolution,FIntRect & InOutCropRect,float & InOutOverscanFraction) const
```

AST · строки 51–68

```
53 Объявляет — int32 ContextNum = 0;
54 Объявляет — IDisplayClusterViewport* Viewport = FindViewport(InCameraIndex, ContextNum);
55 Если (!Viewport || !Viewport->GetContexts().IsValidIndex(ContextNum))
57   Возвращает false
60 Объявляет — const FDisplayClusterViewport_Context& SrcContext = Viewport->GetContexts()[ContextNum];
61 Записывает в InOutResolution значение SrcContext.RenderTargetRect.Size()
62 Записывает в InOutCropRect значение SrcContext.OverscanInnerRenderTargetRect
65 Записывает в InOutOverscanFraction значение 0.f
67 Возвращает true
```

<a id="sym-809760"></a>

## FDisplayClusterMovieGraphRenderCameraSource::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Math.cpp, строка 71 · function

```
bool FDisplayClusterMovieGraphRenderCameraSource::ModifyProjectionMatrixForTiling(const int32 InCameraIndex,const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–80

```
79 Возвращает false
```

<a id="sym-809761"></a>

## UE::DisplayClusterMovieGraph::GetFormatResolveArgsFromCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Metadata.cpp, строка 23 · function

```
void UE::DisplayClusterMovieGraph::GetFormatResolveArgsFromCameraInfo(const UE::DisplayClusterMoviePipeline::FViewportCameraInfo & InCameraInfo,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,TMap<FString,FString> & InOutFileMetadata,TMap<FString,FString> & InOutFormatArgs)
```

AST · строки 23–62

```
29 Объявляет — const FString StereoEyeId = InCameraInfo.GetStereoEyeName();
31 Вызывает InOutFormatArgs.Add(TEXT("ndisplay_dcra"), InCameraInfo.ClusterInfo.RootActorName)
32 Вызывает InOutFormatArgs.Add(TEXT("ndisplay_dcra_class"), InCameraInfo.ClusterInfo.RootActorClassName)
34 Вызывает InOutFormatArgs.Add(TEXT("ndisplay_node"), InCameraInfo.ClusterNodeInfo.Id)
35 Вызывает InOutFormatArgs.Add(TEXT("ndisplay_node_host"), InCameraInfo.ClusterNodeInfo.Host)
37 Вызывает InOutFormatArgs.Add(TEXT("ndisplay_viewport"), InCameraInfo.ViewportId)
38 Вызывает InOutFormatArgs.Add(TEXT("ndisplay_viewport_eye"), StereoEyeId)
40 Если (!InCameraInfo.IsActive())
43   Завершает вызов без значения
46 Объявляет — const FString MetadataPrefix = UE::MoviePipeline::GetMetadataPrefixPath(InRenderDataIdentifier);
49 Вызывает InOutFileMetadata.Add(FString::Printf(TEXT("%s/ndisplay/dcra"), *MetadataPrefix), InCameraInfo.ClusterInfo.RootActorName)
50 Вызывает InOutFileMetadata.Add(FString::Printf(TEXT("%s/ndisplay/dcra/class"), *MetadataPrefix), InCameraInfo.ClusterInfo.RootActorClassName)
52 Вызывает InOutFileMetadata.Add(FString::Printf(TEXT("%s/ndisplay/node"), *MetadataPrefix), InCameraInfo.ClusterNodeInfo.Id)
53 Вызывает InOutFileMetadata.Add(FString::Printf(TEXT("%s/ndisplay/node/host"), *MetadataPrefix), InCameraInfo.ClusterNodeInfo.Host)
55 Вызывает InOutFileMetadata.Add(FString::Printf(TEXT("%s/ndisplay/viewport"), *MetadataPrefix), InCameraInfo.ViewportId)
58 Если (InCameraInfo.bStereoRendering)
60   Вызывает InOutFileMetadata.Add(FString::Printf(TEXT("%s/ndisplay/viewport/eye"), *MetadataPrefix), StereoEyeId)
```

<a id="sym-809762"></a>

## UE::DisplayClusterMovieGraph::GetCameraNameTokenOverridesFromCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Metadata.cpp, строка 74 · function

```
void UE::DisplayClusterMovieGraph::GetCameraNameTokenOverridesFromCameraInfo(const UE::DisplayClusterMoviePipeline::FViewportCameraInfo & InCameraInfo,TArray<FString> & OutCameraNameTokens)
```

AST · строки 74–126

```
78 Объявляет — using namespace UE::DisplayClusterMoviePipeline;
80 Выбор ветви — switch (InCameraInfo.ClusterInfo.ClusterTopology)
83   Ветка EClusterTopology::PerNode
84     Записывает в OutCameraNameTokens значение { TEXT("{ndisplay_node}"), TEXT("{ndisplay_viewport}") }
88     Выходит из ближайшего цикла или switch — break;
91   Ветка EClusterTopology::PerViewport
92     Записывает в OutCameraNameTokens значение { TEXT("{ndisplay_viewport}") }
95     Выходит из ближайшего цикла или switch — break;
99   Ветка EClusterTopology::None
100   Ветка default
101     Вызывает OutCameraNameTokens.Empty()
102     Выходит из ближайшего цикла или switch — break;
106 Если (InCameraInfo.bStereoRendering)
108   Если (OutCameraNameTokens.IsEmpty())
112     Вызывает OutCameraNameTokens.Add(TEXT("{ndisplay_viewport}"))
115   Вызывает OutCameraNameTokens.Add(TEXT("{ndisplay_viewport_eye}"))
120 Если (OutCameraNameTokens.IsEmpty())
124   Вызывает OutCameraNameTokens.Add(TEXT("{camera_name}"))
```

<a id="sym-809763"></a>

## UE::DisplayClusterMovieGraph::UpdateSpatialSampleMetadata

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Metadata.cpp, строка 136 · function

```
void UE::DisplayClusterMovieGraph::UpdateSpatialSampleMetadata(IDisplayClusterViewport & InViewport,const int32 InContextNum,TMap<FString,FString> & InOutMetadata,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier)
```

AST · строки 136–187

```
142 Если (!InViewport.GetContexts().IsValidIndex(InContextNum))
144   Завершает вызов без значения
147 Объявляет — const FString MetadataPrefix = UE::MoviePipeline::GetMetadataPrefixPath(InRenderDataIdentifier);
150 Объявляет — const bool bStereoRendering = InViewport.GetContexts().Num() > 1;
151 Если (bStereoRendering)
153   Объявляет — const FDisplayClusterViewport_Context& SrcContext = InViewport.GetContexts()[InContextNum];
155   Объявляет — const FVector OriginLoc = SrcContext.ViewData.RenderLocation;
156   Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/originPos/x"), *MetadataPrefix), FString::SanitizeFloat(OriginLoc.X))
157   Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/originPos/y"), *MetadataPrefix), FString::SanitizeFloat(OriginLoc.Y))
158   Вызывает InOutMetadata.Add(FString::Printf(TEXT("%s/originPos/z"), *MetadataPrefix), FString::SanitizeFloat(OriginLoc.Z))
164 Объявляет — UCameraComponent* CameraComponent = nullptr;
167 Если (UDisplayClusterCameraComponent* ViewPointComponent = InViewport.GetViewPointCameraComponent(EDisplayClusterRootActorType::Scene))
169   Записывает в CameraComponent значение ViewPointComponent->GetTargetCameraComponent(InViewport.GetConfiguration())
173 Если (InViewport.GetProjectionPolicy().IsValid())
175   Если (UCameraComponent* CustomCameraComponent = InViewport.GetProjectionPolicy()->GetCameraComponent())
177     Записывает в CameraComponent значение CustomCameraComponent
182 Если (UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(CameraComponent))
184   Вызывает UE::MoviePipeline::GetMetadataFromCineCamera(CineCameraComponent, MetadataPrefix, InOutMetadata)
```

<a id="sym-809764"></a>

## FDisplayClusterMovieGraphRenderCameraSource::ApplyCameraOverridesToSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Metadata.cpp, строка 193 · function

```
void FDisplayClusterMovieGraphRenderCameraSource::ApplyCameraOverridesToSampleState(const int32 InCameraIndex,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,UE::MovieGraph::FMovieGraphSampleState & InOutSampleState) const
```

AST · строки 193–217

```
198 Если (!CameraViewports.IsValidIndex(InCameraIndex))
200   Завершает вызов без значения
203 Вызывает UE::DisplayClusterMovieGraph::GetFormatResolveArgsFromCameraInfo(CameraViewports[InCameraIndex], InRenderDataIdentifier, InOutSampleState.AdditionalFileMetadata, InOutSampleState.AdditionalFormatArgs)
204 Вызывает UE::DisplayClusterMovieGraph::GetCameraNameTokenOverridesFromCameraInfo(CameraViewports[InCameraIndex], InOutSampleState.CameraNameTokenOverrides)
209 Записывает в InOutSampleState.LayerNameOverride значение TEXT("@autolayer")
212 Объявляет — int32 ContextNum = 0;
213 Если (IDisplayClusterViewport* Viewport = FindViewport(InCameraIndex, ContextNum))
215   Вызывает UE::DisplayClusterMovieGraph::UpdateSpatialSampleMetadata(*Viewport, ContextNum, InOutSampleState.AdditionalFileMetadata, InRenderDataIdentifier)
```

<a id="sym-809765"></a>

## FDisplayClusterMovieGraphRenderCameraSource::GetFormatResolveArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/DisplayClusterMovieGraphRenderCameraSource_Metadata.cpp, строка 219 · function

```
void FDisplayClusterMovieGraphRenderCameraSource::GetFormatResolveArgs(const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier,FMovieGraphResolveArgs & OutMergedFormatArgs)
```

AST · строки 219–225

```
223 Объявляет — static UE::DisplayClusterMoviePipeline::FViewportCameraInfo DummyCameraInfo;
224 Вызывает UE::DisplayClusterMovieGraph::GetFormatResolveArgsFromCameraInfo(DummyCameraInfo, InRenderDataIdentifier, OutMergedFormatArgs.FileMetadata, OutMergedFormatArgs.FilenameArguments)
```

<a id="sym-809766"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::UDisplayClusterMovieGraphDeferredRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 21 · function

```
UDisplayClusterMovieGraphDeferredRenderPassNode::UDisplayClusterMovieGraphDeferredRenderPassNode()
```

AST · строки 21–24

```
23 Записывает в RendererName значение TEXT("nDisplayDeferred")
```

<a id="sym-809767"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::~UDisplayClusterMovieGraphDeferredRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 26 · prototype

```
UDisplayClusterMovieGraphDeferredRenderPassNode::~UDisplayClusterMovieGraphDeferredRenderPassNode()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809768"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 28 · function

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

Передаёт управление Super::SetupImpl с аргументами InSetupData. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Super::SetupImpl(InSetupData)
```

<a id="sym-809769"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::TeardownImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 33 · function

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::TeardownImpl()
```

Передаёт управление Super::TeardownImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Super::TeardownImpl()
```

<a id="sym-809770"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::CreateRenderCameraSourceImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 38 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UDisplayClusterMovieGraphDeferredRenderPassNode::CreateRenderCameraSourceImpl(const UMovieGraphPipeline * InMovieGraphPipeline,const UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

AST · строки 38–65

```
43 Если (IsTemplate(RF_ClassDefaultObject))
45   Возвращает nullptr
51 Если (!bRenderCameraSourceInitialized && InMovieGraphPipeline)
53   Записывает в bRenderCameraSourceInitialized значение true
55   Объявляет — TSharedPtr<FDisplayClusterMovieGraphRenderCameraSource> NewRenderCameraSource = MakeShared<FDisplayClusterMovieGraphRenderCameraSource>();
58   Если (NewRenderCameraSource->Initialize(*this, InMovieGraphPipeline, InEvaluatedConfig))
60     Записывает в RenderCameraSource значение NewRenderCameraSource
64 Возвращает RenderCameraSource
```

<a id="sym-809771"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::CreateInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 67 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UDisplayClusterMovieGraphDeferredRenderPassNode::CreateInstance() const
```

AST · строки 67–70

```
69 Возвращает MakeUnique<UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass>()
```

<a id="sym-809772"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::GetNodeTitle

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 73 · function

```
FText UDisplayClusterMovieGraphDeferredRenderPassNode::GetNodeTitle(const bool bGetDescriptive) const
```

Возвращает результат NSLOCTEXT с аргументами "DisplayClusterMoviePipeline", "DeferredRenderPassNode_Title", "nDisplay Deferred Renderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает NSLOCTEXT("DisplayClusterMoviePipeline", "DeferredRenderPassNode_Title", "nDisplay Deferred Renderer")
```

<a id="sym-809773"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 78 · function

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 78–99

```
80 Объявляет — static const FName PropMemberName_RootActor = GET_MEMBER_NAME_CHECKED(UDisplayClusterMovieGraphDeferredRenderPassNode, RootActorRef);
82 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == PropMemberName_RootActor)
85   Если (RootActorRef.IsNull())
88     Записывает в RootActorClassRef значение nullptr
90   Иначе
90     Если (RootActorRef.IsValid())
93       Записывает в RootActorClassRef значение RootActorRef->GetClass()
98 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-809774"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::GetFormatResolveArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 103 · function

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

AST · строки 103–112

```
105 Вызывает Super::GetFormatResolveArgs(OutMergedFormatArgs, InRenderDataIdentifier)
107 Если (HasAnyFlags(RF_ClassDefaultObject))
110   Вызывает FDisplayClusterMovieGraphRenderCameraSource::GetFormatResolveArgs(InRenderDataIdentifier, OutMergedFormatArgs)
```

<a id="sym-809775"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::UpdateTelemetry

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.cpp, строка 114 · function

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 114–122

```
116 Вызывает Super::UpdateTelemetry(InTelemetry)
118 Если (InTelemetry)
120   Записывает в InTelemetry->bUsesNDisplay значение true
```

<a id="sym-809776"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::UDisplayClusterMovieGraphPathTracerRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 21 · function

```
UDisplayClusterMovieGraphPathTracerRenderPassNode::UDisplayClusterMovieGraphPathTracerRenderPassNode()
```

AST · строки 21–24

```
23 Записывает в RendererName значение TEXT("nDisplayPathTracer")
```

<a id="sym-809777"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::~UDisplayClusterMovieGraphPathTracerRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 26 · prototype

```
UDisplayClusterMovieGraphPathTracerRenderPassNode::~UDisplayClusterMovieGraphPathTracerRenderPassNode()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809778"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 28 · function

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

Передаёт управление Super::SetupImpl с аргументами InSetupData. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Super::SetupImpl(InSetupData)
```

<a id="sym-809779"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::TeardownImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 33 · function

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::TeardownImpl()
```

Передаёт управление Super::TeardownImpl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Super::TeardownImpl()
```

<a id="sym-809780"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateRenderCameraSourceImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 38 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateRenderCameraSourceImpl(const UMovieGraphPipeline * InMovieGraphPipeline,const UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

AST · строки 38–65

```
43 Если (IsTemplate(RF_ClassDefaultObject))
45   Возвращает nullptr
51 Если (!bRenderCameraSourceInitialized && InMovieGraphPipeline)
53   Записывает в bRenderCameraSourceInitialized значение true
55   Объявляет — TSharedPtr<FDisplayClusterMovieGraphRenderCameraSource> NewRenderCameraSource = MakeShared<FDisplayClusterMovieGraphRenderCameraSource>();
58   Если (NewRenderCameraSource->Initialize(*this, InMovieGraphPipeline, InEvaluatedConfig))
60     Записывает в RenderCameraSource значение NewRenderCameraSource
64 Возвращает RenderCameraSource
```

<a id="sym-809781"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 67 · function

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateInstance() const
```

AST · строки 67–70

```
69 Возвращает MakeUnique<UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass>()
```

<a id="sym-809782"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::GetNodeTitle

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 73 · function

```
FText UDisplayClusterMovieGraphPathTracerRenderPassNode::GetNodeTitle(const bool bGetDescriptive) const
```

Возвращает результат NSLOCTEXT с аргументами "DisplayClusterMoviePipeline", "PathTracerRenderPassNode_Title", "nDisplay PathTracer Renderer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает NSLOCTEXT("DisplayClusterMoviePipeline", "PathTracerRenderPassNode_Title", "nDisplay PathTracer Renderer")
```

<a id="sym-809783"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 78 · function

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 78–97

```
80 Объявляет — static const FName PropMemberName_RootActor = GET_MEMBER_NAME_CHECKED(UDisplayClusterMovieGraphPathTracerRenderPassNode, RootActorRef);
82 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == PropMemberName_RootActor)
85   Если (RootActorRef.IsNull())
87     Записывает в RootActorClassRef значение nullptr
89   Иначе
89     Если (RootActorRef.IsValid())
91       Записывает в RootActorClassRef значение RootActorRef->GetClass()
96 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-809784"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 100 · function

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

AST · строки 100–109

```
102 Вызывает Super::GetFormatResolveArgs(OutMergedFormatArgs, InRenderDataIdentifier)
104 Если (HasAnyFlags(RF_ClassDefaultObject))
107   Вызывает FDisplayClusterMovieGraphRenderCameraSource::GetFormatResolveArgs(InRenderDataIdentifier, OutMergedFormatArgs)
```

<a id="sym-809785"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::UpdateTelemetry

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.cpp, строка 111 · function

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

AST · строки 111–119

```
113 Вызывает Super::UpdateTelemetry(InTelemetry)
115 Если (InTelemetry)
117   Записывает в InTelemetry->bUsesNDisplay значение true
```

<a id="sym-809786"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.cpp, строка 18 · function

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ModifyProjectionMatrixForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

AST · строки 18–29

```
20 Если (const FDisplayClusterMovieGraphRenderCameraSource* CameraSource = static_cast<const FDisplayClusterMovieGraphRenderCameraSource*>(GetRenderCameraSource().Get()))
22   Если (CameraSource->ModifyProjectionMatrixForTiling(GetRenderCameraIndex(), InTilingParams, bInOrthographic, InOutProjectionMatrix, OutDoFSensorScale))
24     Завершает вызов без значения
28 Возвращает FMovieGraphDeferredPass::ModifyProjectionMatrixForTiling(InTilingParams, bInOrthographic, InOutProjectionMatrix, OutDoFSensorScale)
```

<a id="sym-809787"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.cpp, строка 31 · function

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 31–43

```
37 Если (const FDisplayClusterMovieGraphRenderCameraSource* CameraSource = static_cast<const FDisplayClusterMovieGraphRenderCameraSource*>(GetRenderCameraSource().Get()))
39   Вызывает CameraSource->PostRendererSubmission(GetRenderCameraIndex(), InSampleState, InRenderTargetInitParams, InCanvas, InCameraInfo)
42 Вызывает FMovieGraphImagePassBase::PostRendererSubmission(InSampleState, InRenderTargetInitParams, InCanvas, InCameraInfo)
```

<a id="sym-809788"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ApplyMovieGraphOverridesToSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.cpp, строка 45 · function

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ApplyMovieGraphOverridesToSampleState(FMovieGraphSampleState & SampleState) const
```

AST · строки 45–51

```
47 Если (const FDisplayClusterMovieGraphRenderCameraSource* CameraSource = static_cast<const FDisplayClusterMovieGraphRenderCameraSource*>(GetRenderCameraSource().Get()))
49   Возвращает CameraSource->ApplyCameraOverridesToSampleState(GetRenderCameraIndex(), RenderDataIdentifier, SampleState)
```

<a id="sym-809789"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::GetParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.cpp, строка 53 · function

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

AST · строки 53–65

```
55 Объявляет — const bool bIncludeCDOs = true;
56 Объявляет — UDisplayClusterMovieGraphDeferredRenderPassNode* ParentNode = InConfig->GetSettingForBranch<UDisplayClusterMovieGraphDeferredRenderPassNode>(GetBranchName(), bIncludeCDOs);
59 Если (!ensureMsgf(ParentNode, TEXT("FDisplayClusterMovieGraphDeferredPass should not exist without a UDisplayClusterMovieGraphDeferredRenderPassNode in the graph.")))
61   Возвращает nullptr
64 Возвращает ParentNode
```

<a id="sym-809790"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.cpp, строка 18 · function

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ModifyProjectionMatrixForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

AST · строки 18–29

```
20 Если (const FDisplayClusterMovieGraphRenderCameraSource* CameraSource = static_cast<const FDisplayClusterMovieGraphRenderCameraSource*>(GetRenderCameraSource().Get()))
22   Если (CameraSource->ModifyProjectionMatrixForTiling(GetRenderCameraIndex(), InTilingParams, bInOrthographic, InOutProjectionMatrix, OutDoFSensorScale))
24     Завершает вызов без значения
28 Возвращает FMovieGraphPathTracerPass::ModifyProjectionMatrixForTiling(InTilingParams, bInOrthographic, InOutProjectionMatrix, OutDoFSensorScale)
```

<a id="sym-809791"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.cpp, строка 31 · function

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

AST · строки 31–43

```
37 Если (const FDisplayClusterMovieGraphRenderCameraSource* CameraSource = static_cast<const FDisplayClusterMovieGraphRenderCameraSource*>(GetRenderCameraSource().Get()))
39   Вызывает CameraSource->PostRendererSubmission(GetRenderCameraIndex(), InSampleState, InRenderTargetInitParams, InCanvas, InCameraInfo)
42 Вызывает FMovieGraphImagePassBase::PostRendererSubmission(InSampleState, InRenderTargetInitParams, InCanvas, InCameraInfo)
```

<a id="sym-809792"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.cpp, строка 45 · function

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState(FMovieGraphSampleState & SampleState) const
```

AST · строки 45–53

```
47 Вызывает FMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState(SampleState)
49 Если (const FDisplayClusterMovieGraphRenderCameraSource* CameraSource = static_cast<const FDisplayClusterMovieGraphRenderCameraSource*>(GetRenderCameraSource().Get()))
51   Возвращает CameraSource->ApplyCameraOverridesToSampleState(GetRenderCameraIndex(), RenderDataIdentifier, SampleState)
```

<a id="sym-809793"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::GetParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Private/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.cpp, строка 55 · function

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

AST · строки 55–67

```
57 Объявляет — const bool bIncludeCDOs = true;
58 Объявляет — UDisplayClusterMovieGraphPathTracerRenderPassNode* ParentNode = InConfig->GetSettingForBranch<UDisplayClusterMovieGraphPathTracerRenderPassNode>(GetBranchName(), bIncludeCDOs);
61 Если (!ensureMsgf(ParentNode, TEXT("FDisplayClusterMovieGraphPathTracerPass should not exist without a UDisplayClusterMovieGraphPathTracerRenderPassNode in the graph.")))
63   Возвращает nullptr
66 Возвращает ParentNode
```

<a id="sym-809794"></a>

## UDisplayClusterMoviePipelineSettings::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineSettings.h, строка 50 · prototype

```
ADisplayClusterRootActor * UDisplayClusterMoviePipelineSettings::GetRootActor(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809678)

Комментарий исходника

```
return a pointer to the specified DCRA from the current world
```

<a id="sym-809795"></a>

## UDisplayClusterMoviePipelineSettings::GetViewports

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineSettings.h, строка 61 · prototype

```
bool UDisplayClusterMoviePipelineSettings::GetViewports(const UWorld * InWorld,TArray<FString> & OutViewports,TArray<FIntPoint> & OutViewportResolutions) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809679)

Комментарий исходника

```
Collect viewport names for rendering

@param InWorld       - World for render
@param OutViewports  - [Out] list of viewports to render in MoviewPipeline
@param OutViewportResolutions - [Out] list of viewports dimensions

return true if is whether it populated 1 or more viewports in the given array.
```

<a id="sym-809796"></a>

## UDisplayClusterMoviePipelineSettings::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineSettings.h, строка 64 · function

```
FText UDisplayClusterMoviePipelineSettings::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DisplayClusterSettingDisplayName", "nDisplay". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает NSLOCTEXT("MovieRenderPipeline", "DisplayClusterSettingDisplayName", "nDisplay")
```

<a id="sym-809797"></a>

## UDisplayClusterMoviePipelineSettings::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineSettings.h, строка 67 · prototype

```
void UDisplayClusterMoviePipelineSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809677)

Комментарий исходника

```
Begin UObject
```

<a id="sym-809798"></a>

## UDisplayClusterMoviePipelineSettings::IsValidOnShots

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineSettings.h, строка 72 · function

```
bool UDisplayClusterMoviePipelineSettings::IsValidOnShots() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-809799"></a>

## UDisplayClusterMoviePipelineSettings::IsValidOnPrimary

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineSettings.h, строка 73 · function

```
bool UDisplayClusterMoviePipelineSettings::IsValidOnPrimary() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-809800"></a>

## UDisplayClusterMoviePipelineViewportPassBase::UDisplayClusterMoviePipelineViewportPassBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 27 · prototype

```
UDisplayClusterMoviePipelineViewportPassBase::UDisplayClusterMoviePipelineViewportPassBase(const FString & InRenderPassName)
```

[Разбор связанной реализации](symbols-0810.md#sym-809703)

<a id="sym-809801"></a>

## UDisplayClusterMoviePipelineViewportPassBase::UDisplayClusterMoviePipelineViewportPassBase

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 28 · function

```
UDisplayClusterMoviePipelineViewportPassBase::UDisplayClusterMoviePipelineViewportPassBase()
```

AST · строки 28–28

```
28 Инициализирует — : UDisplayClusterMoviePipelineViewportPassBase(TEXT("nDisplayLit"))
28 Пустое тело функции.
```

<a id="sym-809802"></a>

## UDisplayClusterMoviePipelineViewportPassBase::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 32 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0810.md#sym-809705)

Комментарий исходника

```
UMoviePipelineDeferredPassBase
```

<a id="sym-809803"></a>

## UDisplayClusterMoviePipelineViewportPassBase::TeardownImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 33 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::TeardownImpl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809706)

<a id="sym-809804"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetSceneViewForSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 35 · prototype

```
FSceneView * UDisplayClusterMoviePipelineViewportPassBase::GetSceneViewForSampleState(FSceneViewFamily * ViewFamily,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload)
```

[Разбор связанной реализации](symbols-0810.md#sym-809716)

<a id="sym-809805"></a>

## UDisplayClusterMoviePipelineViewportPassBase::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 36 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::ModifyProjectionMatrixForTiling(const FMoviePipelineRenderPassMetrics & InSampleState,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809715)

<a id="sym-809806"></a>

## UDisplayClusterMoviePipelineViewportPassBase::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 37 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::PostRendererSubmission(const FMoviePipelineRenderPassMetrics & InSampleState,const FMoviePipelinePassIdentifier InPassIdentifier,const int32 InSortingOrder,FCanvas & InCanvas)
```

[Разбор связанной реализации](symbols-0810.md#sym-809717)

<a id="sym-809807"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetNumCamerasToRender

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 39 · prototype

```
int32 UDisplayClusterMoviePipelineViewportPassBase::GetNumCamerasToRender() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809711)

<a id="sym-809808"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraIndexForRenderPass

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 40 · prototype

```
int32 UDisplayClusterMoviePipelineViewportPassBase::GetCameraIndexForRenderPass(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809712)

<a id="sym-809809"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraName

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 41 · prototype

```
FString UDisplayClusterMoviePipelineViewportPassBase::GetCameraName(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809713)

<a id="sym-809810"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraNameOverride

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 42 · prototype

```
FString UDisplayClusterMoviePipelineViewportPassBase::GetCameraNameOverride(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809714)

<a id="sym-809811"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetCameraInfo

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 44 · prototype

```
UE::MoviePipeline::FImagePassCameraViewData UDisplayClusterMoviePipelineViewportPassBase::GetCameraInfo(FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809709)

<a id="sym-809812"></a>

## UDisplayClusterMoviePipelineViewportPassBase::BlendPostProcessSettings

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 45 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::BlendPostProcessSettings(FSceneView * InView,FMoviePipelineRenderPassMetrics & InOutSampleState,IViewCalcPayload * OptPayload=nullptr)
```

[Разбор связанной реализации](symbols-0810.md#sym-809710)

<a id="sym-809813"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetOverscannedResolutionForCamera

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 47 · prototype

```
FIntPoint UDisplayClusterMoviePipelineViewportPassBase::GetOverscannedResolutionForCamera(const int32 InCameraIndex) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809707)

<a id="sym-809814"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 51 · function

```
FText UDisplayClusterMoviePipelineViewportPassBase::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_Lit", "nDisplay Rendering". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает NSLOCTEXT("MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_Lit", "nDisplay Rendering")
```

<a id="sym-809815"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetOutputFileSortingOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 54 · function

```
int32 UDisplayClusterMoviePipelineViewportPassBase::GetOutputFileSortingOrder() const
```

AST · строки 54–54

```
54 Возвращает 2
```

<a id="sym-809816"></a>

## UDisplayClusterMoviePipelineViewportPassBase::bIsEnabledWarpBlend

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 55 · function

```
bool UDisplayClusterMoviePipelineViewportPassBase::bIsEnabledWarpBlend() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-809817"></a>

## UDisplayClusterMoviePipelineViewportPassBase::UpdateTelemetry

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 57 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809708)

<a id="sym-809818"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetViewportId

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 60 · prototype

```
bool UDisplayClusterMoviePipelineViewportPassBase::GetViewportId(int32 InViewportIndex,FString & OutViewportId) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809722)

<a id="sym-809819"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetAndCalculateDisplayClusterViewport

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 62 · prototype

```
class:IDisplayClusterViewport * UDisplayClusterMoviePipelineViewportPassBase::GetAndCalculateDisplayClusterViewport(const FMoviePipelineRenderPassMetrics & InSampleState,const FString & InViewportId,const FIntPoint & InDestSize,const uint32 InContextNum,FDisplayClusterViewInfo & OutView)
```

[Разбор связанной реализации](symbols-0810.md#sym-809723)

<a id="sym-809820"></a>

## UDisplayClusterMoviePipelineViewportPassBase::InitializeDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 64 · prototype

```
bool UDisplayClusterMoviePipelineViewportPassBase::InitializeDisplayCluster()
```

[Разбор связанной реализации](symbols-0810.md#sym-809721)

<a id="sym-809821"></a>

## UDisplayClusterMoviePipelineViewportPassBase::ReleaseDisplayCluster

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 65 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::ReleaseDisplayCluster()
```

[Разбор связанной реализации](symbols-0810.md#sym-809720)

<a id="sym-809822"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetViewportCutOffset

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 67 · prototype

```
void UDisplayClusterMoviePipelineViewportPassBase::GetViewportCutOffset(const FMoviePipelineRenderPassMetrics & InSampleState,FIntPoint & OutOffsetMin,FIntPoint & OutOffsetMax) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809719)

<a id="sym-809823"></a>

## UDisplayClusterMoviePipelineViewportPassBase::GetRootActor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 70 · prototype

```
ADisplayClusterRootActor * UDisplayClusterMoviePipelineViewportPassBase::GetRootActor() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809704)

Комментарий исходника

```
Return current DCRA.
```

<a id="sym-809824"></a>

## UDisplayClusterMoviePipelineViewportPass_Unlit::UDisplayClusterMoviePipelineViewportPass_Unlit

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 106 · function

```
UDisplayClusterMoviePipelineViewportPass_Unlit::UDisplayClusterMoviePipelineViewportPass_Unlit()
```

AST · строки 106–107

```
106 Инициализирует — : UDisplayClusterMoviePipelineViewportPassBase(TEXT("nDisplayUnlit"))
107 Пустое тело функции.
```

<a id="sym-809825"></a>

## UDisplayClusterMoviePipelineViewportPass_Unlit::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 109 · function

```
FText UDisplayClusterMoviePipelineViewportPass_Unlit::GetDisplayText() const
```

AST · строки 109–109

```
109 Возвращает NSLOCTEXT("MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_Unlit", "nDisplay Rendering (Unlit)")
```

<a id="sym-809826"></a>

## UDisplayClusterMoviePipelineViewportPass_Unlit::GetViewShowFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 112 · function

```
void UDisplayClusterMoviePipelineViewportPass_Unlit::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 112–116

```
114 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
115 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_Unlit
```

<a id="sym-809827"></a>

## UDisplayClusterMoviePipelineViewportPass_DetailLighting::UDisplayClusterMoviePipelineViewportPass_DetailLighting

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 129 · function

```
UDisplayClusterMoviePipelineViewportPass_DetailLighting::UDisplayClusterMoviePipelineViewportPass_DetailLighting()
```

AST · строки 129–130

```
129 Инициализирует — : UDisplayClusterMoviePipelineViewportPassBase(TEXT("nDisplayDetailLightingOnly"))
130 Пустое тело функции.
```

<a id="sym-809828"></a>

## UDisplayClusterMoviePipelineViewportPass_DetailLighting::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 132 · function

```
FText UDisplayClusterMoviePipelineViewportPass_DetailLighting::GetDisplayText() const
```

AST · строки 132–132

```
132 Возвращает NSLOCTEXT("MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_DetailLighting", "nDisplay Rendering (Detail Lighting)")
```

<a id="sym-809829"></a>

## UDisplayClusterMoviePipelineViewportPass_DetailLighting::GetViewShowFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 134 · function

```
void UDisplayClusterMoviePipelineViewportPass_DetailLighting::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 134–139

```
136 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
137 Вызывает OutShowFlag.SetLightingOnlyOverride(true)
138 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_Lit_DetailLighting
```

<a id="sym-809830"></a>

## UDisplayClusterMoviePipelineViewportPass_DetailLighting::GetOutputFileSortingOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 140 · function

```
int32 UDisplayClusterMoviePipelineViewportPass_DetailLighting::GetOutputFileSortingOrder() const
```

AST · строки 140–140

```
140 Возвращает 2
```

<a id="sym-809831"></a>

## UDisplayClusterMoviePipelineViewportPass_LightingOnly::UDisplayClusterMoviePipelineViewportPass_LightingOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 153 · function

```
UDisplayClusterMoviePipelineViewportPass_LightingOnly::UDisplayClusterMoviePipelineViewportPass_LightingOnly()
```

AST · строки 153–154

```
153 Инициализирует — : UDisplayClusterMoviePipelineViewportPassBase(TEXT("nDisplayLightingOnly"))
154 Пустое тело функции.
```

<a id="sym-809832"></a>

## UDisplayClusterMoviePipelineViewportPass_LightingOnly::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 156 · function

```
FText UDisplayClusterMoviePipelineViewportPass_LightingOnly::GetDisplayText() const
```

AST · строки 156–156

```
156 Возвращает NSLOCTEXT("MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_LightingOnly", "nDisplay Rendering (Lighting Only)")
```

<a id="sym-809833"></a>

## UDisplayClusterMoviePipelineViewportPass_LightingOnly::GetViewShowFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 158 · function

```
void UDisplayClusterMoviePipelineViewportPass_LightingOnly::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 158–163

```
160 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
161 Вызывает OutShowFlag.SetLightingOnlyOverride(true)
162 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_LightingOnly
```

<a id="sym-809834"></a>

## UDisplayClusterMoviePipelineViewportPass_LightingOnly::GetOutputFileSortingOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 164 · function

```
int32 UDisplayClusterMoviePipelineViewportPass_LightingOnly::GetOutputFileSortingOrder() const
```

AST · строки 164–164

```
164 Возвращает 2
```

<a id="sym-809835"></a>

## UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 177 · function

```
UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly()
```

AST · строки 177–178

```
177 Инициализирует — : UDisplayClusterMoviePipelineViewportPassBase(TEXT("nDisplayReflectionsOnly"))
178 Пустое тело функции.
```

<a id="sym-809836"></a>

## UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 180 · function

```
FText UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::GetDisplayText() const
```

AST · строки 180–180

```
180 Возвращает NSLOCTEXT("MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_ReflectionsOnly", "nDisplay Rendering (Reflections Only)")
```

<a id="sym-809837"></a>

## UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::GetViewShowFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 182 · function

```
void UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 182–187

```
184 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
185 Вызывает OutShowFlag.SetReflectionOverride(true)
186 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_ReflectionOverride
```

<a id="sym-809838"></a>

## UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::GetOutputFileSortingOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 188 · function

```
int32 UDisplayClusterMoviePipelineViewportPass_ReflectionsOnly::GetOutputFileSortingOrder() const
```

AST · строки 188–188

```
188 Возвращает 2
```

<a id="sym-809839"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::UDisplayClusterMoviePipelineViewportPass_PathTracer

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 200 · function

```
UDisplayClusterMoviePipelineViewportPass_PathTracer::UDisplayClusterMoviePipelineViewportPass_PathTracer()
```

AST · строки 200–201

```
200 Инициализирует — : UDisplayClusterMoviePipelineViewportPassBase(TEXT("nDisplayPathTracer"))
201 Пустое тело функции.
```

<a id="sym-809840"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::GetDisplayText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 203 · function

```
FText UDisplayClusterMoviePipelineViewportPass_PathTracer::GetDisplayText() const
```

Возвращает результат NSLOCTEXT с аргументами "MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_PathTracer", "nDisplay Path Tracer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает NSLOCTEXT("MovieRenderPipeline", "DCViewportBasePassSetting_DisplayName_PathTracer", "nDisplay Path Tracer")
```

<a id="sym-809841"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::GetFooterText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 204 · prototype

```
FText UDisplayClusterMoviePipelineViewportPass_PathTracer::GetFooterText(UMoviePipelineExecutorJob * InJob) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809724)

<a id="sym-809842"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::GetViewShowFlags

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 206 · function

```
void UDisplayClusterMoviePipelineViewportPass_PathTracer::GetViewShowFlags(FEngineShowFlags & OutShowFlag,EViewModeIndex & OutViewModeIndex) const
```

AST · строки 206–212

```
208 Записывает в OutShowFlag значение FEngineShowFlags(EShowFlagInitMode::ESFIM_Game)
209 Вызывает OutShowFlag.SetPathTracing(true)
210 Вызывает OutShowFlag.SetMotionBlur(!bReferenceMotionBlur)
211 Записывает в OutViewModeIndex значение EViewModeIndex::VMI_PathTracing
```

<a id="sym-809843"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::GetOutputFileSortingOrder

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 213 · function

```
int32 UDisplayClusterMoviePipelineViewportPass_PathTracer::GetOutputFileSortingOrder() const
```

AST · строки 213–213

```
213 Возвращает 2
```

<a id="sym-809844"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::IsAntiAliasingSupported

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 215 · function

```
bool UDisplayClusterMoviePipelineViewportPass_PathTracer::IsAntiAliasingSupported() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–215

```
215 Возвращает false
```

<a id="sym-809845"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::ValidateStateImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 216 · prototype

```
void UDisplayClusterMoviePipelineViewportPass_PathTracer::ValidateStateImpl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809725)

<a id="sym-809846"></a>

## UDisplayClusterMoviePipelineViewportPass_PathTracer::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/DisplayClusterMoviePipelineViewportPass.h, строка 217 · prototype

```
void UDisplayClusterMoviePipelineViewportPass_PathTracer::SetupImpl(const MoviePipeline::FMoviePipelineRenderPassInitSettings & InPassInitSettings)
```

[Разбор связанной реализации](symbols-0810.md#sym-809726)

<a id="sym-809847"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::UDisplayClusterMovieGraphDeferredRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 19 · prototype

```
UDisplayClusterMovieGraphDeferredRenderPassNode::UDisplayClusterMovieGraphDeferredRenderPassNode()
```

[Разбор связанной реализации](symbols-0810.md#sym-809766)

<a id="sym-809848"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::~UDisplayClusterMovieGraphDeferredRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 20 · prototype

```
UDisplayClusterMovieGraphDeferredRenderPassNode::~UDisplayClusterMovieGraphDeferredRenderPassNode()
```

[Разбор связанной реализации](symbols-0810.md#sym-809767)

<a id="sym-809849"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::GetNodeTitle

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 23 · prototype

```
FText UDisplayClusterMovieGraphDeferredRenderPassNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809772)

<a id="sym-809850"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 26 · prototype

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809773)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-809851"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 111 · prototype

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

[Разбор связанной реализации](symbols-0810.md#sym-809768)

Комментарий исходника

```
~ Begin UMovieGraphRenderPassNode
```

<a id="sym-809852"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::TeardownImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 112 · prototype

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::TeardownImpl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809769)

<a id="sym-809853"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::UpdateTelemetry

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 113 · prototype

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809775)

<a id="sym-809854"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::GetFormatResolveArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 114 · prototype

```
void UDisplayClusterMovieGraphDeferredRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809774)

<a id="sym-809855"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::CreateRenderCameraSourceImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 115 · prototype

```
TSharedPtr<FMovieGraphRenderCameraSource> UDisplayClusterMovieGraphDeferredRenderPassNode::CreateRenderCameraSourceImpl(const UMovieGraphPipeline * InMovieGraphPipeline,const UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

[Разбор связанной реализации](symbols-0810.md#sym-809770)

<a id="sym-809856"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::GetRenderCameraSourceImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 116 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UDisplayClusterMovieGraphDeferredRenderPassNode::GetRenderCameraSourceImpl() const
```

AST · строки 116–116

```
116 Возвращает RenderCameraSource
```

<a id="sym-809857"></a>

## UDisplayClusterMovieGraphDeferredRenderPassNode::CreateInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphDeferredPassNode.h, строка 120 · prototype

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UDisplayClusterMovieGraphDeferredRenderPassNode::CreateInstance() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809771)

Комментарий исходника

```
~ Begin UMovieGraphImagePassBaseNode
```

<a id="sym-809858"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::UDisplayClusterMovieGraphPathTracerRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 19 · prototype

```
UDisplayClusterMovieGraphPathTracerRenderPassNode::UDisplayClusterMovieGraphPathTracerRenderPassNode()
```

[Разбор связанной реализации](symbols-0810.md#sym-809776)

<a id="sym-809859"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::~UDisplayClusterMovieGraphPathTracerRenderPassNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 20 · prototype

```
UDisplayClusterMovieGraphPathTracerRenderPassNode::~UDisplayClusterMovieGraphPathTracerRenderPassNode()
```

[Разбор связанной реализации](symbols-0810.md#sym-809777)

<a id="sym-809860"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::GetNodeTitle

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 23 · prototype

```
FText UDisplayClusterMovieGraphPathTracerRenderPassNode::GetNodeTitle(const bool bGetDescriptive=false) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809782)

<a id="sym-809861"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::PostEditChangeProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 26 · prototype

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809783)

Комментарий исходника

```
~ Begin UObject
```

<a id="sym-809862"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::SetupImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 111 · prototype

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::SetupImpl(const FMovieGraphRenderPassSetupData & InSetupData)
```

[Разбор связанной реализации](symbols-0810.md#sym-809778)

Комментарий исходника

```
~ Begin UMovieGraphRenderPassNode
```

<a id="sym-809863"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::TeardownImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 112 · prototype

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::TeardownImpl()
```

[Разбор связанной реализации](symbols-0810.md#sym-809779)

<a id="sym-809864"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::UpdateTelemetry

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 113 · prototype

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::UpdateTelemetry(FMoviePipelineShotRenderTelemetry * InTelemetry) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809785)

<a id="sym-809865"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 114 · prototype

```
void UDisplayClusterMovieGraphPathTracerRenderPassNode::GetFormatResolveArgs(FMovieGraphResolveArgs & OutMergedFormatArgs,const FMovieGraphRenderDataIdentifier & InRenderDataIdentifier) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809784)

<a id="sym-809866"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateRenderCameraSourceImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 115 · prototype

```
TSharedPtr<FMovieGraphRenderCameraSource> UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateRenderCameraSourceImpl(const UMovieGraphPipeline * InMovieGraphPipeline,const UMovieGraphEvaluatedConfig * InEvaluatedConfig)
```

[Разбор связанной реализации](symbols-0810.md#sym-809780)

<a id="sym-809867"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::GetRenderCameraSourceImpl

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 116 · function

```
TSharedPtr<FMovieGraphRenderCameraSource> UDisplayClusterMovieGraphPathTracerRenderPassNode::GetRenderCameraSourceImpl() const
```

AST · строки 116–116

```
116 Возвращает RenderCameraSource
```

<a id="sym-809868"></a>

## UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Nodes/DisplayClusterMovieGraphPathTracerPassNode.h, строка 120 · prototype

```
TUniquePtr<UE::MovieGraph::Rendering::FMovieGraphImagePassBase> UDisplayClusterMovieGraphPathTracerRenderPassNode::CreateInstance() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809781)

Комментарий исходника

```
~ Begin UMovieGraphImagePassBaseNode
```

<a id="sym-809869"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::GetParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.h, строка 15 · prototype

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809789)

Комментарий исходника

```
~ Begin FMovieGraphImagePassBase
```

<a id="sym-809870"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.h, строка 17 · prototype

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ModifyProjectionMatrixForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809786)

<a id="sym-809871"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.h, строка 21 · prototype

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809787)

<a id="sym-809872"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ApplyMovieGraphOverridesToSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphDeferredPass.h, строка 27 · prototype

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphDeferredPass::ApplyMovieGraphOverridesToSampleState(FMovieGraphSampleState & SampleState) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809788)

<a id="sym-809873"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::GetParentNode

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.h, строка 15 · prototype

```
UMovieGraphImagePassBaseNode * UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::GetParentNode(UMovieGraphEvaluatedConfig * InConfig) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809793)

Комментарий исходника

```
~ Begin FMovieGraphImagePassBase
```

<a id="sym-809874"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ModifyProjectionMatrixForTiling

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.h, строка 17 · prototype

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ModifyProjectionMatrixForTiling(const UE::MovieGraph::DefaultRenderer::FMovieGraphTilingParams & InTilingParams,const bool bInOrthographic,FMatrix & InOutProjectionMatrix,float & OutDoFSensorScale) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809790)

<a id="sym-809875"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::PostRendererSubmission

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.h, строка 21 · prototype

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::PostRendererSubmission(const UE::MovieGraph::FMovieGraphSampleState & InSampleState,const UE::MovieGraph::DefaultRenderer::FRenderTargetInitParams & InRenderTargetInitParams,FCanvas & InCanvas,const UE::MovieGraph::DefaultRenderer::FCameraInfo & InCameraInfo) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809791)

<a id="sym-809876"></a>

## UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipeline/Public/Graph/Renderers/DisplayClusterMovieGraphPathTracerPass.h, строка 27 · prototype

```
void UE::MovieGraph::Rendering::FDisplayClusterMovieGraphPathTracerPass::ApplyMovieGraphOverridesToSampleState(FMovieGraphSampleState & SampleState) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809792)

<a id="sym-809877"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 23 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 23–40

```
25 Вызывает check(InPropertyHandle->IsValidHandle())
27 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
28 Если (PropertyUtilities == nullptr)
31   Завершает вызов без значения
34 Вызывает Initialize(InPropertyHandle, CustomizationUtils)
36 Если (ShouldShowHeader(InPropertyHandle))
38   Вызывает SetHeader(InPropertyHandle, InHeaderRow, CustomizationUtils)
```

<a id="sym-809878"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 42 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 42–48

```
44 Если (ShouldShowChildren(InPropertyHandle))
46   Вызывает SetChildren(InPropertyHandle, InChildBuilder, CustomizationUtils)
```

<a id="sym-809879"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::GetChildHandleChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 50 · function

```
TSharedPtr<IPropertyHandle> FDisplayClusterMoviePipelineEditorBaseTypeCustomization::GetChildHandleChecked(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FName & ChildPropertyName) const
```

AST · строки 50–57

```
52 Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildPropertyName);
53 Вызывает check(ChildHandle.IsValid())
54 Вызывает check(ChildHandle->IsValidHandle())
56 Возвращает ChildHandle
```

<a id="sym-809880"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 59 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление FillSubstitutionMap с аргументами InPropertyHandle. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает FillSubstitutionMap(InPropertyHandle)
```

<a id="sym-809881"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 64 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 64–74

```
66 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ InPropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-809882"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 76 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление AddAllChildren с аргументами InPropertyHandle, InChildBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает AddAllChildren(InPropertyHandle, InChildBuilder)
```

<a id="sym-809883"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::AddAllChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 81 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::AddAllChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 81–96

```
83 Объявляет — uint32 NumChildren = 0;
84 Вызывает InPropertyHandle->GetNumChildren(NumChildren)
85 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
87   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(ChildIndex);
88   Если (ChildHandle && ChildHandle->IsValidHandle() && !ChildHandle->IsCustomized())
90     Объявляет — FText ChildTooltip = ApplySubstitutions(ChildHandle->GetToolTipText());
91     Вызывает ChildHandle->SetToolTipText(ChildTooltip)
93     Вызывает InChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-809884"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FillSubstitutionMap

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 98 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FillSubstitutionMap(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

AST · строки 98–114

```
100 Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
102   Если (StructProperty->Struct->HasMetaData(DefaultSubstitutionsMetadataKey))
104     Объявляет — const FString DefaultSubstitutions = StructProperty->Struct->GetMetaDataText(DefaultSubstitutionsMetadataKey).ToString();
105     Вызывает ParseSubstitutions(SubstitutionsMap, DefaultSubstitutions)
109 Если (InPropertyHandle->HasMetaData(SubstitutionsMetadataKey))
111   Объявляет — const FString Substitutions = InPropertyHandle->GetProperty()->GetMetaDataText(SubstitutionsMetadataKey).ToString();
112   Вызывает ParseSubstitutions(SubstitutionsMap, Substitutions)
```

<a id="sym-809885"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ParseSubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 116 · function

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ParseSubstitutions(FFormatNamedArguments & OutSubstitutionsMap,const FString & InSubstitutionsStr) const
```

AST · строки 116–138

```
118 Объявляет — TArray<FString> Substitutions;
119 Вызывает InSubstitutionsStr.ParseIntoArray(Substitutions, TEXT(","))
121 Перебор — for (const FString& Substitution : Substitutions)
123   Если (Substitution.Contains(TEXT("=")))
125     Объявляет — FString Key;
126     Объявляет — FString Value;
127     Вызывает Substitution.Split(TEXT("="), &Key, &Value)
128     Если (!OutSubstitutionsMap.Contains(Key.TrimStartAndEnd()))
130       Вызывает OutSubstitutionsMap.Add(Key.TrimStartAndEnd(), FText::FromString(Value.TrimStartAndEnd()))
132     Иначе
134       Записывает в OutSubstitutionsMap[Key.TrimStartAndEnd()] значение FText::FromString(Value.TrimStartAndEnd())
```

<a id="sym-809886"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ApplySubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 140 · function

```
FText FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ApplySubstitutions(const FText & InText) const
```

Возвращает результат FText::Format с аргументами InText, SubstitutionsMap. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает FText::Format(InText, SubstitutionsMap)
```

<a id="sym-809887"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 145 · function

```
bool FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

AST · строки 145–166

```
147 Если (InPropertyHandle->IsValidHandle())
149   Если (InPropertyHandle->HasMetaData(TEXT("ShowOnlyInnerProperties")) || InPropertyHandle->HasMetaData(NoHeaderMetadataKey))
151     Возвращает false
154   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
156     Если (StructProperty->Struct->HasMetaData(NoHeaderMetadataKey))
158       Возвращает false
162   Возвращает true
165 Возвращает false
```

<a id="sym-809888"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 168 · function

```
bool FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

AST · строки 168–189

```
170 Если (InPropertyHandle->IsValidHandle())
172   Если (InPropertyHandle->HasMetaData(HideChildrenMetadataKey))
174     Возвращает false
177   Если (FStructProperty* StructProperty = CastField<FStructProperty>(InPropertyHandle->GetProperty()))
179     Если (StructProperty->Struct->HasMetaData(HideChildrenMetadataKey))
181       Возвращает false
185   Возвращает true
188 Возвращает false
```

<a id="sym-809889"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FindMetaData

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.cpp, строка 191 · function

```
const FString * FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FindMetaData(TSharedPtr<IPropertyHandle> PropertyHandle,const FName & Key) const
```

AST · строки 191–203

```
193 Если (const FString* MetadataValue = PropertyHandle->GetInstanceMetaData(Key))
195   Возвращает MetadataValue
197 Иначе
197   Если (PropertyHandle->HasMetaData(Key))
199     Возвращает &PropertyHandle->GetMetaData(Key)
202 Возвращает nullptr
```

<a id="sym-809890"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 33 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterMoviePipelineEditorBaseTypeCustomization::MakeInstance()
```

AST · строки 33–36

```
35 Возвращает MakeShared<FDisplayClusterMoviePipelineEditorBaseTypeCustomization>()
```

<a id="sym-809891"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 39 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809877)

Комментарий исходника

```
~ IPropertyTypeCustomization interface begin
```

<a id="sym-809892"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 40 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809878)

<a id="sym-809893"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::GetChildHandleChecked

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 45 · prototype

```
TSharedPtr<IPropertyHandle> FDisplayClusterMoviePipelineEditorBaseTypeCustomization::GetChildHandleChecked(const TSharedRef<IPropertyHandle> & InPropertyHandle,const FName & ChildPropertyName) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809879)

Комментарий исходника

```
Gets the child property handle from the specified property handle, and performs checks to ensure the child handle is valid.
```

<a id="sym-809894"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 48 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809880)

Комментарий исходника

```
Initializes the type customization just before specifying the type's header, giving the customization the opportunity to initialize anything before generating the customized UI.
```

<a id="sym-809895"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 51 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809881)

Комментарий исходника

```
Sets the header of the type customization. By default, sets the header to the property's default name and value widget. Override to customize the type's header.
```

<a id="sym-809896"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 54 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809882)

Комментарий исходника

```
Sets the children of the type customization. By default, adds all of the type's children to the customized layout. Override to customize the type's children.
```

<a id="sym-809897"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::AddAllChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 57 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::AddAllChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0810.md#sym-809883)

Комментарий исходника

```
Adds all of the type's children to the customization's child builder.
```

<a id="sym-809898"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FillSubstitutionMap

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 60 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FillSubstitutionMap(const TSharedRef<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0810.md#sym-809884)

Комментарий исходника

```
Fills the substitutiom map to use for any text subsitutions using the metadata of the specified property handle
```

<a id="sym-809899"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ParseSubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 63 · prototype

```
void FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ParseSubstitutions(FFormatNamedArguments & OutSubstitutionsMap,const FString & InSubstitutionsStr) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809885)

Комментарий исходника

```
Parses the specified comma-deliminated substitution string into a list of key-value substitution pairs
```

<a id="sym-809900"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ApplySubstitutions

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 64 · prototype

```
FText FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ApplySubstitutions(const FText & InText) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809886)

<a id="sym-809901"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 67 · prototype

```
bool FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809887)

Комментарий исходника

```
Gets whether the type should display a header when displayed in a details panel. By default, check's the property's metadata for the NoHeader or ShowOnlyInnerProperties specifier.
```

<a id="sym-809902"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 70 · prototype

```
bool FDisplayClusterMoviePipelineEditorBaseTypeCustomization::ShouldShowChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809888)

Комментарий исходника

```
Gets whether the type should display its children when displayed in a details panel. By default, check's the property's metadata for the HideChildren specifier.
```

<a id="sym-809903"></a>

## FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FindMetaData

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorBaseTypeCustomization.h, строка 73 · prototype

```
const FString * FDisplayClusterMoviePipelineEditorBaseTypeCustomization::FindMetaData(TSharedPtr<IPropertyHandle> PropertyHandle,const FName & Key) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809889)

Комментарий исходника

```
Searches the specified property's instanced and default metadata maps for metadata using the specified key
```

<a id="sym-809904"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::FDisplayClusterMoviePipelineEditorNodeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 24 · function

```
FDisplayClusterMoviePipelineEditorNodeSelection::FDisplayClusterMoviePipelineEditorNodeSelection(EOperationMode InMode,const TSharedPtr<IPropertyHandle> & InDCRAPropertyHandle,const TSharedPtr<IPropertyHandle> & InSelectedOptionsHandle)
```

AST · строки 24–33

```
26 Записывает в DCRAPropertyHandle значение InDCRAPropertyHandle
27 Записывает в SelectedOptionsHandle значение InSelectedOptionsHandle
28 Вызывает check(DCRAPropertyHandle.IsValid())
30 Записывает в OperationMode значение InMode
32 Вызывает ResetOptions()
```

<a id="sym-809905"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 35 · function

```
UDisplayClusterConfigurationData * FDisplayClusterMoviePipelineEditorNodeSelection::GetConfigData() const
```

AST · строки 35–50

```
37 Если (DCRAPropertyHandle.IsValid())
39   Объявляет — UObject* CurrentValue = nullptr;
40   Если (FPropertyAccess::Success == DCRAPropertyHandle->GetValue(CurrentValue))
42     Если (ADisplayClusterRootActor* RootActorPtr = Cast<ADisplayClusterRootActor>(CurrentValue))
44       Возвращает RootActorPtr->GetConfigData()
49 Возвращает nullptr
```

<a id="sym-809906"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptionsList

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 52 · function

```
void FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptionsList()
```

AST · строки 52–61

```
54 Вызывает ResetOptions()
56 Если (OptionsComboBox.IsValid())
58   Вызывает OptionsComboBox->ResetOptionsSource(&Options)
59   Вызывает OptionsComboBox->SetIsOpen(false)
```

<a id="sym-809907"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::CreateArrayBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 63 · function

```
void FDisplayClusterMoviePipelineEditorNodeSelection::CreateArrayBuilder(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

AST · строки 63–71

```
66 Объявляет — TSharedRef<FDetailArrayBuilder> ArrayBuilder = MakeShareable(new FDetailArrayBuilder(InPropertyHandle));
67 Вызывает ArrayBuilder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateRaw(this, &FDisplayClusterMoviePipelineEditorNodeSelection::GenerateSelectionWidget))
70 Вызывает InChildBuilder.AddCustomBuilder(ArrayBuilder)
```

<a id="sym-809908"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GetOperationModeFromProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 73 · function

```
FDisplayClusterMoviePipelineEditorNodeSelection::EOperationMode FDisplayClusterMoviePipelineEditorNodeSelection::GetOperationModeFromProperty(FProperty * Property)
```

AST · строки 73–95

```
75 Объявляет — EOperationMode ReturnMode = ClusterNodes;
76 Если (Property)
78   Если (const FString* DefinedMode = Property->FindMetaData(TEXT("ConfigurationMode")))
80     Объявляет — FString ModeLower = (*DefinedMode).ToLower();
81     Вызывает ModeLower.RemoveSpacesInline()
82     Если (ModeLower == TEXT("viewports"))
84       Записывает в ReturnMode значение FDisplayClusterMoviePipelineEditorNodeSelection::EOperationMode::Viewports
86     Иначе
86       Если (ModeLower == TEXT("clusternodes"))
88         Записывает в ReturnMode значение FDisplayClusterMoviePipelineEditorNodeSelection::EOperationMode::ClusterNodes
94 Возвращает ReturnMode
```

<a id="sym-809909"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GenerateSelectionWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 97 · function

```
void FDisplayClusterMoviePipelineEditorNodeSelection::GenerateSelectionWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 97–142

```
100 Объявляет — FText ElementTooltip = FText::GetEmpty();
102 Объявляет — TSharedPtr<IPropertyHandle> ParentArrayHandle = PropertyHandle->GetParentHandle();
103 Если (ParentArrayHandle.IsValid() && ParentArrayHandle->IsValidHandle())
105   Если (const FString* MetaData = ParentArrayHandle->GetInstanceMetaData(NAME_ElementToolTip))
107     Записывает в ElementTooltip значение FText::FromString(*MetaData)
109   Иначе
109     Если (ParentArrayHandle->HasMetaData(NAME_ElementToolTip))
111       Записывает в ElementTooltip значение FText::FromString(ParentArrayHandle->GetMetaData(NAME_ElementToolTip))
113     Иначе
115       Записывает в ElementTooltip значение ParentArrayHandle->GetPropertyDisplayName()
119 Объявляет — IDetailPropertyRow& PropertyRow = ChildrenBuilder.AddProperty(PropertyHandle);
120 Операция — PropertyRow.CustomWidget(false) .NameContent() [ PropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), ElementTooltip) ] .IsEnabled(IsEnabledAttr) .ValueContent() [ SAssignNew(OptionsComboBox, SDisplayClusterMoviePipelineEditorSearchableComboBox) .OptionsSource(&Options) .OnGenerateWidget(this, &FDisplayClusterMoviePipelineEditorNodeSelection::MakeOptionComboWidget) .OnSelectionChanged(this, &FDisplayClusterMoviePipelineEditorNodeSelection::OnOptionSelected, PropertyHandle) .ContentPadding(2) .MaxListHeight(200.0f) .IsEnabled(IsEnabledAttr) .Content() [ SNew(STextBlock) .Text(this, &FDisplayClusterMoviePipelineEditorNodeSelection::GetSelectedOptionText, PropertyHandle) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-809910"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 144 · function

```
void FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptions()
```

AST · строки 144–268

```
146 Если (!bResetOptionsListFunctionInPerformed)
149   Записывает в bResetOptionsListFunctionInPerformed значение true
151   Объявляет — TArray<FString> UsedValues;
152   Объявляет — TArray<FString> ValuesFromCurrentConfig;
158   Объявляет — bool bConfigFullyRead = true;
160   Если (SelectedOptionsHandle.IsValid())
162     Объявляет — const TSharedPtr<IPropertyHandleArray> ArrayOptionsHandle = SelectedOptionsHandle->AsArray();
163     Если (ArrayOptionsHandle.IsValid())
168       Объявляет — UDisplayClusterConfigurationData* ConfigData = GetConfigData();
169       Если (IsValid(ConfigData) && IsValid(ConfigData->Cluster))
173         Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationClusterNode>>& Node : ConfigData->Cluster->Nodes)
175           Если (Node.Key.IsEmpty() || !IsValid(Node.Value))
178             Записывает в bConfigFullyRead значение false
179             Переходит к следующей итерации — continue;
182           Если (OperationMode == ClusterNodes)
184             Вызывает ValuesFromCurrentConfig.Add(Node.Value->GetName())
185             Переходит к следующей итерации — continue;
188           Перебор — for (const TTuple<FString, TObjectPtr<UDisplayClusterConfigurationViewport>>& Viewport : Node.Value->Viewports)
190             Если (Viewport.Key.IsEmpty() || !IsValid(Viewport.Value))
193               Записывает в bConfigFullyRead значение false
194               Переходит к следующей итерации — continue;
198             Вызывает ValuesFromCurrentConfig.Add(Viewport.Value->GetName())
202       Иначе
202         Если (IsValid(ConfigData))
205           Записывает в bConfigFullyRead значение false
207         Иначе
210           Объявляет — uint32 NumElements = 0;
211           Если (FPropertyAccess::Result::Success == ArrayOptionsHandle->GetNumElements(NumElements))
213             Если (NumElements > 0)
215               Вызывает ArrayOptionsHandle->EmptyArray()
221       Объявляет — uint32 NumElements = 0;
222       Если (FPropertyAccess::Result::Success == ArrayOptionsHandle->GetNumElements(NumElements))
224         Цикл — for (int32 ElementIndex = 0; ElementIndex < (int32)NumElements; ElementIndex++)
226           Объявляет — const TSharedRef<IPropertyHandle> ElementHandle = ArrayOptionsHandle->GetElement(ElementIndex);
227           Объявляет — FString StrValue;
228           Если (FPropertyAccess::Result::Success == ElementHandle->GetValue(StrValue))
230             Если (!StrValue.IsEmpty())
235               Если (bConfigFullyRead && ValuesFromCurrentConfig.Find(StrValue) == INDEX_NONE)
240                 Вызывает ArrayOptionsHandle->DeleteItem(ElementIndex)
241                 Операция — NumElements--
242                 Операция — ElementIndex--
244               Иначе
246                 Вызывает UsedValues.AddUnique(StrValue)
255   Вызывает Options.Reset()
258   Перебор — for (const FString& ValueIt : ValuesFromCurrentConfig)
260     Если (UsedValues.Find(ValueIt) == INDEX_NONE)
262       Вызывает Options.Add(MakeShared<FString>(ValueIt))
266   Записывает в bResetOptionsListFunctionInPerformed значение false
```

<a id="sym-809911"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::MakeOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 270 · function

```
TSharedRef<SWidget> FDisplayClusterMoviePipelineEditorNodeSelection::MakeOptionComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 270–276

```
273 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-809912"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::OnOptionSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 278 · function

```
void FDisplayClusterMoviePipelineEditorNodeSelection::OnOptionSelected(TSharedPtr<FString> InValue,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> InPropertyHandle)
```

AST · строки 278–291

```
281 Если (InValue.IsValid())
283   Вызывает check(OptionsComboBox.IsValid())
285   Вызывает InPropertyHandle->SetValue(*InValue)
287   Вызывает ResetOptions()
288   Вызывает OptionsComboBox->ResetOptionsSource(&Options)
289   Вызывает OptionsComboBox->SetIsOpen(false)
```

<a id="sym-809913"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GetSelectedOptionText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.cpp, строка 293 · function

```
FText FDisplayClusterMoviePipelineEditorNodeSelection::GetSelectedOptionText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

AST · строки 293–298

```
295 Объявляет — FString Value;
296 Вызывает InPropertyHandle->GetValue(Value)
297 Возвращает FText::FromString(Value)
```

<a id="sym-809914"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::FDisplayClusterMoviePipelineEditorNodeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 30 · prototype

```
FDisplayClusterMoviePipelineEditorNodeSelection::FDisplayClusterMoviePipelineEditorNodeSelection(EOperationMode InMode,const TSharedPtr<IPropertyHandle> & InDCRAPropertyHandle,const TSharedPtr<IPropertyHandle> & InSelectedOptionsHandle)
```

[Разбор связанной реализации](symbols-0810.md#sym-809904)

<a id="sym-809915"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::~FDisplayClusterMoviePipelineEditorNodeSelection

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 32 · function

```
FDisplayClusterMoviePipelineEditorNodeSelection::~FDisplayClusterMoviePipelineEditorNodeSelection()
```

AST · строки 32–36

```
34 Вызывает OptionsComboBox.Reset()
35 Вызывает Options.Reset()
```

<a id="sym-809916"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GetConfigData

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 39 · prototype

```
UDisplayClusterConfigurationData * FDisplayClusterMoviePipelineEditorNodeSelection::GetConfigData() const
```

[Разбор связанной реализации](symbols-0810.md#sym-809905)

Комментарий исходника

```
Gets the cluster configuration data object of the root actor being edited by the current details panel
```

<a id="sym-809917"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::CreateArrayBuilder

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 42 · prototype

```
void FDisplayClusterMoviePipelineEditorNodeSelection::CreateArrayBuilder(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder)
```

[Разбор связанной реализации](symbols-0810.md#sym-809907)

Комментарий исходника

```
Creates the child array builder that will be used to construct the cluster item selection array elements for the details panel
```

<a id="sym-809918"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::IsEnabled

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 45 · function

```
FDisplayClusterMoviePipelineEditorNodeSelection & FDisplayClusterMoviePipelineEditorNodeSelection::IsEnabled(const TAttribute<bool> & InIsEnabled)
```

Границы Ctags · строки 45–49

```
47 Записывает в IsEnabledAttr значение InIsEnabled
48 Возвращает *this
```

<a id="sym-809919"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GetOperationModeFromProperty

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 52 · prototype

```
EOperationMode FDisplayClusterMoviePipelineEditorNodeSelection::GetOperationModeFromProperty(FProperty * Property)
```

[Разбор связанной реализации](symbols-0810.md#sym-809908)

Комментарий исходника

```
Inspects the specified property's metadata to determine if the node selection array should show cluster nodes or viewports in its dropdown lists
```

<a id="sym-809920"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptionsList

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 54 · prototype

```
void FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptionsList()
```

[Разбор связанной реализации](symbols-0810.md#sym-809906)

<a id="sym-809921"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GenerateSelectionWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 58 · prototype

```
void FDisplayClusterMoviePipelineEditorNodeSelection::GenerateSelectionWidget(TSharedRef<IPropertyHandle> PropertyHandle,int32 ArrayIndex,IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0810.md#sym-809909)

Комментарий исходника

```
Generates a widget to display the currently selected cluster item for the specified element in the array widget and adds it to the details panel
```

<a id="sym-809922"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptions

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 61 · prototype

```
void FDisplayClusterMoviePipelineEditorNodeSelection::ResetOptions()
```

[Разбор связанной реализации](symbols-0810.md#sym-809910)

Комментарий исходника

```
Resets the list of cluster items to display in the dropdown lists for each element of the array widget
```

<a id="sym-809923"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::MakeOptionComboWidget

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 64 · prototype

```
TSharedRef<SWidget> FDisplayClusterMoviePipelineEditorNodeSelection::MakeOptionComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0810.md#sym-809911)

Комментарий исходника

```
Constructs the text widget to display in the dropdown menu for the specified item
```

<a id="sym-809924"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::OnOptionSelected

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 67 · prototype

```
void FDisplayClusterMoviePipelineEditorNodeSelection::OnOptionSelected(TSharedPtr<FString> InValue,ESelectInfo::Type SelectInfo,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0810.md#sym-809912)

Комментарий исходника

```
Raised when an item within the dropdown menu is selected
```

<a id="sym-809925"></a>

## FDisplayClusterMoviePipelineEditorNodeSelection::GetSelectedOptionText

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorNodeSelection.h, строка 70 · prototype

```
FText FDisplayClusterMoviePipelineEditorNodeSelection::GetSelectedOptionText(TSharedRef<IPropertyHandle> InPropertyHandle) const
```

[Разбор связанной реализации](symbols-0810.md#sym-809913)

Комментарий исходника

```
Gets the display text for the currently selected item of the element in the array widget
```

<a id="sym-809926"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.cpp, строка 22 · function

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 22–38

```
24 Вызывает FDisplayClusterMoviePipelineEditorBaseTypeCustomization::Initialize(InPropertyHandle, CustomizationUtils)
26 Объявляет — TSharedPtr<IPropertyHandle> DCRootActorHandle = GET_CHILD_HANDLE(FDisplayClusterMoviePipelineConfiguration, DCRootActor);
27 Вызывает check(DCRootActorHandle.IsValid())
29 Вызывает DCRootActorHandle->SetOnPropertyValueChanged( FSimpleDelegate::CreateSP( this, &FDisplayClusterMoviePipelineEditorSettingsCustomization::OnRootActorReferencedPropertyValueChanged, DCRootActorHandle))
33 Объявляет — TSharedPtr<IPropertyHandle> AllowedViewportNamesListHandle = GET_CHILD_HANDLE(FDisplayClusterMoviePipelineConfiguration, AllowedViewportNamesList);
34 Вызывает check(AllowedViewportNamesListHandle)
35 Вызывает AllowedViewportNamesListHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FDisplayClusterMoviePipelineEditorSettingsCustomization::OnAllowedViewportNamesListHandleChanged))
37 Записывает в NodeSelection значение MakeShared<FDisplayClusterMoviePipelineEditorNodeSelection>(FDisplayClusterMoviePipelineEditorNodeSelection::EOperationMode::Viewports, DCRootActorHandle, AllowedViewportNamesListHandle)
```

<a id="sym-809927"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::OnAllowedViewportNamesListHandleChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.cpp, строка 40 · function

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::OnAllowedViewportNamesListHandleChanged()
```

AST · строки 40–46

```
42 Если (NodeSelection.IsValid())
44   Вызывает NodeSelection->ResetOptionsList()
```

<a id="sym-809928"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::OnRootActorReferencedPropertyValueChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.cpp, строка 47 · function

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::OnRootActorReferencedPropertyValueChanged(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 47–81

```
49 Объявляет — UObject* CurrentValue = nullptr;
50 Если (PropertyHandle.IsValid() && FPropertyAccess::Success == PropertyHandle->GetValue(CurrentValue) && !CurrentValue)
73   Завершает вызов без значения
77 Если (NodeSelection.IsValid())
79   Вызывает NodeSelection->ResetOptionsList()
```

<a id="sym-809929"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.cpp, строка 83 · function

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 83–97

```
85 Объявляет — FText ElementTooltip = FText::GetEmpty();
87 Объявляет — TSharedPtr<IPropertyHandle> ParentArrayHandle = InPropertyHandle->GetParentHandle();
88 Если (ParentArrayHandle.IsValid() && ParentArrayHandle->IsValidHandle())
90   Записывает в ElementTooltip значение ParentArrayHandle->GetPropertyDisplayName()
93 Операция — InHeaderRow.NameContent() [ InPropertyHandle->CreatePropertyNameWidget(FText::GetEmpty(), ElementTooltip) ]
```

<a id="sym-809930"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.cpp, строка 99 · function

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 99–134

```
101 Объявляет — TSharedPtr<IPropertyHandle> DCRootActorHandle = GET_CHILD_HANDLE(FDisplayClusterMoviePipelineConfiguration, DCRootActor);
102 Объявляет — TSharedPtr<IPropertyHandle> UseViewportResolutionsHandle = GET_CHILD_HANDLE(FDisplayClusterMoviePipelineConfiguration, bUseViewportResolutions);
103 Объявляет — TSharedPtr<IPropertyHandle> IsRenderAllViewportsHandle = GET_CHILD_HANDLE(FDisplayClusterMoviePipelineConfiguration, bRenderAllViewports);
104 Объявляет — TSharedPtr<IPropertyHandle> ArrayHandle = GET_CHILD_HANDLE(FDisplayClusterMoviePipelineConfiguration, AllowedViewportNamesList);
106 Вызывает InChildBuilder.AddProperty(DCRootActorHandle.ToSharedRef())
107 Вызывает InChildBuilder.AddProperty(UseViewportResolutionsHandle.ToSharedRef())
108 Вызывает InChildBuilder.AddProperty(IsRenderAllViewportsHandle.ToSharedRef())
110 Если (NodeSelection.IsValid())
112   Объявляет — const TAttribute<bool> IsEnabledEditCondition = TAttribute<bool>::Create([this, IsRenderAllViewportsHandle, DCRootActorHandle]() { bool bIsRenderAllViewportsHandleValue = false; const bool bRenderAllViewports = IsRenderAllViewportsHandle.IsValid() && FPropertyAccess::Success == IsRenderAllViewportsHandle->GetValue(bIsRenderAllViewportsHandleValue) && bIsRenderAllViewportsHandleValue; UObject* DCRootActorHandleValue = nullptr; const bool bHasRootActor = DCRootActorHandle.IsValid() && FPropertyAccess::Success == DCRootActorHandle->GetValue(DCRootActorHandleValue) && DCRootActorHandleValue; return !bRenderAllViewports && bHasRootActor; });
129   Вызывает ArrayHandle->SetInstanceMetaData(FDisplayClusterMoviePipelineEditorNodeSelection::NAME_ElementToolTip, ArrayHandle->GetPropertyDisplayName().ToString())
131   Вызывает NodeSelection->IsEnabled(IsEnabledEditCondition)
132   Вызывает NodeSelection->CreateArrayBuilder(ArrayHandle.ToSharedRef(), InChildBuilder)
```

<a id="sym-809931"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::SetChildren::__anon42b48dcf0102

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.cpp, строка 113 · function

```
FDisplayClusterMoviePipelineEditorSettingsCustomization::SetChildren::__anon42b48dcf0102()
```

Лямбда AST · строки 113–127

```
112 Захват лямбды — [this, IsRenderAllViewportsHandle, DCRootActorHandle]
114 Объявляет — bool bIsRenderAllViewportsHandleValue = false;
115 Объявляет — const bool bRenderAllViewports = IsRenderAllViewportsHandle.IsValid() && FPropertyAccess::Success == IsRenderAllViewportsHandle->GetValue(bIsRenderAllViewportsHandleValue) && bIsRenderAllViewportsHandleValue;
120 Объявляет — UObject* DCRootActorHandleValue = nullptr;
121 Объявляет — const bool bHasRootActor = DCRootActorHandle.IsValid() && FPropertyAccess::Success == DCRootActorHandle->GetValue(DCRootActorHandleValue) && DCRootActorHandleValue;
126 Возвращает !bRenderAllViewports && bHasRootActor
```

<a id="sym-809932"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::MakeInstance

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.h, строка 13 · function

```
TSharedRef<IPropertyTypeCustomization> FDisplayClusterMoviePipelineEditorSettingsCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FDisplayClusterMoviePipelineEditorSettingsCustomization>()
```

<a id="sym-809933"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::~FDisplayClusterMoviePipelineEditorSettingsCustomization

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.h, строка 18 · function

```
FDisplayClusterMoviePipelineEditorSettingsCustomization::~FDisplayClusterMoviePipelineEditorSettingsCustomization()
```

Передаёт управление NodeSelection.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает NodeSelection.Reset()
```

<a id="sym-809934"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::Initialize

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.h, строка 25 · prototype

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::Initialize(const TSharedRef<IPropertyHandle> & InPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809926)

Комментарий исходника

```
~ FDisplayClusterConfiguratorBaseTypeCustomization overrides begin
```

<a id="sym-809935"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::SetHeader

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.h, строка 26 · prototype

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::SetHeader(const TSharedRef<IPropertyHandle> & InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809929)

<a id="sym-809936"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::SetChildren

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.h, строка 27 · prototype

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::SetChildren(const TSharedRef<IPropertyHandle> & InPropertyHandle,IDetailChildrenBuilder & InChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0810.md#sym-809930)

<a id="sym-809937"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::OnRootActorReferencedPropertyValueChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.h, строка 30 · prototype

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::OnRootActorReferencedPropertyValueChanged(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0810.md#sym-809928)

<a id="sym-809938"></a>

## FDisplayClusterMoviePipelineEditorSettingsCustomization::OnAllowedViewportNamesListHandleChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Details/DisplayClusterMoviePipelineEditorSettingsCustomization.h, строка 31 · prototype

```
void FDisplayClusterMoviePipelineEditorSettingsCustomization::OnAllowedViewportNamesListHandleChanged()
```

[Разбор связанной реализации](symbols-0810.md#sym-809927)

<a id="sym-809939"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMoviePipelineEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-809940"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMoviePipelineEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Plugin-wide log categories
```

<a id="sym-809941"></a>

## FDisplayClusterMoviePipelineEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.cpp, строка 37 · function

```
void FDisplayClusterMoviePipelineEditorModule::StartupModule()
```

Передаёт управление RegisterCustomLayouts без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает RegisterCustomLayouts()
```

<a id="sym-809942"></a>

## FDisplayClusterMoviePipelineEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.cpp, строка 42 · function

```
void FDisplayClusterMoviePipelineEditorModule::ShutdownModule()
```

Передаёт управление UnregisterCustomLayouts без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает UnregisterCustomLayouts()
```

<a id="sym-809943"></a>

## FDisplayClusterMoviePipelineEditorModule::RegisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.cpp, строка 47 · function

```
void FDisplayClusterMoviePipelineEditorModule::RegisterCustomLayouts()
```

AST · строки 47–52

```
49 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
51 Вызывает REGISTER_PROPERTY_LAYOUT(FDisplayClusterMoviePipelineConfiguration, FDisplayClusterMoviePipelineEditorSettingsCustomization)
```

<a id="sym-809944"></a>

## FDisplayClusterMoviePipelineEditorModule::UnregisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.cpp, строка 54 · function

```
void FDisplayClusterMoviePipelineEditorModule::UnregisterCustomLayouts()
```

AST · строки 54–70

```
56 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
58 Перебор — for (const FName& LayoutName : RegisteredClassLayoutNames)
60   Вызывает PropertyModule.UnregisterCustomClassLayout(LayoutName)
63 Перебор — for (const FName& LayoutName : RegisteredPropertyLayoutNames)
65   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(LayoutName)
68 Вызывает RegisteredClassLayoutNames.Empty()
69 Вызывает RegisteredPropertyLayoutNames.Empty()
```

<a id="sym-809945"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.cpp, строка 72 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterMoviePipelineEditorModule,DisplayClusterMoviePipelineEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-809946"></a>

## FDisplayClusterMoviePipelineEditorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.h, строка 15 · prototype

```
void FDisplayClusterMoviePipelineEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809941)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-809947"></a>

## FDisplayClusterMoviePipelineEditorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.h, строка 16 · prototype

```
void FDisplayClusterMoviePipelineEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809942)

<a id="sym-809948"></a>

## FDisplayClusterMoviePipelineEditorModule::RegisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.h, строка 19 · prototype

```
void FDisplayClusterMoviePipelineEditorModule::RegisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0810.md#sym-809943)

<a id="sym-809949"></a>

## FDisplayClusterMoviePipelineEditorModule::UnregisterCustomLayouts

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/DisplayClusterMoviePipelineEditorModule.h, строка 20 · prototype

```
void FDisplayClusterMoviePipelineEditorModule::UnregisterCustomLayouts()
```

[Разбор связанной реализации](symbols-0810.md#sym-809944)

<a id="sym-809950"></a>

## SDisplayClusterMoviePipelineEditorSearchableComboBox::Construct

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Widgets/SDisplayClusterMoviePipelineEditorSearchableComboBox.cpp, строка 8 · function

```
void SDisplayClusterMoviePipelineEditorSearchableComboBox::Construct(const FArguments & InArgs)
```

AST · строки 8–42

```
11 Объявляет — TSharedPtr<SWidget> ButtonContent = InArgs._Content.Widget;
12 Если (InArgs._Content.Widget == SNullWidget::NullWidget)
14   Вызывает SAssignNew(ButtonContent, STextBlock) .Text(NSLOCTEXT("SDisplayClusterMoviePipelineEditorSearchableComboBox", "ContentWarning", "No Content Provided")) .ColorAndOpacity(FLinearColor::Red)
19 Записывает в DisplayClusterOptionsSource значение InArgs._OptionsSource
21 Вызывает SSearchableComboBox::Construct(SSearchableComboBox::FArguments() .ComboBoxStyle(InArgs._ComboBoxStyle) .ButtonStyle(InArgs._ButtonStyle) .ItemStyle(InArgs._ItemStyle) .ContentPadding(InArgs._ContentPadding) .ForegroundColor(InArgs._ForegroundColor) .OptionsSource(InArgs._OptionsSource) .OnSelectionChanged(InArgs._OnSelectionChanged) .OnGenerateWidget(InArgs._OnGenerateWidget) .OnComboBoxOpening(InArgs._OnComboBoxOpening) .CustomScrollbar(InArgs._CustomScrollbar) .InitiallySelectedItem(InArgs._InitiallySelectedItem) .Method(InArgs._Method) .MaxListHeight(InArgs._MaxListHeight) .HasDownArrow(InArgs._HasDownArrow) .SearchVisibility(InArgs._SearchVisibility) .Content() [ ButtonContent.ToSharedRef() ] )
```

<a id="sym-809951"></a>

## SDisplayClusterMoviePipelineEditorSearchableComboBox::ResetOptionsSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Widgets/SDisplayClusterMoviePipelineEditorSearchableComboBox.cpp, строка 44 · function

```
void SDisplayClusterMoviePipelineEditorSearchableComboBox::ResetOptionsSource(const TArray<TSharedPtr<FString>> * NewOptionsSource)
```

AST · строки 44–67

```
46 Если (NewOptionsSource && NewOptionsSource != DisplayClusterOptionsSource)
48   Записывает в DisplayClusterOptionsSource значение NewOptionsSource
49   Вызывает SetOptionsSource(NewOptionsSource)
52 Вызывает RefreshOptions()
57 Объявляет — const TSharedPtr<FString> CurrentSelectedItem = GetSelectedItem();
58 Если (CurrentSelectedItem.IsValid() && DisplayClusterOptionsSource && DisplayClusterOptionsSource->Contains(CurrentSelectedItem))
60   Вызывает SetSelectedItem(CurrentSelectedItem)
62 Иначе
64   Вызывает ClearSelection()
```

<a id="sym-809952"></a>

## SDisplayClusterMoviePipelineEditorSearchableComboBox::SLATE_BEGIN_ARGS

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Widgets/SDisplayClusterMoviePipelineEditorSearchableComboBox.h, строка 17 · function

```
SDisplayClusterMoviePipelineEditorSearchableComboBox::SLATE_BEGIN_ARGS(SDisplayClusterMoviePipelineEditorSearchableComboBox)
```

AST · строки 17–32

```
18 Инициализирует — : _Content() , _ComboBoxStyle(&FAppStyle::Get().GetWidgetStyle<FComboBoxStyle>("ComboBox")) , _ButtonStyle(nullptr) , _ItemStyle(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("ComboBox.Row")) , _ContentPadding(_ComboBoxStyle->ContentPadding) , _ForegroundColor(FSlateColor::UseStyle()) , _OptionsSource() , _OnSelectionChanged() , _OnGenerateWidget() , _InitiallySelectedItem(nullptr) , _Method() , _MaxListHeight(450.0f) , _HasDownArrow(true) , _SearchVisibility()
32 Пустое тело функции.
```

<a id="sym-809953"></a>

## SDisplayClusterMoviePipelineEditorSearchableComboBox::SLATE_DEFAULT_SLOT

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Widgets/SDisplayClusterMoviePipelineEditorSearchableComboBox.h, строка 35 · prototype

```
SDisplayClusterMoviePipelineEditorSearchableComboBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

Комментарий исходника

```
Slot for this button's content (optional)
```

<a id="sym-809954"></a>

## SDisplayClusterMoviePipelineEditorSearchableComboBox::ResetOptionsSource

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Private/Widgets/SDisplayClusterMoviePipelineEditorSearchableComboBox.h, строка 88 · prototype

```
void SDisplayClusterMoviePipelineEditorSearchableComboBox::ResetOptionsSource(const TArray<TSharedPtr<FString>> * NewOptionsSource=nullptr)
```

[Разбор связанной реализации](symbols-0810.md#sym-809951)

Комментарий исходника

```
Reset the source in the Combo Box List. The options source is intelligently refreshed based on if the Source is the same or not.

@param NewOptionsSource The options data to use. If null the original will be used.
```

<a id="sym-809955"></a>

## IDisplayClusterMoviePipelineEditor::~IDisplayClusterMoviePipelineEditor

Plugins/Runtime/nDisplay/Source/DisplayClusterMoviePipelineEditor/Public/IDisplayClusterMoviePipelineEditor.h, строка 16 · prototype

```
IDisplayClusterMoviePipelineEditor::~IDisplayClusterMoviePipelineEditor()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-809956"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogDisplayClusterMultiUser)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-809957"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDisplayClusterMultiUser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Module-wide log categories
```

<a id="sym-809958"></a>

## FDisplayClusterMultiUserManager::FDisplayClusterMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.cpp, строка 18 · function

```
FDisplayClusterMultiUserManager::FDisplayClusterMultiUserManager()
```

AST · строки 18–30

```
20 Объявляет — const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
21 Если (ConcertSyncClient.IsValid())
23   Объявляет — IConcertClientTransactionBridge* Bridge = ConcertSyncClient->GetTransactionBridge();
24   Вызывает check(Bridge != nullptr)
26   Вызывает Bridge->RegisterTransactionFilter(NDISPLAY_MULTIUSER_TRANSACTION_FILTER, FOnFilterTransactionDelegate::CreateRaw(this, &FDisplayClusterMultiUserManager::ShouldObjectBeTransacted))
28   Вызывает Bridge->OnApplyTransaction().AddRaw(this, &FDisplayClusterMultiUserManager::OnApplyRemoteTransaction)
```

<a id="sym-809959"></a>

## FDisplayClusterMultiUserManager::~FDisplayClusterMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.cpp, строка 32 · function

```
FDisplayClusterMultiUserManager::~FDisplayClusterMultiUserManager()
```

AST · строки 32–43

```
34 Объявляет — const TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser"));
35 Если (ConcertSyncClient.IsValid())
37   Объявляет — IConcertClientTransactionBridge* Bridge = ConcertSyncClient->GetTransactionBridge();
38   Вызывает check(Bridge != nullptr)
40   Вызывает Bridge->UnregisterTransactionFilter(NDISPLAY_MULTIUSER_TRANSACTION_FILTER)
41   Вызывает Bridge->OnApplyTransaction().RemoveAll(this)
```

<a id="sym-809960"></a>

## FDisplayClusterMultiUserManager::OnApplyRemoteTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.cpp, строка 45 · function

```
void FDisplayClusterMultiUserManager::OnApplyRemoteTransaction(ETransactionNotification Notification,const bool bIsSnapshot)
```

AST · строки 45–56

```
47 Объявляет — IDisplayClusterConfiguration& Config = IDisplayClusterConfiguration::Get();
48 Если (Notification == ETransactionNotification::Begin && bIsSnapshot)
50   Вызывает Config.SetIsSnapshotTransacting(true)
52 Иначе
52   Если (bIsSnapshot)
54     Вызывает Config.SetIsSnapshotTransacting(false)
```

<a id="sym-809961"></a>

## FDisplayClusterMultiUserManager::ShouldObjectBeTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.cpp, строка 58 · function

```
ETransactionFilterResult FDisplayClusterMultiUserManager::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs)
```

AST · строки 58–73

```
60 Если (const UObject* ObjectToFilter = FilterArgs.ObjectToFilter)
62   Объявляет — const bool bIsValidObjectType = ObjectToFilter->IsA<UDisplayClusterConfigurationData_Base>() || ObjectToFilter->IsA<UDataLayerInstance>();
63   Объявляет — const bool bIsPersistent = !ObjectToFilter->IsTemplate() && !ObjectToFilter->HasAnyFlags(RF_Transient) && FilterArgs.Package != GetTransientPackage();
64   Если ((bIsValidObjectType && bIsPersistent) || ObjectToFilter->GetClass()->HasMetaData(TEXT("DisplayClusterMultiUserInclude")))
67     Вызывает UE_LOGF(LogDisplayClusterMultiUser, Log, "FDisplayClusterMultiUser transaction for object: %ls", *ObjectToFilter->GetName())
68     Возвращает ETransactionFilterResult::IncludeObject
72 Возвращает ETransactionFilterResult::UseDefault
```

<a id="sym-809962"></a>

## FDisplayClusterMultiUserManager::FDisplayClusterMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.h, строка 17 · prototype

```
FDisplayClusterMultiUserManager::FDisplayClusterMultiUserManager()
```

[Разбор связанной реализации](symbols-0810.md#sym-809958)

<a id="sym-809963"></a>

## FDisplayClusterMultiUserManager::~FDisplayClusterMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.h, строка 18 · prototype

```
FDisplayClusterMultiUserManager::~FDisplayClusterMultiUserManager()
```

[Разбор связанной реализации](symbols-0810.md#sym-809959)

<a id="sym-809964"></a>

## FDisplayClusterMultiUserManager::OnApplyRemoteTransaction

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.h, строка 21 · prototype

```
void FDisplayClusterMultiUserManager::OnApplyRemoteTransaction(ETransactionNotification Notification,const bool bIsSnapshot)
```

[Разбор связанной реализации](symbols-0810.md#sym-809960)

<a id="sym-809965"></a>

## FDisplayClusterMultiUserManager::ShouldObjectBeTransacted

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserManager.h, строка 22 · prototype

```
ETransactionFilterResult FDisplayClusterMultiUserManager::ShouldObjectBeTransacted(const FConcertTransactionFilterArgs & FilterArgs)
```

[Разбор связанной реализации](symbols-0810.md#sym-809961)

<a id="sym-809966"></a>

## FDisplayClusterMultiUserModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserModule.cpp, строка 11 · function

```
void FDisplayClusterMultiUserModule::StartupModule()
```

AST · строки 11–17

```
13 Записывает в MultiUserManager значение MakeUnique<FDisplayClusterMultiUserManager>()
14 Ветка препроцессора — #if WITH_EDITOR
15   Записывает в MediaAssetMUManager значение MakeUnique<FMediaAssetMultiUserManager>()
```

<a id="sym-809967"></a>

## FDisplayClusterMultiUserModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserModule.cpp, строка 19 · function

```
void FDisplayClusterMultiUserModule::ShutdownModule()
```

AST · строки 19–25

```
21 Вызывает MultiUserManager.Reset()
22 Ветка препроцессора — #if WITH_EDITOR
23   Вызывает MediaAssetMUManager.Reset()
```

<a id="sym-809968"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterMultiUserModule,DisplayClusterMultiUser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-809969"></a>

## FDisplayClusterMultiUserModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserModule.h, строка 17 · prototype

```
void FDisplayClusterMultiUserModule::StartupModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809966)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-809970"></a>

## FDisplayClusterMultiUserModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/DisplayClusterMultiUserModule.h, строка 18 · prototype

```
void FDisplayClusterMultiUserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809967)

<a id="sym-809971"></a>

## FMediaAssetMultiUserManager::FMediaAssetMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.cpp, строка 13 · function

```
FMediaAssetMultiUserManager::FMediaAssetMultiUserManager()
```

AST · строки 13–29

```
15 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IConcertSyncClientModule::Get().GetClient(TEXT("MultiUser")))
17   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
18   Вызывает ConcertClient->OnSessionStartup().AddRaw(this, &FMediaAssetMultiUserManager::Register)
19   Вызывает ConcertClient->OnSessionShutdown().AddRaw(this, &FMediaAssetMultiUserManager::Unregister)
21   Если (TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession())
23     Вызывает Register(ConcertClientSession.ToSharedRef())
27 Объявляет — IMediaAssetsModule& MediaAssetsModule = FModuleManager::Get().LoadModuleChecked<IMediaAssetsModule>("MediaAssets");
28 Записывает в OnMediaPlateStateChangedHandle значение MediaAssetsModule.RegisterOnMediaStateChangedEvent(IMediaAssetsModule::FMediaStateChangedDelegate::FDelegate::CreateRaw(this, &FMediaAssetMultiUserManager::OnMediaPlateStateChanged))
```

<a id="sym-809972"></a>

## FMediaAssetMultiUserManager::~FMediaAssetMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.cpp, строка 32 · function

```
FMediaAssetMultiUserManager::~FMediaAssetMultiUserManager()
```

AST · строки 32–36

```
34 Объявляет — IMediaAssetsModule& MediaAssetsModule = FModuleManager::Get().GetModuleChecked<IMediaAssetsModule>("MediaAssets");
35 Вызывает MediaAssetsModule.UnregisterOnMediaStateChangedEvent(OnMediaPlateStateChangedHandle)
```

<a id="sym-809973"></a>

## FMediaAssetMultiUserManager::Register

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.cpp, строка 38 · function

```
void FMediaAssetMultiUserManager::Register(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 38–42

```
40 Записывает в ConcertSession значение InSession
41 Вызывает InSession->RegisterCustomEventHandler<FConcertMediaStateChangedEvent>(this, &FMediaAssetMultiUserManager::OnStateChangedEvent)
```

<a id="sym-809974"></a>

## FMediaAssetMultiUserManager::Unregister

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.cpp, строка 44 · function

```
void FMediaAssetMultiUserManager::Unregister(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 44–51

```
46 Если (TSharedPtr<IConcertClientSession> ConcertSessionPinned = ConcertSession.Pin())
48   Вызывает ConcertSessionPinned->UnregisterCustomEventHandler<FConcertMediaStateChangedEvent>(this)
50 Вызывает ConcertSession.Reset()
```

<a id="sym-809975"></a>

## FMediaAssetMultiUserManager::OnStateChangedEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.cpp, строка 53 · function

```
void FMediaAssetMultiUserManager::OnStateChangedEvent(const FConcertSessionContext & InConcertSessionContext,const FConcertMediaStateChangedEvent & InEvent)
```

AST · строки 53–57

```
55 Объявляет — IMediaAssetsModule& MediaAssetsModule = FModuleManager::Get().LoadModuleChecked<IMediaAssetsModule>("MediaAssets");
56 Вызывает MediaAssetsModule.BroadcastOnMediaStateChangedEvent(InEvent.ActorsPathNames, InEvent.State, true /* Broadcast came from a remote endpoint. */)
```

<a id="sym-809976"></a>

## FMediaAssetMultiUserManager::OnMediaPlateStateChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.cpp, строка 59 · function

```
void FMediaAssetMultiUserManager::OnMediaPlateStateChanged(const TArray<FString> & InActorsPathNames,uint8 InEnumState,bool bRemoteBroadcast)
```

AST · строки 59–75

```
62 Если (bRemoteBroadcast)
64   Завершает вызов без значения
67 Если (TSharedPtr<IConcertClientSession> ConcertSessionPinned = ConcertSession.Pin())
69   Объявляет — TArray<FGuid> ClientIds = ConcertSessionPinned->GetSessionClientEndpointIds();
70   Объявляет — FConcertMediaStateChangedEvent EventData;
71   Записывает в EventData.ActorsPathNames значение InActorsPathNames
72   Записывает в EventData.State значение InEnumState
73   Вызывает ConcertSessionPinned->SendCustomEvent(EventData, ClientIds, EConcertMessageFlags::ReliableOrdered | EConcertMessageFlags::UniqueId)
```

<a id="sym-809977"></a>

## FMediaAssetMultiUserManager::FMediaAssetMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.h, строка 39 · prototype

```
FMediaAssetMultiUserManager::FMediaAssetMultiUserManager()
```

[Разбор связанной реализации](symbols-0810.md#sym-809971)

<a id="sym-809978"></a>

## FMediaAssetMultiUserManager::~FMediaAssetMultiUserManager

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.h, строка 41 · prototype

```
FMediaAssetMultiUserManager::~FMediaAssetMultiUserManager()
```

[Разбор связанной реализации](symbols-0810.md#sym-809972)

<a id="sym-809979"></a>

## FMediaAssetMultiUserManager::Register

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.h, строка 46 · prototype

```
void FMediaAssetMultiUserManager::Register(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0810.md#sym-809973)

Комментарий исходника

```
Subscribes to the relevant Concert Sync events.
```

<a id="sym-809980"></a>

## FMediaAssetMultiUserManager::Unregister

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.h, строка 51 · prototype

```
void FMediaAssetMultiUserManager::Unregister(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0810.md#sym-809974)

Комментарий исходника

```
Unsubscribes from concert sync events.
```

<a id="sym-809981"></a>

## FMediaAssetMultiUserManager::OnStateChangedEvent

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.h, строка 56 · prototype

```
void FMediaAssetMultiUserManager::OnStateChangedEvent(const FConcertSessionContext & InConcertSessionContext,const FConcertMediaStateChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0810.md#sym-809975)

Комментарий исходника

```
Reacts to changes in Media Plate from remove endpoints and forwards it to local Media Plates.
```

<a id="sym-809982"></a>

## FMediaAssetMultiUserManager::OnMediaPlateStateChanged

Plugins/Runtime/nDisplay/Source/DisplayClusterMultiUser/Private/MediaAssetMultiUserManager.h, строка 62 · prototype

```
void FMediaAssetMultiUserManager::OnMediaPlateStateChanged(const TArray<FString> & InNameId,uint8 InEnumState,bool bRemoteBroadcast)
```

[Разбор связанной реализации](symbols-0810.md#sym-809976)

Комментарий исходника

```
Called when Media Plate broadcasts state change events and sends a custom event to remote endpoints.
bRemoteBroadcast identifies if event came from the remote endpoint or broadcasted locally.
```

<a id="sym-809983"></a>

## FDisplayClusterOperatorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 23 · function

```
void FDisplayClusterOperatorModule::StartupModule()
```

AST · строки 23–32

```
25 Записывает в OperatorViewModel значение MakeShared<FDisplayClusterOperatorViewModel>()
26 Записывает в OperatorToolBarExtensibilityManager значение MakeShared<FExtensibilityManager>()
27 Записывает в OperatorMenuExtensibilityManager значение MakeShared<FExtensibilityManager>()
29 Вызывает FDisplayClusterOperatorStyle::Get()
31 Вызывает RegisterTabSpawners()
```

<a id="sym-809984"></a>

## FDisplayClusterOperatorModule::ShutdownModule

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 34 · function

```
void FDisplayClusterOperatorModule::ShutdownModule()
```

Передаёт управление UnregisterTabSpawners без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает UnregisterTabSpawners()
```

<a id="sym-809985"></a>

## FDisplayClusterOperatorModule::RegisterApp

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 39 · function

```
FDelegateHandle FDisplayClusterOperatorModule::RegisterApp(const FOnGetAppInstance & InGetAppInstanceDelegate)
```

AST · строки 39–44

```
41 Объявляет — const FDelegateHandle Handle = InGetAppInstanceDelegate.GetHandle();
42 Вызывает RegisteredApps.Add(Handle, InGetAppInstanceDelegate)
43 Возвращает Handle
```

<a id="sym-809986"></a>

## FDisplayClusterOperatorModule::UnregisterApp

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 46 · function

```
void FDisplayClusterOperatorModule::UnregisterApp(const FDelegateHandle & InHandle)
```

AST · строки 46–50

```
48 Вызывает AppUnregisteredEvent.Broadcast(InHandle)
49 Вызывает RegisteredApps.Remove(InHandle)
```

<a id="sym-809987"></a>

## FDisplayClusterOperatorModule::GetOperatorViewModel

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 52 · function

```
TSharedRef<IDisplayClusterOperatorViewModel> FDisplayClusterOperatorModule::GetOperatorViewModel()
```

Возвращает результат OperatorViewModel.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает OperatorViewModel.ToSharedRef()
```

<a id="sym-809988"></a>

## FDisplayClusterOperatorModule::GetPrimaryOperatorExtensionId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 57 · function

```
FName FDisplayClusterOperatorModule::GetPrimaryOperatorExtensionId()
```

AST · строки 57–60

```
59 Возвращает SDisplayClusterOperatorPanel::PrimaryTabExtensionId
```

<a id="sym-809989"></a>

## FDisplayClusterOperatorModule::GetAuxilliaryOperatorExtensionId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 62 · function

```
FName FDisplayClusterOperatorModule::GetAuxilliaryOperatorExtensionId()
```

AST · строки 62–65

```
64 Возвращает SDisplayClusterOperatorPanel::AuxilliaryTabExtensionId
```

<a id="sym-809990"></a>

## FDisplayClusterOperatorModule::GetDetailsTabId

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 67 · function

```
FName FDisplayClusterOperatorModule::GetDetailsTabId()
```

AST · строки 67–70

```
69 Возвращает SDisplayClusterOperatorPanel::DetailsTabId
```

<a id="sym-809991"></a>

## FDisplayClusterOperatorModule::GetRootActorLevelInstances

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 72 · function

```
void FDisplayClusterOperatorModule::GetRootActorLevelInstances(TArray<ADisplayClusterRootActor * > & OutRootActorInstances)
```

AST · строки 72–86

```
74 Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
75 Если (World)
77   Цикл — for (TActorIterator<ADisplayClusterRootActor> Iter(World); Iter; ++Iter)
79     Объявляет — ADisplayClusterRootActor* RootActor = *Iter;
80     Если (IsValid(RootActor))
82       Вызывает OutRootActorInstances.Add(RootActor)
```

<a id="sym-809992"></a>

## FDisplayClusterOperatorModule::ToggleDrawer

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 88 · function

```
void FDisplayClusterOperatorModule::ToggleDrawer(const FName DrawerId)
```

AST · строки 88–94

```
90 Если (ActiveOperatorPanel.IsValid())
92   Вызывает ActiveOperatorPanel.Pin()->ToggleDrawer(DrawerId)
```

<a id="sym-809993"></a>

## FDisplayClusterOperatorModule::ForceDismissDrawers

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 96 · function

```
void FDisplayClusterOperatorModule::ForceDismissDrawers()
```

AST · строки 96–102

```
98 Если (ActiveOperatorPanel.IsValid())
100   Вызывает ActiveOperatorPanel.Pin()->ForceDismissDrawers()
```

<a id="sym-809994"></a>

## FDisplayClusterOperatorModule::RegisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 104 · function

```
void FDisplayClusterOperatorModule::RegisterTabSpawners()
```

AST · строки 104–112

```
107 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(OperatorPanelTabName, FOnSpawnTab::CreateRaw(this, &FDisplayClusterOperatorModule::SpawnOperatorPanelTab)) .SetDisplayName(LOCTEXT("TabDisplayName", "In-Camera VFX")) .SetTooltipText(LOCTEXT("TabTooltip", "Open the In-Camera VFX tab.")) .SetIcon(FSlateIcon(FDisplayClusterOperatorStyle::Get().GetStyleSetName(), (TEXT("OperatorPanel.Icon")))) .SetGroup(WorkspaceMenu::GetMenuStructure().GetLevelEditorVirtualProductionCategory())
```

<a id="sym-809995"></a>

## FDisplayClusterOperatorModule::UnregisterTabSpawners

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 114 · function

```
void FDisplayClusterOperatorModule::UnregisterTabSpawners()
```

AST · строки 114–117

```
116 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(OperatorPanelTabName)
```

<a id="sym-809996"></a>

## FDisplayClusterOperatorModule::SpawnOperatorPanelTab

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 119 · function

```
TSharedRef<SDockTab> FDisplayClusterOperatorModule::SpawnOperatorPanelTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 119–129

```
121 Объявляет — const TSharedRef<SDockTab> MajorTab = SNew(SDockTab) .TabRole(ETabRole::MajorTab) .IconColor(FDisplayClusterOperatorStyle::Get().GetColor(TEXT("OperatorPanel.AssetColor"))) .OnTabClosed_Raw(this, &FDisplayClusterOperatorModule::OnOperatorPanelTabClosed);
126 Вызывает MajorTab->SetContent(SAssignNew(ActiveOperatorPanel, SDisplayClusterOperatorPanel, OperatorViewModel->CreateTabManager(MajorTab), SpawnTabArgs.GetOwnerWindow()))
128 Возвращает MajorTab
```

<a id="sym-809997"></a>

## FDisplayClusterOperatorModule::OnOperatorPanelTabClosed

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 131 · function

```
void FDisplayClusterOperatorModule::OnOperatorPanelTabClosed(TSharedRef<SDockTab> Tab)
```

AST · строки 131–137

```
133 Вызывает OperatorViewModel->ResetTabManager()
134 Вызывает OperatorViewModel->SetRootActor(nullptr)
136 Вызывает ActiveOperatorPanel.Reset()
```

<a id="sym-809998"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.cpp, строка 139 · prototype

```
IMPLEMENT_MODULE(FDisplayClusterOperatorModule,DisplayClusterOperator)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-809999"></a>

## FDisplayClusterOperatorModule::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 19 · prototype

```
FDisplayClusterOperatorModule::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAppUnregistered,const FDelegateHandle &) const
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAppUnregistered,const FDelegateHandle &) const. Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-810000"></a>

## FDisplayClusterOperatorModule::StartupModule

Plugins/Runtime/nDisplay/Source/DisplayClusterOperator/Private/DisplayClusterOperatorModule.h, строка 26 · prototype

```
void FDisplayClusterOperatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0810.md#sym-809983)

Комментарий исходника

```
~ IModuleInterface interface
```

