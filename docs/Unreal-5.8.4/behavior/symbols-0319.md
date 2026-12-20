# Записи 318001–319000

[По модулям](README.md) · [Предыдущий том](symbols-0318.md) · [Следующий том](symbols-0320.md)

<a id="sym-318001"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicMessagingTransportModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FQuicMessagingTransportModule,QuicMessagingTransport)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-318002"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicMessagingTransportPrivate.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogQuicMessagingTransport)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-318003"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicMessagingTransportPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogQuicMessagingTransport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-318004"></a>

## FQuicQueues::ConsumeMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicQueues.cpp, строка 6 · function

```
void FQuicQueues::ConsumeMessages()
```

AST · строки 6–20

```
8 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
10 Если (CurrentTime < (LastConsumed + ConsumeInterval.GetTotalSeconds()))
12   Завершает вызов без значения
15 Вызывает ConsumeInboundMessages()
16 Вызывает ProcessInboundBuffers()
17 Вызывает ConsumeOutboundMessages()
19 Записывает в LastConsumed значение FPlatformTime::Seconds()
```

<a id="sym-318005"></a>

## FQuicQueues::FQuicQueues

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicQueues.h, строка 17 · prototype

```
FQuicQueues::FQuicQueues()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-318006"></a>

## FQuicQueues::~FQuicQueues

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicQueues.h, строка 19 · prototype

```
FQuicQueues::~FQuicQueues()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-318007"></a>

## FQuicQueues::ConsumeMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicQueues.h, строка 27 · prototype

```
void FQuicQueues::ConsumeMessages()
```

[Разбор связанной реализации](symbols-0319.md#sym-318004)

Комментарий исходника

```
Periodically called to consume local inbound and outbound messages.
Consumes messages every ConsumeInterval microseconds.
```

<a id="sym-318008"></a>

## FQuicQueues::ConsumeInboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicQueues.h, строка 35 · prototype

```
void FQuicQueues::ConsumeInboundMessages()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-318009"></a>

## FQuicQueues::ProcessInboundBuffers

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicQueues.h, строка 41 · prototype

```
void FQuicQueues::ProcessInboundBuffers()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-318010"></a>

## FQuicQueues::ConsumeOutboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicQueues.h, строка 47 · prototype

```
void FQuicQueues::ConsumeOutboundMessages()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-318011"></a>

## FQuicServer::StartEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 8 · function

```
void FQuicServer::StartEndpoint()
```

AST · строки 8–57

```
10 Объявляет — QUIC_STATUS Status;
12 Объявляет — const QUIC_ADDR Address = GetAddressFromEndpoint(Endpoint);
17 Если (QUIC_FAILED(Status = MsQuic->ListenerOpen(Registration, ServerListenerCallback, this, &ServerListener)))
20   Объявляет — const EQuicEndpointError ListenerError = QuicUtils::ConvertQuicStatus(Status);
22   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not open listener: %ls.", *QuicUtils::GetEndpointErrorString(ListenerError))
26   Завершает вызов без значения
32 Если (QUIC_FAILED(Status = MsQuic->ListenerStart(ServerListener, &Alpn, 1, &Address)))
34   Объявляет — const EQuicEndpointError ListenerError = QuicUtils::ConvertQuicStatus(Status);
36   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not start listener: %ls.", *QuicUtils::GetEndpointErrorString(ListenerError))
40   Завершает вызов без значения
43 Записывает в ConnectionState значение EQuicServerState::Running
46 Записывает в ConnectionCooldownCheckHandle значение FTSTicker::GetCoreTicker().AddTicker( TEXT("QuicServerConnCooldownTick"), 1, [this](float DeltaSeconds) { CheckConnectionCooldown(); return true; })
54 Вызывает UE_LOGF(LogQuicMessagingTransport, Display, "[QuicServer] Started server. Listening on %ls.", *GetEndpointFromAddress(Address).ToString())
```

<a id="sym-318012"></a>

## FQuicServer::StartEndpoint::__anona249f6620102

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 47 · function

```
FQuicServer::StartEndpoint::__anona249f6620102(float DeltaSeconds)
```

Лямбда AST · строки 47–52

```
47 Захват лямбды — [this]
49 Вызывает CheckConnectionCooldown()
50 Возвращает true
```

<a id="sym-318013"></a>

## FQuicServer::StopEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 60 · function

```
void FQuicServer::StopEndpoint()
```

AST · строки 60–95

```
62 Если (IsStopping())
64   Завершает вызов без значения
67 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Stopping server ...")
70 Вызывает Stop()
72 Если (ConnectionCooldownCheckHandle.IsValid())
74   Вызывает FTSTicker::RemoveTicker(ConnectionCooldownCheckHandle)
77 Если (ConnectionState < EQuicServerState::Failed)
79   Записывает в ConnectionState значение EQuicServerState::Stopped
82 Если (MsQuic)
84   Если (ServerListener)
86     Вызывает MsQuic->ListenerStop(ServerListener)
87     Вызывает MsQuic->ListenerClose(ServerListener)
90   Вызывает ShutdownAllHandlers()
93 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Stopped server.")
```

<a id="sym-318014"></a>

## FQuicServer::IsEndpointReady

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 98 · function

```
bool FQuicServer::IsEndpointReady()
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда EQuicServerState::Running.

AST · строки 98–101

```
100 Возвращает ConnectionState == EQuicServerState::Running
```

<a id="sym-318015"></a>

## FQuicServer::UpdateEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 104 · function

```
void FQuicServer::UpdateEndpoint()
```

AST · строки 104–117

```
106 Если (IsStopping() || ConnectionState != EQuicServerState::Running)
108   Завершает вызов без значения
111 Если (Handlers.IsEmpty())
113   Завершает вызов без значения
116 Вызывает ConsumeMessages()
```

<a id="sym-318016"></a>

## FQuicServer::ConsumeInboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 120 · function

```
void FQuicServer::ConsumeInboundMessages()
```

AST · строки 120–138

```
122 Если (InboundMessages.IsEmpty())
124   Завершает вызов без значения
127 Объявляет — double CurrentTime = FPlatformTime::Seconds();
128 Объявляет — const double ConsumeLimit = CurrentTime + MaxConsumeTime.GetTotalSeconds();
130 Объявляет — FInboundMessage InboundMessage;
132 Цикл с условием — while (CurrentTime < ConsumeLimit && InboundMessages.Dequeue(InboundMessage))
134   Вызывает MessageInboundDelegate.ExecuteIfBound(InboundMessage)
136   Записывает в CurrentTime значение FPlatformTime::Seconds()
```

<a id="sym-318017"></a>

## FQuicServer::ProcessInboundBuffers

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 141 · function

```
void FQuicServer::ProcessInboundBuffers()
```

AST · строки 141–165

```
143 Если (InboundQuicBuffers.IsEmpty())
145   Завершает вызов без значения
148 Объявляет — double CurrentTime = FPlatformTime::Seconds();
149 Объявляет — const double ConsumeLimit = CurrentTime + MaxConsumeTime.GetTotalSeconds();
151 Объявляет — FInboundQuicBuffer InboundBuffer;
153 Цикл с условием — while (CurrentTime < ConsumeLimit && InboundQuicBuffers.Dequeue(InboundBuffer))
155   Если (ReceiveFromStream(InboundBuffer))
157     Если (InboundBuffer.bEndOfStream)
159       Вызывает ReachedEndOfStream(InboundBuffer)
163   Записывает в CurrentTime значение FPlatformTime::Seconds()
```

<a id="sym-318018"></a>

## FQuicServer::ConsumeOutboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 168 · function

```
void FQuicServer::ConsumeOutboundMessages()
```

AST · строки 168–217

```
170 Если (OutboundMessages.IsEmpty())
172   Завершает вызов без значения
175 Объявляет — double CurrentTime = FPlatformTime::Seconds();
176 Объявляет — const double ConsumeLimit = CurrentTime + MaxConsumeTime.GetTotalSeconds();
178 Объявляет — FOutboundMessage OutboundMessage;
180 Цикл с условием — while (CurrentTime < ConsumeLimit && OutboundMessages.Dequeue(OutboundMessage))
182   Объявляет — HQUIC HandlerConnection;
185   Объявляет — FScopeLock HandlersLock(&HandlersCS);
187   Объявляет — const FQuicServerHandlerPtr* ServerHandler = Handlers.Find(OutboundMessage.Recipient);
190   Если (!ServerHandler)
192     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not find server handler when preparing outbound message: %ls", *OutboundMessage.Recipient.ToString())
196     Переходит к следующей итерации — continue;
199   Если ((*ServerHandler)->IsStopping())
201     Переходит к следующей итерации — continue;
204   Если (!(*ServerHandler)->IsRunning())
206     Вызывает OutboundMessages.Enqueue(OutboundMessage)
207     Переходит к следующей итерации — continue;
210   Записывает в HandlerConnection значение (*ServerHandler)->Connection
213   Вызывает SendToStream(HandlerConnection, OutboundMessage)
215   Записывает в CurrentTime значение FPlatformTime::Seconds()
```

<a id="sym-318019"></a>

## FQuicServer::CanHandlerConnect

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 220 · function

```
bool FQuicServer::CanHandlerConnect(const FIPv4Endpoint & ConnectingEndpoint) const
```

AST · строки 220–227

```
222 Объявляет — const FIPv4Endpoint ClearedEndpoint = ClearEndpointPort(ConnectingEndpoint);
224 Объявляет — FScopeLock ConnCooldownLock(&ConnectionCooldownCS);
226 Возвращает !ConnectionCooldown.Contains(ClearedEndpoint)
```

<a id="sym-318020"></a>

## FQuicServer::AddConnectionAttempt

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 230 · function

```
void FQuicServer::AddConnectionAttempt(const FIPv4Endpoint & ConnectingEndpoint)
```

AST · строки 230–303

```
232 Если (ServerConfig->ConnCooldownMode != EConnectionCooldownMode::Enabled)
234   Завершает вызов без значения
237 Объявляет — const FIPv4Endpoint ClearedEndpoint = ClearEndpointPort(ConnectingEndpoint);
239 Объявляет — FScopeLock ConnCooldownLock(&ConnectionCooldownCS);
241 Объявляет — const uint64 Now = FMath::Floor(FPlatformTime::Seconds());
243 Объявляет — FConnectionAttempts* ExistingAttempts = ConnectionAttempts.Find(ClearedEndpoint);
245 Если (!ExistingAttempts)
247   Объявляет — FConnectionAttempts Attempts;
248   Вызывает Attempts.AttemptTimestamps.Add(Now)
250   Вызывает ConnectionAttempts.Add(ClearedEndpoint, Attempts)
252   Завершает вызов без значения
255 Вызывает ExistingAttempts->AttemptTimestamps.Add(Now)
257 Объявляет — const int32 MaximumAttempts = ServerConfig->ConnCooldownMaxAttempts;
260 Если (ExistingAttempts->AttemptTimestamps.Num() > MaximumAttempts)
262   Объявляет — const int32 RemoveNumAttempts = FMath::Abs(MaximumAttempts - ExistingAttempts->AttemptTimestamps.Num());
265   Вызывает ExistingAttempts->AttemptTimestamps.RemoveAt(0, RemoveNumAttempts)
269 Если (ExistingAttempts->AttemptTimestamps.Num() < MaximumAttempts)
271   Завершает вызов без значения
274 Объявляет — const uint64 EarliestAttemptTimestamp = ExistingAttempts->AttemptTimestamps[0];
277 Если (Now > (EarliestAttemptTimestamp + ServerConfig->ConnCooldownPeriodSec))
279   Завершает вызов без значения
283 Объявляет — const uint64 CooldownMultiplier = FMath::Floor( FMath::Exp2(static_cast<float>(ExistingAttempts->NumCooldowns)));
287 Объявляет — uint64 CooldownSeconds = ServerConfig->ConnCooldownSec * CooldownMultiplier;
290 Записывает в CooldownSeconds значение FMath::Min(CooldownSeconds, static_cast<uint64>(ServerConfig->ConnCooldownMaxSec))
293 Объявляет — const uint64 CooldownExpires = Now + (CooldownSeconds * CooldownMultiplier);
295 Операция — ExistingAttempts->NumCooldowns++
296 Вызывает ExistingAttempts->AttemptTimestamps.Empty()
298 Вызывает ConnectionCooldown.Add(ClearedEndpoint, CooldownExpires)
300 Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "Connection cooldown of %llu seconds for IP %ls.", CooldownSeconds, *ClearedEndpoint.ToInternetAddr()->ToString(false))
```

<a id="sym-318021"></a>

## FQuicServer::CheckConnectionCooldown

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 306 · function

```
void FQuicServer::CheckConnectionCooldown()
```

AST · строки 306–331

```
308 Объявляет — FScopeLock ConnCooldownLock(&ConnectionCooldownCS);
310 Если (ConnectionCooldown.IsEmpty())
312   Завершает вызов без значения
315 Если (ServerConfig->ConnCooldownMode == EConnectionCooldownMode::Disabled)
317   Вызывает ConnectionCooldown.Empty()
319   Завершает вызов без значения
322 Объявляет — const uint64 Now = FMath::Floor(FPlatformTime::Seconds());
324 Цикл — for (auto CooldownIt = ConnectionCooldown.CreateIterator(); CooldownIt; ++CooldownIt)
326   Если (Now > CooldownIt->Value)
328     Вызывает CooldownIt.RemoveCurrent()
```

<a id="sym-318022"></a>

## FQuicServer::CollectStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 338 · function

```
void FQuicServer::CollectStatistics()
```

AST · строки 338–390

```
340 Если (IsStopping() || ConnectionState != EQuicServerState::Running)
342   Завершает вызов без значения
345 Если (MsQuic == nullptr)
347   Завершает вызов без значения
350 Объявляет — FScopeLock HandlersLock(&HandlersCS);
352 Объявляет — TArray<FIPv4Endpoint> UpdateHandlers;
353 Вызывает Handlers.GetKeys(UpdateHandlers)
355 Перебор — for (FIPv4Endpoint& UpdateEndpoint : UpdateHandlers)
357   Объявляет — FQuicServerHandlerPtr Handler = Handlers[UpdateEndpoint];
359   Если (!Handler.IsValid() || !Handler->IsRunning())
361     Переходит к следующей итерации — continue;
364   Объявляет — QUIC_STATISTICS Stats{};
366   Объявляет — const QUIC_STATUS Status = GetConnectionStats(Handler->Connection, Stats);
368   Если (Status != QUIC_STATUS_SUCCESS)
370     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not collect statistics: %ls.", *QuicUtils::ConvertResult(Status))
374     Завершает вызов без значения
377   Если (Handler->NeedRttReset())
379     Вызывает Handler->RttMeasurements.Empty()
380     Записывает в Handler->RttStart значение FPlatformTime::Seconds()
383   Вызывает Handler->RttMeasurements.Add(Stats.Rtt)
385   Объявляет — FMessageTransportStatistics TransportStats = ConvertStatistics(Handler->Endpoint, Stats);
386   Записывает в TransportStats.AverageRTT значение FTimespan::FromMicroseconds(Handler->GetAverageRtt())
388   Вызывает StatisticsUpdatedDelegate.ExecuteIfBound(TransportStats)
```

<a id="sym-318023"></a>

## FQuicServer::SetHandlerAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 393 · function

```
void FQuicServer::SetHandlerAuthenticated(const FIPv4Endpoint & HandlerEndpoint)
```

AST · строки 393–403

```
395 Объявляет — FScopeLock HandlersLock(&HandlersCS);
397 Если (!Handlers.Contains(HandlerEndpoint))
399   Завершает вызов без значения
402 Записывает в Handlers[HandlerEndpoint]->bAuthenticated значение true
```

<a id="sym-318024"></a>

## FQuicServer::DisconnectHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 406 · function

```
void FQuicServer::DisconnectHandler(const FIPv4Endpoint & HandlerEndpoint)
```

AST · строки 406–422

```
408 Объявляет — FScopeLock HandlersLock(&HandlersCS);
410 Объявляет — const FQuicServerHandlerPtr* Handler = Handlers.Find(HandlerEndpoint);
412 Если (!Handler)
414   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not find handler to disconnect: %ls.", *HandlerEndpoint.ToString())
418   Завершает вызов без значения
421 Вызывает ShutdownHandler((*Handler)->Connection)
```

<a id="sym-318025"></a>

## FQuicServer::ShutdownAllHandlers

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 425 · function

```
void FQuicServer::ShutdownAllHandlers() const
```

AST · строки 425–436

```
427 Объявляет — FScopeLock HandlersLock(&HandlersCS);
429 Перебор — for (const auto& Handler : Handlers)
431   Если (Handler.Value->Connection)
433     Вызывает ShutdownHandler(Handler.Value->Connection)
```

<a id="sym-318026"></a>

## FQuicServer::ShutdownHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 439 · function

```
void FQuicServer::ShutdownHandler(const HQUIC HandlerConnection) const
```

AST · строки 439–446

```
441 Если (MsQuic)
443   Вызывает MsQuic->ConnectionShutdown( HandlerConnection, QUIC_CONNECTION_SHUTDOWN_FLAG_NONE, 0)
```

<a id="sym-318027"></a>

## FQuicServer::EnqueueOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 449 · function

```
void FQuicServer::EnqueueOutboundMessage(const FOutboundMessage & OutboundMessage)
```

Передаёт управление OutboundMessages.Enqueue с аргументами OutboundMessage. Сам вызов записан как отдельная инструкция.

AST · строки 449–452

```
451 Вызывает OutboundMessages.Enqueue(OutboundMessage)
```

<a id="sym-318028"></a>

## FQuicServer::SendHello

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 455 · function

```
void FQuicServer::SendHello(FIPv4Endpoint RemoteEndpoint)
```

AST · строки 455–471

```
457 Если (IsStopping() || ConnectionState != EQuicServerState::Running)
459   Завершает вызов без значения
462 Объявляет — FMessageHeader MessageHeader(EQuicMessageType::Hello, FGuid::NewGuid(), LocalNodeId, 0);
463 Объявляет — const FQuicPayloadPtr MetaBuffer = SerializeHeaderDelegate.Execute(MessageHeader);
465 Объявляет — const FOutboundMessage OutboundMessage(RemoteEndpoint, MetaBuffer);
467 Вызывает EnqueueOutboundMessage(OutboundMessage)
469 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Sent hello to handler %ls.", *RemoteEndpoint.ToString())
```

<a id="sym-318029"></a>

## FQuicServer::SendBye

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 474 · function

```
void FQuicServer::SendBye()
```

AST · строки 474–488

```
476 Если (IsStopping() || ConnectionState != EQuicServerState::Running)
478   Завершает вызов без значения
481 Объявляет — TArray<FIPv4Endpoint> HandlerEndpoints;
482 Вызывает Handlers.GenerateKeyArray(HandlerEndpoints)
484 Перебор — for (FIPv4Endpoint& HandlerEndpoint : HandlerEndpoints)
486   Вызывает SendBye(HandlerEndpoint)
```

<a id="sym-318030"></a>

## FQuicServer::SendBye

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 491 · function

```
void FQuicServer::SendBye(const FIPv4Endpoint & HandlerEndpoint)
```

AST · строки 491–527

```
493 Если (IsStopping() || ConnectionState != EQuicServerState::Running)
495   Завершает вызов без значения
498 Объявляет — FMessageHeader MessageHeader(EQuicMessageType::Bye, FGuid(), LocalNodeId, 0);
499 Объявляет — const FQuicPayloadPtr MetaBuffer = SerializeHeaderDelegate.Execute(MessageHeader);
501 Объявляет — const FOutboundMessage OutboundMessage(HandlerEndpoint, MetaBuffer);
503 Объявляет — HQUIC HandlerConnection;
506 Объявляет — FScopeLock HandlersLock(&HandlersCS);
508 Объявляет — const FQuicServerHandlerPtr* ServerHandler = Handlers.Find(OutboundMessage.Recipient);
511 Если (!ServerHandler)
513   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not find server handler when sending bye message: %ls", *OutboundMessage.Recipient.ToString())
517   Завершает вызов без значения
520 Записывает в HandlerConnection значение (*ServerHandler)->Connection
523 Вызывает SendToStream(HandlerConnection, OutboundMessage)
525 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Sent bye to handler %ls.", *HandlerEndpoint.ToString())
```

<a id="sym-318031"></a>

## _Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 530 · function

```
_Function_class_(QUIC_LISTENER_CALLBACK)
```

Границы Ctags · строки 530–549

```
534 Вызывает UNREFERENCED_PARAMETER(Listener)
536 Объявляет — FQuicServer* ServerContext = static_cast<FQuicServer*>(Context);
538 Объявляет — QUIC_STATUS Status = QUIC_STATUS_NOT_SUPPORTED;
543 Если (Event->Type == QUIC_LISTENER_EVENT_NEW_CONNECTION)
545   Записывает в Status значение ServerContext->OnListenerNewConnection(Event)
548 Возвращает Status
```

<a id="sym-318032"></a>

## _Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 552 · function

```
_Function_class_(QUIC_CONNECTION_CALLBACK)
```

Границы Ctags · строки 552–658

```
556 Объявляет — FQuicServer* ServerContext = static_cast<FQuicServer*>(Context);
558 Выбор ветви — switch (Event->Type)
561   Ветка QUIC_CONNECTION_EVENT_CONNECTED
567     Вызывает ServerContext->OnConnectionConnected(Connection)
569     Выходит из ближайшего цикла или switch — break;
572   Ветка QUIC_CONNECTION_EVENT_SHUTDOWN_INITIATED_BY_TRANSPORT
578     Вызывает ServerContext->OnConnectionShutdownByTransport(Connection, Event->SHUTDOWN_INITIATED_BY_TRANSPORT.Status)
580     Выходит из ближайшего цикла или switch — break;
583   Ветка QUIC_CONNECTION_EVENT_SHUTDOWN_INITIATED_BY_PEER
589     Вызывает ServerContext->OnConnectionShutdownByPeer(Connection, Event->SHUTDOWN_INITIATED_BY_PEER.ErrorCode)
591     Выходит из ближайшего цикла или switch — break;
594   Ветка QUIC_CONNECTION_EVENT_SHUTDOWN_COMPLETE
600     Вызывает ServerContext->OnConnectionShutdownComplete(Connection, Event->SHUTDOWN_COMPLETE.AppCloseInProgress)
602     Выходит из ближайшего цикла или switch — break;
605   Ветка QUIC_CONNECTION_EVENT_PEER_STREAM_STARTED
611     Объявляет — const QUIC_ADDR HandlerAddress = ServerContext->GetRemoteAddress(Connection);
612     Объявляет — FIPv4Endpoint* PeerAddress = new FIPv4Endpoint( ServerContext->GetEndpointFromAddress(HandlerAddress));
615     Объявляет — FStreamCallbackInfo* StreamCallbackInfo = new FStreamCallbackInfo();
616     Записывает в StreamCallbackInfo->Endpoint значение ServerContext
617     Записывает в StreamCallbackInfo->PeerAddress значение PeerAddress
619     Вызывает ServerContext->OnConnectionPeerStreamStarted(Connection, Event->PEER_STREAM_STARTED.Stream)
621     Вызывает ServerContext->MsQuic->SetCallbackHandler(Event->PEER_STREAM_STARTED.Stream, reinterpret_cast<void*>(ServerStreamCallback), StreamCallbackInfo)
624     Выходит из ближайшего цикла или switch — break;
627   Ветка QUIC_CONNECTION_EVENT_RESUMED
633     Вызывает ServerContext->OnConnectionResumed()
635   Ветка QUIC_CONNECTION_EVENT_DATAGRAM_RECEIVED
636   Ветка QUIC_CONNECTION_EVENT_DATAGRAM_SEND_STATE_CHANGED
637   Ветка QUIC_CONNECTION_EVENT_DATAGRAM_STATE_CHANGED
638   Ветка QUIC_CONNECTION_EVENT_IDEAL_PROCESSOR_CHANGED
639   Ветка QUIC_CONNECTION_EVENT_LOCAL_ADDRESS_CHANGED
640   Ветка QUIC_CONNECTION_EVENT_PEER_ADDRESS_CHANGED
641   Ветка QUIC_CONNECTION_EVENT_PEER_CERTIFICATE_RECEIVED
642   Ветка QUIC_CONNECTION_EVENT_PEER_NEEDS_STREAMS
643   Ветка QUIC_CONNECTION_EVENT_RESUMPTION_TICKET_RECEIVED
644   Ветка QUIC_CONNECTION_EVENT_STREAMS_AVAILABLE
646     Выходит из ближайшего цикла или switch — break;
648   Ветка default
650     Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "[QuicServer] Received unhandled connection event: %d", Event->Type)
653     Выходит из ближайшего цикла или switch — break;
657 Возвращает QUIC_STATUS_SUCCESS
```

<a id="sym-318033"></a>

## _Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 661 · function

```
_Function_class_(QUIC_STREAM_CALLBACK)
```

Границы Ctags · строки 661–738

```
665 Объявляет — const FStreamCallbackInfo* CallbackInfo = static_cast<FStreamCallbackInfo*>(Context);
666 Объявляет — FQuicServer* ServerContext = static_cast<FQuicServer*>(CallbackInfo->Endpoint);
668 Выбор ветви — switch (Event->Type)
671   Ветка QUIC_STREAM_EVENT_SEND_COMPLETE
677     Вызывает ServerContext->OnStreamSendComplete(Stream, Event)
679     Выходит из ближайшего цикла или switch — break;
681   Ветка QUIC_STREAM_EVENT_RECEIVE
687     Вызывает ServerContext->OnStreamReceive(Stream, *CallbackInfo->PeerAddress, Event)
689     Возвращает QUIC_STATUS_PENDING
691   Ветка QUIC_STREAM_EVENT_PEER_SEND_ABORTED
697     Вызывает ServerContext->OnStreamPeerSendAborted(Stream)
699     Выходит из ближайшего цикла или switch — break;
701   Ветка QUIC_STREAM_EVENT_PEER_SEND_SHUTDOWN
707     Выходит из ближайшего цикла или switch — break;
709   Ветка QUIC_STREAM_EVENT_SHUTDOWN_COMPLETE
715     Вызывает ServerContext->OnStreamShutdownComplete(Stream)
716     Операция — delete CallbackInfo
718     Выходит из ближайшего цикла или switch — break;
720   Ветка QUIC_STREAM_EVENT_START_COMPLETE
721   Ветка QUIC_STREAM_EVENT_PEER_ACCEPTED
722   Ветка QUIC_STREAM_EVENT_PEER_RECEIVE_ABORTED
723   Ветка QUIC_STREAM_EVENT_IDEAL_SEND_BUFFER_SIZE
724   Ветка QUIC_STREAM_EVENT_SEND_SHUTDOWN_COMPLETE
726     Выходит из ближайшего цикла или switch — break;
728   Ветка default
730     Вызывает UE_LOGF(LogQuicMessagingTransport, Warning, "[QuicServer] Received unhandled stream event: %d", Event->Type)
733     Выходит из ближайшего цикла или switch — break;
737 Возвращает QUIC_STATUS_SUCCESS
```

<a id="sym-318034"></a>

## FQuicServer::OnListenerNewConnection

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 741 · function

```
QUIC_STATUS FQuicServer::OnListenerNewConnection(QUIC_LISTENER_EVENT * Event)
```

AST · строки 741–785

```
743 Объявляет — const HQUIC HandlerConnection = Event->NEW_CONNECTION.Connection;
744 Объявляет — const QUIC_ADDR HandlerAddress = GetRemoteAddress(Event->NEW_CONNECTION.Connection);
745 Объявляет — const FIPv4Endpoint HandlerEndpoint = GetEndpointFromAddress(HandlerAddress);
747 Если (!CanHandlerConnect(HandlerEndpoint))
749   Возвращает QUIC_STATUS_ABORTED
752 Вызывает AddConnectionAttempt(HandlerEndpoint)
754 Если (ServerConfig->EncryptionMode == EEncryptionMode::Disabled)
756   Объявляет — constexpr BOOLEAN Value = true;
758   Вызывает MsQuic->SetParam( Event->NEW_CONNECTION.Connection, QUIC_PARAM_CONN_DISABLE_1RTT_ENCRYPTION, sizeof(Value), &Value)
764 Вызывает MsQuic->SetCallbackHandler(Event->NEW_CONNECTION.Connection, reinterpret_cast<void*>(ServerConnectionCallback), this)
767 Объявляет — const QUIC_STATUS Status = MsQuic->ConnectionSetConfiguration( Event->NEW_CONNECTION.Connection, QuicConfig);
771 Объявляет — FScopeLock HandlersLock(&HandlersCS);
773 Объявляет — const TSharedPtr<FQuicServerHandler, ESPMode::ThreadSafe> Handler = MakeShared<FQuicServerHandler, ESPMode::ThreadSafe>( HandlerEndpoint, HandlerAddress, HandlerConnection);
777 Вызывает Handlers.Add(HandlerEndpoint, Handler)
780 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Connection attempt by client: %ls.", *HandlerEndpoint.ToString())
784 Возвращает Status
```

<a id="sym-318035"></a>

## FQuicServer::OnConnectionConnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 788 · function

```
void FQuicServer::OnConnectionConnected(HQUIC Connection)
```

AST · строки 788–809

```
790 Объявляет — const QUIC_ADDR Handler = GetRemoteAddress(Connection);
791 Объявляет — const FIPv4Endpoint HandlerEndpoint = GetEndpointFromAddress(Handler);
794 Объявляет — FScopeLock HandlersLock(&HandlersCS);
796 Если (const FQuicServerHandlerPtr* ServerHandler = Handlers.Find(HandlerEndpoint))
798   Записывает в (*ServerHandler)->ConnectionState значение EQuicHandlerState::Running
799   Записывает в (*ServerHandler)->bSentHello значение true
803 Вызывает SendHello(HandlerEndpoint)
805 Вызывает EndpointConnectedDelegate.ExecuteIfBound(HandlerEndpoint)
807 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Handshake completed. Handler: %ls.", *HandlerEndpoint.ToString())
```

<a id="sym-318036"></a>

## FQuicServer::OnConnectionShutdownByTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 812 · function

```
void FQuicServer::OnConnectionShutdownByTransport(HQUIC Connection,QuicUtils::HRESULT Status)
```

AST · строки 812–838

```
814 Объявляет — const QUIC_ADDR Handler = GetRemoteAddress(Connection);
815 Объявляет — const FIPv4Endpoint HandlerEndpoint = GetEndpointFromAddress(Handler);
816 Объявляет — const EQuicEndpointError HandlerError = QuicUtils::ConvertQuicStatus(Status);
819 Объявляет — FScopeLock HandlersLock(&HandlersCS);
821 Если (const FQuicServerHandlerPtr* ServerHandler = Handlers.Find(HandlerEndpoint))
823   Записывает в (*ServerHandler)->ConnectionState значение EQuicHandlerState::Disconnected
824   Записывает в (*ServerHandler)->Error значение HandlerError
828 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Connection end (by transport). Handler: %ls.", *HandlerEndpoint.ToString())
832 Если (HandlerError != EQuicEndpointError::Normal)
834   Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Handler: %ls / shutdown reason: %ls.", *HandlerEndpoint.ToString(), *QuicUtils::GetEndpointErrorString(HandlerError))
```

<a id="sym-318037"></a>

## FQuicServer::OnConnectionShutdownByPeer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 841 · function

```
void FQuicServer::OnConnectionShutdownByPeer(HQUIC Connection,QUIC_UINT62 ErrorCode)
```

AST · строки 841–858

```
843 Объявляет — const QUIC_ADDR Handler = GetRemoteAddress(Connection);
844 Объявляет — const FIPv4Endpoint HandlerEndpoint = GetEndpointFromAddress(Handler);
847 Объявляет — FScopeLock HandlersLock(&HandlersCS);
849 Если (const FQuicServerHandlerPtr* ServerHandler = Handlers.Find(HandlerEndpoint))
851   Записывает в (*ServerHandler)->ConnectionState значение EQuicHandlerState::Disconnected
855 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Connection end (by peer). Handler: %ls / Error code: %lld.", *HandlerEndpoint.ToString(), ErrorCode)
```

<a id="sym-318038"></a>

## FQuicServer::OnConnectionShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 861 · function

```
void FQuicServer::OnConnectionShutdownComplete(HQUIC Connection,BOOLEAN AppCloseInProgress)
```

AST · строки 861–886

```
863 Объявляет — FScopeLock HandlersLock(&HandlersCS);
865 Объявляет — const QUIC_ADDR Handler = GetRemoteAddress(Connection);
866 Объявляет — const FIPv4Endpoint HandlerEndpoint = GetEndpointFromAddress(Handler);
868 Если (!AppCloseInProgress)
870   Вызывает Handlers.Remove(GetEndpointFromAddress(Handler))
872   Вызывает HandlersLock.Unlock()
874   Вызывает EndpointDisconnectedDelegate.ExecuteIfBound( HandlerEndpoint, EQuicEndpointError::Normal)
877   Если (MsQuic)
879     Вызывает MsQuic->ConnectionClose(Connection)
883 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Connection shutdown complete. Handler: %ls.", *HandlerEndpoint.ToString())
```

<a id="sym-318039"></a>

## FQuicServer::OnConnectionPeerStreamStarted

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 889 · function

```
void FQuicServer::OnConnectionPeerStreamStarted(HQUIC Connection,HQUIC Stream)
```

AST · строки 889–909

```
891 Объявляет — const uint64 StreamId = GetStreamId(Stream);
892 Объявляет — const QUIC_ADDR HandlerAddress = GetRemoteAddress(Connection);
893 Объявляет — const FIPv4Endpoint HandlerEndpoint = GetEndpointFromAddress(HandlerAddress);
896 Объявляет — const FQuicPayloadPtr InboundData = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
898 Объявляет — FScopeLock InboundLock(&InboundBuffersCS);
900 Объявляет — const FInboundBuffer InboundBuffer(HandlerAddress, HandlerEndpoint, InboundData);
901 Объявляет — const FAddrStream AddressStreamKey(HandlerEndpoint, StreamId);
903 Вызывает InboundBuffers.Add(AddressStreamKey, InboundBuffer)
906 Вызывает UE_LOGF(LogQuicMessagingTransport, VeryVerbose, "[QuicServer] Peer stream started. Handler: %ls / StreamId: %lld.", *HandlerEndpoint.ToString(), StreamId)
```

<a id="sym-318040"></a>

## FQuicServer::OnConnectionResumed

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 912 · function

```
void FQuicServer::OnConnectionResumed()
```

Передаёт управление UE_LOGF с аргументами LogQuicMessagingTransport, Verbose, "[QuicServer] Connection resumed.". Сам вызов записан как отдельная инструкция.

AST · строки 912–916

```
914 Вызывает UE_LOGF(LogQuicMessagingTransport, Verbose, "[QuicServer] Connection resumed.")
```

<a id="sym-318041"></a>

## FQuicServer::OnStreamShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 919 · function

```
void FQuicServer::OnStreamShutdownComplete(HQUIC Stream) const
```

AST · строки 919–925

```
921 Если (MsQuic)
923   Вызывает MsQuic->StreamClose(Stream)
```

<a id="sym-318042"></a>

## FQuicServer::SendToStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 928 · function

```
void FQuicServer::SendToStream(const HQUIC Connection,const FOutboundMessage OutboundMessage)
```

AST · строки 928–1006

```
931 Объявляет — HQUIC Stream = nullptr;
932 Объявляет — QUIC_STATUS Status;
934 Объявляет — FIPv4Endpoint* PeerAddress = new FIPv4Endpoint(OutboundMessage.Recipient);
936 Объявляет — FStreamCallbackInfo* StreamCallbackInfo = new FStreamCallbackInfo();
937 Записывает в StreamCallbackInfo->Endpoint значение this
938 Записывает в StreamCallbackInfo->PeerAddress значение PeerAddress
943 Если (QUIC_FAILED(Status = MsQuic->StreamOpen(Connection, QUIC_STREAM_OPEN_FLAG_UNIDIRECTIONAL, ServerStreamCallback, StreamCallbackInfo, &Stream)))
946   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not open stream: %d.", EnumToUnderlyingType(QuicUtils::ConvertQuicStatus(Status)))
948   Завершает вызов без значения
954 Если (QUIC_FAILED(Status = MsQuic->StreamStart(Stream, QUIC_STREAM_START_FLAG_NONE)))
956   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not start stream: %d.", EnumToUnderlyingType(QuicUtils::ConvertQuicStatus(Status)))
959   Вызывает MsQuic->StreamClose(Stream)
960   Завершает вызов без значения
963 Объявляет — const uint64 StreamId = GetStreamId(Stream);
968 Объявляет — const FQuicBufferRef MetaBuffer = MakeShared<QUIC_BUFFER, ESPMode::ThreadSafe>();
969 Объявляет — const FQuicBufferRef MessageBuffer = MakeShared<QUIC_BUFFER, ESPMode::ThreadSafe>();
971 Записывает в MetaBuffer->Buffer значение OutboundMessage.SerializedHeader->GetData()
972 Записывает в MetaBuffer->Length значение OutboundMessage.SerializedHeader->Num()
974 Вызывает RegisterStreamMessage(StreamId, *PeerAddress, !OutboundMessage.bHasPayload, OutboundMessage, MetaBuffer, MessageBuffer)
977 Если (QUIC_FAILED(Status = MsQuic->StreamSend(Stream, &*MetaBuffer, 1, OutboundMessage.bHasPayload ? QUIC_SEND_FLAG_NONE : QUIC_SEND_FLAG_FIN, PeerAddress)))
980   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not send meta on stream: %d.", EnumToUnderlyingType(QuicUtils::ConvertQuicStatus(Status)))
984   Вызывает MsQuic->StreamShutdown(Stream, QUIC_STREAM_SHUTDOWN_FLAG_ABORT, 0)
985   Завершает вызов без значения
989 Если (!OutboundMessage.bHasPayload)
991   Завершает вызов без значения
994 Записывает в MessageBuffer->Buffer значение OutboundMessage.SerializedPayload->GetData()
995 Записывает в MessageBuffer->Length значение OutboundMessage.SerializedPayload->Num()
997 Если (QUIC_FAILED(Status = MsQuic->StreamSend(Stream, &*MessageBuffer, 1, QUIC_SEND_FLAG_FIN, PeerAddress)))
1000   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not send message on stream: %d.", EnumToUnderlyingType(QuicUtils::ConvertQuicStatus(Status)))
1004   Вызывает MsQuic->StreamShutdown(Stream, QUIC_STREAM_SHUTDOWN_FLAG_ABORT, 0)
```

<a id="sym-318043"></a>

## FQuicServer::ReceiveFromStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 1009 · function

```
bool FQuicServer::ReceiveFromStream(const FInboundQuicBuffer & QuicBuffer)
```

AST · строки 1009–1103

```
1011 Объявляет — FScopeLock InboundLock(&InboundBuffersCS);
1013 Объявляет — const FAddrStream AddressStreamKey( QuicBuffer.PeerAddress, QuicBuffer.StreamId);
1016 Объявляет — FInboundBuffer* Buffer = InboundBuffers.Find(AddressStreamKey);
1018 Если (!Buffer)
1020   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Invalid inbound buffer in ReceiveFromStream %lld.", QuicBuffer.StreamId)
1024   Возвращает false
1027 Объявляет — const FQuicPayloadPtr& InboundData = Buffer->InboundData;
1029 Перебор — for (const TPair<uint8*, uint32> InboundBuffer : QuicBuffer.Data)
1031   Вызывает Buffer->InboundData->Append(InboundBuffer.Key, InboundBuffer.Value)
1035 Если (!Buffer->bHeaderDeserialized && InboundData->Num() >= QUIC_MESSAGE_HEADER_SIZE)
1038   Объявляет — const FQuicPayloadPtr HeaderData = MakeShared<TArray<uint8>, ESPMode::ThreadSafe>();
1039   Вызывает HeaderData->Append(InboundData->GetData(), QUIC_MESSAGE_HEADER_SIZE)
1040   Объявляет — const FMessageHeader MessageHeader = DeserializeHeaderDelegate.Execute(HeaderData);
1042   Записывает в Buffer->MessageHeader значение MessageHeader
1043   Записывает в Buffer->bHeaderDeserialized значение true
1045   Вызывает InboundData->RemoveAt(0, QUIC_MESSAGE_HEADER_SIZE)
1047   Объявляет — const uint32& SerializedMessageSize = MessageHeader.SerializedMessageSize;
1048   Вызывает InboundData->Reserve(SerializedMessageSize)
1051   Если (AuthenticationMode == EAuthenticationMode::Enabled && MessageHeader.MessageType == EQuicMessageType::Data)
1055     Объявляет — const FIPv4Endpoint HandlerAddress = GetEndpointFromAddress(Buffer->HandlerAddress);
1058     Объявляет — FScopeLock HandlersLock(&HandlersCS);
1060     Объявляет — const FQuicServerHandlerPtr* Handler = Handlers.Find(HandlerAddress);
1062     Если (!Handler)
1064       Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Cannot check authentication status of invalid handler %ls.", *HandlerAddress.ToString())
1068       Возвращает false
1071     Если (!(*Handler)->bAuthenticated)
1073       Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Unauthenticated handler sending data.")
1076       Возвращает false
1083 Если (Buffer->bHeaderDeserialized)
1085   Если (Buffer->MessageHeader.MessageType == EQuicMessageType::Authentication && InboundData->Num() > static_cast<int32>(ServerConfig->MaxAuthenticationMessageSize))
1088     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Authentication message size too large.")
1091     Возвращает false
1095 Вызывает InboundLock.Unlock()
1097 Если (MsQuic)
1099   Вызывает MsQuic->StreamReceiveComplete(QuicBuffer.Stream, QuicBuffer.BufferLength)
1102 Возвращает true
```

<a id="sym-318044"></a>

## FQuicServer::ReachedEndOfStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 1106 · function

```
void FQuicServer::ReachedEndOfStream(const FInboundQuicBuffer & QuicBuffer)
```

AST · строки 1106–1141

```
1108 Объявляет — FInboundBuffer InboundBuffer;
1111 Объявляет — const FAddrStream AddressStreamKey(QuicBuffer.PeerAddress, QuicBuffer.StreamId);
1113 Объявляет — FScopeLock InboundLock(&InboundBuffersCS);
1115 Если (!InboundBuffers.RemoveAndCopyValue(AddressStreamKey, InboundBuffer))
1117   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Invalid inbound buffer in ReachedEndOfStream.")
1120   Завершает вызов без значения
1124 Объявляет — const FQuicPayloadPtr& InboundData = InboundBuffer.InboundData;
1125 Объявляет — const FMessageHeader& MessageHeader = InboundBuffer.MessageHeader;
1128 Если (InboundData->Num() < static_cast<int32>(MessageHeader.SerializedMessageSize))
1130   Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Transmitted message size smaller than expected %lld / %d / %d.", QuicBuffer.StreamId, InboundData->Num(), MessageHeader.SerializedMessageSize)
1134   Завершает вызов без значения
1137 Объявляет — FInboundMessage InboundMessage(InboundData, MessageHeader, InboundBuffer.HandlerEndpoint, Endpoint);
1140 Вызывает InboundMessages.Enqueue(InboundMessage)
```

<a id="sym-318045"></a>

## FQuicServer::GetRemoteAddress

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 1144 · function

```
QUIC_ADDR FQuicServer::GetRemoteAddress(HQUIC Connection) const
```

AST · строки 1144–1164

```
1146 Объявляет — QUIC_ADDR RemoteAddress = {{0}};
1148 Объявляет — uint32_t RemoteAddressSize = sizeof(RemoteAddress);
1150 Если (MsQuic)
1152   Объявляет — QUIC_STATUS Status;
1154   Если (QUIC_FAILED(Status = MsQuic->GetParam(Connection, QUIC_PARAM_CONN_REMOTE_ADDRESS, &RemoteAddressSize, &RemoteAddress)))
1157     Вызывает UE_LOGF(LogQuicMessagingTransport, Error, "[QuicServer] Could not get QUIC address from connection: %ls.", *QuicUtils::ConvertResult(Status))
1163 Возвращает RemoteAddress
```

<a id="sym-318046"></a>

## FQuicServer::ClearEndpointPort

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.cpp, строка 1167 · function

```
FIPv4Endpoint FQuicServer::ClearEndpointPort(const FIPv4Endpoint & Endpoint)
```

AST · строки 1167–1173

```
1169 Объявляет — FIPv4Endpoint ClearedEndpoint = Endpoint;
1170 Записывает в ClearedEndpoint.Port значение 0
1172 Возвращает ClearedEndpoint
```

<a id="sym-318047"></a>

## FQuicServer::FQuicServer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 41 · prototype

```
FQuicServer::FQuicServer()
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-318048"></a>

## FQuicServer::FQuicServer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 46 · function

```
FQuicServer::FQuicServer(TSharedRef<FQuicServerConfig> InServerConfig,HQUIC InQuicConfig,const QUIC_API_TABLE * InMsQuic,HQUIC InRegistration,const TCHAR * InThreadName,const QUIC_BUFFER InAlpn)
```

AST · строки 46–59

```
49 Инициализирует — : FQuicEndpoint(InServerConfig, InQuicConfig, InMsQuic, InRegistration, InThreadName) , ServerListener(nullptr) , ServerConnection(nullptr) , Alpn(InAlpn) , AuthenticationMode(InServerConfig->AuthenticationMode) , ServerConfig(InServerConfig) , Handlers(TMap<FIPv4Endpoint, FQuicServerHandlerPtr>()) , ConnectionCooldown(TMap<FIPv4Endpoint, uint64>()) , ConnectionAttempts(TMap<FIPv4Endpoint, FConnectionAttempts>())
59 Пустое тело функции.
```

<a id="sym-318049"></a>

## FQuicServer::StartEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 66 · prototype

```
void FQuicServer::StartEndpoint()
```

[Разбор связанной реализации](symbols-0319.md#sym-318011)

Комментарий исходника

```
Starts the configured QUIC server.
```

<a id="sym-318050"></a>

## FQuicServer::StopEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 73 · prototype

```
void FQuicServer::StopEndpoint()
```

[Разбор связанной реализации](symbols-0319.md#sym-318013)

Комментарий исходника

```
Stops the QUIC server.
```

<a id="sym-318051"></a>

## FQuicServer::IsEndpointReady

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 78 · prototype

```
bool FQuicServer::IsEndpointReady()
```

[Разбор связанной реализации](symbols-0319.md#sym-318014)

Комментарий исходника

```
Indicates if the server is ready to send/receive messages.
```

<a id="sym-318052"></a>

## FQuicServer::UpdateEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 85 · prototype

```
void FQuicServer::UpdateEndpoint()
```

[Разбор связанной реализации](symbols-0319.md#sym-318015)

Комментарий исходника

```
Periodically called to update the endpoint (consume messages).
```

<a id="sym-318053"></a>

## FQuicServer::ConsumeInboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 93 · prototype

```
void FQuicServer::ConsumeInboundMessages()
```

[Разбор связанной реализации](symbols-0319.md#sym-318016)

Комментарий исходника

```
Dequeue inbound messages until MaxConsumeTime is reached.
Inbound messages are passed to QuicEndpointManager for validation.
```

<a id="sym-318054"></a>

## FQuicServer::ProcessInboundBuffers

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 99 · prototype

```
void FQuicServer::ProcessInboundBuffers()
```

[Разбор связанной реализации](symbols-0319.md#sym-318017)

Комментарий исходника

```
Dequeue inbound buffers until MaxConsumeTime is reached.
Inbound buffers via QUIC are copied into our buffers until the stream end is indicated.
```

<a id="sym-318055"></a>

## FQuicServer::ConsumeOutboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 105 · prototype

```
void FQuicServer::ConsumeOutboundMessages()
```

[Разбор связанной реализации](symbols-0319.md#sym-318018)

Комментарий исходника

```
Dequeue outbound messages until MaxConsumeTime is reached.
Outbound messages will then be sent via QUIC.
```

<a id="sym-318056"></a>

## FQuicServer::CanHandlerConnect

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 114 · prototype

```
bool FQuicServer::CanHandlerConnect(const FIPv4Endpoint & ConnectingEndpoint) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318019)

Комментарий исходника

```
Determines if a handler can connect by checking the connection cooldown list.

@param ConnectingEndpoint The connecting endpoint's address
```

<a id="sym-318057"></a>

## FQuicServer::AddConnectionAttempt

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 121 · prototype

```
void FQuicServer::AddConnectionAttempt(const FIPv4Endpoint & ConnectingEndpoint)
```

[Разбор связанной реализации](symbols-0319.md#sym-318020)

Комментарий исходника

```
Adds a new connection attempt and triggers connection cooldown if enabled.

@param ConnectingEndpoint The connecting endpoint's address
```

<a id="sym-318058"></a>

## FQuicServer::CheckConnectionCooldown

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 126 · prototype

```
void FQuicServer::CheckConnectionCooldown()
```

[Разбор связанной реализации](symbols-0319.md#sym-318021)

Комментарий исходника

```
Regularly checks and cleans up connection cooldown entries.
```

<a id="sym-318059"></a>

## FQuicServer::CollectStatistics

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 131 · prototype

```
void FQuicServer::CollectStatistics()
```

[Разбор связанной реализации](symbols-0319.md#sym-318022)

Комментарий исходника

```
Collects, converts and passes QUIC connection stats to the EndpointManager.
```

<a id="sym-318060"></a>

## FQuicServer::SetHandlerAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 141 · prototype

```
void FQuicServer::SetHandlerAuthenticated(const FIPv4Endpoint & HandlerEndpoint)
```

[Разбор связанной реализации](symbols-0319.md#sym-318023)

Комментарий исходника

```
Marks a handler as authenticated.

@param HandlerEndpoint The handler endpoint
@see QuicEndpointManager / Authentication
```

<a id="sym-318061"></a>

## FQuicServer::DisconnectHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 148 · prototype

```
void FQuicServer::DisconnectHandler(const FIPv4Endpoint & HandlerEndpoint)
```

[Разбор связанной реализации](symbols-0319.md#sym-318024)

Комментарий исходника

```
Disconnects a handler.

@param HandlerEndpoint The handler endpoint
```

<a id="sym-318062"></a>

## FQuicServer::ShutdownAllHandlers

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 155 · prototype

```
void FQuicServer::ShutdownAllHandlers() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318025)

Комментарий исходника

```
Shutdown every handler's connection.
```

<a id="sym-318063"></a>

## FQuicServer::ShutdownHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 162 · prototype

```
void FQuicServer::ShutdownHandler(const HQUIC HandlerConnection) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318026)

Комментарий исходника

```
Shutdown a handler's connection.

@param HandlerConnection The handler connection
```

<a id="sym-318064"></a>

## FQuicServer::EnqueueOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 171 · prototype

```
void FQuicServer::EnqueueOutboundMessage(const FOutboundMessage & OutboundMessage)
```

[Разбор связанной реализации](symbols-0319.md#sym-318027)

Комментарий исходника

```
Enqueues an outbound message on the server.

@param OutboundMessage The outbound message
```

<a id="sym-318065"></a>

## FQuicServer::SendHello

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 178 · prototype

```
void FQuicServer::SendHello(FIPv4Endpoint RemoteEndpoint)
```

[Разбор связанной реализации](symbols-0319.md#sym-318028)

Комментарий исходника

```
Sends a hello message to the remote endpoint.

@param RemoteEndpoint The remote endpoint
```

<a id="sym-318066"></a>

## FQuicServer::SendBye

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 183 · prototype

```
void FQuicServer::SendBye()
```

[Разбор связанной реализации](symbols-0319.md#sym-318029)

Комментарий исходника

```
Sends a bye message to all handlers.
```

<a id="sym-318067"></a>

## FQuicServer::SendBye

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 190 · prototype

```
void FQuicServer::SendBye(const FIPv4Endpoint & HandlerEndpoint)
```

[Разбор связанной реализации](symbols-0319.md#sym-318030)

Комментарий исходника

```
Sends a bye message to the specified handler.

@param HandlerEndpoint The handler endpoint
```

<a id="sym-318068"></a>

## FQuicServer::_Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 201 · prototype

```
FQuicServer::_Function_class_(QUIC_LISTENER_CALLBACK)
```

Комментарий исходника

```
Callback for server listeners.

@param Listener The QUIC listener handle
@param Context The app context (FQuicServer)
@param Event The listener event
```

<a id="sym-318069"></a>

## FQuicServer::_Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 212 · prototype

```
FQuicServer::_Function_class_(QUIC_CONNECTION_CALLBACK)
```

Комментарий исходника

```
Callback for server connections.

@param Connection The QUIC connection handle
@param Context The app context (FQuicServer)
@param Event The connection event
```

<a id="sym-318070"></a>

## FQuicServer::_Function_class_

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 223 · prototype

```
FQuicServer::_Function_class_(QUIC_STREAM_CALLBACK)
```

Комментарий исходника

```
Callback for server streams.

@param Stream The QUIC stream handle
@param Context The app context (FQuicServer)
@param Event The stream event
```

<a id="sym-318071"></a>

## FQuicServer::OnListenerNewConnection

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 234 · prototype

```
QUIC_STATUS FQuicServer::OnListenerNewConnection(QUIC_LISTENER_EVENT * Event)
```

[Разбор связанной реализации](symbols-0319.md#sym-318034)

Комментарий исходника

```
Handles a connection attempt by a client.

@param Event The listener event
```

<a id="sym-318072"></a>

## FQuicServer::OnConnectionConnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 241 · prototype

```
void FQuicServer::OnConnectionConnected(HQUIC Connection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318035)

Комментарий исходника

```
Handles a connection after the handshake was completed.

@param Connection The connection handle
```

<a id="sym-318073"></a>

## FQuicServer::OnConnectionShutdownByTransport

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 249 · prototype

```
void FQuicServer::OnConnectionShutdownByTransport(HQUIC Connection,QuicUtils::HRESULT Status)
```

[Разбор связанной реализации](symbols-0319.md#sym-318036)

Комментарий исходника

```
Handles a connection after it was killed due to idle timeout.

@param Connection The connection handle
@param Status The shutdown event status
```

<a id="sym-318074"></a>

## FQuicServer::OnConnectionShutdownByPeer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 257 · prototype

```
void FQuicServer::OnConnectionShutdownByPeer(HQUIC Connection,QUIC_UINT62 ErrorCode)
```

[Разбор связанной реализации](symbols-0319.md#sym-318037)

Комментарий исходника

```
Handles a connection after it was killed by the peer.

@param Connection The connection handle
@param ErrorCode The QUIC error code
```

<a id="sym-318075"></a>

## FQuicServer::OnConnectionShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 265 · prototype

```
void FQuicServer::OnConnectionShutdownComplete(HQUIC Connection,BOOLEAN AppCloseInProgress)
```

[Разбор связанной реализации](symbols-0319.md#sym-318038)

Комментарий исходника

```
Handles a connection after its shutdown was completed, ready for cleanup.

@param Connection The connection handle
@param AppCloseInProgress Boolean indicating whether app close is already in progress
```

<a id="sym-318076"></a>

## FQuicServer::OnConnectionPeerStreamStarted

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 273 · prototype

```
void FQuicServer::OnConnectionPeerStreamStarted(HQUIC Connection,HQUIC Stream)
```

[Разбор связанной реализации](symbols-0319.md#sym-318039)

Комментарий исходника

```
Handles when a peer started a stream.

@param Connection The connection handle
@param Stream The stream handle
```

<a id="sym-318077"></a>

## FQuicServer::OnConnectionResumed

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 278 · prototype

```
void FQuicServer::OnConnectionResumed()
```

[Разбор связанной реализации](symbols-0319.md#sym-318040)

Комментарий исходника

```
Handles a succeeded TLS resumption of a previous session.
```

<a id="sym-318078"></a>

## FQuicServer::OnStreamShutdownComplete

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 285 · prototype

```
void FQuicServer::OnStreamShutdownComplete(HQUIC Stream) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318041)

Комментарий исходника

```
Closes a stream when both directions have been shut down.

@param Stream The stream handle
```

<a id="sym-318079"></a>

## FQuicServer::SendToStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 295 · prototype

```
void FQuicServer::SendToStream(const HQUIC Connection,const FOutboundMessage OutboundMessage)
```

[Разбор связанной реализации](symbols-0319.md#sym-318042)

Комментарий исходника

```
Sends the outbound buffers to the remote endpoint.

@param Connection The QUIC connection handle
@param OutboundMessage The outbound message
```

<a id="sym-318080"></a>

## FQuicServer::ReceiveFromStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 307 · prototype

```
bool FQuicServer::ReceiveFromStream(const FInboundQuicBuffer & QuicBuffer)
```

[Разбор связанной реализации](symbols-0319.md#sym-318043)

Комментарий исходника

```
Copy data from a stream buffer.

@param QuicBuffer The inbound QUIC buffer

@return Whether the operation succeeded
```

<a id="sym-318081"></a>

## FQuicServer::ReachedEndOfStream

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 314 · prototype

```
void FQuicServer::ReachedEndOfStream(const FInboundQuicBuffer & QuicBuffer)
```

[Разбор связанной реализации](symbols-0319.md#sym-318044)

Комментарий исходника

```
Prepares inbound data for processing.

@param QuicBuffer The inbound QUIC buffer
```

<a id="sym-318082"></a>

## FQuicServer::GetRemoteAddress

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 323 · prototype

```
QUIC_ADDR FQuicServer::GetRemoteAddress(HQUIC Connection) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318045)

Комментарий исходника

```
Get the remote address from a connection.

@param Connection The QUIC connection handle
```

<a id="sym-318083"></a>

## FQuicServer::ClearEndpointPort

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 330 · prototype

```
FIPv4Endpoint FQuicServer::ClearEndpointPort(const FIPv4Endpoint & Endpoint)
```

[Разбор связанной реализации](symbols-0319.md#sym-318046)

Комментарий исходника

```
Sets the endpoints port to zero.

@param Endpoint The endpoint address
```

<a id="sym-318084"></a>

## FQuicServer::FConnectionAttempts::FConnectionAttempts

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServer.h, строка 379 · function

```
FQuicServer::FConnectionAttempts::FConnectionAttempts()
```

AST · строки 379–382

```
380 Инициализирует — : NumCooldowns(0) , AttemptTimestamps(TArray<uint64>())
382 Пустое тело функции.
```

<a id="sym-318085"></a>

## FQuicServerHandler::FQuicServerHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServerHandler.h, строка 46 · function

```
FQuicServerHandler::FQuicServerHandler()
```

AST · строки 46–56

```
47 Инициализирует — : bSentHello(false) , bAuthenticated(false) , ConnectionState(EQuicHandlerState::Starting) , Endpoint(FIPv4Endpoint::Any) , Address({}) , Connection(nullptr) , Error(EQuicEndpointError::Normal) , RttMeasurements(TArray<uint32>()) , RttStart(FPlatformTime::Seconds())
56 Пустое тело функции.
```

<a id="sym-318086"></a>

## FQuicServerHandler::FQuicServerHandler

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServerHandler.h, строка 59 · function

```
FQuicServerHandler::FQuicServerHandler(const FIPv4Endpoint & InEndpoint,QUIC_ADDR InAddress,const HQUIC InConnection)
```

AST · строки 59–70

```
61 Инициализирует — : bSentHello(false) , bAuthenticated(false) , ConnectionState(EQuicHandlerState::Starting) , Endpoint(InEndpoint) , Address(InAddress) , Connection(InConnection) , Error(EQuicEndpointError::Normal) , RttMeasurements(TArray<uint32>()) , RttStart(FPlatformTime::Seconds())
70 Пустое тело функции.
```

<a id="sym-318087"></a>

## FQuicServerHandler::IsStarting

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServerHandler.h, строка 72 · function

```
bool FQuicServerHandler::IsStarting() const
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда EQuicHandlerState::Starting.

AST · строки 72–75

```
74 Возвращает ConnectionState == EQuicHandlerState::Starting
```

<a id="sym-318088"></a>

## FQuicServerHandler::IsRunning

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServerHandler.h, строка 77 · function

```
bool FQuicServerHandler::IsRunning() const
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда EQuicHandlerState::Running.

AST · строки 77–80

```
79 Возвращает ConnectionState == EQuicHandlerState::Running
```

<a id="sym-318089"></a>

## FQuicServerHandler::IsStopping

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServerHandler.h, строка 82 · function

```
bool FQuicServerHandler::IsStopping() const
```

Результат определяет оператор == для левого операнда ConnectionState и правого операнда EQuicHandlerState::Stopping.

AST · строки 82–85

```
84 Возвращает ConnectionState == EQuicHandlerState::Stopping
```

<a id="sym-318090"></a>

## FQuicServerHandler::NeedRttReset

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServerHandler.h, строка 87 · function

```
bool FQuicServerHandler::NeedRttReset() const
```

AST · строки 87–90

```
89 Возвращает (FPlatformTime::Seconds() - RttStart) > QUIC_STATS_RTTAVG_RESET_AFTER
```

<a id="sym-318091"></a>

## FQuicServerHandler::GetAverageRtt

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicServerHandler.h, строка 95 · function

```
double FQuicServerHandler::GetAverageRtt() const
```

AST · строки 95–105

```
97 Объявляет — uint32 RttSum = 0;
99 Перебор — for (uint32 RttPoint : RttMeasurements)
101   Обновляет RttSum операцией += с RttPoint
104 Возвращает RttSum / RttMeasurements.Num()
```

<a id="sym-318092"></a>

## QuicUtils::ConvertResult

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicUtils.cpp, строка 10 · function

```
FString QuicUtils::ConvertResult(HRESULT Result)
```

AST · строки 10–13

```
12 Возвращает FString::Printf(TEXT("0x%lx"), Result)
```

<a id="sym-318093"></a>

## QuicUtils::ConvertQuicStatus

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicUtils.cpp, строка 16 · function

```
EQuicEndpointError QuicUtils::ConvertQuicStatus(HRESULT Status)
```

AST · строки 16–136

```
18 Объявляет — EQuicEndpointError EndpointError;
20 Выбор ветви — switch (Status)
23   Ветка QUIC_STATUS_SUCCESS
25     Записывает в EndpointError значение EQuicEndpointError::Normal
26     Выходит из ближайшего цикла или switch — break;
28   Ветка QUIC_STATUS_OUT_OF_MEMORY
30     Записывает в EndpointError значение EQuicEndpointError::OutOfMemory
31     Выходит из ближайшего цикла или switch — break;
33   Ветка QUIC_STATUS_INVALID_PARAMETER
35     Записывает в EndpointError значение EQuicEndpointError::InvalidParameter
36     Выходит из ближайшего цикла или switch — break;
38   Ветка QUIC_STATUS_INVALID_STATE
40     Записывает в EndpointError значение EQuicEndpointError::InvalidState
41     Выходит из ближайшего цикла или switch — break;
43   Ветка QUIC_STATUS_NOT_SUPPORTED
45     Записывает в EndpointError значение EQuicEndpointError::NotSupported
46     Выходит из ближайшего цикла или switch — break;
48   Ветка QUIC_STATUS_NOT_FOUND
50     Записывает в EndpointError значение EQuicEndpointError::NotFound
51     Выходит из ближайшего цикла или switch — break;
53   Ветка QUIC_STATUS_BUFFER_TOO_SMALL
55     Записывает в EndpointError значение EQuicEndpointError::BufferTooSmall
56     Выходит из ближайшего цикла или switch — break;
58   Ветка QUIC_STATUS_HANDSHAKE_FAILURE
60     Записывает в EndpointError значение EQuicEndpointError::ConnectionHandshake
61     Выходит из ближайшего цикла или switch — break;
63   Ветка QUIC_STATUS_ABORTED
65     Записывает в EndpointError значение EQuicEndpointError::ConnectionAbort
66     Выходит из ближайшего цикла или switch — break;
68   Ветка QUIC_STATUS_ADDRESS_IN_USE
70     Записывает в EndpointError значение EQuicEndpointError::AddressInUse
71     Выходит из ближайшего цикла или switch — break;
73   Ветка QUIC_STATUS_INVALID_ADDRESS
75     Записывает в EndpointError значение EQuicEndpointError::InvalidAddress
76     Выходит из ближайшего цикла или switch — break;
78   Ветка QUIC_STATUS_CONNECTION_TIMEOUT
80     Записывает в EndpointError значение EQuicEndpointError::ConnectionTimeout
81     Выходит из ближайшего цикла или switch — break;
83   Ветка QUIC_STATUS_CONNECTION_IDLE
85     Записывает в EndpointError значение EQuicEndpointError::ConnectionIdle
86     Выходит из ближайшего цикла или switch — break;
88   Ветка QUIC_STATUS_INTERNAL_ERROR
90     Записывает в EndpointError значение EQuicEndpointError::InternalError
91     Выходит из ближайшего цикла или switch — break;
93   Ветка QUIC_STATUS_UNREACHABLE
95     Записывает в EndpointError значение EQuicEndpointError::ServerUnreachable
96     Выходит из ближайшего цикла или switch — break;
98   Ветка QUIC_STATUS_CONNECTION_REFUSED
100     Записывает в EndpointError значение EQuicEndpointError::ConnectionRefused
101     Выходит из ближайшего цикла или switch — break;
103   Ветка QUIC_STATUS_PROTOCOL_ERROR
105     Записывает в EndpointError значение EQuicEndpointError::Protocol
106     Выходит из ближайшего цикла или switch — break;
108   Ветка QUIC_STATUS_VER_NEG_ERROR
110     Записывает в EndpointError значение EQuicEndpointError::VersionNegotiation
111     Выходит из ближайшего цикла или switch — break;
113   Ветка QUIC_STATUS_USER_CANCELED
115     Записывает в EndpointError значение EQuicEndpointError::UserCanceled
116     Выходит из ближайшего цикла или switch — break;
118   Ветка QUIC_STATUS_ALPN_NEG_FAILURE
120     Записывает в EndpointError значение EQuicEndpointError::AlpnNegotiation
121     Выходит из ближайшего цикла или switch — break;
123   Ветка QUIC_STATUS_STREAM_LIMIT_REACHED
125     Записывает в EndpointError значение EQuicEndpointError::StreamLimit
126     Выходит из ближайшего цикла или switch — break;
128   Ветка default
130     Записывает в EndpointError значение EQuicEndpointError::Unknown
131     Выходит из ближайшего цикла или switch — break;
135 Возвращает EndpointError
```

<a id="sym-318094"></a>

## QuicUtils::GetEndpointErrorString

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicUtils.cpp, строка 139 · function

```
FString QuicUtils::GetEndpointErrorString(EQuicEndpointError Error)
```

AST · строки 139–259

```
141 Объявляет — FString ErrorMessage;
143 Выбор ветви — switch (Error)
146   Ветка EQuicEndpointError::Normal
148     Записывает в ErrorMessage значение ""
149     Выходит из ближайшего цикла или switch — break;
151   Ветка EQuicEndpointError::OutOfMemory
153     Записывает в ErrorMessage значение "QUIC ran out of memory"
154     Выходит из ближайшего цикла или switch — break;
156   Ветка EQuicEndpointError::InvalidParameter
158     Записывает в ErrorMessage значение "Invalid parameter supplied"
159     Выходит из ближайшего цикла или switch — break;
161   Ветка EQuicEndpointError::InvalidState
163     Записывает в ErrorMessage значение "Invalid state encountered"
164     Выходит из ближайшего цикла или switch — break;
166   Ветка EQuicEndpointError::NotSupported
168     Записывает в ErrorMessage значение "Operation not supported"
169     Выходит из ближайшего цикла или switch — break;
171   Ветка EQuicEndpointError::NotFound
173     Записывает в ErrorMessage значение "Object was not found"
174     Выходит из ближайшего цикла или switch — break;
176   Ветка EQuicEndpointError::BufferTooSmall
178     Записывает в ErrorMessage значение "Buffer is too small"
179     Выходит из ближайшего цикла или switch — break;
181   Ветка EQuicEndpointError::ConnectionHandshake
183     Записывает в ErrorMessage значение "Connection handshake failed"
184     Выходит из ближайшего цикла или switch — break;
186   Ветка EQuicEndpointError::ConnectionAbort
188     Записывает в ErrorMessage значение "Connection was aborted by transport"
189     Выходит из ближайшего цикла или switch — break;
191   Ветка EQuicEndpointError::AddressInUse
193     Записывает в ErrorMessage значение "Client address/port already in use"
194     Выходит из ближайшего цикла или switch — break;
196   Ветка EQuicEndpointError::InvalidAddress
198     Записывает в ErrorMessage значение "Remote address/port invalid"
199     Выходит из ближайшего цикла или switch — break;
201   Ветка EQuicEndpointError::ConnectionTimeout
203     Записывает в ErrorMessage значение "Connection timed out while waiting for a response from peer"
204     Выходит из ближайшего цикла или switch — break;
206   Ветка EQuicEndpointError::ConnectionIdle
208     Записывает в ErrorMessage значение "Connection timed out from inactivity"
209     Выходит из ближайшего цикла или switch — break;
211   Ветка EQuicEndpointError::InternalError
213     Записывает в ErrorMessage значение "Internal Error"
214     Выходит из ближайшего цикла или switch — break;
216   Ветка EQuicEndpointError::ServerUnreachable
218     Записывает в ErrorMessage значение "Server is unreachable"
219     Выходит из ближайшего цикла или switch — break;
221   Ветка EQuicEndpointError::ConnectionRefused
223     Записывает в ErrorMessage значение "Connection was refused"
224     Выходит из ближайшего цикла или switch — break;
226   Ветка EQuicEndpointError::Protocol
228     Записывает в ErrorMessage значение "Encountered protocol error"
229     Выходит из ближайшего цикла или switch — break;
231   Ветка EQuicEndpointError::VersionNegotiation
233     Записывает в ErrorMessage значение "Encountered error during version negotiation"
234     Выходит из ближайшего цикла или switch — break;
236   Ветка EQuicEndpointError::UserCanceled
238     Записывает в ErrorMessage значение "User canceled handshake"
239     Выходит из ближайшего цикла или switch — break;
241   Ветка EQuicEndpointError::AlpnNegotiation
243     Записывает в ErrorMessage значение "Handshake failed to negotiate common ALPN"
244     Выходит из ближайшего цикла или switch — break;
246   Ветка EQuicEndpointError::StreamLimit
248     Записывает в ErrorMessage значение "Stream limit was reached"
249     Выходит из ближайшего цикла или switch — break;
251   Ветка EQuicEndpointError::Unknown
253     Записывает в ErrorMessage значение "Unknown error occurred"
254     Выходит из ближайшего цикла или switch — break;
258 Возвращает ErrorMessage
```

<a id="sym-318095"></a>

## QuicUtils::ConvertResult

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicUtils.h, строка 22 · prototype

```
FString QuicUtils::ConvertResult(HRESULT Result)
```

[Разбор связанной реализации](symbols-0319.md#sym-318092)

Комментарий исходника

```
Convert HRESULT to FString.

@note Most HRESULT values are overriden/extended by msquic
https://github.com/microsoft/msquic/blob/main/docs/TSG.md#understanding-error-codes
https://github.com/microsoft/msquic/blob/main/src/inc/msquic_winuser.h
```

<a id="sym-318096"></a>

## QuicUtils::ConvertQuicStatus

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicUtils.h, строка 27 · prototype

```
EQuicEndpointError QuicUtils::ConvertQuicStatus(HRESULT Status)
```

[Разбор связанной реализации](symbols-0319.md#sym-318093)

Комментарий исходника

```
Convert HRESULT msquic status.
```

<a id="sym-318097"></a>

## QuicUtils::GetEndpointErrorString

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Private/QuicUtils.h, строка 29 · prototype

```
FString QuicUtils::GetEndpointErrorString(EQuicEndpointError Error)
```

[Разбор связанной реализации](symbols-0319.md#sym-318094)

<a id="sym-318098"></a>

## IQuicMessagingTransportModule::Get

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/IQuicMessagingTransportModule.h, строка 16 · function

```
IQuicMessagingTransportModule & IQuicMessagingTransportModule::Get()
```

Границы Ctags · строки 16–20

```
18 Объявляет — static const FName ModuleName = TEXT("QuicMessagingTransport");
19 Возвращает FModuleManager::Get().GetModuleChecked<IQuicMessagingTransportModule>(ModuleName)
```

<a id="sym-318099"></a>

## FQuicEndpointManager::FQuicEndpointManager

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 55 · prototype

```
FQuicEndpointManager::FQuicEndpointManager()
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-318100"></a>

## FQuicEndpointManager::FQuicEndpointManager

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 62 · prototype

```
FQuicEndpointManager::FQuicEndpointManager(TSharedRef<FQuicEndpointConfig> InEndpointConfig)
```

[Разбор связанной реализации](symbols-0318.md#sym-317965)

Комментарий исходника

```
Initialize endpoint manager with default mode as client.

@param InEndpointConfig The endpoint config
```

<a id="sym-318101"></a>

## FQuicEndpointManager::~FQuicEndpointManager

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 68 · prototype

```
FQuicEndpointManager::~FQuicEndpointManager()
```

[Разбор связанной реализации](symbols-0318.md#sym-317967)

Комментарий исходника

```
Default destructor.
```

<a id="sym-318102"></a>

## FQuicEndpointManager::Shutdown

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 75 · prototype

```
void FQuicEndpointManager::Shutdown()
```

[Разбор связанной реализации](symbols-0318.md#sym-317968)

Комментарий исходника

```
Shutdown endpoint manager and kill client/server threads.
```

<a id="sym-318103"></a>

## FQuicEndpointManager::LoadClientConfiguration

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 82 · prototype

```
HQUIC FQuicEndpointManager::LoadClientConfiguration() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317969)

Комментарий исходника

```
Load the client configuration.
```

<a id="sym-318104"></a>

## FQuicEndpointManager::LoadServerConfiguration

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 90 · prototype

```
HQUIC FQuicEndpointManager::LoadServerConfiguration(FString CertificatePath,FString PrivateKeyPath) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317970)

Комментарий исходника

```
Load the server configuration.

@param CertificatePath Path to the certificate
@param PrivateKeyPath Path to the private key
```

<a id="sym-318105"></a>

## FQuicEndpointManager::InitializeServer

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 100 · prototype

```
void FQuicEndpointManager::InitializeServer()
```

[Разбор связанной реализации](symbols-0318.md#sym-317971)

Комментарий исходника

```
Set endpoint manager to operate in server mode and initialize server.

@see Authentication
```

<a id="sym-318106"></a>

## FQuicEndpointManager::AddClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 109 · prototype

```
void FQuicEndpointManager::AddClient(const FIPv4Endpoint & ClientEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317972)

Комментарий исходника

```
Add remote endpoint client.

@param ClientEndpoint The client endpoint that will be connected to
```

<a id="sym-318107"></a>

## FQuicEndpointManager::RemoveClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 116 · prototype

```
void FQuicEndpointManager::RemoveClient(const FIPv4Endpoint & ClientEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317973)

Комментарий исходника

```
Remove remote endpoint client.

@param ClientEndpoint The client endpoint that will be removed
```

<a id="sym-318108"></a>

## FQuicEndpointManager::ReconnectClient

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 123 · prototype

```
void FQuicEndpointManager::ReconnectClient(const FIPv4Endpoint ClientEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317974)

Комментарий исходника

```
Reconnect remote endpoint client.

@param ClientEndpoint The client endpoint that will be reconnected
```

<a id="sym-318109"></a>

## FQuicEndpointManager::IsEndpointAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 135 · prototype

```
bool FQuicEndpointManager::IsEndpointAuthenticated(const FGuid & NodeId) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317975)

Комментарий исходника

```
Check if a QuicServerHandler endpoint is authenticated.

@param NodeId The endpoint associated with this node
@return True if the endpoint is authenticated
@note This is only used for QuicServers
@see Authentication
```

<a id="sym-318110"></a>

## FQuicEndpointManager::SetEndpointAuthenticated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 144 · prototype

```
void FQuicEndpointManager::SetEndpointAuthenticated(const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-0318.md#sym-317976)

Комментарий исходника

```
Set QuicServerHandler endpoint as authenticated.

@param NodeId The endpoint associated with this node
@note This is only used for QuicServers
@see Authentication
```

<a id="sym-318111"></a>

## FQuicEndpointManager::DisconnectNode

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 151 · prototype

```
void FQuicEndpointManager::DisconnectNode(const FGuid & NodeId)
```

[Разбор связанной реализации](symbols-0318.md#sym-317977)

Комментарий исходника

```
Disconnect a node.

@param NodeId The node identifier
```

<a id="sym-318112"></a>

## FQuicEndpointManager::DisconnectEndpoint

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 158 · prototype

```
void FQuicEndpointManager::DisconnectEndpoint(const FIPv4Endpoint & Endpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317978)

Комментарий исходника

```
Disconnect an endpoint.

@param Endpoint The endpoint address
```

<a id="sym-318113"></a>

## FQuicEndpointManager::EnqueueOutboundMessages

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 170 · prototype

```
void FQuicEndpointManager::EnqueueOutboundMessages(FQuicPayloadPtr Data,const TArray<TTuple<FGuid,uint32>> & MessageMetas,const EQuicMessageType MessageType)
```

[Разбор связанной реализации](symbols-0318.md#sym-317979)

Комментарий исходника

```
Enqueues outbound messages on all recipient endpoints.

@param Data The message data
@param MessageMetas The message recipient node identifiers and associated message ID
@param MessageType The message type
@see Authentication and EQuicMessageType
```

<a id="sym-318114"></a>

## FQuicEndpointManager::DECLARE_DELEGATE_OneParam

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 178 · function

```
FQuicEndpointManager::DECLARE_DELEGATE_OneParam(FOnMessageDelivered,const uint32)
```

Границы Ctags · строки 178–182

```
181 Возвращает MessageDeliveredDelegate
```

<a id="sym-318115"></a>

## FQuicEndpointManager::ValidateInboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 191 · prototype

```
void FQuicEndpointManager::ValidateInboundMessage(const FInboundMessage InboundMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317980)

Комментарий исходника

```
Validates InboundMessage and passes it to MessageProcessor.

@param InboundMessage The inbound message
```

<a id="sym-318116"></a>

## FQuicEndpointManager::IsMessageValid

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 198 · prototype

```
bool FQuicEndpointManager::IsMessageValid(const FInboundMessage InboundMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317982)

Комментарий исходника

```
Checks if a message is valid.

@param InboundMessage The inbound message
```

<a id="sym-318117"></a>

## FQuicEndpointManager::SendEndpointHello

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 205 · prototype

```
void FQuicEndpointManager::SendEndpointHello(const FInboundMessage & InboundMessage)
```

[Разбор связанной реализации](symbols-0318.md#sym-317981)

Комментарий исходника

```
Instructs the appropriate endpoint or handler to send a hello message.

@param InboundMessage The inbound message
```

<a id="sym-318118"></a>

## FQuicEndpointManager::DECLARE_DELEGATE_OneParam

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 214 · function

```
FQuicEndpointManager::DECLARE_DELEGATE_OneParam(FOnMessageValidated,const FInboundMessage)
```

Границы Ctags · строки 214–218

```
217 Возвращает MessageValidatedDelegate
```

<a id="sym-318119"></a>

## FQuicEndpointManager::SerializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 227 · prototype

```
FQuicPayloadPtr FQuicEndpointManager::SerializeHeader(FMessageHeader & MessageHeader) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317983)

Комментарий исходника

```
Forward for the serialize header delegate.

@param MessageHeader The message header
```

<a id="sym-318120"></a>

## FQuicEndpointManager::DeserializeHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 235 · prototype

```
FMessageHeader FQuicEndpointManager::DeserializeHeader(const FQuicPayloadPtr HeaderData) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317984)

Комментарий исходника

```
Forward for the deserialize header delegate.

@param HeaderData The header data
```

<a id="sym-318121"></a>

## FQuicEndpointManager::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 245 · function

```
FQuicEndpointManager::DECLARE_DELEGATE_RetVal_OneParam(FQuicPayloadPtr,FOnSerializeHeader,FMessageHeader &)
```

Границы Ctags · строки 245–249

```
248 Возвращает SerializeHeaderDelegate
```

<a id="sym-318122"></a>

## FQuicEndpointManager::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 256 · function

```
FQuicEndpointManager::DECLARE_DELEGATE_RetVal_OneParam(FMessageHeader,FOnDeserializeHeader,FQuicPayloadPtr)
```

Границы Ctags · строки 256–260

```
259 Возвращает DeserializeHeaderDelegate
```

<a id="sym-318123"></a>

## FQuicEndpointManager::EndpointNodeDiscovered

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 271 · prototype

```
void FQuicEndpointManager::EndpointNodeDiscovered(const FGuid NodeId,const FIPv4Endpoint & NodeEndpoint,const FIPv4Endpoint & LocalEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317985)

Комментарий исходника

```
Register discovered endpoint node.

@param NodeId The node ID
@param NodeEndpoint The node endpoint address
@param LocalEndpoint The local endpoint
```

<a id="sym-318124"></a>

## FQuicEndpointManager::EndpointNodeLost

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 280 · prototype

```
void FQuicEndpointManager::EndpointNodeLost(const FGuid NodeId,const FIPv4Endpoint LostEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317986)

Комментарий исходника

```
De-register lost endpoint node.

@param NodeId The node ID
@param LostEndpoint The lost endpoint address
```

<a id="sym-318125"></a>

## FQuicEndpointManager::DECLARE_DELEGATE_OneParam

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 287 · function

```
FQuicEndpointManager::DECLARE_DELEGATE_OneParam(FOnEndpointNodeDiscovered,const FGuid &)
```

Границы Ctags · строки 287–291

```
290 Возвращает EndpointNodeDiscoveredDelegate
```

<a id="sym-318126"></a>

## FQuicEndpointManager::DECLARE_DELEGATE_OneParam

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 298 · function

```
FQuicEndpointManager::DECLARE_DELEGATE_OneParam(FOnEndpointNodeLost,const FGuid &)
```

Границы Ctags · строки 298–302

```
301 Возвращает EndpointNodeLostDelegate
```

<a id="sym-318127"></a>

## FQuicEndpointManager::DECLARE_DELEGATE_ThreeParams

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 309 · function

```
FQuicEndpointManager::DECLARE_DELEGATE_ThreeParams(FOnClientConnectionChanged,const FGuid &,const FIPv4Endpoint &,const EQuicClientConnectionChange)
```

Границы Ctags · строки 309–315

```
314 Возвращает ClientConnectionChangedDelegate
```

<a id="sym-318128"></a>

## FQuicEndpointManager::GetKnownNodeId

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 324 · prototype

```
TOptional<FGuid> FQuicEndpointManager::GetKnownNodeId(const FIPv4Endpoint & Endpoint) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317987)

Комментарий исходника

```
Get the NodeId of a known endpoint.

@param Endpoint The endpoint

@return Optional FGuid if the node was found
```

<a id="sym-318129"></a>

## FQuicEndpointManager::GetKnownNodeIds

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 329 · prototype

```
TArray<FGuid> FQuicEndpointManager::GetKnownNodeIds() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317989)

Комментарий исходника

```
Get a list of known NodeIds.
```

<a id="sym-318130"></a>

## FQuicEndpointManager::IsEndpointKnown

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 336 · prototype

```
bool FQuicEndpointManager::IsEndpointKnown(const FIPv4Endpoint Endpoint) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317988)

Комментарий исходника

```
Check if an endpoint is associated with a known node.

@param Endpoint The endpoint
```

<a id="sym-318131"></a>

## FQuicEndpointManager::GetKnownEndpoints

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 341 · prototype

```
TArray<FIPv4Endpoint> FQuicEndpointManager::GetKnownEndpoints() const
```

[Разбор связанной реализации](symbols-0318.md#sym-317990)

Комментарий исходника

```
Get a list of the known endpoints.
```

<a id="sym-318132"></a>

## FQuicEndpointManager::GetStats

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 348 · prototype

```
FMessageTransportStatistics FQuicEndpointManager::GetStats(FGuid NodeId) const
```

[Разбор связанной реализации](symbols-0318.md#sym-317991)

Комментарий исходника

```
Get the network/transport statistics for a node.

@param NodeId The node ID
```

<a id="sym-318133"></a>

## FQuicEndpointManager::EndpointDisconnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 358 · prototype

```
void FQuicEndpointManager::EndpointDisconnected(const FIPv4Endpoint DisconnectedEndpoint,EQuicEndpointError Reason)
```

[Разбор связанной реализации](symbols-0318.md#sym-317992)

Комментарий исходника

```
Removes a disconnected endpoint.

@param DisconnectedEndpoint The disconnected endpoint
@param Reason The disconnect reason
```

<a id="sym-318134"></a>

## FQuicEndpointManager::CheckLoseNode

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 366 · prototype

```
void FQuicEndpointManager::CheckLoseNode(const FIPv4Endpoint LostEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317993)

Комментарий исходника

```
Checks if the lost endpoint node is still registered and removes it.

@param LostEndpoint The lost endpoint
```

<a id="sym-318135"></a>

## FQuicEndpointManager::EndpointConnected

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 373 · prototype

```
void FQuicEndpointManager::EndpointConnected(const FIPv4Endpoint & ConnectedEndpoint)
```

[Разбор связанной реализации](symbols-0318.md#sym-317994)

Комментарий исходника

```
Adds a DiscoveryTimeout entry if discovery timeouts are enabled.

@param ConnectedEndpoint The connected endpoint
```

<a id="sym-318136"></a>

## FQuicEndpointManager::CheckDiscoveryTimeout

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 380 · prototype

```
void FQuicEndpointManager::CheckDiscoveryTimeout()
```

[Разбор связанной реализации](symbols-0318.md#sym-317995)

Комментарий исходника

```
Regularly called to check if any of the endpoints have reached
the discovery timeout. Timed out endpoints will be disconnected.
```

<a id="sym-318137"></a>

## FQuicEndpointManager::EndpointStatisticsUpdated

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicEndpointManager.h, строка 387 · prototype

```
void FQuicEndpointManager::EndpointStatisticsUpdated(const FMessageTransportStatistics TransportStats)
```

[Разбор связанной реализации](symbols-0318.md#sym-317996)

Комментарий исходника

```
Updates a KnownNode with new endpoint transport statistics.

@param TransportStats The endpoint transport statistics
```

<a id="sym-318138"></a>

## FMessageHeader::FMessageHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicMessages.h, строка 40 · function

```
FMessageHeader::FMessageHeader()
```

AST · строки 40–45

```
41 Инициализирует — : MessageType(EQuicMessageType::Hello) , RecipientId(FGuid::NewGuid()) , SenderId(FGuid::NewGuid()) , SerializedMessageSize(0)
45 Пустое тело функции.
```

<a id="sym-318139"></a>

## FMessageHeader::FMessageHeader

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicMessages.h, строка 48 · function

```
FMessageHeader::FMessageHeader(const EQuicMessageType InMessageType,const FGuid InRecipientId,const FGuid InSenderId,const uint32 InSerializedMessageSize)
```

AST · строки 48–54

```
50 Инициализирует — : MessageType(InMessageType) , RecipientId(InRecipientId) , SenderId(InSenderId) , SerializedMessageSize(InSerializedMessageSize)
54 Пустое тело функции.
```

<a id="sym-318140"></a>

## FInboundMessage::FInboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicMessages.h, строка 76 · function

```
FInboundMessage::FInboundMessage()
```

AST · строки 76–81

```
77 Инициализирует — : UnserializedMessage(nullptr) , MessageHeader(FMessageHeader()) , Sender(FIPv4Endpoint::Any) , Receiver(FIPv4Endpoint::Any)
81 Пустое тело функции.
```

<a id="sym-318141"></a>

## FInboundMessage::FInboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicMessages.h, строка 84 · function

```
FInboundMessage::FInboundMessage(FQuicPayloadPtr InUnserializedMessage,const FMessageHeader & InMessageHeader,const FIPv4Endpoint & InSender,const FIPv4Endpoint & InReceiver)
```

AST · строки 84–92

```
88 Инициализирует — : UnserializedMessage(InUnserializedMessage) , MessageHeader(InMessageHeader) , Sender(InSender) , Receiver(InReceiver)
92 Пустое тело функции.
```

<a id="sym-318142"></a>

## FOutboundMessage::FOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicMessages.h, строка 114 · function

```
FOutboundMessage::FOutboundMessage()
```

AST · строки 114–119

```
115 Инициализирует — : Recipient(FIPv4Endpoint::Any) , bHasPayload(false) , SerializedPayload(nullptr) , SerializedHeader(nullptr)
119 Пустое тело функции.
```

<a id="sym-318143"></a>

## FOutboundMessage::FOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicMessages.h, строка 122 · function

```
FOutboundMessage::FOutboundMessage(const FIPv4Endpoint InRecipient,const FQuicPayloadPtr InSerializedMessage,const FQuicPayloadPtr InSerializedHeader)
```

AST · строки 122–129

```
125 Инициализирует — : Recipient(InRecipient) , bHasPayload(true) , SerializedPayload(InSerializedMessage) , SerializedHeader(InSerializedHeader)
129 Пустое тело функции.
```

<a id="sym-318144"></a>

## FOutboundMessage::FOutboundMessage

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicMessages.h, строка 132 · function

```
FOutboundMessage::FOutboundMessage(const FIPv4Endpoint InRecipient,const FQuicPayloadPtr InSerializedHeader)
```

AST · строки 132–138

```
134 Инициализирует — : Recipient(InRecipient) , bHasPayload(false) , SerializedPayload(nullptr) , SerializedHeader(InSerializedHeader)
138 Пустое тело функции.
```

<a id="sym-318145"></a>

## FQuicNodeInfo::FQuicNodeInfo

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicNodeInfo.h, строка 31 · function

```
FQuicNodeInfo::FQuicNodeInfo()
```

AST · строки 31–37

```
32 Инициализирует — : Endpoint(FIPv4Endpoint::Any) , NodeId(FGuid::NewGuid()) , LocalEndpoint(FIPv4Endpoint::Any) , bIsAuthenticated(false) , Statistics({})
37 Пустое тело функции.
```

<a id="sym-318146"></a>

## FQuicNodeInfo::FQuicNodeInfo

Plugins/Experimental/QuicMessaging/Source/QuicMessagingTransport/Public/QuicNodeInfo.h, строка 40 · function

```
FQuicNodeInfo::FQuicNodeInfo(const FIPv4Endpoint & InEndpoint,const FGuid & InNodeId,const FIPv4Endpoint & InLocalEndpoint)
```

AST · строки 40–47

```
42 Инициализирует — : Endpoint(InEndpoint) , NodeId(InNodeId) , LocalEndpoint(InLocalEndpoint) , bIsAuthenticated(false) , Statistics({})
47 Пустое тело функции.
```

<a id="sym-318147"></a>

## FRawInputKeys::GenericUSBController_Axis1

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 140 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis1(FRawInputKeyNames::GenericUSBController_Axis1)
```

Комментарий исходника

```
USB controller (Wheels, flight stick etc)
```

<a id="sym-318148"></a>

## FRawInputKeys::GenericUSBController_Axis2

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 141 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis2(FRawInputKeyNames::GenericUSBController_Axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-318149"></a>

## FRawInputKeys::GenericUSBController_Axis3

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 142 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis3(FRawInputKeyNames::GenericUSBController_Axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-318150"></a>

## FRawInputKeys::GenericUSBController_Axis4

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 143 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis4(FRawInputKeyNames::GenericUSBController_Axis4)
```

Реализация для этой записи пока не установлена.

<a id="sym-318151"></a>

## FRawInputKeys::GenericUSBController_Axis5

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 144 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis5(FRawInputKeyNames::GenericUSBController_Axis5)
```

Реализация для этой записи пока не установлена.

<a id="sym-318152"></a>

## FRawInputKeys::GenericUSBController_Axis6

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 145 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis6(FRawInputKeyNames::GenericUSBController_Axis6)
```

Реализация для этой записи пока не установлена.

<a id="sym-318153"></a>

## FRawInputKeys::GenericUSBController_Axis7

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 146 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis7(FRawInputKeyNames::GenericUSBController_Axis7)
```

Реализация для этой записи пока не установлена.

<a id="sym-318154"></a>

## FRawInputKeys::GenericUSBController_Axis8

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 147 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis8(FRawInputKeyNames::GenericUSBController_Axis8)
```

Реализация для этой записи пока не установлена.

<a id="sym-318155"></a>

## FRawInputKeys::GenericUSBController_Axis9

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 148 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis9(FRawInputKeyNames::GenericUSBController_Axis9)
```

Реализация для этой записи пока не установлена.

<a id="sym-318156"></a>

## FRawInputKeys::GenericUSBController_Axis10

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 149 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis10(FRawInputKeyNames::GenericUSBController_Axis10)
```

Реализация для этой записи пока не установлена.

<a id="sym-318157"></a>

## FRawInputKeys::GenericUSBController_Axis11

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 150 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis11(FRawInputKeyNames::GenericUSBController_Axis11)
```

Реализация для этой записи пока не установлена.

<a id="sym-318158"></a>

## FRawInputKeys::GenericUSBController_Axis12

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 151 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis12(FRawInputKeyNames::GenericUSBController_Axis12)
```

Реализация для этой записи пока не установлена.

<a id="sym-318159"></a>

## FRawInputKeys::GenericUSBController_Axis13

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 152 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis13(FRawInputKeyNames::GenericUSBController_Axis13)
```

Реализация для этой записи пока не установлена.

<a id="sym-318160"></a>

## FRawInputKeys::GenericUSBController_Axis14

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 153 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis14(FRawInputKeyNames::GenericUSBController_Axis14)
```

Реализация для этой записи пока не установлена.

<a id="sym-318161"></a>

## FRawInputKeys::GenericUSBController_Axis15

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 154 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis15(FRawInputKeyNames::GenericUSBController_Axis15)
```

Реализация для этой записи пока не установлена.

<a id="sym-318162"></a>

## FRawInputKeys::GenericUSBController_Axis16

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 155 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis16(FRawInputKeyNames::GenericUSBController_Axis16)
```

Реализация для этой записи пока не установлена.

<a id="sym-318163"></a>

## FRawInputKeys::GenericUSBController_Axis17

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 156 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis17(FRawInputKeyNames::GenericUSBController_Axis17)
```

Реализация для этой записи пока не установлена.

<a id="sym-318164"></a>

## FRawInputKeys::GenericUSBController_Axis18

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 157 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis18(FRawInputKeyNames::GenericUSBController_Axis18)
```

Реализация для этой записи пока не установлена.

<a id="sym-318165"></a>

## FRawInputKeys::GenericUSBController_Axis19

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 158 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis19(FRawInputKeyNames::GenericUSBController_Axis19)
```

Реализация для этой записи пока не установлена.

<a id="sym-318166"></a>

## FRawInputKeys::GenericUSBController_Axis20

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 159 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis20(FRawInputKeyNames::GenericUSBController_Axis20)
```

Реализация для этой записи пока не установлена.

<a id="sym-318167"></a>

## FRawInputKeys::GenericUSBController_Axis21

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 160 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis21(FRawInputKeyNames::GenericUSBController_Axis21)
```

Реализация для этой записи пока не установлена.

<a id="sym-318168"></a>

## FRawInputKeys::GenericUSBController_Axis22

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 161 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis22(FRawInputKeyNames::GenericUSBController_Axis22)
```

Реализация для этой записи пока не установлена.

<a id="sym-318169"></a>

## FRawInputKeys::GenericUSBController_Axis23

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 162 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis23(FRawInputKeyNames::GenericUSBController_Axis23)
```

Реализация для этой записи пока не установлена.

<a id="sym-318170"></a>

## FRawInputKeys::GenericUSBController_Axis24

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 163 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Axis24(FRawInputKeyNames::GenericUSBController_Axis24)
```

Реализация для этой записи пока не установлена.

<a id="sym-318171"></a>

## FRawInputKeys::GenericUSBController_Button1

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 165 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button1(FRawInputKeyNames::GenericUSBController_Button1)
```

Реализация для этой записи пока не установлена.

<a id="sym-318172"></a>

## FRawInputKeys::GenericUSBController_Button2

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 166 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button2(FRawInputKeyNames::GenericUSBController_Button2)
```

Реализация для этой записи пока не установлена.

<a id="sym-318173"></a>

## FRawInputKeys::GenericUSBController_Button3

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 167 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button3(FRawInputKeyNames::GenericUSBController_Button3)
```

Реализация для этой записи пока не установлена.

<a id="sym-318174"></a>

## FRawInputKeys::GenericUSBController_Button4

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 168 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button4(FRawInputKeyNames::GenericUSBController_Button4)
```

Реализация для этой записи пока не установлена.

<a id="sym-318175"></a>

## FRawInputKeys::GenericUSBController_Button5

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 169 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button5(FRawInputKeyNames::GenericUSBController_Button5)
```

Реализация для этой записи пока не установлена.

<a id="sym-318176"></a>

## FRawInputKeys::GenericUSBController_Button6

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 170 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button6(FRawInputKeyNames::GenericUSBController_Button6)
```

Реализация для этой записи пока не установлена.

<a id="sym-318177"></a>

## FRawInputKeys::GenericUSBController_Button7

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 171 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button7(FRawInputKeyNames::GenericUSBController_Button7)
```

Реализация для этой записи пока не установлена.

<a id="sym-318178"></a>

## FRawInputKeys::GenericUSBController_Button8

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 172 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button8(FRawInputKeyNames::GenericUSBController_Button8)
```

Реализация для этой записи пока не установлена.

<a id="sym-318179"></a>

## FRawInputKeys::GenericUSBController_Button9

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 173 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button9(FRawInputKeyNames::GenericUSBController_Button9)
```

Реализация для этой записи пока не установлена.

<a id="sym-318180"></a>

## FRawInputKeys::GenericUSBController_Button10

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 174 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button10(FRawInputKeyNames::GenericUSBController_Button10)
```

Реализация для этой записи пока не установлена.

<a id="sym-318181"></a>

## FRawInputKeys::GenericUSBController_Button11

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 175 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button11(FRawInputKeyNames::GenericUSBController_Button11)
```

Реализация для этой записи пока не установлена.

<a id="sym-318182"></a>

## FRawInputKeys::GenericUSBController_Button12

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 176 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button12(FRawInputKeyNames::GenericUSBController_Button12)
```

Реализация для этой записи пока не установлена.

<a id="sym-318183"></a>

## FRawInputKeys::GenericUSBController_Button13

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 177 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button13(FRawInputKeyNames::GenericUSBController_Button13)
```

Реализация для этой записи пока не установлена.

<a id="sym-318184"></a>

## FRawInputKeys::GenericUSBController_Button14

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 178 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button14(FRawInputKeyNames::GenericUSBController_Button14)
```

Реализация для этой записи пока не установлена.

<a id="sym-318185"></a>

## FRawInputKeys::GenericUSBController_Button15

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 179 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button15(FRawInputKeyNames::GenericUSBController_Button15)
```

Реализация для этой записи пока не установлена.

<a id="sym-318186"></a>

## FRawInputKeys::GenericUSBController_Button16

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 180 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button16(FRawInputKeyNames::GenericUSBController_Button16)
```

Реализация для этой записи пока не установлена.

<a id="sym-318187"></a>

## FRawInputKeys::GenericUSBController_Button17

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 181 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button17(FRawInputKeyNames::GenericUSBController_Button17)
```

Реализация для этой записи пока не установлена.

<a id="sym-318188"></a>

## FRawInputKeys::GenericUSBController_Button18

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 182 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button18(FRawInputKeyNames::GenericUSBController_Button18)
```

Реализация для этой записи пока не установлена.

<a id="sym-318189"></a>

## FRawInputKeys::GenericUSBController_Button19

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 183 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button19(FRawInputKeyNames::GenericUSBController_Button19)
```

Реализация для этой записи пока не установлена.

<a id="sym-318190"></a>

## FRawInputKeys::GenericUSBController_Button20

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 184 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button20(FRawInputKeyNames::GenericUSBController_Button20)
```

Реализация для этой записи пока не установлена.

<a id="sym-318191"></a>

## FRawInputKeys::GenericUSBController_Button21

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 185 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button21(FRawInputKeyNames::GenericUSBController_Button21)
```

Реализация для этой записи пока не установлена.

<a id="sym-318192"></a>

## FRawInputKeys::GenericUSBController_Button22

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 186 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button22(FRawInputKeyNames::GenericUSBController_Button22)
```

Реализация для этой записи пока не установлена.

<a id="sym-318193"></a>

## FRawInputKeys::GenericUSBController_Button23

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 187 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button23(FRawInputKeyNames::GenericUSBController_Button23)
```

Реализация для этой записи пока не установлена.

<a id="sym-318194"></a>

## FRawInputKeys::GenericUSBController_Button24

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 188 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button24(FRawInputKeyNames::GenericUSBController_Button24)
```

Реализация для этой записи пока не установлена.

<a id="sym-318195"></a>

## FRawInputKeys::GenericUSBController_Button25

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 189 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button25(FRawInputKeyNames::GenericUSBController_Button25)
```

Реализация для этой записи пока не установлена.

<a id="sym-318196"></a>

## FRawInputKeys::GenericUSBController_Button26

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 190 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button26(FRawInputKeyNames::GenericUSBController_Button26)
```

Реализация для этой записи пока не установлена.

<a id="sym-318197"></a>

## FRawInputKeys::GenericUSBController_Button27

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 191 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button27(FRawInputKeyNames::GenericUSBController_Button27)
```

Реализация для этой записи пока не установлена.

<a id="sym-318198"></a>

## FRawInputKeys::GenericUSBController_Button28

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 192 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button28(FRawInputKeyNames::GenericUSBController_Button28)
```

Реализация для этой записи пока не установлена.

<a id="sym-318199"></a>

## FRawInputKeys::GenericUSBController_Button29

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 193 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button29(FRawInputKeyNames::GenericUSBController_Button29)
```

Реализация для этой записи пока не установлена.

<a id="sym-318200"></a>

## FRawInputKeys::GenericUSBController_Button30

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 194 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button30(FRawInputKeyNames::GenericUSBController_Button30)
```

Реализация для этой записи пока не установлена.

<a id="sym-318201"></a>

## FRawInputKeys::GenericUSBController_Button31

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 195 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button31(FRawInputKeyNames::GenericUSBController_Button31)
```

Реализация для этой записи пока не установлена.

<a id="sym-318202"></a>

## FRawInputKeys::GenericUSBController_Button32

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 196 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button32(FRawInputKeyNames::GenericUSBController_Button32)
```

Реализация для этой записи пока не установлена.

<a id="sym-318203"></a>

## FRawInputKeys::GenericUSBController_Button33

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 197 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button33(FRawInputKeyNames::GenericUSBController_Button33)
```

Реализация для этой записи пока не установлена.

<a id="sym-318204"></a>

## FRawInputKeys::GenericUSBController_Button34

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 198 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button34(FRawInputKeyNames::GenericUSBController_Button34)
```

Реализация для этой записи пока не установлена.

<a id="sym-318205"></a>

## FRawInputKeys::GenericUSBController_Button35

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 199 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button35(FRawInputKeyNames::GenericUSBController_Button35)
```

Реализация для этой записи пока не установлена.

<a id="sym-318206"></a>

## FRawInputKeys::GenericUSBController_Button36

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 200 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button36(FRawInputKeyNames::GenericUSBController_Button36)
```

Реализация для этой записи пока не установлена.

<a id="sym-318207"></a>

## FRawInputKeys::GenericUSBController_Button37

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 201 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button37(FRawInputKeyNames::GenericUSBController_Button37)
```

Реализация для этой записи пока не установлена.

<a id="sym-318208"></a>

## FRawInputKeys::GenericUSBController_Button38

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 202 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button38(FRawInputKeyNames::GenericUSBController_Button38)
```

Реализация для этой записи пока не установлена.

<a id="sym-318209"></a>

## FRawInputKeys::GenericUSBController_Button39

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 203 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button39(FRawInputKeyNames::GenericUSBController_Button39)
```

Реализация для этой записи пока не установлена.

<a id="sym-318210"></a>

## FRawInputKeys::GenericUSBController_Button40

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 204 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button40(FRawInputKeyNames::GenericUSBController_Button40)
```

Реализация для этой записи пока не установлена.

<a id="sym-318211"></a>

## FRawInputKeys::GenericUSBController_Button41

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 205 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button41(FRawInputKeyNames::GenericUSBController_Button41)
```

Реализация для этой записи пока не установлена.

<a id="sym-318212"></a>

## FRawInputKeys::GenericUSBController_Button42

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 206 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button42(FRawInputKeyNames::GenericUSBController_Button42)
```

Реализация для этой записи пока не установлена.

<a id="sym-318213"></a>

## FRawInputKeys::GenericUSBController_Button43

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 207 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button43(FRawInputKeyNames::GenericUSBController_Button43)
```

Реализация для этой записи пока не установлена.

<a id="sym-318214"></a>

## FRawInputKeys::GenericUSBController_Button44

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 208 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button44(FRawInputKeyNames::GenericUSBController_Button44)
```

Реализация для этой записи пока не установлена.

<a id="sym-318215"></a>

## FRawInputKeys::GenericUSBController_Button45

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 209 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button45(FRawInputKeyNames::GenericUSBController_Button45)
```

Реализация для этой записи пока не установлена.

<a id="sym-318216"></a>

## FRawInputKeys::GenericUSBController_Button46

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 210 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button46(FRawInputKeyNames::GenericUSBController_Button46)
```

Реализация для этой записи пока не установлена.

<a id="sym-318217"></a>

## FRawInputKeys::GenericUSBController_Button47

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 211 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button47(FRawInputKeyNames::GenericUSBController_Button47)
```

Реализация для этой записи пока не установлена.

<a id="sym-318218"></a>

## FRawInputKeys::GenericUSBController_Button48

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 212 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button48(FRawInputKeyNames::GenericUSBController_Button48)
```

Реализация для этой записи пока не установлена.

<a id="sym-318219"></a>

## FRawInputKeys::GenericUSBController_Button49

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 213 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button49(FRawInputKeyNames::GenericUSBController_Button49)
```

Реализация для этой записи пока не установлена.

<a id="sym-318220"></a>

## FRawInputKeys::GenericUSBController_Button50

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 214 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button50(FRawInputKeyNames::GenericUSBController_Button50)
```

Реализация для этой записи пока не установлена.

<a id="sym-318221"></a>

## FRawInputKeys::GenericUSBController_Button51

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 215 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button51(FRawInputKeyNames::GenericUSBController_Button51)
```

Реализация для этой записи пока не установлена.

<a id="sym-318222"></a>

## FRawInputKeys::GenericUSBController_Button52

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 216 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button52(FRawInputKeyNames::GenericUSBController_Button52)
```

Реализация для этой записи пока не установлена.

<a id="sym-318223"></a>

## FRawInputKeys::GenericUSBController_Button53

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 217 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button53(FRawInputKeyNames::GenericUSBController_Button53)
```

Реализация для этой записи пока не установлена.

<a id="sym-318224"></a>

## FRawInputKeys::GenericUSBController_Button54

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 218 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button54(FRawInputKeyNames::GenericUSBController_Button54)
```

Реализация для этой записи пока не установлена.

<a id="sym-318225"></a>

## FRawInputKeys::GenericUSBController_Button55

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 219 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button55(FRawInputKeyNames::GenericUSBController_Button55)
```

Реализация для этой записи пока не установлена.

<a id="sym-318226"></a>

## FRawInputKeys::GenericUSBController_Button56

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 220 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button56(FRawInputKeyNames::GenericUSBController_Button56)
```

Реализация для этой записи пока не установлена.

<a id="sym-318227"></a>

## FRawInputKeys::GenericUSBController_Button57

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 221 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button57(FRawInputKeyNames::GenericUSBController_Button57)
```

Реализация для этой записи пока не установлена.

<a id="sym-318228"></a>

## FRawInputKeys::GenericUSBController_Button58

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 222 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button58(FRawInputKeyNames::GenericUSBController_Button58)
```

Реализация для этой записи пока не установлена.

<a id="sym-318229"></a>

## FRawInputKeys::GenericUSBController_Button59

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 223 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button59(FRawInputKeyNames::GenericUSBController_Button59)
```

Реализация для этой записи пока не установлена.

<a id="sym-318230"></a>

## FRawInputKeys::GenericUSBController_Button60

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 224 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button60(FRawInputKeyNames::GenericUSBController_Button60)
```

Реализация для этой записи пока не установлена.

<a id="sym-318231"></a>

## FRawInputKeys::GenericUSBController_Button61

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 225 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button61(FRawInputKeyNames::GenericUSBController_Button61)
```

Реализация для этой записи пока не установлена.

<a id="sym-318232"></a>

## FRawInputKeys::GenericUSBController_Button62

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 226 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button62(FRawInputKeyNames::GenericUSBController_Button62)
```

Реализация для этой записи пока не установлена.

<a id="sym-318233"></a>

## FRawInputKeys::GenericUSBController_Button63

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 227 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button63(FRawInputKeyNames::GenericUSBController_Button63)
```

Реализация для этой записи пока не установлена.

<a id="sym-318234"></a>

## FRawInputKeys::GenericUSBController_Button64

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 228 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button64(FRawInputKeyNames::GenericUSBController_Button64)
```

Реализация для этой записи пока не установлена.

<a id="sym-318235"></a>

## FRawInputKeys::GenericUSBController_Button65

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 229 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button65(FRawInputKeyNames::GenericUSBController_Button65)
```

Реализация для этой записи пока не установлена.

<a id="sym-318236"></a>

## FRawInputKeys::GenericUSBController_Button66

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 230 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button66(FRawInputKeyNames::GenericUSBController_Button66)
```

Реализация для этой записи пока не установлена.

<a id="sym-318237"></a>

## FRawInputKeys::GenericUSBController_Button67

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 231 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button67(FRawInputKeyNames::GenericUSBController_Button67)
```

Реализация для этой записи пока не установлена.

<a id="sym-318238"></a>

## FRawInputKeys::GenericUSBController_Button68

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 232 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button68(FRawInputKeyNames::GenericUSBController_Button68)
```

Реализация для этой записи пока не установлена.

<a id="sym-318239"></a>

## FRawInputKeys::GenericUSBController_Button69

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 233 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button69(FRawInputKeyNames::GenericUSBController_Button69)
```

Реализация для этой записи пока не установлена.

<a id="sym-318240"></a>

## FRawInputKeys::GenericUSBController_Button70

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 234 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button70(FRawInputKeyNames::GenericUSBController_Button70)
```

Реализация для этой записи пока не установлена.

<a id="sym-318241"></a>

## FRawInputKeys::GenericUSBController_Button71

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 235 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button71(FRawInputKeyNames::GenericUSBController_Button71)
```

Реализация для этой записи пока не установлена.

<a id="sym-318242"></a>

## FRawInputKeys::GenericUSBController_Button72

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 236 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button72(FRawInputKeyNames::GenericUSBController_Button72)
```

Реализация для этой записи пока не установлена.

<a id="sym-318243"></a>

## FRawInputKeys::GenericUSBController_Button73

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 237 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button73(FRawInputKeyNames::GenericUSBController_Button73)
```

Реализация для этой записи пока не установлена.

<a id="sym-318244"></a>

## FRawInputKeys::GenericUSBController_Button74

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 238 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button74(FRawInputKeyNames::GenericUSBController_Button74)
```

Реализация для этой записи пока не установлена.

<a id="sym-318245"></a>

## FRawInputKeys::GenericUSBController_Button75

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 239 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button75(FRawInputKeyNames::GenericUSBController_Button75)
```

Реализация для этой записи пока не установлена.

<a id="sym-318246"></a>

## FRawInputKeys::GenericUSBController_Button76

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 240 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button76(FRawInputKeyNames::GenericUSBController_Button76)
```

Реализация для этой записи пока не установлена.

<a id="sym-318247"></a>

## FRawInputKeys::GenericUSBController_Button77

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 241 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button77(FRawInputKeyNames::GenericUSBController_Button77)
```

Реализация для этой записи пока не установлена.

<a id="sym-318248"></a>

## FRawInputKeys::GenericUSBController_Button78

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 242 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button78(FRawInputKeyNames::GenericUSBController_Button78)
```

Реализация для этой записи пока не установлена.

<a id="sym-318249"></a>

## FRawInputKeys::GenericUSBController_Button79

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 243 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button79(FRawInputKeyNames::GenericUSBController_Button79)
```

Реализация для этой записи пока не установлена.

<a id="sym-318250"></a>

## FRawInputKeys::GenericUSBController_Button80

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 244 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button80(FRawInputKeyNames::GenericUSBController_Button80)
```

Реализация для этой записи пока не установлена.

<a id="sym-318251"></a>

## FRawInputKeys::GenericUSBController_Button81

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 245 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button81(FRawInputKeyNames::GenericUSBController_Button81)
```

Реализация для этой записи пока не установлена.

<a id="sym-318252"></a>

## FRawInputKeys::GenericUSBController_Button82

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 246 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button82(FRawInputKeyNames::GenericUSBController_Button82)
```

Реализация для этой записи пока не установлена.

<a id="sym-318253"></a>

## FRawInputKeys::GenericUSBController_Button83

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 247 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button83(FRawInputKeyNames::GenericUSBController_Button83)
```

Реализация для этой записи пока не установлена.

<a id="sym-318254"></a>

## FRawInputKeys::GenericUSBController_Button84

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 248 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button84(FRawInputKeyNames::GenericUSBController_Button84)
```

Реализация для этой записи пока не установлена.

<a id="sym-318255"></a>

## FRawInputKeys::GenericUSBController_Button85

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 249 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button85(FRawInputKeyNames::GenericUSBController_Button85)
```

Реализация для этой записи пока не установлена.

<a id="sym-318256"></a>

## FRawInputKeys::GenericUSBController_Button86

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 250 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button86(FRawInputKeyNames::GenericUSBController_Button86)
```

Реализация для этой записи пока не установлена.

<a id="sym-318257"></a>

## FRawInputKeys::GenericUSBController_Button87

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 251 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button87(FRawInputKeyNames::GenericUSBController_Button87)
```

Реализация для этой записи пока не установлена.

<a id="sym-318258"></a>

## FRawInputKeys::GenericUSBController_Button88

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 252 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button88(FRawInputKeyNames::GenericUSBController_Button88)
```

Реализация для этой записи пока не установлена.

<a id="sym-318259"></a>

## FRawInputKeys::GenericUSBController_Button89

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 253 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button89(FRawInputKeyNames::GenericUSBController_Button89)
```

Реализация для этой записи пока не установлена.

<a id="sym-318260"></a>

## FRawInputKeys::GenericUSBController_Button90

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 254 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button90(FRawInputKeyNames::GenericUSBController_Button90)
```

Реализация для этой записи пока не установлена.

<a id="sym-318261"></a>

## FRawInputKeys::GenericUSBController_Button91

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 255 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button91(FRawInputKeyNames::GenericUSBController_Button91)
```

Реализация для этой записи пока не установлена.

<a id="sym-318262"></a>

## FRawInputKeys::GenericUSBController_Button92

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 256 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button92(FRawInputKeyNames::GenericUSBController_Button92)
```

Реализация для этой записи пока не установлена.

<a id="sym-318263"></a>

## FRawInputKeys::GenericUSBController_Button93

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 257 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button93(FRawInputKeyNames::GenericUSBController_Button93)
```

Реализация для этой записи пока не установлена.

<a id="sym-318264"></a>

## FRawInputKeys::GenericUSBController_Button94

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 258 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button94(FRawInputKeyNames::GenericUSBController_Button94)
```

Реализация для этой записи пока не установлена.

<a id="sym-318265"></a>

## FRawInputKeys::GenericUSBController_Button95

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 259 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button95(FRawInputKeyNames::GenericUSBController_Button95)
```

Реализация для этой записи пока не установлена.

<a id="sym-318266"></a>

## FRawInputKeys::GenericUSBController_Button96

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 260 · prototype

```
const FKey FRawInputKeys::GenericUSBController_Button96(FRawInputKeyNames::GenericUSBController_Button96)
```

Реализация для этой записи пока не установлена.

<a id="sym-318267"></a>

## IRawInput::IRawInput

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 262 · function

```
IRawInput::IRawInput(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 262–266

```
263 Инициализирует — : MessageHandler(InMessageHandler) , LastAssignedInputHandle(0)
265 Пустое тело функции.
```

<a id="sym-318268"></a>

## FRawInputPlugin::CreateInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 268 · function

```
TSharedPtr<class IInputDevice> FRawInputPlugin::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 268–279

```
271 Объявляет — const bool bRunningOffscreen = FNullPlatformApplicationMisc::IsUsingNullApplication();
272 Если (bRunningOffscreen)
274   Возвращает nullptr
277 Записывает в RawInputDevice значение MakeShareable( new FPlatformRawInput(InMessageHandler) )
278 Возвращает RawInputDevice
```

<a id="sym-318269"></a>

## FRawInputPlugin::StartupModule

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInput.cpp, строка 281 · function

```
void FRawInputPlugin::StartupModule()
```

AST · строки 281–411

```
283 Вызывает IInputDeviceModule::StartupModule()
285 Объявляет — const FName NAME_GenericUSBController(TEXT("GenericUSBController"));
288 Вызывает EKeys::AddMenuCategoryDisplayInfo(NAME_GenericUSBController, LOCTEXT("GenericUSBControllerSubCateogry", "GenericUSBController"), TEXT("GraphEditor.KeyEvent_16x"))
290 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis1, LOCTEXT("GenericUSBController_Axis1", "GenericUSBController Axis 1"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
291 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis2, LOCTEXT("GenericUSBController_Axis2", "GenericUSBController Axis 2"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
292 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis3, LOCTEXT("GenericUSBController_Axis3", "GenericUSBController Axis 3"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
293 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis4, LOCTEXT("GenericUSBController_Axis4", "GenericUSBController Axis 4"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
294 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis5, LOCTEXT("GenericUSBController_Axis5", "GenericUSBController Axis 5"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
295 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis6, LOCTEXT("GenericUSBController_Axis6", "GenericUSBController Axis 6"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
296 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis7, LOCTEXT("GenericUSBController_Axis7", "GenericUSBController Axis 7"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
297 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis8, LOCTEXT("GenericUSBController_Axis8", "GenericUSBController Axis 8"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
298 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis9, LOCTEXT("GenericUSBController_Axis9", "GenericUSBController Axis 9"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
299 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis10, LOCTEXT("GenericUSBController_Axis10", "GenericUSBController Axis 10"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
300 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis11, LOCTEXT("GenericUSBController_Axis11", "GenericUSBController Axis 11"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
301 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis12, LOCTEXT("GenericUSBController_Axis12", "GenericUSBController Axis 12"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
302 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis13, LOCTEXT("GenericUSBController_Axis13", "GenericUSBController Axis 13"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
303 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis14, LOCTEXT("GenericUSBController_Axis14", "GenericUSBController Axis 14"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
304 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis15, LOCTEXT("GenericUSBController_Axis15", "GenericUSBController Axis 15"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
305 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis16, LOCTEXT("GenericUSBController_Axis16", "GenericUSBController Axis 16"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
306 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis17, LOCTEXT("GenericUSBController_Axis17", "GenericUSBController Axis 17"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
307 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis18, LOCTEXT("GenericUSBController_Axis18", "GenericUSBController Axis 18"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
308 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis19, LOCTEXT("GenericUSBController_Axis19", "GenericUSBController Axis 19"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
309 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis20, LOCTEXT("GenericUSBController_Axis20", "GenericUSBController Axis 20"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
310 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis21, LOCTEXT("GenericUSBController_Axis21", "GenericUSBController Axis 21"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
311 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis22, LOCTEXT("GenericUSBController_Axis22", "GenericUSBController Axis 22"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
312 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis23, LOCTEXT("GenericUSBController_Axis23", "GenericUSBController Axis 23"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
313 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Axis24, LOCTEXT("GenericUSBController_Axis24", "GenericUSBController Axis 24"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
315 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button1, LOCTEXT("GenericUSBController_Button1", "GenericUSBController Button 1"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
316 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button2, LOCTEXT("GenericUSBController_Button2", "GenericUSBController Button 2"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
317 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button3, LOCTEXT("GenericUSBController_Button3", "GenericUSBController Button 3"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
318 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button4, LOCTEXT("GenericUSBController_Button4", "GenericUSBController Button 4"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
319 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button5, LOCTEXT("GenericUSBController_Button5", "GenericUSBController Button 5"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
320 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button6, LOCTEXT("GenericUSBController_Button6", "GenericUSBController Button 6"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
321 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button7, LOCTEXT("GenericUSBController_Button7", "GenericUSBController Button 7"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
322 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button8, LOCTEXT("GenericUSBController_Button8", "GenericUSBController Button 8"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
323 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button9, LOCTEXT("GenericUSBController_Button9", "GenericUSBController Button 9"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
324 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button10, LOCTEXT("GenericUSBController_Button10", "GenericUSBController Button 10"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
325 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button11, LOCTEXT("GenericUSBController_Button11", "GenericUSBController Button 11"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
326 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button12, LOCTEXT("GenericUSBController_Button12", "GenericUSBController Button 12"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
327 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button13, LOCTEXT("GenericUSBController_Button13", "GenericUSBController Button 13"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
328 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button14, LOCTEXT("GenericUSBController_Button14", "GenericUSBController Button 14"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
329 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button15, LOCTEXT("GenericUSBController_Button15", "GenericUSBController Button 15"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
330 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button16, LOCTEXT("GenericUSBController_Button16", "GenericUSBController Button 16"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
331 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button17, LOCTEXT("GenericUSBController_Button17", "GenericUSBController Button 17"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
332 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button18, LOCTEXT("GenericUSBController_Button18", "GenericUSBController Button 18"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
333 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button19, LOCTEXT("GenericUSBController_Button19", "GenericUSBController Button 19"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
334 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button20, LOCTEXT("GenericUSBController_Button20", "GenericUSBController Button 20"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
335 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button21, LOCTEXT("GenericUSBController_Button21", "GenericUSBController Button 21"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
336 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button22, LOCTEXT("GenericUSBController_Button22", "GenericUSBController Button 22"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
337 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button23, LOCTEXT("GenericUSBController_Button23", "GenericUSBController Button 23"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
338 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button24, LOCTEXT("GenericUSBController_Button24", "GenericUSBController Button 24"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
339 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button25, LOCTEXT("GenericUSBController_Button25", "GenericUSBController Button 25"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
340 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button26, LOCTEXT("GenericUSBController_Button26", "GenericUSBController Button 26"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
341 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button27, LOCTEXT("GenericUSBController_Button27", "GenericUSBController Button 27"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
342 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button28, LOCTEXT("GenericUSBController_Button28", "GenericUSBController Button 28"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
343 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button29, LOCTEXT("GenericUSBController_Button29", "GenericUSBController Button 29"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
344 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button30, LOCTEXT("GenericUSBController_Button30", "GenericUSBController Button 30"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
345 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button31, LOCTEXT("GenericUSBController_Button31", "GenericUSBController Button 31"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
346 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button32, LOCTEXT("GenericUSBController_Button32", "GenericUSBController Button 32"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
347 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button33, LOCTEXT("GenericUSBController_Button33", "GenericUSBController Button 33"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
348 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button34, LOCTEXT("GenericUSBController_Button34", "GenericUSBController Button 34"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
349 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button35, LOCTEXT("GenericUSBController_Button35", "GenericUSBController Button 35"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
350 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button36, LOCTEXT("GenericUSBController_Button36", "GenericUSBController Button 36"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
351 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button37, LOCTEXT("GenericUSBController_Button37", "GenericUSBController Button 37"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
352 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button38, LOCTEXT("GenericUSBController_Button38", "GenericUSBController Button 38"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
353 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button39, LOCTEXT("GenericUSBController_Button39", "GenericUSBController Button 39"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
354 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button40, LOCTEXT("GenericUSBController_Button40", "GenericUSBController Button 40"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
355 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button41, LOCTEXT("GenericUSBController_Button41", "GenericUSBController Button 41"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
356 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button42, LOCTEXT("GenericUSBController_Button42", "GenericUSBController Button 42"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
357 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button43, LOCTEXT("GenericUSBController_Button43", "GenericUSBController Button 43"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
358 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button44, LOCTEXT("GenericUSBController_Button44", "GenericUSBController Button 44"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
359 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button45, LOCTEXT("GenericUSBController_Button45", "GenericUSBController Button 45"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
360 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button46, LOCTEXT("GenericUSBController_Button46", "GenericUSBController Button 46"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
361 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button47, LOCTEXT("GenericUSBController_Button47", "GenericUSBController Button 47"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
362 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button48, LOCTEXT("GenericUSBController_Button48", "GenericUSBController Button 48"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
363 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button49, LOCTEXT("GenericUSBController_Button49", "GenericUSBController Button 49"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
364 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button50, LOCTEXT("GenericUSBController_Button50", "GenericUSBController Button 50"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
365 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button51, LOCTEXT("GenericUSBController_Button51", "GenericUSBController Button 51"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
366 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button52, LOCTEXT("GenericUSBController_Button52", "GenericUSBController Button 52"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
367 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button53, LOCTEXT("GenericUSBController_Button53", "GenericUSBController Button 53"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
368 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button54, LOCTEXT("GenericUSBController_Button54", "GenericUSBController Button 54"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
369 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button55, LOCTEXT("GenericUSBController_Button55", "GenericUSBController Button 55"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
370 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button56, LOCTEXT("GenericUSBController_Button56", "GenericUSBController Button 56"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
371 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button57, LOCTEXT("GenericUSBController_Button57", "GenericUSBController Button 57"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
372 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button58, LOCTEXT("GenericUSBController_Button58", "GenericUSBController Button 58"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
373 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button59, LOCTEXT("GenericUSBController_Button59", "GenericUSBController Button 59"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
374 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button60, LOCTEXT("GenericUSBController_Button60", "GenericUSBController Button 60"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
375 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button61, LOCTEXT("GenericUSBController_Button61", "GenericUSBController Button 61"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
376 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button62, LOCTEXT("GenericUSBController_Button62", "GenericUSBController Button 62"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
377 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button63, LOCTEXT("GenericUSBController_Button63", "GenericUSBController Button 63"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
378 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button64, LOCTEXT("GenericUSBController_Button64", "GenericUSBController Button 64"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
379 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button65, LOCTEXT("GenericUSBController_Button65", "GenericUSBController Button 65"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
380 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button66, LOCTEXT("GenericUSBController_Button66", "GenericUSBController Button 66"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
381 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button67, LOCTEXT("GenericUSBController_Button67", "GenericUSBController Button 67"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
382 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button68, LOCTEXT("GenericUSBController_Button68", "GenericUSBController Button 68"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
383 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button69, LOCTEXT("GenericUSBController_Button69", "GenericUSBController Button 69"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
384 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button70, LOCTEXT("GenericUSBController_Button70", "GenericUSBController Button 70"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
385 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button71, LOCTEXT("GenericUSBController_Button71", "GenericUSBController Button 71"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
386 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button72, LOCTEXT("GenericUSBController_Button72", "GenericUSBController Button 72"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
387 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button73, LOCTEXT("GenericUSBController_Button73", "GenericUSBController Button 73"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
388 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button74, LOCTEXT("GenericUSBController_Button74", "GenericUSBController Button 74"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
389 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button75, LOCTEXT("GenericUSBController_Button75", "GenericUSBController Button 75"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
390 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button76, LOCTEXT("GenericUSBController_Button76", "GenericUSBController Button 76"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
391 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button77, LOCTEXT("GenericUSBController_Button77", "GenericUSBController Button 77"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
392 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button78, LOCTEXT("GenericUSBController_Button78", "GenericUSBController Button 78"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
393 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button79, LOCTEXT("GenericUSBController_Button79", "GenericUSBController Button 79"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
394 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button80, LOCTEXT("GenericUSBController_Button80", "GenericUSBController Button 80"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
395 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button81, LOCTEXT("GenericUSBController_Button81", "GenericUSBController Button 81"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
396 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button82, LOCTEXT("GenericUSBController_Button82", "GenericUSBController Button 82"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
397 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button83, LOCTEXT("GenericUSBController_Button83", "GenericUSBController Button 83"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
398 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button84, LOCTEXT("GenericUSBController_Button84", "GenericUSBController Button 84"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
399 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button85, LOCTEXT("GenericUSBController_Button85", "GenericUSBController Button 85"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
400 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button86, LOCTEXT("GenericUSBController_Button86", "GenericUSBController Button 86"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
401 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button87, LOCTEXT("GenericUSBController_Button87", "GenericUSBController Button 87"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
402 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button88, LOCTEXT("GenericUSBController_Button88", "GenericUSBController Button 88"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
403 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button89, LOCTEXT("GenericUSBController_Button89", "GenericUSBController Button 89"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
404 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button90, LOCTEXT("GenericUSBController_Button90", "GenericUSBController Button 90"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
405 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button91, LOCTEXT("GenericUSBController_Button91", "GenericUSBController Button 91"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
406 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button92, LOCTEXT("GenericUSBController_Button92", "GenericUSBController Button 92"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
407 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button93, LOCTEXT("GenericUSBController_Button93", "GenericUSBController Button 93"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
408 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button94, LOCTEXT("GenericUSBController_Button94", "GenericUSBController Button 94"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
409 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button95, LOCTEXT("GenericUSBController_Button95", "GenericUSBController Button 95"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
410 Вызывает EKeys::AddKey(FKeyDetails(FRawInputKeys::GenericUSBController_Button96, LOCTEXT("GenericUSBController_Button96", "GenericUSBController Button 96"), FKeyDetails::GamepadKey, NAME_GenericUSBController))
```

<a id="sym-318270"></a>

## URawInputFunctionLibrary::GetRegisteredDevices

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInputFunctionLibrary.cpp, строка 8 · function

```
TArray<FRegisteredDeviceInfo> URawInputFunctionLibrary::GetRegisteredDevices()
```

AST · строки 8–28

```
10 Объявляет — TArray<FRegisteredDeviceInfo> RegisteredDevices;
12 Ветка препроцессора — #if PLATFORM_WINDOWS
13   Объявляет — FRawInputWindows* RawInput = static_cast<FRawInputWindows*>(static_cast<FRawInputPlugin*>(&FRawInputPlugin::Get())->GetRawInputDevice().Get());
15   Вызывает RegisteredDevices.Reserve(RawInput->RegisteredDeviceList.Num())
16   Перебор — for (const TPair<int32, FRawWindowsDeviceEntry>& RegisteredDevice : RawInput->RegisteredDeviceList)
18     Объявляет — const FRawWindowsDeviceEntry& DeviceEntry = RegisteredDevice.Value;
19     Если (DeviceEntry.bIsConnected)
21       Вызывает RegisteredDevices.Add(RawInput->GetDeviceInfo(RegisteredDevice.Key))
27 Возвращает RegisteredDevices
```

<a id="sym-318271"></a>

## FRawInputDeviceConfiguration::FRawInputDeviceConfiguration

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInputSettings.cpp, строка 10 · function

```
FRawInputDeviceConfiguration::FRawInputDeviceConfiguration()
```

AST · строки 10–136

```
12 Вызывает ButtonProperties.AddDefaulted(MAX_NUM_CONTROLLER_BUTTONS)
13 Вызывает AxisProperties.AddDefaulted(MAX_NUM_CONTROLLER_ANALOG)
15 Записывает в ButtonProperties[0].Key значение FRawInputKeys::GenericUSBController_Button1
16 Записывает в ButtonProperties[1].Key значение FRawInputKeys::GenericUSBController_Button2
17 Записывает в ButtonProperties[2].Key значение FRawInputKeys::GenericUSBController_Button3
18 Записывает в ButtonProperties[3].Key значение FRawInputKeys::GenericUSBController_Button4
19 Записывает в ButtonProperties[4].Key значение FRawInputKeys::GenericUSBController_Button5
20 Записывает в ButtonProperties[5].Key значение FRawInputKeys::GenericUSBController_Button6
21 Записывает в ButtonProperties[6].Key значение FRawInputKeys::GenericUSBController_Button7
22 Записывает в ButtonProperties[7].Key значение FRawInputKeys::GenericUSBController_Button8
23 Записывает в ButtonProperties[8].Key значение FRawInputKeys::GenericUSBController_Button9
24 Записывает в ButtonProperties[9].Key значение FRawInputKeys::GenericUSBController_Button10
25 Записывает в ButtonProperties[10].Key значение FRawInputKeys::GenericUSBController_Button11
26 Записывает в ButtonProperties[11].Key значение FRawInputKeys::GenericUSBController_Button12
27 Записывает в ButtonProperties[12].Key значение FRawInputKeys::GenericUSBController_Button13
28 Записывает в ButtonProperties[13].Key значение FRawInputKeys::GenericUSBController_Button14
29 Записывает в ButtonProperties[14].Key значение FRawInputKeys::GenericUSBController_Button15
30 Записывает в ButtonProperties[15].Key значение FRawInputKeys::GenericUSBController_Button16
31 Записывает в ButtonProperties[16].Key значение FRawInputKeys::GenericUSBController_Button17
32 Записывает в ButtonProperties[17].Key значение FRawInputKeys::GenericUSBController_Button18
33 Записывает в ButtonProperties[18].Key значение FRawInputKeys::GenericUSBController_Button19
34 Записывает в ButtonProperties[19].Key значение FRawInputKeys::GenericUSBController_Button20
35 Записывает в ButtonProperties[20].Key значение FRawInputKeys::GenericUSBController_Button21
36 Записывает в ButtonProperties[21].Key значение FRawInputKeys::GenericUSBController_Button22
37 Записывает в ButtonProperties[22].Key значение FRawInputKeys::GenericUSBController_Button23
38 Записывает в ButtonProperties[23].Key значение FRawInputKeys::GenericUSBController_Button24
39 Записывает в ButtonProperties[24].Key значение FRawInputKeys::GenericUSBController_Button25
40 Записывает в ButtonProperties[25].Key значение FRawInputKeys::GenericUSBController_Button26
41 Записывает в ButtonProperties[26].Key значение FRawInputKeys::GenericUSBController_Button27
42 Записывает в ButtonProperties[27].Key значение FRawInputKeys::GenericUSBController_Button28
43 Записывает в ButtonProperties[28].Key значение FRawInputKeys::GenericUSBController_Button29
44 Записывает в ButtonProperties[29].Key значение FRawInputKeys::GenericUSBController_Button30
45 Записывает в ButtonProperties[30].Key значение FRawInputKeys::GenericUSBController_Button31
46 Записывает в ButtonProperties[31].Key значение FRawInputKeys::GenericUSBController_Button32
47 Записывает в ButtonProperties[32].Key значение FRawInputKeys::GenericUSBController_Button33
48 Записывает в ButtonProperties[33].Key значение FRawInputKeys::GenericUSBController_Button34
49 Записывает в ButtonProperties[34].Key значение FRawInputKeys::GenericUSBController_Button35
50 Записывает в ButtonProperties[35].Key значение FRawInputKeys::GenericUSBController_Button36
51 Записывает в ButtonProperties[36].Key значение FRawInputKeys::GenericUSBController_Button37
52 Записывает в ButtonProperties[37].Key значение FRawInputKeys::GenericUSBController_Button38
53 Записывает в ButtonProperties[38].Key значение FRawInputKeys::GenericUSBController_Button39
54 Записывает в ButtonProperties[39].Key значение FRawInputKeys::GenericUSBController_Button40
55 Записывает в ButtonProperties[40].Key значение FRawInputKeys::GenericUSBController_Button41
56 Записывает в ButtonProperties[41].Key значение FRawInputKeys::GenericUSBController_Button42
57 Записывает в ButtonProperties[42].Key значение FRawInputKeys::GenericUSBController_Button43
58 Записывает в ButtonProperties[43].Key значение FRawInputKeys::GenericUSBController_Button44
59 Записывает в ButtonProperties[44].Key значение FRawInputKeys::GenericUSBController_Button45
60 Записывает в ButtonProperties[45].Key значение FRawInputKeys::GenericUSBController_Button46
61 Записывает в ButtonProperties[46].Key значение FRawInputKeys::GenericUSBController_Button47
62 Записывает в ButtonProperties[47].Key значение FRawInputKeys::GenericUSBController_Button48
63 Записывает в ButtonProperties[48].Key значение FRawInputKeys::GenericUSBController_Button49
64 Записывает в ButtonProperties[49].Key значение FRawInputKeys::GenericUSBController_Button50
65 Записывает в ButtonProperties[50].Key значение FRawInputKeys::GenericUSBController_Button51
66 Записывает в ButtonProperties[51].Key значение FRawInputKeys::GenericUSBController_Button52
67 Записывает в ButtonProperties[52].Key значение FRawInputKeys::GenericUSBController_Button53
68 Записывает в ButtonProperties[53].Key значение FRawInputKeys::GenericUSBController_Button54
69 Записывает в ButtonProperties[54].Key значение FRawInputKeys::GenericUSBController_Button55
70 Записывает в ButtonProperties[55].Key значение FRawInputKeys::GenericUSBController_Button56
71 Записывает в ButtonProperties[56].Key значение FRawInputKeys::GenericUSBController_Button57
72 Записывает в ButtonProperties[57].Key значение FRawInputKeys::GenericUSBController_Button58
73 Записывает в ButtonProperties[58].Key значение FRawInputKeys::GenericUSBController_Button59
74 Записывает в ButtonProperties[59].Key значение FRawInputKeys::GenericUSBController_Button60
75 Записывает в ButtonProperties[60].Key значение FRawInputKeys::GenericUSBController_Button61
76 Записывает в ButtonProperties[61].Key значение FRawInputKeys::GenericUSBController_Button62
77 Записывает в ButtonProperties[62].Key значение FRawInputKeys::GenericUSBController_Button63
78 Записывает в ButtonProperties[63].Key значение FRawInputKeys::GenericUSBController_Button64
79 Записывает в ButtonProperties[64].Key значение FRawInputKeys::GenericUSBController_Button65
80 Записывает в ButtonProperties[65].Key значение FRawInputKeys::GenericUSBController_Button66
81 Записывает в ButtonProperties[66].Key значение FRawInputKeys::GenericUSBController_Button67
82 Записывает в ButtonProperties[67].Key значение FRawInputKeys::GenericUSBController_Button68
83 Записывает в ButtonProperties[68].Key значение FRawInputKeys::GenericUSBController_Button69
84 Записывает в ButtonProperties[69].Key значение FRawInputKeys::GenericUSBController_Button70
85 Записывает в ButtonProperties[70].Key значение FRawInputKeys::GenericUSBController_Button71
86 Записывает в ButtonProperties[71].Key значение FRawInputKeys::GenericUSBController_Button72
87 Записывает в ButtonProperties[72].Key значение FRawInputKeys::GenericUSBController_Button73
88 Записывает в ButtonProperties[73].Key значение FRawInputKeys::GenericUSBController_Button74
89 Записывает в ButtonProperties[74].Key значение FRawInputKeys::GenericUSBController_Button75
90 Записывает в ButtonProperties[75].Key значение FRawInputKeys::GenericUSBController_Button76
91 Записывает в ButtonProperties[76].Key значение FRawInputKeys::GenericUSBController_Button77
92 Записывает в ButtonProperties[77].Key значение FRawInputKeys::GenericUSBController_Button78
93 Записывает в ButtonProperties[78].Key значение FRawInputKeys::GenericUSBController_Button79
94 Записывает в ButtonProperties[79].Key значение FRawInputKeys::GenericUSBController_Button80
95 Записывает в ButtonProperties[80].Key значение FRawInputKeys::GenericUSBController_Button81
96 Записывает в ButtonProperties[81].Key значение FRawInputKeys::GenericUSBController_Button82
97 Записывает в ButtonProperties[82].Key значение FRawInputKeys::GenericUSBController_Button83
98 Записывает в ButtonProperties[83].Key значение FRawInputKeys::GenericUSBController_Button84
99 Записывает в ButtonProperties[84].Key значение FRawInputKeys::GenericUSBController_Button85
100 Записывает в ButtonProperties[85].Key значение FRawInputKeys::GenericUSBController_Button86
101 Записывает в ButtonProperties[86].Key значение FRawInputKeys::GenericUSBController_Button87
102 Записывает в ButtonProperties[87].Key значение FRawInputKeys::GenericUSBController_Button88
103 Записывает в ButtonProperties[88].Key значение FRawInputKeys::GenericUSBController_Button89
104 Записывает в ButtonProperties[89].Key значение FRawInputKeys::GenericUSBController_Button90
105 Записывает в ButtonProperties[90].Key значение FRawInputKeys::GenericUSBController_Button91
106 Записывает в ButtonProperties[91].Key значение FRawInputKeys::GenericUSBController_Button92
107 Записывает в ButtonProperties[92].Key значение FRawInputKeys::GenericUSBController_Button93
108 Записывает в ButtonProperties[93].Key значение FRawInputKeys::GenericUSBController_Button94
109 Записывает в ButtonProperties[94].Key значение FRawInputKeys::GenericUSBController_Button95
110 Записывает в ButtonProperties[95].Key значение FRawInputKeys::GenericUSBController_Button96
112 Записывает в AxisProperties[0].Key значение FRawInputKeys::GenericUSBController_Axis1
113 Записывает в AxisProperties[1].Key значение FRawInputKeys::GenericUSBController_Axis2
114 Записывает в AxisProperties[2].Key значение FRawInputKeys::GenericUSBController_Axis3
115 Записывает в AxisProperties[3].Key значение FRawInputKeys::GenericUSBController_Axis4
116 Записывает в AxisProperties[4].Key значение FRawInputKeys::GenericUSBController_Axis5
117 Записывает в AxisProperties[5].Key значение FRawInputKeys::GenericUSBController_Axis6
118 Записывает в AxisProperties[6].Key значение FRawInputKeys::GenericUSBController_Axis7
119 Записывает в AxisProperties[7].Key значение FRawInputKeys::GenericUSBController_Axis8
120 Записывает в AxisProperties[8].Key значение FRawInputKeys::GenericUSBController_Axis9
121 Записывает в AxisProperties[9].Key значение FRawInputKeys::GenericUSBController_Axis10
122 Записывает в AxisProperties[10].Key значение FRawInputKeys::GenericUSBController_Axis11
123 Записывает в AxisProperties[11].Key значение FRawInputKeys::GenericUSBController_Axis12
124 Записывает в AxisProperties[12].Key значение FRawInputKeys::GenericUSBController_Axis13
125 Записывает в AxisProperties[13].Key значение FRawInputKeys::GenericUSBController_Axis14
126 Записывает в AxisProperties[14].Key значение FRawInputKeys::GenericUSBController_Axis15
127 Записывает в AxisProperties[15].Key значение FRawInputKeys::GenericUSBController_Axis16
128 Записывает в AxisProperties[16].Key значение FRawInputKeys::GenericUSBController_Axis17
129 Записывает в AxisProperties[17].Key значение FRawInputKeys::GenericUSBController_Axis18
130 Записывает в AxisProperties[18].Key значение FRawInputKeys::GenericUSBController_Axis19
131 Записывает в AxisProperties[19].Key значение FRawInputKeys::GenericUSBController_Axis20
132 Записывает в AxisProperties[20].Key значение FRawInputKeys::GenericUSBController_Axis21
133 Записывает в AxisProperties[21].Key значение FRawInputKeys::GenericUSBController_Axis22
134 Записывает в AxisProperties[22].Key значение FRawInputKeys::GenericUSBController_Axis23
135 Записывает в AxisProperties[23].Key значение FRawInputKeys::GenericUSBController_Axis24
```

<a id="sym-318272"></a>

## URawInputSettings::GetCategoryName

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInputSettings.cpp, строка 138 · function

```
FName URawInputSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает TEXT("Plugins")
```

<a id="sym-318273"></a>

## URawInputSettings::GetSectionText

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInputSettings.cpp, строка 144 · function

```
FText URawInputSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "RawInputPlugin", "RawInputSettingsSection", "Raw Input". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает NSLOCTEXT("RawInputPlugin", "RawInputSettingsSection", "Raw Input")
```

<a id="sym-318274"></a>

## URawInputSettings::PostEditChangeChainProperty

Plugins/Experimental/RawInput/Source/RawInput/Private/RawInputSettings.cpp, строка 149 · function

```
void URawInputSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 149–166

```
151 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
153 Ветка препроцессора — #if PLATFORM_WINDOWS
154   Объявляет — FRawInputWindows* RawInput = static_cast<FRawInputWindows*>(static_cast<FRawInputPlugin*>(&FRawInputPlugin::Get())->GetRawInputDevice().Get());
156   Перебор — for (const TPair<int32, FRawWindowsDeviceEntry>& RegisteredDevice : RawInput->RegisteredDeviceList)
158     Объявляет — const FRawWindowsDeviceEntry& DeviceEntry = RegisteredDevice.Value;
159     Если (DeviceEntry.bIsConnected)
161       Вызывает RawInput->SetupBindings(RegisteredDevice.Key, false)
```

<a id="sym-318275"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRawInputWindows,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-318276"></a>

## FDLLPointers::FDLLPointers

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 16 · function

```
FDLLPointers::FDLLPointers()
```

AST · строки 16–27

```
17 Инициализирует — : HIDDLLHandle(nullptr) , HidD_GetSerialNumberString(nullptr) , HidD_GetManufacturerString(nullptr) , HidD_GetProductString(nullptr) , HidP_GetButtonCaps(nullptr) , HidP_GetValueCaps(nullptr) , HidP_GetCaps(nullptr) , HidP_GetUsages(nullptr) , HidP_GetUsageValue(nullptr)
26 Пустое тело функции.
```

<a id="sym-318277"></a>

## FDLLPointers::~FDLLPointers

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 29 · function

```
FDLLPointers::~FDLLPointers()
```

AST · строки 29–36

```
31 Если (HIDDLLHandle)
33   Вызывает FPlatformProcess::FreeDllHandle(HIDDLLHandle)
34   Записывает в HIDDLLHandle значение nullptr
```

<a id="sym-318278"></a>

## FDLLPointers::InitFuncPointers

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 38 · function

```
bool FDLLPointers::InitFuncPointers()
```

AST · строки 38–63

```
40 Записывает в HIDDLLHandle значение FPlatformProcess::GetDllHandle(TEXT("HID.dll"))
41 Если (HIDDLLHandle)
43   Записывает в HidP_GetCaps значение (FDLLPointers::HidP_GetCapsType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidP_GetCaps"))
44   Вызывает check(HidP_GetCaps)
45   Записывает в HidD_GetSerialNumberString значение (FDLLPointers::HidD_GetSerialNumberStringType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidD_GetSerialNumberString"))
46   Вызывает check(HidD_GetSerialNumberString)
47   Записывает в HidD_GetManufacturerString значение (FDLLPointers::HidD_GetManufacturerStringType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidD_GetManufacturerString"))
48   Вызывает check(HidD_GetManufacturerString)
49   Записывает в HidD_GetProductString значение (FDLLPointers::HidD_GetProductStringType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidD_GetProductString"))
50   Вызывает check(HidD_GetProductString)
52   Записывает в HidP_GetButtonCaps значение (FDLLPointers::HidP_GetButtonCapsType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidP_GetButtonCaps"))
53   Вызывает check(HidP_GetButtonCaps)
54   Записывает в HidP_GetValueCaps значение (FDLLPointers::HidP_GetValueCapsType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidP_GetValueCaps"))
55   Вызывает check(HidP_GetValueCaps)
56   Записывает в HidP_GetUsages значение (FDLLPointers::HidP_GetUsagesType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidP_GetUsages"))
57   Вызывает check(HidP_GetUsages)
58   Записывает в HidP_GetUsageValue значение (FDLLPointers::HidP_GetUsageValueType)FPlatformProcess::GetDllExport(HIDDLLHandle, TEXT("HidP_GetUsageValue"))
59   Вызывает check(HidP_GetUsageValue)
62 Возвращает (HIDDLLHandle != nullptr)
```

<a id="sym-318279"></a>

## FRawWindowsDeviceEntry::FRawWindowsDeviceEntry

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 66 · function

```
FRawWindowsDeviceEntry::FRawWindowsDeviceEntry()
```

AST · строки 66–71

```
67 Инициализирует — : bNeedsUpdate(false) , bIsConnected(false)
70 Вызывает InitializeNameArrays()
```

<a id="sym-318280"></a>

## FRawWindowsDeviceEntry::FRawWindowsDeviceEntry

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 73 · function

```
FRawWindowsDeviceEntry::FRawWindowsDeviceEntry(const FRawInputRegisteredDevice & InDeviceData)
```

AST · строки 73–77

```
74 Инициализирует — : DeviceData(InDeviceData)
76 Вызывает InitializeNameArrays()
```

<a id="sym-318281"></a>

## FRawWindowsDeviceEntry::InitializeNameArrays

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 79 · function

```
void FRawWindowsDeviceEntry::InitializeNameArrays()
```

AST · строки 79–83

```
81 Вызывает ButtonData.AddDefaulted(MAX_NUM_CONTROLLER_BUTTONS)
82 Вызывает AnalogData.AddDefaulted(MAX_NUM_CONTROLLER_ANALOG)
```

<a id="sym-318282"></a>

## FRawInputWindows::FRawInputWindows

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 85 · function

```
FRawInputWindows::FRawInputWindows(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 85–114

```
86 Инициализирует — : IRawInput(InMessageHandler)
88 Записывает в DefaultDeviceHandle значение INDEX_NONE
89 Вызывает DLLPointers.InitFuncPointers()
91 Объявляет — FWindowsApplication* WindowsApplication = (FWindowsApplication*)FSlateApplication::Get().GetPlatformApplication().Get();
92 Вызывает check(WindowsApplication)
94 Вызывает WindowsApplication->AddMessageHandler(*this)
95 Вызывает QueryConnectedDevices()
98 Если (GetDefault<URawInputSettings>()->bRegisterDefaultDevice)
100   Объявляет — const uint32 Flags = 0;
101   Объявляет — const int32 PageID = 0x01;
102   Объявляет — int32 DeviceID = 0x04;
104   Записывает в DefaultDeviceHandle значение RegisterInputDevice(RIM_TYPEHID, Flags, DeviceID, PageID, nullptr)
106   Если (DefaultDeviceHandle == INDEX_NONE)
108     Записывает в DeviceID значение 0x05
109     Записывает в DefaultDeviceHandle значение RegisterInputDevice(RIM_TYPEHID, Flags, DeviceID, PageID, nullptr)
113 Вызывает AHUD::OnShowDebugInfo.AddRaw(this, &FRawInputWindows::ShowDebugInfo)
```

<a id="sym-318283"></a>

## FRawInputWindows::~FRawInputWindows

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 116 · function

```
FRawInputWindows::~FRawInputWindows()
```

AST · строки 116–122

```
118 Если (DefaultDeviceHandle != INDEX_NONE)
120   Вызывает RemoveRegisteredInputDevice(DefaultDeviceHandle)
```

<a id="sym-318284"></a>

## FRawInputWindows::SetMessageHandler

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 124 · function

```
void FRawInputWindows::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-318285"></a>

## GetWindowHandle

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 129 · function

```
HWND GetWindowHandle()
```

AST · строки 129–143

```
131 Объявляет — HWND hWnd = nullptr;
133 Объявляет — FWindowsApplication* WindowsApplication = (FWindowsApplication*)FSlateApplication::Get().GetPlatformApplication().Get();
134 Вызывает check(WindowsApplication)
136 Объявляет — const TSharedPtr<SWindow> ParentWindow = FSlateApplication::Get().GetActiveTopLevelWindow();
137 Если (ParentWindow.IsValid() && (ParentWindow->GetNativeWindow().IsValid()))
139   Записывает в hWnd значение (HWND)ParentWindow->GetNativeWindow()->GetOSWindowHandle()
142 Возвращает hWnd
```

<a id="sym-318286"></a>

## FRawInputWindows::RegisterInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 145 · function

```
int32 FRawInputWindows::RegisterInputDevice(const int32 DeviceType,const int32 Flags,const uint16 DeviceID,const int16 PageID,const HANDLE Handle)
```

AST · строки 145–203

```
147 Объявляет — int32 DeviceHandle = INDEX_NONE;
148 Объявляет — FRawInputRegisteredDevice DeviceData(DeviceType, DeviceID, PageID, Handle);
150 Объявляет — RAWINPUTDEVICE RawInputDevice;
152 Записывает в RawInputDevice.usUsagePage значение PageID
153 Записывает в RawInputDevice.usUsage значение DeviceID
154 Записывает в RawInputDevice.dwFlags значение Flags
158 Записывает в RawInputDevice.hwndTarget значение GetWindowHandle()
161 Объявляет — const BOOL bResult = RegisterRawInputDevices(&RawInputDevice, 1, sizeof(RAWINPUTDEVICE));
162 Если (bResult == FALSE)
164   Объявляет — const DWORD LastErrorCode = GetLastError();
165   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Error registering device %d (%d). Code %d", DeviceID, PageID, LastErrorCode)
167 Иначе
169   Вызывает QueryConnectedDevices()
171   Записывает в DeviceHandle значение FindRegisteredDeviceHandle(DeviceData)
172   Если (DeviceHandle == INDEX_NONE)
176     Объявляет — bool bWasConnected = false;
177     Перебор — for (const FConnectedDeviceInfo& ConnectedDeviceInfo : ConnectedDeviceInfoList)
179       Если (CompareDeviceInfo(ConnectedDeviceInfo.RIDDeviceInfo, DeviceData))
181         Записывает в DeviceHandle значение GetNextInputHandle()
182         Вызывает RegisteredDeviceList.Add(DeviceHandle, DeviceData)
184         Объявляет — FRawWindowsDeviceEntry& RegisteredDeviceInfo = RegisteredDeviceList[DeviceHandle];
185         Вызывает CopyConnectedDeviceInfo(RegisteredDeviceInfo, &ConnectedDeviceInfo)
187         Вызывает UE_LOGF(LogRawInputWindows, Log, "VendorID:%04X ProductID:%04X", RegisteredDeviceInfo.DeviceData.VendorID, RegisteredDeviceInfo.DeviceData.ProductID)
189         Записывает в bWasConnected значение true
191         Вызывает SetupBindings(DeviceHandle, true)
193         Вызывает UE_LOGF(LogRawInputWindows, Log, "Device was registered succesfully and is connected (Usage:%d UsagePage:%d)", DeviceData.Usage, DeviceData.UsagePage)
197   Иначе
199     Вызывает UE_LOGF(LogRawInputWindows, Warning, "Device already registered.")
202 Возвращает DeviceHandle
```

<a id="sym-318287"></a>

## FRawInputWindows::RemoveRegisteredInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 205 · function

```
void FRawInputWindows::RemoveRegisteredInputDevice(const int32 DeviceHandle)
```

AST · строки 205–216

```
207 Объявляет — FRawWindowsDeviceEntry* DeviceEntry = RegisteredDeviceList.Find(DeviceHandle);
208 Если (DeviceEntry)
210   Вызывает RegisteredDeviceList.Remove(DeviceHandle)
211   Если (DeviceHandle == DefaultDeviceHandle)
213     Записывает в DefaultDeviceHandle значение INDEX_NONE
```

<a id="sym-318288"></a>

## FRawInputWindows::FindRegisteredDeviceHandle

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 218 · function

```
int32 FRawInputWindows::FindRegisteredDeviceHandle(const FRawInputRegisteredDevice & InDeviceData) const
```

AST · строки 218–228

```
220 Перебор — for (const TPair<int32, FRawWindowsDeviceEntry>& DeviceEntryPair : RegisteredDeviceList)
222   Если (DeviceEntryPair.Value.DeviceData == InDeviceData)
224     Возвращает DeviceEntryPair.Key
227 Возвращает INDEX_NONE
```

<a id="sym-318289"></a>

## FRawInputWindows::SetupBindings

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 230 · function

```
void FRawInputWindows::SetupBindings(const int32 DeviceHandle,const bool bApplyDefaults)
```

AST · строки 230–402

```
232 Объявляет — FRawWindowsDeviceEntry& DeviceEntry = RegisteredDeviceList[DeviceHandle];
234 Объявляет — const URawInputSettings* RawInputSettings = GetDefault<URawInputSettings>();
236 Объявляет — bool bDefaultsSetup = false;
238 Перебор — for (const FRawInputDeviceConfiguration& DeviceConfig : RawInputSettings->DeviceConfigurations)
240   Объявляет — const int32 VendorID = FCString::Strtoi(*DeviceConfig.VendorID, nullptr, 16);
241   Объявляет — const int32 ProductID = FCString::Strtoi(*DeviceConfig.ProductID, nullptr, 16);
244   Если ((VendorID == 0 || VendorID == DeviceEntry.DeviceData.VendorID) && (ProductID == 0 || ProductID == DeviceEntry.DeviceData.ProductID))
246     Объявляет — const int32 NumButtons = FMath::Min(DeviceConfig.ButtonProperties.Num(), MAX_NUM_CONTROLLER_BUTTONS);
247     Вызывает DeviceEntry.ButtonData.SetNum(NumButtons)
248     Цикл — for (int32 Index = 0; Index < NumButtons; ++Index)
250       Объявляет — const FRawInputDeviceButtonProperties& ButtonProps = DeviceConfig.ButtonProperties[Index];
251       Записывает в DeviceEntry.ButtonData[Index].ButtonName значение (ButtonProps.bEnabled ? ButtonProps.Key.GetFName() : NAME_None)
254     Объявляет — const int32 NumAnalogAxes = FMath::Min(DeviceConfig.AxisProperties.Num(), MAX_NUM_CONTROLLER_ANALOG);
255     Вызывает DeviceEntry.AnalogData.SetNum(NumAnalogAxes)
256     Цикл — for (int32 Index = 0; Index < NumAnalogAxes; ++Index)
258       Объявляет — const FRawInputDeviceAxisProperties& AxisProps = DeviceConfig.AxisProperties[Index];
259       Объявляет — FAnalogData& AnalogData = DeviceEntry.AnalogData[Index];
260       Если (AxisProps.bEnabled)
262         Записывает в AnalogData.KeyName значение AxisProps.Key.GetFName()
263         Записывает в AnalogData.Offset значение AxisProps.Offset
264         Записывает в AnalogData.bInverted значение AxisProps.bInverted
265         Записывает в AnalogData.bGamepadStick значение AxisProps.bGamepadStick
267       Иначе
269         Записывает в AnalogData.KeyName значение NAME_None
273     Записывает в bDefaultsSetup значение true
274     Выходит из ближайшего цикла или switch — break;
278 Если (!bDefaultsSetup && bApplyDefaults)
280   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis1, 0)
281   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis2, 1)
282   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis3, 2)
283   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis4, 3)
284   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis5, 4)
285   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis6, 5)
286   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis7, 6)
287   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis8, 7)
288   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis9, 8)
289   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis10, 9)
290   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis11, 10)
291   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis12, 11)
292   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis13, 12)
293   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis14, 13)
294   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis15, 14)
295   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis16, 15)
296   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis17, 16)
297   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis18, 17)
298   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis19, 18)
299   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis20, 19)
300   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis21, 20)
301   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis22, 21)
302   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis23, 22)
303   Вызывает BindAnalogForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Axis24, 23)
305   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button1, 0)
306   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button2, 1)
307   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button3, 2)
308   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button4, 3)
309   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button5, 4)
310   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button6, 5)
311   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button7, 6)
312   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button8, 7)
313   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button9, 8)
314   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button10, 9)
315   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button11, 10)
316   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button12, 11)
317   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button13, 12)
318   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button14, 13)
319   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button15, 14)
320   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button16, 15)
321   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button17, 16)
322   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button18, 17)
323   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button19, 18)
324   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button20, 19)
325   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button21, 20)
326   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button22, 21)
327   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button23, 22)
328   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button24, 23)
329   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button25, 24)
330   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button26, 25)
331   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button27, 26)
332   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button28, 27)
333   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button29, 28)
334   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button30, 29)
335   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button31, 30)
336   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button32, 31)
337   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button33, 32)
338   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button34, 33)
339   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button35, 34)
340   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button36, 35)
341   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button37, 36)
342   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button38, 37)
343   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button39, 38)
344   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button40, 39)
345   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button41, 40)
346   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button42, 41)
347   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button43, 42)
348   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button44, 43)
349   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button45, 44)
350   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button46, 45)
351   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button47, 46)
352   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button48, 47)
353   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button49, 48)
354   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button50, 49)
355   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button51, 50)
356   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button52, 51)
357   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button53, 52)
358   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button54, 53)
359   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button55, 54)
360   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button56, 55)
361   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button57, 56)
362   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button58, 57)
363   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button59, 58)
364   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button60, 59)
365   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button61, 60)
366   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button62, 61)
367   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button63, 62)
368   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button64, 63)
369   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button65, 64)
370   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button66, 65)
371   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button67, 66)
372   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button68, 67)
373   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button69, 68)
374   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button70, 69)
375   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button71, 70)
376   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button72, 71)
377   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button73, 72)
378   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button74, 73)
379   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button75, 74)
380   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button76, 75)
381   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button77, 76)
382   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button78, 77)
383   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button79, 78)
384   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button80, 79)
385   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button81, 80)
386   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button82, 81)
387   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button83, 82)
388   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button84, 83)
389   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button85, 84)
390   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button86, 85)
391   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button87, 86)
392   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button88, 87)
393   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button89, 88)
394   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button90, 89)
395   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button91, 90)
396   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button92, 91)
397   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button93, 92)
398   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button94, 93)
399   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button95, 94)
400   Вызывает BindButtonForDevice(DeviceHandle, FRawInputKeyNames::GenericUSBController_Button96, 95)
```

<a id="sym-318290"></a>

## FRawInputWindows::BindButtonForDevice

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 404 · function

```
void FRawInputWindows::BindButtonForDevice(const int32 DeviceHandle,const FName KeyName,const int32 ButtonIndex)
```

AST · строки 404–420

```
406 Если (ButtonIndex > MAX_NUM_CONTROLLER_BUTTONS)
408   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid button index: %d", ButtonIndex)
409   Завершает вызов без значения
411 Объявляет — FRawWindowsDeviceEntry* DeviceEntry = RegisteredDeviceList.Find(DeviceHandle);
412 Если (DeviceEntry)
414   Записывает в DeviceEntry->ButtonData[ButtonIndex].ButtonName значение KeyName
416 Иначе
418   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid device handle: %d",DeviceHandle)
```

<a id="sym-318291"></a>

## FRawInputWindows::BindAnalogForDevice

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 422 · function

```
void FRawInputWindows::BindAnalogForDevice(const int32 DeviceHandle,const FName KeyName,const int32 AxisIndex)
```

AST · строки 422–438

```
424 Если (AxisIndex > MAX_NUM_CONTROLLER_ANALOG)
426   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid axis index:%d", AxisIndex)
427   Завершает вызов без значения
429 Объявляет — FRawWindowsDeviceEntry* DeviceEntry = RegisteredDeviceList.Find(DeviceHandle);
430 Если (DeviceEntry)
432   Записывает в DeviceEntry->AnalogData[AxisIndex].KeyName значение KeyName
434 Иначе
436   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid device handle:%d", DeviceHandle)
```

<a id="sym-318292"></a>

## FRawInputWindows::SetAnalogAxisIsInverted

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 440 · function

```
void FRawInputWindows::SetAnalogAxisIsInverted(const int32 DeviceHandle,const int32 AxisIndex,const bool bInvert)
```

AST · строки 440–466

```
442 Если (AxisIndex >= MAX_NUM_CONTROLLER_ANALOG)
444   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid axis index:%d", AxisIndex)
445   Завершает вызов без значения
447 Объявляет — FRawWindowsDeviceEntry* DeviceEntry = RegisteredDeviceList.Find(DeviceHandle);
448 Если (DeviceEntry)
450   Если (AxisIndex == INDEX_NONE)
452     Перебор — for (FAnalogData& EachData : DeviceEntry->AnalogData)
454       Записывает в EachData.bInverted значение bInvert
457   Иначе
459     Записывает в DeviceEntry->AnalogData[AxisIndex].bInverted значение bInvert
462 Иначе
464   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid device handle:%d", DeviceHandle)
```

<a id="sym-318293"></a>

## FRawInputWindows::SetAnalogAxisOffset

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 468 · function

```
void FRawInputWindows::SetAnalogAxisOffset(const int32 DeviceHandle,const int32 AxisIndex,const float Offset)
```

AST · строки 468–494

```
470 Если (AxisIndex >= MAX_NUM_CONTROLLER_ANALOG)
472   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid axis index:%d", AxisIndex)
473   Завершает вызов без значения
475 Объявляет — FRawWindowsDeviceEntry* DeviceEntry = RegisteredDeviceList.Find(DeviceHandle);
476 Если (DeviceEntry)
478   Если (AxisIndex == INDEX_NONE)
480     Перебор — for (FAnalogData& EachData : DeviceEntry->AnalogData)
482       Записывает в EachData.Offset значение Offset
485   Иначе
487     Записывает в DeviceEntry->AnalogData[AxisIndex].Offset значение Offset
490 Иначе
492   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Invalid device handle:%d", DeviceHandle)
```

<a id="sym-318294"></a>

## FRawInputWindows::GetDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 496 · function

```
FRegisteredDeviceInfo FRawInputWindows::GetDeviceInfo(const int32 DeviceHandle) const
```

AST · строки 496–507

```
498 Объявляет — FRawWindowsDeviceEntry DeviceEntry = RegisteredDeviceList[DeviceHandle];
499 Объявляет — FRegisteredDeviceInfo DeviceInfo;
501 Записывает в DeviceInfo.Handle значение DeviceHandle
502 Записывает в DeviceInfo.DeviceName значение DeviceEntry.DeviceData.DeviceName
503 Записывает в DeviceInfo.VendorID значение DeviceEntry.DeviceData.VendorID
504 Записывает в DeviceInfo.ProductID значение DeviceEntry.DeviceData.ProductID
506 Возвращает DeviceInfo
```

<a id="sym-318295"></a>

## FRawInputWindows::ProcessMessage

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 509 · function

```
bool FRawInputWindows::ProcessMessage(const HWND hwnd,const uint32 Msg,const WPARAM wParam,const LPARAM lParam,int32 & OutResult)
```

AST · строки 509–589

```
511 Объявляет — bool bHandled = false;
512 Если (Msg == WM_INPUT)
515   Объявляет — uint32 Size = 0;
516   Вызывает ::GetRawInputData((HRAWINPUT)lParam, RID_INPUT, nullptr, &Size, sizeof(RAWINPUTHEADER))
518   Объявляет — RAWINPUT* RawInputDataBuffer = (RAWINPUT*)FMemory_Alloca(Size);
520   Если (::GetRawInputData((HRAWINPUT)lParam, RID_INPUT, RawInputDataBuffer, &Size, sizeof(RAWINPUTHEADER)) == Size)
523     Если (DataReceivedHandler.IsBound())
525       Если (DataReceivedHandler.Execute(Size, RawInputDataBuffer))
527         Возвращает true
531     Объявляет — bool bIsRegisteredDevice = false;
534     Если (RawInputDataBuffer->header.dwType == RIM_TYPEHID)
536       Объявляет — HIDP_CAPS Caps;
537       Объявляет — FRawInputRegisteredDevice DeviceData;
540       Объявляет — uint32 BufferSize;
542       Если (::GetRawInputDeviceInfo(RawInputDataBuffer->header.hDevice, RIDI_PREPARSEDDATA, nullptr, &BufferSize) != RAW_INPUT_ERROR)
544         Вызывает PreParsedData.SetNumUninitialized(BufferSize + 1, EAllowShrinking::No)
546         Если (::GetRawInputDeviceInfo(RawInputDataBuffer->header.hDevice, RIDI_PREPARSEDDATA, PreParsedData.GetData(), &BufferSize) != RAW_INPUT_ERROR)
549           Если (DLLPointers.HidP_GetCaps((PHIDP_PREPARSED_DATA)PreParsedData.GetData(), &Caps) == HIDP_STATUS_SUCCESS)
551             Записывает в DeviceData значение FRawInputRegisteredDevice(RawInputDataBuffer->header.dwType, Caps.Usage, Caps.UsagePage, RawInputDataBuffer->header.hDevice)
556       Если (DeviceData.bIsValid)
559         Перебор — for (const TPair<int32, FRawWindowsDeviceEntry>& DeviceEntryPair : RegisteredDeviceList)
561           Объявляет — const FRawWindowsDeviceEntry& EachEntry = DeviceEntryPair.Value;
562           Если (DeviceData == EachEntry.DeviceData)
564             Если (!EachEntry.bIsConnected)
567               Вызывает QueryConnectedDevices()
570             Записывает в bIsRegisteredDevice значение true
571             Вызывает ParseInputData(DeviceEntryPair.Key, RawInputDataBuffer, (PHIDP_PREPARSED_DATA)PreParsedData.GetData(), Caps)
576     Иначе
579       Записывает в bIsRegisteredDevice значение true
582     Если (bIsRegisteredDevice && FilteredInputDataHandler.IsBound())
584       Записывает в bHandled значение FilteredInputDataHandler.Execute(Size, RawInputDataBuffer)
588 Возвращает bHandled
```

<a id="sym-318296"></a>

## FRawInputWindows::ShowDebugInfo

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 591 · function

```
void FRawInputWindows::ShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

AST · строки 591–633

```
593 Объявляет — static const FName NAME_RawInput("RawInput");
594 Если (Canvas && HUD->ShouldDisplayDebug(NAME_RawInput))
596   Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
597   Вызывает DisplayDebugManager.SetFont(GEngine->GetSmallFont())
598   Вызывает DisplayDebugManager.SetDrawColor(FColor::Yellow)
599   Вызывает DisplayDebugManager.DrawString(TEXT("RAW INPUT"))
601   Вызывает DisplayDebugManager.SetDrawColor(FColor::White)
603   Перебор — for (const TPair<int32, FRawWindowsDeviceEntry>& DevicePair : RegisteredDeviceList)
605     Объявляет — const FRawWindowsDeviceEntry& DeviceEntry = DevicePair.Value;
607     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Device: %d"), DeviceEntry.DeviceData.DeviceType))
608     Цикл — for (int32 Index = 0; Index < DeviceEntry.ButtonData.Num(); ++Index)
610       Объявляет — const FButtonData& DeviceButtonData = DeviceEntry.ButtonData[Index];
611       Если (!DeviceButtonData.ButtonName.IsNone())
613         Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Button: %s (%d) Val: %s"), *DeviceButtonData.ButtonName.ToString(), Index, (DeviceButtonData.bButtonState ? TEXT("TRUE") : TEXT("FALSE"))))
617     Перебор — for (const FAnalogData& AnalogData : DeviceEntry.AnalogData)
619       Если (!AnalogData.KeyName.IsNone())
621         Если (AnalogData.HasValue())
623           Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Analog ID: %s (%d) Val: %f"), *AnalogData.KeyName.ToString(), AnalogData.Index, AnalogData.GetValue()))
625         Иначе
627           Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("Analog ID: %s (%d) Val: --"), *AnalogData.KeyName.ToString(), AnalogData.Index))
```

<a id="sym-318297"></a>

## FRawInputWindows::ParseInputData

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 635 · function

```
void FRawInputWindows::ParseInputData(const int32 InHandle,const RAWINPUT * InRawInputDataBuffer,PHIDP_PREPARSED_DATA InPreParsedData,const HIDP_CAPS & InCapabilities)
```

AST · строки 635–746

```
637 Объявляет — FRawWindowsDeviceEntry* DeviceEntry = RegisteredDeviceList.Find(InHandle);
638 Если (DeviceEntry == nullptr )
640   Завершает вызов без значения
642 Записывает в DeviceEntry->bNeedsUpdate значение false
644 Объявляет — int32 HIDStatus;
647 Объявляет — uint16 NumButtonCaps = InCapabilities.NumberInputButtonCaps;
649 Объявляет — const uint32 ButtonCapsSize = NumButtonCaps * sizeof(HIDP_BUTTON_CAPS);
650 Объявляет — HIDP_BUTTON_CAPS* ButtonCapsBuffer = (HIDP_BUTTON_CAPS*)FMemory_Alloca(ButtonCapsSize);
651 Вызывает FMemory::Memzero(ButtonCapsBuffer, ButtonCapsSize)
653 Записывает в HIDStatus значение DLLPointers.HidP_GetButtonCaps(HIDP_REPORT_TYPE::HidP_Input, ButtonCapsBuffer, &NumButtonCaps, InPreParsedData)
655 Если (HIDStatus != HIDP_STATUS_SUCCESS)
657   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Failed to read button caps: %x:%ls", (int32)HIDStatus, *GetErrorString(HIDStatus))
659 Иначе
661   Объявляет — const int32 NumberOfButtons = ButtonCapsBuffer[0].Range.UsageMax - ButtonCapsBuffer[0].Range.UsageMin + 1;
662   Объявляет — const uint32 ButtonDataBufferSize = NumberOfButtons * sizeof(uint16);
663   Объявляет — uint16* ButtonDataBuffer = (uint16*)FMemory_Alloca(ButtonDataBufferSize);
664   Вызывает FMemory::Memzero(ButtonDataBuffer, ButtonDataBufferSize)
666   Объявляет — uint32 UsageNumButtonCaps = NumberOfButtons;
668   Записывает в HIDStatus значение DLLPointers.HidP_GetUsages(HIDP_REPORT_TYPE::HidP_Input, ButtonCapsBuffer[0].UsagePage, 0, ButtonDataBuffer, &UsageNumButtonCaps, InPreParsedData, (PCHAR)InRawInputDataBuffer->data.hid.bRawData, InRawInputDataBuffer->data.hid.dwSizeHid)
669   Если (HIDStatus != HIDP_STATUS_SUCCESS)
671     Вызывает UE_LOGF(LogRawInputWindows, Warning, "Failed to read button data: %x:%ls", (int32)HIDStatus, *GetErrorString(HIDStatus))
673   Иначе
675     Перебор — for (FButtonData& DeviceButtonData : DeviceEntry->ButtonData)
678       Записывает в DeviceButtonData.bButtonState значение false
682     Цикл — for (uint32 iButton = 0; iButton < UsageNumButtonCaps; ++iButton)
684       Объявляет — const uint16 Index = ButtonDataBuffer[iButton] - ButtonCapsBuffer[0].Range.UsageMin;
685       Если (Index < DeviceEntry->ButtonData.Num())
687         Записывает в DeviceEntry->ButtonData[Index].bButtonState значение true
690     Записывает в DeviceEntry->bNeedsUpdate значение true
695 Объявляет — uint16 NumValueCaps = InCapabilities.NumberInputValueCaps;
697 Объявляет — const uint32 ValueCapsSize = NumValueCaps * sizeof(HIDP_VALUE_CAPS);
698 Объявляет — HIDP_VALUE_CAPS* ValueCapsBuffer = (HIDP_VALUE_CAPS*)FMemory_Alloca(ValueCapsSize);
699 Вызывает checkSlow(ValueCapsBuffer)
701 Вызывает FMemory::Memzero(ValueCapsBuffer, ValueCapsSize)
703 Записывает в HIDStatus значение DLLPointers.HidP_GetValueCaps(HIDP_REPORT_TYPE::HidP_Input, ValueCapsBuffer, &NumValueCaps, InPreParsedData)
704 Если (HIDStatus != HIDP_STATUS_SUCCESS)
706   Вызывает UE_LOGF(LogRawInputWindows, Warning, "Failed to read value caps: %x:%ls", (int32)HIDStatus, *GetErrorString(HIDStatus))
708 Иначе
710   Цикл — for (uint16 iValue = 0; iValue < NumValueCaps; ++iValue)
712     Если (ValueCapsBuffer[iValue].UsagePage == DeviceEntry->DeviceData.UsagePage)
714       Объявляет — uint32 EachValue;
715       Записывает в HIDStatus значение DLLPointers.HidP_GetUsageValue(HIDP_REPORT_TYPE::HidP_Input, ValueCapsBuffer[iValue].UsagePage, 0, ValueCapsBuffer[iValue].Range.UsageMin, &EachValue, InPreParsedData, (PCHAR)InRawInputDataBuffer->data.hid.bRawData, InRawInputDataBuffer->data.hid.dwSizeHid)
716       Если (HIDStatus != HIDP_STATUS_SUCCESS)
718         Вызывает UE_LOGF(LogRawInputWindows, Warning, "Failed to read value %d. %x:%ls", iValue, (int32)HIDStatus, *GetErrorString(HIDStatus))
720       Иначе
722         Если (iValue < DeviceEntry->AnalogData.Num())
724           Если (DeviceEntry->AnalogData[iValue].RangeMin == -1.f)
726             Записывает в DeviceEntry->AnalogData[iValue].RangeMin значение ValueCapsBuffer[iValue].LogicalMin
728           Если (DeviceEntry->AnalogData[iValue].RangeMax == -1.f)
730             Записывает в DeviceEntry->AnalogData[iValue].RangeMax значение ValueCapsBuffer[iValue].LogicalMax
731             Если (DeviceEntry->AnalogData[iValue].RangeMax < DeviceEntry->AnalogData[iValue].RangeMin)
734               Объявляет — LONG BitMask = (1 << ValueCapsBuffer[iValue].BitSize) - 1;
735               Записывает в DeviceEntry->AnalogData[iValue].RangeMax значение (ValueCapsBuffer[iValue].LogicalMax & BitMask)
738           Записывает в DeviceEntry->AnalogData[iValue].Index значение ValueCapsBuffer[iValue].Range.UsageMin
739           Записывает в DeviceEntry->AnalogData[iValue].Value значение (float)EachValue
740           Записывает в DeviceEntry->bNeedsUpdate значение true
```

<a id="sym-318298"></a>

## FRawInputWindows::QueryConnectedDevices

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 748 · function

```
void FRawInputWindows::QueryConnectedDevices()
```

AST · строки 748–850

```
750 Вызывает ConnectedDeviceInfoList.Reset()
752 Объявляет — TArray<RAWINPUTDEVICELIST> DeviceList;
753 Объявляет — UINT DeviceCount = 0;
755 Вызывает GetRawInputDeviceList(nullptr, &DeviceCount, sizeof(RAWINPUTDEVICELIST))
756 Если (DeviceCount == 0)
758   Завершает вызов без значения
761 Вызывает DeviceList.AddUninitialized(DeviceCount)
762 Вызывает GetRawInputDeviceList(DeviceList.GetData(), &DeviceCount, sizeof(RAWINPUTDEVICELIST))
764 Перебор — for (const RAWINPUTDEVICELIST& Device : DeviceList)
766   Объявляет — uint32 NameLen = 0;
768   Если (GetRawInputDeviceInfoA(Device.hDevice, RIDI_DEVICENAME, nullptr, &NameLen) == RAW_INPUT_ERROR)
770     Вызывает UE_LOGF(LogRawInputWindows, Warning, "Error reading device name length")
771     Переходит к следующей итерации — continue;
774   Вызывает DeviceNameBuffer.SetNumUninitialized(NameLen + 1, EAllowShrinking::No)
776   Если (GetRawInputDeviceInfoA(Device.hDevice, RIDI_DEVICENAME, DeviceNameBuffer.GetData(), &NameLen) == RAW_INPUT_ERROR)
778     Объявляет — const DWORD LastErrorCode = GetLastError();
779     Если (LastErrorCode != ERROR_FILE_NOT_FOUND)
781       Вызывает UE_LOGF(LogRawInputWindows, Warning, "Error reading device name (GetLastError = %d)", LastErrorCode)
783     Переходит к следующей итерации — continue;
786   Записывает в DeviceNameBuffer[NameLen] значение 0
787   Объявляет — FString DeviceName = ANSI_TO_TCHAR(DeviceNameBuffer.GetData());
788   Вызывает DeviceName.ReplaceInline(TEXT("#"), TEXT("\\"), ESearchCase::CaseSensitive)
790   Вызывает UE_LOGF(LogRawInputWindows, Verbose, "Found device %ls", *DeviceName)
792   Объявляет — RID_DEVICE_INFO RawDeviceInfo = { 0 };
793   Объявляет — UINT DeviceInfoLen = 0;
794   Если (GetRawInputDeviceInfoA(Device.hDevice, RIDI_DEVICEINFO, nullptr, &DeviceInfoLen) == RAW_INPUT_ERROR)
796     Вызывает UE_LOGF(LogRawInputWindows, Warning, "Error reading device info size for %ls", *DeviceName)
797     Переходит к следующей итерации — continue;
800   Если (DeviceInfoLen != sizeof(RawDeviceInfo))
802     Вызывает UE_LOGF(LogRawInputWindows, Warning, "Device info size mismatch. Expected for %zu but was actually %d", sizeof( RawDeviceInfo), DeviceInfoLen)
803     Переходит к следующей итерации — continue;
806   Если (GetRawInputDeviceInfo(Device.hDevice,RIDI_DEVICEINFO, &RawDeviceInfo, &DeviceInfoLen) == RAW_INPUT_ERROR)
808     Вызывает UE_LOGF(LogRawInputWindows, Warning, "Error reading device info for %ls", *DeviceName)
809     Переходит к следующей итерации — continue;
813   Объявляет — int32 index = ConnectedDeviceInfoList.Add(FConnectedDeviceInfo(MoveTemp(DeviceName), RawDeviceInfo, Device.hDevice));
815   Вызывает ShowDeviceInfo(ConnectedDeviceInfoList.Last())
819 Перебор — for (TPair<int32, FRawWindowsDeviceEntry>& DeviceEntryPair : RegisteredDeviceList)
821   Объявляет — bool bFoundConnected = false;
822   Перебор — for (const FConnectedDeviceInfo& ConnectedDeviceInfo : ConnectedDeviceInfoList)
824     Если (CompareDeviceInfo(ConnectedDeviceInfo.RIDDeviceInfo, DeviceEntryPair.Value.DeviceData))
826       Объявляет — bool bWasConnected = DeviceEntryPair.Value.bIsConnected;
828       Записывает в bFoundConnected значение true
829       Вызывает CopyConnectedDeviceInfo(DeviceEntryPair.Value, &ConnectedDeviceInfo)
831       Если (!bWasConnected)
834         Вызывает SetupBindings(DeviceEntryPair.Key, true)
836         Вызывает UE_LOGF(LogRawInputWindows, Log, "Device was connected after registration (Usage:%d UsagePage:%d)", DeviceEntryPair.Value.DeviceData.Usage, DeviceEntryPair.Value.DeviceData.UsagePage)
839       Выходит из ближайшего цикла или switch — break;
843   Если (!bFoundConnected)
845     Вызывает CopyConnectedDeviceInfo(DeviceEntryPair.Value, nullptr)
849 Вызывает UE_LOGF(LogRawInputWindows, Log, "QueryConnectedDevices found %d devices", ConnectedDeviceInfoList.Num())
```

<a id="sym-318299"></a>

## FRawInputWindows::GetErrorString

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 852 · function

```
FString FRawInputWindows::GetErrorString(const int32 StatusCode) const
```

AST · строки 852–916

```
854 Выбор ветви — switch (StatusCode)
856   Ветка HIDP_STATUS_SUCCESS
857     Возвращает TEXT("HIDStatusSuccess")
859   Ветка HIDP_STATUS_NULL
860     Возвращает TEXT("HIDStatusNull")
862   Ветка HIDP_STATUS_INVALID_PREPARSED_DATA
863     Возвращает TEXT("HIDStatusInvalidPreparsedData")
865   Ветка HIDP_STATUS_INVALID_REPORT_TYPE
866     Возвращает TEXT("HIDStatusInvalidReportType")
868   Ветка HIDP_STATUS_INVALID_REPORT_LENGTH
869     Возвращает TEXT("HIDStatusInvalidReportLength")
871   Ветка HIDP_STATUS_USAGE_NOT_FOUND
872     Возвращает TEXT("HIDStatusUsageNotFound")
874   Ветка HIDP_STATUS_VALUE_OUT_OF_RANGE
875     Возвращает TEXT("HIDStatusValueOutOfRange")
877   Ветка HIDP_STATUS_BAD_LOG_PHY_VALUES
878     Возвращает TEXT("HIDStatusBadLogPhyValues")
880   Ветка HIDP_STATUS_BUFFER_TOO_SMALL
881     Возвращает TEXT("HIDStatusBufferTooSmall")
883   Ветка HIDP_STATUS_INTERNAL_ERROR
884     Возвращает TEXT("HIDStatusInternalError")
886   Ветка HIDP_STATUS_I8042_TRANS_UNKNOWN
887     Возвращает TEXT("HIDStatusI8042TransUnknown")
889   Ветка HIDP_STATUS_INCOMPATIBLE_REPORT_ID
890     Возвращает TEXT("HIDStatusIncompatibleReportID")
892   Ветка HIDP_STATUS_NOT_VALUE_ARRAY
893     Возвращает TEXT("HIDStatusNotValueArray")
895   Ветка HIDP_STATUS_IS_VALUE_ARRAY
896     Возвращает TEXT("HIDStatusIsValueArray")
898   Ветка HIDP_STATUS_DATA_INDEX_NOT_FOUND
899     Возвращает TEXT("HIDStatusDataIndexNotFound")
901   Ветка HIDP_STATUS_DATA_INDEX_OUT_OF_RANGE
902     Возвращает TEXT("HIDStatusDataIndexOutOfRange")
904   Ветка HIDP_STATUS_BUTTON_NOT_PRESSED
905     Возвращает TEXT("HIDStatusButtonNotPressed")
907   Ветка HIDP_STATUS_REPORT_DOES_NOT_EXIST
908     Возвращает TEXT("HIDStatusReportDoesNotExist")
910   Ветка HIDP_STATUS_NOT_IMPLEMENTED
911     Возвращает TEXT("HIDStatusNotImplemented")
913   Ветка default
914     Возвращает TEXT("Unknown status code")
```

<a id="sym-318300"></a>

## FRawInputWindows::CompareDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 918 · function

```
bool FRawInputWindows::CompareDeviceInfo(const RID_DEVICE_INFO & DeviceInfo,const FRawInputRegisteredDevice & OtherInfo)
```

AST · строки 918–937

```
920 Объявляет — bool bResult = false;
921 Если (OtherInfo.bIsValid)
923   Выбор ветви — switch (DeviceInfo.dwType)
925     Ветка RIM_TYPEMOUSE
926     Ветка RIM_TYPEKEYBOARD
927       Записывает в bResult значение (DeviceInfo.dwType == OtherInfo.DeviceType)
928       Выходит из ближайшего цикла или switch — break;
929     Ветка RIM_TYPEHID
930       Записывает в bResult значение ((DeviceInfo.dwType == OtherInfo.DeviceType) && (DeviceInfo.hid.usUsage == OtherInfo.Usage) && (DeviceInfo.hid.usUsagePage == OtherInfo.UsagePage))
933       Выходит из ближайшего цикла или switch — break;
936 Возвращает bResult
```

<a id="sym-318301"></a>

## FRawInputWindows::CopyConnectedDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 939 · function

```
void FRawInputWindows::CopyConnectedDeviceInfo(FRawWindowsDeviceEntry & RegisteredDevice,const FConnectedDeviceInfo * ConnectedDevice)
```

AST · строки 939–957

```
941 Если (ConnectedDevice)
943   Записывает в RegisteredDevice.bIsConnected значение true
944   Записывает в RegisteredDevice.DeviceData.DeviceName значение ConnectedDevice->DeviceName
945   Если (RegisteredDevice.DeviceData.DeviceType == RIM_TYPEHID)
947     Записывает в RegisteredDevice.DeviceData.VendorID значение ConnectedDevice->RIDDeviceInfo.hid.dwVendorId
948     Записывает в RegisteredDevice.DeviceData.ProductID значение ConnectedDevice->RIDDeviceInfo.hid.dwProductId
951   Записывает в RegisteredDevice.DeviceData.hDevice значение ConnectedDevice->hDevice
953 Иначе
955   Записывает в RegisteredDevice.bIsConnected значение false
```

<a id="sym-318302"></a>

## FRawInputWindows::ShowDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 959 · function

```
void FRawInputWindows::ShowDeviceInfo(const FConnectedDeviceInfo & DeviceInfo) const
```

AST · строки 959–990

```
961 Вызывает UE_LOGF(LogRawInputWindows, Verbose, "%ls", *DeviceInfo.DeviceName)
962 Вызывает UE_LOGF(LogRawInputWindows, Verbose, "Device type %d", DeviceInfo.RIDDeviceInfo.dwType)
963 Выбор ветви — switch( DeviceInfo.RIDDeviceInfo.dwType)
965   Ветка RIM_TYPEMOUSE
966     Вызывает UE_LOGF(LogRawInputWindows, Verbose, "dwId:%d, dwNumberOfButtons:%d, dwSampleRate:%d, fHasHorizontalWheel:%d", DeviceInfo.RIDDeviceInfo.mouse.dwId, DeviceInfo.RIDDeviceInfo.mouse.dwNumberOfButtons, DeviceInfo.RIDDeviceInfo.mouse.dwSampleRate, DeviceInfo.RIDDeviceInfo.mouse.fHasHorizontalWheel)
971     Выходит из ближайшего цикла или switch — break;
972   Ветка RIM_TYPEKEYBOARD
973     Вызывает UE_LOGF(LogRawInputWindows, Verbose, "dwType:%d, dwSubType:%d, dwKeyboardMode:%d, dwNumberOfFunctionKeys:%d,dwNumberOfIndicators:%d,dwNumberOfKeysTotal:%d", DeviceInfo.RIDDeviceInfo.keyboard.dwType, DeviceInfo.RIDDeviceInfo.keyboard.dwSubType, DeviceInfo.RIDDeviceInfo.keyboard.dwKeyboardMode, DeviceInfo.RIDDeviceInfo.keyboard.dwNumberOfFunctionKeys, DeviceInfo.RIDDeviceInfo.keyboard.dwNumberOfIndicators, DeviceInfo.RIDDeviceInfo.keyboard.dwNumberOfKeysTotal)
980     Выходит из ближайшего цикла или switch — break;
981   Ветка RIM_TYPEHID
982     Вызывает UE_LOGF(LogRawInputWindows, Verbose, "dwVendorId:%04X, dwProductId:%04X, dwVersionNumber:%d, usUsagePage:%d,usUsage:%d", DeviceInfo.RIDDeviceInfo.hid.dwVendorId, DeviceInfo.RIDDeviceInfo.hid.dwProductId, DeviceInfo.RIDDeviceInfo.hid.dwVersionNumber, DeviceInfo.RIDDeviceInfo.hid.usUsagePage, DeviceInfo.RIDDeviceInfo.hid.usUsage)
988     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-318303"></a>

## FRawInputWindows::SendControllerEvents

Plugins/Experimental/RawInput/Source/RawInput/Private/Windows/RawInputWindows.cpp, строка 994 · function

```
void FRawInputWindows::SendControllerEvents()
```

AST с фрагментами · строки 994–1044

```
996 Объявляет — FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetPrimaryPlatformUser();
997 Объявляет — FInputDeviceId DeviceId = IPlatformInputDeviceMapper::Get().GetDefaultInputDevice();
999 Перебор — for (TPair<int32, FRawWindowsDeviceEntry>& DeviceEntryPair : RegisteredDeviceList)
1001   Объявляет — FRawWindowsDeviceEntry& DeviceEntry = DeviceEntryPair.Value;
1004   Если (DeviceEntry.bNeedsUpdate)
1006     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(this, RawInputInterfaceName, DeviceEntryPair.Key, DeviceEntry.DeviceData.DeviceName);
1008     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS for (FButtonData& DeviceButtonData : DeviceEntry.ButtonData)
1012     Если (!DeviceButtonData.ButtonName.IsNone())
1015       Если (DeviceButtonData.bButtonState != DeviceButtonData.bPreviousButtonState)
1017         Если (DeviceButtonData.bButtonState)
1019           Вызывает MessageHandler->OnControllerButtonPressed(DeviceButtonData.ButtonName, UserId, DeviceId, false)
1021         Иначе
1023           Вызывает MessageHandler->OnControllerButtonReleased(DeviceButtonData.ButtonName, UserId, DeviceId, false)
1025         Записывает в DeviceButtonData.bPreviousButtonState значение DeviceButtonData.bButtonState
1027       Иначе
1027         Если (DeviceButtonData.bButtonState)
1029           Вызывает MessageHandler->OnControllerButtonPressed(DeviceButtonData.ButtonName, UserId, DeviceId, true)
1035     Перебор — for (const FAnalogData& DeviceAnalogData : DeviceEntry.AnalogData)
1037       Если (!DeviceAnalogData.KeyName.IsNone() && DeviceAnalogData.HasValue())
1039         Вызывает MessageHandler->OnControllerAnalog(DeviceAnalogData.KeyName, UserId, DeviceId, DeviceAnalogData.GetValue())
```

<a id="sym-318304"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 11 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FRawInputDataDelegate,int32,const struct tagRAWINPUT *)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FRawInputDataDelegate,int32,const struct tagRAWINPUT *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-318305"></a>

## IRawInput::IRawInput

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 16 · prototype

```
IRawInput::IRawInput(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318267)

<a id="sym-318306"></a>

## IRawInput::~IRawInput

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 18 · function

```
IRawInput::~IRawInput()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-318307"></a>

## IRawInput::QueryConnectedDevices

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 21 · function

```
void IRawInput::QueryConnectedDevices()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-318308"></a>

## IRawInput::RegisterInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 24 · prototype

```
int32 IRawInput::RegisterInputDevice(int32 DeviceType,int32 Flags,uint16 DeviceID,int16 PageID,void * Handle)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-318309"></a>

## IRawInput::RemoveRegisteredInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 27 · function

```
void IRawInput::RemoveRegisteredInputDevice(int32 DeviceHandle)
```

Границы Ctags · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-318310"></a>

## IRawInput::BindButtonForDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 35 · function

```
void IRawInput::BindButtonForDevice(int32 DeviceHandle,FName EventName,int32 ButtonIndex)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-318311"></a>

## IRawInput::BindAnalogForDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 43 · function

```
void IRawInput::BindAnalogForDevice(int32 DeviceHandle,FName KeyName,int32 AxisIndex)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-318312"></a>

## IRawInput::GetDataReceivedHandler

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 46 · function

```
FRawInputDataDelegate & IRawInput::GetDataReceivedHandler()
```

Границы Ctags · строки 46–46

```
46 Возвращает DataReceivedHandler
```

<a id="sym-318313"></a>

## IRawInput::SetAnalogAxisIsInverted

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 54 · function

```
void IRawInput::SetAnalogAxisIsInverted(int32 DeviceHandle,int32 AxisIndex,bool bInvert)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-318314"></a>

## IRawInput::SetAnalogAxisOffset

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 62 · function

```
void IRawInput::SetAnalogAxisOffset(int32 DeviceHandle,int32 AxisIndex,float Offset)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-318315"></a>

## IRawInput::GetNextInputHandle

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 73 · function

```
int32 IRawInput::GetNextInputHandle()
```

AST · строки 73–73

```
73 Возвращает LastAssignedInputHandle++
```

<a id="sym-318316"></a>

## FRawInputPlugin::CreateInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 82 · prototype

```
TSharedPtr<class IInputDevice> FRawInputPlugin::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318268)

<a id="sym-318317"></a>

## FRawInputPlugin::GetRawInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 87 · function

```
TSharedPtr<class IRawInput> & FRawInputPlugin::GetRawInputDevice()
```

Границы Ctags · строки 87–87

```
87 Возвращает RawInputDevice
```

<a id="sym-318318"></a>

## FRawInputPlugin::StartupModule

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 89 · prototype

```
void FRawInputPlugin::StartupModule()
```

[Разбор связанной реализации](symbols-0319.md#sym-318269)

<a id="sym-318319"></a>

## FRawInputPlugin::Get

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 91 · function

```
FRawInputPlugin & FRawInputPlugin::Get()
```

Границы Ctags · строки 91–94

```
93 Возвращает FModuleManager::LoadModuleChecked<FRawInputPlugin>("RawInput")
```

<a id="sym-318320"></a>

## FRawInputPlugin::IsAvailable

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInput.h, строка 96 · function

```
bool FRawInputPlugin::IsAvailable()
```

AST · строки 96–99

```
98 Возвращает FModuleManager::Get().IsModuleLoaded("RawInput")
```

<a id="sym-318321"></a>

## URawInputFunctionLibrary::GetRegisteredDevices

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInputFunctionLibrary.h, строка 290 · prototype

```
TArray<FRegisteredDeviceInfo> URawInputFunctionLibrary::GetRegisteredDevices()
```

[Разбор связанной реализации](symbols-0319.md#sym-318270)

<a id="sym-318322"></a>

## FRawInputDeviceAxisProperties::FRawInputDeviceAxisProperties

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInputSettings.h, строка 16 · function

```
FRawInputDeviceAxisProperties::FRawInputDeviceAxisProperties()
```

AST · строки 16–22

```
17 Инициализирует — : bEnabled(true) , bInverted(false) , bGamepadStick(false) , Offset(0.f)
21 Пустое тело функции.
```

<a id="sym-318323"></a>

## FRawInputDeviceButtonProperties::FRawInputDeviceButtonProperties

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInputSettings.h, строка 50 · function

```
FRawInputDeviceButtonProperties::FRawInputDeviceButtonProperties()
```

AST · строки 50–53

```
51 Инициализирует — : bEnabled(true)
52 Пустое тело функции.
```

<a id="sym-318324"></a>

## FRawInputDeviceConfiguration::FRawInputDeviceConfiguration

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInputSettings.h, строка 69 · prototype

```
FRawInputDeviceConfiguration::FRawInputDeviceConfiguration()
```

[Разбор связанной реализации](symbols-0319.md#sym-318271)

<a id="sym-318325"></a>

## URawInputSettings::PostEditChangeChainProperty

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInputSettings.h, строка 95 · prototype

```
void URawInputSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0319.md#sym-318274)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-318326"></a>

## URawInputSettings::GetCategoryName

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInputSettings.h, строка 100 · prototype

```
FName URawInputSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318272)

Комментарий исходника

```
Begin UDeveloperSettings Interface
```

<a id="sym-318327"></a>

## URawInputSettings::GetSectionText

Plugins/Experimental/RawInput/Source/RawInput/Public/RawInputSettings.h, строка 102 · prototype

```
FText URawInputSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318273)

<a id="sym-318328"></a>

## FDLLPointers::FDLLPointers

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 38 · prototype

```
FDLLPointers::FDLLPointers()
```

[Разбор связанной реализации](symbols-0319.md#sym-318276)

<a id="sym-318329"></a>

## FDLLPointers::~FDLLPointers

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 39 · prototype

```
FDLLPointers::~FDLLPointers()
```

[Разбор связанной реализации](symbols-0319.md#sym-318277)

<a id="sym-318330"></a>

## FDLLPointers::InitFuncPointers

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 42 · prototype

```
bool FDLLPointers::InitFuncPointers()
```

[Разбор связанной реализации](symbols-0319.md#sym-318278)

Комментарий исходника

```
Initialize the function pointers
```

<a id="sym-318331"></a>

## FRawInputRegisteredDevice::FRawInputRegisteredDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 60 · function

```
FRawInputRegisteredDevice::FRawInputRegisteredDevice()
```

AST · строки 60–63

```
61 Инициализирует — : bIsValid(false)
62 Пустое тело функции.
```

<a id="sym-318332"></a>

## FRawInputRegisteredDevice::FRawInputRegisteredDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 65 · function

```
FRawInputRegisteredDevice::FRawInputRegisteredDevice(const int32 InDeviceType,const uint16 InUsage,const int16 InUsagePage,const HANDLE _handle)
```

AST · строки 65–74

```
66 Инициализирует — : hDevice(_handle) , VendorID(0) , ProductID(0) , DeviceType(InDeviceType) , Usage(InUsage) , UsagePage(InUsagePage) , bIsValid(true)
73 Пустое тело функции.
```

<a id="sym-318333"></a>

## FRawInputRegisteredDevice::operator ==

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 76 · function

```
bool FRawInputRegisteredDevice::operator ==(const FRawInputRegisteredDevice & Other) const
```

AST · строки 76–85

```
78 Возвращает (bIsValid && Other.bIsValid && hDevice == Other.hDevice)
```

<a id="sym-318334"></a>

## FAnalogData::FAnalogData

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 106 · function

```
FAnalogData::FAnalogData()
```

AST · строки 106–116

```
107 Инициализирует — : Index(INDEX_NONE) , Value(0.f) , PreviousValue(0.f) , RangeMin(-1.f) , RangeMax(-1.f) , Offset(0.f) , bInverted(false) , bGamepadStick(false)
115 Пустое тело функции.
```

<a id="sym-318335"></a>

## FAnalogData::FAnalogData

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 118 · function

```
FAnalogData::FAnalogData(const int32 InIndex,const float InValue,const float InRangeMin,const float InRangeMax,const float InOffset,const bool bInInverted,const bool bInGamepadStick,const FName InKeyName)
```

AST · строки 118–129

```
119 Инициализирует — : Index(InIndex) , Value(InValue) , PreviousValue(0.f) , RangeMin(InRangeMin) , RangeMax(InRangeMax) , Offset(0.f) , bInverted(bInInverted) , bGamepadStick(bInGamepadStick) , KeyName(InKeyName)
128 Пустое тело функции.
```

<a id="sym-318336"></a>

## FAnalogData::GetValue

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 132 · function

```
float FAnalogData::GetValue() const
```

AST · строки 132–144

```
134 Объявляет — const float Factor = 1.f / (RangeMax - RangeMin);
135 Если (bGamepadStick)
138   Объявляет — const float NormalizedValue = ((Value * Factor) - 0.5f) * 2 * (bInverted ? -1.0f : 1.0f);
139   Возвращает NormalizedValue + Offset
142 Объявляет — const float NormalizedValue = (bInverted ? (Value * Factor * -1.f) : (Value * Factor));
143 Возвращает NormalizedValue + Offset
```

<a id="sym-318337"></a>

## FAnalogData::HasValue

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 147 · function

```
bool FAnalogData::HasValue() const
```

AST · строки 147–150

```
149 Возвращает ((Index != INDEX_NONE) && !KeyName.IsNone() && ((RangeMin != -1.f) || (RangeMax != -1.f)))
```

<a id="sym-318338"></a>

## FButtonData::FButtonData

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 182 · function

```
FButtonData::FButtonData()
```

AST · строки 182–186

```
183 Инициализирует — : bButtonState(false) , bPreviousButtonState(false)
185 Пустое тело функции.
```

<a id="sym-318339"></a>

## FRawWindowsDeviceEntry::FRawWindowsDeviceEntry

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 201 · prototype

```
FRawWindowsDeviceEntry::FRawWindowsDeviceEntry()
```

[Разбор связанной реализации](symbols-0319.md#sym-318279)

<a id="sym-318340"></a>

## FRawWindowsDeviceEntry::FRawWindowsDeviceEntry

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 202 · prototype

```
FRawWindowsDeviceEntry::FRawWindowsDeviceEntry(const FRawInputRegisteredDevice & InDeviceData)
```

[Разбор связанной реализации](symbols-0319.md#sym-318280)

<a id="sym-318341"></a>

## FRawWindowsDeviceEntry::InitializeNameArrays

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 204 · prototype

```
void FRawWindowsDeviceEntry::InitializeNameArrays()
```

[Разбор связанной реализации](symbols-0319.md#sym-318281)

<a id="sym-318342"></a>

## FConnectedDeviceInfo::FConnectedDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 224 · function

```
FConnectedDeviceInfo::FConnectedDeviceInfo()
```

AST · строки 224–224

```
224 Пустое тело функции.
```

<a id="sym-318343"></a>

## FConnectedDeviceInfo::FConnectedDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 225 · function

```
FConnectedDeviceInfo::FConnectedDeviceInfo(FString InDeviceName,const RID_DEVICE_INFO & InRIDDeviceInfo,const HANDLE Handle)
```

AST · строки 225–230

```
226 Инициализирует — : DeviceName(MoveTemp(InDeviceName)) , RIDDeviceInfo(InRIDDeviceInfo) , hDevice(Handle)
229 Пустое тело функции.
```

<a id="sym-318344"></a>

## FRawInputWindows::FRawInputWindows

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 241 · prototype

```
FRawInputWindows::FRawInputWindows(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318282)

<a id="sym-318345"></a>

## FRawInputWindows::~FRawInputWindows

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 243 · prototype

```
FRawInputWindows::~FRawInputWindows()
```

[Разбор связанной реализации](symbols-0319.md#sym-318283)

<a id="sym-318346"></a>

## FRawInputWindows::QueryConnectedDevices

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 246 · prototype

```
void FRawInputWindows::QueryConnectedDevices()
```

[Разбор связанной реализации](symbols-0319.md#sym-318298)

Комментарий исходника

```
Begin RawInput interface
```

<a id="sym-318347"></a>

## FRawInputWindows::RegisterInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 247 · prototype

```
int32 FRawInputWindows::RegisterInputDevice(int32 DeviceType,int32 Flags,uint16 DeviceID,int16 PageID,HANDLE Handle)
```

[Разбор связанной реализации](symbols-0319.md#sym-318286)

<a id="sym-318348"></a>

## FRawInputWindows::RemoveRegisteredInputDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 248 · prototype

```
void FRawInputWindows::RemoveRegisteredInputDevice(int32 DeviceHandle)
```

[Разбор связанной реализации](symbols-0319.md#sym-318287)

<a id="sym-318349"></a>

## FRawInputWindows::BindButtonForDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 249 · prototype

```
void FRawInputWindows::BindButtonForDevice(int32 DeviceHandle,FName EventName,int32 ButtonIndex)
```

[Разбор связанной реализации](symbols-0319.md#sym-318290)

<a id="sym-318350"></a>

## FRawInputWindows::BindAnalogForDevice

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 250 · prototype

```
void FRawInputWindows::BindAnalogForDevice(int32 DeviceHandle,FName EventName,int32 AxisIndex)
```

[Разбор связанной реализации](symbols-0319.md#sym-318291)

<a id="sym-318351"></a>

## FRawInputWindows::SetMessageHandler

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 251 · prototype

```
void FRawInputWindows::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318284)

<a id="sym-318352"></a>

## FRawInputWindows::SetAnalogAxisIsInverted

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 252 · prototype

```
void FRawInputWindows::SetAnalogAxisIsInverted(int32 DeviceHandle,int32 AxisIndex,bool bInvert)
```

[Разбор связанной реализации](symbols-0319.md#sym-318292)

<a id="sym-318353"></a>

## FRawInputWindows::SetAnalogAxisOffset

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 253 · prototype

```
void FRawInputWindows::SetAnalogAxisOffset(int32 DeviceHandle,int32 AxisIndex,float Offset)
```

[Разбор связанной реализации](symbols-0319.md#sym-318293)

<a id="sym-318354"></a>

## FRawInputWindows::Tick

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 257 · function

```
void FRawInputWindows::Tick(float DeltaTime)
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-318355"></a>

## FRawInputWindows::SendControllerEvents

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 258 · prototype

```
void FRawInputWindows::SendControllerEvents()
```

[Разбор связанной реализации](symbols-0319.md#sym-318303)

<a id="sym-318356"></a>

## FRawInputWindows::SetChannelValue

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 259 · function

```
void FRawInputWindows::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 259–259

```
259 Пустое тело функции.
```

<a id="sym-318357"></a>

## FRawInputWindows::SetChannelValues

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 260 · function

```
void FRawInputWindows::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-318358"></a>

## FRawInputWindows::Exec

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 261 · function

```
bool FRawInputWindows::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 261–261

```
261 Возвращает false
```

<a id="sym-318359"></a>

## FRawInputWindows::ProcessMessage

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 265 · prototype

```
bool FRawInputWindows::ProcessMessage(HWND hwnd,uint32 msg,WPARAM wParam,LPARAM lParam,int32 & OutResult)
```

[Разбор связанной реализации](symbols-0319.md#sym-318295)

Комментарий исходника

```
Begin IWindowsMessageHandler interface
```

<a id="sym-318360"></a>

## FRawInputWindows::GetFilteredInputDataHandler

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 269 · function

```
FRawInputDataDelegate & FRawInputWindows::GetFilteredInputDataHandler()
```

Границы Ctags · строки 269–269

```
269 Возвращает FilteredInputDataHandler
```

<a id="sym-318361"></a>

## FRawInputWindows::GetErrorString

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 272 · prototype

```
FString FRawInputWindows::GetErrorString(int32 StatusCode) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318299)

Комментарий исходника

```
Return a string for the error of a given status code.
```

<a id="sym-318362"></a>

## FRawInputWindows::GetDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 275 · prototype

```
FRegisteredDeviceInfo FRawInputWindows::GetDeviceInfo(int32 DeviceHandle) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318294)

Комментарий исходника

```
Returns user facing data for a registered device.
```

<a id="sym-318363"></a>

## FRawInputWindows::ShowDebugInfo

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 280 · prototype

```
void FRawInputWindows::ShowDebugInfo(AHUD * HUD,UCanvas * Canvas,const FDebugDisplayInfo & DisplayInfo,float & YL,float & YPos)
```

[Разбор связанной реализации](symbols-0319.md#sym-318296)

Комментарий исходника

```
Adds on screen messages for the buttons stats and analog values when "ShowDebug RawInput" has been specified via the console.
```

<a id="sym-318364"></a>

## FRawInputWindows::ShowDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 283 · prototype

```
void FRawInputWindows::ShowDeviceInfo(const FConnectedDeviceInfo & DeviceInfo) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318302)

Комментарий исходника

```
Dumps the properties of a RID_DEVICE_INFO struct to the log.
```

<a id="sym-318365"></a>

## FRawInputWindows::SetupBindings

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 290 · prototype

```
void FRawInputWindows::SetupBindings(int32 DeviceHandle,bool bApplyDefaults)
```

[Разбор связанной реализации](symbols-0319.md#sym-318289)

Комментарий исходника

```
Sets up the bindings for the specified device. 
@param DeviceHandle		The handle to the device to setup
@param bApplyDefaults	Whether to setup default bindings if no entry is found in the Raw Input Settings device configurations.
```

<a id="sym-318366"></a>

## FRawInputWindows::ParseInputData

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 293 · prototype

```
void FRawInputWindows::ParseInputData(int32 Handle,const RAWINPUT * RawInputData,PHIDP_PREPARSED_DATA Data,const HIDP_CAPS & Capabilities)
```

[Разбор связанной реализации](symbols-0319.md#sym-318297)

Комментарий исходника

```
Parse raw input data.
```

<a id="sym-318367"></a>

## FRawInputWindows::CompareDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 296 · prototype

```
bool FRawInputWindows::CompareDeviceInfo(const RID_DEVICE_INFO & DeviceInfo,const FRawInputRegisteredDevice & OtherInfo)
```

[Разбор связанной реализации](symbols-0319.md#sym-318300)

Комментарий исходника

```
Compare a RID_DEVICE_INFO structure with a FRawInputRegisteredDevice one.
```

<a id="sym-318368"></a>

## FRawInputWindows::CopyConnectedDeviceInfo

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 299 · prototype

```
void FRawInputWindows::CopyConnectedDeviceInfo(FRawWindowsDeviceEntry & RegisteredDevice,const FConnectedDeviceInfo * ConnectedDevice)
```

[Разбор связанной реализации](symbols-0319.md#sym-318301)

Комментарий исходника

```
Updates a raw device with connected device info, if null will reset data
```

<a id="sym-318369"></a>

## FRawInputWindows::FindRegisteredDeviceHandle

Plugins/Experimental/RawInput/Source/RawInput/Public/Windows/RawInputWindows.h, строка 302 · prototype

```
int32 FRawInputWindows::FindRegisteredDeviceHandle(const FRawInputRegisteredDevice & InDeviceData) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318288)

Комментарий исходника

```
Returns the handle to a registered device or INDEX_NONE if the device doesn't exist.
```

<a id="sym-318370"></a>

## URazerChromaAnimationAsset::ImportFromFile

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaAnimationAsset.cpp, строка 13 · function

```
bool URazerChromaAnimationAsset::ImportFromFile(const FString & InFileName,const uint8 * & Buffer,const uint8 * BufferEnd)
```

AST · строки 13–28

```
16 Записывает в AnimationName значение FPaths::GetCleanFilename(InFileName)
18 Вызывает RawData.Reset()
23 Объявляет — const uint64 Size = static_cast<uint64>(BufferEnd - Buffer);
24 Вызывает RawData.AddUninitialized(static_cast<int32>(Size))
25 Вызывает FMemory::Memcpy(RawData.GetData(), Buffer, Size)
27 Возвращает true
```

<a id="sym-318371"></a>

## URazerChromaAnimationAsset::IsDataValid

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaAnimationAsset.cpp, строка 30 · function

```
EDataValidationResult URazerChromaAnimationAsset::IsDataValid(FDataValidationContext & Context) const
```

AST · строки 30–47

```
32 Объявляет — EDataValidationResult Res = Super::IsDataValid(Context);
34 Если (AnimationName.IsEmpty())
36   Вызывает Context.AddError(LOCTEXT("EmptyAnimationNameError", "A valid animation name is required!"))
37   Записывает в Res значение CombineDataValidationResults(Res, EDataValidationResult::Invalid)
40 Если (RawData.IsEmpty())
42   Вызывает Context.AddError(LOCTEXT("EmptyByteBufferError", "There is no valid animation data!"))
43   Записывает в Res значение CombineDataValidationResults(Res, EDataValidationResult::Invalid)
46 Возвращает Res
```

<a id="sym-318372"></a>

## URazerChromaAnimationAsset::GetAnimationName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaAnimationAsset.cpp, строка 50 · function

```
const FString & URazerChromaAnimationAsset::GetAnimationName() const
```

Границы Ctags · строки 50–53

```
52 Возвращает AnimationName
```

<a id="sym-318373"></a>

## URazerChromaAnimationAsset::GetAnimByteBuffer

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaAnimationAsset.cpp, строка 55 · function

```
const uint8 * URazerChromaAnimationAsset::GetAnimByteBuffer() const
```

Возвращает результат RawData.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает RawData.GetData()
```

<a id="sym-318374"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDeviceLogging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogRazerChroma)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-318375"></a>

## FRazerChromaPlayAnimationFile::FRazerChromaPlayAnimationFile

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDeviceProperties.cpp, строка 9 · function

```
FRazerChromaPlayAnimationFile::FRazerChromaPlayAnimationFile()
```

AST · строки 9–11

```
10 Инициализирует — : FInputDeviceProperty(PropertyName())
11 Пустое тело функции.
```

<a id="sym-318376"></a>

## FRazerChromaPlayAnimationFile::PropertyName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDeviceProperties.cpp, строка 13 · function

```
FName FRazerChromaPlayAnimationFile::PropertyName()
```

AST · строки 13–17

```
15 Объявляет — static const FName PropName = TEXT("FRazerChromaPlayAnimationFile");
16 Возвращает PropName
```

<a id="sym-318377"></a>

## URazerChromaPlayAnimationFile::EvaluateDeviceProperty_Implementation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDeviceProperties.cpp, строка 19 · function

```
void URazerChromaPlayAnimationFile::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

AST · строки 19–24

```
21 Записывает в InternalProperty.AnimName значение AnimAsset ? AnimAsset->GetAnimationName() : TEXT("")
22 Записывает в InternalProperty.AnimationByteBuffer значение AnimAsset ? AnimAsset->GetAnimByteBuffer() : nullptr
23 Записывает в InternalProperty.bLooping значение bLooping
```

<a id="sym-318378"></a>

## URazerChromaPlayAnimationFile::GetInternalDeviceProperty

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDeviceProperties.cpp, строка 26 · function

```
FInputDeviceProperty * URazerChromaPlayAnimationFile::GetInternalDeviceProperty()
```

Применяет унарный оператор & к InternalProperty и возвращает результат.

AST · строки 26–29

```
28 Возвращает &InternalProperty
```

<a id="sym-318379"></a>

## URazerChromaDevicesDeveloperSettings::ShouldUseChromaAppInfoForInit

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesDeveloperSettings.cpp, строка 8 · function

```
const bool URazerChromaDevicesDeveloperSettings::ShouldUseChromaAppInfoForInit() const
```

AST · строки 8–11

```
10 Возвращает bUseChromaAppInfoForInit
```

<a id="sym-318380"></a>

## URazerChromaDevicesDeveloperSettings::GetRazerAppInfo

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesDeveloperSettings.cpp, строка 13 · function

```
const FRazerChromaAppInfo & URazerChromaDevicesDeveloperSettings::GetRazerAppInfo() const
```

Границы Ctags · строки 13–16

```
15 Возвращает AppInfo
```

<a id="sym-318381"></a>

## URazerChromaDevicesDeveloperSettings::IsRazerChromaEnabled

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesDeveloperSettings.cpp, строка 18 · function

```
const bool URazerChromaDevicesDeveloperSettings::IsRazerChromaEnabled() const
```

AST · строки 18–21

```
20 Возвращает bIsRazerChromaEnabled
```

<a id="sym-318382"></a>

## URazerChromaDevicesDeveloperSettings::ShouldCreateRazerInputDevice

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesDeveloperSettings.cpp, строка 23 · function

```
const bool URazerChromaDevicesDeveloperSettings::ShouldCreateRazerInputDevice() const
```

AST · строки 23–26

```
25 Возвращает bIsRazerChromaEnabled && bCreateRazerChromaInputDevice
```

<a id="sym-318383"></a>

## URazerChromaDevicesDeveloperSettings::GetIdleAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesDeveloperSettings.cpp, строка 28 · function

```
const URazerChromaAnimationAsset * URazerChromaDevicesDeveloperSettings::GetIdleAnimation() const
```

AST · строки 28–31

```
30 Возвращает IdleAnimationAsset
```

<a id="sym-318384"></a>

## URazerChromaDevicesDeveloperSettings::GetCategoryName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesDeveloperSettings.cpp, строка 33 · function

```
FName URazerChromaDevicesDeveloperSettings::GetCategoryName() const
```

AST · строки 33–39

```
36 Объявляет — static const FName SettingsCategory = TEXT("Plugins");
38 Возвращает SettingsCategory
```

<a id="sym-318385"></a>

## UE::RazerChroma::GetRazerChromaDLLName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 27 · function

```
const FString & UE::RazerChroma::GetRazerChromaDLLName()
```

Границы Ctags · строки 27–32

```
29 Объявляет — static const FString RazerChromaEditorLibDLLName = TEXT("CChromaEditorLibrary64.dll");
31 Возвращает RazerChromaEditorLibDLLName
```

<a id="sym-318386"></a>

## UE::RazerChroma::GetChromaEditorDLL

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 34 · function

```
void * UE::RazerChroma::GetChromaEditorDLL()
```

AST · строки 34–56

```
36 Объявляет — void* Res = nullptr;
38 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
40   Объявляет — const FString PluginDirectory = IPluginManager::Get().FindPlugin(TEXT("RazerChromaDevices"))->GetBaseDir();
41   Объявляет — const FString DllDirectory = FPaths::Combine(PluginDirectory, TEXT("Binaries/ThirdParty/Win64"));
42   Объявляет — const FString DllPath = FPaths::Combine(DllDirectory, GetRazerChromaDLLName());
44   Если (FPaths::FileExists(DllPath))
46     Вызывает FPlatformProcess::PushDllDirectory(*DllDirectory)
47     Записывает в Res значение FPlatformProcess::GetDllHandle(*DllPath)
48     Вызывает FPlatformProcess::PopDllDirectory(*DllDirectory)
55 Возвращает Res
```

<a id="sym-318387"></a>

## UE::RazerChroma::InitChromaSDK

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 59 · function

```
const RZRESULT UE::RazerChroma::InitChromaSDK()
```

AST · строки 59–127

```
61 Объявляет — const URazerChromaDevicesDeveloperSettings* Settings = GetDefault<URazerChromaDevicesDeveloperSettings>();
64 Если (Settings->ShouldUseChromaAppInfoForInit())
66   Если (!FRazerChromaEditorDynamicAPI::InitSDK)
68     Возвращает RZRESULT_INVALID
71   Объявляет — const FRazerChromaAppInfo& SettingsAppInfo = Settings->GetRazerAppInfo();
73   Объявляет — FRazerChromaAppInfo WhyMe = {};
75   Объявляет — ChromaSDK::APPINFOTYPE AppInfo = {};
78   Вызывает ensure(SettingsAppInfo.ApplicationTitle.Len() <= 236)
83   Ветка препроцессора — #if !UE_BUILD_SHIPPING
85     Объявляет — TStringBuilder<256> TitleBuilder;
87     Вызывает TitleBuilder.Append(SettingsAppInfo.ApplicationTitle)
88     Вызывает TitleBuilder.Append(TEXT("_"))
89     Вызывает TitleBuilder.Append(LexToString(FApp::GetBuildConfiguration()))
90     Вызывает TitleBuilder.Append(TEXT("_"))
91     Вызывает TitleBuilder.Append(LexToString(FApp::GetBuildTargetType()))
93     Вызывает FCString::Strncpy(AppInfo.Title, TitleBuilder.ToString(), 256)
95     Ветка препроцессора — #else
97       Вызывает FCString::Strncpy(AppInfo.Title, *SettingsAppInfo.ApplicationTitle, 256)
102   Вызывает FCString::Strncpy(AppInfo.Description, *SettingsAppInfo.ApplicationDescription, 1024)
104   Вызывает FCString::Strncpy(AppInfo.Author.Name, *SettingsAppInfo.AuthorName, 256)
105   Вызывает FCString::Strncpy(AppInfo.Author.Contact, *SettingsAppInfo.AuthorContact, 256)
108   Объявляет — const int32 MaxSupportedDevices = static_cast<int32>(ERazerChromaDeviceTypes::All);
110   Вызывает ensure(SettingsAppInfo.SupportedDeviceTypes <= MaxSupportedDevices && SettingsAppInfo.SupportedDeviceTypes >= 0)
112   Записывает в AppInfo.SupportedDevice значение FMath::Clamp(SettingsAppInfo.SupportedDeviceTypes, 0, MaxSupportedDevices)
114   Записывает в AppInfo.Category значение SettingsAppInfo.Category
116   Возвращает FRazerChromaEditorDynamicAPI::InitSDK(&AppInfo)
121 Если (!FRazerChromaEditorDynamicAPI::Init)
123   Возвращает RZRESULT_INVALID
126 Возвращает FRazerChromaEditorDynamicAPI::Init()
```

<a id="sym-318388"></a>

## UE::RazerChroma::__anon5b2064350102

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 133 · function

```
UE::RazerChroma::__anon5b2064350102()
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — []
134 Если (FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get())
136   Вызывает Module->ForceReinitalize()
```

<a id="sym-318389"></a>

## FRazerChromaDeviceModule::Get

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 144 · function

```
FRazerChromaDeviceModule * FRazerChromaDeviceModule::Get()
```

AST · строки 144–147

```
146 Возвращает (FRazerChromaDeviceModule*)IModularFeatures::Get().GetModularFeatureImplementation(UE::RazerChroma::FeatureName, 0)
```

<a id="sym-318390"></a>

## FRazerChromaDeviceModule::GetModularFeatureName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 149 · function

```
FName FRazerChromaDeviceModule::GetModularFeatureName()
```

AST · строки 149–152

```
151 Возвращает UE::RazerChroma::FeatureName
```

<a id="sym-318391"></a>

## FRazerChromaDeviceModule::RazerErrorToString

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 154 · function

```
const FString FRazerChromaDeviceModule::RazerErrorToString(const int64 ErrorCode)
```

AST · строки 154–190

```
156 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
157   Объявляет — const RZRESULT RazerError = static_cast<RZRESULT>(ErrorCode);
159   Объявляет — static const TMap<RZRESULT, FString> ErrorMap = { { RZRESULT_INVALID, TEXT("RZRESULT_INVALID")}, { RZRESULT_SUCCESS, TEXT("RZRESULT_SUCCESS")}, { RZRESULT_ACCESS_DENIED, TEXT("RZRESULT_ACCESS_DENIED")}, { RZRESULT_INVALID_HANDLE, TEXT("RZRESULT_INVALID_HANDLE")}, { RZRESULT_NOT_SUPPORTED, TEXT("RZRESULT_NOT_SUPPORTED")}, { RZRESULT_INVALID_PARAMETER, TEXT("RZRESULT_INVALID_PARAMETER")}, { RZRESULT_SERVICE_NOT_ACTIVE, TEXT("RZRESULT_SERVICE_NOT_ACTIVE")}, { RZRESULT_SINGLE_INSTANCE_APP, TEXT("RZRESULT_SINGLE_INSTANCE_APP")}, { RZRESULT_DEVICE_NOT_CONNECTED, TEXT("RZRESULT_DEVICE_NOT_CONNECTED")}, { RZRESULT_NOT_FOUND, TEXT("RZRESULT_NOT_FOUND")}, { RZRESULT_REQUEST_ABORTED, TEXT("RZRESULT_REQUEST_ABORTED")}, { RZRESULT_ALREADY_INITIALIZED, TEXT("RZRESULT_ALREADY_INITIALIZED")}, { RZRESULT_RESOURCE_DISABLED, TEXT("RZRESULT_RESOURCE_DISABLED")}, { RZRESULT_DEVICE_NOT_AVAILABLE, TEXT("RZRESULT_DEVICE_NOT_AVAILABLE")}, { RZRESULT_NOT_VALID_STATE, TEXT("RZRESULT_NOT_VALID_STATE")}, { RZRESULT_NO_MORE_ITEMS, TEXT("RZRESULT_NO_MORE_ITEMS")}, { RZRESULT_DLL_NOT_FOUND, TEXT("RZRESULT_DLL_NOT_FOUND")}, { RZRESULT_DLL_INVALID_SIGNATURE, TEXT("RZRESULT_DLL_INVALID_SIGNATURE")}, { static_cast<int32>(RZRESULT_FAILED), TEXT("RZRESULT_FAILED")} };
182   Если (const FString* Found = ErrorMap.Find(RazerError))
184     Возвращает *Found
188 Объявляет — static const FString UnknownError = TEXT("Unknown Error");
189 Возвращает UnknownError
```

<a id="sym-318392"></a>

## FRazerChromaDeviceModule::StartupModule

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 192 · function

```
void FRazerChromaDeviceModule::StartupModule()
```

AST · строки 192–266

```
194 Вызывает IInputDeviceModule::StartupModule()
196 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
198   Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] Razer Chroma module starting...", __func__)
200   Объявляет — const URazerChromaDevicesDeveloperSettings* Settings = GetDefault<URazerChromaDevicesDeveloperSettings>();
203   Если (!Settings->IsRazerChromaEnabled())
205     Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] URazerChromaDevicesDeveloperSettings::IsRazerChromaEnabled is false, Razer Chroma will not be available.", __func__)
206     Завершает вызов без значения
209   Записывает в RazerChromaEditorDLLHandle значение UE::RazerChroma::GetChromaEditorDLL()
210   Если (RazerChromaEditorDLLHandle == nullptr)
212     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load DLL '%ls'. Razer Chroma will not be available.", __func__, *UE::RazerChroma::GetRazerChromaDLLName())
213     Завершает вызов без значения
216   Записывает в bLoadedDynamicAPISuccessfully значение FRazerChromaEditorDynamicAPI::LoadAPI(RazerChromaEditorDLLHandle)
217   Если (!bLoadedDynamicAPISuccessfully)
219     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load the Razer Chroma Editor Dynamic Library! Razer Chroma will not be available.", __func__)
220     Завершает вызов без значения
224   Объявляет — const RZRESULT Res = UE::RazerChroma::InitChromaSDK();
227   Обновляет bLoadedDynamicAPISuccessfully операцией &= с (Res == RZRESULT_SUCCESS)
230   Если (bLoadedDynamicAPISuccessfully)
232     Вызывает IModularFeatures::Get().RegisterModularFeature(UE::RazerChroma::FeatureName, this)
233     Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] Razer Chroma module has successfully started!", __func__)
236     Если (const URazerChromaAnimationAsset* NewIdleAnimation = Settings->GetIdleAnimation())
238       Вызывает URazerChromaFunctionLibrary::SetIdleAnimation(NewIdleAnimation)
239       Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] Set default Idle Animation to %ls", __func__, *NewIdleAnimation->GetAnimationName())
245   Если (Res == RZRESULT_DLL_NOT_FOUND)
247     Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] Failed to Init Razer Chroma Editor API. The Razer Synapse client is likely not installed on this machine. Error code %d (%ls)", __func__, Res, *FRazerChromaDeviceModule::RazerErrorToString(Res))
253   Иначе
253     Если (Res != RZRESULT_SUCCESS)
255       Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to Init Razer Chroma Editor API. Error code %d (%ls)", __func__, Res, *FRazerChromaDeviceModule::RazerErrorToString(Res))
261   Ветка препроцессора — #else
263     Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] RAZER_CHROMA_SUPPORT=0    No Razer Chroma Animation functionality will be available.", __func__)
```

<a id="sym-318393"></a>

## FRazerChromaDeviceModule::ShutdownModule

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 268 · function

```
void FRazerChromaDeviceModule::ShutdownModule()
```

AST · строки 268–287

```
270 Вызывает IInputDeviceModule::ShutdownModule()
272 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
275   Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::RazerChroma::FeatureName, this)
278   Вызывает CleanupSDK()
281   Если (RazerChromaEditorDLLHandle)
283     Вызывает FPlatformProcess::FreeDllHandle(RazerChromaEditorDLLHandle)
```

<a id="sym-318394"></a>

## FRazerChromaDeviceModule::CreateInputDevice

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 289 · function

```
TSharedPtr<IInputDevice> FRazerChromaDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 289–308

```
291 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
293   Если (IsChromaAvailable() && GetDefault<URazerChromaDevicesDeveloperSettings>()->ShouldCreateRazerInputDevice())
295     Объявляет — TSharedPtr<FRazerChromaInputDevice> DevicePtr = MakeShared<FRazerChromaInputDevice>(InMessageHandler);
296     Возвращает DevicePtr
298   Иначе
300     Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] URazerChromaDevicesDeveloperSettings::ShouldCreateRazerInputDevice is false, we will not create the Razer Chroma input device. Device Properties will not work.", __func__)
307 Возвращает nullptr
```

<a id="sym-318395"></a>

## FRazerChromaDeviceModule::CleanupSDK

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 312 · function

```
void FRazerChromaDeviceModule::CleanupSDK()
```

AST · строки 312–345

```
315 Если (FRazerChromaEditorDynamicAPI::SetUseIdleAnimations)
317   Вызывает FRazerChromaEditorDynamicAPI::SetUseIdleAnimations(false)
321 Если (FRazerChromaEditorDynamicAPI::StopAllAnimations)
323   Вызывает FRazerChromaEditorDynamicAPI::StopAllAnimations()
327 Если (FRazerChromaEditorDynamicAPI::CloseAll)
329   Вызывает FRazerChromaEditorDynamicAPI::CloseAll()
333 Если (FRazerChromaEditorDynamicAPI::UnInit)
335   Вызывает FRazerChromaEditorDynamicAPI::UnInit()
341 Вызывает UE_LOGF(LogRazerChroma, Log, "[%s] Razer Chroma Editor library cleaned up.", __func__)
```

<a id="sym-318396"></a>

## FRazerChromaDeviceModule::IsChromaAvailable

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 347 · function

```
bool FRazerChromaDeviceModule::IsChromaAvailable() const
```

AST · строки 347–350

```
349 Возвращает RazerChromaEditorDLLHandle != nullptr && bLoadedDynamicAPISuccessfully
```

<a id="sym-318397"></a>

## FRazerChromaDeviceModule::ForceReinitalize

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 352 · function

```
void FRazerChromaDeviceModule::ForceReinitalize()
```

AST · строки 352–368

```
354 Если (!RazerChromaEditorDLLHandle)
356   Завершает вызов без значения
360 Вызывает CleanupSDK()
363 Объявляет — const RZRESULT Res = UE::RazerChroma::InitChromaSDK();
364 Вызывает UE_CLOGF(Res != RZRESULT_SUCCESS, LogRazerChroma, Error, "[%s] Failed to Init Razer Chroma Editor API. Error code %d", __func__, Res)
367 Обновляет bLoadedDynamicAPISuccessfully операцией &= с (Res == RZRESULT_SUCCESS)
```

<a id="sym-318398"></a>

## FRazerChromaDeviceModule::IsChromaRuntimeAvailable

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 370 · function

```
bool FRazerChromaDeviceModule::IsChromaRuntimeAvailable()
```

AST · строки 370–379

```
372 Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
373 Если (!Module)
375   Возвращает false
378 Возвращает Module->IsChromaAvailable()
```

<a id="sym-318399"></a>

## FRazerChromaDeviceModule::FindOrLoadAnimationData

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 381 · function

```
const int32 FRazerChromaDeviceModule::FindOrLoadAnimationData(const URazerChromaAnimationAsset * AnimAsset)
```

AST · строки 381–403

```
383 Если (!AnimAsset)
385   Возвращает -1
388 Объявляет — const uint8* AnimationByteBuffer = AnimAsset->GetAnimByteBuffer();
390 Если (!AnimationByteBuffer)
392   Возвращает -1
395 Объявляет — const FString AnimName = AnimAsset->GetAnimationName();
397 Если (AnimName.IsEmpty())
399   Возвращает -1
402 Возвращает FindOrLoadAnimationData(AnimName, AnimationByteBuffer)
```

<a id="sym-318400"></a>

## FRazerChromaDeviceModule::FindOrLoadAnimationData

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.cpp, строка 405 · function

```
const int32 FRazerChromaDeviceModule::FindOrLoadAnimationData(const FString & AnimName,const uint8 * AnimByteBuffer)
```

AST · строки 405–425

```
407 Если (const int32* ExistingId = LoadedAnimationIdMap.Find(AnimName))
410   Если (*ExistingId == -1)
412     Объявляет — const int32 ReloadedId = FRazerChromaEditorDynamicAPI::OpenAnimationFromMemory(AnimByteBuffer, TCHAR_TO_WCHAR(*AnimName));
413     Записывает в LoadedAnimationIdMap[AnimName] значение ReloadedId
414     Возвращает ReloadedId
418   Возвращает *ExistingId
422 Объявляет — const int32 LoadedAnimId = FRazerChromaEditorDynamicAPI::OpenAnimationFromMemory(AnimByteBuffer, TCHAR_TO_WCHAR(*AnimName));
423 Вызывает LoadedAnimationIdMap.Add(AnimName, LoadedAnimId)
424 Возвращает LoadedAnimId
```

<a id="sym-318401"></a>

## FRazerChromaDeviceModule::Get

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 17 · prototype

```
UE_API FRazerChromaDeviceModule * FRazerChromaDeviceModule::Get()
```

[Разбор связанной реализации](symbols-0319.md#sym-318389)

<a id="sym-318402"></a>

## FRazerChromaDeviceModule::GetModularFeatureName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 19 · prototype

```
UE_API FName FRazerChromaDeviceModule::GetModularFeatureName()
```

[Разбор связанной реализации](symbols-0319.md#sym-318390)

<a id="sym-318403"></a>

## FRazerChromaDeviceModule::RazerErrorToString

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 26 · prototype

```
UE_API const FString FRazerChromaDeviceModule::RazerErrorToString(const int64 ErrorCode)
```

[Разбор связанной реализации](symbols-0319.md#sym-318391)

Комментарий исходника

```
Returns a string representing the given Razer Error code

@see RzErrors.h
```

<a id="sym-318404"></a>

## FRazerChromaDeviceModule::StartupModule

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 31 · prototype

```
UE_API void FRazerChromaDeviceModule::StartupModule()
```

[Разбор связанной реализации](symbols-0319.md#sym-318392)

Комментарий исходника

```
~ Begin IInputDeviceModule interface
```

<a id="sym-318405"></a>

## FRazerChromaDeviceModule::ShutdownModule

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 32 · prototype

```
UE_API void FRazerChromaDeviceModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0319.md#sym-318393)

<a id="sym-318406"></a>

## FRazerChromaDeviceModule::CreateInputDevice

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 33 · prototype

```
UE_API TSharedPtr<IInputDevice> FRazerChromaDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318394)

<a id="sym-318407"></a>

## FRazerChromaDeviceModule::IsChromaAvailable

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 41 · prototype

```
UE_API bool FRazerChromaDeviceModule::IsChromaAvailable() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318396)

Комментарий исходника

```
Returns true if the Chroma DLL has been successfully loaded
```

<a id="sym-318408"></a>

## FRazerChromaDeviceModule::CleanupSDK

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 46 · prototype

```
UE_API void FRazerChromaDeviceModule::CleanupSDK()
```

[Разбор связанной реализации](symbols-0319.md#sym-318395)

Комментарий исходника

```
Cleans up the SDK and all currently playing animations.
```

<a id="sym-318409"></a>

## FRazerChromaDeviceModule::ForceReinitalize

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 67 · prototype

```
UE_API void FRazerChromaDeviceModule::ForceReinitalize()
```

[Разбор связанной реализации](symbols-0319.md#sym-318397)

Комментарий исходника

```
This will call the Unit and Init functions over again.
This can be useful if you need to completely reset the state of your razer devices
as if the application has been closed and re-opened again
```

<a id="sym-318410"></a>

## FRazerChromaDeviceModule::IsChromaRuntimeAvailable

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 72 · prototype

```
UE_API bool FRazerChromaDeviceModule::IsChromaRuntimeAvailable()
```

[Разбор связанной реализации](symbols-0319.md#sym-318398)

Комментарий исходника

```
Returns true if the Razer Chroma runtime is available (the DLL has been successfully loaded and all of the functions we request have been found)
```

<a id="sym-318411"></a>

## FRazerChromaDeviceModule::FindOrLoadAnimationData

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 79 · prototype

```
UE_API const int32 FRazerChromaDeviceModule::FindOrLoadAnimationData(const URazerChromaAnimationAsset * AnimAsset)
```

[Разбор связанной реализации](symbols-0319.md#sym-318399)

Комментарий исходника

```
Attempts to load the given animation property.

Returns the int ID of the animation. -1 is invalid and means it failed to load.
```

<a id="sym-318412"></a>

## FRazerChromaDeviceModule::FindOrLoadAnimationData

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDevicesModule.h, строка 86 · prototype

```
UE_API const int32 FRazerChromaDeviceModule::FindOrLoadAnimationData(const FString & AnimName,const uint8 * AnimByteBuffer)
```

[Разбор связанной реализации](symbols-0319.md#sym-318400)

Комментарий исходника

```
Attempts to load the given animation property.

Returns the int ID of the animation. -1 is invalid and means it failed to load.
```

<a id="sym-318413"></a>

## FRazerChromaEditorDynamicAPI::LoadAPI

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDynamicAPI.cpp, строка 39 · function

```
bool FRazerChromaEditorDynamicAPI::LoadAPI(void * RazerChromaEditorDLLHandle)
```

AST с фрагментами · строки 39–113

```
41 Если (!RazerChromaEditorDLLHandle)
43   Вызывает UE_LOGF(LogRazerChroma, Fatal, "[%s] Razer Chroma Editor handle is null! This device never should have been created. Fatal exit!", __func__)
44   Возвращает false
48 Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS const HMODULE RazerModule = static_cast<HMODULE>(RazerChromaEditorDLLHandle);
52 Записывает в FRazerChromaEditorDynamicAPI::Init значение reinterpret_cast<INIT>(GetProcAddress(RazerModule, "PluginInit"))
53 Записывает в FRazerChromaEditorDynamicAPI::InitSDK значение reinterpret_cast<INITSDK>(GetProcAddress(RazerModule, "PluginInitSDK"))
54 Записывает в FRazerChromaEditorDynamicAPI::UnInit значение reinterpret_cast<UNINIT>(GetProcAddress(RazerModule, "PluginUninit"))
56 Записывает в FRazerChromaEditorDynamicAPI::PlayAnimationName значение reinterpret_cast<PLAYANIMATIONNAME>(GetProcAddress(RazerModule, "PluginPlayAnimationName"))
57 Записывает в FRazerChromaEditorDynamicAPI::OpenAnimationFromMemory значение reinterpret_cast<OPENANIMATIONFROMMEMORY>(GetProcAddress(RazerModule, "PluginOpenAnimationFromMemory"))
59 Записывает в FRazerChromaEditorDynamicAPI::PlayAnimationWithId значение reinterpret_cast<PLAYANIMATION>(GetProcAddress(RazerModule, "PluginPlayAnimationLoop"))
61 Записывает в FRazerChromaEditorDynamicAPI::StopAnimation значение reinterpret_cast<STOPANIMATION>(GetProcAddress(RazerModule, "PluginStopAnimation"))
62 Записывает в FRazerChromaEditorDynamicAPI::CreateEffect значение reinterpret_cast<CREATEEFFECT>(GetProcAddress(RazerModule, "PluginCreateEffect"))
63 Записывает в FRazerChromaEditorDynamicAPI::CreateKeyboardEffect значение reinterpret_cast<CREATEKEYBOARDEFFECT>(GetProcAddress(RazerModule, "PluginCoreCreateKeyboardEffect"))
64 Записывает в FRazerChromaEditorDynamicAPI::CreateHeadsetEffect значение reinterpret_cast<CREATEHEADSETEFFECT>(GetProcAddress(RazerModule, "PluginCoreCreateHeadsetEffect"))
65 Записывает в FRazerChromaEditorDynamicAPI::CreateMousepadEffect значение reinterpret_cast<CREATEMOUSEPADEFFECT>(GetProcAddress(RazerModule, "PluginCoreCreateMousepadEffect"))
66 Записывает в FRazerChromaEditorDynamicAPI::CreateMouseEffect значение reinterpret_cast<CREATEMOUSEEFFECT>(GetProcAddress(RazerModule, "PluginCoreCreateMouseEffect"))
67 Записывает в FRazerChromaEditorDynamicAPI::CreateKeypadEffect значение reinterpret_cast<CREATEKEYPADEFFECT>(GetProcAddress(RazerModule, "PluginCoreCreateKeypadEffect"))
68 Записывает в FRazerChromaEditorDynamicAPI::CreateChromaLinkEffect значение reinterpret_cast<CREATECHROMALINKEFFECT>(GetProcAddress(RazerModule, "PluginCoreCreateChromaLinkEffect"))
69 Записывает в FRazerChromaEditorDynamicAPI::SetEffect значение reinterpret_cast<SETEFFECT>(GetProcAddress(RazerModule, "PluginCoreSetEffect"))
70 Записывает в FRazerChromaEditorDynamicAPI::DeleteEffect значение reinterpret_cast<DELETEEFFECT>(GetProcAddress(RazerModule, "PluginCoreDeleteEffect"))
71 Записывает в FRazerChromaEditorDynamicAPI::SetIdleAnimation значение reinterpret_cast<SETIDLEANIMATION>(GetProcAddress(RazerModule, "PluginSetIdleAnimation"))
72 Записывает в FRazerChromaEditorDynamicAPI::SetUseIdleAnimations значение reinterpret_cast<USEIDLEANIMATIONS>(GetProcAddress(RazerModule, "PluginUseIdleAnimations"))
73 Записывает в FRazerChromaEditorDynamicAPI::StopAllAnimations значение reinterpret_cast<STOPALLANIMATIONS>(GetProcAddress(RazerModule, "PluginStopAll"))
74 Записывает в FRazerChromaEditorDynamicAPI::CloseAll значение reinterpret_cast<CLOSEALL>(GetProcAddress(RazerModule, "PluginCloseAll"))
75 Записывает в FRazerChromaEditorDynamicAPI::PauseAnimation значение reinterpret_cast<PAUSEANIMATION>(GetProcAddress(RazerModule, "PluginPauseAnimation"))
76 Записывает в FRazerChromaEditorDynamicAPI::ResumeAnimation значение reinterpret_cast<RESUMEANIMATION>(GetProcAddress(RazerModule, "PluginResumeAnimation"))
77 Записывает в FRazerChromaEditorDynamicAPI::IsAnimationPlaying значение reinterpret_cast<ISANIMATIONPLAYING>(GetProcAddress(RazerModule, "PluginIsPlaying"))
78 Записывает в FRazerChromaEditorDynamicAPI::IsAnimationPaused значение reinterpret_cast<ISANIMATIONPAUSED>(GetProcAddress(RazerModule, "PluginIsAnimationPaused"))
79 Записывает в FRazerChromaEditorDynamicAPI::GetTotalDuration значение reinterpret_cast<GETTOTALDURATION>(GetProcAddress(RazerModule, "PluginGetTotalDuration"))
80 Записывает в FRazerChromaEditorDynamicAPI::SetEventName значение reinterpret_cast<SETEVENTNAME>(GetProcAddress(RazerModule, "PluginCoreSetEventName"))
81 Записывает в FRazerChromaEditorDynamicAPI::UseForwardChromaEvents значение reinterpret_cast<USEFORWARDCHROMAEVENTS>(GetProcAddress(RazerModule, "PluginUseForwardChromaEvents"))
83 Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS return FRazerChromaEditorDynamicAPI::Init && FRazerChromaEditorDynamicAPI::InitSDK
87 Фрагмент с неоднозначным синтаксисом — && FRazerChromaEditorDynamicAPI::UnInit && FRazerChromaEditorDynamicAPI::PlayAnimationName && FRazerChromaEditorDynamicAPI::OpenAnimationFromMemory && FRazerChromaEditorDynamicAPI::PlayAnimationWithId && FRazerChromaEditorDynamicAPI::StopAnimation && FRazerChromaEditorDynamicAPI::CreateEffect && FRazerChromaEditorDynamicAPI::CreateKeyboardEffect && FRazerChromaEditorDynamicAPI::CreateHeadsetEffect && FRazerChromaEditorDynamicAPI::CreateMousepadEffect && FRazerChromaEditorDynamicAPI::CreateMouseEffect && FRazerChromaEditorDynamicAPI::CreateKeypadEffect && FRazerChromaEditorDynamicAPI::CreateChromaLinkEffect && FRazerChromaEditorDynamicAPI::SetEffect && FRazerChromaEditorDynamicAPI::DeleteEffect && FRazerChromaEditorDynamicAPI::SetIdleAnimation && FRazerChromaEditorDynamicAPI::SetUseIdleAnimations && FRazerChromaEditorDynamicAPI::StopAllAnimations && FRazerChromaEditorDynamicAPI::CloseAll && FRazerChromaEditorDynamicAPI::PauseAnimation && FRazerChromaEditorDynamicAPI::ResumeAnimation && FRazerChromaEditorDynamicAPI::IsAnimationPlaying && FRazerChromaEditorDynamicAPI::IsAnimationPaused && FRazerChromaEditorDynamicAPI::GetTotalDuration && FRazerChromaEditorDynamicAPI::SetEventName && FRazerChromaEditorDynamicAPI::UseForwardChromaEvents
112 Операция — ;
```

<a id="sym-318414"></a>

## FRazerChromaEditorDynamicAPI::LoadAPI

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaDynamicAPI.h, строка 27 · prototype

```
bool FRazerChromaEditorDynamicAPI::LoadAPI(void * RazerChromaEditorDLLHandle)
```

[Разбор связанной реализации](symbols-0319.md#sym-318413)

Комментарий исходника

```
Loads the Razer Chroma API, returns true if successful.

This will FATAL ERROR if RazerChromaDLLHandle is null.
```

<a id="sym-318415"></a>

## UE::Razer::FColorToRazerRGB

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 18 · function

```
uint32 UE::Razer::FColorToRazerRGB(const FColor & InColor)
```

AST · строки 18–21

```
20 Возвращает ((uint32)(((uint8)(InColor.R) | ((uint32)((uint8)(InColor.G)) << 8)) | (((uint32)(uint8)(InColor.B)) << 16)))
```

<a id="sym-318416"></a>

## URazerChromaFunctionLibrary::IsChromaRuntimeAvailable

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 24 · function

```
bool URazerChromaFunctionLibrary::IsChromaRuntimeAvailable()
```

AST · строки 24–31

```
26 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
27   Возвращает FRazerChromaDeviceModule::IsChromaRuntimeAvailable()
28   Ветка препроцессора — #else
29     Возвращает false
```

<a id="sym-318417"></a>

## URazerChromaFunctionLibrary::PlayChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 33 · function

```
bool URazerChromaFunctionLibrary::PlayChromaAnimation(const URazerChromaAnimationAsset * AnimToPlay,const bool bLooping)
```

AST · строки 33–69

```
35 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
36   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
38     Возвращает false
41   Если (!AnimToPlay)
43     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid AnimToPlay!", __func__)
44     Возвращает false
47   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
48   Если (!Module)
50     Возвращает false
53   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(AnimToPlay);
54   Если (LoadedAnimId == INDEX_NONE)
56     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Chroma Animation %ls", __func__, *GetNameSafe(AnimToPlay))
57     Возвращает false
60   Объявляет — const int32 ActiveAnimId = FRazerChromaEditorDynamicAPI::PlayAnimationWithId(LoadedAnimId, bLooping);
62   Вызывает UE_CLOGF(ActiveAnimId == INDEX_NONE, LogRazerChroma, Error, "[%s] Failed to play animation!", __func__)
63   Вызывает UE_CLOGF(ActiveAnimId != INDEX_NONE, LogRazerChroma, Verbose, "[%s] Playing Razer Chroma Animation %ls (%d)", __func__, *GetNameSafe(AnimToPlay), ActiveAnimId)
65   Возвращает (ActiveAnimId != INDEX_NONE)
66   Ветка препроцессора — #else
67     Возвращает false
```

<a id="sym-318418"></a>

## URazerChromaFunctionLibrary::IsAnimationPlaying

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 71 · function

```
bool URazerChromaFunctionLibrary::IsAnimationPlaying(const URazerChromaAnimationAsset * Anim)
```

AST · строки 71–102

```
73 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
74   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
76     Возвращает false
79   Если (!Anim)
81     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid AnimToStop!", __func__)
82     Возвращает false
85   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
86   Если (!Module)
88     Возвращает false
91   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(Anim);
92   Если (LoadedAnimId == INDEX_NONE)
94     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Chroma Animation %ls", __func__, *GetNameSafe(Anim))
95     Возвращает false
98   Возвращает FRazerChromaEditorDynamicAPI::IsAnimationPlaying(LoadedAnimId)
99   Ветка препроцессора — #else
100     Возвращает false
```

<a id="sym-318419"></a>

## URazerChromaFunctionLibrary::StopChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 104 · function

```
void URazerChromaFunctionLibrary::StopChromaAnimation(const URazerChromaAnimationAsset * AnimToStop)
```

AST · строки 104–135

```
106 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
107   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
109     Завершает вызов без значения
112   Если (!AnimToStop)
114     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid AnimToStop!", __func__)
115     Завершает вызов без значения
118   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
119   Если (!Module)
121     Завершает вызов без значения
124   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(AnimToStop);
125   Если (LoadedAnimId == INDEX_NONE)
127     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Chroma Animation %ls", __func__, *GetNameSafe(AnimToStop))
128     Завершает вызов без значения
131   Вызывает FRazerChromaEditorDynamicAPI::StopAnimation(LoadedAnimId)
133   Вызывает UE_LOGF(LogRazerChroma, Verbose, "[%s] Stopping Razer Chroma Animation %ls (%d)", __func__, *GetNameSafe(AnimToStop), LoadedAnimId)
```

<a id="sym-318420"></a>

## URazerChromaFunctionLibrary::PauseChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 137 · function

```
void URazerChromaFunctionLibrary::PauseChromaAnimation(const URazerChromaAnimationAsset * AnimToPause)
```

AST · строки 137–167

```
139 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
140   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
142     Завершает вызов без значения
145   Если (!AnimToPause)
147     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid AnimToPause!", __func__)
148     Завершает вызов без значения
151   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
152   Если (!Module)
154     Завершает вызов без значения
157   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(AnimToPause);
158   Если (LoadedAnimId == INDEX_NONE)
160     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Chroma Animation %ls", __func__, *GetNameSafe(AnimToPause))
161     Завершает вызов без значения
164   Вызывает FRazerChromaEditorDynamicAPI::PauseAnimation(LoadedAnimId)
165   Вызывает UE_LOGF(LogRazerChroma, Verbose, "[%s] Pausing Razer Chroma Animation %ls (%d)", __func__, *GetNameSafe(AnimToPause), LoadedAnimId)
```

<a id="sym-318421"></a>

## URazerChromaFunctionLibrary::IsChromaAnimationPaused

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 169 · function

```
bool URazerChromaFunctionLibrary::IsChromaAnimationPaused(const URazerChromaAnimationAsset * Anim)
```

AST · строки 169–200

```
171 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
172   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
174     Возвращает false
177   Если (!Anim)
179     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid Anim!", __func__)
180     Возвращает false
183   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
184   Если (!Module)
186     Возвращает false
189   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(Anim);
190   Если (LoadedAnimId == INDEX_NONE)
192     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Chroma Animation %ls", __func__, *GetNameSafe(Anim))
193     Возвращает false
196   Возвращает FRazerChromaEditorDynamicAPI::IsAnimationPaused(LoadedAnimId)
197   Ветка препроцессора — #else
198     Возвращает false
```

<a id="sym-318422"></a>

## URazerChromaFunctionLibrary::ResumeChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 202 · function

```
void URazerChromaFunctionLibrary::ResumeChromaAnimation(const URazerChromaAnimationAsset * AnimToResume,const bool bLoop)
```

AST · строки 202–231

```
204 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
205   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
207     Завершает вызов без значения
210   Если (!AnimToResume)
212     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid AnimToResume!", __func__)
213     Завершает вызов без значения
216   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
217   Если (!Module)
219     Завершает вызов без значения
222   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(AnimToResume);
223   Если (LoadedAnimId == INDEX_NONE)
225     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Chroma Animation %ls", __func__, *GetNameSafe(AnimToResume))
226     Завершает вызов без значения
229   Вызывает FRazerChromaEditorDynamicAPI::ResumeAnimation(LoadedAnimId, bLoop)
```

<a id="sym-318423"></a>

## URazerChromaFunctionLibrary::StopAllChromaAnimations

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 233 · function

```
void URazerChromaFunctionLibrary::StopAllChromaAnimations()
```

AST · строки 233–243

```
235 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
236   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
238     Завершает вызов без значения
241   Вызывает FRazerChromaEditorDynamicAPI::StopAllAnimations()
```

<a id="sym-318424"></a>

## URazerChromaFunctionLibrary::SetIdleAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 245 · function

```
void URazerChromaFunctionLibrary::SetIdleAnimation(const URazerChromaAnimationAsset * NewIdleAnimation)
```

AST · строки 245–276

```
247 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
248   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
250     Завершает вызов без значения
253   Если (!NewIdleAnimation)
255     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid NewIdleAnimation!", __func__)
256     Завершает вызов без значения
259   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
260   Если (!Module)
262     Завершает вызов без значения
266   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(NewIdleAnimation);
268   Если (LoadedAnimId == INDEX_NONE)
270     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Idle Animation!", __func__)
271     Завершает вызов без значения
274   Вызывает FRazerChromaEditorDynamicAPI::SetIdleAnimation(LoadedAnimId)
```

<a id="sym-318425"></a>

## URazerChromaFunctionLibrary::SetUseIdleAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 278 · function

```
void URazerChromaFunctionLibrary::SetUseIdleAnimation(const bool bUseIdleAnimation)
```

AST · строки 278–288

```
280 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
281   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
283     Завершает вызов без значения
286   Вызывает FRazerChromaEditorDynamicAPI::SetUseIdleAnimations(bUseIdleAnimation)
```

<a id="sym-318426"></a>

## URazerChromaFunctionLibrary::GetTotalDuration

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 290 · function

```
float URazerChromaFunctionLibrary::GetTotalDuration(const URazerChromaAnimationAsset * Anim)
```

AST · строки 290–321

```
292 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
293   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
295     Возвращает 0
298   Если (!Anim)
300     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Invalid Anim!", __func__)
301     Возвращает 0
304   Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
305   Если (!Module)
307     Возвращает 0
310   Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(Anim);
311   Если (LoadedAnimId == INDEX_NONE)
313     Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] Failed to load Chroma Animation %ls", __func__, *GetNameSafe(Anim))
314     Возвращает 0
317   Возвращает FRazerChromaEditorDynamicAPI::GetTotalDuration(LoadedAnimId)
318   Ветка препроцессора — #else
319     Возвращает 0
```

<a id="sym-318427"></a>

## URazerChromaFunctionLibrary::SetAllDevicesStaticColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 323 · function

```
void URazerChromaFunctionLibrary::SetAllDevicesStaticColor(const FColor & ColorToSet,const ERazerChromaDeviceTypes DeviceTypes)
```

AST · строки 323–387

```
325 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
326   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
328     Завершает вызов без значения
334   Объявляет — const uint32 CurrentColor = UE::Razer::FColorToRazerRGB(ColorToSet);
336   Если (EnumHasAnyFlags(DeviceTypes, ERazerChromaDeviceTypes::Keyboards))
338     Объявляет — RZEFFECTID KBId = {};
339     Объявляет — ChromaSDK::Keyboard::STATIC_EFFECT_TYPE KBDef = {};
340     Записывает в KBDef.Color значение CurrentColor
341     Вызывает FRazerChromaEditorDynamicAPI::CreateKeyboardEffect(ChromaSDK::Keyboard::CHROMA_STATIC, &KBDef, &KBId)
342     Вызывает FRazerChromaEditorDynamicAPI::SetEffect(KBId)
345   Если (EnumHasAnyFlags(DeviceTypes, ERazerChromaDeviceTypes::Mice))
347     Объявляет — RZEFFECTID MouseId = {};
348     Объявляет — ChromaSDK::Mouse::STATIC_EFFECT_TYPE MouseDef = {};
349     Записывает в MouseDef.LEDId значение ChromaSDK::Mouse::RZLED_ALL
350     Записывает в MouseDef.Color значение CurrentColor
351     Вызывает FRazerChromaEditorDynamicAPI::CreateMouseEffect(ChromaSDK::Mouse::CHROMA_STATIC, &MouseDef, &MouseId)
352     Вызывает FRazerChromaEditorDynamicAPI::SetEffect(MouseId)
355   Если (EnumHasAnyFlags(DeviceTypes, ERazerChromaDeviceTypes::Mousepads))
357     Объявляет — RZEFFECTID MousepadId = {};
358     Объявляет — ChromaSDK::Mousepad::STATIC_EFFECT_TYPE MousepadDef = {};
359     Записывает в MousepadDef.Color значение CurrentColor
360     Вызывает FRazerChromaEditorDynamicAPI::CreateMousepadEffect(ChromaSDK::Mousepad::CHROMA_STATIC, &MousepadDef, &MousepadId)
361     Вызывает FRazerChromaEditorDynamicAPI::SetEffect(MousepadId)
364   Если (EnumHasAnyFlags(DeviceTypes, ERazerChromaDeviceTypes::Headset))
366     Объявляет — RZEFFECTID HeadsetId = {};
367     Объявляет — ChromaSDK::Headset::STATIC_EFFECT_TYPE HeadsetDef = {};
368     Записывает в HeadsetDef.Color значение CurrentColor
369     Вызывает FRazerChromaEditorDynamicAPI::CreateHeadsetEffect(ChromaSDK::Headset::CHROMA_STATIC, &HeadsetDef, &HeadsetId)
370     Вызывает FRazerChromaEditorDynamicAPI::SetEffect(HeadsetId)
373   Если (EnumHasAnyFlags(DeviceTypes, ERazerChromaDeviceTypes::ChromaLink))
375     Объявляет — RZEFFECTID ChromaLinkId = {};
376     Объявляет — ChromaSDK::ChromaLink::STATIC_EFFECT_TYPE ChromaLinkDef = {};
377     Записывает в ChromaLinkDef.Color значение CurrentColor
378     Вызывает FRazerChromaEditorDynamicAPI::CreateChromaLinkEffect(ChromaSDK::ChromaLink::CHROMA_STATIC, &ChromaLinkDef, &ChromaLinkId)
379     Вызывает FRazerChromaEditorDynamicAPI::SetEffect(ChromaLinkId)
382   Вызывает UE_LOGF(LogRazerChroma, Verbose, "[%s] Set static light color to %ls on device types %ls", __func__, *ColorToSet.ToString(), *LexToString(DeviceTypes))
```

<a id="sym-318428"></a>

## URazerChromaFunctionLibrary::SetAllDevicesStaticColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 389 · function

```
void URazerChromaFunctionLibrary::SetAllDevicesStaticColor(const FColor & ColorToSet,const int32 DeviceTypes)
```

AST · строки 389–392

```
391 Вызывает URazerChromaFunctionLibrary::SetAllDevicesStaticColor(ColorToSet, static_cast<ERazerChromaDeviceTypes>(DeviceTypes))
```

<a id="sym-318429"></a>

## URazerChromaFunctionLibrary::LexToString

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 394 · function

```
FString URazerChromaFunctionLibrary::LexToString(const ERazerChromaDeviceTypes DeviceTypes)
```

AST · строки 394–420

```
396 Объявляет — const ERazerChromaDeviceTypes EnumVal = static_cast<ERazerChromaDeviceTypes>(DeviceTypes);
398 Если (EnumVal == ERazerChromaDeviceTypes::None)
400   Возвращает TEXT("None")
402 Иначе
402   Если (EnumVal == ERazerChromaDeviceTypes::All)
404     Возвращает TEXT("All")
407 Объявляет — FString Result = TEXT("");
409 Операция — #define DEVICE_TYPE(StatusFlag, DisplayName) if( EnumHasAnyFlags(EnumVal, StatusFlag) ) Result += (FString(DisplayName) + TEXT("|"));
410 Вызывает DEVICE_TYPE(ERazerChromaDeviceTypes::Keyboards, TEXT("Keyboards"))
411 Вызывает DEVICE_TYPE(ERazerChromaDeviceTypes::Mice, TEXT("Mice"))
412 Вызывает DEVICE_TYPE(ERazerChromaDeviceTypes::Headset, TEXT("Headset"))
413 Вызывает DEVICE_TYPE(ERazerChromaDeviceTypes::Mousepads, TEXT("Mousepads"))
414 Вызывает DEVICE_TYPE(ERazerChromaDeviceTypes::Keypads, TEXT("Keypads"))
415 Вызывает DEVICE_TYPE(ERazerChromaDeviceTypes::ChromaLink, TEXT("ChromaLink"))
416 Операция — #undef DEVICE_TYPE
418 Вызывает Result.RemoveFromEnd(TEXT("|"))
419 Возвращает Result
```

<a id="sym-318430"></a>

## URazerChromaFunctionLibrary::Conv_RazerChromaDeviceTypesToString

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 422 · function

```
FString URazerChromaFunctionLibrary::Conv_RazerChromaDeviceTypesToString(const int32 DeviceTypes)
```

AST · строки 422–425

```
424 Возвращает URazerChromaFunctionLibrary::LexToString(static_cast<ERazerChromaDeviceTypes>(DeviceTypes))
```

<a id="sym-318431"></a>

## URazerChromaFunctionLibrary::SetEventName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 427 · function

```
int32 URazerChromaFunctionLibrary::SetEventName(const FString & name)
```

AST · строки 427–439

```
429 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
430   Если (!URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
432     Возвращает -1
435   Возвращает FRazerChromaEditorDynamicAPI::SetEventName(TCHAR_TO_WCHAR(*name))
436   Ветка препроцессора — #else
437     Возвращает -1
```

<a id="sym-318432"></a>

## URazerChromaFunctionLibrary::UseForwardChromaEvents

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaFunctionLibrary.cpp, строка 441 · function

```
void URazerChromaFunctionLibrary::UseForwardChromaEvents(const bool bToggle)
```

AST · строки 441–449

```
443 Ветка препроцессора — #if RAZER_CHROMA_SUPPORT
444   Если (URazerChromaFunctionLibrary::IsChromaRuntimeAvailable())
446     Вызывает FRazerChromaEditorDynamicAPI::UseForwardChromaEvents(bToggle)
```

<a id="sym-318433"></a>

## FRazerChromaInputDevice::FRazerChromaInputDevice

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 16 · function

```
FRazerChromaInputDevice::FRazerChromaInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 16–20

```
17 Инициализирует — : MessageHandler(InMessageHandler)
18 Пустое тело функции.
```

<a id="sym-318434"></a>

## FRazerChromaInputDevice::~FRazerChromaInputDevice

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 22 · function

```
FRazerChromaInputDevice::~FRazerChromaInputDevice()
```

AST · строки 22–25

```
23 Пустое тело функции.
```

<a id="sym-318435"></a>

## FRazerChromaInputDevice::Tick

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 27 · function

```
void FRazerChromaInputDevice::Tick(float DeltaTime)
```

AST · строки 27–30

```
28 Пустое тело функции.
```

<a id="sym-318436"></a>

## FRazerChromaInputDevice::SendControllerEvents

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 32 · function

```
void FRazerChromaInputDevice::SendControllerEvents()
```

AST · строки 32–35

```
33 Пустое тело функции.
```

<a id="sym-318437"></a>

## FRazerChromaInputDevice::SetMessageHandler

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 37 · function

```
void FRazerChromaInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-318438"></a>

## FRazerChromaInputDevice::Exec

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 42 · function

```
bool FRazerChromaInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–48

```
47 Возвращает false
```

<a id="sym-318439"></a>

## FRazerChromaInputDevice::SetChannelValue

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 50 · function

```
void FRazerChromaInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 50–53

```
51 Пустое тело функции.
```

<a id="sym-318440"></a>

## FRazerChromaInputDevice::SetChannelValues

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 55 · function

```
void FRazerChromaInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-318441"></a>

## FRazerChromaInputDevice::SupportsForceFeedback

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 60 · function

```
bool FRazerChromaInputDevice::SupportsForceFeedback(int32 ControllerId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–64

```
63 Возвращает false
```

<a id="sym-318442"></a>

## FRazerChromaInputDevice::SetLightColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 66 · function

```
void FRazerChromaInputDevice::SetLightColor(int32 ControllerId,FColor Color)
```

AST · строки 66–69

```
67 Пустое тело функции.
```

<a id="sym-318443"></a>

## FRazerChromaInputDevice::ResetLightColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 71 · function

```
void FRazerChromaInputDevice::ResetLightColor(int32 ControllerId)
```

AST · строки 71–74

```
72 Пустое тело функции.
```

<a id="sym-318444"></a>

## FRazerChromaInputDevice::SetDeviceProperty

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 76 · function

```
void FRazerChromaInputDevice::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

AST · строки 76–91

```
78 Если (!Property)
80   Завершает вызов без значения
83 Если (Property->Name == FInputDeviceLightColorProperty::PropertyName())
85   Вызывает HandlePropertySetLightColor(*(static_cast<const FInputDeviceLightColorProperty*>(Property)))
87 Иначе
87   Если (Property->Name == FRazerChromaPlayAnimationFile::PropertyName())
89     Вызывает HandlePlayAnimationFile(*(static_cast<const FRazerChromaPlayAnimationFile*>(Property)))
```

<a id="sym-318445"></a>

## FRazerChromaInputDevice::HandlePropertySetLightColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 93 · function

```
void FRazerChromaInputDevice::HandlePropertySetLightColor(const FInputDeviceLightColorProperty & LightProperty)
```

Передаёт управление URazerChromaFunctionLibrary::SetAllDevicesStaticColor с аргументами LightProperty.Color. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает URazerChromaFunctionLibrary::SetAllDevicesStaticColor(LightProperty.Color)
```

<a id="sym-318446"></a>

## FRazerChromaInputDevice::HandlePlayAnimationFile

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.cpp, строка 98 · function

```
void FRazerChromaInputDevice::HandlePlayAnimationFile(const FRazerChromaPlayAnimationFile & Property)
```

AST · строки 98–128

```
100 Если (Property.AnimName.IsEmpty())
102   Вызывает UE_LOGF(LogRazerChroma, Error, "[%s]Invalid animation name!", __func__)
103   Завершает вызов без значения
106 Если (!Property.AnimationByteBuffer)
108   Вызывает UE_LOGF(LogRazerChroma, Error, "[%s] There is no animation data for chroma effect %ls", __func__, *Property.AnimName)
109   Завершает вызов без значения
112 Объявляет — FRazerChromaDeviceModule* Module = FRazerChromaDeviceModule::Get();
113 Если (!Module)
115   Завершает вызов без значения
118 Объявляет — const int32 LoadedAnimId = Module->FindOrLoadAnimationData(Property.AnimName, Property.AnimationByteBuffer);
120 Если (LoadedAnimId == -1)
122   Вызывает UE_LOGF(LogRazerChroma, Warning, "[%s] Failed to load animation from memory", __func__)
123   Завершает вызов без значения
126 Объявляет — const int32 ActiveAnimId = FRazerChromaEditorDynamicAPI::PlayAnimationWithId(LoadedAnimId, Property.bLooping);
127 Вызывает UE_CLOGF(ActiveAnimId == -1, LogRazerChroma, Error, "[%s] Failed to play animation!", __func__)
```

<a id="sym-318447"></a>

## FRazerChromaInputDevice::FRazerChromaInputDevice

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 22 · prototype

```
FRazerChromaInputDevice::FRazerChromaInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318433)

<a id="sym-318448"></a>

## FRazerChromaInputDevice::Tick

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 28 · prototype

```
void FRazerChromaInputDevice::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0319.md#sym-318435)

Комментарий исходника

```
~ Begin IInputDevice interface
```

<a id="sym-318449"></a>

## FRazerChromaInputDevice::SendControllerEvents

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 29 · prototype

```
void FRazerChromaInputDevice::SendControllerEvents()
```

[Разбор связанной реализации](symbols-0319.md#sym-318436)

<a id="sym-318450"></a>

## FRazerChromaInputDevice::SetMessageHandler

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 30 · prototype

```
void FRazerChromaInputDevice::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318437)

<a id="sym-318451"></a>

## FRazerChromaInputDevice::Exec

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 31 · prototype

```
bool FRazerChromaInputDevice::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-0319.md#sym-318438)

<a id="sym-318452"></a>

## FRazerChromaInputDevice::SetChannelValue

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 32 · prototype

```
void FRazerChromaInputDevice::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

[Разбор связанной реализации](symbols-0319.md#sym-318439)

<a id="sym-318453"></a>

## FRazerChromaInputDevice::SetChannelValues

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 33 · prototype

```
void FRazerChromaInputDevice::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & values)
```

[Разбор связанной реализации](symbols-0319.md#sym-318440)

<a id="sym-318454"></a>

## FRazerChromaInputDevice::SupportsForceFeedback

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 34 · prototype

```
bool FRazerChromaInputDevice::SupportsForceFeedback(int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318441)

<a id="sym-318455"></a>

## FRazerChromaInputDevice::SetLightColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 35 · prototype

```
void FRazerChromaInputDevice::SetLightColor(int32 ControllerId,FColor Color)
```

[Разбор связанной реализации](symbols-0319.md#sym-318442)

<a id="sym-318456"></a>

## FRazerChromaInputDevice::ResetLightColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 36 · prototype

```
void FRazerChromaInputDevice::ResetLightColor(int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318443)

<a id="sym-318457"></a>

## FRazerChromaInputDevice::SetDeviceProperty

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 37 · prototype

```
void FRazerChromaInputDevice::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

[Разбор связанной реализации](symbols-0319.md#sym-318444)

<a id="sym-318458"></a>

## FRazerChromaInputDevice::HandlePropertySetLightColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 48 · prototype

```
void FRazerChromaInputDevice::HandlePropertySetLightColor(const FInputDeviceLightColorProperty & LightProperty)
```

[Разбор связанной реализации](symbols-0319.md#sym-318445)

<a id="sym-318459"></a>

## FRazerChromaInputDevice::HandlePlayAnimationFile

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Private/RazerChromaInputDevice.h, строка 50 · prototype

```
void FRazerChromaInputDevice::HandlePlayAnimationFile(const FRazerChromaPlayAnimationFile & Property)
```

[Разбор связанной реализации](symbols-0319.md#sym-318446)

<a id="sym-318460"></a>

## URazerChromaAnimationAsset::ImportFromFile

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaAnimationAsset.h, строка 32 · prototype

```
UE_API bool URazerChromaAnimationAsset::ImportFromFile(const FString & InFileName,const uint8 * & Buffer,const uint8 * BufferEnd)
```

[Разбор связанной реализации](symbols-0319.md#sym-318370)

Комментарий исходника

```
Imports the data for this razer chroma asset from the given binary file buffer.

@param InFileName	The name of the file that this is being imported from.
@param Buffer		Pointer to the byte buffer of chroma animation data
@param BufferEnd		Pointer to the end of the animation byte buffer

@return				True if successfully imported, false otherwise.
```

<a id="sym-318461"></a>

## URazerChromaAnimationAsset::GetAnimationName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaAnimationAsset.h, строка 42 · prototype

```
UE_API const FString & URazerChromaAnimationAsset::GetAnimationName() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318372)

Комментарий исходника

```
The name of this animation that Razer Chroma should consider.

This is automatically set based on the .chroma animation file when imported, but you can rename it if you desire.

@see URazerChromaAnimationAsset::AnimationName
```

<a id="sym-318462"></a>

## URazerChromaAnimationAsset::GetAnimByteBuffer

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaAnimationAsset.h, строка 49 · prototype

```
UE_API const uint8 * URazerChromaAnimationAsset::GetAnimByteBuffer() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318373)

Комментарий исходника

```
The raw byte data imported from the asset factory when reading a .chroma file.

@see URazerChromaAnimationAsset::RawData
```

<a id="sym-318463"></a>

## URazerChromaAnimationAsset::IsDataValid

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaAnimationAsset.h, строка 54 · prototype

```
UE_API EDataValidationResult URazerChromaAnimationAsset::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318371)

<a id="sym-318464"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDeviceLogging.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRazerChroma,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-318465"></a>

## FRazerChromaPlayAnimationFile::FRazerChromaPlayAnimationFile

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDeviceProperties.h, строка 17 · prototype

```
FRazerChromaPlayAnimationFile::FRazerChromaPlayAnimationFile()
```

[Разбор связанной реализации](symbols-0319.md#sym-318375)

<a id="sym-318466"></a>

## FRazerChromaPlayAnimationFile::PropertyName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDeviceProperties.h, строка 19 · prototype

```
FName FRazerChromaPlayAnimationFile::PropertyName()
```

[Разбор связанной реализации](symbols-0319.md#sym-318376)

<a id="sym-318467"></a>

## URazerChromaPlayAnimationFile::EvaluateDeviceProperty_Implementation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDeviceProperties.h, строка 39 · prototype

```
void URazerChromaPlayAnimationFile::EvaluateDeviceProperty_Implementation(const FPlatformUserId PlatformUser,const FInputDeviceId DeviceId,const float DeltaTime,const float Duration)
```

[Разбор связанной реализации](symbols-0319.md#sym-318377)

<a id="sym-318468"></a>

## URazerChromaPlayAnimationFile::GetInternalDeviceProperty

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDeviceProperties.h, строка 40 · prototype

```
FInputDeviceProperty * URazerChromaPlayAnimationFile::GetInternalDeviceProperty()
```

[Разбор связанной реализации](symbols-0319.md#sym-318378)

<a id="sym-318469"></a>

## ENUM_CLASS_FLAGS

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDevicesDeveloperSettings.h, строка 28 · prototype

```
ENUM_CLASS_FLAGS(ERazerChromaDeviceTypes)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-318470"></a>

## URazerChromaDevicesDeveloperSettings::ShouldUseChromaAppInfoForInit

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDevicesDeveloperSettings.h, строка 119 · prototype

```
UE_API const bool URazerChromaDevicesDeveloperSettings::ShouldUseChromaAppInfoForInit() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318379)

Комментарий исходника

```
If true then on module startup with should use the Razer App Info to populate
info about this application in Razer Synapse
```

<a id="sym-318471"></a>

## URazerChromaDevicesDeveloperSettings::GetRazerAppInfo

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDevicesDeveloperSettings.h, строка 126 · prototype

```
UE_API const FRazerChromaAppInfo & URazerChromaDevicesDeveloperSettings::GetRazerAppInfo() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318380)

Комментарий исходника

```
Returns the razer chroma app info

@see URazerChromaDevicesDeveloperSettings::AppInfo
```

<a id="sym-318472"></a>

## URazerChromaDevicesDeveloperSettings::IsRazerChromaEnabled

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDevicesDeveloperSettings.h, строка 133 · prototype

```
UE_API const bool URazerChromaDevicesDeveloperSettings::IsRazerChromaEnabled() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318381)

Комментарий исходника

```
If true, Razer Chroma will be enabled.

@see URazerChromaDevicesDeveloperSettings::bIsRazerChromaEnabled
```

<a id="sym-318473"></a>

## URazerChromaDevicesDeveloperSettings::ShouldCreateRazerInputDevice

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDevicesDeveloperSettings.h, строка 140 · prototype

```
UE_API const bool URazerChromaDevicesDeveloperSettings::ShouldCreateRazerInputDevice() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318382)

Комментарий исходника

```
If true, then a IInputDevice will be created for Razer Chroma. 

@see URazerChromaDevicesDeveloperSettings::bCreateRazerChromaInputDevice
```

<a id="sym-318474"></a>

## URazerChromaDevicesDeveloperSettings::GetIdleAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDevicesDeveloperSettings.h, строка 146 · prototype

```
UE_API const URazerChromaAnimationAsset * URazerChromaDevicesDeveloperSettings::GetIdleAnimation() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318383)

Комментарий исходника

```
This is the chroma animation file that should play when there are no other 
animations playing.
```

<a id="sym-318475"></a>

## URazerChromaDevicesDeveloperSettings::GetCategoryName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaDevicesDeveloperSettings.h, строка 151 · prototype

```
UE_API FName URazerChromaDevicesDeveloperSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318384)

Комментарий исходника

```
~Begin UDeveloperSettings interface
```

<a id="sym-318476"></a>

## URazerChromaFunctionLibrary::IsChromaRuntimeAvailable

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 34 · prototype

```
UE_API bool URazerChromaFunctionLibrary::IsChromaRuntimeAvailable()
```

[Разбор связанной реализации](symbols-0319.md#sym-318416)

Комментарий исходника

```
Returns true if the Razer Chroma runtime libraries are currently available.

This will be false on any machines that do not have Razer Chroma installed on them,
and thus cannot set any Razer Chroma effects.
```

<a id="sym-318477"></a>

## URazerChromaFunctionLibrary::PlayChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 47 · prototype

```
UE_API bool URazerChromaFunctionLibrary::PlayChromaAnimation(const URazerChromaAnimationAsset * AnimToPlay,const bool bLooping=false)
```

[Разбор связанной реализации](symbols-0319.md#sym-318417)

Комментарий исходника

```
Attempts to play the given Chroma animation file.

If the Chroma Runtime is not available, nothing will happen.

@param AnimToPlay		The Razer Chroma animation asset.
@param bLooping		If true, this animation will loop (start re-playing after it finishes)

@return	True if successfully played, false otherwise.
```

<a id="sym-318478"></a>

## URazerChromaFunctionLibrary::IsAnimationPlaying

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 53 · prototype

```
UE_API bool URazerChromaFunctionLibrary::IsAnimationPlaying(const URazerChromaAnimationAsset * Anim)
```

[Разбор связанной реализации](symbols-0319.md#sym-318418)

Комментарий исходника

```
Returns true if the given animation is currently playing.
```

<a id="sym-318479"></a>

## URazerChromaFunctionLibrary::StopChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 59 · prototype

```
UE_API void URazerChromaFunctionLibrary::StopChromaAnimation(const URazerChromaAnimationAsset * AnimToStop)
```

[Разбор связанной реализации](symbols-0319.md#sym-318419)

Комментарий исходника

```
Stops the given Chroma Animation if it is currently playing.
```

<a id="sym-318480"></a>

## URazerChromaFunctionLibrary::PauseChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 65 · prototype

```
UE_API void URazerChromaFunctionLibrary::PauseChromaAnimation(const URazerChromaAnimationAsset * AnimToPause)
```

[Разбор связанной реализации](symbols-0319.md#sym-318420)

Комментарий исходника

```
Pauses the given animation if it is currently playing
```

<a id="sym-318481"></a>

## URazerChromaFunctionLibrary::IsChromaAnimationPaused

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 71 · prototype

```
UE_API bool URazerChromaFunctionLibrary::IsChromaAnimationPaused(const URazerChromaAnimationAsset * Anim)
```

[Разбор связанной реализации](symbols-0319.md#sym-318421)

Комментарий исходника

```
Returns true if the given animation is currently paused.
```

<a id="sym-318482"></a>

## URazerChromaFunctionLibrary::ResumeChromaAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 80 · prototype

```
UE_API void URazerChromaFunctionLibrary::ResumeChromaAnimation(const URazerChromaAnimationAsset * AnimToResume,const bool bLoop)
```

[Разбор связанной реализации](symbols-0319.md#sym-318422)

Комментарий исходника

```
Resumes the given animation if it has been paused.

@param AnimToResume	The animation to resume.
@param bLoop			If true, this animation will loop (start re-playing after it finishes)
```

<a id="sym-318483"></a>

## URazerChromaFunctionLibrary::StopAllChromaAnimations

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 86 · prototype

```
UE_API void URazerChromaFunctionLibrary::StopAllChromaAnimations()
```

[Разбор связанной реализации](symbols-0319.md#sym-318423)

Комментарий исходника

```
Stops all currently active Chroma animations
```

<a id="sym-318484"></a>

## URazerChromaFunctionLibrary::SetIdleAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 95 · prototype

```
UE_API void URazerChromaFunctionLibrary::SetIdleAnimation(const URazerChromaAnimationAsset * NewIdleAnimation)
```

[Разбор связанной реализации](symbols-0319.md#sym-318424)

Комментарий исходника

```
Sets the idle animation for this application. This animation will play if no other animations are playing 
at the moment.

By default, the idle animation is set via the project settings, but it can be changed at runtime.
```

<a id="sym-318485"></a>

## URazerChromaFunctionLibrary::SetUseIdleAnimation

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 101 · prototype

```
UE_API void URazerChromaFunctionLibrary::SetUseIdleAnimation(const bool bUseIdleAnimation)
```

[Разбор связанной реализации](symbols-0319.md#sym-318425)

Комментарий исходника

```
Sets whether or not we should use an idle currently an animation
```

<a id="sym-318486"></a>

## URazerChromaFunctionLibrary::GetTotalDuration

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 107 · prototype

```
UE_API float URazerChromaFunctionLibrary::GetTotalDuration(const URazerChromaAnimationAsset * Anim)
```

[Разбор связанной реализации](symbols-0319.md#sym-318426)

Комментарий исходника

```
Returns the duration in seconds of the specified animation.
```

<a id="sym-318487"></a>

## URazerChromaFunctionLibrary::SetAllDevicesStaticColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 115 · prototype

```
UE_API void URazerChromaFunctionLibrary::SetAllDevicesStaticColor(const FColor & ColorToSet,const ERazerChromaDeviceTypes DeviceTypes=ERazerChromaDeviceTypes::All)
```

[Разбор связанной реализации](symbols-0319.md#sym-318427)

Комментарий исходника

```
Sets the color of every connected Razer Chroma Device to this static color

@param ColorToSet		The color to set the devices to
@param DeviceTypes		Which types of razer devices you would like to set the color on if they are available
```

<a id="sym-318488"></a>

## URazerChromaFunctionLibrary::SetAllDevicesStaticColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 124 · prototype

```
UE_API void URazerChromaFunctionLibrary::SetAllDevicesStaticColor(const FColor & ColorToSet,const int32 DeviceTypes)
```

[Разбор связанной реализации](symbols-0319.md#sym-318428)

Комментарий исходника

```
Sets the color of every connected Razer Chroma Device to this static color

@param ColorToSet		The color to set the devices to (the alpha channel is not used)
@param DeviceTypes	Which types of razer devices you would like to set the color on if they are available
```

<a id="sym-318489"></a>

## URazerChromaFunctionLibrary::LexToString

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 129 · prototype

```
UE_API FString URazerChromaFunctionLibrary::LexToString(const ERazerChromaDeviceTypes DeviceTypes)
```

[Разбор связанной реализации](symbols-0319.md#sym-318429)

Комментарий исходника

```
Converts ERazerChromaDeviceTypes enum to FString.
```

<a id="sym-318490"></a>

## URazerChromaFunctionLibrary::Conv_RazerChromaDeviceTypesToString

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 133 · prototype

```
UE_API FString URazerChromaFunctionLibrary::Conv_RazerChromaDeviceTypesToString(const int32 DeviceTypes)
```

[Разбор связанной реализации](symbols-0319.md#sym-318430)

Комментарий исходника

```
Converts a ERazerChromaDeviceTypes enum to string.
```

<a id="sym-318491"></a>

## URazerChromaFunctionLibrary::SetEventName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 142 · prototype

```
UE_API int32 URazerChromaFunctionLibrary::SetEventName(const FString & name)
```

[Разбор связанной реализации](symbols-0319.md#sym-318431)

Комментарий исходника

```
Name the Chroma event to add extras like haptics to supplement the event

@param name			Empty string will stop haptic playback
					Name specifies an identifier that adds extras to game events like haptics
```

<a id="sym-318492"></a>

## URazerChromaFunctionLibrary::UseForwardChromaEvents

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaDevices/Public/RazerChromaFunctionLibrary.h, строка 152 · prototype

```
UE_API void URazerChromaFunctionLibrary::UseForwardChromaEvents(const bool bToggle)
```

[Разбор связанной реализации](symbols-0319.md#sym-318432)

Комментарий исходника

```
On by default, `UseForwardChromaEvents` sends the animation name to `SetEventName`
automatically when `PlayAnimationName` is called.

@param bToggle		If true, PlayAnimation calls will pass the animation note to SetEventName.
					If false, PlayAnimation will not invoke SetEventName.
```

<a id="sym-318493"></a>

## FAssetTypeActions_RazerChromaPreviewAction::FAssetTypeActions_RazerChromaPreviewAction

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 15 · function

```
FAssetTypeActions_RazerChromaPreviewAction::FAssetTypeActions_RazerChromaPreviewAction(const uint32 InCategoryBit)
```

AST · строки 15–19

```
16 Инициализирует — : CategoryBit(InCategoryBit)
17 Пустое тело функции.
```

<a id="sym-318494"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetSupportedClass

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 21 · function

```
UClass * FAssetTypeActions_RazerChromaPreviewAction::GetSupportedClass() const
```

Возвращает результат URazerChromaAnimationAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает URazerChromaAnimationAsset::StaticClass()
```

<a id="sym-318495"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetActions

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 26 · function

```
void FAssetTypeActions_RazerChromaPreviewAction::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

AST · строки 26–51

```
28 Объявляет — TArray<TWeakObjectPtr<URazerChromaAnimationAsset>> Anims = GetTypedWeakObjectPtrs<URazerChromaAnimationAsset>(InObjects);
30 Вызывает Section.AddMenuEntry( "RazerChromaAnimPlayEffect", LOCTEXT("RazerChromaAnimPlayEffect", "Play"), LOCTEXT("RazerChromaAnimPlayEffectTooltip", "Plays the selected Razer Chroma Animation"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Play"), FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_RazerChromaPreviewAction::ExecutePlayAnim, Anims), FCanExecuteAction::CreateSP(this, &FAssetTypeActions_RazerChromaPreviewAction::CanExecutePlayCommand, Anims) ) )
41 Вызывает Section.AddMenuEntry( "RazerChromaAnimStopEffect", LOCTEXT("RazerChromaAnimStopEffect", "Stop"), LOCTEXT("RazerChromaAnimStopEffectTooltip", "Stops the selected Razer Chroma Animation"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop"), FUIAction( FExecuteAction::CreateSP(this, &FAssetTypeActions_RazerChromaPreviewAction::ExecuteStopAnim, Anims), FCanExecuteAction() ) )
```

<a id="sym-318496"></a>

## FAssetTypeActions_RazerChromaPreviewAction::AssetsActivatedOverride

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 53 · function

```
bool FAssetTypeActions_RazerChromaPreviewAction::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–56

```
55 Возвращает false
```

<a id="sym-318497"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 58 · function

```
FText FAssetTypeActions_RazerChromaPreviewAction::GetName() const
```

Возвращает результат LOCTEXT с аргументами "AssetTypeActions_RazerChromaPreviewAction", "Razer Chroma Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает LOCTEXT("AssetTypeActions_RazerChromaPreviewAction", "Razer Chroma Animation")
```

<a id="sym-318498"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetTypeColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 63 · function

```
FColor FAssetTypeActions_RazerChromaPreviewAction::GetTypeColor() const
```

Возвращает результат FColor с аргументами 0, 175, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–67

```
66 Возвращает FColor(0, 175, 0)
```

<a id="sym-318499"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetCategories

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 69 · function

```
uint32 FAssetTypeActions_RazerChromaPreviewAction::GetCategories()
```

AST · строки 69–72

```
71 Возвращает CategoryBit
```

<a id="sym-318500"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetAssetDescription

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 74 · function

```
FText FAssetTypeActions_RazerChromaPreviewAction::GetAssetDescription(const FAssetData & AssetData) const
```

Возвращает результат LOCTEXT с аргументами "RazerChromaAnimAsset_Desc", "Represents a Razer Chroma animation asset, which can be imported from a '.chroma' file after being created in the Razer Chroma tools suite.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает LOCTEXT("RazerChromaAnimAsset_Desc", "Represents a Razer Chroma animation asset, which can be imported from a '.chroma' file after being created in the Razer Chroma tools suite.")
```

<a id="sym-318501"></a>

## FAssetTypeActions_RazerChromaPreviewAction::ExecutePlayAnim

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 79 · function

```
void FAssetTypeActions_RazerChromaPreviewAction::ExecutePlayAnim(TArray<TWeakObjectPtr<URazerChromaAnimationAsset>> Objects)
```

AST · строки 79–88

```
81 Перебор — for (const TWeakObjectPtr<URazerChromaAnimationAsset>& EffectPtr : Objects)
83   Если (URazerChromaAnimationAsset* Effect = EffectPtr.Get())
85     Вызывает URazerChromaFunctionLibrary::PlayChromaAnimation(Effect)
```

<a id="sym-318502"></a>

## FAssetTypeActions_RazerChromaPreviewAction::ExecuteStopAnim

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 90 · function

```
void FAssetTypeActions_RazerChromaPreviewAction::ExecuteStopAnim(TArray<TWeakObjectPtr<URazerChromaAnimationAsset>> Objects)
```

AST · строки 90–101

```
92 Перебор — for (const TWeakObjectPtr<URazerChromaAnimationAsset>& EffectPtr : Objects)
94   Если (URazerChromaAnimationAsset* Effect = EffectPtr.Get())
97     Вызывает URazerChromaFunctionLibrary::StopAllChromaAnimations()
98     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-318503"></a>

## FAssetTypeActions_RazerChromaPreviewAction::CanExecutePlayCommand

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.cpp, строка 103 · function

```
bool FAssetTypeActions_RazerChromaPreviewAction::CanExecutePlayCommand(TArray<TWeakObjectPtr<URazerChromaAnimationAsset>> Objects) const
```

AST · строки 103–107

```
106 Возвращает !Objects.IsEmpty()
```

<a id="sym-318504"></a>

## FAssetTypeActions_RazerChromaPreviewAction::FAssetTypeActions_RazerChromaPreviewAction

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 16 · prototype

```
FAssetTypeActions_RazerChromaPreviewAction::FAssetTypeActions_RazerChromaPreviewAction(const uint32 InCategoryBit)
```

[Разбор связанной реализации](symbols-0319.md#sym-318493)

<a id="sym-318505"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetName

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 18 · prototype

```
FText FAssetTypeActions_RazerChromaPreviewAction::GetName() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318497)

<a id="sym-318506"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetTypeColor

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 19 · prototype

```
FColor FAssetTypeActions_RazerChromaPreviewAction::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318498)

<a id="sym-318507"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetCategories

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 20 · prototype

```
uint32 FAssetTypeActions_RazerChromaPreviewAction::GetCategories()
```

[Разбор связанной реализации](symbols-0319.md#sym-318499)

<a id="sym-318508"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetSupportedClass

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 21 · prototype

```
UClass * FAssetTypeActions_RazerChromaPreviewAction::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318494)

<a id="sym-318509"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetActions

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 22 · prototype

```
void FAssetTypeActions_RazerChromaPreviewAction::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0319.md#sym-318495)

<a id="sym-318510"></a>

## FAssetTypeActions_RazerChromaPreviewAction::AssetsActivatedOverride

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 23 · prototype

```
bool FAssetTypeActions_RazerChromaPreviewAction::AssetsActivatedOverride(const TArray<UObject * > & InObjects,EAssetTypeActivationMethod::Type ActivationType)
```

[Разбор связанной реализации](symbols-0319.md#sym-318496)

<a id="sym-318511"></a>

## FAssetTypeActions_RazerChromaPreviewAction::GetAssetDescription

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 24 · prototype

```
FText FAssetTypeActions_RazerChromaPreviewAction::GetAssetDescription(const FAssetData & AssetData) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318500)

<a id="sym-318512"></a>

## FAssetTypeActions_RazerChromaPreviewAction::ExecutePlayAnim

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 28 · prototype

```
void FAssetTypeActions_RazerChromaPreviewAction::ExecutePlayAnim(TArray<TWeakObjectPtr<URazerChromaAnimationAsset>> Objects)
```

[Разбор связанной реализации](symbols-0319.md#sym-318501)

<a id="sym-318513"></a>

## FAssetTypeActions_RazerChromaPreviewAction::ExecuteStopAnim

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 29 · prototype

```
void FAssetTypeActions_RazerChromaPreviewAction::ExecuteStopAnim(TArray<TWeakObjectPtr<URazerChromaAnimationAsset>> Objects)
```

[Разбор связанной реализации](symbols-0319.md#sym-318502)

<a id="sym-318514"></a>

## FAssetTypeActions_RazerChromaPreviewAction::CanExecutePlayCommand

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaAnimationAssetActions.h, строка 30 · prototype

```
bool FAssetTypeActions_RazerChromaPreviewAction::CanExecutePlayCommand(TArray<TWeakObjectPtr<URazerChromaAnimationAsset>> Objects) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318503)

<a id="sym-318515"></a>

## FRazerChromaDevicesSlateStyle::FRazerChromaDevicesSlateStyle

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaEditorModule.cpp, строка 17 · function

```
FRazerChromaDevicesSlateStyle::FRazerChromaDevicesSlateStyle()
```

AST · строки 17–32

```
18 Инициализирует — : FSlateStyleSet("RazerChromaDevicesEditor")
20 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
22 Объявляет — const FString PluginDirectory = IPluginManager::Get().FindPlugin(TEXT("RazerChromaDevices"))->GetBaseDir();
23 Вызывает SetContentRoot(PluginDirectory / TEXT("Content/Editor/Slate"))
24 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
27 Объявляет — const FVector2D Icon16 = FVector2D(16.0, 16.0);
28 Объявляет — const FVector2D Icon64 = FVector2D(64.0, 64.0);
30 Вызывает Set("ClassIcon.RazerChromaAnimationAsset", new IMAGE_BRUSH_SVG("Icons/ChromaAnimation_16", Icon16))
31 Вызывает Set("ClassThumbnail.RazerChromaAnimationAsset", new IMAGE_BRUSH_SVG("Icons/ChromaAnimation_64", Icon64))
```

<a id="sym-318516"></a>

## FRazerChromaEditorModule::StartupModule

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaEditorModule.cpp, строка 43 · function

```
void FRazerChromaEditorModule::StartupModule()
```

AST · строки 43–54

```
46 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
47 Объявляет — EAssetTypeCategories::Type Category = AssetTools.RegisterAdvancedAssetCategory(FName(TEXT("Razer")), NSLOCTEXT("RazerChromaAnimations", "RazerChromaAnimMenu", "Razer Chroma"));
48 Записывает в RazerChromaPreviewAction значение MakeShareable(new FAssetTypeActions_RazerChromaPreviewAction(Category))
49 Вызывает AssetTools.RegisterAssetTypeActions(RazerChromaPreviewAction.ToSharedRef())
52 Записывает в StyleSet значение MakeShared<FRazerChromaDevicesSlateStyle>()
53 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-318517"></a>

## FRazerChromaEditorModule::ShutdownModule

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaEditorModule.cpp, строка 56 · function

```
void FRazerChromaEditorModule::ShutdownModule()
```

AST · строки 56–69

```
58 Если (FModuleManager::Get().IsModuleLoaded(TEXT("AssetTools")))
60   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
61   Вызывает AssetTools.UnregisterAssetTypeActions(RazerChromaPreviewAction.ToSharedRef())
65 Если (StyleSet.IsValid())
67   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-318518"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaEditorModule.cpp, строка 72 · prototype

```
IMPLEMENT_MODULE(FRazerChromaEditorModule,RazerChromaEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-318519"></a>

## URazerChromaFactory::URazerChromaFactory

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaFactory.cpp, строка 17 · function

```
URazerChromaFactory::URazerChromaFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–24

```
18 Инициализирует — : Super(ObjectInitializer)
20 Вызывает Formats.Add(TEXT("chroma;Razer Chroma Animation"))
21 Записывает в bEditorImport значение true
23 Записывает в SupportedClass значение URazerChromaAnimationAsset::StaticClass()
```

<a id="sym-318520"></a>

## URazerChromaFactory::FactoryCanImport

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaFactory.cpp, строка 26 · function

```
bool URazerChromaFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 26–35

```
28 Объявляет — const FString Extension = FPaths::GetExtension(*Filename);
29 Если (Extension == TEXT("chroma"))
31   Возвращает true
34 Возвращает Super::FactoryCanImport(Filename)
```

<a id="sym-318521"></a>

## URazerChromaFactory::FactoryCreateBinary

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaFactory.cpp, строка 37 · function

```
UObject * URazerChromaFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

AST · строки 37–75

```
39 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, Type)
43 Объявляет — const uint64 Size = BufferEnd - Buffer;
44 Если (!IntFitsIn<int32>(Size))
46   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("File '%s' is too big (%umb), Max=%umb"), *InName.ToString(), Size >> 20, TNumericLimits<int32>::Max() >> 20)
47   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
48   Возвращает nullptr
52 Объявляет — static constexpr uint64 MinFileSize = 4;
54 Если (Size <= MinFileSize)
56   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("File '%s' is too small (%u), Min=%u"), *InName.ToString(), Size >> 20, MinFileSize)
57   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, nullptr)
58   Возвращает nullptr
63 Объявляет — URazerChromaAnimationAsset* ChromaObject = NewObject<URazerChromaAnimationAsset>(InParent, InName, Flags);
64 Объявляет — const bool bSuccessfulImport = ChromaObject->ImportFromFile(GetCurrentFilename(), Buffer, BufferEnd);
66 Если (!bSuccessfulImport)
69   Вызывает Warn->Logf(ELogVerbosity::Error, TEXT("Failed to import Razer Chroma Animation %s"), *InName.ToString())
72 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, ChromaObject)
74 Возвращает ChromaObject
```

<a id="sym-318522"></a>

## URazerChromaFactory::URazerChromaFactory

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaFactory.h, строка 17 · prototype

```
URazerChromaFactory::URazerChromaFactory(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0319.md#sym-318519)

<a id="sym-318523"></a>

## URazerChromaFactory::FactoryCanImport

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaFactory.h, строка 22 · prototype

```
bool URazerChromaFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0319.md#sym-318520)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-318524"></a>

## URazerChromaFactory::FactoryCreateBinary

Plugins/Experimental/RazerChromaDevices/Source/RazerChromaEditor/Private/RazerChromaFactory.h, строка 23 · prototype

```
UObject * URazerChromaFactory::FactoryCreateBinary(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,const TCHAR * Type,const uint8 * & Buffer,const uint8 * BufferEnd,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0319.md#sym-318521)

<a id="sym-318525"></a>

## FRemoteControlActorModifierBridgeModule::StartupModule

Plugins/Experimental/RemoteControlActorModifierBridge/Source/Private/RemoteControlActorModifierBridgeModule.cpp, строка 21 · function

```
void FRemoteControlActorModifierBridgeModule::StartupModule()
```

AST · строки 21–29

```
23 Объявляет — using namespace UE::FRemoteControlActorModifierBridge::Private;
25 Вызывает IRemoteControlUIModule::Get().RegisterPropertyResolver( ResolverName, FRCPropertyResolver::CreateRaw(this, &FRemoteControlActorModifierBridgeModule::ResolverActorModifierProperty) )
```

<a id="sym-318526"></a>

## FRemoteControlActorModifierBridgeModule::ShutdownModule

Plugins/Experimental/RemoteControlActorModifierBridge/Source/Private/RemoteControlActorModifierBridgeModule.cpp, строка 31 · function

```
void FRemoteControlActorModifierBridgeModule::ShutdownModule()
```

AST · строки 31–36

```
33 Объявляет — using namespace UE::FRemoteControlActorModifierBridge::Private;
35 Вызывает IRemoteControlUIModule::Get().UnregisterPropertyResolver(ResolverName)
```

<a id="sym-318527"></a>

## FRemoteControlActorModifierBridgeModule::ResolverActorModifierProperty

Plugins/Experimental/RemoteControlActorModifierBridge/Source/Private/RemoteControlActorModifierBridgeModule.cpp, строка 38 · function

```
bool FRemoteControlActorModifierBridgeModule::ResolverActorModifierProperty(const TSharedRef<FRemoteControlProperty> & InProperty,TArray<UObject * > & InOutBoundObjects,TSharedPtr<FPropertyPath> & OutPropertyPath)
```

AST · строки 38–105

```
40 Объявляет — const UActorModifierCoreBase* FoundModifier = nullptr;
41 Объявляет — const UPropertyAnimatorCoreBase* FoundAnimator = nullptr;
43 Цикл — for (auto It = InOutBoundObjects.CreateIterator(); It; ++It)
45   Объявляет — const UObject* BindingObject = *It;
47   Если (const UActorModifierCoreBase* Modifier = Cast<UActorModifierCoreBase>(BindingObject))
49     Вызывает It.RemoveCurrent()
51     Если (AActor* Actor = Modifier->GetModifiedActor())
53       Вызывает InOutBoundObjects.Add(Actor)
56     Если (!FoundModifier)
58       Записывает в FoundModifier значение Modifier
61   Иначе
61     Если (const UPropertyAnimatorCoreBase* Animator = Cast<UPropertyAnimatorCoreBase>(BindingObject))
63       Вызывает It.RemoveCurrent()
65       Если (AActor* Actor = Animator->GetAnimatorActor())
67         Вызывает InOutBoundObjects.Add(Actor)
70       Если (!FoundAnimator)
72         Записывает в FoundAnimator значение Animator
75       Если (!OutPropertyPath.IsValid())
77         Перебор — for (const FPropertyAnimatorCoreData& CoreData : Animator->GetLinkedProperties())
79           Если (FProperty* MemberProperty = CoreData.GetMemberProperty())
81             Если (MemberProperty->HasAnyPropertyFlags(CPF_Edit | CPF_EditConst))
83               Записывает в OutPropertyPath значение FPropertyPath::Create(MemberProperty)
84               Выходит из ближайшего цикла или switch — break;
92 Если (FoundModifier)
94   Вызывает UOperatorStackEditorSubsystem::Get()->FocusCustomizationWidget(FoundModifier, TEXT("Modifiers"))
95   Возвращает true
98 Если (FoundAnimator)
100   Вызывает UOperatorStackEditorSubsystem::Get()->FocusCustomizationWidget(FoundAnimator, TEXT("Animators"))
101   Возвращает true
104 Возвращает false
```

<a id="sym-318528"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/RemoteControlActorModifierBridge/Source/Private/RemoteControlActorModifierBridgeModule.cpp, строка 107 · prototype

```
IMPLEMENT_MODULE(FRemoteControlActorModifierBridgeModule,RemoteControlActorModifierBridge)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-318529"></a>

## FRemoteControlActorModifierBridgeModule::StartupModule

Plugins/Experimental/RemoteControlActorModifierBridge/Source/Private/RemoteControlActorModifierBridgeModule.h, строка 18 · prototype

```
void FRemoteControlActorModifierBridgeModule::StartupModule()
```

[Разбор связанной реализации](symbols-0319.md#sym-318525)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-318530"></a>

## FRemoteControlActorModifierBridgeModule::ShutdownModule

Plugins/Experimental/RemoteControlActorModifierBridge/Source/Private/RemoteControlActorModifierBridgeModule.h, строка 19 · prototype

```
void FRemoteControlActorModifierBridgeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0319.md#sym-318526)

<a id="sym-318531"></a>

## FRemoteControlActorModifierBridgeModule::ResolverActorModifierProperty

Plugins/Experimental/RemoteControlActorModifierBridge/Source/Private/RemoteControlActorModifierBridgeModule.h, строка 23 · prototype

```
bool FRemoteControlActorModifierBridgeModule::ResolverActorModifierProperty(const TSharedRef<FRemoteControlProperty> & InProperty,TArray<UObject * > & InOutBoundObjects,TSharedPtr<FPropertyPath> & OutPropertyPath)
```

[Разбор связанной реализации](symbols-0319.md#sym-318527)

<a id="sym-318532"></a>

## FRemoteControlComponentsContext::FRemoteControlComponentsContext

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 9 · function

```
FRemoteControlComponentsContext::FRemoteControlComponentsContext(UWorld * InWorld,URemoteControlPreset * InPreset)
```

AST · строки 9–13

```
10 Инициализирует — : WorldWeak(InWorld) , PresetWeak(InPreset)
12 Пустое тело функции.
```

<a id="sym-318533"></a>

## FRemoteControlComponentsContext::RegisterActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 15 · function

```
bool FRemoteControlComponentsContext::RegisterActor(AActor * InActor)
```

AST · строки 15–24

```
17 Если (CanRegisterActor(InActor))
19   Вызывает TrackedActors.Add(InActor)
20   Возвращает true
23 Возвращает false
```

<a id="sym-318534"></a>

## FRemoteControlComponentsContext::UnregisterActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 26 · function

```
bool FRemoteControlComponentsContext::UnregisterActor(AActor * InActor)
```

AST · строки 26–29

```
28 Возвращает TrackedActors.Remove(InActor) > 0
```

<a id="sym-318535"></a>

## FRemoteControlComponentsContext::IsActorRegistered

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 31 · function

```
bool FRemoteControlComponentsContext::IsActorRegistered(const AActor * InActor) const
```

AST · строки 31–34

```
33 Возвращает InActor && TrackedActors.Contains(InActor)
```

<a id="sym-318536"></a>

## FRemoteControlComponentsContext::CanRegisterActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 36 · function

```
bool FRemoteControlComponentsContext::CanRegisterActor(const AActor * InActor) const
```

AST · строки 36–56

```
38 Если (!InActor)
40   Возвращает false
43 Если (IsActorRegistered(InActor))
45   Возвращает false
48 Объявляет — const UWorld* ActorWorld = InActor->GetWorld();
49 Объявляет — const UWorld* World = GetWorld();
50 Если (!ActorWorld || ActorWorld != World)
52   Возвращает false
55 Возвращает !!InActor->FindComponentByClass<URemoteControlTrackerComponent>()
```

<a id="sym-318537"></a>

## FRemoteControlComponentsContext::IsValid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 58 · function

```
bool FRemoteControlComponentsContext::IsValid() const
```

AST · строки 58–61

```
60 Возвращает WorldWeak.IsValid() && PresetWeak.IsValid()
```

<a id="sym-318538"></a>

## FRemoteControlComponentsContext::HasTrackedActors

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 63 · function

```
bool FRemoteControlComponentsContext::HasTrackedActors() const
```

AST · строки 63–66

```
65 Возвращает !TrackedActors.IsEmpty()
```

<a id="sym-318539"></a>

## FRemoteControlComponentsContext::GetWorld

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 68 · function

```
UWorld * FRemoteControlComponentsContext::GetWorld() const
```

Возвращает результат WorldWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает WorldWeak.Get()
```

<a id="sym-318540"></a>

## FRemoteControlComponentsContext::GetPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.cpp, строка 73 · function

```
URemoteControlPreset * FRemoteControlComponentsContext::GetPreset() const
```

Возвращает результат PresetWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает PresetWeak.Get()
```

<a id="sym-318541"></a>

## FRemoteControlComponentsContext::FRemoteControlComponentsContext

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 25 · prototype

```
FRemoteControlComponentsContext::FRemoteControlComponentsContext(UWorld * InWorld,URemoteControlPreset * InPreset)
```

[Разбор связанной реализации](symbols-0319.md#sym-318532)

Комментарий исходника

```
Create a Remote Control Context by passing a World and a Preset
```

<a id="sym-318542"></a>

## FRemoteControlComponentsContext::RegisterActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 28 · prototype

```
bool FRemoteControlComponentsContext::RegisterActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0319.md#sym-318533)

Комментарий исходника

```
Adds an Actor to the list of tracked actors
```

<a id="sym-318543"></a>

## FRemoteControlComponentsContext::UnregisterActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 31 · prototype

```
bool FRemoteControlComponentsContext::UnregisterActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0319.md#sym-318534)

Комментарий исходника

```
Removes an Actor from the list of tracked actors
```

<a id="sym-318544"></a>

## FRemoteControlComponentsContext::IsActorRegistered

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 34 · prototype

```
bool FRemoteControlComponentsContext::IsActorRegistered(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318535)

Комментарий исходника

```
Checks if the specified Actor is tracked or not
```

<a id="sym-318545"></a>

## FRemoteControlComponentsContext::CanRegisterActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 37 · prototype

```
bool FRemoteControlComponentsContext::CanRegisterActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318536)

Комментарий исходника

```
An Actor can be registered if it has a Remote Control Tracker Component and its World and the World of this context coincide
```

<a id="sym-318546"></a>

## FRemoteControlComponentsContext::IsValid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 40 · prototype

```
bool FRemoteControlComponentsContext::IsValid() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318537)

Комментарий исходника

```
Context is valid if both World and Preset are valid
```

<a id="sym-318547"></a>

## FRemoteControlComponentsContext::HasTrackedActors

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 43 · prototype

```
bool FRemoteControlComponentsContext::HasTrackedActors() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318538)

Комментарий исходника

```
True if the context currently has registered tracked actors
```

<a id="sym-318548"></a>

## FRemoteControlComponentsContext::GetTrackedActors

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 46 · function

```
TArray<TWeakObjectPtr<AActor>> FRemoteControlComponentsContext::GetTrackedActors() const
```

AST · строки 46–46

```
46 Возвращает TrackedActors
```

<a id="sym-318549"></a>

## FRemoteControlComponentsContext::GetWorld

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 49 · prototype

```
UWorld * FRemoteControlComponentsContext::GetWorld() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318539)

Комментарий исходника

```
Get the World referenced by this context
```

<a id="sym-318550"></a>

## FRemoteControlComponentsContext::GetPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsContext.h, строка 52 · prototype

```
URemoteControlPreset * FRemoteControlComponentsContext::GetPreset() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318540)

Комментарий исходника

```
Get the Remote Control Preset referenced by this context
```

<a id="sym-318551"></a>

## FRemoteControlComponentsUtils::GetPresetPropertyGuid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 16 · function

```
FGuid FRemoteControlComponentsUtils::GetPresetPropertyGuid(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FProperty * InProperty)
```

AST · строки 16–37

```
18 Объявляет — const TArray<TWeakPtr<FRemoteControlProperty>>& RemoteControlExposedProperties = InPreset->GetExposedEntities<FRemoteControlProperty>();
19 Перебор — for (const TWeakPtr<FRemoteControlProperty>& RCPropertyWeak : RemoteControlExposedProperties)
21   Если (const TSharedPtr<FRemoteControlProperty>& RCProperty = RCPropertyWeak.Pin())
23     Объявляет — const bool bIsExposed = InProperty->GetFName() == RCProperty->FieldName && RCProperty->GetBindings().ContainsByPredicate([&InOwnerObject](const TWeakObjectPtr<URemoteControlBinding>& InBinding) { return InBinding.IsValid() && InBinding->Resolve() == InOwnerObject; });
29     Если (bIsExposed)
31       Возвращает RCProperty->GetId()
36 Возвращает FGuid()
```

<a id="sym-318552"></a>

## FRemoteControlComponentsUtils::GetPresetPropertyGuid::__anon025c56560102

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 25 · function

```
FRemoteControlComponentsUtils::GetPresetPropertyGuid::__anon025c56560102(const TWeakObjectPtr<URemoteControlBinding>& InBinding)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [&InOwnerObject]
26 Возвращает InBinding.IsValid() && InBinding->Resolve() == InOwnerObject
```

<a id="sym-318553"></a>

## FRemoteControlComponentsUtils::GetTrackerComponent

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 39 · function

```
URemoteControlTrackerComponent * FRemoteControlComponentsUtils::GetTrackerComponent(AActor * InActor,bool bInAddTrackerIfMissing)
```

AST · строки 39–55

```
41 Если (!InActor)
43   Возвращает nullptr
46 Если (!InActor->FindComponentByClass<URemoteControlTrackerComponent>() && bInAddTrackerIfMissing)
48   Объявляет — constexpr bool bShouldTransact = false;
49   Вызывает FRemoteControlComponentsUtils::AddTrackerComponent({InActor}, bShouldTransact)
52 Объявляет — URemoteControlTrackerComponent* TrackerComponent = InActor->GetComponentByClass<URemoteControlTrackerComponent>();
54 Возвращает TrackerComponent
```

<a id="sym-318554"></a>

## FRemoteControlComponentsUtils::GetCurrentPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 57 · function

```
URemoteControlPreset * FRemoteControlComponentsUtils::GetCurrentPreset(const UObject * InObject)
```

AST · строки 57–65

```
59 Если (const URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
61   Возвращает RemoteControlComponentsSubsystem->GetRegisteredPreset(InObject)
64 Возвращает nullptr
```

<a id="sym-318555"></a>

## FRemoteControlComponentsUtils::GetCurrentPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 67 · function

```
URemoteControlPreset * FRemoteControlComponentsUtils::GetCurrentPreset(const UWorld * InWorld)
```

AST · строки 67–75

```
69 Если (const URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
71   Возвращает RemoteControlComponentsSubsystem->GetRegisteredPreset(InWorld)
74 Возвращает nullptr
```

<a id="sym-318556"></a>

## FRemoteControlComponentsUtils::AddTrackerComponent

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 77 · function

```
void FRemoteControlComponentsUtils::AddTrackerComponent(const TSet<TWeakObjectPtr<AActor>> & InActors,bool bInShouldTransact)
```

AST · строки 77–127

```
79 Ветка препроцессора — #if WITH_EDITOR
80   Объявляет — TSharedPtr<FScopedTransaction> AddTrackerTransaction;
81   Если (bInShouldTransact)
83     Записывает в AddTrackerTransaction значение MakeShared<FScopedTransaction>(LOCTEXT("AddTrackerComponents", "Add Tracker Component(s)"))
87 Перебор — for (TWeakObjectPtr<AActor> ActorWeak : InActors)
89   Если (ActorWeak.IsValid())
91     Если (AActor* Actor = ActorWeak.Get())
93       Если (Actor->FindComponentByClass<URemoteControlTrackerComponent>())
95         Переходит к следующей итерации — continue;
97       Ветка препроцессора — #if WITH_EDITOR
98         Вызывает Actor->Modify()
101       Объявляет — URemoteControlTrackerComponent* TrackerComponent = NewObject<URemoteControlTrackerComponent>(Actor , URemoteControlTrackerComponent::StaticClass() , MakeUniqueObjectName(Actor, URemoteControlTrackerComponent::StaticClass(), TEXT("RemoteControlTrackerComponent")) , RF_Transactional);
106       Вызывает Actor->AddInstanceComponent(TrackerComponent)
107       Вызывает TrackerComponent->RegisterComponent()
108       Ветка препроцессора — #if WITH_EDITOR
109         Вызывает Actor->RerunConstructionScripts()
112       Если (URemoteControlComponentsSubsystem* ControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
114         Ветка препроцессора — #if WITH_EDITOR
115           Вызывает ControlComponentsSubsystem->Modify()
117         Вызывает ControlComponentsSubsystem->OnTrackedActorRegistered().Broadcast(Actor)
120       Вызывает FRemoteControlComponentsUtils::RefreshTrackedProperties(Actor)
124 Ветка препроцессора — #if WITH_EDITOR
125   Вызывает AddTrackerTransaction.Reset()
```

<a id="sym-318557"></a>

## FRemoteControlComponentsUtils::RemoveTrackerComponent

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 129 · function

```
void FRemoteControlComponentsUtils::RemoveTrackerComponent(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 129–172

```
131 Ветка препроцессора — #if WITH_EDITOR
132   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveTrackerComponents", "Remove Tracker Component(s)"));
135 Перебор — for (const TWeakObjectPtr<AActor>& ActorWeak : InActors)
137   Если (ActorWeak.IsValid())
139     Если (AActor* Actor = ActorWeak.Get())
141       Если (URemoteControlTrackerComponent* TrackerComponent = Actor->FindComponentByClass<URemoteControlTrackerComponent>())
143         Ветка препроцессора — #if WITH_EDITOR
144           Вызывает Actor->Modify()
145           Вызывает TrackerComponent->Modify()
147           Если (URemoteControlPreset* Preset = FRemoteControlComponentsUtils::GetCurrentPreset(Actor))
149             Вызывает Preset->Modify()
153         Вызывает TrackerComponent->UnexposeAllProperties()
154         Вызывает Actor->RemoveInstanceComponent(TrackerComponent)
155         Вызывает TrackerComponent->DestroyComponent()
157         Ветка препроцессора — #if WITH_EDITOR
158           Вызывает Actor->RerunConstructionScripts()
161         Если (URemoteControlComponentsSubsystem* ControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
163           Ветка препроцессора — #if WITH_EDITOR
164             Вызывает ControlComponentsSubsystem->Modify()
166           Вызывает ControlComponentsSubsystem->OnTrackedActorUnregistered().Broadcast(Actor)
```

<a id="sym-318558"></a>

## FRemoteControlComponentsUtils::UnexposeAllProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 174 · function

```
void FRemoteControlComponentsUtils::UnexposeAllProperties(AActor * InActor)
```

AST · строки 174–195

```
176 Если (!InActor)
178   Завершает вызов без значения
181 Если (URemoteControlTrackerComponent* TrackerComponent = FRemoteControlComponentsUtils::GetTrackerComponent(InActor))
183   Ветка препроцессора — #if WITH_EDITOR
184     Объявляет — FScopedTransaction Transaction(LOCTEXT("UnexposeAllProperties", "Unexpose all properties"));
185     Вызывает InActor->Modify()
187     Если (URemoteControlPreset* Preset = FRemoteControlComponentsUtils::GetCurrentPreset(InActor))
189       Вызывает Preset->Modify()
193   Вызывает TrackerComponent->UnexposeAllProperties()
```

<a id="sym-318559"></a>

## FRemoteControlComponentsUtils::ExposeProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 197 · function

```
TWeakPtr<FRemoteControlProperty> FRemoteControlComponentsUtils::ExposeProperty(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

AST · строки 197–216

```
199 Если (!InPreset)
201   Возвращает nullptr
204 Объявляет — FRemoteControlPresetExposeArgs Args;
205 Записывает в Args.Label значение FString()
206 Записывает в Args.GroupId значение FGuid()
208 Объявляет — const FGuid& PropertyGuid = FRemoteControlComponentsUtils::GetPropertyGuid(InOwnerObject, InPathInfo);
210 Если (!InPreset->IsExposed(PropertyGuid))
212   Возвращает InPreset->ExposeProperty(InOwnerObject, InPathInfo, Args)
215 Возвращает nullptr
```

<a id="sym-318560"></a>

## FRemoteControlComponentsUtils::UnexposeProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 218 · function

```
void FRemoteControlComponentsUtils::UnexposeProperty(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

AST · строки 218–237

```
220 Если (!InPreset)
222   Завершает вызов без значения
225 Объявляет — FRCFieldPathInfo FieldPathInfoLocal = InPathInfo;
226 Вызывает FieldPathInfoLocal.Resolve(InOwnerObject)
228 Если (const FProperty* Property = FieldPathInfoLocal.GetResolvedData().Field)
230   Объявляет — const FGuid PropertyGuid = FRemoteControlComponentsUtils::GetPresetPropertyGuid(InPreset, InOwnerObject, Property);
232   Если (InPreset->IsExposed(PropertyGuid))
234     Вызывает InPreset->Unexpose(PropertyGuid)
```

<a id="sym-318561"></a>

## FRemoteControlComponentsUtils::GetExposedProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 239 · function

```
TWeakPtr<FRemoteControlProperty> FRemoteControlComponentsUtils::GetExposedProperty(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

AST · строки 239–257

```
241 Если (!InPreset)
243   Возвращает nullptr
246 Объявляет — FRCFieldPathInfo FieldPathInfoLocal = InPathInfo;
247 Вызывает FieldPathInfoLocal.Resolve(InOwnerObject)
249 Если (const FProperty* Property = FieldPathInfoLocal.GetResolvedData().Field)
251   Объявляет — const FGuid PropertyGuid = FRemoteControlComponentsUtils::GetPresetPropertyGuid(InPreset, InOwnerObject, Property);
253   Возвращает InPreset->GetExposedEntity<FRemoteControlProperty>(PropertyGuid)
256 Возвращает nullptr
```

<a id="sym-318562"></a>

## FRemoteControlComponentsUtils::GetExposedPropertyId

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 259 · function

```
FName FRemoteControlComponentsUtils::GetExposedPropertyId(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

AST · строки 259–273

```
261 Если (!InPreset)
263   Возвращает NAME_None
266 Объявляет — const TWeakPtr<FRemoteControlProperty> RCPropertyWeak = FRemoteControlComponentsUtils::GetExposedProperty(InPreset, InOwnerObject, InPathInfo);
267 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = RCPropertyWeak.Pin())
269   Возвращает RCProperty->PropertyId
272 Возвращает NAME_None
```

<a id="sym-318563"></a>

## FRemoteControlComponentsUtils::SetExposedPropertyId

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 275 · function

```
void FRemoteControlComponentsUtils::SetExposedPropertyId(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo,const FName & InPropertyId)
```

AST · строки 275–291

```
277 Если (!InPreset)
279   Завершает вызов без значения
282 Объявляет — const TWeakPtr<FRemoteControlProperty> RCPropertyWeak = FRemoteControlComponentsUtils::GetExposedProperty(InPreset, InOwnerObject, InPathInfo);
283 Если (const TSharedPtr<FRemoteControlProperty> RCProperty = RCPropertyWeak.Pin())
285   Записывает в RCProperty->PropertyId значение InPropertyId
286   Если (const TObjectPtr<URemoteControlPropertyIdRegistry>& PropertyRegistry = InPreset->GetPropertyIdRegistry())
288     Вызывает PropertyRegistry->UpdateIdentifiedField(RCProperty.ToSharedRef())
```

<a id="sym-318564"></a>

## FRemoteControlComponentsUtils::RefreshTrackedProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 293 · function

```
void FRemoteControlComponentsUtils::RefreshTrackedProperties(AActor * InActor)
```

AST · строки 293–333

```
295 Если (!InActor)
297   Завершает вызов без значения
300 Объявляет — constexpr bool bAddTrackerIfMissing = true;
301 Объявляет — URemoteControlTrackerComponent* TrackerComponent = GetTrackerComponent(InActor, bAddTrackerIfMissing);
303 Если (!TrackerComponent)
305   Завершает вызов без значения
308 Если (URemoteControlPreset* Preset = GetCurrentPreset(InActor))
310   Объявляет — const TArray<TWeakPtr<FRemoteControlProperty>>& RemoteControlExposedProperties = Preset->GetExposedEntities<FRemoteControlProperty>();
311   Перебор — for (const TWeakPtr<FRemoteControlProperty>& RCPropertyWeak : RemoteControlExposedProperties)
313     Если (const TSharedPtr<FRemoteControlProperty>& RCProperty = RCPropertyWeak.Pin())
315       Объявляет — UObject* BoundObject = RCProperty->GetBoundObject();
316       Если (!BoundObject)
318         Переходит к следующей итерации — continue;
321       Если (InActor == BoundObject->GetTypedOuter<AActor>())
323         Объявляет — const FRCFieldPathInfo& FieldPathInfo = RCProperty->FieldPathInfo;
325         Если (!TrackerComponent->IsTrackingProperty(FieldPathInfo, BoundObject))
327           Вызывает TrackerComponent->AddTrackedProperty(FieldPathInfo, BoundObject)
```

<a id="sym-318565"></a>

## FRemoteControlComponentsUtils::GetPropertyGuid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 335 · function

```
FGuid FRemoteControlComponentsUtils::GetPropertyGuid(TConstArrayView<UObject * > InOuterObjects,const FProperty * InProperty)
```

AST · строки 335–351

```
337 Если (InOuterObjects.IsEmpty())
339   Возвращает FGuid()
342 Если (UObject* OwnerObject = InOuterObjects[0])
344   Если (URemoteControlPreset* Preset = FRemoteControlComponentsUtils::GetCurrentPreset(OwnerObject))
346     Возвращает FRemoteControlComponentsUtils::GetPresetPropertyGuid(Preset, OwnerObject, InProperty)
350 Возвращает FGuid()
```

<a id="sym-318566"></a>

## FRemoteControlComponentsUtils::GetPropertyGuid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlComponentsUtils.cpp, строка 353 · function

```
FGuid FRemoteControlComponentsUtils::GetPropertyGuid(UObject * InOwnerObject,const FRCFieldPathInfo & InFieldPathInfo)
```

AST · строки 353–364

```
355 Объявляет — FRCFieldPathInfo FieldPathInfoLocal = InFieldPathInfo;
356 Вызывает FieldPathInfoLocal.Resolve(InOwnerObject)
358 Если (const FProperty* Property = FieldPathInfoLocal.GetResolvedData().Field)
360   Возвращает GetPropertyGuid({InOwnerObject}, Property)
363 Возвращает FGuid()
```

<a id="sym-318567"></a>

## URemoteControlTrackerComponent::GetCurrentPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 12 · function

```
URemoteControlPreset * URemoteControlTrackerComponent::GetCurrentPreset() const
```

AST · строки 12–26

```
14 Если (const URemoteControlComponentsSubsystem* RemoteControlPresetComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
16   Если (const UWorld* World = GetTypedOuter<UWorld>())
18     Если (URemoteControlPreset* Preset = RemoteControlPresetComponentsSubsystem->GetRegisteredPreset(World))
20       Возвращает Preset
25 Возвращает nullptr
```

<a id="sym-318568"></a>

## URemoteControlTrackerComponent::HasTrackedProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 28 · function

```
bool URemoteControlTrackerComponent::HasTrackedProperties() const
```

AST · строки 28–31

```
30 Возвращает !TrackedProperties.IsEmpty()
```

<a id="sym-318569"></a>

## URemoteControlTrackerComponent::AddTrackedProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 33 · function

```
void URemoteControlTrackerComponent::AddTrackedProperty(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject)
```

AST · строки 33–39

```
35 Если (!IsTrackingProperty(InFieldPathInfo, InOwnerObject))
37   Вызывает TrackedProperties.Add(FRemoteControlTrackerProperty(InFieldPathInfo, InOwnerObject))
```

<a id="sym-318570"></a>

## URemoteControlTrackerComponent::RemoveTrackedProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 41 · function

```
void URemoteControlTrackerComponent::RemoveTrackedProperty(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject)
```

AST · строки 41–48

```
43 Объявляет — const int32 Index = GetTrackedPropertyIndex(InFieldPathInfo, InOwnerObject);
44 Если (Index != INDEX_NONE)
46   Вызывает TrackedProperties.RemoveAt(Index)
```

<a id="sym-318571"></a>

## URemoteControlTrackerComponent::ExposeAllProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 50 · function

```
void URemoteControlTrackerComponent::ExposeAllProperties()
```

AST · строки 50–59

```
52 Если (URemoteControlPreset* Preset = GetCurrentPreset())
54   Перебор — for (FRemoteControlTrackerProperty& TrackedProperty : TrackedProperties)
56     Вызывает TrackedProperty.Expose(Preset)
```

<a id="sym-318572"></a>

## URemoteControlTrackerComponent::UnexposeAllProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 61 · function

```
void URemoteControlTrackerComponent::UnexposeAllProperties()
```

AST · строки 61–71

```
63 Объявляет — TArray<FRemoteControlTrackerProperty> PropertiesToRemove = MoveTemp(TrackedProperties);
65 Перебор — for (FRemoteControlTrackerProperty& TrackedProperty : PropertiesToRemove)
67   Вызывает TrackedProperty.Unexpose()
70 Вызывает UnregisterPropertyIdChangeDelegate()
```

<a id="sym-318573"></a>

## URemoteControlTrackerComponent::RefreshAllPropertyIds

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 73 · function

```
void URemoteControlTrackerComponent::RefreshAllPropertyIds()
```

AST · строки 73–79

```
75 Перебор — for (FRemoteControlTrackerProperty& TrackedProperty : TrackedProperties)
77   Вызывает TrackedProperty.ReadPropertyIdFromPreset()
```

<a id="sym-318574"></a>

## URemoteControlTrackerComponent::WriteAllPropertyIdsToPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 81 · function

```
void URemoteControlTrackerComponent::WriteAllPropertyIdsToPreset()
```

AST · строки 81–89

```
83 Вызывает UnregisterPropertyIdChangeDelegate()
84 Перебор — for (FRemoteControlTrackerProperty& TrackedProperty : TrackedProperties)
86   Вызывает TrackedProperty.WritePropertyIdToPreset()
88 Вызывает RegisterPropertyIdChangeDelegate()
```

<a id="sym-318575"></a>

## URemoteControlTrackerComponent::IsTrackingProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 91 · function

```
bool URemoteControlTrackerComponent::IsTrackingProperty(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject) const
```

AST · строки 91–95

```
93 Объявляет — const int32 Index = GetTrackedPropertyIndex(InFieldPathInfo, InOwnerObject);
94 Возвращает Index != INDEX_NONE
```

<a id="sym-318576"></a>

## URemoteControlTrackerComponent::GetTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 97 · function

```
AActor * URemoteControlTrackerComponent::GetTrackedActor() const
```

AST · строки 97–105

```
99 Если (AActor* OuterActor = GetOwner())
101   Возвращает OuterActor
104 Возвращает nullptr
```

<a id="sym-318577"></a>

## URemoteControlTrackerComponent::OnComponentCreated

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 107 · function

```
void URemoteControlTrackerComponent::OnComponentCreated()
```

AST · строки 107–118

```
109 Вызывает Super::OnComponentCreated()
111 Если (AActor* TrackedActor = GetTrackedActor())
113   Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
115     Вызывает RemoteControlComponentsSubsystem->RegisterTrackedActor(TrackedActor)
```

<a id="sym-318578"></a>

## URemoteControlTrackerComponent::OnComponentDestroyed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 120 · function

```
void URemoteControlTrackerComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

AST · строки 120–133

```
122 Вызывает Super::OnComponentDestroyed(bInDestroyingHierarchy)
124 Вызывает UnexposeAllProperties()
126 Если (AActor* TrackedActor = GetTrackedActor())
128   Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
130     Вызывает RemoteControlComponentsSubsystem->UnregisterTrackedActor(TrackedActor)
```

<a id="sym-318579"></a>

## URemoteControlTrackerComponent::PostInitProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 135 · function

```
void URemoteControlTrackerComponent::PostInitProperties()
```

AST · строки 135–141

```
137 Вызывает Super::PostInitProperties()
139 Вызывает RegisterTrackedActor()
140 Вызывает RegisterPropertyIdChangeDelegate()
```

<a id="sym-318580"></a>

## URemoteControlTrackerComponent::PostDuplicate

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 143 · function

```
void URemoteControlTrackerComponent::PostDuplicate(bool bInDuplicateForPIE)
```

AST · строки 143–151

```
145 Вызывает Super::PostDuplicate(bInDuplicateForPIE)
147 Если (!bInDuplicateForPIE)
149   Вызывает OnTrackerDuplicated()
```

<a id="sym-318581"></a>

## URemoteControlTrackerComponent::PostEditImport

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 153 · function

```
void URemoteControlTrackerComponent::PostEditImport()
```

AST · строки 153–158

```
155 Вызывает Super::PostEditImport()
157 Вызывает OnTrackerDuplicated()
```

<a id="sym-318582"></a>

## URemoteControlTrackerComponent::PostLoad

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 160 · function

```
void URemoteControlTrackerComponent::PostLoad()
```

AST · строки 160–164

```
162 Вызывает Super::PostLoad()
163 Вызывает RegisterPropertyIdChangeDelegate()
```

<a id="sym-318583"></a>

## URemoteControlTrackerComponent::PreSave

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 166 · function

```
void URemoteControlTrackerComponent::PreSave(FObjectPreSaveContext InSaveContext)
```

AST · строки 166–171

```
168 Вызывает Super::PreSave(InSaveContext)
170 Вызывает CleanupProperties()
```

<a id="sym-318584"></a>

## URemoteControlTrackerComponent::PostTransacted

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 174 · function

```
void URemoteControlTrackerComponent::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 174–189

```
176 Вызывает Super::PostTransacted(InTransactionEvent)
178 Если (InTransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
180   Вызывает CleanupProperties()
181   Вызывает RefreshTracker()
184   Если (URemoteControlPreset* Preset = GetCurrentPreset())
186     Вызывает Preset->RebindUnboundEntities()
```

<a id="sym-318585"></a>

## URemoteControlTrackerComponent::RegisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 192 · function

```
void URemoteControlTrackerComponent::RegisterTrackedActor() const
```

AST · строки 192–201

```
194 Если (AActor* OuterActor = GetTrackedActor())
196   Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
198     Вызывает RemoteControlComponentsSubsystem->RegisterTrackedActor(OuterActor)
```

<a id="sym-318586"></a>

## URemoteControlTrackerComponent::UnregisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 203 · function

```
void URemoteControlTrackerComponent::UnregisterTrackedActor() const
```

AST · строки 203–212

```
205 Если (AActor* OuterActor = GetTrackedActor())
207   Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = URemoteControlComponentsSubsystem::Get())
209     Вызывает RemoteControlComponentsSubsystem->UnregisterTrackedActor(OuterActor)
```

<a id="sym-318587"></a>

## URemoteControlTrackerComponent::OnTrackerDuplicated

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 214 · function

```
void URemoteControlTrackerComponent::OnTrackerDuplicated()
```

AST · строки 214–228

```
216 Вызывает CleanupProperties()
220 Если (!FRCPresetGuidRenewGuard::IsAllowingPresetGuidRenewal())
222   Завершает вызов без значения
225 Вызывает RefreshTracker()
226 Вызывает WriteAllPropertyIdsToPreset()
227 Вызывает RegisterPropertyIdChangeDelegate()
```

<a id="sym-318588"></a>

## URemoteControlTrackerComponent::RefreshTracker

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 230 · function

```
void URemoteControlTrackerComponent::RefreshTracker()
```

AST · строки 230–234

```
232 Вызывает RegisterTrackedActor()
233 Вызывает RefreshExposedProperties()
```

<a id="sym-318589"></a>

## URemoteControlTrackerComponent::RefreshExposedProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 236 · function

```
void URemoteControlTrackerComponent::RefreshExposedProperties()
```

AST · строки 236–240

```
238 Вызывает MarkPropertiesForRefresh()
239 Вызывает ExposeAllProperties()
```

<a id="sym-318590"></a>

## URemoteControlTrackerComponent::MarkPropertiesForRefresh

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 242 · function

```
void URemoteControlTrackerComponent::MarkPropertiesForRefresh()
```

AST · строки 242–248

```
244 Перебор — for (FRemoteControlTrackerProperty& TrackedProperty : TrackedProperties)
246   Вызывает TrackedProperty.MarkUnexposed()
```

<a id="sym-318591"></a>

## URemoteControlTrackerComponent::CleanupProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 250 · function

```
void URemoteControlTrackerComponent::CleanupProperties()
```

AST · строки 250–261

```
252 Цикл — for (TArray<FRemoteControlTrackerProperty>::TIterator PropertyIt = TrackedProperties.CreateIterator(); PropertyIt; ++PropertyIt)
254   Объявляет — FRemoteControlTrackerProperty TrackedProperty(*PropertyIt);
256   Если (!TrackedProperty.IsValid())
258     Вызывает PropertyIt.RemoveCurrent()
```

<a id="sym-318592"></a>

## URemoteControlTrackerComponent::RegisterPropertyIdChangeDelegate

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 263 · function

```
void URemoteControlTrackerComponent::RegisterPropertyIdChangeDelegate()
```

AST · строки 263–273

```
265 Если (const URemoteControlPreset* Preset = GetCurrentPreset())
267   Если (const TObjectPtr<URemoteControlPropertyIdRegistry>& PropertyRegistry = Preset->GetPropertyIdRegistry())
269     Вызывает PropertyRegistry->OnPropertyIdUpdated().RemoveAll(this)
270     Вызывает PropertyRegistry->OnPropertyIdUpdated().AddUObject(this, &URemoteControlTrackerComponent::OnPropertyIdUpdated)
```

<a id="sym-318593"></a>

## URemoteControlTrackerComponent::UnregisterPropertyIdChangeDelegate

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 275 · function

```
void URemoteControlTrackerComponent::UnregisterPropertyIdChangeDelegate() const
```

AST · строки 275–284

```
277 Если (const URemoteControlPreset* Preset = GetCurrentPreset())
279   Если (const TObjectPtr<URemoteControlPropertyIdRegistry>& PropertyRegistry = Preset->GetPropertyIdRegistry())
281     Вызывает PropertyRegistry->OnPropertyIdUpdated().RemoveAll(this)
```

<a id="sym-318594"></a>

## URemoteControlTrackerComponent::OnPropertyIdUpdated

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 286 · function

```
void URemoteControlTrackerComponent::OnPropertyIdUpdated()
```

Передаёт управление RefreshAllPropertyIds без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 286–289

```
288 Вызывает RefreshAllPropertyIds()
```

<a id="sym-318595"></a>

## URemoteControlTrackerComponent::GetTrackedPropertyIndex

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 291 · function

```
int32 URemoteControlTrackerComponent::GetTrackedPropertyIndex(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject) const
```

AST · строки 291–297

```
293 Возвращает TrackedProperties.IndexOfByPredicate([InFieldPathInfo, InOwnerObject](const FRemoteControlTrackerProperty& TrackerProperty) { return TrackerProperty.MatchesParameters(InFieldPathInfo, InOwnerObject); })
```

<a id="sym-318596"></a>

## URemoteControlTrackerComponent::GetTrackedPropertyIndex::__anon9d4a5d3e0102

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerComponent.cpp, строка 294 · function

```
URemoteControlTrackerComponent::GetTrackedPropertyIndex::__anon9d4a5d3e0102(const FRemoteControlTrackerProperty& TrackerProperty)
```

Лямбда AST · строки 294–296

```
293 Захват лямбды — [InFieldPathInfo, InOwnerObject]
295 Возвращает TrackerProperty.MatchesParameters(InFieldPathInfo, InOwnerObject)
```

<a id="sym-318597"></a>

## FRemoteControlTrackerProperty::FRemoteControlTrackerProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 8 · function

```
FRemoteControlTrackerProperty::FRemoteControlTrackerProperty()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-318598"></a>

## FRemoteControlTrackerProperty::FRemoteControlTrackerProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 12 · function

```
FRemoteControlTrackerProperty::FRemoteControlTrackerProperty(const FRCFieldPathInfo & InFieldPathInfo,const TObjectPtr<UObject> & InOwnerObject,bool bInIsExposed)
```

AST · строки 12–19

```
13 Инициализирует — : FieldPathInfo(InFieldPathInfo) , OwnerObject(InOwnerObject) , bIsExposed(bInIsExposed)
17 Вызывает Resolve()
18 Вызывает ReadPropertyIdFromPreset()
```

<a id="sym-318599"></a>

## FRemoteControlTrackerProperty::MatchesParameters

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 21 · function

```
bool FRemoteControlTrackerProperty::MatchesParameters(const FRCFieldPathInfo & InFieldPathInfo,const TObjectPtr<UObject> & InOwnerObject) const
```

AST · строки 21–25

```
23 Возвращает FieldPathInfo == InFieldPathInfo && OwnerObject == InOwnerObject
```

<a id="sym-318600"></a>

## FRemoteControlTrackerProperty::GetPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 27 · function

```
URemoteControlPreset * FRemoteControlTrackerProperty::GetPreset() const
```

AST · строки 27–30

```
29 Возвращает FRemoteControlComponentsUtils::GetCurrentPreset(OwnerObject.Get())
```

<a id="sym-318601"></a>

## FRemoteControlTrackerProperty::IsExposedTo

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 32 · function

```
bool FRemoteControlTrackerProperty::IsExposedTo(const URemoteControlPreset * InPreset) const
```

AST · строки 32–43

```
34 Если (const URemoteControlPreset* CurrentPreset = GetPreset())
36   Если (CurrentPreset == InPreset)
38     Возвращает IsExposed()
42 Возвращает false
```

<a id="sym-318602"></a>

## FRemoteControlTrackerProperty::Resolve

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 45 · function

```
void FRemoteControlTrackerProperty::Resolve() const
```

AST · строки 45–51

```
47 Если (OwnerObject.IsValid())
49   Вызывает const_cast<FRemoteControlTrackerProperty*>(this)->FieldPathInfo.Resolve(OwnerObject.Get())
```

<a id="sym-318603"></a>

## FRemoteControlTrackerProperty::MarkUnexposed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 53 · function

```
void FRemoteControlTrackerProperty::MarkUnexposed()
```

Выполняет присваивание bIsExposed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в bIsExposed значение false
```

<a id="sym-318604"></a>

## FRemoteControlTrackerProperty::IsValid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 58 · function

```
bool FRemoteControlTrackerProperty::IsValid() const
```

Возвращает результат OwnerObject.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает OwnerObject.IsValid()
```

<a id="sym-318605"></a>

## FRemoteControlTrackerProperty::operator ==

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 63 · function

```
bool FRemoteControlTrackerProperty::operator ==(const FRemoteControlTrackerProperty & Other) const
```

AST · строки 63–66

```
65 Возвращает FieldPathInfo == Other.FieldPathInfo && OwnerObject == Other.OwnerObject
```

<a id="sym-318606"></a>

## FRemoteControlTrackerProperty::operator !=

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 68 · function

```
bool FRemoteControlTrackerProperty::operator !=(const FRemoteControlTrackerProperty & Other) const
```

AST · строки 68–71

```
70 Возвращает !(*this == Other)
```

<a id="sym-318607"></a>

## FRemoteControlTrackerProperty::Expose

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 73 · function

```
void FRemoteControlTrackerProperty::Expose(URemoteControlPreset * InRemoteControlPreset)
```

AST · строки 73–89

```
75 Если (IsExposedTo(InRemoteControlPreset))
78   Завершает вызов без значения
81 Если (!InRemoteControlPreset || !IsValid())
83   Завершает вызов без значения
86 Вызывает FRemoteControlComponentsUtils::ExposeProperty(InRemoteControlPreset, OwnerObject.Get(), FieldPathInfo)
87 Записывает в CurrentPresetWeak значение MakeWeakObjectPtr<URemoteControlPreset>(InRemoteControlPreset)
88 Записывает в bIsExposed значение true
```

<a id="sym-318608"></a>

## FRemoteControlTrackerProperty::Unexpose

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 91 · function

```
void FRemoteControlTrackerProperty::Unexpose()
```

AST · строки 91–109

```
93 Если (!IsExposed())
95   Завершает вызов без значения
98 Если (!IsValid())
100   Завершает вызов без значения
103 Если (URemoteControlPreset* Preset = GetPreset())
105   Вызывает FRemoteControlComponentsUtils::UnexposeProperty(Preset, OwnerObject.Get(), FieldPathInfo)
108 Записывает в bIsExposed значение false
```

<a id="sym-318609"></a>

## FRemoteControlTrackerProperty::ReadPropertyIdFromPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 111 · function

```
void FRemoteControlTrackerProperty::ReadPropertyIdFromPreset()
```

AST · строки 111–126

```
113 Если (!IsValid())
115   Завершает вызов без значения
118 Если (URemoteControlPreset* Preset = GetPreset())
120   Объявляет — const FName& Id = FRemoteControlComponentsUtils::GetExposedPropertyId(Preset, OwnerObject.Get(), FieldPathInfo);
121   Если (PropertyId != Id)
123     Записывает в PropertyId значение Id
```

<a id="sym-318610"></a>

## FRemoteControlTrackerProperty::WritePropertyIdToPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 128 · function

```
void FRemoteControlTrackerProperty::WritePropertyIdToPreset() const
```

AST · строки 128–139

```
130 Если (!IsExposed() || !IsValid())
132   Завершает вызов без значения
135 Если (URemoteControlPreset* Preset = GetPreset())
137   Вызывает FRemoteControlComponentsUtils::SetExposedPropertyId(Preset, OwnerObject.Get(), FieldPathInfo, PropertyId)
```

<a id="sym-318611"></a>

## GetTypeHash

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/RemoteControlTrackerProperty.cpp, строка 141 · function

```
uint32 GetTypeHash(const FRemoteControlTrackerProperty & InBroadcastControlId)
```

AST · строки 141–144

```
143 Возвращает HashCombineFast(InBroadcastControlId.FieldPathInfo.PathHash, GetTypeHash(InBroadcastControlId.OwnerObject))
```

<a id="sym-318612"></a>

## URemoteControlComponentsSubsystem::Get

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 18 · function

```
URemoteControlComponentsSubsystem * URemoteControlComponentsSubsystem::Get()
```

AST · строки 18–28

```
20 Если (GEngine)
22   Если (URemoteControlComponentsSubsystem* RemoteControlComponentsSubsystem = GEngine->GetEngineSubsystem<URemoteControlComponentsSubsystem>())
24     Возвращает RemoteControlComponentsSubsystem
27 Возвращает nullptr
```

<a id="sym-318613"></a>

## URemoteControlComponentsSubsystem::Initialize

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 30 · function

```
void URemoteControlComponentsSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

AST · строки 30–43

```
32 Вызывает Super::Initialize(InCollection)
34 Ветка препроцессора — #if WITH_EDITOR
35   Вызывает FWorldDelegates::OnCurrentLevelChanged.AddUObject(this, &URemoteControlComponentsSubsystem::OnLevelChanged)
36   Вызывает FWorldDelegates::OnWorldCleanup.AddUObject(this, &URemoteControlComponentsSubsystem::OnWorldCleanup)
38   Если (GEngine)
40     Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &URemoteControlComponentsSubsystem::OnLevelActorDeleted)
```

<a id="sym-318614"></a>

## URemoteControlComponentsSubsystem::Deinitialize

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 45 · function

```
void URemoteControlComponentsSubsystem::Deinitialize()
```

AST · строки 45–58

```
47 Вызывает Super::Deinitialize()
49 Ветка препроцессора — #if WITH_EDITOR
50   Вызывает FWorldDelegates::OnCurrentLevelChanged.RemoveAll(this)
51   Вызывает FWorldDelegates::OnWorldCleanup.RemoveAll(this)
53   Если (GEngine)
55     Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
```

<a id="sym-318615"></a>

## URemoteControlComponentsSubsystem::OnLevelChanged

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 60 · function

```
void URemoteControlComponentsSubsystem::OnLevelChanged(ULevel * InNewLevel,ULevel * InOldLevel,UWorld * InWorld)
```

Передаёт управление ClearData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает ClearData()
```

<a id="sym-318616"></a>

## URemoteControlComponentsSubsystem::OnWorldCleanup

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 65 · function

```
void URemoteControlComponentsSubsystem::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

Передаёт управление ClearData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает ClearData()
```

<a id="sym-318617"></a>

## URemoteControlComponentsSubsystem::ClearData

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 70 · function

```
void URemoteControlComponentsSubsystem::ClearData()
```

AST · строки 70–74

```
72 Вызывает TrackedActorsContextMap.Empty()
73 Вызывает ActorsPendingRegister.Empty()
```

<a id="sym-318618"></a>

## URemoteControlComponentsSubsystem::CacheActorsToBeTracked

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 76 · function

```
void URemoteControlComponentsSubsystem::CacheActorsToBeTracked(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 76–90

```
78 Если (InActors.IsEmpty())
80   Завершает вызов без значения
83 Перебор — for (TWeakObjectPtr<AActor> Actor: InActors)
85   Если (Actor.IsValid())
87     Вызывает ActorsPendingRegister.AddUnique(Actor.Get())
```

<a id="sym-318619"></a>

## URemoteControlComponentsSubsystem::RegisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 92 · function

```
void URemoteControlComponentsSubsystem::RegisterTrackedActor(AActor * InActor)
```

AST · строки 92–121

```
94 Если (!InActor || IsActorTracked(InActor))
96   Завершает вызов без значения
99 Объявляет — bool bRegistered = false;
100 Если (const UWorld* ActorWorld = InActor->GetWorld())
102   Если (const TSharedPtr<FRemoteControlComponentsContext>& TrackingContext = GetTrackedActorContext(ActorWorld))
104     Если (TrackingContext->IsValid())
106       Записывает в bRegistered значение TrackingContext->RegisterActor(InActor)
111 Если (bRegistered)
113   Вызывает OnTrackedActorRegisteredDelegate.Broadcast(InActor)
115 Иначе
119   Вызывает CacheActorsToBeTracked({InActor})
```

<a id="sym-318620"></a>

## URemoteControlComponentsSubsystem::UnregisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 123 · function

```
void URemoteControlComponentsSubsystem::UnregisterTrackedActor(AActor * InActor)
```

AST · строки 123–140

```
125 Если (InActor)
127   Если (const UWorld* ActorWorld = InActor->GetWorld())
129     Если (const TSharedPtr<FRemoteControlComponentsContext>& TrackingContext = GetTrackedActorContext(ActorWorld))
131       Если (TrackingContext->UnregisterActor(InActor))
133         Вызывает OnTrackedActorUnregisteredDelegate.Broadcast(InActor)
138   Вызывает ActorsPendingRegister.Remove(InActor)
```

<a id="sym-318621"></a>

## URemoteControlComponentsSubsystem::RegisterPendingActors

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 142 · function

```
void URemoteControlComponentsSubsystem::RegisterPendingActors(const UWorld * InWorld)
```

AST · строки 142–163

```
144 Объявляет — TArray<TWeakObjectPtr<AActor>> RegisteredActors;
145 Перебор — for (const TWeakObjectPtr<AActor>& PendingActor : ActorsPendingRegister)
147   Если (!PendingActor.IsValid())
149     Переходит к следующей итерации — continue;
152   Если (PendingActor->GetWorld() == InWorld)
154     Вызывает RegisterTrackedActor(PendingActor.Get())
155     Вызывает RegisteredActors.AddUnique(PendingActor)
159 Перебор — for (const TWeakObjectPtr<AActor>& PendingActor : RegisteredActors)
161   Вызывает ActorsPendingRegister.Remove(PendingActor)
```

<a id="sym-318622"></a>

## URemoteControlComponentsSubsystem::RegisterPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 165 · function

```
void URemoteControlComponentsSubsystem::RegisterPreset(URemoteControlPreset * InRemoteControlPreset)
```

AST · строки 165–186

```
167 Если (!InRemoteControlPreset)
169   Завершает вызов без значения
172 Если (UWorld* PresetWorld = InRemoteControlPreset->GetTypedOuter<UWorld>())
174   Объявляет — const FObjectKey WorldKey(PresetWorld);
175   Если (!TrackedActorsContextMap.Contains(WorldKey))
177     Вызывает TrackedActorsContextMap.Add(WorldKey, MakeShared<FRemoteControlComponentsContext>(PresetWorld, InRemoteControlPreset))
181   Вызывает RegisterPendingActors(PresetWorld)
183   Вызывает InRemoteControlPreset->OnEntityExposed().AddUObject(this, &URemoteControlComponentsSubsystem::OnEntityExposed)
184   Вызывает InRemoteControlPreset->OnEntityUnexposed().AddUObject(this, &URemoteControlComponentsSubsystem::OnEntityUnexposed)
```

<a id="sym-318623"></a>

## URemoteControlComponentsSubsystem::UnregisterPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 188 · function

```
void URemoteControlComponentsSubsystem::UnregisterPreset(URemoteControlPreset * InRemoteControlPreset)
```

AST · строки 188–206

```
190 Если (!InRemoteControlPreset)
192   Завершает вызов без значения
195 Если (const UWorld* PresetWorld = InRemoteControlPreset->GetTypedOuter<UWorld>())
197   Объявляет — const FObjectKey WorldKey(PresetWorld);
198   Если (TrackedActorsContextMap.Contains(WorldKey))
200     Вызывает TrackedActorsContextMap.Remove(WorldKey)
204 Вызывает InRemoteControlPreset->OnEntityExposed().RemoveAll(this)
205 Вызывает InRemoteControlPreset->OnEntityUnexposed().RemoveAll(this)
```

<a id="sym-318624"></a>

## URemoteControlComponentsSubsystem::GetRegisteredPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 208 · function

```
URemoteControlPreset * URemoteControlComponentsSubsystem::GetRegisteredPreset(const UWorld * InWorld) const
```

AST · строки 208–222

```
210 Если (InWorld)
212   Если (const TSharedPtr<FRemoteControlComponentsContext>& TrackingContext = GetTrackedActorContext(InWorld))
214     Если (URemoteControlPreset* RegisteredPreset = TrackingContext->GetPreset())
216       Возвращает RegisteredPreset
221 Возвращает nullptr
```

<a id="sym-318625"></a>

## URemoteControlComponentsSubsystem::GetRegisteredPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 224 · function

```
URemoteControlPreset * URemoteControlComponentsSubsystem::GetRegisteredPreset(const UObject * InObject) const
```

AST · строки 224–237

```
226 Если (!InObject)
228   Возвращает nullptr
231 Если (const UWorld* World = InObject->GetTypedOuter<UWorld>())
233   Возвращает GetRegisteredPreset(World)
236 Возвращает nullptr
```

<a id="sym-318626"></a>

## URemoteControlComponentsSubsystem::IsActorTracked

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 239 · function

```
bool URemoteControlComponentsSubsystem::IsActorTracked(const AActor * InActor) const
```

AST · строки 239–255

```
241 Если (!InActor)
243   Возвращает false
246 Если (const UWorld* ActorWorld = InActor->GetWorld())
248   Если (const TSharedPtr<FRemoteControlComponentsContext>& TrackingContext = GetTrackedActorContext(ActorWorld))
250     Возвращает TrackingContext->IsActorRegistered(InActor)
254 Возвращает false
```

<a id="sym-318627"></a>

## URemoteControlComponentsSubsystem::IsPresetRegistered

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 257 · function

```
bool URemoteControlComponentsSubsystem::IsPresetRegistered(const URemoteControlPreset * InPreset) const
```

AST · строки 257–273

```
259 Если (!InPreset)
261   Возвращает false
264 Если (const UWorld* PresetWorld = InPreset->GetTypedOuter<UWorld>())
266   Если (const URemoteControlPreset* RegisteredPreset = GetRegisteredPreset(PresetWorld))
268     Возвращает RegisteredPreset == InPreset
272 Возвращает false
```

<a id="sym-318628"></a>

## URemoteControlComponentsSubsystem::OnEntityExposed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 275 · function

```
void URemoteControlComponentsSubsystem::OnEntityExposed(URemoteControlPreset * InRemoteControlPreset,const FGuid & InGuid)
```

AST · строки 275–300

```
277 Если (InRemoteControlPreset && InGuid.IsValid())
279   Если (const TSharedPtr<FRemoteControlProperty>& RCProperty = InRemoteControlPreset->GetExposedEntity<FRemoteControlProperty>(InGuid).Pin())
281     Если (RCProperty.IsValid())
283       Объявляет — constexpr bool bCleanDuplicates = true;
284       Объявляет — const FRCFieldPathInfo PathInfo(RCProperty->FieldPathInfo.ToString(), bCleanDuplicates);
286       Если (UObject* OwnerObject = RCProperty->GetBoundObject())
288         Если (AActor* OwnerActor = OwnerObject->GetTypedOuter<AActor>())
290           Объявляет — constexpr bool bAddTrackerIfMissing = true;
291           Если (URemoteControlTrackerComponent* TrackerComponent = FRemoteControlComponentsUtils::GetTrackerComponent(OwnerActor, bAddTrackerIfMissing))
293             Вызывает TrackerComponent->AddTrackedProperty(PathInfo, OwnerObject)
```

<a id="sym-318629"></a>

## URemoteControlComponentsSubsystem::OnEntityUnexposed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 302 · function

```
void URemoteControlComponentsSubsystem::OnEntityUnexposed(URemoteControlPreset * InRemoteControlPreset,const FGuid & InGuid)
```

AST · строки 302–334

```
304 Если (!InRemoteControlPreset || !InGuid.IsValid())
306   Завершает вызов без значения
309 Объявляет — const TSharedPtr<FRemoteControlProperty>& RCProperty = InRemoteControlPreset->GetExposedEntity<FRemoteControlProperty>(InGuid).Pin();
310 Если (!RCProperty.IsValid())
312   Завершает вызов без значения
315 Объявляет — UObject* OwnerObject = RCProperty->GetBoundObject();
316 Если (!OwnerObject)
318   Завершает вызов без значения
321 Если (AActor* OwnerActor = OwnerObject->GetTypedOuter<AActor>())
324   Если (URemoteControlTrackerComponent* TrackerComponent = FRemoteControlComponentsUtils::GetTrackerComponent(OwnerActor))
326     Если (IsRegisteredTrackedActor(OwnerActor))
328       Объявляет — constexpr bool bCleanDuplicates = true;
329       Объявляет — const FRCFieldPathInfo PathInfo(RCProperty->FieldPathInfo.ToString(), bCleanDuplicates);
330       Вызывает TrackerComponent->RemoveTrackedProperty(PathInfo, OwnerObject)
```

<a id="sym-318630"></a>

## URemoteControlComponentsSubsystem::OnLevelActorDeleted

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 336 · function

```
void URemoteControlComponentsSubsystem::OnLevelActorDeleted(AActor * InActor)
```

AST · строки 336–345

```
338 Если (!InActor)
340   Завершает вызов без значения
343 Вызывает UnregisterTrackedActor(InActor)
344 Вызывает FRemoteControlComponentsUtils::UnexposeAllProperties(InActor)
```

<a id="sym-318631"></a>

## URemoteControlComponentsSubsystem::IsRegisteredActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 347 · function

```
bool URemoteControlComponentsSubsystem::IsRegisteredActor(const AActor * InActor) const
```

Возвращает результат IsRegisteredTrackedActor с аргументами InActor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает IsRegisteredTrackedActor(InActor)
```

<a id="sym-318632"></a>

## URemoteControlComponentsSubsystem::IsRegisteredTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 352 · function

```
bool URemoteControlComponentsSubsystem::IsRegisteredTrackedActor(const AActor * InActor) const
```

AST · строки 352–363

```
354 Если (const UWorld* ActorWorld = InActor->GetWorld())
356   Если (const TSharedPtr<FRemoteControlComponentsContext>& TrackingContext = GetTrackedActorContext(ActorWorld))
358     Возвращает TrackingContext->IsActorRegistered(InActor)
362 Возвращает false
```

<a id="sym-318633"></a>

## URemoteControlComponentsSubsystem::GetTrackedActorContext

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Private/Subsystems/RemoteControlComponentsSubsystem.cpp, строка 365 · function

```
TSharedPtr<FRemoteControlComponentsContext> URemoteControlComponentsSubsystem::GetTrackedActorContext(const UWorld * InWorld) const
```

AST · строки 365–377

```
367 Если (InWorld)
369   Объявляет — const FObjectKey WorldKey(InWorld);
370   Если (const TSharedPtr<FRemoteControlComponentsContext>* TrackingContextPtr = TrackedActorsContextMap.Find(WorldKey))
372     Возвращает *TrackingContextPtr
376 Возвращает {}
```

<a id="sym-318634"></a>

## FRemoteControlComponentsUtils::AddTrackerComponent

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 23 · prototype

```
void FRemoteControlComponentsUtils::AddTrackerComponent(const TSet<TWeakObjectPtr<AActor>> & InActors,bool bInShouldTransact=true)
```

[Разбор связанной реализации](symbols-0319.md#sym-318556)

Комментарий исходника

```
Add a RemoteControlTrackerComponent to the specified Actors
```

<a id="sym-318635"></a>

## FRemoteControlComponentsUtils::RemoveTrackerComponent

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 26 · prototype

```
void FRemoteControlComponentsUtils::RemoveTrackerComponent(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0319.md#sym-318557)

Комментарий исходника

```
Removes the RemoteControlTrackerComponent from the specified Actors
```

<a id="sym-318636"></a>

## FRemoteControlComponentsUtils::UnexposeAllProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 32 · prototype

```
void FRemoteControlComponentsUtils::UnexposeAllProperties(AActor * InActor)
```

[Разбор связанной реализации](symbols-0319.md#sym-318558)

Комментарий исходника

```
Unexpose all Tracked Properties of the specified Actor.
It will also stop tracking all unexposed properties.
```

<a id="sym-318637"></a>

## FRemoteControlComponentsUtils::GetTrackerComponent

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 40 · prototype

```
URemoteControlTrackerComponent * FRemoteControlComponentsUtils::GetTrackerComponent(AActor * InActor,bool bInAddTrackerIfMissing=false)
```

[Разбор связанной реализации](symbols-0319.md#sym-318553)

Комментарий исходника

```
Gets the tracker component for the specified Actor. Tracker can be optionally added if missing.
@param InActor: the Actor for which we want to retrieve the Tracker Component. Object 
@param bInAddTrackerIfMissing: if true, function will add a tracker component when one is missing
@return The found or created tracker.
```

<a id="sym-318638"></a>

## FRemoteControlComponentsUtils::GetCurrentPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 43 · prototype

```
URemoteControlPreset * FRemoteControlComponentsUtils::GetCurrentPreset(const UObject * InObject)
```

[Разбор связанной реализации](symbols-0319.md#sym-318554)

Комментарий исходника

```
Gets the Remote Control Preset currently handling the specified Object
```

<a id="sym-318639"></a>

## FRemoteControlComponentsUtils::GetCurrentPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 46 · prototype

```
URemoteControlPreset * FRemoteControlComponentsUtils::GetCurrentPreset(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0319.md#sym-318555)

Комментарий исходника

```
Gets the Remote Control Preset currently handling the specified World
```

<a id="sym-318640"></a>

## FRemoteControlComponentsUtils::RefreshTrackedProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 49 · prototype

```
void FRemoteControlComponentsUtils::RefreshTrackedProperties(AActor * InActor)
```

[Разбор связанной реализации](symbols-0319.md#sym-318564)

Комментарий исходника

```
Call this function on any Actor to ensure its exposed RC properties are actually tracked
```

<a id="sym-318641"></a>

## FRemoteControlComponentsUtils::ExposeProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 59 · prototype

```
TWeakPtr<FRemoteControlProperty> FRemoteControlComponentsUtils::ExposeProperty(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

[Разбор связанной реализации](symbols-0319.md#sym-318559)

Комментарий исходника

```
Expose a Property to the specified Preset
@param InPreset the Preset where the property should be exposed
@param InOwnerObject the object owning the property
@param InPathInfo Field Path Info for the desire property
@return The exposed property
```

<a id="sym-318642"></a>

## FRemoteControlComponentsUtils::UnexposeProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 67 · prototype

```
void FRemoteControlComponentsUtils::UnexposeProperty(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

[Разбор связанной реализации](symbols-0319.md#sym-318560)

Комментарий исходника

```
Unexpose a Property in the specified Preset
@param InPreset the Preset where the property is currently exposed
@param InOwnerObject the object owning the property
@param InPathInfo Field Path Info for the desire property
```

<a id="sym-318643"></a>

## FRemoteControlComponentsUtils::GetExposedProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 69 · prototype

```
TWeakPtr<FRemoteControlProperty> FRemoteControlComponentsUtils::GetExposedProperty(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

[Разбор связанной реализации](symbols-0319.md#sym-318561)

<a id="sym-318644"></a>

## FRemoteControlComponentsUtils::GetExposedPropertyId

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 77 · prototype

```
FName FRemoteControlComponentsUtils::GetExposedPropertyId(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo)
```

[Разбор связанной реализации](symbols-0319.md#sym-318562)

Комментарий исходника

```
Returns the field identifier for the exposed property described by the provided arguments.
@param InPreset the Preset where the property is currently exposed
@param InOwnerObject the object owning the property
@param InPathInfo Field Path Info for the desire property
```

<a id="sym-318645"></a>

## FRemoteControlComponentsUtils::SetExposedPropertyId

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 86 · prototype

```
void FRemoteControlComponentsUtils::SetExposedPropertyId(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FRCFieldPathInfo & InPathInfo,const FName & InPropertyId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318563)

Комментарий исходника

```
Sets the field identifier for the exposed property described by the provided arguments.
@param InPreset the Preset where the property is currently exposed
@param InOwnerObject the object owning the property
@param InPathInfo Field Path Info for the desire property
@param InPropertyId The new Property Id value to be set
```

<a id="sym-318646"></a>

## FRemoteControlComponentsUtils::GetPropertyGuid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 88 · prototype

```
FGuid FRemoteControlComponentsUtils::GetPropertyGuid(TConstArrayView<UObject * > InOuterObjects,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0319.md#sym-318565)

<a id="sym-318647"></a>

## FRemoteControlComponentsUtils::GetPropertyGuid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 89 · prototype

```
FGuid FRemoteControlComponentsUtils::GetPropertyGuid(UObject * InOwnerObject,const FRCFieldPathInfo & InFieldPathInfo)
```

[Разбор связанной реализации](symbols-0319.md#sym-318566)

<a id="sym-318648"></a>

## FRemoteControlComponentsUtils::GetPresetPropertyGuid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlComponentsUtils.h, строка 98 · prototype

```
FGuid FRemoteControlComponentsUtils::GetPresetPropertyGuid(URemoteControlPreset * InPreset,UObject * InOwnerObject,const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0319.md#sym-318551)

Комментарий исходника

```
Returns the ID of a property, if exposed in a Preset for the specified Owner Object
@param InPreset The Preset containing the exposed Property
@param InOwnerObject The Object owning the bound property
@param InProperty The property to look for
@return the ID of the property
```

<a id="sym-318649"></a>

## URemoteControlTrackerComponent::GetCurrentPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 25 · prototype

```
URemoteControlPreset * URemoteControlTrackerComponent::GetCurrentPreset() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318567)

Комментарий исходника

```
Gets the Current Preset this Tracker Component points to
```

<a id="sym-318650"></a>

## URemoteControlTrackerComponent::HasTrackedProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 28 · prototype

```
bool URemoteControlTrackerComponent::HasTrackedProperties() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318568)

Комментарий исходника

```
returns true if Tracker Component has at least one tracked/exposed property
```

<a id="sym-318651"></a>

## URemoteControlTrackerComponent::AddTrackedProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 31 · prototype

```
void URemoteControlTrackerComponent::AddTrackedProperty(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject)
```

[Разбор связанной реализации](symbols-0319.md#sym-318569)

Комментарий исходника

```
Add the specified property to the list of properties handled by this Tracker Component
```

<a id="sym-318652"></a>

## URemoteControlTrackerComponent::RemoveTrackedProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 34 · prototype

```
void URemoteControlTrackerComponent::RemoveTrackedProperty(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject)
```

[Разбор связанной реализации](symbols-0319.md#sym-318570)

Комментарий исходника

```
Remove the specified property from the list of properties handled by this Tracker Component
```

<a id="sym-318653"></a>

## URemoteControlTrackerComponent::ExposeAllProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 37 · prototype

```
void URemoteControlTrackerComponent::ExposeAllProperties()
```

[Разбор связанной реализации](symbols-0319.md#sym-318571)

Комментарий исходника

```
Expose all Tracked Properties handled by this component to the current Remote Control Preset
```

<a id="sym-318654"></a>

## URemoteControlTrackerComponent::UnexposeAllProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 43 · prototype

```
void URemoteControlTrackerComponent::UnexposeAllProperties()
```

[Разбор связанной реализации](symbols-0319.md#sym-318572)

Комментарий исходника

```
Unexpose all Tracked Properties handled by this component from the current Remote Control Preset.
It will also stop tracking all unexposed properties.
```

<a id="sym-318655"></a>

## URemoteControlTrackerComponent::RefreshAllPropertyIds

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 49 · prototype

```
void URemoteControlTrackerComponent::RefreshAllPropertyIds()
```

[Разбор связанной реализации](symbols-0319.md#sym-318573)

Комментарий исходника

```
Retrieves the Property Id for all the exposed tracked properties from the current Preset
(Tracker --> Preset)
```

<a id="sym-318656"></a>

## URemoteControlTrackerComponent::WriteAllPropertyIdsToPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 55 · prototype

```
void URemoteControlTrackerComponent::WriteAllPropertyIdsToPreset()
```

[Разбор связанной реализации](symbols-0319.md#sym-318574)

Комментарий исходника

```
Writes the Property Id saved in the Tracker Properties onto the exposed properties of the current Preset
(Preset --> Tracker)
```

<a id="sym-318657"></a>

## URemoteControlTrackerComponent::IsTrackingProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 58 · prototype

```
bool URemoteControlTrackerComponent::IsTrackingProperty(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318575)

Комментарий исходника

```
returns true if Tracker Component is tracking the property for the specified FieldPathInfo and Owner Object
```

<a id="sym-318658"></a>

## URemoteControlTrackerComponent::GetTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 61 · prototype

```
AActor * URemoteControlTrackerComponent::GetTrackedActor() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318576)

Комментарий исходника

```
Get the Actor owning this Tracker Component
```

<a id="sym-318659"></a>

## URemoteControlTrackerComponent::OnComponentCreated

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 65 · prototype

```
void URemoteControlTrackerComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0319.md#sym-318577)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-318660"></a>

## URemoteControlTrackerComponent::OnComponentDestroyed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 66 · prototype

```
void URemoteControlTrackerComponent::OnComponentDestroyed(bool bInDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0319.md#sym-318578)

<a id="sym-318661"></a>

## URemoteControlTrackerComponent::PostInitProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 70 · prototype

```
void URemoteControlTrackerComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0319.md#sym-318579)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-318662"></a>

## URemoteControlTrackerComponent::PostDuplicate

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 71 · prototype

```
void URemoteControlTrackerComponent::PostDuplicate(bool bInDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0319.md#sym-318580)

<a id="sym-318663"></a>

## URemoteControlTrackerComponent::PostEditImport

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 72 · prototype

```
void URemoteControlTrackerComponent::PostEditImport()
```

[Разбор связанной реализации](symbols-0319.md#sym-318581)

<a id="sym-318664"></a>

## URemoteControlTrackerComponent::PostLoad

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 73 · prototype

```
void URemoteControlTrackerComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0319.md#sym-318582)

<a id="sym-318665"></a>

## URemoteControlTrackerComponent::PreSave

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 74 · prototype

```
void URemoteControlTrackerComponent::PreSave(FObjectPreSaveContext InSaveContext)
```

[Разбор связанной реализации](symbols-0319.md#sym-318583)

<a id="sym-318666"></a>

## URemoteControlTrackerComponent::PostTransacted

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 76 · prototype

```
void URemoteControlTrackerComponent::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0319.md#sym-318584)

<a id="sym-318667"></a>

## URemoteControlTrackerComponent::RegisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 81 · prototype

```
void URemoteControlTrackerComponent::RegisterTrackedActor() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318585)

<a id="sym-318668"></a>

## URemoteControlTrackerComponent::UnregisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 82 · prototype

```
void URemoteControlTrackerComponent::UnregisterTrackedActor() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318586)

<a id="sym-318669"></a>

## URemoteControlTrackerComponent::OnTrackerDuplicated

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 84 · prototype

```
void URemoteControlTrackerComponent::OnTrackerDuplicated()
```

[Разбор связанной реализации](symbols-0319.md#sym-318587)

<a id="sym-318670"></a>

## URemoteControlTrackerComponent::RefreshTracker

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 86 · prototype

```
void URemoteControlTrackerComponent::RefreshTracker()
```

[Разбор связанной реализации](symbols-0319.md#sym-318588)

<a id="sym-318671"></a>

## URemoteControlTrackerComponent::RefreshExposedProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 87 · prototype

```
void URemoteControlTrackerComponent::RefreshExposedProperties()
```

[Разбор связанной реализации](symbols-0319.md#sym-318589)

<a id="sym-318672"></a>

## URemoteControlTrackerComponent::MarkPropertiesForRefresh

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 88 · prototype

```
void URemoteControlTrackerComponent::MarkPropertiesForRefresh()
```

[Разбор связанной реализации](symbols-0319.md#sym-318590)

<a id="sym-318673"></a>

## URemoteControlTrackerComponent::CleanupProperties

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 89 · prototype

```
void URemoteControlTrackerComponent::CleanupProperties()
```

[Разбор связанной реализации](symbols-0319.md#sym-318591)

<a id="sym-318674"></a>

## URemoteControlTrackerComponent::RegisterPropertyIdChangeDelegate

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 91 · prototype

```
void URemoteControlTrackerComponent::RegisterPropertyIdChangeDelegate()
```

[Разбор связанной реализации](symbols-0319.md#sym-318592)

<a id="sym-318675"></a>

## URemoteControlTrackerComponent::UnregisterPropertyIdChangeDelegate

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 92 · prototype

```
void URemoteControlTrackerComponent::UnregisterPropertyIdChangeDelegate() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318593)

<a id="sym-318676"></a>

## URemoteControlTrackerComponent::OnPropertyIdUpdated

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 93 · prototype

```
void URemoteControlTrackerComponent::OnPropertyIdUpdated()
```

[Разбор связанной реализации](symbols-0319.md#sym-318594)

<a id="sym-318677"></a>

## URemoteControlTrackerComponent::GetTrackedPropertyIndex

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerComponent.h, строка 95 · prototype

```
int32 URemoteControlTrackerComponent::GetTrackedPropertyIndex(const FRCFieldPathInfo & InFieldPathInfo,UObject * InOwnerObject) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318595)

<a id="sym-318678"></a>

## FRemoteControlTrackerProperty::FRemoteControlTrackerProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 20 · prototype

```
FRemoteControlTrackerProperty::FRemoteControlTrackerProperty()
```

[Разбор связанной реализации](symbols-0319.md#sym-318597)

<a id="sym-318679"></a>

## FRemoteControlTrackerProperty::FRemoteControlTrackerProperty

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 28 · prototype

```
FRemoteControlTrackerProperty::FRemoteControlTrackerProperty(const FRCFieldPathInfo & InFieldPathInfo,const TObjectPtr<UObject> & InOwnerObject,bool bInIsExposed=true)
```

[Разбор связанной реализации](symbols-0319.md#sym-318598)

Комментарий исходника

```
Creates and initializes a Tracked Property
@param InFieldPathInfo: Field Path Info to reach the property
@param InOwnerObject: the object owning the Tracked Property
@param bInIsExposed: is the property already exposed? Default is true.
```

<a id="sym-318680"></a>

## FRemoteControlTrackerProperty::MatchesParameters

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 31 · prototype

```
bool FRemoteControlTrackerProperty::MatchesParameters(const FRCFieldPathInfo & InFieldPathInfo,const TObjectPtr<UObject> & InOwnerObject) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318599)

Комментарий исходника

```
Checks if this Tracked Property is matching the one described by the specified parameters
```

<a id="sym-318681"></a>

## FRemoteControlTrackerProperty::GetPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 34 · prototype

```
URemoteControlPreset * FRemoteControlTrackerProperty::GetPreset() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318600)

Комментарий исходника

```
Returns the Remote Control Preset where this property is or will be exposed
```

<a id="sym-318682"></a>

## FRemoteControlTrackerProperty::IsExposedTo

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 37 · prototype

```
bool FRemoteControlTrackerProperty::IsExposedTo(const URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318601)

Комментарий исходника

```
Is the tracked property exposed to the specified Preset?
```

<a id="sym-318683"></a>

## FRemoteControlTrackerProperty::IsExposed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 40 · function

```
bool FRemoteControlTrackerProperty::IsExposed() const
```

AST · строки 40–40

```
40 Возвращает bIsExposed
```

<a id="sym-318684"></a>

## FRemoteControlTrackerProperty::Expose

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 43 · prototype

```
void FRemoteControlTrackerProperty::Expose(URemoteControlPreset * InRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0319.md#sym-318607)

Комментарий исходника

```
Expose this Tracked Property to the specified Preset
```

<a id="sym-318685"></a>

## FRemoteControlTrackerProperty::Unexpose

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 46 · prototype

```
void FRemoteControlTrackerProperty::Unexpose()
```

[Разбор связанной реализации](symbols-0319.md#sym-318608)

Комментарий исходника

```
Unexpose this Tracked Property from its Preset
```

<a id="sym-318686"></a>

## FRemoteControlTrackerProperty::ReadPropertyIdFromPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 49 · prototype

```
void FRemoteControlTrackerProperty::ReadPropertyIdFromPreset()
```

[Разбор связанной реализации](symbols-0319.md#sym-318609)

Комментарий исходника

```
Retrieves the current Property Id for the currently tracked property
```

<a id="sym-318687"></a>

## FRemoteControlTrackerProperty::WritePropertyIdToPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 52 · prototype

```
void FRemoteControlTrackerProperty::WritePropertyIdToPreset() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318610)

Комментарий исходника

```
Writes the Property Id saved in this Tracker Property to the tracked property in the Preset
```

<a id="sym-318688"></a>

## FRemoteControlTrackerProperty::MarkUnexposed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 58 · prototype

```
void FRemoteControlTrackerProperty::MarkUnexposed()
```

[Разбор связанной реализации](symbols-0319.md#sym-318603)

Комментарий исходника

```
Marks this Tracked Property as not exposed, even if it might be.
Useful to force refresh the state of a Tracked Property.
```

<a id="sym-318689"></a>

## FRemoteControlTrackerProperty::IsValid

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 61 · prototype

```
bool FRemoteControlTrackerProperty::IsValid() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318604)

Комментарий исходника

```
Check if this property can still be exposed (internally verifies if Owner Object is valid)
```

<a id="sym-318690"></a>

## FRemoteControlTrackerProperty::GetFieldPathInfo

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 63 · function

```
const FRCFieldPathInfo & FRemoteControlTrackerProperty::GetFieldPathInfo() const
```

Границы Ctags · строки 63–63

```
63 Возвращает FieldPathInfo
```

<a id="sym-318691"></a>

## FRemoteControlTrackerProperty::operator ==

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 65 · prototype

```
bool FRemoteControlTrackerProperty::operator ==(const FRemoteControlTrackerProperty & Other) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318605)

<a id="sym-318692"></a>

## FRemoteControlTrackerProperty::operator !=

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 67 · prototype

```
bool FRemoteControlTrackerProperty::operator !=(const FRemoteControlTrackerProperty & Other) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318606)

<a id="sym-318693"></a>

## FRemoteControlTrackerProperty::Resolve

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/RemoteControlTrackerProperty.h, строка 73 · prototype

```
void FRemoteControlTrackerProperty::Resolve() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318602)

Комментарий исходника

```
Resolves the Tracked Property FieldPathInfo with its Owner
```

<a id="sym-318694"></a>

## URemoteControlComponentsSubsystem::Get

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 24 · prototype

```
URemoteControlComponentsSubsystem * URemoteControlComponentsSubsystem::Get()
```

[Разбор связанной реализации](symbols-0319.md#sym-318612)

Комментарий исходника

```
Get this subsystem instance
```

<a id="sym-318695"></a>

## URemoteControlComponentsSubsystem::RegisterPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 27 · prototype

```
void URemoteControlComponentsSubsystem::RegisterPreset(URemoteControlPreset * InRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0319.md#sym-318622)

Комментарий исходника

```
Register the specified Preset, along with the World it resides in.
```

<a id="sym-318696"></a>

## URemoteControlComponentsSubsystem::UnregisterPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 30 · prototype

```
void URemoteControlComponentsSubsystem::UnregisterPreset(URemoteControlPreset * InRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0319.md#sym-318623)

Комментарий исходника

```
Unregister the specified Preset
```

<a id="sym-318697"></a>

## URemoteControlComponentsSubsystem::RegisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 33 · prototype

```
void URemoteControlComponentsSubsystem::RegisterTrackedActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0319.md#sym-318619)

Комментарий исходника

```
Marks the specified Actor as a Tracked Actor, so that the Subsystem knows about it
```

<a id="sym-318698"></a>

## URemoteControlComponentsSubsystem::UnregisterTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 36 · prototype

```
void URemoteControlComponentsSubsystem::UnregisterTrackedActor(AActor * InActor)
```

[Разбор связанной реализации](symbols-0319.md#sym-318620)

Комментарий исходника

```
Removes the specified Actor from the tracked actors register
```

<a id="sym-318699"></a>

## URemoteControlComponentsSubsystem::IsActorTracked

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 39 · prototype

```
bool URemoteControlComponentsSubsystem::IsActorTracked(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318626)

Комментарий исходника

```
Checks if the specified Actor is currently being tracked by the subsystem
```

<a id="sym-318700"></a>

## URemoteControlComponentsSubsystem::IsPresetRegistered

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 42 · prototype

```
bool URemoteControlComponentsSubsystem::IsPresetRegistered(const URemoteControlPreset * InPreset) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318627)

Комментарий исходника

```
Checks if the specified Preset is currently registered
```

<a id="sym-318701"></a>

## URemoteControlComponentsSubsystem::GetRegisteredPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 45 · prototype

```
URemoteControlPreset * URemoteControlComponentsSubsystem::GetRegisteredPreset(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318624)

Комментарий исходника

```
Returns the Preset currently associated with the specified World
```

<a id="sym-318702"></a>

## URemoteControlComponentsSubsystem::GetRegisteredPreset

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 48 · prototype

```
URemoteControlPreset * URemoteControlComponentsSubsystem::GetRegisteredPreset(const UObject * InObject) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318625)

Комментарий исходника

```
Returns the Preset currently associated with the specified Object
```

<a id="sym-318703"></a>

## URemoteControlComponentsSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 50 · function

```
URemoteControlComponentsSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnActorRegisterStateUpdate,AActor *)
```

Границы Ctags · строки 50–52

```
52 Возвращает OnTrackedActorRegisteredDelegate
```

<a id="sym-318704"></a>

## URemoteControlComponentsSubsystem::OnTrackedActorUnregistered

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 55 · function

```
FOnActorRegisterStateUpdate & URemoteControlComponentsSubsystem::OnTrackedActorUnregistered()
```

Границы Ctags · строки 55–55

```
55 Возвращает OnTrackedActorUnregisteredDelegate
```

<a id="sym-318705"></a>

## URemoteControlComponentsSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 57 · function

```
URemoteControlComponentsSubsystem::DECLARE_MULTICAST_DELEGATE_OneParam(FOnActivePresetChanged,URemoteControlPreset *)
```

Границы Ctags · строки 57–59

```
59 Возвращает OnActivePresetChangedDelegate
```

<a id="sym-318706"></a>

## URemoteControlComponentsSubsystem::Initialize

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 67 · prototype

```
void URemoteControlComponentsSubsystem::Initialize(FSubsystemCollectionBase & InCollection)
```

[Разбор связанной реализации](symbols-0319.md#sym-318613)

Комментарий исходника

```
~ Begin USubsystem
```

<a id="sym-318707"></a>

## URemoteControlComponentsSubsystem::Deinitialize

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 68 · prototype

```
void URemoteControlComponentsSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0319.md#sym-318614)

<a id="sym-318708"></a>

## URemoteControlComponentsSubsystem::OnLevelChanged

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 71 · prototype

```
void URemoteControlComponentsSubsystem::OnLevelChanged(ULevel * InNewLevel,ULevel * InOldLevel,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0319.md#sym-318615)

<a id="sym-318709"></a>

## URemoteControlComponentsSubsystem::OnWorldCleanup

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 72 · prototype

```
void URemoteControlComponentsSubsystem::OnWorldCleanup(UWorld * InWorld,bool bInSessionEnded,bool bInCleanupResources)
```

[Разбор связанной реализации](symbols-0319.md#sym-318616)

<a id="sym-318710"></a>

## URemoteControlComponentsSubsystem::OnLevelActorDeleted

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 73 · prototype

```
void URemoteControlComponentsSubsystem::OnLevelActorDeleted(AActor * InActor)
```

[Разбор связанной реализации](symbols-0319.md#sym-318630)

<a id="sym-318711"></a>

## URemoteControlComponentsSubsystem::ClearData

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 75 · prototype

```
void URemoteControlComponentsSubsystem::ClearData()
```

[Разбор связанной реализации](symbols-0319.md#sym-318617)

<a id="sym-318712"></a>

## URemoteControlComponentsSubsystem::OnEntityExposed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 77 · prototype

```
void URemoteControlComponentsSubsystem::OnEntityExposed(URemoteControlPreset * InRemoteControlPreset,const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0319.md#sym-318628)

<a id="sym-318713"></a>

## URemoteControlComponentsSubsystem::OnEntityUnexposed

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 78 · prototype

```
void URemoteControlComponentsSubsystem::OnEntityUnexposed(URemoteControlPreset * InRemoteControlPreset,const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0319.md#sym-318629)

<a id="sym-318714"></a>

## URemoteControlComponentsSubsystem::CacheActorsToBeTracked

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 80 · prototype

```
void URemoteControlComponentsSubsystem::CacheActorsToBeTracked(const TSet<TWeakObjectPtr<AActor>> & InActors)
```

[Разбор связанной реализации](symbols-0319.md#sym-318618)

<a id="sym-318715"></a>

## URemoteControlComponentsSubsystem::RegisterPendingActors

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 81 · prototype

```
void URemoteControlComponentsSubsystem::RegisterPendingActors(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0319.md#sym-318621)

<a id="sym-318716"></a>

## URemoteControlComponentsSubsystem::IsRegisteredActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 83 · prototype

```
bool URemoteControlComponentsSubsystem::IsRegisteredActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318631)

<a id="sym-318717"></a>

## URemoteControlComponentsSubsystem::IsRegisteredTrackedActor

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 84 · prototype

```
bool URemoteControlComponentsSubsystem::IsRegisteredTrackedActor(const AActor * InActor) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318632)

<a id="sym-318718"></a>

## URemoteControlComponentsSubsystem::GetTrackedActorContext

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponents/Public/Subsystems/RemoteControlComponentsSubsystem.h, строка 86 · prototype

```
TSharedPtr<FRemoteControlComponentsContext> URemoteControlComponentsSubsystem::GetTrackedActorContext(const UWorld * InWorld) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318633)

<a id="sym-318719"></a>

## FRemoteControlComponentsEditorModule::StartupModule

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponentsEditor/Private/RemoteControlComponentsEditorModule.cpp, строка 10 · function

```
void FRemoteControlComponentsEditorModule::StartupModule()
```

Передаёт управление FRemoteControlComponentsEditorStyle::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–14

```
13 Вызывает FRemoteControlComponentsEditorStyle::Get()
```

<a id="sym-318720"></a>

## FRemoteControlComponentsEditorStyle::FRemoteControlComponentsEditorStyle

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponentsEditor/Private/Styles/RemoteControlComponentsEditorStyle.cpp, строка 9 · function

```
FRemoteControlComponentsEditorStyle::FRemoteControlComponentsEditorStyle()
```

AST · строки 9–22

```
10 Инициализирует — : FSlateStyleSet(TEXT("RemoteControlComponentsEditor"))
12 Объявляет — const FVector2f Icon16x16(16.f, 16.f);
14 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
15 Вызывает check(Plugin.IsValid())
17 Записывает в ContentRootDir значение FPaths::Combine(Plugin->GetBaseDir(), TEXT("Resources"))
19 Вызывает Set("ClassIcon.RemoteControlTrackerComponent", new IMAGE_BRUSH_SVG("EditorIcons/RemoteControlTracker", Icon16x16))
21 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-318721"></a>

## FRemoteControlComponentsEditorStyle::~FRemoteControlComponentsEditorStyle

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponentsEditor/Private/Styles/RemoteControlComponentsEditorStyle.cpp, строка 24 · function

```
FRemoteControlComponentsEditorStyle::~FRemoteControlComponentsEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-318722"></a>

## FRemoteControlComponentsEditorStyle::FRemoteControlComponentsEditorStyle

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponentsEditor/Private/Styles/RemoteControlComponentsEditorStyle.h, строка 10 · prototype

```
FRemoteControlComponentsEditorStyle::FRemoteControlComponentsEditorStyle()
```

[Разбор связанной реализации](symbols-0319.md#sym-318720)

<a id="sym-318723"></a>

## FRemoteControlComponentsEditorStyle::Get

Plugins/Experimental/RemoteControlComponents/Source/RemoteControlComponentsEditor/Private/Styles/RemoteControlComponentsEditorStyle.h, строка 14 · function

```
FRemoteControlComponentsEditorStyle & FRemoteControlComponentsEditorStyle::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FRemoteControlComponentsEditorStyle StyleSet;
17 Возвращает StyleSet
```

<a id="sym-318724"></a>

## FPostProcessMaterialShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 76 · prototype

```
FPostProcessMaterialShader::SHADER_USE_PARAMETER_STRUCT_WITH_LEGACY_BASE(FPostProcessMaterialShader,FMaterialShader)
```

[Одноимённые определения макроса](macros.md#macro-1796)

<a id="sym-318725"></a>

## FPostProcessMaterialShader::ShouldCompilePermutation

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 78 · function

```
bool FPostProcessMaterialShader::ShouldCompilePermutation(const FMaterialShaderPermutationParameters & Parameters)
```

AST · строки 78–81

```
80 Возвращает Parameters.MaterialParameters.MaterialDomain == MD_PostProcess && !IsMobilePlatform(Parameters.Platform)
```

<a id="sym-318726"></a>

## FPostProcessMaterialShader::ModifyCompilationEnvironment

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 83 · function

```
void FPostProcessMaterialShader::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 83–89

```
85 Вызывает FMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
86 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_MATERIAL"), 1)
87 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_MATERIAL_BEFORE_TONEMAP"), (Parameters.MaterialParameters.BlendableLocation != BL_SceneColorAfterTonemapping) ? 1 : 0)
```

<a id="sym-318727"></a>

## FRemoteSessionARCameraVS::DECLARE_SHADER_TYPE

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 97 · prototype

```
FRemoteSessionARCameraVS::DECLARE_SHADER_TYPE(FRemoteSessionARCameraVS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-318728"></a>

## FRemoteSessionARCameraVS::ModifyCompilationEnvironment

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 99 · function

```
void FRemoteSessionARCameraVS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 99–103

```
101 Вызывает FPostProcessMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
102 Вызывает OutEnvironment.SetDefine(TEXT("POST_PROCESS_AR_PASSTHROUGH"), 1)
```

<a id="sym-318729"></a>

## FRemoteSessionARCameraVS::FRemoteSessionARCameraVS

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 105 · prototype

```
FRemoteSessionARCameraVS::FRemoteSessionARCameraVS()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-318730"></a>

## FRemoteSessionARCameraVS::FRemoteSessionARCameraVS

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 106 · function

```
FRemoteSessionARCameraVS::FRemoteSessionARCameraVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 106–108

```
107 Инициализирует — : FPostProcessMaterialShader(Initializer)
108 Пустое тело функции.
```

<a id="sym-318731"></a>

## FRemoteSessionARCameraVS::SetParameters

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 110 · function

```
void FRemoteSessionARCameraVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View)
```

AST · строки 110–114

```
112 Вызывает UE::Renderer::PostProcess::SetDrawRectangleParameters(BatchedParameters, this, View)
113 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
```

<a id="sym-318732"></a>

## FRemoteSessionARCameraPS::DECLARE_SHADER_TYPE

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 123 · prototype

```
FRemoteSessionARCameraPS::DECLARE_SHADER_TYPE(FRemoteSessionARCameraPS,Material)
```

[Одноимённые определения макроса](macros.md#macro-363)

<a id="sym-318733"></a>

## FRemoteSessionARCameraPS::ModifyCompilationEnvironment

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 125 · function

```
void FRemoteSessionARCameraPS::ModifyCompilationEnvironment(const FMaterialShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

AST · строки 125–129

```
127 Вызывает FPostProcessMaterialShader::ModifyCompilationEnvironment(Parameters, OutEnvironment)
128 Вызывает OutEnvironment.SetDefine(TEXT("OUTPUT_MOBILE_HDR"), IsMobileHDR() ? 1 : 0)
```

<a id="sym-318734"></a>

## FRemoteSessionARCameraPS::FRemoteSessionARCameraPS

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 131 · prototype

```
FRemoteSessionARCameraPS::FRemoteSessionARCameraPS()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-318735"></a>

## FRemoteSessionARCameraPS::FRemoteSessionARCameraPS

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 132 · function

```
FRemoteSessionARCameraPS::FRemoteSessionARCameraPS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 132–134

```
133 Инициализирует — : FPostProcessMaterialShader(Initializer)
134 Пустое тело функции.
```

<a id="sym-318736"></a>

## FRemoteSessionARCameraPS::SetParameters

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 136 · function

```
void FRemoteSessionARCameraPS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FSceneView & View,const FMaterialRenderProxy * MaterialProxy)
```

AST · строки 136–141

```
138 Объявляет — const FMaterial& Material = MaterialProxy->GetMaterialWithFallback(View.GetFeatureLevel(), MaterialProxy);
139 Вызывает FMaterialShader::SetViewParameters(BatchedParameters, View, View.ViewUniformBuffer)
140 Вызывает FMaterialShader::SetParameters(BatchedParameters, MaterialProxy, Material, View)
```

<a id="sym-318737"></a>

## FARCameraSceneViewExtension::FARCameraSceneViewExtension

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 150 · prototype

```
FARCameraSceneViewExtension::FARCameraSceneViewExtension(const FAutoRegister & AutoRegister,FRemoteSessionARCameraChannel & InChannel)
```

[Разбор связанной реализации](symbols-0319.md#sym-318743)

<a id="sym-318738"></a>

## FARCameraSceneViewExtension::~FARCameraSceneViewExtension

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 151 · function

```
FARCameraSceneViewExtension::~FARCameraSceneViewExtension()
```

AST · строки 151–151

```
151 Пустое тело функции.
```

<a id="sym-318739"></a>

## FARCameraSceneViewExtension::PreRenderView_RenderThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 155 · prototype

```
void FARCameraSceneViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0319.md#sym-318744)

Комментарий исходника

```
~ISceneViewExtension interface
```

<a id="sym-318740"></a>

## FARCameraSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 156 · prototype

```
void FARCameraSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

[Разбор связанной реализации](symbols-0319.md#sym-318745)

<a id="sym-318741"></a>

## FARCameraSceneViewExtension::IsActiveThisFrame_Internal

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 157 · prototype

```
bool FARCameraSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext & Context) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318748)

<a id="sym-318742"></a>

## FARCameraSceneViewExtension::RenderARCamera_RenderThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 160 · prototype

```
void FARCameraSceneViewExtension::RenderARCamera_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & InView,FRDGTextureRef ViewFamilyTexture)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 224](symbols-0319.md#sym-318745)

<a id="sym-318743"></a>

## FARCameraSceneViewExtension::FARCameraSceneViewExtension

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 173 · function

```
FARCameraSceneViewExtension::FARCameraSceneViewExtension(const FAutoRegister & AutoRegister,FRemoteSessionARCameraChannel & InChannel)
```

AST · строки 173–177

```
173 Инициализирует — : FSceneViewExtensionBase(AutoRegister), Channel(InChannel)
176 Пустое тело функции.
```

<a id="sym-318744"></a>

## FARCameraSceneViewExtension::PreRenderView_RenderThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 179 · function

```
void FARCameraSceneViewExtension::PreRenderView_RenderThread(FRDGBuilder & GraphBuilder,FSceneView & InView)
```

AST · строки 179–205

```
181 Объявляет — FRHICommandListBase& RHICmdList = GraphBuilder.RHICmdList;
183 Если (VertexBufferRHI == nullptr || !VertexBufferRHI.IsValid())
185   Объявляет — const FFilterVertex Vertices[] = { { FVector4f(0.0f, 0.0f, 0.0f, 1.0f), FVector2f(0.0f, 0.0f) }, { FVector4f(1.0f, 0.0f, 0.0f, 1.0f), FVector2f(1.0f, 0.0f) }, { FVector4f(0.0f, 1.0f, 0.0f, 1.0f), FVector2f(0.0f, 1.0f) }, { FVector4f(1.0f, 1.0f, 0.0f, 1.0f), FVector2f(1.0f, 1.0f) }, };
193   Записывает в VertexBufferRHI значение UE::RHIResourceUtils::CreateVertexBufferFromArray(RHICmdList, TEXT("FARCameraSceneViewExtension"), EBufferUsageFlags::Static, MakeConstArrayView(Vertices))
196 Если (IndexBufferRHI == nullptr || !IndexBufferRHI.IsValid())
199   Объявляет — const uint16 Indices[] = { 0, 1, 2, 2, 1, 3 };
201   Записывает в IndexBufferRHI значение UE::RHIResourceUtils::CreateIndexBufferFromArray(RHICmdList, TEXT("FARCameraSceneViewExtension"), EBufferUsageFlags::Static, MakeConstArrayView(Indices))
204 Записывает в PPMaterial значение Channel.GetPostProcessMaterial()
```

<a id="sym-318745"></a>

## FARCameraSceneViewExtension::PostRenderViewFamily_RenderThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 207 · function

```
void FARCameraSceneViewExtension::PostRenderViewFamily_RenderThread(FRDGBuilder & GraphBuilder,FSceneViewFamily & InViewFamily)
```

AST · строки 207–226

```
209 Если (PPMaterial == nullptr || !PPMaterial->IsValidLowLevel() || VertexBufferRHI == nullptr || !VertexBufferRHI.IsValid() || IndexBufferRHI == nullptr || !IndexBufferRHI.IsValid())
213   Завершает вызов без значения
216 Объявляет — FRDGTextureRef ViewFamilyTexture = TryCreateViewFamilyTexture(GraphBuilder, InViewFamily);
217 Если (!ViewFamilyTexture)
219   Завершает вызов без значения
222 Цикл — for (int32 ViewIndex = 0; ViewIndex < InViewFamily.Views.Num(); ++ViewIndex)
224   Вызывает RenderARCamera_RenderThread(GraphBuilder, *InViewFamily.Views[ViewIndex], ViewFamilyTexture)
```

<a id="sym-318746"></a>

## SHADER_PARAMETER_RDG_UNIFORM_BUFFER

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 229 · function

```
FRenderARCameraPassParameters, SHADER_PARAMETER_RDG_UNIFORM_BUFFER(FSceneTextureUniformParameters,SceneTextures)
```

Границы Ctags · строки 229–289

```
235 Ветка препроцессора — #if PLATFORM_DESKTOP
236   Если (!VertexBufferRHI || !IndexBufferRHI.IsValid())
238     Завершает вызов без значения
241   Объявляет — auto* PassParameters = GraphBuilder.AllocParameters<FRenderARCameraPassParameters>();
242   Записывает в PassParameters->RenderTargets[0] значение FRenderTargetBinding(ViewFamilyTexture, ERenderTargetLoadAction::ELoad)
243   Вызывает check(InView.bIsViewInfo)
244   Записывает в PassParameters->SceneTextures значение CreateSceneTextureUniformBuffer(GraphBuilder, InView, ESceneTextureSetupMode::None)
246   Вызывает GraphBuilder.AddPass( RDG_EVENT_NAME("ARCameraOverlay"), PassParameters, ERDGPassFlags::Raster, [this, &InView](FRHICommandList& RHICmdList) { const auto FeatureLevel = InView.GetFeatureLevel(); const FMaterialRenderProxy* MaterialProxy = PPMaterial->GetRenderProxy(); const FMaterial& CameraMaterial = MaterialProxy->GetMaterialWithFallback(FeatureLevel, MaterialProxy); const FMaterialShaderMap* const MaterialShaderMap = CameraMaterial.GetRenderingThreadShaderMap(); FGraphicsPipelineStateInitializer GraphicsPSOInit; RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit); GraphicsPSOInit.BlendState = TStaticBlendState<>::GetRHI(); GraphicsPSOInit.RasterizerState = TStaticRasterizerState<>::GetRHI(); GraphicsPSOInit.DepthStencilState = TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI(); GraphicsPSOInit.PrimitiveType = PT_TriangleList; GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI = GFilterVertexDeclaration.VertexDeclarationRHI; TShaderRef<FRemoteSessionARCameraVS> VertexShader = MaterialShaderMap->GetShader<FRemoteSessionARCameraVS>(); TShaderRef<FRemoteSessionARCameraPS> PixelShader = MaterialShaderMap->GetShader<FRemoteSessionARCameraPS>(); GraphicsPSOInit.BoundShaderState.VertexShaderRHI = VertexShader.GetVertexShader(); GraphicsPSOInit.BoundShaderState.PixelShaderRHI = PixelShader.GetPixelShader(); SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0); SetShaderParametersLegacyVS(RHICmdList, VertexShader, InView); SetShaderParametersLegacyPS(RHICmdList, PixelShader, InView, MaterialProxy); RHICmdList.SetStreamSource(0, VertexBufferRHI, 0); RHICmdList.DrawIndexedPrimitive( IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ 1 ); })
```

<a id="sym-318747"></a>

## SHADER_PARAMETER_RDG_UNIFORM_BUFFER::__anonb1500e0c0102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 251 · function

```
SHADER_PARAMETER_RDG_UNIFORM_BUFFER::__anonb1500e0c0102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 251–287

```
250 Захват лямбды — [this, &InView]
252 Объявляет — const auto FeatureLevel = InView.GetFeatureLevel();
254 Объявляет — const FMaterialRenderProxy* MaterialProxy = PPMaterial->GetRenderProxy();
255 Объявляет — const FMaterial& CameraMaterial = MaterialProxy->GetMaterialWithFallback(FeatureLevel, MaterialProxy);
256 Объявляет — const FMaterialShaderMap* const MaterialShaderMap = CameraMaterial.GetRenderingThreadShaderMap();
258 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
259 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
261 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
262 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
263 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_DepthNearOrEqual>::GetRHI()
264 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
265 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
267 Объявляет — TShaderRef<FRemoteSessionARCameraVS> VertexShader = MaterialShaderMap->GetShader<FRemoteSessionARCameraVS>();
268 Объявляет — TShaderRef<FRemoteSessionARCameraPS> PixelShader = MaterialShaderMap->GetShader<FRemoteSessionARCameraPS>();
269 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
270 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
272 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
274 Вызывает SetShaderParametersLegacyVS(RHICmdList, VertexShader, InView)
275 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, InView, MaterialProxy)
277 Вызывает RHICmdList.SetStreamSource(0, VertexBufferRHI, 0)
278 Вызывает RHICmdList.DrawIndexedPrimitive( IndexBufferRHI, /*BaseVertexIndex=*/ 0, /*MinIndex=*/ 0, /*NumVertices=*/ 4, /*StartIndex=*/ 0, /*NumPrimitives=*/ 2, /*NumInstances=*/ 1 )
```

<a id="sym-318748"></a>

## FARCameraSceneViewExtension::IsActiveThisFrame_Internal

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 291 · function

```
bool FARCameraSceneViewExtension::IsActiveThisFrame_Internal(const FSceneViewExtensionContext &) const
```

AST · строки 291–294

```
293 Возвращает PLATFORM_DESKTOP && Channel.GetPostProcessMaterial() != nullptr
```

<a id="sym-318749"></a>

## FRemoteSessionARCameraChannel::FRemoteSessionARCameraChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 298 · function

```
FRemoteSessionARCameraChannel::FRemoteSessionARCameraChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

AST · строки 298–335

```
299 Инициализирует — : IRemoteSessionChannel(InRole, InConnection) , RenderingTextureIndex(0) , Connection(InConnection) , Role(InRole)
304 Если (InRole == ERemoteSessionChannelMode::Write)
306   Если (UARBlueprintLibrary::GetARSessionStatus().Status != EARSessionStatus::Running)
308     Объявляет — UARSessionConfig* Config = NewObject<UARSessionConfig>();
309     Вызывает UARBlueprintLibrary::StartARSession(Config)
313 Записывает в RenderingTextures[0] значение nullptr
314 Записывает в RenderingTextures[1] значение nullptr
315 Записывает в LastSetTexture значение nullptr
316 Записывает в PPMaterial значение LoadObject<UMaterialInterface>(nullptr, TEXT("/RemoteSession/ARCameraPostProcess.ARCameraPostProcess"))
317 Записывает в MaterialInstanceDynamic значение UMaterialInstanceDynamic::Create(PPMaterial, GetTransientPackage())
318 Если (MaterialInstanceDynamic != nullptr)
320   Объявляет — UTexture2D* DefaultTexture = LoadObject<UTexture2D>(nullptr, TEXT("/Engine/EngineResources/DefaultTexture.DefaultTexture"));
322   Вызывает MaterialInstanceDynamic->SetTextureParameterValue(CameraImageParamName, DefaultTexture)
325 Если (Role == ERemoteSessionChannelMode::Read)
328   Записывает в SceneViewExtension значение FSceneViewExtensions::NewExtension<FARCameraSceneViewExtension>(*this)
330   Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionARCameraChannel::ReceiveARCameraImage);
331   Записывает в MessageCallbackHandle значение Connection->AddRouteDelegate(CAMERA_MESSAGE_ADDRESS, Delegate)
```

<a id="sym-318750"></a>

## FRemoteSessionARCameraChannel::~FRemoteSessionARCameraChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 337 · function

```
FRemoteSessionARCameraChannel::~FRemoteSessionARCameraChannel()
```

AST · строки 337–344

```
339 Если (Role == ERemoteSessionChannelMode::Read)
342   Вызывает Connection->RemoveRouteDelegate(CAMERA_MESSAGE_ADDRESS, MessageCallbackHandle)
```

<a id="sym-318751"></a>

## FRemoteSessionARCameraChannel::AddReferencedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 346 · function

```
void FRemoteSessionARCameraChannel::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 346–352

```
348 Вызывает Collector.AddReferencedObject(RenderingTextures[0])
349 Вызывает Collector.AddReferencedObject(RenderingTextures[1])
350 Вызывает Collector.AddReferencedObject(PPMaterial)
351 Вызывает Collector.AddReferencedObject(MaterialInstanceDynamic)
```

<a id="sym-318752"></a>

## FRemoteSessionARCameraChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 354 · function

```
void FRemoteSessionARCameraChannel::Tick(const float InDeltaTime)
```

AST · строки 354–383

```
357 Ветка препроцессора — #if PLATFORM_IOS
358   Если (Role == ERemoteSessionChannelMode::Write)
361     Вызывает SendARCameraImage()
363     Вызывает QueueARCameraImage()
366 Если (Role == ERemoteSessionChannelMode::Read)
368   Вызывает UpdateRenderingTexture()
369   Если (MaterialInstanceDynamic != nullptr)
371     Если (UTexture2D* NextTexture = RenderingTextures[RenderingTextureIndex.GetValue()])
374       Если (LastSetTexture != NextTexture)
376         Записывает в LastSetTexture значение NextTexture
378         Вызывает MaterialInstanceDynamic->SetTextureParameterValue(CameraImageParamName, NextTexture)
```

<a id="sym-318753"></a>

## FRemoteSessionARCameraChannel::QueueARCameraImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 385 · function

```
void FRemoteSessionARCameraChannel::QueueARCameraImage()
```

AST · строки 385–412

```
387 Вызывает check(IsInGameThread())
389 Если (!Connection.IsValid())
391   Завершает вызов без значения
395 Если (CompressionTask.IsValid())
397   Завершает вызов без значения
400 Объявляет — UARTexture* CameraImage = UARBlueprintLibrary::GetARTexture(EARTextureType::CameraImage);
401 Если (CameraImage != nullptr)
403   Записывает в CompressionTask значение MakeShareable(new FCompressionTask())
404   Записывает в CompressionTask->Width значение CameraImage->Size.X
405   Записывает в CompressionTask->Height значение CameraImage->Size.Y
406   Записывает в CompressionTask->AsyncTask значение IAppleImageUtilsPlugin::Get().ConvertToJPEG(CameraImage, CVarJPEGQuality.GetValueOnGameThread(), !!CVarJPEGColor.GetValueOnGameThread(), !!CVarJPEGGpu.GetValueOnGameThread())
408 Иначе
410   Вызывает UE_LOGF(LogRemoteSession, Warning, "No AR Camera Image to send!")
```

<a id="sym-318754"></a>

## FRemoteSessionARCameraChannel::SendARCameraImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 414 · function

```
void FRemoteSessionARCameraChannel::SendARCameraImage()
```

AST · строки 414–447

```
416 Вызывает check(IsInGameThread())
418 Если (!Connection.IsValid())
420   Завершает вызов без значения
424 Если (!CompressionTask.IsValid() || (CompressionTask.IsValid() && !CompressionTask->AsyncTask->IsDone()))
427   Завершает вызов без значения
430 Если (!CompressionTask->AsyncTask->HadError())
433   Объявляет — TSharedPtr<FCompressionTask, ESPMode::ThreadSafe> SendCompressionTask = CompressionTask;
434   Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, SendCompressionTask]() { TBackChannelSharedPtr<FBackChannelOSCMessage> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(CAMERA_MESSAGE_ADDRESS); Msg->Write(TEXT("Width"), SendCompressionTask->Width); Msg->Write(TEXT("Height"), SendCompressionTask->Height); Msg->Write(TEXT("Data"), SendCompressionTask->AsyncTask->GetData()); Connection->SendPacket(Msg); })
446 Вызывает CompressionTask.Reset()
```

<a id="sym-318755"></a>

## FRemoteSessionARCameraChannel::SendARCameraImage::__anonb1500e0c0202

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 435 · function

```
FRemoteSessionARCameraChannel::SendARCameraImage::__anonb1500e0c0202()
```

Лямбда AST · строки 435–443

```
434 Захват лямбды — [this, SendCompressionTask]
436 Объявляет — TBackChannelSharedPtr<FBackChannelOSCMessage> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(CAMERA_MESSAGE_ADDRESS);
438 Вызывает Msg->Write(TEXT("Width"), SendCompressionTask->Width)
439 Вызывает Msg->Write(TEXT("Height"), SendCompressionTask->Height)
440 Вызывает Msg->Write(TEXT("Data"), SendCompressionTask->AsyncTask->GetData())
442 Вызывает Connection->SendPacket(Msg)
```

<a id="sym-318756"></a>

## FRemoteSessionARCameraChannel::GetPostProcessMaterial

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 449 · function

```
UMaterialInterface * FRemoteSessionARCameraChannel::GetPostProcessMaterial() const
```

AST · строки 449–452

```
451 Возвращает MaterialInstanceDynamic
```

<a id="sym-318757"></a>

## FRemoteSessionARCameraChannel::ReceiveARCameraImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 454 · function

```
void FRemoteSessionARCameraChannel::ReceiveARCameraImage(IBackChannelPacket & Message)
```

AST · строки 454–492

```
456 Объявляет — IImageWrapperModule* ImageWrapperModule = FModuleManager::GetModulePtr<IImageWrapperModule>(FName("ImageWrapper"));
457 Если (ImageWrapperModule == nullptr)
459   Завершает вызов без значения
461 Если (DecompressionTaskCount.GetValue() > 0)
465   Завершает вызов без значения
467 Вызывает DecompressionTaskCount.Increment()
469 Объявляет — TSharedPtr<FDecompressedImage, ESPMode::ThreadSafe> DecompressedImage = MakeShareable(new FDecompressedImage());
470 Вызывает Message.Read(TEXT("Width"), DecompressedImage->Width)
471 Вызывает Message.Read(TEXT("Height"), DecompressedImage->Height)
472 Вызывает Message.Read(TEXT("Data"), DecompressedImage->ImageData)
474 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [this, ImageWrapperModule, DecompressedImage] { // @todo joeg -- Make FRemoteSessionFrameBufferChannel and this share code where it makes sense TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule->CreateImageWrapper(EImageFormat::JPEG); ImageWrapper->SetCompressed(DecompressedImage->ImageData.GetData(), DecompressedImage->ImageData.Num()); TArray<uint8> RawData; if (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, RawData)) { DecompressedImage->ImageData = MoveTemp(RawData); { FScopeLock sl(&DecompressionQueueLock); DecompressionQueue.Add(DecompressedImage); } } DecompressionTaskCount.Decrement(); })
```

<a id="sym-318758"></a>

## FRemoteSessionARCameraChannel::ReceiveARCameraImage::__anonb1500e0c0302

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 475 · function

```
FRemoteSessionARCameraChannel::ReceiveARCameraImage::__anonb1500e0c0302
```

Лямбда AST · строки 475–491

```
474 Захват лямбды — [this, ImageWrapperModule, DecompressedImage]
477 Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule->CreateImageWrapper(EImageFormat::JPEG);
479 Вызывает ImageWrapper->SetCompressed(DecompressedImage->ImageData.GetData(), DecompressedImage->ImageData.Num())
481 Объявляет — TArray<uint8> RawData;
482 Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, RawData))
484   Записывает в DecompressedImage->ImageData значение MoveTemp(RawData)
486   Объявляет — FScopeLock sl(&DecompressionQueueLock);
487   Вызывает DecompressionQueue.Add(DecompressedImage)
490 Вызывает DecompressionTaskCount.Decrement()
```

<a id="sym-318759"></a>

## FRemoteSessionARCameraChannel::UpdateRenderingTexture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 494 · function

```
void FRemoteSessionARCameraChannel::UpdateRenderingTexture()
```

AST · строки 494–536

```
496 Объявляет — TSharedPtr<FDecompressedImage, ESPMode::ThreadSafe> DecompressedImage;
498 Объявляет — FScopeLock sl(&DecompressionQueueLock);
499 Если (DecompressionQueue.Num())
501   Записывает в DecompressedImage значение DecompressionQueue.Last()
502   Вызывает DecompressionQueue.Empty()
506 Если (DecompressedImage.IsValid())
508   Объявляет — int32 NextImage = RenderingTextureIndex.GetValue() == 0 ? 1 : 0;
510   Если (RenderingTexturesUpdateCount[NextImage].GetValue() > 0)
512     Завершает вызов без значения
514   Вызывает RenderingTexturesUpdateCount[NextImage].Increment()
517   Если (RenderingTextures[NextImage] == nullptr || DecompressedImage->Width != RenderingTextures[NextImage]->GetSizeX() || DecompressedImage->Height != RenderingTextures[NextImage]->GetSizeY())
519     Записывает в RenderingTextures[NextImage] значение UTexture2D::CreateTransient(DecompressedImage->Width, DecompressedImage->Height)
520     Записывает в RenderingTextures[NextImage]->SRGB значение 0
521     Вызывает RenderingTextures[NextImage]->UpdateResource()
525   Объявляет — FUpdateTextureRegion2D* Region = new FUpdateTextureRegion2D(0, 0, 0, 0, DecompressedImage->Width, DecompressedImage->Height);
526   Объявляет — TArray<uint8>* TextureData = new TArray<uint8>(MoveTemp(DecompressedImage->ImageData));
528   Вызывает RenderingTextures[NextImage]->UpdateTextureRegions(0, 1, Region, 4 * DecompressedImage->Width, sizeof(FColor), TextureData->GetData(), [this, NextImage, TextureData](auto InTextureData, auto InRegions) { RenderingTextureIndex.Set(NextImage); RenderingTexturesUpdateCount[NextImage].Decrement(); delete TextureData; delete InRegions; })
```

<a id="sym-318760"></a>

## FRemoteSessionARCameraChannel::UpdateRenderingTexture::__anonb1500e0c0402

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 529 · function

```
FRemoteSessionARCameraChannel::UpdateRenderingTexture::__anonb1500e0c0402(auto InTextureData, auto InRegions)
```

Лямбда AST · строки 529–534

```
528 Захват лямбды — [this, NextImage, TextureData]
530 Вызывает RenderingTextureIndex.Set(NextImage)
531 Вызывает RenderingTexturesUpdateCount[NextImage].Decrement()
532 Операция — delete TextureData
533 Операция — delete InRegions
```

<a id="sym-318761"></a>

## FRemoteSessionARCameraChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARCameraChannel.cpp, строка 539 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionARCameraChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection) const
```

AST · строки 539–553

```
542 Объявляет — bool bSessionTypeSupported = UARBlueprintLibrary::IsSessionTypeSupported(EARSessionType::World);
543 Объявляет — bool IsSupported = (InMode == ERemoteSessionChannelMode::Read) || (PLATFORM_IOS && bSessionTypeSupported);
544 Если (IsSupported)
546   Возвращает MakeShared<FRemoteSessionARCameraChannel>(InMode, InConnection)
548 Иначе
550   Вызывает UE_LOGF(LogRemoteSession, Warning, "FRemoteSessionARCameraChannel does not support sending on this platform/device")
552 Возвращает TSharedPtr<IRemoteSessionChannel>()
```

<a id="sym-318762"></a>

## FARSystemProxy::FARSystemProxy

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 26 · function

```
FARSystemProxy::FARSystemProxy()
```

AST · строки 26–29

```
27 Инициализирует — : SessionConfig(nullptr)
28 Пустое тело функции.
```

<a id="sym-318763"></a>

## FARSystemProxy::~FARSystemProxy

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 31 · function

```
FARSystemProxy::~FARSystemProxy()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-318764"></a>

## FARSystemProxy::Get

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 35 · function

```
TSharedPtr<FARSystemProxy,ESPMode::ThreadSafe> FARSystemProxy::Get()
```

AST · строки 35–42

```
37 Если (!FactoryInstance.IsValid())
39   Записывает в FactoryInstance значение MakeShared<FARSystemProxy, ESPMode::ThreadSafe>()
41 Возвращает FactoryInstance
```

<a id="sym-318765"></a>

## FARSystemProxy::GetARSystemPtr

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 44 · function

```
IARSystemSupport * FARSystemProxy::GetARSystemPtr()
```

AST · строки 44–47

```
46 Возвращает Get().Get()
```

<a id="sym-318766"></a>

## FARSystemProxy::Destroy

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 49 · function

```
void FARSystemProxy::Destroy()
```

AST · строки 49–55

```
51 Если (FactoryInstance.IsValid())
53   Вызывает FactoryInstance.Reset()
```

<a id="sym-318767"></a>

## FARSystemProxy::AddReferencedObjects

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 57 · function

```
void FARSystemProxy::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 57–61

```
59 Вызывает Collector.AddReferencedObject(SessionConfig)
60 Вызывает Collector.AddReferencedObjects(TrackedGeometries)
```

<a id="sym-318768"></a>

## FARSystemProxy::IsARAvailable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 64 · function

```
bool FARSystemProxy::IsARAvailable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–67

```
66 Возвращает true
```

<a id="sym-318769"></a>

## FARSystemProxy::OnGetTrackingQuality

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 69 · function

```
EARTrackingQuality FARSystemProxy::OnGetTrackingQuality() const
```

AST · строки 69–73

```
72 Возвращает EARTrackingQuality::NotTracking
```

<a id="sym-318770"></a>

## FARSystemProxy::OnGetTrackingQualityReason

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 75 · function

```
EARTrackingQualityReason FARSystemProxy::OnGetTrackingQualityReason() const
```

AST · строки 75–78

```
77 Возвращает EARTrackingQualityReason::InsufficientFeatures
```

<a id="sym-318771"></a>

## FARSystemProxy::OnGetARSessionStatus

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 80 · function

```
FARSessionStatus FARSystemProxy::OnGetARSessionStatus() const
```

AST · строки 80–86

```
83 Объявляет — FARSessionStatus Status;
84 Записывает в Status.Status значение EARSessionStatus::Other
85 Возвращает Status
```

<a id="sym-318772"></a>

## FARSystemProxy::OnGetAllTrackedGeometries

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 88 · function

```
TArray<UARTrackedGeometry * > FARSystemProxy::OnGetAllTrackedGeometries() const
```

AST · строки 88–95

```
90 Вызывает check(IsInGameThread())
92 Объявляет — TArray<UARTrackedGeometry*> Geometries;
93 Вызывает ObjectPtrDecay(TrackedGeometries).GenerateValueArray(Geometries)
94 Возвращает Geometries
```

<a id="sym-318773"></a>

## FARSystemProxy::OnIsTrackingTypeSupported

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 97 · function

```
bool FARSystemProxy::OnIsTrackingTypeSupported(EARSessionType SessionType) const
```

AST · строки 97–100

```
99 Возвращает SessionConfig != nullptr && SessionConfig->GetSessionType() == SessionType
```

<a id="sym-318774"></a>

## FARSystemProxy::OnGetWorldMappingStatus

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 102 · function

```
EARWorldMappingState FARSystemProxy::OnGetWorldMappingStatus() const
```

AST · строки 102–106

```
105 Возвращает EARWorldMappingState::NotAvailable
```

<a id="sym-318775"></a>

## FARSystemProxy::OnGetSupportedVideoFormats

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 108 · function

```
TArray<FARVideoFormat> FARSystemProxy::OnGetSupportedVideoFormats(EARSessionType SessionType) const
```

AST · строки 108–117

```
110 Вызывает check(IsInGameThread())
112 Если (SessionConfig != nullptr && SessionConfig->GetSessionType() == SessionType)
114   Возвращает SupportedFormats
116 Возвращает TArray<FARVideoFormat>()
```

<a id="sym-318776"></a>

## FARSystemProxy::SetSupportedVideoFormats

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 119 · function

```
void FARSystemProxy::SetSupportedVideoFormats(const TArray<FARVideoFormat> & InFormats)
```

AST · строки 119–124

```
121 Вызывает check(IsInGameThread())
123 Записывает в SupportedFormats значение InFormats
```

<a id="sym-318777"></a>

## FARSystemProxy::SetSessionConfig

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 126 · function

```
void FARSystemProxy::SetSessionConfig(UARSessionConfig * InConfig)
```

AST · строки 126–131

```
128 Вызывает check(IsInGameThread())
130 Записывает в SessionConfig значение InConfig
```

<a id="sym-318778"></a>

## FARSystemProxy::AddTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 133 · function

```
void FARSystemProxy::AddTrackable(UARTrackedGeometry * Added)
```

AST · строки 133–139

```
135 Вызывает check(IsInGameThread())
137 Вызывает TrackedGeometries.Add(Added->UniqueId, Added)
138 Вызывает TriggerOnTrackableAddedDelegates(Added)
```

<a id="sym-318779"></a>

## FARSystemProxy::GetTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 141 · function

```
UARTrackedGeometry * FARSystemProxy::GetTrackable(FGuid UniqueId)
```

AST · строки 141–147

```
143 Вызывает check(IsInGameThread())
145 Объявляет — auto* GeometrySearchResult = TrackedGeometries.Find(UniqueId);
146 Возвращает *GeometrySearchResult
```

<a id="sym-318780"></a>

## FARSystemProxy::NotifyUpdated

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 149 · function

```
void FARSystemProxy::NotifyUpdated(UARTrackedGeometry * Updated)
```

AST · строки 149–154

```
151 Вызывает check(IsInGameThread())
153 Вызывает TriggerOnTrackableUpdatedDelegates(Updated)
```

<a id="sym-318781"></a>

## FARSystemProxy::RemoveTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 156 · function

```
void FARSystemProxy::RemoveTrackable(FGuid UniqueId)
```

AST · строки 156–166

```
158 Вызывает check(IsInGameThread())
160 Объявляет — UARTrackedGeometry* TrackedGeometryBeingRemoved = TrackedGeometries.FindChecked(UniqueId);
161 Вызывает TrackedGeometryBeingRemoved->UpdateTrackingState(EARTrackingState::StoppedTracking)
163 Вызывает TriggerOnTrackableRemovedDelegates(TrackedGeometryBeingRemoved)
165 Вызывает TrackedGeometries.Remove(UniqueId)
```

<a id="sym-318782"></a>

## FRemoteSessionARSystemChannel::FRemoteSessionARSystemChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 169 · function

```
FRemoteSessionARSystemChannel::FRemoteSessionARSystemChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

AST · строки 169–199

```
170 Инициализирует — : FRemoteSessionXRTrackingChannel(InRole, InConnection, InRole == ERemoteSessionChannelMode::Read ? FARSystemProxy::GetARSystemPtr() : nullptr)
173 Если (Role == ERemoteSessionChannelMode::Read)
175   Записывает в InitMessageCallbackHandle значение Connection->AddRouteDelegate(INIT_MESSAGE_ADDRESS, FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveARInit))
180   Записывает в AddMessageCallbackHandle значение Connection->AddRouteDelegate(ADD_TRACKABLE_MESSAGE_ADDRESS, FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveAddTrackable))
184   Записывает в UpdateMessageCallbackHandle значение Connection->AddRouteDelegate(UPDATE_TRACKABLE_MESSAGE_ADDRESS, FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveUpdateTrackable))
188   Записывает в RemoveMessageCallbackHandle значение Connection->AddRouteDelegate(REMOVE_TRACKABLE_MESSAGE_ADDRESS, FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveRemoveTrackable))
192 Иначе
195   Записывает в OnTrackableAddedDelegateHandle значение UARBlueprintLibrary::AddOnTrackableAddedDelegate_Handle(FOnTrackableAddedDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::SendAddedMessage))
196   Записывает в OnTrackableUpdatedDelegateHandle значение UARBlueprintLibrary::AddOnTrackableUpdatedDelegate_Handle(FOnTrackableAddedDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::SendUpdatedMessage))
197   Записывает в OnTrackableRemovedDelegateHandle значение UARBlueprintLibrary::AddOnTrackableRemovedDelegate_Handle(FOnTrackableAddedDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::SendRemovedMessage))
```

<a id="sym-318783"></a>

## FRemoteSessionARSystemChannel::~FRemoteSessionARSystemChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 201 · function

```
FRemoteSessionARSystemChannel::~FRemoteSessionARSystemChannel()
```

AST · строки 201–220

```
203 Если (Role == ERemoteSessionChannelMode::Read)
206   Вызывает Connection->RemoveRouteDelegate(INIT_MESSAGE_ADDRESS, InitMessageCallbackHandle)
207   Вызывает Connection->RemoveRouteDelegate(ADD_TRACKABLE_MESSAGE_ADDRESS, AddMessageCallbackHandle)
208   Вызывает Connection->RemoveRouteDelegate(UPDATE_TRACKABLE_MESSAGE_ADDRESS, UpdateMessageCallbackHandle)
209   Вызывает Connection->RemoveRouteDelegate(REMOVE_TRACKABLE_MESSAGE_ADDRESS, RemoveMessageCallbackHandle)
211 Иначе
214   Вызывает UARBlueprintLibrary::ClearOnTrackableAddedDelegate_Handle(OnTrackableAddedDelegateHandle)
215   Вызывает UARBlueprintLibrary::ClearOnTrackableUpdatedDelegate_Handle(OnTrackableUpdatedDelegateHandle)
216   Вызывает UARBlueprintLibrary::ClearOnTrackableRemovedDelegate_Handle(OnTrackableRemovedDelegateHandle)
219 Вызывает FARSystemProxy::Destroy()
```

<a id="sym-318784"></a>

## FRemoteSessionARSystemChannel::ReceiveARInit

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 222 · function

```
void FRemoteSessionARSystemChannel::ReceiveARInit(IBackChannelPacket & Message)
```

AST · строки 222–237

```
224 Вызывает check(ARSystemSupport != nullptr)
226 Объявляет — TArray<uint8> MsgData;
227 Вызывает Message.Read(TEXT("Data"), MsgData)
229 Объявляет — FMemoryReader Ar(MsgData);
230 Объявляет — TwoParamMsg<FString, TArray<FARVideoFormat>> MsgParam(Ar);
232 Вызывает UE_LOGF(LogRemoteSession, Log, "Received AR session config (%ls)", *MsgParam.Param1)
235 Объявляет — auto ARConfigTask = FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveARInit_GameThread, MsgParam.Param1, MsgParam.Param2);
236 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(ARConfigTask, GET_STATID(STAT_ARSystemChannel_Receive), nullptr, ENamedThreads::GameThread)
```

<a id="sym-318785"></a>

## FRemoteSessionARSystemChannel::ReceiveARInit_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 239 · function

```
void FRemoteSessionARSystemChannel::ReceiveARInit_GameThread(FString ConfigObjectPathName,TArray<FARVideoFormat> Formats)
```

AST · строки 239–258

```
241 Вызывает check(IsInGameThread())
243 Вызывает FARSystemProxy::Get()->SetSupportedVideoFormats(Formats)
246 Вызывает checkf(!FPackageName::IsShortPackageName(ConfigObjectPathName), TEXT("ReceiveARInit_GameThread expects class path name, received: \"%s\". Check SendARInitMessage()."), *ConfigObjectPathName)
247 Объявляет — UARSessionConfig* SessionConfig = FindObject<UARSessionConfig>(nullptr, *ConfigObjectPathName);
248 Если (SessionConfig == nullptr)
250   Записывает в SessionConfig значение LoadObject<UARSessionConfig>(nullptr, *ConfigObjectPathName)
253 Если (SessionConfig == nullptr)
255   Записывает в SessionConfig значение NewObject<UARSessionConfig>()
257 Вызывает FARSystemProxy::Get()->SetSessionConfig(SessionConfig)
```

<a id="sym-318786"></a>

## FRemoteSessionARSystemChannel::ReceiveAddTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 260 · function

```
void FRemoteSessionARSystemChannel::ReceiveAddTrackable(IBackChannelPacket & Message)
```

AST · строки 260–270

```
262 Объявляет — FString ClassPathName;
263 Вызывает Message.Read(TEXT("Name"), ClassPathName)
264 Объявляет — TSharedPtr<TArray<uint8>, ESPMode::ThreadSafe> DataCopy = MakeShareable(new TArray<uint8>());
265 Вызывает Message.Read(TEXT("Data"), *DataCopy)
268 Объявляет — auto AddTrackableTask = FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveAddTrackable_GameThread, ClassPathName, DataCopy);
269 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(AddTrackableTask, GET_STATID(STAT_ARSystemChannel_Receive), nullptr, ENamedThreads::GameThread)
```

<a id="sym-318787"></a>

## FRemoteSessionARSystemChannel::ReceiveAddTrackable_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 272 · function

```
void FRemoteSessionARSystemChannel::ReceiveAddTrackable_GameThread(FString ClassPathName,TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> DataCopy)
```

AST · строки 272–299

```
274 Объявляет — UClass* TrackableClass = FindObject<UClass>(nullptr, *ClassPathName);
276 Если (TrackableClass == nullptr)
278   Записывает в TrackableClass значение LoadObject<UClass>(nullptr, *ClassPathName)
281 Если (TrackableClass != nullptr)
283   Объявляет — UARTrackedGeometry* TrackedGeometry = NewObject<UARTrackedGeometry>(nullptr, TrackableClass);
285   Объявляет — FMemoryReader MemoryReader(*DataCopy, true);
286   Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryReader, true);
287   Вызывает TrackedGeometry->Serialize(Ar)
289   Вызывает TrackedGeometry->SetLastUpdateTimestamp(FPlatformTime::Seconds())
291   Вызывает FARSystemProxy::Get()->AddTrackable(TrackedGeometry)
293   Вызывает UE_LOGF(LogRemoteSession, Log, "Added new trackable (%ls) with class (%ls)", *TrackedGeometry->GetName(), *ClassPathName)
295 Иначе
297   Вызывает UE_LOGF(LogRemoteSession, Warning, "Couldn't find class (%ls) for added trackable", *ClassPathName)
```

<a id="sym-318788"></a>

## FRemoteSessionARSystemChannel::ReceiveUpdateTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 301 · function

```
void FRemoteSessionARSystemChannel::ReceiveUpdateTrackable(IBackChannelPacket & Message)
```

AST · строки 301–313

```
303 Объявляет — FGuid UniqueId;
304 Объявляет — FString StringGuid;
305 Вызывает Message.Read(TEXT("GUID"), StringGuid)
306 Вызывает FGuid::Parse(StringGuid, UniqueId)
307 Объявляет — TSharedPtr<TArray<uint8>, ESPMode::ThreadSafe> DataCopy = MakeShareable(new TArray<uint8>());
308 Вызывает Message.Read(TEXT("Data"), *DataCopy)
311 Объявляет — auto UpdateTrackableTask = FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveUpdateTrackable_GameThread, UniqueId, DataCopy);
312 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(UpdateTrackableTask, GET_STATID(STAT_ARSystemChannel_Receive), nullptr, ENamedThreads::GameThread)
```

<a id="sym-318789"></a>

## FRemoteSessionARSystemChannel::ReceiveUpdateTrackable_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 315 · function

```
void FRemoteSessionARSystemChannel::ReceiveUpdateTrackable_GameThread(FGuid UniqueId,TSharedPtr<TArray<uint8>,ESPMode::ThreadSafe> DataCopy)
```

AST · строки 315–336

```
317 Вызывает check(IsInGameThread())
319 Объявляет — UARTrackedGeometry* Updated = FARSystemProxy::Get()->GetTrackable(UniqueId);
320 Если (Updated != nullptr)
322   Объявляет — FMemoryReader MemoryReader(*DataCopy, true);
323   Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryReader, true);
324   Вызывает Updated->Serialize(Ar)
326   Вызывает Updated->SetLastUpdateTimestamp(FPlatformTime::Seconds())
328   Вызывает FARSystemProxy::Get()->NotifyUpdated(Updated)
330   Вызывает UE_LOGF(LogRemoteSession, Log, "Updated trackable (%ls) with UniqueId (%ls)", *Updated->GetName(), *UniqueId.ToString())
332 Иначе
334   Вызывает UE_LOGF(LogRemoteSession, Warning, "Couldn't find trackable with UniqueId (%ls)", *UniqueId.ToString())
```

<a id="sym-318790"></a>

## FRemoteSessionARSystemChannel::ReceiveRemoveTrackable

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 338 · function

```
void FRemoteSessionARSystemChannel::ReceiveRemoveTrackable(IBackChannelPacket & Message)
```

AST · строки 338–348

```
340 Объявляет — FGuid UniqueId;
341 Объявляет — FString StringGuid;
342 Вызывает Message.Read(TEXT("GUID"), StringGuid)
343 Вызывает FGuid::Parse(StringGuid, UniqueId)
346 Объявляет — auto RemoveTrackableTask = FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FRemoteSessionARSystemChannel::ReceiveRemoveTrackable_GameThread, UniqueId);
347 Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady(RemoveTrackableTask, GET_STATID(STAT_ARSystemChannel_Receive), nullptr, ENamedThreads::GameThread)
```

<a id="sym-318791"></a>

## FRemoteSessionARSystemChannel::ReceiveRemoveTrackable_GameThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 350 · function

```
void FRemoteSessionARSystemChannel::ReceiveRemoveTrackable_GameThread(FGuid UniqueId)
```

AST · строки 350–357

```
352 Вызывает check(IsInGameThread())
354 Вызывает FARSystemProxy::Get()->RemoveTrackable(UniqueId)
356 Вызывает UE_LOGF(LogRemoteSession, Log, "Removed trackable with UniqueId (%ls)", *UniqueId.ToString())
```

<a id="sym-318792"></a>

## FRemoteSessionARSystemChannel::SendARInitMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 359 · function

```
void FRemoteSessionARSystemChannel::SendARInitMessage()
```

AST · строки 359–378

```
361 Если (Connection.IsValid())
363   Объявляет — UARSessionConfig* Config = UARBlueprintLibrary::GetSessionConfig();
364   Если (Config != nullptr)
366     Объявляет — FString PathName = Config->GetPathName();
367     Объявляет — TArray<FARVideoFormat> SupportedFormats = UARBlueprintLibrary::GetSupportedVideoFormats(Config->GetSessionType());
369     Объявляет — TwoParamMsg<FString, TArray<FARVideoFormat>> MsgParam(PathName, SupportedFormats);
370     Объявляет — TBackChannelSharedPtr<FBackChannelOSCMessage> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(INIT_MESSAGE_ADDRESS);
371     Вызывает Msg->Write(TEXT("Data"),MsgParam.AsData())
373     Вызывает Connection->SendPacket(Msg)
375     Вызывает UE_LOGF(LogRemoteSession, Log, "Sent AR init message with session config (%ls)", *PathName)
```

<a id="sym-318793"></a>

## FRemoteSessionARSystemChannel::SendAddedMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 380 · function

```
void FRemoteSessionARSystemChannel::SendAddedMessage(UARTrackedGeometry * Added)
```

AST · строки 380–397

```
383 Вызывает SerializeBuffer.Reset()
384 Объявляет — FMemoryWriter MemoryWriter(SerializeBuffer, true);
385 Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryWriter, false);
386 Вызывает Added->Serialize(Ar)
388 Объявляет — FString ClassPathName = Added->GetClass()->GetPathName();
390 Объявляет — TBackChannelSharedPtr<FBackChannelOSCMessage> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(ADD_TRACKABLE_MESSAGE_ADDRESS);
392 Вызывает Msg->Write(TEXT("Name"), ClassPathName)
393 Вызывает Msg->Write(TEXT("Data"), SerializeBuffer)
394 Вызывает Connection->SendPacket(Msg)
396 Вызывает UE_LOGF(LogRemoteSession, Log, "Sent trackable added (%ls)", *Added->GetName())
```

<a id="sym-318794"></a>

## FRemoteSessionARSystemChannel::SendUpdatedMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 399 · function

```
void FRemoteSessionARSystemChannel::SendUpdatedMessage(UARTrackedGeometry * Updated)
```

AST · строки 399–416

```
402 Вызывает SerializeBuffer.Reset()
403 Объявляет — FMemoryWriter MemoryWriter(SerializeBuffer, true);
404 Объявляет — FObjectAndNameAsStringProxyArchive Ar(MemoryWriter, false);
405 Вызывает Updated->Serialize(Ar)
407 Объявляет — FString TrackableGuid = Updated->UniqueId.ToString();
409 Объявляет — TBackChannelSharedPtr<FBackChannelOSCMessage> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(UPDATE_TRACKABLE_MESSAGE_ADDRESS);
411 Вызывает Msg->Write(TEXT("GUID"), TrackableGuid)
412 Вызывает Msg->Write(TEXT("Data"), SerializeBuffer)
413 Вызывает Connection->SendPacket(Msg)
415 Вызывает UE_LOGF(LogRemoteSession, Log, "Sent trackable updated (%ls)", *Updated->GetName())
```

<a id="sym-318795"></a>

## FRemoteSessionARSystemChannel::SendRemovedMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 418 · function

```
void FRemoteSessionARSystemChannel::SendRemovedMessage(UARTrackedGeometry * Removed)
```

AST · строки 418–428

```
420 Объявляет — FString TrackableGuid = Removed->UniqueId.ToString();
422 Объявляет — TBackChannelSharedPtr<FBackChannelOSCMessage> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(UPDATE_TRACKABLE_MESSAGE_ADDRESS);
424 Вызывает Msg->Write(TEXT("GUID"), TrackableGuid)
425 Вызывает Connection->SendPacket(Msg)
427 Вызывает UE_LOGF(LogRemoteSession, Log, "Sent trackable removed (%ls)", *Removed->GetName())
```

<a id="sym-318796"></a>

## FRemoteSessionARSystemChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionARSystemChannel.cpp, строка 430 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionARSystemChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection) const
```

AST · строки 430–442

```
432 Объявляет — bool IsSupported = (InMode == ERemoteSessionChannelMode::Read) || UARBlueprintLibrary::IsSessionTypeSupported(EARSessionType::World);
433 Если (IsSupported)
435   Возвращает MakeShared<FRemoteSessionARSystemChannel>(InMode, InConnection)
437 Иначе
439   Вызывает UE_LOGF(LogRemoteSession, Warning, "FRemoteSessionARSystemChannel does not support sending on this platform/device")
441 Возвращает TSharedPtr<IRemoteSessionChannel>()
```

<a id="sym-318797"></a>

## FRemoteSessionChannelRegistry::RegisterChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionChannel.cpp, строка 7 · function

```
void FRemoteSessionChannelRegistry::RegisterChannelFactory(const TCHAR * InChannelName,ERemoteSessionChannelMode InHostMode,TWeakPtr<IRemoteSessionChannelFactoryWorker> InFactory)
```

AST · строки 7–11

```
9 Вызывает RegisteredFactories.Add(InChannelName, InFactory)
10 Вызывает KnownChannels.Emplace(InChannelName, InHostMode)
```

<a id="sym-318798"></a>

## FRemoteSessionChannelRegistry::RemoveChannelFactory

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionChannel.cpp, строка 13 · function

```
void FRemoteSessionChannelRegistry::RemoveChannelFactory(TWeakPtr<IRemoteSessionChannelFactoryWorker> InFactory)
```

AST · строки 13–31

```
19 Перебор — for (auto& It : RegisteredFactories)
21   Если (It.Value == InFactory)
23     Записывает в KnownChannels значение KnownChannels.FilterByPredicate([It](const FRemoteSessionChannelInfo& Item) { return Item.Type == It.Key; })
27     Вызывает RegisteredFactories.Remove(It.Key)
28     Завершает вызов без значения
```

<a id="sym-318799"></a>

## FRemoteSessionChannelRegistry::RemoveChannelFactory::__anone5ec2d900102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionChannel.cpp, строка 23 · function

```
FRemoteSessionChannelRegistry::RemoveChannelFactory::__anone5ec2d900102(const FRemoteSessionChannelInfo& Item)
```

Лямбда AST · строки 23–25

```
23 Захват лямбды — [It]
24 Возвращает Item.Type == It.Key
```

<a id="sym-318800"></a>

## FRemoteSessionChannelRegistry::CreateChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionChannel.cpp, строка 34 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionChannelRegistry::CreateChannel(const FStringView InChannelName,ERemoteSessionChannelMode InMode,TBackChannelSharedPtr<IBackChannelConnection> InConnection)
```

AST · строки 34–52

```
36 Объявляет — FString Name = FString::ConstructFromPtrSize(InChannelName.GetData(), InChannelName.Len());
38 Если (!RegisteredFactories.Contains(Name))
40   Вызывает UE_LOGF(LogRemoteSession, Error, "No factory registered for RemoteSession channel '%ls'", *Name)
41   Возвращает TSharedPtr<IRemoteSessionChannel>()
44 Объявляет — TSharedPtr<IRemoteSessionChannelFactoryWorker> PinnedFactory = RegisteredFactories[Name].Pin();
46 Если (PinnedFactory.IsValid())
48   Возвращает PinnedFactory->Construct(InMode, InConnection)
51 Возвращает TSharedPtr<IRemoteSessionChannel>()
```

<a id="sym-318801"></a>

## FRemoteSessionChannelRegistry::GetRegisteredFactories

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionChannel.cpp, строка 54 · function

```
const TArray<FRemoteSessionChannelInfo> & FRemoteSessionChannelRegistry::GetRegisteredFactories() const
```

Границы Ctags · строки 54–57

```
56 Возвращает KnownChannels
```

<a id="sym-318802"></a>

## FRemoteSessionFrameBufferChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionFrameBufferChannel.cpp, строка 16 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionFrameBufferChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection) const
```

AST · строки 16–45

```
18 Объявляет — TSharedPtr<FRemoteSessionImageChannel> Channel = MakeShared<FRemoteSessionImageChannel>(InMode, InConnection);
20 Если (InMode == ERemoteSessionChannelMode::Write)
22   Объявляет — TSharedPtr<FRemoteSessionFrameBufferImageProvider> ImageProvider = MakeShared<FRemoteSessionFrameBufferImageProvider>(Channel->GetImageSender());
25   Объявляет — const URemoteSessionSettings* Settings = URemoteSessionSettings::StaticClass()->GetDefaultObject<URemoteSessionSettings>();
27   Вызывает ImageProvider->SetCaptureFrameRate(Settings->FrameRate)
28   Вызывает Channel->SetCompressQuality(Settings->ImageQuality)
32   Объявляет — TWeakPtr<SWindow> InputWindow;
33   Объявляет — TWeakPtr<FSceneViewport> SceneViewport;
34   Вызывает FRemoteSessionUtils::FindSceneViewport(InputWindow, SceneViewport)
36   Если (TSharedPtr<FSceneViewport> SceneViewPortPinned = SceneViewport.Pin())
38     Вызывает ImageProvider->SetCaptureViewport(SceneViewPortPinned.ToSharedRef())
42   Вызывает Channel->SetImageProvider(ImageProvider)
44 Возвращает Channel
```

<a id="sym-318803"></a>

## REGISTER_CHANNEL_FACTORY

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionFrameBufferChannel.cpp, строка 48 · prototype

```
REGISTER_CHANNEL_FACTORY(FRemoteSessionFrameBufferChannel,FRemoteSessionFrameBufferChannelFactoryWorker,ERemoteSessionChannelMode::Write)
```

[Одноимённые определения макроса](macros.md#macro-1717)

<a id="sym-318804"></a>

## FRemoteSessionImageChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 30 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionImageChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TBackChannelSharedPtr<IBackChannelConnection> InConnection) const
```

AST · строки 30–33

```
32 Возвращает MakeShared<FRemoteSessionImageChannel>(InMode, InConnection)
```

<a id="sym-318805"></a>

## REGISTER_CHANNEL_FACTORY

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 36 · prototype

```
REGISTER_CHANNEL_FACTORY(FRemoteSessionImageChannel,FRemoteSessionImageChannelFactoryWorker,ERemoteSessionChannelMode::Write)
```

[Одноимённые определения макроса](macros.md#macro-1717)

<a id="sym-318806"></a>

## FRemoteSessionImageChannel::FImageSender::FImageSender

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 39 · function

```
FRemoteSessionImageChannel::FImageSender::FImageSender(TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

Границы Ctags · строки 39–44

```
41 Записывает в Connection значение InConnection
42 Записывает в CompressQuality значение 0
43 Записывает в NumSentImages значение 0
```

<a id="sym-318807"></a>

## FRemoteSessionImageChannel::FImageSender::SetCompressQuality

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 46 · function

```
void FRemoteSessionImageChannel::FImageSender::SetCompressQuality(int32 InQuality)
```

Выполняет присваивание CompressQuality из InQuality. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 46–49

```
48 Записывает в CompressQuality значение InQuality
```

<a id="sym-318808"></a>

## FRemoteSessionImageChannel::FImageSender::SendRawImageToClients

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 51 · function

```
void FRemoteSessionImageChannel::FImageSender::SendRawImageToClients(int32 Width,int32 Height,const TArray<FColor> & ImageData,int32 BytesPerRow)
```

Границы Ctags · строки 51–54

```
53 Вызывает SendRawImageToClients(Width, Height, ImageData.GetData(), ImageData.GetAllocatedSize(), BytesPerRow)
```

<a id="sym-318809"></a>

## FRemoteSessionImageChannel::FImageSender::SendRawImageToClients

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 56 · function

```
void FRemoteSessionImageChannel::FImageSender::SendRawImageToClients(int32 Width,int32 Height,const void * ImageData,int32 AllocatedImageDataSize,int32 BytesPerRow)
```

Границы Ctags · строки 56–90

```
58 Объявляет — static bool SkipImages = FParse::Param(FCommandLine::Get(), TEXT("remote.noimage"));
61 Объявляет — TSharedPtr<IBackChannelConnection, ESPMode::ThreadSafe> LocalConnection = Connection.Pin();
63 Если (LocalConnection.IsValid() && SkipImages == false)
65   Объявляет — const double TimeNow = FPlatformTime::Seconds();
68   Объявляет — IImageWrapperModule* ImageWrapperModule = FModuleManager::GetModulePtr<IImageWrapperModule>(FName("ImageWrapper"));
69   Если (ImageWrapperModule != nullptr)
71     Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule->CreateImageWrapper(EImageFormat::JPEG);
73     Вызывает ImageWrapper->SetRaw(ImageData, AllocatedImageDataSize, Width, Height, ERGBFormat::BGRA, 8, BytesPerRow)
75     Объявляет — const int32 CurrentQuality = QualityMainSetting > 0 ? QualityMainSetting : CompressQuality.Load();
76     Объявляет — const TArray64<uint8> JPGData = ImageWrapper->GetCompressed(CurrentQuality);
78     Объявляет — TBackChannelSharedPtr<FBackChannelOSCMessage> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(TEXT("/Screen"));
80     Вызывает Msg->Write(TEXT("Width"), Width)
81     Вызывает Msg->Write(TEXT("Height"), Height)
82     Вызывает Msg->Write(TEXT("Data"), JPGData)
83     Вызывает Msg->Write(TEXT("ImageCount"), ++NumSentImages)
84     Вызывает LocalConnection->SendPacket(Msg)
86     Вызывает UE_LOGF(LogRemoteSession, VeryVerbose, "Sent image %d in %.02f ms", NumSentImages, (FPlatformTime::Seconds() - TimeNow) * 1000.0)
```

<a id="sym-318810"></a>

## FRemoteSessionImageChannel::FRemoteSessionImageChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 92 · function

```
FRemoteSessionImageChannel::FRemoteSessionImageChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

AST · строки 92–128

```
93 Инициализирует — : IRemoteSessionChannel(InRole, InConnection)
95 Записывает в Connection значение InConnection
96 Записывает в DecodedTextures[0] значение nullptr
97 Записывает в DecodedTextures[1] значение nullptr
98 Записывает в DecodedTextureIndex значение MakeShared<TAtomic<int32>, ESPMode::ThreadSafe>(0)
99 Записывает в Role значение InRole
100 Записывает в LastDecodedImageIndex значение 0
101 Записывает в LastIncomingImageIndex значение 0
103 Записывает в BackgroundThread значение nullptr
104 Записывает в ScreenshotEvent значение nullptr
105 Записывает в ExitRequested значение false
106 Записывает в HaveConfiguredImageProvider значение false
109 Если (Role == ERemoteSessionChannelMode::Read)
111   Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionImageChannel::ReceiveHostImage);
112   Записывает в MessageCallbackHandle значение InConnection->AddRouteDelegate(TEXT("/Screen"), Delegate)
117   Вызывает StartBackgroundThread()
120   Вызывает InConnection->SetBufferSizes(0, 2 * 1024 * 1024)
122 Иначе
125   Вызывает InConnection->SetBufferSizes(2 * 1024 * 1024, 0)
126   Записывает в ImageSender значение MakeShared<FRemoteSessionImageChannel::FImageSender, ESPMode::ThreadSafe>(InConnection)
```

<a id="sym-318811"></a>

## FRemoteSessionImageChannel::~FRemoteSessionImageChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 130 · function

```
FRemoteSessionImageChannel::~FRemoteSessionImageChannel()
```

AST · строки 130–167

```
132 Если (Role == ERemoteSessionChannelMode::Read)
134   Объявляет — TSharedPtr<IBackChannelConnection, ESPMode::ThreadSafe> LocalConnection = Connection.Pin();
135   Если (LocalConnection.IsValid())
138     Вызывает LocalConnection->RemoveRouteDelegate(TEXT("/Screen"), MessageCallbackHandle)
140   Вызывает MessageCallbackHandle.Reset()
142   Вызывает ExitBackgroundThread()
144   Если (ScreenshotEvent)
147     Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(ScreenshotEvent)
148     Записывает в ScreenshotEvent значение nullptr
151   Если (BackgroundThread)
154     Операция — delete BackgroundThread
155     Записывает в BackgroundThread значение nullptr
159 Цикл — for (int32 i = 0; i < 2; i++)
161   Если (DecodedTextures[i])
163     Вызывает DecodedTextures[i]->RemoveFromRoot()
164     Записывает в DecodedTextures[i] значение nullptr
```

<a id="sym-318812"></a>

## FRemoteSessionImageChannel::GetHostScreen

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 169 · function

```
UTexture2D * FRemoteSessionImageChannel::GetHostScreen() const
```

AST · строки 169–172

```
171 Возвращает DecodedTextures[DecodedTextureIndex->Load()]
```

<a id="sym-318813"></a>

## FRemoteSessionImageChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 174 · function

```
void FRemoteSessionImageChannel::Tick(const float InDeltaTime)
```

AST · строки 174–265

```
176 Вызывает INC_DWORD_STAT(STAT_RSTickRate)
178 Если (Role == ERemoteSessionChannelMode::Write)
181   Если (!HaveConfiguredImageProvider && ImageProvider == nullptr)
183     Вызывает SetFramebufferAsImageProvider()
186   Если (ImageProvider)
188     Вызывает ImageProvider->Tick(InDeltaTime)
192 Если (Role == ERemoteSessionChannelMode::Read)
194   Вызывает SCOPE_CYCLE_COUNTER(STAT_RSTextureUpdate)
196   Объявляет — TUniquePtr<FImageData> QueuedImage;
200   Объявляет — FScopeLock ImageLock(&DecodedImageMutex);
201   Если (IncomingDecodedImages.Num())
203     Записывает в QueuedImage значение MoveTemp(IncomingDecodedImages.Last())
204     Записывает в LastDecodedImageIndex значение QueuedImage->ImageIndex
206     Если (IncomingDecodedImages.Num() > 1)
208       Вызывает UE_LOGF(LogRemoteSession, Verbose, "GT: Image %d is ready, discarding %d earlier images", QueuedImage->ImageIndex, IncomingDecodedImages.Num() - 1)
212     Вызывает IncomingDecodedImages.Reset()
217   Если (QueuedImage.IsValid())
219     Объявляет — int32 NextImage = DecodedTextureIndex->Load() == 0 ? 1 : 0;
222     Если (DecodedTextures[NextImage] == nullptr || QueuedImage->Width != DecodedTextures[NextImage]->GetSizeX() || QueuedImage->Height != DecodedTextures[NextImage]->GetSizeY())
224       Вызывает CreateTexture(NextImage, QueuedImage->Width, QueuedImage->Height)
228     Объявляет — FUpdateTextureRegion2D* Region = new FUpdateTextureRegion2D(0, 0, 0, 0, QueuedImage->Width, QueuedImage->Height);
229     Объявляет — TArray<uint8>* TextureData = new TArray<uint8>(MoveTemp(QueuedImage->ImageData));
230     Объявляет — TWeakPtr<TAtomic<int32>, ESPMode::ThreadSafe> DecodedTextureIndexWeaked = DecodedTextureIndex;
233     Объявляет — TFunction<void(uint8*, const FUpdateTextureRegion2D*)> DataCleanupFunc = [DecodedTextureIndexWeaked, NextImage, TextureData](uint8* InTextureData, const FUpdateTextureRegion2D* InRegions) { if (TSharedPtr<TAtomic<int32>, ESPMode::ThreadSafe> DecodedTextureIndexPinned = DecodedTextureIndexWeaked.Pin()) { DecodedTextureIndexPinned->Store(NextImage); } //this is executed later on the render thread, meanwhile TextureData might have changed delete TextureData; delete InRegions; };
245     Вызывает DecodedTextures[NextImage]->UpdateTextureRegions(0, 1, Region, 4 * QueuedImage->Width, sizeof(FColor), TextureData->GetData(), DataCleanupFunc)
247     Объявляет — const double ProcessTime = FPlatformTime::Seconds() - QueuedImage->TimeCreated;
248     Записывает в ReceiveStats.MaxImageProcessTime значение FMath::Max(ReceiveStats.MaxImageProcessTime, ProcessTime)
250     Вызывает UE_LOGF(LogRemoteSession, VeryVerbose, "GT: Uploaded image %d", QueuedImage->ImageIndex)
254   Объявляет — const double TimeNow = FPlatformTime::Seconds();
255   Если (TimeNow - ReceiveStats.LastUpdateTime >= 1.0)
257     Вызывает SET_DWORD_STAT(STAT_RSWaitingFrames, ReceiveStats.FramesWaiting)
258     Вызывает SET_DWORD_STAT(STAT_RSDiscardedFrames, ReceiveStats.FramesSkipped)
259     Вызывает SET_DWORD_STAT(STAT_RSMaxImageProcessTime, int32(ReceiveStats.MaxImageProcessTime * 1000))
261     Записывает в ReceiveStats значение FRemoteSessionImageReceiveStats()
262     Записывает в ReceiveStats.LastUpdateTime значение TimeNow
```

<a id="sym-318814"></a>

## FRemoteSessionImageChannel::Tick::__anon403801d30102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 234 · function

```
FRemoteSessionImageChannel::Tick::__anon403801d30102(uint8* InTextureData, const FUpdateTextureRegion2D* InRegions)
```

Лямбда AST · строки 234–243

```
233 Захват лямбды — [DecodedTextureIndexWeaked, NextImage, TextureData]
235 Если (TSharedPtr<TAtomic<int32>, ESPMode::ThreadSafe> DecodedTextureIndexPinned = DecodedTextureIndexWeaked.Pin())
237   Вызывает DecodedTextureIndexPinned->Store(NextImage)
241 Операция — delete TextureData
242 Операция — delete InRegions
```

<a id="sym-318815"></a>

## FRemoteSessionImageChannel::SetImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 267 · function

```
void FRemoteSessionImageChannel::SetImageProvider(TSharedPtr<IRemoteSessionImageProvider> InImageProvider)
```

AST · строки 267–275

```
269 Если (Role == ERemoteSessionChannelMode::Write)
271   Записывает в ImageProvider значение InImageProvider
274 Записывает в HaveConfiguredImageProvider значение true
```

<a id="sym-318816"></a>

## FRemoteSessionImageChannel::SetFramebufferAsImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 278 · function

```
void FRemoteSessionImageChannel::SetFramebufferAsImageProvider()
```

AST · строки 278–301

```
280 Объявляет — TSharedPtr<FRemoteSessionFrameBufferImageProvider> NewImageProvider = MakeShared<FRemoteSessionFrameBufferImageProvider>(GetImageSender());
283 Объявляет — const URemoteSessionSettings* Settings = URemoteSessionSettings::StaticClass()->GetDefaultObject<URemoteSessionSettings>();
285 Вызывает NewImageProvider->SetCaptureFrameRate(Settings->FrameRate)
286 Вызывает SetCompressQuality(Settings->ImageQuality)
290 Объявляет — TWeakPtr<SWindow> InputWindow;
291 Объявляет — TWeakPtr<FSceneViewport> SceneViewport;
292 Вызывает FRemoteSessionUtils::FindSceneViewport(InputWindow, SceneViewport)
294 Если (TSharedPtr<FSceneViewport> SceneViewPortPinned = SceneViewport.Pin())
296   Вызывает NewImageProvider->SetCaptureViewport(SceneViewPortPinned.ToSharedRef())
300 Вызывает SetImageProvider(NewImageProvider)
```

<a id="sym-318817"></a>

## FRemoteSessionImageChannel::SetCompressQuality

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 305 · function

```
void FRemoteSessionImageChannel::SetCompressQuality(int32 InQuality)
```

AST · строки 305–311

```
307 Если (Role == ERemoteSessionChannelMode::Write)
309   Вызывает ImageSender->SetCompressQuality(InQuality)
```

<a id="sym-318818"></a>

## FRemoteSessionImageChannel::ReceiveHostImage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 313 · function

```
void FRemoteSessionImageChannel::ReceiveHostImage(IBackChannelPacket & Message)
```

AST · строки 313–362

```
315 Вызывает SCOPE_CYCLE_COUNTER(STAT_RSReceiveTime)
317 Объявляет — const double TimeNow = FPlatformTime::Seconds();
319 Объявляет — static double LastReceipt = TimeNow;
321 Объявляет — const double Delta = TimeNow - LastReceipt;
322 Записывает в LastReceipt значение TimeNow
324 Объявляет — TUniquePtr<FImageData> ReceivedImage = MakeUnique<FImageData>();
326 Вызывает Message.Read(TEXT("Width"), ReceivedImage->Width)
327 Вызывает Message.Read(TEXT("Height"), ReceivedImage->Height)
328 Вызывает Message.Read(TEXT("Data"), ReceivedImage->ImageData)
329 Вызывает Message.Read(TEXT("ImageCount"), ReceivedImage->ImageIndex)
330 Записывает в ReceivedImage->TimeCreated значение TimeNow
332 Объявляет — int32 Index = ReceivedImage->ImageIndex;
334 Если (ReceivedImage->Width == 0 || ReceivedImage->Height == 0)
337   Вызывает UE_LOGF(LogRemoteSession, Error, "FRemoteSessionImageChannel: Received zero width/height image. Ignoring!")
338   Завершает вызов без значения
341 Если (ReceivedImage->ImageData.Num() == 0)
343   Вызывает UE_LOGF(LogRemoteSession, Error, "FRemoteSessionImageChannel: Received empty image data. Ignoring!")
344   Завершает вызов без значения
348 Объявляет — FScopeLock Lock(&IncomingImageMutex);
349 Вызывает IncomingEncodedImages.Add(MoveTemp(ReceivedImage))
353 Если (ScreenshotEvent)
355   Вызывает SCOPE_CYCLE_COUNTER(STAT_RSWakeupWait)
358   Вызывает ScreenshotEvent->Trigger()
361 Вызывает UE_LOGF(LogRemoteSession, VeryVerbose, "Received Next Image %d after %.03f secs. %d pending.", Index, Delta, IncomingEncodedImages.Num())
```

<a id="sym-318819"></a>

## FRemoteSessionImageChannel::ProcessIncomingTextures

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 364 · function

```
void FRemoteSessionImageChannel::ProcessIncomingTextures()
```

AST · строки 364–425

```
366 Вызывает SCOPE_CYCLE_COUNTER(STAT_RSDecompressTime)
368 Объявляет — TUniquePtr<FImageData> Image;
369 Объявляет — const double StartTime = FPlatformTime::Seconds();
372 Объявляет — FScopeLock TaskLock(&IncomingImageMutex);
374 Если (IncomingEncodedImages.Num() == 0)
376   Завершает вызов без значения
379 Обновляет ReceiveStats.FramesWaiting операцией += с IncomingEncodedImages.Num()
380 Обновляет ReceiveStats.FramesSkipped операцией += с IncomingEncodedImages.Num() - 1
383 Записывает в Image значение MoveTemp(IncomingEncodedImages.Last())
384 Записывает в LastIncomingImageIndex значение Image->ImageIndex
386 Вызывает IncomingEncodedImages.Reset()
388 Вызывает UE_LOGF(LogRemoteSession, VeryVerbose, "Processing Image %d, discarding %d other pending images", Image->ImageIndex, IncomingEncodedImages.Num() - 1)
392 Объявляет — IImageWrapperModule* ImageWrapperModule = FModuleManager::GetModulePtr<IImageWrapperModule>(FName("ImageWrapper"));
394 Если (ImageWrapperModule != nullptr)
396   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule->CreateImageWrapper(EImageFormat::JPEG);
398   Вызывает ImageWrapper->SetCompressed(Image->ImageData.GetData(), Image->ImageData.Num())
400   Объявляет — TArray64<uint8> RawData;
401   Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, RawData))
403     Объявляет — TUniquePtr<FImageData> QueuedImage = MakeUnique<FImageData>();
404     Записывает в QueuedImage->Width значение Image->Width
405     Записывает в QueuedImage->Height значение Image->Height
406     Записывает в QueuedImage->ImageData значение MoveTemp(RawData)
407     Записывает в QueuedImage->ImageIndex значение Image->ImageIndex
408     Записывает в QueuedImage->TimeCreated значение Image->TimeCreated
411     Объявляет — FScopeLock ImageLock(&DecodedImageMutex);
412     Если (LastDecodedImageIndex > 0 && IncomingDecodedImages.Num() > 1 && IncomingDecodedImages.Last()->ImageIndex > LastDecodedImageIndex)
414       Вызывает IncomingDecodedImages.RemoveSingle(IncomingDecodedImages.Last())
416     Вызывает IncomingDecodedImages.Add(MoveTemp(QueuedImage))
418     Вызывает UE_LOGF(LogRemoteSession, VeryVerbose, "finished decompressing image %d in %.02f ms (%d in queue)", Image->ImageIndex, (FPlatformTime::Seconds() - StartTime) * 1000.0, IncomingEncodedImages.Num())
```

<a id="sym-318820"></a>

## FRemoteSessionImageChannel::CreateTexture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 427 · function

```
void FRemoteSessionImageChannel::CreateTexture(const int32 InSlot,const int32 InWidth,const int32 InHeight)
```

AST · строки 427–441

```
429 Если (DecodedTextures[InSlot])
431   Вызывает DecodedTextures[InSlot]->RemoveFromRoot()
432   Записывает в DecodedTextures[InSlot] значение nullptr
435 Записывает в DecodedTextures[InSlot] значение UTexture2D::CreateTransient(InWidth, InHeight)
437 Вызывает DecodedTextures[InSlot]->AddToRoot()
438 Вызывает DecodedTextures[InSlot]->UpdateResource()
440 Вызывает UE_LOGF(LogRemoteSession, Log, "Created texture in slot %d %dx%d for incoming image", InSlot, InWidth, InHeight)
```

<a id="sym-318821"></a>

## FRemoteSessionImageChannel::StartBackgroundThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 443 · function

```
void FRemoteSessionImageChannel::StartBackgroundThread()
```

AST · строки 443–453

```
445 Вызывает check(BackgroundThread == nullptr)
447 Записывает в ExitRequested значение false
449 Записывает в ScreenshotEvent значение FGenericPlatformProcess::GetSynchEventFromPool(false)
449 Операция — ;
451 Записывает в BackgroundThread значение FRunnableThread::Create(this, TEXT("RemoteSessionFrameBufferThread"), 1024 * 1024, TPri_AboveNormal)
```

<a id="sym-318822"></a>

## FRemoteSessionImageChannel::ExitBackgroundThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 455 · function

```
void FRemoteSessionImageChannel::ExitBackgroundThread()
```

AST · строки 455–468

```
457 Записывает в ExitRequested значение true
459 Если (ScreenshotEvent)
461   Вызывает ScreenshotEvent->Trigger()
464 Если (BackgroundThread)
466   Вызывает BackgroundThread->WaitForCompletion()
```

<a id="sym-318823"></a>

## FRemoteSessionImageChannel::Run

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionImageChannel.cpp, строка 470 · function

```
uint32 FRemoteSessionImageChannel::Run()
```

AST · строки 470–481

```
472 Цикл с условием — while(!ExitRequested)
475   Вызывает ScreenshotEvent->Wait(1000)
477   Вызывает ProcessIncomingTextures()
480 Возвращает 0
```

<a id="sym-318824"></a>

## FRemoteSessionInputChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 16 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionInputChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection) const
```

AST · строки 16–29

```
18 Объявляет — TSharedPtr<FRemoteSessionInputChannel> Channel = MakeShared<FRemoteSessionInputChannel>(InMode, InConnection);
19 Если (InMode == ERemoteSessionChannelMode::Read)
21   Объявляет — TWeakPtr<SWindow> InputWindow;
22   Объявляет — TWeakPtr<FSceneViewport> SceneViewport;
23   Вызывает FRemoteSessionUtils::FindSceneViewport(InputWindow, SceneViewport)
25   Вызывает Channel->SetPlaybackWindow(InputWindow, SceneViewport)
28 Возвращает Channel
```

<a id="sym-318825"></a>

## REGISTER_CHANNEL_FACTORY

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 32 · prototype

```
REGISTER_CHANNEL_FACTORY(FRemoteSessionInputChannel,FRemoteSessionInputChannelFactoryWorker,ERemoteSessionChannelMode::Read)
```

[Одноимённые определения макроса](macros.md#macro-1717)

<a id="sym-318826"></a>

## FRemoteSessionInputChannel::FRemoteSessionInputChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 39 · function

```
FRemoteSessionInputChannel::FRemoteSessionInputChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

AST · строки 39–70

```
40 Инициализирует — : IRemoteSessionChannel(InRole, InConnection)
43 Записывает в Connection значение InConnection
44 Записывает в Role значение InRole
48 Если (Role == ERemoteSessionChannelMode::Write)
52   Записывает в DefaultHandler значение FSlateApplication::Get().GetPlatformApplication()->GetMessageHandler()
54   Записывает в RecordingHandler значение MakeShared<FRecordingMessageHandler>(DefaultHandler)
55   Вызывает RecordingHandler->SetRecordingHandler(this)
57   Вызывает FSlateApplication::Get().GetPlatformApplication()->SetMessageHandler(RecordingHandler.ToSharedRef())
59 Иначе
61   Объявляет — TSharedPtr<FGenericApplicationMessageHandler> TargetHandler = FSlateApplication::Get().GetPlatformApplication()->GetMessageHandler();
63   Записывает в PlaybackHandler значение MakeShared<FRecordingMessageHandler>(TargetHandler)
65   Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionInputChannel::OnRemoteMessage);
66   Записывает в MessageCallbackHandle значение Connection->AddRouteDelegate(TEXT("/MessageHandler/"), Delegate)
```

<a id="sym-318827"></a>

## FRemoteSessionInputChannel::~FRemoteSessionInputChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 72 · function

```
FRemoteSessionInputChannel::~FRemoteSessionInputChannel()
```

AST · строки 72–92

```
74 Если (Role == ERemoteSessionChannelMode::Read)
77   Вызывает Connection->RemoveRouteDelegate(TEXT("/MessageHandler/"), MessageCallbackHandle)
78   Вызывает MessageCallbackHandle.Reset()
82 Если (DefaultHandler.IsValid() && FSlateApplication::IsInitialized())
84   Вызывает FSlateApplication::Get().GetPlatformApplication()->SetMessageHandler(DefaultHandler.ToSharedRef())
88 Если (RecordingHandler.IsValid())
90   Вызывает RecordingHandler->SetRecordingHandler(nullptr)
```

<a id="sym-318828"></a>

## FRemoteSessionInputChannel::SetPlaybackWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 95 · function

```
void FRemoteSessionInputChannel::SetPlaybackWindow(TWeakPtr<SWindow> InWindow,TWeakPtr<FSceneViewport> InViewport)
```

AST · строки 95–101

```
97 Если (PlaybackHandler.IsValid())
99   Вызывает PlaybackHandler->SetPlaybackWindow(InWindow, InViewport)
```

<a id="sym-318829"></a>

## FRemoteSessionInputChannel::TryRouteTouchMessageToWidget

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 103 · function

```
void FRemoteSessionInputChannel::TryRouteTouchMessageToWidget(bool bRouteMessageToWidget)
```

AST · строки 103–109

```
105 Если (PlaybackHandler.IsValid())
107   Вызывает PlaybackHandler->TryRouteTouchMessageToWidget(bRouteMessageToWidget)
```

<a id="sym-318830"></a>

## FRemoteSessionInputChannel::GetOnRouteTouchDownToWidgetFailedDelegate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 111 · function

```
FOnRouteTouchDownToWidgetFailedDelegate * FRemoteSessionInputChannel::GetOnRouteTouchDownToWidgetFailedDelegate()
```

AST · строки 111–120

```
113 Если (PlaybackHandler)
115   Возвращает &PlaybackHandler->GetOnRouteTouchDownToWidgetFailedDelegate()
119 Возвращает nullptr
```

<a id="sym-318831"></a>

## FRemoteSessionInputChannel::SetInputRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 122 · function

```
void FRemoteSessionInputChannel::SetInputRect(const FVector2D & TopLeft,const FVector2D & Extents)
```

AST · строки 122–128

```
124 Если (RecordingHandler.IsValid())
126   Вызывает RecordingHandler->SetInputRect(TopLeft, Extents)
```

<a id="sym-318832"></a>

## FRemoteSessionInputChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 130 · function

```
void FRemoteSessionInputChannel::Tick(const float InDeltaTime)
```

AST · строки 130–152

```
133 Если (Role == ERemoteSessionChannelMode::Read)
135   Объявляет — bool bBlockInput = RemoteSessionVars::BlockLocalInput->GetInt() > 0;
137   Если (bBlockInput && !PlaybackHandler->IsConsumingInput())
139     Вызывает PlaybackHandler->SetConsumeInput(true)
141   Иначе
141     Если (!bBlockInput && PlaybackHandler->IsConsumingInput())
143       Вызывает PlaybackHandler->SetConsumeInput(false)
146   Вызывает PlaybackHandler->Tick(InDeltaTime)
148 Иначе
150   Вызывает RecordingHandler->Tick(InDeltaTime)
```

<a id="sym-318833"></a>

## FRemoteSessionInputChannel::RecordMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 154 · function

```
void FRemoteSessionInputChannel::RecordMessage(const TCHAR * MsgName,const TArray<uint8> & Data)
```

AST · строки 154–167

```
156 Если (Connection.IsValid())
159   Объявляет — FString Path = FString::Printf(TEXT("/MessageHandler/%s"), MsgName);
161   Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Packet = Connection->CreatePacket();
162   Вызывает Packet->SetPath(*Path)
163   Вызывает Packet->Write(TEXT("Data"), Data)
165   Вызывает Connection->SendPacket(Packet)
```

<a id="sym-318834"></a>

## FRemoteSessionInputChannel::OnRemoteMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionInputChannel.cpp, строка 169 · function

```
void FRemoteSessionInputChannel::OnRemoteMessage(IBackChannelPacket & Message)
```

AST · строки 169–178

```
171 Объявляет — FString MessageName = Message.GetPath();
172 Вызывает MessageName.RemoveFromStart(TEXT("/MessageHandler/"))
174 Объявляет — TArray<uint8> MsgData;
175 Вызывает Message.Read(TEXT("Data"), MsgData)
177 Вызывает PlaybackHandler->PlayMessage(*MessageName, MoveTemp(MsgData))
```

<a id="sym-318835"></a>

## FRemoteSessionLiveLinkChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 25 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionLiveLinkChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TBackChannelSharedPtr<IBackChannelConnection> InConnection) const
```

AST · строки 25–28

```
27 Возвращает MakeShared<FRemoteSessionLiveLinkChannel>(InMode, InConnection)
```

<a id="sym-318836"></a>

## REGISTER_CHANNEL_FACTORY

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 32 · prototype

```
REGISTER_CHANNEL_FACTORY(FRemoteSessionLiveLinkChannel,FRemoteSessionLiveLinkChannelFactoryWorker,ERemoteSessionChannelMode::Read)
```

[Одноимённые определения макроса](macros.md#macro-1717)

<a id="sym-318837"></a>

## FRemoteSessionLiveLinkChannel::FRemoteSessionLiveLinkChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 36 · function

```
FRemoteSessionLiveLinkChannel::FRemoteSessionLiveLinkChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

AST · строки 36–43

```
37 Инициализирует — : IRemoteSessionChannel(InRole, InConnection) , Connection(InConnection) , Role(InRole)
41 Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionLiveLinkChannel::ReceiveLiveLinkHello);
42 Записывает в RouteHandle значение InConnection->AddRouteDelegate(LL_MESSAGE_ADDRESS, Delegate)
```

<a id="sym-318838"></a>

## FRemoteSessionLiveLinkChannel::~FRemoteSessionLiveLinkChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 46 · function

```
FRemoteSessionLiveLinkChannel::~FRemoteSessionLiveLinkChannel()
```

AST · строки 46–53

```
48 Если (Role == ERemoteSessionChannelMode::Read)
51   Вызывает Connection->RemoveRouteDelegate(LL_MESSAGE_ADDRESS, RouteHandle)
```

<a id="sym-318839"></a>

## FRemoteSessionLiveLinkChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 55 · function

```
void FRemoteSessionLiveLinkChannel::Tick(const float InDeltaTime)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-318840"></a>

## FRemoteSessionLiveLinkChannel::SendLiveLinkHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 60 · function

```
void FRemoteSessionLiveLinkChannel::SendLiveLinkHello(const FStringView InSubjectName)
```

AST · строки 60–70

```
62 Если (Connection.IsValid())
64   Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(LL_MESSAGE_ADDRESS);
65   Вызывает Msg->Write(TEXT("SubjectName"), *FString(InSubjectName))
66   Вызывает Connection->SendPacket(Msg)
68   Вызывает UE_LOGF(LogRemoteSession, Log, "Sent LiveLinkHello for %ls", *FString(InSubjectName))
```

<a id="sym-318841"></a>

## FRemoteSessionLiveLinkChannel::ReceiveLiveLinkHello

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 72 · function

```
void FRemoteSessionLiveLinkChannel::ReceiveLiveLinkHello(IBackChannelPacket & Message)
```

AST с фрагментами · строки 72–103

```
74 Объявляет — FString SubjectName;
75 Вызывает Message.Read(TEXT("SubjectName"), SubjectName)
77 Вызывает AsyncTask(ENamedThreads::GameThread, [SubjectName] { UE_LOGF(LogRemoteSession, Log, "Received LiveLinkHello for %ls", *FString(SubjectName)); #if 0 IModularFeatures& ModularFeatures = IModularFeatures::Get(); Connection-> if (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName)) { ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName); TSharedPtr<FLiveLinkMessageBusSource> NewSource = MakeShared<FLiveLinkMessageBusSource>(FText::FromString(SubjectName), FText::FromString(Provider.MachineName), Provider.Address, 0); FGuid NewSourceGuid = LiveLinkClient->AddSource(NewSource); if (NewSourceGuid.IsValid()) { if (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(NewSourceGuid)) { Settings->ConnectionString = ULiveLinkMessageBusSourceFactory::CreateConnectionString(Provider); Settings->Factory = ULiveLinkMessageBusSourceFactory::StaticClass(); } } SourceHandle.SetSourcePointer(NewSource); } #endif })
```

<a id="sym-318842"></a>

## FRemoteSessionLiveLinkChannel::ReceiveLiveLinkHello::__anonadbd61ee0102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionLiveLinkChannel.cpp, строка 78 · function

```
FRemoteSessionLiveLinkChannel::ReceiveLiveLinkHello::__anonadbd61ee0102
```

Лямбда AST с фрагментами · строки 78–102

```
77 Захват лямбды — [SubjectName]
79 Вызывает UE_LOGF(LogRemoteSession, Log, "Received LiveLinkHello for %ls", *FString(SubjectName))
81 Ветка препроцессора — #if 0
82   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
84   Вызывает Connection-> if (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
88   Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
89   Объявляет — TSharedPtr<FLiveLinkMessageBusSource> NewSource = MakeShared<FLiveLinkMessageBusSource>(FText::FromString(SubjectName), FText::FromString(Provider.MachineName), Provider.Address, 0);
90   Объявляет — FGuid NewSourceGuid = LiveLinkClient->AddSource(NewSource);
91   Если (NewSourceGuid.IsValid())
93     Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(NewSourceGuid))
95       Записывает в Settings->ConnectionString значение ULiveLinkMessageBusSourceFactory::CreateConnectionString(Provider)
96       Записывает в Settings->Factory значение ULiveLinkMessageBusSourceFactory::StaticClass()
99   Вызывает SourceHandle.SetSourcePointer(NewSource)
```

<a id="sym-318843"></a>

## FRemoteSessionXRTrackingChannelFactoryWorker::Construct

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 21 · function

```
TSharedPtr<IRemoteSessionChannel> FRemoteSessionXRTrackingChannelFactoryWorker::Construct(ERemoteSessionChannelMode InMode,TBackChannelSharedPtr<IBackChannelConnection> InConnection) const
```

AST · строки 21–33

```
23 Объявляет — bool IsSupported = (InMode == ERemoteSessionChannelMode::Read) || UARBlueprintLibrary::IsSessionTypeSupported(EARSessionType::Orientation);
24 Если (IsSupported)
26   Возвращает MakeShared<FRemoteSessionXRTrackingChannel>(InMode, InConnection)
28 Иначе
30   Вызывает UE_LOGF(LogRemoteSession, Warning, "FRemoteSessionXRTrackingChannel does not support sending on this platform/device")
32 Возвращает TSharedPtr<IRemoteSessionChannel>()
```

<a id="sym-318844"></a>

## REGISTER_CHANNEL_FACTORY

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 37 · prototype

```
REGISTER_CHANNEL_FACTORY(FRemoteSessionXRTrackingChannel,FRemoteSessionXRTrackingChannelFactoryWorker,ERemoteSessionChannelMode::Read)
```

[Одноимённые определения макроса](macros.md#macro-1717)

<a id="sym-318845"></a>

## FXRTrackingProxy::EnumerateTrackedDevices

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 39 · function

```
bool FXRTrackingProxy::EnumerateTrackedDevices(TArray<int32> & OutDevices,EXRTrackedDeviceType Type)
```

AST · строки 39–48

```
41 Если (Type == EXRTrackedDeviceType::Any || Type == EXRTrackedDeviceType::HeadMountedDisplay)
43   Объявляет — static const int32 DeviceId = IXRTrackingSystem::HMDDeviceId;
44   Вызывает OutDevices.Add(DeviceId)
45   Возвращает true
47 Возвращает false
```

<a id="sym-318846"></a>

## FXRTrackingProxy::GetCurrentPose

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 50 · function

```
bool FXRTrackingProxy::GetCurrentPose(int32 DeviceId,FQuat & OutOrientation,FVector & OutPosition)
```

AST · строки 50–55

```
52 Записывает в OutOrientation значение CachedTrackingToWorld.GetRotation()
53 Записывает в OutPosition значение CachedTrackingToWorld.GetLocation()
54 Возвращает true
```

<a id="sym-318847"></a>

## FXRTrackingProxy::GetSystemName

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 57 · function

```
FName FXRTrackingProxy::GetSystemName() const
```

AST · строки 57–61

```
59 Объявляет — static const FName RemoteSessionXRTrackingProxyName(TEXT("RemoteSessionXRTrackingProxy"));
60 Возвращает RemoteSessionXRTrackingProxyName
```

<a id="sym-318848"></a>

## FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 65 · function

```
FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection)
```

AST · строки 65–72

```
66 Инициализирует — : IRemoteSessionChannel(InRole, InConnection) , Connection(InConnection) , Role(InRole) , ARSystemSupport(nullptr)
71 Вызывает Init()
```

<a id="sym-318849"></a>

## FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 74 · function

```
FRemoteSessionXRTrackingChannel::FRemoteSessionXRTrackingChannel(ERemoteSessionChannelMode InRole,TSharedPtr<IBackChannelConnection,ESPMode::ThreadSafe> InConnection,IARSystemSupport * InARSystemSupport)
```

AST · строки 74–81

```
75 Инициализирует — : IRemoteSessionChannel(InRole, InConnection) , Connection(InConnection) , Role(InRole) , ARSystemSupport(InARSystemSupport)
80 Вызывает Init()
```

<a id="sym-318850"></a>

## FRemoteSessionXRTrackingChannel::~FRemoteSessionXRTrackingChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 83 · function

```
FRemoteSessionXRTrackingChannel::~FRemoteSessionXRTrackingChannel()
```

AST · строки 83–99

```
85 Если (Role == ERemoteSessionChannelMode::Read)
88   Вызывает Connection->RemoveRouteDelegate(MESSAGE_ADDRESS, MessageCallbackHandle)
90   Если (GEngine != nullptr)
93     Записывает в GEngine->XRSystem значение XRSystem
97 Записывает в XRSystem значение nullptr
98 Записывает в ProxyXRSystem значение nullptr
```

<a id="sym-318851"></a>

## FRemoteSessionXRTrackingChannel::Init

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 101 · function

```
void FRemoteSessionXRTrackingChannel::Init()
```

AST · строки 101–128

```
104 Записывает в XRSystem значение GEngine->XRSystem
106 Если (Role == ERemoteSessionChannelMode::Read)
109   Записывает в ProxyXRSystem значение MakeShared<FXRTrackingProxy, ESPMode::ThreadSafe>(ARSystemSupport)
110   Записывает в GEngine->XRSystem значение ProxyXRSystem
112   Объявляет — auto Delegate = FBackChannelRouteDelegate::FDelegate::CreateRaw(this, &FRemoteSessionXRTrackingChannel::ReceiveXRTracking);
113   Записывает в MessageCallbackHandle значение Connection->AddRouteDelegate(MESSAGE_ADDRESS, Delegate)
118 Иначе
120   Ветка препроцессора — #if PLATFORM_IOS
121     Если (UARBlueprintLibrary::GetARSessionStatus().Status != EARSessionStatus::Running)
123       Объявляет — UARSessionConfig* Config = NewObject<UARSessionConfig>();
124       Вызывает UARBlueprintLibrary::StartARSession(Config)
```

<a id="sym-318852"></a>

## FRemoteSessionXRTrackingChannel::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 130 · function

```
void FRemoteSessionXRTrackingChannel::Tick(const float InDeltaTime)
```

AST · строки 130–137

```
133 Если (Role == ERemoteSessionChannelMode::Write)
135   Вызывает SendXRTracking()
```

<a id="sym-318853"></a>

## FRemoteSessionXRTrackingChannel::SendXRTracking

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 139 · function

```
void FRemoteSessionXRTrackingChannel::SendXRTracking()
```

AST · строки 139–169

```
141 Если (Connection.IsValid())
143   Если (XRSystem.IsValid() && XRSystem->IsTracking(IXRTrackingSystem::HMDDeviceId))
145     Объявляет — FVector Location;
146     Объявляет — FQuat Orientation;
147     Если (XRSystem->GetCurrentPose(IXRTrackingSystem::HMDDeviceId, Orientation, Location))
149       Объявляет — FRotator Rotation(Orientation);
151       Объявляет — TwoParamMsg<FVector, FRotator> MsgParam(Location, Rotation);
152       Объявляет — TBackChannelSharedPtr<IBackChannelPacket> Msg = MakeShared<FBackChannelOSCMessage, ESPMode::ThreadSafe>(MESSAGE_ADDRESS);
153       Вызывает Msg->Write(TEXT("XRData"), MsgParam.AsData())
155       Вызывает Connection->SendPacket(Msg)
157       Вызывает UE_LOGF(LogRemoteSession, VeryVerbose, "Sent Rotation (%.02f,%.02f,%.02f)", Rotation.Pitch,Rotation.Yaw,Rotation.Roll)
159     Иначе
161       Вызывает UE_LOGF(LogRemoteSession, Warning, "Failed to get XRPose")
164   Иначе
166     Вызывает UE_LOGF(LogRemoteSession, Warning, "XR Tracking not available to send")
```

<a id="sym-318854"></a>

## FRemoteSessionXRTrackingChannel::ReceiveXRTracking

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 171 · function

```
void FRemoteSessionXRTrackingChannel::ReceiveXRTracking(IBackChannelPacket & Message)
```

AST · строки 171–198

```
173 Если (!ProxyXRSystem.IsValid())
175   Вызывает UE_LOGF(LogRemoteSession, Warning, "XRProxy is invalid. Cannot receive pose")
176   Завершает вызов без значения
179 Объявляет — TUniquePtr<TArray<uint8>> DataCopy = MakeUnique<TArray<uint8>>();
180 Объявляет — TWeakPtr<IXRTrackingSystem, ESPMode::ThreadSafe> TaskXRSystem = ProxyXRSystem;
182 Вызывает Message.Read(TEXT("XRData"), *DataCopy)
184 Вызывает AsyncTask(ENamedThreads::GameThread, [TaskXRSystem, DataCopy=MoveTemp(DataCopy)] { TSharedPtr<IXRTrackingSystem, ESPMode::ThreadSafe> TaskXRSystemPinned = TaskXRSystem.Pin(); if (TaskXRSystemPinned) { FMemoryReader Ar(*DataCopy); TwoParamMsg<FVector, FRotator> MsgParam(Ar); UE_LOGF(LogRemoteSession, VeryVerbose, "Received Rotation (%.02f,%.02f,%.02f)", MsgParam.Param2.Pitch, MsgParam.Param2.Yaw, MsgParam.Param2.Roll); FTransform NewTransform(MsgParam.Param2, MsgParam.Param1); TaskXRSystemPinned->UpdateTrackingToWorldTransform(NewTransform); } })
```

<a id="sym-318855"></a>

## FRemoteSessionXRTrackingChannel::ReceiveXRTracking::__anon6dc0470d0102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/Channels/RemoteSessionXRTrackingChannel.cpp, строка 185 · function

```
FRemoteSessionXRTrackingChannel::ReceiveXRTracking::__anon6dc0470d0102
```

Лямбда AST · строки 185–197

```
184 Захват лямбды — [TaskXRSystem, DataCopy=MoveTemp(DataCopy)]
186 Объявляет — TSharedPtr<IXRTrackingSystem, ESPMode::ThreadSafe> TaskXRSystemPinned = TaskXRSystem.Pin();
187 Если (TaskXRSystemPinned)
189   Объявляет — FMemoryReader Ar(*DataCopy);
190   Объявляет — TwoParamMsg<FVector, FRotator> MsgParam(Ar);
192   Вызывает UE_LOGF(LogRemoteSession, VeryVerbose, "Received Rotation (%.02f,%.02f,%.02f)", MsgParam.Param2.Pitch, MsgParam.Param2.Yaw, MsgParam.Param2.Roll)
194   Объявляет — FTransform NewTransform(MsgParam.Param2, MsgParam.Param1);
195   Вызывает TaskXRSystemPinned->UpdateTrackingToWorldTransform(NewTransform)
```

<a id="sym-318856"></a>

## FRemoteSessionFrameBufferImageProvider::FRemoteSessionFrameBufferImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 28 · function

```
FRemoteSessionFrameBufferImageProvider::FRemoteSessionFrameBufferImageProvider(TSharedPtr<FRemoteSessionImageChannel::FImageSender,ESPMode::ThreadSafe> InImageSender)
```

AST · строки 28–34

```
30 Записывает в ImageSender значение InImageSender
31 Записывает в LastSentImageTime значение 0.0
32 Записывает в ViewportResized значение false
33 Записывает в NumDecodingTasks значение MakeShared<FThreadSafeCounter, ESPMode::ThreadSafe>()
```

<a id="sym-318857"></a>

## FRemoteSessionFrameBufferImageProvider::~FRemoteSessionFrameBufferImageProvider

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 36 · function

```
FRemoteSessionFrameBufferImageProvider::~FRemoteSessionFrameBufferImageProvider()
```

AST · строки 36–47

```
38 Если (TSharedPtr<FSceneViewport> PreviousSceneViewportPinned = SceneViewport.Pin())
40   Вызывает PreviousSceneViewportPinned->SetOnSceneViewportResizeDel(FOnSceneViewportResize())
42 Если (TSharedPtr<SWindow> SceneViewportWindowPin = SceneViewportWindow.Pin())
44   Вызывает SceneViewportWindowPin->GetOnWindowClosedEvent().RemoveAll(this)
46 Вызывает ReleaseFrameGrabber()
```

<a id="sym-318858"></a>

## FRemoteSessionFrameBufferImageProvider::ReleaseFrameGrabber

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 49 · function

```
void FRemoteSessionFrameBufferImageProvider::ReleaseFrameGrabber()
```

AST · строки 49–56

```
51 Если (FrameGrabber.IsValid())
53   Вызывает FrameGrabber->Shutdown()
54   Записывает в FrameGrabber значение nullptr
```

<a id="sym-318859"></a>

## FRemoteSessionFrameBufferImageProvider::SetCaptureFrameRate

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 58 · function

```
void FRemoteSessionFrameBufferImageProvider::SetCaptureFrameRate(int32 InFramerate)
```

AST · строки 58–65

```
61 Если (FramerateSetting == 0)
63   Вызывает CVarFramerateOverride->Set(InFramerate)
```

<a id="sym-318860"></a>

## FRemoteSessionFrameBufferImageProvider::SetCaptureViewport

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 67 · function

```
void FRemoteSessionFrameBufferImageProvider::SetCaptureViewport(TSharedRef<FSceneViewport> Viewport)
```

AST · строки 67–94

```
69 Если (Viewport != SceneViewport)
71   Если (TSharedPtr<FSceneViewport> PreviousSceneViewportPinned = SceneViewport.Pin())
73     Вызывает PreviousSceneViewportPinned->SetOnSceneViewportResizeDel(FOnSceneViewportResize())
75   Если (TSharedPtr<SWindow> SceneViewportWindowPin = SceneViewportWindow.Pin())
77     Вызывает SceneViewportWindowPin->GetOnWindowClosedEvent().RemoveAll(this)
80   Вызывает SceneViewportWindow.Reset()
81   Записывает в SceneViewport значение Viewport
83   Если (TSharedPtr<SWindow> Window = Viewport->FindWindow())
85     Записывает в SceneViewportWindow значение Window
86     Вызывает Window->GetOnWindowClosedEvent().AddRaw(this, &FRemoteSessionFrameBufferImageProvider::OnWindowClosedEvent)
89   Вызывает CreateFrameGrabber(Viewport)
92   Вызывает Viewport->SetOnSceneViewportResizeDel(FOnSceneViewportResize::CreateRaw(this, &FRemoteSessionFrameBufferImageProvider::OnViewportResized))
```

<a id="sym-318861"></a>

## FRemoteSessionFrameBufferImageProvider::OnWindowClosedEvent

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 96 · function

```
void FRemoteSessionFrameBufferImageProvider::OnWindowClosedEvent(const TSharedRef<SWindow> &)
```

AST · строки 96–100

```
98 Вызывает ReleaseFrameGrabber()
99 Вызывает SceneViewport.Reset()
```

<a id="sym-318862"></a>

## FRemoteSessionFrameBufferImageProvider::CreateFrameGrabber

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 102 · function

```
void FRemoteSessionFrameBufferImageProvider::CreateFrameGrabber(TSharedRef<FSceneViewport> Viewport)
```

AST · строки 102–119

```
104 Вызывает ReleaseFrameGrabber()
107 Объявляет — FIntPoint FrameGrabberSize = Viewport->GetSize();
108 Если (FrameGrabberResX > 0)
110   Записывает в FrameGrabberSize.X значение FrameGrabberResX
112 Если (FrameGrabberResY > 0)
114   Записывает в FrameGrabberSize.Y значение FrameGrabberResY
117 Записывает в FrameGrabber значение MakeShared<FFrameGrabber>(Viewport, FrameGrabberSize)
118 Вызывает FrameGrabber->StartCapturingFrames()
```

<a id="sym-318863"></a>

## FRemoteSessionFrameBufferImageProvider::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 121 · function

```
void FRemoteSessionFrameBufferImageProvider::Tick(const float InDeltaTime)
```

AST · строки 121–215

```
123 Объявляет — const int kMaxPendingFrames = 1;
125 Объявляет — const double TimeNow = FPlatformTime::Seconds();
126 Объявляет — const double ElapsedImageTimeMS = (TimeNow - LastSentImageTime) * 1000;
127 Объявляет — const int32 DesiredFrameTimeMS = 1000 / FramerateSetting;
129 Если (ElapsedImageTimeMS < DesiredFrameTimeMS)
131   Завершает вызов без значения
134 Если (TimeNow - CaptureStats.LastUpdateTime >= 1.0)
136   Вызывает SET_DWORD_STAT(STAT_RSCaptureCount, CaptureStats.FramesCaptured)
137   Вызывает SET_DWORD_STAT(STAT_RSSkippedFrames, CaptureStats.FramesSkipped)
139   Записывает в CaptureStats значение FRemoteSesstionImageCaptureStats()
140   Записывает в CaptureStats.LastUpdateTime значение TimeNow
143 Вызывает SCOPE_CYCLE_COUNTER(STAT_RSCaptureTime)
145 Если (FrameGrabber.IsValid())
147   Если (ViewportResized)
149     Вызывает ReleaseFrameGrabber()
150     Если (TSharedPtr<FSceneViewport> SceneViewportPinned = SceneViewport.Pin())
152       Вызывает CreateFrameGrabber(SceneViewportPinned.ToSharedRef())
154     Записывает в ViewportResized значение false
157   Если (FrameGrabber)
159     Вызывает FrameGrabber->CaptureThisFrame(FFramePayloadPtr())
161     Объявляет — TArray<FCapturedFrameData> Frames = FrameGrabber->GetCapturedFrames();
163     Если (Frames.Num())
166       Если (NumDecodingTasks->GetValue() <= kMaxPendingFrames)
168         Вызывает NumDecodingTasks->Increment()
170         Операция — CaptureStats.FramesCaptured++
172         Объявляет — FCapturedFrameData& LastFrame = Frames.Last();
173         Объявляет — FIntPoint Size = LastFrame.BufferSize;
174         Объявляет — TArray<FColor> ColorData = MoveTemp(LastFrame.ColorBuffer);
175         Объявляет — TWeakPtr<FThreadSafeCounter, ESPMode::ThreadSafe> WeakNumDecodingTasks = NumDecodingTasks;
176         Объявляет — TWeakPtr<FRemoteSessionImageChannel::FImageSender, ESPMode::ThreadSafe> WeakImageSender = ImageSender;
178         Вызывает AsyncTask(ENamedThreads::AnyHiPriThreadHiPriTask, [WeakNumDecodingTasks, WeakImageSender, Size, ColorData=MoveTemp(ColorData)]() mutable { SCOPE_CYCLE_COUNTER(STAT_RSCompressTime); if (WeakImageSender.IsValid()) { if (TSharedPtr<FThreadSafeCounter, ESPMode::ThreadSafe> NumDecodingTasksPinned = WeakNumDecodingTasks.Pin()) { for (FColor& Color : ColorData) { Color.A = 255; } if (TSharedPtr<FRemoteSessionImageChannel::FImageSender, ESPMode::ThreadSafe> ImageSenderPinned = WeakImageSender.Pin()) { ImageSenderPinned->SendRawImageToClients(Size.X, Size.Y, ColorData.GetData(), ColorData.GetAllocatedSize()); } NumDecodingTasksPinned->Decrement(); } } })
202       Иначе
204         Операция — CaptureStats.FramesSkipped++
207       Записывает в LastSentImageTime значение FPlatformTime::Seconds()
209     Иначе
211       Операция — CaptureStats.FramesSkipped++
```

<a id="sym-318864"></a>

## FRemoteSessionFrameBufferImageProvider::Tick::__anonf039303f0102

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 179 · function

```
FRemoteSessionFrameBufferImageProvider::Tick::__anonf039303f0102()
```

Лямбда AST · строки 179–200

```
178 Захват лямбды — [WeakNumDecodingTasks, WeakImageSender, Size, ColorData=MoveTemp(ColorData)]
180 Вызывает SCOPE_CYCLE_COUNTER(STAT_RSCompressTime)
182 Если (WeakImageSender.IsValid())
184   Если (TSharedPtr<FThreadSafeCounter, ESPMode::ThreadSafe> NumDecodingTasksPinned = WeakNumDecodingTasks.Pin())
186     Перебор — for (FColor& Color : ColorData)
188       Записывает в Color.A значение 255
191     Если (TSharedPtr<FRemoteSessionImageChannel::FImageSender, ESPMode::ThreadSafe> ImageSenderPinned = WeakImageSender.Pin())
193       Вызывает ImageSenderPinned->SendRawImageToClients(Size.X, Size.Y, ColorData.GetData(), ColorData.GetAllocatedSize())
196     Вызывает NumDecodingTasksPinned->Decrement()
```

<a id="sym-318865"></a>

## FRemoteSessionFrameBufferImageProvider::OnViewportResized

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionFrameBufferImageProvider.cpp, строка 217 · function

```
void FRemoteSessionFrameBufferImageProvider::OnViewportResized(FVector2D NewSize)
```

Выполняет присваивание ViewportResized из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в ViewportResized значение true
```

<a id="sym-318866"></a>

## URemoteSessionMediaOutput::CreateMediaCaptureImpl

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionMediaOutput.cpp, строка 13 · function

```
UMediaCapture * URemoteSessionMediaOutput::CreateMediaCaptureImpl()
```

AST · строки 13–34

```
15 Если (!ImageChannel.IsValid())
17   Объявляет — FRemoteSessionModule& RemoteSession = FModuleManager::GetModuleChecked<FRemoteSessionModule>("RemoteSession");
18   Если (TSharedPtr<IRemoteSessionRole> Host = RemoteSession.GetHost())
20     Если (TSharedPtr<FRemoteSessionImageChannel> FBChannel = Host->GetChannel<FRemoteSessionImageChannel>())
22       Записывает в ImageChannel значение FBChannel
27 Объявляет — URemoteSessionMediaCapture* Result = nullptr;
28 Если (ImageChannel.IsValid())
30   Записывает в Result значение NewObject<URemoteSessionMediaCapture>()
31   Вызывает Result->SetMediaOutput(this)
33 Возвращает Result
```

<a id="sym-318867"></a>

## URemoteSessionMediaOutput::SetImageChannel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionMediaOutput.cpp, строка 36 · function

```
void URemoteSessionMediaOutput::SetImageChannel(TWeakPtr<FRemoteSessionImageChannel> InImageChannel)
```

Выполняет присваивание ImageChannel из InImageChannel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в ImageChannel значение InImageChannel
```

<a id="sym-318868"></a>

## URemoteSessionMediaCapture::OnFrameCaptured_RenderingThread

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionMediaOutput.cpp, строка 41 · function

```
void URemoteSessionMediaCapture::OnFrameCaptured_RenderingThread(const FCaptureBaseData & InBaseData,TSharedPtr<FMediaCaptureUserData,ESPMode::ThreadSafe> InUserData,void * InBuffer,int32 Width,int32 Height,int32 BytesPerRow)
```

AST · строки 41–47

```
43 Если (ImageChannel)
45   Вызывает ImageChannel->GetImageSender()->SendRawImageToClients(Width, Height, InBuffer, BytesPerRow * Height, BytesPerRow)
```

<a id="sym-318869"></a>

## URemoteSessionMediaCapture::InitializeCapture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionMediaOutput.cpp, строка 49 · function

```
bool URemoteSessionMediaCapture::InitializeCapture()
```

AST · строки 49–55

```
51 Вызывает CacheValues()
53 Вызывает SetState(EMediaCaptureState::Capturing)
54 Возвращает true
```

<a id="sym-318870"></a>

## URemoteSessionMediaCapture::CacheValues

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/ImageProviders/RemoteSessionMediaOutput.cpp, строка 57 · function

```
void URemoteSessionMediaCapture::CacheValues()
```

AST · строки 57–61

```
59 Объявляет — URemoteSessionMediaOutput* RemoteSessionMediaOutput = CastChecked<URemoteSessionMediaOutput>(MediaOutput);
60 Записывает в ImageChannel значение RemoteSessionMediaOutput->GetImageChannel().Pin()
```

<a id="sym-318871"></a>

## NoParamMsg::NoParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 9 · function

```
NoParamMsg::NoParamMsg()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-318872"></a>

## NoParamMsg::NoParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 13 · function

```
NoParamMsg::NoParamMsg(FArchive & Ar)
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-318873"></a>

## NoParamMsg::AsData

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 17 · function

```
TArray<uint8> NoParamMsg::AsData()
```

AST · строки 17–21

```
19 Объявляет — FBufferArchive MemAr;
20 Возвращает MoveTemp(MemAr)
```

<a id="sym-318874"></a>

## TwoParamMsg::TwoParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 30 · function

```
TwoParamMsg::TwoParamMsg(FArchive & Ar)
```

AST · строки 30–36

```
32 Записывает в Param1 значение P1()
33 Записывает в Param2 значение P2()
34 Операция — Ar << Param1
35 Операция — Ar << Param2
```

<a id="sym-318875"></a>

## TwoParamMsg::TwoParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 38 · function

```
TwoParamMsg::TwoParamMsg(P1 InParam1,P2 InParam2)
```

AST · строки 38–42

```
40 Записывает в Param1 значение InParam1
41 Записывает в Param2 значение InParam2
```

<a id="sym-318876"></a>

## TwoParamMsg::AsData

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 44 · function

```
TArray<uint8> TwoParamMsg::AsData()
```

AST · строки 44–49

```
46 Объявляет — FBufferArchive MemAr;
47 Операция — MemAr << Param1 << Param2
48 Возвращает MoveTemp(MemAr)
```

<a id="sym-318877"></a>

## ThreeParamMsg::ThreeParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 59 · function

```
ThreeParamMsg::ThreeParamMsg(FArchive & Ar)
```

AST · строки 59–67

```
61 Записывает в Param1 значение P1()
62 Записывает в Param2 значение P2()
63 Записывает в Param3 значение P3()
64 Операция — Ar << Param1
65 Операция — Ar << Param2
66 Операция — Ar << Param3
```

<a id="sym-318878"></a>

## ThreeParamMsg::ThreeParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 69 · function

```
ThreeParamMsg::ThreeParamMsg(P1 InParam1,P2 InParam2,P3 InParam3)
```

AST · строки 69–74

```
71 Записывает в Param1 значение InParam1
72 Записывает в Param2 значение InParam2
73 Записывает в Param3 значение InParam3
```

<a id="sym-318879"></a>

## ThreeParamMsg::AsData

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 76 · function

```
TArray<uint8> ThreeParamMsg::AsData()
```

AST · строки 76–81

```
78 Объявляет — FBufferArchive MemAr;
79 Операция — MemAr << Param1 << Param2 << Param3
80 Возвращает MoveTemp(MemAr)
```

<a id="sym-318880"></a>

## FourParamMsg::FourParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 92 · function

```
FourParamMsg::FourParamMsg(FArchive & Ar)
```

AST · строки 92–102

```
94 Записывает в Param1 значение P1()
95 Записывает в Param2 значение P2()
96 Записывает в Param3 значение P3()
97 Записывает в Param4 значение P4()
98 Операция — Ar << Param1
99 Операция — Ar << Param2
100 Операция — Ar << Param3
101 Операция — Ar << Param4
```

<a id="sym-318881"></a>

## FourParamMsg::FourParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 104 · function

```
FourParamMsg::FourParamMsg(P1 InParam1,P2 InParam2,P3 InParam3,P4 InParam4)
```

AST · строки 104–110

```
106 Записывает в Param1 значение InParam1
107 Записывает в Param2 значение InParam2
108 Записывает в Param3 значение InParam3
109 Записывает в Param4 значение InParam4
```

<a id="sym-318882"></a>

## FourParamMsg::AsData

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 112 · function

```
TArray<uint8> FourParamMsg::AsData()
```

AST · строки 112–117

```
114 Объявляет — FBufferArchive MemAr;
115 Операция — MemAr << Param1 << Param2 << Param3 << Param4
116 Возвращает MoveTemp(MemAr)
```

<a id="sym-318883"></a>

## FiveParamMsg::FiveParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 129 · function

```
FiveParamMsg::FiveParamMsg(FArchive & Ar)
```

AST · строки 129–141

```
131 Записывает в Param1 значение P1()
132 Записывает в Param2 значение P2()
133 Записывает в Param3 значение P3()
134 Записывает в Param4 значение P4()
135 Записывает в Param5 значение P5()
136 Операция — Ar << Param1
137 Операция — Ar << Param2
138 Операция — Ar << Param3
139 Операция — Ar << Param4
140 Операция — Ar << Param5
```

<a id="sym-318884"></a>

## FiveParamMsg::FiveParamMsg

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 143 · function

```
FiveParamMsg::FiveParamMsg(P1 InParam1,P2 InParam2,P3 InParam3,P4 InParam4,P5 InParam5)
```

AST · строки 143–150

```
145 Записывает в Param1 значение InParam1
146 Записывает в Param2 значение InParam2
147 Записывает в Param3 значение InParam3
148 Записывает в Param4 значение InParam4
149 Записывает в Param5 значение InParam5
```

<a id="sym-318885"></a>

## FiveParamMsg::AsData

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/Messages.h, строка 152 · function

```
TArray<uint8> FiveParamMsg::AsData()
```

AST · строки 152–157

```
154 Объявляет — FBufferArchive MemAr;
155 Операция — MemAr << Param1 << Param2 << Param3 << Param4 << Param5
156 Возвращает MoveTemp(MemAr)
```

<a id="sym-318886"></a>

## FProxyMessageHandler::FProxyMessageHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 5 · function

```
FProxyMessageHandler::FProxyMessageHandler(const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

AST · строки 5–9

```
6 Инициализирует — : TargetHandler(InTargetHandler)
7 Пустое тело функции.
```

<a id="sym-318887"></a>

## FProxyMessageHandler::~FProxyMessageHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 11 · function

```
FProxyMessageHandler::~FProxyMessageHandler()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-318888"></a>

## FProxyMessageHandler::SetTargetHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 15 · function

```
void FProxyMessageHandler::SetTargetHandler(const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

Выполняет присваивание TargetHandler из InTargetHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в TargetHandler значение InTargetHandler
```

<a id="sym-318889"></a>

## FProxyMessageHandler::GetTargetHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 20 · function

```
const TSharedPtr<FGenericApplicationMessageHandler> FProxyMessageHandler::GetTargetHandler() const
```

AST · строки 20–23

```
22 Возвращает TargetHandler
```

<a id="sym-318890"></a>

## FProxyMessageHandler::ShouldProcessUserInputMessages

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 26 · function

```
bool FProxyMessageHandler::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

AST · строки 26–34

```
28 Если (TargetHandler.IsValid())
30   Возвращает TargetHandler->ShouldProcessUserInputMessages(PlatformWindow)
33 Возвращает false
```

<a id="sym-318891"></a>

## FProxyMessageHandler::OnKeyChar

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 36 · function

```
bool FProxyMessageHandler::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

AST · строки 36–44

```
38 Если (TargetHandler.IsValid())
40   Возвращает TargetHandler->OnKeyChar(Character, IsRepeat)
43 Возвращает false
```

<a id="sym-318892"></a>

## FProxyMessageHandler::OnKeyDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 46 · function

```
bool FProxyMessageHandler::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 46–54

```
48 Если (TargetHandler.IsValid())
50   Возвращает TargetHandler->OnKeyDown(KeyCode, CharacterCode, IsRepeat)
53 Возвращает false
```

<a id="sym-318893"></a>

## FProxyMessageHandler::OnKeyUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 56 · function

```
bool FProxyMessageHandler::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

AST · строки 56–64

```
58 Если (TargetHandler.IsValid())
60   Возвращает TargetHandler->OnKeyUp(KeyCode, CharacterCode, IsRepeat)
63 Возвращает false
```

<a id="sym-318894"></a>

## FProxyMessageHandler::OnMouseDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 66 · function

```
bool FProxyMessageHandler::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

AST · строки 66–74

```
68 Если (TargetHandler.IsValid())
70   Возвращает TargetHandler->OnMouseDown(Window, Button)
73 Возвращает false
```

<a id="sym-318895"></a>

## FProxyMessageHandler::OnMouseDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 76 · function

```
bool FProxyMessageHandler::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 76–84

```
78 Если (TargetHandler.IsValid())
80   Возвращает TargetHandler->OnMouseDown(Window, Button, CursorPos)
83 Возвращает false
```

<a id="sym-318896"></a>

## FProxyMessageHandler::OnMouseUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 86 · function

```
bool FProxyMessageHandler::OnMouseUp(const EMouseButtons::Type Button)
```

AST · строки 86–94

```
88 Если (TargetHandler.IsValid())
90   Возвращает TargetHandler->OnMouseUp(Button)
93 Возвращает false
```

<a id="sym-318897"></a>

## FProxyMessageHandler::OnMouseUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 96 · function

```
bool FProxyMessageHandler::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 96–104

```
98 Если (TargetHandler.IsValid())
100   Возвращает TargetHandler->OnMouseUp(Button, CursorPos)
103 Возвращает false
```

<a id="sym-318898"></a>

## FProxyMessageHandler::OnMouseDoubleClick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 106 · function

```
bool FProxyMessageHandler::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

AST · строки 106–114

```
108 Если (TargetHandler.IsValid())
110   Возвращает TargetHandler->OnMouseDoubleClick(Window, Button)
113 Возвращает false
```

<a id="sym-318899"></a>

## FProxyMessageHandler::OnMouseDoubleClick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 116 · function

```
bool FProxyMessageHandler::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

AST · строки 116–124

```
118 Если (TargetHandler.IsValid())
120   Возвращает TargetHandler->OnMouseDoubleClick(Window, Button, CursorPos)
123 Возвращает false
```

<a id="sym-318900"></a>

## FProxyMessageHandler::OnMouseWheel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 126 · function

```
bool FProxyMessageHandler::OnMouseWheel(const float Delta)
```

AST · строки 126–134

```
128 Если (TargetHandler.IsValid())
130   Возвращает TargetHandler->OnMouseWheel(Delta)
133 Возвращает false
```

<a id="sym-318901"></a>

## FProxyMessageHandler::OnMouseWheel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 136 · function

```
bool FProxyMessageHandler::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

AST · строки 136–144

```
138 Если (TargetHandler.IsValid())
140   Возвращает TargetHandler->OnMouseWheel(Delta, CursorPos)
143 Возвращает false
```

<a id="sym-318902"></a>

## FProxyMessageHandler::OnMouseMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 146 · function

```
bool FProxyMessageHandler::OnMouseMove()
```

AST · строки 146–154

```
148 Если (TargetHandler.IsValid())
150   Возвращает TargetHandler->OnMouseMove()
153 Возвращает false
```

<a id="sym-318903"></a>

## FProxyMessageHandler::OnRawMouseMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 156 · function

```
bool FProxyMessageHandler::OnRawMouseMove(const int32 X,const int32 Y)
```

AST · строки 156–164

```
158 Если (TargetHandler.IsValid())
160   Возвращает TargetHandler->OnRawMouseMove(X,Y)
163 Возвращает false
```

<a id="sym-318904"></a>

## FProxyMessageHandler::OnCursorSet

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 166 · function

```
bool FProxyMessageHandler::OnCursorSet()
```

AST · строки 166–174

```
168 Если (TargetHandler.IsValid())
170   Возвращает TargetHandler->OnCursorSet()
173 Возвращает false
```

<a id="sym-318905"></a>

## FProxyMessageHandler::OnControllerAnalog

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 176 · function

```
bool FProxyMessageHandler::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

AST · строки 176–184

```
178 Если (TargetHandler.IsValid())
180   Возвращает TargetHandler->OnControllerAnalog(KeyName, PlatformUserId, InputDeviceId, AnalogValue)
183 Возвращает false
```

<a id="sym-318906"></a>

## FProxyMessageHandler::OnControllerButtonPressed

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 186 · function

```
bool FProxyMessageHandler::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 186–194

```
188 Если (TargetHandler.IsValid())
190   Возвращает TargetHandler->OnControllerButtonPressed(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
193 Возвращает false
```

<a id="sym-318907"></a>

## FProxyMessageHandler::OnControllerButtonReleased

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 196 · function

```
bool FProxyMessageHandler::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

AST · строки 196–204

```
198 Если (TargetHandler.IsValid())
200   Возвращает TargetHandler->OnControllerButtonReleased(KeyName, PlatformUserId, InputDeviceId, IsRepeat)
203 Возвращает false
```

<a id="sym-318908"></a>

## FProxyMessageHandler::OnBeginGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 207 · function

```
void FProxyMessageHandler::OnBeginGesture()
```

AST · строки 207–213

```
209 Если (TargetHandler.IsValid())
211   Вызывает TargetHandler->OnBeginGesture()
```

<a id="sym-318909"></a>

## FProxyMessageHandler::OnTouchGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 215 · function

```
bool FProxyMessageHandler::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 215–218

```
217 Возвращает false
```

<a id="sym-318910"></a>

## FProxyMessageHandler::OnEndGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 220 · function

```
void FProxyMessageHandler::OnEndGesture()
```

AST · строки 220–226

```
222 Если (TargetHandler.IsValid())
224   Вызывает TargetHandler->OnEndGesture()
```

<a id="sym-318911"></a>

## FProxyMessageHandler::OnTouchStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 228 · function

```
bool FProxyMessageHandler::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 228–236

```
230 Если (TargetHandler.IsValid())
232   Возвращает TargetHandler->OnTouchStarted(Window, Location, Force, TouchIndex, ControllerId)
235 Возвращает false
```

<a id="sym-318912"></a>

## FProxyMessageHandler::OnTouchMoved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 238 · function

```
bool FProxyMessageHandler::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 238–246

```
240 Если (TargetHandler.IsValid())
242   Возвращает TargetHandler->OnTouchMoved(Location, Force, TouchIndex, ControllerId)
245 Возвращает false
```

<a id="sym-318913"></a>

## FProxyMessageHandler::OnTouchEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 248 · function

```
bool FProxyMessageHandler::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

AST · строки 248–256

```
250 Если (TargetHandler.IsValid())
252   Возвращает TargetHandler->OnTouchEnded(Location, TouchIndex, ControllerId)
255 Возвращает false
```

<a id="sym-318914"></a>

## FProxyMessageHandler::OnTouchForceChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 258 · function

```
bool FProxyMessageHandler::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 258–266

```
260 Если (TargetHandler.IsValid())
262   Возвращает TargetHandler->OnTouchForceChanged(Location, Force, TouchIndex, ControllerId)
265 Возвращает false
```

<a id="sym-318915"></a>

## FProxyMessageHandler::OnTouchFirstMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 268 · function

```
bool FProxyMessageHandler::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

AST · строки 268–276

```
270 Если (TargetHandler.IsValid())
272   Возвращает TargetHandler->OnTouchFirstMove(Location, Force, TouchIndex, ControllerId)
275 Возвращает false
```

<a id="sym-318916"></a>

## FProxyMessageHandler::ShouldSimulateGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 278 · function

```
void FProxyMessageHandler::ShouldSimulateGesture(EGestureEvent Gesture,bool bEnable)
```

AST · строки 278–284

```
280 Если (TargetHandler.IsValid())
282   Вызывает TargetHandler->ShouldSimulateGesture(Gesture, bEnable)
```

<a id="sym-318917"></a>

## FProxyMessageHandler::OnMotionDetected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 286 · function

```
bool FProxyMessageHandler::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

AST · строки 286–294

```
288 Если (TargetHandler.IsValid())
290   Возвращает TargetHandler->OnMotionDetected(Tilt, RotationRate, Gravity, Acceleration, ControllerId)
293 Возвращает false
```

<a id="sym-318918"></a>

## FProxyMessageHandler::OnSizeChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 296 · function

```
bool FProxyMessageHandler::OnSizeChanged(const TSharedRef<FGenericWindow> & Window,const int32 Width,const int32 Height,bool bWasMinimized)
```

AST · строки 296–304

```
298 Если (TargetHandler.IsValid())
300   Возвращает TargetHandler->OnSizeChanged(Window, Width, Height, bWasMinimized)
303 Возвращает false
```

<a id="sym-318919"></a>

## FProxyMessageHandler::OnOSPaint

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 306 · function

```
void FProxyMessageHandler::OnOSPaint(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 306–312

```
308 Если (TargetHandler.IsValid())
310   Вызывает TargetHandler->OnOSPaint(Window)
```

<a id="sym-318920"></a>

## FProxyMessageHandler::GetSizeLimitsForWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 314 · function

```
FWindowSizeLimits FProxyMessageHandler::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

AST · строки 314–322

```
316 Если (TargetHandler.IsValid())
318   Возвращает TargetHandler->GetSizeLimitsForWindow(Window)
321 Возвращает FWindowSizeLimits()
```

<a id="sym-318921"></a>

## FProxyMessageHandler::OnResizingWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 324 · function

```
void FProxyMessageHandler::OnResizingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 324–330

```
326 Если (TargetHandler.IsValid())
328   Вызывает TargetHandler->OnResizingWindow(Window)
```

<a id="sym-318922"></a>

## FProxyMessageHandler::BeginReshapingWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 332 · function

```
bool FProxyMessageHandler::BeginReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 332–340

```
334 Если (TargetHandler.IsValid())
336   Возвращает TargetHandler->BeginReshapingWindow(Window)
339 Возвращает true
```

<a id="sym-318923"></a>

## FProxyMessageHandler::FinishedReshapingWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 342 · function

```
void FProxyMessageHandler::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 342–348

```
344 Если (TargetHandler.IsValid())
346   Вызывает TargetHandler->FinishedReshapingWindow(Window)
```

<a id="sym-318924"></a>

## FProxyMessageHandler::HandleDPIScaleChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 350 · function

```
void FProxyMessageHandler::HandleDPIScaleChanged(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 350–356

```
352 Если (TargetHandler.IsValid())
354   Возвращает TargetHandler->HandleDPIScaleChanged(Window)
```

<a id="sym-318925"></a>

## FProxyMessageHandler::OnMovedWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 358 · function

```
void FProxyMessageHandler::OnMovedWindow(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

AST · строки 358–364

```
360 Если (TargetHandler.IsValid())
362   Возвращает TargetHandler->OnMovedWindow(Window, X, Y)
```

<a id="sym-318926"></a>

## FProxyMessageHandler::OnWindowActivationChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 366 · function

```
bool FProxyMessageHandler::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & Window,const EWindowActivation ActivationType)
```

AST · строки 366–374

```
368 Если (TargetHandler.IsValid())
370   Возвращает TargetHandler->OnWindowActivationChanged(Window, ActivationType)
373 Возвращает false
```

<a id="sym-318927"></a>

## FProxyMessageHandler::OnApplicationActivationChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 376 · function

```
bool FProxyMessageHandler::OnApplicationActivationChanged(const bool IsActive)
```

AST · строки 376–384

```
378 Если (TargetHandler.IsValid())
380   Возвращает TargetHandler->OnApplicationActivationChanged(IsActive)
383 Возвращает false
```

<a id="sym-318928"></a>

## FProxyMessageHandler::OnConvertibleLaptopModeChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 386 · function

```
bool FProxyMessageHandler::OnConvertibleLaptopModeChanged()
```

AST · строки 386–394

```
388 Если (TargetHandler.IsValid())
390   Возвращает TargetHandler->OnConvertibleLaptopModeChanged()
393 Возвращает false
```

<a id="sym-318929"></a>

## FProxyMessageHandler::GetWindowZoneForPoint

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 396 · function

```
EWindowZone::Type FProxyMessageHandler::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

AST · строки 396–404

```
398 Если (TargetHandler.IsValid())
400   Возвращает TargetHandler->GetWindowZoneForPoint(Window, X, Y)
403 Возвращает EWindowZone::NotInWindow
```

<a id="sym-318930"></a>

## FProxyMessageHandler::OnWindowClose

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 406 · function

```
void FProxyMessageHandler::OnWindowClose(const TSharedRef<FGenericWindow> & Window)
```

AST · строки 406–412

```
408 Если (TargetHandler.IsValid())
410   Вызывает TargetHandler->OnWindowClose(Window)
```

<a id="sym-318931"></a>

## FProxyMessageHandler::OnDragEnterText

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 414 · function

```
EDropEffect::Type FProxyMessageHandler::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

AST · строки 414–422

```
416 Если (TargetHandler.IsValid())
418   Возвращает TargetHandler->OnDragEnterText(Window, Text)
421 Возвращает EDropEffect::None
```

<a id="sym-318932"></a>

## FProxyMessageHandler::OnDragEnterFiles

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 424 · function

```
EDropEffect::Type FProxyMessageHandler::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

AST · строки 424–432

```
426 Если (TargetHandler.IsValid())
428   Возвращает TargetHandler->OnDragEnterFiles(Window, Files)
431 Возвращает EDropEffect::None
```

<a id="sym-318933"></a>

## FProxyMessageHandler::OnDragEnterExternal

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 434 · function

```
EDropEffect::Type FProxyMessageHandler::OnDragEnterExternal(const TSharedRef<FGenericWindow> & Window,const FString & Text,const TArray<FString> & Files)
```

AST · строки 434–442

```
436 Если (TargetHandler.IsValid())
438   Возвращает TargetHandler->OnDragEnterExternal(Window, Text, Files)
441 Возвращает EDropEffect::None
```

<a id="sym-318934"></a>

## FProxyMessageHandler::OnDragOver

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 444 · function

```
EDropEffect::Type FProxyMessageHandler::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 444–452

```
446 Если (TargetHandler.IsValid())
448   Возвращает TargetHandler->OnDragOver(Window)
451 Возвращает EDropEffect::None
```

<a id="sym-318935"></a>

## FProxyMessageHandler::OnDragLeave

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 454 · function

```
void FProxyMessageHandler::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 454–460

```
456 Если (TargetHandler.IsValid())
458   Вызывает TargetHandler->OnDragLeave(Window)
```

<a id="sym-318936"></a>

## FProxyMessageHandler::OnDragDrop

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 462 · function

```
EDropEffect::Type FProxyMessageHandler::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

AST · строки 462–470

```
464 Если (TargetHandler.IsValid())
466   Возвращает TargetHandler->OnDragDrop(Window)
469 Возвращает EDropEffect::None
```

<a id="sym-318937"></a>

## FProxyMessageHandler::OnWindowAction

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.cpp, строка 472 · function

```
bool FProxyMessageHandler::OnWindowAction(const TSharedRef<FGenericWindow> & Window,const EWindowAction::Type InActionType)
```

AST · строки 472–480

```
474 Если (TargetHandler.IsValid())
476   Возвращает TargetHandler->OnWindowAction(Window, InActionType)
479 Возвращает true
```

<a id="sym-318938"></a>

## FProxyMessageHandler::FProxyMessageHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 15 · prototype

```
FProxyMessageHandler::FProxyMessageHandler()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-318939"></a>

## FProxyMessageHandler::FProxyMessageHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 17 · prototype

```
FProxyMessageHandler::FProxyMessageHandler(const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318886)

<a id="sym-318940"></a>

## FProxyMessageHandler::SetTargetHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 21 · prototype

```
void FProxyMessageHandler::SetTargetHandler(const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

[Разбор связанной реализации](symbols-0319.md#sym-318888)

<a id="sym-318941"></a>

## FProxyMessageHandler::GetTargetHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 23 · prototype

```
const TSharedPtr<FGenericApplicationMessageHandler> FProxyMessageHandler::GetTargetHandler() const
```

[Разбор связанной реализации](symbols-0319.md#sym-318889)

<a id="sym-318942"></a>

## FProxyMessageHandler::ShouldProcessUserInputMessages

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 25 · prototype

```
bool FProxyMessageHandler::ShouldProcessUserInputMessages(const TSharedPtr<FGenericWindow> & PlatformWindow) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318890)

<a id="sym-318943"></a>

## FProxyMessageHandler::OnKeyChar

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 27 · prototype

```
bool FProxyMessageHandler::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0319.md#sym-318891)

<a id="sym-318944"></a>

## FProxyMessageHandler::OnKeyDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 29 · prototype

```
bool FProxyMessageHandler::OnKeyDown(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0319.md#sym-318892)

<a id="sym-318945"></a>

## FProxyMessageHandler::OnKeyUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 31 · prototype

```
bool FProxyMessageHandler::OnKeyUp(const int32 KeyCode,const uint32 CharacterCode,const bool IsRepeat)
```

[Разбор связанной реализации](symbols-0319.md#sym-318893)

<a id="sym-318946"></a>

## FProxyMessageHandler::OnMouseDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 33 · prototype

```
bool FProxyMessageHandler::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0319.md#sym-318894)

<a id="sym-318947"></a>

## FProxyMessageHandler::OnMouseDown

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 35 · prototype

```
bool FProxyMessageHandler::OnMouseDown(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0319.md#sym-318895)

<a id="sym-318948"></a>

## FProxyMessageHandler::OnMouseUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 37 · prototype

```
bool FProxyMessageHandler::OnMouseUp(const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0319.md#sym-318896)

<a id="sym-318949"></a>

## FProxyMessageHandler::OnMouseUp

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 39 · prototype

```
bool FProxyMessageHandler::OnMouseUp(const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0319.md#sym-318897)

<a id="sym-318950"></a>

## FProxyMessageHandler::OnMouseDoubleClick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 41 · prototype

```
bool FProxyMessageHandler::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button)
```

[Разбор связанной реализации](symbols-0319.md#sym-318898)

<a id="sym-318951"></a>

## FProxyMessageHandler::OnMouseDoubleClick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 43 · prototype

```
bool FProxyMessageHandler::OnMouseDoubleClick(const TSharedPtr<FGenericWindow> & Window,const EMouseButtons::Type Button,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0319.md#sym-318899)

<a id="sym-318952"></a>

## FProxyMessageHandler::OnMouseWheel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 45 · prototype

```
bool FProxyMessageHandler::OnMouseWheel(const float Delta)
```

[Разбор связанной реализации](symbols-0319.md#sym-318900)

<a id="sym-318953"></a>

## FProxyMessageHandler::OnMouseWheel

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 47 · prototype

```
bool FProxyMessageHandler::OnMouseWheel(const float Delta,const FVector2D CursorPos)
```

[Разбор связанной реализации](symbols-0319.md#sym-318901)

<a id="sym-318954"></a>

## FProxyMessageHandler::OnMouseMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 49 · prototype

```
bool FProxyMessageHandler::OnMouseMove()
```

[Разбор связанной реализации](symbols-0319.md#sym-318902)

<a id="sym-318955"></a>

## FProxyMessageHandler::OnRawMouseMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 51 · prototype

```
bool FProxyMessageHandler::OnRawMouseMove(const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-0319.md#sym-318903)

<a id="sym-318956"></a>

## FProxyMessageHandler::OnCursorSet

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 53 · prototype

```
bool FProxyMessageHandler::OnCursorSet()
```

[Разбор связанной реализации](symbols-0319.md#sym-318904)

<a id="sym-318957"></a>

## FProxyMessageHandler::OnControllerAnalog

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 55 · prototype

```
bool FProxyMessageHandler::OnControllerAnalog(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,float AnalogValue)
```

[Разбор связанной реализации](symbols-0319.md#sym-318905)

<a id="sym-318958"></a>

## FProxyMessageHandler::OnControllerButtonPressed

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 57 · prototype

```
bool FProxyMessageHandler::OnControllerButtonPressed(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0319.md#sym-318906)

<a id="sym-318959"></a>

## FProxyMessageHandler::OnControllerButtonReleased

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 59 · prototype

```
bool FProxyMessageHandler::OnControllerButtonReleased(FGamepadKeyNames::Type KeyName,FPlatformUserId PlatformUserId,FInputDeviceId InputDeviceId,bool IsRepeat)
```

[Разбор связанной реализации](symbols-0319.md#sym-318907)

<a id="sym-318960"></a>

## FProxyMessageHandler::OnBeginGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 61 · prototype

```
void FProxyMessageHandler::OnBeginGesture()
```

[Разбор связанной реализации](symbols-0319.md#sym-318908)

<a id="sym-318961"></a>

## FProxyMessageHandler::OnTouchGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 63 · prototype

```
bool FProxyMessageHandler::OnTouchGesture(EGestureEvent GestureType,const FVector2D & Delta,float WheelDelta,bool bIsDirectionInvertedFromDevice)
```

[Разбор связанной реализации](symbols-0319.md#sym-318909)

<a id="sym-318962"></a>

## FProxyMessageHandler::OnEndGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 65 · prototype

```
void FProxyMessageHandler::OnEndGesture()
```

[Разбор связанной реализации](symbols-0319.md#sym-318910)

<a id="sym-318963"></a>

## FProxyMessageHandler::OnTouchStarted

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 67 · prototype

```
bool FProxyMessageHandler::OnTouchStarted(const TSharedPtr<FGenericWindow> & Window,const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318911)

<a id="sym-318964"></a>

## FProxyMessageHandler::OnTouchMoved

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 69 · prototype

```
bool FProxyMessageHandler::OnTouchMoved(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318912)

<a id="sym-318965"></a>

## FProxyMessageHandler::OnTouchEnded

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 71 · prototype

```
bool FProxyMessageHandler::OnTouchEnded(const FVector2D & Location,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318913)

<a id="sym-318966"></a>

## FProxyMessageHandler::OnTouchForceChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 73 · prototype

```
bool FProxyMessageHandler::OnTouchForceChanged(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318914)

<a id="sym-318967"></a>

## FProxyMessageHandler::OnTouchFirstMove

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 75 · prototype

```
bool FProxyMessageHandler::OnTouchFirstMove(const FVector2D & Location,float Force,int32 TouchIndex,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318915)

<a id="sym-318968"></a>

## FProxyMessageHandler::ShouldSimulateGesture

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 77 · prototype

```
void FProxyMessageHandler::ShouldSimulateGesture(EGestureEvent Gesture,bool bEnable)
```

[Разбор связанной реализации](symbols-0319.md#sym-318916)

<a id="sym-318969"></a>

## FProxyMessageHandler::OnMotionDetected

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 79 · prototype

```
bool FProxyMessageHandler::OnMotionDetected(const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,int32 ControllerId)
```

[Разбор связанной реализации](symbols-0319.md#sym-318917)

<a id="sym-318970"></a>

## FProxyMessageHandler::OnSizeChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 81 · prototype

```
bool FProxyMessageHandler::OnSizeChanged(const TSharedRef<FGenericWindow> & Window,const int32 Width,const int32 Height,bool bWasMinimized=false)
```

[Разбор связанной реализации](symbols-0319.md#sym-318918)

<a id="sym-318971"></a>

## FProxyMessageHandler::OnOSPaint

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 83 · prototype

```
void FProxyMessageHandler::OnOSPaint(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318919)

<a id="sym-318972"></a>

## FProxyMessageHandler::GetSizeLimitsForWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 85 · prototype

```
FWindowSizeLimits FProxyMessageHandler::GetSizeLimitsForWindow(const TSharedRef<FGenericWindow> & Window) const
```

[Разбор связанной реализации](symbols-0319.md#sym-318920)

<a id="sym-318973"></a>

## FProxyMessageHandler::OnResizingWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 87 · prototype

```
void FProxyMessageHandler::OnResizingWindow(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318921)

<a id="sym-318974"></a>

## FProxyMessageHandler::BeginReshapingWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 89 · prototype

```
bool FProxyMessageHandler::BeginReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318922)

<a id="sym-318975"></a>

## FProxyMessageHandler::FinishedReshapingWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 91 · prototype

```
void FProxyMessageHandler::FinishedReshapingWindow(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318923)

<a id="sym-318976"></a>

## FProxyMessageHandler::HandleDPIScaleChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 93 · prototype

```
void FProxyMessageHandler::HandleDPIScaleChanged(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318924)

<a id="sym-318977"></a>

## FProxyMessageHandler::OnMovedWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 95 · prototype

```
void FProxyMessageHandler::OnMovedWindow(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-0319.md#sym-318925)

<a id="sym-318978"></a>

## FProxyMessageHandler::OnWindowActivationChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 97 · prototype

```
bool FProxyMessageHandler::OnWindowActivationChanged(const TSharedRef<FGenericWindow> & Window,const EWindowActivation ActivationType)
```

[Разбор связанной реализации](symbols-0319.md#sym-318926)

<a id="sym-318979"></a>

## FProxyMessageHandler::OnApplicationActivationChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 99 · prototype

```
bool FProxyMessageHandler::OnApplicationActivationChanged(const bool IsActive)
```

[Разбор связанной реализации](symbols-0319.md#sym-318927)

<a id="sym-318980"></a>

## FProxyMessageHandler::OnConvertibleLaptopModeChanged

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 101 · prototype

```
bool FProxyMessageHandler::OnConvertibleLaptopModeChanged()
```

[Разбор связанной реализации](symbols-0319.md#sym-318928)

<a id="sym-318981"></a>

## FProxyMessageHandler::GetWindowZoneForPoint

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 103 · prototype

```
EWindowZone::Type FProxyMessageHandler::GetWindowZoneForPoint(const TSharedRef<FGenericWindow> & Window,const int32 X,const int32 Y)
```

[Разбор связанной реализации](symbols-0319.md#sym-318929)

<a id="sym-318982"></a>

## FProxyMessageHandler::OnWindowClose

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 105 · prototype

```
void FProxyMessageHandler::OnWindowClose(const TSharedRef<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318930)

<a id="sym-318983"></a>

## FProxyMessageHandler::OnDragEnterText

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 107 · prototype

```
EDropEffect::Type FProxyMessageHandler::OnDragEnterText(const TSharedRef<FGenericWindow> & Window,const FString & Text)
```

[Разбор связанной реализации](symbols-0319.md#sym-318931)

<a id="sym-318984"></a>

## FProxyMessageHandler::OnDragEnterFiles

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 109 · prototype

```
EDropEffect::Type FProxyMessageHandler::OnDragEnterFiles(const TSharedRef<FGenericWindow> & Window,const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-0319.md#sym-318932)

<a id="sym-318985"></a>

## FProxyMessageHandler::OnDragEnterExternal

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 111 · prototype

```
EDropEffect::Type FProxyMessageHandler::OnDragEnterExternal(const TSharedRef<FGenericWindow> & Window,const FString & Text,const TArray<FString> & Files)
```

[Разбор связанной реализации](symbols-0319.md#sym-318933)

<a id="sym-318986"></a>

## FProxyMessageHandler::OnDragOver

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 113 · prototype

```
EDropEffect::Type FProxyMessageHandler::OnDragOver(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318934)

<a id="sym-318987"></a>

## FProxyMessageHandler::OnDragLeave

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 115 · prototype

```
void FProxyMessageHandler::OnDragLeave(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318935)

<a id="sym-318988"></a>

## FProxyMessageHandler::OnDragDrop

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 117 · prototype

```
EDropEffect::Type FProxyMessageHandler::OnDragDrop(const TSharedPtr<FGenericWindow> & Window)
```

[Разбор связанной реализации](symbols-0319.md#sym-318936)

<a id="sym-318989"></a>

## FProxyMessageHandler::OnWindowAction

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/ProxyMessageHandler.h, строка 119 · prototype

```
bool FProxyMessageHandler::OnWindowAction(const TSharedRef<FGenericWindow> & Window,const EWindowAction::Type InActionType)
```

[Разбор связанной реализации](symbols-0319.md#sym-318937)

<a id="sym-318990"></a>

## SerializeOut

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 19 · function

```
S & SerializeOut(S & Ar,const T & Value)
```

Границы Ctags · строки 19–24

```
21 Объявляет — T Tmp = Value;
22 Операция — Ar << Tmp
23 Возвращает Ar
```

<a id="sym-318991"></a>

## FRecordingMessageHandler::FRecordingMessageHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 36 · function

```
FRecordingMessageHandler::FRecordingMessageHandler(const TSharedPtr<FGenericApplicationMessageHandler> & InTargetHandler)
```

AST · строки 36–70

```
37 Инициализирует — : FProxyMessageHandler(InTargetHandler)
39 Записывает в OutputWriter значение nullptr
40 Записывает в bConsumeInput значение false
41 Записывает в bIsTouching значение false
42 Записывает в bTryRouteTouchMessageToWidget значение false
43 Записывает в InputRect значение FRect(EForceInit::ForceInitToZero)
44 Записывает в LastTouchLocation значение FVector2D(EForceInit::ForceInitToZero)
47 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnKeyChar"), PlayOnKeyChar)
48 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnKeyUp"), PlayOnKeyUp)
49 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnKeyDown"), PlayOnKeyDown)
51 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnTouchStarted"), PlayOnTouchStarted)
52 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnTouchFirstMove"), PlayOnTouchFirstMove)
53 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnTouchMoved"), PlayOnTouchMoved)
54 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnTouchEnded"), PlayOnTouchEnded)
55 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnMotionDetected"), PlayOnMotionDetected)
56 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnBeginGesture"), PlayOnBeginGesture)
57 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnTouchGesture"), PlayOnTouchGesture)
58 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnEndGesture"), PlayOnEndGesture)
59 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnTouchForceChanged"), PlayOnTouchForceChanged)
62 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnControllerAnalog"), PlayOnControllerAnalog)
63 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnControllerButtonPressed"), PlayOnControllerButtonPressed)
64 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnControllerButtonReleased"), PlayOnControllerButtonReleased)
67 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnControllerAnalogWithPlatformUser"), PlayOnControllerAnalogWithPlatformUser)
68 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnControllerButtonWithPlatformUser"), PlayOnControllerButtonPressedWithPlatformUser)
69 Вызывает BIND_PLAYBACK_HANDLER(TEXT("OnControllerButtonReleasedWithPlatformUser"), PlayOnControllerButtonReleasedWithPlatformUser)
```

<a id="sym-318992"></a>

## FRecordingMessageHandler::SetRecordingHandler

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 74 · function

```
void FRecordingMessageHandler::SetRecordingHandler(IRecordingMessageHandlerWriter * InOutputWriter)
```

Выполняет присваивание OutputWriter из InOutputWriter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в OutputWriter значение InOutputWriter
```

<a id="sym-318993"></a>

## FRecordingMessageHandler::RecordMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 79 · function

```
void FRecordingMessageHandler::RecordMessage(const TCHAR * MsgName,const TArray<uint8> & Data)
```

AST · строки 79–85

```
81 Если (IsRecording())
83   Вызывает OutputWriter->RecordMessage(MsgName, Data)
```

<a id="sym-318994"></a>

## FRecordingMessageHandler::SetPlaybackWindow

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 87 · function

```
void FRecordingMessageHandler::SetPlaybackWindow(TWeakPtr<SWindow> InWindow,TWeakPtr<FSceneViewport> InViewport)
```

AST · строки 87–91

```
89 Записывает в PlaybackWindow значение InWindow
90 Записывает в PlaybackViewport значение InViewport
```

<a id="sym-318995"></a>

## FRecordingMessageHandler::SetInputRect

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 93 · function

```
void FRecordingMessageHandler::SetInputRect(const FVector2D & TopLeft,const FVector2D & Extents)
```

AST · строки 93–96

```
95 Записывает в InputRect значение FRect(TopLeft, Extents)
```

<a id="sym-318996"></a>

## FRecordingMessageHandler::ConvertToNormalizedScreenLocation

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 98 · function

```
bool FRecordingMessageHandler::ConvertToNormalizedScreenLocation(const FVector2D & InLocation,FVector2f & OutLocation)
```

AST · строки 98–119

```
102 Объявляет — FRect ClipRect = InputRect;
103 Объявляет — FIntPoint Point = FIntPoint((int)InLocation.X, (int)InLocation.Y);
105 Если (ClipRect.Width == 0 || ClipRect.Height == 0)
107   Записывает в ClipRect значение FRect(FVector2D(EForceInit::ForceInitToZero), FVector2D(GEngine->GameViewport->Viewport->GetSizeXY()))
110 Если (!ClipRect.Contains(Point))
112   Записывает в OutLocation значение FVector2f(EForceInit::ForceInitToZero)
113   Возвращает false
116 Записывает в OutLocation значение FVector2f((InLocation.X-ClipRect.X) / ClipRect.Width, (InLocation.Y - ClipRect.Y) / ClipRect.Height)
118 Возвращает true
```

<a id="sym-318997"></a>

## FRecordingMessageHandler::ConvertFromNormalizedScreenLocation

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 121 · function

```
FVector2D FRecordingMessageHandler::ConvertFromNormalizedScreenLocation(const FVector2f & ScreenLocation)
```

AST · строки 121–167

```
125 Объявляет — FVector2D ScreenLocation2D = FVector2D(ScreenLocation.X, ScreenLocation.Y);
126 Объявляет — FVector2D OutVector = ScreenLocation2D;
128 Объявляет — TSharedPtr<SWindow> GameWindow = PlaybackWindow.Pin();
129 Объявляет — TSharedPtr<FSceneViewport> GameWidget = PlaybackViewport.Pin();
130 Если (GameWindow.IsValid())
132   Объявляет — FVector2D WindowOrigin = GameWindow->GetPositionInScreen();
133   Если (GameWidget.IsValid())
135     Объявляет — TSharedPtr<SViewport> ViewportWidget = GameWidget->GetViewportWidget().Pin();
137     Если (ViewportWidget.IsValid())
139       Объявляет — FGeometry InnerWindowGeometry = GameWindow->GetWindowGeometryInWindow();
142       Объявляет — FArrangedChildren JustWindow(EVisibility::Visible);
143       Вызывает JustWindow.AddWidget(FArrangedWidget(GameWindow.ToSharedRef(), InnerWindowGeometry))
145       Объявляет — FWidgetPath WidgetPath(GameWindow.ToSharedRef(), JustWindow);
146       Если (WidgetPath.ExtendPathTo(FWidgetMatcher(ViewportWidget.ToSharedRef()), EVisibility::Visible))
148         Объявляет — FArrangedWidget ArrangedWidget = WidgetPath.FindArrangedWidget(ViewportWidget.ToSharedRef()).Get(FArrangedWidget::GetNullWidget());
150         Объявляет — FVector2D WindowClientOffset = ArrangedWidget.Geometry.GetAbsolutePosition();
151         Объявляет — FVector2D WindowClientSize = ArrangedWidget.Geometry.GetAbsoluteSize();
153         Записывает в OutVector значение WindowOrigin + WindowClientOffset + (ScreenLocation2D * WindowClientSize)
158   Иначе
160     Объявляет — FVector2D SizeInScreen = GameWindow->GetSizeInScreen();
161     Записывает в OutVector значение SizeInScreen * ScreenLocation2D
166 Возвращает OutVector
```

<a id="sym-318998"></a>

## FRecordingMessageHandler::PlayMessage

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 170 · function

```
bool FRecordingMessageHandler::PlayMessage(const TCHAR * Message,TArray<uint8> Data)
```

AST · строки 170–187

```
172 Объявляет — FRecordedMessageDispatch* Dispatch = DispatchTable.Find(Message);
174 Если (Dispatch != nullptr)
176   Объявляет — FScopeLock Lock(&MessagesCriticalSection);
177   Объявляет — FDelayPlayMessage& DelayMessage = DelayMessages.AddDefaulted_GetRef();
178   Записывает в DelayMessage.Dispatch значение Dispatch
179   Записывает в DelayMessage.Data значение MoveTemp(Data)
181 Иначе
183   Вызывает UE_LOGF(LogRemoteSession, Warning, "No Playback Handler registered for message %ls", Message)
186 Возвращает true
```

<a id="sym-318999"></a>

## FRecordingMessageHandler::Tick

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 189 · function

```
void FRecordingMessageHandler::Tick(const float DeltaTime)
```

AST · строки 189–209

```
191 Объявляет — FScopeLock Lock(&MessagesCriticalSection);
192 Если (DelayMessages.Num())
194   Объявляет — bool WasBlocking = IsConsumingInput();
195   Если (WasBlocking)
197     Вызывает SetConsumeInput(false)
200   Перебор — for (FDelayPlayMessage& Message : DelayMessages)
202     Объявляет — FMemoryReader Ar(Message.Data);
203     Вызывает Message.Dispatch->ExecuteIfBound(Ar)
206   Вызывает SetConsumeInput(WasBlocking)
207   Вызывает DelayMessages.Reset()
```

<a id="sym-319000"></a>

## FRecordingMessageHandler::OnKeyChar

Plugins/Experimental/RemoteSession/Source/RemoteSession/Private/MessageHandler/RecordingMessageHandler.cpp, строка 211 · function

```
bool FRecordingMessageHandler::OnKeyChar(const TCHAR Character,const bool IsRepeat)
```

AST · строки 211–225

```
213 Если (IsRecording())
215   Объявляет — TwoParamMsg<TCHAR, bool> Msg(Character, IsRepeat);
216   Вызывает RecordMessage(TEXT("OnKeyChar"), Msg.AsData())
219 Если (bConsumeInput)
221   Возвращает true
224 Возвращает FProxyMessageHandler::OnKeyChar(Character, IsRepeat)
```

